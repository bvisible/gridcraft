// //// Neoffice — added file (no upstream equivalent): what reaches a file in an editor whose page opens the workbooks.

//! A hosting page (the Drive of the Suite, Neodesk's window) opens the workbooks (`Services::host_owns_documents`):
//! [`SheetApp::run`] refuses `file.new`, `file.open` and `file.close`, and File › Home, New and Open are not offered.
//! Two things still reach a file, and this module keeps both on the page's workbook:
//!
//! - **The page's workbook has a password.** The inbox asks for it with the `openPassword` dialog, as for a file
//!   opened without a page, and the dialog's `file.open` is let through for that file only: the one the page handed
//!   over, told from any other by a fingerprint of its bytes. The password goes to `file.open` and nowhere else; the
//!   bridge to the page never sees it. GridCraft cannot write an encrypted workbook, so that workbook is never handed
//!   back to the page: Save, Save As and the title bar's Save send nothing (an encrypted original in the Drive is never
//!   replaced by a copy in clear), a message bar says why, and the workbook stays marked as changed.
//! - **The page's workbook is reserved by its author** (a password to modify, upstream's since v0.20.0). The inbox asks
//!   for that password or a read-only open with the same dialog, let through the same way. With the password the
//!   workbook is the page's as any other; opened read-only it is never handed back to the page (upstream's rule: a
//!   read-only open never saves over its reserved file), and a message bar says why.
//! - **Data › Get Data**, and every command that asks for a file to import (`data.getData`, `data.fromTextCsv`), opens
//!   the browser's file picker, which would bring the file in as a second workbook beside the page's. Here it imports
//!   the text, CSV or JSON file into the page's workbook, in a new sheet, as Excel's Get Data does.
//!
//! - **The page's file is not one.** The alert says so as it does without a page, and the page hears of it
//!   (`Services::host_open_failed`) to show its own card over the blank workbook; what the importers would read as a
//!   sheet of garbage (`io::not_text_nor_workbook`) is refused the same way.
//! - **The page's import** (`.xls`, `.xlsb`, `.ods`) is titled `<stem>.xlsx`, the name its first save takes in the page.
//!
//! - **The page's file is for reading only** (`Services::host_view_only`, a file shared for viewing): the engine refuses
//!   every change (`Session::view_only`), and nothing opens for typing. Not to be confused with the workbook reserved by its
//!   author above, which is changed here and saved elsewhere.
//!
//! Without a hosting page nothing here runs: the editor behaves as upstream's.

use std::hash::{Hash as _, Hasher as _};

use serde_json::{Value as Json, json};

use crate::{Inbox, SheetApp};

/// Excel's longest sheet name.
const MAX_SHEET_NAME_CHARS: usize = 31;

/// What the message bar says when a save of the page's password-protected workbook is refused. `GridCraft` is the
/// product's name, which our builds show as theirs (`brand::rebrand`).
pub(crate) const SAVE_IN_CLEAR_REFUSED: &str =
    "This workbook is protected by a password: GridCraft can't save it encrypted, so the original stays untouched in the Drive.";

/// What the message bar says when a save of the page's workbook opened read-only (it is reserved by its author: a
/// password to modify) is refused. `GridCraft` is the product's name, as above.
pub(crate) const SAVE_READ_ONLY_REFUSED: &str =
    "This workbook is reserved by its author and was opened read-only: GridCraft doesn't save over it, so the original stays untouched in the Drive.";

/// What a `file.open` of the page's workbook keeps it from ([`SheetApp::hosted_open_keeps`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct HostedOpen {
    /// Opened with its password: never saved back in clear.
    encrypted: bool,
    /// Reserved by its author and opened read-only: never saved over.
    read_only: bool,
}

/// Whether `file.open`'s `params` ask for a read-only open (the password-to-modify dialog's Read Only).
fn read_only(params: &Json) -> bool {
    params.get("readOnly").and_then(Json::as_bool) == Some(true)
}

