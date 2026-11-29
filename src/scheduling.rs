use crate::model::{DependencyType, Project};
use chrono::NaiveDate;
use std::collections::HashMap;

pub struct Scheduler;

impl Scheduler {
    /// Recalculate schedule using CPM (Critical Path Method) and Calendar rules
    pub fn recalculate(project: &mut Project) {
        if project.tasks.is_empty() {
            return;
        }

        Self::update_wbs_and_summary_flags(project);
        Self::forward_pass(project);
        Self::backward_pass(project);
        Self::update_summary_rollups(project);
        project.calculate_costs_and_work();
    }

    /// Automatically compute WBS codes and identify summary tasks based on outline levels
    pub fn update_wbs_and_summary_flags(project: &mut Project) {
        let mut level_counters: Vec<u32> = Vec::new();

        for i in 0..project.tasks.len() {
            let current_level = project.tasks[i].outline_level.max(1) as usize;

            // Check if next task has deeper outline level -> this is a summary task
            let is_summary = if i + 1 < project.tasks.len() {
                project.tasks[i + 1].outline_level > project.tasks[i].outline_level
            } else {
                false
            };
            project.tasks[i].is_summary = is_summary;

            // Update level counters
            while level_counters.len() < current_level {
                level_counters.push(0);
            }
            while level_counters.len() > current_level {
                level_counters.pop();
            }

            if let Some(counter) = level_counters.last_mut() {
                *counter += 1;
            }

            let wbs = level_counters
                .iter()
                .map(|c| c.to_string())
                .collect::<Vec<_>>()
                .join(".");
            project.tasks[i].wbs = wbs;
        }
    }

    /// Forward pass: calculates Early Start and Early Finish for each task
    fn forward_pass(project: &mut Project) {
        let calendar = &project.calendar;
        let proj_start = project.start_date;

        // Map task id to index
        let id_to_idx: HashMap<u32, usize> = project
            .tasks
            .iter()
            .enumerate()
            .map(|(idx, t)| (t.id, idx))
            .collect();

        // Iterative forward pass (handles arbitrary topological orders up to max iterations)
        let max_iters = project.tasks.len() * 2 + 10;
        for _ in 0..max_iters {
            let mut changed = false;

            for i in 0..project.tasks.len() {
                if project.tasks[i].is_summary {
                    continue; // Summaries will be rolled up from children
                }

                let mut earliest_start = proj_start;

                for dep in &project.tasks[i].predecessors {
                    if let Some(&pred_idx) = id_to_idx.get(&dep.predecessor_id) {
                        let pred = &project.tasks[pred_idx];

                        let candidate_start = match dep.dep_type {
                            DependencyType::FinishToStart => {
                                let mut d = pred.early_finish;
                                if dep.lag_days != 0.0 {
                                    d = calendar.add_working_days(d, dep.lag_days);
                                }
                                // In MS Project standard, successor starts next working day (or same if 0-lag finish day)
                                d.succ_opt().unwrap_or(d)
                            }
                            DependencyType::StartToStart => {
                                let mut d = pred.early_start;
                                if dep.lag_days != 0.0 {
                                    d = calendar.add_working_days(d, dep.lag_days);
                                }
                                d
                            }
                            DependencyType::FinishToFinish => {
                                let target_finish = if dep.lag_days != 0.0 {
                                    calendar.add_working_days(pred.early_finish, dep.lag_days)
                                } else {
                                    pred.early_finish
                                };
                                calendar.sub_working_days(target_finish, project.tasks[i].duration_days)
                            }
                            DependencyType::StartToFinish => {
                                let target_finish = if dep.lag_days != 0.0 {
                                    calendar.add_working_days(pred.early_start, dep.lag_days)
                                } else {
                                    pred.early_start
                                };
                                calendar.sub_working_days(target_finish, project.tasks[i].duration_days)
                            }
                        };

                        if candidate_start > earliest_start {
                            earliest_start = candidate_start;
                        }
                    }
                }

                // Snap start date to a valid working day
                while !calendar.is_working_day(earliest_start) {
                    earliest_start = earliest_start.succ_opt().unwrap_or(earliest_start);
                }

                let earliest_finish = if project.tasks[i].is_milestone || project.tasks[i].duration_days == 0.0 {
                    earliest_start
                } else {
                    // Task of duration 1 day starts and ends on earliest_start (inclusive)
                    // For duration D, finish = add_working_days(start, D - 1)
                    calendar.add_working_days(earliest_start, (project.tasks[i].duration_days - 1.0).max(0.0))
                };

                if project.tasks[i].early_start != earliest_start
                    || project.tasks[i].early_finish != earliest_finish
                {
                    project.tasks[i].early_start = earliest_start;
                    project.tasks[i].early_finish = earliest_finish;
                    project.tasks[i].start_date = earliest_start;
                    project.tasks[i].finish_date = earliest_finish;
                    changed = true;
                }
            }

            if !changed {
                break;
            }
        }
    }

