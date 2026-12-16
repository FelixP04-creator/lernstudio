use crate::model::{
    format_clock, format_day, format_day_short, format_interval, html_to_plain, now_secs,
    today_with_start, Collection, DeckConfig, NoteKind, NoteType, Template, DAY,
};
use crate::theme::{self, Palette};
use crate::ui::html::{card_html, render_html};
use crate::ui::{widgets, App, Screen};
use eframe::egui::{
    self, Align, Align2, Color32, Frame, Grid, Id, Margin, RichText, ScrollArea, Stroke, Ui, Vec2,
};

pub enum Dialog {
    Confirm(ConfirmState),
    NoteEditor(NoteEditorState),
    DeckOptions(DeckOptionsState),
    CardInfo(i64),
    NoteType(NoteTypeState),
    Io(IoState),
}

pub struct ConfirmState {
    pub title: String,
    pub body: String,
    pub confirm: String,
    pub danger: bool,
    pub action: ConfirmAction,
    pub check: Option<(String, bool)>,
}

pub enum ConfirmAction {
    DeleteNotes(Vec<i64>),
    DeleteCards(Vec<i64>),
    DeleteDeck(i64),
    DeleteNoteType(i64),
    ResetDemo,
    DeleteAll,
    Restore(String),
}

pub struct NoteEditorState {
    pub cid: i64,
    pub nid: i64,
    pub deck: i64,
    pub fields: Vec<String>,
    pub tags: String,
    pub answer: bool,
    pub error: Option<String>,
}

pub struct DeckOptionsState {
    pub deck: i64,
    pub cfg: DeckConfig,
    pub tab: usize,
    pub steps: String,
    pub relearn: String,
    pub weights: String,
    pub description: String,
    pub deck_name: String,
    pub error: Option<String>,
}

pub struct NoteTypeState {
    pub id: Option<i64>,
    pub name: String,
    pub cloze: bool,
    pub fields: String,
    pub qfmt: String,
    pub afmt: String,
    pub css: String,
    pub error: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IoKind {
    ImportCsv,
    ExportCsv,
}

pub struct IoState {
    pub kind: IoKind,
    pub path: String,
    pub deck: i64,
    pub nt: i64,
    pub delimiter: usize,
    pub with_html: bool,
    pub result: Option<String>,
}

impl IoState {
    pub fn new(kind: IoKind) -> Self {
        Self {
            kind,
            path: Collection::data_dir()
                .join(if kind == IoKind::ImportCsv {
                    "import.tsv"
                } else {
                    "export.tsv"
                })
                .display()
                .to_string(),
            deck: 1,
            nt: 1,
            delimiter: 0,
            with_html: true,
            result: None,
        }
    }
}

pub enum DeckMenuAction {
    Study(i64),
    Options(i64),
    NewChild(i64),
    Delete(i64),
}

pub fn deck_action(app: &mut App, action: DeckMenuAction) {
    match action {
        DeckMenuAction::Study(id) => app.start_review(id),
        DeckMenuAction::Options(id) => open_deck_options(app, id),
        DeckMenuAction::NewChild(id) => {
            let name = unique_child(&app.col, id);
            let child = app.col.add_deck(&name, Some(id));
            if let Some(d) = app.col.deck_mut(id) {
                d.collapsed = false;
            }
            app.col.save();
            app.home.deck = child;
            app.toast("Unterdeck angelegt");
        }
        DeckMenuAction::Delete(id) => {
            let name = app.col.deck_path(id);
            app.dialog = Some(Dialog::Confirm(ConfirmState {
                title: "Deck löschen?".into(),
                body: format!(
                    "„{}“ wird gelöscht. Du kannst die Karten vorher in ein anderes Deck verschieben.",
                    name
                ),
                confirm: "Deck löschen".into(),
                danger: true,
                action: ConfirmAction::DeleteDeck(id),
                check: Some(("Karten endgültig löschen".into(), false)),
            }));
        }
    }
}

pub fn open_deck_options(app: &mut App, deck: i64) {
    let Some(d) = app.col.deck(deck).cloned() else {
        return;
    };
    let cfg = app.col.deck_config(deck).clone();
    app.dialog = Some(Dialog::DeckOptions(DeckOptionsState {
        deck,
        tab: 0,
        steps: crate::model::steps_to_text(&cfg.learn_steps),
        relearn: crate::model::steps_to_text(&cfg.relearn_steps),
        weights: cfg.weights_text(),
        description: d.description,
        deck_name: d.name,
        cfg,
        error: None,
    }));
}

pub fn open_card_info(app: &mut App, cid: i64) {
    app.dialog = Some(Dialog::CardInfo(cid));
}

pub fn open_notetype(app: &mut App, id: Option<i64>) {
    let state = if let Some(id) = id {
        if let Some(nt) = app.col.notetype(id) {
            NoteTypeState {
                id: Some(id),
                name: nt.name.clone(),
                cloze: nt.kind == NoteKind::Cloze,
                fields: nt.fields.join("\n"),
                qfmt: nt
                    .templates
                    .first()
                    .map(|t| t.qfmt.clone())
                    .unwrap_or_default(),
                afmt: nt
                    .templates
                    .first()
                    .map(|t| t.afmt.clone())
                    .unwrap_or_default(),
                css: nt.css.clone(),
                error: None,
            }
        } else {
            return;
        }
    } else {
        NoteTypeState {
            id: None,
            name: "Neuer Kartentyp".into(),
            cloze: false,
            fields: "Vorderseite\nRückseite".into(),
            qfmt: "{{Vorderseite}}".into(),
            afmt: "{{FrontSide}}<div class=\"answer-rule\"></div>{{Rückseite}}".into(),
            css: String::new(),
            error: None,
        }
    };
    app.dialog = Some(Dialog::NoteType(state));
}

fn modal<R>(
    ctx: &egui::Context,
    p: &Palette,
    id: &str,
    width: f32,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    egui::Modal::new(Id::new(id))
        .frame(
            Frame::NONE
                .fill(p.surface)
                .corner_radius(18)
                .stroke(Stroke::new(1.0, p.border))
                .inner_margin(Margin::same(24))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 12],
                    blur: 36,
                    spread: 0,
                    color: p.shadow,
                }),
        )
        .show(ctx, |ui| {
            ui.set_width(width);
            add(ui)
        })
        .inner
}

