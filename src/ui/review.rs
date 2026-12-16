use crate::model::{format_interval, Card, NoteKind};
use crate::scheduler;
use crate::theme::{self, Palette};
use crate::ui::html::{card_html, render_html};
use crate::ui::{widgets, App, Screen};
use eframe::egui::{
    self, Align, Align2, Color32, Frame, Layout, Margin, RichText, ScrollArea, Sense, Stroke, Ui,
    Vec2,
};

pub fn ui(app: &mut App, ui: &mut Ui) {
    let p = app.p.clone();
    let today = app.today;

    // Top bar
    egui::Panel::top("review_top")
        .frame(
            Frame::NONE
                .fill(p.bg)
                .inner_margin(Margin::symmetric(22, 12)),
        )
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                if widgets::icon_button(ui, &p, "←", "Zurück zur Übersicht").clicked() {
                    app.screen = Screen::Home;
                    app.review.current = None;
                }
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    let deck_name = app.col.deck_path(app.review.deck);
                    ui.label(
                        RichText::new(crate::ui::truncate(&deck_name, 48))
                            .color(p.text)
                            .font(theme::display_font(14.5)),
                    );
                    let total = app.review.total.max(1) as f32;
                    let done = app.review.answered as f32;
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::ProgressBar::new((done / total).clamp(0.0, 1.0))
                                .desired_width(180.0)
                                .desired_height(5.0)
                                .fill(p.accent),
                        );
                        ui.label(
                            RichText::new(format!(
                                "{} / {}",
                                app.review.answered,
                                app.review.total
                            ))
                            .color(p.muted)
                            .font(theme::body_font(10.5)),
                        );
                    });
                });
                widgets::right_aligned(ui, |ui| {
                    if app.col.deck_config(app.review.deck).show_timer {
                        let secs = app.review.start.elapsed().as_secs();
                        widgets::pill(
                            ui,
                            &p,
                            &format!("⏱  {}:{:02}", secs / 60, secs % 60),
                            p.muted,
                            p.surface_alt,
                        );
                    }
                    let undo_hint =
                        format!("Rückgängig ({})", crate::platform::shortcut("Z"));
                    if widgets::icon_button(ui, &p, "↶", &undo_hint).clicked() {
                        app.undo();
                    }
                    if widgets::icon_button(ui, &p, "ⓘ", "Karteninfo").clicked() {
                        if let Some(cid) = app.review.current {
                            crate::ui::dialogs::open_card_info(app, cid);
                        }
                    }
                    more_menu(app, ui, &p);
                });
            });
        });

    // Bottom answer bar
    egui::Panel::bottom("review_bottom")
        .frame(
            Frame::NONE
                .fill(p.bg)
                .inner_margin(Margin::symmetric(22, 16)),
        )
        .show(ui, |ui| {
            if app.review.current.is_none() {
                return;
            }
            if app.review.show_answer {
                grades(app, ui, &p);
            } else {
                ui.vertical_centered(|ui| {
                    let button = egui::Button::new(
                        RichText::new("Antwort zeigen")
                            .color(p.on_accent)
                            .font(theme::display_font(16.0)),
                    )
                    .fill(p.accent)
                    .stroke(Stroke::NONE)
                    .corner_radius(14)
                    .min_size(Vec2::new(320.0, 52.0));
                    if ui.add(button).clicked() {
                        app.review.show_answer = true;
                    }
                    ui.add_space(3.0);
                    ui.label(
                        RichText::new("Leertaste")
                            .color(p.muted)
                            .font(theme::body_font(10.5)),
                    );
                });
            }
        });

    // Card canvas
    egui::CentralPanel::default()
        .frame(Frame::NONE.fill(p.bg).inner_margin(Margin::symmetric(22, 0)))
        .show(ui, |ui| {
            ScrollArea::vertical()
                .id_salt("review_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if app.review.current.is_none() {
                        done_screen(app, ui, &p);
                        return;
                    }
                    let Some(card) = app.current_card().cloned() else {
                        done_screen(app, ui, &p);
                        return;
                    };
                    let Some(note) = app.col.note(card.nid).cloned() else {
                        done_screen(app, ui, &p);
                        return;
                    };
                    let Some(nt) = app.col.notetype(note.mid).cloned() else {
                        done_screen(app, ui, &p);
                        return;
                    };
                    let ord = if nt.kind == NoteKind::Cloze {
                        card.ord.max(1)
                    } else {
                        card.ord
                    };
                    let (q, a) = card_html(&nt, &note, ord, app.review.show_answer);

                    let avail = ui.available_rect_before_wrap();
                    let max_w = avail.width().min(840.0);
                    let left = avail.left() + (avail.width() - max_w) / 2.0;
                    let top = ui.cursor().top();
                    let rect = egui::Rect::from_min_size(
                        egui::pos2(left, top),
                        Vec2::new(max_w, ui.available_height().max(420.0)),
                    );
                    ui.scope_builder(
                        egui::UiBuilder::new()
                            .max_rect(rect)
                            .layout(egui::Layout::top_down(egui::Align::Min)),
                        |ui| {
                        ui.add_space(if app.compact { 12.0 } else { 34.0 });
                            ui.horizontal(|ui| {
                                let kind = card_kind(&card);
                                widgets::pill(
                                    ui,
                                    &p,
                                    kind,
                                    kind_color(&p, &card),
                                    kind_soft(&p, &card),
                                );
                                let deck = app.col.deck_path(card.did);
                                ui.label(
                                    RichText::new(crate::ui::truncate(&deck, 40))
                                        .color(p.muted)
                                        .font(theme::body_font(10.5)),
                                );
                                if card.flags > 0 {
                                    widgets::pill(
                                        ui,
                                        &p,
                                        &format!("⚑ {}", card.flags),
                                        p.amber,
                                        p.amber_soft,
                                    );
                                }
                                widgets::right_aligned(ui, |ui| {
                                    if card.reps > 0 {
                                        ui.label(
                                            RichText::new(format!(
                                                "{} Wiederholungen",
                                                card.reps
                                            ))
                                            .color(p.muted)
                                            .font(theme::body_font(10.0)),
                                        );
                                    }
                                });
                            });
                            ui.add_space(10.0);
                            let frame = Frame::NONE
                                .fill(p.surface)
                                .corner_radius(20)
                                .stroke(Stroke::new(1.0, p.border))
                                .inner_margin(Margin::same(if app.compact { 22 } else { 34 }))
                                .shadow(egui::epaint::Shadow {
                                    offset: [0, 8],
                                    blur: 26,
                                    spread: 0,
                                    color: p.shadow,
                                });
                            frame.show(ui, |ui| {
                                ui.set_min_height(if app.review.show_answer {
                                    240.0
                                } else {
                                    200.0
                                });
                                if q.trim().is_empty() {
                                    ui.label(
                                        RichText::new(
                                            "Diese Kartenseite ist leer. Prüfe die Vorlage.",
                                        )
                                        .color(p.red)
                                        .font(theme::body_font(15.0)),
                                    );
                                } else {
                                    render_html(
                                        ui,
                                        &p,
                                        &q,
                                        &mut app.media,
                                        ui.available_width(),
                                        if app.compact { 20.0 } else { 22.0 },
                                    );
                                }
                                if app.review.show_answer {
                                    ui.add_space(10.0);
                                    widgets::divider(ui, &p);
                                    ui.add_space(12.0);
                                    if a.trim().is_empty() {
                                        ui.label(
                                            RichText::new("Keine Antwort in der Vorlage.")
                                                .color(p.muted)
                                                .font(theme::body_font(13.0)),
                                        );
                                    } else {
                                        render_html(
                                            ui,
                                            &p,
                                            &a,
                                            &mut app.media,
                                            ui.available_width(),
                                            if app.compact { 19.0 } else { 20.0 },
                                        );
                                    }
                                }
                                if app.review.last.is_some() {
                                    ui.add_space(6.0);
                                }
                            });
                            if app.review.show_answer
                                && nt.name.to_lowercase().contains("tippen")
                            {
                                ui.add_space(12.0);
                                typing_box(app, ui, &p, &note);
                            }
                            ui.add_space(24.0);
                        },
                    );
                });
        });
}

