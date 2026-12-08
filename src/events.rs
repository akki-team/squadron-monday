use crate::monday::text;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

pub const KEEP_MS: u64 = 14 * 86_400_000;
const CAP: usize = 400;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Event {
    pub id: String,
    pub account: String,
    pub kind: String,
    pub item: String,
    pub title: String,
    #[serde(default)]
    pub board: String,
    #[serde(default, rename = "boardName")]
    pub board_name: String,
    pub who: String,
    #[serde(default)]
    pub text: String,
    pub at: u64,
    pub unread: bool,
}

pub fn option_of(kind: &str) -> &'static str {
    match kind {
        "assigned" => "assigned",
        "comment" => "comments",
        "mention" => "mentions",
        "status" => "status",
        _ => "others",
    }
}

pub fn millis(stamp: &str) -> Option<u64> {
    let b = stamp.as_bytes();
    if b.len() < 19 {
        return None;
    }
    let num = |r: std::ops::Range<usize>| stamp.get(r)?.parse::<i64>().ok();
    let (y, m, d) = (num(0..4)?, num(5..7)?, num(8..10)?);
    let (hh, mm, ss) = (num(11..13)?, num(14..16)?, num(17..19)?);
    let mut rest = &stamp[19..];
    let mut ms = 0;
    if let Some(frac) = rest.strip_prefix('.') {
        let digits: String = frac.chars().take_while(char::is_ascii_digit).collect();
        ms = format!("{digits:0<3}")[..3].parse::<i64>().ok()?;
        rest = &frac[digits.len()..];
    }
    let offset = match rest {
        "" | "Z" => 0,
        _ => {
            let sign = if rest.starts_with('-') { -1 } else { 1 };
            let r = rest[1..].replace(':', "");
            sign * (r.get(0..2)?.parse::<i64>().ok()? * 60 + r.get(2..4)?.parse::<i64>().ok()?)
        }
    };
    let (yy, mo) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = yy.div_euclid(400);
    let yoe = yy - era * 400;
    let doy = (153 * mo + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let secs = days * 86_400 + hh * 3600 + mm * 60 + ss - offset * 60;
    u64::try_from(secs * 1000 + ms).ok()
}

fn quote(body: &str) -> String {
    let flat = body.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() > 200 {
        format!("{}…", flat.chars().take(199).collect::<String>())
    } else {
        flat
    }
}

pub fn kind_of(kind_name: &str, said: &str, has_update: bool) -> &'static str {
    let k = kind_name.to_lowercase();
    let s = said.to_lowercase();
    if k.contains("mention") || s.contains("mentioned you") {
        "mention"
    } else if k.contains("assign") || s.contains("assigned you") {
        "assigned"
    } else if k.contains("status") || s.contains("changed the status") || s.contains("changed status") {
        "status"
    } else if k.contains("post") || k.contains("reply") || k.contains("update") || has_update {
        "comment"
    } else {
        "other"
    }
}

pub fn detect(account: &str, n: &Value) -> Option<Event> {
    let item = text(&n["item"]["id"]);
    if item.is_empty() {
        return None;
    }
    let said = text(&n["text"]);
    let update = text(&n["update"]["text_body"]);
    let title = text(&n["item"]["name"]);
    let who = n["creators"].as_array().and_then(|c| c.first()).map(|c| text(&c["name"])).filter(|w| !w.is_empty()).unwrap_or_else(|| "monday".into());
    Some(Event {
        id: format!("{account}:{}", text(&n["id"])),
        account: account.into(),
        kind: kind_of(&text(&n["kind_name"]), &said, !n["update"].is_null()).into(),
        item,
        title: if title.is_empty() { text(&n["title"]) } else { title },
        board: text(&n["board"]["id"]),
        board_name: text(&n["board"]["name"]),
        who,
        text: quote(if update.trim().is_empty() { &said } else { &update }),
        at: millis(&text(&n["created_at"]))?,
        unread: n["read"] != true,
    })
}

pub fn merge(saved: &mut Vec<Event>, found: Vec<Event>, now: u64) -> Vec<Event> {
    let mut fresh = Vec::new();
    for e in found {
        if !saved.iter().any(|s| s.id == e.id) {
            fresh.push(e.clone());
            saved.push(e);
        }
    }
    saved.retain(|e| now.saturating_sub(e.at) < KEEP_MS);
    saved.sort_by_key(|e| std::cmp::Reverse(e.at));
    saved.truncate(CAP);
    fresh.retain(|e| e.unread && saved.iter().any(|s| s.id == e.id));
    fresh
}

pub type Overrides = BTreeMap<String, BTreeMap<String, bool>>;

pub fn resolve(options: &Value, overrides: &Overrides, folder: Option<&str>, option: &str) -> bool {
    folder
        .and_then(|f| overrides.get(f))
        .and_then(|o| o.get(option).copied())
        .unwrap_or_else(|| options[option].as_bool().unwrap_or(true))
}