    /// Backward pass: calculates Late Start, Late Finish, and Total Float
    fn backward_pass(project: &mut Project) {
        let calendar = &project.calendar;

        // Project overall finish date
        let project_finish = project
            .tasks
            .iter()
            .filter(|t| !t.is_summary)
            .map(|t| t.early_finish)
            .max()
            .unwrap_or(project.start_date);

        // Build successor graph
        let mut successors_map: HashMap<u32, Vec<(usize, DependencyType, f32)>> = HashMap::new();
        for (succ_idx, task) in project.tasks.iter().enumerate() {
            for dep in &task.predecessors {
                successors_map
                    .entry(dep.predecessor_id)
                    .or_default()
                    .push((succ_idx, dep.dep_type, dep.lag_days));
            }
        }

        // Initialize late dates
        for task in &mut project.tasks {
            task.late_finish = project_finish;
            task.late_start = if task.is_milestone || task.duration_days == 0.0 {
                task.late_finish
            } else {
                calendar.sub_working_days(task.late_finish, (task.duration_days - 1.0).max(0.0))
            };
        }

        // Iterative backward pass
        let max_iters = project.tasks.len() * 2 + 10;
        for _ in 0..max_iters {
            let mut changed = false;

            for i in (0..project.tasks.len()).rev() {
                if project.tasks[i].is_summary {
                    continue;
                }

                let task_id = project.tasks[i].id;
                let mut latest_finish = project_finish;

                if let Some(succs) = successors_map.get(&task_id) {
                    for &(succ_idx, dep_type, lag_days) in succs {
                        let succ = &project.tasks[succ_idx];
                        let candidate_finish = match dep_type {
                            DependencyType::FinishToStart => {
                                let mut d = succ.late_start.pred_opt().unwrap_or(succ.late_start);
                                if lag_days != 0.0 {
                                    d = calendar.sub_working_days(d, lag_days);
                                }
                                d
                            }
                            DependencyType::StartToStart => {
                                // Task start can be as late as succ late start - lag
                                let max_start = if lag_days != 0.0 {
                                    calendar.sub_working_days(succ.late_start, lag_days)
                                } else {
                                    succ.late_start
                                };
                                calendar.add_working_days(max_start, (project.tasks[i].duration_days - 1.0).max(0.0))
                            }
                            DependencyType::FinishToFinish => {
                                if lag_days != 0.0 {
                                    calendar.sub_working_days(succ.late_finish, lag_days)
                                } else {
                                    succ.late_finish
                                }
                            }
                            DependencyType::StartToFinish => {
                                let max_start = if lag_days != 0.0 {
                                    calendar.sub_working_days(succ.late_finish, lag_days)
                                } else {
                                    succ.late_finish
                                };
                                calendar.add_working_days(max_start, (project.tasks[i].duration_days - 1.0).max(0.0))
                            }
                        };

                        if candidate_finish < latest_finish {
                            latest_finish = candidate_finish;
                        }
                    }
                }

                while !calendar.is_working_day(latest_finish) {
                    latest_finish = latest_finish.pred_opt().unwrap_or(latest_finish);
                }

                let latest_start = if project.tasks[i].is_milestone || project.tasks[i].duration_days == 0.0 {
                    latest_finish
                } else {
                    calendar.sub_working_days(latest_finish, (project.tasks[i].duration_days - 1.0).max(0.0))
                };

                if project.tasks[i].late_finish != latest_finish
                    || project.tasks[i].late_start != latest_start
                {
                    project.tasks[i].late_finish = latest_finish;
                    project.tasks[i].late_start = latest_start;
                    changed = true;
                }
            }

            if !changed {
                break;
            }
        }

        // Calculate float and mark critical path
        for task in &mut project.tasks {
            if task.is_summary {
                continue;
            }
            let float = if task.early_start == task.late_start {
                0.0
            } else if task.early_start < task.late_start {
                (calendar.working_days_between(task.early_start, task.late_start) - 1.0).max(0.0)
            } else {
                0.0
            };
            task.total_float_days = float;
            task.is_critical = task.total_float_days <= 0.0;
        }
    }

    /// Roll up summary task start, finish, duration, percent, and critical status from children
    fn update_summary_rollups(project: &mut Project) {
        let calendar = &project.calendar;

        for i in 0..project.tasks.len() {
            if !project.tasks[i].is_summary {
                continue;
            }

            let summary_level = project.tasks[i].outline_level;
            let mut min_start: Option<NaiveDate> = None;
            let mut max_finish: Option<NaiveDate> = None;
            let mut total_duration = 0.0;
            let mut weighted_percent = 0.0;
            let mut any_critical = false;

            // Collect direct and indirect subtasks until next task of same or higher level
            for j in (i + 1)..project.tasks.len() {
                if project.tasks[j].outline_level <= summary_level {
                    break;
                }

                let sub = &project.tasks[j];
                min_start = Some(min_start.map_or(sub.start_date, |s| s.min(sub.start_date)));
                max_finish = Some(max_finish.map_or(sub.finish_date, |f| f.max(sub.finish_date)));

                if !sub.is_summary {
                    let d = sub.duration_days.max(1.0);
                    total_duration += d;
                    weighted_percent += sub.percent_complete * d;
                    if sub.is_critical {
                        any_critical = true;
                    }
                }
            }

            if let (Some(s), Some(f)) = (min_start, max_finish) {
                project.tasks[i].start_date = s;
                project.tasks[i].early_start = s;
                project.tasks[i].late_start = s;
                project.tasks[i].finish_date = f;
                project.tasks[i].early_finish = f;
                project.tasks[i].late_finish = f;
                project.tasks[i].duration_days = calendar.working_days_between(s, f);
                project.tasks[i].is_critical = any_critical;
                project.tasks[i].total_float_days = 0.0;
                project.tasks[i].percent_complete = if total_duration > 0.0 {
                    (weighted_percent / total_duration).clamp(0.0, 100.0)
                } else {
                    0.0
                };
            }
        }
    }
}