/// A fingerprint of a file's bytes as `file.open` carries them (`base64`), to tell the page's file from another.
pub(crate) fn fingerprint(base64: &str) -> u64 {
    let mut hasher = std::hash::DefaultHasher::new();
    base64.hash(&mut hasher);
    hasher.finish()
}

/// The new sheet's name for an imported file: its name without the extension, as Excel names it.
fn sheet_name(file: &str) -> String {
    let stem = std::path::Path::new(file).file_stem().and_then(|s| s.to_str()).unwrap_or_default().trim();
    stem.chars().take(MAX_SHEET_NAME_CHARS).collect()
}

/// `file.open` titles an import `<stem> (imported).xlsx`: the title for a page, which names what its save makes `<stem>.xlsx`
/// and says so above the editor. `None` when the workbook keeps its title: `title` is not the one `file.open` gave an
/// import of `name` (a file really called that), or `<stem>.xlsx` is the file's own name, as for a workbook of another
/// format named `.xlsx`: its Save under that name would reach the page as a save over the original, which an import
/// never replaces.
fn title_for_the_page(name: &str, title: &str) -> Option<String> {
    let path = std::path::Path::new(name);
    let stem = path.file_stem()?.to_str()?;
    let plain = format!("{stem}.xlsx");
    let own_name = path.file_name()?.to_str()?;
    (title == format!("{stem} (imported).xlsx") && !plain.eq_ignore_ascii_case(own_name)).then_some(plain)
}

/// What the toast says when a change is refused in a workbook open for reading only.
pub(crate) const FOR_READING_ONLY: &str = "This workbook is open for reading only: you can't change it.";

impl SheetApp {
    /// Says that the workbook is open for reading only.
    pub(crate) fn say_it_is_for_reading(&mut self) {
        self.toast = Some((self.ui.language.tr(FOR_READING_ONLY).to_string(), crate::now_ms()));
    }

    /// Whether nothing may be typed or changed in the workbook, which is open for reading only; the person is told.
    pub(crate) fn refuses_to_edit(&mut self) -> bool {
        if self.session.view_only {
            self.say_it_is_for_reading();
        }
        self.session.view_only
    }

    /// Whether `file.open` with these `params` opens the page's password-protected workbook with what the person gave
    /// its dialog (the password, the password to modify, or a read-only open): the one open the guard of
    /// `host_owns_documents` lets through besides the inbox's own.
    pub(crate) fn opens_the_pages_protected_workbook(&self, id: &str, params: &Json) -> bool {
        id == "file.open"
            && (params.get("password").is_some_and(Json::is_string) || params.get("modifyPassword").is_some_and(Json::is_string) || read_only(params))
            && self.host_protected_file.is_some()
            && params.get("base64").and_then(Json::as_str).map(fingerprint) == self.host_protected_file
    }

    /// The inbox could not open the page's workbook without its password: remember which file the password dialog is
    /// for, when a page opens the workbooks.
    pub(crate) fn remember_the_pages_protected_workbook(&mut self, base64: &str) {
        self.host_protected_file = self.services.host_owns_documents.then(|| fingerprint(base64));
    }

    /// What the page's workbook is kept from, by the `params` of the `file.open` that `protected` says opens it (see
    /// [`SheetApp::opens_the_pages_protected_workbook`]): opened with its password, it is never saved back in clear;
    /// opened read-only, never saved over. Taken before the command runs, which consumes them.
    pub(crate) fn hosted_open_keeps(protected: bool, params: &Json) -> HostedOpen {
        HostedOpen { encrypted: protected && params.get("password").is_some_and(Json::is_string), read_only: protected && read_only(params) }
    }

    /// After a command [`SheetApp::run`] ran: once a `file.open` succeeds the password dialog has nothing left to let
    /// through, and when that open was the page's workbook with its password or read-only (`kept`), the workbook it
    /// opened is the one that is never saved back to the page. `name` is the file `file.open` was given.
    pub(crate) fn after_a_hosted_open(&mut self, id: &str, kept: HostedOpen, opened: bool, name: Option<&str>) {
        if id != "file.open" || !opened {
            return;
        }
        self.host_protected_file = None;
        let opened_uid = self.session.active().map(|d| d.uid);
        if kept.encrypted {
            self.host_encrypted_original = opened_uid;
        }
        if kept.read_only {
            self.host_read_only_original = opened_uid;
        }
        if self.services.host_owns_documents {
            self.title_the_pages_import(name.unwrap_or_default());
        }
    }

