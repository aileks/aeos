//! Draws the recovery pop-up like the shell's own, without needing waku, the agent, or Explorer. The window and
//! its thread exist only while there is something to say.

use crate::{
    Result, catalog, frames,
    incident::{self, Closing, Message},
    wm::platform,
};
use serde::Deserialize;
use std::{
    cell::{Cell, RefCell},
    fs,
    rc::Rc,
};
use windows::{
    Win32::{
        Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
        Graphics::{Dwm::*, Gdi::*},
        System::{
            Com::{
                CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
                CoUninitialize,
            },
            LibraryLoader::GetModuleHandleW,
            Variant::VARIANT,
        },
        UI::{
            Accessibility::{
                Assertive, CAccPropServices, HWINEVENTHOOK, IAccPropServices,
                LiveSetting_Property_GUID, NotifyWinEvent, SetWinEventHook, UnhookWinEvent,
            },
            HiDpi::{GetDpiForMonitor, GetDpiForWindow, MDT_EFFECTIVE_DPI},
            WindowsAndMessaging::*,
        },
    },
    core::{BOOL, HSTRING, PCWSTR, w},
};

const CLASS: PCWSTR = w!("AeosRecoveryPopup");
const CHANGED: u32 = WM_APP + 1;

// Tokens.qml, in pixels at 100% scaling.
const WIDTH: i32 = 360;
const BAR_HEIGHT: i32 = 30;
const PILL_HEIGHT: i32 = 24;
const PILL_SPACING: i32 = 4;
const PADDING: i32 = 10;
const SPACING: i32 = 12;
/// ToastWindow.qml's `alertDuration`.
const ALERT_MS: u32 = 5000;

/// Another window opened, closed, or changed its size.
const EVENTS: [(u32, u32); 3] = [
    (EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE),
    (EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE),
    (EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED),
];

/// ThemeSync.qml saves this whenever it changes. The shell can be the part that stopped, so nothing asks for it.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Look {
    /// Colors are 0xRRGGBB.
    surface: u32,
    border: u32,
    text: u32,
    text_muted: u32,
    accent: u32,
    font: String,
    font_size: i32,
    square: bool,
}

impl Default for Look {
    /// Dustveil, in a font every PC has.
    fn default() -> Self {
        Self {
            surface: 0x23_2323,
            border: 0x49_4949,
            text: 0xE2_E2E2,
            text_muted: 0x81_8181,
            accent: 0xD6_C99A,
            font: "Segoe UI".into(),
            font_size: 13,
            square: false,
        }
    }
}

impl Look {
    fn load() -> Self {
        let read = || -> Result<Self> {
            let folder = std::env::var("LOCALAPPDATA")?;
            Self::parse(&fs::read(format!(r"{folder}\aeos\recovery-look.json"))?)
        };
        read().unwrap_or_default()
    }

    fn parse(json: &[u8]) -> Result<Self> {
        let mut look: Self = serde_json::from_slice(json)?;
        let colors = [
            look.surface,
            look.border,
            look.text,
            look.text_muted,
            look.accent,
        ];
        if colors.iter().any(|&color| color > 0xFF_FFFF) {
            return Err("Colors must be 0xRRGGBB".into());
        }
        // GDI refuses a longer name.
        if look.font.encode_utf16().count() >= LF_FACESIZE as usize {
            look.font = Self::default().font;
        }
        // The range settings.js allows.
        look.font_size = look.font_size.clamp(10, 18);
        Ok(look)
    }
}

/// Asks the pop-up to read the message again. Doesn't wait for it.
pub(crate) fn wake(window: HWND) {
    let _ = unsafe { PostMessageW(Some(window), CHANGED, WPARAM(0), LPARAM(0)) };
}

struct Popup {
    message: Message,
    look: Look,
}

#[derive(Clone, Copy)]
struct Place {
    window: HWND,
    /// Where the pop-up goes when nothing else is there.
    spot: RECT,
    /// The window that the pop-up moved below.
    other: Option<HWND>,
}

thread_local! {
    static POPUP: RefCell<Option<Rc<Popup>>> = const { RefCell::new(None) };
    static PLACE: Cell<Option<Place>> = const { Cell::new(None) };
}

fn current() -> Option<Rc<Popup>> {
    POPUP.with_borrow(Clone::clone)
}

