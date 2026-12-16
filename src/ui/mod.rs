pub mod add;
pub mod browse;
pub mod dialogs;
pub mod home;
pub mod html;
pub mod review;
pub mod settings;
pub mod stats;
pub mod widgets;

use crate::model::{today_with_start, Collection};
use crate::theme::{self, Palette};
use eframe::egui::{
    self, Align, Align2, Color32, FontFamily, FontId, Frame, Layout, Margin, RichText, ScrollArea,
    Sense, Stroke, Ui, Vec2,
};
use std::collections::HashSet;
use std::path::PathBuf;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Home,
    Add,
    Browse,
    Stats,
    Settings,
    Review,
}

pub struct HomeState {
    pub deck: i64,
    pub search: String,
}

pub struct AddState {
    pub deck: i64,
    pub nt: i64,
    pub fields: Vec<String>,
    pub tags: String,
    pub focus: usize,
    pub show_answer: bool,
    pub error: Option<String>,
    pub media_path: String,
}

pub struct BrowseState {
    pub query: String,
    pub selected: HashSet<i64>,
    pub active: Option<i64>,
    pub sort: usize,
    pub desc: bool,
    pub cached: Vec<i64>,
    pub cache_key: String,
    pub show_editor: bool,
    pub tag_input: String,
    pub edit_for: Option<i64>,
    pub edit_fields: Vec<String>,
    pub edit_tags: String,
    pub edit_deck: i64,
}

pub struct ReviewState {
    pub deck: i64,
    pub queue: Vec<i64>,
    pub current: Option<i64>,
    pub show_answer: bool,
    pub start: Instant,
    pub answered: i32,
    pub correct: i32,
    pub total: i32,
    pub last: Option<(u8, String)>,
    pub typing: String,
    pub show_typing: bool,
}

pub struct StatsState {
    pub deck: Option<i64>,
    pub range: i64,
    pub tab: usize,
}

pub struct SettingsState {
    pub tab: usize,
    pub backup_path: String,
    pub import_path: String,
    pub export_path: String,
    pub io_result: Option<String>,
}

pub struct Toast {
    pub text: String,
    pub at: f64,
    pub kind: Color32,
}

