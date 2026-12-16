use crate::theme::{self, Palette};
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Frame, Layout, Margin, Response, RichText,
    Sense, Stroke, StrokeKind, TextEdit, Ui, Vec2,
};

pub fn card_frame(p: &Palette) -> Frame {
    Frame::NONE
        .fill(p.surface)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(18))
        .inner_margin(Margin::same(20))
        .shadow(egui::epaint::Shadow {
            offset: [0, 4],
            blur: 16,
            spread: 0,
            color: p.shadow,
        })
}

pub fn card<R>(ui: &mut Ui, p: &Palette, add: impl FnOnce(&mut Ui) -> R) -> R {
    card_frame(p).show(ui, add).inner
}

pub fn fixed_width<R>(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let width = width.max(1.0);
    ui.scope(|ui| {
        ui.set_min_width(width);
        ui.set_max_width(width);
        add(ui)
    })
    .inner
}

pub fn soft_frame(p: &Palette, radius: u8) -> Frame {
    Frame::NONE
        .fill(p.surface_alt)
        .corner_radius(CornerRadius::same(radius))
        .inner_margin(Margin::same(12))
}

pub fn primary_button(ui: &mut Ui, p: &Palette, text: &str) -> Response {
    let button = egui::Button::new(
        RichText::new(text)
            .color(p.on_accent)
            .font(theme::display_font(15.0)),
    )
    .fill(p.accent)
    .stroke(Stroke::NONE)
    .corner_radius(CornerRadius::same(12))
    .min_size(Vec2::new(0.0, 42.0));
    ui.add(button).on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn primary_button_sized(ui: &mut Ui, p: &Palette, text: &str, width: f32) -> Response {
    let button = egui::Button::new(
        RichText::new(text)
            .color(p.on_accent)
            .font(theme::display_font(15.0)),
    )
    .fill(p.accent)
    .stroke(Stroke::NONE)
    .corner_radius(CornerRadius::same(12))
    .min_size(Vec2::new(width, 42.0));
    ui.add(button).on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn secondary_button(ui: &mut Ui, p: &Palette, text: &str) -> Response {
    let button = egui::Button::new(RichText::new(text).color(p.text).font(theme::body_font(14.5)))
        .fill(p.surface_alt)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(12))
        .min_size(Vec2::new(0.0, 40.0));
    ui.add(button).on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn ghost_button(ui: &mut Ui, p: &Palette, text: &str) -> Response {
    let button = egui::Button::new(RichText::new(text).color(p.text_soft).font(theme::body_font(14.0)))
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(10));
    ui.add(button).on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn icon_button(ui: &mut Ui, p: &Palette, icon: &str, tooltip: &str) -> Response {
    let button = egui::Button::new(RichText::new(icon).color(p.text_soft).font(theme::body_font(17.0)))
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(10))
        .min_size(Vec2::new(36.0, 36.0));
    ui.add(button)
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tooltip)
}

pub fn pill(ui: &mut Ui, p: &Palette, text: &str, fg: Color32, bg: Color32) -> Response {
    Frame::NONE
        .fill(bg)
        .corner_radius(CornerRadius::same(99))
        .inner_margin(Margin::symmetric(10, 4))
        .show(ui, |ui| {
            ui.label(RichText::new(text).color(fg).font(theme::body_font(12.0)));
        })
        .response
}

