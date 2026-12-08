mod events;
mod inbox;
mod monday;

use base64::Engine;
use monday::{Item, Me, text};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use squadron_extension_api::{Account, Agent, Extension, Request, host, squadron_extension};
use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

struct Monday;

const ME: &str = include_str!("queries/me.graphql");
const BOARDS: &str = include_str!("queries/boards.graphql");
const ITEMS: &str = include_str!("queries/items.graphql");
const ITEM: &str = include_str!("queries/item.graphql");
const ASSET: &str = include_str!("queries/asset.graphql");
const SEARCH: &str = include_str!("queries/search.graphql");
const MENTIONED: &str = include_str!("queries/mentioned.graphql");

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
struct Source {
    account: String,
    board: String,
    #[serde(default)]
    name: String,
}

fn field(account: &Account, name: &str) -> String {
    account.fields.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone()).unwrap_or_default()
}

fn account(id: &str) -> Result<Account, String> {
    host::accounts()
        .into_iter()
        .find(|a| a.id == id)
        .ok_or_else(|| "This monday account is no longer in Settings › Extensions.".into())
}

fn request(account_id: &str, query: &str, variables: Value) -> Request {
    Request {
        method: "POST".into(),
        url: "https://api.monday.com/v2".into(),
        headers: vec![
            ("Authorization".into(), format!("{{{{{account_id}.token}}}}")),
            ("Content-Type".into(), "application/json".into()),
            ("API-Version".into(), monday::API_VERSION.into()),
        ],
        body: Some(json!({ "query": query, "variables": variables }).to_string()),
    }
}

fn data_of(answer: Result<squadron_extension_api::Response, String>) -> Result<Value, String> {
    let answer = answer?;
    let body: Value = serde_json::from_str(&answer.body).unwrap_or_default();
    if !(200..300).contains(&answer.status) || body["data"].is_null() || body["errors"].is_array() && body["data"].as_object().is_none_or(|d| d.values().all(Value::is_null)) {
        let retry = answer.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case("retry-after")).map(|(_, v)| v.as_str());
        return Err(monday::monday_error(answer.status, &answer.body, retry));
    }
    Ok(body["data"].clone())
}

fn gql(account: &Account, query: &str, variables: Value) -> Result<Value, String> {
    data_of(host::fetch(&request(&account.id, query, variables)))
}

fn me(account: &Account) -> Option<Me> {
    let key = format!("me:{}", account.id);
    if let Some(found) = host::state_get(&key).and_then(|s| serde_json::from_str(&s).ok()) {
        return Some(found);
    }
    let found = monday::me_of(&gql(account, ME, json!({})).ok()?)?;
    host::state_set(&key, serde_json::to_string(&found).ok().as_deref());
    Some(found)
}

fn label_of(account: &Account) -> String {
    match me(account) {
        Some(m) => format!("{} · {}", m.org, m.name),
        None => format!("{} · {}", field(account, "org"), field(account, "email")),
    }
}

fn account_view(account: &Account) -> Value {
    let m = me(account).unwrap_or_default();
    let typed = monday::slug_of(&field(account, "org"));
    let slug = if m.slug.is_empty() { typed } else { m.slug };
    json!({
        "id": account.id,
        "org": if m.org.is_empty() { slug.clone() } else { m.org },
        "slug": slug,
        "user": if m.name.is_empty() { field(account, "email") } else { m.name },
    })
}

fn accounts_view() -> Vec<Value> {
    host::accounts().iter().map(account_view).collect()
}

fn sources(project: &str) -> Vec<Source> {
    host::state_get(&format!("sources:{project}")).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

#[derive(Serialize)]
struct Found {
    #[serde(flatten)]
    boards: monday::Boards,
    errors: Vec<String>,
}

fn items(project: &str) -> Found {
    let mut by: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for s in sources(project) {
        by.entry(s.account).or_default().push(s.board);
    }
    let mut out = Found { boards: monday::Boards::default(), errors: Vec::new() };
    let mut asks = Vec::new();
    let mut who = Vec::new();
    for (id, boards) in by {
        match account(&id) {
            Ok(a) => {
                asks.push(request(&a.id, ITEMS, json!({ "ids": boards, "limit": monday::ITEM_CAP })));
                who.push(a);
            }
            Err(e) => out.errors.push(e),
        }
    }
    for (a, answer) in who.iter().zip(host::fetch_many(&asks)) {
        match data_of(answer) {
            Ok(data) => {
                let mine = me(a).map(|m| m.id).unwrap_or_default();
                monday::boards(&data, &a.id, &mine, &mut out.boards);
            }
            Err(e) => out.errors.push(format!("{}: {e}", label_of(a))),
        }
    }
    out
}

fn item(account: &Account, id: &str) -> Result<Item, String> {
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_digit()) {
        return Err(format!("{id} is not a monday item id."));
    }
    monday::item(&gql(account, ITEM, json!({ "ids": [id] }))?, &account.id).ok_or_else(|| format!("{} does not see the item {id}.", label_of(account)))
}

