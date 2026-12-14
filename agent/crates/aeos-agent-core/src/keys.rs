//! docs/KEYS.md lists the same bindings for people. Update both together.

use crate::{Change, Features};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Modifier {
    #[default]
    #[serde(rename = "win")]
    Win,
    #[serde(rename = "alt")]
    Alt,
    #[serde(rename = "ctrl + alt")]
    CtrlAlt,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Held {
    pub win: bool,
    pub alt: bool,
    pub ctrl: bool,
    pub shift: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Left,
    Down,
    Up,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    Next,
    Previous,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    Grow,
    Shrink,
}

/// What a key does in the Alt+Tab switcher.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwitcherStep {
    Next,
    Previous,
    /// Alt was released: switch to the selected window.
    Commit,
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Switcher(SwitcherStep),
    Terminal,
    Launcher,
    Central,
    Notifications,
    QuickSettings,
    PowerUser,
    Overview,
    Power,
    Reload,
    Settings,
    Close,
    Monocle,
    Goto(u8),
    MoveTo(u8),
    Focus(Direction),
    Move(Direction),
    Float,
    CycleLayout(Order),
    Resize(Size),
    FocusCycle(Order),
    Swap(Order),
}

pub const VK_BACK: u16 = 0x08;
pub const VK_CAPITAL: u16 = 0x14;
const VK_ESCAPE: u16 = 0x1B;
const VK_LCONTROL: u16 = 0xA2;
const VK_F23: u16 = 0x86;
const VK_TAB: u16 = 0x09;
const VK_RETURN: u16 = 0x0D;
const VK_LEFT: u16 = 0x25;
const VK_UP: u16 = 0x26;
const VK_RIGHT: u16 = 0x27;
const VK_DOWN: u16 = 0x28;
const VK_SPACE: u16 = 0x20;
const VK_OEM_PLUS: u16 = 0xBB;
const VK_OEM_COMMA: u16 = 0xBC;
const VK_OEM_MINUS: u16 = 0xBD;
const VK_OEM_4: u16 = 0xDB;
const VK_OEM_6: u16 = 0xDD;

const DIRECTIONS: [(Direction, u16, &str); 4] = [
    (Direction::Left, VK_LEFT, "left"),
    (Direction::Down, VK_DOWN, "down"),
    (Direction::Up, VK_UP, "up"),
    (Direction::Right, VK_RIGHT, "right"),
];

/// Every binding as (shift held, virtual key, action).
fn bindings() -> Vec<(bool, u16, Action)> {
    let mut list = vec![
        (false, VK_RETURN, Action::Terminal),
        (false, u16::from(b'D'), Action::Launcher),
        (true, u16::from(b'C'), Action::Central),
        (true, u16::from(b'N'), Action::Notifications),
        (true, u16::from(b'E'), Action::Power),
        (true, u16::from(b'R'), Action::Reload),
        (false, VK_OEM_COMMA, Action::Settings),
        (false, u16::from(b'Q'), Action::Close),
        (false, u16::from(b'F'), Action::Monocle),
        (true, VK_SPACE, Action::Float),
        (false, VK_OEM_4, Action::CycleLayout(Order::Next)),
        (false, VK_OEM_6, Action::CycleLayout(Order::Previous)),
        (false, VK_OEM_MINUS, Action::Resize(Size::Shrink)),
        (false, VK_OEM_PLUS, Action::Resize(Size::Grow)),
        (false, u16::from(b'J'), Action::FocusCycle(Order::Next)),
        (false, u16::from(b'K'), Action::FocusCycle(Order::Previous)),
        (true, u16::from(b'J'), Action::Swap(Order::Next)),
        (true, u16::from(b'K'), Action::Swap(Order::Previous)),
    ];
    for n in 1..=9 {
        list.push((false, u16::from(b'0' + n), Action::Goto(n)));
        list.push((true, u16::from(b'0' + n), Action::MoveTo(n)));
    }
    for (direction, arrow, _) in DIRECTIONS {
        list.push((false, arrow, Action::Focus(direction)));
        list.push((true, arrow, Action::Move(direction)));
    }
    list
}

pub fn modifier_held(modifier: Modifier, held: Held) -> bool {
    match modifier {
        Modifier::Win => held.win && !held.alt && !held.ctrl,
        Modifier::Alt => held.alt && !held.win && !held.ctrl,
        Modifier::CtrlAlt => held.ctrl && held.alt && !held.win,
    }
}

