//! Where the Help menu's links go: this app's repository and its issue tracker, nowhere else

/// Help menu ids and the pages they open
pub(crate) const HELP_LINKS: &[(&str, &str)] = &[
    ("ui.help.releaseNotes", "https://github.com/DanielPierre2023/add-material/releases"),
    ("ui.help.docs", "https://github.com/DanielPierre2023/add-material#readme"),
    ("ui.help.automation", "https://github.com/DanielPierre2023/add-material/blob/main/docs/control-protocol.md"),
    ("ui.help.bug", "https://github.com/DanielPierre2023/add-material/issues/new"),
    ("ui.help.website", "https://github.com/DanielPierre2023/add-material"),
    ("ui.help.news", "https://github.com/DanielPierre2023/add-material/releases"),
];

/// The page a Help menu id opens
pub(crate) fn url(id: &str) -> Option<&'static str> {
    HELP_LINKS.iter().find(|(link, _)| *link == id).map(|(_, url)| *url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_link_is_an_https_page_of_this_repository() {
        for (id, url) in HELP_LINKS {
            let host = url.strip_prefix("https://").and_then(|rest| rest.split('/').next()).unwrap_or_default();
            assert_eq!(host, "github.com", "{id}: {url}");
            assert!(url.starts_with("https://github.com/DanielPierre2023/add-material"), "{id}: {url}");
        }
        assert_eq!(url("ui.help.docs"), Some("https://github.com/DanielPierre2023/add-material#readme"));
        assert_eq!(url("ui.about"), None);
    }
}
