#![allow(dead_code)]
use chrono::{Datelike, NaiveDate, Weekday};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DependencyType {
    FinishToStart, // FS: Predecessor finish -> Successor start
    StartToStart,   // SS: Predecessor start -> Successor start
    FinishToFinish, // FF: Predecessor finish -> Successor finish
    StartToFinish,  // SF: Predecessor start -> Successor finish
}

impl DependencyType {
    pub fn code(&self) -> &'static str {
        match self {
            Self::FinishToStart => "FS",
            Self::StartToStart => "SS",
            Self::FinishToFinish => "FF",
            Self::StartToFinish => "SF",
        }
    }

    pub fn from_code(code: &str) -> Self {
        match code.trim().to_uppercase().as_str() {
            "SS" => Self::StartToStart,
            "FF" => Self::FinishToFinish,
            "SF" => Self::StartToFinish,
            _ => Self::FinishToStart,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Dependency {
    pub predecessor_id: u32,
    pub dep_type: DependencyType,
    pub lag_days: f32,
}

impl Dependency {
    pub fn new(predecessor_id: u32) -> Self {
        Self {
            predecessor_id,
            dep_type: DependencyType::FinishToStart,
            lag_days: 0.0,
        }
    }

    pub fn to_display_string(&self) -> String {
        let lag_str = if self.lag_days > 0.0 {
            format!("+{}d", self.lag_days)
        } else if self.lag_days < 0.0 {
            format!("{}d", self.lag_days)
        } else {
            String::new()
        };

        if self.dep_type == DependencyType::FinishToStart && self.lag_days == 0.0 {
            format!("{}", self.predecessor_id)
        } else {
            format!("{}{}{}", self.predecessor_id, self.dep_type.code(), lag_str)
        }
    }

    pub fn parse_multiple(input: &str) -> Vec<Self> {
        let mut deps = Vec::new();
        for part in input.split(|c| c == ',' || c == ';') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            if let Some(dep) = Self::parse_one(part) {
                deps.push(dep);
            }
        }
        deps
    }

    pub fn parse_one(text: &str) -> Option<Self> {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }

        let mut id_digits = String::new();
        let mut rest = "";
        for (i, c) in text.char_indices() {
            if c.is_ascii_digit() {
                id_digits.push(c);
            } else {
                rest = &text[i..];
                break;
            }
        }

        let id = id_digits.parse::<u32>().ok()?;
        let rest = rest.trim();
        if rest.is_empty() {
            return Some(Self::new(id));
        }

        let mut dep_type = DependencyType::FinishToStart;
        let mut lag_str = rest;

        if rest.to_uppercase().starts_with("FS") {
            dep_type = DependencyType::FinishToStart;
            lag_str = &rest[2..];
        } else if rest.to_uppercase().starts_with("SS") {
            dep_type = DependencyType::StartToStart;
            lag_str = &rest[2..];
        } else if rest.to_uppercase().starts_with("FF") {
            dep_type = DependencyType::FinishToFinish;
            lag_str = &rest[2..];
        } else if rest.to_uppercase().starts_with("SF") {
            dep_type = DependencyType::StartToFinish;
            lag_str = &rest[2..];
        }

        let lag_str = lag_str.trim().trim_end_matches(|c| c == 'd' || c == 'D' || c == 'h' || c == 'H');
        let lag_days = lag_str.parse::<f32>().unwrap_or(0.0);

        Some(Self {
            predecessor_id: id,
            dep_type,
            lag_days,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Task {
    pub id: u32,
    pub uid: u32,
    pub wbs: String,
    pub name: String,
    pub duration_days: f32,
    pub start_date: NaiveDate,
    pub finish_date: NaiveDate,
    pub early_start: NaiveDate,
    pub early_finish: NaiveDate,
    pub late_start: NaiveDate,
    pub late_finish: NaiveDate,
    pub total_float_days: f32,
    pub is_critical: bool,
    pub is_milestone: bool,
    pub is_summary: bool,
    pub outline_level: u32,
    pub percent_complete: f32,
    pub predecessors: Vec<Dependency>,
    pub assigned_resources: Vec<String>,
    pub cost: f32,
    pub notes: String,
    pub expanded: bool,

    // MS Project Core Scheduling & Baseline extensions
    pub auto_scheduled: bool,
    pub baseline_start: Option<NaiveDate>,
    pub baseline_finish: Option<NaiveDate>,
    pub baseline_duration_days: Option<f32>,
    pub baseline_cost: Option<f32>,
    pub baseline_work_hours: Option<f32>,
    pub actual_start: Option<NaiveDate>,
    pub actual_finish: Option<NaiveDate>,
    pub actual_duration_days: Option<f32>,
    pub actual_cost: f32,
    pub work_hours: f32,
    pub selected: bool,
}

impl Task {
    pub fn new(id: u32, name: impl Into<String>, start: NaiveDate, duration_days: f32) -> Self {
        let is_milestone = duration_days == 0.0;
        Self {
            id,
            uid: id,
            wbs: format!("{}", id),
            name: name.into(),
            duration_days,
            start_date: start,
            finish_date: start,
            early_start: start,
            early_finish: start,
            late_start: start,
            late_finish: start,
            total_float_days: 0.0,
            is_critical: false,
            is_milestone,
            is_summary: false,
            outline_level: 1,
            percent_complete: 0.0,
            predecessors: Vec::new(),
            assigned_resources: Vec::new(),
            cost: 0.0,
            notes: String::new(),
            expanded: true,

            auto_scheduled: true,
            baseline_start: None,
            baseline_finish: None,
            baseline_duration_days: None,
            baseline_cost: None,
            baseline_work_hours: None,
            actual_start: None,
            actual_finish: None,
            actual_duration_days: None,
            actual_cost: 0.0,
            work_hours: duration_days * 8.0,
            selected: false,
        }
    }

    pub fn predecessors_display(&self) -> String {
        self.predecessors
            .iter()
            .map(|d| d.to_display_string())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResourceType {
    Work,
    Material,
    Cost,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Resource {
    pub id: u32,
    pub name: String,
    pub initials: String,
    pub res_type: ResourceType,
    pub max_units: f32, // 1.0 = 100%
    pub standard_rate: f32, // $/hour
    pub overtime_rate: f32, // $/hour
    pub cost_per_use: f32,
    pub group: String,
}

impl Resource {
    pub fn new(id: u32, name: impl Into<String>, rate: f32) -> Self {
        let name = name.into();
        let initials = name
            .split_whitespace()
            .filter_map(|w| w.chars().next())
            .collect::<String>()
            .to_uppercase();
        Self {
            id,
            name,
            initials,
            res_type: ResourceType::Work,
            max_units: 1.0,
            standard_rate: rate,
            overtime_rate: rate * 1.5,
            cost_per_use: 0.0,
            group: "Team".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaskBaselineData {
    pub task_id: u32,
    pub start: NaiveDate,
    pub finish: NaiveDate,
    pub duration_days: f32,
    pub cost: f32,
    pub work_hours: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BaselineSnapshot {
    pub number: u8, // 0 = Baseline, 1..=5
    pub name: String,
    pub date_saved: NaiveDate,
    pub tasks: Vec<TaskBaselineData>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CalendarException {
    pub date: NaiveDate,
    pub name: String,
    pub is_working: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectCalendar {
    pub name: String,
    pub work_days: [bool; 7], // Mon=0, Tue=1, ..., Sun=6
    pub work_hours_per_day: f32,
    pub exceptions: Vec<CalendarException>,
}

impl Default for ProjectCalendar {
    fn default() -> Self {
        Self {
            name: "Standard 5-Day".into(),
            work_days: [true, true, true, true, true, false, false], // Mon..Fri
            work_hours_per_day: 8.0,
            exceptions: Vec::new(),
        }
    }
}

impl ProjectCalendar {
    pub fn is_working_day(&self, date: NaiveDate) -> bool {
        // Check exceptions first
        for exc in &self.exceptions {
            if exc.date == date {
                return exc.is_working;
            }
        }
        let weekday_idx = match date.weekday() {
            Weekday::Mon => 0,
            Weekday::Tue => 1,
            Weekday::Wed => 2,
            Weekday::Thu => 3,
            Weekday::Fri => 4,
            Weekday::Sat => 5,
            Weekday::Sun => 6,
        };
        self.work_days[weekday_idx]
    }

    /// Add working days to start date (skipping weekends and calendar exceptions)
    /// Direct clean-room implementation of FUN_140206f60 / FUN_140207c30 logic
    pub fn add_working_days(&self, start: NaiveDate, days: f32) -> NaiveDate {
        if days <= 0.0 {
            return start;
        }

        let full_days = days.floor() as i64;
        let mut current = start;
        let mut added = 0;

        // Advance full days
        while added < full_days {
            current = current.succ_opt().unwrap_or(current);
            if self.is_working_day(current) {
                added += 1;
            }
        }

        // If fractional days remain, if ending on non-working day, advance to next working day
        while !self.is_working_day(current) {
            current = current.succ_opt().unwrap_or(current);
        }

        current
    }

    /// Subtract working days from date
    pub fn sub_working_days(&self, finish: NaiveDate, days: f32) -> NaiveDate {
        if days <= 0.0 {
            return finish;
        }

        let full_days = days.floor() as i64;
        let mut current = finish;
        let mut subtracted = 0;

        while subtracted < full_days {
            current = current.pred_opt().unwrap_or(current);
            if self.is_working_day(current) {
                subtracted += 1;
            }
        }

        while !self.is_working_day(current) {
            current = current.pred_opt().unwrap_or(current);
        }

        current
    }

    /// Count working days between two dates inclusive
    pub fn working_days_between(&self, from: NaiveDate, to: NaiveDate) -> f32 {
        if from > to {
            return -self.working_days_between(to, from);
        }
        let mut count = 0;
        let mut cur = from;
        while cur <= to {
            if self.is_working_day(cur) {
                count += 1;
            }
            cur = cur.succ_opt().unwrap_or(cur);
            if cur == from {
                break; // avoid infinite loop on overflow
            }
        }
        count as f32
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    pub manager: String,
    pub company: String,
    pub start_date: NaiveDate,
    pub calendar: ProjectCalendar,
    pub tasks: Vec<Task>,
    pub resources: Vec<Resource>,
    pub baselines: Vec<BaselineSnapshot>,
}

impl Default for Project {
    fn default() -> Self {
        Self::create_sample_software_project()
    }
}

impl Project {
    pub fn new(name: impl Into<String>, start_date: NaiveDate) -> Self {
        Self {
            name: name.into(),
            manager: "Project Lead".into(),
            company: "Engineering Org".into(),
            start_date,
            calendar: ProjectCalendar::default(),
            tasks: Vec::new(),
            resources: Vec::new(),
            baselines: Vec::new(),
        }
    }

    pub fn set_baseline(&mut self, num: u8) {
        let name = if num == 0 { "Baseline".to_string() } else { format!("Baseline {}", num) };
        let today = self.start_date;
        let mut snapshot_tasks = Vec::new();

        for t in &mut self.tasks {
            let res_count = t.assigned_resources.len().max(1) as f32;
            let work = t.duration_days * 8.0 * res_count;
            let cost = t.cost;
            if num == 0 {
                t.baseline_start = Some(t.start_date);
                t.baseline_finish = Some(t.finish_date);
                t.baseline_duration_days = Some(t.duration_days);
                t.baseline_cost = Some(cost);
                t.baseline_work_hours = Some(work);
            }
            snapshot_tasks.push(TaskBaselineData {
                task_id: t.id,
                start: t.start_date,
                finish: t.finish_date,
                duration_days: t.duration_days,
                cost,
                work_hours: work,
            });
        }

        self.baselines.retain(|b| b.number != num);
        self.baselines.push(BaselineSnapshot {
            number: num,
            name,
            date_saved: today,
            tasks: snapshot_tasks,
        });
    }

    pub fn clear_baseline(&mut self, num: u8) {
        self.baselines.retain(|b| b.number != num);
        if num == 0 {
            for t in &mut self.tasks {
                t.baseline_start = None;
                t.baseline_finish = None;
                t.baseline_duration_days = None;
                t.baseline_cost = None;
                t.baseline_work_hours = None;
            }
        }
    }

    pub fn indent_task(&mut self, task_id: u32) {
        if let Some(pos) = self.tasks.iter().position(|t| t.id == task_id) {
            if pos > 0 {
                let prev_level = self.tasks[pos - 1].outline_level;
                if self.tasks[pos].outline_level <= prev_level && self.tasks[pos].outline_level < 10 {
                    self.tasks[pos].outline_level += 1;
                }
            }
        }
    }

    pub fn outdent_task(&mut self, task_id: u32) {
        if let Some(t) = self.tasks.iter_mut().find(|t| t.id == task_id) {
            if t.outline_level > 1 {
                t.outline_level -= 1;
            }
        }
    }

    pub fn link_selected_tasks(&mut self, dep_type: DependencyType, lag_days: f32) {
        let selected_ids: Vec<u32> = self.tasks.iter().filter(|t| t.selected).map(|t| t.id).collect();
        if selected_ids.len() >= 2 {
            for i in 0..selected_ids.len() - 1 {
                let pred_id = selected_ids[i];
                let succ_id = selected_ids[i + 1];
                if let Some(succ) = self.tasks.iter_mut().find(|t| t.id == succ_id) {
                    if !succ.predecessors.iter().any(|d| d.predecessor_id == pred_id) {
                        succ.predecessors.push(Dependency {
                            predecessor_id: pred_id,
                            dep_type,
                            lag_days,
                        });
                    }
                }
            }
        }
    }

    pub fn unlink_selected_tasks(&mut self) {
        let selected_ids: Vec<u32> = self.tasks.iter().filter(|t| t.selected).map(|t| t.id).collect();
        for succ_id in &selected_ids {
            if let Some(succ) = self.tasks.iter_mut().find(|t| t.id == *succ_id) {
                succ.predecessors.retain(|d| !selected_ids.contains(&d.predecessor_id));
            }
        }
    }

    pub fn calculate_costs_and_work(&mut self) {
        let rate_map: std::collections::HashMap<String, f32> = self
            .resources
            .iter()
            .map(|r| (r.name.clone(), r.standard_rate))
            .collect();

        for t in &mut self.tasks {
            let res_count = t.assigned_resources.len().max(1) as f32;
            t.work_hours = t.duration_days * 8.0 * res_count;

            if t.assigned_resources.is_empty() {
                t.cost = t.duration_days * 8.0 * 65.0; // standard blended team rate
            } else {
                let mut total_cost = 0.0;
                let hours_per_res = t.duration_days * 8.0;
                for res_name in &t.assigned_resources {
                    // Match full name or first name
                    let rate = rate_map.iter().find_map(|(k, v)| {
                        if k.eq_ignore_ascii_case(res_name) || k.starts_with(res_name) || res_name.starts_with(k) {
                            Some(*v)
                        } else {
                            None
                        }
                    }).unwrap_or(85.0);
                    total_cost += hours_per_res * rate;
                }
                t.cost = total_cost;
            }

            if t.percent_complete > 0.0 {
                t.actual_cost = t.cost * (t.percent_complete / 100.0);
                if t.actual_start.is_none() {
                    t.actual_start = Some(t.start_date);
                }
                if t.percent_complete >= 100.0 && t.actual_finish.is_none() {
                    t.actual_finish = Some(t.finish_date);
                }
            }
        }
    }

    pub fn export_excel_csv(&self) -> String {
        let mut out = String::new();
        out.push_str("ID,WBS,Task Name,Duration (Days),Work (Hours),Start,Finish,Baseline Start,Baseline Finish,Cost,Baseline Cost,Variance ($),% Complete,Predecessors,Resource Names,Critical,Milestone\n");
        for t in &self.tasks {
            let b_start = t.baseline_start.map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or_else(|| "-".into());
            let b_finish = t.baseline_finish.map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or_else(|| "-".into());
            let b_cost = t.baseline_cost.map(|c| format!("{:.2}", c)).unwrap_or_else(|| "-".into());
            let cost_var = if let Some(bc) = t.baseline_cost {
                format!("{:.2}", t.cost - bc)
            } else {
                "0.00".into()
            };
            out.push_str(&format!(
                "{},\"{}\",\"{}\",{:.1},{:.1},{},{},{},{},{:.2},{},{},{:.0}%,\"{}\",\"{}\",{},{}\n",
                t.id,
                t.wbs,
                t.name.replace('"', "\"\""),
                t.duration_days,
                t.work_hours,
                t.start_date.format("%Y-%m-%d"),
                t.finish_date.format("%Y-%m-%d"),
                b_start,
                b_finish,
                t.cost,
                b_cost,
                cost_var,
                t.percent_complete,
                t.predecessors_display().replace('"', "\"\""),
                t.assigned_resources.join("; ").replace('"', "\"\""),
                if t.is_critical { "Yes" } else { "No" },
                if t.is_milestone { "Yes" } else { "No" },
            ));
        }
        out
    }

    pub fn find_task(&self, id: u32) -> Option<&Task> {
        self.tasks.iter().find(|t| t.id == id)
    }

    pub fn find_task_mut(&mut self, id: u32) -> Option<&mut Task> {
        self.tasks.iter_mut().find(|t| t.id == id)
    }

    pub fn next_task_id(&self) -> u32 {
        self.tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1
    }

    pub fn next_resource_id(&self) -> u32 {
        self.resources.iter().map(|r| r.id).max().unwrap_or(0) + 1
    }

    /// Sample 1: Enterprise Software Release Plan
    pub fn create_sample_software_project() -> Self {
        let start = NaiveDate::from_ymd_opt(2025, 1, 6).unwrap();
        let mut p = Self::new("Cloud Migration & API Modernization", start);

        p.resources = vec![
            Resource::new(1, "Alice Chen (Architect)", 125.0),
            Resource::new(2, "Bob Miller (Sr Backend)", 105.0),
            Resource::new(3, "Carlos Ortiz (Frontend Lead)", 95.0),
            Resource::new(4, "Dana White (DevOps / SRE)", 110.0),
            Resource::new(5, "Elena Rostova (QA Automation)", 85.0),
        ];

        let mut t1 = Task::new(1, "Project Inception & Architecture", start, 0.0);
        t1.is_summary = true;
        t1.outline_level = 1;

        let mut t2 = Task::new(2, "Stakeholder Requirements & Scope", start, 5.0);
        t2.outline_level = 2;
        t2.percent_complete = 100.0;
        t2.assigned_resources = vec!["Alice Chen".into()];

        let mut t3 = Task::new(3, "Target Cloud Architecture Blueprint", start, 7.0);
        t3.outline_level = 2;
        t3.percent_complete = 100.0;
        t3.predecessors = vec![Dependency::new(2)];
        t3.assigned_resources = vec!["Alice Chen".into(), "Dana White".into()];

        let mut t4 = Task::new(4, "Architecture Review Approval", start, 0.0);
        t4.is_milestone = true;
        t4.outline_level = 2;
        t4.percent_complete = 100.0;
        t4.predecessors = vec![Dependency::new(3)];

        let mut t5 = Task::new(5, "Infrastructure & Microservices", start, 0.0);
        t5.is_summary = true;
        t5.outline_level = 1;

        let mut t6 = Task::new(6, "Terraform VPC & Kubernetes Setup", start, 10.0);
        t6.outline_level = 2;
        t6.percent_complete = 80.0;
        t6.predecessors = vec![Dependency::new(4)];
        t6.assigned_resources = vec!["Dana White".into()];

        let mut t7 = Task::new(7, "Core Authentication & Gateway Service", start, 12.0);
        t7.outline_level = 2;
        t7.percent_complete = 60.0;
        t7.predecessors = vec![Dependency::new(4)];
        t7.assigned_resources = vec!["Bob Miller".into()];

        let mut t8 = Task::new(8, "Database Migration Pipeline", start, 8.0);
        t8.outline_level = 2;
        t8.percent_complete = 40.0;
        t8.predecessors = vec![Dependency::new(6)];
        t8.assigned_resources = vec!["Bob Miller".into(), "Alice Chen".into()];

        let mut t9 = Task::new(9, "Frontend Web Dashboard Redesign", start, 14.0);
        t9.outline_level = 2;
        t9.percent_complete = 50.0;
        t9.predecessors = vec![Dependency::new(7)];
        t9.assigned_resources = vec!["Carlos Ortiz".into()];

        let mut t10 = Task::new(10, "Integration & Performance Testing", start, 0.0);
        t10.is_summary = true;
        t10.outline_level = 1;

        let mut t11 = Task::new(11, "End-to-End Test Automation Suite", start, 8.0);
        t11.outline_level = 2;
        t11.percent_complete = 20.0;
        t11.predecessors = vec![Dependency::new(8), Dependency::new(9)];
        t11.assigned_resources = vec!["Elena Rostova".into()];

        let mut t12 = Task::new(12, "Security Audit & Pen Testing", start, 5.0);
        t12.outline_level = 2;
        t12.percent_complete = 0.0;
        t12.predecessors = vec![Dependency::new(11)];
        t12.assigned_resources = vec!["Alice Chen".into(), "Dana White".into()];

        let mut t13 = Task::new(13, "Production Cutover & Launch", start, 0.0);
        t13.is_milestone = true;
        t13.outline_level = 1;
        t13.percent_complete = 0.0;
        t13.predecessors = vec![Dependency::new(12)];

        p.tasks = vec![t1, t2, t3, t4, t5, t6, t7, t8, t9, t10, t11, t12, t13];
        p
    }

    /// Sample 2: Commercial Construction Project
    pub fn create_sample_construction_project() -> Self {
        let start = NaiveDate::from_ymd_opt(2025, 3, 3).unwrap();
        let mut p = Self::new("Commercial Office Facility Construction", start);

        p.resources = vec![
            Resource::new(1, "Structural Engineering Team", 140.0),
            Resource::new(2, "Foundation & Earthwork Crew", 90.0),
            Resource::new(3, "Electrical & MEP Contractors", 115.0),
            Resource::new(4, "Interior Finishing Craftsmen", 85.0),
        ];

        let t1 = Task::new(1, "Site Preparation & Excavation", start, 15.0);
        let mut t2 = Task::new(2, "Foundation Pouring & Curing", start, 14.0);
        t2.predecessors = vec![Dependency::new(1)];
        let mut t3 = Task::new(3, "Foundation Inspection Passed", start, 0.0);
        t3.is_milestone = true;
        t3.predecessors = vec![Dependency::new(2)];
        let mut t4 = Task::new(4, "Steel Framing & Superstructure", start, 20.0);
        t4.predecessors = vec![Dependency::new(3)];
        let mut t5 = Task::new(5, "Roofing & Exterior Envelope", start, 12.0);
        t5.predecessors = vec![Dependency::new(4)];
        let mut t6 = Task::new(6, "MEP & Electrical Rough-in", start, 16.0);
        t6.predecessors = vec![Dependency::new(4)];
        let mut t7 = Task::new(7, "Interior Drywall & Finishes", start, 18.0);
        t7.predecessors = vec![Dependency::new(5), Dependency::new(6)];
        let mut t8 = Task::new(8, "Occupancy Permit & Handover", start, 0.0);
        t8.is_milestone = true;
        t8.predecessors = vec![Dependency::new(7)];

        p.tasks = vec![t1, t2, t3, t4, t5, t6, t7, t8];
        p
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn test_wbs_indent_outdent_and_outline_levels() {
        let mut project = Project::new("WBS Test", NaiveDate::from_ymd_opt(2025, 1, 1).unwrap());
        project.tasks.push(Task::new(1, "Summary Phase", project.start_date, 10.0));
        project.tasks.push(Task::new(2, "Subtask A", project.start_date, 5.0));
        project.tasks.push(Task::new(3, "Subtask B", project.start_date, 5.0));

        // Indent Subtask A and B
        project.indent_task(2);
        project.indent_task(3);
        crate::scheduling::Scheduler::recalculate(&mut project);

        assert_eq!(project.tasks[0].outline_level, 1);
        assert!(project.tasks[0].is_summary);
        assert_eq!(project.tasks[1].outline_level, 2);
        assert_eq!(project.tasks[2].outline_level, 2);
        assert_eq!(project.tasks[0].wbs, "1");
        assert_eq!(project.tasks[1].wbs, "1.1");
        assert_eq!(project.tasks[2].wbs, "1.2");

        // Outdent Subtask B
        project.outdent_task(3);
        crate::scheduling::Scheduler::recalculate(&mut project);
        assert_eq!(project.tasks[2].outline_level, 1);
        assert_eq!(project.tasks[2].wbs, "2");
    }

    #[test]
    fn test_task_linking_and_unlinking() {
        let mut project = Project::new("Link Test", NaiveDate::from_ymd_opt(2025, 1, 1).unwrap());
        let mut t1 = Task::new(1, "Task 1", project.start_date, 5.0);
        let mut t2 = Task::new(2, "Task 2", project.start_date, 5.0);
        t1.selected = true;
        t2.selected = true;
        project.tasks.push(t1);
        project.tasks.push(t2);

        // Link Finish-to-Start
        project.link_selected_tasks(DependencyType::FinishToStart, 1.0);
        assert_eq!(project.tasks[1].predecessors.len(), 1);
        assert_eq!(project.tasks[1].predecessors[0].predecessor_id, 1);
        assert_eq!(project.tasks[1].predecessors[0].lag_days, 1.0);

        // Unlink
        project.unlink_selected_tasks();
        assert!(project.tasks[1].predecessors.is_empty());
    }

    #[test]
    fn test_baseline_and_excel_export() {
        let mut project = Project::create_sample_software_project();
        crate::scheduling::Scheduler::recalculate(&mut project);

        // Set Baseline 0
        project.set_baseline(0);
        assert!(project.tasks[0].baseline_start.is_some());
        assert!(project.tasks[0].baseline_finish.is_some());
        assert_eq!(project.tasks[0].baseline_start, Some(project.tasks[0].start_date));

        // Export to Excel CSV
        let csv = project.export_excel_csv();
        assert!(csv.contains("ID,WBS,Task Name,Duration (Days),Work (Hours)"));
        assert!(csv.contains("Project Inception & Architecture"));
        assert!(csv.contains("Baseline Start"));

        // Clear baseline
        project.clear_baseline(0);
        assert!(project.tasks[0].baseline_start.is_none());
    }
}

