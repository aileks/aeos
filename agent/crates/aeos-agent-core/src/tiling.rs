use crate::layout::Layout;
use regex::{Regex, RegexBuilder};
use serde::Deserialize;

/// Keep these defaults in sync with defaults.json.
pub const DEFAULT_GAP: i32 = 8;
pub const DEFAULT_RATIO: f64 = 0.5;
const MAX_GAP: i64 = 200;
/// Bound the cost of matching user-supplied title patterns.
const MAX_PATTERN_BYTES: usize = 1 << 16;

#[derive(Debug, Default, Deserialize)]
pub struct TilingSettings {
    pub layout: Option<String>,
    pub gap: Option<i64>,
    pub ratio: Option<f64>,
    pub rules: Option<Vec<RuleSettings>>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleSettings {
    pub process: Option<String>,
    pub class: Option<String>,
    pub title: Option<String>,
    pub action: RuleKind,
    /// 1 to 9. Workspace rules only.
    pub workspace: Option<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RuleKind {
    Float,
    Ignore,
    Workspace,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleAction {
    Float,
    Ignore,
    /// A workspace number, 0 to 8.
    Workspace(usize),
}

/// All supplied fields must match case-insensitively. Only titles allow regular expressions.
#[derive(Clone, Debug)]
pub struct Rule {
    process: Option<String>,
    class: Option<String>,
    title: Option<Regex>,
    action: RuleAction,
}

#[derive(Clone, Debug)]
pub struct Tiling {
    pub layout: Layout,
    /// Pixels at 100% display scale.
    pub gap: i32,
    /// Main area's share of the width that Main + Stack starts with.
    pub ratio: f64,
    pub rules: Vec<Rule>,
}

impl Default for Tiling {
    fn default() -> Self {
        Self {
            layout: Layout::MainStack,
            gap: DEFAULT_GAP,
            ratio: DEFAULT_RATIO,
            rules: vec![Rule {
                process: Some("waku.exe".into()),
                class: None,
                title: Some(pattern("^Central Command$").expect("valid default rule")),
                action: RuleAction::Float,
            }],
        }
    }
}

fn pattern(text: &str) -> Result<Regex, regex::Error> {
    RegexBuilder::new(text)
        .case_insensitive(true)
        .size_limit(MAX_PATTERN_BYTES)
        .build()
}

/// Whether a rule can use this title pattern. The error leaves the pattern out, because the shell logs it.
pub fn check_title(text: &str) -> Result<(), String> {
    pattern(text).map(drop).map_err(|error| {
        let error = error.to_string();
        // A syntax error quotes the pattern first.
        let reason = error.lines().last().unwrap_or_default();
        let reason = reason.trim_start_matches("error: ").trim_end_matches('.');
        format!("Can't use this title pattern: {reason}.")
    })
}

fn non_empty(text: Option<String>) -> Option<String> {
    text.map(|t| t.trim().to_owned()).filter(|t| !t.is_empty())
}

impl Rule {
    fn read(settings: RuleSettings) -> Result<Rule, String> {
        let action = match (settings.action, settings.workspace) {
            (RuleKind::Float, None) => RuleAction::Float,
            (RuleKind::Ignore, None) => RuleAction::Ignore,
            (RuleKind::Workspace, Some(number @ 1..=9)) => {
                RuleAction::Workspace(usize::from(number) - 1)
            }
            (RuleKind::Workspace, _) => {
                return Err("A workspace rule needs a workspace from 1 to 9".into());
            }
            (_, Some(_)) => return Err("Only a workspace rule takes a workspace".into()),
        };
        let rule = Rule {
            process: non_empty(settings.process),
            class: non_empty(settings.class),
            title: non_empty(settings.title)
                .map(|t| pattern(&t).map_err(|e| format!("Invalid title pattern {t:?}: {e}")))
                .transpose()?,
            action,
        };
        if rule.process.is_none() && rule.class.is_none() && rule.title.is_none() {
            return Err("A rule needs a process, class, or title".into());
        }
        Ok(rule)
    }

    fn matches(&self, process: &str, class: &str, title: &str) -> bool {
        self.process
            .as_ref()
            .is_none_or(|p| p.eq_ignore_ascii_case(process))
            && self
                .class
                .as_ref()
                .is_none_or(|c| c.eq_ignore_ascii_case(class))
            && self.title.as_ref().is_none_or(|t| t.is_match(title))
    }
}

impl Tiling {
    /// Invalid rules produce warnings without discarding the rest of the settings.
    pub fn read(settings: TilingSettings) -> Result<(Tiling, Vec<String>), String> {
        let mut tiling = Tiling::default();
        if let Some(name) = settings.layout {
            tiling.layout =
                Layout::from_setting(&name).ok_or(format!("Unknown layout {name:?}"))?;
        }
        if let Some(gap) = settings.gap {
            if !(0..=MAX_GAP).contains(&gap) {
                return Err(format!("The gap must be 0 to {MAX_GAP} pixels"));
            }
            tiling.gap = gap as i32;
        }
        if let Some(ratio) = settings.ratio {
            if !(ratio > 0.0 && ratio < 1.0) {
                return Err("The main area ratio must be between 0 and 1".into());
            }
            tiling.ratio = ratio.clamp(crate::workspaces::RATIO_MIN, crate::workspaces::RATIO_MAX);
        }
        let mut skipped = vec![];
        if let Some(rules) = settings.rules {
            tiling.rules = rules
                .into_iter()
                .filter_map(|rule| Rule::read(rule).map_err(|e| skipped.push(e)).ok())
                .collect();
        }
        Ok((tiling, skipped))
    }

    pub fn rule(&self, process: &str, class: &str, title: &str) -> Option<RuleAction> {
        self.rules
            .iter()
            .find(|rule| rule.matches(process, class, title))
            .map(|rule| rule.action)
    }
}

/// Rules can manage shell windows such as Central Command, but never the bar or panels.
const SHELL_PROCESS: &str = "waku.exe";

/// File Explorer's copy, move, and delete windows, with prompts such as "File In Use". They are ignored
/// unless a rule matches. A default rule would be lost once someone saves their own list.
const FILE_OPERATION_CLASS: &str = "OperationStatusWindow";

/// Splash, desktop, taskbar, and menu windows, as waku's tiler skipped them.
const IGNORED_CLASSES: [&str; 14] = [
    "MsoSplash",
    "SplashScreen",
    "Splash",
    "Progman",
    "WorkerW",
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
    "ForegroundStaging",
    "ApplicationManager_DesktopShellWindow",
    "Windows.UI.Core.CoreWindow",
    "XamlExplorerHostIslandWindow",
    "TopLevelWindowForOverflowXamlIsland",
    "tooltips_class32",
    "#32768",
];

#[derive(Clone, Copy, Debug, Default)]
pub struct Facts<'a> {
    pub process: &'a str,
    pub class: &'a str,
    pub title: &'a str,
    pub visible: bool,
    /// Cloaked by someone else, such as a virtual desktop.
    pub cloaked: bool,
    pub minimized: bool,
    /// Owned by a visible window, such as a dialog.
    pub owned: bool,
    pub tool: bool,
    pub caption: bool,
    pub resizable: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Manage {
        floating: bool,
        workspace: Option<usize>,
    },
    /// Not ready yet: minimized or still without a title.
    Retry,
    Ignore,
}

impl Tiling {
    /// Fixed-size windows float so they can still belong to a workspace.
    pub fn classify(&self, facts: &Facts) -> Verdict {
        if !facts.visible || facts.cloaked || facts.owned || facts.tool || !facts.caption {
            return Verdict::Ignore;
        }
        if IGNORED_CLASSES
            .iter()
            .any(|class| class.eq_ignore_ascii_case(facts.class))
        {
            return Verdict::Ignore;
        }
        if facts.minimized || facts.title.is_empty() {
            return Verdict::Retry;
        }
        let floating = !facts.resizable;
        match self.rule(facts.process, facts.class, facts.title) {
            Some(RuleAction::Ignore) => Verdict::Ignore,
            Some(RuleAction::Float) => Verdict::Manage {
                floating: true,
                workspace: None,
            },
            Some(RuleAction::Workspace(number)) => Verdict::Manage {
                floating,
                workspace: Some(number),
            },
            None if facts.process.eq_ignore_ascii_case(SHELL_PROCESS)
                || facts.class.eq_ignore_ascii_case(FILE_OPERATION_CLASS) =>
            {
                Verdict::Ignore
            }
            None => Verdict::Manage {
                floating,
                workspace: None,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const APP: Facts = Facts {
        process: "notepad.exe",
        class: "Notepad",
        title: "Untitled - Notepad",
        visible: true,
        cloaked: false,
        minimized: false,
        owned: false,
        tool: false,
        caption: true,
        resizable: true,
    };

    #[test]
    fn classify_ordinary_windows_dialogs_and_the_shell() {
        let tiling = Tiling::default();
        let tile = Verdict::Manage {
            floating: false,
            workspace: None,
        };
        assert_eq!(tiling.classify(&APP), tile);
        let explorer = Facts {
            process: "explorer.exe",
            class: "CabinetWClass",
            title: "Downloads",
            ..APP
        };
        assert_eq!(tiling.classify(&explorer), tile);
        assert_eq!(
            tiling.classify(&Facts {
                resizable: false,
                ..APP
            }),
            Verdict::Manage {
                floating: true,
                workspace: None
            }
        );
        assert_eq!(tiling.classify(&Facts { title: "", ..APP }), Verdict::Retry);
        assert_eq!(
            tiling.classify(&Facts {
                minimized: true,
                ..APP
            }),
            Verdict::Retry
        );
        for facts in [
            Facts { owned: true, ..APP },
            Facts { tool: true, ..APP },
            Facts {
                cloaked: true,
                ..APP
            },
            Facts {
                caption: false,
                ..APP
            },
            Facts {
                class: "progman",
                ..APP
            },
            Facts {
                class: "OperationStatusWindow",
                title: "42% complete",
                ..explorer
            },
            Facts {
                process: "waku.exe",
                title: "Aeos",
                ..APP
            },
        ] {
            assert_eq!(tiling.classify(&facts), Verdict::Ignore, "{facts:?}");
        }
        assert_eq!(
            tiling.classify(&Facts {
                process: "waku.exe",
                title: "Central Command",
                ..APP
            }),
            Verdict::Manage {
                floating: true,
                workspace: None
            }
        );
        let assigned =
            read(r#"{"rules":[{"process":"notepad.exe","action":"workspace","workspace":2}]}"#)
                .unwrap();
        assert_eq!(
            assigned.classify(&APP),
            Verdict::Manage {
                floating: false,
                workspace: Some(1)
            }
        );
    }

    fn read(json: &str) -> Result<Tiling, String> {
        let (tiling, skipped) =
            Tiling::read(serde_json::from_str(json).map_err(|e| e.to_string())?)?;
        assert!(skipped.is_empty(), "{skipped:?}");
        Ok(tiling)
    }

    #[test]
    fn defaults_match_defaults_json() {
        let shipped: serde_json::Value =
            serde_json::from_str(include_str!("../../../../defaults.json")).unwrap();
        let tiling = Tiling::read(serde_json::from_value(shipped["tiling"].clone()).unwrap())
            .unwrap()
            .0;
        let default = Tiling::default();
        assert_eq!(
            (tiling.layout, tiling.gap, tiling.ratio),
            (default.layout, default.gap, default.ratio)
        );
        assert_eq!(tiling.rules.len(), default.rules.len());
        for (read, built) in tiling.rules.iter().zip(&default.rules) {
            assert_eq!(read.process, built.process);
            assert_eq!(read.class, built.class);
            assert_eq!(
                read.title.as_ref().map(Regex::as_str),
                built.title.as_ref().map(Regex::as_str)
            );
            assert_eq!(read.action, built.action);
        }
    }

    #[test]
    fn an_unknown_setting_keeps_the_others() {
        assert_eq!(read(r#"{"gap":3,"newer":true}"#).unwrap().gap, 3);
    }

    #[test]
    fn explorer_file_windows_stay_ignored_with_saved_rules() {
        let dialog = Facts {
            process: "explorer.exe",
            class: "OperationStatusWindow",
            title: "File In Use",
            ..APP
        };
        let saved = read(r#"{"rules":[{"process":"Taskmgr.exe","action":"float"}]}"#).unwrap();
        assert_eq!(saved.classify(&dialog), Verdict::Ignore);
        let chosen = read(r#"{"rules":[{"process":"explorer.exe","action":"float"}]}"#).unwrap();
        assert_eq!(
            chosen.classify(&dialog),
            Verdict::Manage {
                floating: true,
                workspace: None
            }
        );
    }

    #[test]
    fn rules_match_like_waku() {
        let tiling = read(
            r#"{"rules":[
                {"process":"Calculator.exe","action":"float"},
                {"class":"TaskManagerWindow","action":"ignore"},
                {"title":"- Mail$","action":"workspace","workspace":3}
            ]}"#,
        )
        .unwrap();
        assert_eq!(
            tiling.rule("calculator.EXE", "x", "Calc"),
            Some(RuleAction::Float)
        );
        assert_eq!(
            tiling.rule("taskmgr.exe", "taskmanagerwindow", ""),
            Some(RuleAction::Ignore)
        );
        assert_eq!(
            tiling.rule("olk.exe", "x", "Inbox - MAIL"),
            Some(RuleAction::Workspace(2))
        );
        assert_eq!(tiling.rule("olk.exe", "x", "Mail draft"), None);
        assert_eq!(
            Tiling::default().rule("waku.exe", "Qt", "Central Command"),
            Some(RuleAction::Float)
        );
    }

    #[test]
    fn invalid_settings_are_refused() {
        for json in [
            r#"{"layout":"spiral"}"#,
            r#"{"gap":-1}"#,
            r#"{"ratio":1}"#,
            r#"{"rules":[{"process":"a.exe","action":"tile"}]}"#,
            r#"{"gap":"3"}"#,
        ] {
            assert!(read(json).is_err(), "{json}");
        }
    }

    #[test]
    fn a_title_pattern_can_be_checked_before_it_is_saved() {
        for text in [
            "- Mail$",
            "^Settings",
            "(a|b)+",
            "(?i)hello",
            r#"say "hi" \\"#,
        ] {
            assert_eq!(check_title(text), Ok(()), "{text}");
        }
        for text in [
            r"secret\q",
            r"\d{1000}",
            "^(?!secret).+",
            r"(secret)\1",
            "secret(",
        ] {
            let error = check_title(text).unwrap_err();
            assert!(
                !error.contains("secret") && !error.contains('\n'),
                "{error}"
            );
        }
    }

    #[test]
    fn a_rule_the_agent_cannot_use_is_skipped_alone() {
        for rule in [
            r#"{"action":"float"}"#,
            r#"{"process":"a.exe","action":"workspace"}"#,
            r#"{"process":"a.exe","action":"workspace","workspace":10}"#,
            r#"{"process":"a.exe","action":"float","workspace":2}"#,
            r#"{"title":"(","action":"float"}"#,
            r#"{"title":"^(?!Settings).+","action":"float"}"#,
        ] {
            let json =
                format!(r#"{{"gap":20,"rules":[{rule},{{"process":"b.exe","action":"ignore"}}]}}"#);
            let (tiling, skipped) = Tiling::read(serde_json::from_str(&json).unwrap()).unwrap();
            assert_eq!(
                (tiling.gap, tiling.rules.len(), skipped.len()),
                (20, 1, 1),
                "{rule}"
            );
        }
    }
}
