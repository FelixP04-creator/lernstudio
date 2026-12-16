use crate::model::{Collection, DAY};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Default)]
pub struct DayStat {
    pub day: i64,
    pub reviews: i32,
    pub new: i32,
    pub time_ms: i64,
    pub again: i32,
    pub hard: i32,
    pub good: i32,
    pub easy: i32,
}

pub struct Snapshot {
    pub days: Vec<DayStat>,
    pub total_reviews: i32,
    pub total_new: i32,
    pub total_time_ms: i64,
    pub retention: f32,
    pub streak: i32,
    pub best_streak: i32,
    pub young: i32,
    pub mature: i32,
    pub suspended: i32,
    pub buried: i32,
    pub learning: i32,
    pub new_cards: i32,
    pub forecast: Vec<(i64, i32)>,
    pub intervals: Vec<(String, i32)>,
    pub answer_counts: [i32; 4],
}

fn deck_set(col: &Collection, deck: Option<i64>) -> Option<HashSet<i64>> {
    deck.map(|d| col.subdeck_ids(d).into_iter().collect())
}

pub fn snapshot(
    col: &Collection,
    deck: Option<i64>,
    start_day: i64,
    end_day: i64,
    today: i64,
) -> Snapshot {
    let set = deck_set(col, deck);
    let mut map: HashMap<i64, DayStat> = HashMap::new();
    let mut total_reviews = 0;
    let mut total_new = 0;
    let mut total_time = 0;
    let mut good = 0;
    let mut all = 0;
    let mut answers = [0i32; 4];
    for log in &col.revlog {
        let Some(card) = col.card(log.cid) else {
            continue;
        };
        if let Some(set) = &set {
            if !set.contains(&card.did) {
                continue;
            }
        }
        let day = (log.ts - col.prefs.day_start_hour * 3600).div_euclid(DAY);
        if day < start_day || day > end_day {
            continue;
        }
        let e = map.entry(day).or_insert_with(|| DayStat {
            day,
            ..Default::default()
        });
        e.reviews += 1;
        e.time_ms += log.time_ms as i64;
        total_reviews += 1;
        total_time += log.time_ms as i64;
        all += 1;
        match log.ease {
            1 => {
                e.again += 1;
                answers[0] += 1;
            }
            2 => {
                e.hard += 1;
                answers[1] += 1;
                good += 1;
            }
            3 => {
                e.good += 1;
                answers[2] += 1;
                good += 1;
            }
            _ => {
                e.easy += 1;
                answers[3] += 1;
                good += 1;
            }
        }
        if log.rtype == 0 {
            e.new += 1;
            total_new += 1;
        }
    }
    let mut days: Vec<DayStat> = (start_day..=end_day)
        .map(|day| {
            map.remove(&day).unwrap_or(DayStat {
                day,
                ..Default::default()
            })
        })
        .collect();
    days.sort_by_key(|d| d.day);

    // Streak: consecutive days with at least one review, ending today or yesterday.
    let mut by_day: HashMap<i64, i32> = HashMap::new();
    for log in &col.revlog {
        let Some(card) = col.card(log.cid) else {
            continue;
        };
        if let Some(set) = &set {
            if !set.contains(&card.did) {
                continue;
            }
        }
        let day = (log.ts - col.prefs.day_start_hour * 3600).div_euclid(DAY);
        *by_day.entry(day).or_insert(0) += 1;
    }
    let mut streak = 0;
    let mut d = if by_day.contains_key(&today) {
        today
    } else {
        today - 1
    };
    while by_day.get(&d).copied().unwrap_or(0) > 0 {
        streak += 1;
        d -= 1;
    }
    let mut best_streak = 0;
    let mut run = 0;
    let mut keys: Vec<i64> = by_day.keys().copied().collect();
    keys.sort_unstable();
    let mut prev = i64::MIN;
    for k in keys {
        if k == prev + 1 {
            run += 1;
        } else {
            run = 1;
        }
        best_streak = best_streak.max(run);
        prev = k;
    }

    let mut young = 0;
    let mut mature = 0;
    let mut suspended = 0;
    let mut buried = 0;
    let mut learning = 0;
    let mut new_cards = 0;
    let mut forecast_map: HashMap<i64, i32> = HashMap::new();
    let mut ivl_buckets = [0i32; 9];
    for card in &col.cards {
        if let Some(set) = &set {
            if !set.contains(&card.did) {
                continue;
            }
        }
        match card.queue {
            0 => new_cards += 1,
            1 | 3 => learning += 1,
            2 => {
                if card.ivl >= 21 {
                    mature += 1;
                } else {
                    young += 1;
                }
                if card.due >= today {
                    let bucket = (card.due - today).min(29);
                    *forecast_map.entry(bucket).or_insert(0) += 1;
                }
                let days = card.ivl.max(0);
                let idx = if days <= 1 {
                    0
                } else if days <= 3 {
                    1
                } else if days <= 7 {
                    2
                } else if days <= 14 {
                    3
                } else if days <= 30 {
                    4
                } else if days <= 90 {
                    5
                } else if days <= 180 {
                    6
                } else if days <= 365 {
                    7
                } else {
                    8
                };
                ivl_buckets[idx] += 1;
            }
            -1 => suspended += 1,
            _ => buried += 1,
        }
    }
    let forecast: Vec<(i64, i32)> = (0..30)
        .map(|i| (today + i, *forecast_map.get(&i).unwrap_or(&0)))
        .collect();
    let labels = [
        "1 T", "2–3", "4–7", "1–2 W", "2–4 W", "1–3 M", "3–6 M", "6–12 M", "1 J+",
    ];
    let intervals = labels
        .iter()
        .enumerate()
        .map(|(i, l)| (l.to_string(), ivl_buckets[i]))
        .collect();

    Snapshot {
        days,
        total_reviews,
        total_new,
        total_time_ms: total_time,
        retention: if all > 0 {
            good as f32 / all as f32
        } else {
            0.0
        },
        streak,
        best_streak,
        young,
        mature,
        suspended,
        buried,
        learning,
        new_cards,
        forecast,
        intervals,
        answer_counts: answers,
    }
}

pub fn heatmap(col: &Collection, deck: Option<i64>, start: i64, end: i64) -> Vec<(i64, i32)> {
    let set = deck_set(col, deck);
    let mut map: HashMap<i64, i32> = HashMap::new();
    for log in &col.revlog {
        let Some(card) = col.card(log.cid) else {
            continue;
        };
        if let Some(set) = &set {
            if !set.contains(&card.did) {
                continue;
            }
        }
        let day = (log.ts - col.prefs.day_start_hour * 3600).div_euclid(DAY);
        if day >= start && day <= end {
            *map.entry(day).or_insert(0) += 1;
        }
    }
    (start..=end).map(|d| (d, *map.get(&d).unwrap_or(&0))).collect()
}

pub fn format_duration(ms: i64) -> String {
    let total_sec = ms / 1000;
    let h = total_sec / 3600;
    let m = (total_sec % 3600) / 60;
    if h > 0 {
        format!("{h} Std {m} Min")
    } else if m > 0 {
        format!("{m} Min")
    } else {
        format!("{} Sek", total_sec.max(0))
    }
}
