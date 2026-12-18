//! The main toolbar under the menu bar and the status bar at the bottom of the window.

use waraq_theme::variant::Tone;
use waraq_ui::bars::{Bar, BarItem, BarItems, BarKind, StatusMessage};
use waraq_ui::contract::{BodyCx, Show as _, ShowContainer as _};
use waraq_ui::display::{Shade, Spinner, Text};
use egui::Ui;

use crate::MaterialWaraqApp;
use crate::i18n::tr;

/// The toolbar's commands in their groups: each group is one strip, and the bar's gap parts the strips.
const GROUPS: [&[&str]; 3] = [&["ui.newGraph", "file.open", "file.save"], &["edit.undo", "edit.redo"], &["ui.export"]];

/// The body of the shell's options bar slot: the file, history and export commands (the title bar carries the app's
/// name and icon).
/// Each button's icon, tooltip and enabled state come from its command, so a dialog that blocks a command disables
/// its button.
pub fn main_toolbar(app: &mut MaterialWaraqApp, ui: &mut Ui, _cx: &mut BodyCx<'_>) {
    // The shared identity controls at the end of the bar: settings gear, sun/moon, update icon
    let lang = crate::updates_ui::lang();
    let state = crate::updates_ui::icon_state(app);
    let dark_now = crate::appearance::is_dark(ui.ctx(), &app.ui.prefs);
    let events = std::rc::Rc::new(std::cell::Cell::new((false, None::<bool>, false)));
    let sink = std::rc::Rc::clone(&events);
    Bar::new(tr("Main toolbar"), BarKind::Tool).trailing(move |ui, _| {
        use waraq_save_prompt::controls::{gear_button, theme_toggle, update_icon};
        let mut now = sink.get();
        ui.horizontal(|ui| {
            now.0 |= gear_button(ui, lang).clicked();
            if let Some(to_dark) = theme_toggle(ui, lang, dark_now) {
                now.1 = Some(to_dark);
            }
            now.2 |= update_icon(ui, lang, state).clicked();
        });
        sink.set(now);
    }).show(ui, |ui, _| {
        for group in GROUPS {
            BarItems::new(group.iter().map(|&command| BarItem::new(command)).collect()).show(ui);
        }
    });
    let (gear, theme, update) = events.get();
    if gear {
        app.ui.windows.preferences = true;
    }
    if let Some(to_dark) = theme {
        app.ui.prefs.appearance.mode = Some(if to_dark { waraq_theme::ModeChoice::Dark } else { waraq_theme::ModeChoice::Light });
    }
    if update {
        crate::updates_ui::check(app);
    }
}

/// The body of the shell's status slot: the engine state or the last status message, and the engine readout at the
/// end.
pub fn status_bar(app: &mut MaterialWaraqApp, ui: &mut Ui, _cx: &mut BodyCx<'_>) {
    let busy = !app.cooker.suspended && app.cooker.busy();
    let message = if app.cooker.suspended {
        StatusMessage::new(tr("Engine suspended: choose Suspend engine in the Tools menu again (Shift+Escape) to resume")).tone(Tone::Warn)
    } else if busy {
        StatusMessage::new(tr("Computing..."))
    } else {
        StatusMessage::new(app.status.clone())
    };
    let readout = readout(app);
    Bar::new(tr("Status bar"), BarKind::Status)
        .trailing(move |ui, _| {
            Text::new(readout.clone()).shade(Shade::Faint).show(ui);
        })
        .show(ui, |ui, _| {
            if busy {
                Spinner::new().show(ui);
            }
            message.show(ui);
        });
}

/// Engine threads, last compute time, preview size, cache size and version, in one line.
fn readout(app: &MaterialWaraqApp) -> String {
    let cache = app.session.cache.lock().map(|c| c.bytes()).unwrap_or(0);
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let preview = app.session.preview_size.map_or_else(|| tr("full size").to_string(), |p| crate::i18n::unit(&p, "px"));
    format!(
        "{}: {} ({threads} {})  |  {}: {}  |  {}: {preview}  |  {}: {}  |  {} {}",
        tr("Engine"),
        tr("CPU"),
        tr("threads"),
        tr("Last compute"),
        crate::i18n::unit(&format!("{:.0}", app.session.cooked.ms), "ms"),
        tr("Preview"),
        tr("Cache"),
        crate::i18n::unit(&(cache >> 20), "MB"),
        tr("Version"),
        materialwaraq_engine::VERSION,
    )
}

#[cfg(test)]
mod tests {
    use egui::accesskit::Role;
    use egui_kittest::Harness;
    use egui_kittest::kittest::{By, NodeT, Queryable};

    use crate::{MaterialWaraqApp, state::UiState};

    fn harness(block: impl FnOnce(&mut MaterialWaraqApp)) -> Harness<'static, MaterialWaraqApp> {
        let mut app = MaterialWaraqApp::headless(materialwaraq_engine::sample_session(), UiState::default());
        app.ui.windows.home = false;
        block(&mut app);
        let mut harness = Harness::builder().with_size(egui::vec2(1200.0, 800.0)).build_eframe(move |cc| {
            MaterialWaraqApp::install_headless_runtime(&cc.egui_ctx, None).expect("runtime");
            app
        });
        harness.run_steps(3);
        harness
    }

    /// Whether the toolbar's button for `command`, found by the command's label, is disabled.
    fn off(harness: &Harness<'static, MaterialWaraqApp>, command: &str) -> bool {
        let label = waraq_ui::runtime::commands::resolve(&harness.ctx, command).label.clone();
        let bar = harness.get(By::new().role(Role::Toolbar).label(super::tr("Main toolbar")));
        bar.get(By::new().role(Role::Button).label(&label)).accesskit_node().is_disabled()
    }

    #[test]
    fn toolbar_buttons_match_the_commands_a_blocker_allows() {
        let all = ["ui.newGraph", "file.open", "file.save", "ui.export"];
        let free = harness(|_| {});
        assert!(all.iter().all(|command| !off(&free, command)), "nothing blocks: every button is enabled");

        let dialog = harness(|app| app.ui.windows.about = true);
        assert!(all.iter().all(|command| off(&dialog, command)), "About is open: every button is disabled");

        let file_dialog = harness(|app| {
            // The host's file service holds the pick unanswered, as a native picker does while it is open
            app.host = std::sync::Arc::new(app.host.with_files(std::sync::Arc::new(waraq_host::ScriptedFiles::held())));
            crate::native_dialogs::ask(app, crate::windows::package_dialog(true, false), crate::native_dialogs::Then::OpenPackage);
        });
        assert!(!off(&file_dialog, "file.open"), "a pending pick leaves Open enabled: a second request does nothing");
        assert!(off(&file_dialog, "file.save"));
    }
}
