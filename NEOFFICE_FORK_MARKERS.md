# Neoffice fork markers

Map of **our** divergence from upstream (`storytold/gridcraft`) in this fork (`bvisible/gridcraft`, branch
`version-15`). Everything that can carry a comment carries a `//// Neoffice — …` marker in place:
`// //// Neoffice — …` in Rust (a bare `////` is an error for clippy), `# //// Neoffice — …` in TOML
and YAML, `<!-- //// Neoffice — … -->` in Markdown. This file holds the base of the divergence and
what cannot carry a comment.

At the next upstream merge, `grep -rn "////"` in the source plus this file give the complete
picture of what is ours and why.

- **Upstream**: `storytold/gridcraft`, branch `main`.
- **Base of the divergence**: `fc9fd456b70041e7beced6d295085b83349c3ea3`, the tag `v0.20.0` (1,166 commits after v0.19.1), merged on
  2026-12-01; the tag is off upstream's `main`, whose `684d86b7` ("Release: GridCraft v0.20.0") has the same tree and is the common
  ancestor the check finds (before: `476448d7`, the tag `v0.19.1`, merged on 2026-11-12; `30b210b4`, the tag `v0.15.0`, merged on 2026-11-02; `ac8da7d`, the tag `v0.11.1`, on 2026-10-24; `2ebdf16`, the tag
  `v0.10.0`, on 2026-10-22; `version-15` was cut on `fc45b7f`, the tag `v0.6.1`, on 2026-10-13). v0.19.1 only repairs the Flatpak
  packaging of v0.19.0 (`b7cb2c97`), which is the real version. The tag, not upstream's `main`, whose unpublished work (the
  shared craft-libs crates for XLS, OPC, CSV and encryption) is not ours yet. Move it at each upstream merge. The check works it out
  itself (the common ancestor with upstream's `main`), so this line is for the reader.

## What the fork adds

Four workflow files and the features below, all marked in place. The workflow files are new files that
carry their own `//// Neoffice — added file` header. `neoffice-nora-catalogue.yml` (by hand) exports the editor's command list and
the Nora pane's verdict on each (`allowed` in `nora_pane.rs`) for the catalogue Neoffice's server keeps for Nora.

- **What the v0.20.0 merge added to that map** (01.12.2026): upstream moved the file formats (XLS, OPC, CSV, ODS, encryption, the
  native JSON) into craft-libs crates and hosts its egui UI in craft-libs' UI runtime (`crates/ui-egui/src/framework.rs`:
  `install_headless` in `web.rs`, `before_input` and `close_path` in its frame); none of it touched our files beyond these
  conflicts, taken with both sides kept: `numfmt/src/lib.rs` (`format_value_grouped` now wraps upstream's `format_value_with`; its
  new `format_value_full`, Save As CSV/Text, keeps the comma: a saved file is the same for everyone), `engine/src/cmd/edit/cell.rs`
  (our regrouped Swiss number, then upstream's 32,767-character cap), `app/files.rs` (upstream's password to modify, see the hosted
  bullet), `backstage.rs` and `dialogs/about.rs` (`brand::rebrand(channel::name())`: upstream's name now comes from its build
  channel, Stable or Nightly), `widgets.rs` (our `tr_paragraphs` with upstream's own Enter and Escape handling of the message
  box), `tabs.rs` (see the status bar bullet), `web.rs` (upstream's `close_path`, then our Recent list kept empty under a page),
  `lib.rs` (our `brand` module beside upstream's new `capture`). `app/commands.rs`'s `alert` is `pub(crate)` upstream now: our
  marker went. `tests/it/ref_edit.rs` took upstream's loop (upstream fixed the clippy lint itself). `Cargo.lock`: see the table.
  The notices of an import (`i18n/neoffice.rs`, `IMPORT_FRENCH` and its German, Italian and Spanish tables, said paragraph by
  paragraph) follow upstream's new words: .xls is read by craft-xls and worded in `xlsx/src/xls.rs`'s `warning`, .xlsb has new
  sentences; nine went, twelve came (Haiku), and the test reads the `warning` arms too. Two .xlsb notices now come from the
  craft-xlsx crate itself (module sheets, future-record blocks skipped) and show in English: our test only reads this repository.
- **What the v0.19.1 merge added to that map**: `i18n.rs`'s `tr` asks upstream's new `translated` (the catalogs' own lookup, which its
  tests call) and then our tables; `theme.rs`'s export list carries `has_ui_bold_face`; `backstage/options.rs`,
  `dialogs/command_search.rs`, `formula_bar.rs` (`to_python` and `save` both), `engine/src/cmd/extra/data.rs` (the cell limit and
  our `base64` separator) and `numfmt/src/render.rs` took their conflicts with both sides kept. The new files are
  `apps/gridcraft-web/src/api_policy.rs`, `crates/engine/tests/stored_window_commands.rs` and, in `host_documents.rs`, two tests;
  `crates/math/src/lib.rs` has a marked hunk (the negation slash).
- **Where our code sits since the v0.15.0 merge**, which split upstream's files into modules (`grep -rn "////"` finds each):
  `ui-egui/src/lib.rs` (module lines, `UiState::nora_pane`, `SheetApp` fields, `hidden_from_a_host`), `services.rs` (the
  `Services` fields of the host and of Nora, `NoraInbox`), `app.rs` (constructor, the Nora pane in the layout),
  `app/commands.rs` (`run`'s guard, `ui.nora`, the dialogs the host does not offer, `open_backstage`), `app/files.rs` (the VBA
  notice, the inbox's guard, AutoSave), `theme/font_setup.rs` (the browser build's fonts, `has_ui_bold_face`),
  `ribbon/title_bar.rs`, `ribbon/view.rs`, `dialogs/*.rs`, `backstage/options.rs`, `engine/src/cmd/edit/cell.rs`
  (typed Swiss numbers), `engine/src/cmd/extra/data.rs` and `extra.rs` (Get Data's `base64`). `selection_statistics` in
  `tabs.rs` is upstream's English form, kept for upstream's tests; the status bar draws `selection_statistic_values`.
  `alert` (`app/commands.rs`) and `submit_print` (`app/print.rs`) are `pub(crate)` for `hosted.rs` and `nora_pane.rs`.
- **The browser build's fonts** (`crates/ui-egui/build.rs`, `web_fonts`; `theme/font_setup.rs`): Carlito for the cells and
  Inter for the interface, embedded from `CRAFT_FONTS_DIR` (`neoffice-web.yml`), beside upstream's own embedding of the
  same checkout (BIZ UDPGothic, NanumGothic and the Noto symbol faces, and since v0.19.0 Noto Sans Arabic, in required mode).
  The workflows pin craft-fonts at `aced4137`, which has both sets. **Upstream's own gate pins `b076417` (Devanagari for Hindi)
  since then, and that revision no longer holds Carlito or Inter** (the Latin sets left craft-fonts' tree): do not follow it
  while `web_fonts` reads `carlito/` and `inter/`; `aced4137`'s manifest has every face upstream requires. Equations are drawn
  with the `math*` families, which in the browser build have no system maths font to load: they fall back to egui's bundled
  faces and Hack (a glyph no face has shows as a `[?]` box). Seen at the v0.19.1 merge, in the browser: ∈ ∪ ∀ ≈ ≥ ∂ ≤ ∑ ∫ √ ∞
  α π ± × are drawn; `\neq`, `\not=` and `\ne` drew a box over the equals sign (see the equations bullet below), and any other
  glyph egui's faces lack stays a box (Carlito and Inter lack ∈ ∪ ∀ ∃ ∇ ⊂ ∘ ⟨ ℝ too; not checked one by one).
- **Equations: the negation slash** (`crates/math/src/lib.rs`, `glyph`, marked, with a test): RaTeX lays a negated relation out as the
  relation and KaTeX's negation slash, the private-use code point U+E020 of its Main font, with no width. No font a painter has holds
  it (the desktop's system maths fonts either: upstream draws a box there too; adding the interface or the cell face to the
  equation chains was tried and drew those fonts' own private-use glyph instead). `glyph` draws an ordinary `/` 0.14 em in, as RaTeX
  composes `\notin`. Other negations RaTeX makes of one glyph of KaTeX's AMS font (`\nleq`, `\nless`…: private-use codes of its own)
  are not handled.

- Upstream's `house-rules.yml` (v0.19.0, a shared craft-common-actions workflow on its AGENTS.md and CLAUDE.md) is disabled
  through the API like the others. So are the four v0.20.0 brought, right after the push of the merge: `notify-services.yml` (on every
  release event, which our `neoffice-web.yml` makes, it would call upstream's craft-common-actions to tell ArtCraft's services, with
  a secret this fork does not have), `nightly.yml` and `nightly-sign.yml` (upstream's nightly channel, guarded on its repository) and
  `lockfile.yml` (its `actions.lock` check, on pushes to `main`).
- `.github/workflows/neoffice-web.yml`: builds the browser version on a GitHub runner, started by
  hand, with the packaging script upstream's own release job runs. Upstream's workflows are
  disabled on this fork, because they need upstream's signing secrets (each new one is disabled through the API right
  after the merge that brings it: `nix.yml` with v0.10.0, `sonarcloud.yml`, which hands the secrets to a mutable
  upstream ref, with v0.11.1).
- `.github/workflows/neoffice-markers.yml`: fails a push to `version-15` when a change to
  upstream's code since the common ancestor carries no marker.
- `.github/workflows/neoffice-ci.yml`: runs upstream's own quality gate, `cargo xtask ci`, on a
  GitHub runner (by hand, or on a push that touches code), because the maintainer's Mac has too
  little disk to run it for every change.
- **The host bridge of the browser build** (new file `apps/gridcraft-web/src/host.rs`; marked changes in
  `apps/gridcraft-web/src/web.rs`, `apps/gridcraft-web/src/main.rs` and the web-sys features of
  `apps/gridcraft-web/Cargo.toml`): the `postMessage` contract of a page that frames the editor
  (`?host=parent`, same origin), the one upstream's GridCraft (its `main`, commit `6e2caa9`) and
  PdfCraft already use, so one host page (the Drive of the Suite, NeoDesk's window) drives every Craft
  editor: `gridcraft:ready`, `gridcraft:open` (a workbook to edit), `gridcraft:save` (every file the
  editor would download), `gridcraft:dirty` and `gridcraft:failed`, plus `?author=` (the name that signs
  notes and comments). Ours on top of upstream's: `gridcraft:saved` (`ok: false` marks the workbook
  unsaved again and says why in the message bar; a parent that never answers leaves it saved, as
  upstream's does), the same-origin check when the bridge starts (upstream's starts for any frame, then
  posts to nobody when the parent is of another origin), and a file that could not be posted counts as a
  refused save (upstream only logs it). Without `?host=parent` the editor behaves as before. What counts
  as saved and what a refusal does is plain Rust, tested off wasm (`host.rs` is built for `cfg(test)` too).
  Upstream added its own `host.rs` in v0.7.0 (#237), a subset of ours (same messages and `?author=`). At the
  v0.10.0 merge ours replaced it whole (its header says so) and upstream's `query_param` left `web.rs` (a marked
  line: ours is in `host.rs`). Since v0.11 upstream keeps the browser build's preferences in `localStorage`
  (`apps/gridcraft-web/src/prefs.rs`): under a hosting page they are restored first, then the page's choices apply
  (marked lines in `web.rs`): the name stored on an earlier visit does not sign (perhaps someone else's on a shared
  browser) and `?author=` is never stored over it (upstream's `keep_user_name`), the page's file names are kept out of
  the stored Recent list, and the Nora pane is open exactly when the page offers Nora. At a later merge, read upstream's changes to its file
  (`git diff <old base> <new tag> -- apps/gridcraft-web/src/host.rs`) and carry them over by hand; in `web.rs`,
  `main.rs` and `Cargo.toml` keep our calls (`Bridge::requested`, `connect`, `ready`, `sync(app, ctx)`).
  **Since v0.19.0 upstream's bridge is the `craft-web-host` crate's** (storytold/craft-libs): the same messages, a second transport
  (`data-host="page"` on the canvas, DOM `CustomEvent`s, no iframe), `apps/gridcraft-web/src/hostmode.rs` for the name of a
  nameless open, and a 512 MiB limit on a file the page sends. We keep ours, whole: it has what the crate's does not
  (`gridcraft:saved`, a refused save never looks saved, the file's id, the same-origin check, no write in clear), so the merge
  deleted `hostmode.rs` (the rule it held is in our `wire::listen`: a nameless open is `Book.xlsx`) and `craft-web-host` is not a
  dependency of `apps/gridcraft-web/Cargo.toml` (a marked comment there). A page that sets `data-host="page"` on the canvas gets
  the plain editor with downloads, as a page with no `?host=parent` does. Carry upstream's changes over by hand only when they
  change a rule (the open limit is not one for our same-origin parent; add it if the page ever sends a file it did not make).
  **v0.20.0** gave `gridcraft:save` an `export` field (`true` for every file but the `.xlsx` workbook: the page stores it apart and
  never in the workbook's place; `saveAs` stays `false`), in a new `apps/gridcraft-web/src/host_save.rs` beside its crate's bridge.
  The field is carried over into our `host.rs` (`is_export`, sent with `saveAs: false` by `hand_over`, a test); the rest of that
  file is the rule our `Ledger` already has (only a workbook's receipt marks it saved), so the merge deleted `host_save.rs` as it
  deleted `hostmode.rs`. The Drive's page (`craftSave.js` of the Suite) already tells an export by its extension.
- **No page command API where a page hosts the editor** (new file `apps/gridcraft-web/src/api_policy.rs`; marked lines in
  `apps/gridcraft-web/src/web.rs` and `main.rs`; tests in the file itself and in the browser): since v0.18.0 upstream puts
  `window.gridcraft` (`craft-web-api`, `api.rs`: `request`, `execute`, `commands`, `docInspect`, `uiInspect`, `screenshot` over
  the control channel) on every page, which lets any script of the page, or a same-origin page that frames the editor, run any
  command of the engine past the guards below. `web.rs` installs it only when `api_policy::offered` says so: not when our bridge
  is up (`?host=parent` framed by a page of the same origin), not when the canvas carries `data-host` (upstream's own way to
  host the editor). Without a page, the plain browser app keeps upstream's API. `app.control_rx` stays empty without it: no
  control channel exists in a hosted editor.
- **The French line of the bridge's message** ("Couldn't save {name}: {error}"): new file
  `crates/ui-egui/src/i18n/neoffice.rs`, which `Language::tr` falls back to after upstream's French
  catalog (two marked lines in `crates/ui-egui/src/i18n.rs`). Every other language has it too, in the same
  file, asked after its own catalog (a third marked line, added with the Nora pane below).
- **No more corrections of upstream's French catalog**: until the v0.10.0 merge, `neoffice.rs` held a table
  (`FRENCH_FIXES`, asked before the catalog) with the 172 values upstream gave in storytold/gridcraft `c59e942`, for
  the entries of v0.6.1's `fr.rs` that read as the French of another string. v0.10.0 has that commit: 169 values
  are the same, the other three (`Options|General`, `Options|Save`, `Sheet Options|View`) were ours with their key's
  context, which upstream writes without it, so nothing on screen changes. The table went at that merge. What stays
  is a marked hunk in `i18n.rs` (test `a_key_s_context_never_shows`): `Language::tr` shows a translated
  `context|label` key's label alone, as it already did when falling back to English.
- **Cmd/Ctrl+S while a cell is being edited** (marked in `crates/ui-egui/src/formula_bar.rs`; tests in the
  new file `crates/ui-egui/tests/save_while_editing.rs`): the grid's keyboard handler ignores every key
  while an edit is open, and only the desktop app's menu bar carried the shortcut then, so in the browser
  build Cmd+S did nothing while a cell was being typed (the title bar's Save button, which commits the
  cell first, worked). The cell editor now commits the draft and saves, as the text-box editor already
  did. Drop it when upstream fixes the same.

- **No Discord link in the About dialog** (`crates/ui-egui/src/dialogs.rs`, one marked line): the link to upstream's
  community is not shown, for everyone who uses this build. The native menu's entry (`apps/gridcraft/src/native_menu.rs`)
  belongs to the desktop application, which this fork does not build: it stays as upstream has it.

- **About links to nothing of the editor of origin** (2026-12-01; `crates/ui-egui/src/dialogs/about.rs`, marked): no
  Contributors and Models tabs (upstream's people, linked to GitHub, and its models), no "Part of ArtCraft", no link to
  `getartcraft.com/apps/gridcraft` (a tester's click opened it from the Drive); the licence stays, in text, and every line is in
  the person's language. A test in `crates/ui-egui/tests/it/interaction.rs` (marked). No link opens in the editor's place either:
  the new file `apps/gridcraft-web/src/links.rs` (called at the end of `WebShell::ui`) sends every link of a pass to a tab of
  its own (egui's hyperlinks open in the same tab unless a modifier key is held).

- **Upstream's words left in English, in four languages** (2026-12-01, `crates/ui-egui/src/i18n/neoffice.rs`, `INTERFACE_FRENCH`
  and its German, Italian and Spanish tables, Haiku): the cell menu's, the password window's (its sentences through `tr_fill` in
  `dialogs.rs`, marked), About's, the AutoFilter list's (`tr` calls added in `grid/menus.rs`, marked), Paste Special's, the Data
  tab's Advanced and Slicer, File › Options' and the new WordArt's text (`wordart.rs`, marked, passes the translated default text).
  A language's own catalog still wins; a test holds the four tables.

- **A hosting page opens the workbooks** (`Services::host_owns_documents`, set by `apps/gridcraft-web/src/host.rs`, so
  only when a page frames the editor with `?host=parent`): the editor does not bring another workbook in beside the
  page's, or close it. `file.new`, `file.open` and `file.close` are refused with a message (`run` in
  `crates/ui-egui/src/app/commands.rs`, the list is `hidden_from_a_host` in `lib.rs`), the File menu has no Home, New,
  Open or Close and a request for those pages shows Info (`backstage.rs`, `open_backstage`), the "More commands" menu has
  no New or Open (`ribbon/title_bar.rs`), and a file dropped on the editor is not taken (`apps/gridcraft-web/src/web.rs`);
  the file the page hands over still opens (the inbox lifts the guard for it). **The windows too, since v0.13** (one window
  per workbook): `view.newWindow`, `view.arrangeAll`, `view.switchWindows`, `view.hideWindow`, `view.unhideWindow` and every
  `window.*` command (`activate`, `close`, `list`) are refused the same way, because a second window, a hidden one or a closed
  last window leaves the page without its workbook in view (an editor with no workbook starts a blank one); the View tab
  draws no New Window, Arrange All or Switch Windows (`ribbon/view.rs`) and the command search does not list them.
  Upstream's macros cannot reach the workbooks either way: their policy denies `file.*`, `window.*` and the window commands
  in a macro step (`engine/src/macros/policy.rs`). **Except two, which v0.17's form buttons made reachable**: a button's command
  runs inside the engine (`control.press`, through that policy), below `SheetApp::run`'s guard, and the list let
  `view.switchWindows` and `view.arrangeAll` through (a stored script's list, `cmd/extra/scripts.rs`, let `view.arrangeAll`
  through). Both lists now deny them (marked lines in `macros/policy.rs`, its test, and `scripts.rs`; drop them when upstream
  does the same). v0.20.0's test `a_form_button_window_switch_keeps_the_incoming_filter_edits`
  (`ui-egui/tests/it/cascading_filter_values.rs`) assigns `view.switchWindows` to a button: it is `#[ignore]`d here, marked. Tests: `crates/engine/tests/stored_window_commands.rs` (a button, a forged button and a stored script, for every
  command that reaches another workbook or window) and, in `host_documents.rs`, a sweep that runs every command of the engine in
  a hosting editor, directly and as a button's action, and checks that the page's workbook is still the only one, in its window.
  New test file `crates/ui-egui/tests/host_documents.rs`; the French line of the message is in
  `i18n/neoffice.rs`. Every other build behaves as before.
  Two things still reach a file there, and stay on the page's workbook (new file `crates/ui-egui/src/hosted.rs`, marked lines
  in `lib.rs`: the module, `Services::pick_import_async`, the `host_protected_file` and `imports` fields of `SheetApp`, the
  guard in `run`, the inbox, `open_dialog` and `logic`; tests in `crates/ui-egui/tests/host_documents.rs`):
  - **the page's workbook has a password**: the inbox asks for it with the `openPassword` dialog, as for a file opened
    without a page, and the guard lets the dialog's `file.open` through for that file only, told from any other by a
    fingerprint of its bytes. The password goes to `file.open` and nowhere else: the bridge never sees it. GridCraft
    cannot write an encrypted workbook, so that workbook is **never handed back to the page** (the Drive would replace
    the encrypted original with a copy in clear): Save, Save As, the title bar's Save and Nora's save send nothing
    (`open_dialog`'s `saveAs`, the field `host_encrypted_original`; `save` in `nora_pane.rs`), a message bar says why
    (one string, translated in `i18n/neoffice.rs` by Haiku), and the workbook stays marked as changed. Exports (PDF,
    CSV, web page) still go to the page: they are other files and replace nothing.
  - **the page's workbook is reserved by its author** (a password to modify, upstream's since v0.20.0: `file.open` answers
    `MODIFY_PASSWORD_REQUIRED` and the `openPassword` dialog asks for that password or a Read Only open). The inbox remembers the
    file's fingerprint for that dialog too (`app/files.rs`, marked), and the guard lets its `file.open` through with
    `modifyPassword` or `readOnly` as with `password` (`opens_the_pages_protected_workbook`). With the password the workbook is the
    page's as any other and goes back to it; **opened read-only it never does** (upstream's own rule for a file on disk: a
    read-only open never saves over its reserved file): `host_read_only_original` (`lib.rs`, `app.rs`), `keeps_the_pages_original`
    and `refuse_to_save_over_the_pages_original` in `hosted.rs`, Save, Save As, the title bar's Save and Nora's save send nothing and
    a message bar says why (one new string, translated in `i18n/neoffice.rs` by Haiku). Exports and Nora's e-mail copy still go: a
    read-only copy replaces nothing. Test: `the_pages_reserved_workbook_opens_with_its_password_to_modify_or_read_only`.
  - **`ui.window.close`** (v0.20.0: the close button of a frameless desktop window, as a command) is in `hidden_from_a_host`: the
    browser ignores the command (eframe's web runner closes nothing), and the page's window is never the editor's to close anyway.
    Test: `a_hosting_page_s_window_is_never_closed_by_the_editor`.
  - **AutoSave** (a preference upstream keeps since v0.11, `UiState::autosave`) never saves under a hosting page (one
    marked condition in `app/files.rs`): its direct `file.save` would skip the guards of File › Save; the page's workbooks
    have no file path, so it never fired there anyway.
  - **Data › Get Data** (and `data.getData` or `data.fromTextCsv` without a file, which ask for one): the browser's picker
    for a text, CSV or JSON file (`apps/gridcraft-web/src/host.rs`, a picker of its own whose file never reaches the inbox
    of the page's files) and the file imported into the page's workbook, in a new sheet named after it, as Excel's Get
    Data does. Upstream's opened it as a second workbook beside the page's. For that, the engine's `from_csv`
    (`crates/engine/src/cmd/extra.rs`, marked) takes a file's bytes as `base64` and finds their separator as File › Open
    finds a CSV's (comma, semicolon or tab) unless `delimiter` names it; `text` and `path` keep upstream's comma.

- **A workbook without a styles part opens without a warning** (`crates/xlsx/src/read.rs`, one marked hunk; tests in the
  new file `crates/xlsx/src/tests/optional_parts.rs`, a marked `mod` line in its `tests.rs`): ECMA-376 makes the part
  optional and Excel opens such a file silently, but upstream warned "no styles part", which the editor shows in a message
  box at every open (files that a mail or a script writes often have none). A styles part the workbook names and lacks
  still warns. Drop it when upstream stops warning.

- **The account button of the title bar** (new file `crates/ui-egui/src/account.rs`, one marked line in `lib.rs` and
  one in `ribbon/title_bar.rs`; new test file `crates/ui-egui/tests/account_button.rs`): at the right end of the
  title bar, the button WordCraft has there, so the four editors show the person the same way: a round badge in the
  accent colour, a square of the bar's control height, with up to two initials (the first letters of the words of
  `Prefs::user_name`, the name a hosting page passes as `?author=`) and the name, nothing else, as the hover text.
  It shows only when a name is known: not while the name is blank or the engine's placeholder ("GridCraft User").
  GridCraft's theme has no colour for text on the accent: the initials are white on the light theme's green and
  the title bar's grey on the dark theme's light green (white would read at about 2:1 there). No new text.

- **Nora and the 21 commands v0.19.1 added** (the pane's export, `gridcraft-cli commands --json` and `allowed`: 364 commands before, 385 now,
  58 refused): refused because their family is not on the list: `control.assign`, `control.format`, `control.list`, `control.press`,
  `control.setValue` (form controls: a button runs a command), `equation.edit`, `python.set`, `python.output` (Python cells: the code is
  stored, nothing runs). Played: `data.solverLoadModel`, `data.solverReset`, `data.solverSaveModel`, `formulas.traceError`,
  `insert.button`, `insert.equation`, `insert.slider`, `insert.spinButton`, `range.move`, `selection.nextCorner`,
  `view.showHorizontalScrollBar`, `view.showVerticalScrollBar`, `view.showSheetTabs` (display options saved with the workbook).
  A button Nora inserts runs its command through the macro policy, which refuses the file, window and automation families.
- **The Nora assistant pane** (Neoffice's assistant, in a pane at the right of the window, the one WordCraft has, so
  the same Nora works in every editor), off until File › Options › Assistant or the `ui.nora` command turns it on; the
  browser build turns it on by itself when the page offers Nora. It is built on `craft-nora` (the conversation with
  Nora, no I/O) and `craft-nora-ui` (the egui panel), two crates of Neoffice's `craft-libs` fork that depend on egui
  only, at WordCraft's revision. New file `crates/ui-egui/src/nora_pane.rs` (the pane, the conversation, Nora's
  document actions and their tests); marked changes in `Cargo.toml` and `crates/ui-egui/Cargo.toml` (the two
  dependencies), `crates/ui-egui/src/lib.rs` (the `nora_pane` preference, the `ui.nora` command, `Services::nora_http`
  and `Services::nora_inbox` for the host's connection, the pane's state, the pane in the layout, outermost at the
  right), `crates/ui-egui/src/backstage.rs` (the checkbox in Options) and `crates/ui-egui/src/control.rs` (`ui.nora` in
  the command list). Without a host connection the pane says that Nora isn't available and offers no text box. With
  one, what Nora asks for in the workbook is played with the engine's commands, the ones the MCP tools run
  (`Session::execute`), once what the person is typing (a cell, a text box) is entered: the commands of the
  workbook's families only (an allow-list, so `file.`, `app.`, `window.`, `ui.`, `automate.`, `macro.` (v0.15's recorder,
  editor and debugger) and any family a later version adds are refused) and none of the person's inside them (the
  interface's settings, `view.statusBar` among them since v0.15, the pen, the eraser and the format painter, the windows,
  Undo and Redo). The Solver (`data.solver`, `data.solverReport`) is allowed: it works on the page's workbook only, with no
  file and a bounded number of trials; a request that would type a defined name into the cell being edited
  (`formulas.pasteName`) needs the person, nothing that reaches a file or carries a password, nothing that
  would open a dialog; a failed action leaves the workbook, its history and its revision as they were, a reading is no
  change (an action that leaves the revision where it was answers `"changed": false`, from which craft-nora 9d28340
  keeps nothing for the Undo either; a batch's results then come in an object, under `results`), and the pane's Undo
  takes back a whole change only while the workbook's revision is still the one the change
  left (the person's own Undo puts back the very workbook a step restores, so the steps alone can't tell). Her words
  are translated in `crates/ui-egui/src/i18n/neoffice.rs`, every language (French included, since the v0.10.0 merge
  asked like the others, and Serbian, which v0.7.0 added), which `Language::tr` asks after each catalog (one marked
  line in `crates/ui-egui/src/i18n.rs`). `neoffice.rs`'s `table` and the pane's `describer` and `error_worder` match
  every `Language`: a language upstream adds does not compile until it has its table (Haiku translates it; v0.11 added
  Greek, Turkish, Polish, Italian, Ukrainian, Vietnamese, Dutch and Romanian). Three of the pane's buttons are asked
  as `Nora|Allow`, `Nora|Undo` and `Nora|Stop`: upstream's catalogs translate the bare words for other places (Japanese
  `Allow` is data validation's "type of input value") and a catalog wins over our tables; the context never shows.
  The browser build connects the pane with WordCraft's transport (new file `apps/gridcraft-web/src/nora.rs`, its
  decisions plain Rust tested off wasm as `host.rs`'s, the browser part in its module `wire`; marked changes in
  `apps/gridcraft-web/src/web.rs`, `apps/gridcraft-web/src/main.rs` and the web-sys features of
  `apps/gridcraft-web/Cargo.toml`, and a re-export in `crates/ui-egui/src/lib.rs`): a page that asks for it with
  `?nora`, or that offers `window.gridcraftNoraCall(path, body)` (Neodesk, which calls with the person's credential),
  gets the pane open and connected; every other page behaves exactly as before. The calls go to the page's own
  origin: a URL's `?nora=<origin>` is taken only when it is that origin, or a loopback one from a loopback page (the
  workshop's mock server); another origin in the URL is ignored (the pane still connects, to the page's own origin,
  the instance's Nora, and the console says why); any other origin only the hosting page sets, in
  `window.gridcraftNora`, and the page's session (its CSRF token, the headers of `window.gridcraftNora`) goes to its
  own origin only. The same rule holds for every editor.
- **The Nora pane redone, 2026-11-05** (`craft-nora-ui` at `7bc770d`: the Neoffice design system's look, Nora's sphere, what she is
  doing in words, and a microphone). The panel now draws its own canvas, head and close button, so `nora_pane::pane`
  (`crates/ui-egui/src/nora_pane.rs`, our file) gives it a frame with no fill and no margin, only a line, drops the old title row
  and reads the panel's close request; the editor's colours are no longer passed (`style` is gone, and with it the only reader of
  `theme::has_ui_bold_face`, `crates/ui-egui/src/theme/font_setup.rs`, kept for now). Dictation is offered only where the host says it
  carries a recording to the server: `Services::nora_dictation` (`crates/ui-egui/src/services.rs`), set from
  `window.gridcraftNoraDictation` on the page or the page that frames the editor (`apps/gridcraft-web/src/nora.rs`, `host_flag`); the
  session is told the interface language for it. While the window is hidden eframe runs no frame, only `logic`:
  `SheetApp::logic` (`crates/ui-egui/src/app.rs`) calls `nora_pane::pump_hidden`, so that Nora's queue is read and her actions played
  (`drive` reads the page's clock). New strings in every table of `crates/ui-egui/src/i18n/neoffice.rs` (French from Neoffice,
  the others by Haiku), among them `Nora|Cancel` for the microphone's Cancel: upstream's catalogs have no entry for the bare
  word in French and most other languages.
- **The browser build's URL flags read as URL parameters** (new file `apps/gridcraft-web/src/flags.rs`, marked changes
  in `apps/gridcraft-web/src/web.rs`): `?webgl`, `?sample`, `?nora`, `?locale` and (v0.15.0) `?chrome` are read by the
  browser's `URLSearchParams`, as the host bridge reads its own; upstream's `?chrome=` called its `query_param`, which is not
  in this web build. Upstream looks for the words anywhere in the query, so `?nora=https://sample.example`
  opened the sales sample. Drop it when upstream reads its flags as parameters.

- **Our product's name in our builds** (new file `crates/ui-egui/src/brand.rs`): `brand::name()` is
  `NEOFFICE_PRODUCT_NAME` when the build sets it (only the build step of `neoffice-web.yml`: `NeoGrille`), upstream's
  name otherwise, so upstream's builds and every test run are unchanged. `Language::tr` passes its result through
  `brand::rebrand`, which swaps the whole word `GridCraft` in every language (the Help tab's About button, its
  tooltips) without touching the tables; the message box shows its default title `GridCraft` through
  `brand::alert_title` (`widgets.rs`, one line for the fourteen alerts); the About and Start dialogs, File › Account, the Agent Control
  and Macros texts, the VBA notice and the page that failed to start call `brand::name()` (marked lines in `lib.rs`,
  `i18n.rs`, `widgets.rs`, `dialogs.rs`, `backstage.rs` and `apps/gridcraft-web/src/web.rs`). The page title and the loading text are
  ours in `apps/gridcraft-web/index.html`. Stored or compared names (storage folders, `GridCraft User`, `gridcraft:*`
  messages, `ai.storyteller.*`) and the native app (window title, macOS menu) keep upstream's.

- **The thousands separator follows the editor's locale** (new file `crates/ui-egui/src/number_locale.rs`; marked lines in
  `crates/numfmt/src/lib.rs`, `crates/numfmt/src/render.rs`, `crates/numfmt/src/tests.rs`, `crates/ui-egui/src/lib.rs`,
  `apps/gridcraft-web/src/flags.rs`, `apps/gridcraft-web/src/web.rs` and `apps/gridcraft/src/main.rs`): `#,##0.00` asks for
  the locale's separator, as Excel takes it from the regional settings, and a Swiss locale (`fr-CH`, `de-CH`, `it-CH`,
  `rm-CH`, `de-LI`; the hosting page's `?locale=`, else the browser's or the system's) shows `CHF 5'478.45`; every other
  keeps the comma, the decimal point stays a point. Only what is shown changes (`numfmt::format_value`, through
  `set_display_grouping`): `TEXT()` and the saved workbook are the same for everyone. **What is typed back that way is
  a number** (new file `crates/engine/src/locale_input.rs`, a marked `mod` line in `crates/engine/src/lib.rs`, marked
  lines in `input_to_cell` of `crates/engine/src/cmd/edit.rs` and in `crates/engine/src/display.rs`; test file
  `crates/engine/tests/swiss_input.rs`): in a Swiss editor `5'478.45`, `-1'000` or `1'234'567.5` (apostrophes, or the
  typographic U+2019, grouping the whole part in threes) is read as the same entry with commas, so it gets upstream's
  automatic `#,##0` or `#,##0.00`; `12'3` and a leading apostrophe stay text, and a text cell that would read back as a
  number starts editing with the `'` that keeps it text. Every other locale reads an apostrophe as text, and nothing
  computed (`VALUE()`, arithmetic on text) depends on the locale. v0.19.0 rewrote `numfmt/src/render.rs` (one built-in table,
  `calendar.rs`): the four places that write a thousands separator in it (`fill_int` three times, `with_commas`) were marked again
  by hand, along with the `GROUPING` cell on top of the file. **Watch the next merge**: v0.19.0 added `core::region` (M12, 20
  regions, among them the four Swiss ones with the apostrophe, typed and shown), which in v0.19.1 is data only (`Workbook::region`
  is read by nothing yet). When upstream wires it, its Swiss region will do what `number_locale.rs` and `locale_input.rs` do here:
  keep one of the two, not both. "Set precision as displayed" (`NumberFormat::round_as_displayed`) works on the number, never
  on the shown text, so the separator does not reach it.

- **The status bar in the editor's language** (since v0.20.0 upstream translates the six labels itself, `Language::tr(label)` then
  `": value"`, and leaves out the statistics that do not fit (#4187); `selection_statistics` is no longer for tests only: it asks
  our `"Label: {value}"` sentence first, then upstream's form, so French keeps `Somme : 19` and Excel's `Nb (non vides)` and the
  languages we have no sentence for get the catalogs' labels instead of English) (marked lines in `crates/ui-egui/src/tabs.rs`, `status_bar` and
  `selection_statistic_values`; the strings in
  `crates/ui-egui/src/i18n/neoffice.rs`; test file `crates/ui-egui/tests/status_bar_language.rs`): upstream writes Sum, Count and
  Average, the macro and circular-reference notices and the zoom buttons' tooltips in English. They are asked from `Language::tr`,
  with Neoffice's translations in French, German, Italian and Spanish (Haiku; every other language shows upstream's English, and a
  language's own catalog still wins), and the view buttons' tooltips use the ribbon's labels, which the catalogs translate.
  Sum and Average are shown in the number format of the selection's first numeric cell, as Excel shows them (upstream:
  the active cell's, so CHF amounts selected from a General cell or a label read `927.4083333333`); a General one keeps
  upstream's display (`first_numeric` in `tabs.rs`, marked). Since v0.15 the bar shows up to six statistics, chosen in its
  context menu (`view.statusBar`); the three that upstream added (Numerical Count, Minimum, Maximum) are in English
  in every language, and so are the menu's labels in the languages whose catalog lacks them.

- **A workbook open for reading only** (26.12.2026): the page that frames the editor sends `readOnly: true` with a file the person may only
  view, and the editor refuses every change; reading, finding, copying, zooming and exporting stay. Before, they could type, and nothing
  was kept. In the engine: `crates/engine/src/lib.rs` (`Session::view_only`) and `cmd.rs` (`VIEW_ONLY`, `CommandSpec::available`); upstream has no such state (the read-only open of a workbook reserved by its author is another thing: that one is changed here and saved elsewhere). What an Undo would take back is refused; a view, a zoom or another sheet stay, and leave nothing to save.
  In the window: `Services::host_view_only`, `crates/ui-egui/src/hosted.rs` (`refuses_to_edit`), asked by the cell editor, the text boxes, the header and footer, and the filter menu. Tests: `crates/engine/tests/view_only.rs`, `hosted.rs`.
- **A ready request to file the workbook** with a customer or a project, last on Nora's empty page, only when the page named the file
  (`pane_words` of `crates/ui-egui/src/nora_pane.rs`, 26.12.2026).

## Files that cannot carry a comment

| File | Why it is ours |
|---|---|
| `Cargo.lock` | Lists `craft-nora` and `craft-nora-ui` (git, from Neoffice's `craft-libs` fork, `9b86b0e` since 26.12.2026) for the Nora pane, and has no `craft-web-host` (see the host bridge above). On a merge conflict, take upstream's file and run `cargo metadata`: cargo writes our two entries back and drops that crate. Since v0.20.0 also `url` 2.5.9 and `form_urlencoded` 1.2.3 (`cargo update -p url --precise 2.5.9`): upstream's lock has `url` 2.5.8 (RUSTSEC-2026-0592), a build dependency of the Windows printing crate (`winprint`), in no browser build; drop the line when upstream's lock moves past it. `zip` is upstream's 9.8.2 only since v0.20.0 (3.0.0 and 9.1.0 before: GHSA-m665-v7pm-7grj). |
