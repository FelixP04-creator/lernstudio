use crate::model::{
    format_days, format_interval, now_secs, Card, Collection, DeckConfig, RevLog, DEFAULT_WEIGHTS,
    DAY,
};

/// FSRS-6 memory-state bounds (fsrs-6.6.2 `simulation.rs`: S_MIN, S_MAX, D_MIN, D_MAX).
pub const S_MIN: f32 = 0.01;
pub const S_MAX: f32 = 36_500.0;
pub const D_MIN: f32 = 1.0;
pub const D_MAX: f32 = 10.0;

/// FSRS-6 keeps its decay in w20 (default 0.1542); FSRS-5 used the fixed 0.5.
fn fsrs_decay(w: &[f32; 21]) -> f32 {
    w[20].clamp(0.01, 0.8)
}

fn fsrs_factor(w: &[f32; 21]) -> f32 {
    0.9f32.powf(-1.0 / fsrs_decay(w)) - 1.0
}

pub fn retrievability(elapsed_days: f32, stability: f32) -> f32 {
    retrievability_with(&DEFAULT_WEIGHTS, elapsed_days, stability)
}

pub fn retrievability_with(w: &[f32; 21], elapsed_days: f32, stability: f32) -> f32 {
    if stability <= 0.0 {
        return 0.0;
    }
    let decay = fsrs_decay(w);
    (1.0 + fsrs_factor(w) * elapsed_days.max(0.0) / stability.max(S_MIN)).powf(-decay)
}

pub fn init_stability(w: &[f32; 21], rating: u8) -> f32 {
    let idx = (rating.clamp(1, 4) - 1) as usize;
    w[idx].clamp(S_MIN, S_MAX)
}

pub fn init_difficulty(w: &[f32; 21], rating: u8) -> f32 {
    let r = rating.clamp(1, 4) as f32;
    (w[4] - ((r - 1.0) * w[5]).exp() + 1.0).clamp(D_MIN, D_MAX)
}

/// FSRS-6 damped difficulty: the step shrinks as difficulty approaches 10.
pub fn next_difficulty(w: &[f32; 21], difficulty: f32, rating: u8) -> f32 {
    let delta = -(rating.clamp(1, 4) as f32 - 3.0) * w[6];
    let damped = difficulty + delta * (10.0 - difficulty) / 9.0;
    let reverted = w[7] * init_difficulty(w, 4) + (1.0 - w[7]) * damped;
    reverted.clamp(D_MIN, D_MAX)
}

/// FSRS-6 short-term stability, used for same-day learning/relearning steps.
pub fn short_term_stability(w: &[f32; 21], stability: f32, rating: u8) -> f32 {
    let s = stability.clamp(S_MIN, S_MAX);
    let sinc = (w[17] * (rating.clamp(1, 4) as f32 - 3.0 + w[18])).exp();
    (s * sinc * s.powf(-w[19])).clamp(S_MIN, S_MAX)
}

pub fn next_recall_stability(
    w: &[f32; 21],
    difficulty: f32,
    stability: f32,
    r: f32,
    rating: u8,
) -> f32 {
    let hard_penalty = if rating == 2 { w[15] } else { 1.0 };
    let easy_bonus = if rating == 4 { w[16] } else { 1.0 };
    let s = stability.max(S_MIN);
    let next = s
        * (1.0
            + w[8].exp()
                * (11.0 - difficulty)
                * s.powf(-w[9])
                * ((w[10] * (1.0 - r)).exp() - 1.0)
                * hard_penalty
                * easy_bonus);
    next.clamp(S_MIN, S_MAX)
}

pub fn next_forget_stability(
    w: &[f32; 21],
    difficulty: f32,
    stability: f32,
    r: f32,
) -> f32 {
    let s = stability.max(S_MIN);
    let next = w[11]
        * difficulty.powf(-w[12])
        * ((s + 1.0).powf(w[13]) - 1.0)
        * (w[14] * (1.0 - r)).exp();
    next.clamp(S_MIN, S_MAX)
}

pub fn interval_for_stability(w: &[f32; 21], stability: f32, desired_retention: f32) -> f32 {
    let decay = fsrs_decay(w);
    let r = desired_retention.clamp(0.70, 0.99);
    let days = stability.max(S_MIN) / fsrs_factor(w) * (r.powf(-1.0 / decay) - 1.0);
    days.max(1.0)
}

