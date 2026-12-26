//! Edge: colors the window's edge like its background on Windows. The system's own is a line in the accent color, which
//! reads as a pale outline around a dark window. Elsewhere there's none to color.

use iro_ui::rune::{Color, WindowHandle};

#[cfg(windows)]
mod native {
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering::Relaxed};

    use iro_ui::rune::raw_window_handle::RawWindowHandle;
    use iro_ui::rune::{Color, WindowHandle};

    const DWMWA_BORDER_COLOR: u32 = 34;
    /// The window with a frame of the app's own; 0 for none.
    static WINDOW: AtomicIsize = AtomicIsize::new(0);
    /// As Windows writes it, 0x00bbggrr; the default leaves the edge the system's.
    static COLOR: AtomicU32 = AtomicU32::new(0xffff_ffff);

    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmSetWindowAttribute(window: isize, attribute: u32, value: *const c_void, size: u32) -> i32;
    }

    fn apply() {
        let (window, color) = (WINDOW.load(Relaxed), COLOR.load(Relaxed));
        if window != 0 {
            // SAFETY: `value` points at a COLORREF, which this attribute takes, for the length of the call. A window that
            // closed meanwhile or a Windows 10, which has no such edge, only answers with an error.
            unsafe { DwmSetWindowAttribute(window, DWMWA_BORDER_COLOR, (&raw const color).cast(), 4) };
        }
    }

    pub fn attach(window: &WindowHandle) {
        let handle = window.with_raw_handle(|handle| match handle.as_raw() {
            RawWindowHandle::Win32(handle) => handle.hwnd.get(),
            _ => 0,
        });
        WINDOW.store(handle.unwrap_or(0), Relaxed);
        apply();
    }

    pub fn paint(color: Color) {
        // "#rrggbbaa"
        let rgb = u32::from_str_radix(&color.hex()[1..7], 16).unwrap_or(0);
        let color = rgb.swap_bytes() >> 8;
        if COLOR.swap(color, Relaxed) != color {
            apply();
        }
    }
}

/// Colors `window`'s edge from now on.
#[cfg_attr(not(windows), allow(unused_variables))]
pub fn attach(window: &WindowHandle) {
    #[cfg(windows)]
    native::attach(window);
}

/// Changes the edge's color, when it isn't that already.
#[cfg_attr(not(windows), allow(unused_variables))]
pub fn paint(color: Color) {
    #[cfg(windows)]
    native::paint(color);
}
