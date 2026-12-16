use crate::model::Accent;
use eframe::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, FontId, Margin, Stroke, TextStyle, Vec2,
};
use std::sync::Arc;

#[derive(Clone)]
pub struct Palette {
    pub dark: bool,
    pub bg: Color32,
    pub surface: Color32,
    pub surface_alt: Color32,
    pub surface_soft: Color32,
    pub text: Color32,
    pub text_soft: Color32,
    pub muted: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_soft: Color32,
    pub on_accent: Color32,
    pub green: Color32,
    pub green_soft: Color32,
    pub amber: Color32,
    pub amber_soft: Color32,
    pub red: Color32,
    pub red_soft: Color32,
    pub blue: Color32,
    pub blue_soft: Color32,
    pub shadow: Color32,
    pub overlay: Color32,
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f32 * (1.0 - t) + y as f32 * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        f(a.r(), b.r()),
        f(a.g(), b.g()),
        f(a.b(), b.b()),
        f(a.a(), b.a()),
    )
}

pub fn palette(dark: bool, accent: Accent) -> Palette {
    let (accent_l, accent_d) = match accent {
        Accent::Indigo => (Color32::from_rgb(83, 102, 244), Color32::from_rgb(142, 155, 255)),
        Accent::Teal => (Color32::from_rgb(13, 148, 136), Color32::from_rgb(61, 214, 196)),
        Accent::Rose => (Color32::from_rgb(225, 63, 116), Color32::from_rgb(255, 143, 176)),
        Accent::Amber => (Color32::from_rgb(201, 112, 6), Color32::from_rgb(245, 184, 76)),
    };
    let accent = if dark { accent_d } else { accent_l };
    let bg = if dark {
        Color32::from_rgb(13, 15, 22)
    } else {
        Color32::from_rgb(246, 247, 251)
    };
    let surface = if dark {
        Color32::from_rgb(23, 26, 36)
    } else {
        Color32::from_rgb(255, 255, 255)
    };
    let surface_alt = if dark {
        Color32::from_rgb(31, 35, 48)
    } else {
        Color32::from_rgb(241, 243, 249)
    };
    let surface_soft = if dark {
        Color32::from_rgb(27, 30, 42)
    } else {
        Color32::from_rgb(248, 249, 253)
    };
    let text = if dark {
        Color32::from_rgb(239, 241, 248)
    } else {
        Color32::from_rgb(24, 27, 38)
    };
    let text_soft = if dark {
        Color32::from_rgb(199, 204, 219)
    } else {
        Color32::from_rgb(65, 71, 90)
    };
    let muted = if dark {
        Color32::from_rgb(143, 150, 169)
    } else {
        Color32::from_rgb(112, 119, 139)
    };
    let border = if dark {
        Color32::from_rgb(41, 46, 61)
    } else {
        Color32::from_rgb(229, 232, 241)
    };
    let border_strong = if dark {
        Color32::from_rgb(56, 62, 80)
    } else {
        Color32::from_rgb(211, 216, 229)
    };
    let accent_soft = if dark {
        mix(surface, accent, 0.18)
    } else {
        mix(Color32::WHITE, accent, 0.11)
    };
    let green = if dark {
        Color32::from_rgb(56, 205, 156)
    } else {
        Color32::from_rgb(11, 148, 111)
    };
    let green_soft = if dark {
        mix(surface, green, 0.16)
    } else {
        mix(Color32::WHITE, green, 0.11)
    };
    let amber = if dark {
        Color32::from_rgb(245, 183, 72)
    } else {
        Color32::from_rgb(190, 119, 7)
    };
    let amber_soft = if dark {
        mix(surface, amber, 0.16)
    } else {
        mix(Color32::WHITE, amber, 0.12)
    };
    let red = if dark {
        Color32::from_rgb(255, 122, 132)
    } else {
        Color32::from_rgb(214, 54, 73)
    };
    let red_soft = if dark {
        mix(surface, red, 0.16)
    } else {
        mix(Color32::WHITE, red, 0.10)
    };
    let blue = if dark {
        Color32::from_rgb(112, 169, 255)
    } else {
        Color32::from_rgb(37, 99, 235)
    };
    let blue_soft = if dark {
        mix(surface, blue, 0.16)
    } else {
        mix(Color32::WHITE, blue, 0.10)
    };
    let shadow = if dark {
        Color32::from_black_alpha(110)
    } else {
        Color32::from_rgba_unmultiplied(30, 40, 80, 22)
    };
    let overlay = if dark {
        Color32::from_black_alpha(160)
    } else {
        Color32::from_rgba_unmultiplied(20, 24, 40, 90)
    };
    Palette {
        dark,
        bg,
        surface,
        surface_alt,
        surface_soft,
        text,
        text_soft,
        muted,
        border,
        border_strong,
        accent,
        accent_hover: mix(accent, if dark { Color32::WHITE } else { Color32::BLACK }, 0.12),
        accent_soft,
        on_accent: if dark {
            Color32::from_rgb(14, 17, 26)
        } else {
            Color32::WHITE
        },
        green,
        green_soft,
        amber,
        amber_soft,
        red,
        red_soft,
        blue,
        blue_soft,
        shadow,
        overlay,
    }
}

