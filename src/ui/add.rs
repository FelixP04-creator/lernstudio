use crate::model::{now_secs, Note, NoteKind};
use crate::theme::{self, Palette};
use crate::ui::html::{card_html, render_html};
use crate::ui::{widgets, App, Screen};
use eframe::egui::{self, Align, Frame, Margin, RichText, ScrollArea, Stroke, Ui, Vec2};

pub fn ui(app: &mut App, ui: &mut Ui) {
    let p = app.p.clone();
    ui.set_max_width(ui.available_width().min(1180.0));
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                RichText::new("Neue Karte")
                    .color(p.text)
                    .font(theme::display_font(26.0)),
            );
            ui.label(
                RichText::new("Schreib eine Frage, die du wirklich verstehen willst.")
                    .color(p.muted)
                    .font(theme::body_font(12.5)),
            );
        });
        widgets::right_aligned(ui, |ui| {
            if widgets::ghost_button(ui, &p, "Durchsuchen").clicked() {
                app.select_screen(Screen::Browse);
            }
        });
    });
    ui.add_space(16.0);

    let before_nt = app.add.nt;
    let mut changed_nt = false;
    Frame::NONE
        .fill(p.surface)
        .corner_radius(14)
        .stroke(Stroke::new(1.0, p.border))
        .inner_margin(Margin::symmetric(16, 10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                widgets::field_label(ui, &p, "Deck");
                crate::ui::combo_decks(ui, &app.col, &mut app.add.deck);
                ui.add_space(10.0);
                widgets::field_label(ui, &p, "Kartentyp");
                crate::ui::combo_notetypes(ui, &app.col, &mut app.add.nt);
                if app.add.nt != before_nt {
                    changed_nt = true;
                }
                widgets::right_aligned(ui, |ui| {
                    if widgets::ghost_button(ui, &p, "Kartentypen verwalten").clicked() {
                        app.settings.tab = 3;
                        app.select_screen(Screen::Settings);
                    }
                });
            });
        });
    if changed_nt {
        let count = app
            .col
            .notetype(app.add.nt)
            .map(|n| n.fields.len())
            .unwrap_or(2);
        app.add.fields = vec![String::new(); count];
        app.add.focus = 0;
        app.add.show_answer = false;
    }
    app.sync_add_fields();
    if app.add.deck == 0 {
        app.add.deck = app.col.default_deck_id();
    }

    ui.add_space(14.0);
    let wide = ui.clip_rect().width() > 700.0;
    if wide {
        let total = ui.available_width();
        let left = total * 0.58;
        let _ = (left, total);
        ui.columns(2, |cols| {
            editor_card(app, &mut cols[0], &p);
            preview_card(app, &mut cols[1], &p);
        });
    } else {
        editor_card(app, ui, &p);
        ui.add_space(14.0);
        preview_card(app, ui, &p);
    }
    ui.add_space(30.0);
}