fn find_item(project: &str, input: &str) -> Result<(Account, Item), String> {
    let (slug, id) = monday::item_ref(input).ok_or_else(|| format!("{input} is not a monday item id or link."))?;
    let all = host::accounts();
    if all.is_empty() {
        return Err("Add a monday account in Settings › Extensions › monday.com.".into());
    }
    let linked: Vec<String> = sources(project).into_iter().map(|s| s.account).collect();
    let mut order: Vec<&Account> = all.iter().filter(|a| linked.contains(&a.id)).collect();
    order.extend(all.iter().filter(|a| !linked.contains(&a.id)));
    if let Some(slug) = &slug {
        order.retain(|a| me(a).is_some_and(|m| &m.slug == slug) || monday::slug_of(&field(a, "org")) == *slug);
        if order.is_empty() {
            return Err(format!("No monday account of {slug}.monday.com in Settings › Extensions."));
        }
    }
    let mut errors = Vec::new();
    for a in order {
        match item(a, &id) {
            Ok(found) => return Ok((a.clone(), found)),
            Err(e) => errors.push(e),
        }
    }
    Err(errors.join("\n"))
}

fn boards_of(account: &Account) -> Result<Vec<Value>, String> {
    let mut found = Vec::new();
    for page in 1..=10 {
        let data = gql(account, BOARDS, json!({ "page": page }))?;
        let list = data["boards"].as_array().cloned().unwrap_or_default();
        found.extend(list.iter().filter(|b| b["type"] == "board").map(|b| json!({ "id": text(&b["id"]), "name": text(&b["name"]), "workspace": text(&b["workspace"]["name"]) })));
        if list.len() < 200 {
            break;
        }
    }
    Ok(found)
}

fn git(dir: &str, args: &[&str]) -> String {
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    host::exec("git", &args, Some(dir)).ok().filter(|o| o.code == 0).map(|o| o.stdout).unwrap_or_default()
}

fn mentions(account: &Account, dir: &str) -> BTreeMap<String, u32> {
    let mut counts: BTreeMap<String, u32> = BTreeMap::new();
    if dir.is_empty() {
        return BTreeMap::new();
    }
    let said = format!("{}\n{}", git(dir, &["log", "-200", "--format=%s %b"]), git(dir, &["branch", "-a", "--format=%(refname:short)"]));
    let ids = monday::ids_in(&said);
    for id in &ids {
        *counts.entry(id.clone()).or_default() += said.matches(id.as_str()).count() as u32;
    }
    let ids: Vec<String> = ids.into_iter().take(100).collect();
    let mut found = BTreeMap::new();
    if ids.is_empty() {
        return found;
    }
    if let Ok(data) = gql(account, MENTIONED, json!({ "ids": ids })) {
        for i in data["items"].as_array().into_iter().flatten() {
            *found.entry(text(&i["board"]["id"])).or_default() += counts.get(&text(&i["id"])).copied().unwrap_or(1);
        }
    }
    found
}

fn asset(account: &Account, id: &str) -> Result<Value, String> {
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_digit()) {
        return Err("Invalid file.".into());
    }
    let data = gql(account, ASSET, json!({ "ids": [id] }))?;
    data["assets"].as_array().and_then(|a| a.first()).cloned().ok_or_else(|| "monday did not find this file.".into())
}

fn public(found: &Value) -> Result<Request, String> {
    let url = text(&found["public_url"]);
    if monday::file_host(&url).is_none() {
        let host = url.strip_prefix("https://").and_then(|r| r.split('/').next()).unwrap_or_default();
        return Err(format!("monday keeps this file on {host}, which this extension may not reach yet."));
    }
    Ok(Request { method: "GET".into(), url, headers: vec![], body: None })
}

fn thumb(account: &Account, id: &str) -> Result<String, String> {
    let found = asset(account, id)?;
    let answer = host::fetch_bytes(&public(&found)?)?;
    if answer.status != 200 {
        return Err(format!("monday's file storage answered {}.", answer.status));
    }
    let ext = text(&found["file_extension"]).trim_start_matches('.').to_lowercase();
    Ok(format!("data:{};base64,{}", monday::mime(&ext), base64::engine::general_purpose::STANDARD.encode(&answer.body)))
}