    /// The title of the page's import, as the page says it will save it ([`title_for_the_page`]).
    fn title_the_pages_import(&mut self, name: &str) {
        if let Some(doc) = self.session.active_mut()
            && let Some(title) = title_for_the_page(name, &doc.title)
        {
            doc.title = title;
        }
    }

    /// A file from the page that holds neither a workbook nor text is not opened: the alert says why, and the page hears
    /// of it. Whether that was so; without a hosting page the file goes on to `file.open`, as upstream has it.
    pub(crate) fn refuses_what_is_no_workbook(&mut self, name: &str, bytes: &[u8]) -> bool {
        if !self.services.host_owns_documents {
            return false;
        }
        let Some(reason) = gridcraft_engine::io::not_text_nor_workbook(name, bytes) else { return false };
        if let Some(tell) = &self.services.host_open_failed {
            tell(name, &reason);
        }
        self.message = Some(("GridCraft".into(), reason));
        true
    }

    /// Whether the active workbook is the page's, opened with its password: GridCraft cannot write it encrypted, so
    /// nothing of it goes back to the page, which would replace the encrypted original with a copy in clear.
    pub(crate) fn keeps_the_pages_encrypted_original(&self) -> bool {
        self.services.host_owns_documents
            && self.host_encrypted_original.is_some()
            && self.session.active().map(|d| d.uid) == self.host_encrypted_original
    }

    /// A save of the page's password-protected workbook: nothing is handed to the page, the message bar says why, and
    /// the workbook keeps its changes marked as unsaved.
    pub(crate) fn refuse_to_save_in_clear(&mut self) {
        let text = self.ui.language.tr(SAVE_IN_CLEAR_REFUSED).to_string();
        self.notice = Some(crate::Notice { text, kind: crate::NoticeKind::Warning, action: None });
    }

    /// Whether the active workbook is the page's, reserved by its author and opened read-only: nothing of it goes back
    /// to the page, which would save over the reserved original (upstream's rule for a file on disk).
    pub(crate) fn keeps_the_pages_read_only_original(&self) -> bool {
        self.services.host_owns_documents
            && self.host_read_only_original.is_some()
            && self.session.active().map(|d| d.uid) == self.host_read_only_original
    }

    /// Whether a save of the active workbook must not reach the page: the page's workbook opened with its password, or
    /// read-only.
    pub(crate) fn keeps_the_pages_original(&self) -> bool {
        self.keeps_the_pages_encrypted_original() || self.keeps_the_pages_read_only_original()
    }

    /// A save that [`SheetApp::keeps_the_pages_original`] refuses: nothing is handed to the page, the message bar says
    /// why (the password's reason first), and the workbook keeps its changes marked as unsaved.
    pub(crate) fn refuse_to_save_over_the_pages_original(&mut self) {
        if self.keeps_the_pages_encrypted_original() {
            self.refuse_to_save_in_clear();
            return;
        }
        let text = self.ui.language.tr(SAVE_READ_ONLY_REFUSED).to_string();
        self.notice = Some(crate::Notice { text, kind: crate::NoticeKind::Warning, action: None });
    }

    /// Data › Get Data in an editor whose page opens the workbooks: the browser asks for a text, CSV or JSON file, which
    /// [`SheetApp::import_arrived_data`] imports into this workbook. A host with no picker for it refuses with the
    /// page's sentence, rather than doing nothing.
    pub(crate) fn ask_for_data_to_import(&mut self) {
        if self.services.pick_import_async.is_none() {
            let refusal = self.ui.language.tr("This workbook is opened from the page that hosts the editor.").to_string();
            self.alert(refusal);
            return;
        }
        // A picker of its own, as Insert › Picture has: a file picked here never reaches the inbox of the workbooks.
        let inbox = Inbox::default();
        if let Some(pick) = &self.services.pick_import_async {
            pick(inbox.clone());
        }
        self.imports = Some(inbox);
    }