pub fn show(app: &mut App, ctx: &egui::Context) {
    let Some(mut dialog) = app.dialog.take() else {
        return;
    };
    let p = app.p.clone();
    let mut keep = true;
    let mut replace: Option<Dialog> = None;
    match &mut dialog {
        Dialog::Confirm(state) => {
            if confirm(app, ctx, &p, state) {
                keep = false;
            }
        }
        Dialog::NoteEditor(state) => {
            if note_editor(app, ctx, &p, state, &mut replace) {
                keep = false;
            }
        }
        Dialog::DeckOptions(state) => {
            if deck_options(app, ctx, &p, state) {
                keep = false;
            }
        }
        Dialog::CardInfo(cid) => {
            if card_info(app, ctx, &p, *cid, &mut replace) {
                keep = false;
            }
        }
        Dialog::NoteType(state) => {
            if notetype_editor(app, ctx, &p, state) {
                keep = false;
            }
        }
        Dialog::Io(state) => {
            if io_dialog(app, ctx, &p, state) {
                keep = false;
            }
        }
    }
    if let Some(next) = replace {
        app.dialog = Some(next);
    } else if keep {
        app.dialog = Some(dialog);
    }
}

fn confirm(app: &mut App, ctx: &egui::Context, p: &Palette, state: &mut ConfirmState) -> bool {
    let mut close = false;
    let mut do_it = false;
    modal(ctx, p, "confirm", 430.0, |ui| {
        ui.label(
            RichText::new(&state.title)
                .color(p.text)
                .font(theme::display_font(20.0)),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new(&state.body)
                .color(p.muted)
                .font(theme::body_font(12.5)),
        );
        if let Some((label, value)) = &mut state.check {
            ui.add_space(10.0);
            ui.checkbox(value, RichText::new(label.as_str()).size(12.0));
        }
        ui.add_space(18.0);
        ui.horizontal(|ui| {
            if widgets::secondary_button(ui, p, "Abbrechen").clicked() {
                close = true;
            }
            widgets::right_aligned(ui, |ui| {
                let color = if state.danger { p.red } else { p.accent };
                let button = egui::Button::new(
                    RichText::new(&state.confirm)
                        .color(if state.danger { Color32::WHITE } else { p.on_accent })
                        .font(theme::display_font(13.5)),
                )
                .fill(color)
                .stroke(Stroke::NONE)
                .corner_radius(10)
                .min_size(Vec2::new(120.0, 38.0));
                if ui.add(button).clicked() {
                    do_it = true;
                }
            });
        });
    });
    if do_it {
        execute(app, state);
        close = true;
    }
    close
}

fn execute(app: &mut App, state: &ConfirmState) {
    match &state.action {
        ConfirmAction::DeleteNotes(nids) => {
            app.snapshot("Notizen gelöscht");
            app.col.delete_notes(nids);
            app.col.save();
            app.browse.selected.clear();
            app.browse.active = None;
            app.after_collection_change();
            app.toast("Notizen gelöscht");
        }
        ConfirmAction::DeleteCards(cids) => {
            app.snapshot("Karten gelöscht");
            app.col.delete_cards(cids);
            app.col.save();
            app.browse.selected.clear();
            app.browse.active = None;
            app.after_collection_change();
            app.toast("Karten gelöscht");
        }
        ConfirmAction::DeleteDeck(id) => {
            let delete_cards = state.check.as_ref().map(|c| c.1).unwrap_or(false);
            app.snapshot("Deck gelöscht");
            app.col.delete_deck(*id, delete_cards);
            app.col.save();
            app.home.deck = app.col.default_deck_id();
            app.review.current = None;
            app.after_collection_change();
            app.toast("Deck gelöscht");
        }
        ConfirmAction::DeleteNoteType(id) => {
            app.snapshot("Kartentyp gelöscht");
            let nids: Vec<i64> = app
                .col
                .notes
                .iter()
                .filter(|n| n.mid == *id)
                .map(|n| n.id)
                .collect();
            let set: std::collections::HashSet<i64> = nids.iter().copied().collect();
            app.col.cards.retain(|c| !set.contains(&c.nid));
            app.col.notes.retain(|n| n.mid != *id);
            app.col.notetypes.retain(|n| n.id != *id);
            app.col.save();
            app.after_collection_change();
            app.toast("Kartentyp gelöscht");
        }
        ConfirmAction::ResetDemo => {
            app.snapshot("Beispieldaten geladen");
            app.col.rebuild_demo();
            app.col.save();
            app.home.deck = app.col.default_deck_id();
            app.review.current = None;
            app.browse.active = None;
            app.after_collection_change();
            app.toast("Beispieldaten geladen");
        }
        ConfirmAction::DeleteAll => {
            app.snapshot("Sammlung geleert");
            app.col.clear_all();
            app.col.save();
            app.review.current = None;
            app.browse.active = None;
            app.after_collection_change();
            app.toast("Sammlung geleert");
        }
        ConfirmAction::Restore(path) => match Collection::import_backup(std::path::Path::new(path)) {
            Ok(mut col) => {
                app.snapshot("Sicherung geladen");
                let _ = col.rollover();
                app.col = col;
                app.col.save();
                app.home.deck = app.col.default_deck_id();
                app.review.current = None;
                app.after_collection_change();
                app.toast("Sicherung geladen");
            }
            Err(e) => app.toast_warn(format!("Sicherung konnte nicht geladen werden: {e}")),
        },
    }
}

