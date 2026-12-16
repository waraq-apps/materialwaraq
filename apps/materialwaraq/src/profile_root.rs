//! MaterialWaraq-specific nightly profile specification for `waraq-nightly`.

use std::ffi::OsString;
use std::path::PathBuf;

use waraq_nightly::AppProfileSpec;

/// Canonical lowercase app identifier shared with Waraq Hub.
pub const APP_ID: &str = "materialwaraq";

/// The private recovery folder inside the nightly profile (the same name the stable app's autosave
/// folder takes under its Documents folder).
const RECOVERY: &str = materialwaraq_ui_egui::data_root::RECOVERY;

/// Returns MaterialWaraq's [`AppProfileSpec`] populated from the current process environment.
pub fn spec() -> AppProfileSpec {
    spec_with_env(&|key| std::env::var_os(key))
}

fn spec_with_env(env: &impl Fn(&str) -> Option<OsString>) -> AppProfileSpec {
    AppProfileSpec {
        app_id: APP_ID,
        display_name: "MaterialWaraq",
        stable_dir_names: &["materialwaraq", "MaterialWaraq"],
        stable_package_id: "com.waraqapps.materialwaraq",
        nightly_package_id: "com.waraqapps.materialwaraq.nightly",
        profile_root_env: None,
        forbidden_env_vars: &["MATERIALWARAQ_DATA_DIR", "MATERIALWARAQ_CACHE_DIR", "MATERIALWARAQ_NO_PREFS"],
        portable_markers: &["portable.txt"],
        folder_only_entries: &[RECOVERY, "cache", "cache/previews"],
        extra_forbidden_roots: extra_forbidden_roots(env),
    }
}

fn non_empty_abs(env: &impl Fn(&str) -> Option<OsString>, key: &str) -> Option<PathBuf> {
    let value = env(key)?;
    if value.is_empty() {
        return None;
    }
    let path = PathBuf::from(value);
    if path.is_absolute() { Some(path) } else { None }
}

fn extra_forbidden_roots(env: &impl Fn(&str) -> Option<OsString>) -> Vec<PathBuf> {
    let mut roots = Vec::new();
    // Stable Documents/MaterialWaraq folder holding autosaves and exported documents.
    if let Some(home) = non_empty_abs(env, "USERPROFILE").or_else(|| non_empty_abs(env, "HOME")) {
        roots.push(home.join("Documents").join("MaterialWaraq"));
    }
    #[cfg(target_os = "windows")]
    {
        // The MSI's default per-machine folder (materialwaraq.wxs).
        for key in ["ProgramW6432", "ProgramFiles", "ProgramFiles(x86)"] {
            if let Some(base) = non_empty_abs(env, key) {
                roots.push(base.join("MaterialWaraq"));
            }
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        roots.extend(["/usr/bin/materialwaraq", "/usr/local/bin/materialwaraq", "/opt/materialwaraq"].map(PathBuf::from));
        // The stable Flatpak keeps its data in its own per-app folder.
        if let Some(home) = non_empty_abs(env, "HOME") {
            roots.push(home.join(".var/app/com.waraqapps.materialwaraq"));
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(home) = non_empty_abs(env, "HOME") {
            let library = home.join("Library");
            roots.push(library.join("Preferences/com.waraqapps.materialwaraq.plist"));
            roots.push(library.join("Saved Application State/com.waraqapps.materialwaraq.savedState"));
            roots.push(home.join("Applications/MaterialWaraq.app"));
        }
        roots.push(PathBuf::from("/Applications/MaterialWaraq.app"));
    }
    roots
}

#[cfg(test)]
#[path = "profile_root.test.rs"]
mod tests;