fn save(account: &Account, id: &str, ascii: bool) -> Result<(String, Value), String> {
    let found = asset(account, id)?;
    let ext = text(&found["file_extension"]).trim_start_matches('.').to_lowercase();
    let name = if ascii { monday::ascii_name(id, &ext) } else { monday::file_name(&text(&found["name"])) };
    let saved = host::download(&public(&found)?, &format!("files/{}/{id}/{name}", account.id))?;
    if !(200..300).contains(&saved.status) {
        return Err(format!("monday's file storage answered {}.", saved.status));
    }
    Ok((saved.path, found))
}

fn brief(dir: &str, context: &str) -> Result<(String, String), String> {
    let args: Vec<String> = ["-p", "--model", "haiku", "--output-format", "json", "--tools", "", "--strict-mcp-config", "--no-session-persistence", "--append-system-prompt", monday::BRIEF]
        .iter()
        .map(|a| a.to_string())
        .collect();
    let out = host::exec_input("claude", &args, Some(dir), context)?;
    let (prompt, goal) = monday::brief(&out.stdout).ok_or_else(|| {
        let err = out.stderr.trim();
        if err.is_empty() { "Haiku did not answer.".to_string() } else { err.to_string() }
    })?;
    let goal = if inbox::options()["goal"].as_bool().unwrap_or(true) { goal } else { String::new() };
    Ok((prompt, goal))
}

#[derive(Serialize, Deserialize)]
struct Draft {
    account: String,
    id: String,
    project: String,
    dir: String,
}

fn draft(id: &str) -> Option<Draft> {
    host::state_get(&format!("draft:{id}")).and_then(|s| serde_json::from_str(&s).ok())
}

fn launches(project: &str) -> BTreeMap<String, Vec<monday::Launch>> {
    host::state_get(&format!("launched:{project}")).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

fn keep_launches(project: &str, list: &BTreeMap<String, Vec<monday::Launch>>) {
    let saved = serde_json::to_string(list).unwrap_or_default();
    host::state_set(&format!("launched:{project}"), (!list.is_empty()).then_some(saved.as_str()));
}

fn launched(project: &str) -> BTreeMap<String, Vec<monday::Launched>> {
    let Ok(all) = host::all_agents() else {
        return BTreeMap::new();
    };
    let live: Vec<monday::Live> = all
        .into_iter()
        .map(|a| monday::Live { id: a.id, name: a.name, status: a.status, waiting: a.waiting, tool: a.tool, error: a.error, archived: a.archived, since: a.since })
        .collect();
    let branches = host::agents().unwrap_or_default().into_iter().filter_map(|s| Some((s.agent.id, s.branch?))).collect();
    let (kept, shown) = monday::resolve(launches(project), &live, &branches, now());
    keep_launches(project, &kept);
    shown
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or_default()
}

fn words(en: &str, fr: &str) -> Value {
    json!({ "en": en, "fr": fr })
}

fn choices(chosen: &[String]) -> Value {
    json!({
        "label": words("Context given to Haiku and to the agent", "Contexte donné à Haiku et à l’agent"),
        "items": monday::FIELDS.iter().map(|(id, en, fr)| json!({ "id": id, "label": words(en, fr), "on": chosen.iter().any(|c| c == id) })).collect::<Vec<_>>(),
    })
}

fn prepare(id: &str, chosen: &[String]) {
    let Some(d) = draft(id) else { return };
    let update = match account(&d.account).and_then(|a| item(&a, &d.id)) {
        Err(e) => json!({ "status": { "state": "error", "text": e } }),
        Ok(found) => {
            let context = monday::context_with(&found, chosen);
            match brief(&d.dir, &context) {
                Ok((text, goal)) => {
                    let mut update = json!({ "text": text, "context": context, "status": { "state": "done", "text": words("Instructions prepared by Haiku", "Consigne préparée par Haiku") } });
                    if !goal.is_empty() {
                        update["goal"] = json!(goal);
                    }
                    update
                }
                Err(e) => json!({ "context": context, "status": { "state": "error", "text": e } }),
            }
        }
    };
    host::update_new_agent(id, &update.to_string());
}

fn item_url(account: &Account, board: &str, id: &str) -> String {
    let slug = me(account).map(|m| m.slug).unwrap_or_else(|| monday::slug_of(&field(account, "org")));
    format!("https://{slug}.monday.com/boards/{board}/pulses/{id}")
}

fn launch(agent: Option<&str>, project: &str, dir: &str, account: &Account, id: &str, name: &str, board: &str) -> Result<(), String> {
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_digit()) {
        return Err(format!("{id} is not a monday item id."));
    }
    let all: Vec<String> = monday::FIELDS.iter().map(|f| f.0.to_string()).collect();
    let draft = json!({
        "name": name.trim(),
        "link": { "key": monday::key(id), "title": name, "url": item_url(account, board, id) },
        "choices": choices(&all),
        "status": { "state": "running", "text": words("Haiku is preparing the instructions…", "Haiku prépare la consigne…") },
    })
    .to_string();
    let draft_id = match agent {
        Some(agent) => host::open_new_agent(agent, &draft),
        None => host::open_new_agent_in(project, &draft)?,
    };
    let saved = Draft { account: account.id.clone(), id: id.to_string(), project: project.to_string(), dir: dir.to_string() };
    host::state_set(&format!("draft:{draft_id}"), Some(&serde_json::to_string(&saved).map_err(|e| e.to_string())?));
    prepare(&draft_id, &all);
    Ok(())
}