pub fn nav_item(ui: &mut Ui, p: &Palette, icon: &str, label: &str, selected: bool) -> Response {
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 44.0), Sense::click());
    let bg = if selected {
        p.accent_soft
    } else if resp.hovered() {
        p.surface_alt
    } else {
        Color32::TRANSPARENT
    };
    if bg != Color32::TRANSPARENT {
        ui.painter().rect_filled(rect, 12.0, bg);
    }
    let fg = if selected { p.accent } else { p.text_soft };
    ui.painter().text(
        rect.left_center() + Vec2::new(14.0, 0.0),
        Align2::LEFT_CENTER,
        icon,
        theme::body_font(17.0),
        fg,
    );
    ui.painter().text(
        rect.left_center() + Vec2::new(42.0, 0.0),
        Align2::LEFT_CENTER,
        label,
        theme::body_font(14.5),
        if selected { p.accent } else { p.text },
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn paint_stat_card(
    ui: &mut Ui,
    p: &Palette,
    label: &str,
    value: &str,
    sub: &str,
    color: Color32,
    width: f32,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width.max(80.0), 96.0), Sense::hover());
    let painter = ui.painter();
    painter.add(
        egui::epaint::Shadow {
            offset: [0, 3],
            blur: 12,
            spread: 0,
            color: p.shadow,
        }
        .as_shape(rect, 16.0),
    );
    painter.rect_filled(rect, 16.0, p.surface);
    painter.rect_stroke(
        rect,
        16.0,
        Stroke::new(1.0, p.border),
        StrokeKind::Inside,
    );
    painter.circle_filled(rect.left_top() + Vec2::new(20.0, 22.0), 4.0, color);
    painter.text(
        rect.left_top() + Vec2::new(32.0, 22.0),
        Align2::LEFT_CENTER,
        label,
        theme::body_font(11.5),
        p.muted,
    );
    painter.text(
        rect.left_top() + Vec2::new(18.0, 54.0),
        Align2::LEFT_CENTER,
        value,
        theme::display_font(27.0),
        p.text,
    );
    painter.text(
        rect.left_bottom() + Vec2::new(18.0, -14.0),
        Align2::LEFT_CENTER,
        sub,
        theme::body_font(10.0),
        p.muted,
    );
    resp
}

pub fn stat_card(
    ui: &mut Ui,
    p: &Palette,
    label: &str,
    value: &str,
    sub: &str,
    color: Color32,
) {
    let w = ui.available_width();
    ui.set_min_width(w);
    card_frame(p)
        .inner_margin(Margin::same(18))
        .show(ui, |ui| {
            ui.set_min_height(96.0);
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                ui.painter().circle_filled(rect.center(), 4.5, color);
                ui.add_space(2.0);
                ui.label(
                    RichText::new(label)
                        .color(p.muted)
                        .font(theme::body_font(12.5)),
                );
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new(value)
                    .color(p.text)
                    .font(theme::display_font(30.0)),
            );
            if !sub.is_empty() {
                ui.label(
                    RichText::new(sub)
                        .color(p.muted)
                        .font(theme::body_font(11.5)),
                );
            }
        });
}

pub fn progress(ui: &mut Ui, p: &Palette, fraction: f32, color: Color32, height: f32) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let radius = height / 2.0;
    ui.painter().rect_filled(rect, radius, p.surface_alt);
    let w = width * fraction.clamp(0.0, 1.0);
    if w > 0.5 {
        let bar = egui::Rect::from_min_size(rect.min, Vec2::new(w.max(height), height));
        ui.painter().rect_filled(bar, radius, color);
    }
}

pub fn ring(
    ui: &mut Ui,
    p: &Palette,
    fraction: f32,
    size: f32,
    color: Color32,
    center: &str,
    sub: &str,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let center_pos = rect.center();
    let radius = size / 2.0 - 7.0;
    ui.painter()
        .circle_stroke(center_pos, radius, Stroke::new(7.0, p.surface_alt));
    let frac = fraction.clamp(0.0, 1.0);
    if frac > 0.001 {
        let steps = 72;
        let points: Vec<egui::Pos2> = (0..=steps)
            .map(|i| {
                let a = -std::f32::consts::FRAC_PI_2
                    + frac * std::f32::consts::TAU * (i as f32 / steps as f32);
                center_pos + Vec2::new(a.cos(), a.sin()) * radius
            })
            .collect();
        ui.painter()
            .add(egui::Shape::line(points, Stroke::new(7.0, color)));
    }
    ui.painter().text(
        center_pos - Vec2::new(0.0, if sub.is_empty() { 0.0 } else { 7.0 }),
        Align2::CENTER_CENTER,
        center,
        theme::display_font(size * 0.24),
        p.text,
    );
    if !sub.is_empty() {
        ui.painter().text(
            center_pos + Vec2::new(0.0, size * 0.13),
            Align2::CENTER_CENTER,
            sub,
            theme::body_font(10.5),
            p.muted,
        );
    }
}