fn note_editor(
    app: &mut App,
    ctx: &egui::Context,
    p: &Palette,
    state: &mut NoteEditorState,
    replace: &mut Option<Dialog>,
) -> bool {
    let Some(note) = app.col.note(state.nid).cloned() else {
        return true;
    };
    let Some(nt) = app.col.notetype(note.mid).cloned() else {
        return true;
    };
    let mut close = false;
    let mut save = false;
    let mut delete = false;
    modal(ctx, p, "note_editor", 640.0, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Notiz bearbeiten")
                    .color(p.text)
                    .font(theme::display_font(20.0)),
            );
            widgets::right_aligned(ui, |ui| {
                ui.label(
                    RichText::new(crate::ui::truncate(&nt.name, 40))
                        .color(p.muted)
                        .font(theme::body_font(10.5)),
                );
            });
        });
        ui.add_space(10.0);
        ScrollArea::vertical()
            .id_salt("note_editor_scroll")
            .max_height(470.0)
            .show(ui, |ui| {
                for (i, field) in nt.fields.iter().enumerate() {
                    ui.label(
                        RichText::new(field)
                            .color(p.muted)
                            .font(theme::body_font(10.5)),
                    );
                    if let Some(value) = state.fields.get_mut(i) {
                        ui.add(
                            egui::TextEdit::multiline(value)
                                .desired_rows(if i == 0 { 3 } else { 2 })
                                .desired_width(f32::INFINITY),
                        );
                    }
                    ui.add_space(4.0);
                }
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Tags")
                            .color(p.muted)
                            .font(theme::body_font(10.5)),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut state.tags)
                            .desired_width(320.0)
                            .hint_text("durch Leerzeichen getrennt"),
                    );
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Deck")
                            .color(p.muted)
                            .font(theme::body_font(10.5)),
                    );
                    crate::ui::combo_decks(ui, &app.col, &mut state.deck);
                });
                if let Some(error) = &state.error {
                    ui.label(
                        RichText::new(error)
                            .color(p.red)
                            .font(theme::body_font(11.0)),
                    );
                }
                ui.add_space(8.0);
                if widgets::secondary_button(
                    ui,
                    p,
                    if state.answer { "Vorschau ausblenden" } else { "Vorschau" },
                )
                .clicked()
                {
                    state.answer = !state.answer;
                }
                if state.answer {
                    let preview = crate::model::Note {
                        id: state.nid,
                        mid: nt.id,
                        fields: state.fields.clone(),
                        tags: vec![],
                        created: note.created,
                        modified: note.modified,
                    };
                    let ord = if nt.kind == NoteKind::Cloze { 1 } else { 0 };
                    let (q, a) = card_html(&nt, &preview, ord, true);
                    Frame::NONE
                        .fill(p.surface_alt)
                        .corner_radius(10)
                        .inner_margin(Margin::same(14))
                        .show(ui, |ui| {
                            render_html(ui, p, &q, &mut app.media, ui.available_width(), 17.0);
                            if state.answer {
                                widgets::divider(ui, p);
                                render_html(ui, p, &a, &mut app.media, ui.available_width(), 17.0);
                            }
                        });
                }
            });
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            if widgets::secondary_button(ui, p, "Abbrechen").clicked() {
                close = true;
            }
            if widgets::ghost_button(ui, p, "Löschen …").clicked() {
                delete = true;
            }
            widgets::right_aligned(ui, |ui| {
                if widgets::primary_button(ui, p, "Speichern").clicked() {
                    save = true;
                }
            });
        });
    });
    if save {
        let tags: Vec<String> = state
            .tags
            .split(|c: char| c == ',' || c.is_whitespace())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if state.fields.first().map(|f| f.trim().is_empty()).unwrap_or(true) {
            state.error = Some("Die erste Seite darf nicht leer sein.".into());
            return false;
        }
        app.snapshot("Notiz bearbeitet");
        app.col.update_note(state.nid, state.fields.clone(), tags);
        if let Some(card) = app.col.card(state.cid) {
            if card.did != state.deck {
                app.col.move_cards(&[state.cid], state.deck);
            }
        }
        app.col.save();
        app.browse.cache_key.clear();
        app.after_collection_change();
        app.toast("Notiz gespeichert");
        close = true;
    }
    if delete {
        *replace = Some(Dialog::Confirm(ConfirmState {
            title: "Notiz löschen?".into(),
            body: "Die Notiz und alle ihre Karten werden dauerhaft gelöscht.".into(),
            confirm: "Löschen".into(),
            danger: true,
            action: ConfirmAction::DeleteNotes(vec![state.nid]),
            check: None,
        }));
        close = true;
    }
    close
}