fn check(account: &Account) -> Result<String, String> {
    let fail = |title: Value, detail: Value, field: Option<&str>| json!({ "title": title, "detail": detail, "field": field }).to_string();
    let answer = host::fetch(&request(&account.id, ME, json!({}))).map_err(|_| {
        fail(
            words("Could not reach monday", "Impossible de joindre monday"),
            words("monday did not answer. Check your connection, then test again.", "monday n’a pas répondu. Vérifiez votre connexion, puis testez à nouveau."),
            None,
        )
    })?;
    let found = data_of(Ok(answer.clone())).ok().and_then(|d| monday::me_of(&d)).ok_or_else(|| {
        fail(
            words("monday refused this token", "monday refuse ce jeton"),
            words(
                "The token may be wrong or regenerated since: copy it again from Avatar › Developers › My access tokens.",
                "Le jeton est peut-être faux ou régénéré depuis\u{a0}: copiez-le à nouveau depuis Avatar › Developers › My access tokens.",
            ),
            Some("token"),
        )
    })?;
    let typed = monday::slug_of(&field(account, "org"));
    if typed != found.slug {
        return Err(fail(
            words("This token belongs to another organisation", "Ce jeton appartient à une autre organisation"),
            words(&format!("It opens {} ({}.monday.com).", found.org, found.slug), &format!("Il ouvre {} ({}.monday.com).", found.org, found.slug)),
            Some("org"),
        ));
    }
    if !field(account, "email").trim().eq_ignore_ascii_case(found.email.trim()) {
        return Err(fail(
            words("This token belongs to someone else", "Ce jeton appartient à quelqu’un d’autre"),
            words(&format!("It is the token of {} ({}).", found.name, found.email), &format!("C’est le jeton de {} ({}).", found.name, found.email)),
            Some("email"),
        ));
    }
    if host::accounts().iter().any(|a| a.id == account.id) {
        host::state_set(&format!("me:{}", account.id), serde_json::to_string(&found).ok().as_deref());
    }
    Ok(json!({
        "text": words(&format!("Connected as {}", found.name), &format!("Connecté en tant que {}", found.name)),
        "detail": format!("{} · {}.monday.com", found.org, found.slug),
    })
    .to_string())
}

fn place_button() {
    for t in host::project_tabs().unwrap_or_default() {
        let on = !sources(&t.dir).is_empty();
        if on != inbox::linked().contains(&t.dir) {
            inbox::link(&t.dir, on);
        }
    }
    let _ = host::set_item_projects("boards", &inbox::linked());
}

fn save_sources(folder: &str, list: &Value) -> Result<Vec<Source>, String> {
    let list: Vec<Source> = serde_json::from_value(list.clone()).map_err(|e| e.to_string())?;
    let list: Vec<Source> = list.into_iter().filter(|s| !s.board.is_empty() && s.board.chars().all(|c| c.is_ascii_digit())).collect();
    let saved = serde_json::to_string(&list).map_err(|e| e.to_string())?;
    host::state_set(&format!("sources:{folder}"), (!list.is_empty()).then_some(saved.as_str()));
    inbox::link(folder, !list.is_empty());
    if !list.is_empty() {
        let _ = host::set_project_item_hidden("boards", folder, false);
    }
    place_button();
    inbox::publish();
    post(json!({ "type": "changed", "to": "*" }));
    host::panel_post(inbox::PAGE, &json!({ "type": "changed", "to": "*" }).to_string());
    Ok(list)
}

