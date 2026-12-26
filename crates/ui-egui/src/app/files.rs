use super::{Json, Notice, NoticeKind, OpenWindow, SheetApp, clean_error, json};

// //// Neoffice — the info bar's sentence for several open notices, a key of the translations (i18n/neoffice.rs,
// //// IMPORT_FRENCH) rather than upstream's English `format!`; its English reads as upstream's did.
pub(crate) const MORE_NOTICES: &str = "{count} items in this file were handled differently. First: {first}";

impl SheetApp {
    pub fn open_path(&mut self, path: &str) {
        match self.run("file.open", json!({"path": path})) {
            Ok(r) => self.after_open(Some(path), &r),
            // A password-protected workbook: ask for the password; the dialog opens it.
            Err(e) if e.contains(gridcraft_engine::io::PASSWORD_REQUIRED) => self.open_dialog("openPassword", json!({"path": path})),
            Err(e) if e.contains(gridcraft_engine::io::MODIFY_PASSWORD_REQUIRED) => {
                self.open_dialog("openPassword", json!({"path": path, "modify": true}))
            }
            Err(e) => self.message = Some(("GridCraft".into(), clean_error(&e))),
        }
        self.after_engine();
    }

    /// What follows a successful `file.open`: the workbook shows (not the Backstage), the Recent
    /// list (for a file on disk) and the open warnings notice. Shared by File › Open, the
    /// password dialog and the control channel.
    pub fn after_open(&mut self, path: Option<&str>, r: &Json) {
        self.backstage = None;
        if let Some(path) = path {
            self.ui.recent.retain(|p| p != path);
            self.ui.recent.insert(0, path.to_string());
            self.ui.recent.truncate(20);
        }
        self.show_open_warnings(r);
    }

    /// Turns the `warnings` a `file.open` result carries into an info-bar notice, choosing the
    /// most important one (a preserved VBA project outranks, say, a skipped optional part).
    /// Kept deliberately generic: any open-time warning can reach the user this way.
    pub fn show_open_warnings(&mut self, r: &Json) {
        // The opened workbook's window shows them, however it was opened (a script may have run
        // `file.open` on the session directly).
        self.follow_active_window();
        let Some(list) = r.get("warnings").and_then(Json::as_array) else {
            self.notice = None;
            return;
        };
        let msgs: Vec<&str> = list.iter().filter_map(Json::as_str).collect();
        if msgs.is_empty() {
            // A clean open clears any notice left over from the previous document.
            self.notice = None;
            return;
        }
        let vba: Vec<&str> = msgs.iter().copied().filter(|m| m.to_lowercase().contains("macro") || m.contains("VBA")).collect();
        if !vba.is_empty() {
            // The reader says "dropped" when the VBA project was missing or unreadable; never promise to keep it then.
            let dropped = vba.iter().any(|m| m.contains("dropped"));
            // //// Neoffice — our builds show our product's name (NEOFFICE_PRODUCT_NAME), upstream's otherwise.
            let kept =
                format!("This workbook contains VBA macros. {} keeps them when you save as .xlsm, but does not run them.", crate::brand::name());
            let text = if dropped {
                "This workbook's VBA macros could not be loaded and were dropped, so they will not be in the saved file. Keep the original file."
            } else {
                // //// Neoffice — see `kept` above.
                kept.as_str()
            };
            self.notice = Some(Notice { text: text.into(), kind: NoticeKind::Warning, action: Some(("What this means".into(), "macros".into())) });
        } else {
            // //// Neoffice — in the interface's language: the first notice (an import's, i18n/neoffice.rs IMPORT_FRENCH) and
            // //// the sentence that counts them, which upstream wrote in English with `format!`
            let language = self.ui.language;
            let first = language.tr_error(msgs[0]);
            let text = if msgs.len() == 1 {
                // //// Neoffice — the notice translated (see above)
                first
            } else {
                // //// Neoffice — the counting sentence translated (MORE_NOTICES)
                language.tr(MORE_NOTICES).replace("{count}", &msgs.len().to_string()).replace("{first}", &first)
            };
            self.notice = Some(Notice { text, kind: NoticeKind::Info, action: None });
        }
    }

    /// The open windows in order, for the Switch Windows lists.
    pub fn open_windows(&self) -> Vec<OpenWindow> {
        let active = self.session.active_window();
        self.session
            .windows()
            .iter()
            .filter_map(|w| {
                let d = self.session.documents().iter().find(|d| d.uid == w.doc_uid)?;
                let title = self.session.window_title(w.id)?;
                Some(OpenWindow { window: w.id, doc: d.uid, title, dirty: d.is_dirty(), active: active == Some(w.id) })
            })
            .collect()
    }

