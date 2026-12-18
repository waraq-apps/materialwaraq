//! Waraq: renders the real interface in Arabic to PNG files for a human to look at (joined letters, right-to-left
//! order, mixed text and digits, lam-alef, diacritics). The language is process-wide, so the test is `ignore`d and CI
//! runs it alone: `cargo test -p materialwaraq-ui-egui --lib waraq_arabic -- --ignored --test-threads=1`.

use std::path::PathBuf;

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

use waraq_theme::ModeChoice;

use crate::i18n::{self, tr};
use crate::{MaterialWaraqApp, UiState};

const SIZE: egui::Vec2 = egui::vec2(1440.0, 900.0);

fn out_dir() -> PathBuf {
    let dir = std::env::var_os("WARAQ_RENDER_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/waraq-render"));
    std::fs::create_dir_all(&dir).expect("render folder");
    dir
}

fn save<S>(harness: &mut Harness<'_, S>, name: &str) {
    let image = harness.render().expect("a rendered frame");
    image.save(out_dir().join(format!("{name}.png"))).expect("png saved");
}

fn app(language: &str, setup: impl FnOnce(&mut MaterialWaraqApp)) -> Harness<'static, MaterialWaraqApp> {
    shot_app(language, ModeChoice::Dark, 1.0, setup)
}

fn shot_app(language: &str, mode: ModeChoice, scale: f32, setup: impl FnOnce(&mut MaterialWaraqApp)) -> Harness<'static, MaterialWaraqApp> {
    let mut ui = UiState::default();
    ui.prefs.language = language.to_owned();
    ui.prefs.appearance.mode = Some(mode);
    ui.prefs.ui_scale = scale;
    let mut app = MaterialWaraqApp::headless(materialwaraq_engine::sample_session(), ui);
    setup(&mut app);
    let mut harness = Harness::builder().with_size(SIZE).with_pixels_per_point(1.0).allow_missing_glyphs().wgpu().build_eframe(|cc| {
        MaterialWaraqApp::install_headless_runtime(&cc.egui_ctx, None).expect("runtime");
        app
    });
    harness.run_steps(12);
    // Thumbnails and previews are made on worker threads: give them a moment, then draw again.
    std::thread::sleep(std::time::Duration::from_millis(2500));
    harness.run_steps(12);
    // "Fit to view" once the scale and the canvas size are settled, as a user would press it.
    harness.state_mut().ui.frame_all = true;
    harness.run_steps(12);
    wait_for_3d(&mut harness);
    harness
}

/// Draws until the 3D view has shown a frame and nothing of it is still rendering (at most ten seconds).
fn wait_for_3d(harness: &mut Harness<'_, MaterialWaraqApp>) {
    for _ in 0..40 {
        let view = &harness.state().view3d;
        if view.renders > 0 && !view.busy() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
        harness.run_steps(3);
    }
    harness.run_steps(3);
}

