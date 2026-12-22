const GROUPS: [(&str, &str); 3] = [
    ("feat", "New Features"),
    ("fix", "Fixes"),
    ("perf", "Performance"),
];

/// Groups commit messages like the changelog does. Leaves out maintenance, such as `docs` and `ci`.
pub(crate) fn from_commits(messages: &[String]) -> String {
    let sections = GROUPS.iter().filter_map(|(kind, title)| {
        let lines: Vec<_> = messages
            .iter()
            .filter_map(|message| {
                let (prefix, text) = message.split_once(": ")?;
                // Such as "feat", "feat(bar)", or "feat!".
                let own = prefix.split(['(', '!']).next()?;
                (own == *kind).then(|| format!("- {}", capitalized(text)))
            })
            .collect();
        (!lines.is_empty()).then(|| format!("### {title}\n\n{}", lines.join("\n")))
    });
    sections.collect::<Vec<_>>().join("\n\n")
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
        assert_eq!(from_commits(&messages[1..2]), "");
    }
}