fn editor_card(app: &mut App, ui: &mut Ui, p: &Palette) {
    let Some(nt) = app.col.notetype(app.add.nt).cloned() else {
        return;
    };
    let mut add_clicked = false;
    let mut clear_clicked = false;
    let w = ui.available_width();
    ui.set_min_width(w);
    widgets::card_frame(p)
        .inner_margin(Margin::same(20))
        .show(ui, |ui| {
            ui.label(
                RichText::new("Inhalt")
                    .color(p.text)
                    .font(theme::display_font(16.0)),
            );
            ui.add_space(8.0);
            for i in 0..nt.fields.len() {
                let name = nt.fields[i].clone();
                if name.to_lowercase().contains("hinzufügen") {
                    let mut on = app.add.fields.get(i).map(|v| !v.is_empty()).unwrap_or(false);
                    if ui.checkbox(&mut on, RichText::new(&name).size(13.0)).changed() {
                        if i >= app.add.fields.len() {
                            app.add.fields.resize(i + 1, String::new());
                        }
                        app.add.fields[i] = if on { "1".to_string() } else { String::new() };
                    }
                    ui.add_space(4.0);
                    continue;
                }
                ui.label(
                    RichText::new(&name)
                        .color(p.muted)
                        .font(theme::body_font(11.5)),
                );
                let field = app.add.fields.get_mut(i).unwrap();
                let hint = if nt.kind == NoteKind::Cloze {
                    "Text mit {{c1::Lücke}} …"
                } else if i == 0 {
                    "Frage oder Vorderseite …"
                } else {
                    "Antwort oder Rückseite …"
                };
                let resp = Frame::NONE
                    .fill(p.surface_alt)
                    .corner_radius(10)
                    .stroke(Stroke::new(1.0, p.border))
                    .inner_margin(Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(field)
                                .hint_text(RichText::new(hint).color(p.muted))
                                .frame(Frame::NONE)
                                .desired_rows(if i == 0 { 3 } else { 2 })
                                .desired_width(f32::INFINITY)
                                .text_color(p.text),
                        )
                    })
                    .inner;
                if resp.gained_focus() {
                    app.add.focus = i;
                }
                if app.add.fields[i].contains('{') {
                    ui.label(
                        RichText::new("Tipp: {{c1::Text}} erzeugt eine Lücke.")
                            .color(p.muted)
                            .font(theme::body_font(10.0)),
                    );
                }
                ui.add_space(6.0);
            }
            ui.add_space(2.0);
            ui.label(
                RichText::new("Tags")
                    .color(p.muted)
                    .font(theme::body_font(11.5)),
            );
            Frame::NONE
                .fill(p.surface_alt)
                .corner_radius(10)
                .stroke(Stroke::new(1.0, p.border))
                .inner_margin(Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut app.add.tags)
                            .hint_text("durch Leerzeichen getrennt")
                            .frame(Frame::NONE)
                            .desired_width(f32::INFINITY)
                            .text_color(p.text),
                    );
                });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if widgets::text_input(
                    ui,
                    p,
                    &mut app.add.media_path,
                    "Bildpfad (optional)",
                    220.0,
                )
                .changed()
                {}
                if widgets::secondary_button(ui, p, "Bild einfügen").clicked() {
                    insert_media(app);
                }
            });
            if let Some(error) = &app.add.error {
                ui.add_space(6.0);
                ui.label(
                    RichText::new(error)
                        .color(p.red)
                        .font(theme::body_font(11.5)),
                );
            }
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if widgets::primary_button(ui, p, "Karte hinzufügen").clicked() {
                    add_clicked = true;
                }
                if widgets::ghost_button(ui, p, "Felder leeren").clicked() {
                    clear_clicked = true;
                }
                widgets::right_aligned(ui, |ui| {
                    crate::ui::shortcut_hint(ui, p, &crate::platform::shortcut("Enter"));
                });
            });
        });
    if add_clicked || (ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Enter))) {
        do_add(app);
    }
    if clear_clicked {
        for f in &mut app.add.fields {
            f.clear();
        }
        app.add.error = None;
    }
}