fn deck_options(
    app: &mut App,
    ctx: &egui::Context,
    p: &Palette,
    state: &mut DeckOptionsState,
) -> bool {
    let mut close = false;
    let mut save = false;
    let users = app
        .col
        .decks
        .iter()
        .filter(|d| d.config_id == state.cfg.id)
        .count();
    let deck_path = app.col.deck_path(state.deck);
    modal(ctx, p, "deck_options", 620.0, |ui| {
        ui.label(
            RichText::new("Deck-Optionen")
                .color(p.text)
                .font(theme::display_font(20.0)),
        );
        ui.label(
            RichText::new(format!(
                "{} · Einstellungen gelten für {} Deck(s)",
                deck_path, users
            ))
            .color(p.muted)
            .font(theme::body_font(10.5)),
        );
        ui.add_space(10.0);
        let tabs = ["Allgemein", "Grenzen", "Lernen", "Lapses", "FSRS", "Extras"];
        ui.horizontal_wrapped(|ui| {
            for (i, tab) in tabs.iter().enumerate() {
                if widgets::selectable_tag(ui, p, tab, state.tab == i).clicked() {
                    state.tab = i;
                }
            }
        });
        ui.add_space(12.0);
        ScrollArea::vertical()
            .id_salt("deck_options_scroll")
            .max_height(430.0)
            .show(ui, |ui| match state.tab {
                0 => {
                    ui.label(RichText::new("Deckname").color(p.muted).size(11.0));
                    ui.add(
                        egui::TextEdit::singleline(&mut state.deck_name)
                            .desired_width(f32::INFINITY),
                    );
                    ui.add_space(6.0);
                    ui.label(RichText::new("Name der Voreinstellung").color(p.muted).size(11.0));
                    ui.add(
                        egui::TextEdit::singleline(&mut state.cfg.name)
                            .desired_width(f32::INFINITY),
                    );
                    ui.add_space(6.0);
                    ui.label(RichText::new("Deck-Beschreibung").color(p.muted).size(11.0));
                    ui.add(
                        egui::TextEdit::multiline(&mut state.description)
                            .desired_rows(2)
                            .desired_width(f32::INFINITY),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new("Die Voreinstellung kann von mehreren Decks geteilt werden.")
                            .color(p.muted)
                            .font(theme::body_font(10.0)),
                    );
                }
                1 => {
                    ui.horizontal(|ui| {
                        ui.label("Neue Karten pro Tag");
                        ui.add(egui::DragValue::new(&mut state.cfg.new_per_day).range(0..=9999));
                    });
                    ui.horizontal(|ui| {
                        ui.label("Wiederholungen pro Tag");
                        ui.add(egui::DragValue::new(&mut state.cfg.reviews_per_day).range(0..=99999));
                    });
                    ui.label(
                        RichText::new("Die Grenzen gelten pro Deck und Lerntag. 0 bedeutet: keine neuen Karten.")
                            .color(p.muted)
                            .font(theme::body_font(10.0)),
                    );
                }
                2 => {
                    ui.label(RichText::new("Lernschritte").color(p.muted).size(11.0));
                    ui.add(egui::TextEdit::singleline(&mut state.steps).desired_width(300.0));
                    ui.label(
                        RichText::new("z. B. 1m 10m – der letzte Schritt führt in die Wiederholung.")
                            .color(p.muted)
                            .font(theme::body_font(10.0)),
                    );
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label("Abschlussintervall (Gut)");
                        ui.add(egui::DragValue::new(&mut state.cfg.graduating_interval).range(1..=365).suffix(" T"));
                    });
                    ui.horizontal(|ui| {
                        ui.label("Abschlussintervall (Einfach)");
                        ui.add(egui::DragValue::new(&mut state.cfg.easy_interval).range(1..=3650).suffix(" T"));
                    });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label("Reihenfolge neuer Karten");
                        egui::ComboBox::from_id_salt("new_order")
                            .selected_text(if state.cfg.new_order == "random" { "Zufällig" } else { "Position" })
                            .show_ui(ui, |ui| {
                                if ui.selectable_label(state.cfg.new_order == "position", "Position").clicked() {
                                    state.cfg.new_order = "position".into();
                                }
                                if ui.selectable_label(state.cfg.new_order == "random", "Zufällig").clicked() {
                                    state.cfg.new_order = "random".into();
                                }
                            });
                    });
                    let mut bury_new = state.cfg.bury_new;
                    let mut bury_rev = state.cfg.bury_reviews;
                    let mut bury_int = state.cfg.bury_interday;
                    if ui.checkbox(&mut bury_new, "Geschwisterkarten (neu) aufschieben").changed() {
                        state.cfg.bury_new = bury_new;
                    }
                    if ui.checkbox(&mut bury_rev, "Geschwisterkarten (Wiederholung) aufschieben").changed() {
                        state.cfg.bury_reviews = bury_rev;
                    }
                    if ui.checkbox(&mut bury_int, "Zwischentag-Lernkarten aufschieben").changed() {
                        state.cfg.bury_interday = bury_int;
                    }
                }
                3 => {
                    ui.label(RichText::new("Wiederlernschritte").color(p.muted).size(11.0));
                    ui.add(egui::TextEdit::singleline(&mut state.relearn).desired_width(300.0));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label("Leech-Schwelle (Fehlschläge)");
                        ui.add(egui::DragValue::new(&mut state.cfg.leech_threshold).range(1..=99));
                    });
                    let mut suspend = state.cfg.leech_suspend;
                    if ui.checkbox(&mut suspend, "Leech automatisch suspendieren").changed() {
                        state.cfg.leech_suspend = suspend;
                    }
                    ui.horizontal(|ui| {
                        ui.label("Neues Intervall nach Fehler");
                        ui.add(egui::DragValue::new(&mut state.cfg.new_interval).range(0.0..=1.0).speed(0.05));
                    });
                    ui.horizontal(|ui| {
                        ui.label("Maximales Intervall (Tage)");
                        ui.add(egui::DragValue::new(&mut state.cfg.max_interval).range(1..=36500));
                    });
                }
                4 => {
                    let mut fsrs = state.cfg.fsrs;
                    if ui.checkbox(&mut fsrs, "FSRS-Planung verwenden").changed() {
                        state.cfg.fsrs = fsrs;
                    }
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label("Gewünschte Trefferquote");
                        ui.add(
                            egui::Slider::new(&mut state.cfg.desired_retention, 0.70..=0.99)
                                .step_by(0.01),
                        );
                    });
                    ui.label(
                        RichText::new("0,90 bedeutet: Eine Karte wird so geplant, dass du sie mit 90 % Wahrscheinlichkeit erinnerst.")
                            .color(p.muted)
                            .font(theme::body_font(10.0)),
                    );
                    ui.add_space(8.0);
                    ui.label(RichText::new("FSRS-Parameter (21 Werte)").color(p.muted).size(11.0));
                    ui.add(
                        egui::TextEdit::multiline(&mut state.weights)
                            .desired_rows(4)
                            .desired_width(f32::INFINITY)
                            .font(egui::TextStyle::Monospace),
                    );
                    ui.horizontal(|ui| {
                        if widgets::ghost_button(ui, p, "Standardwerte").clicked() {
                            state.weights = crate::model::DEFAULT_WEIGHTS
                                .iter()
                                .map(|v| v.to_string())
                                .collect::<Vec<_>>()
                                .join(", ");
                        }
                        ui.label(
                            RichText::new(format!(
                                "{} Werte",
                                state.weights.split(',').filter(|s| !s.trim().is_empty()).count()
                            ))
                            .color(p.muted)
                            .font(theme::body_font(10.0)),
                        );
                    });
                }
                _ => {
                    let mut timer = state.cfg.show_timer;
                    if ui.checkbox(&mut timer, "Antwortzeit anzeigen").changed() {
                        state.cfg.show_timer = timer;
                    }
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new("Easy-Days, automatisches Vorlesen und benutzerdefinierte Lernschritte folgen in einer späteren Version.")
                            .color(p.muted)
                            .font(theme::body_font(10.0)),
                    );
                }
            });
        if let Some(error) = &state.error {
            ui.label(RichText::new(error).color(p.red).font(theme::body_font(11.0)));
        }
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            if widgets::secondary_button(ui, p, "Abbrechen").clicked() {
                close = true;
            }
            if widgets::ghost_button(ui, p, "Standard").clicked() {
                let id = state.cfg.id;
                let name = state.cfg.name.clone();
                state.cfg = DeckConfig::default();
                state.cfg.id = id;
                state.cfg.name = name;
                state.steps = crate::model::steps_to_text(&state.cfg.learn_steps);
                state.relearn = crate::model::steps_to_text(&state.cfg.relearn_steps);
                state.weights = state.cfg.weights_text();
            }
            widgets::right_aligned(ui, |ui| {
                if widgets::primary_button(ui, p, "Speichern").clicked() {
                    save = true;
                }
            });
        });
    });
    if save {
        let steps = crate::model::parse_steps(&state.steps);
        let relearn = crate::model::parse_steps(&state.relearn);
        if steps.is_empty() {
            state.error = Some("Mindestens ein Lernschritt ist nötig, z. B. 1m 10m.".into());
            return false;
        }
        if state.cfg.desired_retention < 0.70 || state.cfg.desired_retention > 0.99 {
            state.error = Some("Die Trefferquote muss zwischen 70 % und 99 % liegen.".into());
            return false;
        }
        state.cfg.learn_steps = steps;
        state.cfg.relearn_steps = relearn;
        state.cfg.set_weights_text(&state.weights);
        let id = state.cfg.id;
        if let Some(cfg) = app.col.configs.iter_mut().find(|c| c.id == id) {
            *cfg = state.cfg.clone();
        }
        if state.deck_name.trim().is_empty() {
            state.error = Some("Der Deckname darf nicht leer sein.".into());
            return false;
        }
        if let Some(deck) = app.col.deck_mut(state.deck) {
            deck.name = state.deck_name.trim().to_string();
            deck.description = state.description.clone();
        }
        app.col.save();
        app.toast("Deck-Optionen gespeichert");
        close = true;
    }
    close
}

