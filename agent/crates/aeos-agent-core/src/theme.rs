//! The shell resolves custom themes and sends their colors to the agent.

use crate::{
    Change, Entry, Step, Value,
    debloat::{RegistryValue, user},
};
use serde::{Deserialize, Serialize};

/// Theme as the shell sends it. Colors are 0xRRGGBB.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    pub light: bool,
    pub accent: u32,
    /// Border of windows without the focus.
    pub border: u32,
    /// Title bars.
    pub bar: u32,
    /// Title bar text.
    pub text: u32,
}

impl Theme {
    pub fn valid(&self) -> bool {
        [self.accent, self.border, self.bar, self.text]
            .iter()
            .all(|&color| color <= 0xFF_FFFF)
    }
}

pub const PERSONALIZE: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const ACCENT: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Accent";
const DWM: &str = r"Software\Microsoft\Windows\DWM";

/// Windows' mode: apps, then Windows itself. 1 is light. Target comes from the theme.
pub const MODE: [RegistryValue; 2] = [
    user(PERSONALIZE, "AppsUseLightTheme", 0),
    user(PERSONALIZE, "SystemUsesLightTheme", 0),
];

/// Accent palette, a binary value of eight RGBA colors.
pub const PALETTE_KEY: &str = ACCENT;
pub const PALETTE_NAME: &str = "AccentPalette";
const PALETTE_LENGTH: usize = 32;

/// DWORDs beside the palette, in the order `accent` fills them.
pub const ACCENT_VALUES: [RegistryValue; 6] = [
    user(ACCENT, "AccentColorMenu", 0),
    user(ACCENT, "StartColorMenu", 0),
    user(DWM, "AccentColor", 0),
    user(DWM, "ColorizationColor", 0),
    user(DWM, "ColorizationAfterglow", 0),
    user(r"Control Panel\Desktop", "AutoColorization", 0),
];

/// ColorizationAfterglow's place in `ACCENT_VALUES`.
const AFTERGLOW: usize = 4;

/// AutoColorization's place in `ACCENT_VALUES`. While it's 1, Windows replaces the accent with a color
/// from the wallpaper whenever the wallpaper changes.
pub const AUTOMATIC: usize = 5;

/// Beta 8 and earlier didn't record AutoColorization, and never changed it.
pub fn add_automatic_accent(entry: &mut Entry, current: Option<u32>) {
    let values = [
        Some(&mut entry.original),
        Some(&mut entry.applied),
        entry.previous.as_mut(),
    ];
    for value in values.into_iter().flatten() {
        if let Value::Accent { dwords, .. } = value
            && dwords.len() == AUTOMATIC
        {
            dwords.push(current);
        }
    }
}

/// Windows can replace ColorizationAfterglow with ColorizationColor on a color change.
pub fn same_accent(read: &Value, written: &Value) -> bool {
    let (
        Value::Accent {
            palette: read_palette,
            dwords: read_dwords,
        },
        Value::Accent { palette, dwords },
    ) = (read, written)
    else {
        return read == written;
    };
    // Windows picks its own color again as soon as this is back on.
    if dwords.get(AUTOMATIC) == Some(&Some(1)) {
        return read_dwords.get(AUTOMATIC) == Some(&Some(1));
    }
    read_palette == palette
        && read_dwords.len() == dwords.len()
        && read_dwords
            .iter()
            .zip(dwords)
            .enumerate()
            .all(|(i, (read, written))| i == AFTERGLOW || read == written)
}

/// Alpha Windows Settings writes into the colorization colors.
const COLORIZATION_ALPHA: u32 = 0xC4;

/// How far each shade moves toward white, then black, in percent. Windows computes its own shades.
/// These come close to what it wrote for a tan accent on build 26300.
const LIGHTER: [u32; 3] = [80, 50, 20];
const DARKER: [u32; 3] = [12, 40, 67];

fn channels(rgb: u32) -> [u32; 3] {
    [(rgb >> 16) & 0xFF, (rgb >> 8) & 0xFF, rgb & 0xFF]
}

fn mix(rgb: u32, toward: u32, percent: u32) -> u32 {
    channels(rgb)
        .iter()
        .map(|&c| (c * (100 - percent) + toward * percent) / 100)
        .fold(0, |rgb, c| (rgb << 8) | c)
}

