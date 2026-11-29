use crate::model::Project;
use eframe::egui::{self, Color32, Pos2, Stroke, Ui, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportType {
    Burndown,
    CostOverview,
    ResourceOverview,
    Milestones,
    ExcelExport,
}

pub struct ReportsView {
    pub selected_report: ReportType,
    pub export_status: Option<String>,
}

impl Default for ReportsView {
    fn default() -> Self {
        Self {
            selected_report: ReportType::Burndown,
            export_status: None,
        }
    }
}

impl ReportsView {
    pub fn ui(&mut self, ui: &mut Ui, project: &mut Project, is_dark_mode: bool) {
        let (card_bg, text_color, highlight_color, border_color) = if is_dark_mode {
            (
                Color32::from_rgb(26, 30, 38),
                Color32::from_rgb(225, 230, 240),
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

        // Report Selector Ribbon
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("📈 Built-in Project Reports").strong().size(16.0));
            ui.separator();
            ui.selectable_value(&mut self.selected_report, ReportType::Burndown, "🔥 Burndown");
            ui.selectable_value(&mut self.selected_report, ReportType::CostOverview, "💰 Cost Overview");
            ui.selectable_value(&mut self.selected_report, ReportType::ResourceOverview, "👥 Resource Overview");
            ui.selectable_value(&mut self.selected_report, ReportType::Milestones, "🏁 Milestone Report");
            ui.selectable_value(&mut self.selected_report, ReportType::ExcelExport, "📊 Export to Excel (CSV)");
        });

        ui.add_space(8.0);
        ui.separator();

        match self.selected_report {
            ReportType::Burndown => self.show_burndown(ui, project, is_dark_mode, card_bg, text_color, highlight_color),
            ReportType::CostOverview => self.show_cost_overview(ui, project, is_dark_mode, card_bg, text_color, highlight_color, border_color),
            ReportType::ResourceOverview => self.show_resource_overview(ui, project, is_dark_mode, card_bg, text_color, highlight_color, border_color),
            ReportType::Milestones => self.show_milestones(ui, project, is_dark_mode, card_bg, text_color, border_color),
            ReportType::ExcelExport => self.show_excel_export(ui, project, is_dark_mode, card_bg, border_color),
        }
    }

    fn show_burndown(
        &mut self,
        ui: &mut Ui,
        project: &Project,
        is_dark_mode: bool,
        card_bg: Color32,
        _text_color: Color32,
        highlight_color: Color32,
    ) {
        let total_work: f32 = project.tasks.iter().filter(|t| !t.is_summary).map(|t| t.work_hours).sum();
        let actual_work: f32 = project.tasks.iter().filter(|t| !t.is_summary).map(|t| t.work_hours * (t.percent_complete / 100.0)).sum();
        let remaining_work = (total_work - actual_work).max(0.0);
        let percent_complete = if total_work > 0.0 { (actual_work / total_work) * 100.0 } else { 0.0 };

        ui.horizontal(|ui| {
            egui::Frame::none().fill(card_bg).rounding(4.0).inner_margin(8.0).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Total Work").size(11.0).color(Color32::GRAY));
                    ui.label(egui::RichText::new(format!("{:.0} hrs", total_work)).strong().size(18.0).color(highlight_color));
                });
            });

            egui::Frame::none().fill(card_bg).rounding(4.0).inner_margin(8.0).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Actual Work Done").size(11.0).color(Color32::GRAY));
                    ui.label(egui::RichText::new(format!("{:.0} hrs ({:.0}%)", actual_work, percent_complete)).strong().size(18.0).color(Color32::from_rgb(30, 200, 120)));
                });
            });

            egui::Frame::none().fill(card_bg).rounding(4.0).inner_margin(8.0).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Remaining Work").size(11.0).color(Color32::GRAY));
                    ui.label(egui::RichText::new(format!("{:.0} hrs", remaining_work)).strong().size(18.0).color(Color32::from_rgb(240, 160, 40)));
                });
            });
        });

        ui.add_space(10.0);
        ui.label(egui::RichText::new("Work Burndown Curve (Planned vs. Actual Remaining Work)").strong().size(14.0));

        // Render graphical burndown canvas
        let (response, painter) = ui.allocate_painter(Vec2::new(ui.available_width().max(500.0), 240.0), egui::Sense::hover());
        let rect = response.rect;

        painter.rect_filled(
            rect,
            4.0,
            if is_dark_mode { Color32::from_rgb(20, 23, 29) } else { Color32::from_rgb(245, 248, 252) },
        );

        let pad_x = 50.0;
        let pad_y = 30.0;
        let plot_w = rect.width() - pad_x * 2.0;
        let plot_h = rect.height() - pad_y * 2.0;

        let origin = Pos2::new(rect.min.x + pad_x, rect.max.y - pad_y);

        // Grid lines
        let grid_c = if is_dark_mode { Color32::from_rgb(38, 42, 54) } else { Color32::from_rgb(225, 230, 240) };
        for i in 0..=4 {
            let y = origin.y - (i as f32 / 4.0) * plot_h;
            painter.line_segment([Pos2::new(origin.x, y), Pos2::new(origin.x + plot_w, y)], Stroke::new(1.0_f32, grid_c));
            let val = (total_work / 4.0) * (i as f32);
            painter.text(
                Pos2::new(origin.x - 6.0, y),
                egui::Align2::RIGHT_CENTER,
                format!("{:.0}h", val),
                egui::FontId::proportional(10.0),
                Color32::GRAY,
            );
        }

        // Ideal Burndown Line (top-left to bottom-right)
        let ideal_start = Pos2::new(origin.x, origin.y - plot_h);
        let ideal_end = Pos2::new(origin.x + plot_w, origin.y);
        painter.line_segment(
            [ideal_start, ideal_end],
            Stroke::new(2.0_f32, Color32::from_rgb(140, 145, 158)),
        );

        // Actual Remaining Work Line (stepped down to current percent complete)
        let cur_x = origin.x + plot_w * (percent_complete / 100.0).clamp(0.0, 1.0);
        let cur_y = origin.y - (remaining_work / total_work.max(1.0)) * plot_h;

        // Current progress segment
        painter.line_segment(
            [ideal_start, Pos2::new(cur_x, cur_y)],
            Stroke::new(3.0_f32, Color32::from_rgb(240, 140, 30)),
        );

        // Marker dot
        painter.circle_filled(Pos2::new(cur_x, cur_y), 5.0, Color32::from_rgb(240, 140, 30));

        // Legend
        painter.text(
            Pos2::new(origin.x + 10.0, rect.min.y + 10.0),
            egui::Align2::LEFT_TOP,
            "■ Ideal Burndown (Planned)",
            egui::FontId::proportional(11.0),
            Color32::from_rgb(140, 145, 158),
        );
        painter.text(
            Pos2::new(origin.x + 180.0, rect.min.y + 10.0),
            egui::Align2::LEFT_TOP,
            "■ Actual Remaining Work",
            egui::FontId::proportional(11.0),
            Color32::from_rgb(240, 140, 30),
        );
    }

    fn show_cost_overview(
        &mut self,
        ui: &mut Ui,
        project: &Project,
        _is_dark_mode: bool,
        card_bg: Color32,
        _text_color: Color32,
        highlight_color: Color32,
        _border_color: Color32,
    ) {
        let total_cost: f32 = project.tasks.iter().filter(|t| !t.is_summary).map(|t| t.cost).sum();
        let baseline_cost: f32 = project.tasks.iter().filter(|t| !t.is_summary).map(|t| t.baseline_cost.unwrap_or(t.cost)).sum();
        let actual_cost: f32 = project.tasks.iter().filter(|t| !t.is_summary).map(|t| t.actual_cost).sum();
        let cost_variance = total_cost - baseline_cost;
        let cpi = if actual_cost > 0.0 {
            // Earned Value = % complete * baseline cost
            let earned_val: f32 = project.tasks.iter().filter(|t| !t.is_summary).map(|t| (t.percent_complete / 100.0) * t.baseline_cost.unwrap_or(t.cost)).sum();
            earned_val / actual_cost
        } else {
            1.0
        };

        ui.horizontal(|ui| {
            egui::Frame::none().fill(card_bg).rounding(4.0).inner_margin(8.0).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Planned / Current Cost").size(11.0).color(Color32::GRAY));
                    ui.label(egui::RichText::new(format!("${:.0}", total_cost)).strong().size(18.0).color(highlight_color));
                });
            });

            egui::Frame::none().fill(card_bg).rounding(4.0).inner_margin(8.0).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Baseline Cost").size(11.0).color(Color32::GRAY));
                    ui.label(egui::RichText::new(format!("${:.0}", baseline_cost)).strong().size(18.0).color(Color32::from_rgb(140, 145, 158)));
                });
            });

            egui::Frame::none().fill(card_bg).rounding(4.0).inner_margin(8.0).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Actual Cost to Date").size(11.0).color(Color32::GRAY));
                    ui.label(egui::RichText::new(format!("${:.0}", actual_cost)).strong().size(18.0).color(Color32::from_rgb(30, 200, 120)));
                });
            });

            egui::Frame::none().fill(card_bg).rounding(4.0).inner_margin(8.0).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Cost Variance (CV)").size(11.0).color(Color32::GRAY));
                    let v_color = if cost_variance > 0.0 {
                        Color32::from_rgb(235, 65, 75)
                    } else if cost_variance < 0.0 {
                        Color32::from_rgb(30, 200, 120)
                    } else {
                        Color32::GRAY
                    };
                    ui.label(egui::RichText::new(format!("${:+.0}", cost_variance)).strong().size(18.0).color(v_color));
                });
            });

            egui::Frame::none().fill(card_bg).rounding(4.0).inner_margin(8.0).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("CPI (Cost Performance)").size(11.0).color(Color32::GRAY));
                    let cpi_color = if cpi >= 1.0 { Color32::from_rgb(30, 200, 120) } else { Color32::from_rgb(235, 65, 75) };
                    ui.label(egui::RichText::new(format!("{:.2}", cpi)).strong().size(18.0).color(cpi_color));
                });
            });
        });

        ui.add_space(10.0);
        ui.label(egui::RichText::new("Cost Breakdown by Project Phase / Task").strong().size(14.0));

        egui::ScrollArea::vertical().id_source("cost_table_scroll").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add_sized([50.0, 22.0], egui::Label::new(egui::RichText::new("WBS").strong().size(12.0)));
                ui.add_sized([240.0, 22.0], egui::Label::new(egui::RichText::new("Task / Phase").strong().size(12.0)));
                ui.add_sized([90.0, 22.0], egui::Label::new(egui::RichText::new("Cost").strong().size(12.0)));
                ui.add_sized([90.0, 22.0], egui::Label::new(egui::RichText::new("Baseline Cost").strong().size(12.0)));
                ui.add_sized([90.0, 22.0], egui::Label::new(egui::RichText::new("Actual Cost").strong().size(12.0)));
                ui.add_sized([90.0, 22.0], egui::Label::new(egui::RichText::new("Variance").strong().size(12.0)));
                ui.add_sized([70.0, 22.0], egui::Label::new(egui::RichText::new("% Done").strong().size(12.0)));
            });
            ui.separator();

            for t in &project.tasks {
                let b_cost = t.baseline_cost.unwrap_or(t.cost);
                let var = t.cost - b_cost;
                let indent = (t.outline_level.saturating_sub(1) as f32) * 12.0;

                ui.horizontal(|ui| {
                    ui.add_sized([50.0, 20.0], egui::Label::new(egui::RichText::new(&t.wbs).size(11.0)));
                    ui.horizontal(|ui| {
                        ui.add_space(indent);
                        let name_rich = if t.is_summary {
                            egui::RichText::new(&t.name).strong().size(12.0)
                        } else {
                            egui::RichText::new(&t.name).size(12.0)
                        };
                        ui.add_sized([240.0 - indent, 20.0], egui::Label::new(name_rich).truncate());
                    });
                    ui.add_sized([90.0, 20.0], egui::Label::new(format!("${:.0}", t.cost)));
                    ui.add_sized([90.0, 20.0], egui::Label::new(format!("${:.0}", b_cost)));
                    ui.add_sized([90.0, 20.0], egui::Label::new(format!("${:.0}", t.actual_cost)));
                    let v_color = if var > 0.0 {
                        Color32::from_rgb(235, 65, 75)
                    } else if var < 0.0 {
                        Color32::from_rgb(30, 200, 120)
                    } else {
                        Color32::GRAY
                    };
                    ui.add_sized([90.0, 20.0], egui::Label::new(egui::RichText::new(format!("${:+.0}", var)).color(v_color)));
                    ui.add_sized([70.0, 20.0], egui::Label::new(format!("{:.0}%", t.percent_complete)));
                });
            }
        });
    }

    fn show_resource_overview(
        &mut self,
        ui: &mut Ui,
        project: &Project,
        _is_dark_mode: bool,
        card_bg: Color32,
        text_color: Color32,
        highlight_color: Color32,
        _border_color: Color32,
    ) {
        ui.label(egui::RichText::new("Resource Workload & Labor Cost Distribution").strong().size(14.0));
        ui.add_space(6.0);

        egui::ScrollArea::vertical().id_source("resource_overview_scroll").show(ui, |ui| {
            for res in &project.resources {
                let assigned_tasks: Vec<&crate::model::Task> = project
                    .tasks
                    .iter()
                    .filter(|t| !t.is_summary && t.assigned_resources.iter().any(|r| {
                        r.eq_ignore_ascii_case(&res.name) || res.name.starts_with(r) || r.starts_with(&res.name)
                    }))
                    .collect();

                let total_work: f32 = assigned_tasks.iter().map(|t| {
                    let c = t.assigned_resources.len().max(1) as f32;
                    t.work_hours / c
                }).sum();

                let total_cost = total_work * res.standard_rate;

                egui::Frame::none().fill(card_bg).rounding(4.0).inner_margin(8.0).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(&res.name).strong().size(13.0).color(text_color));
                        ui.label(format!("({:?})", res.res_type));
                        ui.label(format!("Max: {:.0}%", res.max_units * 100.0));
                        ui.label(format!("Rate: ${:.0}/hr", res.standard_rate));

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(egui::RichText::new(format!("${:.0}", total_cost)).strong().color(highlight_color));
                            ui.label(format!("Work: {:.0} hrs | Tasks: {}", total_work, assigned_tasks.len()));
                        });
                    });
                });
                ui.add_space(4.0);
            }
        });
    }

    fn show_milestones(
        &mut self,
        ui: &mut Ui,
        project: &Project,
        _is_dark_mode: bool,
        _card_bg: Color32,
        _text_color: Color32,
        _border_color: Color32,
    ) {
        ui.label(egui::RichText::new("🏁 Project Milestones & Critical Deadlines").strong().size(14.0));
        ui.add_space(6.0);

        let milestones: Vec<&crate::model::Task> = project.tasks.iter().filter(|t| t.is_milestone).collect();

        if milestones.is_empty() {
            ui.label("No milestones identified. Tasks with duration 0 are treated as milestones in Microsoft Project.");
            return;
        }

        egui::ScrollArea::vertical().id_source("milestones_scroll").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add_sized([50.0, 22.0], egui::Label::new(egui::RichText::new("WBS").strong().size(12.0)));
                ui.add_sized([260.0, 22.0], egui::Label::new(egui::RichText::new("Milestone Name").strong().size(12.0)));
                ui.add_sized([90.0, 22.0], egui::Label::new(egui::RichText::new("Target Date").strong().size(12.0)));
                ui.add_sized([90.0, 22.0], egui::Label::new(egui::RichText::new("Baseline Date").strong().size(12.0)));
                ui.add_sized([80.0, 22.0], egui::Label::new(egui::RichText::new("Variance").strong().size(12.0)));
                ui.add_sized([90.0, 22.0], egui::Label::new(egui::RichText::new("Status").strong().size(12.0)));
            });
            ui.separator();

            for m in milestones {
                let b_finish = m.baseline_finish.map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or_else(|| "-".into());
                let variance_days = if let Some(bf) = m.baseline_finish {
                    (m.finish_date - bf).num_days()
                } else {
                    0
                };

                let (status_text, status_color) = if m.percent_complete >= 100.0 {
                    ("✅ Achieved", Color32::from_rgb(30, 200, 120))
                } else if variance_days > 0 {
                    ("⚠️ Slip / Delayed", Color32::from_rgb(235, 65, 75))
                } else {
                    ("⏳ In Progress", Color32::from_rgb(45, 140, 240))
                };

                ui.horizontal(|ui| {
                    ui.add_sized([50.0, 22.0], egui::Label::new(egui::RichText::new(&m.wbs).size(11.0)));
                    ui.add_sized([260.0, 22.0], egui::Label::new(egui::RichText::new(format!("🏁 {}", m.name)).strong().size(12.0)));
                    ui.add_sized([90.0, 22.0], egui::Label::new(m.finish_date.format("%Y-%m-%d").to_string()));
                    ui.add_sized([90.0, 22.0], egui::Label::new(b_finish));
                    ui.add_sized([80.0, 22.0], egui::Label::new(format!("{:+}d", variance_days)));
                    ui.add_sized([90.0, 22.0], egui::Label::new(egui::RichText::new(status_text).strong().size(11.0).color(status_color)));
                });
            }
        });
    }

    fn show_excel_export(
        &mut self,
        ui: &mut Ui,
        project: &Project,
        _is_dark_mode: bool,
        card_bg: Color32,
        _border_color: Color32,
    ) {
        ui.label(egui::RichText::new("📊 Export Project to Excel (CSV)").strong().size(14.0));
        ui.label("Export the complete project schedule, WBS, baselines, costs, and resource allocations in standard CSV format directly openable in Microsoft Excel.");

        ui.add_space(8.0);

        let csv_data = project.export_excel_csv();

        ui.horizontal(|ui| {
            if ui.button(egui::RichText::new("📋 Copy CSV to Clipboard").strong()).clicked() {
                ui.output_mut(|o| o.copied_text = csv_data.clone());
                self.export_status = Some("CSV copied to clipboard successfully!".into());
            }

            if ui.button(egui::RichText::new("💾 Save project_export.csv").strong()).clicked() {
                if let Ok(mut f) = std::fs::File::create("project_export.csv") {
                    use std::io::Write;
                    let _ = f.write_all(csv_data.as_bytes());
                    self.export_status = Some("Saved project_export.csv successfully in current folder!".into());
                } else {
                    self.export_status = Some("Failed to write project_export.csv".into());
                }
            }
        });

        if let Some(msg) = &self.export_status {
            ui.add_space(4.0);
            ui.label(egui::RichText::new(msg).strong().color(Color32::from_rgb(30, 200, 120)));
        }

        ui.add_space(8.0);
        ui.label("CSV Data Preview:");

        egui::Frame::none().fill(card_bg).rounding(4.0).inner_margin(8.0).show(ui, |ui| {
            egui::ScrollArea::both().id_source("csv_preview_scroll").max_height(350.0).show(ui, |ui| {
                ui.monospace(&csv_data);
            });
        });
    }
}