fn card_info(
    app: &mut App,
    ctx: &egui::Context,
    p: &Palette,
    cid: i64,
    replace: &mut Option<Dialog>,
) -> bool {
    let Some(card) = app.col.card(cid).cloned() else {
        return true;
    };
    let Some(note) = app.col.note(card.nid).cloned() else {
        return true;
    };
    let Some(nt) = app.col.notetype(note.mid).cloned() else {
        return true;
    };
    let mut close = false;
    let mut edit = false;
    modal(ctx, p, "card_info", 560.0, |ui| {
        ui.label(
            RichText::new("Karteninfo")
                .color(p.text)
                .font(theme::display_font(20.0)),
        );
        ui.add_space(8.0);
        ScrollArea::vertical()
            .id_salt("card_info_body")
            .max_height(610.0)
            .show(ui, |ui| {
        Grid::new("card_info_grid")
            .num_columns(2)
            .spacing([20.0, 7.0])
            .show(ui, |ui| {
                let rows = [
                    ("Kartentyp", nt.name.clone()),
                    ("Deck", app.col.deck_path(card.did)),
                    ("Fälligkeit", if card.queue == 2 { format_day(card.due) } else { format_clock(card.due) }),
                    ("Intervall", format_interval(card.ivl as f32 * 86_400.0)),
                    ("Wiederholungen", card.reps.to_string()),
                    ("Fehlschläge", card.lapses.to_string()),
                    ("Stabilität", format!("{:.2} Tage", card.stability)),
                    ("Schwierigkeit", format!("{:.1} / 10", card.difficulty)),
                    (
                        "Abrufwahrscheinlichkeit",
                        if card.stability > 0.0 {
                            format!("{:.0} %", card.retrievability(today_with_start(app.col.prefs.day_start_hour)) * 100.0)
                        } else {
                            "–".to_string()
                        },
                    ),
                    ("Zuletzt gelernt", if card.last_review > 0 { format_day(card.last_review) } else { "–".into() }),
                    ("Karten-ID", card.id.to_string()),
                ];
                for (k, v) in rows {
                    ui.label(RichText::new(k).color(p.muted).size(11.0));
                    ui.label(RichText::new(v).color(p.text_soft).size(11.5));
                    ui.end_row();
                }
            });
        ui.add_space(10.0);
        widgets::divider(ui, p);
        ui.add_space(8.0);
        ui.label(
            RichText::new("Letzte Wiederholungen")
                .color(p.text)
                .font(theme::display_font(13.0)),
        );
        ScrollArea::vertical()
            .id_salt("card_info_log")
            .max_height(150.0)
            .show(ui, |ui| {
                let logs: Vec<_> = app
                    .col
                    .revlog
                    .iter()
                    .filter(|r| r.cid == cid)
                    .rev() .take(20)
                    .collect();
                if logs.is_empty() {
                    ui.label(RichText::new("Noch keine.").color(p.muted).size(11.0));
                }
                for log in logs {
                    let day = (log.ts - app.col.prefs.day_start_hour * 3600).div_euclid(DAY);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{}  {}  ·  {}  ·  {:.1}s",
                                format_day_short(day),
                                match log.ease {
                                    1 => "Nochmal",
                                    2 => "Schwer",
                                    3 => "Gut",
                                    _ => "Einfach",
                                },
                                format_interval(log.ivl as f32 * 86_400.0),
                                log.time_ms as f32 / 1000.0
                            ))
                            .color(theme::grade_color(p, log.ease))
                            .font(theme::body_font(10.0)),
                        );
                    });
                }
            });
            });
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            if widgets::secondary_button(ui, p, "Schließen").clicked() {
                close = true;
            }
            widgets::right_aligned(ui, |ui| {
                if widgets::primary_button(ui, p, "Notiz bearbeiten").clicked() {
                    edit = true;
                }
            });
        });
    });
    if edit {
        *replace = Some(Dialog::NoteEditor(NoteEditorState {
            cid,
            nid: note.id,
            deck: card.did,
            fields: note.fields.clone(),
            tags: note.tags.join(" "),
            answer: false,
            error: None,
        }));
        close = true;
    }
    close
}

