use crate::stats;
use crate::theme::{self, Palette};
use crate::ui::{widgets, App};
use eframe::egui::{self, Align, Frame, Margin, RichText, Stroke, Ui, Vec2};

pub fn ui(app: &mut App, ui: &mut Ui) {
    let p = app.p.clone();
    ui.set_max_width(ui.available_width().min(1180.0));
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                RichText::new("Statistik")
                    .color(p.text)
                    .font(theme::display_font(26.0)),
            );
            ui.label(
                RichText::new("Was du wirklich gelernt hast – ohne Schätzungen.")
                    .color(p.muted)
                    .font(theme::body_font(12.5)),
            );
        });
        widgets::right_aligned(ui, |ui| {
            let label = app
                .stats
                .deck
                .and_then(|d| app.col.deck(d))
                .map(|d| d.name.clone())
                .unwrap_or_else(|| "Alle Decks".to_string());
            egui::ComboBox::from_id_salt("stats_deck")
                .selected_text(RichText::new(label).size(12.5))
                .width(180.0)
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_label(app.stats.deck.is_none(), "Alle Decks")
                        .clicked()
                    {
                        app.stats.deck = None;
                    }
                    let mut ids: Vec<i64> = app.col.decks.iter().map(|d| d.id).collect();
                    ids.sort_by_key(|id| app.col.deck_path(*id));
                    for id in ids {
                        if ui
                            .selectable_label(
                                app.stats.deck == Some(id),
                                app.col.deck_path(id),
                            )
                            .clicked()
                        {
                            app.stats.deck = Some(id);
                        }
                    }
                });
            let mut range_idx = match app.stats.range {
                7 => 0,
                30 => 1,
                90 => 2,
                _ => 3,
            };
            widgets::segmented(ui, &p, &["7 T", "30 T", "90 T", "1 J"], &mut range_idx);
            app.stats.range = [7, 30, 90, 365][range_idx];
        });
    });
    ui.add_space(14.0);

    let start = app.today - app.stats.range + 1;
    let snap = stats::snapshot(&app.col, app.stats.deck, start, app.today, app.today);
    let range_label = match app.stats.range {
        7 => "letzte 7 Tage",
        30 => "letzte 30 Tage",
        90 => "letzte 90 Tage",
        _ => "letztes Jahr",
    };

    let avail = ui.clip_rect().width();
    let metric_w = ((avail - 48.0) / 4.0).max(120.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        widgets::paint_stat_card(
            ui,
            &p,
            "Wiederholungen",
            &snap.total_reviews.to_string(),
            range_label,
            p.accent,
            metric_w,
        );
        widgets::paint_stat_card(
            ui,
            &p,
            "Trefferquote",
            &format!("{:.0} %", snap.retention * 100.0),
            if snap.total_reviews == 0 {
                "noch keine Daten"
            } else {
                "Gut + Einfach + Schwer"
            },
            p.green,
            metric_w,
        );
        widgets::paint_stat_card(
            ui,
            &p,
            "Lernzeit",
            &stats::format_duration(snap.total_time_ms),
            if snap.total_reviews > 0 {
                "aktive Zeit"
            } else {
                "noch keine Daten"
            },
            p.amber,
            metric_w,
        );
        widgets::paint_stat_card(
            ui,
            &p,
            "Serie",
            &format!("{} Tage", snap.streak),
            "aktuell in Folge",
            p.blue,
            metric_w,
        );
    });

    ui.add_space(16.0);
    widgets::card_frame(&p)
        .inner_margin(Margin::same(20))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                widgets::section_title(
                    ui,
                    &p,
                    "Lernkalender",
                    "Jeder Punkt ist ein Tag mit Wiederholungen.",
                );
                widgets::right_aligned(ui, |ui| {
                    widgets::pill(
                        ui,
                        &p,
                        &format!("{} Tage Serie", snap.best_streak.max(snap.streak)),
                        p.amber,
                        p.amber_soft,
                    );
                });
            });
            ui.add_space(6.0);
            let start = app.today - 26 * 7;
            let data = stats::heatmap(&app.col, app.stats.deck, start - 7, app.today);
            widgets::heatmap(ui, &p, &data, 23);
        });

    ui.add_space(14.0);
    let wide = ui.clip_rect().width() > 760.0;
    if wide {
        let total = ui.available_width();
        let half = (total - 14.0) / 2.0;
        let _ = half;
        ui.columns(2, |cols| {
            reviews_card(app, &mut cols[0], &p, &snap, range_label);
            retention_card(&mut cols[1], &p, &snap);
        });
        ui.add_space(14.0);
        ui.columns(2, |cols| {
            forecast_card(&mut cols[0], &p, &snap);
            intervals_card(&mut cols[1], &p, &snap);
        });
    } else {
        reviews_card(app, ui, &p, &snap, range_label);
        ui.add_space(14.0);
        retention_card(ui, &p, &snap);
        ui.add_space(14.0);
        forecast_card(ui, &p, &snap);
        ui.add_space(14.0);
        intervals_card(ui, &p, &snap);
    }
    ui.add_space(14.0);
    states_card(ui, &p, &snap);
    ui.add_space(28.0);
}