/// Anki's `fuzz.rs` ranges: 15% for 2.5-5 days, 10% for 5-20 days, 5% above 20 days.
/// The offset is deterministic per card and interval so previews and answers agree.
fn fuzz(ivl: i32, cid: i64) -> i32 {
    if ivl < 3 {
        return ivl;
    }
    let factor = if ivl < 5 {
        0.15
    } else if ivl < 20 {
        0.10
    } else {
        0.05
    };
    let span = ((ivl as f32 * factor).round() as i32).max(1);
    let mut h = (cid as u64)
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add((ivl as u64).wrapping_mul(1_442_695_040_888_963_407));
    h ^= h >> 29;
    // Map to a signed unit value in [-1, 1], then to whole days.
    let unit = ((h >> 11) as f64 / (1u64 << 53) as f64) * 2.0 - 1.0;
    let off = (unit * span as f64).round() as i32;
    (ivl + off).max(1)
}

/// Fuzz one interval the same way the scheduler does (exposed for tests).
pub fn fuzzed_interval(ivl: i32, cid: i64) -> i32 {
    fuzz(ivl, cid)
}

fn capped_interval(days: f32, cfg: &DeckConfig, cid: i64) -> i32 {
    let d = days.max(1.0).round() as i32;
    fuzz(d, cid).clamp(1, cfg.max_interval.max(1))
}

/// Graduate a card and compute its interval from the FSRS-6 memory state.
fn graduate_fsrs(c: &mut Card, cfg: &DeckConfig, w: &[f32; 21], today: i64, cid: i64) -> f32 {
    let days = interval_for_stability(w, c.stability, cfg.desired_retention);
    let ivl = capped_interval(days, cfg, cid);
    graduate(c, ivl as f32, today)
}

pub struct Preview {
    pub label: String,
    pub long_label: String,
}

#[derive(Clone)]
struct NextState {
    card: Card,
    interval_secs: f32,
    rev_type: u8,
    leech: bool,
    label: String,
}

fn graduate(card: &mut Card, ivl_days: f32, today: i64) -> f32 {
    let ivl = ivl_days.max(1.0).round().max(1.0) as i32;
    card.ctype = 2;
    card.queue = 2;
    card.ivl = ivl;
    card.due = today + ivl as i64;
    card.left = 0;
    card.last_review = today;
    ivl as f32 * 86_400.0
}

fn step_due(now: i64, secs: i64) -> i64 {
    now + secs.max(1)
}

fn label_for_secs(secs: f32) -> String {
    if secs < 86_400.0 {
        format_interval(secs)
    } else {
        format_days(secs / 86_400.0)
    }
}

fn learning_graduation(cfg: &DeckConfig, rating: u8) -> f32 {
    let days = if rating >= 4 {
        cfg.easy_interval.max(1) as f32
    } else {
        cfg.graduating_interval.max(1) as f32
    };
    days * 86_400.0
}