    /// Imports each file the browser read for Get Data into a new sheet of the active workbook.
    pub(crate) fn import_arrived_data(&mut self) {
        let Some(inbox) = &self.imports else { return };
        let arrived: Vec<(String, Vec<u8>)> = std::mem::take(&mut *inbox.lock().unwrap_or_else(std::sync::PoisonError::into_inner));
        if arrived.is_empty() {
            return;
        }
        self.imports = None;
        for (name, bytes) in arrived {
            let params = json!({"base64": gridcraft_engine::io::base64_encode(&bytes), "sheet": sheet_name(&name)});
            if let Err(e) = self.run("data.getData", params) {
                self.alert(e);
            }
            self.after_engine();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_imported_file_names_its_sheet_without_its_extension() {
        assert_eq!(sheet_name("Prices.csv"), "Prices");
        assert_eq!(sheet_name("folder/Report 2026.tsv"), "Report 2026");
        assert_eq!(sheet_name(&format!("{}.csv", "x".repeat(40))).chars().count(), MAX_SHEET_NAME_CHARS);
        assert_eq!(sheet_name(".csv"), ".csv", "a name that is all extension keeps it");
    }

    #[test]
    fn an_import_takes_the_name_its_save_makes_unless_that_is_the_file_itself() {
        assert_eq!(title_for_the_page("Budget 2027.xls", "Budget 2027 (imported).xlsx").as_deref(), Some("Budget 2027.xlsx"));
        assert_eq!(title_for_the_page("Budget.ods", "Budget (imported).xlsx").as_deref(), Some("Budget.xlsx"));
        // ODS or XLS bytes in a file named .xlsx: a save under that name would overwrite it in the page.
        assert_eq!(title_for_the_page("Budget.xlsx", "Budget (imported).xlsx"), None);
        assert_eq!(title_for_the_page("BUDGET.XLSX", "BUDGET (imported).xlsx"), None);
        // A file really called that, and a title that is not an import's.
        assert_eq!(title_for_the_page("Report (imported).xlsx", "Report (imported).xlsx"), None);
        assert_eq!(title_for_the_page("Liste.csv", "Liste.csv"), None);
    }

    #[test]
    fn a_fingerprint_tells_one_file_from_another() {
        assert_eq!(fingerprint("UEsDBA=="), fingerprint("UEsDBA=="));
        assert_ne!(fingerprint("UEsDBA=="), fingerprint("UEsDBB=="));
    }

    /// The page's file for reading only: nothing opens for typing, the person is told, and the page's next file is
    /// changed as before.
    #[test]
    fn a_workbook_the_page_sends_for_reading_only_cannot_be_typed_in() {
        let only: std::sync::Arc<std::sync::atomic::AtomicBool> = Default::default();
        let inbox = crate::Inbox::default();
        let services =
            crate::Services { host_owns_documents: true, inbox: Some(inbox.clone()), host_view_only: Some(only.clone()), ..Default::default() };
        let mut app = SheetApp::new(gridcraft_engine::Session::new(), services);
        let send = |app: &mut SheetApp, name: &str, read_only: bool| {
            only.store(read_only, std::sync::atomic::Ordering::Relaxed);
            inbox.lock().unwrap().push((name.into(), b"a,b\n1,2\n".to_vec()));
            app.poll_async_opens();
        };
        send(&mut app, "Budget.csv", true);
        app.begin_edit(Some("lost".into()), false);
        assert!(app.editor.is_none(), "no draft that could never be entered");
        assert_eq!(app.toast.take().map(|t| t.0).as_deref(), Some(FOR_READING_ONLY));
        assert!(app.run("cell.set", json!({"cell": "A1", "input": "lost"})).is_err());
        assert!(!app.session.active().unwrap().is_dirty());
        send(&mut app, "Other.csv", false);
        app.begin_edit(Some("kept".into()), false);
        assert!(app.editor.is_some());
    }
}
