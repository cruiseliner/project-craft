#![allow(dead_code)]
use crate::model::{Project, Task};
use crate::scheduling::Scheduler;
use chrono::Datelike;
use eframe::egui::{
    self, Color32, FontFamily, FontId, Pos2, Rect, Rounding, Sense, Stroke, Ui, Vec2,
};
use std::collections::HashMap;

pub struct GanttView {
    pub pixels_per_day: f32,
    pub row_height: f32,
    pub header_height: f32,
    pub table_width: f32,
    pub scroll_x: f32,
    pub scroll_y: f32,
    pub selected_task_id: Option<u32>,
    pub highlight_critical_path: bool,
    pub show_dependencies: bool,
}

impl Default for GanttView {
    fn default() -> Self {
        Self {
            pixels_per_day: 32.0,
            row_height: 28.0,
            header_height: 48.0,
            table_width: 380.0,
            scroll_x: 0.0,
            scroll_y: 0.0,
            selected_task_id: None,
            highlight_critical_path: true,
            show_dependencies: true,
        }
    }
}

impl GanttView {
    pub fn ui(&mut self, ui: &mut Ui, project: &mut Project, is_dark: bool) {
        let (bg_color, grid_color, weekend_color, text_color, summary_color, normal_bar_color, critical_bar_color) = if is_dark {
            (
                Color32::from_rgb(26, 29, 36),
                Color32::from_rgb(45, 50, 62),
                Color32::from_rgba_unmultiplied(255, 255, 255, 8),
                Color32::from_rgb(220, 225, 235),
                Color32::from_rgb(180, 190, 210),
                Color32::from_rgb(45, 140, 240),
                Color32::from_rgb(235, 65, 75),
            )
        } else {
            (
                Color32::from_rgb(250, 252, 255),
                Color32::from_rgb(225, 230, 240),
                Color32::from_rgba_unmultiplied(0, 0, 0, 15),
                Color32::from_rgb(30, 35, 45),
                Color32::from_rgb(60, 70, 85),
                Color32::from_rgb(30, 120, 220),
                Color32::from_rgb(220, 45, 55),
            )
        };

        // Microsoft Project Core Scheduling & WBS Toolbar
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("WBS:").strong());
            if ui.button("⬅️ Outdent").on_hover_text("Outdent task (promote WBS level)").clicked() {
                if let Some(id) = self.selected_task_id {
                    project.outdent_task(id);
                    Scheduler::recalculate(project);
                }
            }
            if ui.button("➡️ Indent").on_hover_text("Indent task (demote WBS subtask)").clicked() {
                if let Some(id) = self.selected_task_id {
                    project.indent_task(id);
                    Scheduler::recalculate(project);
                }
            }

            ui.separator();
            ui.label(egui::RichText::new("Dependencies:").strong());
            if ui.button("🔗 Link (FS)").on_hover_text("Link selected tasks Finish-to-Start").clicked() {
                project.link_selected_tasks(crate::model::DependencyType::FinishToStart, 0.0);
                Scheduler::recalculate(project);
            }
            if ui.button("⛓️‍💥 Unlink").on_hover_text("Remove dependencies between selected tasks").clicked() {
                project.unlink_selected_tasks();
                Scheduler::recalculate(project);
            }

            ui.separator();
            ui.label(egui::RichText::new("Baseline:").strong());
            if ui.button("📊 Set Baseline").on_hover_text("Save current schedule as Baseline 0").clicked() {
                project.set_baseline(0);
            }
            if ui.button("🗑 Clear Baseline").on_hover_text("Clear saved baseline dates").clicked() {
                project.clear_baseline(0);
            }