fn compute_next(card: &Card, cfg: &DeckConfig, rating: u8, today: i64, now: i64) -> NextState {
    let w = cfg.weights();
    let mut c = card.clone();
    let rating = rating.clamp(1, 4);
    let old_ivl = card.ivl;
    c.reps = c.reps.saturating_add(1);
    let mut leech = false;
    let mut rev_type = if card.ctype == 0 { 0 } else if card.ctype == 3 { 2 } else { 1 };
    let mut interval_secs;

    let is_new = card.queue == 0 || card.ctype == 0;
    let is_learning = card.ctype == 1 || card.queue == 1 || card.queue == 3;

    if is_new {
        rev_type = 0;
        if cfg.fsrs {
            c.stability = init_stability(&w, rating);
            c.difficulty = init_difficulty(&w, rating);
        }
        c.last_review = today;
        if cfg.learn_steps.is_empty() {
            if cfg.fsrs {
                interval_secs = graduate_fsrs(&mut c, cfg, &w, today, card.id);
            } else {
                let secs = learning_graduation(cfg, rating);
                let ivl = capped_interval(secs / 86_400.0, cfg, card.id);
                interval_secs = graduate(&mut c, ivl as f32, today);
            }
        } else {
            match rating {
                1 | 2 => {
                    c.ctype = 1;
                    c.queue = 1;
                    c.left = 0;
                    c.due = step_due(now, cfg.learn_steps[0]);
                    c.ivl = 0;
                    interval_secs = cfg.learn_steps[0] as f32;
                }
                3 => {
                    if cfg.learn_steps.len() > 1 {
                        c.ctype = 1;
                        c.queue = 1;
                        c.left = 1;
                        c.due = step_due(now, cfg.learn_steps[1]);
                        c.ivl = 0;
                        interval_secs = cfg.learn_steps[1] as f32;
                    } else if cfg.fsrs {
                        interval_secs = graduate_fsrs(&mut c, cfg, &w, today, card.id);
                    } else {
                        let secs = learning_graduation(cfg, 3);
                        let ivl = capped_interval(secs / 86_400.0, cfg, card.id);
                        interval_secs = graduate(&mut c, ivl as f32, today);
                    }
                }
                _ => {
                    if cfg.fsrs {
                        interval_secs = graduate_fsrs(&mut c, cfg, &w, today, card.id);
                    } else {
                        let secs = learning_graduation(cfg, 4);
                        let ivl = capped_interval(secs / 86_400.0, cfg, card.id);
                        interval_secs = graduate(&mut c, ivl as f32, today);
                    }
                }
            }
        }
        if !cfg.fsrs {
            c.factor = 2500;
        }
    } else if is_learning {
        // Learning or relearning card: steps control the due time, FSRS controls memory.
        rev_type = 0;
        let relearning = card.ctype == 3;
        let steps = if relearning {
            &cfg.relearn_steps
        } else {
            &cfg.learn_steps
        };
        let idx = card.left.max(0) as usize;
        let current_step = steps.get(idx).copied().unwrap_or(600);
        if cfg.fsrs {
            if c.stability <= 0.0 {
                c.stability = init_stability(&w, rating);
                c.difficulty = init_difficulty(&w, rating);
            } else {
                c.stability = short_term_stability(&w, c.stability, rating);
                c.difficulty = next_difficulty(&w, c.difficulty, rating);
            }
        } else if c.stability <= 0.0 {
            c.stability = init_stability(&w, rating);
            c.difficulty = init_difficulty(&w, rating);
        }
        c.last_review = today;
        match rating {
            1 => {
                c.ctype = if relearning { 3 } else { 1 };
                c.queue = 1;
                c.left = 0;
                c.due = step_due(now, steps.first().copied().unwrap_or(60));
                c.ivl = 0;
                interval_secs = steps.first().copied().unwrap_or(60) as f32;
            }
            2 => {
                c.ctype = if relearning { 3 } else { 1 };
                c.queue = 1;
                c.left = idx as i32;
                c.due = step_due(now, current_step);
                c.ivl = 0;
                interval_secs = current_step as f32;
            }
            3 => {
                if idx + 1 < steps.len() {
                    let next = steps[idx + 1];
                    c.ctype = if relearning { 3 } else { 1 };
                    c.queue = 1;
                    c.left = (idx + 1) as i32;
                    c.due = step_due(now, next);
                    c.ivl = 0;
                    interval_secs = next as f32;
                } else if cfg.fsrs {
                    interval_secs = graduate_fsrs(&mut c, cfg, &w, today, card.id);
                } else {
                    let secs = learning_graduation(cfg, 3);
                    let ivl = capped_interval(secs / 86_400.0, cfg, card.id);
                    interval_secs = graduate(&mut c, ivl as f32, today);
                }
            }
            _ => {
                if cfg.fsrs {
                    interval_secs = graduate_fsrs(&mut c, cfg, &w, today, card.id);
                } else {
                    let secs = learning_graduation(cfg, 4);
                    let ivl = capped_interval(secs / 86_400.0, cfg, card.id);
                    interval_secs = graduate(&mut c, ivl as f32, today);
                }
            }
        }
        if !cfg.fsrs {
            c.factor = 2500;
        }
    } else {
        if !cfg.fsrs {
            return sm2_next(card, cfg, rating, today, now);
        }
        // Review card.
        if c.stability <= 0.0 {
            c.stability = init_stability(&w, rating);
            c.difficulty = init_difficulty(&w, rating);
        }
        let mut elapsed = (today - card.last_review).max(0) as f32;
        if elapsed < 1.0 {
            elapsed = 1.0;
        }
        let r = retrievability_with(&w, elapsed, c.stability);
        c.difficulty = next_difficulty(&w, c.difficulty, rating);
        c.last_review = today;
        if rating == 1 {
            c.lapses = c.lapses.saturating_add(1);
            c.stability = next_forget_stability(&w, c.difficulty, c.stability, r);
            leech = c.lapses >= cfg.leech_threshold.max(1);
            if cfg.relearn_steps.is_empty() {
                interval_secs = graduate_fsrs(&mut c, cfg, &w, today, card.id);
            } else {
                c.ctype = 3;
                c.queue = 1;
                c.left = 0;
                c.due = step_due(now, cfg.relearn_steps[0]);
                c.ivl = 0;
                interval_secs = cfg.relearn_steps[0] as f32;
            }
        } else {
            c.stability = next_recall_stability(&w, c.difficulty, c.stability, r, rating);
            let mut days = interval_for_stability(&w, c.stability, cfg.desired_retention);
            if rating == 2 || rating == 4 {
                days = days.max(old_ivl as f32 + 1.0);
            }
            let ivl = capped_interval(days, cfg, card.id);
            interval_secs = graduate(&mut c, ivl as f32, today);
        }
        c.factor = 2500;
    }

    let label = label_for_secs(interval_secs);
    NextState {
        card: c,
        interval_secs,
        rev_type,
        leech,
        label,
    }
}