pub struct App {
    pub col: Collection,
    pub p: Palette,
    pub screen: Screen,
    pub compact: bool,
    pub today: i64,
    pub media: html::MediaCache,
    pub home: HomeState,
    pub add: AddState,
    pub browse: BrowseState,
    pub review: ReviewState,
    pub stats: StatsState,
    pub settings: SettingsState,
    pub toast: Option<Toast>,
    pub undo: Vec<(String, Collection)>,
    pub redo: Vec<(String, Collection)>,
    pub dialog: Option<dialogs::Dialog>,
    pub screenshot: Option<PathBuf>,
    pub frame: u32,
    pub theme_key: Option<(bool, String, i32)>,
    pub sidebar_scroll: f32,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, screenshot: Option<PathBuf>) -> Self {
        theme::install_fonts(&cc.egui_ctx);
        let (mut col, msg) = Collection::open_or_create();
        if col.decks.is_empty() {
            col.rebuild_demo();
        }
        let today = today_with_start(col.prefs.day_start_hour);
        let deck = col.default_deck_id();
        let nt = col
            .notetypes
            .first()
            .map(|n| n.id)
            .unwrap_or(1);
        let p = theme::palette(col.prefs.dark, col.prefs.accent);
        let mut app = Self {
            col,
            p,
            screen: Screen::Home,
            compact: false,
            today,
            media: html::MediaCache::default(),
            home: HomeState {
                deck,
                search: String::new(),
            },
            add: AddState {
                deck,
                nt,
                fields: vec![String::new(); 2],
                tags: String::new(),
                focus: 0,
                show_answer: false,
                error: None,
                media_path: String::new(),
            },
            browse: BrowseState {
                query: String::new(),
                selected: HashSet::new(),
                active: None,
                sort: 0,
                desc: false,
                cached: Vec::new(),
                cache_key: String::new(),
                show_editor: false,
                tag_input: String::new(),
                edit_for: None,
                edit_fields: Vec::new(),
                edit_tags: String::new(),
                edit_deck: deck,
            },
            review: ReviewState {
                deck,
                queue: Vec::new(),
                current: None,
                show_answer: false,
                start: Instant::now(),
                answered: 0,
                correct: 0,
                total: 0,
                last: None,
                typing: String::new(),
                show_typing: false,
            },
            stats: StatsState {
                deck: None,
                range: 30,
                tab: 0,
            },
            settings: SettingsState {
                tab: 0,
                backup_path: Collection::data_dir()
                    .join("lernstudio-backup.lernstudio")
                    .display()
                    .to_string(),
                import_path: String::new(),
                export_path: Collection::data_dir()
                    .join("lernstudio-export.tsv")
                    .display()
                    .to_string(),
                io_result: None,
            },
            toast: msg.map(|m| Toast {
                text: m,
                at: 0.0,
                kind: Color32::from_rgb(190, 119, 7),
            }),
            undo: Vec::new(),
            redo: Vec::new(),
            dialog: None,
            screenshot,
            frame: 0,
            theme_key: None,
            sidebar_scroll: 0.0,
        };
        app.sync_add_fields();
        if std::env::var("LERNSTUDIO_COMPACT").ok().as_deref() == Some("1") {
            app.col.prefs.force_mobile = true;
        }
        if let Ok(screen) = std::env::var("LERNSTUDIO_SCREEN") {
            match screen.as_str() {
                "review" => app.start_review(deck),
                "add" => app.select_screen(Screen::Add),
                "browse" => app.select_screen(Screen::Browse),
                "stats" => app.select_screen(Screen::Stats),
                "settings" => app.select_screen(Screen::Settings),
                _ => {}
            }
            if std::env::var("LERNSTUDIO_ANSWER").ok().as_deref() == Some("1") {
                app.review.show_answer = true;
                app.review.current = app.review.queue.first().copied();
            }
        }
        if let Ok(dialog) = std::env::var("LERNSTUDIO_DIALOG") {
            match dialog.as_str() {
                "deck" => dialogs::open_deck_options(&mut app, deck),
                "note" => {
                    if let Some(cid) = app.col.cards.first().map(|c| c.id) {
                        app.open_note_for_card(cid);
                    }
                }
                "cardinfo" => {
                    if let Some(cid) = app.col.cards.first().map(|c| c.id) {
                        dialogs::open_card_info(&mut app, cid);
                    }
                }
                "notetype" => dialogs::open_notetype(&mut app, Some(1)),
                "io" => app.dialog = Some(dialogs::Dialog::Io(dialogs::IoState::new(dialogs::IoKind::ExportCsv))),
                "confirm" => {
                    app.dialog = Some(dialogs::Dialog::Confirm(dialogs::ConfirmState {
                        title: "Sammlung leeren?".into(),
                        body: "Alle Notizen, Karten und Wiederholungen werden gelöscht. Decks und Kartentypen bleiben.".into(),
                        confirm: "Leeren".into(),
                        danger: true,
                        action: dialogs::ConfirmAction::DeleteAll,
                        check: None,
                    }));
                }
                _ => {}
            }
        }
        app
    }

    pub fn toast(&mut self, text: impl Into<String>) {
        let color = self.p.green;
        self.toast = Some(Toast {
            text: text.into(),
            at: -1.0,
            kind: color,
        });
    }

    pub fn toast_warn(&mut self, text: impl Into<String>) {
        let color = self.p.amber;
        self.toast = Some(Toast {
            text: text.into(),
            at: -1.0,
            kind: color,
        });
    }

    pub fn snapshot(&mut self, label: &str) {
        self.undo.push((label.to_string(), self.col.clone()));
        if self.undo.len() > 24 {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    pub fn undo(&mut self) {
        if let Some((label, col)) = self.undo.pop() {
            self.redo.push((label.clone(), self.col.clone()));
            self.col = col;
            self.col.save();
            self.toast(format!("Rückgängig: {label}"));
            self.after_collection_change();
        } else {
            self.toast_warn("Nichts zum Rückgängigmachen");
        }
    }

    pub fn redo(&mut self) {
        if let Some((label, col)) = self.redo.pop() {
            self.undo.push((label.clone(), self.col.clone()));
            self.col = col;
            self.col.save();
            self.toast(format!("Wiederholt: {label}"));
            self.after_collection_change();
        }
    }

    pub fn save(&mut self) {
        self.col.save();
    }

    pub fn after_collection_change(&mut self) {
        self.browse.cache_key.clear();
        if self.review.current.is_some() {
            self.review.queue = self.col.study_queue(self.review.deck, self.today);
            if !self.review.queue.contains(&self.review.current.unwrap_or(0)) {
                self.review.current = self.review.queue.first().copied();
                self.review.show_answer = false;
                self.review.typing.clear();
                self.review.start = Instant::now();
            }
        }
    }

    pub fn sync_add_fields(&mut self) {
        let count = self
            .col
            .notetype(self.add.nt)
            .map(|n| n.fields.len())
            .unwrap_or(2);
        self.add.fields.resize(count, String::new());
        self.add.focus = self.add.focus.min(count.saturating_sub(1));
    }

    pub fn select_screen(&mut self, screen: Screen) {
        self.screen = screen;
        if screen == Screen::Add {
            self.add.deck = self.home.deck;
            self.sync_add_fields();
        }
        if screen == Screen::Browse {
            self.browse.cache_key.clear();
        }
    }

    pub fn start_review(&mut self, deck: i64) {
        self.review.deck = deck;
        self.review.queue = self.col.study_queue(deck, self.today);
        self.review.current = self.review.queue.first().copied();
        self.review.total = self.review.queue.len() as i32;
        self.review.show_answer = false;
        self.review.answer_instant();
        self.review.answered = 0;
        self.review.correct = 0;
        self.review.last = None;
        self.review.typing.clear();
        self.review.show_typing = false;
        self.screen = Screen::Review;
        self.home.deck = deck;
        self.col.prefs.last_deck = deck;
        if self.review.current.is_none() {
            self.review.queue.clear();
        }
    }

    pub fn next_card(&mut self) {
        self.review.queue = self.col.study_queue(self.review.deck, self.today);
        self.review.current = self.review.queue.first().copied();
        self.review.show_answer = false;
        self.review.answer_instant();
        self.review.typing.clear();
        self.review.show_typing = false;
    }

    pub fn answer(&mut self, rating: u8) {
        let Some(cid) = self.review.current else {
            return;
        };
        if !self.review.show_answer {
            return;
        }
        let elapsed = self.review.start.elapsed().as_millis().min(120_000) as i32;
        self.snapshot("Antwort");
        let Some(result) = crate::scheduler::answer(&mut self.col, cid, rating, elapsed, self.today)
        else {
            return;
        };
        self.review.answered += 1;
        if rating > 1 {
            self.review.correct += 1;
        }
        self.review.last = Some((rating, result.next_label.clone()));
        self.col.save();
        let name = match rating {
            1 => "Nochmal",
            2 => "Schwer",
            3 => "Gut",
            _ => "Einfach",
        };
        if result.suspended {
            self.toast_warn(format!(
                "{} · {} – Karte als Leeche suspendiert",
                name, result.next_label
            ));
        } else {
            self.toast(format!("{} · nächste Wiederholung {}", name, result.next_label));
        }
        self.next_card();
    }

    pub fn current_card(&self) -> Option<&crate::model::Card> {
        self.review.current.and_then(|id| self.col.card(id))
    }

    pub fn open_note_for_card(&mut self, cid: i64) {
        let Some(card) = self.col.card(cid).cloned() else {
            return;
        };
        let Some(note) = self.col.note(card.nid).cloned() else {
            return;
        };
        self.dialog = Some(dialogs::Dialog::NoteEditor(dialogs::NoteEditorState {
            cid,
            nid: card.nid,
            deck: card.did,
            fields: note.fields.clone(),
            tags: note.tags.join(" "),
            answer: false,
            error: None,
        }));
    }

    pub fn request_delete_note(&mut self, nid: i64) {
        let title = self
            .col
            .note(nid)
            .map(|n| n.first_field_plain())
            .unwrap_or_default();
        self.dialog = Some(dialogs::Dialog::Confirm(dialogs::ConfirmState {
            title: "Notiz löschen?".into(),
            body: format!(
                "„{}“ und alle zugehörigen Karten werden dauerhaft gelöscht.",
                truncate(&title, 70)
            ),
            confirm: "Löschen".into(),
            danger: true,
            action: dialogs::ConfirmAction::DeleteNotes(vec![nid]),
            check: None,
        }));
    }

    fn ensure_theme(&mut self, ctx: &egui::Context) {
        self.p = theme::palette(self.col.prefs.dark, self.col.prefs.accent);
        let key = (
            self.col.prefs.dark,
            self.col.prefs.accent.key().to_string(),
            (self.col.prefs.font_scale * 100.0) as i32,
        );
        if self.theme_key.as_ref() != Some(&key) {
            theme::apply(ctx, &self.p, self.col.prefs.font_scale);
            self.theme_key = Some(key);
        }
    }

    fn sync_day(&mut self) {
        let today = today_with_start(self.col.prefs.day_start_hour);
        if today != self.today {
            self.today = today;
            if let Some(msg) = self.col.rollover() {
                self.toast(msg);
            }
            self.col.save();
        }
    }

    fn shell(&mut self, ui: &mut Ui) {
        if self.screen == Screen::Review {
            review::ui(self, ui);
            return;
        }
        if self.compact {
            self.compact_topbar(ui);
            self.bottom_nav(ui);
            egui::CentralPanel::default()
                .frame(
                    Frame::NONE
                        .fill(self.p.bg)
                        .inner_margin(Margin::symmetric(16, 14)),
                )
                .show(ui, |ui| {
                    ScrollArea::vertical()
                        .id_salt("content_mobile")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_max_height(f32::INFINITY);
                            self.content(ui);
                        });
                });
        } else {
            self.sidebar(ui);
            egui::CentralPanel::default()
                .frame(
                    Frame::NONE
                        .fill(self.p.bg)
                        .inner_margin(Margin::symmetric(28, 22)),
                )
                .show(ui, |ui| {
                    ScrollArea::vertical()
                        .id_salt("content_desktop")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_max_height(f32::INFINITY);
                            self.content(ui);
                        });
                });
        }
    }

    fn content(&mut self, ui: &mut Ui) {
        match self.screen {
            Screen::Home => home::ui(self, ui),
            Screen::Add => add::ui(self, ui),
            Screen::Browse => browse::ui(self, ui),
            Screen::Stats => stats::ui(self, ui),
            Screen::Settings => settings::ui(self, ui),
            Screen::Review => review::ui(self, ui),
        }
    }

    fn sidebar(&mut self, ui: &mut Ui) {
        let p = self.p.clone();
        egui::Panel::left("sidebar")
            .exact_size(260.0)
            .resizable(false)
            .frame(
                Frame::NONE
                    .fill(p.surface)
                    .inner_margin(Margin::symmetric(14, 18)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    widgets::logo(ui, &p, 38.0);
                    ui.add_space(2.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("Lernstudio")
                                .color(p.text)
                                .font(theme::display_font(18.0)),
                        );
                        ui.add_space(-5.0);
                        ui.label(
                            RichText::new("Spaced Repetition")
                                .color(p.muted)
                                .font(theme::body_font(10.5)),
                        );
                    });
                });
                ui.add_space(18.0);
                if widgets::nav_item(ui, &p, "▤", "Decks", self.screen == Screen::Home).clicked() {
                    self.select_screen(Screen::Home);
                }
                if widgets::nav_item(ui, &p, "＋", "Karte hinzufügen", self.screen == Screen::Add)
                    .clicked()
                {
                    self.select_screen(Screen::Add);
                }
                if widgets::nav_item(ui, &p, "⌕", "Durchsuchen", self.screen == Screen::Browse)
                    .clicked()
                {
                    self.select_screen(Screen::Browse);
                }
                if widgets::nav_item(ui, &p, "◔", "Statistik", self.screen == Screen::Stats)
                    .clicked()
                {
                    self.select_screen(Screen::Stats);
                }
                if widgets::nav_item(ui, &p, "⚙", "Einstellungen", self.screen == Screen::Settings)
                    .clicked()
                {
                    self.select_screen(Screen::Settings);
                }
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("DECKS")
                            .color(p.muted)
                            .font(theme::body_font(10.0)),
                    );
                    widgets::right_aligned(ui, |ui| {
                        if widgets::icon_button(ui, &p, "＋", "Deck hinzufügen").clicked() {
                            let name = unique_deck_name(&self.col, "Neues Deck", None);
                            self.snapshot("Deck hinzugefügt");
                            let id = self.col.add_deck(&name, None);
                            self.home.deck = id;
                            self.col.save();
                            self.toast("Deck angelegt");
                        }
                    });
                });
                ui.add_space(2.0);
                ScrollArea::vertical()
                    .id_salt("deck_scroll")
                    .max_height(ui.available_height() - 110.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let roots = self.col.root_decks();
                        for id in roots {
                            self.deck_row(ui, id, 0);
                        }
                    });
                ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                    ui.add_space(2.0);
                    Frame::NONE
                        .fill(p.surface_alt)
                        .corner_radius(12)
                        .inner_margin(Margin::same(12))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("●")
                                        .color(p.green)
                                        .font(theme::body_font(10.0)),
                                );
                                ui.label(
                                    RichText::new("Lokal & privat")
                                        .color(p.text_soft)
                                        .font(theme::body_font(11.5)),
                                );
                                widgets::right_aligned(ui, |ui| {
                                    if widgets::icon_button(
                                        ui,
                                        &p,
                                        if p.dark { "☀" } else { "☾" },
                                        "Hell / dunkel",
                                    )
                                    .clicked()
                                    {
                                        self.col.prefs.dark = !self.col.prefs.dark;
                                        self.col.save();
                                    }
                                });
                            });
                            ui.label(
                                RichText::new("Deine Sammlung bleibt auf diesem Gerät.")
                                    .color(p.muted)
                                    .font(theme::body_font(10.5)),
                            );
                        });
                });
            });
    }

    fn deck_row(&mut self, ui: &mut Ui, id: i64, depth: usize) {
        let Some(deck) = self.col.deck(id).cloned() else {
            return;
        };
        let p = self.p.clone();
        let today = self.today;
        let counts = self.col.counts(id, true, today);
        let has_children = !self.col.child_decks(id).is_empty();
        let selected = self.home.deck == id;
        let (rect, resp) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), 31.0),
            Sense::click(),
        );
        if selected {
            ui.painter().rect_filled(rect, 8.0, p.accent_soft);
        } else if resp.hovered() {
            ui.painter().rect_filled(rect, 8.0, p.surface_alt);
        }
        let mut x = rect.left() + 6.0 + depth as f32 * 12.0;
        if has_children {
            let arrow = if deck.collapsed { "▸" } else { "▾" };
            let arrow_rect = egui::Rect::from_min_size(
                egui::pos2(x, rect.center().y - 8.0),
                Vec2::splat(16.0),
            );
            let arrow_resp = ui.interact(
                arrow_rect,
                egui::Id::new(("deck_arrow", id)),
                Sense::click(),
            );
            ui.painter().text(
                arrow_rect.center(),
                Align2::CENTER_CENTER,
                arrow,
                theme::body_font(10.0),
                p.muted,
            );
            if arrow_resp.clicked() {
                if let Some(d) = self.col.deck_mut(id) {
                    d.collapsed = !d.collapsed;
                }
                self.col.save();
            }
            x += 14.0;
        } else {
            x += 14.0;
        }
        ui.painter().circle_filled(
            egui::pos2(x + 3.0, rect.center().y),
            3.0,
            if selected { p.accent } else { p.muted },
        );
        let name = truncate(&deck.name, 20);
        ui.painter().text(
            egui::pos2(x + 12.0, rect.center().y),
            Align2::LEFT_CENTER,
            name,
            theme::body_font(13.0),
            if selected { p.accent } else { p.text },
        );
        if counts.due_total > 0 {
            let badge = counts.due_total.to_string();
            let w = 22.0;
            let br = egui::Rect::from_min_size(
                egui::pos2(rect.right() - w - 6.0, rect.center().y - 9.0),
                Vec2::new(w, 18.0),
            );
            ui.painter()
                .rect_filled(br, 9.0, if selected { p.accent } else { p.surface_alt });
            ui.painter().text(
                br.center(),
                Align2::CENTER_CENTER,
                badge,
                theme::body_font(10.5),
                if selected { p.on_accent } else { p.muted },
            );
        }
        if resp.clicked() {
            self.home.deck = id;
            self.col.prefs.last_deck = id;
            self.select_screen(Screen::Home);
        }
        if resp.double_clicked() {
            self.start_review(id);
        }
        let mut pending: Option<dialogs::DeckMenuAction> = None;
        resp.context_menu(|ui| {
            if ui.button("Lernen").clicked() {
                pending = Some(dialogs::DeckMenuAction::Study(id));
                ui.close();
            }
            if ui.button("Deck-Optionen …").clicked() {
                pending = Some(dialogs::DeckMenuAction::Options(id));
                ui.close();
            }
            if ui.button("Unterdeck anlegen").clicked() {
                pending = Some(dialogs::DeckMenuAction::NewChild(id));
                ui.close();
            }
            if ui.button("Löschen …").clicked() {
                pending = Some(dialogs::DeckMenuAction::Delete(id));
                ui.close();
            }
        });
        if let Some(action) = pending {
            dialogs::deck_action(self, action);
        }
        if !deck.collapsed {
            for child in self.col.child_decks(id) {
                self.deck_row(ui, child, depth + 1);
            }
        }
    }

    fn compact_topbar(&mut self, ui: &mut Ui) {
        let p = self.p.clone();
        egui::Panel::top("mobile_top")
            .frame(
                Frame::NONE
                    .fill(p.surface)
                    .inner_margin(Margin::symmetric(16, 10)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    widgets::logo(ui, &p, 28.0);
                    ui.label(
                        RichText::new("Lernstudio")
                            .color(p.text)
                            .font(theme::display_font(16.0)),
                    );
                    widgets::right_aligned(ui, |ui| {
                        if widgets::icon_button(ui, &p, "⌕", "Durchsuchen").clicked() {
                            self.select_screen(Screen::Browse);
                        }
                        if widgets::icon_button(ui, &p, if p.dark { "☀" } else { "☾" }, "Hell / dunkel")
                            .clicked()
                        {
                            self.col.prefs.dark = !self.col.prefs.dark;
                            self.col.save();
                        }
                    });
                });
            });
    }

    fn bottom_nav(&mut self, ui: &mut Ui) {
        let p = self.p.clone();
        egui::Panel::bottom("mobile_nav")
            .frame(
                Frame::NONE
                    .fill(p.surface)
                    .inner_margin(Margin::symmetric(6, 6))
                    .stroke(Stroke::new(1.0, p.border)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let items = [
                        ("▤", "Decks", Screen::Home),
                        ("＋", "Hinzufügen", Screen::Add),
                        ("⌕", "Suchen", Screen::Browse),
                        ("◔", "Statistik", Screen::Stats),
                        ("⚙", "Mehr", Screen::Settings),
                    ];
                    let w = (ui.available_width() - 8.0) / items.len() as f32;
                    for (icon, label, screen) in items {
                        let selected = self.screen == screen;
                        let (rect, resp) =
                            ui.allocate_exact_size(Vec2::new(w, 48.0), Sense::click());
                        if selected {
                            ui.painter().rect_filled(rect, 10.0, p.accent_soft);
                        }
                        ui.painter().text(
                            egui::pos2(rect.center().x, rect.top() + 15.0),
                            Align2::CENTER_CENTER,
                            icon,
                            theme::body_font(17.0),
                            if selected { p.accent } else { p.muted },
                        );
                        ui.painter().text(
                            egui::pos2(rect.center().x, rect.bottom() - 12.0),
                            Align2::CENTER_CENTER,
                            label,
                            theme::body_font(9.0),
                            if selected { p.accent } else { p.muted },
                        );
                        if resp.clicked() {
                            self.select_screen(screen);
                        }
                    }
                });
            });
    }

    fn overlays(&mut self, ctx: &egui::Context) {
        dialogs::show(self, ctx);
        if let Some(toast) = &mut self.toast {
            let now = ctx.input(|i| i.time);
            if toast.at < 0.0 {
                toast.at = now;
            }
            if now - toast.at < 3.2 {
                // fade out
                let alpha = ((3.2 - (now - toast.at)) / 0.35).clamp(0.0, 1.0);
                let color = toast.kind.gamma_multiply(alpha as f32);
                let text = toast.text.clone();
                egui::Area::new(egui::Id::new("toast_area"))
                    .anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -26.0))
                    .order(egui::Order::Tooltip)
                    .show(ctx, |ui| {
                        Frame::NONE
                            .fill(self.p.surface)
                            .stroke(Stroke::new(1.0, self.p.border))
                            .corner_radius(12)
                            .inner_margin(Margin::symmetric(16, 10))
                            .shadow(egui::epaint::Shadow {
                                offset: [0, 4],
                                blur: 14,
                                spread: 0,
                                color: self.p.shadow,
                            })
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("●")
                                            .color(color)
                                            .font(theme::body_font(10.0)),
                                    );
                                    ui.label(
                                        RichText::new(text)
                                            .color(self.p.text)
                                            .font(theme::body_font(13.0)),
                                    );
                                });
                            });
                    });
                ctx.request_repaint();
            } else {
                self.toast = None;
            }
        }
    }

    fn handle_screenshot(&mut self, ctx: &egui::Context) {
        if let Some(path) = &self.screenshot {
            self.frame += 1;
            ctx.request_repaint();
            if self.frame == 120 {
                let path = path.clone();
                ctx.request_screenshot(move |image| {
                    let resolution = image.resolution();
                    let mut bytes = Vec::with_capacity(image.pixels().len() * 4);
                    for p in image.pixels() {
                        bytes.extend_from_slice(&[p.r(), p.g(), p.b(), p.a()]);
                    }
                    if let Some(parent) = path.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    let _ = image::save_buffer(
                        &path,
                        &bytes,
                        resolution[0] as u32,
                        resolution[1] as u32,
                        image::ExtendedColorType::Rgba8,
                    );
                });
            }
            if self.frame >= 124 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.sync_day();
        self.ensure_theme(&ctx);
        self.compact = self.col.prefs.force_mobile || ui.available_width() < 860.0;
        let bg = self.p.bg;
        Frame::NONE.fill(bg).show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            self.shell(ui);
        });
        review::keyboard(self, &ctx);
        self.overlays(&ctx);
        self.handle_screenshot(&ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.col.save();
    }
}

