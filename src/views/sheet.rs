use crate::model::{Dependency, Project, Task};
use crate::scheduling::Scheduler;
use eframe::egui::{self, Color32, Ui};

pub struct SheetView {
    pub selected_index: Option<usize>,
    pub filter_critical_only: bool,
    pub search_query: String,
}

impl Default for SheetView {
    fn default() -> Self {
        Self {
            selected_index: None,
            filter_critical_only: false,
            search_query: String::new(),
        }
    }
}

impl SheetView {
    pub fn ui(&mut self, ui: &mut Ui, project: &mut Project, is_dark: bool) {
        let (crit_color, _text_color) = if is_dark {
            (Color32::from_rgb(235, 65, 75), Color32::from_rgb(220, 225, 235))
        } else {
            (Color32::from_rgb(220, 45, 55), Color32::from_rgb(30, 35, 45))
        };

        // Table Action Toolbar
        ui.horizontal(|ui| {
            if ui.button("➕ Add Task").clicked() {
                let id = project.next_task_id();
                let start = project.start_date;
                let task = Task::new(id, format!("New Task {}", id), start, 5.0);
                project.tasks.push(task);
                self.selected_index = Some(project.tasks.len() - 1);
                Scheduler::recalculate(project);
            }

            if ui.button("◆ Add Milestone").clicked() {
                let id = project.next_task_id();
                let start = project.start_date;
                let mut task = Task::new(id, format!("Milestone {}", id), start, 0.0);
                task.is_milestone = true;
                project.tasks.push(task);
                self.selected_index = Some(project.tasks.len() - 1);
                Scheduler::recalculate(project);
            }

            ui.separator();

            let has_selection = self.selected_index.is_some() && self.selected_index.unwrap() < project.tasks.len();

            if ui.add_enabled(has_selection, egui::Button::new("➡ Indent")).clicked() {
                if let Some(idx) = self.selected_index {
                    if idx < project.tasks.len() {
                        project.tasks[idx].outline_level += 1;
                        Scheduler::recalculate(project);
                    }
                }
            }

            if ui.add_enabled(has_selection, egui::Button::new("⬅ Outdent")).clicked() {
                if let Some(idx) = self.selected_index {
                    if idx < project.tasks.len() && project.tasks[idx].outline_level > 1 {
                        project.tasks[idx].outline_level -= 1;
                        Scheduler::recalculate(project);
                    }
                }
            }

            if ui.add_enabled(has_selection && self.selected_index.unwrap() > 0, egui::Button::new("⬆ Move Up")).clicked() {
                if let Some(idx) = self.selected_index {
                    if idx > 0 {
                        project.tasks.swap(idx, idx - 1);
                        self.selected_index = Some(idx - 1);
                        Scheduler::recalculate(project);
                    }
                }
            }

            if ui.add_enabled(has_selection && self.selected_index.unwrap() + 1 < project.tasks.len(), egui::Button::new("⬇ Move Down")).clicked() {
                if let Some(idx) = self.selected_index {
                    if idx + 1 < project.tasks.len() {
                        project.tasks.swap(idx, idx + 1);
                        self.selected_index = Some(idx + 1);
                        Scheduler::recalculate(project);
                    }
                }
            }

            if ui.add_enabled(has_selection, egui::Button::new("🗑 Delete").fill(Color32::from_rgb(180, 40, 40))).clicked() {
                if let Some(idx) = self.selected_index {
                    if idx < project.tasks.len() {
                        let del_id = project.tasks[idx].id;
                        project.tasks.remove(idx);
                        // Clean up predecessor references
                        for t in &mut project.tasks {
                            t.predecessors.retain(|d| d.predecessor_id != del_id);
                        }
                        if idx >= project.tasks.len() {
                            self.selected_index = if project.tasks.is_empty() { None } else { Some(project.tasks.len() - 1) };
                        }
                        Scheduler::recalculate(project);
                    }
                }
            }

            ui.separator();
            if ui.button("⚡ Recalculate").clicked() {
                Scheduler::recalculate(project);
            }

            ui.separator();
            ui.checkbox(&mut self.filter_critical_only, "Critical only");
            ui.label("Filter:");
            ui.add(egui::TextEdit::singleline(&mut self.search_query).desired_width(120.0));
        });
        ui.separator();

        // Spreadsheet Grid
        egui::ScrollArea::both()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Grid::new("task_sheet_grid")
                    .striped(true)
                    .spacing([8.0, 6.0])
                    .min_col_width(30.0)
                    .show(ui, |ui| {
                        // Header row
                        ui.label(egui::RichText::new("ID").strong());
                        ui.label(egui::RichText::new("WBS").strong());
                        ui.label(egui::RichText::new("Task Name").strong());
                        ui.label(egui::RichText::new("Duration (d)").strong());
                        ui.label(egui::RichText::new("Start Date").strong());
                        ui.label(egui::RichText::new("Finish Date").strong());
                        ui.label(egui::RichText::new("Predecessors").strong());
                        ui.label(egui::RichText::new("Progress %").strong());
                        ui.label(egui::RichText::new("Critical?").strong());
                        ui.label(egui::RichText::new("Float (d)").strong());
                        ui.label(egui::RichText::new("Resources").strong());
                        ui.end_row();

                        let mut needs_recalc = false;
                        let search_lower = self.search_query.to_lowercase();

                        for idx in 0..project.tasks.len() {
                            let is_crit = project.tasks[idx].is_critical;
                            if self.filter_critical_only && !is_crit {
                                continue;
                            }
                            if !self.search_query.is_empty()
                                && !project.tasks[idx].name.to_lowercase().contains(&search_lower)
                            {
                                continue;
                            }

                            let is_selected = self.selected_index == Some(idx);
                            let t = &mut project.tasks[idx];

                            // 1. ID / Selection
                            let id_text = if is_selected {
                                egui::RichText::new(format!("▶ {}", t.id)).strong().color(Color32::from_rgb(45, 140, 240))
                            } else {
                                egui::RichText::new(format!("{}", t.id))
                            };
                            if ui.selectable_label(is_selected, id_text).clicked() {
                                self.selected_index = Some(idx);
                            }

                            // 2. WBS
                            ui.label(&t.wbs);

                            // 3. Name with indentation
                            let indent = "   ".repeat((t.outline_level.max(1) - 1) as usize);
                            let prefix = if t.is_summary {
                                "📁 "
                            } else if t.is_milestone {
                                "◆ "
                            } else {
                                "  "
                            };

                            ui.horizontal(|ui| {
                                ui.label(format!("{}{}", indent, prefix));
                                let mut name = t.name.clone();
                                let resp = ui.add(egui::TextEdit::singleline(&mut name).desired_width(220.0));
                                if resp.changed() {
                                    t.name = name;
                                }
                            });

                            // 4. Duration
                            if t.is_summary {
                                ui.label(format!("{:.1}d", t.duration_days));
                            } else {
                                let mut dur = t.duration_days;
                                let resp = ui.add(egui::DragValue::new(&mut dur).speed(0.5).range(0.0..=365.0).suffix("d"));
                                if resp.changed() {
                                    t.duration_days = dur;
                                    t.is_milestone = dur == 0.0;
                                    needs_recalc = true;
                                }
                            }

                            // 5. Start Date
                            ui.label(t.start_date.format("%Y-%m-%d").to_string());

                            // 6. Finish Date
                            ui.label(t.finish_date.format("%Y-%m-%d").to_string());

                            // 7. Predecessors
                            if t.is_summary {
                                ui.label("-");
                            } else {
                                let mut pred_str = t.predecessors_display();
                                let resp = ui.add(egui::TextEdit::singleline(&mut pred_str).desired_width(80.0));
                                if resp.lost_focus() {
                                    t.predecessors = Dependency::parse_multiple(&pred_str);
                                    needs_recalc = true;
                                }
                            }

                            // 8. Progress %
                            let mut prog = t.percent_complete;
                            if t.is_summary {
                                ui.label(format!("{:.0}%", prog));
                            } else {
                                let resp = ui.add(egui::Slider::new(&mut prog, 0.0..=100.0).show_value(true).suffix("%"));
                                if resp.changed() {
                                    t.percent_complete = prog;
                                    needs_recalc = true;
                                }
                            }

                            // 9. Critical flag
                            if t.is_critical {
                                ui.label(egui::RichText::new("YES").strong().color(crit_color));
                            } else {
                                ui.label("No");
                            }

                            // 10. Float
                            ui.label(format!("{:.0}d", t.total_float_days));

                            // 11. Assigned Resources
                            let mut res_str = t.assigned_resources.join(", ");
                            let resp = ui.add(egui::TextEdit::singleline(&mut res_str).desired_width(140.0));
                            if resp.lost_focus() {
                                t.assigned_resources = res_str
                                    .split(|c| c == ',' || c == ';')
                                    .map(|s| s.trim().to_string())
                                    .filter(|s| !s.is_empty())
                                    .collect();
                            }

                            ui.end_row();
                        }

                        if needs_recalc {
                            Scheduler::recalculate(project);
                        }
                    });
            });
    }
}
