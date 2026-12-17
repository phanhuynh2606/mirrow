//! Phone-only look (Settings › Display): the header pill and the dock float as two
//! small windows above and below the picture instead of covering it. They are owned
//! by the main window (no taskbar button, always above it) and never take focus, so
//! keyboard input keeps going to the phone. When there is no room outside (window at
//! the screen edge, maximised), a bar sits just inside the picture instead.

use std::cell::RefCell;

use slint::ComponentHandle;
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetWindowLongPtrW, GetWindowRect, SetForegroundWindow, SetWindowLongPtrW,
    SetWindowPos, GWLP_HWNDPARENT, GWL_EXSTYLE, HWND_TOP, SWP_HIDEWINDOW, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
};

use crate::{hwnd_of, AppWindow, DockWin, Theme, TopPillWin};

struct Bars {
    top: TopPillWin,
    dock: DockWin,
    shown: (bool, bool),
    /// Made no-focus tool windows owned by the main one (needs their HWND, which
    /// Slint creates only on the next event-loop turn after show()).
    styled: bool,
}

thread_local!(static BARS: RefCell<Option<Bars>> = const { RefCell::new(None) });
// One attempt only: a failed create must not spawn windows again on every tick.
thread_local!(static TRIED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

/// Gap between the picture and a bar outside it, and the inset when it sits inside (logical px).
const GAP: f32 = 6.0;
const INSET: f32 = 8.0;
/// Edge zones of the picture that bring the bars up (logical px).
const TOP_ZONE: f32 = 48.0;
const BOTTOM_ZONE: f32 = 64.0;

fn rect_of(h: HWND) -> Option<RECT> {
    let mut r = RECT::default();
    unsafe { GetWindowRect(h, &mut r) }.ok()?;
    Some(r)
}

/// Top-left of the pill and the dock (physical px) for the main window `m`.
fn places(m: RECT, work: RECT, top: (i32, i32), dock: (i32, i32), sf: f32) -> ((i32, i32), (i32, i32)) {
    let (gap, inset) = ((GAP * sf) as i32, (INSET * sf) as i32);
    let mut ty = m.top - top.1 - gap;
    if ty < work.top {
        ty = m.top + inset;
    }
    let mut dy = m.bottom + gap;
    if dy + dock.1 > work.bottom {
        dy = m.bottom - dock.1 - inset;
    }
    ((m.right - top.0 - inset, ty), (m.left + (m.right - m.left - dock.0) / 2, dy))
}

fn work_rect(h: HWND) -> RECT {
    use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST};
    let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe {
        let _ = GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut mi);
    }
    mi.rcWork
}

fn size_of(w: &slint::Window) -> (i32, i32) {
    let s = w.size();
    (s.width as i32, s.height as i32)
}

fn inside(p: POINT, l: i32, t: i32, r: i32, b: i32) -> bool {
    p.x >= l && p.x < r && p.y >= t && p.y < b
}

/// The mouse is at the picture's top or bottom edge, or on a bar that shows.
pub fn cursor_on_edge(ui: &AppWindow) -> bool {
    let Some(m) = hwnd_of(ui.window()).and_then(rect_of) else { return false };
    let mut p = POINT::default();
    if unsafe { GetCursorPos(&mut p) }.is_err() {
        return false;
    }
    let sf = ui.window().scale_factor();
    let (tz, bz) = ((TOP_ZONE * sf) as i32, (BOTTOM_ZONE * sf) as i32);
    if inside(p, m.left, m.top, m.right, m.top + tz) || inside(p, m.left, m.bottom - bz, m.right, m.bottom) {
        return true;
    }
    // On a bar, or crossing the small gap between the picture and it.
    BARS.with_borrow(|b| {
        let Some(b) = b else { return false };
        let on = |w: &slint::Window, shown: bool| {
            shown && hwnd_of(w).and_then(rect_of).is_some_and(|r| {
                let g = (GAP * sf) as i32 + 2;
                inside(p, r.left, r.top - g, r.right, r.bottom + g)
            })
        };
        on(b.top.window(), b.shown.0) || on(b.dock.window(), b.shown.1)
    })
}