#[test]
#[ignore = "writes PNG files; CI runs it alone"]
fn waraq_arabic_screens() {
    // A neutral per-user folder, so no build-machine path reaches a picture.
    let _ = crate::user_directory::SHOWN_ROOT.set("C:\\Users\\User\\Documents\\MaterialWaraq");
    // Every library name and category, so the Arabic catalogue can be checked against them.
    let labels: std::collections::BTreeSet<String> = materialwaraq_engine::NodeLibrary::shared()
        .entries(&Default::default())
        .into_iter()
        .flat_map(|entry| [entry.label, entry.category])
        .collect();
    std::fs::write(out_dir().join("labels.txt"), labels.into_iter().collect::<Vec<_>>().join("\n")).expect("labels");

    // The design gate's set: every view, Arabic and English, dark and light, at 100% and 150%.
    type Open = fn(&mut MaterialWaraqApp);
    let views: [(&str, Open); 7] = [
        ("main", |_| {}),
        ("home", |app| app.ui.windows.home = true),
        ("settings", |app| app.ui.windows.preferences = true),
        ("about", |app| app.ui.windows.about = true),
        ("save-prompt", |app| {
            app.run("edit.selectAll", serde_json::json!({}));
            app.run("edit.delete", serde_json::json!({}));
            crate::unsaved::guard(app, crate::unsaved::Guarded::Quit);
        }),
        ("new-graph", |app| app.ui.windows.new_graph = true),
        ("export", |app| app.ui.windows.export = true),
    ];
    for language in ["ar", "en"] {
        for (mode, mode_name) in [(ModeChoice::Dark, "dark"), (ModeChoice::Light, "light")] {
            for (scale, scale_name) in [(1.0, "100"), (1.5, "150")] {
                for (view, open) in views {
                    let mut harness = shot_app(language, mode, scale, open);
                    if language == "ar" {
                        assert_eq!(i18n::current().code, "ar", "Arabic is offered and applied");
                    }
                    save(&mut harness, &format!("{language}-{mode_name}-{scale_name}-{view}"));
                }
            }
        }
    }

    for (file, menu) in [("menu-file-ar", "File"), ("menu-help-ar", "Help")] {
        let mut harness = app("ar", |_| {});
        let label = tr(menu).to_owned();
        let found = harness.query_all_by_label(&label).next().map(|node| node.click()).is_some();
        harness.run_steps(8);
        save(&mut harness, file);
        assert!(found, "the {menu} menu is labelled {label}");
    }

    // The update badge, the Arabic hemisphere tile, and the framework's replace and recovery prompts.
    crate::updates_ui::SHOW_BADGE.store(true, std::sync::atomic::Ordering::Relaxed);
    for (language, mode, mode_name) in [("ar", ModeChoice::Light, "light"), ("ar", ModeChoice::Dark, "dark"), ("en", ModeChoice::Light, "light")] {
        let mut harness = shot_app(language, mode, 1.0, |_| {});
        save(&mut harness, &format!("{language}-{mode_name}-update-badge"));
    }
    crate::updates_ui::SHOW_BADGE.store(false, std::sync::atomic::Ordering::Relaxed);
    let mut tiles = shot_app("ar", ModeChoice::Light, 1.0, |app| app.ui.library_search = "hemisphere".to_owned());
    save(&mut tiles, "ar-light-library-hemisphere");

    for (language, mode, mode_name) in [("ar", ModeChoice::Light, "light"), ("ar", ModeChoice::Dark, "dark"), ("en", ModeChoice::Light, "light")] {
        for (which, kind) in [(1, "replace"), (2, "recovery")] {
            crate::material_waraq_app::CAPTURE_PROMPT.store(which, std::sync::atomic::Ordering::Relaxed);
            let mut harness = shot_app(language, mode, 1.0, |_| {});
            save(&mut harness, &format!("{language}-{mode_name}-{kind}-prompt"));
        }
    }
    crate::material_waraq_app::CAPTURE_PROMPT.store(0, std::sync::atomic::Ordering::Relaxed);

    // The library draws one picture at a time: wait for the visible tiles.
    let mut library = shot_app("ar", ModeChoice::Light, 1.0, |_| {});
    for _ in 0..40 {
        std::thread::sleep(std::time::Duration::from_millis(500));
        library.run_steps(3);
    }
    save(&mut library, "ar-light-library-loaded");

    // Plain text samples in the app's own font stack.
    let mut installed = false;
    let mut text = Harness::builder().with_size(egui::vec2(900.0, 460.0)).with_pixels_per_point(1.5).wgpu().build_ui(move |ui| {
        if !installed {
            crate::appearance::ui_font_stack().install(ui.ctx());
            installed = true;
            ui.ctx().request_repaint();
            return;
        }
        let version = format!("الإصدار {} من مواد ورق جاهز في 2026", env!("CARGO_PKG_VERSION"));
        for line in [
            "وثيقة معدلة، مناقصة، أقلام، لا، الإلزامي، الآن، مبلّغ",
            "مُحَمَّدٌ رَسُولُ اللَّهِ، السَّلَامُ عَلَيْكُمْ",
            version.as_str(),
            "حفظ الملف brick wall.mwaraq (1024 بكسل) 75%",
            "لا إله إلا الله، الأرقام 123 و 456.",
            "English UI text: The quick brown fox 0123456789",
        ] {
            ui.label(egui::RichText::new(line).size(22.0));
        }
        ui.add_space(8.0);
        ui.strong("عنوان بخط عريض: لوحة الخصائص");
    });
    text.run_steps(6);
    save(&mut text, "text-samples");

    // One popup at a time: one click goes from one dropdown to the other, a press outside closes.
    // Last, so a failure here keeps every other picture.
    let mut popups = shot_app("ar", ModeChoice::Light, 1.0, |_| {});
    let (width_box, height_box, empty_canvas) = (egui::pos2(395.0, 112.0), egui::pos2(310.0, 112.0), egui::pos2(1150.0, 300.0));
    let steps = [(width_box, 1, "popup-1-width"), (height_box, 1, "popup-2-one-click-to-height"), (width_box, 1, "popup-3-one-click-back"), (empty_canvas, 0, "popup-4-after-click-outside")];
    for (at, open, name) in steps {
        popups.hover_at(at);
        popups.run_steps(2);
        popups.drag_at(at);
        popups.run_steps(2);
        popups.drop_at(at);
        popups.run_steps(8);
        save(&mut popups, &format!("ar-light-{name}"));
        // Only an open size list shows its largest entry
        assert_eq!(popups.query_all_by_label("8192").count(), open, "size lists open after {name}");
    }
}