fn reviews_card(
    _app: &mut App,
    ui: &mut Ui,
    p: &Palette,
    snap: &stats::Snapshot,
    label: &str,
) {
    widgets::card_frame(p)
        .inner_margin(Margin::same(20))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                widgets::section_title(ui, p, "Wiederholungen", label);
                widgets::right_aligned(ui, |ui| {
                    ui.label(
                        RichText::new(format!("{} neu", snap.total_new))
                            .color(p.blue)
                            .font(theme::body_font(11.0)),
                    );
                });
            });
            ui.add_space(8.0);
            let bars: Vec<(String, i32)> = snap
                .days
                .iter()
                .rev()
                .take(60)
                .rev()
                .map(|d| {
                    let (_, _, day) = crate::model::civil_from_days(d.day);
                    (day.to_string(), d.reviews)
                })
                .collect();
            widgets::bar_chart(ui, p, &bars, 150.0, p.accent);
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!(
                        "Ø {:.1} Karten pro Tag",
                        snap.total_reviews as f32 / snap.days.len().max(1) as f32
                    ))
                    .color(p.muted)
                    .font(theme::body_font(11.0)),
                );
                widgets::right_aligned(ui, |ui| {
                    ui.label(
                        RichText::new(format!(
                            "{} Karten in {}",
                            snap.total_reviews, label
                        ))
                        .color(p.muted)
                        .font(theme::body_font(10.5)),
                    );
                });
            });
        });
}

fn relabel_days(days: &[stats::DayStat], _n: usize) -> Vec<(String, i32)> {
    days.iter()
        .map(|d| {
            let (_, _, day) = crate::model::civil_from_days(d.day);
            (day.to_string(), d.reviews)
        })
        .collect()
}

fn retention_card(ui: &mut Ui, p: &Palette, snap: &stats::Snapshot) {
    widgets::card_frame(p)
        .inner_margin(Margin::same(20))
        .show(ui, |ui| {
            widgets::section_title(ui, p, "Trefferquote", "Antworten im Zeitraum");
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                widgets::ring(
                    ui,
                    p,
                    snap.retention,
                    118.0,
                    p.green,
                    &format!("{:.0}%", snap.retention * 100.0),
                    "richtig",
                );
                ui.add_space(16.0);
                ui.vertical(|ui| {
                    let names = ["Nochmal", "Schwer", "Gut", "Einfach"];
                    let total: i32 = snap.answer_counts.iter().sum::<i32>().max(1);
                    for (i, name) in names.iter().enumerate() {
                        ui.horizontal(|ui| {
                            let color = theme::grade_color(p, i as u8 + 1);
                            let (rect, _) =
                                ui.allocate_exact_size(Vec2::splat(8.0), egui::Sense::hover());
                            ui.painter().circle_filled(rect.center(), 3.0, color);
                            ui.label(
                                RichText::new(*name)
                                    .color(p.muted)
                                    .font(theme::body_font(11.0)),
                            );
                            widgets::right_aligned(ui, |ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "{} · {:.0}%",
                                        snap.answer_counts[i],
                                        snap.answer_counts[i] as f32 / total as f32 * 100.0
                                    ))
                                    .color(p.text_soft)
                                    .font(theme::body_font(10.5)),
                                );
                            });
                        });
                    }
                });
            });
            ui.add_space(6.0);
            ui.label(
                RichText::new("Nochmal zählt als vergessen, alle anderen als erinnert.")
                    .color(p.muted)
                    .font(theme::body_font(10.0)),
            );
        });
}