/// Returns once the last message is gone.
pub(crate) fn run() -> Result<()> {
    let is_initialized = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
    let result = show();
    if is_initialized {
        unsafe { CoUninitialize() };
    }
    result
}

fn show() -> Result<()> {
    unsafe {
        let instance = GetModuleHandleW(None)?.into();
        // Fails for every pop-up after the first, which is fine.
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(procedure),
            hInstance: instance,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            lpszClassName: CLASS,
            ..Default::default()
        });
        // A tool window stays out of Alt+Tab and tiling, and this one never takes the focus.
        let window = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            CLASS,
            w!("Aeos"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance),
            None,
        )?;
        let announced = announce_changes(window);
        // Out of context, so these run on this thread's message loop.
        let hooks = EVENTS.map(|(first, last)| {
            SetWinEventHook(
                first,
                last,
                None,
                Some(on_event),
                0,
                0,
                WINEVENT_OUTOFCONTEXT,
            )
        });
        incident::opened(window);
        refresh(window);
        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).0 > 0 {
            DispatchMessageW(&message);
        }
        for hook in hooks {
            let _ = UnhookWinEvent(hook);
        }
        if let Ok(services) = announced {
            let (object, child) = (OBJID_CLIENT.0 as u32, CHILDID_SELF);
            let _ = services.ClearHwndProps(window, object, child, &[LiveSetting_Property_GUID]);
        }
        POPUP.set(None);
        PLACE.set(None);
        DestroyWindow(window)?;
    }
    Ok(())
}

/// Lets screen readers read each message, although the pop-up never has the focus.
fn announce_changes(window: HWND) -> Result<IAccPropServices> {
    unsafe {
        let services: IAccPropServices =
            CoCreateInstance(&CAccPropServices, None, CLSCTX_INPROC_SERVER)?;
        services.SetHwndProp(
            window,
            OBJID_CLIENT.0 as u32,
            CHILDID_SELF,
            LiveSetting_Property_GUID,
            &VARIANT::from(Assertive.0),
        )?;
        Ok(services)
    }
}

fn refresh(window: HWND) {
    let last = current().map(|popup| popup.message.version);
    let Some(message) = incident::message() else {
        unsafe { PostQuitMessage(0) };
        return;
    };
    if last == Some(message.version) {
        return;
    }
    let is_ending = message.closing == Closing::Soon;
    let (timer, title) = (message.version as usize, spoken(&message));
    let popup = Popup {
        message,
        look: Look::load(),
    };
    let look = popup.look.clone();
    POPUP.set(Some(Rc::new(popup)));
    let corners = if look.square {
        DWMWCP_DONOTROUND
    } else {
        DWMWCP_ROUND
    };
    frames::set_attribute(window, DWMWA_WINDOW_CORNER_PREFERENCE, corners.0 as u32);
    frames::set_attribute(window, DWMWA_BORDER_COLOR, frames::colorref(look.border));
    unsafe {
        if let Some(last) = last {
            let _ = KillTimer(Some(window), last as usize);
        }
        if is_ending {
            let duration = catalog::message_duration_ms().ok().filter(|&ms| ms > 0);
            SetTimer(Some(window), timer, duration.unwrap_or(ALERT_MS), None);
        }
        // Screen readers use the title as the window's text.
        let _ = SetWindowTextW(window, &HSTRING::from(title));
        place(window);
        NotifyWinEvent(
            EVENT_OBJECT_LIVEREGIONCHANGED,
            window,
            OBJID_CLIENT.0,
            CHILDID_SELF as i32,
        );
    }
}

fn spoken(message: &Message) -> String {
    let mut text = format!("Aeos: {}.", message.title);
    if !message.detail.is_empty() {
        text = format!("{text} {}", message.detail);
    }
    text
}

/// The shell's pop-ups open in the same place and on top, so this one moves below them until they close.
unsafe extern "system" fn on_event(
    _: HWINEVENTHOOK,
    _: u32,
    other: HWND,
    object: i32,
    child: i32,
    _: u32,
    _: u32,
) {
    let Some(last) = PLACE.get() else { return };
    if object != OBJID_WINDOW.0 || child != CHILDID_SELF as i32 || other == last.window {
        return;
    }
    if last.other == Some(other) || covers(other, &last.spot).is_some() {
        place(last.window);
    }
}