fn boards_answer(account_id: &str, folder: &str) -> Result<Value, String> {
    let a = account(account_id)?;
    Ok(json!({ "type": "boards", "account": account_id, "boards": boards_of(&a)?, "mentions": mentions(&a, folder) }))
}

fn links() -> Vec<Value> {
    let mut list: Vec<Value> = host::project_tabs().unwrap_or_default().into_iter().map(|t| json!({ "folder": t.dir, "name": t.name, "color": t.color })).collect();
    for f in inbox::linked() {
        if !list.iter().any(|p| p["folder"] == f.as_str()) {
            list.push(json!({ "folder": f, "name": inbox::name_of(&f), "color": null }));
        }
    }
    for p in &mut list {
        p["sources"] = json!(sources(&text(&p["folder"])));
    }
    list
}

fn post(message: Value) {
    host::panel_post("main", &message.to_string());
}

fn item_answer(message: &Value) -> Result<Value, String> {
    let (a, id) = (account(&text(&message["account"]))?, text(&message["id"]));
    let mut found = serde_json::to_value(item(&a, &id)?).map_err(|e| e.to_string())?;
    found["folder"] = json!(inbox::folder_of(&a.id, &text(&found["board"])));
    Ok(json!({ "type": "item", "item": found }))
}

fn shared(kind: &str, message: &Value) -> Option<Result<Value, String>> {
    let text = |k: &str| message[k].as_str().unwrap_or_default().to_string();
    Some(match kind {
        "item" => item_answer(message),
        "thumb" => account(&text("account")).and_then(|a| thumb(&a, &text("id"))).map(|url| json!({ "type": "thumb", "id": text("id"), "url": url })),
        "open" => account(&text("account")).and_then(|a| save(&a, &text("id"), false)).and_then(|(path, _)| host::open_file(&path)).map(|_| json!({ "type": "opened", "id": text("id") })),
        "links" => Ok(json!({ "type": "links", "projects": links() })),
        "resume" => match host::show_agent(&text("agent")) {
            Err(e) if !e.contains("waits a second") => Err(e),
            _ => Ok(json!({ "type": "resumed" })),
        },
        _ => return None,
    })
}

fn place(key: &str, message: &Value) -> Value {
    let place = &message["place"];
    let saved = place.to_string();
    host::state_set(key, (place.is_object() && saved.len() < 1_000).then_some(saved.as_str()));
    json!({ "type": "place" })
}

fn saved_json(key: &str, fallback: Value) -> Value {
    host::state_get(key).and_then(|s| serde_json::from_str::<Value>(&s).ok()).unwrap_or(fallback)
}

fn ids(message: &Value) -> Vec<String> {
    message["ids"].as_array().into_iter().flatten().map(text).collect()
}

fn page_answer(to: &str, kind: &str, message: &Value) -> Result<Value, String> {
    let text = |k: &str| message[k].as_str().unwrap_or_default().to_string();
    if let Some(found) = shared(kind, message) {
        return found.map(|mut v| {
            v["to"] = json!(to);
            v
        });
    }
    Ok(match kind {
        "ready" => json!({ "type": "init", "page": true, "accounts": accounts_view(), "events": inbox::view(), "place": saved_json("place:page", json!({})) }),
        "place" => place("place:page", message),
        "read" => {
            inbox::read(&ids(message), message["all"] == true, None, message["unread"] == true);
            json!({ "type": "read" })
        }
        "peers" => {
            let folder = inbox::folder_of(&text("account"), &text("board")).unwrap_or_default();
            let list = host::agents()?;
            json!({ "type": "peers", "agents": list.iter().filter(|a| a.agent.project == folder).map(|a| json!({ "id": a.agent.id, "name": a.agent.name, "status": a.status, "since": a.since })).collect::<Vec<_>>() })
        }
        "send" => {
            host::show_agent(&text("agent"))?;
            let found = item(&account(&text("account"))?, &text("id"))?;
            host::insert_prompt(&text("agent"), &monday::context(&found));
            json!({ "type": "sent", "id": found.id })
        }
        "boards" => boards_answer(&text("account"), &text("folder"))?,
        "sources" => {
            save_sources(&text("folder"), &message["sources"])?;
            json!({ "type": "links", "projects": links() })
        }
        "launch" => {
            let folder = inbox::folder_of(&text("account"), &text("board")).ok_or("No Squadron project follows this monday board.")?;
            launch(None, &folder, &folder, &account(&text("account"))?, &text("id"), &text("name"), &text("board"))?;
            json!({ "type": "launch", "id": text("id") })
        }
        _ => return Err(format!("Unknown request {kind}.")),
    })
    .map(|mut v| {
        v["to"] = json!(to);
        v
    })
}

