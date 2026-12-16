use crate::model::{html_to_plain, Card, Collection, Note};

#[derive(Clone, Debug)]
enum Expr {
    Term(String),
    And(Vec<Expr>),
    Or(Vec<Expr>),
    Not(Box<Expr>),
}

fn tokenize(q: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    for c in q.chars() {
        if let Some(qc) = quote {
            if c == qc {
                quote = None;
            } else {
                cur.push(c);
            }
            continue;
        }
        match c {
            '"' | '\'' => {
                quote = Some(c);
            }
            '(' | ')' => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
                out.push(c.to_string());
            }
            c if c.is_whitespace() => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            _ => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

struct Parser {
    tokens: Vec<String>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&str> {
        self.tokens.get(self.pos).map(String::as_str)
    }
    fn next(&mut self) -> Option<String> {
        let t = self.tokens.get(self.pos).cloned();
        self.pos += 1;
        t
    }
    fn parse_or(&mut self) -> Expr {
        let mut left = self.parse_and();
        while let Some(t) = self.peek() {
            if t.eq_ignore_ascii_case("or") {
                self.next();
                let right = self.parse_and();
                left = match left {
                    Expr::Or(mut v) => {
                        v.push(right);
                        Expr::Or(v)
                    }
                    _ => Expr::Or(vec![left, right]),
                };
            } else {
                break;
            }
        }
        left
    }
    fn parse_and(&mut self) -> Expr {
        let mut items = Vec::new();
        while let Some(t) = self.peek() {
            if t == ")" || t.eq_ignore_ascii_case("or") {
                break;
            }
            items.push(self.parse_unary());
        }
        if items.is_empty() {
            Expr::Term(String::new())
        } else if items.len() == 1 {
            items.remove(0)
        } else {
            Expr::And(items)
        }
    }
    fn parse_unary(&mut self) -> Expr {
        if let Some(t) = self.peek() {
            if t == "-" {
                self.next();
                return Expr::Not(Box::new(self.parse_unary()));
            }
            if t.starts_with('-') && t.len() > 1 {
                let rest = t[1..].to_string();
                self.next();
                return Expr::Not(Box::new(Expr::Term(rest)));
            }
        }
        self.parse_primary()
    }
    fn parse_primary(&mut self) -> Expr {
        match self.next() {
            Some(t) if t == "(" => {
                let e = self.parse_or();
                if self.peek() == Some(")") {
                    self.next();
                }
                e
            }
            Some(t) => Expr::Term(t),
            None => Expr::Term(String::new()),
        }
    }
}

fn parse(q: &str) -> Expr {
    let mut p = Parser {
        tokens: tokenize(q),
        pos: 0,
    };
    p.parse_or()
}

fn wildcard_match(pattern: &str, text: &str) -> bool {
    let pat = pattern.to_lowercase();
    let hay = text.to_lowercase();
    if !pat.contains('*') {
        return hay.contains(&pat);
    }
    let parts: Vec<&str> = pat.split('*').collect();
    let mut pos = 0;
    for (i, part) in parts.iter().enumerate() {
        if part.is_empty() {
            continue;
        }
        if i == 0 {
            if !hay[pos..].starts_with(part) {
                return false;
            }
            pos += part.len();
        } else if let Some(found) = hay[pos..].find(part) {
            pos += found + part.len();
        } else {
            return false;
        }
    }
    if let Some(last) = parts.last() {
        if !pat.ends_with('*') && !hay.ends_with(last) {
            return false;
        }
    }
    true
}

fn parse_cmp(expr: &str) -> Option<(String, String, f64)> {
    for op in ["<=", ">=", "!=", "=", "<", ">"] {
        if let Some(idx) = expr.find(op) {
            let name = expr[..idx].trim().to_lowercase();
            let value = expr[idx + op.len()..].trim();
            let n = value.trim_end_matches('d').parse::<f64>().ok()?;
            return Some((name, op.to_string(), n));
        }
    }
    None
}

fn cmp(a: f64, op: &str, b: f64) -> bool {
    match op {
        "<" => a < b,
        "<=" => a <= b,
        ">" => a > b,
        ">=" => a >= b,
        "!=" => (a - b).abs() > 1e-9,
        _ => (a - b).abs() < 1e-9,
    }
}

pub fn matches(col: &Collection, card: &Card, note: &Note, query: &str, today: i64) -> bool {
    if query.trim().is_empty() {
        return true;
    }
    let expr = parse(query);
    eval(col, card, note, &expr, today)
}

fn eval(col: &Collection, card: &Card, note: &Note, expr: &Expr, today: i64) -> bool {
    match expr {
        Expr::And(v) => v.iter().all(|e| eval(col, card, note, e, today)),
        Expr::Or(v) => v.iter().any(|e| eval(col, card, note, e, today)),
        Expr::Not(e) => !eval(col, card, note, e, today),
        Expr::Term(term) => {
            if term.is_empty() {
                return true;
            }
            let lower = term.to_lowercase();
            let (key, value) = match lower.split_once(':') {
                Some((k, v)) => (k, v),
                None => {
                    let hay = format!(
                        "{} {} {} {} {}",
                        note.fields
                            .iter()
                            .map(|f| html_to_plain(f))
                            .collect::<Vec<_>>()
                            .join(" "),
                        note.tags.join(" "),
                        col.deck_path(card.did),
                        col.notetype(note.mid)
                            .map(|n| n.name.clone())
                            .unwrap_or_default(),
                        card.id
                    )
                    .to_lowercase();
                    return hay.contains(&lower);
                }
            };
            match key {
                "deck" => {
                    let path = col.deck_path(card.did).replace("::", "::");
                    wildcard_match(value, &path)
                }
                "tag" => note.tags.iter().any(|t| wildcard_match(value, t)),
                "note" => col
                    .notetype(note.mid)
                    .map(|n| wildcard_match(value, &n.name))
                    .unwrap_or(false),
                "is" => match value {
                    "new" => card.queue == 0,
                    "learn" | "learning" => card.queue == 1 || card.queue == 3,
                    "review" => card.queue == 2,
                    "due" => {
                        card.queue == 2 && card.due <= today
                            || (card.queue == 1 || card.queue == 3) && card.due <= crate::model::now_secs()
                    }
                    "suspended" => card.queue == -1,
                    "buried" => card.queue <= -2,
                    "flagged" => card.flags > 0,
                    _ => false,
                },
                "flag" => card.flags.to_string() == value,
                "rated" => {
                    let days: i64 = value.trim_end_matches('d').parse().unwrap_or(0);
                    let since = crate::model::day_start_ts(today - days, col.prefs.day_start_hour);
                    col.revlog
                        .iter()
                        .any(|r| r.cid == card.id && r.ts >= since)
                }
                "added" => {
                    let days: i64 = value.trim_end_matches('d').parse().unwrap_or(0);
                    let since = crate::model::day_start_ts(today - days, col.prefs.day_start_hour);
                    note.created >= since
                }
                "prop" => {
                    let Some((name, op, n)) = parse_cmp(value) else {
                        return false;
                    };
                    let a = match name.as_str() {
                        "due" => {
                            if card.queue == 2 {
                                (card.due - today) as f64
                            } else if card.queue == 1 || card.queue == 3 {
                                0.0
                            } else {
                                999_999.0
                            }
                        }
                        "ivl" => card.ivl as f64,
                        "reps" => card.reps as f64,
                        "lapses" => card.lapses as f64,
                        "stability" | "s" => card.stability as f64,
                        "difficulty" | "d" => card.difficulty as f64,
                        "retrievability" | "r" => card.retrievability(today) as f64,
                        "ease" | "factor" => card.factor as f64 / 1000.0,
                        _ => return false,
                    };
                    cmp(a, &op, n)
                }
                "re" => note
                    .fields
                    .iter()
                    .any(|f| html_to_plain(f).to_lowercase().contains(value)),
                _ => {
                    let hay = format!(
                        "{} {} {}",
                        note.fields
                            .iter()
                            .map(|f| html_to_plain(f))
                            .collect::<Vec<_>>()
                            .join(" "),
                        note.tags.join(" "),
                        col.deck_path(card.did)
                    )
                    .to_lowercase();
                    hay.contains(&lower)
                }
            }
        }
    }
}

pub fn filtered_cards(col: &Collection, query: &str, today: i64) -> Vec<i64> {
    if query.trim().is_empty() {
        let mut v: Vec<i64> = col.cards.iter().map(|c| c.id).collect();
        v.sort_by_key(|id| col.card(*id).map(|c| (c.due, c.id)).unwrap_or((0, *id)));
        return v;
    }
    let expr = parse(query);
    let mut v: Vec<i64> = Vec::new();
    for card in &col.cards {
        if let Some(note) = col.note(card.nid) {
            if eval(col, card, note, &expr, today) {
                v.push(card.id);
            }
        }
    }
    v.sort_by_key(|id| col.card(*id).map(|c| (c.due, c.id)).unwrap_or((0, *id)));
    v
}
