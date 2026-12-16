use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const DAY: i64 = 86_400;
pub const SCHEMA: u32 = 1;

pub const DEFAULT_WEIGHTS: [f32; 21] = [
    0.212, 1.2931, 2.3065, 8.2956, 6.4133, 0.8334, 3.0194, 0.001, 1.8722, 0.1666, 0.796, 1.4835,
    0.0614, 0.2629, 1.6483, 0.6014, 1.8729, 0.5425, 0.0912, 0.0658, 0.1542,
];

pub fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn today_with_start(start_hour: i64) -> i64 {
    (now_secs() - start_hour.clamp(0, 23) * 3600).div_euclid(DAY)
}

pub fn day_start_ts(day: i64, start_hour: i64) -> i64 {
    day * DAY + start_hour.clamp(0, 23) * 3600
}

pub fn today() -> i64 {
    today_with_start(4)
}

// ---------------------------------------------------------------------------
// Dates without a calendar crate
// ---------------------------------------------------------------------------

pub fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    ((y + if m <= 2 { 1 } else { 0 }) as i32, m, d)
}

pub fn weekday_from_days(z: i64) -> u32 {
    // 1970-01-01 was a Thursday (3 when Monday = 0).
    ((z + 3).rem_euclid(7)) as u32
}

pub fn format_day(day: i64) -> String {
    let (y, m, d) = civil_from_days(day);
    format!("{d:02}.{m:02}.{y}")
}

pub fn format_day_short(day: i64) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mär", "Apr", "Mai", "Jun", "Jul", "Aug", "Sep", "Okt", "Nov", "Dez",
    ];
    let (_, m, d) = civil_from_days(day);
    format!("{d}. {}", MONTHS[(m as usize).saturating_sub(1).min(11)])
}

pub fn format_day_long(day: i64) -> String {
    const WEEKDAYS: [&str; 7] = [
        "Montag",
        "Dienstag",
        "Mittwoch",
        "Donnerstag",
        "Freitag",
        "Samstag",
        "Sonntag",
    ];
    const MONTHS: [&str; 12] = [
        "Januar",
        "Februar",
        "März",
        "April",
        "Mai",
        "Juni",
        "Juli",
        "August",
        "September",
        "Oktober",
        "November",
        "Dezember",
    ];
    let (y, m, d) = civil_from_days(day);
    format!(
        "{}, {} {} {}",
        WEEKDAYS[weekday_from_days(day) as usize],
        d,
        MONTHS[(m as usize).saturating_sub(1).min(11)],
        y
    )
}

pub fn format_clock(secs: i64) -> String {
    let h = (secs / 3600).rem_euclid(24);
    let m = (secs % 3600) / 60;
    format!("{h:02}:{m:02}")
}

pub fn due_label(due_day: i64, today: i64) -> String {
    if due_day < today {
        format!("{} Tage überfällig", today - due_day)
    } else if due_day == today {
        "Heute".to_string()
    } else if due_day == today + 1 {
        "Morgen".to_string()
    } else if due_day < today + 31 {
        format!("in {} Tagen", due_day - today)
    } else {
        format_day_short(due_day)
    }
}

pub fn format_interval(seconds: f32) -> String {
    let s = seconds.max(0.0);
    if s < 60.0 {
        format!("{}s", s.round().max(1.0) as i64)
    } else if s < 3600.0 {
        format!("{}m", (s / 60.0).round().max(1.0) as i64)
    } else if s < 86_400.0 {
        let h = s / 3600.0;
        if h < 10.0 {
            format!("{h:.1}h").replace(".0h", "h")
        } else {
            format!("{}h", h.round() as i64)
        }
    } else {
        format_days(s / 86_400.0)
    }
}

pub fn format_days(days: f32) -> String {
    let d = days.max(0.0);
    if d < 30.0 {
        format!("{}d", d.round().max(1.0) as i64)
    } else if d < 365.0 {
        let m = d / 30.4375;
        if m < 10.0 {
            format!("{m:.1}mo").replace(".0mo", "mo")
        } else {
            format!("{}mo", m.round() as i64)
        }
    } else {
        let y = d / 365.25;
        if y < 10.0 {
            format!("{y:.1}j").replace(".0j", "j")
        } else {
            format!("{}j", y.round() as i64)
        }
    }
}

pub fn parse_steps(text: &str) -> Vec<i64> {
    let mut out = Vec::new();
    for part in text.split_whitespace() {
        let p = part.trim().to_lowercase();
        if p.is_empty() {
            continue;
        }
        let (num, unit) = p.split_at(p.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(p.len()));
        let n: f64 = num.parse().unwrap_or(0.0);
        let mult = match unit.trim() {
            "s" | "sek" | "sec" => 1.0,
            "m" | "min" => 60.0,
            "h" | "std" => 3600.0,
            "d" | "t" | "tag" | "tage" => 86_400.0,
            _ => 0.0,
        };
        let secs = (n * mult).round() as i64;
        if secs > 0 {
            out.push(secs);
        }
    }
    out
}

pub fn steps_to_text(steps: &[i64]) -> String {
    steps
        .iter()
        .map(|s| format_interval(*s as f32))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn html_to_plain(html: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    let mut tag = String::new();
    let mut chars = html.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '<' => {
                in_tag = true;
                tag.clear();
            }
            '>' if in_tag => {
                in_tag = false;
                let t = tag.trim().to_lowercase();
                if t == "br"
                    || t == "br/"
                    || t == "/div"
                    || t == "/p"
                    || t == "/li"
                    || t == "/tr"
                    || t == "hr"
                    || t == "hr/"
                {
                    out.push('\n');
                } else if t == "li" {
                    out.push_str("\n• ");
                } else if t.starts_with("img") {
                    out.push('▧');
                }
                tag.clear();
            }
            _ if in_tag => tag.push(c),
            '&' => {
                let mut ent = String::new();
                while let Some(&n) = chars.peek() {
                    ent.push(n);
                    chars.next();
                    if n == ';' || ent.len() > 10 {
                        break;
                    }
                }
                let e = ent.trim_end_matches(';');
                match e {
                    "nbsp" => out.push(' '),
                    "amp" => out.push('&'),
                    "lt" => out.push('<'),
                    "gt" => out.push('>'),
                    "quot" => out.push('"'),
                    "apos" | "#39" => out.push('\''),
                    _ => {
                        if let Some(hex) = e.strip_prefix("#x") {
                            if let Ok(v) = u32::from_str_radix(hex, 16) {
                                if let Some(ch) = char::from_u32(v) {
                                    out.push(ch);
                                }
                            }
                        } else if let Some(dec) = e.strip_prefix('#') {
                            if let Ok(v) = dec.parse::<u32>() {
                                if let Some(ch) = char::from_u32(v) {
                                    out.push(ch);
                                }
                            }
                        } else {
                            out.push('&');
                            out.push_str(e);
                        }
                    }
                }
            }
            _ => out.push(c),
        }
    }
    while out.contains("\n\n\n") {
        out = out.replace("\n\n\n", "\n\n");
    }
    out.trim().to_string()
}

// ---------------------------------------------------------------------------
// Preferences
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Accent {
    Indigo,
    Teal,
    Rose,
    Amber,
}

impl Accent {
    pub const ALL: [Accent; 4] = [Accent::Indigo, Accent::Teal, Accent::Rose, Accent::Amber];
    pub fn key(self) -> &'static str {
        match self {
            Accent::Indigo => "indigo",
            Accent::Teal => "teal",
            Accent::Rose => "rose",
            Accent::Amber => "amber",
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Accent::Indigo => "Indigo",
            Accent::Teal => "Petrol",
            Accent::Rose => "Rosé",
            Accent::Amber => "Bernstein",
        }
    }
    pub fn from_key(s: &str) -> Self {
        match s {
            "teal" => Accent::Teal,
            "rose" => Accent::Rose,
            "amber" => Accent::Amber,
            _ => Accent::Indigo,
        }
    }
}

#[derive(Clone)]
pub struct Prefs {
    pub dark: bool,
    pub accent: Accent,
    pub font_scale: f32,
    pub force_mobile: bool,
    pub day_start_hour: i64,
    pub learn_ahead_min: i64,
    pub show_timer: bool,
    pub show_hints: bool,
    pub last_deck: i64,
    pub seeded: bool,
    pub last_open_day: i64,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            dark: false,
            accent: Accent::Indigo,
            font_scale: 1.0,
            force_mobile: false,
            day_start_hour: 4,
            learn_ahead_min: 20,
            show_timer: true,
            show_hints: true,
            last_deck: 1,
            seeded: false,
            last_open_day: today(),
        }
    }
}