fn sm2_interval(old_ivl: i32, factor: i32, rating: u8, cfg: &DeckConfig) -> (i32, i32) {
    let old = old_ivl.max(1) as f32;
    let mut factor_out = factor.max(1300) as i32;
    let base = match rating {
        1 => {
            factor_out = (factor_out - 200).max(1300);
            old * cfg.new_interval.max(0.0)
        }
        2 => {
            factor_out = (factor_out - 150).max(1300);
            old * cfg.hard_interval
        }
        3 => old * factor_out as f32 / 1000.0,
        _ => {
            let v = old * factor_out as f32 / 1000.0 * cfg.easy_bonus;
            factor_out += 150;
            v
        }
    };
    let ivl = if rating == 1 {
        base.round().max(1.0) as i32
    } else {
        (base.max(old + 1.0)).round() as i32
    };
    (ivl.clamp(1, cfg.max_interval.max(1)), factor_out)
}

fn sm2_next(card: &Card, cfg: &DeckConfig, rating: u8, today: i64, now: i64) -> NextState {
    let rating = rating.clamp(1, 4);
    let mut c = card.clone();
    c.reps = c.reps.saturating_add(1);
    c.last_review = today;
    let factor = if card.factor > 0 { card.factor } else { 2500 };
    let mut rev_type = if card.ctype == 3 { 2 } else { 1 };
    let mut leech = false;
    let mut interval_secs;

    if rating == 1 {
        rev_type = 1;
        c.lapses = c.lapses.saturating_add(1);
        leech = c.lapses >= cfg.leech_threshold.max(1);
        let (ivl, factor_out) = sm2_interval(card.ivl, factor, 1, cfg);
        c.factor = factor_out;
        if cfg.relearn_steps.is_empty() {
            let ivl = fuzz(ivl, card.id);
            interval_secs = graduate(&mut c, ivl as f32, today);
        } else {
            c.ctype = 3;
            c.queue = 1;
            c.left = 0;
            c.due = step_due(now, cfg.relearn_steps[0]);
            c.ivl = 0;
            interval_secs = cfg.relearn_steps[0] as f32;
        }
    } else if card.ctype == 3 && !cfg.relearn_steps.is_empty() {
        let idx = card.left.max(0) as usize;
        let current = cfg.relearn_steps.get(idx).copied().unwrap_or(600);
        if rating == 2 {
            c.ctype = 3;
            c.queue = 1;
            c.left = idx as i32;
            c.due = step_due(now, current);
            c.ivl = 0;
            interval_secs = current as f32;
        } else if rating == 3 && idx + 1 < cfg.relearn_steps.len() {
            let next = cfg.relearn_steps[idx + 1];
            c.ctype = 3;
            c.queue = 1;
            c.left = (idx + 1) as i32;
            c.due = step_due(now, next);
            c.ivl = 0;
            interval_secs = next as f32;
        } else {
            let (ivl, factor_out) = sm2_interval(1, factor, rating, cfg);
            c.factor = factor_out;
            interval_secs = graduate(&mut c, fuzz(ivl, card.id) as f32, today);
        }
    } else {
        let (ivl, factor_out) = sm2_interval(card.ivl, factor, rating, cfg);
        c.factor = factor_out;
        interval_secs = graduate(&mut c, fuzz(ivl, card.id) as f32, today);
    }
    let label = label_for_secs(interval_secs);
    NextState {
        card: c,
        interval_secs,
        rev_type,
        leech,
        label,
    }
}