pub fn logo(ui: &mut Ui, p: &Palette, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same((size * 0.28) as u8), p.accent);
    let card = egui::Rect::from_center_size(
        rect.center() + Vec2::new(-size * 0.06, -size * 0.02),
        Vec2::new(size * 0.46, size * 0.35),
    );
    painter.rect_filled(
        card,
        CornerRadius::same((size * 0.08) as u8),
        p.on_accent,
    );
    painter.line_segment(
        [
            card.left_top() + Vec2::new(size * 0.08, size * 0.12),
            card.right_top() + Vec2::new(-size * 0.08, size * 0.12),
        ],
        Stroke::new(size * 0.035, p.accent),
    );
    painter.line_segment(
        [
            card.left_top() + Vec2::new(size * 0.08, size * 0.24),
            card.right_top() + Vec2::new(-size * 0.18, size * 0.24),
        ],
        Stroke::new(size * 0.035, p.accent),
    );
    painter.circle_filled(
        rect.center() + Vec2::new(size * 0.22, size * 0.22),
        size * 0.07,
        p.on_accent,
    );
}

pub fn section_title(ui: &mut Ui, p: &Palette, title: &str, sub: &str) {
    ui.label(
        RichText::new(title)
            .color(p.text)
            .font(theme::display_font(19.0)),
    );
    if !sub.is_empty() {
        ui.add_space(-4.0);
        ui.label(RichText::new(sub).color(p.muted).font(theme::body_font(12.5)));
    }
}

pub fn divider(ui: &mut Ui, p: &Palette) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, p.border);
}

pub fn search_box(ui: &mut Ui, p: &Palette, text: &mut String, hint: &str, width: f32) -> Response {
    let frame = Frame::NONE
        .fill(p.surface_alt)
        .corner_radius(CornerRadius::same(12))
        .stroke(Stroke::new(1.0, p.border))
        .inner_margin(Margin::symmetric(12, 8));
    let mut inner = None;
    frame.show(ui, |ui| {
        ui.set_width(width);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("⌕")
                    .color(p.muted)
                    .font(theme::body_font(17.0)),
            );
            let r = ui.add(
                TextEdit::singleline(text)
                    .hint_text(RichText::new(hint).color(p.muted))
                    .frame(Frame::NONE)
                    .desired_width(width - 38.0)
                    .text_color(p.text),
            );
            inner = Some(r);
        });
    });
    inner.unwrap_or_else(|| ui.allocate_response(Vec2::ZERO, Sense::hover()))
}

pub fn empty_state(
    ui: &mut Ui,
    p: &Palette,
    icon: &str,
    title: &str,
    body: &str,
    add: impl FnOnce(&mut Ui),
) {
    ui.add_space(28.0);
    ui.vertical_centered(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(64.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 32.0, p.accent_soft);
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            icon,
            theme::body_font(26.0),
            p.accent,
        );
        ui.add_space(14.0);
        ui.label(
            RichText::new(title)
                .color(p.text)
                .font(theme::display_font(20.0)),
        );
        ui.add_space(2.0);
        ui.label(RichText::new(body).color(p.muted).font(theme::body_font(13.5)));
        ui.add_space(12.0);
        add(ui);
    });
    ui.add_space(20.0);
}

pub fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f32 * (1.0 - t) + y as f32 * t) as u8;
    Color32::from_rgba_unmultiplied(
        f(a.r(), b.r()),
        f(a.g(), b.g()),
        f(a.b(), b.b()),
        f(a.a(), b.a()),
    )
}

