//! Display errors without entering a modal message loop inside a WebView2 event.
use std::sync::atomic::{AtomicBool, Ordering};

static SHOWING: AtomicBool = AtomicBool::new(false);

pub fn show(message: String) {
    if SHOWING.swap(true, Ordering::AcqRel) {
        return;
    }
    let result = std::thread::Builder::new()
        .name("navigation-error".into())
        .spawn(move || {
            let text: Vec<u16> = message.encode_utf16().chain(Some(0)).collect();
            let title: Vec<u16> = "无法打开新页面".encode_utf16().chain(Some(0)).collect();
            unsafe {
                windows::Win32::UI::WindowsAndMessaging::MessageBoxW(
                    None,
                    windows::core::PCWSTR(text.as_ptr()),
                    windows::core::PCWSTR(title.as_ptr()),
                    windows::Win32::UI::WindowsAndMessaging::MB_OK
                        | windows::Win32::UI::WindowsAndMessaging::MB_ICONWARNING,
                );
            }
            SHOWING.store(false, Ordering::Release);
        });
    if result.is_err() {
        SHOWING.store(false, Ordering::Release);
    }
}
