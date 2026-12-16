use crate::model::{format_day_long, format_day_short, now_secs, today, DAY};
use crate::stats;
use crate::theme::{self, Palette};
use crate::ui::{widgets, App, Screen};
use eframe::egui::{self, Align, Align2, Color32, Frame, Layout, Margin, RichText, Sense, Stroke, Ui, Vec2};

pub fn ui(app: &mut App, ui: &mut Ui) {
    let p = app.p.clone();
    let width = ui.clip_rect().width().min(1180.0);
    ui.set_max_width(width);

    let greeting = match (now_secs() / 3600) % 24 {
        5..=10 => "Guten Morgen",
        11..=16 => "Guten Tag",
        17..=21 => "Guten Abend",
        _ => "Gute Nacht",
    };

    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                RichText::new(greeting)
                    .color(p.muted)
                    .font(theme::body_font(12.5)),
            );
            ui.add_space(-4.0);
            ui.label(
                RichText::new(format_day_long(today()))
                    .color(p.text)
                    .font(theme::display_font(25.0)),
            );
        });
        widgets::right_aligned(ui, |ui| {
            let resp = widgets::search_box(
                ui,
                &p,
                &mut app.home.search,
                "Deck, Tag oder Frage suchen …",
                250.0,
            );
            if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                app.browse.query = app.home.search.clone();
                app.browse.cache_key.clear();
                app.select_screen(Screen::Browse);
            }
            let snapshot = stats::snapshot(&app.col, None, app.today - 40, app.today, app.today);
            widgets::pill(
                ui,
                &p,
                &format!("  {} Tage Serie  ", snapshot.streak),
                p.amber,
                p.amber_soft,
            );
            if widgets::icon_button(ui, &p, if p.dark { "☀" } else { "☾" }, "Hell / dunkel")
                .clicked()
            {
                app.col.prefs.dark = !app.col.prefs.dark;
                app.col.save();
            }
        });
    });

    ui.add_space(18.0);
    hero(app, ui, &p);
    ui.add_space(16.0);
    metrics(app, ui, &p);
    ui.add_space(22.0);

    let wide = ui.clip_rect().width() > 760.0;
    if wide {
        ui.columns(2, |cols| {
            decks_section(app, &mut cols[0], &p);
            activity(app, &mut cols[1], &p);
        });
    } else {
        decks_section(app, ui, &p);
        ui.add_space(18.0);
        activity(app, ui, &p);
    }
    ui.add_space(30.0);
}

fn hero(app: &mut App, ui: &mut Ui, p: &Palette) {
    let deck_id = app.home.deck;
    let counts = app.col.counts(deck_id, true, app.today);
    let path = app.col.deck_path(deck_id);
    let reviewed = reviews_today(app, deck_id);
    let goal = (counts.due_total + reviewed).max(1);
    let fraction = reviewed as f32 / goal as f32;

    let frame = Frame::NONE
        .fill(p.surface)
        .corner_radius(22)
        .stroke(Stroke::new(1.0, p.border))
        .inner_margin(Margin::same(26))
        .shadow(egui::epaint::Shadow {
            offset: [0, 6],
            blur: 22,
            spread: 0,
            color: p.shadow,
        });
    frame.show(ui, |ui| {
        ui.horizontal(|ui| {
            let left_w = (ui.available_width() - 180.0).max(240.0);
            widgets::fixed_width(ui, left_w, |ui| {
                ui.label(
                    RichText::new("DEIN LERNTAG")
                        .color(p.accent)
                        .font(theme::body_font(10.0)),
                );
                ui.add_space(2.0);
                if counts.due_total == 0 {
                    ui.label(
                        RichText::new("Alles erledigt für heute.")
                            .color(p.text)
                            .font(theme::display_font(28.0)),
                    );
                    ui.label(
                        RichText::new(format!(
                            "{} ist auf dem neuesten Stand. Zeit für neue Karten oder eine Pause.",
                            path
                        ))
                        .color(p.muted)
                        .font(theme::body_font(13.5)),
                    );
                } else {
                    ui.label(
                        RichText::new(format!(
                            "{} Karten warten auf dich.",
                            counts.due_total
                        ))
                        .color(p.text)
                        .font(theme::display_font(29.0)),
                    );
                    ui.label(
                        RichText::new(format!(
                            "{} · {} Wiederholungen · {} neue Karten",
                            path, counts.review, counts.new
                        ))
                        .color(p.muted)
                        .font(theme::body_font(13.5)),
                    );
                }
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(if counts.due_total > 0 {
                                    "  Jetzt lernen  "
                                } else {
                                    "  Karten hinzufügen  "
                                })
                                .color(p.on_accent)
                                .font(theme::display_font(14.5)),
                            )
                            .fill(p.accent)
                            .stroke(Stroke::NONE)
                            .corner_radius(12)
                            .min_size(Vec2::new(0.0, 44.0)),
                        )
                        .clicked()
                    {
                        if counts.due_total > 0 {
                            app.start_review(deck_id);
                        } else {
                            app.select_screen(Screen::Add);
                        }
                    }
                    if counts.due_total > 0
                        && widgets::secondary_button(ui, p, "Karte hinzufügen").clicked()
                    {
                        app.select_screen(Screen::Add);
                    }
                });
            });
            widgets::right_aligned(ui, |ui| {
                widgets::ring(
                    ui,
                    p,
                    fraction,
                    132.0,
                    p.accent,
                    &counts.due_total.to_string(),
                    "fällig",
                );
            });
        });
    });
}

