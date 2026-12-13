//! The key bindings the agent's keyboard hook handles, and the wakuc command each one runs.
//! docs/KEYS.md lists the same bindings for people.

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

/// The modifier keys held when a key goes down.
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
pub enum Action {
    Terminal,
    Launcher,
    Notifications,
    Power,
    Reload,
    Settings,
    Close,
    Monocle,
    Goto(u8),
    MoveTo(u8),
    Focus(Direction),
    Move(Direction),
}

// Virtual-key codes (WinUser.h).
pub const VK_BACK: u16 = 0x08;
const VK_RETURN: u16 = 0x0D;
const VK_LEFT: u16 = 0x25;
const VK_UP: u16 = 0x26;
const VK_RIGHT: u16 = 0x27;
const VK_DOWN: u16 = 0x28;
const VK_OEM_COMMA: u16 = 0xBC;

const DIRECTIONS: [(Direction, u8, u16, &str); 4] = [
    (Direction::Left, b'H', VK_LEFT, "left"),
    (Direction::Down, b'J', VK_DOWN, "down"),
    (Direction::Up, b'K', VK_UP, "up"),
    (Direction::Right, b'L', VK_RIGHT, "right"),
];

/// Every binding as (shift held, virtual key, action).
fn bindings() -> Vec<(bool, u16, Action)> {
    let mut list = vec![
        (false, VK_RETURN, Action::Terminal),
        (false, u16::from(b'D'), Action::Launcher),
        (true, u16::from(b'N'), Action::Notifications),
        (true, u16::from(b'E'), Action::Power),
        (true, u16::from(b'R'), Action::Reload),
        (false, VK_OEM_COMMA, Action::Settings),
        (false, u16::from(b'Q'), Action::Close),
        (false, u16::from(b'F'), Action::Monocle),
    ];
    for n in 1..=9 {
        list.push((false, u16::from(b'0' + n), Action::Goto(n)));
        list.push((true, u16::from(b'0' + n), Action::MoveTo(n)));
    }
    for (direction, letter, arrow, _) in DIRECTIONS {
        for key in [u16::from(letter), arrow] {
            list.push((false, key, Action::Focus(direction)));
            list.push((true, key, Action::Move(direction)));
        }
    }
    list
}

fn modifier_held(modifier: Modifier, held: Held) -> bool {
    match modifier {
        Modifier::Win => held.win && !held.alt && !held.ctrl,
        Modifier::Alt => held.alt && !held.win && !held.ctrl,
        Modifier::CtrlAlt => held.ctrl && held.alt && !held.win,
    }
}

/// The action for a key going down, if it is bound. Win+L stays with Windows, which locks the PC.
pub fn action(modifier: Modifier, held: Held, key: u16) -> Option<Action> {
    if !modifier_held(modifier, held) || (modifier == Modifier::Win && key == u16::from(b'L')) {
        return None;
    }
    bindings()
        .into_iter()
        .find(|&(shift, bound, _)| shift == held.shift && bound == key)
        .map(|(_, _, action)| action)
}

/// Win+Ctrl+Alt+Backspace stops the agent's key handling and restores the Windows taskbar.
pub fn is_recovery(held: Held, key: u16) -> bool {
    held.win && held.ctrl && held.alt && !held.shift && key == VK_BACK
}

fn direction_name(direction: Direction) -> &'static str {
    DIRECTIONS
        .iter()
        .find(|entry| entry.0 == direction)
        .map(|entry| entry.3)
        .unwrap_or_default()
}

