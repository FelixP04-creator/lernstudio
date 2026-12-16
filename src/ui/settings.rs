use crate::model::{Accent, Collection};
use crate::theme::{self, Palette};
use crate::ui::{dialogs, widgets, App};
use eframe::egui::{self, Frame, Margin, RichText, Stroke, Ui, Vec2};

pub fn ui(app: &mut App, ui: &mut Ui) {
    let p = app.p.clone();
    ui.set_max_width(ui.available_width().min(1040.0));
    ui.label(
        RichText::new("Einstellungen")
            .color(p.text)
            .font(theme::display_font(26.0)),
    );
    ui.label(
        RichText::new("Mach Lernstudio zu deinem Lernstudio.")
            .color(p.muted)
            .font(theme::body_font(12.5)),
    );
    ui.add_space(14.0);
    let tabs = ["Darstellung", "Lernen", "Daten", "Kartentypen", "Über"];
    ui.horizontal_wrapped(|ui| {
        for (i, tab) in tabs.iter().enumerate() {
            if widgets::selectable_tag(ui, &p, tab, app.settings.tab == i).clicked() {
                app.settings.tab = i;
            }
        }
    });
    ui.add_space(14.0);
    match app.settings.tab {
        0 => appearance(app, ui, &p),
        1 => learning(app, ui, &p),
        2 => data(app, ui, &p),
        3 => notetypes(app, ui, &p),
        _ => about(app, ui, &p),
    }
    ui.add_space(30.0);
}

fn section(ui: &mut Ui, p: &Palette, title: &str, sub: &str, add: impl FnOnce(&mut Ui)) {
    widgets::card_frame(p)
        .inner_margin(Margin::same(20))
        .show(ui, |ui| {
            widgets::section_title(ui, p, title, sub);
            ui.add_space(10.0);
            add(ui);
        });
    ui.add_space(14.0);
}

fn appearance(app: &mut App, ui: &mut Ui, p: &Palette) {
    section(ui, p, "Erscheinungsbild", "Ruhig, hell und auf das Wesentliche reduziert.", |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Modus")
                    .color(p.muted)
                    .font(theme::body_font(12.0)),
            );
            let mut mode = if app.col.prefs.dark { 1 } else { 0 };
            widgets::segmented(ui, p, &["Hell", "Dunkel"], &mut mode);
            let new_dark = mode == 1;
            if new_dark != app.col.prefs.dark {
                app.col.prefs.dark = new_dark;
                app.col.save();
            }
        });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Akzentfarbe")
                    .color(p.muted)
                    .font(theme::body_font(12.0)),
            );
            for accent in Accent::ALL {
                let selected = app.col.prefs.accent == accent;
                let (rect, resp) = ui.allocate_exact_size(Vec2::splat(28.0), egui::Sense::click());
                let pal = theme::palette(app.col.prefs.dark, accent);
                ui.painter().circle_filled(rect.center(), 11.0, pal.accent);
                if selected {
                    ui.painter().circle_stroke(
                        rect.center(),
                        14.0,
                        Stroke::new(1.5, p.text),
                    );
                }
                if resp.clicked() {
                    app.col.prefs.accent = accent;
                    app.col.save();
                }
                resp.on_hover_text(accent.name());
            }
        });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Schriftgröße")
                    .color(p.muted)
                    .font(theme::body_font(12.0)),
            );
            ui.add(
                egui::Slider::new(&mut app.col.prefs.font_scale, 0.85..=1.2)
                    .step_by(0.05)
                    .show_value(false),
            );
            ui.label(
                RichText::new(format!("{:.0} %", app.col.prefs.font_scale * 100.0))
                    .color(p.text_soft)
                    .font(theme::body_font(11.0)),
            );
        });
        ui.add_space(8.0);
        let mut mobile = app.col.prefs.force_mobile;
        if ui
            .checkbox(&mut mobile, RichText::new("Mobiles Layout erzwingen").size(12.5))
            .changed()
        {
            app.col.prefs.force_mobile = mobile;
            app.col.save();
        }
        ui.label(
            RichText::new(
                "Die Oberfläche passt sich automatisch an schmale Fenster an. Das mobile Layout ist die Vorbereitung für eine spätere iOS-App.",
            )
            .color(p.muted)
            .font(theme::body_font(10.5)),
        );
    });
    section(ui, p, "Vorschau", "So sieht eine Karte im Lernmodus aus.", |ui| {
        Frame::NONE
            .fill(p.surface_alt)
            .corner_radius(12)
            .inner_margin(Margin::same(18))
            .show(ui, |ui| {
                ui.label(
                    RichText::new("Was ist die Hauptstadt von Spanien?")
                        .color(p.text)
                        .font(theme::display_font(18.0)),
                );
                ui.add_space(6.0);
                widgets::divider(ui, p);
                ui.add_space(6.0);
                ui.label(
                    RichText::new("Madrid.")
                        .color(p.green)
                        .font(theme::display_font(18.0)),
                );
            });
    });
}

