//! Help ▸ Home screen, also shown at startup: start a graph from a template, open a package or a
//! recent one, and find the tutorials, documentation and community

use waraq_ui::choice::Checkbox;
use waraq_ui::contract::{Bind, Props as _, Show as _, ShowContainer as _};
use waraq_ui::dialog::Dialog;
use waraq_ui::display::{Shade, Text};
use waraq_ui::runtime::commands::CommandRef;
use waraq_ui::shell::{RecentFile, RecentSort, RecentView, StartAction, StartLayout, StartLink, StartPlace, StartScreen};
use waraq_ui::style::TypeRole;
use egui::Ui;

use crate::MaterialWaraqApp;
use crate::i18n::tr;
use crate::template_card::TemplateCard;

/// The links down the left side, under their headings: (heading, [(label, Help menu id)])
const LINKS: [(&str, &[(&str, &str)]); 2] = [
    ("Learn", &[("Tutorials", "ui.help.tutorials"), ("Documentation", "ui.help.docs"), ("What's new", "ui.help.news")]),
    ("Community", &[("Report a bug", "ui.help.bug"), ("All Waraq apps", "ui.help.apps"), ("Account and licence", "ui.help.account")]),
];

/// Home as a tool window over the start screen: it leaves the app usable behind it, and closes on every action it runs
pub(crate) fn show(app: &mut MaterialWaraqApp, ui: &mut Ui) {
    let templates = app.thumbs.templates(ui.ctx());
    let source = crate::thumbs::TemplateSource;
    let cards: Vec<waraq_ui::shell::Template> = crate::template_card::cards().iter().map(crate::template_card::template).collect();
    // The links run the Help menu's commands, so Home and the menu open a page the one way automation also reaches.
    // "Learn" leads the rail's links and "Community" its footer; the rail shows no group headings
    let [(_, learn), (_, community)] = LINKS;
    let link_rows = |rows: &[(&'static str, &'static str)]| -> Vec<StartLink> {
        rows.iter().map(|&(label, id)| StartLink::command(tr(label), None, CommandRef::new(id))).collect()
    };
    let (links, footer_links) = (link_rows(learn), link_rows(community));
    // Production lists no recent packages in the browser, where a path cannot be opened again.
    #[cfg(not(target_arch = "wasm32"))]
    let recent: Vec<RecentFile> = app.ui.recent.iter().map(|path| RecentFile::new(path, file_name(path))).collect();
    #[cfg(target_arch = "wasm32")]
    let recent: Vec<RecentFile> = Vec::new();
    let version = format!("{} {}", tr("Version"), materialwaraq_engine::VERSION);
    let show_home = &mut app.ui.prefs.show_home;

    // Home fills the window (a start screen, not a small floating box), leaving a margin so the app shows behind it
    let home_size = (ui.ctx().content_rect().size() - egui::vec2(24.0, 24.0)).max(egui::vec2(640.0, 420.0));
    let mut open = app.ui.windows.home;
    // Production's fixed Home size, kept inside the window; the rail and the page scroll on their own
    let shown = Dialog::new(tr("Home"))
        .id_salt("home")
        .modeless()
        .resizable(true)
        .overlay(|overlay| overlay.body_scroll(false).size(home_size))
        .opened(Bind::bound(&mut open))
        .show(ui, |ui, _| {
            // Production shows the list newest first and saves neither choice.
            let (mut view, mut sort) = (RecentView::List, RecentSort::Opened);
            StartScreen::new(Bind::bound(&mut view), Bind::bound(&mut sort), &recent)
                .home_layout(tr("Welcome to MaterialWaraq"), &footer_links)
                .layout(StartLayout::Greeting)
                .new_label(tr("New graph..."))
                .open_label(tr("Open package..."))
                .links(&links)
                .templates(&cards)
                // Production's template cards: square pictures at a fixed size, as many to a row as fit.
                .picture_aspect(1, 1)
                .card_zoom(1.0)
                .templates_title(tr("Start from a template"))
                .recent_title(tr("Recent packages"))
                .max_recent(recent.len())
                .thumbnails(&templates, &source)
                .section(StartPlace::BeforeRecent, |ui, _| {
                    Text::new(tr(
                        "Build tileable materials from noises, patterns and filters, see them live in 2D and 3D, and export the maps for any engine.",
                    ))
                    .shade(Shade::Muted)
                    .show(ui);
                    Text::new(version.clone()).role(TypeRole::Caption).shade(Shade::Muted).show(ui);
                })
                .section(StartPlace::AfterSections, |ui, _| {
                    let _ = Checkbox::new(Bind::bound(&mut *show_home)).label(tr("Show at startup")).show(ui);
                })
                .show(ui)
                .actions
        });
    app.ui.windows.home = open;

    // The body may run twice in a pass; the last run's actions are the pass's.
    for action in shown.inner.unwrap_or_default() {
        run_action(app, ui.ctx(), action);
    }
}