fn notetype_editor(
    app: &mut App,
    ctx: &egui::Context,
    p: &Palette,
    state: &mut NoteTypeState,
) -> bool {
    let mut close = false;
    let mut save = false;
    let existing = state.id.and_then(|id| app.col.notetype(id).cloned());
    modal(ctx, p, "notetype_editor", 660.0, |ui| {
        ui.label(
            RichText::new(if state.id.is_some() {
                "Kartentyp bearbeiten"
            } else {
                "Neuer Kartentyp"
            })
            .color(p.text)
            .font(theme::display_font(20.0)),
        );
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label("Name");
            ui.add(egui::TextEdit::singleline(&mut state.name).desired_width(240.0));
            let mut cloze = state.cloze;
            if ui.checkbox(&mut cloze, "Lückentext").changed() {
                state.cloze = cloze;
            }
        });
        ui.add_space(6.0);
        ScrollArea::vertical()
            .id_salt("nt_editor_body")
            .max_height(560.0)
            .show(ui, |ui| {
        ui.label(
            RichText::new("Felder (eines pro Zeile)")
                .color(p.muted)
                .size(11.0),
        );
        ui.add(
            egui::TextEdit::multiline(&mut state.fields)
                .desired_rows(4)
                .desired_width(f32::INFINITY)
                .font(egui::TextStyle::Monospace),
        );
        ui.add_space(6.0);
        ui.label(
            RichText::new("Vorderseite (HTML, {{Feldname}} einsetzen)")
                .color(p.muted)
                .size(11.0),
        );
        ui.add(
            egui::TextEdit::multiline(&mut state.qfmt)
                .desired_rows(3)
                .desired_width(f32::INFINITY)
                .font(egui::TextStyle::Monospace),
        );
        ui.label(
            RichText::new("Rückseite ({{FrontSide}} zeigt die Vorderseite)")
                .color(p.muted)
                .size(11.0),
        );
        ui.add(
            egui::TextEdit::multiline(&mut state.afmt)
                .desired_rows(3)
                .desired_width(f32::INFINITY)
                .font(egui::TextStyle::Monospace),
        );
        ui.label(RichText::new("CSS (optional)").color(p.muted).size(11.0));
        ui.add(
            egui::TextEdit::multiline(&mut state.css)
                .desired_rows(2)
                .desired_width(f32::INFINITY)
                .font(egui::TextStyle::Monospace),
        );
        if existing.as_ref().map(|n| n.templates.len() > 1).unwrap_or(false) {
            ui.label(
                RichText::new("Weitere Vorlagen bleiben erhalten; hier wird die erste bearbeitet.")
                    .color(p.amber)
                    .font(theme::body_font(10.0)),
            );
        }
        if let Some(error) = &state.error {
            ui.label(RichText::new(error).color(p.red).font(theme::body_font(11.0)));
        }
            });
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            if widgets::secondary_button(ui, p, "Abbrechen").clicked() {
                close = true;
            }
            if state.id.is_some() && state.id.unwrap_or(0) <= 5 {
                if widgets::ghost_button(ui, p, "Standard wiederherstellen").clicked() {
                    if let Some(default) = crate::model::builtin_notetypes()
                        .into_iter()
                        .find(|n| n.id == state.id.unwrap_or(0))
                    {
                        state.name = default.name;
                        state.cloze = default.kind == NoteKind::Cloze;
                        state.fields = default.fields.join("\n");
                        state.qfmt = default.templates[0].qfmt.clone();
                        state.afmt = default.templates[0].afmt.clone();
                        state.css = default.css;
                    }
                }
            }
            widgets::right_aligned(ui, |ui| {
                if widgets::primary_button(ui, p, "Speichern").clicked() {
                    save = true;
                }
            });
        });
    });
    if save {
        let fields: Vec<String> = state
            .fields
            .lines()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if state.name.trim().is_empty() || fields.is_empty() {
            state.error = Some("Name und mindestens ein Feld sind nötig.".into());
            return false;
        }
        if state.qfmt.trim().is_empty() || state.afmt.trim().is_empty() {
            state.error = Some("Vorder- und Rückseite dürfen nicht leer sein.".into());
            return false;
        }
        app.snapshot("Kartentyp gespeichert");
        let kind = if state.cloze { NoteKind::Cloze } else { NoteKind::Basic };
        if let Some(id) = state.id {
            if let Some(nt) = app.col.notetype_mut(id) {
                nt.name = state.name.clone();
                nt.kind = kind;
                nt.fields = fields.clone();
                if let Some(t) = nt.templates.first_mut() {
                    t.qfmt = state.qfmt.clone();
                    t.afmt = state.afmt.clone();
                } else {
                    nt.templates.push(Template {
                        name: "Karte 1".into(),
                        qfmt: state.qfmt.clone(),
                        afmt: state.afmt.clone(),
                    });
                }
                nt.css = state.css.clone();
            }
            // Resize notes of this type and regenerate their cards.
            let nids: Vec<i64> = app
                .col
                .notes
                .iter()
                .filter(|n| n.mid == id)
                .map(|n| n.id)
                .collect();
            for nid in nids {
                if let Some(note) = app.col.note_mut(nid) {
                    note.fields.resize(fields.len(), String::new());
                }
                app.col.regenerate_for_note(nid);
            }
        } else {
            let id = app.col.new_id();
            app.col.notetypes.push(NoteType {
                id,
                name: state.name.clone(),
                kind,
                fields,
                templates: vec![Template {
                    name: "Karte 1".into(),
                    qfmt: state.qfmt.clone(),
                    afmt: state.afmt.clone(),
                }],
                css: state.css.clone(),
            });
        }
        app.col.save();
        app.browse.cache_key.clear();
        app.toast("Kartentyp gespeichert");
        close = true;
    }
    close
}

