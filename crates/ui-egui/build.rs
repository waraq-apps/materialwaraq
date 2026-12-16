//! Embeds the translation catalogs as `$OUT_DIR/waraq_i18n.rs` with waraq-i18n-build: the app's own catalogs in
//! `locales/<locale>/materialwaraq.tsv` always, merged with a waraq-i18n checkout's when `WARAQ_I18N_DIR` names one
//! (a relative path is taken from the package directory).

#[path = "build_i18n_dir.rs"]
mod i18n_dir;

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=build_i18n_dir.rs");
    let mut catalogs = waraq_i18n_build::Catalogs::new("materialwaraq").app_dir("locales");
    if let Some(dir) = i18n_dir::checkout_dir(std::env::var_os("WARAQ_I18N_DIR")) {
        catalogs = catalogs.dir(dir);
    }
    if let Err(error) = catalogs.write("waraq_i18n.rs") {
        println!("cargo::error={error}");
    }
}