pub fn heatmap(ui: &mut Ui, p: &Palette, data: &[(i64, i32)], weeks: usize) -> Response {
    let cell = 13.0;
    let gap = 3.5;
    let step = cell + gap;
    let left = 22.0;
    let top = 20.0;
    let height = top + 7.0 * step + 2.0;
    let width = left + weeks as f32 * step + 2.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter();
    let max = data.iter().map(|d| d.1).max().unwrap_or(0).max(1);
    let today = crate::model::today();
    let start = today - (weeks as i64 * 7 - 1);
    let start = start - crate::model::weekday_from_days(start) as i64;
    let mut lookup = std::collections::HashMap::new();
    for (d, n) in data {
        lookup.insert(*d, *n);
    }
    // Month labels
    let mut last_month = 0;
    for w in 0..weeks {
        let day = start + w as i64 * 7;
        let (_, month, _) = crate::model::civil_from_days(day);
        if month != last_month && (w == 0 || w % 4 == 0) {
            painter.text(
                egui::pos2(rect.left() + left + w as f32 * step, rect.top() + 3.0),
                Align2::LEFT_TOP,
                &crate::model::format_day_short(day)[..3.min(crate::model::format_day_short(day).len())],
                theme::body_font(9.5),
                p.muted,
            );
            last_month = month;
        }
    }
    for row in 0..7 {
        if row == 0 || row == 2 || row == 4 {
            painter.text(
                egui::pos2(rect.left() + 2.0, rect.top() + top + row as f32 * step + cell / 2.0),
                Align2::LEFT_CENTER,
                match row {
                    0 => "Mo",
                    2 => "Mi",
                    _ => "Fr",
                },
                theme::body_font(9.0),
                p.muted,
            );
        }
        for col in 0..weeks {
            let day = start + col as i64 * 7 + row as i64;
            if day > today {
                continue;
            }
            let count = *lookup.get(&day).unwrap_or(&0);
            let color = if count <= 0 {
                p.surface_alt
            } else {
                let t = (count as f32 / max as f32).sqrt().clamp(0.18, 1.0);
                blend(p.accent_soft, p.accent, t)
            };
            let min = egui::pos2(
                rect.left() + left + col as f32 * step,
                rect.top() + top + row as f32 * step,
            );
            let cr = egui::Rect::from_min_size(min, Vec2::splat(cell));
            painter.rect_filled(cr, 3.0, color);
        }
    }
    let mut response = response;
    if let Some(pos) = response.hover_pos() {
        if pos.x > rect.left() + left && pos.y > rect.top() + top {
            let col = ((pos.x - rect.left() - left) / step).floor() as i64;
            let row = ((pos.y - rect.top() - top) / step).floor() as i64;
            if (0..weeks as i64).contains(&col) && (0..7).contains(&row) {
                let day = start + col * 7 + row;
                if day <= today {
                    let count = *lookup.get(&day).unwrap_or(&0);
                    response = response.on_hover_text(format!(
                        "{}: {} Wiederholungen",
                        crate::model::format_day_long(day),
                        count
                    ));
                }
            }
        }
    }
    response
}