// ---------------------------------------------------------------------------
// Deck configuration
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub struct DeckConfig {
    pub id: i64,
    pub name: String,
    pub new_per_day: i32,
    pub reviews_per_day: i32,
    pub learn_steps: Vec<i64>,
    pub relearn_steps: Vec<i64>,
    pub graduating_interval: i32,
    pub easy_interval: i32,
    pub easy_bonus: f32,
    pub hard_interval: f32,
    pub new_interval: f32,
    pub max_interval: i32,
    pub leech_threshold: i32,
    pub leech_suspend: bool,
    pub desired_retention: f32,
    pub fsrs: bool,
    pub bury_new: bool,
    pub bury_reviews: bool,
    pub bury_interday: bool,
    pub show_timer: bool,
    pub new_order: String,
    pub fsrs_weights: Vec<f32>,
}

impl Default for DeckConfig {
    fn default() -> Self {
        Self {
            id: 1,
            name: "Standard".to_string(),
            new_per_day: 20,
            reviews_per_day: 200,
            learn_steps: vec![60, 600],
            relearn_steps: vec![600],
            graduating_interval: 1,
            easy_interval: 4,
            easy_bonus: 1.3,
            hard_interval: 1.2,
            new_interval: 0.0,
            max_interval: 36_500,
            leech_threshold: 8,
            leech_suspend: true,
            desired_retention: 0.9,
            fsrs: true,
            bury_new: true,
            bury_reviews: true,
            bury_interday: true,
            show_timer: true,
            new_order: "position".to_string(),
            fsrs_weights: DEFAULT_WEIGHTS.to_vec(),
        }
    }
}

impl DeckConfig {
    pub fn weights(&self) -> [f32; 21] {
        let mut w = DEFAULT_WEIGHTS;
        for (i, v) in self.fsrs_weights.iter().take(21).enumerate() {
            if v.is_finite() {
                w[i] = *v;
            }
        }
        w
    }
    pub fn weights_text(&self) -> String {
        self.weights()
            .iter()
            .map(|v| {
                let s = format!("{v}");
                s.trim_end_matches('0').trim_end_matches('.').to_string()
            })
            .collect::<Vec<_>>()
            .join(", ")
    }
    pub fn set_weights_text(&mut self, text: &str) {
        let vals: Vec<f32> = text
            .split(|c: char| c == ',' || c == ';' || c.is_whitespace())
            .filter_map(|s| s.trim().parse::<f32>().ok())
            .collect();
        if vals.len() >= 19 {
            self.fsrs_weights = vals.into_iter().take(21).collect();
        }
    }
}

// ---------------------------------------------------------------------------
// Decks, notes, cards
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub struct Deck {
    pub id: i64,
    pub name: String,
    pub parent: Option<i64>,
    pub collapsed: bool,
    pub created: i64,
    pub config_id: i64,
    pub description: String,
    pub filtered: bool,
    pub filter_query: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NoteKind {
    Basic,
    Cloze,
}

#[derive(Clone)]
pub struct Template {
    pub name: String,
    pub qfmt: String,
    pub afmt: String,
}

#[derive(Clone)]
pub struct NoteType {
    pub id: i64,
    pub name: String,
    pub kind: NoteKind,
    pub fields: Vec<String>,
    pub templates: Vec<Template>,
    pub css: String,
}

impl NoteType {
    pub fn field_index(&self, name: &str) -> Option<usize> {
        self.fields.iter().position(|f| f.eq_ignore_ascii_case(name))
    }
}

pub fn builtin_notetypes() -> Vec<NoteType> {
    let css = ".card { font-size: 20px; text-align: left; }\n.answer-rule { height: 1px; background: #d9dde8; margin: 18px 0; }\n.cloze { color: #5b6cff; font-weight: 600; }\n.type-answer { color: #8a91a3; font-size: 15px; }\nimg { max-width: 100%; }\n".to_string();
    vec![
        NoteType {
            id: 1,
            name: "Einfach".to_string(),
            kind: NoteKind::Basic,
            fields: vec!["Vorderseite".into(), "Rückseite".into()],
            templates: vec![Template {
                name: "Karte 1".into(),
                qfmt: "{{Vorderseite}}".into(),
                afmt: "{{FrontSide}}<div class=\"answer-rule\"></div>{{Rückseite}}".into(),
            }],
            css: css.clone(),
        },
        NoteType {
            id: 2,
            name: "Einfach (und umgekehrt)".to_string(),
            kind: NoteKind::Basic,
            fields: vec!["Vorderseite".into(), "Rückseite".into()],
            templates: vec![
                Template {
                    name: "Vorne → Hinten".into(),
                    qfmt: "{{Vorderseite}}".into(),
                    afmt: "{{FrontSide}}<div class=\"answer-rule\"></div>{{Rückseite}}".into(),
                },
                Template {
                    name: "Hinten → Vorne".into(),
                    qfmt: "{{Rückseite}}".into(),
                    afmt: "{{FrontSide}}<div class=\"answer-rule\"></div>{{Vorderseite}}".into(),
                },
            ],
            css: css.clone(),
        },
        NoteType {
            id: 3,
            name: "Einfach (optional umgekehrt)".to_string(),
            kind: NoteKind::Basic,
            fields: vec![
                "Vorderseite".into(),
                "Rückseite".into(),
                "Umgekehrt hinzufügen".into(),
            ],
            templates: vec![
                Template {
                    name: "Vorne → Hinten".into(),
                    qfmt: "{{Vorderseite}}".into(),
                    afmt: "{{FrontSide}}<div class=\"answer-rule\"></div>{{Rückseite}}".into(),
                },
                Template {
                    name: "Hinten → Vorne".into(),
                    qfmt: "{{#Umgekehrt hinzufügen}}{{Rückseite}}{{/Umgekehrt hinzufügen}}".into(),
                    afmt: "{{FrontSide}}<div class=\"answer-rule\"></div>{{Vorderseite}}".into(),
                },
            ],
            css: css.clone(),
        },
        NoteType {
            id: 4,
            name: "Lückentext".to_string(),
            kind: NoteKind::Cloze,
            fields: vec!["Text".into()],
            templates: vec![Template {
                name: "Lückentext".into(),
                qfmt: "{{cloze:Text}}".into(),
                afmt: "{{cloze:Text}}".into(),
            }],
            css,
        },
        NoteType {
            id: 5,
            name: "Einfach (Antwort tippen)".to_string(),
            kind: NoteKind::Basic,
            fields: vec!["Vorderseite".into(), "Rückseite".into()],
            templates: vec![Template {
                name: "Karte 1".into(),
                qfmt: "{{Vorderseite}}<br><br><span class=\"type-answer\">Antwort eingeben …</span>"
                    .into(),
                afmt: "{{FrontSide}}<div class=\"answer-rule\"></div>{{Rückseite}}".into(),
            }],
            css: String::new(),
        },
    ]
}

#[derive(Clone)]
pub struct Note {
    pub id: i64,
    pub mid: i64,
    pub fields: Vec<String>,
    pub tags: Vec<String>,
    pub created: i64,
    pub modified: i64,
}

impl Note {
    pub fn first_field_plain(&self) -> String {
        html_to_plain(self.fields.first().map(String::as_str).unwrap_or(""))
    }
    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.iter().any(|t| t.eq_ignore_ascii_case(tag))
    }
}

#[derive(Clone, Debug)]
pub struct Card {
    pub id: i64,
    pub nid: i64,
    pub did: i64,
    pub ord: u32,
    /// 0 new, 1 learn, 2 review, 3 relearn
    pub ctype: u8,
    /// 0 new, 1 learn, 2 review, 3 interday learning, -1 suspended, -2/-3/-4 buried
    pub queue: i32,
    pub due: i64,
    pub ivl: i32,
    pub factor: i32,
    pub reps: i32,
    pub lapses: i32,
    pub left: i32,
    pub flags: u8,
    pub stability: f32,
    pub difficulty: f32,
    pub last_review: i64,
    pub buried_on: i64,
}

impl Card {
    pub fn is_new(&self) -> bool {
        self.queue == 0
    }
    pub fn is_learning(&self) -> bool {
        self.queue == 1 || self.queue == 3
    }
    pub fn is_review(&self) -> bool {
        self.queue == 2
    }
    pub fn is_suspended(&self) -> bool {
        self.queue == -1
    }
    pub fn is_buried(&self) -> bool {
        self.queue <= -2
    }
    pub fn retrievability(&self, today: i64) -> f32 {
        if self.stability <= 0.0 || self.last_review <= 0 {
            return 0.0;
        }
        let elapsed = (today - self.last_review).max(0) as f32;
        crate::scheduler::retrievability(elapsed, self.stability)
    }
    pub fn next_due_day(&self) -> i64 {
        if self.queue == 2 {
            self.due
        } else {
            today()
        }
    }
    pub fn interval_days(&self) -> f32 {
        if self.queue == 2 {
            self.ivl as f32
        } else if self.queue == 1 || self.queue == 3 {
            (self.due - now_secs()).max(0) as f32 / 86_400.0
        } else {
            0.0
        }
    }
}