/// Run what the user did on the start screen. A recent package or a template waits while a file dialog is open, and
/// Home stays open then; the start screen reads no command state, so its cards look enabled.
fn run_action(app: &mut MaterialWaraqApp, ctx: &egui::Context, action: StartAction) {
    let waits = crate::native_dialogs::pending(app);
    match action {
        StartAction::New => {
            app.ui.windows.home = false;
            crate::new_graph_dialog::open(app, materialwaraq_engine::core::GraphKind::Material);
        }
        StartAction::Open => {
            app.ui.windows.home = false;
            crate::menus::invoke(app, ctx, "file.open");
        }
        #[cfg(not(target_arch = "wasm32"))]
        StartAction::OpenRecent(path) if !waits => {
            crate::windows::open_path(app, &path.to_string_lossy());
            app.ui.windows.home = false;
        }
        StartAction::UseTemplate(id) if !waits => {
            if let Some(card) = crate::template_card::cards().iter().find(|card| card.id == id) {
                begin_with(app, card);
            }
        }
        // The props Home sets offer no other action (no remove, pinned folders or more templates).
        _ => {}
    }
}

/// A card opens the New graph dialog with its template chosen
fn begin_with(app: &mut MaterialWaraqApp, card: &TemplateCard) {
    app.ui.windows.home = false;
    crate::new_graph_dialog::open(app, card.kind);
    app.ui.new_graph_template = card.id.to_string();
}

/// The name a recent package is listed by: its file name, else the whole path
#[cfg(not(target_arch = "wasm32"))]
fn file_name(path: &str) -> String {
    std::path::Path::new(path).file_name().map_or_else(|| path.to_owned(), |name| name.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    use crate::{MaterialWaraqApp, UiState};

    fn home(recent: &[&str]) -> Harness<'static, MaterialWaraqApp> {
        let mut app = MaterialWaraqApp::headless(materialwaraq_engine::sample_session(), UiState::default());
        app.ui.recent = recent.iter().map(|path| (*path).to_owned()).collect();
        app.ui.windows.home = true;
        let mut harness = Harness::builder().with_size(egui::vec2(1440.0, 900.0)).build_eframe(|cc| {
            MaterialWaraqApp::install_headless_runtime(&cc.egui_ctx, None).expect("runtime");
            app
        });
        harness.run_steps(6);
        harness
    }

    /// Home lists each recent package by its file name, inside the window, with Show at startup below.
    #[test]
    fn recent_packages_and_show_at_startup_are_in_view() {
        let harness = home(&["/tmp/a.sbs", "/projects/Materials/brick wall variations final.sbs"]);
        let window = harness.query_all_by_label("Home").map(|node| node.rect()).max_by(|a, b| a.area().total_cmp(&b.area())).expect("the Home window");
        for name in ["a.sbs", "brick wall variations final.sbs", "Show at startup"] {
            let found = harness.query_all_by_label_contains(name).next().unwrap_or_else(|| panic!("{name} is listed"));
            let rect = found.rect();
            assert!(rect.height() > 1.0 && window.contains_rect(rect), "{name} shows inside the window: {rect:?}");
        }
    }
}