pub fn action(modifier: Modifier, held: Held, key: u16) -> Option<Action> {
    if !modifier_held(modifier, held) {
        return None;
    }
    bindings()
        .into_iter()
        .find(|&(shift, bound, _)| shift == held.shift && bound == key)
        .map(|(_, _, action)| action)
}

/// Windows' own keys that an optional change gives to Aeos: (change, name, virtual key, action).
/// Aeos takes them only with Win as the keys modifier. With Alt or Ctrl+Alt, Windows keeps them.
const WINDOWS_KEYS: [(Change, &str, u16, Action); 4] = [
    (
        Change::QuickSettingsKey,
        "Win+A",
        b'A' as u16,
        Action::QuickSettings,
    ),
    (
        Change::NotificationsKey,
        "Win+N",
        b'N' as u16,
        Action::Notifications,
    ),
    (
        Change::PowerUserKey,
        "Win+X",
        b'X' as u16,
        Action::PowerUser,
    ),
    (Change::OverviewKey, "Win+Tab", VK_TAB, Action::Overview),
];

pub fn is_windows_key(change: Change) -> bool {
    WINDOWS_KEYS.iter().any(|&(c, ..)| c == change)
}

/// The Copilot key sends Win+Shift+F23. Its remap works with any keys modifier.
pub fn windows_key_action(
    modifier: Modifier,
    features: Features,
    held: Held,
    key: u16,
) -> Option<Action> {
    if !held.win || held.alt || held.ctrl {
        return None;
    }
    if held.shift {
        return (key == VK_F23 && features.contains(Change::CopilotKey))
            .then_some(Action::Launcher);
    }
    if modifier != Modifier::Win {
        return None;
    }
    WINDOWS_KEYS
        .iter()
        .find(|&&(change, _, bound, _)| features.contains(change) && bound == key)
        .map(|&(.., action)| action)
}

/// Alt+Tab and Alt+Shift+Tab move through the switcher, and Esc closes it while it is open.
/// Releasing Alt switches; the hook handles that, since it is a modifier release.
pub fn switcher_action(features: Features, held: Held, key: u16, open: bool) -> Option<Action> {
    if !features.contains(Change::SwitcherKey) {
        return None;
    }
    if key == VK_ESCAPE && open {
        return Some(Action::Switcher(SwitcherStep::Cancel));
    }
    let only_alt = held.alt && !held.win && !held.ctrl;
    (only_alt && key == VK_TAB).then_some(Action::Switcher(if held.shift {
        SwitcherStep::Previous
    } else {
        SwitcherStep::Next
    }))
}

/// The key Caps Lock sends instead, if a remap is on.
pub fn caps_lock_target(features: Features) -> Option<u16> {
    if features.contains(Change::CapsEscape) {
        Some(VK_ESCAPE)
    } else if features.contains(Change::CapsCtrl) {
        Some(VK_LCONTROL)
    } else {
        None
    }
}

pub fn is_recovery(held: Held, key: u16) -> bool {
    held.win && held.ctrl && held.alt && !held.shift && key == VK_BACK
}

fn direction_name(direction: Direction) -> &'static str {
    DIRECTIONS
        .iter()
        .find(|entry| entry.0 == direction)
        .map(|entry| entry.2)
        .unwrap_or_default()
}

fn order_name(order: Order) -> &'static str {
    match order {
        Order::Next => "next",
        Order::Previous => "previous",
    }
}

