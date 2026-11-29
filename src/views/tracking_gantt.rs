use crate::model::Project;
use chrono::Datelike;
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Ui, Vec2};

pub struct TrackingGanttView {
    pub day_width: f32,
    pub row_height: f32,
    pub scroll_offset_x: f32,
}

impl Default for TrackingGanttView {
    fn default() -> Self {
        Self {
            day_width: 32.0,
            row_height: 38.0,
            scroll_offset_x: 0.0,
        }
    }
}

impl TrackingGanttView {
    pub fn ui(&mut self, ui: &mut Ui, project: &mut Project, is_dark_mode: bool) {
        let (bg_color, grid_color, text_color, baseline_color, current_color, critical_color, progress_color) =
            if is_dark_mode {
                (
                    Color32::from_rgb(22, 24, 30),
                    Color32::from_rgb(38, 42, 54),
                    Color32::from_rgb(230, 235, 245),
                    Color32::from_rgb(120, 125, 138), // Baseline: neutral steel gray
                    Color32::from_rgb(45, 140, 240),  // Current: blue
                    Color32::from_rgb(235, 65, 75),   // Critical: red
                    Color32::from_rgb(30, 200, 120),  // Completed: emerald green
                )
            } else {
                (
                    Color32::from_rgb(255, 255, 255),
                    Color32::from_rgb(230, 235, 242),
                    Color32::from_rgb(30, 35, 45),
                    Color32::from_rgb(140, 145, 158),
                    Color32::from_rgb(30, 120, 220),
                    Color32::from_rgb(220, 45, 55),
                    Color32::from_rgb(20, 170, 95),
                )
            };

        // Top Toolbar
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("🎯 Tracking Gantt (Baseline vs. Actual)").strong().size(16.0));
            ui.separator();

            if ui.button(egui::RichText::new("📊 Set Baseline 0").strong()).clicked() {
                project.set_baseline(0);
            }

            ui.menu_button("Set Other Baseline", |ui| {
                for i in 1..=5 {
                    if ui.button(format!("Set Baseline {}", i)).clicked() {
                        project.set_baseline(i);
                        ui.close_menu();
                    }
                }
            });

            if ui.button("🗑 Clear Baseline").clicked() {
                project.clear_baseline(0);
            }

            ui.separator();
            ui.label("Zoom:");
            if ui.selectable_label(self.day_width == 18.0, "Month").clicked() {
                self.day_width = 18.0;
            }
            if ui.selectable_label(self.day_width == 32.0, "Week").clicked() {
                self.day_width = 32.0;
            }
            if ui.selectable_label(self.day_width == 48.0, "Day").clicked() {
                self.day_width = 48.0;
            }

