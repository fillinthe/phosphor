//! Your phosphorfx.com account (optional in the Mac app, required in the browser): projects and your layouts are
//! kept in it. Free accounts keep a few projects; Pro buys space.
//! One client for the Mac app and the browser (ehttp). Browser: same origin, the HttpOnly session cookie travels
//! with every request. Mac app: a bearer token from a "desktop" sign-in, kept in Phosphor's settings folder.
//! Server: the account service. Replies arrive on a channel; `poll` once per frame applies them.

use eframe::egui;
use serde::Deserialize;
use std::sync::mpsc::{Receiver, Sender, channel};

/// The server refuses bigger projects; said before a long upload.
const MAX_PROJECT_BYTES: usize = 20 << 20;
/// Documents kept in step with the account (entries in the server's "layouts" list, found by name): your
/// layouts, and your named saves (looks, venues, Control Surfaces, mappings…).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocKind {
    Layouts,
    Saves,
}

impl DocKind {
    const ALL: [DocKind; 2] = [DocKind::Layouts, DocKind::Saves];

    fn name(self) -> &'static str {
        match self {
            DocKind::Layouts => "Phosphor layouts",
            DocKind::Saves => "Phosphor saves",
        }
    }
}

/// One synced document's state.
#[derive(Default)]
struct SyncedDoc {
    /// Its account entry, once looked up (Some(None) = none saved yet).
    id: Option<Option<String>>,
    /// Last text uploaded or downloaded, so unchanged text isn't sent again.
    sent: String,
    /// The account's copy is on its way: don't upload over it before it arrives.
    waiting: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Entitlements {
    #[serde(default)]
    pub plan: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct User {
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub role: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct ProjectInfo {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub size: i64,
    #[serde(default)]
    pub updated: i64,
}

#[derive(Deserialize, Default)]
struct AuthReply {
    #[serde(default)]
    user: Option<User>,
    #[serde(default)]
    entitlements: Option<Entitlements>,
    #[serde(default)]
    token: Option<String>,
    #[serde(default)]
    error: Option<String>,
    #[serde(default, rename = "twoFactor")]
    two_factor: bool,
}

#[derive(Deserialize, Default)]
struct Doc {
    #[serde(default)]
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    data: String,
    #[serde(default)]
    error: Option<String>,
}

enum Reply {
    Auth(AuthReply),
    SignedOut,
    Expired,
    Projects(Vec<ProjectInfo>),
    Storage(u64, u64),
    Saved(String, String),
    Opened(String, String, String),
    Deleted,
    /// The synced entries in the account: (name, id).
    DocsFound(Vec<(String, String)>),
    DocText(DocKind, String),
    DocSaved(DocKind, String),
    Error(String),
    /// "Sign in with your browser" was started: the code to show and what to ask with.
    BrowserStarted(BrowserSignIn),
    /// Not allowed in the browser yet.
    BrowserWaiting,
    /// It ended without a sign-in (expired, refused, the server restarted): what to say.
    BrowserEnded(String),
}

/// A sign-in waiting to be allowed in the browser ("Sign in with your browser": passkeys, email-link accounts).
pub struct BrowserSignIn {
    /// The secret asked with (never shown).
    id: String,
    /// The short code to type into the browser page.
    pub code: String,
    /// The server's page for it (opened as given).
    url: String,
    /// Seconds it stays good for, then (egui time) when it ends and when to ask next.
    expires: f64,
    until: f64,
    next: f64,
    asking: bool,
}

/// Seconds between asks while a browser sign-in waits.
const BROWSER_ASK_EVERY: f64 = 2.0;

#[derive(Deserialize, Default)]
struct BrowserStart {
    #[serde(default)]
    id: String,
    #[serde(default)]
    code: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    expires: f64,
    #[serde(default)]
    error: Option<String>,
}

fn browser_started(status: u16, text: &str) -> Reply {
    let b: BrowserStart = serde_json::from_str(text).unwrap_or_default();
    if status >= 400 || b.id.is_empty() || b.code.is_empty() || !b.url.starts_with("https://") {
        return Reply::BrowserEnded(b.error.unwrap_or_else(|| format!("Couldn't start the browser sign-in ({status}). Try again.")));
    }
    let expires = if b.expires > 0.0 { b.expires } else { 600.0 };
    Reply::BrowserStarted(BrowserSignIn { id: b.id, code: b.code, url: b.url, expires, until: 0.0, next: 0.0, asking: false })
}

/// What an ask said: 202 = still waiting, 200 = signed in (the same reply as a password sign-in; the token is
/// handed out once), anything else = over (a wrong code, cancelled, expired, or the server restarted and forgot it).
fn browser_asked(status: u16, text: &str) -> Reply {
    match status {
        202 => Reply::BrowserWaiting,
        200 => {
            let a: AuthReply = serde_json::from_str(text).unwrap_or_default();
            if a.token.is_some() && a.error.is_none() { Reply::Auth(a) } else { Reply::BrowserEnded("The browser sign-in didn't finish: try again.".into()) }
        }
        _ => {
            let a: AuthReply = serde_json::from_str(text).unwrap_or_default();
            Reply::BrowserEnded(a.error.unwrap_or_else(|| "The browser sign-in expired or was cancelled: try again.".into()))
        }
    }
}

/// What the app should do after `poll`.
pub enum Event {
    /// A project came back from the account: (id, name, project JSON).
    Opened(String, String, String),
    /// Saved: (id, name).
    Saved(String, String),
    /// Your layouts as stored in the account (RON text from `app::layout`).
    Layouts(String),
    /// Your named saves as stored in the account (`presets::export_all` JSON).
    Saves(String),
}

pub struct Account {
    pub base: String,
    pub user: Option<User>,
    pub ent: Entitlements,
    pub projects: Vec<ProjectInfo>,
    /// (bytes used, bytes allowed)
    pub storage: Option<(u64, u64)>,
    pub error: String,
    /// The error the app has already said in its status note (`fresh_error`).
    told: String,
    pub busy: u32,
    pub checked: bool,
    /// The last sign-in needs the authenticator code.
    pub need_code: bool,
    started: bool,
    /// Layouts and named saves, in `DocKind` order.
    docs: [SyncedDoc; 2],
    token: String,
    /// "Sign in with your browser" under way.
    pub browser: Option<BrowserSignIn>,
    tx: Sender<Reply>,
    rx: Receiver<Reply>,
}

impl Default for Account {
    fn default() -> Self {
        let (tx, rx) = channel();
        #[cfg(target_arch = "wasm32")]
        let base = web_sys::window().and_then(|w| w.location().origin().ok()).unwrap_or_default();
        #[cfg(not(target_arch = "wasm32"))]
        let base = std::env::var("PHOSPHOR_CLOUD_URL").unwrap_or_else(|_| "https://phosphorfx.com".into());
        let mut a = Self { base, user: None, ent: Entitlements::default(), projects: Vec::new(), storage: None, error: String::new(), told: String::new(), busy: 0, checked: false, need_code: false, started: false, docs: Default::default(), token: String::new(), browser: None, tx, rx };
        a.token = load_token();
        a
    }
}

impl Account {
    pub fn web() -> bool {
        cfg!(target_arch = "wasm32")
    }

    pub fn signed_in(&self) -> bool {
        self.user.is_some()
    }

    /// Pro (or an admin): more space in the account.
    pub fn pro(&self) -> bool {
        self.ent.plan == "pro" || self.user.as_ref().is_some_and(|u| u.role.contains("admin"))
    }

    /// Finds the synced entries and downloads them (arrive as `Event::Layouts` / `Event::Saves`).
    fn fetch_docs(&mut self, ctx: &egui::Context) {
        self.request(ctx, "GET", "/api/layouts", None, |status, text| {
            let v: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
            if status >= 400 {
                return Reply::Error(error_of(status, &v));
            }
            let docs: Vec<ProjectInfo> = serde_json::from_value(v.get("layouts").cloned().unwrap_or_default()).unwrap_or_default();
            Reply::DocsFound(docs.into_iter().map(|d| (d.name, d.id)).collect())
        });
    }

    /// Uploads a synced document if it changed since the last upload (call when it may have; cheap otherwise).
    pub fn push_doc(&mut self, ctx: &egui::Context, kind: DocKind, text: &str) {
        let d = &mut self.docs[kind as usize];
        let Some(entry) = d.id.clone() else { return }; // not looked up yet (or signed out)
        if self.user.is_none() || d.waiting || text == d.sent {
            return;
        }
        d.sent = text.to_string();
        let body = serde_json::json!({"name": kind.name(), "data": serde_json::to_string(text).unwrap_or_default()});
        let (method, path) = match entry {
            Some(id) => ("PUT", format!("/api/layouts/{id}")),
            None => {
                d.id = None; // no second POST (duplicate entry) until this one answers
                ("POST", "/api/layouts".to_string())
            }
        };
        self.request(ctx, method, &path, Some(body), move |status, text| match doc_of(status, text) {
            Ok(d) => Reply::DocSaved(kind, d.id),
            Err(e) => Reply::Error(e),
        });
    }

    /// Uploads your layouts if they changed (see `push_doc`).
    pub fn push_layouts(&mut self, ctx: &egui::Context, text: &str) {
        self.push_doc(ctx, DocKind::Layouts, text);
    }

    /// Where a problem report's line goes (this account server), with the sign-in token when signed in (the
    /// dashboard then shows whose report it is); signed out = anonymous.
    pub fn reporter(&self) -> crate::crash_report::Reporter {
        crate::crash_report::Reporter { api: self.base.clone(), token: (!self.token.is_empty()).then(|| self.token.clone()) }
    }

    fn request(&mut self, ctx: &egui::Context, method: &str, path: &str, body: Option<serde_json::Value>, on: impl 'static + Send + FnOnce(u16, &str) -> Reply) {
        let url = format!("{}{}", self.base, path);
        let mut req = match body {
            Some(b) => ehttp::Request::post(url, serde_json::to_vec(&b).unwrap_or_default()),
            None => ehttp::Request::get(url),
        };
        req.method = method.to_string();
        req.headers.insert("Content-Type", "application/json");
        if !self.token.is_empty() {
            req.headers.insert("Authorization", format!("Bearer {}", self.token));
        }
        #[cfg(target_arch = "wasm32")]
        {
            req.mode = ehttp::Mode::SameOrigin;
        }
        self.busy += 1;
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        let auth = path.starts_with("/api/auth/");
        ehttp::fetch(req, move |r| {
            let reply = match r {
                Ok(resp) if resp.status == 401 && !auth => Reply::Expired,
                Ok(resp) => on(resp.status, resp.text().unwrap_or("")),
                Err(e) => Reply::Error(format!("Can't reach phosphorfx.com right now ({e}). Your project is still open here.")),
            };
            let _ = tx.send(reply);
            ctx.request_repaint();
        });
    }

    fn auth_reply(status: u16, text: &str) -> Reply {
        let mut a: AuthReply = serde_json::from_str(text).unwrap_or_default();
        if status >= 400 && a.error.is_none() {
            a.error = Some(format!("Request failed ({status})"));
        }
        Reply::Auth(a)
    }

    /// Who is signed in (browser: the session cookie; Mac: the stored token). Call once at start.
    pub fn check_session(&mut self, ctx: &egui::Context) {
        if !Self::web() && self.token.is_empty() {
            self.checked = true;
            return;
        }
        self.request(ctx, "GET", "/api/auth/me", None, Self::auth_reply);
    }

    pub fn sign_in(&mut self, ctx: &egui::Context, email: &str, password: &str, code: &str) {
        let client = if Self::web() { "web" } else { "desktop" };
        let body = serde_json::json!({"email": email.trim(), "password": password, "code": code.trim(), "client": client, "label": "Phosphor"});
        self.request(ctx, "POST", "/api/auth/login", Some(body), Self::auth_reply);
    }

    /// Starts "Sign in with your browser": the server gives a short code, the browser opens on its page (sign in
    /// there any way: passkey, email link, password; then Allow) and `tick` asks until it's allowed.
    pub fn sign_in_with_browser(&mut self, ctx: &egui::Context) {
        self.browser = None;
        self.error.clear();
        #[cfg(not(target_arch = "wasm32"))]
        let label: String = crate::control::discovery::computer_name().chars().take(80).collect();
        #[cfg(target_arch = "wasm32")]
        let label = String::new();
        let body = serde_json::json!({"label": label, "app": "Phosphor"});
        self.request(ctx, "POST", "/api/auth/device/start", Some(body), browser_started);
    }

    pub fn cancel_browser_sign_in(&mut self) {
        self.browser = None;
    }

    /// Asks whether the browser sign-in was allowed, every couple of seconds while one waits.
    fn ask_browser(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        let Some(b) = &mut self.browser else { return };
        if now >= b.until {
            self.browser = None;
            self.error = "The browser sign-in ran out of time. Try again.".into();
            return;
        }
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(BROWSER_ASK_EVERY));
        if b.asking || now < b.next {
            return;
        }
        b.asking = true;
        b.next = now + BROWSER_ASK_EVERY;
        let body = serde_json::json!({"id": b.id});
        self.request(ctx, "POST", "/api/auth/device/poll", Some(body), browser_asked);
    }

    pub fn sign_out(&mut self, ctx: &egui::Context) {
        self.request(ctx, "POST", "/api/auth/logout", Some(serde_json::json!({})), |_, _| Reply::SignedOut);
    }

    pub fn refresh(&mut self, ctx: &egui::Context) {
        self.request(ctx, "GET", "/api/projects", None, |status, text| {
            let v: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
            if status >= 400 {
                return Reply::Error(error_of(status, &v));
            }
            Reply::Projects(serde_json::from_value(v.get("projects").cloned().unwrap_or_default()).unwrap_or_default())
        });
        self.request(ctx, "GET", "/api/account/storage", None, |status, text| {
            let v: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
            let n = |k: &str| v.get(k).and_then(serde_json::Value::as_u64).unwrap_or(0);
            if status < 400 { Reply::Storage(n("usedBytes"), n("maxBytes")) } else { Reply::Error(error_of(status, &v)) }
        });
    }

    /// An error that hasn't been said yet (a save from the File menu has no Account panel open to show it).
    pub fn fresh_error(&mut self) -> Option<String> {
        if self.error == self.told {
            return None;
        }
        self.told = self.error.clone();
        (!self.told.is_empty()).then(|| self.told.clone())
    }

    /// Saves `json` as a new project (`id` empty) or over an existing one.
    pub fn save(&mut self, ctx: &egui::Context, id: &str, name: &str, json: &str) {
        if json.len() > MAX_PROJECT_BYTES {
            self.error = format!("This project is {:.1} MB; projects in your account can be at most {} MB.", json.len() as f64 / 1_048_576.0, MAX_PROJECT_BYTES >> 20);
            return;
        }
        let body = serde_json::json!({"name": name, "data": json});
        let (method, path) = if id.is_empty() { ("POST", "/api/projects".to_string()) } else { ("PUT", format!("/api/projects/{id}")) };
        self.request(ctx, method, &path, Some(body), |status, text| match doc_of(status, text) {
            Ok(d) => Reply::Saved(d.id, d.name),
            Err(e) => Reply::Error(e),
        });
    }

    pub fn open(&mut self, ctx: &egui::Context, id: &str) {
        self.request(ctx, "GET", &format!("/api/projects/{id}"), None, |status, text| match doc_of(status, text) {
            Ok(d) => Reply::Opened(d.id, d.name, d.data),
            Err(e) => Reply::Error(e),
        });
    }

    pub fn delete(&mut self, ctx: &egui::Context, id: &str) {
        self.request(ctx, "DELETE", &format!("/api/projects/{id}"), None, |status, text| {
            if status < 400 { Reply::Deleted } else { Reply::Error(error_of(status, &serde_json::from_str(text).unwrap_or_default())) }
        });
    }

    /// Once per frame: checks the session the first time, then applies replies.
    pub fn tick(&mut self, ctx: &egui::Context) -> Vec<Event> {
        if !self.started {
            self.started = true;
            self.check_session(ctx);
        }
        self.ask_browser(ctx);
        self.poll(ctx)
    }

    /// Applies replies; returns what the app has to act on. Cheap when nothing arrived.
    pub fn poll(&mut self, ctx: &egui::Context) -> Vec<Event> {
        let mut out = Vec::new();
        let replies: Vec<Reply> = self.rx.try_iter().collect();
        for r in replies {
            self.busy = self.busy.saturating_sub(1);
            match r {
                Reply::BrowserStarted(mut b) => {
                    let now = ctx.input(|i| i.time);
                    b.until = now + b.expires;
                    b.next = now + BROWSER_ASK_EVERY;
                    ctx.open_url(egui::OpenUrl::new_tab(&b.url));
                    self.browser = Some(b);
                }
                Reply::BrowserWaiting => {
                    if let Some(b) = &mut self.browser {
                        b.asking = false;
                    }
                }
                Reply::BrowserEnded(e) => {
                    self.browser = None;
                    self.error = e;
                }
                Reply::Auth(a) => {
                    self.browser = None;
                    self.checked = true;
                    self.need_code = a.two_factor;
                    if let Some(e) = a.error {
                        crate::support::set_supporter(false);
                        if self.user.take().is_some() || !self.token.is_empty() {
                            self.token.clear();
                            store_token(&self.token);
                        }
                        self.error = e;
                    } else {
                        self.user = a.user;
                        self.ent = a.entitlements.unwrap_or_default();
                        crate::support::set_supporter(self.ent.plan == "pro");
                        if let Some(t) = a.token {
                            self.token = t;
                            store_token(&self.token);
                        }
                        self.error.clear();
                        self.refresh(ctx);
                        self.fetch_docs(ctx);
                    }
                }
                Reply::SignedOut | Reply::Expired => {
                    let expired = matches!(r, Reply::Expired) && self.user.is_some();
                    self.user = None;
                    crate::support::set_supporter(false);
                    self.projects.clear();
                    self.storage = None;
                    self.docs = Default::default();
                    self.token.clear();
                    store_token(&self.token);
                    if expired {
                        self.error = "You were signed out. Sign in again to use your account.".into();
                    }
                }
                Reply::Projects(p) => self.projects = p,
                Reply::Storage(used, max) => self.storage = Some((used, max)),
                Reply::Saved(id, name) => {
                    self.error.clear();
                    self.refresh(ctx);
                    out.push(Event::Saved(id, name));
                }
                Reply::Opened(id, name, json) => out.push(Event::Opened(id, name, json)),
                Reply::Deleted => self.refresh(ctx),
                Reply::DocsFound(found) => {
                    for kind in DocKind::ALL {
                        let id = found.iter().find(|(name, _)| name == kind.name()).map(|(_, id)| id.clone());
                        if let Some(id) = &id {
                            self.docs[kind as usize].waiting = true;
                            self.request(ctx, "GET", &format!("/api/layouts/{id}"), None, move |status, text| match doc_of(status, text) {
                                Ok(d) => Reply::DocText(kind, serde_json::from_str::<String>(&d.data).unwrap_or_default()),
                                Err(e) => Reply::Error(e),
                            });
                        }
                        self.docs[kind as usize].id = Some(id);
                    }
                }
                Reply::DocText(kind, text) => {
                    let d = &mut self.docs[kind as usize];
                    d.waiting = false;
                    d.sent = text.clone();
                    out.push(match kind {
                        DocKind::Layouts => Event::Layouts(text),
                        DocKind::Saves => Event::Saves(text),
                    });
                }
                Reply::DocSaved(kind, id) => self.docs[kind as usize].id = Some(Some(id)),
                Reply::Error(e) => {
                    // (An ask that couldn't reach the server is asked again; starting one that couldn't isn't.)
                    if let Some(b) = &mut self.browser {
                        b.asking = false;
                    }
                    self.checked = true;
                    self.error = e;
                }
            }
        }
        out
    }

    pub fn open_web(&self, ctx: &egui::Context, path: &str) {
        ctx.open_url(egui::OpenUrl::new_tab(format!("{}{}", self.base, path)));
    }
}

fn error_of(status: u16, v: &serde_json::Value) -> String {
    let e = v.get("error").and_then(serde_json::Value::as_str).unwrap_or_default();
    let mut c = e.chars();
    match c.next() {
        Some(first) => first.to_uppercase().collect::<String>() + c.as_str(),
        None => format!("Request failed ({status})"),
    }
}

fn doc_of(status: u16, text: &str) -> Result<Doc, String> {
    let d: Doc = serde_json::from_str(text).unwrap_or_default();
    if status >= 400 {
        return Err(error_of(status, &serde_json::json!({ "error": d.error })));
    }
    Ok(d)
}

#[cfg(not(target_arch = "wasm32"))]
fn token_path() -> Option<std::path::PathBuf> {
    crate::show::storage_dir().map(|d| d.join("account.token"))
}

fn load_token() -> String {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(p) = token_path() {
        return std::fs::read_to_string(p).unwrap_or_default().trim().to_string();
    }
    String::new()
}

fn store_token(token: &str) {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(p) = token_path() {
        if token.is_empty() {
            let _ = std::fs::remove_file(&p);
        } else if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
            let _ = std::fs::write(&p, token);
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600));
            }
        }
    }
    #[cfg(target_arch = "wasm32")]
    let _ = token;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_browser_sign_in_reads_what_the_server_says() {
        let Reply::BrowserStarted(b) = browser_started(200, r#"{"code":"ABCD-EFGH","expires":600,"id":"secret","url":"https://x/api/auth/device?code=ABCD-EFGH"}"#) else { panic!("not started") };
        assert_eq!((b.code.as_str(), b.id.as_str(), b.expires), ("ABCD-EFGH", "secret", 600.0));
        assert!(matches!(browser_started(429, r#"{"error":"too many tries"}"#), Reply::BrowserEnded(e) if e == "too many tries"));
        assert!(matches!(browser_started(200, "{}"), Reply::BrowserEnded(_)));
        assert!(matches!(browser_started(200, r#"{"code":"ABCD-EFGH","id":"s","url":"file:///x"}"#), Reply::BrowserEnded(_)), "only a web page is opened");
        assert!(matches!(browser_asked(200, "{}"), Reply::BrowserEnded(_)));
        assert!(matches!(browser_asked(403, r#"{"error":"this account can't sign in"}"#), Reply::BrowserEnded(e) if e.contains("can't sign in")));
        assert!(matches!(browser_asked(202, r#"{"pending":true}"#), Reply::BrowserWaiting));
        assert!(matches!(browser_asked(410, r#"{"error":"the browser sign-in expired or was cancelled: try again"}"#), Reply::BrowserEnded(e) if e.contains("expired")));
        let signed_in = r#"{"user":{"email":"a@b.c","role":"user"},"token":"t"}"#;
        assert!(matches!(browser_asked(200, signed_in), Reply::Auth(a) if a.token.as_deref() == Some("t")));
    }

    fn pump(a: &mut Account, ctx: &egui::Context, until: impl Fn(&Account) -> bool) -> Vec<Event> {
        let mut events = Vec::new();
        let deadline = web_time::Instant::now() + std::time::Duration::from_secs(10);
        while web_time::Instant::now() < deadline {
            events.extend(a.poll(ctx));
            if a.busy == 0 && until(a) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        events
    }

    /// Against a running phosphor-api (PHOSPHOR_CLOUD_URL, PHOSPHOR_TEST_EMAIL / _PASSWORD of a Pro account):
    /// sign in, save, list, open, delete, sign out. Run with PHOSPHOR_PROFILE=test so the token stays out of your settings.
    #[test]
    #[ignore]
    fn save_open_delete_round_trip() {
        let (Ok(email), Ok(password)) = (std::env::var("PHOSPHOR_TEST_EMAIL"), std::env::var("PHOSPHOR_TEST_PASSWORD")) else { return };
        let ctx = egui::Context::default();
        let mut a = Account { token: String::new(), ..Default::default() };
        a.sign_in(&ctx, &email, &password, "");
        pump(&mut a, &ctx, |a| a.user.is_some() || !a.error.is_empty());
        assert!(a.user.is_some(), "sign in: {}", a.error);
        let json = phosphor_engine::Composition::starter().to_json();
        a.save(&ctx, "", "Round trip", &json);
        let ev = pump(&mut a, &ctx, |a| a.projects.iter().any(|p| p.name == "Round trip"));
        let id = ev.iter().find_map(|e| if let Event::Saved(id, _) = e { Some(id.clone()) } else { None }).expect("saved");
        a.open(&ctx, &id);
        let ev = pump(&mut a, &ctx, |_| true);
        let back = ev.iter().find_map(|e| if let Event::Opened(_, _, j) = e { Some(j.clone()) } else { None }).expect("opened");
        assert_eq!(phosphor_engine::Composition::from_json(&back).unwrap(), phosphor_engine::Composition::from_json(&json).unwrap());
        a.delete(&ctx, &id);
        pump(&mut a, &ctx, |a| !a.projects.iter().any(|p| p.id == id));
        assert!(!a.projects.iter().any(|p| p.id == id), "deleted");
        a.sign_out(&ctx);
        pump(&mut a, &ctx, |a| a.user.is_none());
        assert!(a.user.is_none());
    }

    /// Layouts saved from one computer arrive on another after signing in (live server, as above).
    #[test]
    #[ignore]
    fn layouts_follow_the_account() {
        let (Ok(email), Ok(password)) = (std::env::var("PHOSPHOR_TEST_EMAIL"), std::env::var("PHOSPHOR_TEST_PASSWORD")) else { return };
        let ctx = egui::Context::default();
        let text = format!("(test: {})", web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).unwrap().as_millis());
        let mut first = Account { token: String::new(), ..Default::default() };
        first.sign_in(&ctx, &email, &password, "");
        pump(&mut first, &ctx, |a| a.docs[0].id.is_some() && !a.docs[0].waiting);
        first.push_layouts(&ctx, &text);
        pump(&mut first, &ctx, |a| matches!(a.docs[0].id, Some(Some(_))));
        let mut second = Account { token: String::new(), ..Default::default() };
        second.sign_in(&ctx, &email, &password, "");
        let ev = pump(&mut second, &ctx, |a| a.docs[0].id.is_some() && !a.docs[0].waiting);
        let got = ev.iter().find_map(|e| if let Event::Layouts(t) = e { Some(t.clone()) } else { None });
        assert_eq!(got.as_deref(), Some(text.as_str()));
        // unchanged text isn't uploaded again
        let busy = second.busy;
        second.push_layouts(&ctx, &text);
        assert_eq!(second.busy, busy);
    }
}