fn preview_card(app: &mut App, ui: &mut Ui, p: &Palette) {
    let Some(nt) = app.col.notetype(app.add.nt).cloned() else {
        return;
    };
    let note = Note {
        id: 0,
        mid: nt.id,
        fields: app.add.fields.clone(),
        tags: app.add.tags.split_whitespace().map(|s| s.to_string()).collect(),
        created: now_secs(),
        modified: now_secs(),
    };
    let ord = if nt.kind == NoteKind::Cloze { 1 } else { 0 };
    let (q, a) = card_html(&nt, &note, ord, true);
    let w = ui.available_width();
    ui.set_min_width(w);
    widgets::card_frame(p)
        .inner_margin(Margin::same(20))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Vorschau")
                        .color(p.text)
                        .font(theme::display_font(16.0)),
                );
                widgets::right_aligned(ui, |ui| {
                    ui.label(
                        RichText::new(format!("{} · {}", nt.name, app.col.deck_path(app.add.deck)))
                            .color(p.muted)
                            .font(theme::body_font(10.5)),
                    );
                });
            });
            ui.add_space(10.0);
            Frame::NONE
                .fill(p.surface_alt)
                .corner_radius(12)
                .inner_margin(Margin::same(18))
                .show(ui, |ui| {
                    ui.set_min_height(110.0);
                    if q.trim().is_empty() {
                        ui.label(
                            RichText::new("Hier erscheint deine Frage.")
                                .color(p.muted)
                                .font(theme::body_font(13.0)),
                        );
                    } else {
                        render_html(ui, p, &q, &mut app.media, ui.available_width(), 19.0);
                    }
                    if app.add.show_answer {
                        ui.add_space(6.0);
                        widgets::divider(ui, p);
                        ui.add_space(8.0);
                        if a.trim().is_empty() {
                            ui.label(
                                RichText::new("Noch keine Antwort eingetragen.")
                                    .color(p.muted)
                                    .font(theme::body_font(13.0)),
                            );
                        } else {
                            render_html(ui, p, &a, &mut app.media, ui.available_width(), 18.0);
                        }
                    }
                });
            ui.add_space(10.0);
            if widgets::secondary_button(
                ui,
                p,
                if app.add.show_answer {
                    "Antwort verbergen"
                } else {
                    "Antwort zeigen"
                },
            )
            .clicked()
            {
                app.add.show_answer = !app.add.show_answer;
            }
        });
}

fn insert_media(app: &mut App) {
    let path = app.add.media_path.trim().to_string();
    if path.is_empty() {
        app.add.error = Some("Bitte einen Bildpfad angeben.".into());
        return;
    }
    let src = std::path::Path::new(&path);
    let Some(name) = src.file_name().map(|f| f.to_string_lossy().to_string()) else {
        app.add.error = Some("Dieser Bildpfad ist ungültig.".into());
        return;
    };
    let dir = crate::model::Collection::media_dir();
    let _ = std::fs::create_dir_all(&dir);
    let dst = dir.join(&name);
    match std::fs::copy(src, &dst) {
        Ok(_) => {
            let idx = app.add.focus.min(app.add.fields.len().saturating_sub(1));
            if let Some(field) = app.add.fields.get_mut(idx) {
                if !field.is_empty() && !field.ends_with('\n') {
                    field.push('\n');
                }
                field.push_str(&format!("<img src=\"{}\">", name));
            }
            app.add.error = None;
            app.add.media_path.clear();
            app.toast("Bild hinzugefügt");
        }
        Err(e) => {
            app.add.error = Some(format!("Bild konnte nicht kopiert werden: {e}"));
        }
    }
}

fn do_add(app: &mut App) {
    let Some(nt) = app.col.notetype(app.add.nt).cloned() else {
        return;
    };
    let fields: Vec<String> = app.add.fields.iter().map(|f| f.trim().to_string()).collect();
    if fields.first().map(|f| f.is_empty()).unwrap_or(true) {
        app.add.error = Some("Die erste Seite darf nicht leer sein.".into());
        return;
    }
    if nt.kind == NoteKind::Cloze && !fields.iter().any(|f| f.contains("{{c")) {
        app.add.error = Some("Für einen Lückentext brauchst du mindestens {{c1::…}}.".into());
        return;
    }
    let tags: Vec<String> = app
        .add
        .tags
        .split(|c: char| c == ',' || c.is_whitespace())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let duplicate = app.col.notes.iter().any(|n| {
        n.mid == nt.id
            && n.fields
                .first()
                .map(|f| f.eq_ignore_ascii_case(&fields[0]))
                .unwrap_or(false)
    });
    app.snapshot("Karte hinzugefügt");
    app.col.add_note(app.add.deck, nt.id, fields, tags, now_secs());
    app.col.save();
    app.add.error = None;
    if duplicate {
        app.toast_warn("Karte hinzugefügt – eine ähnliche Notiz gibt es schon");
    } else {
        app.toast("Karte hinzugefügt");
    }
    let count = nt.fields.len();
    app.add.fields = vec![String::new(); count];
    app.add.tags.clear();
    app.add.show_answer = false;
    app.browse.cache_key.clear();
    app.home.deck = app.add.deck;
}
