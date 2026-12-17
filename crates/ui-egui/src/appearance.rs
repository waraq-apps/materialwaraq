//! The app's look as the framework resolves it: theme defaults, the root environment and the interface fonts.

use waraq_theme::{AppDefaults, AppSizes, ComponentSet, ModeChoice, Size, TextSize, ThemeId, ThemePair};
use waraq_ui::fonts::{FontRef, I18nScripts, Stack, UiFonts};
use waraq_ui::runtime::env::{RootEnv, Scale};
use std::sync::{Arc, LazyLock};

use crate::i18n::{self, tr};
use crate::state::Prefs;

/// The suite's themes as PhotoWaraq offers them: Pro for the darkest and the lightest brightness level, Waraq (the
/// suite default, PhotoWaraq's default dark) for medium dark and the app's default, Pro Light Gray for medium light.
const PRO: &str = "waraq.pro";
const WARAQ: &str = "waraq.hub";
const PRO_LIGHT_GRAY: &str = "waraq.pro-light-gray";

/// A built-in theme's id; an id that fails the form check reads as the suite default rather than panicking.
fn theme(id: &str) -> ThemeId {
    ThemeId::parse(id).unwrap_or_else(|_| ThemeId::suite_default())
}

/// MaterialWaraq's own metrics: 0.4.1's library tile pictures (68) in every density; the bars, headers, menu rows
/// and dialogs keep the suite's sizes, as in PhotoWaraq. Built once, so the root keeps one identity for the token cache.
fn app_sizes() -> &'static Arc<AppSizes> {
    static SIZES: LazyLock<Arc<AppSizes>> = LazyLock::new(|| Arc::new(AppSizes::parse_or_default(include_bytes!("sizes.json"))));
    &SIZES
}

/// What MaterialWaraq shows where the suite has chosen nothing: the Waraq theme in both slots, dark, compact.
pub(crate) fn app_defaults() -> AppDefaults {
    AppDefaults {
        theme: ThemePair::same(theme(WARAQ)),
        mode: ModeChoice::Dark,
        size: Size::Compact,
        sizes: AppSizes::clone(app_sizes()),
        set: ComponentSet::Creative,
    }
}

/// The old brightness levels as theme and mode choices, for the one-time settings migration, in the order Dark,
/// Medium dark, Medium light, Light.
pub(crate) fn brightness_choices() -> [(ThemePair, ModeChoice); 4] {
    [
        (ThemePair::same(theme(PRO)), ModeChoice::Dark),
        (ThemePair::same(theme(WARAQ)), ModeChoice::Dark),
        (ThemePair::same(theme(PRO_LIGHT_GRAY)), ModeChoice::Light),
        (ThemePair::same(theme(PRO)), ModeChoice::Light),
    ]
}

/// The names of [`brightness_choices`], in the same order, in the UI language.
pub(crate) fn brightness_labels() -> [&'static str; 4] {
    [tr("Dark"), tr("Medium dark"), tr("Medium light"), tr("Light")]
}

/// Whether the interface is drawn dark now: the chosen mode, the OS's for "System", dark when the OS says nothing.
pub(crate) fn is_dark(ctx: &egui::Context, prefs: &Prefs) -> bool {
    match prefs.appearance.mode.unwrap_or(app_defaults().mode) {
        ModeChoice::Light => false,
        ModeChoice::Dark => true,
        ModeChoice::System => ctx.system_theme().is_none_or(|theme| theme == egui::Theme::Dark),
    }
}

/// The shared Waraq cards (About, the unsaved-changes card) read egui's own theme, while the framework styles each
/// `Ui` itself: egui's theme follows the app's mode so they match the rest of the window.
pub(crate) fn sync_egui_theme(ctx: &egui::Context, prefs: &Prefs) {
    ctx.set_theme(if is_dark(ctx, prefs) { egui::Theme::Dark } else { egui::Theme::Light });
}

/// The root environment each frame: theme and mode from `prefs.appearance`, density from the prefs, the accent from
/// `prefs.accent` (`Accent::seeds`), repeating shortcuts
/// and number fields that keep Enter.
pub(crate) fn root_env(prefs: &Prefs) -> RootEnv {
    let defaults = app_defaults();
    let choice = &prefs.appearance;
    let pair = choice.theme.clone().unwrap_or(defaults.theme);
    let mode = choice.mode.unwrap_or(defaults.mode);
    // The root holds one theme: a light mode takes the light slot; dark and the OS's mode take the dark one, the
    // app's own fallback mode.
    let id = if mode == ModeChoice::Light { pair.light } else { pair.dark };
    let mut root =
        RootEnv::new().theme(id).mode(mode).density(choice.size.unwrap_or(defaults.size)).scale(Scale::new(prefs.ui_scale)).accents(prefs.accent.seeds());
    root.sizes = app_sizes().clone();
    // The interface runs the way its language does, and an Arabic one is drawn a size larger so the dots stay apart.
    let direction = waraq_i18n::direction(&prefs.language);
    root = root.direction(direction);
    if direction.is_rtl() {
        root.text_size = TextSize::Medium;
    }
    // App shortcuts repeat while held, as a held zoom key keeps zooming.
    root.shortcuts_repeat = true;
    // Enter in a number field commits it and leaves the window open, as production's windows never closed on Enter.
    root.values.set(waraq_ui::text::NumberEnter::Commits);
    root
}

/// The interface fonts, with the interface language.
pub(crate) fn ui_fonts() -> UiFonts<'static> {
    UiFonts::new(&I18nScripts).ui_language(i18n::current().code)
}