/// The bounds of a visible window that opened at `spot`. Heights differ, and Qt can round by a pixel.
fn covers(window: HWND, spot: &RECT) -> Option<RECT> {
    let mut area = RECT::default();
    unsafe {
        if !IsWindowVisible(window).as_bool() || GetWindowRect(window, &mut area).is_err() {
            return None;
        }
    }
    let is_near = |a: i32, b: i32| (a - b).abs() <= 2;
    let is_there = is_near(area.left, spot.left)
        && is_near(area.top, spot.top)
        && is_near(area.right, spot.right);
    (is_there && !platform::is_cloaked(window)).then_some(area)
}

/// The window at `spot` that reaches down the furthest.
fn find_other(window: HWND, spot: &RECT) -> Option<(HWND, RECT)> {
    struct Search<'a> {
        window: HWND,
        spot: &'a RECT,
        found: Option<(HWND, RECT)>,
    }
    unsafe extern "system" fn each(window: HWND, search: LPARAM) -> BOOL {
        let search = unsafe { &mut *(search.0 as *mut Search) };
        if window != search.window
            && let Some(area) = covers(window, search.spot)
            && search
                .found
                .is_none_or(|(_, lowest)| area.bottom > lowest.bottom)
        {
            search.found = Some((window, area));
        }
        true.into()
    }
    let mut search = Search {
        window,
        spot,
        found: None,
    };
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM((&raw mut search) as isize));
    }
    search.found
}

/// Sizes the window for its text, and moves it to the primary display's upper right.
fn place(window: HWND) {
    let Some(popup) = current() else {
        return;
    };
    unsafe {
        let display = MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY);
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let (mut dpi, mut unused) = (96, 96);
        if !GetMonitorInfoW(display, &mut info).as_bool()
            || GetDpiForMonitor(display, MDT_EFFECTIVE_DPI, &mut dpi, &mut unused).is_err()
        {
            return;
        }
        let dc = GetDC(Some(window));
        let height = draw(dc, &popup, dpi, false);
        ReleaseDC(Some(window), dc);
        let spot = bounds(&info.rcMonitor, &info.rcWork, dpi, height);
        let other = find_other(window, &spot);
        PLACE.set(Some(Place {
            window,
            spot,
            other: other.map(|(other, _)| other),
        }));
        let top = other.map_or(spot.top, |(_, area)| area.bottom + scaled(SPACING, dpi));
        let _ = SetWindowPos(
            window,
            Some(HWND_TOPMOST),
            spot.left,
            top,
            spot.right - spot.left,
            height,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        let _ = InvalidateRect(Some(window), None, false);
    }
}

fn scaled(pixels: i32, dpi: u32) -> i32 {
    (pixels * dpi as i32 + 48) / 96
}

/// Where CornerOverlay.qml puts the shell's pop-ups. The bar's space stays clear while the bar is gone, so the
/// pop-up doesn't move when it returns.
fn bounds(display: &RECT, work: &RECT, dpi: u32, height: i32) -> RECT {
    let below_bar = display.top + scaled(BAR_HEIGHT, dpi);
    let top = below_bar.max(work.top) + scaled(SPACING, dpi);
    let right = display.right.min(work.right) - scaled(SPACING, dpi);
    RECT {
        left: right - scaled(WIDTH, dpi),
        top,
        right,
        bottom: top + height,
    }
}