            ui.separator();
            if ui.button("➕ Add Task").clicked() {
                let next_id = project.tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
                let start = project.start_date;
                project.tasks.push(Task::new(next_id, format!("New Task {}", next_id), start, 3.0));
                Scheduler::recalculate(project);
                self.selected_task_id = Some(next_id);
            }
        });

        ui.add_space(2.0);

        // Display & Zoom Controls
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Zoom:").strong());
            if ui.small_button("🔍 -").clicked() {
                self.pixels_per_day = (self.pixels_per_day * 0.8).max(12.0);
            }
            ui.add(egui::Slider::new(&mut self.pixels_per_day, 12.0..=80.0).text("px/day"));
            if ui.small_button("🔍 +").clicked() {
                self.pixels_per_day = (self.pixels_per_day * 1.25).min(80.0);
            }
            ui.separator();
            ui.checkbox(&mut self.highlight_critical_path, "🚨 Critical Path");
            ui.checkbox(&mut self.show_dependencies, "🔗 Dependencies");

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let critical_count = project.tasks.iter().filter(|t| t.is_critical && !t.is_summary).count();
                ui.label(
                    egui::RichText::new(format!("Tasks: {} | Critical: {}", project.tasks.len(), critical_count))
                        .color(if critical_count > 0 && self.highlight_critical_path { critical_bar_color } else { text_color })
                );
            });
        });
        ui.separator();

        if project.tasks.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(60.0);
                ui.heading("No tasks in project.");
                ui.label("Add a new task in the Task Sheet or load a sample project from the File menu.");
            });
            return;
        }

        // Timeline span
        let min_date = project.tasks.iter().map(|t| t.start_date).min().unwrap_or(project.start_date);
        let max_date = project.tasks.iter().map(|t| t.finish_date).max().unwrap_or(project.start_date);
        let total_days = (max_date - min_date).num_days().max(10) + 14;
        let timeline_width = total_days as f32 * self.pixels_per_day;

        let total_rows = project.tasks.len();
        let content_height = total_rows as f32 * self.row_height + self.header_height + 20.0;

        egui::ScrollArea::both()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let (rect, response) = ui.allocate_exact_size(
                    Vec2::new(self.table_width + timeline_width + 50.0, content_height),
                    Sense::click_and_drag(),
                );

                if response.clicked() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        if pos.y >= rect.min.y + self.header_height {
                            let clicked_row = ((pos.y - (rect.min.y + self.header_height)) / self.row_height) as usize;
                            if clicked_row < project.tasks.len() {
                                let task_id = project.tasks[clicked_row].id;
                                self.selected_task_id = Some(task_id);
                                project.tasks[clicked_row].selected = !project.tasks[clicked_row].selected;
                            }
                        }
                    }
                }

                let painter = ui.painter_at(rect);

                // Background
                painter.rect_filled(rect, Rounding::ZERO, bg_color);

                // --- LEFT TABLE HEADER ---
                let left_header_rect = Rect::from_min_size(
                    rect.min,
                    Vec2::new(self.table_width, self.header_height),
                );
                painter.rect_filled(
                    left_header_rect,
                    Rounding::ZERO,
                    if is_dark { Color32::from_rgb(35, 40, 52) } else { Color32::from_rgb(235, 240, 248) },
                );

                let font_header = FontId::new(12.0, FontFamily::Proportional);
                let col_id_x = rect.min.x + 8.0;
                let col_wbs_x = rect.min.x + 36.0;
                let col_name_x = rect.min.x + 85.0;
                let col_dur_x = rect.min.x + 235.0;
                let col_start_x = rect.min.x + 295.0;

                painter.text(
                    Pos2::new(col_id_x, rect.min.y + 24.0),
                    egui::Align2::LEFT_CENTER,
                    "ID",
                    font_header.clone(),
                    text_color,
                );
                painter.text(
                    Pos2::new(col_wbs_x, rect.min.y + 24.0),
                    egui::Align2::LEFT_CENTER,
                    "WBS",
                    font_header.clone(),
                    text_color,
                );
                painter.text(
                    Pos2::new(col_name_x, rect.min.y + 24.0),
                    egui::Align2::LEFT_CENTER,
                    "Task Name",
                    font_header.clone(),
                    text_color,
                );
                painter.text(
                    Pos2::new(col_dur_x, rect.min.y + 24.0),
                    egui::Align2::LEFT_CENTER,
                    "Dur",
                    font_header.clone(),
                    text_color,
                );
                painter.text(
                    Pos2::new(col_start_x, rect.min.y + 24.0),
                    egui::Align2::LEFT_CENTER,
                    "Start",
                    font_header.clone(),
                    text_color,
                );

                // Table divider vertical line
                painter.line_segment(
                    [
                        Pos2::new(rect.min.x + self.table_width, rect.min.y),
                        Pos2::new(rect.min.x + self.table_width, rect.max.y),
                    ],
                    Stroke::new(1.5_f32, grid_color),
                );

                // --- RIGHT TIMELINE HEADER ---
                let timeline_origin_x = rect.min.x + self.table_width;
                let timeline_header_rect = Rect::from_min_size(
                    Pos2::new(timeline_origin_x, rect.min.y),
                    Vec2::new(timeline_width, self.header_height),
                );
                painter.rect_filled(
                    timeline_header_rect,
                    Rounding::ZERO,
                    if is_dark { Color32::from_rgb(32, 36, 46) } else { Color32::from_rgb(240, 244, 252) },
                );

                // Draw Days and Weekend bands
                let font_day = FontId::new(10.0, FontFamily::Proportional);
                let font_month = FontId::new(11.0, FontFamily::Proportional);

                let mut last_month = None;

                for d in 0..total_days {
                    let date = min_date + chrono::Duration::days(d);
                    let day_x = timeline_origin_x + d as f32 * self.pixels_per_day;

                    // Weekend shading
                    let is_weekend = !project.calendar.is_working_day(date);
                    if is_weekend {
                        let weekend_rect = Rect::from_min_size(
                            Pos2::new(day_x, rect.min.y + self.header_height),
                            Vec2::new(self.pixels_per_day, content_height - self.header_height),
                        );
                        painter.rect_filled(weekend_rect, Rounding::ZERO, weekend_color);
                    }

                    // Month banner
                    let month = (date.year(), date.month());
                    if last_month != Some(month) {
                        last_month = Some(month);
                        let month_name = date.format("%b %Y").to_string();
                        painter.text(
                            Pos2::new(day_x + 4.0, rect.min.y + 12.0),
                            egui::Align2::LEFT_CENTER,
                            month_name,
                            font_month.clone(),
                            text_color,
                        );
                        // Month line
                        painter.line_segment(
                            [
                                Pos2::new(day_x, rect.min.y),
                                Pos2::new(day_x, rect.min.y + 24.0),
                            ],
                            Stroke::new(1.0_f32, grid_color),
                        );
                    }

                    // Day number
                    let day_str = format!("{}", date.day());
                    painter.text(
                        Pos2::new(day_x + self.pixels_per_day * 0.5, rect.min.y + 36.0),
                        egui::Align2::CENTER_CENTER,
                        day_str,
                        font_day.clone(),
                        if is_weekend {
                            if is_dark { Color32::from_rgb(140, 145, 160) } else { Color32::from_rgb(160, 165, 175) }
                        } else {
                            text_color
                        },
                    );

                    // Day vertical grid lines
                    painter.line_segment(
                        [
                            Pos2::new(day_x, rect.min.y + 24.0),
                            Pos2::new(day_x, rect.max.y),
                        ],
                        Stroke::new(0.5_f32, grid_color),
                    );
                }

                // Horizontal line under header
                painter.line_segment(
                    [
                        Pos2::new(rect.min.x, rect.min.y + self.header_height),
                        Pos2::new(rect.max.x, rect.min.y + self.header_height),
                    ],
                    Stroke::new(1.5_f32, grid_color),
                );

                // --- TASK ROWS & BARS ---
                let font_row = FontId::new(11.0, FontFamily::Proportional);
                let mut task_bar_rects: HashMap<u32, Rect> = HashMap::new();

                for (idx, task) in project.tasks.iter().enumerate() {
                    let row_y = rect.min.y + self.header_height + idx as f32 * self.row_height;
                    let is_selected = self.selected_task_id == Some(task.id);

                    // Row background
                    if is_selected {
                        let row_rect = Rect::from_min_size(
                            Pos2::new(rect.min.x, row_y),
                            Vec2::new(rect.width(), self.row_height),
                        );
                        painter.rect_filled(
                            row_rect,
                            Rounding::ZERO,
                            if is_dark { Color32::from_rgba_unmultiplied(45, 140, 240, 35) } else { Color32::from_rgba_unmultiplied(30, 120, 220, 25) },
                        );
                    } else if idx % 2 == 1 {
                        let row_rect = Rect::from_min_size(
                            Pos2::new(rect.min.x, row_y),
                            Vec2::new(rect.width(), self.row_height),
                        );
                        painter.rect_filled(
                            row_rect,
                            Rounding::ZERO,
                            if is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 3) } else { Color32::from_rgba_unmultiplied(0, 0, 0, 4) },
                        );
                    }

                    // Row horizontal divider
                    painter.line_segment(
                        [
                            Pos2::new(rect.min.x, row_y + self.row_height),
                            Pos2::new(rect.max.x, row_y + self.row_height),
                        ],
                        Stroke::new(0.5_f32, grid_color),
                    );

                    // Left Table Content
                    let task_text_color = if task.is_critical && self.highlight_critical_path {
                        critical_bar_color
                    } else if task.is_summary {
                        summary_color
                    } else {
                        text_color
                    };

                    painter.text(
                        Pos2::new(col_id_x, row_y + self.row_height * 0.5),
                        egui::Align2::LEFT_CENTER,
                        format!("{}", task.id),
                        font_row.clone(),
                        task_text_color,
                    );

                    painter.text(
                        Pos2::new(col_wbs_x, row_y + self.row_height * 0.5),
                        egui::Align2::LEFT_CENTER,
                        &task.wbs,
                        font_row.clone(),
                        task_text_color,
                    );

                    let indent_px = ((task.outline_level.max(1) - 1) as f32) * 12.0;
                    let display_name = if task.is_summary {
                        format!("📁 {}", task.name)
                    } else if task.is_milestone {
                        format!("◆ {}", task.name)
                    } else {
                        format!("   {}", task.name)
                    };

                    painter.text(
                        Pos2::new(col_name_x + indent_px, row_y + self.row_height * 0.5),
                        egui::Align2::LEFT_CENTER,
                        display_name,
                        font_row.clone(),
                        task_text_color,
                    );

                    let dur_str = if task.is_milestone {
                        "0d".into()
                    } else {
                        format!("{:.1}d", task.duration_days)
                    };
                    painter.text(
                        Pos2::new(col_dur_x, row_y + self.row_height * 0.5),
                        egui::Align2::LEFT_CENTER,
                        dur_str,
                        font_row.clone(),
                        task_text_color,
                    );

                    let start_str = task.start_date.format("%m/%d").to_string();
                    painter.text(
                        Pos2::new(col_start_x, row_y + self.row_height * 0.5),
                        egui::Align2::LEFT_CENTER,
                        start_str,
                        font_row.clone(),
                        task_text_color,
                    );

                    // --- GANTT BAR ON TIMELINE ---
                    let start_offset_days = (task.start_date - min_date).num_days() as f32;
                    let finish_offset_days = (task.finish_date - min_date).num_days() as f32 + 1.0;

                    let bar_start_x = timeline_origin_x + start_offset_days * self.pixels_per_day;
                    let bar_finish_x = timeline_origin_x + finish_offset_days * self.pixels_per_day;
                    let bar_width = (bar_finish_x - bar_start_x).max(6.0);

                    let bar_color = if task.is_critical && self.highlight_critical_path {
                        critical_bar_color
                    } else if task.is_summary {
                        summary_color
                    } else {
                        normal_bar_color
                    };

                    if task.is_milestone {
                        // Diamond milestone
                        let diamond_center = Pos2::new(bar_start_x, row_y + self.row_height * 0.5);
                        let s = 7.0;
                        let points = vec![
                            Pos2::new(diamond_center.x, diamond_center.y - s),
                            Pos2::new(diamond_center.x + s, diamond_center.y),
                            Pos2::new(diamond_center.x, diamond_center.y + s),
                            Pos2::new(diamond_center.x - s, diamond_center.y),
                        ];
                        let diamond_color = if task.is_critical && self.highlight_critical_path {
                            critical_bar_color
                        } else {
                            Color32::from_rgb(255, 175, 20)
                        };
                        painter.add(egui::Shape::convex_polygon(
                            points,
                            diamond_color,
                            Stroke::new(1.0_f32, Color32::WHITE),
                        ));

                        let diamond_rect = Rect::from_center_size(diamond_center, Vec2::splat(s * 2.0));
                        task_bar_rects.insert(task.id, diamond_rect);

                        // Milestone label
                        painter.text(
                            Pos2::new(diamond_center.x + s + 6.0, diamond_center.y),
                            egui::Align2::LEFT_CENTER,
                            format!("{} ({})", task.name, task.finish_date.format("%b %d")),
                            font_row.clone(),
                            task_text_color,
                        );
                    } else if task.is_summary {
                        // Summary bracket bar
                        let bracket_y = row_y + 8.0;
                        let bracket_h = 7.0;
                        let summary_rect = Rect::from_min_size(
                            Pos2::new(bar_start_x, bracket_y),
                            Vec2::new(bar_width, bracket_h),
                        );
                        painter.rect_filled(summary_rect, Rounding::ZERO, summary_color);

                        // Downward triangles at ends
                        let left_tri = vec![
                            Pos2::new(bar_start_x, bracket_y),
                            Pos2::new(bar_start_x + 6.0, bracket_y + bracket_h + 5.0),
                            Pos2::new(bar_start_x + 6.0, bracket_y),
                        ];
                        painter.add(egui::Shape::convex_polygon(left_tri, summary_color, Stroke::NONE));

                        let right_tri = vec![
                            Pos2::new(bar_finish_x, bracket_y),
                            Pos2::new(bar_finish_x - 6.0, bracket_y + bracket_h + 5.0),
                            Pos2::new(bar_finish_x - 6.0, bracket_y),
                        ];
                        painter.add(egui::Shape::convex_polygon(right_tri, summary_color, Stroke::NONE));

                        task_bar_rects.insert(task.id, summary_rect);
                    } else {
                        // Regular task bar
                        let bar_top_y = row_y + 6.0;
                        let bar_height = self.row_height - 12.0;
                        let bar_rect = Rect::from_min_size(
                            Pos2::new(bar_start_x, bar_top_y),
                            Vec2::new(bar_width, bar_height),
                        );

                        // Bar background
                        painter.rect_filled(bar_rect, Rounding::same(3.0), bar_color);

                        // Progress fill
                        if task.percent_complete > 0.0 {
                            let prog_w = bar_width * (task.percent_complete / 100.0).clamp(0.0, 1.0);
                            let prog_rect = Rect::from_min_size(
                                Pos2::new(bar_start_x, bar_top_y),
                                Vec2::new(prog_w, bar_height),
                            );
                            painter.rect_filled(
                                prog_rect,
                                Rounding::same(3.0),
                                Color32::from_rgba_unmultiplied(255, 255, 255, 60),
                            );
                        }

                        // Outline stroke
                        painter.rect_stroke(
                            bar_rect,
                            Rounding::same(3.0),
                            Stroke::new(1.0_f32, if is_dark { Color32::from_rgb(60, 70, 90) } else { Color32::from_rgb(20, 80, 160) }),
                        );

                        task_bar_rects.insert(task.id, bar_rect);

                        // Resource / task label on the right of the bar
                        let mut label_text = String::new();
                        if !task.assigned_resources.is_empty() {
                            label_text.push_str(&task.assigned_resources.join(", "));
                        }
                        if task.percent_complete > 0.0 {
                            if !label_text.is_empty() {
                                label_text.push_str(" ");
                            }
                            label_text.push_str(&format!("[{:.0}%]", task.percent_complete));
                        }

                        if !label_text.is_empty() {
                            painter.text(
                                Pos2::new(bar_finish_x + 6.0, bar_top_y + bar_height * 0.5),
                                egui::Align2::LEFT_CENTER,
                                label_text,
                                font_row.clone(),
                                if is_dark { Color32::from_rgb(180, 185, 200) } else { Color32::from_rgb(80, 85, 100) },
                            );
                        }
                    }
                }

                // --- DRAW DEPENDENCY CONNECTORS ---
                if self.show_dependencies {
                    let dep_color = if is_dark {
                        Color32::from_rgb(140, 160, 200)
                    } else {
                        Color32::from_rgb(70, 90, 130)
                    };
                    let crit_dep_color = critical_bar_color;

                    for task in &project.tasks {
                        if let Some(&succ_rect) = task_bar_rects.get(&task.id) {
                            for dep in &task.predecessors {
                                if let Some(&pred_rect) = task_bar_rects.get(&dep.predecessor_id) {
                                    let is_critical_link = task.is_critical && {
                                        project.tasks.iter().any(|t| t.id == dep.predecessor_id && t.is_critical)
                                    };

                                    let stroke_color = if is_critical_link && self.highlight_critical_path {
                                        crit_dep_color
                                    } else {
                                        dep_color
                                    };
                                    let stroke = Stroke::new(if is_critical_link { 1.5 } else { 1.0_f32 }, stroke_color);

                                    // Orthogonal connector from predecessor right edge to successor left edge
                                    let start_pt = Pos2::new(pred_rect.max.x, pred_rect.center().y);
                                    let end_pt = Pos2::new(succ_rect.min.x, succ_rect.center().y);

                                    let mid_x = (start_pt.x + 8.0).max((start_pt.x + end_pt.x) * 0.5);

                                    let p1 = start_pt;
                                    let p2 = Pos2::new(mid_x, start_pt.y);
                                    let p3 = Pos2::new(mid_x, end_pt.y);
                                    let p4 = end_pt;

                                    painter.line_segment([p1, p2], stroke);
                                    painter.line_segment([p2, p3], stroke);
                                    painter.line_segment([p3, p4], stroke);

                                    // Arrowhead at end_pt
                                    let arrow_size = 4.0;
                                    let arrow = vec![
                                        end_pt,
                                        Pos2::new(end_pt.x - arrow_size, end_pt.y - arrow_size),
                                        Pos2::new(end_pt.x - arrow_size, end_pt.y + arrow_size),
                                    ];
                                    painter.add(egui::Shape::convex_polygon(arrow, stroke_color, Stroke::NONE));
                                }
                            }
                        }
                    }
                }
            });
    }
}
