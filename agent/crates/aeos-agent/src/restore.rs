use crate::Result;
use aeos_agent_core::Change;
use std::sync::OnceLock;
use windows::Win32::System::Restore::*;

static RESTORED: OnceLock<()> = OnceLock::new();

pub fn before_change(change: Change) -> Result<()> {
    let machine_wide = match change {
        Change::SnapFlyout
        | Change::SnapBar
        | Change::SnapAssist
        | Change::Animations
        | Change::Wallpaper
        | Change::Shortcuts
        | Change::FocusFollowsMouse
        | Change::MouseAcceleration
        | Change::StickyKeysPrompt
        | Change::FilterKeysPrompt
        | Change::AeroShake
        | Change::EdgeArrange
        | Change::AltTabTabs
        | Change::CapsEscape
        | Change::CapsCtrl
        | Change::CopilotKey
        | Change::SuperDrag
        | Change::QuickSettingsKey
        | Change::NotificationsKey
        | Change::PowerUserKey
        | Change::ClassicMenu
        | Change::SwitcherKey
        | Change::OverviewKey => false,
    };
    if !machine_wide || RESTORED.get().is_some() {
        return Ok(());
    }
    let mut point = RESTOREPOINTINFOW {
        dwEventType: BEGIN_SYSTEM_CHANGE,
        dwRestorePtType: MODIFY_SETTINGS,
        ..Default::default()
    };
    let description: Vec<u16> = "Aeos Windows settings".encode_utf16().collect();
    let mut buffer = [0; 256];
    buffer[..description.len()].copy_from_slice(&description);
    point.szDescription = buffer;
    let mut status = STATEMGRSTATUS::default();
    unsafe {
        if !SRSetRestorePointW(&point, &mut status).as_bool() || status.llSequenceNumber == 0 {
            return Err("Change paused. Check System Protection and retry.".into());
        }
        point.llSequenceNumber = status.llSequenceNumber;
        point.dwEventType = END_SYSTEM_CHANGE;
        SRSetRestorePointW(&point, &mut status).ok()?;
    }
    RESTORED.set(()).ok();
    Ok(())
}
