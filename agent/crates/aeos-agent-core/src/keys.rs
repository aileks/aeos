//! docs/KEYS.md lists the same default bindings. Update both together.

use crate::{Change, Features};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Held {
    pub win: bool,
    pub alt: bool,
    pub ctrl: bool,
    pub shift: bool,
}

/// A key with exactly these modifiers held.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Chord {
    pub held: Held,
    pub key: u16,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwitcherStep {
    Next,
    Previous,
    /// Alt released: switch to the selected window.
    Commit,
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Switcher(SwitcherStep),
    Terminal,
    Files,
    Run,
    Snip,
    Launcher,
    Central,
    Notifications,
    QuickSettings,
    PowerUser,
    Overview,
    Power,
    Reload,
    Settings,
    Shortcuts,
    Close,
    Fullscreen,
    Goto(u8),
    MoveTo(u8),
    Focus(Direction),
    Move(Direction),
    Float,
    CycleLayout(Order),
    Resize(Size),
    FocusCycle(Order),
    Swap(Order),
    /// App or command from settings, by index in the loaded shell actions.
    Shell(u16),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Category {
    Windows,
    Workspaces,
    Panels,
    Apps,
}

pub const VK_BACK: u16 = 0x08;
pub const VK_CAPITAL: u16 = 0x14;
const VK_TAB: u16 = 0x09;
const VK_RETURN: u16 = 0x0D;
const VK_PAUSE: u16 = 0x13;
const VK_ESCAPE: u16 = 0x1B;
const VK_SPACE: u16 = 0x20;
const VK_LEFT: u16 = 0x25;
const VK_UP: u16 = 0x26;
const VK_RIGHT: u16 = 0x27;
const VK_DOWN: u16 = 0x28;
const VK_SNAPSHOT: u16 = 0x2C;
const VK_DELETE: u16 = 0x2E;
const VK_F1: u16 = 0x70;
const VK_F23: u16 = 0x86;
const VK_LCONTROL: u16 = 0xA2;
const VK_OEM_1: u16 = 0xBA;
const VK_OEM_PLUS: u16 = 0xBB;
const VK_OEM_COMMA: u16 = 0xBC;
const VK_OEM_MINUS: u16 = 0xBD;
const VK_OEM_PERIOD: u16 = 0xBE;
const VK_OEM_2: u16 = 0xBF;
const VK_OEM_4: u16 = 0xDB;
const VK_OEM_6: u16 = 0xDD;

const KEY_NAMES: [(u16, &str); 27] = [
    (VK_RETURN, "Enter"),
    (VK_SPACE, "Space"),
    (VK_TAB, "Tab"),
    (VK_ESCAPE, "Esc"),
    (VK_BACK, "Backspace"),
    (VK_DELETE, "Delete"),
    (0x2D, "Insert"),
    (0x24, "Home"),
    (0x23, "End"),
    (0x21, "PageUp"),
    (0x22, "PageDown"),
    (VK_LEFT, "Left"),
    (VK_UP, "Up"),
    (VK_RIGHT, "Right"),
    (VK_DOWN, "Down"),
    (VK_SNAPSHOT, "PrintScreen"),
    (VK_PAUSE, "Pause"),
    (VK_OEM_MINUS, "Minus"),
    (VK_OEM_PLUS, "Equals"),
    (VK_OEM_4, "["),
    (VK_OEM_6, "]"),
    (VK_OEM_COMMA, "Comma"),
    (VK_OEM_PERIOD, "Period"),
    (VK_OEM_1, "Semicolon"),
    (VK_OEM_2, "Slash"),
    (0xDE, "Quote"),
    (0xDC, "Backslash"),
];

const DIRECTIONS: [(Direction, u16, &str); 4] = [
    (Direction::Left, VK_LEFT, "left"),
    (Direction::Down, VK_DOWN, "down"),
    (Direction::Up, VK_UP, "up"),
    (Direction::Right, VK_RIGHT, "right"),
];

fn key_name(key: u16) -> Option<String> {
    match key {
        0x30..=0x39 | 0x41..=0x5A => char::from_u32(u32::from(key)).map(String::from),
        VK_F1..=0x87 => Some(format!("F{}", key - VK_F1 + 1)),
        _ => KEY_NAMES
            .iter()
            .find(|&&(code, _)| code == key)
            .map(|&(_, name)| name.to_owned()),
    }
}

fn key_code(name: &str) -> Option<u16> {
    let mut letters = name.chars();
    if let (Some(c @ ('A'..='Z' | '0'..='9')), None) = (letters.next(), letters.next()) {
        return Some(c as u16);
    }
    if let Some(number) = name.strip_prefix('F').and_then(|n| n.parse::<u16>().ok())
        && (1..=24).contains(&number)
    {
        return Some(VK_F1 + number - 1);
    }
    KEY_NAMES
        .iter()
        .find(|&&(_, n)| n == name)
        .map(|&(code, _)| code)
}

impl Chord {
    /// Reads a shortcut such as `Win+Shift+E`. Modifiers come in the order Win, Ctrl, Alt, Shift.
    /// Win, Ctrl, or Alt is required, so typing never triggers a binding.
    pub fn parse(text: &str) -> Result<Chord, String> {
        let invalid = || format!("Invalid shortcut {text:?}");
        let parts: Vec<&str> = text.split('+').collect();
        let (name, modifiers) = parts.split_last().ok_or_else(invalid)?;
        let mut held = Held::default();
        let mut previous = 0;
        for modifier in modifiers {
            let (rank, flag) = match *modifier {
                "Win" => (1, &mut held.win),
                "Ctrl" => (2, &mut held.ctrl),
                "Alt" => (3, &mut held.alt),
                "Shift" => (4, &mut held.shift),
                _ => return Err(invalid()),
            };
            if rank <= previous {
                return Err(invalid());
            }
            previous = rank;
            *flag = true;
        }
        let chord = Chord {
            held,
            key: key_code(name).ok_or_else(invalid)?,
        };
        if !(held.win || held.ctrl || held.alt) {
            return Err(format!("{text} needs Win, Ctrl, or Alt"));
        }
        Ok(chord)
    }

    /// Shortcut as Settings and the agent write it. None for a key without a name.
    pub fn name(self) -> Option<String> {
        let held = self.held;
        let mut text = String::new();
        for (on, name) in [
            (held.win, "Win+"),
            (held.ctrl, "Ctrl+"),
            (held.alt, "Alt+"),
            (held.shift, "Shift+"),
        ] {
            if on {
                text.push_str(name);
            }
        }
        Some(text + &key_name(self.key)?)
    }

    fn with(modifier: Modifier, shift: bool, key: u16) -> Chord {
        Chord {
            held: Held {
                win: modifier == Modifier::Win,
                alt: modifier != Modifier::Win,
                ctrl: modifier == Modifier::CtrlAlt,
                shift,
            },
            key,
        }
    }

    fn label(self) -> String {
        self.name()
            .unwrap_or_else(|| format!("key {:#04x}", self.key))
    }
}

/// Each default stores the action, Shift state, and virtual key. Settings supply the modifier.
fn defaults() -> Vec<(Action, bool, u16)> {
    let mut list = vec![
        (Action::Terminal, false, VK_RETURN),
        (Action::Launcher, false, u16::from(b'D')),
        (Action::Central, true, u16::from(b'C')),
        (Action::Notifications, true, u16::from(b'N')),
        (Action::Power, true, u16::from(b'E')),
        (Action::Reload, true, u16::from(b'R')),
        (Action::Settings, false, VK_OEM_COMMA),
        (Action::Shortcuts, true, VK_OEM_2),
        (Action::Close, false, u16::from(b'Q')),
        (Action::Fullscreen, false, u16::from(b'F')),
        (Action::Float, true, VK_SPACE),
        (Action::CycleLayout(Order::Next), false, VK_OEM_6),
        (Action::CycleLayout(Order::Previous), false, VK_OEM_4),
        (Action::Resize(Size::Shrink), false, VK_OEM_MINUS),
        (Action::Resize(Size::Grow), false, VK_OEM_PLUS),
        (Action::FocusCycle(Order::Next), false, u16::from(b'J')),
        (Action::FocusCycle(Order::Previous), false, u16::from(b'K')),
        (Action::Swap(Order::Next), true, u16::from(b'J')),
        (Action::Swap(Order::Previous), true, u16::from(b'K')),
    ];
    for (direction, arrow, _) in DIRECTIONS {
        list.push((Action::Focus(direction), false, arrow));
        list.push((Action::Move(direction), true, arrow));
    }
    for n in 1..=9 {
        list.push((Action::Goto(n), false, u16::from(b'0' + n)));
        list.push((Action::MoveTo(n), true, u16::from(b'0' + n)));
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

/// These optional shortcuts override Windows only when the modifier is Win.
const WINDOWS_KEYS: [(Change, u16, Action); 4] = [
    (Change::QuickSettingsKey, b'A' as u16, Action::QuickSettings),
    (Change::NotificationsKey, b'N' as u16, Action::Notifications),
    (Change::PowerUserKey, b'X' as u16, Action::PowerUser),
    (Change::OverviewKey, VK_TAB, Action::Overview),
];

pub fn is_windows_key(change: Change) -> bool {
    WINDOWS_KEYS.iter().any(|&(c, ..)| c == change)
}

/// Copilot key sends Win+Shift+F23. Its remap works with any keys modifier.
const COPILOT: Chord = Chord {
    held: Held {
        win: true,
        alt: false,
        ctrl: false,
        shift: true,
    },
    key: VK_F23,
};

const ALT_TAB: [(bool, SwitcherStep); 2] =
    [(false, SwitcherStep::Next), (true, SwitcherStep::Previous)];

/// Shortcuts optional changes take, with their actions. Custom bindings can't use them.
pub fn optional_keys(modifier: Modifier, features: Features) -> Vec<(Chord, Action)> {
    let mut list = vec![];
    if features.contains(Change::CopilotKey) {
        list.push((COPILOT, Action::Launcher));
    }
    if modifier == Modifier::Win {
        for (change, key, action) in WINDOWS_KEYS {
            if features.contains(change) {
                list.push((Chord::with(Modifier::Win, false, key), action));
            }
        }
    }
    if features.contains(Change::SwitcherKey) {
        for (shift, step) in ALT_TAB {
            let held = Held {
                alt: true,
                shift,
                ..Held::default()
            };
            list.push((Chord { held, key: VK_TAB }, Action::Switcher(step)));
        }
    }
    list
}

/// Windows' own shortcuts that do nothing without Explorer's desktop, for any modifier. Every other shortcut comes
/// first.
pub fn explorer_keys(taken: &[(Chord, Action)]) -> Vec<(Chord, Action)> {
    let win = |key: u8| Chord::with(Modifier::Win, false, u16::from(key));
    let start = Chord {
        held: Held {
            ctrl: true,
            ..Held::default()
        },
        key: VK_ESCAPE,
    };
    let mut list = vec![
        (start, Action::Launcher),
        (win(b'S'), Action::Launcher),
        (win(b'E'), Action::Files),
        (win(b'R'), Action::Run),
        (
            Chord::with(Modifier::Win, true, u16::from(b'S')),
            Action::Snip,
        ),
        (win(b'X'), Action::PowerUser),
        (win(b'N'), Action::Notifications),
        (Chord::with(Modifier::Win, false, VK_TAB), Action::Overview),
    ];
    list.retain(|(chord, _)| !taken.iter().any(|(other, _)| other == chord));
    list
}

/// The hook handles Alt release separately to commit the selection.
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

pub fn caps_lock_target(features: Features) -> Option<u16> {
    if features.contains(Change::CapsEscape) {
        Some(VK_ESCAPE)
    } else if features.contains(Change::CapsCtrl) {
        Some(VK_LCONTROL)
    } else {
        None
    }
}

const RECOVERY: Chord = Chord {
    held: Held {
        win: true,
        alt: true,
        ctrl: true,
        shift: false,
    },
    key: VK_BACK,
};

pub fn is_recovery(held: Held, key: u16) -> bool {
    Chord { held, key } == RECOVERY
}

/// Shortcuts no binding may take, with the reason.
fn protected(chord: Chord) -> Option<&'static str> {
    let held = |win, ctrl, alt| Held {
        win,
        ctrl,
        alt,
        shift: false,
    };
    if chord == RECOVERY {
        Some("disables Aeos shortcuts")
    } else if chord
        == (Chord {
            held: held(true, false, false),
            key: u16::from(b'L'),
        })
    {
        Some("locks Windows")
    } else if chord
        == (Chord {
            held: held(false, true, true),
            key: VK_DELETE,
        })
    {
        Some("opens Windows Security")
    } else {
        None
    }
}

/// Windows shortcut descriptions shown before confirming an override.
const WINDOWS_SHORTCUTS: &[(&str, &str)] = &[
    ("Win+A", "opens quick settings"),
    ("Win+B", "focuses the notification area"),
    ("Win+C", "opens Copilot"),
    ("Win+D", "shows the desktop"),
    ("Win+E", "opens File Explorer"),
    ("Win+F", "opens Feedback Hub"),
    ("Win+G", "opens Game Bar"),
    ("Win+H", "starts voice typing"),
    ("Win+I", "opens Settings"),
    ("Win+J", "opens Recall"),
    ("Win+K", "opens Cast"),
    ("Win+M", "minimizes all windows"),
    ("Win+N", "opens notifications"),
    ("Win+O", "locks the screen orientation"),
    ("Win+P", "chooses a display mode"),
    ("Win+Q", "opens Search"),
    ("Win+R", "opens Run"),
    ("Win+S", "opens Search"),
    ("Win+T", "cycles through taskbar apps"),
    ("Win+U", "opens accessibility settings"),
    ("Win+V", "opens clipboard history"),
    ("Win+W", "opens Widgets"),
    ("Win+X", "opens the Quick Link menu"),
    ("Win+Z", "opens snap layouts"),
    ("Win+Tab", "opens Task View"),
    ("Win+Space", "switches the input language"),
    ("Win+Shift+Space", "switches to the previous input language"),
    ("Win+Comma", "peeks at the desktop"),
    ("Win+Minus", "zooms out with Magnifier"),
    ("Win+Equals", "starts Magnifier or zooms in"),
    ("Win+Period", "opens the emoji panel"),
    ("Win+Semicolon", "opens the emoji panel"),
    ("Win+Home", "minimizes all but the active window"),
    ("Win+Pause", "opens system information"),
    ("Win+PrintScreen", "saves a screenshot"),
    ("Win+Shift+M", "restores minimized windows"),
    ("Win+Shift+S", "takes a screenshot with Snipping Tool"),
    ("Win+Ctrl+D", "adds a virtual desktop"),
    ("Win+Ctrl+F4", "closes the virtual desktop"),
    ("Win+Ctrl+Left", "switches to the previous virtual desktop"),
    ("Win+Ctrl+Right", "switches to the next virtual desktop"),
    ("Win+Ctrl+Enter", "enables Narrator"),
    ("Win+Ctrl+Q", "opens Quick Assist"),
    ("Ctrl+Shift+Esc", "opens Task Manager"),
    ("Ctrl+Esc", "opens Start"),
    ("Alt+F4", "closes the window"),
    ("Alt+Tab", "switches windows"),
    ("Alt+Shift+Tab", "switches windows in reverse"),
    ("Win+Left", "snaps the window left"),
    ("Win+Right", "snaps the window right"),
    ("Win+Up", "maximizes the window"),
    ("Win+Down", "restores or minimizes the window"),
    (
        "Win+Shift+Left",
        "moves the window to the monitor on the left",
    ),
    (
        "Win+Shift+Right",
        "moves the window to the monitor on the right",
    ),
    ("Win+Shift+Up", "stretches the window vertically"),
    ("Win+Shift+Down", "restores or minimizes the window"),
];

pub fn windows_shortcut(chord: Chord) -> Option<&'static str> {
    let name = chord.name()?;
    if matches!(name.as_bytes(), [b'W', b'i', b'n', b'+', b'0'..=b'9']) {
        return Some("opens or switches to a pinned taskbar app");
    }
    WINDOWS_SHORTCUTS
        .iter()
        .find(|&&(keys, _)| keys == name)
        .map(|&(_, effect)| effect)
}

const ACTION_IDS: [(Action, &str); 19] = [
    (Action::Terminal, "terminal"),
    (Action::Launcher, "launcher"),
    (Action::Central, "central-command"),
    (Action::Notifications, "notifications"),
    (Action::Power, "power-menu"),
    (Action::Reload, "reload-shell"),
    (Action::Settings, "settings"),
    (Action::Shortcuts, "keyboard-shortcuts"),
    (Action::Close, "close"),
    (Action::Fullscreen, "fullscreen"),
    (Action::Float, "float"),
    (Action::CycleLayout(Order::Next), "next-layout"),
    (Action::CycleLayout(Order::Previous), "previous-layout"),
    (Action::Resize(Size::Shrink), "shrink-main"),
    (Action::Resize(Size::Grow), "grow-main"),
    (Action::FocusCycle(Order::Next), "focus-next"),
    (Action::FocusCycle(Order::Previous), "focus-previous"),
    (Action::Swap(Order::Next), "swap-next"),
    (Action::Swap(Order::Previous), "swap-previous"),
];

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
    /// Only built-in actions with their own shortcuts have a fixed ID.
    pub fn id(self) -> Option<String> {
        match self {
            Action::Goto(n) => Some(format!("workspace-{n}")),
            Action::MoveTo(n) => Some(format!("send-to-workspace-{n}")),
            Action::Focus(d) => Some(format!("focus-{}", direction_name(d))),
            Action::Move(d) => Some(format!("move-{}", direction_name(d))),
            _ => ACTION_IDS
                .iter()
                .find(|&&(action, _)| action == self)
                .map(|&(_, id)| id.to_owned()),
        }
    }

    pub fn category(self) -> Category {
        match self {
            Action::Goto(_) | Action::MoveTo(_) => Category::Workspaces,
            Action::Terminal | Action::Files | Action::Run | Action::Snip | Action::Shell(_) => {
                Category::Apps
            }
            Action::Close
            | Action::Fullscreen
            | Action::Focus(_)
            | Action::Move(_)
            | Action::Float
            | Action::CycleLayout(_)
            | Action::Resize(_)
            | Action::FocusCycle(_)
            | Action::Swap(_) => Category::Windows,
            _ => Category::Panels,
        }
    }

    pub fn manages_windows(self) -> bool {
        self.category() == Category::Windows || self.category() == Category::Workspaces
    }

    /// Shell actions index into the loaded IDs in `shell`.
    pub fn wakuc_args(self, shell: &[String]) -> Option<Vec<String>> {
        let call = |args: &[&str]| {
            Some(
                ["call", "aeos"]
                    .iter()
                    .chain(args)
                    .map(|&s| s.to_owned())
                    .collect(),
            )
        };
        match self {
            Action::Terminal => call(&["terminal"]),
            Action::Files => call(&["open", "files"]),
            Action::Run => call(&["open", "run"]),
            Action::Snip => call(&["open", "snip"]),
            Action::Central => call(&["toggle", "central"]),
            Action::Launcher => Some(vec!["surface".into(), "toggle".into(), "launcher".into()]),
            Action::Notifications => call(&["toggle", "notifications"]),
            Action::Switcher(step) => call(&[
                "switcher",
                match step {
                    SwitcherStep::Next => "next",
                    SwitcherStep::Previous => "previous",
                    SwitcherStep::Commit => "commit",
                    SwitcherStep::Cancel => "cancel",
                },
            ]),
            Action::QuickSettings => call(&["toggle", "quick"]),
            Action::PowerUser => call(&["toggle", "poweruser"]),
            Action::Overview => call(&["toggle", "overview"]),
            Action::Power => Some(vec!["surface".into(), "toggle".into(), "power".into()]),
            Action::Settings => call(&["toggle", "settings"]),
            Action::Shortcuts => call(&["toggle", "shortcuts"]),
            Action::Reload => Some(vec!["reload".into()]),
            Action::Shell(index) => call(&["runBinding", shell.get(usize::from(index))?]),
            _ => None,
        }
    }

    pub fn describe(self) -> String {
        match self {
            Action::Terminal => "Open Terminal".into(),
            Action::Files => "Open File Explorer".into(),
            Action::Run => "Open Run".into(),
            Action::Snip => "Take a screenshot".into(),
            Action::Central => "Toggle Central Command".into(),
            Action::Launcher => "Open launcher".into(),
            Action::Notifications => "Toggle notifications".into(),
            Action::Switcher(SwitcherStep::Next) => "Next recent window".into(),
            Action::Switcher(SwitcherStep::Previous) => "Previous recent window".into(),
            Action::Switcher(SwitcherStep::Commit) => "Switch to selected".into(),
            Action::Switcher(SwitcherStep::Cancel) => "Close switcher".into(),
            Action::QuickSettings => "Toggle quick settings".into(),
            Action::PowerUser => "Toggle power-user menu".into(),
            Action::Overview => "Toggle overview".into(),
            Action::Power => "Open power menu".into(),
            Action::Reload => "Reload shell".into(),
            Action::Settings => "Open settings".into(),
            Action::Shortcuts => "Toggle keyboard shortcuts".into(),
            Action::Close => "Close window".into(),
            Action::Fullscreen => "Toggle fullscreen".into(),
            Action::Goto(n) => format!("Go to workspace {n}"),
            Action::MoveTo(n) => format!("Move to workspace {n}"),
            Action::Focus(d) => format!("Focus {}", direction_name(d)),
            Action::Move(d) => format!("Move window {}", direction_name(d)),
            Action::Float => "Toggle floating".into(),
            Action::CycleLayout(Order::Next) => "Next layout".into(),
            Action::CycleLayout(Order::Previous) => "Previous layout".into(),
            Action::Resize(Size::Grow) => "Grow main area".into(),
            Action::Resize(Size::Shrink) => "Shrink main area".into(),
            Action::FocusCycle(order) => format!("Focus {} tiled", order_name(order)),
            Action::Swap(order) => format!("Swap with {}", order_name(order)),
            Action::Shell(_) => "Run app or command".into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Binding {
    pub action: Action,
    /// Settings id: the built-in id or the shell action's id.
    pub id: String,
    pub keys: Option<Chord>,
    pub default: Option<Chord>,
}

/// Shortcut overrides from settings, by action id. None turns a default off.
pub type Overrides = BTreeMap<String, Option<String>>;

/// Applies overrides after resolving the default modifier.
/// Rejects unknown actions, invalid shortcuts, reserved keys, and conflicts.
pub fn resolve(
    modifier: Modifier,
    features: Features,
    overrides: &Overrides,
    shell: &[String],
) -> Result<Vec<Binding>, String> {
    let mut list: Vec<Binding> = defaults()
        .into_iter()
        .map(|(action, shift, key)| {
            let chord = Chord::with(modifier, shift, key);
            Binding {
                action,
                id: action.id().unwrap_or_default(),
                keys: Some(chord),
                default: Some(chord),
            }
        })
        .collect();
    let mut positions: std::collections::HashMap<_, _> = list
        .iter()
        .enumerate()
        .map(|(index, binding)| (binding.id.clone(), index))
        .collect();
    for (index, id) in shell.iter().enumerate() {
        let index = u16::try_from(index).map_err(|_| "Too many shell actions")?;
        if positions.insert(id.clone(), list.len()).is_some() {
            return Err(format!("Shell action {id:?} reuses a built-in id"));
        }
        list.push(Binding {
            action: Action::Shell(index),
            id: id.clone(),
            keys: None,
            default: None,
        });
    }
    for (id, keys) in overrides {
        let &index = positions
            .get(id)
            .ok_or_else(|| format!("Unknown action {id:?}"))?;
        list[index].keys = keys.as_deref().map(Chord::parse).transpose()?;
    }
    // Settings saved before 1.0.0 can already use this default for something else.
    let newest = positions["keyboard-shortcuts"];
    if !overrides.contains_key("keyboard-shortcuts")
        && list
            .iter()
            .enumerate()
            .any(|(index, binding)| index != newest && binding.keys == list[newest].keys)
    {
        list[newest].keys = None;
    }
    let mut taken: BTreeMap<Chord, String> = optional_keys(modifier, features)
        .into_iter()
        .map(|(chord, action)| (chord, action.describe()))
        .collect();
    for binding in &list {
        let Some(chord) = binding.keys else {
            continue;
        };
        if let Some(reason) = protected(chord) {
            return Err(format!("{} {reason} and can't be changed", chord.label()));
        }
        if let Some(other) = taken.insert(chord, binding.action.describe()) {
            return Err(format!(
                "{} can't be both \"{other}\" and \"{}\"",
                chord.label(),
                binding.action.describe()
            ));
        }
    }
    Ok(list)
}

pub fn table(bindings: &[Binding]) -> Vec<(Chord, Action)> {
    bindings
        .iter()
        .filter_map(|binding| Some((binding.keys?, binding.action)))
        .collect()
}

pub fn find(table: &[(Chord, Action)], held: Held, key: u16) -> Option<Action> {
    let pressed = Chord { held, key };
    table
        .iter()
        .find(|&&(chord, _)| chord == pressed)
        .map(|&(_, action)| action)
}

/// Lookup table for the optional keys. `switcher_action` handles Alt+Tab.
pub fn optional_table(modifier: Modifier, features: Features) -> Vec<(Chord, Action)> {
    let mut table = optional_keys(modifier, features);
    table.retain(|(_, action)| !matches!(action, Action::Switcher(_)));
    table
}

/// Returns the Windows action this shortcut would replace, if any.
pub fn check(
    modifier: Modifier,
    features: Features,
    overrides: &Overrides,
    shell: &[String],
    id: &str,
    keys: Chord,
) -> Result<Option<&'static str>, String> {
    // Loading settings lets another shortcut replace this default, but recording one must not.
    if id != "keyboard-shortcuts"
        && resolve(modifier, features, overrides, shell).is_ok_and(|list| {
            list.iter()
                .any(|binding| binding.action == Action::Shortcuts && binding.keys == Some(keys))
        })
    {
        return Err(format!(
            "{} is used by \"{}\"",
            keys.label(),
            Action::Shortcuts.describe()
        ));
    }
    let mut next = overrides.clone();
    next.insert(
        id.to_owned(),
        Some(keys.name().ok_or("This key has no name")?),
    );
    resolve(modifier, features, &next, shell)?;
    Ok(windows_shortcut(keys))
}

/// Shortcuts and actions for `aeosctl keys`, remaps and optional keys first.
pub fn describe_extras(modifier: Modifier, features: Features) -> Vec<(String, String)> {
    let mut list = vec![];
    if let Some(target) = caps_lock_target(features) {
        let effect = if target == VK_ESCAPE {
            "send Escape"
        } else {
            "act as Ctrl"
        };
        list.push(("Caps Lock".into(), effect.into()));
    }
    for (chord, action) in optional_keys(modifier, features) {
        let keys = if chord == COPILOT {
            "Copilot key".into()
        } else {
            chord.label()
        };
        list.push((keys, action.describe()));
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

    fn bound(modifier: Modifier, overrides: &Overrides) -> Vec<(Chord, Action)> {
        table(&resolve(modifier, Features::default(), overrides, &[]).unwrap())
    }

    fn chord(text: &str) -> Chord {
        Chord::parse(text).unwrap()
    }

    #[test]
    fn defaults_are_unique_and_have_ids() {
        let list = resolve(Modifier::Win, Features::default(), &Overrides::new(), &[]).unwrap();
        for binding in &list {
            assert!(!binding.id.is_empty(), "{binding:?}");
        }
        let ids: std::collections::BTreeSet<_> = list.iter().map(|b| &b.id).collect();
        assert_eq!(ids.len(), list.len());
    }

    #[test]
    fn shortcuts_round_trip_through_their_names() {
        for text in [
            "Win+Shift+E",
            "Ctrl+Alt+K",
            "Win+Ctrl+Alt+Shift+F12",
            "Alt+[",
            "Win+Equals",
        ] {
            assert_eq!(chord(text).name().as_deref(), Some(text));
        }
        for text in [
            "Shift+E",
            "E",
            "Win+",
            "Shift+Win+E",
            "Win+Win+E",
            "Win+e",
            "Win+F25",
            "Hyper+E",
        ] {
            assert!(Chord::parse(text).is_err(), "{text}");
        }
    }

    #[test]
    fn match_only_the_chosen_modifier() {
        let win = bound(Modifier::Win, &Overrides::new());
        assert_eq!(find(&win, WIN, u16::from(b'D')), Some(Action::Launcher));
        let shifted = Held { shift: true, ..WIN };
        assert_eq!(
            find(&win, shifted, u16::from(b'9')),
            Some(Action::MoveTo(9))
        );
        assert_eq!(find(&win, shifted, VK_SPACE), Some(Action::Float));
        assert_eq!(find(&win, WIN, VK_SPACE), None);
        assert_eq!(find(&win, WIN, u16::from(b'F')), Some(Action::Fullscreen));
        assert_eq!(
            find(&win, Held { ctrl: true, ..WIN }, u16::from(b'D')),
            None
        );
        let ctrl_alt = Held {
            alt: true,
            ctrl: true,
            ..Held::default()
        };
        let table = bound(Modifier::CtrlAlt, &Overrides::new());
        assert_eq!(
            find(&table, ctrl_alt, VK_RIGHT),
            Some(Action::Focus(Direction::Right))
        );
        assert_eq!(find(&table, WIN, VK_RIGHT), None);
    }

    #[test]
    fn leave_unbound_keys_to_windows() {
        let win = bound(Modifier::Win, &Overrides::new());
        for key in *b"HLX" {
            assert_eq!(find(&win, WIN, u16::from(key)), None);
        }
    }

    #[test]
    fn only_defaults_follow_the_modifier() {
        let overrides: Overrides = [
            ("launcher".to_owned(), Some("Win+E".to_owned())),
            ("close".to_owned(), None),
        ]
        .into();
        let alt = bound(Modifier::Alt, &overrides);
        let alt_held = Held {
            alt: true,
            ..Held::default()
        };
        assert_eq!(find(&alt, WIN, u16::from(b'E')), Some(Action::Launcher));
        assert_eq!(find(&alt, alt_held, u16::from(b'D')), None);
        assert_eq!(find(&alt, alt_held, u16::from(b'Q')), None);
        assert_eq!(
            find(&alt, alt_held, u16::from(b'J')),
            Some(Action::FocusCycle(Order::Next))
        );
    }

    #[test]
    fn conflicts_and_protected_keys_are_refused() {
        let refuse = |id: &str, keys: &str| {
            let overrides: Overrides = [(id.to_owned(), Some(keys.to_owned()))].into();
            resolve(Modifier::Win, Features::default(), &overrides, &[]).unwrap_err()
        };
        assert!(refuse("launcher", "Win+Q").contains("\"Close window\""));
        assert!(refuse("launcher", "Win+L").contains("locks Windows"));
        assert!(refuse("launcher", "Ctrl+Alt+Delete").contains("can't be changed"));
        assert!(refuse("launcher", "Win+Ctrl+Alt+Backspace").contains("can't be changed"));
        assert!(refuse("unknown", "Win+E").contains("Unknown action"));
        assert!(refuse("launcher", "Win").contains("Invalid shortcut"));
        // Custom shortcut that matches another action's default after a modifier change.
        let overrides: Overrides = [("launcher".to_owned(), Some("Alt+Q".to_owned()))].into();
        assert!(resolve(Modifier::Win, Features::default(), &overrides, &[]).is_ok());
        assert!(resolve(Modifier::Alt, Features::default(), &overrides, &[]).is_err());
    }

    #[test]
    fn a_saved_shortcut_keeps_the_keys_of_a_newer_default() {
        let keys = "Win+Shift+Slash";
        let none = Overrides::new();
        let win = bound(Modifier::Win, &none);
        assert!(win.contains(&(chord(keys), Action::Shortcuts)));
        let saved: Overrides = [("launcher".to_owned(), Some(keys.to_owned()))].into();
        let table = bound(Modifier::Win, &saved);
        assert!(table.contains(&(chord(keys), Action::Launcher)));
        assert!(!table.iter().any(|&(_, action)| action == Action::Shortcuts));
        assert!(
            bound(Modifier::Alt, &saved).contains(&(chord("Alt+Shift+Slash"), Action::Shortcuts))
        );

        let record = |overrides: &Overrides, id: &str| {
            let features = Features::default();
            check(Modifier::Win, features, overrides, &[], id, chord(keys))
        };
        assert!(record(&none, "launcher").is_err());
        assert_eq!(record(&none, "keyboard-shortcuts"), Ok(None));
        assert!(record(&saved, "keyboard-shortcuts").is_err());
        assert_eq!(record(&saved, "launcher"), Ok(None));
    }

    #[test]
    fn optional_keys_count_as_taken() {
        let panels = Features::default()
            .with(Change::PowerUserKey, true)
            .with(Change::SwitcherKey, true);
        let overrides: Overrides = [("launcher".to_owned(), Some("Win+X".to_owned()))].into();
        assert!(resolve(Modifier::Win, panels, &overrides, &[]).is_err());
        assert!(resolve(Modifier::Alt, panels, &overrides, &[]).is_ok());
        let alt_tab: Overrides = [("launcher".to_owned(), Some("Alt+Tab".to_owned()))].into();
        assert!(resolve(Modifier::Alt, panels, &alt_tab, &[]).is_err());
        assert!(resolve(Modifier::Alt, Features::default(), &alt_tab, &[]).is_ok());
    }

    #[test]
    fn shell_actions_get_a_shortcut_and_a_wakuc_call() {
        let shell = vec!["app-notes".to_owned()];
        let overrides: Overrides =
            [("app-notes".to_owned(), Some("Win+Shift+O".to_owned()))].into();
        let list = resolve(Modifier::Win, Features::default(), &overrides, &shell).unwrap();
        let notes = list.iter().find(|b| b.id == "app-notes").unwrap();
        assert_eq!(notes.action, Action::Shell(0));
        assert_eq!(notes.default, None);
        assert_eq!(
            Action::Shell(0).wakuc_args(&shell).unwrap(),
            ["call", "aeos", "runBinding", "app-notes"]
        );
        assert_eq!(Action::Shell(1).wakuc_args(&shell), None);
        assert!(
            resolve(
                Modifier::Win,
                Features::default(),
                &Overrides::new(),
                &["close".into()]
            )
            .is_err()
        );
    }

    #[test]
    fn checks_name_the_windows_shortcut() {
        let none = Overrides::new();
        let features = Features::default();
        assert_eq!(
            check(
                Modifier::Win,
                features,
                &none,
                &[],
                "launcher",
                chord("Win+E")
            ),
            Ok(Some("opens File Explorer"))
        );
        for keys in [
            "Alt+Shift+Tab",
            "Win+1",
            "Win+Left",
            "Win+Shift+Left",
            "Ctrl+Esc",
            "Win+Minus",
            "Win+Equals",
            "Win+Comma",
            "Win+Ctrl+Q",
            "Win+Shift+Space",
        ] {
            let found = check(Modifier::Alt, features, &none, &[], "launcher", chord(keys));
            assert!(matches!(found, Ok(Some(_))), "{keys}: {found:?}");
        }
        assert_eq!(
            check(
                Modifier::Win,
                features,
                &none,
                &[],
                "launcher",
                chord("Win+Shift+O")
            ),
            Ok(None)
        );
        assert!(
            check(
                Modifier::Win,
                features,
                &none,
                &[],
                "launcher",
                chord("Win+Q")
            )
            .is_err()
        );
        assert_eq!(
            check(
                Modifier::Win,
                features,
                &none,
                &[],
                "launcher",
                chord("Win+D")
            ),
            Ok(Some("shows the desktop"))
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
    fn remaps_follow_their_changes() {
        let copilot = Held { shift: true, ..WIN };
        let none = Features::default();
        let x = u16::from(b'X');
        let action =
            |modifier, features, held, key| find(&optional_table(modifier, features), held, key);
        let win = |features, held, key| action(Modifier::Win, features, held, key);
        assert_eq!(win(none, copilot, VK_F23), None);
        let on = none.with(Change::CopilotKey, true);
        assert_eq!(win(on, copilot, VK_F23), Some(Action::Launcher));
        assert_eq!(
            action(Modifier::Alt, on, copilot, VK_F23),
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
        for modifier in [Modifier::Alt, Modifier::CtrlAlt] {
            assert_eq!(action(modifier, overview, WIN, x), None);
            assert!(
                !describe_extras(modifier, overview)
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
            describe_extras(Modifier::Win, on)
                .iter()
                .any(|(keys, _)| keys == "Copilot key")
        );
    }

    #[test]
    fn explorers_shortcuts_leave_out_the_ones_in_use() {
        let keys = |taken: &[(Chord, Action)]| {
            explorer_keys(taken)
                .into_iter()
                .map(|(chord, _)| chord.name().unwrap())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            keys(&[]),
            [
                "Ctrl+Esc",
                "Win+S",
                "Win+E",
                "Win+R",
                "Win+Shift+S",
                "Win+X",
                "Win+N",
                "Win+Tab"
            ]
        );
        let overrides = Overrides::from([("notes".into(), Some("Win+E".into()))]);
        let list = resolve(
            Modifier::Win,
            Features::default(),
            &overrides,
            &["notes".into()],
        );
        assert_eq!(
            keys(&table(&list.unwrap())),
            [
                "Ctrl+Esc",
                "Win+S",
                "Win+R",
                "Win+Shift+S",
                "Win+X",
                "Win+N",
                "Win+Tab"
            ]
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
    fn shell_side_actions_become_fixed_wakuc_commands() {
        assert_eq!(
            Action::Central.wakuc_args(&[]).unwrap(),
            ["call", "aeos", "toggle", "central"]
        );
        assert_eq!(
            Action::Terminal.wakuc_args(&[]).unwrap(),
            ["call", "aeos", "terminal"]
        );
        assert_eq!(
            Action::Notifications.wakuc_args(&[]).unwrap(),
            ["call", "aeos", "toggle", "notifications"]
        );
        assert_eq!(
            Action::Shortcuts.wakuc_args(&[]).unwrap(),
            ["call", "aeos", "toggle", "shortcuts"]
        );
        assert_eq!(Action::Goto(3).wakuc_args(&[]), None);
        assert!(Action::Goto(3).manages_windows() && Action::Close.manages_windows());
        assert!(!Action::Launcher.manages_windows());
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
