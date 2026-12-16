use crate::model::{html_to_plain, Collection, Note, NoteType};
use crate::theme::{self, Palette};
use crate::ui::widgets;
use eframe::egui::{
    self, Align, Color32, FontId, Frame, Margin, RichText, Stroke, TextureHandle, TextureOptions, Ui,
    Vec2,
};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Default)]
pub struct MediaCache {
    map: HashMap<String, Option<(TextureHandle, [usize; 2])>>,
}

impl MediaCache {
    pub fn get(
        &mut self,
        ctx: &egui::Context,
        name: &str,
        dir: &PathBuf,
    ) -> Option<(TextureHandle, [usize; 2])> {
        let clean = name
            .trim()
            .trim_matches('"')
            .trim_start_matches("file://")
            .replace("%20", " ");
        let file = std::path::Path::new(&clean)
            .file_name()
            .map(|f| f.to_string_lossy().to_string())
            .unwrap_or(clean.clone());
        if let Some(entry) = self.map.get(&file) {
            return entry.clone();
        }
        let path = dir.join(&file);
        let loaded = match image::open(&path) {
            Ok(img) => {
                let rgba = img.to_rgba8();
                let (w, h) = rgba.dimensions();
                let color = egui::ColorImage::from_rgba_unmultiplied(
                    [w as usize, h as usize],
                    rgba.as_raw(),
                );
                let tex = ctx.load_texture(&file, color, TextureOptions::LINEAR);
                Some((tex, [w as usize, h as usize]))
            }
            Err(_) => None,
        };
        self.map.insert(file, loaded.clone());
        loaded
    }

    pub fn contains(&mut self, name: &str) -> bool {
        self.map
            .get(name)
            .map(|v| v.is_some())
            .unwrap_or_else(|| Collection::media_dir().join(name).exists())
    }
}

#[derive(Clone, Default)]
pub struct InlineStyle {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub code: bool,
    pub color: Option<Color32>,
    pub size: Option<f32>,
}

#[derive(Clone)]
enum Block {
    Text(Vec<(String, InlineStyle)>),
    Image(String, String),
    Audio(String),
    Rule,
}

fn decode_entities(text: &str) -> String {
    text.replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&mdash;", "—")
        .replace("&ndash;", "–")
        .replace("&hellip;", "…")
}

fn tag_attr(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_lowercase();
    let idx = lower.find(&format!("{name}="))?;
    let rest = &tag[idx + name.len() + 1..];
    let rest = rest.trim_start();
    if let Some(stripped) = rest.strip_prefix('"') {
        return stripped.split('"').next().map(|s| s.to_string());
    }
    if let Some(stripped) = rest.strip_prefix('\'') {
        return stripped.split('\'').next().map(|s| s.to_string());
    }
    rest.split(|c: char| c.is_whitespace() || c == '>')
        .next()
        .map(|s| s.to_string())
}

fn parse_color(value: &str) -> Option<Color32> {
    let v = value.trim();
    if let Some(hex) = v.strip_prefix('#') {
        let h = hex.trim();
        if h.len() == 3 {
            let r = u8::from_str_radix(&h[0..1].repeat(2), 16).ok()?;
            let g = u8::from_str_radix(&h[1..2].repeat(2), 16).ok()?;
            let b = u8::from_str_radix(&h[2..3].repeat(2), 16).ok()?;
            return Some(Color32::from_rgb(r, g, b));
        }
        if h.len() >= 6 {
            let r = u8::from_str_radix(&h[0..2], 16).ok()?;
            let g = u8::from_str_radix(&h[2..4], 16).ok()?;
            let b = u8::from_str_radix(&h[4..6], 16).ok()?;
            return Some(Color32::from_rgb(r, g, b));
        }
    }
    match v.to_lowercase().as_str() {
        "red" => Some(Color32::from_rgb(214, 54, 73)),
        "green" => Some(Color32::from_rgb(11, 148, 111)),
        "blue" => Some(Color32::from_rgb(37, 99, 235)),
        "orange" => Some(Color32::from_rgb(201, 112, 6)),
        "purple" => Some(Color32::from_rgb(124, 58, 237)),
        "gray" | "grey" => Some(Color32::from_rgb(112, 119, 139)),
        "black" => Some(Color32::from_rgb(20, 22, 30)),
        "white" => Some(Color32::WHITE),
        _ => None,
    }
}

