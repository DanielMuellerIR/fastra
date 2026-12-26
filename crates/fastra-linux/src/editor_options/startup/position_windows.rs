use super::*;
use windows_sys::Win32::{
    Foundation::RECT,
    Graphics::Gdi::{GetMonitorInfoW, MonitorFromRect, MONITORINFO, MONITOR_DEFAULTTONEAREST},
    UI::{
        HiDpi::{GetDpiForMonitor, GetDpiForWindow, MDT_EFFECTIVE_DPI},
        WindowsAndMessaging::{GetWindowRect, SetWindowPos, SWP_NOACTIVATE, SWP_NOZORDER},
    },
};

pub(in crate::editor_options::startup) fn capture(
    window: &gtk::ApplicationWindow,
) -> Option<store::Position> {
    let hwnd = crate::windows_native::hwnd(window)?;
    let mut bounds = RECT::default();
    (unsafe { GetWindowRect(hwnd, &mut bounds) } != 0).then_some(store::Position {
        x: bounds.left,
        y: bounds.top,
        logical: false,
    })
}

pub(in crate::editor_options::startup) fn restore(
    window: &gtk::ApplicationWindow,
    record: &store::Window,
) {
    window.set_default_size(record.width, record.height);
    let Some(point) = record.position.filter(|point| !point.logical) else {
        return;
    };
    let (width, height) = (record.width, record.height);
    let place = move |window: &gtk::ApplicationWindow| {
        let Some(hwnd) = crate::windows_native::hwnd(window) else {
            return;
        };
        let target = RECT {
            left: point.x,
            top: point.y,
            right: point.x.saturating_add(1),
            bottom: point.y.saturating_add(1),
        };
        let monitor = unsafe { MonitorFromRect(&target, MONITOR_DEFAULTTONEAREST) };
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if monitor.is_null() || unsafe { GetMonitorInfoW(monitor, &mut info) } == 0 {
            return;
        }
        let mut dpi = unsafe { GetDpiForWindow(hwnd) }.max(96);
        let mut y_dpi = dpi;
        if unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut y_dpi) } < 0 {
            let display = gtk::prelude::WidgetExt::display(window);
            let scale = window
                .surface()
                .and_then(|surface| display.monitor_at_surface(&surface))
                .map_or(window.scale_factor(), |monitor| monitor.scale_factor())
                .max(1) as u32;
            dpi = 96 * scale;
            y_dpi = dpi;
        }
        let area = info.rcWork;
        let width = (width * dpi as i32 / 96).clamp(1, (area.right - area.left).max(1));
        let height = (height * y_dpi as i32 / 96).clamp(1, (area.bottom - area.top).max(1));
        let x = point
            .x
            .clamp(area.left, (area.right - width).max(area.left));
        let y = point
            .y
            .clamp(area.top, (area.bottom - height).max(area.top));
        unsafe {
            SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                x,
                y,
                width,
                height,
                SWP_NOZORDER | SWP_NOACTIVATE,
            )
        };
    };
    if window.is_mapped() {
        place(window);
    } else {
        let once = Cell::new(false);
        window.connect_map(move |window| {
            if !once.replace(true) {
                place(window);
            }
        });
    }
}
