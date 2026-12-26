// //// Neoffice — added file (no upstream equivalent on 14.10, when it was written): the bridge between the editor and the
// page that frames it. Upstream added its own `host.rs` in v0.7.0 (#237), a subset of this one: the same messages and
// `?author=`, without `gridcraft:saved`, the same-origin check when the bridge starts, `host_owns_documents` and the
// tests off wasm. At the v0.10.0 merge this file replaced upstream's whole; at a later merge, carry upstream's changes
// to its file over here by hand.

//! The `postMessage` bridge to a same-origin parent page (`?host=parent`), for pages that embed
//! GridCraft in an `<iframe>` (the Drive of the Suite, NeoDesk's window). It speaks the contract
//! upstream's own bridge uses (GridCraft since v0.7.0, and PdfCraft), so one host page drives every
//! Craft editor. Messages are plain objects with a `type`:
//!
//! - `gridcraft:ready` (to the parent): `{ version }`, the app is listening; send a file now.
//! - `gridcraft:open` (from the parent): `{ name, bytes, id? }`, `bytes` an `ArrayBuffer` or
//!   `Uint8Array`. It opens like a workbook picked with File › Open or dropped on the window.
//!   Neoffice's addition: `id`, the page's own name for the file (the Drive's file id), which Nora's
//!   pane tells Nora with each message about that workbook; a page that sends none changes nothing.
//!   Neoffice's addition: `readOnly` (`true`), the person may only read this file, so the workbook refuses every change;
//!   reading, finding, copying, zooming and exporting stay (`Services::host_view_only`). Absent: it can be changed.
//! - `gridcraft:save` (to the parent): `{ name, bytes, saveAs, export }` (`bytes` a transferred `ArrayBuffer`) for
//!   every file GridCraft would otherwise download: Save and Save As (an .xlsx workbook) and the exports
//!   (PDF, CSV, web page). The parent stores it, or offers it, by the file's extension. `export` (upstream's
//!   field since v0.20.0) is `true` for every file that is not the workbook: the parent keeps it apart and never
//!   lets it replace the workbook; `saveAs` is always `false` (the bridge does not tell Save from Save As).
//! - `gridcraft:saved` (from the parent): `{ name, ok, error }`. Neoffice's addition: how storing
//!   `name` went. `ok: false` marks the workbook unsaved again and says why in the message bar. A
//!   parent that never answers leaves the workbook saved once the file has been handed over, as
//!   upstream's bridge does.
//! - `gridcraft:dirty` (to the parent): `{ dirty }` whenever unsaved changes appear or go away.
//! - `gridcraft:failed` (to the parent): `{ error }` when the app couldn't start.
//! - `gridcraft:openFailed` (to the parent): `{ name, error }`. Neoffice's addition: the file the parent sent is not a
//!   workbook the editor can read, with the reason (`Services::host_open_failed`). The parent says so instead of leaving
//!   the blank workbook and its alert on its page. Not sent for a file that asks for its password, nor when that dialog
//!   is later cancelled.
//!
//! The bridge exists only when the page asks for it with `?host=parent` and a page of its own
//! origin frames it; otherwise the editor behaves as it always did. Only that parent is heard or
//! answered. In host mode the page starts with an empty workbook instead of a sample (the parent
//! sends the file to edit), and `?author=<name>` is the name that signs new notes and comments. The
//! page's workbook stays the only one: Data › Get Data asks the browser for a file of its own
//! (`pick_import`) and imports it into that workbook, in a new sheet.
//!
//! What decides things (which files count as saved, what a refusal does, what the message says) is
//! plain Rust at the top of this file and is tested off wasm; the part that talks to the browser is
//! `Bridge` (module `wire`), below it.

use std::sync::Arc;

use gridcraft_ui_egui::{Notice, NoticeKind, SheetApp};

/// Saving one of these hands the whole workbook to the parent, which stores it: the workbook
/// counts as saved under that name, as it would after Save on the desktop.
const WORKBOOK_EXTS: &[&str] = &["xlsx"];

/// The longest user name taken from `?author=`.
const MAX_AUTHOR_CHARS: usize = 200;

/// The longest file name and the longest reason the message bar shows.
const MAX_NAME_CHARS: usize = 120;
const MAX_REASON_CHARS: usize = 300;

/// Workbooks handed over and not yet answered that are remembered; the oldest are forgotten beyond.
const MAX_AWAITING: usize = 32;

/// Which workbook is which file of the page: the page names its file with `gridcraft:open` (`id`), and
/// Nora's pane tells Nora that id with each message about the workbook (`nora_pane::name_file`). The id
/// waits for its workbook: the file opens in the frame after the message, or once the person has typed
/// its password. The workbook is known by its title, the file's name (`file.open`): a workbook made
/// meanwhile, or the page's file that could not be opened, never takes the id.
#[derive(Default)]
struct Naming {
    /// The page's last file (its name, and its id or `None` when the page named none) while it is not open.
    pending: Option<(String, Option<String>)>,
    /// The workbooks open after the last frame.
    known: Vec<u64>,
}

