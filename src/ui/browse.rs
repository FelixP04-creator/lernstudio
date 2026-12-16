use crate::model::{format_day_short, html_to_plain};
use crate::theme::{self, Palette};
use crate::ui::html::render_html;
use crate::ui::{widgets, App};
use eframe::egui::{
    self, Align, Align2, Color32, Frame, Margin, RichText, ScrollArea, Sense, Stroke, Ui, Vec2,
};

pub fn ui(app: &mut App, ui: &mut Ui) {
    let p = app.p.clone();
    ui.set_max_width(ui.available_width().min(1320.0));
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                RichText::new("Durchsuchen")
                    .color(p.text)
                    .font(theme::display_font(26.0)),
            );
            ui.label(
                RichText::new("Finde jede Karte mit Anki-Suchsyntax.")
                    .color(p.muted)
                    .font(theme::body_font(12.5)),
            );
        });
    });
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        let resp = widgets::search_box(
            ui,
            &p,
            &mut app.browse.query,
            "z. B. deck:Spanisch tag:Alltag is:due",
            (ui.available_width() - 220.0).max(240.0),
        );
        if resp.changed() {
            app.browse.cache_key.clear();
        }
        if widgets::ghost_button(ui, &p, "Hilfe").clicked() {
            app.toast("Suche: deck:, tag:, note:, is:due, is:new, rated:7, added:30, prop:ivl>=10, -Ausschluss, OR");
        }
    });
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        for (label, query) in [
            ("Alle", ""),
            ("Fällig", "is:due"),
            ("Neu", "is:new"),
            ("Gelernt", "is:review"),
            ("Suspendiert", "is:suspended"),
            ("Markiert", "is:flagged"),
        ] {
            let selected = app.browse.query == query;
            if widgets::selectable_tag(ui, &p, label, selected).clicked() {
                app.browse.query = query.to_string();
                app.browse.cache_key.clear();
            }
        }
        ui.add_space(8.0);
        let deck_path = app.col.deck_path(app.home.deck);
        if widgets::selectable_tag(
            ui,
            &p,
            &format!("Deck: {}", crate::ui::truncate(&deck_path, 24)),
            false,
        )
        .clicked()
        {
            app.browse.query = format!("deck:{}", deck_path);
            app.browse.cache_key.clear();
        }
    });

    refresh(app);
    ui.add_space(10.0);

    let total = app.browse.cached.len();
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("{total} Karten"))
                .color(p.text)
                .font(theme::display_font(14.0)),
        );
        if !app.browse.selected.is_empty() {
            widgets::pill(
                ui,
                &p,
                &format!("{} ausgewählt", app.browse.selected.len()),
                p.accent,
                p.accent_soft,
            );
        }
        widgets::right_aligned(ui, |ui| {
            ui.label(
                RichText::new("Sortierung")
                    .color(p.muted)
                    .font(theme::body_font(10.5)),
            );
            let names = ["Fälligkeit", "Vorderseite", "Deck", "Intervall", "Wiederholungen", "Fehlschläge", "Hinzugefügt"];
            egui::ComboBox::from_id_salt("browse_sort")
                .selected_text(RichText::new(names[app.browse.sort.min(names.len() - 1)]).size(12.0))
                .width(132.0)
                .show_ui(ui, |ui| {
                    for (i, n) in names.iter().enumerate() {
                        if ui.selectable_label(app.browse.sort == i, *n).clicked() {
                            app.browse.sort = i;
                        }
                    }
                });
            if widgets::icon_button(ui, &p, if app.browse.desc { "↓" } else { "↑" }, "Richtung").clicked() {
                app.browse.desc = !app.browse.desc;
            }
        });
    });

    toolbar(app, ui, &p);
    ui.add_space(8.0);

    let wide = ui.clip_rect().width() > 700.0;
    if wide && app.browse.active.is_some() {
        ui.columns(2, |cols| {
            table(app, &mut cols[0], &p, true);
            cols[1].set_max_width(390.0);
            side_panel(app, &mut cols[1], &p);
        });
    } else {
        table(app, ui, &p, wide);
        if app.browse.show_editor {
            app.browse.show_editor = false;
            if let Some(cid) = app.browse.active {
                app.open_note_for_card(cid);
            }
        }
    }
    ui.add_space(26.0);
}