// ---------------------------------------------------------------------------
// Review log
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub struct RevLog {
    pub id: i64,
    pub cid: i64,
    /// 1 Again, 2 Hard, 3 Good, 4 Easy
    pub ease: u8,
    pub ivl: i32,
    pub last_ivl: i32,
    pub factor: i32,
    pub time_ms: i32,
    /// 0 learn, 1 review, 2 relearn, 3 filtered, 4 manual, 5 rescheduled
    pub rtype: u8,
    pub ts: i64,
}

// ---------------------------------------------------------------------------
// Collection
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub struct Collection {
    pub decks: Vec<Deck>,
    pub configs: Vec<DeckConfig>,
    pub notetypes: Vec<NoteType>,
    pub notes: Vec<Note>,
    pub cards: Vec<Card>,
    pub revlog: Vec<RevLog>,
    pub next_id: i64,
    pub prefs: Prefs,
    pub created: i64,
    pub dirty: bool,
}

pub struct Counts {
    pub new: i32,
    pub learning: i32,
    pub review: i32,
    pub total: i32,
    pub suspended: i32,
    pub buried: i32,
    pub due_total: i32,
    pub new_today: i32,
    pub review_today: i32,
}

impl Default for Counts {
    fn default() -> Self {
        Self {
            new: 0,
            learning: 0,
            review: 0,
            total: 0,
            suspended: 0,
            buried: 0,
            due_total: 0,
            new_today: 0,
            review_today: 0,
        }
    }
}

impl Collection {
    pub fn empty() -> Self {
        Self {
            decks: vec![],
            configs: vec![DeckConfig::default()],
            notetypes: builtin_notetypes(),
            notes: vec![],
            cards: vec![],
            revlog: vec![],
            next_id: 1,
            prefs: Prefs::default(),
            created: now_secs(),
            dirty: false,
        }
    }

    pub fn data_dir() -> PathBuf {
        static DATA_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
        if let Some(path) = DATA_DIR.get() {
            return path.clone();
        }
        if let Ok(p) = std::env::var("LERNSTUDIO_HOME") {
            let path = PathBuf::from(p);
            let _ = std::fs::create_dir_all(&path);
            let _ = DATA_DIR.set(path.clone());
            return path;
        }
        // macOS keeps the collection in ~/Library/Application Support, Windows
        // in %APPDATA%; see `platform` for the full list.
        let candidates = crate::platform::data_dir_candidates();
        let probe = |dir: &PathBuf| -> bool {
            if std::fs::create_dir_all(dir).is_err() {
                return false;
            }
            let test = dir.join(".write-probe");
            let ok = std::fs::write(&test, b"ok").is_ok();
            let _ = std::fs::remove_file(&test);
            ok
        };
        let chosen = candidates
            .iter()
            .find(|p| probe(p))
            .cloned()
            .unwrap_or_else(|| candidates[0].clone());
        let _ = DATA_DIR.set(chosen.clone());
        chosen
    }

    pub fn collection_path() -> PathBuf {
        Self::data_dir().join("collection.lernstudio")
    }

    pub fn media_dir() -> PathBuf {
        Self::data_dir().join("media")
    }

    pub fn open_or_create() -> (Self, Option<String>) {
        let path = Self::collection_path();
        let _ = std::fs::create_dir_all(Self::media_dir());
        if path.exists() {
            match std::fs::read_to_string(&path) {
                Ok(text) => match Self::parse(&text) {
                    Ok(mut c) => {
                        let msg = c.rollover();
                        return (c, msg);
                    }
                    Err(e) => {
                        let bad = Self::data_dir().join("collection.corrupt.lernstudio");
                        let _ = std::fs::copy(&path, &bad);
                        let mut c = Self::new_demo();
                        c.save();
                        return (
                            c,
                            Some(format!(
                                "Die Sammlung konnte nicht gelesen werden ({e}). Eine neue Beispielsammlung wurde angelegt."
                            )),
                        );
                    }
                },
                Err(e) => {
                    let mut c = Self::new_demo();
                    c.save();
                    return (c, Some(format!("Die Sammlung konnte nicht geöffnet werden: {e}")));
                }
            }
        }
        let mut c = Self::new_demo();
        c.prefs.seeded = true;
        c.save();
        (c, None)
    }

    pub fn new_demo() -> Self {
        let mut c = Self::empty();
        c.rebuild_demo();
        c
    }

    pub fn clear_all(&mut self) {
        self.notes.clear();
        self.cards.clear();
        self.revlog.clear();
        self.next_id = 100;
        self.prefs.seeded = false;
    }

    pub fn rebuild_demo(&mut self) {
        self.notes.clear();
        self.cards.clear();
        self.revlog.clear();
        self.decks.clear();
        self.configs = vec![DeckConfig::default()];
        self.notetypes = builtin_notetypes();
        self.next_id = 100;

        let d_lang = self.add_deck_internal("Sprachen", None);
        let d_es = self.add_deck_internal("Spanisch", Some(d_lang));
        let d_fr = self.add_deck_internal("Französisch", Some(d_lang));
        let d_sci = self.add_deck_internal("Naturwissenschaften", None);
        let d_bio = self.add_deck_internal("Biologie", Some(d_sci));
        let d_cs = self.add_deck_internal("Informatik", None);
        let d_math = self.add_deck_internal("Mathematik", None);

        for d in &mut self.decks {
            if d.id == d_es {
                d.description = "Alltagswortschatz und kleine Sätze.".into();
            } else if d.id == d_bio {
                d.description = "Zellen, Ökologie und der menschliche Körper.".into();
            } else if d.id == d_cs {
                d.description = "Grundlagen der Programmierung und Netze.".into();
            } else if d.id == d_math {
                d.description = "Analysis, Algebra und etwas Geometrie.".into();
            }
        }

        let es: Vec<(&str, &str)> = vec![
            ("la casa", "das Haus"),
            ("el libro", "das Buch"),
            ("aprender", "lernen"),
            ("la ciudad", "die Stadt"),
            ("el agua", "das Wasser"),
            ("rápido", "schnell"),
            ("aunque", "obwohl"),
            ("el camino", "der Weg"),
            ("la mañana", "der Morgen"),
            ("el corazón", "das Herz"),
        ];
        for (i, (front, back)) in es.iter().enumerate() {
            let kind = if i % 4 == 0 { 2 } else { 1 };
            self.seed_note(d_es, kind, vec![front.to_string(), back.to_string()], i as i64);
        }
        self.seed_cloze(
            d_es,
            "Madrid es la capital de {{c1::España}}.",
            &["Länder", "Europa"],
            3,
        );
        self.seed_cloze(
            d_es,
            "Por la mañana tomo un {{c1::café}} y leo el {{c2::periódico}}.",
            &["Alltag"],
            5,
        );

        let fr: Vec<(&str, &str)> = vec![
            ("bonjour", "guten Tag"),
            ("le fromage", "der Käse"),
            ("apprendre", "lernen"),
            ("la fenêtre", "das Fenster"),
            ("toujours", "immer"),
        ];
        for (i, (front, back)) in fr.iter().enumerate() {
            self.seed_note(d_fr, 2, vec![front.to_string(), back.to_string()], i as i64 + 2);
        }

        let bio: Vec<(&str, &str)> = vec![
            (
                "Welche Aufgabe haben Mitochondrien?",
                "Sie erzeugen ATP, die Energie der Zelle.",
            ),
            (
                "Was ist die Funktion der Ribosomen?",
                "Sie bauen Proteine aus Aminosäuren zusammen.",
            ),
            (
                "Wo findet die Photosynthese statt?",
                "In den Chloroplasten der Pflanzenzelle.",
            ),
            (
                "Was beschreibt die natürliche Selektion?",
                "Merkmale, die den Fortpflanzungserfolg erhöhen, werden häufiger.",
            ),
            (
                "Was ist ein Ökosystem?",
                "Eine Lebensgemeinschaft und ihr unbelebter Lebensraum.",
            ),
        ];
        for (i, (front, back)) in bio.iter().enumerate() {
            self.seed_note(d_bio, 1, vec![front.to_string(), back.to_string()], i as i64);
        }
        self.seed_cloze(
            d_bio,
            "Der {{c1::Zellkern}} enthält die Erbinformation einer eukaryotischen Zelle.",
            &["Zelle"],
            6,
        );

        let cs: Vec<(&str, &str)> = vec![
            (
                "Was ist der Unterschied zwischen Compiler und Interpreter?",
                "Ein Compiler übersetzt vorab, ein Interpreter führt den Quelltext Schritt für Schritt aus.",
            ),
            (
                "Wofür steht HTTP?",
                "Hypertext Transfer Protocol.",
            ),
            (
                "Was ist eine Variable?",
                "Ein benannter Speicherplatz für einen Wert, der sich ändern kann.",
            ),
            (
                "Was macht ein Algorithmus?",
                "Er beschreibt eine endliche Folge von Schritten zur Lösung eines Problems.",
            ),
            (
                "Was ist die Zeitkomplexität von binärer Suche?",
                "O(log n).",
            ),
        ];
        for (i, (front, back)) in cs.iter().enumerate() {
            self.seed_note(d_cs, 2, vec![front.to_string(), back.to_string()], i as i64 + 1);
        }

        let math: Vec<(&str, &str)> = vec![
            (
                "Was ist die Ableitung von x²?",
                "2x.",
            ),
            (
                "Was besagt der Satz des Pythagoras?",
                "a² + b² = c² in einem rechtwinkligen Dreieck.",
            ),
            (
                "Was ist die Lösung von 2x + 6 = 0?",
                "x = −3.",
            ),
        ];
        for (i, (front, back)) in math.iter().enumerate() {
            self.seed_note(d_math, 1, vec![front.to_string(), back.to_string()], i as i64 + 1);
        }

        self.prefs.last_deck = d_es;
        self.prefs.seeded = true;
        self.created = now_secs() - 60 * DAY;
        self.seed_history();
        self.rollover();
    }