fn parse_html(html: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut current: Vec<(String, InlineStyle)> = Vec::new();
    let mut style = InlineStyle::default();
    let mut stack: Vec<InlineStyle> = Vec::new();
    let mut text = String::new();
    let chars: Vec<char> = html.chars().collect();
    let mut i = 0;

    let flush_text = |text: &mut String, current: &mut Vec<(String, InlineStyle)>, style: &InlineStyle| {
        if !text.is_empty() {
            current.push((decode_entities(text), style.clone()));
            text.clear();
        }
    };
    let flush_block = |current: &mut Vec<(String, InlineStyle)>, blocks: &mut Vec<Block>| {
        if !current.is_empty() {
            let take = std::mem::take(current);
            blocks.push(Block::Text(take));
        }
    };

    while i < chars.len() {
        let c = chars[i];
        if c == '<' {
            let mut j = i + 1;
            while j < chars.len() && chars[j] != '>' {
                j += 1;
            }
            if j >= chars.len() {
                text.push('<');
                i += 1;
                continue;
            }
            let raw: String = chars[i + 1..j].iter().collect();
            let tag = raw.trim().to_string();
            let lower = tag.to_lowercase();
            flush_text(&mut text, &mut current, &style);
            if lower.starts_with("img") {
                let src = tag_attr(&tag, "src").unwrap_or_default();
                let alt = tag_attr(&tag, "alt").unwrap_or_default();
                flush_block(&mut current, &mut blocks);
                blocks.push(Block::Image(src, alt));
            } else if lower.starts_with("hr") {
                flush_block(&mut current, &mut blocks);
                blocks.push(Block::Rule);
            } else if lower.starts_with("br") {
                text.push('\n');
            } else if lower.starts_with("li") {
                text.push_str("\n• ");
            } else if lower.starts_with("ul") || lower.starts_with("ol") {
                text.push('\n');
            } else if lower.starts_with("div")
                || lower.starts_with("p")
                || lower.starts_with("h1")
                || lower.starts_with("h2")
                || lower.starts_with("h3")
                || lower.starts_with("tr")
                || lower.starts_with("blockquote")
            {
                if !text.ends_with('\n') && !text.is_empty() {
                    text.push('\n');
                }
            } else if lower.starts_with("b")
                || lower.starts_with("strong")
                || lower.starts_with("i")
                || lower.starts_with("em")
                || lower.starts_with("u")
                || lower.starts_with("code")
                || lower.starts_with("span")
                || lower.starts_with("font")
                || lower.starts_with("a")
                || lower.starts_with("sup")
                || lower.starts_with("sub")
            {
                stack.push(style.clone());
                if lower.starts_with('b') || lower.starts_with("strong") {
                    style.bold = true;
                } else if lower.starts_with('i') || lower.starts_with("em") {
                    style.italic = true;
                } else if lower.starts_with('u') {
                    style.underline = true;
                } else if lower.starts_with("code") {
                    style.code = true;
                } else if lower.starts_with('a') {
                    style.underline = true;
                    style.color = Some(Color32::from_rgb(83, 102, 244));
                }
                if lower.contains("style=") {
                    if let Some(s) = tag_attr(&tag, "style") {
                        for part in s.split(';') {
                            let mut kv = part.splitn(2, ':');
                            let k = kv.next().unwrap_or("").trim().to_lowercase();
                            let v = kv.next().unwrap_or("").trim();
                            if k == "color" {
                                style.color = parse_color(v);
                            } else if k == "font-weight"
                                && (v == "bold" || v.parse::<u32>().unwrap_or(0) >= 600)
                            {
                                style.bold = true;
                            } else if k == "font-style" && v == "italic" {
                                style.italic = true;
                            } else if k == "text-decoration" && v.contains("underline") {
                                style.underline = true;
                            } else if k == "font-size" {
                                if let Some(px) = v.strip_suffix("px") {
                                    if let Ok(n) = px.parse::<f32>() {
                                        style.size = Some(n.clamp(10.0, 40.0));
                                    }
                                }
                            }
                        }
                    }
                }
                if lower.starts_with("font") {
                    if let Some(color) = tag_attr(&tag, "color") {
                        style.color = parse_color(&color);
                    }
                }
            } else if lower.starts_with('/') {
                if lower.starts_with("/div")
                    || lower.starts_with("/p")
                    || lower.starts_with("/h")
                    || lower.starts_with("/li")
                    || lower.starts_with("/tr")
                {
                    text.push('\n');
                }
                if !stack.is_empty() {
                    style = stack.pop().unwrap();
                }
            }
            i = j + 1;
            continue;
        }
        if c == '[' {
            let prefix: String = chars[i..(i + 7).min(chars.len())].iter().collect();
            if prefix == "[sound:" {
                let mut end = i + 7;
                while end < chars.len() && chars[end] != ']' {
                    end += 1;
                }
                if end < chars.len() {
                    let name: String = chars[i + 7..end].iter().collect();
                    flush_text(&mut text, &mut current, &style);
                    flush_block(&mut current, &mut blocks);
                    blocks.push(Block::Audio(name));
                    i = end + 1;
                    continue;
                }
            }
        }
        text.push(c);
        i += 1;
    }
    flush_text(&mut text, &mut current, &style);
    flush_block(&mut current, &mut blocks);
    blocks
}