fn refresh(app: &mut App) {
    let key = format!(
        "{}|{}|{}|{}|{}",
        app.browse.query,
        app.col.notes.len(),
        app.col.cards.len(),
        app.col.revlog.len(),
        app.col.decks.len()
    );
    if app.browse.cache_key != key {
        let mut ids = crate::search::filtered_cards(&app.col, &app.browse.query, app.today);
        sort_ids(app, &mut ids);
        app.browse.cached = ids;
        app.browse.cache_key = key;
    } else {
        // Sorting can change without the data changing.
        let mut ids = app.browse.cached.clone();
        sort_ids(app, &mut ids);
        app.browse.cached = ids;
    }
}

fn sort_ids(app: &App, ids: &mut Vec<i64>) {
    let col = &app.col;
    let today = app.today;
    ids.sort_by(|a, b| {
        let ca = col.card(*a);
        let cb = col.card(*b);
        let key = match app.browse.sort {
            1 => {
                let na = ca.and_then(|c| col.note(c.nid)).map(|n| n.first_field_plain().to_lowercase()).unwrap_or_default();
                let nb = cb.and_then(|c| col.note(c.nid)).map(|n| n.first_field_plain().to_lowercase()).unwrap_or_default();
                na.cmp(&nb)
            }
            2 => {
                let da = ca.map(|c| col.deck_path(c.did)).unwrap_or_default();
                let db = cb.map(|c| col.deck_path(c.did)).unwrap_or_default();
                da.cmp(&db)
            }
            3 => ca.map(|c| c.ivl).unwrap_or(0).cmp(&cb.map(|c| c.ivl).unwrap_or(0)),
            4 => ca.map(|c| c.reps).unwrap_or(0).cmp(&cb.map(|c| c.reps).unwrap_or(0)),
            5 => ca.map(|c| c.lapses).unwrap_or(0).cmp(&cb.map(|c| c.lapses).unwrap_or(0)),
            6 => {
                let da = ca.and_then(|c| col.note(c.nid)).map(|n| n.created).unwrap_or(0);
                let db = cb.and_then(|c| col.note(c.nid)).map(|n| n.created).unwrap_or(0);
                da.cmp(&db)
            }
            _ => ca
                .map(|c| (c.due, c.id))
                .unwrap_or((0, *a))
                .cmp(&cb.map(|c| (c.due, c.id)).unwrap_or((0, *b))),
        };
        let key = key.then(a.cmp(b));
        if app.browse.desc {
            key.reverse()
        } else {
            key
        }
    });
    let _ = today;
}

fn toolbar(app: &mut App, ui: &mut Ui, p: &Palette) {
    if app.browse.selected.is_empty() {
        ui.add_space(2.0);
        return;
    }
    let ids: Vec<i64> = app.browse.selected.iter().copied().collect();
    let nids: Vec<i64> = ids
        .iter()
        .filter_map(|id| app.col.card(*id).map(|c| c.nid))
        .collect();
    Frame::NONE
        .fill(p.surface)
        .corner_radius(12)
        .stroke(Stroke::new(1.0, p.border))
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                if widgets::ghost_button(ui, p, "Suspendieren").clicked() {
                    app.snapshot("Karten suspendiert");
                    app.col.set_suspended(&ids, true);
                    app.col.save();
                    app.toast("Karten suspendiert");
                }
                if widgets::ghost_button(ui, p, "Aufschieben").clicked() {
                    app.snapshot("Karten aufgeschoben");
                    app.col.set_buried(&ids, true);
                    app.col.save();
                    app.toast("Karten aufgeschoben");
                }
                if widgets::ghost_button(ui, p, "Reaktivieren").clicked() {
                    app.snapshot("Karten reaktiviert");
                    app.col.set_suspended(&ids, false);
                    app.col.save();
                    app.toast("Karten reaktiviert");
                }
                let mut tag = app.browse.tag_input.clone();
                if widgets::text_input(ui, p, &mut tag, "Tag …", 120.0).changed() {
                    app.browse.tag_input = tag.clone();
                }
                if widgets::ghost_button(ui, p, "Tag hinzufügen").clicked() && !tag.trim().is_empty() {
                    app.snapshot("Tag hinzugefügt");
                    app.col.add_tag_to_notes(&nids, &tag);
                    app.col.save();
                    app.toast("Tag hinzugefügt");
                }
                if widgets::ghost_button(ui, p, "Deck ändern").clicked() {
                    app.snapshot("Deck geändert");
                    app.col.move_cards(&ids, app.home.deck);
                    app.col.save();
                    app.toast(format!("Verschoben nach {}", app.col.deck_path(app.home.deck)));
                }
                widgets::right_aligned(ui, |ui| {
                    if widgets::ghost_button(ui, p, "Löschen …").clicked() {
                        app.dialog = Some(crate::ui::dialogs::Dialog::Confirm(
                            crate::ui::dialogs::ConfirmState {
                                title: "Karten löschen?".into(),
                                body: format!("{} Karten und ihre Notizen werden dauerhaft gelöscht.", ids.len()),
                                confirm: "Löschen".into(),
                                danger: true,
                                action: crate::ui::dialogs::ConfirmAction::DeleteCards(ids.clone()),
                                check: None,
                            },
                        ));
                    }
                });
            });
        });
}