    fn seed_note(&mut self, did: i64, mid: i64, fields: Vec<String>, variant: i64) {
        let tags = Vec::new();
        let nid = self.add_note(did, mid, fields, tags, now_secs() - 30 * DAY);
        let cards: Vec<i64> = self
            .cards
            .iter()
            .filter(|c| c.nid == nid)
            .map(|c| c.id)
            .collect();
        for (i, cid) in cards.iter().enumerate() {
            if let Some(card) = self.cards.iter_mut().find(|c| c.id == *cid) {
                let bucket = (variant + i as i64) % 4;
                match bucket {
                    0 => {
                        card.ctype = 2;
                        card.queue = 2;
                        card.ivl = 3 + (variant % 9) as i32;
                        card.due = today() + (variant % 5) as i64;
                        card.reps = 2 + (variant % 4) as i32;
                        card.factor = 2400 + (variant % 5) as i32 * 20;
                        card.stability = 5.0 + variant as f32;
                        card.difficulty = 4.5 + (variant % 4) as f32;
                        card.last_review = today() - card.ivl as i64;
                    }
                    1 => {
                        card.ctype = 1;
                        card.queue = 1;
                        card.due = now_secs() + 120;
                        card.left = 1;
                        card.reps = 1;
                        card.stability = 1.6;
                        card.difficulty = 4.0;
                    }
                    2 => {
                        card.ctype = 2;
                        card.queue = 2;
                        card.ivl = 1;
                        card.due = today() - 1;
                        card.reps = 1;
                        card.factor = 2500;
                        card.stability = 1.4;
                        card.difficulty = 5.0;
                        card.last_review = today() - 2;
                    }
                    _ => {}
                }
            }
        }
    }

    fn seed_cloze(&mut self, did: i64, text: &str, tags: &[&str], variant: i64) {
        let tags = tags.iter().map(|s| s.to_string()).collect();
        let nid = self.add_note(did, 4, vec![text.to_string()], tags, now_secs() - 20 * DAY);
        let cards: Vec<i64> = self
            .cards
            .iter()
            .filter(|c| c.nid == nid)
            .map(|c| c.id)
            .collect();
        for (i, cid) in cards.iter().enumerate() {
            if let Some(card) = self.cards.iter_mut().find(|c| c.id == *cid) {
                if (variant + i as i64) % 2 == 0 {
                    card.ctype = 2;
                    card.queue = 2;
                    card.ivl = 4 + i as i32;
                    card.due = today() + i as i64;
                    card.reps = 2;
                    card.factor = 2450;
                    card.stability = 4.5;
                    card.difficulty = 4.2;
                    card.last_review = today() - card.ivl as i64;
                } else {
                    card.due = i as i64 * 2;
                }
            }
        }
    }

    fn seed_history(&mut self) {
        let today = today();
        let review_cards: Vec<(i64, i32)> = self
            .cards
            .iter()
            .filter(|c| c.queue == 2)
            .map(|c| (c.id, c.ivl.max(1)))
            .collect();
        if review_cards.is_empty() {
            return;
        }
        let mut seed = 7u64;
        let mut id = 1;
        for back in (1..=42).rev() {
            let day = today - back;
            let wd = weekday_from_days(day);
            if wd >= 5 && back % 3 != 0 {
                continue;
            }
            let reps = 3 + (seed % 6) as usize;
            for k in 0..reps {
                seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                let idx = (seed as usize + k) % review_cards.len().max(1);
                let (cid, _ivl) = review_cards[idx];
                let ease = 1 + (seed % 100) as u8 / 18; // mostly good, some again
                let ease = ease.clamp(1, 4);
                self.revlog.push(RevLog {
                    id,
                    cid,
                    ease,
                    ivl: 3 + (seed % 20) as i32,
                    last_ivl: 1 + (seed % 8) as i32,
                    factor: 2500,
                    time_ms: 4_000 + (seed % 12_000) as i32,
                    rtype: if ease == 1 { 2 } else { 1 },
                    ts: day_start_ts(day, 4) + 9 * 3600 + (k as i64 * 900),
                });
                id += 1;
            }
        }
        self.next_id = self.next_id.max(id + 10);
    }

    pub fn add_deck_internal(&mut self, name: &str, parent: Option<i64>) -> i64 {
        let id = self.next_id;
        self.next_id += 1;
        self.decks.push(Deck {
            id,
            name: name.to_string(),
            parent,
            collapsed: false,
            created: today(),
            config_id: 1,
            description: String::new(),
            filtered: false,
            filter_query: String::new(),
        });
        id
    }

    pub fn new_id(&mut self) -> i64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    // -----------------------------------------------------------------------
    // Lookup helpers
    // -----------------------------------------------------------------------

    pub fn deck(&self, id: i64) -> Option<&Deck> {
        self.decks.iter().find(|d| d.id == id)
    }
    pub fn deck_mut(&mut self, id: i64) -> Option<&mut Deck> {
        self.decks.iter_mut().find(|d| d.id == id)
    }
    pub fn config(&self, id: i64) -> &DeckConfig {
        self.configs
            .iter()
            .find(|c| c.id == id)
            .unwrap_or(&self.configs[0])
    }
    pub fn config_mut(&mut self, id: i64) -> &mut DeckConfig {
        if !self.configs.iter().any(|c| c.id == id) {
            let idx = 0;
            return &mut self.configs[idx];
        }
        self.configs.iter_mut().find(|c| c.id == id).unwrap()
    }
    pub fn deck_config(&self, deck_id: i64) -> &DeckConfig {
        let cid = self.deck(deck_id).map(|d| d.config_id).unwrap_or(1);
        self.config(cid)
    }
    pub fn note(&self, id: i64) -> Option<&Note> {
        self.notes.iter().find(|n| n.id == id)
    }
    pub fn note_mut(&mut self, id: i64) -> Option<&mut Note> {
        self.notes.iter_mut().find(|n| n.id == id)
    }
    pub fn card(&self, id: i64) -> Option<&Card> {
        self.cards.iter().find(|c| c.id == id)
    }
    pub fn card_mut(&mut self, id: i64) -> Option<&mut Card> {
        self.cards.iter_mut().find(|c| c.id == id)
    }
    pub fn notetype(&self, id: i64) -> Option<&NoteType> {
        self.notetypes.iter().find(|n| n.id == id)
    }
    pub fn notetype_mut(&mut self, id: i64) -> Option<&mut NoteType> {
        self.notetypes.iter_mut().find(|n| n.id == id)
    }
    pub fn note_cards(&self, nid: i64) -> Vec<&Card> {
        self.cards.iter().filter(|c| c.nid == nid).collect()
    }

    pub fn deck_path(&self, id: i64) -> String {
        let mut parts = Vec::new();
        let mut cur = Some(id);
        let mut guard = 0;
        while let Some(cid) = cur {
            guard += 1;
            if guard > 32 {
                break;
            }
            if let Some(d) = self.deck(cid) {
                parts.push(d.name.clone());
                cur = d.parent;
            } else {
                break;
            }
        }
        parts.reverse();
        parts.join("::")
    }

    pub fn deck_depth(&self, id: i64) -> usize {
        let mut depth = 0;
        let mut cur = self.deck(id).and_then(|d| d.parent);
        while let Some(cid) = cur {
            depth += 1;
            if depth > 32 {
                break;
            }
            cur = self.deck(cid).and_then(|d| d.parent);
        }
        depth
    }

    pub fn subdeck_ids(&self, id: i64) -> Vec<i64> {
        let mut out = vec![id];
        let mut i = 0;
        while i < out.len() {
            let cur = out[i];
            for d in &self.decks {
                if d.parent == Some(cur) && !out.contains(&d.id) {
                    out.push(d.id);
                }
            }
            i += 1;
        }
        out
    }