fn settings_answer(message: &Value) -> Value {
    match message["type"].as_str().unwrap_or_default() {
        "boards" => {
            return boards_answer(&text(&message["account"]), &text(&message["folder"]))
                .unwrap_or_else(|e| json!({ "type": "error", "for": "boards", "account": message["account"], "message": e }));
        }
        "mentions" => {
            let folder = text(&message["folder"]);
            let mut all = BTreeMap::new();
            for a in host::accounts() {
                all.extend(mentions(&a, &folder));
            }
            return json!({ "type": "mentions", "folder": folder, "mentions": all });
        }
        "sources" => {
            if let Err(e) = save_sources(&text(&message["folder"]), &message["sources"]) {
                return json!({ "type": "error", "for": "sources", "message": e });
            }
        }
        "show" => {
            if let Err(e) = host::set_project_item_hidden("boards", &text(&message["folder"]), false) {
                return json!({ "type": "error", "for": "show", "message": e });
            }
        }
        "override" => inbox::set_override(&text(&message["folder"]), &text(&message["option"]), message["value"].as_bool()),
        "account" => {
            inbox::watch(&text(&message["id"]), message["on"] != false);
            host::set_timer(10);
        }
        _ => {}
    }
    inbox::publish();
    inbox::settings()
}

fn tick() {
    for e in inbox::poll() {
        host::log(&e);
    }
    inbox::publish();
    host::set_timer(inbox::every());
}

fn by(project: &str) -> String {
    host::state_get(&format!("by:{project}")).filter(|b| b == "group").unwrap_or_else(|| "status".into())
}

fn order(project: &str, by: &str) -> Value {
    saved_json(&format!("order:{project}:{by}"), json!([]))
}