/// Draws or only measures the text, laid out as in ToastWindow.qml. Returns the window's height.
fn draw(dc: HDC, popup: &Popup, dpi: u32, is_visible: bool) -> i32 {
    let (look, message) = (&popup.look, &popup.message);
    let mut y = scaled(PADDING, dpi);
    let mut line = |text: &str, color: u32, least_height: i32| {
        let mut text: Vec<u16> = text.encode_utf16().collect();
        let mut area = RECT {
            left: scaled(PADDING, dpi),
            top: y,
            right: scaled(WIDTH - PADDING, dpi),
            bottom: y,
        };
        let wrapped = DT_WORDBREAK | DT_NOPREFIX;
        unsafe {
            DrawTextW(dc, &mut text, &mut area, wrapped | DT_CALCRECT);
            let height = area.bottom - area.top;
            let least_height = scaled(least_height, dpi).max(height);
            area.top += (least_height - height) / 2;
            area.bottom = area.top + height;
            area.right = scaled(WIDTH - PADDING, dpi);
            if is_visible {
                SetTextColor(dc, COLORREF(frames::colorref(color)));
                DrawTextW(dc, &mut text, &mut area, wrapped);
            }
            y += least_height + scaled(PILL_SPACING, dpi);
        }
    };
    unsafe {
        let font = CreateFontW(
            -scaled(look.font_size, dpi),
            0,
            0,
            0,
            FW_NORMAL.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            (DEFAULT_PITCH.0 | FF_DONTCARE.0).into(),
            &HSTRING::from(look.font.as_str()),
        );
        let last = SelectObject(dc, font.into());
        SetBkMode(dc, TRANSPARENT);
        line("Aeos", look.accent, PILL_HEIGHT);
        line(&message.title, look.text, 0);
        if !message.detail.is_empty() {
            line(&message.detail, look.text_muted, 0);
        }
        SelectObject(dc, last);
        let _ = DeleteObject(font.into());
    }
    y - scaled(PILL_SPACING, dpi) + scaled(PADDING, dpi)
}

fn fill(dc: HDC, area: &RECT, color: u32) {
    unsafe {
        let brush = CreateSolidBrush(COLORREF(frames::colorref(color)));
        FillRect(dc, area, brush);
        let _ = DeleteObject(brush.into());
    }
}

fn paint(window: HWND) {
    let mut paint = PAINTSTRUCT::default();
    unsafe {
        let dc = BeginPaint(window, &mut paint);
        if let Some(popup) = current() {
            let dpi = GetDpiForWindow(window);
            let mut area = RECT::default();
            let _ = GetClientRect(window, &mut area);
            if popup.look.square {
                // DWM draws a border only around rounded corners.
                fill(dc, &area, popup.look.border);
                let edge = scaled(1, dpi);
                let _ = InflateRect(&mut area, -edge, -edge);
            }
            fill(dc, &area, popup.look.surface);
            draw(dc, &popup, dpi, true);
        }
        let _ = EndPaint(window, &paint);
    }
}

