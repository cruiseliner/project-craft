use crate::model::Project;
use eframe::egui::{self, Color32, Ui};

#[derive(Default)]
pub struct TaskUsageView {
    pub filter_query: String,
    pub show_only_incomplete: bool,
}

impl TaskUsageView {
    pub fn ui(&mut self, ui: &mut Ui, project: &mut Project, is_dark_mode: bool) {
        let (card_bg, text_color, highlight_color) = if is_dark_mode {
            (
                Color32::from_rgb(28, 32, 42),
                Color32::from_rgb(220, 225, 235),
                Color32::from_rgb(45, 140, 240),
            )
        } else {
            (
                Color32::from_rgb(245, 248, 252),
                Color32::from_rgb(35, 40, 50),
                Color32::from_rgb(30, 110, 210),
            )
        };

        // Header and Controls
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("📋 Task Usage & Detailed Work Allocation").strong().size(16.0));
            ui.separator();
            ui.add(egui::TextEdit::singleline(&mut self.filter_query).hint_text("🔍 Filter task name...").desired_width(200.0));
            ui.checkbox(&mut self.show_only_incomplete, "Only Incomplete Tasks");
        });

        ui.add_space(6.0);

        // High-level KPI Metrics Cards
        let total_work: f32 = project.tasks.iter().filter(|t| !t.is_summary).map(|t| t.work_hours).sum();
        let actual_work: f32 = project.tasks.iter().filter(|t| !t.is_summary).map(|t| t.work_hours * (t.percent_complete / 100.0)).sum();
        let remaining_work = (total_work - actual_work).max(0.0);
        let baseline_work: f32 = project.tasks.iter().filter(|t| !t.is_summary).map(|t| t.baseline_work_hours.unwrap_or(t.work_hours)).sum();
        let total_cost: f32 = project.tasks.iter().filter(|t| !t.is_summary).map(|t| t.cost).sum();
        let baseline_cost: f32 = project.tasks.iter().filter(|t| !t.is_summary).map(|t| t.baseline_cost.unwrap_or(t.cost)).sum();
        let cost_variance = total_cost - baseline_cost;

        ui.horizontal(|ui| {
            egui::Frame::none().fill(card_bg).rounding(4.0).inner_margin(8.0).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Total Work").size(11.0).color(Color32::GRAY));
                    ui.label(egui::RichText::new(format!("{:.0} hrs", total_work)).strong().size(16.0).color(highlight_color));
                });
            });

            egui::Frame::none().fill(card_bg).rounding(4.0).inner_margin(8.0).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Actual Work").size(11.0).color(Color32::GRAY));
                    ui.label(egui::RichText::new(format!("{:.0} hrs", actual_work)).strong().size(16.0).color(Color32::from_rgb(30, 200, 120)));
                });
            });

            egui::Frame::none().fill(card_bg).rounding(4.0).inner_margin(8.0).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Remaining Work").size(11.0).color(Color32::GRAY));
                    ui.label(egui::RichText::new(format!("{:.0} hrs", remaining_work)).strong().size(16.0).color(Color32::from_rgb(240, 160, 40)));
                });
            });

            egui::Frame::none().fill(card_bg).rounding(4.0).inner_margin(8.0).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Total Cost").size(11.0).color(Color32::GRAY));
                    ui.label(egui::RichText::new(format!("${:.0}", total_cost)).strong().size(16.0).color(text_color));
                });
            });

            egui::Frame::none().fill(card_bg).rounding(4.0).inner_margin(8.0).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Cost Variance").size(11.0).color(Color32::GRAY));
                    let var_color = if cost_variance > 0.0 {
                        Color32::from_rgb(235, 65, 75)
                    } else if cost_variance < 0.0 {
                        Color32::from_rgb(30, 200, 120)
                    } else {
                        Color32::GRAY
                    };
                    ui.label(egui::RichText::new(format!("${:+.0}", cost_variance)).strong().size(16.0).color(var_color));
                });
            });
        });

        ui.add_space(8.0);
        ui.separator();

        // Main Task Usage Spreadsheet Grid
        egui::ScrollArea::both()
            .id_source("task_usage_scroll")
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add_sized([50.0, 24.0], egui::Label::new(egui::RichText::new("WBS").strong().size(12.0)));
                    ui.add_sized([220.0, 24.0], egui::Label::new(egui::RichText::new("Task / Resource Name").strong().size(12.0)));
                    ui.add_sized([70.0, 24.0], egui::Label::new(egui::RichText::new("Work (hrs)").strong().size(12.0)));
                    ui.add_sized([70.0, 24.0], egui::Label::new(egui::RichText::new("Baseline").strong().size(12.0)));
                    ui.add_sized([70.0, 24.0], egui::Label::new(egui::RichText::new("Actual").strong().size(12.0)));
                    ui.add_sized([70.0, 24.0], egui::Label::new(egui::RichText::new("Remaining").strong().size(12.0)));
                    ui.add_sized([70.0, 24.0], egui::Label::new(egui::RichText::new("% Done").strong().size(12.0)));
                    ui.add_sized([80.0, 24.0], egui::Label::new(egui::RichText::new("Cost ($)").strong().size(12.0)));
                    ui.add_sized([80.0, 24.0], egui::Label::new(egui::RichText::new("Base Cost").strong().size(12.0)));
                    ui.add_sized([80.0, 24.0], egui::Label::new(egui::RichText::new("Variance").strong().size(12.0)));
                });
                ui.separator();

                for task in &project.tasks {
                    if self.show_only_incomplete && task.percent_complete >= 100.0 {
                        continue;
                    }
                    if !self.filter_query.is_empty() && !task.name.to_lowercase().contains(&self.filter_query.to_lowercase()) {
                        continue;
                    }

                    let indent = (task.outline_level.saturating_sub(1) as f32) * 14.0;
                    let actual_h = task.work_hours * (task.percent_complete / 100.0);
                    let rem_h = (task.work_hours - actual_h).max(0.0);
                    let base_h = task.baseline_work_hours.unwrap_or(task.work_hours);
                    let base_c = task.baseline_cost.unwrap_or(task.cost);
                    let var_c = task.cost - base_c;

                    ui.horizontal(|ui| {
                        ui.add_sized([50.0, 22.0], egui::Label::new(egui::RichText::new(&task.wbs).size(11.0)));
                        ui.horizontal(|ui| {
                            ui.add_space(indent);
                            let prefix = if task.is_summary { "📁 " } else if task.is_milestone { "🏁 " } else { "📋 " };
                            let name_rich = if task.is_summary {
                                egui::RichText::new(format!("{}{}", prefix, task.name)).strong().size(12.0)
                            } else {
                                egui::RichText::new(format!("{}{}", prefix, task.name)).size(12.0)
                            };
                            ui.add_sized([220.0 - indent, 22.0], egui::Label::new(name_rich).truncate());
                        });
                        ui.add_sized([70.0, 22.0], egui::Label::new(format!("{:.1}", task.work_hours)));
                        ui.add_sized([70.0, 22.0], egui::Label::new(format!("{:.1}", base_h)));
                        ui.add_sized([70.0, 22.0], egui::Label::new(format!("{:.1}", actual_h)));
                        ui.add_sized([70.0, 22.0], egui::Label::new(format!("{:.1}", rem_h)));
                        ui.add_sized([70.0, 22.0], egui::Label::new(format!("{:.0}%", task.percent_complete)));
                        ui.add_sized([80.0, 22.0], egui::Label::new(format!("${:.0}", task.cost)));
                        ui.add_sized([80.0, 22.0], egui::Label::new(format!("${:.0}", base_c)));
                        let v_color = if var_c > 0.0 {
                            Color32::from_rgb(235, 65, 75)
                        } else if var_c < 0.0 {
                            Color32::from_rgb(30, 200, 120)
                        } else {
                            Color32::GRAY
                        };
                        ui.add_sized([80.0, 22.0], egui::Label::new(egui::RichText::new(format!("${:+.0}", var_c)).color(v_color)));
                    });

                    // Breakdown by assigned resource
                    if !task.is_summary && !task.assigned_resources.is_empty() {
                        let per_res_hours = task.work_hours / (task.assigned_resources.len() as f32);
                        let per_res_cost = task.cost / (task.assigned_resources.len() as f32);

                        for res_name in &task.assigned_resources {
                            ui.horizontal(|ui| {
                                ui.add_sized([50.0, 18.0], egui::Label::new(""));
                                ui.horizontal(|ui| {
                                    ui.add_space(indent + 20.0);
                                    ui.add_sized(
                                        [200.0 - indent, 18.0],
                                        egui::Label::new(egui::RichText::new(format!("👤 {}", res_name)).size(11.0).color(Color32::GRAY)),
                                    );
                                });
                                ui.add_sized([70.0, 18.0], egui::Label::new(egui::RichText::new(format!("{:.1}", per_res_hours)).size(11.0).color(Color32::GRAY)));
                                ui.add_sized([70.0, 18.0], egui::Label::new(""));
                                ui.add_sized([70.0, 18.0], egui::Label::new(egui::RichText::new(format!("{:.1}", per_res_hours * (task.percent_complete / 100.0))).size(11.0).color(Color32::GRAY)));
                                ui.add_sized([70.0, 18.0], egui::Label::new(egui::RichText::new(format!("{:.1}", per_res_hours * ((100.0 - task.percent_complete) / 100.0))).size(11.0).color(Color32::GRAY)));
                                ui.add_sized([70.0, 18.0], egui::Label::new(""));
                                ui.add_sized([80.0, 18.0], egui::Label::new(egui::RichText::new(format!("${:.0}", per_res_cost)).size(11.0).color(Color32::GRAY)));
                                ui.add_sized([80.0, 18.0], egui::Label::new(""));
                                ui.add_sized([80.0, 18.0], egui::Label::new(""));
                            });
                        }
                    }
                }
            });
    }
}
