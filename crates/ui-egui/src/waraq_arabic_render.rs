//! Waraq: renders the real interface in Arabic to PNG files for a human to look at (joined letters, right-to-left
//! order, mixed text and digits, lam-alef, diacritics). The language is process-wide, so the test is `ignore`d and CI
//! runs it alone: `cargo test -p materialwaraq-ui-egui --lib waraq_arabic -- --ignored --test-threads=1`.

use std::path::PathBuf;

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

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
    let mut ui = UiState::default();
    ui.prefs.language = language.to_owned();
    let mut app = MaterialWaraqApp::headless(materialwaraq_engine::sample_session(), ui);
    setup(&mut app);
    let mut harness = Harness::builder().with_size(SIZE).with_pixels_per_point(1.0).wgpu().build_eframe(|cc| {
        MaterialWaraqApp::install_headless_runtime(&cc.egui_ctx, None).expect("runtime");
        // egui's own debug warnings are written with an emoji: keep a face for it so the
        // picture shows the warning instead of the run stopping on a missing glyph.
        if let Some(face) = egui::FontDefinitions::default().font_data.get("NotoEmoji-Regular") {
            use egui::epaint::text::{FontInsert, FontPriority, InsertFontFamily};
            cc.egui_ctx.add_font(FontInsert::new(
                "render-emoji",
                egui::FontData::clone(face),
                vec![InsertFontFamily { family: egui::FontFamily::Monospace, priority: FontPriority::Lowest }],
            ));
        }
        app
    });
    harness.run_steps(12);
    harness
}

#[test]
#[ignore = "writes PNG files; CI runs it alone"]
fn waraq_arabic_screens() {
    save(&mut app("ar", |_| {}), "01-main-ar");
    assert_eq!(i18n::current().code, "ar", "Arabic is offered and applied");
    save(&mut app("ar", |app| app.ui.windows.about = true), "02-about-ar");
    save(&mut app("ar", |app| app.ui.windows.home = true), "03-home-ar");
    save(&mut app("ar", |app| app.ui.windows.preferences = true), "04-preferences-ar");
    save(&mut app("ar", |app| app.ui.windows.new_graph = true), "05-new-graph-ar");
    save(&mut app("ar", |app| app.ui.windows.export = true), "06-export-ar");

    for (file, menu) in [("07-menu-file-ar", "File"), ("08-menu-help-ar", "Help")] {
        let mut harness = app("ar", |_| {});
        let label = tr(menu).to_owned();
        let found = harness.query_all_by_label(&label).next().map(|node| node.click()).is_some();
        harness.run_steps(8);
        save(&mut harness, file);
        assert!(found, "the {menu} menu is labelled {label}");
    }

    // Plain text samples in the app's own font stack.
    let mut installed = false;
    let mut text = Harness::builder().with_size(egui::vec2(900.0, 460.0)).with_pixels_per_point(1.5).wgpu().build_ui(move |ui| {
        if !installed {
            crate::appearance::ui_font_stack().install(ui.ctx());
            installed = true;
            ui.ctx().request_repaint();
            return;
        }
        for line in [
            "وثيقة معدلة، مناقصة، أقلام، لا، الإلزامي، الآن، مبلّغ",
            "مُحَمَّدٌ رَسُولُ اللَّهِ، السَّلَامُ عَلَيْكُمْ",
            "الإصدار 0.5.0 من MaterialWaraq جاهز في 2026",
            "حفظ الملف brick wall.mwaraq (1024 بكسل) 75%",
            "لا إله إلا الله، الأرقام ١٢٣ و 456.",
            "English UI text: The quick brown fox 0123456789",
        ] {
            ui.label(egui::RichText::new(line).size(22.0));
        }
        ui.add_space(8.0);
        ui.strong("عنوان بخط عريض: لوحة الخصائص");
    });
    text.run_steps(6);
    save(&mut text, "09-text-samples");

    save(&mut app("en", |_| {}), "10-main-en");
    save(&mut app("en", |app| app.ui.windows.about = true), "11-about-en");
    save(&mut app("en", |app| app.ui.windows.preferences = true), "12-preferences-en");
}