/// Shows or hides the bars and keeps them next to the main window. Called every tick.
pub fn sync(ui: &AppWindow, want_top: bool, want_dock: bool) {
    BARS.with_borrow_mut(|slot| {
        if slot.is_none() {
            if (!want_top && !want_dock) || TRIED.replace(true) {
                return;
            }
            *slot = create(ui);
        }
        let Some(b) = slot.as_mut() else { return };
        let Some(main) = hwnd_of(ui.window()) else { return };
        if !b.styled {
            let (Some(th), Some(dh)) = (hwnd_of(b.top.window()), hwnd_of(b.dock.window())) else { return };
            for h in [th, dh] {
                // No taskbar button, never takes the focus, stays above the main window.
                unsafe {
                    let ex = GetWindowLongPtrW(h, GWL_EXSTYLE);
                    SetWindowLongPtrW(h, GWL_EXSTYLE, ex | (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0) as isize);
                    SetWindowLongPtrW(h, GWLP_HWNDPARENT, main.0 as isize);
                    let _ = SetWindowPos(h, None, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_HIDEWINDOW);
                }
            }
            // Showing them the first time took the focus: give it back.
            unsafe {
                let _ = SetForegroundWindow(main);
            }
            b.styled = true;
            b.shown = (false, false);
        }
        // Same look and state as the main window's header.
        let theme = ui.global::<Theme>();
        for t in [b.top.global::<Theme>(), b.dock.global::<Theme>()] {
            if t.get_dark() != theme.get_dark() {
                t.set_dark(theme.get_dark());
            }
        }
        b.top.set_phase(ui.get_live_phase());
        b.top.set_muted(ui.get_muted());
        b.top.set_menu_open(ui.get_menu_open());
        b.top.set_settings_open(ui.get_settings_open());
        b.top.set_is_maximized(ui.get_is_maximized());
        b.dock.set_android(ui.get_screen().as_str() == "android");

        let (Some(m), Some(th), Some(dh)) = (rect_of(main), hwnd_of(b.top.window()), hwnd_of(b.dock.window())) else {
            return;
        };
        let sf = ui.window().scale_factor();
        let (tp, dp) = places(m, work_rect(main), size_of(b.top.window()), size_of(b.dock.window()), sf);
        for (h, want, at, shown) in [(th, want_top, tp, &mut b.shown.0), (dh, want_dock, dp, &mut b.shown.1)] {
            unsafe {
                if want {
                    let _ = SetWindowPos(h, Some(HWND_TOP), at.0, at.1, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
                } else if *shown {
                    let _ = SetWindowPos(h, None, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_HIDEWINDOW);
                }
            }
            *shown = want;
        }
    });
}

fn create(ui: &AppWindow) -> Option<Bars> {
    let top = TopPillWin::new().ok()?;
    let dock = DockWin::new().ok()?;
    let icons = ui.global::<Theme>().get_icons();
    for t in [top.global::<Theme>(), dock.global::<Theme>()] {
        t.set_icons(icons.clone());
        // No blur behind these small windows: solid theme colours.
        t.set_glass(0.0);
    }
    let w = ui.as_weak();
    top.on_act(move |a| {
        let Some(ui) = w.upgrade() else { return };
        match a.strip_prefix("win:") {
            Some(act) => ui.invoke_window_action(act.into()),
            None => ui.invoke_top_act(a),
        }
    });
    let w = ui.as_weak();
    dock.on_act(move |a| {
        if let Some(ui) = w.upgrade() {
            ui.invoke_action(a);
        }
    });
    // Created once, off screen until sync() styles and places them. Never recreated
    // (each new window would land at Windows' cascading default position).
    for w in [top.window(), dock.window()] {
        w.set_position(slint::PhysicalPosition::new(-32000, -32000));
        w.show().ok()?;
    }
    Some(Bars { top, dock, shown: (false, false), styled: false })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(l: i32, t: i32, rt: i32, b: i32) -> RECT {
        RECT { left: l, top: t, right: rt, bottom: b }
    }

    #[test]
    fn bars_outside_unless_no_room() {
        let work = r(0, 0, 1920, 1040);
        // Room above and below: pill above the right end, dock centred below.
        let ((tx, ty), (dx, dy)) = places(r(100, 200, 500, 900), work, (200, 40), (300, 46), 1.0);
        assert_eq!((tx, ty), (500 - 200 - 8, 200 - 40 - 6));
        assert_eq!((dx, dy), (100 + 50, 900 + 6));
        // Window touching the top and bottom of the work area: both go inside.
        let ((_, ty), (_, dy)) = places(r(100, 0, 500, 1040), work, (200, 40), (300, 46), 1.0);
        assert_eq!(ty, 8);
        assert_eq!(dy, 1040 - 46 - 8);
    }
}
