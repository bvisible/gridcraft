// //// Neoffice — added file (no upstream equivalent): a workbook the hosting page opened for a person who may only read it.

use gridcraft_engine::cmd::VIEW_ONLY;
use gridcraft_engine::core::CellRef;
use gridcraft_engine::{Session, command_specs};
use serde_json::json;

fn book() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("cell.set", json!({"cell": "A1", "input": "12"})).unwrap();
    s.execute("home.insertSheet", json!({"name": "Second"})).unwrap();
    s.execute("sheet.activate", json!({"index": 0})).unwrap();
    s.view_only = true;
    s
}

#[test]
fn what_an_undo_would_take_back_is_refused() {
    let mut s = book();
    for (id, params) in [
        ("cell.set", json!({"cell": "A1", "input": "13"})),
        ("home.bold", json!({})),
        ("edit.clearContents", json!({})),
        ("home.insertSheet", json!({"name": "Third"})),
    ] {
        let error = s.execute(id, params).expect_err(id).to_string();
        assert!(error.contains(VIEW_ONLY), "{id}: {error}");
    }
    let d = s.doc().unwrap();
    assert_eq!(d.wb.sheet(0).unwrap().value(CellRef::new(0, 0)).display(), "12");
    for spec in command_specs().iter().filter(|c| c.undoable) {
        assert!(!spec.info(&s).enabled, "{} is greyed", spec.id);
    }
}

#[test]
fn reading_moves_searches_copies_and_zooms_without_leaving_anything_to_save() {
    let mut s = book();
    for (id, params) in [
        ("selection.set", json!({"cell": "A1"})),
        ("edit.copy", json!({})),
        ("edit.find", json!({"what": "12"})),
        ("view.zoom", json!({"percent": 150})),
        ("sheet.next", json!({})),
        ("sheet.previous", json!({})),
    ] {
        s.execute(id, params).unwrap_or_else(|e| panic!("{id}: {e}"));
        assert!(!s.doc().unwrap().is_dirty(), "{id}: nothing to save");
    }
}