    /// Opens files that arrived asynchronously (web file picker, dropped files).
    // //// Neoffice — for the whole crate (upstream: this module's parent): the tests of hosted.rs open the page's files by it.
    pub(crate) fn poll_async_opens(&mut self) {
        let arrived: Vec<(String, Vec<u8>)> = self
            .services
            .inbox
            .as_ref()
            .map(|i| std::mem::take(&mut *i.lock().unwrap_or_else(std::sync::PoisonError::into_inner)))
            .unwrap_or_default();
        for (name, bytes) in arrived {
            // //// Neoffice — bytes that are neither a workbook nor text, from a hosting page: nothing opens (hosted.rs).
            if self.refuses_what_is_no_workbook(&name, &bytes) {
                continue;
            }
            let b64 = gridcraft_engine::io::base64_encode(&bytes);
            // //// Neoffice — whether the page sent it for reading only; the next file, sent without it, can be changed again.
            self.session.view_only = self.services.host_view_only.as_ref().is_some_and(|only| only.load(std::sync::atomic::Ordering::Relaxed));
            // //// Neoffice — the file the hosting page hands over is the one open the guard lets through.
            self.host_switch_allowed = true;
            let opened = self.run("file.open", json!({"name": &name, "base64": &b64}));
            self.host_switch_allowed = false;
            match opened {
                // A file picked from File › Open (web) arrives here: show it, not the Backstage.
                Ok(r) => {
                    self.backstage = None;
                    self.show_open_warnings(&r);
                }
                Err(e) if e.contains(gridcraft_engine::io::PASSWORD_REQUIRED) => {
                    self.backstage = None;
                    // //// Neoffice — the page's workbook has a password: the dialog's open of that file passes the guard.
                    self.remember_the_pages_protected_workbook(&b64);
                    self.open_dialog("openPassword", json!({"name": name, "base64": b64}));
                }
                Err(e) if e.contains(gridcraft_engine::io::MODIFY_PASSWORD_REQUIRED) => {
                    self.backstage = None;
                    // //// Neoffice — the page's workbook has a password to modify: the dialog's open of that file passes the guard.
                    self.remember_the_pages_protected_workbook(&b64);
                    self.open_dialog("openPassword", json!({"name": name, "base64": b64, "modify": true}));
                }
                Err(e) => {
                    // //// Neoffice — and a hosting page that listens is told, to show its own card over the blank workbook.
                    if let Some(tell) = &self.services.host_open_failed {
                        tell(&name, &clean_error(&e));
                    }
                    self.message = Some(("GridCraft".into(), clean_error(&e)))
                }
            }
            self.after_engine();
        }
        // //// Neoffice — files read for Get Data, when a page opens the workbooks, go into the page's workbook (hosted.rs).
        self.import_arrived_data();
    }

    /// AutoSave: save workbooks that have a file shortly after they change. This decision lives in
    /// `logic` so a hidden or logic-only frame still saves; the monotonic timestamp check keeps a
    /// forced hidden UI pass from saving the same change twice.
    pub(super) fn autosave(&mut self, ctx: &egui::Context) {
        let dirty_xlsx = self.session.active().is_some_and(|d| d.is_dirty() && d.path.as_deref().is_some_and(|p| p.ends_with(".xlsx")));
        let now = crate::monotonic_ms();
        // //// Neoffice — never when a hosting page opens the workbooks: its saves reach the page through File › Save, whose
        // guards (the page's password-protected workbook never handed back in clear) this direct `file.save` would skip.
        let autosave_due = self.ui.autosave
            && !self.services.host_owns_documents
            && self.editor.is_none()
            && self.text_box_editor.is_none()
            && now - self.grid.last_autosave > 2000.0
            && dirty_xlsx;
        if autosave_due {
            self.grid.last_autosave = now;
            self.store_view_state();
            let _ = self.session.run("file.save", json!({}));
        } else if self.ui.autosave && dirty_xlsx {
            // Keep checking even when no input arrives while the window is hidden.
            ctx.request_repaint_after(std::time::Duration::from_secs(2));
        }
    }

    /// Flip AutoSave (title-bar switch / Options ▸ Save). Persisted with the other UI
    /// preferences, so it stays as the user left it across restarts (#1901).
    pub fn toggle_autosave(&mut self) {
        self.ui.autosave = !self.ui.autosave;
    }
}