unsafe extern "system" fn procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        CHANGED => refresh(window),
        WM_PAINT => paint(window),
        WM_ERASEBKGND => return LRESULT(1),
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_LBUTTONUP => {
            if let Some(popup) = current() {
                incident::dismiss(popup.message.version);
            }
        }
        WM_TIMER => {
            let _ = unsafe { KillTimer(Some(window), wparam.0) };
            incident::dismiss(wparam.0 as u64);
        }
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE | WM_DPICHANGED => place(window),
        // Only the last message closes it.
        WM_CLOSE => (),
        _ => return unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
    LRESULT(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        thread,
        time::{Duration, Instant},
    };
    use windows::Win32::UI::Accessibility::{CUIAutomation, IUIAutomation, IUIAutomationElement5};

    const SAVED: &str = r#"{"surface":2305838,"border":7106694,"text":13489908,"textMuted":10923464,
        "accent":13346551,"font":"Iosevka NF","fontSize":15,"square":true}"#;

    #[test]
    fn the_saved_look_is_used_only_if_it_can_be_drawn() -> Result<()> {
        let look = Look::parse(SAVED.as_bytes())?;
        assert_eq!((look.accent, look.font_size), (0xCB_A6F7, 15));
        assert_eq!(look.font, "Iosevka NF");
        assert!(look.square);

        assert!(Look::parse(SAVED.replace("13346551", "4294967295").as_bytes()).is_err());
        assert!(Look::parse(b"{\"surface\":0}").is_err());
        assert!(Look::parse(b"").is_err());
        let long = SAVED.replace("Iosevka NF", &"x".repeat(32));
        assert_eq!(Look::parse(long.as_bytes())?.font, "Segoe UI");
        let large = SAVED.replace(":15,", ":900,");
        assert_eq!(Look::parse(large.as_bytes())?.font_size, 18);
        Ok(())
    }

    #[test]
    fn it_stays_below_the_bar_even_while_the_bar_is_gone() {
        let rect = |left, top, right, bottom| RECT {
            left,
            top,
            right,
            bottom,
        };
        let display = rect(0, 0, 1920, 1080);
        let expected = rect(1548, 42, 1908, 122);
        for work in [rect(0, 30, 1920, 1080), rect(0, 0, 1920, 1032)] {
            assert_eq!(bounds(&display, &work, 96, 80), expected);
        }
        // At 150% scaling, on a display to the right of the origin, beside another program's bar.
        let display = rect(100, 0, 2980, 1800);
        let work = rect(100, 45, 2900, 1800);
        assert_eq!(bounds(&display, &work, 144, 120), rect(2342, 63, 2882, 183));
    }

    fn wait_for_window() -> HWND {
        let began = Instant::now();
        loop {
            if let Ok(window) = unsafe { FindWindowW(CLASS, None) }
                && unsafe { IsWindowVisible(window) }.as_bool()
            {
                return window;
            }
            assert!(began.elapsed() < Duration::from_secs(5));
            thread::sleep(Duration::from_millis(20));
        }
    }

    #[test]
    #[ignore = "shows windows on the desktop"]
    fn it_moves_below_a_pop_up_in_the_same_place_until_that_closes() -> Result<()> {
        const SETTLED: Duration = Duration::from_millis(500);
        let area = |window| {
            thread::sleep(SETTLED);
            let mut area = RECT::default();
            unsafe { GetWindowRect(window, &mut area) }.map(|()| area)
        };
        let incident = incident::begin("Windows Explorer stopped", "Restoring the desktop.");
        let drawn = thread::spawn(|| run().is_ok());
        let window = wait_for_window();
        let alone = area(window)?;
        let (left, top, width) = (alone.left, alone.top, alone.right - alone.left);
        let other = unsafe {
            CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                w!("Static"),
                w!("Another pop-up"),
                WS_POPUP,
                left,
                top,
                width,
                65,
                None,
                None,
                None,
                None,
            )?
        };
        assert_eq!(area(window)?, alone);
        let _ = unsafe { ShowWindow(other, SW_SHOWNOACTIVATE) };
        let below = area(window)?;
        assert!(below.top > top + 65);
        assert_eq!((below.left, below.right), (alone.left, alone.right));

        unsafe { SetWindowPos(other, None, left, top, width, 120, SWP_NOACTIVATE)? };
        assert_eq!(area(window)?.top, below.top + 55);
        // A new message stays below too.
        incident.update("Restoring the Aeos bar", "The bar may briefly disappear.");
        wake(window);
        assert_eq!(area(window)?.top, below.top + 55);

        let _ = unsafe { ShowWindow(other, SW_HIDE) };
        assert_eq!(area(window)?.top, top);
        let _ = unsafe { ShowWindow(other, SW_SHOWNOACTIVATE) };
        assert!(area(window)?.top > top);
        unsafe { DestroyWindow(other)? };
        assert_eq!(area(window)?.top, top);

        incident.close();
        wake(window);
        assert!(drawn.join().unwrap());
        Ok(())
    }

    #[test]
    #[ignore = "shows a window on the desktop"]
    fn the_pop_up_leaves_the_focus_alone_and_tells_screen_readers() -> Result<()> {
        const SHOWN: Duration = Duration::from_secs(2);
        let foreground = unsafe { GetForegroundWindow() };
        let incident = incident::begin("Windows Explorer stopped", "Restoring your desktop.");
        let drawn = thread::spawn(|| run().is_ok());
        let window = wait_for_window();
        thread::sleep(SHOWN);
        unsafe {
            assert_eq!(GetForegroundWindow(), foreground);
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
            let automation: IUIAutomation =
                CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
            let element: IUIAutomationElement5 =
                windows::core::Interface::cast(&automation.ElementFromHandle(window)?)?;
            assert_eq!(
                String::from_utf16_lossy(&element.CurrentName()?),
                "Aeos: Windows Explorer stopped. Restoring your desktop."
            );
            assert_eq!(element.CurrentLiveSetting()?, Assertive);
        }
        let detail = "Restarting it. Shortcuts and workspaces will be off for a moment.";
        incident.update("The Aeos agent stopped unexpectedly", detail);
        wake(window);
        thread::sleep(SHOWN);
        incident.succeed();
        wake(window);
        thread::sleep(SHOWN);
        // Windows' notification time is at least five seconds, so this still shows the outcome.
        assert!(!drawn.is_finished());
        unsafe { SendMessageW(window, WM_LBUTTONUP, None, None) };
        wake(window);
        assert!(drawn.join().unwrap());
        assert_eq!(unsafe { GetForegroundWindow() }, foreground);
        Ok(())
    }
}