impl Action {
    /// The first command. An ordered swap needs the current layout before choosing a direction.
    pub fn wakuc_args(self) -> Vec<String> {
        let toggle = |name: &str| vec!["call".into(), "aeos".into(), "toggle".into(), name.into()];
        match self {
            Action::Terminal => vec!["call".into(), "aeos".into(), "terminal".into()],
            Action::Central => toggle("central"),
            Action::Launcher => vec!["surface".into(), "toggle".into(), "launcher".into()],
            Action::Notifications => toggle("notifications"),
            Action::Switcher(step) => {
                let step = match step {
                    SwitcherStep::Next => "next",
                    SwitcherStep::Previous => "previous",
                    SwitcherStep::Commit => "commit",
                    SwitcherStep::Cancel => "cancel",
                };
                vec!["call".into(), "aeos".into(), "switcher".into(), step.into()]
            }
            Action::QuickSettings => toggle("quick"),
            Action::PowerUser => toggle("poweruser"),
            Action::Overview => toggle("overview"),
            Action::Power => vec!["surface".into(), "toggle".into(), "power".into()],
            Action::Settings => toggle("settings"),
            Action::Reload => vec!["reload".into()],
            Action::Close => vec!["tile".into(), "close".into()],
            Action::Monocle => vec!["tile".into(), "monocle".into()],
            Action::Goto(n) => vec!["desktop".into(), "goto".into(), n.to_string()],
            Action::MoveTo(n) => vec!["desktop".into(), "move".into(), n.to_string()],
            Action::Focus(d) => vec!["tile".into(), "focus".into(), direction_name(d).into()],
            Action::Move(d) => vec!["tile".into(), "move".into(), direction_name(d).into()],
            Action::Float => vec!["tile".into(), "toggle".into()],
            Action::CycleLayout(order) => {
                vec!["tile".into(), "layout".into(), order_name(order).into()]
            }
            Action::Resize(size) => {
                let change = match size {
                    Size::Grow => "increase",
                    Size::Shrink => "decrease",
                };
                vec![
                    "tile".into(),
                    "resize".into(),
                    "horizontal".into(),
                    change.into(),
                ]
            }
            Action::FocusCycle(order) => {
                vec!["tile".into(), "focus".into(), order_name(order).into()]
            }
            Action::Swap(_) => vec!["tile".into(), "status".into()],
        }
    }

    fn describe(self) -> String {
        match self {
            Action::Terminal => "open Windows Terminal".into(),
            Action::Central => "toggle Central Command".into(),
            Action::Launcher => "open the launcher".into(),
            Action::Notifications => "toggle the notification popup".into(),
            Action::Switcher(SwitcherStep::Next) => "switch to the next recent window".into(),
            Action::Switcher(SwitcherStep::Previous) => "switch to the previous window".into(),
            Action::Switcher(SwitcherStep::Commit) => "switch to the selected window".into(),
            Action::Switcher(SwitcherStep::Cancel) => "close the window switcher".into(),
            Action::QuickSettings => "toggle quick settings".into(),
            Action::PowerUser => "toggle the power-user menu".into(),
            Action::Overview => "toggle the workspace overview".into(),
            Action::Power => "open the power menu".into(),
            Action::Reload => "reload the shell".into(),
            Action::Settings => "open the settings window".into(),
            Action::Close => "close the focused window".into(),
            Action::Monocle => "fullscreen the focused window".into(),
            Action::Goto(n) => format!("go to workspace {n}"),
            Action::MoveTo(n) => format!("move the focused window to workspace {n}"),
            Action::Focus(d) => format!("focus the window to the {}", direction_name(d)),
            Action::Move(d) => format!("move the focused window {}", direction_name(d)),
            Action::Float => "float or tile the focused window".into(),
            Action::CycleLayout(order) => format!("switch to the {} layout", order_name(order)),
            Action::Resize(Size::Grow) => "grow the main area".into(),
            Action::Resize(Size::Shrink) => "shrink the main area".into(),
            Action::FocusCycle(order) => format!("focus the {} tiled window", order_name(order)),
            Action::Swap(order) => format!(
                "swap with the {} window (main and stack)",
                order_name(order)
            ),
        }
    }
}

fn key_name(key: u16) -> String {
    match key {
        VK_RETURN => "Enter".into(),
        VK_SPACE => "Space".into(),
        VK_OEM_MINUS => "Minus".into(),
        VK_OEM_PLUS => "Equals".into(),
        VK_OEM_4 => "[".into(),
        VK_OEM_6 => "]".into(),
        VK_OEM_COMMA => "Comma".into(),
        VK_LEFT => "Left".into(),
        VK_UP => "Up".into(),
        VK_RIGHT => "Right".into(),
        VK_DOWN => "Down".into(),
        _ => char::from_u32(u32::from(key)).unwrap_or('?').to_string(),
    }
}

