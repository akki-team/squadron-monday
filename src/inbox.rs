use crate::events::{self, Event, Overrides};
use crate::monday::{day, text};
use crate::{gql, label_of, now, sources};
use serde_json::{Value, json};
use squadron_extension_api::{Account, host};

pub const PAGE: &str = "inbox";
pub const SET: [&str; 7] = ["assigned", "comments", "mentions", "status", "others", "overview", "notify"];
const PLACES: [&str; 2] = ["overview", "notify"];
const NOTIFICATIONS: &str = include_str!("queries/notifications.graphql");

fn load<T: serde::de::DeserializeOwned + Default>(key: &str) -> T {
    host::state_get(key).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

fn store<T: serde::Serialize>(key: &str, value: &T, keep: bool) {
    let saved = serde_json::to_string(value).unwrap_or_default();
    host::state_set(key, keep.then_some(saved.as_str()));
}

pub fn saved() -> Vec<Event> {
    load("events")
}

fn keep(list: &[Event]) {
    store("events", &list, !list.is_empty());
}

pub fn linked() -> Vec<String> {
    load("linked")
}

pub fn link(folder: &str, on: bool) {
    let mut list = linked();
    list.retain(|f| f != folder);
    if on {
        list.push(folder.to_string());
    }
    store("linked", &list, !list.is_empty());
}

pub fn overrides() -> Overrides {
    let mut all: Overrides = load("overrides");
    for one in all.values_mut() {
        one.retain(|k, v| !*v || !PLACES.contains(&k.as_str()));
    }
    all.retain(|_, o| !o.is_empty());
    all
}

fn shows(ov: &Overrides, folder: Option<&str>, place: &str) -> bool {
    events::resolve(&Value::Null, ov, folder, place)
}

pub fn set_override(folder: &str, option: &str, value: Option<bool>) {
    if !SET.contains(&option) {
        return;
    }
    let value = value.filter(|v| !*v || !PLACES.contains(&option));
    let mut all = overrides();
    let one = all.entry(folder.to_string()).or_default();
    match value {
        Some(v) => one.insert(option.to_string(), v),
        None => one.remove(option),
    };
    all.retain(|_, o| !o.is_empty());
    store("overrides", &all, !all.is_empty());
}

fn off() -> Vec<String> {
    load("accounts-off")
}

pub fn watch(id: &str, on: bool) {
    let mut list = off();
    list.retain(|a| a != id);
    if !on {
        list.push(id.to_string());
    }
    store("accounts-off", &list, !list.is_empty());
}

pub fn options() -> Value {
    serde_json::from_str(&host::options()).unwrap_or_default()
}

pub fn folder_of(account: &str, board: &str) -> Option<String> {
    if board.is_empty() {
        return None;
    }
    linked().into_iter().find(|f| sources(f).iter().any(|s| s.account == account && s.board == board))
}

fn iso(ms: u64) -> String {
    let rest = ms % 86_400_000 / 60_000;
    format!("{}T{:02}:{:02}:00Z", day(ms), rest / 60, rest % 60)
}

fn check(account: &Account, opts: &Value, ov: &Overrides) -> Result<(Vec<Event>, bool), String> {
    let last_key = format!("last:{}", account.id);
    let last = host::state_get(&last_key).and_then(|s| s.parse::<u64>().ok());
    let started = now();
    let since = last.map_or(started.saturating_sub(events::KEEP_MS), |l| l.saturating_sub(120_000));
    let mut out = Vec::new();
    let mut cursor = Value::Null;
    for _ in 0..5 {
        let data = gql(account, NOTIFICATIONS, json!({ "since": iso(since), "limit": 100, "cursor": cursor }))?;
        let list = data["notifications"].as_array().cloned().unwrap_or_default();
        out.extend(list.iter().filter_map(|n| events::detect(&account.id, n)));
        match list.last() {
            Some(n) if list.len() == 100 => cursor = n["id"].clone(),
            _ => break,
        }
    }
    out.retain(|e| events::resolve(opts, ov, folder_of(&e.account, &e.board).as_deref(), events::option_of(&e.kind)));
    host::state_set(&last_key, Some(&started.to_string()));
    Ok((out, last.is_none()))
}

pub fn poll() -> Vec<String> {
    let (opts, ov, skip) = (options(), overrides(), off());
    let mut list = saved();
    let mut errors = Vec::new();
    let mut fresh = Vec::new();
    for a in host::accounts().into_iter().filter(|a| !skip.contains(&a.id)) {
        match check(&a, &opts, &ov) {
            Ok((found, first)) => {
                let new = events::merge(&mut list, found, now());
                if !first {
                    fresh.extend(new);
                }
            }
            Err(e) => errors.push(format!("{}: {e}", label_of(&a))),
        }
    }
    keep(&list);
    notify(&fresh, &ov);
    errors
}

fn notify(fresh: &[Event], ov: &Overrides) {
    let loud: Vec<&Event> = fresh
        .iter()
        .filter(|e| matches!(e.kind.as_str(), "mention" | "assigned"))
        .filter(|e| shows(ov, folder_of(&e.account, &e.board).as_deref(), "notify"))
        .collect();
    if loud.len() >= 3 {
        host::notify("monday", &format!("{} new for you: {}", loud.len(), events::tally(&loud)));
        return;
    }
    for e in loud {
        let body = if e.text.is_empty() { e.title.clone() } else { e.text.clone() };
        host::notify(&format!("monday · {}", events::headline(e)), &body);
    }
}

pub fn name_of(folder: &str) -> String {
    folder.trim_end_matches('/').rsplit('/').next().unwrap_or(folder).to_string()
}

pub fn view() -> Value {
    let list: Vec<Value> = saved()
        .into_iter()
        .map(|e| {
            let folder = folder_of(&e.account, &e.board);
            let mut v = serde_json::to_value(&e).unwrap_or_default();
            v["folder"] = json!(folder);
            v["project"] = json!(folder.as_deref().map(name_of));
            v
        })
        .collect();
    json!(list)
}

fn waited(result: Result<(), String>) {
    if let Err(e) = result {
        host::log(&format!("set_waiting: {e}"));
    }
}

pub fn publish() {
    let ov = overrides();
    let list = saved();
    let unread: Vec<&Event> = list.iter().filter(|e| e.unread).collect();
    let placed: Vec<(&Event, Option<String>)> = unread.iter().map(|e| (*e, folder_of(&e.account, &e.board))).collect();
    for p in crate::links() {
        let f = text(&p["folder"]);
        let n = placed.iter().filter(|(_, g)| g.as_deref() == Some(f.as_str())).count();
        host::set_project_badge("boards", &f, (n > 0).then(|| n.to_string()).as_deref());
    }
    let shown: Vec<(&Event, Option<String>)> = placed.into_iter().filter(|(_, f)| shows(&ov, f.as_deref(), "overview")).collect();
    if shown.is_empty() {
        waited(host::set_waiting(PAGE, 0, None, None));
        host::set_badge(PAGE, (!unread.is_empty()).then(|| unread.len().to_string()).as_deref());
    } else {
        let first = shown[0].1.clone();
        let project = first.filter(|f| shown.iter().all(|(_, g)| g.as_deref() == Some(f.as_str())));
        let detail = events::tally(&shown.iter().map(|(e, _)| *e).collect::<Vec<_>>());
        host::set_badge(PAGE, None);
        waited(host::set_waiting(PAGE, shown.len() as u32, Some(&detail), project.as_deref()));
    }
    let message = json!({ "type": "events", "to": "*", "events": view() }).to_string();
    host::panel_post(PAGE, &message);
    host::panel_post("main", &message);
}

pub fn read(ids: &[String], all: bool, folder: Option<&str>, unread: bool) {
    let mut list = saved();
    for e in list.iter_mut().filter(|e| e.unread != unread) {
        if (all && !unread && folder.is_none_or(|f| folder_of(&e.account, &e.board).as_deref() == Some(f))) || ids.contains(&e.id) {
            e.unread = unread;
        }
    }
    keep(&list);
    publish();
}

pub fn every() -> u32 {
    options()["every"].as_str().and_then(|s| s.parse::<u32>().ok()).unwrap_or(2).clamp(1, 60) * 60
}

pub fn settings() -> Value {
    let ov = overrides();
    let skip = off();
    json!({
        "type": "settings",
        "projects": crate::links().into_iter().map(|mut p| {
            let f = text(&p["folder"]);
            p["overrides"] = json!(ov.get(&f).cloned().unwrap_or_default());
            p
        }).collect::<Vec<_>>(),
        "accounts": host::accounts().iter().map(|a| { let mut v = crate::account_view(a); v["on"] = json!(!skip.contains(&a.id)); v }).collect::<Vec<_>>(),
        "hidden": host::item_hidden_projects("boards").unwrap_or_default(),
    })
}

#[cfg(test)]
mod tests {
    use crate::events::Overrides;
    use std::collections::BTreeMap;

    #[test]
    fn places_follow_squadron_unless_a_project_turns_them_off() {
        let mut ov = Overrides::new();
        ov.insert("/web".into(), BTreeMap::from([("overview".to_string(), false)]));
        assert!(!super::shows(&ov, Some("/web"), "overview"));
        assert!(super::shows(&ov, Some("/web"), "notify"));
        assert!(super::shows(&ov, Some("/pay"), "overview"));
        assert!(super::shows(&ov, None, "notify"));
    }

    #[test]
    fn since_is_written_as_monday_wants() {
        assert_eq!(super::iso(1_796_115_600_000 + 5 * 3_600_000 + 7 * 60_000 + 30_000), "2026-12-01T14:07:00Z");
    }
}