fn learning(app: &mut App, ui: &mut Ui, p: &Palette) {
    section(ui, p, "Lernalltag", "Feinjustierung für deinen Tagesrhythmus.", |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Lerntag beginnt um")
                    .color(p.muted)
                    .font(theme::body_font(12.0)),
            );
            ui.add(
                egui::DragValue::new(&mut app.col.prefs.day_start_hour)
                    .range(0..=12)
                    .suffix(" Uhr"),
            );
            widgets::right_aligned(ui, |ui| {
                ui.label(
                    RichText::new("Anki-Standard: 4 Uhr")
                        .color(p.muted)
                        .font(theme::body_font(10.0)),
                );
            });
        });
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Karten früher zeigen")
                    .color(p.muted)
                    .font(theme::body_font(12.0)),
            );
            ui.add(
                egui::DragValue::new(&mut app.col.prefs.learn_ahead_min)
                    .range(0..=60)
                    .suffix(" Min"),
            );
            widgets::right_aligned(ui, |ui| {
                ui.label(
                    RichText::new("Lernkarten bis zu dieser Zeit vorziehen")
                        .color(p.muted)
                        .font(theme::body_font(10.0)),
                );
            });
        });
        ui.add_space(6.0);
        let mut timer = app.col.prefs.show_timer;
        if ui.checkbox(&mut timer, "Antwortzeit anzeigen").changed() {
            app.col.prefs.show_timer = timer;
            app.col.save();
        }
        let mut hints = app.col.prefs.show_hints;
        if ui.checkbox(&mut hints, "Tastaturhinweise anzeigen").changed() {
            app.col.prefs.show_hints = hints;
            app.col.save();
        }
    });
    section(ui, p, "Tastenkürzel", "Schneller lernen ohne Maus.", |ui| {
        let undo = crate::platform::shortcut("Z");
        let rows = [
            ("Leertaste", "Antwort zeigen"),
            ("1 – 4", "Nochmal, Schwer, Gut, Einfach"),
            ("E", "Notiz bearbeiten"),
            ("S", "Karte suspendieren"),
            ("B", "Karte aufschieben"),
            (undo.as_str(), "Rückgängig"),
            ("Esc", "Zurück zur Übersicht"),
        ];
        for (key, action) in rows {
            ui.horizontal(|ui| {
                crate::ui::shortcut_hint(ui, p, key);
                ui.label(
                    RichText::new(action)
                        .color(p.text_soft)
                        .font(theme::body_font(11.5)),
                );
            });
        }
    });
}