    pub fn root_decks(&self) -> Vec<i64> {
        let mut ids: Vec<i64> = self
            .decks
            .iter()
            .filter(|d| d.parent.is_none() || !self.decks.iter().any(|p| Some(p.id) == d.parent))
            .map(|d| d.id)
            .collect();
        ids.sort_by_key(|id| {
            self.deck(*id)
                .map(|d| d.name.to_lowercase())
                .unwrap_or_default()
        });
        ids
    }

    pub fn child_decks(&self, id: i64) -> Vec<i64> {
        let mut ids: Vec<i64> = self
            .decks
            .iter()
            .filter(|d| d.parent == Some(id))
            .map(|d| d.id)
            .collect();
        ids.sort_by_key(|id| {
            self.deck(*id)
                .map(|d| d.name.to_lowercase())
                .unwrap_or_default()
        });
        ids
    }

    pub fn default_deck_id(&self) -> i64 {
        self.decks
            .iter()
            .find(|d| d.id == self.prefs.last_deck)
            .map(|d| d.id)
            .or_else(|| self.decks.first().map(|d| d.id))
            .unwrap_or(1)
    }

    // -----------------------------------------------------------------------
    // Counts and study queue
    // -----------------------------------------------------------------------

    pub fn counts(&self, deck_id: i64, stacked: bool, today: i64) -> Counts {
        let ids: HashSet<i64> = if stacked {
            self.subdeck_ids(deck_id).into_iter().collect()
        } else {
            [deck_id].into_iter().collect()
        };
        let mut c = Counts::default();
        let mut new_total = 0;
        let mut review_total = 0;
        let mut new_seen: HashSet<i64> = HashSet::new();
        let mut review_seen: HashSet<i64> = HashSet::new();
        let now = now_secs();
        for card in self.cards.iter().filter(|c| ids.contains(&c.did)) {
            c.total += 1;
            match card.queue {
                0 => new_total += 1,
                1 | 3 => {
                    if card.due <= now + self.prefs.learn_ahead_min * 60 {
                        c.learning += 1;
                        c.due_total += 1;
                    }
                }
                2 => {
                    if card.due <= today {
                        review_total += 1;
                        c.due_total += 1;
                    }
                }
                -1 => c.suspended += 1,
                -4..=-2 => c.buried += 1,
                _ => {}
            }
        }
        let cfg = self.deck_config(deck_id);
        for log in &self.revlog {
            if log.ts >= day_start_ts(today, self.prefs.day_start_hour) {
                if let Some(card) = self.card(log.cid) {
                    if ids.contains(&card.did) {
                        if log.rtype == 0 {
                            new_seen.insert(log.cid);
                        } else {
                            review_seen.insert(log.cid);
                        }
                    }
                }
            }
        }
        let new_done = new_seen.len() as i32;
        let review_done = review_seen.len() as i32;
        c.new_today = new_done;
        c.review_today = review_done;
        let new_remaining = (cfg.new_per_day - new_done).max(0);
        let review_remaining = (cfg.reviews_per_day - review_done).max(0);
        c.new = new_total.min(new_remaining);
        c.review = review_total.min(review_remaining);
        c.due_total = c.new + c.learning + c.review;
        c
    }

    pub fn study_queue(&self, deck_id: i64, today: i64) -> Vec<i64> {
        let ids = self.subdeck_ids(deck_id);
        let set: HashSet<i64> = ids.iter().copied().collect();
        let cfg = self.deck_config(deck_id);
        let now = now_secs();
        let learn_ahead = now + self.prefs.learn_ahead_min * 60;

        let mut new_seen: HashSet<i64> = HashSet::new();
        let mut review_seen: HashSet<i64> = HashSet::new();
        for log in &self.revlog {
            if log.ts >= day_start_ts(today, self.prefs.day_start_hour) {
                if let Some(card) = self.card(log.cid) {
                    if set.contains(&card.did) {
                        if log.rtype == 0 {
                            new_seen.insert(log.cid);
                        } else {
                            review_seen.insert(log.cid);
                        }
                    }
                }
            }
        }
        let new_done = new_seen.len() as i32;
        let review_done = review_seen.len() as i32;

        let mut learning: Vec<&Card> = self
            .cards
            .iter()
            .filter(|c| set.contains(&c.did) && (c.queue == 1 || c.queue == 3) && c.due <= learn_ahead)
            .collect();
        learning.sort_by_key(|c| (c.due, c.id));

        let mut reviews: Vec<&Card> = self
            .cards
            .iter()
            .filter(|c| set.contains(&c.did) && c.queue == 2 && c.due <= today)
            .collect();
        reviews.sort_by_key(|c| (c.due, c.id));

        let mut new_cards: Vec<&Card> = self
            .cards
            .iter()
            .filter(|c| set.contains(&c.did) && c.queue == 0)
            .collect();
        if cfg.new_order == "random" {
            new_cards.sort_by_key(|c| {
                let mut h = (c.id as u64).wrapping_mul(2_654_435_761);
                h ^= h >> 13;
                h
            });
        } else {
            new_cards.sort_by_key(|c| (c.due, c.id));
        }

        let review_remaining = (cfg.reviews_per_day - review_done).max(0) as usize;
        let new_remaining = (cfg.new_per_day - new_done).max(0) as usize;

        let mut queue: Vec<i64> = Vec::new();
        let mut added_reviews = 0usize;
        for c in reviews {
            if added_reviews >= review_remaining {
                break;
            }
            queue.push(c.id);
            added_reviews += 1;
        }
        for c in learning {
            queue.push(c.id);
        }
        // Interday learning sits between reviews and new cards in Anki's default mix.
        let mut new_added = 0usize;
        for c in new_cards {
            if new_added >= new_remaining {
                break;
            }
            queue.push(c.id);
            new_added += 1;
        }
        queue
    }

    pub fn due_today_total(&self, today: i64) -> i32 {
        self.decks
            .iter()
            .filter(|d| d.parent.is_none())
            .map(|d| self.counts(d.id, true, today).due_total)
            .sum()
    }

    pub fn cards_of_note(&self, nid: i64) -> Vec<i64> {
        self.cards
            .iter()
            .filter(|c| c.nid == nid)
            .map(|c| c.id)
            .collect()
    }

    // -----------------------------------------------------------------------
    // Mutations
    // -----------------------------------------------------------------------

    pub fn add_deck(&mut self, name: &str, parent: Option<i64>) -> i64 {
        let id = self.add_deck_internal(name, parent);
        if let Some(p) = parent {
            if let Some(pd) = self.deck_mut(p) {
                pd.collapsed = false;
            }
        }
        id
    }

    pub fn delete_deck(&mut self, id: i64, delete_cards: bool) {
        let ids = self.subdeck_ids(id);
        let mut card_ids = Vec::new();
        for c in &self.cards {
            if ids.contains(&c.did) {
                card_ids.push(c.id);
            }
        }
        if delete_cards {
            let nids: HashSet<i64> = self
                .cards
                .iter()
                .filter(|c| card_ids.contains(&c.id))
                .map(|c| c.nid)
                .collect();
            self.cards.retain(|c| !card_ids.contains(&c.id));
            self.notes.retain(|n| !nids.contains(&n.id));
        } else {
            let fallback = self
                .decks
                .iter()
                .find(|d| !ids.contains(&d.id))
                .map(|d| d.id)
                .unwrap_or_else(|| self.add_deck_internal("Mein Deck", None));
            for c in &mut self.cards {
                if ids.contains(&c.did) {
                    c.did = fallback;
                }
            }
        }
        self.decks.retain(|d| !ids.contains(&d.id));
        if self.decks.is_empty() {
            let fresh = self.add_deck_internal("Mein Deck", None);
            self.prefs.last_deck = fresh;
        } else if self.prefs.last_deck == id {
            self.prefs.last_deck = self.decks.first().map(|d| d.id).unwrap_or(1);
        }
    }

    pub fn add_note(
        &mut self,
        did: i64,
        mid: i64,
        fields: Vec<String>,
        tags: Vec<String>,
        created: i64,
    ) -> i64 {
        let nid = self.new_id();
        let now = now_secs();
        self.notes.push(Note {
            id: nid,
            mid,
            fields,
            tags: tags
                .into_iter()
                .map(|t| t.trim().replace(' ', "_"))
                .filter(|t| !t.is_empty())
                .collect(),
            created,
            modified: now,
        });
        self.generate_cards(nid, did);
        nid
    }

