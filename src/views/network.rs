use crate::model::Project;
use eframe::egui::{
    self, Color32, FontFamily, FontId, Pos2, Rect, Rounding, Sense, Stroke, Ui, Vec2,
};
use std::collections::{HashMap, VecDeque};

pub struct NetworkView {
    pub zoom: f32,
    pub pan: Vec2,
    pub highlight_critical: bool,
}

impl Default for NetworkView {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            pan: Vec2::new(40.0, 40.0),
            highlight_critical: true,
        }
    }
}

impl NetworkView {
    pub fn ui(&mut self, ui: &mut Ui, project: &Project, is_dark: bool) {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Zoom:").strong());
            if ui.small_button("🔍 -").clicked() {
                self.zoom = (self.zoom * 0.85).max(0.4);
            }
            ui.add(egui::Slider::new(&mut self.zoom, 0.4..=2.0).text("x"));
            if ui.small_button("🔍 +").clicked() {
                self.zoom = (self.zoom * 1.15).min(2.0);
            }
            if ui.small_button("Reset View").clicked() {
                self.zoom = 1.0;
                self.pan = Vec2::new(40.0, 40.0);
            }
            ui.separator();
            ui.checkbox(&mut self.highlight_critical, "🚨 Highlight Critical Path");

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label("Nodes display: [Early Start | Duration | Early Finish] / [Name] / [Late Start | Float | Late Finish]");
            });
        });
        ui.separator();

        if project.tasks.is_empty() {
            ui.centered_and_justified(|ui| {
                ui.label("No tasks to display in Network Diagram.");
            });
            return;
        }

        let (bg_color, node_bg, node_border, crit_node_border, text_color, line_color) = if is_dark {
            (
                Color32::from_rgb(22, 24, 30),
                Color32::from_rgb(34, 38, 48),
                Color32::from_rgb(60, 70, 88),
                Color32::from_rgb(235, 65, 75),
                Color32::from_rgb(220, 225, 235),
                Color32::from_rgb(120, 140, 175),
            )
        } else {
            (
                Color32::from_rgb(245, 248, 252),
                Color32::from_rgb(255, 255, 255),
                Color32::from_rgb(190, 200, 220),
                Color32::from_rgb(220, 45, 55),
                Color32::from_rgb(30, 35, 45),
                Color32::from_rgb(70, 90, 130),
            )
        };

        // Layout non-summary tasks in topological rank columns
        // Compute node level (distance from root)
        let mut task_ranks: HashMap<u32, usize> = HashMap::new();
        let mut in_degrees: HashMap<u32, usize> = HashMap::new();
        let mut adj_list: HashMap<u32, Vec<u32>> = HashMap::new();

        let display_tasks: Vec<_> = project.tasks.iter().filter(|t| !t.is_summary).collect();

        for t in &display_tasks {
            in_degrees.insert(t.id, 0);
            adj_list.insert(t.id, Vec::new());
        }

        for t in &display_tasks {
            for dep in &t.predecessors {
                if adj_list.contains_key(&dep.predecessor_id) {
                    adj_list.get_mut(&dep.predecessor_id).unwrap().push(t.id);
                    *in_degrees.entry(t.id).or_default() += 1;
                }
            }
        }

        // BFS / Topological ranking
        let mut queue = VecDeque::new();
        for t in &display_tasks {
            if in_degrees.get(&t.id).copied().unwrap_or(0) == 0 {
                task_ranks.insert(t.id, 0);
                queue.push_back(t.id);
            }
        }

        while let Some(u) = queue.pop_front() {
            let u_rank = task_ranks.get(&u).copied().unwrap_or(0);
            if let Some(neighbors) = adj_list.get(&u) {
                for &v in neighbors {
                    let v_rank = task_ranks.entry(v).or_insert(0);
                    if u_rank + 1 > *v_rank {
                        *v_rank = u_rank + 1;
                    }
                    let deg = in_degrees.get_mut(&v).unwrap();
                    *deg -= 1;
                    if *deg == 0 {
                        queue.push_back(v);
                    }
                }
            }
        }

        // Group tasks by rank
        let mut columns: HashMap<usize, Vec<&crate::model::Task>> = HashMap::new();
        for t in &display_tasks {
            let rank = task_ranks.get(&t.id).copied().unwrap_or(0);
            columns.entry(rank).or_default().push(t);
        }

        let max_rank = columns.keys().copied().max().unwrap_or(0);

        let node_w = 200.0 * self.zoom;
        let node_h = 75.0 * self.zoom;
        let col_gap = 70.0 * self.zoom;
        let row_gap = 35.0 * self.zoom;

        // Total canvas size
        let canvas_w = (max_rank as f32 + 1.0) * (node_w + col_gap) + 200.0;
        let max_col_len = columns.values().map(|v| v.len()).max().unwrap_or(1);
        let canvas_h = max_col_len as f32 * (node_h + row_gap) + 200.0;

        egui::ScrollArea::both()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let (rect, response) = ui.allocate_exact_size(
                    Vec2::new(canvas_w, canvas_h),
                    Sense::click_and_drag(),
                );

                if response.dragged() {
                    self.pan += response.drag_delta();
                }

                let painter = ui.painter_at(rect);
                painter.rect_filled(rect, Rounding::ZERO, bg_color);

                // Compute node positions
                let mut node_positions: HashMap<u32, Rect> = HashMap::new();

                for (&col_idx, tasks_in_col) in &columns {
                    let x = rect.min.x + self.pan.x + col_idx as f32 * (node_w + col_gap);
                    for (row_idx, task) in tasks_in_col.iter().enumerate() {
                        let y = rect.min.y + self.pan.y + row_idx as f32 * (node_h + row_gap);
                        let node_rect = Rect::from_min_size(Pos2::new(x, y), Vec2::new(node_w, node_h));
                        node_positions.insert(task.id, node_rect);
                    }
                }

                // Draw dependency connector arrows first (so nodes sit on top)
                for task in &display_tasks {
                    if let Some(&succ_rect) = node_positions.get(&task.id) {
                        for dep in &task.predecessors {
                            if let Some(&pred_rect) = node_positions.get(&dep.predecessor_id) {
                                let is_crit = task.is_critical
                                    && project.tasks.iter().any(|t| t.id == dep.predecessor_id && t.is_critical);
                                let arrow_color = if is_crit && self.highlight_critical {
                                    crit_node_border
                                } else {
                                    line_color
                                };
                                let stroke = Stroke::new(if is_crit { 2.0 } else { 1.2_f32 }, arrow_color);

                                let p_start = Pos2::new(pred_rect.max.x, pred_rect.center().y);
                                let p_end = Pos2::new(succ_rect.min.x, succ_rect.center().y);

                                let mid_x = (p_start.x + p_end.x) * 0.5;
                                let p2 = Pos2::new(mid_x, p_start.y);
                                let p3 = Pos2::new(mid_x, p_end.y);

                                painter.line_segment([p_start, p2], stroke);
                                painter.line_segment([p2, p3], stroke);
                                painter.line_segment([p3, p_end], stroke);

                                // Arrowhead
                                let sz = 5.0 * self.zoom;
                                let arrow = vec![
                                    p_end,
                                    Pos2::new(p_end.x - sz, p_end.y - sz * 0.8),
                                    Pos2::new(p_end.x - sz, p_end.y + sz * 0.8),
                                ];
                                painter.add(egui::Shape::convex_polygon(arrow, arrow_color, Stroke::NONE));
                            }
                        }
                    }
                }

                // Draw PERT Nodes
                let font_small = FontId::new(9.0 * self.zoom, FontFamily::Proportional);
                let font_name = FontId::new(10.5 * self.zoom, FontFamily::Proportional);

                for task in &display_tasks {
                    if let Some(&node_rect) = node_positions.get(&task.id) {
                        let is_crit = task.is_critical && self.highlight_critical;
                        let border_color = if is_crit { crit_node_border } else { node_border };
                        let border_width = if is_crit { 2.2 } else { 1.0_f32 };

                        // Card background
                        painter.rect_filled(node_rect, Rounding::same(4.0), node_bg);
                        painter.rect_stroke(node_rect, Rounding::same(4.0), Stroke::new(border_width, border_color));

                        let row1_h = node_h * 0.3;
                        let row2_h = node_h * 0.4;
                        let row3_h = node_h * 0.3;

                        let y1 = node_rect.min.y + row1_h;
                        let y2 = y1 + row2_h;

                        // Horizontal cell separators
                        painter.line_segment(
                            [Pos2::new(node_rect.min.x, y1), Pos2::new(node_rect.max.x, y1)],
                            Stroke::new(0.5_f32, border_color),
                        );
                        painter.line_segment(
                            [Pos2::new(node_rect.min.x, y2), Pos2::new(node_rect.max.x, y2)],
                            Stroke::new(0.5_f32, border_color),
                        );

                        // Vertical separators for row 1 & row 3
                        let x_third1 = node_rect.min.x + node_w * 0.33;
                        let x_third2 = node_rect.min.x + node_w * 0.67;

                        // Top row dividers
                        painter.line_segment([Pos2::new(x_third1, node_rect.min.y), Pos2::new(x_third1, y1)], Stroke::new(0.5_f32, border_color));
                        painter.line_segment([Pos2::new(x_third2, node_rect.min.y), Pos2::new(x_third2, y1)], Stroke::new(0.5_f32, border_color));

                        // Bottom row dividers
                        painter.line_segment([Pos2::new(x_third1, y2), Pos2::new(x_third1, node_rect.max.y)], Stroke::new(0.5_f32, border_color));
                        painter.line_segment([Pos2::new(x_third2, y2), Pos2::new(x_third2, node_rect.max.y)], Stroke::new(0.5_f32, border_color));

                        // Content:
                        // Top row: ES, Duration, EF
                        painter.text(
                            Pos2::new(node_rect.min.x + node_w * 0.165, node_rect.min.y + row1_h * 0.5),
                            egui::Align2::CENTER_CENTER,
                            task.early_start.format("%m/%d").to_string(),
                            font_small.clone(),
                            text_color,
                        );
                        painter.text(
                            Pos2::new(node_rect.min.x + node_w * 0.5, node_rect.min.y + row1_h * 0.5),
                            egui::Align2::CENTER_CENTER,
                            format!("{:.1}d", task.duration_days),
                            font_small.clone(),
                            if is_crit { crit_node_border } else { text_color },
                        );
                        painter.text(
                            Pos2::new(node_rect.min.x + node_w * 0.835, node_rect.min.y + row1_h * 0.5),
                            egui::Align2::CENTER_CENTER,
                            task.early_finish.format("%m/%d").to_string(),
                            font_small.clone(),
                            text_color,
                        );

                        // Middle row: Task ID & Name
                        let title = if task.is_milestone {
                            format!("◆ ID {}: {}", task.id, task.name)
                        } else {
                            format!("ID {}: {}", task.id, task.name)
                        };
                        painter.text(
                            Pos2::new(node_rect.min.x + 6.0, y1 + row2_h * 0.5),
                            egui::Align2::LEFT_CENTER,
                            title,
                            font_name.clone(),
                            if is_crit { crit_node_border } else { text_color },
                        );

                        // Bottom row: LS, Float, LF
                        painter.text(
                            Pos2::new(node_rect.min.x + node_w * 0.165, y2 + row3_h * 0.5),
                            egui::Align2::CENTER_CENTER,
                            task.late_start.format("%m/%d").to_string(),
                            font_small.clone(),
                            text_color,
                        );
                        painter.text(
                            Pos2::new(node_rect.min.x + node_w * 0.5, y2 + row3_h * 0.5),
                            egui::Align2::CENTER_CENTER,
                            format!("Float: {:.0}d", task.total_float_days),
                            font_small.clone(),
                            if is_crit { crit_node_border } else { text_color },
                        );
                        painter.text(
                            Pos2::new(node_rect.min.x + node_w * 0.835, y2 + row3_h * 0.5),
                            egui::Align2::CENTER_CENTER,
                            task.late_finish.format("%m/%d").to_string(),
                            font_small.clone(),
                            text_color,
                        );
                    }
                }
            });
    }
}