fn io_dialog(app: &mut App, ctx: &egui::Context, p: &Palette, state: &mut IoState) -> bool {
    let mut close = false;
    let mut run = false;
    let import = state.kind == IoKind::ImportCsv;
    modal(ctx, p, "io_dialog", 560.0, |ui| {
        ui.label(
            RichText::new(if import { "CSV importieren" } else { "CSV exportieren" })
                .color(p.text)
                .font(theme::display_font(20.0)),
        );
        ui.add_space(6.0);
        ui.label(
            RichText::new("Tabulator, Komma und Semikolon werden automatisch erkannt.")
                .color(p.muted)
                .font(theme::body_font(10.5)),
        );
        ui.add_space(10.0);
        ui.label(RichText::new("Datei").color(p.muted).size(11.0));
        ui.add(egui::TextEdit::singleline(&mut state.path).desired_width(f32::INFINITY));
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Deck").color(p.muted).size(11.0));
            crate::ui::combo_decks(ui, &app.col, &mut state.deck);
        });
        ui.horizontal(|ui| {
            ui.label(RichText::new("Kartentyp").color(p.muted).size(11.0));
            crate::ui::combo_notetypes(ui, &app.col, &mut state.nt);
        });
        if !import {
            let mut with_html = state.with_html;
            if ui.checkbox(&mut with_html, "HTML in Feldern behalten").changed() {
                state.with_html = with_html;
            }
        }
        if let Some(result) = &state.result {
            ui.add_space(8.0);
            Frame::NONE
                .fill(p.surface_alt)
                .corner_radius(8)
                .inner_margin(Margin::same(10))
                .show(ui, |ui| {
                    ui.label(RichText::new(result).color(p.text_soft).size(11.0));
                });
        }
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            if widgets::secondary_button(ui, p, "Schließen").clicked() {
                close = true;
            }
            widgets::right_aligned(ui, |ui| {
                if widgets::primary_button(
                    ui,
                    p,
                    if import { "Importieren" } else { "Exportieren" },
                )
                .clicked()
                {
                    run = true;
                }
            });
        });
    });
    if run {
        let path = state.path.trim().to_string();
        if import {
            match import_csv(app, &path, state.deck, state.nt) {
                Ok(msg) => {
                    state.result = Some(msg);
                    app.toast("CSV importiert");
                    app.browse.cache_key.clear();
                    app.after_collection_change();
                }
                Err(e) => state.result = Some(format!("Fehler: {e}")),
            }
        } else {
            match export_csv(app, &path, state.deck, state.nt, state.with_html) {
                Ok(msg) => {
                    state.result = Some(msg);
                    app.toast("CSV exportiert");
                }
                Err(e) => state.result = Some(format!("Fehler: {e}")),
            }
        }
    }
    close
}

