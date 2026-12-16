//! The app id every MaterialWaraq OS window carries, and the channel's name. The desktop app
//! selects the identity before any window exists; nothing outside the Launcher protocol can.

/// Matches the stable `.desktop` file and hicolor icon name, so Wayland docks pick up the icon.
pub const APP_ID: &str = "ai.storyteller.materialcraft";

/// Immutable startup identity. The desktop selects it before any UI service is created.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaunchIdentity {
    Stable,
    NightlyV1,
}

static IDENTITY: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

pub fn select_identity(identity: LaunchIdentity) -> Result<(), String> {
    let value = match identity {
        LaunchIdentity::Stable => 1,
        LaunchIdentity::NightlyV1 => 2,
    };
    IDENTITY
        .compare_exchange(0, value, std::sync::atomic::Ordering::AcqRel, std::sync::atomic::Ordering::Acquire)
        .map(|_| ())
        .map_err(|_| "the window launch identity was already selected".into())
}

pub fn identity() -> LaunchIdentity {
    if IDENTITY.load(std::sync::atomic::Ordering::Acquire) == 2 { LaunchIdentity::NightlyV1 } else { LaunchIdentity::Stable }
}

pub const fn id_for(identity: LaunchIdentity) -> &'static str {
    match identity {
        LaunchIdentity::Stable => APP_ID,
        LaunchIdentity::NightlyV1 => "ai.storyteller.materialcraft.nightly-v1",
    }
}

pub fn app_id() -> &'static str {
    id_for(identity())
}

pub const fn name_for(identity: LaunchIdentity) -> &'static str {
    match identity {
        LaunchIdentity::Stable => "MaterialWaraq",
        LaunchIdentity::NightlyV1 => "MaterialWaraq Nightly",
    }
}

/// The approved Arabic product name (Aaref, 16 Dec 2026).
pub const ARABIC_NAME: &str = "مواد ورق";

/// The name shown to people (window title, About): Arabic while the interface is Arabic. Folders, ids and
/// storage keep the Latin [`name_for`].
pub fn display_name(identity: LaunchIdentity) -> String {
    let latin = name_for(identity);
    if crate::i18n::current().code != "ar" {
        return latin.to_owned();
    }
    match identity {
        LaunchIdentity::Stable => ARABIC_NAME.to_owned(),
        LaunchIdentity::NightlyV1 => format!("{ARABIC_NAME} Nightly"),
    }
}

pub fn stable_services_for(identity: LaunchIdentity) -> bool {
    matches!(identity, LaunchIdentity::Stable)
}

pub fn stable_services_allowed() -> bool {
    stable_services_for(identity())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nightly_identity_is_distinct_and_never_enables_stable_services() {
        assert_eq!(id_for(LaunchIdentity::Stable), APP_ID);
        assert_ne!(id_for(LaunchIdentity::NightlyV1), APP_ID);
        assert!(id_for(LaunchIdentity::NightlyV1).starts_with(APP_ID));
        assert!(stable_services_for(LaunchIdentity::Stable));
        assert!(!stable_services_for(LaunchIdentity::NightlyV1));
        assert!(name_for(LaunchIdentity::NightlyV1).ends_with("Nightly"));
    }
}
