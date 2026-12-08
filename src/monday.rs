use crate::events::millis;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

pub const API_VERSION: &str = "2026-10";
pub const ITEM_CAP: u32 = 500;

pub fn text(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Me {
    pub id: String,
    pub name: String,
    pub email: String,
    pub org: String,
    pub slug: String,
}

pub fn me_of(data: &Value) -> Option<Me> {
    let me = &data["me"];
    let id = text(&me["id"]);
    (!id.is_empty()).then(|| Me {
        id,
        name: text(&me["name"]),
        email: text(&me["email"]),
        org: text(&me["account"]["name"]),
        slug: text(&me["account"]["slug"]).to_lowercase(),
    })
}

pub fn slug_of(typed: &str) -> String {
    let t = typed.trim().to_lowercase();
    let t = t.strip_prefix("https://").or_else(|| t.strip_prefix("http://")).unwrap_or(&t);
    let host = t.split(['/', '?', '#']).next().unwrap_or_default();
    host.strip_suffix(".monday.com").unwrap_or(host).to_string()
}

pub fn monday_error(status: u16, body: &str, retry_after: Option<&str>) -> String {
    let parsed: Value = serde_json::from_str(body).unwrap_or_default();
    let first = &parsed["errors"][0];
    if let (Value::Null, Some(squadron)) = (first, parsed["message"].as_str()) {
        return format!("monday: {squadron}");
    }
    let ext = &first["extensions"];
    let code = [&ext["code"], &parsed["error_code"]].into_iter().find_map(Value::as_str).unwrap_or_default();
    let said = [&first["message"], &parsed["error_message"]].into_iter().find_map(Value::as_str);
    let wait = [&ext["retry_in_seconds"], &ext["error_data"]["retry_in_seconds"], &parsed["retry_in_seconds"]]
        .into_iter()
        .find_map(Value::as_u64)
        .map(|s| s.to_string())
        .or_else(|| retry_after.map(str::to_string));
    let raw = body.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(200).collect::<String>();
    let what = match (said, code, raw.as_str()) {
        (Some(m), "", _) => m.to_string(),
        (Some(m), c, _) => format!("{m} ({c})"),
        (None, "", "") => format!("answered {status}"),
        (None, "", r) => format!("answered {status}: {r}"),
        (None, c, _) => c.to_string(),
    };
    match (status, code, wait) {
        (401, _, _) => "monday refused this API token.".into(),
        (_, "DAILY_LIMIT_EXCEEDED", _) => "monday: this account used up its API calls for today; they come back at midnight UTC.".into(),
        (_, _, Some(w)) => format!("monday: {what}. Try again in {w} s."),
        (200..=299, "", None) if said.is_none() => "monday answered without data.".into(),
        _ => format!("monday: {what}."),
    }
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Named {
    pub name: String,
    pub color: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Summary {
    pub account: String,
    pub id: String,
    pub board: String,
    #[serde(rename = "boardName")]
    pub board_name: String,
    pub name: String,
    pub group: String,
    #[serde(rename = "groupColor")]
    pub group_color: String,
    pub status: String,
    pub color: String,
    pub people: Vec<String>,
    pub mine: bool,
    pub subitems: usize,
    pub updated: u64,
}

pub fn labels(settings: &Value) -> Vec<Named> {
    let settings = match settings {
        Value::String(s) => serde_json::from_str(s).unwrap_or_default(),
        v => v.clone(),
    };
    let color = |v: &Value| {
        [&v["color"], &v["hex"], &v["color"]["color"], &v["var_name"]]
            .into_iter()
            .map(text)
            .find(|c| c.starts_with('#'))
            .unwrap_or_default()
    };
    let mut found: Vec<(f64, Named)> = Vec::new();
    match &settings["labels"] {
        Value::Array(list) => {
            for (i, l) in list.iter().enumerate() {
                let name = text(&l["label"]).trim().to_string();
                let name = if name.is_empty() { text(&l["name"]) } else { name };
                if name.is_empty() || l["is_deactivated"] == true || l["deactivated"] == true {
                    continue;
                }
                let at = l["position"].as_f64().or(l["index"].as_f64()).unwrap_or(i as f64);
                found.push((at, Named { name, color: color(l) }));
            }
        }
        Value::Object(map) => {
            for (k, v) in map {
                let name = text(v);
                if name.is_empty() {
                    continue;
                }
                let at = settings["labels_positions_v2"][k].as_f64().or(k.parse().ok()).unwrap_or(0.0);
                found.push((at, Named { name, color: color(&settings["labels_colors"][k]) }));
            }
        }
        _ => {}
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<Named> = Vec::new();
    for (_, n) in found {
        if !out.iter().any(|o| o.name == n.name) {
            out.push(n);
        }
    }
    out
}

fn add(list: &mut Vec<Named>, name: &str, color: &str) {
    match list.iter_mut().find(|n| n.name == name) {
        Some(n) if n.color.is_empty() => n.color = color.to_string(),
        Some(_) => {}
        None => list.push(Named { name: name.to_string(), color: color.to_string() }),
    }
}

#[derive(Serialize, Default, Debug)]
pub struct Boards {
    pub items: Vec<Summary>,
    pub columns: Vec<Named>,
    pub groups: Vec<Named>,
    pub capped: u32,
}

pub fn people_in(cv: &Value) -> Vec<String> {
    text(&cv["text"]).split(", ").map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect()
}

fn persons(cv: &Value) -> Vec<String> {
    cv["persons_and_teams"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|p| p["kind"] != "team")
        .map(|p| text(&p["id"]))
        .collect()
}

pub fn status_of(cv: &Value) -> (String, String) {
    let label = text(&cv["label"]);
    let label = if label.is_empty() { text(&cv["text"]) } else { label };
    (label, text(&cv["label_style"]["color"]))
}

pub fn boards(data: &Value, account: &str, me: &str, out: &mut Boards) {
    for b in data["boards"].as_array().into_iter().flatten() {
        let board = text(&b["id"]);
        let board_name = text(&b["name"]);
        let main = b["columns"].as_array().into_iter().flatten().find(|c| c["type"] == "status");
        let main_id = main.map(|c| text(&c["id"])).unwrap_or_default();
        for l in main.map(|c| labels(&c["settings"])).unwrap_or_default() {
            add(&mut out.columns, &l.name, &l.color);
        }
        let mut groups: Vec<&Value> = b["groups"].as_array().into_iter().flatten().collect();
        groups.sort_by(|x, y| {
            let p = |g: &Value| text(&g["position"]).parse::<f64>().unwrap_or(0.0);
            p(x).total_cmp(&p(y))
        });
        for g in &groups {
            add(&mut out.groups, &text(&g["title"]), &text(&g["color"]));
        }
        let page = &b["items_page"];
        if !page["cursor"].is_null() {
            out.capped = ITEM_CAP;
        }
        for i in page["items"].as_array().into_iter().flatten() {
            let group = groups.iter().find(|g| g["id"] == i["group"]["id"]);
            let values: Vec<&Value> = i["column_values"].as_array().into_iter().flatten().collect();
            let (status, color) = values
                .iter()
                .find(|cv| cv["id"] == main_id.as_str())
                .map(|cv| status_of(cv))
                .unwrap_or_default();
            let status = if status.is_empty() && !main_id.is_empty() { "—".to_string() } else { status };
            if !status.is_empty() {
                add(&mut out.columns, &status, &color);
            }
            let mut people = Vec::new();
            let mut mine = false;
            for cv in values.iter().filter(|cv| cv["type"] == "people") {
                for p in people_in(cv) {
                    if !people.contains(&p) {
                        people.push(p);
                    }
                }
                mine |= !me.is_empty() && persons(cv).iter().any(|p| p == me);
            }
            out.items.push(Summary {
                account: account.to_string(),
                id: text(&i["id"]),
                board: board.clone(),
                board_name: board_name.clone(),
                name: text(&i["name"]),
                group: group.map(|g| text(&g["title"])).unwrap_or_default(),
                group_color: group.map(|g| text(&g["color"])).unwrap_or_default(),
                status,
                color,
                people,
                mine,
                subitems: values.iter().filter_map(|cv| cv["subitems_ids"].as_array()).map(Vec::len).sum(),
                updated: millis(&text(&i["updated_at"])).unwrap_or(0),
            });
        }
    }
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Column {
    pub title: String,
    pub text: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Linked {
    pub id: String,
    pub name: String,
    #[serde(rename = "boardName")]
    pub board_name: String,
    pub column: String,
    pub status: String,
    pub color: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct File {
    pub id: String,
    pub name: String,
    pub ext: String,
    pub size: u64,
    pub image: bool,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Reply {
    pub id: String,
    pub author: String,
    pub at: u64,
    pub body: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Update {
    pub id: String,
    pub author: String,
    pub at: u64,
    pub body: String,
    pub files: Vec<String>,
    pub replies: Vec<Reply>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Item {
    pub account: String,
    pub id: String,
    pub name: String,
    pub url: String,
    pub board: String,
    #[serde(rename = "boardName")]
    pub board_name: String,
    pub group: String,
    #[serde(rename = "groupColor")]
    pub group_color: String,
    pub status: String,
    pub color: String,
    pub people: Vec<String>,
    pub creator: String,
    pub created: u64,
    pub updated: u64,
    pub parent: Option<Linked>,
    pub columns: Vec<Column>,
    pub description: String,
    pub subitems: Vec<Linked>,
    pub linked: Vec<Linked>,
    pub files: Vec<File>,
    pub updates: Vec<Update>,
}

const IMAGES: [&str; 5] = ["png", "jpg", "jpeg", "gif", "webp"];

fn linked(v: &Value, column: &str) -> Linked {
    let (status, color) = v["column_values"]
        .as_array()
        .into_iter()
        .flatten()
        .map(status_of)
        .find(|(s, _)| !s.is_empty())
        .unwrap_or_default();
    Linked {
        id: text(&v["id"]),
        name: text(&v["name"]),
        board_name: text(&v["board"]["name"]),
        column: column.to_string(),
        status,
        color,
    }
}

pub fn item(data: &Value, account: &str) -> Option<Item> {
    let i = data["items"].as_array()?.first()?;
    let main = text(&i["board"]["columns"][0]["id"]);
    let mut status = (String::new(), String::new());
    let mut people = Vec::new();
    let mut columns = Vec::new();
    let mut links = Vec::new();
    for cv in i["column_values"].as_array().into_iter().flatten() {
        let title = text(&cv["column"]["title"]);
        match cv["type"].as_str().unwrap_or_default() {
            "status" if text(&cv["id"]) == main => status = status_of(cv),
            "people" => {
                for p in people_in(cv) {
                    if !people.contains(&p) {
                        people.push(p);
                    }
                }
            }
            "board_relation" | "dependency" => {
                links.extend(cv["linked_items"].as_array().into_iter().flatten().map(|l| linked(l, &title)));
            }
            "subtasks" | "name" => {}
            kind => {
                let shown = if kind == "mirror" { text(&cv["display_value"]) } else { text(&cv["text"]) };
                if !shown.trim().is_empty() {
                    columns.push(Column { title, text: shown.trim().to_string() });
                }
            }
        }
    }
    let files: Vec<File> = i["assets"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|a| {
            let ext = text(&a["file_extension"]).trim_start_matches('.').to_lowercase();
            File {
                id: text(&a["id"]),
                name: text(&a["name"]),
                image: IMAGES.contains(&ext.as_str()),
                ext,
                size: a["file_size"].as_u64().unwrap_or(0),
            }
        })
        .collect();
    let at = |v: &Value| millis(&text(&v["created_at"])).unwrap_or(0);
    let mut updates: Vec<Update> = i["updates"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|u| {
            let mut replies: Vec<Reply> = u["replies"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|r| Reply { id: text(&r["id"]), author: text(&r["creator"]["name"]), at: at(r), body: clean(&text(&r["text_body"])) })
                .collect();
            replies.sort_by_key(|r| r.at);
            Update {
                id: text(&u["id"]),
                author: text(&u["creator"]["name"]),
                at: at(u),
                body: clean(&text(&u["text_body"])),
                files: u["assets"].as_array().into_iter().flatten().map(|a| text(&a["name"])).collect(),
                replies,
            }
        })
        .collect();
    updates.sort_by_key(|u| u.at);
    let parent = (!i["parent_item"].is_null()).then(|| linked(&i["parent_item"], ""));
    Some(Item {
        account: account.to_string(),
        id: text(&i["id"]),
        name: text(&i["name"]),
        url: text(&i["url"]),
        board: text(&i["board"]["id"]),
        board_name: text(&i["board"]["name"]),
        group: text(&i["group"]["title"]),
        group_color: text(&i["group"]["color"]),
        status: status.0,
        color: status.1,
        people,
        creator: text(&i["creator"]["name"]),
        created: at(i),
        updated: millis(&text(&i["updated_at"])).unwrap_or(0),
        parent,
        columns,
        description: description(&i["description"]["blocks"]),
        subitems: i["subitems"].as_array().into_iter().flatten().map(|s| linked(s, "")).collect(),
        linked: links,
        files,
        updates,
    })
}

fn clean(body: &str) -> String {
    let lines: Vec<&str> = body.lines().map(str::trim_end).collect();
    let mut out = Vec::new();
    for l in lines {
        if l.is_empty() && out.last().is_some_and(|p: &&str| p.is_empty()) {
            continue;
        }
        out.push(l);
    }
    out.join("\n").trim().to_string()
}

fn delta(content: &Value) -> String {
    let content = match content {
        Value::String(s) => serde_json::from_str(s).unwrap_or_default(),
        v => v.clone(),
    };
    content["deltaFormat"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|d| {
            let t = text(&d["insert"]);
            let a = &d["attributes"];
            if t.trim().is_empty() {
                t
            } else if a["code"] == true {
                format!("`{t}`")
            } else if a["bold"] == true {
                format!("**{t}**")
            } else {
                t
            }
        })
        .collect::<String>()
        .trim_end_matches('\n')
        .to_string()
}

pub fn description(blocks: &Value) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut number = 0;
    for b in blocks.as_array().into_iter().flatten() {
        let kind = text(&b["type"]);
        let line = delta(&b["content"]);
        if kind != "numbered list" {
            number = 0;
        }
        let shown = match kind.as_str() {
            "large title" => format!("# {line}"),
            "medium title" => format!("## {line}"),
            "small title" => format!("### {line}"),
            "bulleted list" => format!("- {line}"),
            "numbered list" => {
                number += 1;
                format!("{number}. {line}")
            }
            "check list" => format!("- [ ] {line}"),
            "quote" => format!("> {line}"),
            "code" => format!("```\n{line}\n```"),
            "divider" => "---".into(),
            _ => line,
        };
        if shown.trim().is_empty() {
            continue;
        }
        let list = |s: &str| s.starts_with("- ") || s.chars().next().is_some_and(|c| c.is_ascii_digit()) && s.contains(". ");
        let glue = match out.last() {
            Some(prev) if list(prev) && list(&shown) => "\n",
            Some(_) => "\n\n",
            None => "",
        };
        if let Some(last) = out.last_mut().filter(|_| glue == "\n") {
            last.push('\n');
            last.push_str(&shown);
        } else {
            out.push(shown);
        }
    }
    out.join("\n\n")
}

pub const FIELDS: [(&str, &str, &str); 8] = [
    ("description", "Description", "Description"),
    ("updates", "Updates", "Updates"),
    ("subitems", "Subitems", "Sous-éléments"),
    ("linked", "Linked items", "Éléments liés"),
    ("files", "Files", "Fichiers"),
    ("status", "Status · Group", "Statut · Groupe"),
    ("people", "People", "Personnes"),
    ("columns", "Other columns", "Autres colonnes"),
];

pub fn key(item_id: &str) -> String {
    format!("#{item_id}")
}

pub fn context(item: &Item) -> String {
    context_with(item, &FIELDS.map(|f| f.0.to_string()))
}

pub fn context_with(item: &Item, chosen: &[String]) -> String {
    let on = |id: &str| chosen.iter().any(|c| c == id);
    let mut out = format!(
        "<ticket source=\"monday\" key=\"{}\" url=\"{}\">\n# {} (monday item {}, board {})\n",
        key(&item.id),
        item.url,
        item.name,
        item.id,
        item.board_name
    );
    let mut facts = Vec::new();
    if on("status") {
        if !item.status.is_empty() {
            facts.push(format!("Status: {}", item.status));
        }
        if !item.group.is_empty() {
            facts.push(format!("Group: {}", item.group));
        }
    }
    if on("people") && !item.people.is_empty() {
        facts.push(format!("People: {}", item.people.join(", ")));
    }
    if let Some(p) = &item.parent {
        facts.push(format!("Parent item: {} {}", p.id, p.name));
    }
    if on("columns") {
        for c in &item.columns {
            facts.push(format!("{}: {}", c.title, c.text.replace('\n', " ")));
        }
    }
    for fact in facts {
        out.push_str(&format!("- {fact}\n"));
    }
    if on("description") && !item.description.is_empty() {
        out.push_str(&format!("\n## Description\n{}\n", item.description));
    }
    if on("subitems") && !item.subitems.is_empty() {
        out.push_str("\n## Subitems\n");
        for s in &item.subitems {
            out.push_str(&format!("- {} {}{}\n", s.id, s.name, paren(&s.status)));
        }
    }
    if on("linked") && !item.linked.is_empty() {
        out.push_str("\n## Linked items\n");
        for l in &item.linked {
            out.push_str(&format!("- {}: {} {} ({}){}\n", l.column, l.id, l.name, l.board_name, paren(&l.status)));
        }
    }
    if on("files") && !item.files.is_empty() {
        out.push_str("\n## Files\n");
        for f in &item.files {
            out.push_str(&format!("- {} (id {}, {} KB)\n", f.name, f.id, f.size.div_ceil(1024)));
        }
    }
    if on("updates") && !item.updates.is_empty() {
        out.push_str("\n## Updates\n");
        for u in &item.updates {
            out.push_str(&format!("- {} ({}): {}\n", u.author, day(u.at), indent(&u.body, "  ")));
            for r in &u.replies {
                out.push_str(&format!("  - {} ({}): {}\n", r.author, day(r.at), indent(&r.body, "    ")));
            }
        }
    }
    out.push_str("</ticket>");
    out
}

fn paren(s: &str) -> String {
    if s.is_empty() { String::new() } else { format!(" ({s})") }
}

fn indent(body: &str, pad: &str) -> String {
    body.lines().collect::<Vec<_>>().join(&format!("\n{pad}"))
}

pub fn day(ms: u64) -> String {
    let days = (ms / 86_400_000) as i64;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

pub fn line(t: &Summary) -> String {
    let who = if t.people.is_empty() { "nobody".to_string() } else { t.people.join(", ") };
    let status = if t.status.is_empty() { String::new() } else { format!("[{}] ", t.status) };
    format!("{} {status}{} ({} · {}, {who})", t.id, t.name, t.board_name, t.group)
}

pub fn ids_in(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for word in text.split(|c: char| !c.is_ascii_digit()) {
        if (8..=12).contains(&word.len()) && !found.iter().any(|f| f == word) {
            found.push(word.to_string());
        }
    }
    found
}

pub fn item_ref(input: &str) -> Option<(Option<String>, String)> {
    let t = input.trim().trim_start_matches('#');
    if !t.is_empty() && t.chars().all(|c| c.is_ascii_digit()) {
        return Some((None, t.to_string()));
    }
    let rest = t.strip_prefix("https://")?;
    let host = rest.split('/').next()?;
    let slug = host.strip_suffix(".monday.com")?.to_string();
    let parts: Vec<&str> = rest.split(['/', '?', '#']).collect();
    let id = parts
        .iter()
        .position(|p| *p == "pulses" || *p == "items")
        .and_then(|i| parts.get(i + 1))
        .filter(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))?;
    Some((Some(slug), id.to_string()))
}

pub fn file_name(name: &str) -> String {
    let clean: String = name
        .chars()
        .map(|c| if c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') { '_' } else { c })
        .collect();
    let clean = clean.trim().trim_start_matches('.').to_string();
    if clean.is_empty() { "file".into() } else { clean }
}

pub fn ascii_name(id: &str, ext: &str) -> String {
    if !ext.is_empty() && ext.len() <= 10 && ext.chars().all(|c| c.is_ascii_alphanumeric()) {
        format!("{id}.{}", ext.to_ascii_lowercase())
    } else {
        id.to_string()
    }
}

pub fn mime(ext: &str) -> &'static str {
    match ext {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "pdf" => "application/pdf",
        _ => "application/octet-stream",
    }
}

pub const FILE_HOSTS: [&str; 2] = ["files-monday-com.s3.amazonaws.com", "prod-euc1-files-monday-com.s3.eu-central-1.amazonaws.com"];

pub fn file_host(url: &str) -> Option<&str> {
    let host = url.strip_prefix("https://")?.split(['/', '?']).next()?;
    FILE_HOSTS.iter().copied().find(|h| *h == host)
}

pub const BRIEF: &str = "You turn a monday.com item into the instruction a coding agent receives in this repository. Write in the language the item is written in. Reply with JSON only, no code fence: {\"prompt\": \"...\", \"goal\": \"...\"}. prompt: what to do, in a short paragraph then a dash list of the concrete requirements, constraints and decisions taken in the updates (latest decision wins). Mention the item id once. No preamble, no restating the title. goal: one sentence saying how to check the work is finished.";

pub fn brief(reply: &str) -> Option<(String, String)> {
    let result: Value = serde_json::from_str(reply).ok()?;
    let result = text(&result["result"]);
    let start = result.find('{')?;
    let end = result.rfind('}')?;
    let brief: Value = serde_json::from_str(result.get(start..=end)?).ok()?;
    let prompt = text(&brief["prompt"]).trim().to_string();
    (!prompt.is_empty()).then(|| (prompt, text(&brief["goal"]).trim().to_string()))
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Launch {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub at: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Live {
    pub id: String,
    pub name: String,
    pub status: String,
    pub waiting: Option<String>,
    pub tool: Option<String>,
    pub error: Option<String>,
    pub archived: bool,
    pub since: u64,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Launched {
    pub id: String,
    pub name: String,
    pub status: String,
    pub waiting: Option<String>,
    pub tool: Option<String>,
    pub error: Option<String>,
    pub archived: bool,
    pub since: u64,
    pub at: u64,
    pub branch: Option<String>,
}

pub fn resolve(
    saved: BTreeMap<String, Vec<Launch>>,
    live: &[Live],
    branches: &BTreeMap<String, String>,
    now: u64,
) -> (BTreeMap<String, Vec<Launch>>, BTreeMap<String, Vec<Launched>>) {
    let (mut kept, mut shown) = (BTreeMap::new(), BTreeMap::new());
    for (key, list) in saved {
        let mut found: Vec<(Launch, &Live)> = Vec::new();
        let mut fresh = Vec::new();
        for launch in list {
            match live.iter().find(|a| a.id == launch.id) {
                Some(a) if found.iter().all(|(_, b)| b.id != a.id) => {
                    let name = if a.name.is_empty() { launch.name.clone() } else { a.name.clone() };
                    found.push((Launch { id: a.id.clone(), name, at: launch.at }, a));
                }
                None if launch.at > 0 && now.saturating_sub(launch.at) < 120_000 => fresh.push(launch),
                _ => {}
            }
        }
        if found.is_empty() {
            if !fresh.is_empty() {
                kept.insert(key, fresh);
            }
            continue;
        }
        found.sort_by_key(|(l, a)| std::cmp::Reverse((l.at, a.since)));
        shown.insert(
            key.clone(),
            found
                .iter()
                .map(|(l, a)| Launched {
                    id: a.id.clone(),
                    name: l.name.clone(),
                    status: a.status.clone(),
                    waiting: a.waiting.clone(),
                    tool: a.tool.clone(),
                    error: a.error.clone(),
                    archived: a.archived,
                    since: a.since,
                    at: l.at,
                    branch: branches.get(&a.id).cloned(),
                })
                .collect(),
        );
        kept.insert(key, found.into_iter().map(|(l, _)| l).chain(fresh).collect());
    }
    (kept, shown)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn organisation_comes_from_what_the_user_pastes() {
        assert_eq!(slug_of("https://Akki.monday.com/boards/1801/pulses/2"), "akki");
        assert_eq!(slug_of("akki.monday.com"), "akki");
        assert_eq!(slug_of(" ringo-app "), "ringo-app");
    }

    #[test]
    fn item_references_are_ids_or_monday_urls() {
        assert_eq!(item_ref("#18010001"), Some((None, "18010001".into())));
        assert_eq!(item_ref("https://akki.monday.com/boards/1801/pulses/18010001"), Some((Some("akki".into()), "18010001".into())));
        assert_eq!(item_ref("https://akki.monday.com/boards/1801/views/9/pulses/42?x=1"), Some((Some("akki".into()), "42".into())));
        assert_eq!(item_ref("https://example.com/pulses/42"), None);
        assert_eq!(item_ref("RING-12"), None);
    }

    #[test]
    fn errors_say_what_monday_said() {
        assert_eq!(monday_error(401, "", None), "monday refused this API token.");
        assert_eq!(monday_error(200, r#"{"errors":[{"message":"Complexity budget exhausted"}]}"#, None), "monday: Complexity budget exhausted.");
        assert_eq!(
            monday_error(429, r#"{"errors":[{"message":"Complexity budget exhausted","extensions":{"code":"COMPLEXITY_BUDGET_EXHAUSTED","retry_in_seconds":23}}]}"#, None),
            "monday: Complexity budget exhausted (COMPLEXITY_BUDGET_EXHAUSTED). Try again in 23 s."
        );
        assert_eq!(monday_error(429, r#"{"errors":[{"message":"x","extensions":{"code":"DAILY_LIMIT_EXCEEDED"}}]}"#, None), "monday: this account used up its API calls for today; they come back at midnight UTC.");
        assert_eq!(monday_error(429, "", Some("40")), "monday: answered 429. Try again in 40 s.");
        assert_eq!(monday_error(429, r#"{"message":"Rate limit exceeded: Squadron waits 37 s before asking again."}"#, Some("37")), "monday: Rate limit exceeded: Squadron waits 37 s before asking again.");
        assert_eq!(monday_error(500, "oops\n here", None), "monday: answered 500: oops here.");
        assert_eq!(monday_error(200, "{}", None), "monday answered without data.");
    }

    #[test]
    fn status_labels_read_both_settings_shapes() {
        let array = json!({ "labels": [
            { "id": 1, "label": "Done", "color": "#00c875", "position": 2 },
            { "id": 0, "label": "Working on it", "color": "#fdab3d", "position": 1 },
            { "id": 5, "label": "", "color": "#c4c4c4", "position": 3 }
        ]});
        assert_eq!(labels(&array).iter().map(|l| (l.name.as_str(), l.color.as_str())).collect::<Vec<_>>(), [("Working on it", "#fdab3d"), ("Done", "#00c875")]);
        let legacy = json!({ "labels": { "0": "Working on it", "1": "Done", "2": "Stuck" }, "labels_positions_v2": { "0": 0, "1": 2, "2": 1 }, "labels_colors": { "0": { "color": "#fdab3d" }, "1": { "color": "#00c875" } } });
        let as_string = Value::String(legacy.to_string());
        assert_eq!(labels(&as_string).iter().map(|l| l.name.as_str()).collect::<Vec<_>>(), ["Working on it", "Stuck", "Done"]);
        assert_eq!(labels(&as_string)[0].color, "#fdab3d");
    }

    fn board() -> Value {
        json!({ "boards": [{
            "id": "1801", "name": "Squadron dev",
            "groups": [{ "id": "g2", "title": "Next week", "color": "#a25ddc", "position": "200" }, { "id": "g1", "title": "This week", "color": "#579bfc", "position": "100" }],
            "columns": [{ "id": "people", "title": "Owner", "type": "people", "settings": "{}" }, { "id": "status", "title": "Status", "type": "status", "settings": { "labels": [{ "id": 0, "label": "Working on it", "color": "#fdab3d" }, { "id": 1, "label": "Done", "color": "#00c875" }] } }, { "id": "prio", "title": "Priority", "type": "status", "settings": {} }],
            "items_page": { "cursor": null, "items": [
                { "id": "11", "name": "Inbox page", "updated_at": "2026-12-07T10:00:00Z", "group": { "id": "g1" },
                  "column_values": [
                    { "id": "status", "type": "status", "text": "Working on it", "label": "Working on it", "label_style": { "color": "#fdab3d" } },
                    { "id": "prio", "type": "status", "text": "High", "label": "High", "label_style": { "color": "#e2445c" } },
                    { "id": "people", "type": "people", "text": "Quentin Briais, Léa Martin", "persons_and_teams": [{ "id": "7", "kind": "person" }, { "id": "8", "kind": "person" }] },
                    { "id": "subitems", "type": "subtasks", "text": "a, b", "subitems_ids": ["a", "b"] }
                  ] },
                { "id": "12", "name": "Labels", "updated_at": "2026-12-06T10:00:00Z", "group": { "id": "g2" },
                  "column_values": [{ "id": "status", "type": "status", "text": "Review", "label": "Review", "label_style": { "color": "#a25ddc" } }, { "id": "people", "type": "people", "text": "", "persons_and_teams": [] }] }
            ] }
        }]})
    }

    #[test]
    fn board_items_take_the_first_status_column_and_people() {
        let mut out = Boards::default();
        boards(&board(), "a1", "7", &mut out);
        assert_eq!(out.columns.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["Working on it", "Done", "Review"]);
        assert_eq!(out.groups.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["This week", "Next week"]);
        let first = &out.items[0];
        assert_eq!((first.status.as_str(), first.color.as_str(), first.group.as_str()), ("Working on it", "#fdab3d", "This week"));
        assert_eq!(first.people, ["Quentin Briais", "Léa Martin"]);
        assert!(first.mine);
        assert_eq!(first.subitems, 2);
        assert!(!out.items[1].mine);
        assert_eq!(out.items[1].subitems, 0);
        assert_eq!(out.capped, 0);
    }

    #[test]
    fn description_blocks_become_markdown() {
        let blocks = json!([
            { "type": "large title", "content": { "deltaFormat": [{ "insert": "Goal" }] } },
            { "type": "normal text", "content": "{\"deltaFormat\":[{\"insert\":\"Read \"},{\"insert\":\"only\",\"attributes\":{\"bold\":true}},{\"insert\":\".\\n\"}]}" },
            { "type": "bulleted list", "content": { "deltaFormat": [{ "insert": "one" }] } },
            { "type": "bulleted list", "content": { "deltaFormat": [{ "insert": "two" }] } },
            { "type": "numbered list", "content": { "deltaFormat": [{ "insert": "first" }] } },
            { "type": "normal text", "content": { "deltaFormat": [{ "insert": "\n" }] } }
        ]);
        assert_eq!(description(&blocks), "# Goal\n\nRead **only**.\n\n- one\n- two\n1. first");
    }

    fn detail() -> Value {
        json!({ "items": [{
            "id": "11", "name": "Inbox page", "url": "https://akki.monday.com/boards/1801/pulses/11", "state": "active",
            "created_at": "2026-12-01T09:00:00Z", "updated_at": "2026-12-07T10:00:00Z",
            "creator": { "name": "Léa Martin" }, "board": { "id": "1801", "name": "Squadron dev", "columns": [{ "id": "status" }] },
            "group": { "title": "This week", "color": "#579bfc" }, "parent_item": null,
            "column_values": [
                { "id": "status", "type": "status", "text": "Working on it", "column": { "title": "Status" }, "label": "Working on it", "label_style": { "color": "#fdab3d" } },
                { "id": "prio", "type": "status", "text": "High", "column": { "title": "Priority" }, "label": "High", "label_style": { "color": "#e2445c" } },
                { "id": "people", "type": "people", "text": "Quentin Briais", "column": { "title": "Owner" } },
                { "id": "deps", "type": "board_relation", "text": "", "column": { "title": "Depends on" }, "linked_items": [{ "id": "12", "name": "Labels", "board": { "name": "Squadron dev" } }] },
                { "id": "text", "type": "text", "text": "  ", "column": { "title": "Notes" } },
                { "id": "mirror", "type": "mirror", "text": null, "display_value": "Akki", "column": { "title": "Client" } }
            ],
            "subitems": [{ "id": "21", "name": "Read notifications", "column_values": [{ "label": "Done", "label_style": { "color": "#00c875" } }] }],
            "assets": [{ "id": "f1", "name": "sketch.PNG", "file_extension": ".PNG", "file_size": 2048 }],
            "description": { "blocks": [{ "type": "normal text", "content": { "deltaFormat": [{ "insert": "Lists notifications." }] } }] },
            "updates": [
                { "id": "u2", "text_body": "Second", "created_at": "2026-12-03T09:00:00Z", "creator": { "name": "Hugo" }, "assets": [], "replies": [] },
                { "id": "u1", "text_body": "First\n\n\nline", "created_at": "2026-12-02T09:00:00Z", "creator": { "name": "Léa" }, "assets": [{ "name": "a.pdf" }],
                  "replies": [{ "id": "r1", "text_body": "Yes", "created_at": "2026-12-02T10:00:00Z", "creator": { "name": "Quentin" } }] }
            ]
        }]})
    }

    #[test]
    fn an_item_reads_its_columns_updates_and_files() {
        let i = item(&detail(), "a1").unwrap();
        assert_eq!((i.status.as_str(), i.color.as_str()), ("Working on it", "#fdab3d"));
        assert_eq!(i.people, ["Quentin Briais"]);
        assert_eq!(i.columns, [Column { title: "Priority".into(), text: "High".into() }, Column { title: "Client".into(), text: "Akki".into() }]);
        assert_eq!(i.linked[0].column, "Depends on");
        assert_eq!(i.subitems[0].status, "Done");
        assert_eq!(i.files[0].ext, "png");
        assert!(i.files[0].image);
        assert_eq!(i.updates.iter().map(|u| u.id.as_str()).collect::<Vec<_>>(), ["u1", "u2"]);
        assert_eq!(i.updates[0].body, "First\n\nline");
        let ctx = context(&i);
        assert!(ctx.starts_with("<ticket source=\"monday\" key=\"#11\" url=\"https://akki.monday.com/boards/1801/pulses/11\">\n# Inbox page (monday item 11, board Squadron dev)\n"));
        assert!(ctx.contains("- Status: Working on it\n- Group: This week\n- People: Quentin Briais\n- Priority: High\n"));
        assert!(ctx.contains("## Linked items\n- Depends on: 12 Labels (Squadron dev)\n"));
        assert!(ctx.contains("## Files\n- sketch.PNG (id f1, 2 KB)\n"));
        assert!(ctx.contains("- Léa (2026-12-02): First\n  \n  line\n  - Quentin (2026-12-02): Yes\n"));
        assert!(ctx.ends_with("</ticket>"));
        let short = context_with(&i, &["description".into()]);
        assert!(!short.contains("Status:") && short.contains("Lists notifications."));
    }

    #[test]
    fn days_and_ids() {
        assert_eq!(day(0), "1970-01-01");
        assert_eq!(day(1_796_115_600_000), "2026-12-01");
        assert_eq!(ids_in("fix 18010001: crash (#29020004) in 2026"), ["18010001", "29020004"]);
        assert_eq!(file_host("https://files-monday-com.s3.amazonaws.com/1/a.png?x"), Some("files-monday-com.s3.amazonaws.com"));
        assert_eq!(file_host("https://evil.com/a"), None);
        assert_eq!(ascii_name("f1", "png"), "f1.png");
    }
}