pub fn bar_chart(
    ui: &mut Ui,
    p: &Palette,
    values: &[(String, i32)],
    height: f32,
    color: Color32,
) -> Response {
    let width = ui.available_width().max(120.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter();
    let n = values.len().max(1);
    let max = values.iter().map(|v| v.1).max().unwrap_or(0).max(1);
    let pad_bottom = 20.0;
    let chart_h = height - pad_bottom - 8.0;
    painter.line_segment(
        [
            egui::pos2(rect.left(), rect.bottom() - pad_bottom),
            egui::pos2(rect.right(), rect.bottom() - pad_bottom),
        ],
        Stroke::new(1.0, p.border),
    );
    let slot = width / n as f32;
    let bar_w = (slot * 0.56).max(3.0);
    for (i, (label, value)) in values.iter().enumerate() {
        let h = (chart_h * (*value as f32 / max as f32)).max(if *value > 0 { 3.0 } else { 0.0 });
        let x = rect.left() + slot * i as f32 + (slot - bar_w) / 2.0;
        let top = rect.bottom() - pad_bottom - h;
        let bar = egui::Rect::from_min_max(
            egui::pos2(x, top),
            egui::pos2(x + bar_w, rect.bottom() - pad_bottom),
        );
        let c = if *value == 0 { p.surface_alt } else { color };
        painter.rect_filled(bar, CornerRadius::same(4), c);
        if i % ((n / 6).max(1)) == 0 || i + 1 == n {
            painter.text(
                egui::pos2(x + bar_w / 2.0, rect.bottom() - pad_bottom + 6.0),
                Align2::CENTER_TOP,
                label,
                theme::body_font(9.5),
                p.muted,
            );
        }
    }
    // max label
    painter.text(
        egui::pos2(rect.right(), rect.top() + 2.0),
        Align2::RIGHT_TOP,
        max.to_string(),
        theme::body_font(10.0),
        p.muted,
    );
    let mut response = response;
    if let Some(pos) = response.hover_pos() {
        let idx = ((pos.x - rect.left()) / slot).floor() as usize;
        if idx < values.len() {
            response = response.on_hover_text(format!(
                "{}: {}",
                values[idx].0, values[idx].1
            ));
        }
    }
    response
}

pub fn sparkline(ui: &mut Ui, p: &Palette, values: &[i32], height: f32, color: Color32) {
    let width = ui.available_width().max(60.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let max = values.iter().copied().max().unwrap_or(0).max(1) as f32;
    let n = values.len();
    if n < 2 {
        return;
    }
    let points: Vec<egui::Pos2> = values
        .iter()
        .enumerate()
        .map(|(i, v)| {
            egui::pos2(
                rect.left() + rect.width() * i as f32 / (n - 1) as f32,
                rect.bottom() - 3.0 - (rect.height() - 8.0) * (*v as f32 / max),
            )
        })
        .collect();
    ui.painter()
        .add(egui::Shape::line(points.clone(), Stroke::new(2.0, color)));
    let area = egui::Shape::convex_polygon(
        {
            let mut v = points.clone();
            v.push(egui::pos2(rect.right(), rect.bottom()));
            v.push(egui::pos2(rect.left(), rect.bottom()));
            v
        },
        color.gamma_multiply(0.10),
        Stroke::NONE,
    );
    ui.painter().add(area);
}

pub fn field_label(ui: &mut Ui, p: &Palette, text: &str) {
    ui.label(
        RichText::new(text)
            .color(p.muted)
            .font(theme::body_font(11.5)),
    );
}

pub fn text_input(ui: &mut Ui, p: &Palette, text: &mut String, hint: &str, width: f32) -> Response {
    Frame::NONE
        .fill(p.surface_alt)
        .corner_radius(CornerRadius::same(10))
        .stroke(Stroke::new(1.0, p.border))
        .inner_margin(Margin::symmetric(10, 7))
        .show(ui, |ui| {
            ui.add(
                TextEdit::singleline(text)
                    .hint_text(RichText::new(hint).color(p.muted))
                    .frame(Frame::NONE)
                    .desired_width(width)
                    .text_color(p.text),
            )
        })
        .inner
}

pub fn selectable_tag(ui: &mut Ui, p: &Palette, text: &str, selected: bool) -> Response {
    let button = egui::Button::new(
        RichText::new(text)
            .color(if selected { p.accent } else { p.text_soft })
            .font(theme::body_font(12.5)),
    )
    .fill(if selected { p.accent_soft } else { p.surface_alt })
    .stroke(Stroke::new(
        1.0,
        if selected { p.accent } else { p.border },
    ))
    .corner_radius(CornerRadius::same(99));
    ui.add(button)
}

pub fn stack_bar(ui: &mut Ui, p: &Palette, parts: &[(f32, Color32)], height: f32) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let total: f32 = parts.iter().map(|p| p.0).sum::<f32>().max(0.001);
    let mut x = rect.left();
    for (value, color) in parts {
        let w = width * (*value / total);
        if w > 0.0 {
            let r = egui::Rect::from_min_size(egui::pos2(x, rect.top()), Vec2::new(w, height));
            ui.painter().rect_filled(r, 0.0, *color);
            x += w;
        }
    }
    ui.painter()
        .rect_stroke(rect, 0.0, Stroke::new(1.0, p.border), StrokeKind::Inside);
}

pub fn segmented(
    ui: &mut Ui,
    p: &Palette,
    options: &[&str],
    selected: &mut usize,
) {
    ui.horizontal(|ui| {
        for (i, option) in options.iter().enumerate() {
            let sel = *selected == i;
            let button = egui::Button::new(
                RichText::new(*option)
                    .color(if sel { p.text } else { p.muted })
                    .font(theme::body_font(13.0)),
            )
            .fill(if sel { p.surface } else { Color32::TRANSPARENT })
            .stroke(if sel {
                Stroke::new(1.0, p.border)
            } else {
                Stroke::NONE
            })
            .corner_radius(CornerRadius::same(9));
            if ui.add(button).clicked() {
                *selected = i;
            }
        }
    });
}

pub fn labeled_row(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui)) {
    ui.vertical(|ui| {
        ui.label(RichText::new(label).size(12.0).color(ui.visuals().weak_text_color()));
        add(ui);
    });
}

pub fn hsep(ui: &mut Ui, points: f32) {
    ui.add_space(points);
}

pub fn right_aligned<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.with_layout(Layout::right_to_left(Align::Center), add).inner
}

pub fn center<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.with_layout(Layout::top_down(Align::Center), add).inner
}

pub fn icon_color(p: &Palette, icon: &str, color: Color32) -> RichText {
    RichText::new(icon).color(color).font(FontId::new(16.0, egui::FontFamily::Proportional))
}