impl Naming {
    /// The editor is up: the workbooks it has are none of the page's files.
    fn start(&mut self, app: &SheetApp) {
        self.known = uids(app);
    }

    /// After a frame: `sent` are the files the page sent since the last one, (name, id) (its last file is
    /// the one that counts). A workbook that was not open before and bears that file's name is the page's file.
    fn settle(&mut self, app: &mut SheetApp, sent: Vec<(String, Option<String>)>) {
        if let Some(last) = sent.into_iter().last() {
            self.pending = Some(last);
        }
        let now = uids(app);
        let opened = self.pending.as_ref().and_then(|(name, _)| {
            app.session.documents().iter().rev().find(|doc| !self.known.contains(&doc.uid) && is_the_file(&doc.title, name)).map(|doc| doc.uid)
        });
        if let Some(uid) = opened {
            let id = self.pending.take().and_then(|(_, id)| id);
            gridcraft_ui_egui::nora_pane::name_file(app, uid, id.as_deref());
        }
        self.known = now;
    }
}

/// Whether a workbook titled `title` is the file `name` opened: `file.open` titles it with the file's name,
/// and an imported one (`.ods`, `.xls`, `.xlsb`) `<stem> (imported).xlsx`, which the editor of a page makes
/// `<stem>.xlsx` (`hosted.rs`).
fn is_the_file(title: &str, name: &str) -> bool {
    let file = file_name(name);
    let stem = std::path::Path::new(&file).file_stem().and_then(|stem| stem.to_str()).unwrap_or("Book");
    title == file || title == format!("{stem} (imported).xlsx") || title == format!("{stem}.xlsx")
}

fn uids(app: &SheetApp) -> Vec<u64> {
    app.session.documents().iter().map(|doc| doc.uid).collect()
}

/// What the page said about a file it was handed (`gridcraft:saved`), or what the bridge found out
/// itself when it could not hand the file over.
#[derive(Clone, Debug, PartialEq)]
struct Answer {
    name: String,
    ok: bool,
    error: String,
}

/// What happens to the workbooks once the parent has their files.
#[derive(Default)]
struct Ledger {
    /// Workbooks handed to the parent whose answer hasn't come: (file name, document uid), oldest first.
    awaiting: Vec<(String, u64)>,
    /// The message we put up for a refused save, with the file it is about: a good save of that
    /// file takes it down again, and nothing else of the message bar is ever touched.
    shown: Option<(String, Notice)>,
}

impl Ledger {
    /// Settles what happened since the last frame. `handed` are the files handed to the parent
    /// (during that frame, in the order they went), `answers` what the parent said since. Returns
    /// whether the interface changed, so that a frame is due.
    fn settle(&mut self, app: &mut SheetApp, handed: &[String], answers: &[Answer]) -> bool {
        for name in handed.iter().filter(|name| is_workbook(name)) {
            // Handed over by a command of the frame that just ended, which ran on the active workbook.
            let Some(doc) = app.session.active_mut() else { continue };
            doc.saved = doc.wb.clone();
            if doc.path.is_none() {
                doc.title = name.clone();
            }
            self.awaiting.push((name.clone(), doc.uid));
        }
        let forgotten = self.awaiting.len().saturating_sub(MAX_AWAITING);
        self.awaiting.drain(..forgotten);
        let mut changed = false;
        for answer in answers {
            changed |= self.answer(app, answer);
        }
        changed
    }

    fn answer(&mut self, app: &mut SheetApp, answer: &Answer) -> bool {
        // The newest hand-over of that file is the one the parent means.
        let uid = self.awaiting.iter().rposition(|(name, _)| *name == answer.name).map(|at| self.awaiting.remove(at).1);
        if answer.ok {
            // Stored: the message we put up for this file is out of date, unless something else took its place.
            if self.shown.as_ref().is_some_and(|(name, notice)| *name == answer.name && app.notice.as_ref() == Some(notice)) {
                app.notice = None;
                self.shown = None;
                return true;
            }
            return false;
        }
        if is_workbook(&answer.name) {
            mark_unsaved(app, uid);
        }
        let reason = if answer.error.trim().is_empty() { "the page did not say why" } else { answer.error.as_str() };
        let text = fill(
            app.ui.language.tr("Couldn't save {name}: {error}"),
            &[("name", &tidy(&answer.name, MAX_NAME_CHARS)), ("error", &tidy(reason, MAX_REASON_CHARS))],
        );
        let notice = Notice { text, kind: NoticeKind::Warning, action: None };
        app.notice = Some(notice.clone());
        self.shown = Some((answer.name.clone(), notice));
        true
    }
}

/// The workbook has changes the parent doesn't have: `saved` stops being the workbook itself, which
/// is how a workbook is told from one with unsaved changes. `uid` is the document that was handed
/// over; without one (an answer about a file we have no record of) it is the active document, the
/// safe side of a doubt. A document closed since has nothing left to mark.
fn mark_unsaved(app: &mut SheetApp, uid: Option<u64>) {
    let session = &mut app.session;
    let active = session.active_index();
    let at = match uid {
        Some(uid) => session.documents().iter().position(|doc| doc.uid == uid),
        None => Some(active),
    };
    let Some(at) = at else { return };
    session.set_active(at);
    if let Some(doc) = session.active_mut() {
        doc.saved = Arc::new((*doc.wb).clone());
    }
    session.set_active(active);
}