fn format_for(p: &Palette, style: &InlineStyle, base: f32) -> egui::TextFormat {
    let mut f = egui::TextFormat {
        font_id: if style.code {
            FontId::new((base - 1.0).max(11.0), egui::FontFamily::Monospace)
        } else {
            theme::body_font(if style.bold {
                base + 0.2
            } else {
                base
            })
        },
        color: style.color.unwrap_or(p.text),
        italics: style.italic,
        underline: if style.underline {
            Stroke::new(1.0, style.color.unwrap_or(p.text))
        } else {
            Stroke::NONE
        },
        ..Default::default()
    };
    if let Some(size) = style.size {
        f.font_id = FontId::new(size * (base / 18.0), f.font_id.family.clone());
    }
    if style.code {
        f.background = p.surface_alt;
        f.background_corner_radius = egui::CornerRadius::same(4);
        f.background_margin = Margin::symmetric(4, 2);
    }
    f
}

pub fn render_html(
    ui: &mut Ui,
    p: &Palette,
    html: &str,
    media: &mut MediaCache,
    max_width: f32,
    base_size: f32,
) {
    let blocks = parse_html(html);
    let width = max_width.min(ui.available_width()).max(120.0);
    for block in blocks {
        match block {
            Block::Text(runs) => {
                let mut job = egui::text::LayoutJob::default();
                job.wrap.max_width = width;
                job.halign = Align::LEFT;
                for (text, style) in runs {
                    if text.is_empty() {
                        continue;
                    }
                    job.append(&text, 0.0, format_for(p, &style, base_size));
                }
                if job.text.trim().is_empty() {
                    continue;
                }
                ui.add(egui::Label::new(job).selectable(false).wrap());
                ui.add_space(3.0);
            }
            Block::Image(src, alt) => {
                if let Some((tex, [w, h])) = media.get(ui.ctx(), &src, &Collection::media_dir()) {
                    let max_h = 360.0;
                    let scale = (width / w as f32)
                        .min(max_h / h as f32)
                        .min(1.0);
                    let size = Vec2::new(w as f32 * scale, h as f32 * scale);
                    ui.vertical_centered(|ui| {
                        ui.add(
                            egui::Image::new(&tex)
                                .fit_to_exact_size(size)
                                .corner_radius(10.0),
                        );
                    });
                } else {
                    let label = if alt.is_empty() { src.clone() } else { alt };
                    Frame::NONE
                        .fill(p.surface_alt)
                        .corner_radius(10.0)
                        .stroke(Stroke::new(1.0, p.border))
                        .inner_margin(Margin::same(12))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(format!("▧  {label}"))
                                    .color(p.muted)
                                    .font(theme::body_font(12.5)),
                            );
                        });
                }
                ui.add_space(4.0);
            }
            Block::Audio(name) => {
                widgets::pill(
                    ui,
                    p,
                    &format!("♪  {name}"),
                    p.accent,
                    p.accent_soft,
                );
                ui.add_space(4.0);
            }
            Block::Rule => {
                widgets::divider(ui, p);
                ui.add_space(6.0);
            }
        }
    }
}

pub fn plain(html: &str) -> String {
    html_to_plain(html)
}

// ---------------------------------------------------------------------------
// Card template expansion for display
// ---------------------------------------------------------------------------

fn expand_conditionals(text: &str, nt: &NoteType, note: &Note) -> String {
    let mut out = text.to_string();
    for (i, field) in nt.fields.iter().enumerate() {
        let val = note.fields.get(i).cloned().unwrap_or_default();
        let has = !html_to_plain(&val).trim().is_empty();
        let open = format!("{{{{#{field}}}}}");
        let close = format!("{{{{/{field}}}}}");
        while let Some(s) = out.find(&open) {
            let Some(e_rel) = out[s + open.len()..].find(&close) else {
                break;
            };
            let e = s + open.len() + e_rel;
            let inner = out[s + open.len()..e].to_string();
            out.replace_range(s..e + close.len(), if has { &inner } else { "" });
        }
        let open = format!("{{{{^{field}}}}}");
        let close = format!("{{{{/{field}}}}}");
        while let Some(s) = out.find(&open) {
            let Some(e_rel) = out[s + open.len()..].find(&close) else {
                break;
            };
            let e = s + open.len() + e_rel;
            let inner = out[s + open.len()..e].to_string();
            out.replace_range(s..e + close.len(), if has { "" } else { &inner });
        }
    }
    out
}