fn answer(to: &str, kind: &str, agent: &Agent, message: &Value) -> Result<Value, String> {
    let text = |k: &str| message[k].as_str().unwrap_or_default().to_string();
    let project = agent.project.as_str();
    if let Some(found) = shared(kind, message) {
        return found.map(|mut v| {
            v["to"] = json!(to);
            v
        });
    }
    Ok(match kind {
        "ready" => {
            place_button();
            if let Some(p) = host::state_get("pending").and_then(|s| serde_json::from_str::<Value>(&s).ok()) {
                host::state_set("pending", None);
                if p["agent"] == agent.id.as_str()
                    && now().saturating_sub(p["at"].as_u64().unwrap_or(0)) < 20_000
                    && let Ok(found) = account(&monday::text(&p["account"])).and_then(|a| item(&a, &monday::text(&p["id"])))
                {
                    host::insert_prompt(&agent.id, &monday::context(&found));
                }
            }
            let by = by(project);
            json!({
                "type": "init",
                "project": project,
                "agent": agent.id,
                "events": inbox::view(),
                "accounts": accounts_view(),
                "sources": sources(project),
                "launched": launched(project),
                "view": host::state_get("view").unwrap_or_else(|| "list".into()),
                "rail": host::state_get("rail").as_deref() != Some("off"),
                "order": order(project, &by),
                "by": by,
                "filters": saved_json(&format!("filters:{project}"), json!({})),
                "place": saved_json(&format!("place:{project}"), json!({})),
            })
        }
        "read" => {
            inbox::read(&ids(message), message["all"] == true, Some(project), message["unread"] == true);
            json!({ "type": "read" })
        }
        "peers" => {
            let list = host::agents()?;
            json!({ "type": "peers", "agents": list.iter().filter(|a| a.agent.project == project && a.agent.id != agent.id).map(|a| json!({ "id": a.agent.id, "name": a.agent.name, "status": a.status, "since": a.since })).collect::<Vec<_>>() })
        }
        "send" => {
            let target = text("agent");
            host::state_set("pending", Some(&json!({ "agent": target, "account": text("account"), "id": text("id"), "at": now() }).to_string()));
            if let Err(e) = host::show_agent(&target) {
                host::state_set("pending", None);
                return Err(e);
            }
            json!({ "type": "sent", "id": text("id") })
        }
        "filters" => {
            let filters = &message["filters"];
            let saved = filters.to_string();
            host::state_set(&format!("filters:{project}"), (filters.is_object() && saved.len() < 20_000).then_some(saved.as_str()));
            json!({ "type": "filters" })
        }
        "place" => place(&format!("place:{project}"), message),
        "rail" => {
            let on = message["on"].as_bool().unwrap_or(true);
            host::state_set("rail", (!on).then_some("off"));
            json!({ "type": "rail", "on": on })
        }
        "order" => {
            let by = if text("by") == "group" { "group" } else { "status" };
            let order: Vec<String> = message["order"].as_array().into_iter().flatten().map(monday::text).filter(|s| !s.is_empty()).take(100).collect();
            let saved = serde_json::to_string(&order).map_err(|e| e.to_string())?;
            host::state_set(&format!("order:{project}:{by}"), (!order.is_empty()).then_some(saved.as_str()));
            json!({ "type": "order", "order": order })
        }
        "by" => {
            let by = if text("by") == "group" { "group" } else { "status" };
            host::state_set(&format!("by:{project}"), (by == "group").then_some("group"));
            json!({ "type": "by", "by": by, "order": order(project, by) })
        }
        "view" => {
            let view = if text("view") == "board" { "board" } else { "list" };
            host::state_set("view", Some(view));
            json!({ "type": "view", "view": view })
        }
        "agents" => json!({ "type": "agents", "launched": launched(project) }),
        "launch" => {
            launch(Some(&agent.id), project, &agent.dir, &account(&text("account"))?, &text("id"), &text("name"), &text("board"))?;
            json!({ "type": "launch", "id": text("id") })
        }
        "items" => {
            let mut found = serde_json::to_value(items(project)).map_err(|e| e.to_string())?;
            found["type"] = json!("items");
            found
        }
        "insert" => {
            let found = item(&account(&text("account"))?, &text("id"))?;
            host::insert_prompt(&agent.id, &monday::context(&found));
            json!({ "type": "inserted", "id": found.id })
        }
        "brief" => {
            let found = item(&account(&text("account"))?, &text("id"))?;
            let context = monday::context(&found);
            let (prompt, goal) = brief(&agent.dir, &context)?;
            let goal = if goal.is_empty() { String::new() } else { format!("\n\nDone when: {goal}") };
            host::insert_prompt(&agent.id, &format!("{prompt}{goal}\n\n{context}"));
            json!({ "type": "briefed", "id": found.id })
        }
        "boards" => boards_answer(&text("account"), &agent.dir)?,
        "sources" => json!({ "type": "sources", "sources": save_sources(project, &message["sources"])? }),
        _ => return Err(format!("Unknown request {kind}.")),
    })
    .map(|mut v| {
        v["to"] = json!(to);
        v
    })
}

fn search(project: &str, query: &str) -> Result<String, String> {
    let linked: Vec<String> = sources(project).into_iter().map(|s| s.account).collect();
    let all = host::accounts();
    if all.is_empty() {
        return Err("Add a monday account in Settings › Extensions › monday.com.".into());
    }
    let mut chosen: Vec<&Account> = all.iter().filter(|a| linked.contains(&a.id)).collect();
    if chosen.is_empty() {
        chosen = all.iter().collect();
    }
    let asks: Vec<Request> = chosen.iter().map(|a| request(&a.id, SEARCH, json!({ "query": query, "boards": null }))).collect();
    let mut out = Vec::new();
    for (a, answer) in chosen.iter().zip(host::fetch_many(&asks)) {
        out.push(format!("## {}", label_of(a)));
        match data_of(answer) {
            Ok(data) => {
                let results = data["search"]["items"]["results"].as_array().cloned().unwrap_or_default();
                if results.is_empty() {
                    out.push("No item.".into());
                }
                for r in results {
                    let live = &r["live_data"];
                    let values: Vec<&Value> = live["column_values"].as_array().into_iter().flatten().collect();
                    let status = values.iter().find(|v| v["type"] == "status").map(|v| monday::text(&v["text"])).unwrap_or_default();
                    let people = values.iter().find(|v| v["type"] == "people").map(|v| monday::text(&v["text"])).filter(|p| !p.is_empty()).unwrap_or_else(|| "nobody".into());
                    let name = if live.is_null() { monday::text(&r["indexed_data"]["name"]) } else { monday::text(&live["name"]) };
                    let status = if status.is_empty() { String::new() } else { format!("[{status}] ") };
                    out.push(format!("{} {status}{name} ({} · {}, {people})", monday::text(&r["id"]), monday::text(&live["board"]["name"]), monday::text(&live["group"]["title"])));
                }
            }
            Err(e) => out.push(format!("Error: {e}")),
        }
    }
    Ok(out.join("\n"))
}

