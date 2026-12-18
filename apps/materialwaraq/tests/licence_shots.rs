//! Pictures of the licence screens (no licence: read-only), for the design review. CI runs it alone.

use std::sync::Arc;

use egui_kittest::Harness;
use waraq_licence::net::NoNetwork;
use waraq_licence::ui::{AppName, Gate, Lang};
use waraq_licence::{Config, Licence, LockPolicy};

fn gate(name: &str) -> Gate {
    let mut cfg = Config::new("material", env!("CARGO_PKG_VERSION")).policy(LockPolicy::ReadOnly);
    cfg.data_dir = std::env::temp_dir().join(format!("materialwaraq-licence-shots-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&cfg.data_dir).expect("a licence folder");
    cfg.bypass = false;
    let licence = Arc::new(Licence::with_transport(cfg, Arc::new(NoNetwork)));
    Gate::with_licence(licence, AppName::new("MaterialWaraq", materialwaraq_ui_egui::os_window::ARABIC_NAME))
}

#[test]
#[ignore = "writes PNG files; CI runs it alone"]
fn licence_screens() {
    let out = std::path::PathBuf::from(std::env::var_os("WARAQ_RENDER_DIR").expect("WARAQ_RENDER_DIR"));
    std::fs::create_dir_all(&out).expect("the picture folder");
    let mut titles = String::new();
    for (language, lang) in [("ar", Lang::Ar), ("en", Lang::En)] {
        for account in [false, true] {
            let mut gate = gate(&format!("{language}-{account}"));
            if account {
                gate.open_account();
            } else {
                titles.push_str(&gate.window_title(materialwaraq_ui_egui::os_window::ARABIC_NAME, lang));
                titles.push('\n');
            }
            let mut installed = false;
            let mut harness = Harness::builder().with_size(egui::vec2(1100.0, 800.0)).wgpu().build_ui(move |ui| {
                if !installed {
                    materialwaraq_ui_egui::install_ui_fonts(ui.ctx());
                    installed = true;
                    ui.ctx().request_repaint();
                    return;
                }
                let _ = gate.show(ui, lang);
            });
            harness.run_steps(10);
            let kind = if account { "account" } else { "expired" };
            harness.render().expect("a rendered frame").save(out.join(format!("{language}-licence-{kind}.png"))).expect("png saved");
        }
    }
    std::fs::write(out.join("licence-window-titles.txt"), titles).expect("titles saved");
}