pub fn display_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display".into()))
}

pub fn body_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn mono_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let mut add = |name: &str, path: &str| -> bool {
        match std::fs::read(path) {
            // Only plain faces: egui panics on data its parser cannot read, and
            // Apple/Segoe collections would otherwise take the app down.
            Ok(bytes) if crate::platform::looks_like_font(&bytes) => {
                fonts
                    .font_data
                    .insert(name.to_owned(), Arc::new(FontData::from_owned(bytes)));
                true
            }
            _ => false,
        }
    };

    let mut regular = false;
    for path in crate::platform::ui_fonts(crate::platform::FontKind::Regular) {
        if add("ui", path) {
            regular = true;
            break;
        }
    }
    let mut semibold = false;
    for path in crate::platform::ui_fonts(crate::platform::FontKind::Semibold) {
        if add("ui_semibold", path) {
            semibold = true;
            break;
        }
    }
    let mut emoji = false;
    for path in crate::platform::ui_fonts(crate::platform::FontKind::Emoji) {
        if add("ui_emoji", path) {
            emoji = true;
            break;
        }
    }
    let mut symbol = false;
    for path in crate::platform::ui_fonts(crate::platform::FontKind::Symbol) {
        if add("ui_symbol", path) {
            symbol = true;
            break;
        }
    }

    if regular {
        if let Some(list) = fonts.families.get_mut(&FontFamily::Proportional) {
            list.insert(0, "ui".to_owned());
            if emoji {
                list.push("ui_emoji".to_owned());
            }
            if symbol {
                list.push("ui_symbol".to_owned());
            }
        }
        if let Some(list) = fonts.families.get_mut(&FontFamily::Monospace) {
            list.push("ui".to_owned());
        }
    }
    let mut display_chain = Vec::new();
    if semibold {
        display_chain.push("ui_semibold".to_owned());
    }
    if regular {
        display_chain.push("ui".to_owned());
    }
    if display_chain.is_empty() {
        display_chain = vec!["Ubuntu-Light".to_owned()];
    }
    fonts
        .families
        .insert(FontFamily::Name("display".into()), display_chain);
    ctx.set_fonts(fonts);
}