/// Palette's first seven colors: three lighter shades, the accent, three darker shades.
pub fn shades(accent: u32) -> [u32; 7] {
    let mut shades = [accent; 7];
    for (i, percent) in LIGHTER.iter().enumerate() {
        shades[i] = mix(accent, 0xFF, *percent);
    }
    for (i, percent) in DARKER.iter().enumerate() {
        shades[4 + i] = mix(accent, 0, *percent);
    }
    shades
}

/// 0xRRGGBB as opaque 0xAABBGGRR, the way Windows stores accent colors.
fn abgr(rgb: u32) -> u32 {
    let [r, g, b] = channels(rgb);
    0xFF00_0000 | (b << 16) | (g << 8) | r
}

fn accent(rgb: u32, current: &Value) -> Value {
    let shades = shades(rgb);
    let mut palette: Vec<u8> = shades
        .iter()
        .flat_map(|&shade| {
            let [r, g, b] = channels(shade);
            [r as u8, g as u8, b as u8, 0]
        })
        .collect();
    // Eighth color isn't an accent shade. Keep what Windows had.
    match current {
        Value::Accent { palette: old, .. } if old.len() == PALETTE_LENGTH => {
            palette.extend_from_slice(&old[28..]);
        }
        _ => palette.extend_from_slice(&[0; 4]),
    }
    let colorization = (COLORIZATION_ALPHA << 24) | rgb;
    Value::Accent {
        palette,
        dwords: vec![
            Some(abgr(rgb)),
            Some(abgr(shades[4])),
            Some(abgr(rgb)),
            Some(colorization),
            Some(colorization),
            Some(0),
        ],
    }
}

pub fn target(change: Change, theme: &Theme, current: &Value) -> Value {
    match change {
        Change::WindowsMode => Value::Dwords {
            dwords: vec![Some(theme.light as u32); 2],
        },
        Change::AccentColor => accent(theme.accent, current),
        Change::FocusBorder => Value::Numbers(vec![theme.accent, theme.border]),
        Change::ThemedTitleBars => Value::Numbers(vec![theme.bar, theme.text]),
        _ => current.clone(),
    }
}