fn more_menu(app: &mut App, ui: &mut Ui, p: &Palette) {
    let Some(cid) = app.review.current else {
        return;
    };
    ui.menu_button(
        RichText::new("⋯").color(p.text_soft).font(theme::body_font(17.0)),
        |ui| {
            if ui.button("Notiz bearbeiten   E").clicked() {
                app.open_note_for_card(cid);
                ui.close();
            }
            if ui.button("Karte suspendieren   S").clicked() {
                app.snapshot("Karte suspendiert");
                app.col.set_suspended(&[cid], true);
                app.col.save();
                app.next_card();
                app.toast("Karte suspendiert");
                ui.close();
            }
            if ui.button("Karte aufschieben   B").clicked() {
                app.snapshot("Karte aufgeschoben");
                app.col.set_buried(&[cid], true);
                app.col.save();
                app.next_card();
                app.toast("Karte bis morgen aufgeschoben");
                ui.close();
            }
            ui.menu_button("Markierung", |ui| {
                for (flag, name) in [
                    (1u8, "Rot"),
                    (2, "Orange"),
                    (3, "Gelb"),
                    (4, "Grün"),
                    (5, "Türkis"),
                    (6, "Blau"),
                    (7, "Violett"),
                ] {
                    if ui.button(name).clicked() {
                        app.snapshot("Markierung gesetzt");
                        app.col.set_flag(&[cid], flag);
                        app.col.save();
                        app.toast(format!("Markiert: {name}"));
                        ui.close();
                    }
                }
                if ui.button("Markierung entfernen").clicked() {
                    app.snapshot("Markierung entfernt");
                    app.col.set_flag(&[cid], 0);
                    app.col.save();
                    ui.close();
                }
            });
            ui.separator();
            if ui.button("Karteninfo").clicked() {
                crate::ui::dialogs::open_card_info(app, cid);
                ui.close();
            }
            if ui.button("Deck-Optionen …").clicked() {
                crate::ui::dialogs::open_deck_options(app, app.review.deck);
                ui.close();
            }
            ui.separator();
            if ui.button("Notiz löschen …").clicked() {
                if let Some(card) = app.col.card(cid) {
                    app.request_delete_note(card.nid);
                }
                ui.close();
            }
        },
    );
}