pub fn describe(modifier: Modifier, features: Features) -> Vec<(String, String)> {
    let prefix = match modifier {
        Modifier::Win => "Win",
        Modifier::Alt => "Alt",
        Modifier::CtrlAlt => "Ctrl+Alt",
    };
    let mut list: Vec<(String, String)> = bindings()
        .into_iter()
        .map(|(shift, key, action)| {
            let shift = if shift { "Shift+" } else { "" };
            (
                format!("{prefix}+{shift}{}", key_name(key)),
                action.describe(),
            )
        })
        .collect();
    if let Some(target) = caps_lock_target(features) {
        let effect = if target == VK_ESCAPE {
            "send Escape"
        } else {
            "act as Ctrl"
        };
        list.push(("Caps Lock".into(), effect.into()));
    }
    if features.contains(Change::CopilotKey) {
        list.push(("Copilot key".into(), Action::Launcher.describe()));
    }
    for (change, name, _, action) in WINDOWS_KEYS {
        if modifier == Modifier::Win && features.contains(change) {
            list.push((name.into(), action.describe()));
        }
    }
    if features.contains(Change::SwitcherKey) {
        for (keys, step) in [
            ("Alt+Tab", SwitcherStep::Next),
            ("Alt+Shift+Tab", SwitcherStep::Previous),
        ] {
            list.push((keys.into(), Action::Switcher(step).describe()));
        }
    }
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIN: Held = Held {
        win: true,
        alt: false,
        ctrl: false,
        shift: false,
    };

    #[test]
    fn bindings_are_unique() {
        let list = bindings();
        for (i, a) in list.iter().enumerate() {
            assert!(
                list[i + 1..].iter().all(|b| (a.0, a.1) != (b.0, b.1)),
                "{a:?}"
            );
        }
    }

    #[test]
    fn match_only_the_chosen_modifier() {
        assert_eq!(
            action(Modifier::Win, WIN, u16::from(b'D')),
            Some(Action::Launcher)
        );
        let shifted = Held { shift: true, ..WIN };
        assert_eq!(
            action(Modifier::Win, shifted, u16::from(b'9')),
            Some(Action::MoveTo(9))
        );
        assert_eq!(
            action(Modifier::Win, shifted, VK_SPACE),
            Some(Action::Float)
        );
        assert_eq!(action(Modifier::Win, WIN, VK_SPACE), None);
        assert_eq!(
            action(Modifier::Win, WIN, VK_OEM_4),
            Some(Action::CycleLayout(Order::Next))
        );
        assert_eq!(
            action(Modifier::Win, WIN, u16::from(b'J')),
            Some(Action::FocusCycle(Order::Next))
        );
        assert_eq!(action(Modifier::Alt, WIN, u16::from(b'D')), None);
        let ctrl_win = Held { ctrl: true, ..WIN };
        assert_eq!(action(Modifier::Win, ctrl_win, u16::from(b'D')), None);
        let ctrl_alt = Held {
            win: false,
            alt: true,
            ctrl: true,
            shift: false,
        };
        assert_eq!(
            action(Modifier::CtrlAlt, ctrl_alt, VK_RIGHT),
            Some(Action::Focus(Direction::Right))
        );
    }

    #[test]
    fn leave_unbound_keys_to_windows() {
        for key in *b"HLX" {
            assert_eq!(action(Modifier::Win, WIN, u16::from(key)), None);
        }
        assert!(
            !describe(Modifier::Win, Features::default())
                .iter()
                .any(|(keys, _)| keys == "Win+L")
        );
    }

    #[test]
    fn ordered_swaps_use_the_configured_modifier() {
        for (modifier, held) in [
            (Modifier::Win, WIN),
            (
                Modifier::Alt,
                Held {
                    alt: true,
                    ..Held::default()
                },
            ),
            (
                Modifier::CtrlAlt,
                Held {
                    alt: true,
                    ctrl: true,
                    ..Held::default()
                },
            ),
        ] {
            for (key, order) in [(b'J', Order::Next), (b'K', Order::Previous)] {
                assert_eq!(
                    action(modifier, held, key.into()),
                    Some(Action::FocusCycle(order))
                );
                assert_eq!(
                    action(
                        modifier,
                        Held {
                            shift: true,
                            ..held
                        },
                        key.into()
                    ),
                    Some(Action::Swap(order))
                );
            }
        }
    }

    #[test]
    fn recovery_needs_every_modifier() {
        let all = Held {
            win: true,
            alt: true,
            ctrl: true,
            shift: false,
        };
        assert!(is_recovery(all, VK_BACK));
        assert!(!is_recovery(Held { alt: false, ..all }, VK_BACK));
    }

    #[test]
    fn remaps_follow_their_changes() {
        let copilot = Held { shift: true, ..WIN };
        let none = Features::default();
        let x = u16::from(b'X');
        let win = |features, held, key| windows_key_action(Modifier::Win, features, held, key);
        assert_eq!(win(none, copilot, VK_F23), None);
        let on = none.with(Change::CopilotKey, true);
        assert_eq!(win(on, copilot, VK_F23), Some(Action::Launcher));
        assert_eq!(
            windows_key_action(Modifier::Alt, on, copilot, VK_F23),
            Some(Action::Launcher)
        );
        assert_eq!(win(on, WIN, VK_F23), None);
        assert_eq!(win(on, WIN, x), None);
        let panels = on.with(Change::PowerUserKey, true);
        assert_eq!(win(panels, WIN, x), Some(Action::PowerUser));
        assert_eq!(win(panels, Held { ctrl: true, ..WIN }, x), None);
        assert_eq!(win(panels, WIN, VK_TAB), None);
        let overview = panels.with(Change::OverviewKey, true);
        assert_eq!(win(overview, WIN, VK_TAB), Some(Action::Overview));
        // With another keys modifier, Windows keeps its own keys.
        for modifier in [Modifier::Alt, Modifier::CtrlAlt] {
            assert_eq!(windows_key_action(modifier, overview, WIN, x), None);
            assert!(
                !describe(modifier, overview)
                    .iter()
                    .any(|(keys, _)| keys == "Win+X")
            );
        }
        assert_eq!(caps_lock_target(none), None);
        assert_eq!(
            caps_lock_target(none.with(Change::CapsCtrl, true)),
            Some(VK_LCONTROL)
        );
        assert!(
            describe(Modifier::Win, on)
                .iter()
                .any(|(keys, _)| keys == "Copilot key")
        );
    }

    #[test]
    fn switcher_takes_alt_tab_and_esc_only_while_open() {
        let alt = Held {
            alt: true,
            ..Held::default()
        };
        let on = Features::default().with(Change::SwitcherKey, true);
        assert_eq!(
            switcher_action(Features::default(), alt, VK_TAB, false),
            None
        );
        assert_eq!(
            switcher_action(on, alt, VK_TAB, false),
            Some(Action::Switcher(SwitcherStep::Next))
        );
        let back = Held { shift: true, ..alt };
        assert_eq!(
            switcher_action(on, back, VK_TAB, true),
            Some(Action::Switcher(SwitcherStep::Previous))
        );
        assert_eq!(switcher_action(on, Held::default(), VK_ESCAPE, false), None);
        assert_eq!(
            switcher_action(on, Held::default(), VK_ESCAPE, true),
            Some(Action::Switcher(SwitcherStep::Cancel))
        );
        assert_eq!(switcher_action(on, WIN, VK_TAB, false), None);
    }

    #[test]
    fn actions_become_fixed_wakuc_commands() {
        assert_eq!(
            Action::Move(Direction::Up).wakuc_args(),
            ["tile", "move", "up"]
        );
        assert_eq!(Action::Goto(3).wakuc_args(), ["desktop", "goto", "3"]);
        assert_eq!(
            Action::Central.wakuc_args(),
            ["call", "aeos", "toggle", "central"]
        );
        assert_eq!(Action::Terminal.wakuc_args(), ["call", "aeos", "terminal"]);
        assert_eq!(
            Action::Resize(Size::Grow).wakuc_args(),
            ["tile", "resize", "horizontal", "increase"]
        );
        assert_eq!(
            Action::FocusCycle(Order::Previous).wakuc_args(),
            ["tile", "focus", "previous"]
        );
        assert_eq!(
            Action::Notifications.wakuc_args(),
            ["call", "aeos", "toggle", "notifications"]
        );
    }

    #[test]
    fn modifier_reads_the_settings_spelling() {
        assert_eq!(
            serde_json::from_str::<Modifier>("\"ctrl + alt\"").unwrap(),
            Modifier::CtrlAlt
        );
        assert!(serde_json::from_str::<Modifier>("\"shift\"").is_err());
    }
}