impl Extension for Monday {
    fn on_event(name: String, agent: Option<Agent>, data: String) {
        let data: Value = serde_json::from_str(&data).unwrap_or_default();
        match name.as_str() {
            "started" => {
                place_button();
                inbox::publish();
                host::set_timer(10);
            }
            "timer" => tick(),
            "options.changed" => {
                inbox::publish();
                host::set_timer(inbox::every());
            }
            "settings.message" => host::settings_post(&settings_answer(&data["message"]).to_string()),
            "accounts.changed" => {
                for a in host::accounts() {
                    host::state_set(&format!("me:{}", a.id), None);
                }
                post(json!({ "type": "changed", "to": "*" }));
                host::panel_post(inbox::PAGE, &json!({ "type": "changed", "to": "*" }).to_string());
                host::set_timer(10);
            }
            "new-agent.regenerate" => {
                let chosen: Vec<String> = data["choices"].as_array().into_iter().flatten().map(monday::text).collect();
                prepare(&monday::text(&data["draft"]), &chosen);
            }
            "new-agent.started" => {
                let id = monday::text(&data["draft"]);
                let (Some(d), Some(agent)) = (draft(&id), agent) else { return };
                let mut list = launches(&d.project);
                list.entry(format!("{}:{}", d.account, d.id)).or_default().push(monday::Launch { id: agent.id.clone(), name: agent.name.clone(), at: now() });
                keep_launches(&d.project, &list);
                host::state_set(&format!("draft:{id}"), None);
                post(json!({ "type": "launched", "to": "*", "project": d.project, "id": d.id, "agent": agent.name, "launched": launched(&d.project) }));
            }
            "new-agent.closed" => host::state_set(&format!("draft:{}", monday::text(&data["draft"])), None),
            "panel.message" => {
                let message = &data["message"];
                let (to, kind) = (monday::text(&message["to"]), monday::text(&message["type"]));
                let failed = |error: String| json!({ "type": "error", "to": to, "for": kind, "account": message["account"], "id": message["id"], "message": error });
                if data["panel"] == inbox::PAGE {
                    let reply = page_answer(&to, &kind, message).unwrap_or_else(failed);
                    host::panel_post(inbox::PAGE, &reply.to_string());
                    return;
                }
                let Some(agent) = agent else { return };
                post(answer(&to, &kind, &agent, message).unwrap_or_else(failed));
            }
            _ => {}
        }
    }

    fn check_account(account: Account) -> Result<String, String> {
        check(&account)
    }

    fn call_tool(name: String, input: String, agent: Option<Agent>) -> Result<String, String> {
        let input: Value = serde_json::from_str(&input).unwrap_or_default();
        let project = agent.map(|a| a.project).unwrap_or_default();
        match name.as_str() {
            "item" => Ok(monday::context(&find_item(&project, &monday::text(&input["item"]))?.1)),
            "file" => {
                let (account, found) = find_item(&project, &monday::text(&input["item"]))?;
                let id = monday::text(&input["id"]);
                let file = found.files.iter().find(|f| f.id == id).ok_or_else(|| format!("The item {} has no file {id}.", found.id))?;
                let (path, _) = save(&account, &file.id, true)?;
                let mime = monday::mime(&file.ext);
                let readable = mime != "application/octet-stream";
                let shown = readable && host::tool_file(&path).is_ok();
                Ok(format!(
                    "{} saved to {path}.{}",
                    file.name,
                    if shown {
                        " It is attached below."
                    } else if readable {
                        " Read that file to see it."
                    } else {
                        ""
                    }
                ))
            }
            "boards" => {
                if sources(&project).is_empty() {
                    return Err("No monday board is linked to this Squadron project yet: open the monday panel next to an agent and choose them.".into());
                }
                let found = items(&project);
                let mut out: Vec<String> = found.boards.items.iter().map(monday::line).collect();
                if out.is_empty() {
                    out.push("No item.".into());
                }
                if found.boards.capped > 0 {
                    out.push(format!("Only the {} most recently updated items of each board are listed.", found.boards.capped));
                }
                out.extend(found.errors.iter().map(|e| format!("Error: {e}")));
                Ok(out.join("\n"))
            }
            "search" => {
                let query = monday::text(&input["query"]);
                if query.trim().is_empty() {
                    return Err("Give the words to search for.".into());
                }
                search(&project, query.trim())
            }
            _ => Err(format!("Unknown tool {name}.")),
        }
    }
}

squadron_extension!(Monday);