pub fn cloze_html(html: &str, ord: u32, reveal: bool) -> String {
    let mut out = String::new();
    let chars: Vec<char> = html.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if i + 3 < chars.len()
            && chars[i] == '{'
            && chars[i + 1] == '{'
            && (chars[i + 2] == 'c' || chars[i + 2] == 'C')
        {
            let mut j = i + 3;
            let mut n = 0u32;
            let mut digits = 0;
            while j < chars.len() && chars[j].is_ascii_digit() {
                n = n * 10 + chars[j].to_digit(10).unwrap();
                j += 1;
                digits += 1;
            }
            if digits > 0 && j + 1 < chars.len() && chars[j] == ':' && chars[j + 1] == ':' {
                let start = j + 2;
                let mut k = start;
                let mut depth = 0;
                let mut found = None;
                while k + 1 < chars.len() {
                    if chars[k] == '{' && chars[k + 1] == '{' {
                        depth += 1;
                        k += 2;
                        continue;
                    }
                    if chars[k] == '}' && chars[k + 1] == '}' {
                        if depth == 0 {
                            found = Some(k);
                            break;
                        }
                        depth -= 1;
                        k += 2;
                        continue;
                    }
                    k += 1;
                }
                if let Some(end) = found {
                    let content: String = chars[start..end].iter().collect();
                    let (body, hint) = match content.find("::") {
                        Some(h) => (content[..h].to_string(), content[h + 2..].to_string()),
                        None => (content, String::new()),
                    };
                    if n == ord && !reveal {
                        out.push_str("<span class=\"cloze\">[…]</span>");
                        if !hint.is_empty() {
                            out.push_str(&format!(" <span class=\"hint\">({})</span>", hint));
                        }
                    } else {
                        out.push_str(&body);
                    }
                    i = end + 2;
                    continue;
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn expand_template(
    template: &str,
    nt: &NoteType,
    note: &Note,
    ord: u32,
    reveal: bool,
    front_side: Option<&str>,
) -> String {
    let mut out = expand_conditionals(template, nt, note);
    if let Some(front) = front_side {
        out = out.replace("{{FrontSide}}", front);
    } else {
        out = out.replace("{{FrontSide}}", "");
    }
    for (i, field) in nt.fields.iter().enumerate() {
        let val = note.fields.get(i).cloned().unwrap_or_default();
        let cloze_val = if nt.kind == crate::model::NoteKind::Cloze {
            cloze_html(&val, ord, reveal)
        } else {
            val.clone()
        };
        out = out.replace(&format!("{{{{cloze:{field}}}}}"), &cloze_val);
        out = out.replace(&format!("{{{{type:{field}}}}}"), "<span class=\"type-answer\">Antwort eingeben …</span>");
        out = out.replace(&format!("{{{{{field}}}}}"), &val);
    }
    while let Some(s) = out.find("{{") {
        if let Some(e) = out[s..].find("}}") {
            out.replace_range(s..s + e + 2, "");
        } else {
            break;
        }
    }
    out
}

pub fn card_html(nt: &NoteType, note: &Note, ord: u32, answer: bool) -> (String, String) {
    let kind_cloze = nt.kind == crate::model::NoteKind::Cloze;
    let tmpl_idx = if kind_cloze {
        0
    } else {
        (ord as usize).min(nt.templates.len().saturating_sub(1))
    };
    let Some(tmpl) = nt.templates.get(tmpl_idx) else {
        return (String::new(), String::new());
    };
    let q = expand_template(&tmpl.qfmt, nt, note, ord, false, None);
    let a = if answer {
        expand_template(&tmpl.afmt, nt, note, ord, true, Some(&q))
    } else {
        String::new()
    };
    (q, a)
}

pub fn card_question_plain(nt: &NoteType, note: &Note, ord: u32) -> String {
    let (q, _) = card_html(nt, note, ord, false);
    html_to_plain(&q)
}

pub fn css_for(nt: &NoteType) -> String {
    nt.css.clone()
}