impl ReviewState {
    fn answer_instant(&mut self) {
        self.start = Instant::now();
    }
}

pub fn truncate(text: &str, max: usize) -> String {
    let text = text.replace('\n', " ");
    if text.chars().count() <= max {
        text
    } else {
        let mut s: String = text.chars().take(max.saturating_sub(1)).collect();
        s.push('…');
        s
    }
}

fn unique_deck_name(col: &Collection, base: &str, parent: Option<i64>) -> String {
    let siblings: Vec<String> = col
        .decks
        .iter()
        .filter(|d| d.parent == parent)
        .map(|d| d.name.clone())
        .collect();
    if !siblings.iter().any(|n| n == base) {
        return base.to_string();
    }
    for i in 2..999 {
        let name = format!("{base} {i}");
        if !siblings.iter().any(|n| n == &name) {
            return name;
        }
    }
    base.to_string()
}

pub fn combo_decks(ui: &mut Ui, col: &Collection, selected: &mut i64) {
    let current = col.deck_path(*selected);
    egui::ComboBox::from_id_salt("deck_combo")
        .selected_text(RichText::new(truncate(&current, 36)).size(13.0))
        .width(260.0)
        .show_ui(ui, |ui| {
            let mut ids: Vec<i64> = col.decks.iter().map(|d| d.id).collect();
            ids.sort_by_key(|id| col.deck_path(*id));
            for id in ids {
                let path = col.deck_path(id);
                if ui
                    .selectable_label(*selected == id, RichText::new(path).size(13.0))
                    .clicked()
                {
                    *selected = id;
                }
            }
        });
}

pub fn combo_notetypes(ui: &mut Ui, col: &Collection, selected: &mut i64) {
    let current = col
        .notetype(*selected)
        .map(|n| n.name.clone())
        .unwrap_or_default();
    egui::ComboBox::from_id_salt("nt_combo")
        .selected_text(RichText::new(current).size(13.0))
        .width(220.0)
        .show_ui(ui, |ui| {
            for nt in &col.notetypes {
                if ui
                    .selectable_label(*selected == nt.id, RichText::new(&nt.name).size(13.0))
                    .clicked()
                {
                    *selected = nt.id;
                }
            }
        });
}

pub fn shortcut_hint(ui: &mut Ui, p: &Palette, text: &str) {
    Frame::NONE
        .fill(p.surface_alt)
        .corner_radius(6)
        .inner_margin(Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.label(
                RichText::new(text)
                    .color(p.muted)
                    .font(FontId::new(10.0, FontFamily::Proportional)),
            );
        });
}