pub fn tally(list: &[&Event]) -> String {
    let mut parts = Vec::new();
    for (kind, one, many) in [
        ("mention", "mention", "mentions"),
        ("comment", "update", "updates"),
        ("assigned", "assigned", "assigned"),
        ("status", "status change", "status changes"),
        ("other", "notification", "notifications"),
    ] {
        let n = list.iter().filter(|e| e.kind == kind).count();
        if n > 0 {
            parts.push(format!("{n} {}", if n == 1 { one } else { many }));
        }
    }
    let mut out = parts.join(" · ");
    while out.chars().count() > 60 {
        parts.pop();
        out = format!("{}…", parts.join(" · "));
    }
    out
}

pub fn headline(e: &Event) -> String {
    let did = match e.kind.as_str() {
        "mention" => "mentioned you on",
        "comment" => "posted an update on",
        "assigned" => "assigned you",
        "status" => "changed the status of",
        _ => "notified you about",
    };
    format!("{} {did} {}", e.who, e.title)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn monday_dates_become_utc_millis() {
        assert_eq!(millis("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(millis("2026-12-01T10:00:00.250+01:00"), Some(1_796_115_600_250));
        assert_eq!(millis("2026-12-01T09:00:00Z"), Some(1_796_115_600_000));
        assert_eq!(millis("bad"), None);
    }

    #[test]
    fn notifications_become_events() {
        let n = json!({ "id": "77", "created_at": "2026-12-01T09:00:00Z", "title": "Léa mentioned you", "text": "Léa Martin mentioned you in an update", "read": false, "kind_name": "new_post_mention",
            "creators": [{ "id": "8", "name": "Léa Martin" }], "item": { "id": "11", "name": "Inbox page" }, "board": { "id": "1801", "name": "Squadron dev" },
            "update": { "id": "u1", "text_body": "@Quentin Briais can you\n check?" } });
        let e = detect("a1", &n).unwrap();
        assert_eq!((e.id.as_str(), e.kind.as_str(), e.item.as_str(), e.who.as_str()), ("a1:77", "mention", "11", "Léa Martin"));
        assert_eq!(e.text, "@Quentin Briais can you check?");
        assert_eq!(e.board_name, "Squadron dev");
        assert!(e.unread);
        let read = json!({ "id": "78", "created_at": "2026-12-01T09:00:00Z", "text": "x", "read": true, "item": { "id": "11", "name": "I" }, "creators": [] });
        let e = detect("a1", &read).unwrap();
        assert!(!e.unread);
        assert_eq!((e.kind.as_str(), e.who.as_str()), ("other", "monday"));
        assert!(detect("a1", &json!({ "id": "79", "created_at": "2026-12-01T09:00:00Z", "item": null })).is_none());
    }

    #[test]
    fn kinds_come_from_kind_name_then_the_text() {
        assert_eq!(kind_of("new_post_im_member", "", true), "comment");
        assert_eq!(kind_of("", "Hugo assigned you to Inbox page", false), "assigned");
        assert_eq!(kind_of("column_value_status_changed", "", false), "status");
        assert_eq!(kind_of("", "Hugo added you as a subscriber", false), "other");
    }

    fn event(id: &str, at: u64) -> Event {
        Event { id: id.into(), account: "a".into(), kind: "comment".into(), item: "1".into(), title: String::new(), board: String::new(), board_name: String::new(), who: String::new(), text: String::new(), at, unread: true }
    }

    #[test]
    fn merge_keeps_known_events_and_prunes_old_ones() {
        let now = KEEP_MS + 1000;
        let mut saved = vec![
            {
                let mut e = event("x", now - 10);
                e.unread = false;
                e
            },
            event("old", 500),
        ];
        let mut seen = event("z", now - 1);
        seen.unread = false;
        let fresh = merge(&mut saved, vec![event("x", now - 10), event("y", now - 5), seen], now);
        assert_eq!(fresh.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), vec!["y"]);
        assert_eq!(saved.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), vec!["z", "y", "x"]);
        assert!(!saved[2].unread);
    }

    #[test]
    fn overrides_win_over_general_options() {
        let options = json!({ "assigned": true, "status": false });
        let mut overrides = Overrides::new();
        overrides.insert("/web".into(), BTreeMap::from([("assigned".to_string(), false)]));
        assert!(!resolve(&options, &overrides, Some("/web"), "assigned"));
        assert!(resolve(&options, &overrides, Some("/pay"), "assigned"));
        assert!(resolve(&options, &overrides, None, "assigned"));
        assert!(!resolve(&options, &overrides, Some("/web"), "status"));
    }

    #[test]
    fn tally_fits_in_sixty_characters() {
        let list: Vec<Event> = [("mention", 2), ("comment", 3), ("assigned", 1)]
            .iter()
            .flat_map(|(k, n)| {
                (0..*n).map(move |i| {
                    let mut e = event(&format!("{k}{i}"), 0);
                    e.kind = k.to_string();
                    e
                })
            })
            .collect();
        let refs: Vec<&Event> = list.iter().collect();
        assert_eq!(tally(&refs), "2 mentions · 3 updates · 1 assigned");
        let many: Vec<Event> = (0..1200)
            .map(|i| {
                let mut e = event(&i.to_string(), 0);
                e.kind = ["mention", "comment", "assigned", "status", "other"][i % 5].into();
                e
            })
            .collect();
        assert!(tally(&many.iter().collect::<Vec<_>>()).chars().count() <= 60);
    }
}
