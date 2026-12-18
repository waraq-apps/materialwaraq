//! Software updates on the desktop: the Waraq site's updater (through Waraq Hub when it is
//! installed), shown as a thin bar at the top of the window. A Nightly has none.

use waraq_site_update::Config;
use waraq_site_update::ui::{Action, Lang, Updater};

use crate::MaterialWaraqApp;

/// The product id on waraqapps.com
const PRODUCT: &str = "material";

#[derive(Default)]
pub(crate) struct Runtime {
    updater: Option<Updater>,
    /// The desktop app turns the check at start on; tests and scripted runs leave it off
    startup_check: bool,
    check_requested: bool,
    /// The context of the last frame, to wake the UI when a check is queued between frames
    repaint: Option<egui::Context>,
}

fn enabled() -> bool {
    !cfg!(test) && crate::os_window::stable_services_for(crate::os_window::identity())
}

impl MaterialWaraqApp {
    /// Whether the app asks for a newer release when it starts (off until the desktop app turns it on)
    pub fn set_startup_update_check(&mut self, on: bool) {
        self.updates_rt.startup_check = on;
    }
}

/// Help > Check for updates: the next frame starts a check and the bar shows its answer
pub(crate) fn check(app: &mut MaterialWaraqApp) {
    if !crate::os_window::stable_services_for(crate::os_window::identity()) {
        app.toast(crate::i18n::tr("Updates are managed by Waraq Hub"), false);
        return;
    }
    app.updates_rt.check_requested = true;
    if let Some(ctx) = &app.updates_rt.repaint {
        ctx.request_repaint();
    }
}

pub(crate) fn tick(app: &mut MaterialWaraqApp, ctx: &egui::Context) {
    let rt = &mut app.updates_rt;
    rt.repaint = Some(ctx.clone());
    if !enabled() || !(rt.startup_check || rt.check_requested) {
        return;
    }
    let updater = rt.updater.get_or_insert_with(|| Updater::start(Config::new(PRODUCT, materialwaraq_engine::VERSION), ctx));
    if std::mem::take(&mut rt.check_requested) {
        updater.check_now();
    }
}

/// The interface language as the shared Waraq controls know it.
pub(crate) fn lang() -> waraq_save_prompt::Lang {
    if crate::i18n::current().code == "ar" { waraq_save_prompt::Lang::Ar } else { waraq_save_prompt::Lang::En }
}

/// Lets the screenshot test draw the blue update badge without a server.
#[cfg(test)]
pub(crate) static SHOW_BADGE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// What the update icon shows: grey when there is nothing, blue when a newer version waits, a spinner while checking.
pub(crate) fn icon_state(app: &MaterialWaraqApp) -> waraq_save_prompt::controls::UpdateState {
    use waraq_save_prompt::controls::UpdateState;
    use waraq_site_update::ui::Status;
    #[cfg(test)]
    if SHOW_BADGE.load(std::sync::atomic::Ordering::Relaxed) {
        return UpdateState::Available(1);
    }
    match app.updates_rt.updater.as_ref().map(Updater::status) {
        Some(Status::Checking | Status::Downloading { .. }) => UpdateState::Checking,
        Some(Status::Available(_) | Status::Ready { .. }) => UpdateState::Available(1),
        _ => UpdateState::None,
    }
}

/// Draws the update bar, above everything else in the window.
pub(crate) fn bar(app: &mut MaterialWaraqApp, ui: &mut egui::Ui) {
    let lang = if crate::i18n::current().code == "ar" { Lang::Ar } else { Lang::En };
    let Some(updater) = app.updates_rt.updater.as_mut() else { return };
    if updater.show(ui, lang) != Action::Restart {
        return;
    }
    // Never restart over unsaved work: the bar stays, so the person saves and presses again.
    if crate::unsaved::needs_confirmation(&app.session) {
        app.toast(crate::i18n::tr("Save your work first, then restart to update"), false);
    } else if updater.restart() {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

/// The program is closing: a staged update gets installed by the Hub.
pub(crate) fn closing(app: &MaterialWaraqApp) {
    if let Some(updater) = &app.updates_rt.updater {
        updater.closing();
    }
}