fn data(app: &mut App, ui: &mut Ui, p: &Palette) {
    section(ui, p, "Deine Sammlung", "Alles liegt lokal auf diesem Computer.", |ui| {
        let path = Collection::collection_path().display().to_string();
        ui.label(
            RichText::new(path)
                .color(p.text_soft)
                .font(egui::FontId::monospace(11.0)),
        );
        ui.horizontal(|ui| {
            if widgets::secondary_button(ui, p, "Jetzt speichern").clicked() {
                app.col.save();
                app.toast("Sammlung gespeichert");
            }
            ui.label(
                RichText::new(format!(
                    "{} Notizen · {} Karten · {} Wiederholungen",
                    app.col.notes.len(),
                    app.col.cards.len(),
                    app.col.revlog.len()
                ))
                .color(p.muted)
                .font(theme::body_font(10.5)),
            );
        });
        ui.add_space(8.0);
        widgets::divider(ui, p);
        ui.add_space(8.0);
        ui.label(
            RichText::new("Sicherung")
                .color(p.text)
                .font(theme::display_font(13.0)),
        );
        ui.horizontal(|ui| {
            widgets::text_input(ui, p, &mut app.settings.backup_path, "Sicherungsdatei", 360.0);
            if widgets::secondary_button(ui, p, "Sicherung erstellen").clicked() {
                match app.col.export_backup(std::path::Path::new(&app.settings.backup_path)) {
                    Ok(_) => app.toast("Sicherung erstellt"),
                    Err(e) => app.toast_warn(format!("Sicherung fehlgeschlagen: {e}")),
                }
            }
            if widgets::ghost_button(ui, p, "Sicherung laden …").clicked() {
                app.dialog = Some(dialogs::Dialog::Confirm(dialogs::ConfirmState {
                    title: "Sicherung laden?".into(),
                    body: "Die aktuelle Sammlung wird durch die Sicherung ersetzt.".into(),
                    confirm: "Laden".into(),
                    danger: true,
                    action: dialogs::ConfirmAction::Restore(app.settings.backup_path.clone()),
                    check: None,
                }));
            }
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if widgets::secondary_button(ui, p, "CSV importieren …").clicked() {
                let mut state = dialogs::IoState::new(dialogs::IoKind::ImportCsv);
                state.deck = app.col.default_deck_id();
                state.nt = app.add.nt;
                app.dialog = Some(dialogs::Dialog::Io(state));
            }
            if widgets::secondary_button(ui, p, "CSV exportieren …").clicked() {
                let mut state = dialogs::IoState::new(dialogs::IoKind::ExportCsv);
                state.deck = app.col.default_deck_id();
                state.nt = app.add.nt;
                app.dialog = Some(dialogs::Dialog::Io(state));
            }
        });
        ui.label(
            RichText::new("CSV ist der einfachste Weg, Karten mit anderen Programmen auszutauschen. .apkg-Dateien werden in dieser Version noch nicht gelesen.")
                .color(p.muted)
                .font(theme::body_font(10.0)),
        );
    });
    section(ui, p, "Zurücksetzen", "Vorsicht: Diese Aktionen lassen sich nur per Sicherung rückgängig machen.", |ui| {
        ui.horizontal(|ui| {
            if widgets::ghost_button(ui, p, "Beispieldaten neu laden").clicked() {
                app.dialog = Some(dialogs::Dialog::Confirm(dialogs::ConfirmState {
                    title: "Beispieldaten neu laden?".into(),
                    body: "Die aktuelle Sammlung wird durch die mitgelieferten Beispieldaten ersetzt.".into(),
                    confirm: "Neu laden".into(),
                    danger: true,
                    action: dialogs::ConfirmAction::ResetDemo,
                    check: None,
                }));
            }
            if widgets::ghost_button(ui, p, "Sammlung leeren …").clicked() {
                app.dialog = Some(dialogs::Dialog::Confirm(dialogs::ConfirmState {
                    title: "Sammlung leeren?".into(),
                    body: "Alle Notizen, Karten und Wiederholungen werden gelöscht. Decks und Kartentypen bleiben.".into(),
                    confirm: "Leeren".into(),
                    danger: true,
                    action: dialogs::ConfirmAction::DeleteAll,
                    check: None,
                }));
            }
        });
    });
}