    pub fn generate_cards(&mut self, nid: i64, did: i64) {
        let Some(note) = self.note(nid).cloned() else {
            return;
        };
        let Some(nt) = self.notetype(note.mid).cloned() else {
            return;
        };
        let existing: HashSet<u32> = self
            .cards
            .iter()
            .filter(|c| c.nid == nid)
            .map(|c| c.ord)
            .collect();
        let positions = self.next_new_position(did);
        let mut pos = positions;
        if nt.kind == NoteKind::Cloze {
            let mut numbers = Vec::new();
            for f in &note.fields {
                collect_cloze_numbers(f, &mut numbers);
            }
            numbers.sort_unstable();
            numbers.dedup();
            for n in numbers {
                let ord = n;
                if existing.contains(&ord) {
                    continue;
                }
                let cid = self.new_id();
                self.cards.push(Card {
                    id: cid,
                    nid,
                    did,
                    ord,
                    ctype: 0,
                    queue: 0,
                    due: pos,
                    ivl: 0,
                    factor: 0,
                    reps: 0,
                    lapses: 0,
                    left: 0,
                    flags: 0,
                    stability: 0.0,
                    difficulty: 0.0,
                    last_review: 0,
                    buried_on: 0,
                });
                pos += 1;
            }
        } else {
            for (i, tmpl) in nt.templates.iter().enumerate() {
                let ord = i as u32;
                if existing.contains(&ord) {
                    continue;
                }
                if template_is_empty(tmpl, &nt, &note) {
                    continue;
                }
                let cid = self.new_id();
                self.cards.push(Card {
                    id: cid,
                    nid,
                    did,
                    ord,
                    ctype: 0,
                    queue: 0,
                    due: pos,
                    ivl: 0,
                    factor: 0,
                    reps: 0,
                    lapses: 0,
                    left: 0,
                    flags: 0,
                    stability: 0.0,
                    difficulty: 0.0,
                    last_review: 0,
                    buried_on: 0,
                });
                pos += 1;
            }
        }
    }

    pub fn next_new_position(&self, did: i64) -> i64 {
        self.cards
            .iter()
            .filter(|c| c.did == did && c.queue == 0)
            .map(|c| c.due)
            .max()
            .unwrap_or(0)
            + 1
    }

    pub fn update_note(&mut self, nid: i64, fields: Vec<String>, tags: Vec<String>) {
        if let Some(n) = self.note_mut(nid) {
            n.fields = fields;
            n.tags = tags
                .into_iter()
                .map(|t| t.trim().replace(' ', "_"))
                .filter(|t| !t.is_empty())
                .collect();
            n.modified = now_secs();
        }
        self.regenerate_for_note(nid);
    }

    pub fn regenerate_for_note(&mut self, nid: i64) {
        let Some(note) = self.note(nid).cloned() else {
            return;
        };
        let Some(nt) = self.notetype(note.mid).cloned() else {
            return;
        };
        if nt.kind == NoteKind::Cloze {
            let mut numbers = Vec::new();
            for f in &note.fields {
                collect_cloze_numbers(f, &mut numbers);
            }
            numbers.sort_unstable();
            numbers.dedup();
            let existing: Vec<u32> = self
                .cards
                .iter()
                .filter(|c| c.nid == nid)
                .map(|c| c.ord)
                .collect();
            for ord in &existing {
                if !numbers.contains(ord) {
                    self.cards.retain(|c| !(c.nid == nid && c.ord == *ord));
                }
            }
            let did = self
                .cards
                .iter()
                .find(|c| c.nid == nid)
                .map(|c| c.did)
                .unwrap_or_else(|| self.default_deck_id());
            self.generate_cards(nid, did);
        } else {
            let existing: Vec<u32> = self
                .cards
                .iter()
                .filter(|c| c.nid == nid)
                .map(|c| c.ord)
                .collect();
            for ord in &existing {
                let tmpl = nt.templates.get(*ord as usize);
                if let Some(t) = tmpl {
                    if template_is_empty(t, &nt, &note) {
                        self.cards.retain(|c| !(c.nid == nid && c.ord == *ord));
                    }
                }
            }
            let did = self
                .cards
                .iter()
                .find(|c| c.nid == nid)
                .map(|c| c.did)
                .unwrap_or_else(|| self.default_deck_id());
            self.generate_cards(nid, did);
        }
    }

    pub fn delete_notes(&mut self, nids: &[i64]) {
        let set: HashSet<i64> = nids.iter().copied().collect();
        self.cards.retain(|c| !set.contains(&c.nid));
        self.notes.retain(|n| !set.contains(&n.id));
    }

    pub fn delete_cards(&mut self, cids: &[i64]) {
        let set: HashSet<i64> = cids.iter().copied().collect();
        let notes: HashSet<i64> = self
            .cards
            .iter()
            .filter(|c| set.contains(&c.id))
            .map(|c| c.nid)
            .collect();
        self.cards.retain(|c| !set.contains(&c.id));
        for nid in notes {
            if !self.cards.iter().any(|c| c.nid == nid) {
                self.notes.retain(|n| n.id != nid);
            }
        }
    }

    pub fn set_suspended(&mut self, cids: &[i64], suspended: bool) {
        for cid in cids {
            if let Some(c) = self.card_mut(*cid) {
                if suspended {
                    if c.queue >= 0 {
                        c.queue = -1;
                    }
                } else if c.queue == -1 {
                    c.queue = match c.ctype {
                        0 => 0,
                        1 | 3 => 1,
                        _ => 2,
                    };
                }
            }
        }
    }

    pub fn set_buried(&mut self, cids: &[i64], bury: bool) {
        let day = today();
        for cid in cids {
            if let Some(c) = self.card_mut(*cid) {
                if bury {
                    if c.queue >= 0 {
                        c.queue = match c.queue {
                            0 => -2,
                            2 => -3,
                            _ => -4,
                        };
                        c.buried_on = day;
                    }
                } else if c.queue <= -2 {
                    c.queue = match c.queue {
                        -2 => 0,
                        -4 => {
                            if c.ctype == 0 {
                                0
                            } else {
                                1
                            }
                        }
                        _ => 2,
                    };
                    c.buried_on = 0;
                }
            }
        }
    }

    pub fn set_flag(&mut self, cids: &[i64], flag: u8) {
        for cid in cids {
            if let Some(c) = self.card_mut(*cid) {
                c.flags = flag;
            }
        }
    }

    pub fn move_cards(&mut self, cids: &[i64], did: i64) {
        for cid in cids {
            if let Some(c) = self.card_mut(*cid) {
                c.did = did;
            }
        }
    }

    pub fn add_tag_to_notes(&mut self, nids: &[i64], tag: &str) {
        let tag = tag.trim().replace(' ', "_");
        if tag.is_empty() {
            return;
        }
        for nid in nids {
            if let Some(n) = self.note_mut(*nid) {
                if !n.has_tag(&tag) {
                    n.tags.push(tag.clone());
                }
            }
        }
    }

    pub fn remove_tag_from_notes(&mut self, nids: &[i64], tag: &str) {
        for nid in nids {
            if let Some(n) = self.note_mut(*nid) {
                n.tags.retain(|t| !t.eq_ignore_ascii_case(tag));
            }
        }
    }