/// Only sync recorded changes. Preserve external edits, even a return to the original
/// value after Aeos has applied a theme.
pub fn sync(change: Change, theme: &Theme, current: Value, recorded: Option<&Entry>) -> Step {
    let Some(entry) = recorded else {
        return Step::Done;
    };
    // `previous` is set only while a write is pending, so it matches after an interrupted write.
    let interrupted = entry.previous.as_ref() == Some(&current);
    if current != entry.applied && !interrupted {
        return Step::Conflict;
    }
    let applied = target(change, theme, &current);
    if current == applied && entry.applied == applied {
        return Step::Done;
    }
    Step::Apply(Entry {
        original: entry.original.clone(),
        applied,
        previous: Some(current),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const DARK: Theme = Theme {
        light: false,
        accent: 0x847545,
        border: 0x494949,
        bar: 0x171717,
        text: 0xE2E2E2,
    };

    #[test]
    fn shades_run_from_light_to_dark_around_the_accent() {
        let shades = shades(0x847545);
        assert_eq!(shades[3], 0x847545);
        assert_eq!(shades[0], 0xE6E3D9);
        assert_eq!(shades[6], 0x2B2616);
        assert!(shades.windows(2).all(|pair| pair[0] > pair[1]));
    }

    #[test]
    fn accent_keeps_the_last_palette_color_and_stores_windows_formats() {
        let mut old = vec![0; 28];
        old.extend([0xEF, 0x69, 0x50, 0]);
        let current = Value::Accent {
            palette: old,
            dwords: vec![None; 6],
        };
        let Value::Accent { palette, dwords } = target(Change::AccentColor, &DARK, &current) else {
            panic!()
        };
        assert_eq!(&palette[12..16], &[0x84, 0x75, 0x45, 0]);
        assert_eq!(&palette[28..], &[0xEF, 0x69, 0x50, 0]);
        assert_eq!(dwords[0], Some(0xFF45_7584));
        assert_eq!(dwords[3], Some(0xC484_7545));
        assert_eq!(dwords[AUTOMATIC], Some(0));
    }

    #[test]
    fn automatic_accent_is_added_to_older_records_and_restored() {
        let accent = |dwords: &[Option<u32>]| Value::Accent {
            palette: vec![1; 32],
            dwords: dwords.to_vec(),
        };
        let mut entry = Entry {
            original: accent(&[Some(1); 5]),
            applied: accent(&[Some(2); 5]),
            previous: None,
        };
        add_automatic_accent(&mut entry, Some(1));
        add_automatic_accent(&mut entry, Some(0));
        assert_eq!(entry.original, accent(&[Some(1); 6]));
        let picked_by_windows = [Some(9), Some(9), Some(9), Some(9), Some(9), Some(1)];
        assert!(same_accent(&accent(&picked_by_windows), &entry.original));
        assert!(!same_accent(&accent(&[Some(0); 6]), &entry.original));
    }

    #[test]
    fn a_restored_accent_counts_as_kept_when_windows_resets_the_afterglow() {
        let accent = |afterglow, color| Value::Accent {
            palette: vec![1; 32],
            dwords: vec![Some(1), Some(2), Some(3), Some(color), Some(afterglow)],
        };
        let original = accent(0xC400_0001, 0xC400_0002);
        assert!(same_accent(&accent(0xC400_0002, 0xC400_0002), &original));
        assert!(!same_accent(&accent(0xC400_0001, 0xC400_0003), &original));
        let Value::Accent { dwords, .. } = original.clone() else {
            unreachable!()
        };
        let other_palette = Value::Accent {
            palette: vec![2; 32],
            dwords,
        };
        assert!(!same_accent(&other_palette, &original));
    }

    #[test]
    fn the_original_survives_theme_switches_and_outside_changes_conflict() {
        let original = Value::Dwords {
            dwords: vec![Some(0), Some(0)],
        };
        let pending = Entry {
            original: original.clone(),
            applied: original.clone(),
            previous: None,
        };
        let light = Theme {
            light: true,
            ..DARK
        };
        let Step::Apply(entry) = sync(
            Change::WindowsMode,
            &light,
            original.clone(),
            Some(&pending),
        ) else {
            panic!()
        };
        assert_eq!(entry.original, original);
        assert_eq!(
            entry.applied,
            Value::Dwords {
                dwords: vec![Some(1); 2]
            }
        );
        let Step::Apply(back) = sync(
            Change::WindowsMode,
            &DARK,
            entry.applied.clone(),
            Some(&entry),
        ) else {
            panic!()
        };
        assert_eq!(back.original, original);
        assert_eq!(back.previous, Some(entry.applied.clone()));
        let changed = Value::Dwords {
            dwords: vec![Some(1), Some(0)],
        };
        assert_eq!(
            sync(Change::WindowsMode, &DARK, changed, Some(&entry)),
            Step::Conflict
        );
        assert_eq!(sync(Change::WindowsMode, &DARK, original, None), Step::Done);
    }

    #[test]
    fn a_manual_return_to_the_original_is_kept_but_an_interrupted_write_finishes() {
        let dark = Value::Dwords {
            dwords: vec![Some(0); 2],
        };
        let light = Theme {
            light: true,
            ..DARK
        };
        let recorded = Entry {
            original: dark.clone(),
            applied: dark.clone(),
            previous: None,
        };
        let Step::Apply(pending) = sync(Change::WindowsMode, &light, dark.clone(), Some(&recorded))
        else {
            panic!()
        };
        // The write never happened.
        assert!(matches!(
            sync(Change::WindowsMode, &light, dark.clone(), Some(&pending)),
            Step::Apply(_)
        ));
        // The write happened, and the journal cleared `previous`. Then the user chose dark.
        let written = Entry {
            previous: None,
            ..pending
        };
        assert_eq!(
            sync(Change::WindowsMode, &light, dark, Some(&written)),
            Step::Conflict
        );
    }

    #[test]
    fn theme_requests_parse_strictly() {
        let text =
            r#"{"light":false,"accent":8680773,"border":4802889,"bar":1513239,"text":14869218}"#;
        let theme: Theme = serde_json::from_str(text).unwrap();
        assert!(theme.valid());
        assert!(
            !Theme {
                accent: 0x1_000000,
                ..theme
            }
            .valid()
        );
        assert!(serde_json::from_str::<Theme>(r#"{"light":false}"#).is_err());
    }
}