pub fn apply(ctx: &egui::Context, p: &Palette, scale: f32) {
    let mut v = if p.dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    v.dark_mode = p.dark;
    v.panel_fill = p.bg;
    v.window_fill = p.surface;
    v.window_stroke = Stroke::new(1.0, p.border);
    v.window_corner_radius = egui::CornerRadius::same(18);
    v.menu_corner_radius = egui::CornerRadius::same(12);
    v.faint_bg_color = p.surface_alt;
    v.extreme_bg_color = p.surface_alt;
    v.text_edit_bg_color = Some(p.surface_alt);
    v.override_text_color = Some(p.text);
    v.weak_text_color = Some(p.muted);
    v.hyperlink_color = p.accent;
    v.warn_fg_color = p.amber;
    v.error_fg_color = p.red;
    v.selection.bg_fill = p.accent_soft;
    v.selection.stroke = Stroke::new(1.0, p.accent);
    v.window_shadow = egui::epaint::Shadow {
        offset: [0, 10],
        blur: 30,
        spread: 0,
        color: p.shadow,
    };
    v.popup_shadow = egui::epaint::Shadow {
        offset: [0, 6],
        blur: 18,
        spread: 0,
        color: p.shadow,
    };
    v.widgets.noninteractive.bg_fill = p.surface;
    v.widgets.noninteractive.weak_bg_fill = p.surface;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text_soft);
    v.widgets.noninteractive.corner_radius = egui::CornerRadius::same(10);
    v.widgets.inactive.bg_fill = p.surface_alt;
    v.widgets.inactive.weak_bg_fill = p.surface_alt;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, p.border);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text);
    v.widgets.inactive.corner_radius = egui::CornerRadius::same(10);
    v.widgets.hovered.bg_fill = p.surface_alt;
    v.widgets.hovered.weak_bg_fill = p.surface_alt;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, p.border_strong);
    v.widgets.hovered.fg_stroke = Stroke::new(1.5, p.text);
    v.widgets.hovered.corner_radius = egui::CornerRadius::same(10);
    v.widgets.active.bg_fill = p.accent_soft;
    v.widgets.active.weak_bg_fill = p.accent_soft;
    v.widgets.active.bg_stroke = Stroke::new(1.0, p.accent);
    v.widgets.active.fg_stroke = Stroke::new(1.5, p.text);
    v.widgets.active.corner_radius = egui::CornerRadius::same(10);
    v.widgets.open.bg_fill = p.surface_alt;
    v.widgets.open.weak_bg_fill = p.surface_alt;
    v.widgets.open.bg_stroke = Stroke::new(1.0, p.border_strong);
    v.widgets.open.fg_stroke = Stroke::new(1.0, p.text);
    v.widgets.open.corner_radius = egui::CornerRadius::same(10);
    v.button_frame = true;
    v.slider_trailing_fill = true;

    ctx.set_theme(if p.dark {
        egui::ThemePreference::Dark
    } else {
        egui::ThemePreference::Light
    });
    ctx.set_visuals(v.clone());
    ctx.all_styles_mut(move |style| {
        style.visuals = v.clone();
        style.spacing.item_spacing = Vec2::new(10.0, 10.0);
        style.spacing.button_padding = Vec2::new(16.0, 9.0);
        style.spacing.interact_size = Vec2::new(40.0, 34.0);
        style.spacing.window_margin = Margin::same(18);
        style.spacing.menu_margin = Margin::same(8);
        style.spacing.indent = 18.0;
        style.spacing.scroll.bar_width = 9.0;
        style.spacing.scroll.floating = true;
        style.spacing.scroll.bar_inner_margin = 4.0;

        let body = 15.0 * scale;
        style.text_styles.insert(
            TextStyle::Heading,
            FontId::new(28.0 * scale, FontFamily::Name("display".into())),
        );
        style
            .text_styles
            .insert(TextStyle::Body, FontId::new(body, FontFamily::Proportional));
        style
            .text_styles
            .insert(TextStyle::Button, FontId::new(body, FontFamily::Proportional));
        style.text_styles.insert(
            TextStyle::Small,
            FontId::new(12.5 * scale, FontFamily::Proportional),
        );
        style.text_styles.insert(
            TextStyle::Monospace,
            FontId::new(13.5 * scale, FontFamily::Monospace),
        );
    });
}
pub fn grade_color(p: &Palette, rating: u8) -> Color32 {
    match rating {
        1 => p.red,
        2 => p.amber,
        3 => p.green,
        _ => p.blue,
    }
}

pub fn grade_soft(p: &Palette, rating: u8) -> Color32 {
    match rating {
        1 => p.red_soft,
        2 => p.amber_soft,
        3 => p.green_soft,
        _ => p.blue_soft,
    }
}