fn metrics(app: &mut App, ui: &mut Ui, p: &Palette) {
    let deck_id = app.home.deck;
    let counts = app.col.counts(deck_id, true, app.today);
    let reviewed = reviews_today(app, deck_id);
    let snapshot = stats::snapshot(&app.col, Some(deck_id), app.today - 30, app.today, app.today);
    let items = [
        ("Fällig", counts.due_total.to_string(), "heute zu lernen", p.accent),
        ("Neu", counts.new.to_string(), "noch nicht gesehen", p.blue),
        ("Heute gelernt", reviewed.to_string(), "Karten beantwortet", p.green),
        (
            "Serie",
            format!("{} T", snapshot.streak),
            "in Folge gelernt",
            p.amber,
        ),
    ];
    let avail = ui.clip_rect().width();
    let cols = if avail > 620.0 { 4 } else { 2 };
    let gap = 12.0;
    let card_w = ((avail - gap * (cols - 1) as f32 - 10.0) / cols as f32).max(130.0);
    for row in items.chunks(cols) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (label, value, sub, color) in row.iter() {
                widgets::paint_stat_card(ui, p, label, value, sub, *color, card_w);
            }
        });
        ui.add_space(gap);
    }
}

fn decks_section(app: &mut App, ui: &mut Ui, p: &Palette) {
    ui.horizontal(|ui| {
        widgets::section_title(ui, p, "Deine Decks", "Wähle einen Stapel und leg los.");
        widgets::right_aligned(ui, |ui| {
            if widgets::ghost_button(ui, p, "Alle anzeigen").clicked() {
                app.select_screen(Screen::Browse);
            }
        });
    });
    ui.add_space(10.0);
    let roots = app.col.root_decks();
    if roots.is_empty() {
        widgets::empty_state(
            ui,
            p,
            "▤",
            "Noch kein Deck",
            "Lege dein erstes Deck an und füge Karten hinzu.",
            |ui| {
                if widgets::primary_button(ui, p, "Deck anlegen").clicked() {
                    let id = app.col.add_deck("Mein Deck", None);
                    app.home.deck = id;
                    app.col.save();
                }
            },
        );
        return;
    }
    for id in roots {
        deck_card(app, ui, p, id);
        ui.add_space(10.0);
    }
}

fn deck_card(app: &mut App, ui: &mut Ui, p: &Palette, id: i64) {
    let Some(deck) = app.col.deck(id).cloned() else {
        return;
    };
    let counts = app.col.counts(id, true, app.today);
    let reviewed = reviews_today(app, id);
    let goal = (counts.due_total + reviewed).max(1);
    let children = app.col.child_decks(id).len();
    let selected = app.home.deck == id;
    let w = ui.available_width();
    ui.set_min_width(w);
    let frame = Frame::NONE
        .fill(if selected { p.accent_soft } else { p.surface })
        .corner_radius(16)
        .stroke(Stroke::new(
            1.0,
            if selected { p.accent } else { p.border },
        ))
        .inner_margin(Margin::same(18));
    let response = frame
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                ui.painter().circle_filled(rect.center(), 4.5, p.accent);
                ui.label(
                    RichText::new(&deck.name)
                        .color(p.text)
                        .font(theme::display_font(16.5)),
                );
                widgets::right_aligned(ui, |ui| {
                    if counts.due_total > 0 {
                        widgets::pill(
                            ui,
                            p,
                            &format!("{} fällig", counts.due_total),
                            p.accent,
                            p.surface,
                        );
                    } else {
                        widgets::pill(ui, p, "fertig", p.green, p.green_soft);
                    }
                });
            });
            ui.add_space(1.0);
            let sub = if children > 0 {
                format!("{} Unterdecks · {}", children, deck.description)
            } else if deck.description.is_empty() {
                "Deck".to_string()
            } else {
                deck.description.clone()
            };
            ui.label(
                RichText::new(crate::ui::truncate(&sub, 46))
                    .color(p.muted)
                    .font(theme::body_font(11.5)),
            );
            ui.add_space(10.0);
            widgets::progress(
                ui,
                p,
                reviewed as f32 / goal as f32,
                p.accent,
                6.0,
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("{} neu", counts.new))
                        .color(p.muted)
                        .font(theme::body_font(11.0)),
                );
                ui.label(
                    RichText::new("·")
                        .color(p.border_strong)
                        .font(theme::body_font(11.0)),
                );
                ui.label(
                    RichText::new(format!("{} Wiederholungen", counts.review))
                        .color(p.muted)
                        .font(theme::body_font(11.0)),
                );
                widgets::right_aligned(ui, |ui| {
                    let label = if counts.due_total > 0 { "Lernen  →" } else { "Öffnen  →" };
                    if widgets::ghost_button(ui, p, label).clicked() {
                        if counts.due_total > 0 {
                            app.start_review(id);
                        } else {
                            app.home.deck = id;
                            app.select_screen(Screen::Home);
                        }
                    }
                });
            });
        })
        .response;
    if response.interact(Sense::click()).clicked() {
        app.home.deck = id;
        app.col.prefs.last_deck = id;
    }
}

