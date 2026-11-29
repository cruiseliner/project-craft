#![allow(dead_code)]
use crate::model::Project;
use eframe::egui::{
    self, Color32, FontFamily, FontId, Pos2, Rect, Rounding, Sense, Stroke, Ui, Vec2,
};

pub struct TimelineView {
    pub scale: f32,
}

impl Default for TimelineView {
    fn default() -> Self {
        Self { scale: 1.0 }
    }
}

impl TimelineView {
    pub fn ui(&mut self, ui: &mut Ui, project: &Project, is_dark: bool) {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Executive Project Timeline").strong().size(15.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label("Panoramic roadmap of major phases and milestones");
            });
        });
        ui.separator();

        if project.tasks.is_empty() {
            ui.centered_and_justified(|ui| {
                ui.label("No tasks to display in Timeline.");
            });
            return;
        }

        let (bg_color, bar_bg, _bar_fill, milestone_badge, text_color, line_color) = if is_dark {
            (
                Color32::from_rgb(24, 26, 33),
                Color32::from_rgb(38, 44, 56),
                Color32::from_rgb(45, 140, 240),
                Color32::from_rgb(255, 180, 20),
                Color32::from_rgb(220, 225, 235),
                Color32::from_rgb(70, 80, 100),
            )
        } else {
            (
                Color32::from_rgb(250, 252, 255),
                Color32::from_rgb(225, 235, 248),
                Color32::from_rgb(30, 120, 220),
                Color32::from_rgb(230, 150, 0),
                Color32::from_rgb(30, 35, 45),
                Color32::from_rgb(180, 195, 215),
            )
        };

        let min_date = project.tasks.iter().map(|t| t.start_date).min().unwrap_or(project.start_date);
        let max_date = project.tasks.iter().map(|t| t.finish_date).max().unwrap_or(project.start_date);
        let total_days = (max_date - min_date).num_days().max(1) as f32;

        let milestones: Vec<_> = project.tasks.iter().filter(|t| t.is_milestone).collect();
        let summaries: Vec<_> = project.tasks.iter().filter(|t| t.is_summary).collect();

        egui::ScrollArea::both()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let avail_width = ui.available_width().max(800.0);
                let content_height = 420.0;
                let (rect, _resp) = ui.allocate_exact_size(Vec2::new(avail_width, content_height), Sense::hover());
                let painter = ui.painter_at(rect);

                painter.rect_filled(rect, Rounding::same(6.0), bg_color);

                let margin_x = 50.0;
                let timeline_left = rect.min.x + margin_x;
                let timeline_right = rect.max.x - margin_x;
                let timeline_w = timeline_right - timeline_left;

                let main_bar_y = rect.min.y + 190.0;
                let main_bar_h = 36.0;

                // --- MAIN TIMELINE TRACK ---
                let main_bar_rect = Rect::from_min_size(
                    Pos2::new(timeline_left, main_bar_y),
                    Vec2::new(timeline_w, main_bar_h),
                );
                painter.rect_filled(main_bar_rect, Rounding::same(4.0), bar_bg);
                painter.rect_stroke(main_bar_rect, Rounding::same(4.0), Stroke::new(1.5_f32, line_color));

                // Date bounds markers
                let font_marker = FontId::new(11.0, FontFamily::Proportional);
                let font_title = FontId::new(12.0, FontFamily::Proportional);

                painter.text(
                    Pos2::new(timeline_left, main_bar_y + main_bar_h + 10.0),
                    egui::Align2::LEFT_TOP,
                    format!("Start: {}", min_date.format("%b %d, %Y")),
                    font_marker.clone(),
                    text_color,
                );
                painter.text(
                    Pos2::new(timeline_right, main_bar_y + main_bar_h + 10.0),
                    egui::Align2::RIGHT_TOP,
                    format!("Finish: {}", max_date.format("%b %d, %Y")),
                    font_marker.clone(),
                    text_color,
                );

                // --- PHASE SPANS ON MAIN BAR ---
                let phase_colors = [
                    Color32::from_rgb(52, 152, 219),
                    Color32::from_rgb(46, 204, 113),
                    Color32::from_rgb(155, 89, 182),
                    Color32::from_rgb(241, 196, 15),
                    Color32::from_rgb(230, 126, 34),
                ];

                for (idx, summary) in summaries.iter().enumerate() {
                    let s_offset = (summary.start_date - min_date).num_days() as f32;
                    let f_offset = (summary.finish_date - min_date).num_days() as f32;

                    let x1 = timeline_left + (s_offset / total_days) * timeline_w;
                    let x2 = timeline_left + (f_offset / total_days) * timeline_w;
                    let w = (x2 - x1).max(12.0);

                    let c = phase_colors[idx % phase_colors.len()];
                    let phase_rect = Rect::from_min_size(
                        Pos2::new(x1, main_bar_y + 4.0),
                        Vec2::new(w, main_bar_h - 8.0),
                    );
                    painter.rect_filled(phase_rect, Rounding::same(3.0), c);

                    // Label inside or above
                    painter.text(
                        Pos2::new(x1 + w * 0.5, main_bar_y + main_bar_h * 0.5),
                        egui::Align2::CENTER_CENTER,
                        &summary.name,
                        font_title.clone(),
                        Color32::WHITE,
                    );
                }

                // --- MILESTONES (Above and Below Timeline) ---
                for (idx, ms) in milestones.iter().enumerate() {
                    let ms_offset = (ms.finish_date - min_date).num_days() as f32;
                    let ms_x = timeline_left + (ms_offset / total_days) * timeline_w;

                    let is_top = idx % 2 == 0;
                    let flag_y = if is_top {
                        rect.min.y + 60.0 + (idx % 3) as f32 * 32.0
                    } else {
                        main_bar_y + main_bar_h + 50.0 + (idx % 2) as f32 * 34.0
                    };

                    // Vertical connecting pin line
                    let pin_target_y = if is_top { main_bar_y } else { main_bar_y + main_bar_h };
                    painter.line_segment(
                        [Pos2::new(ms_x, flag_y), Pos2::new(ms_x, pin_target_y)],
                        Stroke::new(1.2_f32, line_color),
                    );

                    // Diamond pin at target
                    let s = 4.0;
                    let pin_pts = vec![
                        Pos2::new(ms_x, pin_target_y - s),
                        Pos2::new(ms_x + s, pin_target_y),
                        Pos2::new(ms_x, pin_target_y + s),
                        Pos2::new(ms_x - s, pin_target_y),
                    ];
                    painter.add(egui::Shape::convex_polygon(pin_pts, milestone_badge, Stroke::NONE));

                    // Callout Card
                    let badge_text = format!("◆ {} ({})", ms.name, ms.finish_date.format("%m/%d"));
                    let badge_rect = Rect::from_center_size(
                        Pos2::new(ms_x, flag_y),
                        Vec2::new((badge_text.len() as f32) * 6.5 + 16.0, 22.0),
                    );
                    painter.rect_filled(
                        badge_rect,
                        Rounding::same(3.0),
                        if is_dark { Color32::from_rgb(45, 52, 66) } else { Color32::from_rgb(240, 245, 255) },
                    );
                    painter.rect_stroke(badge_rect, Rounding::same(3.0), Stroke::new(1.0_f32, milestone_badge));

                    painter.text(
                        badge_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        badge_text,
                        font_marker.clone(),
                        text_color,
                    );
                }
            });
    }
}