pub fn preview(card: &Card, cfg: &DeckConfig, today: i64) -> [Preview; 4] {
    let now = now_secs();
    let mut out: [Preview; 4] = [
        Preview {
            label: String::new(),
            long_label: String::new(),
        },
        Preview {
            label: String::new(),
            long_label: String::new(),
        },
        Preview {
            label: String::new(),
            long_label: String::new(),
        },
        Preview {
            label: String::new(),
            long_label: String::new(),
        },
    ];
    for rating in 1..=4u8 {
        let n = compute_next(card, cfg, rating, today, now);
        let next = &n.card;
        let long = match next.queue {
            2 => crate::model::due_label(next.due, today),
            1 => format!("fällig {}", format_interval(n.interval_secs)),
            _ => String::new(),
        };
        out[(rating - 1) as usize] = Preview {
            label: n.label,
            long_label: long,
        };
    }
    out
}

pub struct AnswerResult {
    pub next_label: String,
    pub interval_secs: f32,
    pub leech: bool,
    pub suspended: bool,
}

pub fn answer(
    col: &mut Collection,
    cid: i64,
    rating: u8,
    time_ms: i32,
    today: i64,
) -> Option<AnswerResult> {
    let card = col.card(cid)?.clone();
    if card.queue < 0 {
        return None;
    }
    let cfg = col.deck_config(card.did).clone();
    let now = now_secs();
    let n = compute_next(&card, &cfg, rating, today, now);
    let mut new_card = n.card;
    let mut leech = n.leech;
    let lapses_after = new_card.lapses;
    let mut suspended = false;

    if leech {
        if let Some(note) = col.note_mut(card.nid) {
            if !note.has_tag("leech") {
                note.tags.push("leech".to_string());
            }
        }
        if cfg.leech_suspend {
            new_card.queue = -1;
            suspended = true;
        }
    }

    let rev_id = col.new_id();
    col.revlog.push(RevLog {
        id: rev_id,
        cid: card.id,
        ease: rating.clamp(1, 4),
        ivl: if new_card.queue == 2 { new_card.ivl } else { 0 },
        last_ivl: card.ivl,
        factor: new_card.factor,
        time_ms: time_ms.max(0),
        rtype: n.rev_type,
        ts: now,
    });

    if let Some(c) = col.card_mut(cid) {
        *c = new_card;
    }

    // Bury siblings, as Anki does by default.
    let siblings: Vec<i64> = col
        .cards
        .iter()
        .filter(|c| c.nid == card.nid && c.id != card.id)
        .map(|c| c.id)
        .collect();
    for sid in siblings {
        let bury = {
            let Some(s) = col.card(sid) else { continue };
            if s.queue == 0 {
                cfg.bury_new
            } else if s.queue == 2 {
                cfg.bury_reviews
            } else if s.queue == 1 || s.queue == 3 {
                cfg.bury_interday
            } else {
                false
            }
        };
        if bury {
            if let Some(s) = col.card_mut(sid) {
                s.queue = match s.queue {
                    0 => -2,
                    2 => -3,
                    _ => -4,
                };
                s.buried_on = today;
            }
        }
    }

    leech = leech || (lapses_after >= cfg.leech_threshold && cfg.leech_threshold > 0);
    Some(AnswerResult {
        next_label: n.label,
        interval_secs: n.interval_secs,
        leech,
        suspended,
    })
}

pub fn preview_weights() -> [f32; 21] {
    DEFAULT_WEIGHTS
}

pub fn elapsed_days_since(day: i64, today: i64) -> i64 {
    (today - day).max(0)
}

pub fn next_due_ts(card: &Card) -> i64 {
    if card.queue == 2 {
        card.due * DAY
    } else if card.queue == 1 || card.queue == 3 {
        card.due
    } else {
        0
    }
}