fn notetypes(app: &mut App, ui: &mut Ui, p: &Palette) {
    widgets::card_frame(p)
        .inner_margin(Margin::same(20))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                widgets::section_title(
                    ui,
                    p,
                    "Kartentypen",
                    "Felder und Vorlagen bestimmen, wie Karten aussehen.",
                );
                widgets::right_aligned(ui, |ui| {
                    if widgets::primary_button(ui, p, "Neuer Kartentyp").clicked() {
                        dialogs::open_notetype(app, None);
                    }
                });
            });
            ui.add_space(10.0);
            let nts = app.col.notetypes.clone();
            for nt in nts {
                let count = app.col.notes.iter().filter(|n| n.mid == nt.id).count();
                Frame::NONE
                    .fill(p.surface_alt)
                    .corner_radius(12)
                    .inner_margin(Margin::symmetric(14, 10))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(&nt.name)
                                        .color(p.text)
                                        .font(theme::display_font(13.5)),
                                );
                                ui.label(
                                    RichText::new(format!(
                                        "{} · {} Felder · {} Vorlagen · {} Notizen",
                                        if nt.kind == crate::model::NoteKind::Cloze {
                                            "Lückentext"
                                        } else {
                                            "Standard"
                                        },
                                        nt.fields.len(),
                                        nt.templates.len(),
                                        count
                                    ))
                                    .color(p.muted)
                                    .font(theme::body_font(10.5)),
                                );
                            });
                            widgets::right_aligned(ui, |ui| {
                                if widgets::ghost_button(ui, p, "Bearbeiten").clicked() {
                                    dialogs::open_notetype(app, Some(nt.id));
                                }
                                if nt.id > 5 && widgets::icon_button(ui, p, "🗑", "Löschen").clicked() {
                                    app.dialog = Some(dialogs::Dialog::Confirm(dialogs::ConfirmState {
                                        title: "Kartentyp löschen?".into(),
                                        body: format!(
                                            "„{}“ und {} Notizen dieses Typs werden gelöscht.",
                                            nt.name, count
                                        ),
                                        confirm: "Löschen".into(),
                                        danger: true,
                                        action: dialogs::ConfirmAction::DeleteNoteType(nt.id),
                                        check: None,
                                    }));
                                }
                            });
                        });
                    });
                ui.add_space(8.0);
            }
        });
    ui.add_space(14.0);
}

fn about(app: &mut App, ui: &mut Ui, p: &Palette) {
    widgets::card_frame(p)
        .inner_margin(Margin::same(24))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                widgets::logo(ui, p, 54.0);
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Lernstudio")
                            .color(p.text)
                            .font(theme::display_font(24.0)),
                    );
                    ui.label(
                        RichText::new("Version 1.0 · eine moderne, lokale Lern-App")
                            .color(p.muted)
                            .font(theme::body_font(11.5)),
                    );
                });
            });
            ui.add_space(14.0);
            widgets::divider(ui, p);
            ui.add_space(14.0);
            ui.label(
                RichText::new(
                    "Lernstudio ist ein eigenständiger Wiederholungs-Lernbegleiter. Es übernimmt die wichtigsten Arbeitsabläufe von Anki: Decks, Notizen, Kartenvorlagen, Lückentexte, Suche, Bewertung, Statistik und ein FSRS-6-basiertes Planungssystem.",
                )
                .color(p.text_soft)
                .font(theme::body_font(12.5)),
            );
            ui.add_space(14.0);
            ui.label(
                RichText::new("Enthalten")
                    .color(p.text)
                    .font(theme::display_font(14.0)),
            );
            for line in [
                "Deckbaum mit Unterdecks und eigenen Optionen",
                "Einfache, umgekehrte, optionale und Lückentext-Karten",
                "FSRS-6 mit den Original-Standardparametern",
                "Suche mit deck:, tag:, is:, rated:, prop: und OR",
                "Statistik mit Kalender, Trefferquote, Prognose und Intervallen",
                "CSV-Austausch, Sicherung und Wiederherstellung",
            ] {
                ui.label(
                    RichText::new(format!("•  {line}"))
                        .color(p.text_soft)
                        .font(theme::body_font(11.5)),
                );
            }
            ui.add_space(14.0);
            ui.label(
                RichText::new("Noch nicht enthalten")
                    .color(p.text)
                    .font(theme::display_font(14.0)),
            );
            for line in [
                "AnkiWeb-Sync und AnkiHub (keine Server-Anbindung in dieser Version)",
                "Add-ons, Audio-Wiedergabe und LaTeX-Rendering",
                ".apkg-Import/-Export (CSV und Sicherungen sind verfügbar)",
                "Ein echter iOS-App-Store-Build – die mobile Oberfläche ist vorbereitet",
            ] {
                ui.label(
                    RichText::new(format!("•  {line}"))
                        .color(p.muted)
                        .font(theme::body_font(11.5)),
                );
            }
            ui.add_space(14.0);
            let _ = app;
        });
}
