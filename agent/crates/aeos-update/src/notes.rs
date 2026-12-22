const GROUPS: [(&str, &str); 3] = [
    ("feat", "New Features"),
    ("fix", "Fixes"),
    ("perf", "Performance"),
];

/// Groups commit messages like the changelog does. Maintenance, such as `docs` and `ci`, shows only when
/// nothing else changed.
pub(crate) fn from_commits(messages: &[String]) -> String {
    let changes: Vec<_> = messages.iter().map(|message| split(message)).collect();
    let sections: Vec<_> = GROUPS
        .iter()
        .filter_map(|(kind, title)| section(title, changes.iter().filter(|(own, _)| own == kind)))
        .collect();
    if sections.is_empty() {
        return section("Maintenance", changes.iter()).unwrap_or_default();
    }
    sections.join("\n\n")
}

/// The type and text of a message, such as `feat(bar)!: show the battery`.
fn split(message: &str) -> (&str, &str) {
    message
        .split_once(": ")
        .filter(|(prefix, _)| !prefix.contains(' '))
        .map_or(("", message), |(prefix, text)| {
            let end = prefix.find(['(', '!']).unwrap_or(prefix.len());
            (&prefix[..end], text)
        })
}

fn section<'a>(
    title: &str,
    changes: impl Iterator<Item = &'a (&'a str, &'a str)>,
) -> Option<String> {
    let lines: Vec<_> = changes
        .map(|(_, text)| format!("- {}", capitalized(text)))
        .collect();
    (!lines.is_empty()).then(|| format!("### {title}\n\n{}", lines.join("\n")))
}

fn capitalized(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commits_become_grouped_notes_without_maintenance() {
        let messages = [
            "fix: restore hidden windows",
            "docs: describe the updater",
            "feat(bar)!: show the battery",
            "fixed something",
            "fix: keep the font",
            "ci: cache cargo",
        ]
        .map(str::to_owned);
        assert_eq!(
            from_commits(&messages),
            "### New Features\n\n- Show the battery\n\n### Fixes\n\n- Restore hidden windows\n- Keep the font"
        );
    }

    #[test]
    fn a_build_with_only_maintenance_lists_it() {
        let messages =
            ["ci: link the full changelog", "Update the readme: links"].map(str::to_owned);
        assert_eq!(
            from_commits(&messages),
            "### Maintenance\n\n- Link the full changelog\n- Update the readme: links"
        );
    }
}