fn grades(app: &mut App, ui: &mut Ui, p: &Palette) {
    let Some(card) = app.current_card().cloned() else {
        return;
    };
    let cfg = app.col.deck_config(card.did).clone();
    let previews = scheduler::preview(&card, &cfg, app.today);
    let labels = ["Nochmal", "Schwer", "Gut", "Einfach"];
    let keys = ["1", "2", "3", "4"];
    let gap = 10.0;
    let total_w = ui.available_width().min(860.0);
    let cols = if app.compact { 2 } else { 4 };
    let w = ((total_w - gap * (cols - 1) as f32) / cols as f32).max(90.0);
    let rows = (4 + cols - 1) / cols;
    for row in 0..rows {
        ui.horizontal(|ui| {
            for col in 0..cols {
                let i = row * cols + col;
                if i >= 4 {
                    break;
                }
                if grade_button(
                    ui,
                    p,
                    i as u8 + 1,
                    labels[i],
                    &previews[i].label,
                    keys[i],
                    w,
                ) {
                    app.answer(i as u8 + 1);
                }
                if col + 1 < cols && i + 1 < 4 {
                    ui.add_space(gap);
                }
            }
        });
        if row + 1 < rows {
            ui.add_space(gap);
        }
    }
    ui.add_space(4.0);
    ui.vertical_centered(|ui| {
        ui.label(
            RichText::new("1–4 zum Bewerten  ·  Leertaste zeigt die Antwort  ·  E bearbeiten")
                .color(p.muted)
                .font(theme::body_font(10.0)),
        );
    });
}