            // Legend
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(egui::RichText::new("■ Critical").color(critical_color));
                ui.label(egui::RichText::new("■ Scheduled").color(current_color));
                ui.label(egui::RichText::new("■ Baseline").color(baseline_color));
            });
        });

        ui.separator();

        if project.tasks.is_empty() {
            ui.label("No tasks in the project. Add tasks or open an existing .mpp / .xml project.");
            return;
        }

        // Project timeline boundaries
        let proj_start = project.start_date;
        let proj_finish = project
            .tasks
            .iter()
            .map(|t| t.finish_date)
            .max()
            .unwrap_or(proj_start);

        let total_days = (proj_finish - proj_start).num_days().max(30) + 14;
        let chart_width = (total_days as f32) * self.day_width;

        let table_width = 440.0;
        let available_height = ui.available_height().max(400.0);

        ui.horizontal(|ui| {
            // Left Pane: Task Details Table
            egui::Frame::none().fill(bg_color).show(ui, |ui| {
                ui.set_width(table_width);
                egui::ScrollArea::vertical()
                    .id_source("tracking_table_scroll")
                    .show(ui, |ui| {
                        // Table Header
                        ui.horizontal(|ui| {
                            ui.add_sized([40.0, 24.0], egui::Label::new(egui::RichText::new("WBS").strong().size(12.0)));
                            ui.add_sized([160.0, 24.0], egui::Label::new(egui::RichText::new("Task Name").strong().size(12.0)));
                            ui.add_sized([75.0, 24.0], egui::Label::new(egui::RichText::new("Current").strong().size(12.0)));
                            ui.add_sized([75.0, 24.0], egui::Label::new(egui::RichText::new("Baseline").strong().size(12.0)));
                            ui.add_sized([60.0, 24.0], egui::Label::new(egui::RichText::new("Variance").strong().size(12.0)));
                        });
                        ui.separator();

                        for task in &project.tasks {
                            let indent = (task.outline_level.saturating_sub(1) as f32) * 12.0;

                            let base_str = if let (Some(bs), Some(bf)) = (task.baseline_start, task.baseline_finish) {
                                format!("{}/{}", bs.format("%m/%d"), bf.format("%m/%d"))
                            } else {
                                "-".to_string()
                            };

                            let cur_str = format!("{}/{}", task.start_date.format("%m/%d"), task.finish_date.format("%m/%d"));

                            let variance_days = if let Some(bf) = task.baseline_finish {
                                (task.finish_date - bf).num_days()
                            } else {
                                0
                            };

                            let (var_str, var_color) = if task.baseline_finish.is_none() {
                                ("-".to_string(), Color32::GRAY)
                            } else if variance_days > 0 {
                                (format!("+{}d", variance_days), Color32::from_rgb(235, 65, 75))
                            } else if variance_days < 0 {
                                (format!("{}d", variance_days), Color32::from_rgb(30, 200, 120))
                            } else {
                                ("0d".to_string(), Color32::from_rgb(100, 180, 255))
                            };

                            ui.horizontal(|ui| {
                                ui.add_sized([40.0, self.row_height], egui::Label::new(egui::RichText::new(&task.wbs).size(11.0)));
                                ui.horizontal(|ui| {
                                    ui.add_space(indent);
                                    let name_text = if task.is_summary {
                                        egui::RichText::new(&task.name).strong().size(12.0)
                                    } else {
                                        egui::RichText::new(&task.name).size(12.0)
                                    };
                                    ui.add_sized([160.0 - indent, self.row_height], egui::Label::new(name_text).truncate());
                                });
                                ui.add_sized([75.0, self.row_height], egui::Label::new(egui::RichText::new(cur_str).size(11.0)));
                                ui.add_sized([75.0, self.row_height], egui::Label::new(egui::RichText::new(base_str).size(11.0).color(baseline_color)));
                                ui.add_sized([60.0, self.row_height], egui::Label::new(egui::RichText::new(var_str).strong().size(11.0).color(var_color)));
                            });
                        }
                    });
            });

            ui.separator();

            // Right Pane: Dual-Bar Gantt Chart Canvas
            egui::ScrollArea::both()
                .id_source("tracking_gantt_chart_scroll")
                .show(ui, |ui| {
                    let total_rows_height = (project.tasks.len() as f32) * self.row_height + 40.0;
                    let (response, painter) = ui.allocate_painter(
                        Vec2::new(chart_width, total_rows_height.max(available_height)),
                        egui::Sense::hover(),
                    );
                    let origin = response.rect.min;

                    // Header: Dates Timeline
                    let header_h = 30.0;
                    painter.rect_filled(
                        Rect::from_min_size(origin, Vec2::new(chart_width, header_h)),
                        0.0,
                        if is_dark_mode { Color32::from_rgb(28, 32, 42) } else { Color32::from_rgb(240, 244, 250) },
                    );

                    for d in 0..total_days {
                        let cur_date = proj_start + chrono::Duration::days(d);
                        let x = origin.x + (d as f32) * self.day_width;

                        // Weekend column shading
                        let is_weekend = cur_date.weekday() == chrono::Weekday::Sat || cur_date.weekday() == chrono::Weekday::Sun;
                        if is_weekend {
                            painter.rect_filled(
                                Rect::from_min_size(
                                    Pos2::new(x, origin.y + header_h),
                                    Vec2::new(self.day_width, total_rows_height),
                                ),
                                0.0,
                                if is_dark_mode { Color32::from_rgba_unmultiplied(255, 255, 255, 8) } else { Color32::from_rgba_unmultiplied(0, 0, 0, 10) },
                            );
                        }

                        // Day boundary vertical grid line
                        painter.line_segment(
                            [Pos2::new(x, origin.y), Pos2::new(x, origin.y + total_rows_height)],
                            Stroke::new(1.0_f32, grid_color),
                        );

                        // Header date label
                        if self.day_width >= 30.0 || cur_date.day() == 1 || cur_date.weekday() == chrono::Weekday::Mon {
                            let label = format!("{}/{}", cur_date.month(), cur_date.day());
                            painter.text(
                                Pos2::new(x + 2.0, origin.y + 8.0),
                                egui::Align2::LEFT_TOP,
                                label,
                                egui::FontId::proportional(10.0),
                                text_color,
                            );
                        }
                    }

                    // Render Dual-Bars for each task
                    for (i, task) in project.tasks.iter().enumerate() {
                        let row_y = origin.y + header_h + (i as f32) * self.row_height;

                        // Horizontal row gridline
                        painter.line_segment(
                            [Pos2::new(origin.x, row_y + self.row_height), Pos2::new(origin.x + chart_width, row_y + self.row_height)],
                            Stroke::new(1.0_f32, grid_color),
                        );

                        // 1. Draw Baseline Bar (Top bar, height 8px)
                        if let (Some(b_start), Some(b_finish)) = (task.baseline_start, task.baseline_finish) {
                            let start_offset = (b_start - proj_start).num_days() as f32;
                            let dur_days = (b_finish - b_start).num_days().max(0) as f32 + 1.0;

                            let bx = origin.x + start_offset * self.day_width;
                            let bw = (dur_days * self.day_width).max(6.0);
                            let by = row_y + 4.0;

                            if task.is_milestone {
                                // Baseline diamond
                                let center = Pos2::new(bx + self.day_width * 0.5, by + 4.0);
                                painter.circle_filled(center, 4.0, baseline_color);
                            } else {
                                painter.rect_filled(
                                    Rect::from_min_size(Pos2::new(bx, by), Vec2::new(bw, 8.0)),
                                    2.0,
                                    baseline_color,
                                );
                            }
                        }

                        // 2. Draw Current / Actual Bar (Bottom bar, height 12px)
                        let cur_start_offset = (task.start_date - proj_start).num_days() as f32;
                        let cur_dur_days = (task.finish_date - task.start_date).num_days().max(0) as f32 + 1.0;

                        let cx = origin.x + cur_start_offset * self.day_width;
                        let cw = (cur_dur_days * self.day_width).max(6.0);
                        let cy = row_y + 16.0;

                        let bar_color = if task.is_critical {
                            critical_color
                        } else {
                            current_color
                        };

                        if task.is_milestone {
                            let center = Pos2::new(cx + self.day_width * 0.5, cy + 6.0);
                            // Rotated square (diamond)
                            let r = 6.0;
                            let diamond_pts = vec![
                                Pos2::new(center.x, center.y - r),
                                Pos2::new(center.x + r, center.y),
                                Pos2::new(center.x, center.y + r),
                                Pos2::new(center.x - r, center.y),
                            ];
                            painter.add(egui::Shape::convex_polygon(diamond_pts, bar_color, Stroke::NONE));
                        } else {
                            // Current Bar
                            painter.rect_filled(
                                Rect::from_min_size(Pos2::new(cx, cy), Vec2::new(cw, 12.0)),
                                3.0,
                                bar_color,
                            );

                            // Completed progress fill
                            if task.percent_complete > 0.0 {
                                let progress_w = cw * (task.percent_complete / 100.0);
                                painter.rect_filled(
                                    Rect::from_min_size(Pos2::new(cx, cy), Vec2::new(progress_w, 12.0)),
                                    3.0,
                                    progress_color,
                                );
                            }

                            // Percent complete text label
                            if cw > 35.0 {
                                painter.text(
                                    Pos2::new(cx + 4.0, cy + 1.0),
                                    egui::Align2::LEFT_TOP,
                                    format!("{:.0}%", task.percent_complete),
                                    egui::FontId::proportional(9.0),
                                    Color32::WHITE,
                                );
                            }
                        }
                    }
                });
        });
    }
}
