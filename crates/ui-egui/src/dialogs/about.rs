use super::Dialog;

/// Help ▸ About GridCraft: the app, its contributors and the AI models that helped. The credits
/// are compiled in (`crate::credits`, docs/contributors.md).
// //// Neoffice — in our builds About tells of the product alone, in the person's language: no Contributors and Models tabs (upstream's
// people, their names linked to GitHub, and the models that helped it), no "Part of ArtCraft", no link to upstream's site
// (getartcraft.com/apps/gridcraft) or community (Discord): our builds send no one to the editor of origin. The licence stays, in
// text. Upstream draws the three tabs and, on About, "A clean-room, open-source, Rust-native spreadsheet. Part of ArtCraft." and the
// site's link. `d` keeps its tab (`open_dialog("about", {"tab": …})` still takes one): every tab shows this.
pub(super) fn about(ui: &mut egui::Ui, _d: &mut Dialog) {
    let lang = crate::i18n::current(ui.ctx());
    // //// Neoffice — our builds show our product's name (NEOFFICE_PRODUCT_NAME) in place of upstream's, its channel kept (brand::rebrand).
    ui.heading(crate::brand::rebrand(crate::channel::name()));
    ui.label(lang.tr_fill("Version {version}", &[("version", crate::channel::version())]));
    if let Some(commit) = crate::channel::commit() {
        ui.label(egui::RichText::new(lang.tr_fill("Built from {commit}", &[("commit", commit)])).small());
    }
    ui.add_space(4.0);
    // //// Neoffice — upstream's sentence without "Part of ArtCraft.", and the licence in text (see above).
    ui.label(lang.tr("A clean-room, open-source, Rust-native spreadsheet."));
    ui.label(egui::RichText::new(lang.tr("Open source under MIT OR Apache-2.0.")).small());
}