fn forecast_card(ui: &mut Ui, p: &Palette, snap: &stats::Snapshot) {
    widgets::card_frame(p)
        .inner_margin(Margin::same(20))
        .show(ui, |ui| {
            widgets::section_title(ui, p, "Vorhersage", "Fällige Wiederholungen der nächsten 30 Tage");
            ui.add_space(8.0);
            let bars: Vec<(String, i32)> = snap
                .forecast
                .iter()
                .enumerate()
                .map(|(i, (_, n))| {
                    if i % 5 == 0 || i == 29 {
                        (format!("{}", i + 1), *n)
                    } else {
                        (String::new(), *n)
                    }
                })
                .collect();
            widgets::bar_chart(ui, p, &bars, 140.0, p.blue);
            let total: i32 = snap.forecast.iter().map(|f| f.1).sum();
            ui.label(
                RichText::new(format!("{total} Karten in den nächsten 30 Tagen"))
                    .color(p.muted)
                    .font(theme::body_font(10.5)),
            );
        });
}

fn intervals_card(ui: &mut Ui, p: &Palette, snap: &stats::Snapshot) {
    widgets::card_frame(p)
        .inner_margin(Margin::same(20))
        .show(ui, |ui| {
            widgets::section_title(ui, p, "Intervalle", "Wie weit deine Karten vorausschauen");
            ui.add_space(8.0);
            let max = snap.intervals.iter().map(|i| i.1).max().unwrap_or(0).max(1);
            for (label, value) in &snap.intervals {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(label)
                            .color(p.muted)
                            .font(theme::body_font(10.5)),
                    );
                    ui.add_space(4.0);
                    let w = (ui.available_width() - 48.0).max(40.0);
                    let (rect, _) =
                        ui.allocate_exact_size(Vec2::new(w, 12.0), egui::Sense::hover());
                    ui.painter().rect_filled(rect, 6.0, p.surface_alt);
                    let frac = *value as f32 / max as f32;
                    if frac > 0.0 {
                        let bar = egui::Rect::from_min_size(
                            rect.min,
                            Vec2::new((rect.width() * frac).max(8.0), 12.0),
                        );
                        ui.painter().rect_filled(bar, 6.0, p.accent);
                    }
                    widgets::right_aligned(ui, |ui| {
                        ui.label(
                            RichText::new(value.to_string())
                                .color(p.text_soft)
                                .font(theme::body_font(10.5)),
                        );
                    });
                });
            }
        });
}

fn states_card(ui: &mut Ui, p: &Palette, snap: &stats::Snapshot) {
    widgets::card_frame(p)
        .inner_margin(Margin::same(20))
        .show(ui, |ui| {
            widgets::section_title(ui, p, "Kartenbestand", "Verteilung über alle Karten");
            ui.add_space(10.0);
            let total = (snap.new_cards + snap.learning + snap.young + snap.mature + snap.suspended + snap.buried).max(1);
            ui.horizontal(|ui| {
                widgets::stack_bar(
                    ui,
                    p,
                    &[
                        (snap.new_cards as f32, p.blue),
                        (snap.learning as f32, p.amber),
                        (snap.young as f32, p.accent),
                        (snap.mature as f32, p.green),
                        (snap.suspended as f32, p.muted),
                        (snap.buried as f32, p.border_strong),
                    ],
                    14.0,
                );
            });
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                for (label, value, color) in [
                    ("Neu", snap.new_cards, p.blue),
                    ("Lernen", snap.learning, p.amber),
                    ("Jung", snap.young, p.accent),
                    ("Reif", snap.mature, p.green),
                    ("Suspendiert", snap.suspended, p.muted),
                    ("Aufgeschoben", snap.buried, p.border_strong),
                ] {
                    ui.horizontal(|ui| {
                        let (rect, _) =
                            ui.allocate_exact_size(Vec2::splat(8.0), egui::Sense::hover());
                        ui.painter().circle_filled(rect.center(), 3.5, color);
                        ui.label(
                            RichText::new(format!(
                                "{label}  {value}  ({:.0}%)",
                                value as f32 / total as f32 * 100.0
                            ))
                            .color(p.text_soft)
                            .font(theme::body_font(10.5)),
                        );
                        ui.add_space(8.0);
                    });
                }
            });
        });
}
