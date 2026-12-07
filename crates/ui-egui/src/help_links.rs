//! Where the Help menu's links go: the Waraq website, the Craft wiki and this app's repository

/// Help menu ids and the pages they open
pub(crate) const HELP_LINKS: &[(&str, &str)] = &[
    ("ui.help.tutorials", "https://github.com/waraq-apps/materialwaraq#readme"),
    ("ui.help.releaseNotes", "https://github.com/waraq-apps/materialwaraq/releases"),
    ("ui.help.requirements", "https://github.com/waraq-apps/materialwaraq#readme"),
    ("ui.help.docs", "https://github.com/waraq-apps/materialwaraq#readme"),
    ("ui.help.automation", "https://github.com/waraq-apps/materialwaraq/blob/main/docs/control-protocol.md"),
    ("ui.help.troubleshooting", "https://github.com/waraq-apps/materialwaraq#readme"),
    ("ui.help.bug", "https://waraqapps.com"),
    ("ui.help.feedback", "https://waraqapps.com"),
    ("ui.help.apps", "https://waraqapps.com"),
    ("ui.help.website", "https://waraqapps.com"),
    ("ui.help.news", "https://github.com/waraq-apps/materialwaraq/releases"),
];

/// The page a Help menu id opens
pub(crate) fn url(id: &str) -> Option<&'static str> {
    HELP_LINKS.iter().find(|(link, _)| *link == id).map(|(_, url)| *url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_link_is_an_https_page_of_waraq_or_this_repository() {
        for (id, url) in HELP_LINKS {
            let host = url.strip_prefix("https://").and_then(|rest| rest.split('/').next()).unwrap_or_default();
            assert!(["waraqapps.com", "github.com"].contains(&host), "{id}: {url}");
            assert!(!url.contains("github.com") || url.contains("/waraq-apps/materialwaraq"), "{id}: {url}");
        }
        assert_eq!(url("ui.help.docs"), Some("https://github.com/waraq-apps/materialwaraq#readme"));
        assert_eq!(url("ui.about"), None);
    }
}
