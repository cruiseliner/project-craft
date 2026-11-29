use crate::model::{Project, ResourceType};
use eframe::egui::{self, Color32, Ui};
use std::collections::HashMap;

#[derive(Default)]
pub struct ResourceUsageView {
    pub filter_query: String,
    pub only_overallocated: bool,
}

impl ResourceUsageView {
    pub fn ui(&mut self, ui: &mut Ui, project: &mut Project, is_dark_mode: bool) {
        let (card_bg, text_color, highlight_color, border_color) = if is_dark_mode {
            (
                Color32::from_rgb(26, 30, 38),
                Color32::from_rgb(220, 225, 235),
                Color32::from_rgb(45, 140, 240),
                Color32::from_rgb(42, 48, 62),
            )
        } else {
            (
                Color32::from_rgb(248, 250, 254),
                Color32::from_rgb(30, 35, 45),
                Color32::from_rgb(25, 110, 215),
                Color32::from_rgb(220, 226, 238),
            )
        };

        // Header and Filter Controls
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("👥 Resource Usage & Allocation (Team Planner)").strong().size(16.0));
            ui.separator();
            ui.add(egui::TextEdit::singleline(&mut self.filter_query).hint_text("🔍 Filter resource name...").desired_width(180.0));
            ui.checkbox(&mut self.only_overallocated, "⚠️ Only Overallocated Resources");
        });

        ui.add_space(6.0);

        // Precompute allocations and overallocations for each resource
        // A resource is overallocated if on any working date, they are assigned to 2 or more active concurrent tasks
        // whose total units exceed resource.max_units (e.g. 1.0 = 100%)
        let mut res_tasks: HashMap<String, Vec<&crate::model::Task>> = HashMap::new();
        for task in &project.tasks {
            if task.is_summary {
                continue;
            }
            for res_name in &task.assigned_resources {
                res_tasks.entry(res_name.clone()).or_default().push(task);
            }
        }

        // Summary Counters
        let total_resources = project.resources.len();
        let mut overallocated_count = 0;
        for res in &project.resources {
            if let Some(tasks) = res_tasks.get(&res.name) {
                if has_overlap(tasks, res.max_units) {
                    overallocated_count += 1;
                }
            }
        }

        ui.horizontal(|ui| {
            egui::Frame::none().fill(card_bg).rounding(4.0).inner_margin(8.0).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Total Resources:");
                    ui.label(egui::RichText::new(format!("{}", total_resources)).strong().color(highlight_color));
                });
            });

            egui::Frame::none().fill(card_bg).rounding(4.0).inner_margin(8.0).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Status:");
                    if overallocated_count > 0 {
                        ui.label(egui::RichText::new(format!("⚠️ {} Overallocated", overallocated_count)).strong().color(Color32::from_rgb(235, 65, 75)));
                    } else {
                        ui.label(egui::RichText::new("✅ All Resources Balanced").strong().color(Color32::from_rgb(30, 200, 120)));
                    }
                });
            });
        });

        ui.add_space(6.0);
        ui.separator();

        // Scrollable List of Resource Usage Cards
        egui::ScrollArea::vertical()
            .id_source("resource_usage_scroll")
            .show(ui, |ui| {
                for resource in &project.resources {
                    if !self.filter_query.is_empty() && !resource.name.to_lowercase().contains(&self.filter_query.to_lowercase()) {
                        continue;
                    }

                    // Look up tasks assigned to this resource (matching full name or partial name)
                    let matched_tasks: Vec<&crate::model::Task> = project
                        .tasks
                        .iter()
                        .filter(|t| !t.is_summary && t.assigned_resources.iter().any(|r| {
                            r.eq_ignore_ascii_case(&resource.name) || resource.name.starts_with(r) || r.starts_with(&resource.name)
                        }))
                        .collect();

                    let is_overallocated = has_overlap(&matched_tasks, resource.max_units);

                    if self.only_overallocated && !is_overallocated {
                        continue;
                    }

                    let total_assigned_work: f32 = matched_tasks.iter().map(|t| {
                        let res_count = t.assigned_resources.len().max(1) as f32;
                        t.work_hours / res_count
                    }).sum();

                    let total_cost = total_assigned_work * resource.standard_rate;

                    // Resource Card
                    egui::Frame::none()
                        .fill(card_bg)
                        .stroke(eframe::egui::Stroke::new(1.0_f32, border_color))
                        .rounding(6.0)
                        .inner_margin(10.0)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let type_badge = match resource.res_type {
                                    ResourceType::Work => "💼 Work",
                                    ResourceType::Material => "📦 Material",
                                    ResourceType::Cost => "💵 Cost",
                                };
                                ui.label(egui::RichText::new(&resource.name).strong().size(14.0).color(text_color));
                                ui.label(egui::RichText::new(type_badge).size(11.0).color(Color32::GRAY));
                                ui.label(format!("Max: {:.0}%", resource.max_units * 100.0));
                                ui.label(format!("Rate: ${:.0}/hr", resource.standard_rate));
                                ui.label(format!("Overtime: ${:.0}/hr", resource.overtime_rate));

                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if is_overallocated {
                                        ui.label(egui::RichText::new("⚠️ OVERALLOCATED").strong().color(Color32::from_rgb(235, 65, 75)));
                                    } else {
                                        ui.label(egui::RichText::new("✅ Balanced").color(Color32::from_rgb(30, 200, 120)));
                                    }
                                    ui.label(format!("Total: {:.0} hrs (${:.0})", total_assigned_work, total_cost));
                                });
                            });

                            ui.add_space(4.0);

                            if matched_tasks.is_empty() {
                                ui.label(egui::RichText::new("No tasks assigned to this resource yet.").italics().color(Color32::GRAY));
                            } else {
                                // Table of assigned tasks
                                ui.horizontal(|ui| {
                                    ui.add_sized([40.0, 18.0], egui::Label::new(egui::RichText::new("ID").strong().size(11.0)));
                                    ui.add_sized([220.0, 18.0], egui::Label::new(egui::RichText::new("Assigned Task").strong().size(11.0)));
                                    ui.add_sized([75.0, 18.0], egui::Label::new(egui::RichText::new("Start").strong().size(11.0)));
                                    ui.add_sized([75.0, 18.0], egui::Label::new(egui::RichText::new("Finish").strong().size(11.0)));
                                    ui.add_sized([60.0, 18.0], egui::Label::new(egui::RichText::new("Duration").strong().size(11.0)));
                                    ui.add_sized([65.0, 18.0], egui::Label::new(egui::RichText::new("Work").strong().size(11.0)));
                                    ui.add_sized([60.0, 18.0], egui::Label::new(egui::RichText::new("% Done").strong().size(11.0)));
                                    ui.add_sized([70.0, 18.0], egui::Label::new(egui::RichText::new("Cost").strong().size(11.0)));
                                });

                                for t in &matched_tasks {
                                    let res_count = t.assigned_resources.len().max(1) as f32;
                                    let task_work = t.work_hours / res_count;
                                    let task_cost = task_work * resource.standard_rate;

                                    ui.horizontal(|ui| {
                                        ui.add_sized([40.0, 18.0], egui::Label::new(format!("{}", t.id)));
                                        ui.add_sized([220.0, 18.0], egui::Label::new(egui::RichText::new(&t.name).size(11.0)).truncate());
                                        ui.add_sized([75.0, 18.0], egui::Label::new(t.start_date.format("%Y-%m-%d").to_string()));
                                        ui.add_sized([75.0, 18.0], egui::Label::new(t.finish_date.format("%Y-%m-%d").to_string()));
                                        ui.add_sized([60.0, 18.0], egui::Label::new(format!("{:.1}d", t.duration_days)));
                                        ui.add_sized([65.0, 18.0], egui::Label::new(format!("{:.0}h", task_work)));
                                        ui.add_sized([60.0, 18.0], egui::Label::new(format!("{:.0}%", t.percent_complete)));
                                        ui.add_sized([70.0, 18.0], egui::Label::new(format!("${:.0}", task_cost)));
                                    });
                                }
                            }
                        });
                    ui.add_space(6.0);
                }
            });
    }
}

/// Helper to detect if tasks overlap in date range causing allocation > max_units
fn has_overlap(tasks: &[&crate::model::Task], max_units: f32) -> bool {
    if tasks.len() < 2 {
        return false;
    }
    // Check pairwise overlap
    for i in 0..tasks.len() {
        for j in (i + 1)..tasks.len() {
            let t1 = tasks[i];
            let t2 = tasks[j];
            // Check if intervals [start, finish] overlap
            if t1.start_date <= t2.finish_date && t2.start_date <= t1.finish_date {
                // If 2 tasks overlap and standard max_units is <= 1.0, that is an overallocation!
                if max_units <= 1.0 {
                    return true;
                }
            }
        }
    }
    false
}
