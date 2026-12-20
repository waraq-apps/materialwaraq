//! Pictures of the licence screens (no licence: read-only), for the design review. CI runs it alone.

use std::sync::Arc;

use base64::{Engine, engine::general_purpose::STANDARD};
use egui_kittest::Harness;
use p256::ecdsa::{Signature, SigningKey, signature::Signer};
use serde_json::json;
use waraq_licence::net::NoNetwork;
use waraq_licence::token::{b64url, format_day};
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

/// A gate signed in to a paid account, with a throw-away key: nothing here reaches a real account.
fn activated(name: &str) -> Gate {
    let key = SigningKey::from_slice(&[7u8; 32]).expect("a key");
    let mut cfg = Config::new("material", env!("CARGO_PKG_VERSION")).policy(LockPolicy::ReadOnly);
    cfg.data_dir = std::env::temp_dir().join(format!("materialwaraq-licence-active-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&cfg.data_dir).expect("a licence folder");
    cfg.bypass = false;
    cfg.test_key = None;
    cfg.public_key = STANDARD.encode(&key.verifying_key().to_encoded_point(false).as_bytes()[1..]);
    let licence = Licence::with_transport(cfg, Arc::new(NoNetwork));
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).expect("a clock").as_secs() as i64;
    let plan = json!({"plan": "1y", "start": format_day(now / 86_400 - 10), "end": format_day(now / 86_400 + 355)});
    let payload = json!({"v": 1, "sub": "user@example.com", "name": "User", "deviceId": licence.device_id(),
        "products": { "material": plan }, "iat": now, "checkBy": now + 30 * 86_400});
    let body = b64url(payload.to_string().as_bytes());
    let signature: Signature = key.sign(body.as_bytes());
    assert!(licence.accept(&format!("{body}.{}", b64url(&signature.to_bytes()))), "the test token is accepted");
    Gate::with_licence(Arc::new(licence), AppName::new("MaterialWaraq", materialwaraq_ui_egui::os_window::ARABIC_NAME))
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
                // The app passes the name in the interface language (`os_window::display_name`)
                let name = if lang == Lang::Ar { materialwaraq_ui_egui::os_window::ARABIC_NAME } else { "MaterialWaraq" };
                titles.push_str(&gate.window_title(name, lang));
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
    for (language, lang) in [("ar", Lang::Ar), ("en", Lang::En)] {
        let mut gate = activated(language);
        gate.open_account();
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
        harness.render().expect("a rendered frame").save(out.join(format!("{language}-licence-activated.png"))).expect("png saved");
    }
    std::fs::write(out.join("licence-window-titles.txt"), titles).expect("titles saved");
}