    pub fn all_tags(&self) -> Vec<(String, usize)> {
        let mut map: HashMap<String, usize> = HashMap::new();
        for n in &self.notes {
            for t in &n.tags {
                *map.entry(t.clone()).or_insert(0) += 1;
            }
        }
        let mut v: Vec<_> = map.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.to_lowercase().cmp(&b.0.to_lowercase())));
        v
    }

    pub fn rollover(&mut self) -> Option<String> {
        let today = today_with_start(self.prefs.day_start_hour);
        if self.prefs.last_open_day == today {
            return None;
        }
        let old = self.prefs.last_open_day;
        self.prefs.last_open_day = today;
        let mut unbured = 0;
        for c in &mut self.cards {
            if c.queue <= -2 && c.buried_on < today {
                c.queue = match c.queue {
                    -2 | -4 => {
                        if c.ctype == 0 {
                            0
                        } else {
                            1
                        }
                    }
                    _ => 2,
                };
                c.buried_on = 0;
                unbured += 1;
            }
        }
        if old > 0 && today > old {
            Some(if unbured > 0 {
                format!("Neuer Lerntag. {unbured} Karten wurden wieder freigegeben.")
            } else {
                "Neuer Lerntag.".to_string()
            })
        } else {
            None
        }
    }

    // -----------------------------------------------------------------------
    // Persistence
    // -----------------------------------------------------------------------

    pub fn save(&mut self) {
        let dir = Self::data_dir();
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::create_dir_all(Self::media_dir());
        let path = Self::collection_path();
        let tmp = path.with_extension("tmp");
        let text = self.serialize();
        if std::fs::write(&tmp, text).is_err() {
            return;
        }
        if path.exists() {
            let bak = path.with_extension("bak");
            let _ = std::fs::remove_file(&bak);
            let _ = std::fs::rename(&path, &bak);
        }
        let _ = std::fs::rename(&tmp, &path);
        self.dirty = false;
    }

    pub fn serialize(&self) -> String {
        let mut out = String::new();
        out.push_str("LERNSTUDIO\t1\n");
        out.push_str(&format!("created\t{}\n", self.created));
        out.push_str(&format!("nextid\t{}\n", self.next_id));
        out.push_str(&format!(
            "prefs\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            if self.prefs.dark { 1 } else { 0 },
            self.prefs.accent.key(),
            self.prefs.font_scale,
            if self.prefs.force_mobile { 1 } else { 0 },
            self.prefs.day_start_hour,
            self.prefs.learn_ahead_min,
            if self.prefs.show_timer { 1 } else { 0 },
            if self.prefs.show_hints { 1 } else { 0 },
            self.prefs.last_deck,
            if self.prefs.seeded { 1 } else { 0 },
            self.prefs.last_open_day,
        ));
        for cfg in &self.configs {
            out.push_str(&format!(
                "config\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                cfg.id,
                esc(&cfg.name),
                cfg.new_per_day,
                cfg.reviews_per_day,
                esc(&steps_to_text(&cfg.learn_steps)),
                esc(&steps_to_text(&cfg.relearn_steps)),
                cfg.graduating_interval,
                cfg.easy_interval,
                cfg.easy_bonus,
                cfg.hard_interval,
                cfg.new_interval,
                cfg.max_interval,
                cfg.leech_threshold,
                if cfg.leech_suspend { 1 } else { 0 },
                cfg.desired_retention,
                if cfg.fsrs { 1 } else { 0 },
                if cfg.bury_new { 1 } else { 0 },
                if cfg.bury_reviews { 1 } else { 0 },
                if cfg.bury_interday { 1 } else { 0 },
                if cfg.show_timer { 1 } else { 0 },
                esc(&cfg.new_order),
                esc(&cfg.weights_text()),
            ));
        }
        for d in &self.decks {
            out.push_str(&format!(
                "deck\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                d.id,
                esc(&d.name),
                d.parent.map(|p| p.to_string()).unwrap_or_else(|| "-".into()),
                if d.collapsed { 1 } else { 0 },
                d.created,
                d.config_id,
                esc(&d.description),
                if d.filtered { 1 } else { 0 },
                esc(&d.filter_query),
            ));
        }
        for nt in &self.notetypes {
            out.push_str(&format!(
                "nt\t{}\t{}\t{}\n",
                nt.id,
                if nt.kind == NoteKind::Cloze { "cloze" } else { "basic" },
                esc(&nt.name),
            ));
            for (i, f) in nt.fields.iter().enumerate() {
                out.push_str(&format!("field\t{}\t{}\t{}\n", nt.id, i, esc(f)));
            }
            for (i, t) in nt.templates.iter().enumerate() {
                out.push_str(&format!(
                    "tmpl\t{}\t{}\t{}\t{}\t{}\n",
                    nt.id,
                    i,
                    esc(&t.name),
                    esc(&t.qfmt),
                    esc(&t.afmt)
                ));
            }
            out.push_str(&format!("css\t{}\t{}\n", nt.id, esc(&nt.css)));
        }
        for n in &self.notes {
            out.push_str(&format!(
                "note\t{}\t{}\t{}\t{}\t{}\n",
                n.id,
                n.mid,
                n.created,
                n.modified,
                esc(&n.tags.join(" "))
            ));
            for (i, f) in n.fields.iter().enumerate() {
                out.push_str(&format!("fld\t{}\t{}\t{}\n", n.id, i, esc(f)));
            }
        }
        for c in &self.cards {
            out.push_str(&format!(
                "card\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                c.id,
                c.nid,
                c.did,
                c.ord,
                c.ctype,
                c.queue,
                c.due,
                c.ivl,
                c.factor,
                c.reps,
                c.lapses,
                c.left,
                c.flags,
                c.stability,
                c.difficulty,
                c.last_review,
                c.buried_on,
            ));
        }
        for r in &self.revlog {
            out.push_str(&format!(
                "rev\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                r.id, r.cid, r.ease, r.ivl, r.last_ivl, r.factor, r.time_ms, r.rtype, r.ts
            ));
        }
        out
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let mut c = Collection::empty();
        c.decks.clear();
        c.notetypes.clear();
        c.notes.clear();
        c.cards.clear();
        c.revlog.clear();
        c.configs.clear();
        let mut field_map: HashMap<i64, BTreeMap<usize, String>> = HashMap::new();
        let mut note_meta: HashMap<i64, (i64, i64, i64, String)> = HashMap::new();
        let mut nt_fields: HashMap<i64, BTreeMap<usize, String>> = HashMap::new();
        let mut nt_templates: HashMap<i64, BTreeMap<usize, Template>> = HashMap::new();
        let mut nt_css: HashMap<i64, String> = HashMap::new();
        let mut saw_header = false;

        for line in text.lines() {
            if line.trim().is_empty() {
                continue;
            }
            let p: Vec<&str> = line.split('\t').collect();
            match p[0] {
                "LERNSTUDIO" => saw_header = true,
                "created" => c.created = p.get(1).and_then(|s| s.parse().ok()).unwrap_or(0),
                "nextid" => c.next_id = p.get(1).and_then(|s| s.parse().ok()).unwrap_or(1),
                "prefs" => {
                    c.prefs.dark = p.get(1).map(|s| *s == "1").unwrap_or(false);
                    c.prefs.accent = Accent::from_key(p.get(2).copied().unwrap_or("indigo"));
                    c.prefs.font_scale = p.get(3).and_then(|s| s.parse().ok()).unwrap_or(1.0);
                    c.prefs.force_mobile = p.get(4).map(|s| *s == "1").unwrap_or(false);
                    c.prefs.day_start_hour = p.get(5).and_then(|s| s.parse().ok()).unwrap_or(4);
                    c.prefs.learn_ahead_min = p.get(6).and_then(|s| s.parse().ok()).unwrap_or(20);
                    c.prefs.show_timer = p.get(7).map(|s| *s == "1").unwrap_or(true);
                    c.prefs.show_hints = p.get(8).map(|s| *s != "0").unwrap_or(true);
                    c.prefs.last_deck = p.get(9).and_then(|s| s.parse().ok()).unwrap_or(1);
                    c.prefs.seeded = p.get(10).map(|s| *s == "1").unwrap_or(false);
                    c.prefs.last_open_day = p.get(11).and_then(|s| s.parse().ok()).unwrap_or(0);
                }
                "config" => {
                    if p.len() >= 23 {
                        let mut cfg = DeckConfig::default();
                        cfg.id = p[1].parse().unwrap_or(1);
                        cfg.name = unesc(p[2]);
                        cfg.new_per_day = p[3].parse().unwrap_or(20);
                        cfg.reviews_per_day = p[4].parse().unwrap_or(200);
                        cfg.learn_steps = parse_steps(&unesc(p[5]));
                        cfg.relearn_steps = parse_steps(&unesc(p[6]));
                        cfg.graduating_interval = p[7].parse().unwrap_or(1);
                        cfg.easy_interval = p[8].parse().unwrap_or(4);
                        cfg.easy_bonus = p[9].parse().unwrap_or(1.3);
                        cfg.hard_interval = p[10].parse().unwrap_or(1.2);
                        cfg.new_interval = p[11].parse().unwrap_or(0.0);
                        cfg.max_interval = p[12].parse().unwrap_or(36_500);
                        cfg.leech_threshold = p[13].parse().unwrap_or(8);
                        cfg.leech_suspend = p[14] == "1";
                        cfg.desired_retention = p[15].parse().unwrap_or(0.9);
                        cfg.fsrs = p[16] == "1";
                        cfg.bury_new = p[17] == "1";
                        cfg.bury_reviews = p[18] == "1";
                        cfg.bury_interday = p[19] == "1";
                        cfg.show_timer = p[20] == "1";
                        cfg.new_order = unesc(p[21]);
                        cfg.set_weights_text(&unesc(p[22]));
                        c.configs.push(cfg);
                    }
                }
                "deck" => {
                    if p.len() >= 10 {
                        c.decks.push(Deck {
                            id: p[1].parse().unwrap_or(0),
                            name: unesc(p[2]),
                            parent: if p[3] == "-" {
                                None
                            } else {
                                p[3].parse().ok()
                            },
                            collapsed: p[4] == "1",
                            created: p[5].parse().unwrap_or(0),
                            config_id: p[6].parse().unwrap_or(1),
                            description: unesc(p[7]),
                            filtered: p[8] == "1",
                            filter_query: unesc(p[9]),
                        });
                    }
                }
                "nt" => {
                    if p.len() >= 4 {
                        let id = p[1].parse().unwrap_or(0);
                        c.notetypes.push(NoteType {
                            id,
                            kind: if p[2] == "cloze" {
                                NoteKind::Cloze
                            } else {
                                NoteKind::Basic
                            },
                            name: unesc(p[3]),
                            fields: vec![],
                            templates: vec![],
                            css: String::new(),
                        });
                        nt_fields.entry(id).or_default();
                        nt_templates.entry(id).or_default();
                    }
                }
                "field" => {
                    if p.len() >= 4 {
                        let id = p[1].parse().unwrap_or(0);
                        let idx = p[2].parse().unwrap_or(0);
                        nt_fields.entry(id).or_default().insert(idx, unesc(p[3]));
                    }
                }
                "tmpl" => {
                    if p.len() >= 6 {
                        let id = p[1].parse().unwrap_or(0);
                        let idx = p[2].parse().unwrap_or(0);
                        nt_templates.entry(id).or_default().insert(
                            idx,
                            Template {
                                name: unesc(p[3]),
                                qfmt: unesc(p[4]),
                                afmt: unesc(p[5]),
                            },
                        );
                    }
                }
                "css" => {
                    if p.len() >= 3 {
                        nt_css.insert(p[1].parse().unwrap_or(0), unesc(p[2]));
                    }
                }
                "note" => {
                    if p.len() >= 6 {
                        let id = p[1].parse().unwrap_or(0);
                        let mid = p[2].parse().unwrap_or(1);
                        let created = p[3].parse().unwrap_or(0);
                        let modified = p[4].parse().unwrap_or(0);
                        let tags = unesc(p[5]);
                        note_meta.insert(id, (mid, created, modified, tags));
                        field_map.entry(id).or_default();
                    }
                }
                "fld" => {
                    if p.len() >= 4 {
                        let id = p[1].parse().unwrap_or(0);
                        let idx = p[2].parse().unwrap_or(0);
                        field_map.entry(id).or_default().insert(idx, unesc(p[3]));
                    }
                }
                "card" => {
                    if p.len() >= 18 {
                        c.cards.push(Card {
                            id: p[1].parse().unwrap_or(0),
                            nid: p[2].parse().unwrap_or(0),
                            did: p[3].parse().unwrap_or(1),
                            ord: p[4].parse().unwrap_or(0),
                            ctype: p[5].parse().unwrap_or(0),
                            queue: p[6].parse().unwrap_or(0),
                            due: p[7].parse().unwrap_or(0),
                            ivl: p[8].parse().unwrap_or(0),
                            factor: p[9].parse().unwrap_or(0),
                            reps: p[10].parse().unwrap_or(0),
                            lapses: p[11].parse().unwrap_or(0),
                            left: p[12].parse().unwrap_or(0),
                            flags: p[13].parse().unwrap_or(0),
                            stability: p[14].parse().unwrap_or(0.0),
                            difficulty: p[15].parse().unwrap_or(0.0),
                            last_review: p[16].parse().unwrap_or(0),
                            buried_on: p[17].parse().unwrap_or(0),
                        });
                    }
                }
                "rev" => {
                    if p.len() >= 10 {
                        c.revlog.push(RevLog {
                            id: p[1].parse().unwrap_or(0),
                            cid: p[2].parse().unwrap_or(0),
                            ease: p[3].parse().unwrap_or(3),
                            ivl: p[4].parse().unwrap_or(0),
                            last_ivl: p[5].parse().unwrap_or(0),
                            factor: p[6].parse().unwrap_or(2500),
                            time_ms: p[7].parse().unwrap_or(0),
                            rtype: p[8].parse().unwrap_or(1),
                            ts: p[9].parse().unwrap_or(0),
                        });
                    }
                }
                _ => {}
            }
        }
        if !saw_header {
            return Err("keine gültige Lernstudio-Datei".to_string());
        }
        if c.configs.is_empty() {
            c.configs.push(DeckConfig::default());
        }
        for nt in &mut c.notetypes {
            if let Some(f) = nt_fields.remove(&nt.id) {
                nt.fields = f.into_values().collect();
            }
            if let Some(t) = nt_templates.remove(&nt.id) {
                nt.templates = t.into_values().collect();
            }
            if let Some(css) = nt_css.remove(&nt.id) {
                nt.css = css;
            }
        }
        for (id, (mid, created, modified, tags)) in note_meta {
            let fields = field_map
                .remove(&id)
                .map(|m| m.into_values().collect())
                .unwrap_or_default();
            c.notes.push(Note {
                id,
                mid,
                fields,
                tags: tags
                    .split_whitespace()
                    .map(|s| s.to_string())
                    .collect(),
                created,
                modified,
            });
        }
        if c.prefs.last_open_day == 0 {
            c.prefs.last_open_day = today_with_start(c.prefs.day_start_hour);
        }
        if c.next_id <= 1 {
            c.next_id = c
                .notes
                .iter()
                .map(|n| n.id)
                .chain(c.cards.iter().map(|n| n.id))
                .max()
                .unwrap_or(1)
                + 1;
        }
        Ok(c)
    }

    pub fn export_backup(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, self.serialize())
    }

    pub fn import_backup(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        Self::parse(&text)
    }
}