fn table(app: &mut App, ui: &mut Ui, p: &Palette, wide: bool) {
    let width = ui.available_width();
    let height = (ui.available_height() - 12.0).max(240.0);
    Frame::NONE
        .fill(p.surface)
        .corner_radius(14)
        .stroke(Stroke::new(1.0, p.border))
        .show(ui, |ui| {
            header_row(ui, p, width, wide);
            ScrollArea::vertical()
                .id_salt("browse_table")
                .max_height(height)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let ids = app.browse.cached.clone();
                    if ids.is_empty() {
                        widgets::empty_state(
                            ui,
                            p,
                            "⌕",
                            "Keine Karten gefunden",
                            "Passe die Suche an oder leere den Filter.",
                            |ui| {
                                if widgets::secondary_button(ui, p, "Filter zurücksetzen").clicked() {
                                    app.browse.query.clear();
                                    app.browse.cache_key.clear();
                                }
                            },
                        );
                        return;
                    }
                    let mut clicked_row: Option<i64> = None;
                    let mut double_row: Option<i64> = None;
                    let mut toggle: Option<i64> = None;
                    for (i, cid) in ids.iter().enumerate() {
                        let Some(card) = app.col.card(*cid).cloned() else {
                            continue;
                        };
                        let Some(note) = app.col.note(card.nid).cloned() else {
                            continue;
                        };
                        let selected = app.browse.selected.contains(cid);
                        let active = app.browse.active == Some(*cid);
                        let (rect, resp) =
                            ui.allocate_exact_size(Vec2::new(width, 36.0), Sense::click());
                        let bg = if active {
                            p.accent_soft
                        } else if selected {
                            p.surface_alt
                        } else if resp.hovered() {
                            p.surface_soft
                        } else if i % 2 == 1 {
                            p.surface_soft
                        } else {
                            p.surface
                        };
                        ui.painter().rect_filled(rect, 0.0, bg);
                        let mut x = rect.left() + 12.0;
                        let check = egui::Rect::from_center_size(
                            egui::pos2(x + 8.0, rect.center().y),
                            Vec2::splat(16.0),
                        );
                        let check_resp =
                            ui.interact(check, egui::Id::new(("check", cid)), Sense::click());
                        ui.painter().rect_filled(check, 4.0, if selected { p.accent } else { p.surface_alt });
                        ui.painter().rect_stroke(
                            check,
                            4.0,
                            Stroke::new(1.0, if selected { p.accent } else { p.border_strong }),
                            egui::StrokeKind::Inside,
                        );
                        if selected {
                            ui.painter().text(
                                check.center(),
                                Align2::CENTER_CENTER,
                                "✓",
                                theme::body_font(10.0),
                                p.on_accent,
                            );
                        }
                        if check_resp.clicked() {
                            toggle = Some(*cid);
                        }
                        x += 30.0;
                        // due
                        let due = if card.queue == 2 {
                            if card.due < app.today {
                                format!("{} T", app.today - card.due)
                            } else if card.due == app.today {
                                "heute".to_string()
                            } else {
                                format!("{} T", card.due - app.today)
                            }
                        } else if card.queue == 0 {
                            "neu".to_string()
                        } else if card.queue == 1 || card.queue == 3 {
                            crate::model::format_interval((card.due - crate::model::now_secs()).max(0) as f32)
                        } else if card.queue == -1 {
                            "pausiert".to_string()
                        } else {
                            "später".to_string()
                        };
                        let due_color = if card.queue == 2 && card.due < app.today {
                            p.red
                        } else if card.queue == 0 {
                            p.blue
                        } else {
                            p.text_soft
                        };
                        ui.painter().text(
                            egui::pos2(x, rect.center().y),
                            Align2::LEFT_CENTER,
                            due,
                            theme::body_font(10.5),
                            due_color,
                        );
                        x += 58.0;
                        if card.flags > 0 {
                            ui.painter().circle_filled(
                                egui::pos2(x - 4.0, rect.center().y),
                                3.0,
                                theme::grade_color(p, (card.flags % 4) + 1),
                            );
                        }
                        if wide {
                            let deck = app.col.deck_path(card.did);
                            ui.painter().text(
                                egui::pos2(x, rect.center().y),
                                Align2::LEFT_CENTER,
                                crate::ui::truncate(&deck, 18),
                                theme::body_font(10.5),
                                p.muted,
                            );
                            x += 138.0;
                        }
                        let front_w = if wide {
                            (rect.right() - x - 320.0).max(80.0)
                        } else {
                            (rect.right() - x - 90.0).max(80.0)
                        };
                        let max_chars = ((front_w / 6.8) as usize).clamp(18, 140);
                        let front = crate::ui::truncate(&note.first_field_plain(), max_chars);
                        ui.painter().text(
                            egui::pos2(x, rect.center().y),
                            Align2::LEFT_CENTER,
                            &front,
                            theme::body_font(12.0),
                            p.text,
                        );
                        let _ = front_w;
                        if wide {
                            let tags = note.tags.join(" ");
                            ui.painter().text(
                                egui::pos2(rect.right() - 300.0, rect.center().y),
                                Align2::LEFT_CENTER,
                                crate::ui::truncate(&tags, 18),
                                theme::body_font(10.0),
                                p.muted,
                            );
                            ui.painter().text(
                                egui::pos2(rect.right() - 150.0, rect.center().y),
                                Align2::LEFT_CENTER,
                                format!("{} T", card.ivl.max(0)),
                                theme::body_font(10.0),
                                p.text_soft,
                            );
                            ui.painter().text(
                                egui::pos2(rect.right() - 100.0, rect.center().y),
                                Align2::LEFT_CENTER,
                                format!("{}×", card.reps),
                                theme::body_font(10.0),
                                p.text_soft,
                            );
                            ui.painter().text(
                                egui::pos2(rect.right() - 56.0, rect.center().y),
                                Align2::LEFT_CENTER,
                                format!("{}↯", card.lapses),
                                theme::body_font(10.0),
                                if card.lapses > 0 { p.red } else { p.muted },
                            );
                        }
                        if resp.clicked() {
                            clicked_row = Some(*cid);
                        }
                        if resp.double_clicked() {
                            double_row = Some(*cid);
                        }
                    }
                    if let Some(cid) = toggle {
                        if app.browse.selected.contains(&cid) {
                            app.browse.selected.remove(&cid);
                        } else {
                            app.browse.selected.insert(cid);
                        }
                    }
                    if let Some(cid) = clicked_row {
                        app.browse.active = Some(cid);
                        if !wide {
                            app.open_note_for_card(cid);
                        }
                    }
                    if let Some(cid) = double_row {
                        app.open_note_for_card(cid);
                    }
                });
        });
}