/// The interface font stack: [`ui_fonts`] with the Phosphor icon faces right after the first face of each family the
/// type roles draw with (the proportional one and the semibold ones, which titles and headings use), ahead of the
/// system fonts, so a system face with private-use glyphs never draws the app's icons. A family the stack doesn't
/// have is left out: given only icon faces, its text would draw nothing.
pub(crate) fn ui_font_stack() -> Stack {
    let mut stack = ui_fonts().stack();
    let families = [FontRef::proportional(), FontRef::named(waraq_ui::fonts::SEMIBOLD), FontRef::named(waraq_ui::fonts::TAB_TITLE)];
    let families: Vec<FontRef> = families.into_iter().filter(|family| !stack.chain(family).is_empty()).collect();
    // Waraq Font Rule: Inter for Latin, IBM Plex Sans Arabic for Arabic, ahead of every other face.
    for (at, family) in families.iter().enumerate() {
        let (latin, arabic): (&[u8], &[u8]) = if at == 0 {
            (include_bytes!("../../../assets/fonts/Inter-Regular.ttf"), include_bytes!("../../../assets/fonts/IBMPlexSansArabic-400.ttf"))
        } else {
            (include_bytes!("../../../assets/fonts/Inter-SemiBold.ttf"), include_bytes!("../../../assets/fonts/IBMPlexSansArabic-700.ttf"))
        };
        let weight = if at == 0 { "400" } else { "600" };
        stack.insert(family, 0, &format!("waraq-inter-{weight}"), egui::FontData::from_static(latin));
        stack.insert(family, 1, &format!("waraq-plex-arabic-{weight}"), egui::FontData::from_static(arabic));
    }
    // The shared About dialog draws with these families.
    for (name, latin, arabic) in [
        ("wq-regular", &include_bytes!("../../../assets/fonts/Inter-Regular.ttf")[..], &include_bytes!("../../../assets/fonts/IBMPlexSansArabic-400.ttf")[..]),
        ("wq-medium", &include_bytes!("../../../assets/fonts/Inter-Regular.ttf")[..], &include_bytes!("../../../assets/fonts/IBMPlexSansArabic-400.ttf")[..]),
        ("wq-semibold", &include_bytes!("../../../assets/fonts/Inter-SemiBold.ttf")[..], &include_bytes!("../../../assets/fonts/IBMPlexSansArabic-700.ttf")[..]),
        ("wq-bold", &include_bytes!("../../../assets/fonts/Inter-SemiBold.ttf")[..], &include_bytes!("../../../assets/fonts/IBMPlexSansArabic-700.ttf")[..]),
    ] {
        let family = FontRef::named(name);
        stack.insert(&family, 0, &format!("{name}-latin"), egui::FontData::from_static(latin));
        stack.insert(&family, 1, &format!("{name}-arabic"), egui::FontData::from_static(arabic));
    }
    for (name, data) in crate::theme::icon_faces() {
        let data = std::sync::Arc::unwrap_or_clone(data);
        for family in &families {
            stack.insert(family, 1, &name, data.clone());
        }
    }
    stack
}

#[cfg(test)]
#[path = "appearance.test.rs"]
mod tests;

#[cfg(test)]
mod light_tests {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    use crate::{MaterialWaraqApp, UiState};

    /// Switched to the light level while running, the Explorer's empty area paints light, not the dark it had.
    #[test]
    fn the_explorer_turns_light_with_the_light_level() {
        let app = MaterialWaraqApp::headless(materialwaraq_engine::sample_session(), UiState::default());
        let mut harness = Harness::builder().with_size(egui::vec2(1440.0, 900.0)).wgpu().build_eframe(|cc| {
            MaterialWaraqApp::install_headless_runtime(&cc.egui_ctx, None).expect("runtime");
            app
        });
        harness.run_steps(4);
        crate::settings::apply_brightness(&mut harness.state_mut().ui, serde_json::json!("light"));
        harness.run_steps(6);
        let list = harness.query_all_by_label("Explorer").map(|node| node.rect()).max_by(|a, b| a.area().total_cmp(&b.area())).expect("the Explorer");
        let image = harness.render().expect("a rendered frame");
        let scale = image.width() as f32 / 1440.0;
        let (x, y) = (((list.center().x) * scale) as u32, ((list.max.y - 6.0) * scale) as u32);
        let [r, g, b, _] = image.get_pixel(x, y).0;
        let luma = 0.2126 * f32::from(r) + 0.7152 * f32::from(g) + 0.0722 * f32::from(b);
        assert!(luma > 150.0, "the Explorer's empty area is light: rgb({r}, {g}, {b}) at {x},{y} in {list:?}");
    }
}

/// Guards the suite look (review on #347): MaterialWaraq takes the suite's default theme and bar, header and menu
/// sizes as PhotoWaraq does, and lays its own teal over it, which the suite theme does not carry.
#[cfg(test)]
mod suite_look_tests {
    use super::*;

    #[test]
    fn the_app_takes_the_suite_theme_and_sizes_with_its_teal_accent() {
        let defaults = app_defaults();
        assert_eq!(defaults.theme, ThemePair::same(ThemeId::suite_default()), "the suite's default theme, PhotoWaraq's dark");
        let sizes: serde_json::Value = serde_json::from_slice(include_bytes!("sizes.json")).expect("sizes.json parses");
        let overridden: Vec<&String> = sizes
            .as_object()
            .into_iter()
            .flat_map(|densities| densities.values())
            .flat_map(|keys| keys.as_object().into_iter().flat_map(|keys| keys.keys()))
            .collect();
        assert_eq!(overridden, ["size.thumb.lg"], "only the library tiles' size departs from the suite's");
        let teal = crate::theme::Accent::Cyan.seeds().expect("Cyan lays its teal over the suite theme");
        assert_eq!(teal.dark, waraq_theme::Rgba::rgb(0x4c, 0xc6, 0xde));
    }
}