/// Whether any open workbook has changes that aren't saved.
fn unsaved(app: &SheetApp) -> bool {
    app.session.documents().iter().any(|doc| doc.is_dirty())
}

/// `?author=`: the host's name for the user signs new notes and comments.
fn set_author(app: &mut SheetApp, raw: &str) {
    let author: String = raw.trim().chars().take(MAX_AUTHOR_CHARS).collect();
    if !author.is_empty() {
        app.session.prefs.user_name = author;
    }
}

fn is_workbook(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, ext)| WORKBOOK_EXTS.iter().any(|e| ext.eq_ignore_ascii_case(e)))
}

/// `export` of `gridcraft:save` (upstream's field since v0.20.0): every file that is not the workbook is an export,
/// a separate file the parent never stores in the workbook's place.
fn is_export(name: &str) -> bool {
    !is_workbook(name)
}

/// The last component of `path`.
fn file_name(path: &str) -> String {
    std::path::Path::new(path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| path.to_string())
}

/// `text` on one line and at most `max` characters, for a bar that has room for neither.
fn tidy(text: &str, max: usize) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() <= max {
        return line;
    }
    let mut cut: String = line.chars().take(max.saturating_sub(1)).collect();
    cut.push('…');
    cut
}

/// `template` with each `{key}` replaced by its value, in one pass: a value that itself reads
/// `{other}` stays as it is, and a `{key}` with no value is left alone.
fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some((before, after)) = rest.split_once('{') {
        out.push_str(before);
        let value = after.split_once('}').and_then(|(key, tail)| values.iter().find(|(k, _)| *k == key).map(|(_, value)| (*value, tail)));
        match value {
            Some((value, tail)) => {
                out.push_str(value);
                rest = tail;
            }
            None => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(target_arch = "wasm32")]
pub use wire::Bridge;

/// The part that talks to the browser.
#[cfg(target_arch = "wasm32")]
mod wire {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    use gridcraft_ui_egui::{Inbox, Services, SheetApp};
    use wasm_bindgen::{JsCast as _, JsValue, closure::Closure};

    use super::{Answer, Ledger, Naming, file_name, is_export, set_author, unsaved};

    /// What the editor and the parent said since the last frame.
    #[derive(Default)]
    struct Mail {
        /// Files handed to the parent (`gridcraft:save` posted), oldest first.
        handed: Vec<String>,
        /// What the parent answered (`gridcraft:saved`), and files that could not be handed over.
        answers: Vec<Answer>,
        /// Each file the page sent: its name and the page's id for it (`gridcraft:open`'s `id`), oldest first.
        ids: Vec<(String, Option<String>)>,
    }

    #[derive(Clone)]
    pub struct Bridge {
        window: web_sys::Window,
        parent: web_sys::Window,
        origin: String,
        mail: Rc<RefCell<Mail>>,
        ledger: Rc<RefCell<Ledger>>,
        /// The unsaved-changes state last reported to the parent.
        reported: Rc<Cell<Option<bool>>>,
        /// Which workbook is which file of the page, for Nora's pane.
        naming: Rc<RefCell<Naming>>,
    }

    impl Bridge {
        /// The bridge, when the page asked for it (`?host=parent`) and a page of its own origin frames
        /// it; `None` otherwise, and the editor then behaves as it always did.
        pub fn requested() -> Option<Self> {
            if query_param("host").as_deref() != Some("parent") {
                return None;
            }
            let window = web_sys::window()?;
            let parent = window.parent().ok().flatten()?;
            if js_sys::Object::is(&parent, &window) {
                log::warn!("?host=parent ignored: this page is not in a frame");
                return None;
            }
            let origin = window.location().origin().ok()?;
            // A parent of another origin refuses to tell its own (reading it throws), and a page whose
            // origin is opaque (a file, a sandboxed frame) cannot be the target of a message.
            if origin == "null" || parent.location().origin().ok().as_deref() != Some(origin.as_str()) {
                log::warn!("?host=parent ignored: the page that frames this one is not of the same origin");
                return None;
            }
            Some(Self { window, parent, origin, mail: Rc::default(), ledger: Rc::default(), reported: Rc::default(), naming: Rc::default() })
        }

        /// Sends every file the editor would download to the parent instead, and hears the parent's
        /// files and its answers to the saves.
        pub fn connect(&self, services: &mut Services, inbox: Inbox, ctx: egui::Context) {
            // //// Neoffice — the page that frames the editor opens the workbooks (`Services::host_owns_documents`).
            services.host_owns_documents = true;
            // Get Data imports into the page's workbook: a picker of its own, whose file never reaches `inbox` (the
            // page's files), so that it is not opened as a second workbook.
            let import_ctx = ctx.clone();
            services.pick_import_async = Some(Box::new(move |imports: Inbox| pick_import(imports, import_ctx.clone())));
            // //// Neoffice — whether the page sent its file for reading only.
            let view_only: Arc<AtomicBool> = Arc::default();
            services.host_view_only = Some(view_only.clone());
            self.listen(inbox, view_only, ctx);
            // //// Neoffice — the page's file that did not open is said to the page (`Services::host_open_failed`).
            let bridge = self.clone();
            services.host_open_failed = Some(Box::new(move |name: &str, error: &str| {
                bridge.send(&[("type", "gridcraft:openFailed".into()), ("name", name.into()), ("error", error.into())]);
            }));
            let bridge = self.clone();
            services.download = Some(Box::new(move |path: &str, bytes: &[u8]| bridge.post_save(path, bytes)));
        }

        /// The editor is up: `?author=` names the user, and the parent is told to send its file.
        pub fn ready(&self, app: &mut SheetApp) {
            if let Some(author) = query_param("author") {
                set_author(app, &author);
            }
            self.naming.borrow_mut().start(app);
            self.send(&[("type", "gridcraft:ready".into()), ("version", env!("CARGO_PKG_VERSION").into())]);
        }

        pub fn post_failed(&self, error: &str) {
            self.send(&[("type", "gridcraft:failed".into()), ("error", error.into())]);
        }

        /// After each frame: a workbook handed to the parent counts as saved under the name it was
        /// saved as, the parent's answers to the saves are applied, and the parent hears when unsaved
        /// changes appear or go away.
        pub fn sync(&self, app: &mut SheetApp, ctx: &egui::Context) {
            let Mail { handed, answers, ids } = std::mem::take(&mut *self.mail.borrow_mut());
            if self.ledger.borrow_mut().settle(app, &handed, &answers) {
                ctx.request_repaint();
            }
            self.naming.borrow_mut().settle(app, ids);
            let dirty = unsaved(app);
            if self.reported.get() != Some(dirty) && self.send(&[("type", "gridcraft:dirty".into()), ("dirty", dirty.into())]) {
                self.reported.set(Some(dirty));
            }
        }

        fn post_save(&self, path: &str, bytes: &[u8]) {
            let name = file_name(path);
            match self.hand_over(&name, bytes) {
                Ok(()) => self.mail.borrow_mut().handed.push(name),
                Err(error) => {
                    log::error!("couldn't hand {name} to the page: {error}");
                    // Nobody has the file: the workbook stays unsaved, and the user is told.
                    self.mail.borrow_mut().answers.push(Answer { name, ok: false, error });
                }
            }
        }

        fn hand_over(&self, name: &str, bytes: &[u8]) -> Result<(), String> {
            let buffer = js_sys::Uint8Array::from(bytes).buffer();
            let message = message(&[
                ("type", "gridcraft:save".into()),
                ("name", name.into()),
                ("bytes", buffer.clone().into()),
                ("saveAs", JsValue::FALSE),
                ("export", JsValue::from_bool(is_export(name))),
            ])
            .ok_or_else(|| "couldn't build the message".to_string())?;
            self.parent.post_message_with_transfer(&message, &self.origin, &js_sys::Array::of1(&buffer)).map_err(|e| reason(&e))
        }

        fn listen(&self, inbox: Inbox, view_only: Arc<AtomicBool>, ctx: egui::Context) {
            let parent = self.parent.clone();
            let origin = self.origin.clone();
            let mail = self.mail.clone();
            let on_message = Closure::<dyn FnMut(web_sys::MessageEvent)>::new(move |event: web_sys::MessageEvent| {
                if event.origin() != origin || !event.source().is_some_and(|s| js_sys::Object::is(&s, &parent)) {
                    return;
                }
                let data = event.data();
                match string(&data, "type").as_deref() {
                    Some("gridcraft:open") => {
                        let name = string(&data, "name").filter(|n| !n.trim().is_empty()).unwrap_or_else(|| "Book.xlsx".to_string());
                        let Some(bytes) = bytes(&data) else { return };
                        mail.borrow_mut().ids.push((name.clone(), string(&data, "id")));
                        // Only an explicit `true`: a page that does not know the field changes nothing.
                        let only = js_sys::Reflect::get(&data, &JsValue::from_str("readOnly")).ok().and_then(|v| v.as_bool()) == Some(true);
                        view_only.store(only, Ordering::Relaxed);
                        inbox.lock().unwrap_or_else(|e| e.into_inner()).push((name, bytes));
                    }
                    Some("gridcraft:saved") => {
                        let Some(name) = string(&data, "name").filter(|n| !n.trim().is_empty()) else {
                            log::warn!("gridcraft:saved without the name of the file ignored");
                            return;
                        };
                        // Only an explicit `false` is a refusal.
                        let ok = js_sys::Reflect::get(&data, &JsValue::from_str("ok")).ok().and_then(|ok| ok.as_bool()) != Some(false);
                        let error = string(&data, "error").unwrap_or_default();
                        if !ok {
                            log::error!("the hosting page could not save {name}: {error}");
                        }
                        mail.borrow_mut().answers.push(Answer { name, ok, error });
                    }
                    _ => return,
                }
                ctx.request_repaint();
            });
            if self.window.add_event_listener_with_callback("message", on_message.as_ref().unchecked_ref()).is_ok() {
                // The listener lives as long as the page.
                on_message.forget();
            }
        }

        /// Posts a message to the parent; false if it couldn't be sent.
        fn send(&self, fields: &[(&str, JsValue)]) -> bool {
            message(fields).is_some_and(|m| self.parent.post_message(&m, &self.origin).is_ok())
        }
    }

    /// Asks the browser for a text, CSV or JSON file to import (Get Data) and puts its bytes in `imports`.
    fn pick_import(imports: Inbox, ctx: egui::Context) {
        wasm_bindgen_futures::spawn_local(async move {
            let Some(file) = rfd::AsyncFileDialog::new().add_filter("Text, CSV or JSON", &["csv", "tsv", "txt", "json"]).pick_file().await else {
                return;
            };
            let bytes = file.read().await;
            imports.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push((file.file_name(), bytes));
            ctx.request_repaint();
        });
    }

    fn query_param(key: &str) -> Option<String> {
        let search = web_sys::window()?.location().search().ok()?;
        web_sys::UrlSearchParams::new_with_str(&search).ok()?.get(key)
    }

    fn reason(error: &JsValue) -> String {
        error.as_string().unwrap_or_else(|| format!("{error:?}"))
    }

    fn message(fields: &[(&str, JsValue)]) -> Option<js_sys::Object> {
        let m = js_sys::Object::new();
        for (key, value) in fields {
            js_sys::Reflect::set(&m, &JsValue::from_str(key), value).ok()?;
        }
        Some(m)
    }

    fn string(data: &JsValue, key: &str) -> Option<String> {
        js_sys::Reflect::get(data, &JsValue::from_str(key)).ok()?.as_string()
    }

    /// `bytes` as an `ArrayBuffer` or `Uint8Array`.
    fn bytes(data: &JsValue) -> Option<Vec<u8>> {
        let bytes = js_sys::Reflect::get(data, &JsValue::from_str("bytes")).ok()?;
        if let Some(array) = bytes.dyn_ref::<js_sys::Uint8Array>() {
            Some(array.to_vec())
        } else if bytes.is_instance_of::<js_sys::ArrayBuffer>() {
            Some(js_sys::Uint8Array::new(&bytes).to_vec())
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use gridcraft_engine::Session;
    use gridcraft_ui_egui::Services;
    use gridcraft_ui_egui::i18n::Language;
    use serde_json::json;

    use super::*;

    /// An app with `books` empty workbooks (the last one active), none of them with unsaved changes.
    fn app_with(books: usize) -> SheetApp {
        let mut session = Session::new();
        for _ in 0..books {
            session.new_workbook();
        }
        SheetApp::new(session, Services::default())
    }

    /// Types `input` into A1 of the active workbook, so that it has unsaved changes.
    fn edit(app: &mut SheetApp, input: &str) {
        app.session.run("cell.set", json!({"cell": "A1", "input": input})).unwrap();
    }

    fn dirty(app: &SheetApp, at: usize) -> bool {
        app.session.documents()[at].is_dirty()
    }

    fn handed(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| name.to_string()).collect()
    }

    fn refusal(name: &str, error: &str) -> Answer {
        Answer { name: name.into(), ok: false, error: error.into() }
    }

    fn stored(name: &str) -> Answer {
        Answer { name: name.into(), ok: true, error: String::new() }
    }

    fn notice(app: &SheetApp) -> Option<&str> {
        app.notice.as_ref().map(|n| n.text.as_str())
    }

    #[test]
    fn a_workbook_handed_over_counts_as_saved_under_that_name() {
        let mut app = app_with(1);
        edit(&mut app, "1");
        assert!(unsaved(&app));
        Ledger::default().settle(&mut app, &handed(&["devis.xlsx"]), &[]);
        assert!(!unsaved(&app));
        assert_eq!(app.session.active().unwrap().title, "devis.xlsx");
    }

    #[test]
    fn a_workbook_with_a_file_keeps_its_title() {
        let mut app = app_with(1);
        edit(&mut app, "1");
        app.session.active_mut().unwrap().path = Some("/work/budget.xlsx".into());
        Ledger::default().settle(&mut app, &handed(&["other.xlsx"]), &[]);
        assert!(!unsaved(&app));
        assert_eq!(app.session.active().unwrap().title, "Book1");
    }

    #[test]
    fn an_export_is_a_copy_and_leaves_the_unsaved_changes_alone() {
        let mut app = app_with(1);
        edit(&mut app, "1");
        let mut ledger = Ledger::default();
        ledger.settle(&mut app, &handed(&["devis.pdf", "devis.csv", "devis.html", "devis"]), &[]);
        assert!(unsaved(&app));
        assert_eq!(app.session.active().unwrap().title, "Book1");
    }

    #[test]
    fn a_parent_that_never_answers_leaves_the_workbook_saved() {
        let mut app = app_with(1);
        edit(&mut app, "1");
        let mut ledger = Ledger::default();
        ledger.settle(&mut app, &handed(&["devis.xlsx"]), &[]);
        for _ in 0..3 {
            assert!(!ledger.settle(&mut app, &[], &[]), "nothing changed");
        }
        assert!(!unsaved(&app));
        assert!(app.notice.is_none());
    }

    #[test]
    fn a_refused_save_makes_the_workbook_unsaved_again_and_says_why() {
        let mut app = app_with(1);
        edit(&mut app, "1");
        let mut ledger = Ledger::default();
        ledger.settle(&mut app, &handed(&["devis.xlsx"]), &[]);
        assert!(!unsaved(&app));
        assert!(ledger.settle(&mut app, &[], &[refusal("devis.xlsx", "quota exceeded")]), "a frame is due");
        assert!(unsaved(&app));
        assert_eq!(notice(&app), Some("Couldn't save devis.xlsx: quota exceeded"));
        assert_eq!(app.notice.as_ref().unwrap().kind, NoticeKind::Warning);
        // The workbook is still the one the user has: editing on, and saving again, work as before.
        edit(&mut app, "2");
        ledger.settle(&mut app, &handed(&["devis.xlsx"]), &[stored("devis.xlsx")]);
        assert!(!unsaved(&app));
    }

    #[test]
    fn the_message_speaks_the_language_of_the_interface() {
        let mut app = app_with(1);
        app.ui.language = Language::Fr;
        Ledger::default().settle(&mut app, &[], &[refusal("devis.xlsx", "quota exceeded")]);
        assert_eq!(notice(&app), Some("Impossible d'enregistrer devis.xlsx : quota exceeded"));
        // Every language of the interface has the line (`i18n/neoffice.rs` of the UI crate).
        app.ui.language = Language::De;
        Ledger::default().settle(&mut app, &[], &[refusal("devis.xlsx", "quota exceeded")]);
        assert_eq!(notice(&app), Some("devis.xlsx konnte nicht gespeichert werden: quota exceeded"));
        app.ui.language = Language::En;
        Ledger::default().settle(&mut app, &[], &[refusal("devis.xlsx", "quota exceeded")]);
        assert_eq!(notice(&app), Some("Couldn't save devis.xlsx: quota exceeded"));
    }

    #[test]
    fn a_refusal_without_a_reason_says_so_and_a_long_one_is_cut() {
        let mut app = app_with(1);
        let mut ledger = Ledger::default();
        ledger.settle(&mut app, &[], &[refusal("devis.xlsx", "  \n ")]);
        assert_eq!(notice(&app), Some("Couldn't save devis.xlsx: the page did not say why"));
        ledger.settle(&mut app, &[], &[refusal("devis.xlsx", &format!("line one\n{}", "x".repeat(1000)))]);
        let text = notice(&app).unwrap();
        assert!(!text.contains('\n') && text.starts_with("Couldn't save devis.xlsx: line one xxx"), "{text}");
        assert!(text.ends_with('…') && text.chars().count() < 350, "{text}");
    }

    #[test]
    fn a_refusal_marks_the_workbook_that_was_saved_not_the_one_in_front() {
        let mut app = app_with(2);
        app.session.set_active(0);
        edit(&mut app, "1");
        let mut ledger = Ledger::default();
        ledger.settle(&mut app, &handed(&["Book1.xlsx"]), &[]);
        assert!(!dirty(&app, 0));
        // The user moves on to the other workbook while the parent is still storing the first.
        app.session.set_active(1);
        ledger.settle(&mut app, &[], &[refusal("Book1.xlsx", "disk full")]);
        assert!(dirty(&app, 0), "the workbook that was handed over is unsaved again");
        assert!(!dirty(&app, 1), "the one in front is untouched");
        assert_eq!(app.session.active_index(), 1, "and stays in front");
    }

    #[test]
    fn a_refusal_about_a_workbook_closed_since_only_says_why() {
        let mut app = app_with(2);
        app.session.set_active(0);
        edit(&mut app, "1");
        let mut ledger = Ledger::default();
        ledger.settle(&mut app, &handed(&["Book1.xlsx"]), &[]);
        app.session.close_document(0);
        ledger.settle(&mut app, &[], &[refusal("Book1.xlsx", "disk full")]);
        assert!(!unsaved(&app), "the other workbook has nothing to do with it");
        assert_eq!(notice(&app), Some("Couldn't save Book1.xlsx: disk full"));
    }

    #[test]
    fn a_refusal_about_a_file_never_handed_over_marks_the_active_workbook() {
        let mut app = app_with(1);
        Ledger::default().settle(&mut app, &[], &[refusal("elsewhere.xlsx", "no way")]);
        assert!(unsaved(&app), "when in doubt the workbook is unsaved");
    }

    #[test]
    fn a_refused_export_says_why_and_leaves_the_workbook_alone() {
        let mut app = app_with(1);
        edit(&mut app, "1");
        let mut ledger = Ledger::default();
        ledger.settle(&mut app, &handed(&["devis.xlsx"]), &[]);
        ledger.settle(&mut app, &handed(&["devis.pdf"]), &[refusal("devis.pdf", "not a PDF folder")]);
        assert!(!unsaved(&app), "the workbook was saved, the PDF is a copy");
        assert_eq!(notice(&app), Some("Couldn't save devis.pdf: not a PDF folder"));
    }

    #[test]
    fn a_file_that_could_not_be_handed_over_is_not_saved() {
        // The bridge reports it as a refusal, without the file ever being counted as handed over.
        let mut app = app_with(1);
        edit(&mut app, "1");
        Ledger::default().settle(&mut app, &[], &[refusal("devis.xlsx", "DataCloneError")]);
        assert!(unsaved(&app));
        assert_eq!(notice(&app), Some("Couldn't save devis.xlsx: DataCloneError"));
    }

    #[test]
    fn a_good_save_takes_down_the_message_about_that_file_and_nothing_else() {
        let mut app = app_with(1);
        let mut ledger = Ledger::default();
        ledger.settle(&mut app, &[], &[refusal("devis.xlsx", "quota exceeded")]);
        // Another file stored: the message is still true.
        assert!(!ledger.settle(&mut app, &[], &[stored("other.xlsx")]));
        assert!(app.notice.is_some());
        // The same file stored: gone.
        assert!(ledger.settle(&mut app, &[], &[stored("devis.xlsx")]));
        assert!(app.notice.is_none());
        // A message that isn't ours (an open-time warning) stays, whatever is stored.
        ledger.settle(&mut app, &[], &[refusal("devis.xlsx", "again")]);
        let warning = Notice { text: "This workbook contains VBA macros.".into(), kind: NoticeKind::Warning, action: None };
        app.notice = Some(warning.clone());
        assert!(!ledger.settle(&mut app, &[], &[stored("devis.xlsx")]));
        assert_eq!(app.notice, Some(warning));
    }

    #[test]
    fn the_answer_to_each_hand_over_is_matched_to_the_newest_one_of_that_name() {
        let mut app = app_with(1);
        let mut ledger = Ledger::default();
        edit(&mut app, "1");
        ledger.settle(&mut app, &handed(&["devis.xlsx"]), &[]);
        edit(&mut app, "2");
        ledger.settle(&mut app, &handed(&["devis.xlsx"]), &[]);
        assert_eq!(ledger.awaiting.len(), 2);
        ledger.settle(&mut app, &[], &[stored("devis.xlsx")]);
        assert_eq!(ledger.awaiting.len(), 1);
        ledger.settle(&mut app, &[], &[stored("devis.xlsx"), stored("devis.xlsx"), stored("devis.xlsx")]);
        assert!(ledger.awaiting.is_empty(), "answers nobody waits for are harmless");
    }

    #[test]
    fn the_hand_overs_waiting_for_an_answer_are_bounded() {
        let mut app = app_with(1);
        let mut ledger = Ledger::default();
        let names: Vec<String> = (0..MAX_AWAITING * 2).map(|i| format!("book{i}.xlsx")).collect();
        ledger.settle(&mut app, &names, &[]);
        assert_eq!(ledger.awaiting.len(), MAX_AWAITING);
        assert_eq!(ledger.awaiting.last().map(|(name, _)| name.as_str()), Some(format!("book{}.xlsx", MAX_AWAITING * 2 - 1).as_str()));
    }

    #[test]
    fn any_workbook_with_unsaved_changes_counts() {
        let mut app = app_with(2);
        assert!(!unsaved(&app));
        app.session.set_active(0);
        edit(&mut app, "1");
        app.session.set_active(1);
        assert!(unsaved(&app), "not only the one in front");
    }

    #[test]
    fn every_file_but_the_workbook_is_handed_over_as_an_export() {
        for name in ["devis.xlsx", "devis.XLSX", "devis.pdf.xlsx"] {
            assert!(!is_export(name), "{name}");
        }
        for name in ["devis.pdf", "devis.PDF", "devis.csv", "devis.html", "devis", "devis.xlsx.pdf", "devis.xlsx.bak"] {
            assert!(is_export(name), "{name}");
        }
    }

    #[test]
    fn only_a_workbook_file_counts_as_a_save() {
        assert!(is_workbook("devis.xlsx") && is_workbook("DEVIS.XLSX") && is_workbook("a.b.xlsx"));
        assert!(!is_workbook("devis.csv") && !is_workbook("devis.pdf") && !is_workbook("xlsx") && !is_workbook("devis.xlsx.pdf"));
    }

    #[test]
    fn a_saved_name_is_the_last_component_of_the_path() {
        assert_eq!(file_name("devis.xlsx"), "devis.xlsx");
        assert_eq!(file_name("/a/b/devis.xlsx"), "devis.xlsx");
        assert_eq!(file_name(""), "");
    }

    #[test]
    fn the_author_is_trimmed_capped_and_ignored_when_blank() {
        let mut app = app_with(1);
        assert_eq!(app.session.prefs.user_name, "GridCraft User");
        set_author(&mut app, "   ");
        assert_eq!(app.session.prefs.user_name, "GridCraft User");
        set_author(&mut app, "  Jane Doe ");
        assert_eq!(app.session.prefs.user_name, "Jane Doe");
        set_author(&mut app, &"é".repeat(500));
        assert_eq!(app.session.prefs.user_name.chars().count(), MAX_AUTHOR_CHARS);
    }

    #[test]
    fn text_for_the_bar_is_one_line_and_short() {
        assert_eq!(tidy("a\n  b\t c ", 20), "a b c");
        assert_eq!(tidy("abcdef", 6), "abcdef");
        assert_eq!(tidy("abcdefg", 6), "abcde…");
        assert_eq!(tidy("ééééééé", 4), "ééé…");
        assert_eq!(tidy("", 4), "");
        assert_eq!(tidy("abc", 0), "…");
    }

    #[test]
    fn placeholders_are_filled_in_one_pass() {
        assert_eq!(fill("{a} and {b}", &[("a", "1"), ("b", "2")]), "1 and 2");
        assert_eq!(fill("{b}{a}", &[("a", "1"), ("b", "2")]), "21");
        assert_eq!(fill("Couldn't save {name}: {error}", &[("name", "{error}"), ("error", "boom")]), "Couldn't save {error}: boom");
        assert_eq!(fill("x {unknown} y", &[("a", "1")]), "x {unknown} y");
        assert_eq!(fill("a { b } c {", &[]), "a { b } c {");
        assert_eq!(fill("", &[("a", "1")]), "");
        assert_eq!(fill("é{a}é", &[("a", "ü")]), "éüé");
    }

    /// The page's name for its file goes to the workbook that opens for it, in the frame after the message or
    /// later (a password), never to a workbook that was open before nor to one made meanwhile, and not when the
    /// file did not open; a page that names none names none.
    #[test]
    fn the_file_the_page_names_is_the_workbook_that_opens_for_it() {
        use gridcraft_ui_egui::nora_pane::named_file;
        let mut app = app_with(1);
        let blank = app.session.active().map(|d| d.uid).unwrap();
        let mut naming = Naming::default();
        naming.start(&app);
        naming.settle(&mut app, vec![("Ventes.xlsx".into(), Some("3fcaa7893c".into()))]);
        assert_eq!(named_file(&app, blank), None, "the workbook that was there is not the page's file");
        // The person makes a workbook while the page's file waits for its password: not the page's file.
        app.session.new_workbook();
        let made = app.session.active().map(|d| d.uid).unwrap();
        naming.settle(&mut app, Vec::new());
        assert_eq!(named_file(&app, made), None);
        let opened = open(&mut app, "Ventes.xlsx");
        naming.settle(&mut app, Vec::new());
        assert_eq!(named_file(&app, opened), Some("3fcaa7893c"), "the file opened a frame later");
        // A file the page sends with no name for it, or a name that is no id.
        naming.settle(&mut app, vec![("Autre.xlsx".into(), None)]);
        let other = open(&mut app, "Autre.xlsx");
        naming.settle(&mut app, Vec::new());
        assert_eq!(named_file(&app, other), None);
        naming.settle(&mut app, vec![("Tableau.ods".into(), Some("../../etc".into()))]);
        let imported = open(&mut app, "Tableau (imported).xlsx");
        naming.settle(&mut app, Vec::new());
        assert_eq!(named_file(&app, imported), None, "that is no id");
        naming.settle(&mut app, vec![("Tableau.ods".into(), Some("a1b2c3".into()))]);
        let again = open(&mut app, "Tableau (imported).xlsx");
        naming.settle(&mut app, Vec::new());
        assert_eq!(named_file(&app, again), Some("a1b2c3"), "an imported file is known by its title");
        assert_eq!(named_file(&app, opened), Some("3fcaa7893c"), "the first one keeps its name");
    }

    /// A workbook as `file.open` leaves it: titled `title`.
    fn open(app: &mut SheetApp, title: &str) -> u64 {
        app.session.new_workbook();
        let doc = app.session.active_mut().unwrap();
        doc.title = title.to_string();
        doc.uid
    }

    #[test]
    fn a_workbook_is_the_file_by_its_title() {
        assert!(is_the_file("Ventes.xlsx", "Ventes.xlsx"));
        assert!(is_the_file("Ventes.xlsx", "/dossier/Ventes.xlsx"));
        assert!(is_the_file("Ventes (imported).xlsx", "Ventes.ods"));
        // The title of an import in an editor a page hosts (`hosted.rs`).
        assert!(is_the_file("Ventes.xlsx", "Ventes.ods"));
        assert!(!is_the_file("Book2", "Ventes.xlsx"));
        assert!(!is_the_file("Ventes.xlsx", "Autre.xlsx"));
    }
}