fn grade_button(
    ui: &mut Ui,
    p: &Palette,
    rating: u8,
    name: &str,
    interval: &str,
    key: &str,
    width: f32,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 66.0), Sense::click());
    let color = theme::grade_color(p, rating);
    let soft = theme::grade_soft(p, rating);
    let fill = if resp.hovered() {
        widgets::blend(soft, color, 0.16)
    } else {
        soft
    };
    ui.painter().rect_filled(rect, 14.0, fill);
    ui.painter()
        .rect_stroke(rect, 14.0, Stroke::new(1.0, color.gamma_multiply(0.45)), egui::StrokeKind::Inside);
    ui.painter().text(
        egui::pos2(rect.center().x, rect.top() + 20.0),
        Align2::CENTER_CENTER,
        name,
        theme::display_font(14.0),
        color,
    );
    ui.painter().text(
        egui::pos2(rect.center().x, rect.top() + 42.0),
        Align2::CENTER_CENTER,
        interval,
        theme::body_font(12.0),
        p.text_soft,
    );
    ui.painter().text(
        egui::pos2(rect.right() - 9.0, rect.top() + 10.0),
        Align2::RIGHT_CENTER,
        key,
        theme::body_font(9.0),
        p.muted,
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

fn done_screen(app: &mut App, ui: &mut Ui, p: &Palette) {
    ui.add_space(if app.compact { 30.0 } else { 80.0 });
    let w = ui.available_width().min(560.0);
    let side = ((ui.available_width() - w) / 2.0).max(0.0);
    ui.horizontal(|ui| {
        ui.add_space(side);
        widgets::fixed_width(ui, w, |ui| {
            ui.vertical_centered(|ui| {
                let accuracy = if app.review.answered > 0 {
                    app.review.correct as f32 / app.review.answered as f32
                } else {
                    0.0
                };
                widgets::ring(ui, p, 1.0, 130.0, p.green, "✓", "geschafft");
                ui.add_space(18.0);
                ui.label(
                    RichText::new(if app.review.answered > 0 {
                        "Runde geschafft."
                    } else {
                        "Nichts mehr fällig."
                    })
                    .color(p.text)
                    .font(theme::display_font(30.0)),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(if app.review.answered > 0 {
                        format!(
                            "{} Karten beantwortet · {:.0} % richtig. Dein Gehirn dankt dir.",
                            app.review.answered,
                            accuracy * 100.0
                        )
                    } else {
                        "Für heute ist alles erledigt. Du kannst neue Karten hinzufügen oder eine Pause machen."
                            .to_string()
                    })
                    .color(p.muted)
                    .font(theme::body_font(14.0)),
                );
                ui.add_space(20.0);
                ui.horizontal(|ui| {
                    if widgets::primary_button(ui, p, "Zur Übersicht").clicked() {
                        app.screen = Screen::Home;
                    }
                    if widgets::secondary_button(ui, p, "Karte hinzufügen").clicked() {
                        app.select_screen(Screen::Add);
                    }
                });
                ui.add_space(10.0);
                let counts = app.col.counts(app.review.deck, true, app.today);
                if counts.due_total > 0 {
                    if widgets::ghost_button(ui, p, "Weitere fällige Karten ansehen").clicked() {
                        app.start_review(app.review.deck);
                    }
                }
            });
        });
        ui.add_space(side);
    });
}

fn typing_box(app: &mut App, ui: &mut Ui, p: &Palette, note: &crate::model::Note) {
    let Some(nt) = app.col.notetype(note.mid).cloned() else {
        return;
    };
    let expected = note.fields.get(1).cloned().unwrap_or_default();
    Frame::NONE
        .fill(p.surface)
        .corner_radius(14)
        .stroke(Stroke::new(1.0, p.border))
        .inner_margin(Margin::same(16))
        .show(ui, |ui| {
            ui.label(
                RichText::new("Antwort tippen")
                    .color(p.muted)
                    .font(theme::body_font(11.0)),
            );
            let resp = ui.add(
                egui::TextEdit::singleline(&mut app.review.typing)
                    .hint_text("Deine Antwort …")
                    .desired_width(f32::INFINITY)
                    .font(egui::TextStyle::Body),
            );
            if resp.changed() {
                app.review.show_typing = !app.review.typing.trim().is_empty();
            }
            let typed = app.review.typing.trim();
            if !typed.is_empty() {
                let ok = crate::model::html_to_plain(&expected)
                    .trim()
                    .to_lowercase()
                    == typed.to_lowercase();
                ui.label(
                    RichText::new(if ok { "✓ Richtig" } else { "✗ Noch nicht ganz" })
                        .color(if ok { p.green } else { p.amber })
                        .font(theme::body_font(12.0)),
                );
            }
            ui.label(
                RichText::new(format!("Kartentyp: {}", nt.name))
                    .color(p.muted)
                    .font(theme::body_font(9.5)),
            );
        });
}

fn card_kind(card: &Card) -> &'static str {
    match card.queue {
        0 => "NEU",
        1 | 3 => "LERNEN",
        2 => {
            if card.ivl >= 21 {
                "WIEDERHOLUNG"
            } else {
                "JUNG"
            }
        }
        _ => "KARTE",
    }
}