impl Action {
    /// The wakuc arguments that perform the action, after `--config-home`.
    pub fn wakuc_args(self) -> Vec<String> {
        let words: Vec<String> = match self {
            Action::Terminal => vec!["call".into(), "aeos".into(), "terminal".into()],
            Action::Launcher => vec!["surface".into(), "toggle".into(), "launcher".into()],
            Action::Notifications => {
                vec!["surface".into(), "toggle".into(), "notifications".into()]
            }
            Action::Power => vec!["surface".into(), "toggle".into(), "power".into()],
            Action::Settings => vec!["surface".into(), "toggle".into(), "settings".into()],
            Action::Reload => vec!["reload".into()],
            Action::Close => vec!["tile".into(), "close".into()],
            Action::Monocle => vec!["tile".into(), "monocle".into()],
            Action::Goto(n) => vec!["desktop".into(), "goto".into(), n.to_string()],
            Action::MoveTo(n) => vec!["desktop".into(), "move".into(), n.to_string()],
            Action::Focus(d) => vec!["tile".into(), "focus".into(), direction_name(d).into()],
            Action::Move(d) => vec!["tile".into(), "move".into(), direction_name(d).into()],
        };
        words
    }

    fn describe(self) -> String {
        match self {
            Action::Terminal => "open Windows Terminal".into(),
            Action::Launcher => "open the launcher".into(),
            Action::Notifications => "open the notification center".into(),
            Action::Power => "open the power menu".into(),
            Action::Reload => "reload the shell".into(),
            Action::Settings => "open the settings window".into(),
            Action::Close => "close the focused window".into(),
            Action::Monocle => "fullscreen the focused window".into(),
            Action::Goto(n) => format!("go to workspace {n}"),
            Action::MoveTo(n) => format!("move the focused window to workspace {n}"),
            Action::Focus(d) => format!("focus the window to the {}", direction_name(d)),
            Action::Move(d) => format!("move the focused window {}", direction_name(d)),
        }
    }
}

fn key_name(key: u16) -> String {
    match key {
        VK_RETURN => "Enter".into(),
        VK_OEM_COMMA => "Comma".into(),
        VK_LEFT => "Left".into(),
        VK_UP => "Up".into(),
        VK_RIGHT => "Right".into(),
        VK_DOWN => "Down".into(),
        _ => char::from_u32(u32::from(key)).unwrap_or('?').to_string(),
    }
}

/// The bindings for a modifier as (keys, action) text, for `aeosctl keys`.
pub fn describe(modifier: Modifier) -> Vec<(String, String)> {
    let prefix = match modifier {
        Modifier::Win => "Win",
        Modifier::Alt => "Alt",
        Modifier::CtrlAlt => "Ctrl+Alt",
    };
    bindings()
        .into_iter()
        .filter(|&(_, key, _)| modifier != Modifier::Win || key != u16::from(b'L'))
        .map(|(shift, key, action)| {
            let shift = if shift { "Shift+" } else { "" };
            (
                format!("{prefix}+{shift}{}", key_name(key)),
                action.describe(),
            )
        })
        .collect()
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
            action(Modifier::CtrlAlt, ctrl_alt, u16::from(b'L')),
            Some(Action::Focus(Direction::Right))
        );
    }

    #[test]
    fn leave_win_l_and_unbound_keys_to_windows() {
        assert_eq!(action(Modifier::Win, WIN, u16::from(b'L')), None);
        assert_eq!(action(Modifier::Win, WIN, u16::from(b'X')), None);
        assert_eq!(
            action(Modifier::Win, WIN, VK_RIGHT),
            Some(Action::Focus(Direction::Right))
        );
        assert!(
            !describe(Modifier::Win)
                .iter()
                .any(|(keys, _)| keys == "Win+L")
        );
        assert!(
            describe(Modifier::Alt)
                .iter()
                .any(|(keys, _)| keys == "Alt+L")
        );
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
    fn actions_become_fixed_wakuc_commands() {
        assert_eq!(
            Action::Move(Direction::Up).wakuc_args(),
            ["tile", "move", "up"]
        );
        assert_eq!(Action::Goto(3).wakuc_args(), ["desktop", "goto", "3"]);
        assert_eq!(Action::Terminal.wakuc_args(), ["call", "aeos", "terminal"]);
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