fn unique_child(col: &Collection, parent: i64) -> String {
    let names: Vec<String> = col
        .decks
        .iter()
        .filter(|d| d.parent == Some(parent))
        .map(|d| d.name.clone())
        .collect();
    for base in ["Unterdeck", "Unterdeck 2", "Unterdeck 3"] {
        if !names.iter().any(|n| n == base) {
            return base.to_string();
        }
    }
    "Unterdeck".to_string()
}

// ---------------------------------------------------------------------------
// CSV
// ---------------------------------------------------------------------------

fn detect_delimiter(text: &str) -> char {
    let first = text.lines().next().unwrap_or("");
    let tabs = first.matches('\t').count();
    let commas = first.matches(',').count();
    let semis = first.matches(';').count();
    if tabs >= commas && tabs >= semis && tabs > 0 {
        '\t'
    } else if semis > commas {
        ';'
    } else if commas > 0 {
        ','
    } else {
        '\t'
    }
}

fn parse_csv(text: &str, delim: char) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut cell = String::new();
    let mut in_quotes = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    cell.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                cell.push(c);
            }
            continue;
        }
        match c {
            '"' if cell.is_empty() => in_quotes = true,
            c if c == delim => {
                row.push(std::mem::take(&mut cell));
            }
            '\n' => {
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
            }
            '\r' => {}
            _ => cell.push(c),
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push(row);
    }
    rows
}

fn import_csv(app: &mut App, path: &str, deck: i64, nt_id: i64) -> Result<String, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let Some(nt) = app.col.notetype(nt_id).cloned() else {
        return Err("Kartentyp nicht gefunden".into());
    };
    let delim = detect_delimiter(&text);
    let rows = parse_csv(&text, delim);
    if rows.is_empty() {
        return Err("Die Datei ist leer.".into());
    }
    let field_count = nt.fields.len();
    let mut start = 0;
    if rows[0].len() >= field_count {
        let first_matches = rows[0]
            .iter()
            .take(field_count)
            .zip(nt.fields.iter())
            .all(|(a, b)| a.trim().eq_ignore_ascii_case(b));
        if first_matches {
            start = 1;
        }
    }
    let mut added = 0;
    let mut skipped = 0;
    app.snapshot("CSV importiert");
    for row in rows.iter().skip(start) {
        if row.iter().all(|c| c.trim().is_empty()) {
            continue;
        }
        let mut fields = vec![String::new(); field_count];
        for (i, cell) in row.iter().take(field_count).enumerate() {
            fields[i] = cell.clone();
        }
        if fields.first().map(|s| s.trim().is_empty()).unwrap_or(true) {
            skipped += 1;
            continue;
        }
        let tags = if row.len() > field_count {
            row[field_count]
                .split(|c: char| c == ',' || c.is_whitespace())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        } else {
            vec![]
        };
        app.col.add_note(deck, nt.id, fields, tags, now_secs());
        added += 1;
    }
    app.col.save();
    Ok(format!(
        "{added} Notizen importiert, {skipped} übersprungen. Trennzeichen: {}",
        if delim == '\t' { "Tabulator" } else { "Komma/Semikolon" }
    ))
}

fn csv_escape(text: &str, delim: char) -> String {
    if text.contains('\n') || text.contains(delim) || text.contains('"') {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_string()
    }
}

fn export_csv(
    app: &mut App,
    path: &str,
    deck: i64,
    nt_id: i64,
    with_html: bool,
) -> Result<String, String> {
    let Some(nt) = app.col.notetype(nt_id).cloned() else {
        return Err("Kartentyp nicht gefunden".into());
    };
    let ids: std::collections::HashSet<i64> = app.col.subdeck_ids(deck).into_iter().collect();
    let note_ids: std::collections::HashSet<i64> = app
        .col
        .cards
        .iter()
        .filter(|c| ids.contains(&c.did))
        .map(|c| c.nid)
        .collect();
    let delim = '\t';
    let mut out = String::new();
    let header = nt
        .fields
        .iter()
        .cloned()
        .chain(["Tags".to_string(), "Deck".to_string()])
        .map(|s| csv_escape(&s, delim))
        .collect::<Vec<_>>()
        .join(&delim.to_string());
    out.push_str(&header);
    out.push('\n');
    let mut count = 0;
    for note in app.col.notes.iter().filter(|n| {
        n.mid == nt.id && note_ids.contains(&n.id)
    }) {
        let mut cells: Vec<String> = note
            .fields
            .iter()
            .map(|f| {
                if with_html {
                    f.clone()
                } else {
                    html_to_plain(f)
                }
            })
            .collect();
        cells.resize(nt.fields.len(), String::new());
        cells.push(note.tags.join(" "));
        let deck_name = app
            .col
            .cards
            .iter()
            .find(|c| c.nid == note.id)
            .map(|c| app.col.deck_path(c.did))
            .unwrap_or_default();
        cells.push(deck_name);
        out.push_str(
            &cells
                .iter()
                .map(|c| csv_escape(c, delim))
                .collect::<Vec<_>>()
                .join(&delim.to_string()),
        );
        out.push('\n');
        count += 1;
    }
    std::fs::write(path, out).map_err(|e| e.to_string())?;
    Ok(format!("{count} Notizen exportiert nach {path}"))
}