fn kind_color(p: &Palette, card: &Card) -> Color32 {
    match card.queue {
        0 => p.blue,
        1 | 3 => p.amber,
        _ => p.green,
    }
}

fn kind_soft(p: &Palette, card: &Card) -> Color32 {
    match card.queue {
        0 => p.blue_soft,
        1 | 3 => p.amber_soft,
        _ => p.green_soft,
    }
}

pub fn keyboard(app: &mut App, ctx: &egui::Context) {
    if app.screen != Screen::Review || app.dialog.is_some() || ctx.egui_wants_keyboard_input() {
        return;
    }
    let (space, enter, one, two, three, four, e, s, b, esc, undo) = ctx.input(|i| {
        (
            i.key_pressed(egui::Key::Space),
            i.key_pressed(egui::Key::Enter),
            i.key_pressed(egui::Key::Num1),
            i.key_pressed(egui::Key::Num2),
            i.key_pressed(egui::Key::Num3),
            i.key_pressed(egui::Key::Num4),
            i.key_pressed(egui::Key::E),
            i.key_pressed(egui::Key::S),
            i.key_pressed(egui::Key::B),
            i.key_pressed(egui::Key::Escape),
            i.modifiers.command && i.key_pressed(egui::Key::Z),
        )
    });
    if esc {
        app.screen = Screen::Home;
        app.review.current = None;
        return;
    }
    if undo {
        app.undo();
        return;
    }
    let Some(cid) = app.review.current else {
        return;
    };
    if e {
        app.open_note_for_card(cid);
        return;
    }
    if s {
        app.snapshot("Karte suspendiert");
        app.col.set_suspended(&[cid], true);
        app.col.save();
        app.next_card();
        app.toast("Karte suspendiert");
        return;
    }
    if b {
        app.snapshot("Karte aufgeschoben");
        app.col.set_buried(&[cid], true);
        app.col.save();
        app.next_card();
        app.toast("Karte bis morgen aufgeschoben");
        return;
    }
    if app.review.show_answer {
        let rating = if one {
            Some(1)
        } else if two {
            Some(2)
        } else if three || space || enter {
            Some(3)
        } else if four {
            Some(4)
        } else {
            None
        };
        if let Some(r) = rating {
            app.answer(r);
        }
    } else if space || enter {
        app.review.show_answer = true;
    }
}

pub fn _unused(_: &Palette, _: &NoteKind, _: f32) {}

pub fn _format(seconds: f32) -> String {
    format_interval(seconds)
}