// ---------------------------------------------------------------------------
// Template helpers used for card generation
// ---------------------------------------------------------------------------

fn collect_cloze_numbers(html: &str, out: &mut Vec<u32>) {
    let bytes = html.as_bytes();
    let mut i = 0;
    while i + 4 < bytes.len() {
        if bytes[i] == b'{' && bytes[i + 1] == b'{' && (bytes[i + 2] == b'c' || bytes[i + 2] == b'C')
        {
            let mut j = i + 3;
            let mut n = 0u32;
            let mut digits = 0;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                n = n.saturating_mul(10).saturating_add((bytes[j] - b'0') as u32);
                digits += 1;
                j += 1;
            }
            if digits > 0 && j + 1 < bytes.len() && bytes[j] == b':' && bytes[j + 1] == b':' {
                out.push(n);
            }
        }
        i += 1;
    }
}

pub fn template_is_empty(tmpl: &Template, nt: &NoteType, note: &Note) -> bool {
    let text = expand_plain(&tmpl.qfmt, nt, note, 0);
    html_to_plain(&text).trim().is_empty()
}

pub fn expand_plain(template: &str, nt: &NoteType, note: &Note, cloze_ord: u32) -> String {
    let mut out = template.to_string();
    // conditionals, twice for nesting
    for _ in 0..3 {
        out = expand_conditionals(&out, nt, note);
    }
    for (i, field) in nt.fields.iter().enumerate() {
        let val = note.fields.get(i).cloned().unwrap_or_default();
        let val = if val.is_empty() {
            String::new()
        } else {
            val
        };
        out = out.replace(&format!("{{{{{field}}}}}"), &val);
        let cloze = format!("{{{{cloze:{field}}}}}");
        let cloze_val = if val.contains("{{c") {
            cloze_to_plain(&val, cloze_ord, false)
        } else {
            val.clone()
        };
        out = out.replace(&cloze, &cloze_val);
        out = out.replace(&format!("{{{{type:{field}}}}}"), "_____");
    }
    out = out.replace("{{FrontSide}}", "");
    // Strip any unresolved tags
    while let Some(start) = out.find("{{") {
        if let Some(end) = out[start..].find("}}") {
            out.replace_range(start..start + end + 2, "");
        } else {
            break;
        }
    }
    out
}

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
            let replacement = if has { inner } else { String::new() };
            out.replace_range(s..e + close.len(), &replacement);
        }
        let open = format!("{{{{^{field}}}}}");
        while let Some(s) = out.find(&open) {
            let Some(e_rel) = out[s + open.len()..].find(&close) else {
                break;
            };
            let e = s + open.len() + e_rel;
            let inner = out[s + open.len()..e].to_string();
            let replacement = if has { String::new() } else { inner };
            out.replace_range(s..e + close.len(), &replacement);
        }
    }
    out
}

pub fn cloze_to_plain(html: &str, ord: u32, reveal: bool) -> String {
    // Replace cloze markers with their text or an ellipsis. Non-target clozes are revealed.
    let mut out = String::new();
    let mut i = 0;
    let bytes = html.as_bytes();
    while i < bytes.len() {
        if i + 4 < bytes.len()
            && bytes[i] == b'{'
            && bytes[i + 1] == b'{'
            && (bytes[i + 2] == b'c' || bytes[i + 2] == b'C')
        {
            let mut j = i + 3;
            let mut n = 0u32;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                n = n * 10 + (bytes[j] - b'0') as u32;
                j += 1;
            }
            if j + 1 < bytes.len() && bytes[j] == b':' && bytes[j + 1] == b':' {
                let content_start = j + 2;
                if let Some(end_rel) = html[content_start..].find("}}") {
                    let content = &html[content_start..content_start + end_rel];
                    let (text, hint) = match content.find("::") {
                        Some(h) => (&content[..h], Some(&content[h + 2..])),
                        None => (content, None),
                    };
                    if n == ord && !reveal {
                        out.push_str("[…]");
                        if let Some(h) = hint {
                            if !h.is_empty() {
                                out.push_str(" (");
                                out.push_str(h);
                                out.push(')');
                            }
                        }
                    } else {
                        out.push_str(text);
                    }
                    i = content_start + end_rel + 2;
                    continue;
                }
            }
        }
        let ch = html[i..].chars().next().unwrap_or(' ');
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

// ---------------------------------------------------------------------------
// Escaping
// ---------------------------------------------------------------------------

pub fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => {}
            _ => out.push(c),
        }
    }
    out
}

pub fn unesc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('\\') => out.push('\\'),
                Some(other) => out.push(other),
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}