fn header_row(ui: &mut Ui, p: &Palette, width: f32, wide: bool) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 32.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, p.surface_alt);
    let mut x = rect.left() + 42.0;
    let mut label = |ui: &Ui, x: f32, text: &str| {
        ui.painter().text(
            egui::pos2(x, rect.center().y),
            Align2::LEFT_CENTER,
            text,
            theme::body_font(9.5),
            p.muted,
        );
    };
    label(ui, x, "FÄLLIG");
    x += 58.0;
    if wide {
        label(ui, x, "DECK");
        x += 138.0;
    }
    label(ui, x, "VORDERSEITE");
    if wide {
        label(ui, rect.right() - 300.0, "TAGS");
        label(ui, rect.right() - 150.0, "INTERVALL");
        label(ui, rect.right() - 100.0, "WDH.");
        label(ui, rect.right() - 56.0, "FEHLER");
    }
}

fn side_panel(app: &mut App, ui: &mut Ui, p: &Palette) {
    let Some(cid) = app.browse.active else {
        Frame::NONE
            .fill(p.surface)
            .corner_radius(14)
            .stroke(Stroke::new(1.0, p.border))
            .inner_margin(Margin::same(18))
            .show(ui, |ui| {
                widgets::empty_state(
                    ui,
                    p,
                    "◧",
                    "Karte auswählen",
                    "Klicke eine Zeile an, um sie hier zu bearbeiten.",
                    |_ui| {},
                );
            });
        return;
    };
    let Some(card) = app.col.card(cid).cloned() else {
        return;
    };
    let Some(note) = app.col.note(card.nid).cloned() else {
        return;
    };
    let Some(nt) = app.col.notetype(note.mid).cloned() else {
        return;
    };
    if app.browse.edit_for != Some(cid) {
        app.browse.edit_for = Some(cid);
        app.browse.edit_fields = note.fields.clone();
        app.browse.edit_tags = note.tags.join(" ");
        app.browse.edit_deck = card.did;
    }
    let mut save = false;
    Frame::NONE
        .fill(p.surface)
        .corner_radius(14)
        .stroke(Stroke::new(1.0, p.border))
        .inner_margin(Margin::same(16))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(crate::ui::truncate(&note.first_field_plain(), 28))
                        .color(p.text)
                        .font(theme::display_font(15.0)),
                );
                widgets::right_aligned(ui, |ui| {
                    if widgets::icon_button(ui, p, "ⓘ", "Karteninfo").clicked() {
                        crate::ui::dialogs::open_card_info(app, cid);
                    }
                });
            });
            ui.label(
                RichText::new(format!("{} · {}", nt.name, app.col.deck_path(card.did)))
                    .color(p.muted)
                    .font(theme::body_font(10.0)),
            );
            ui.add_space(8.0);
            ScrollArea::vertical()
                .id_salt("browse_side")
                .max_height((ui.available_height() - 160.0).max(220.0))
                .show(ui, |ui| {
                    for (i, field) in nt.fields.iter().enumerate() {
                        ui.label(
                            RichText::new(field)
                                .color(p.muted)
                                .font(theme::body_font(10.5)),
                        );
                        let value = app.browse.edit_fields.get_mut(i);
                        if let Some(value) = value {
                            ui.add(
                                egui::TextEdit::multiline(value)
                                    .desired_rows(2)
                                    .desired_width(f32::INFINITY)
                                    .font(egui::TextStyle::Small),
                            );
                        }
                        ui.add_space(4.0);
                    }
                    ui.label(
                        RichText::new("Tags")
                            .color(p.muted)
                            .font(theme::body_font(10.5)),
                    );
                    ui.add(egui::TextEdit::singleline(&mut app.browse.edit_tags).desired_width(f32::INFINITY));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Deck")
                                .color(p.muted)
                                .font(theme::body_font(10.5)),
                        );
                        crate::ui::combo_decks(ui, &app.col, &mut app.browse.edit_deck);
                    });
                });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if widgets::primary_button(ui, p, "Speichern").clicked() {
                    save = true;
                }
                if widgets::ghost_button(ui, p, "Bearbeiten …").clicked() {
                    app.open_note_for_card(cid);
                }
            });
            ui.horizontal(|ui| {
                if widgets::ghost_button(ui, p, if card.queue == -1 { "Reaktivieren" } else { "Suspendieren" }).clicked() {
                    app.snapshot("Karte geändert");
                    app.col.set_suspended(&[cid], card.queue != -1);
                    app.col.save();
                    app.toast("Karte aktualisiert");
                }
                if widgets::ghost_button(ui, p, "Aufschieben").clicked() {
                    app.snapshot("Karte aufgeschoben");
                    app.col.set_buried(&[cid], true);
                    app.col.save();
                    app.toast("Karte aufgeschoben");
                }
                if widgets::ghost_button(ui, p, "Löschen …").clicked() {
                    app.request_delete_note(note.id);
                }
            });
        });
    if save {
        let tags: Vec<String> = app.browse.edit_tags
            .split(|c: char| c == ',' || c.is_whitespace())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        app.snapshot("Notiz bearbeitet");
        app.col.update_note(note.id, app.browse.edit_fields.clone(), tags);
        if app.browse.edit_deck != card.did {
            app.col.move_cards(&[cid], app.browse.edit_deck);
        }
        app.col.save();
        app.browse.cache_key.clear();
        app.toast("Notiz gespeichert");
    }
    // preview below? Keep the panel compact.
    let _ = render_html;
}
