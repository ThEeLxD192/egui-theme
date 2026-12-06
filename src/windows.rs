//! Windows' accent color and light/dark mode, from the registry, and
//! knowing when they change.

use egui::Color32;
use windows_sys::Win32::System::Registry::HKEY;
use windows_sys::Win32::System::Registry::HKEY_CURRENT_USER;
use windows_sys::Win32::System::Registry::KEY_NOTIFY;
use windows_sys::Win32::System::Registry::REG_NOTIFY_CHANGE_LAST_SET;
use windows_sys::Win32::System::Registry::RRF_RT_REG_DWORD;
use windows_sys::Win32::System::Registry::RegGetValueW;
use windows_sys::Win32::System::Registry::RegNotifyChangeKeyValue;
use windows_sys::Win32::System::Registry::RegOpenKeyExW;

/// Where Windows keeps the accent (AccentColor, 0xAABBGGRR).
const ACCENT_KEY: &str = r"Software\Microsoft\Windows\DWM";
/// Where it keeps light or dark mode for apps (AppsUseLightTheme, 0 or 1).
const MODE_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn dword(key: &str, value: &str) -> Option<u32> {
    let mut data = 0u32;
    let mut size = std::mem::size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(key).as_ptr(),
            wide(value).as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&mut data as *mut u32).cast(),
            &mut size,
        )
    };
    (status == 0).then_some(data)
}

/// The accent (Windows' blue if unset) and whether apps are in dark mode.
pub fn accent_and_mode() -> (Color32, bool) {
    let accent = dword(ACCENT_KEY, "AccentColor")
        .map(|v| Color32::from_rgb((v & 0xff) as u8, ((v >> 8) & 0xff) as u8, ((v >> 16) & 0xff) as u8))
        .unwrap_or(Color32::from_rgb(0x00, 0x78, 0xd4));
    let dark = dword(MODE_KEY, "AppsUseLightTheme") != Some(1);
    (accent, dark)
}

/// One thread per key, each waiting for Windows to say the key changed.
pub fn watch(on_change: impl Fn() + Send + Sync + 'static) {
    let on_change = std::sync::Arc::new(on_change);
    for key in [ACCENT_KEY, MODE_KEY] {
        let on_change = on_change.clone();
        std::thread::spawn(move || {
            let mut handle: HKEY = std::ptr::null_mut();
            if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, wide(key).as_ptr(), 0, KEY_NOTIFY, &mut handle) } != 0 {
                return;
            }
            // Blocks until a value of the key changes (fAsynchronous = 0).
            while unsafe { RegNotifyChangeKeyValue(handle, 0, REG_NOTIFY_CHANGE_LAST_SET, std::ptr::null_mut(), 0) } == 0 {
                on_change();
            }
        });
    }
}