fn activity(app: &mut App, ui: &mut Ui, p: &Palette) {
    widgets::section_title(ui, p, "Aktivität", "Deine letzten Wochen auf einen Blick.");
    ui.add_space(10.0);
    let w = ui.available_width();
    ui.set_min_width(w);
    widgets::card_frame(p)
        .inner_margin(Margin::same(18))
        .show(ui, |ui| {
            let start = app.today - 12 * 7;
            let data = stats::heatmap(&app.col, None, start - 7, app.today);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Wiederholungen")
                        .color(p.muted)
                        .font(theme::body_font(11.5)),
                );
                widgets::right_aligned(ui, |ui| {
                    ui.label(
                        RichText::new("letzte 12 Wochen")
                            .color(p.muted)
                            .font(theme::body_font(10.5)),
                    );
                });
            });
            let w = ui.available_width();
            let weeks = if w < 340.0 { 9 } else { 12 };
            widgets::heatmap(ui, p, &data, weeks);
            ui.add_space(6.0);
            widgets::divider(ui, p);
            ui.add_space(8.0);
            let snap = stats::snapshot(
                &app.col,
                Some(app.home.deck),
                app.today - 30,
                app.today,
                app.today,
            );
            let reviewed_today = reviews_today(app, app.home.deck);
            let rows = [
                ("Heute", format!("{reviewed_today} Karten"), p.accent),
                (
                    "Trefferquote",
                    format!("{:.0} %", snap.retention * 100.0),
                    p.green,
                ),
                (
                    "Lernzeit",
                    stats::format_duration(snap.total_time_ms),
                    p.amber,
                ),
            ];
            for (label, value, color) in rows {
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 3.0, color);
                    ui.label(
                        RichText::new(label)
                            .color(p.muted)
                            .font(theme::body_font(12.0)),
                    );
                    widgets::right_aligned(ui, |ui| {
                        ui.label(
                            RichText::new(value)
                                .color(p.text)
                                .font(theme::display_font(13.0)),
                        );
                    });
                });
            }
            ui.add_space(8.0);
            widgets::divider(ui, p);
            ui.add_space(8.0);
            ui.label(
                RichText::new("ZULETZT GELERNT")
                    .color(p.muted)
                    .font(theme::body_font(9.5)),
            );
            ui.add_space(3.0);
            let mut logs: Vec<_> = app.col.revlog.iter().rev().take(5).cloned().collect();
            logs.sort_by_key(|l| -l.ts);
            if logs.is_empty() {
                ui.label(
                    RichText::new("Noch keine Wiederholungen.")
                        .color(p.muted)
                        .font(theme::body_font(11.5)),
                );
            }
            for log in logs {
                let Some(card) = app.col.card(log.cid) else {
                    continue;
                };
                let Some(note) = app.col.note(card.nid) else {
                    continue;
                };
                let text = crate::ui::truncate(&note.first_field_plain(), 34);
                let color = theme::grade_color(p, log.ease);
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 3.0, color);
                    ui.label(
                        RichText::new(text)
                            .color(p.text_soft)
                            .font(theme::body_font(11.5)),
                    );
                    widgets::right_aligned(ui, |ui| {
                        let day = (log.ts - app.col.prefs.day_start_hour * 3600).div_euclid(DAY);
                        ui.label(
                            RichText::new(if day == app.today {
                                "heute".to_string()
                            } else {
                                format_day_short(day)
                            })
                            .color(p.muted)
                            .font(theme::body_font(10.0)),
                        );
                    });
                });
            }
        });
}

fn reviews_today(app: &App, deck_id: i64) -> i32 {
    let set: std::collections::HashSet<i64> = app.col.subdeck_ids(deck_id).into_iter().collect();
    let since = crate::model::day_start_ts(app.today, app.col.prefs.day_start_hour);
    app.col
        .revlog
        .iter()
        .filter(|r| r.ts >= since)
        .filter(|r| {
            app.col
                .card(r.cid)
                .map(|c| set.contains(&c.did))
                .unwrap_or(false)
        })
        .count() as i32
}
