use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int, c_void};

#[repr(C)]
struct SebWebkitConfig {
    start_url: *const c_char,
    quit_url: *const c_char,
    fullscreen: bool,
    allow_quit: bool,
    allow_devtools: bool,
    headless_smoke_exit: bool,
    auto_close_ms: u32,
}

type SebWebkitQuitCallback = extern "C" fn(user_data: *mut c_void, reason: *const c_char);

extern "C" {
    fn seb_webkit_is_available() -> bool;
    fn seb_webkit_run(
        config: *const SebWebkitConfig,
        on_quit: Option<SebWebkitQuitCallback>,
        user_data: *mut c_void,
    ) -> c_int;
    fn seb_webkit_request_quit();
}

pub struct WebkitLaunchOptions {
    pub start_url: String,
    pub quit_url: Option<String>,
    pub fullscreen: bool,
    pub allow_quit: bool,
    pub allow_devtools: bool,
    pub headless_smoke_exit: bool,
    pub auto_close_ms: u32,
}

pub fn is_webkitgtk_available() -> bool {
    unsafe { seb_webkit_is_available() }
}

pub fn request_webkit_quit() {
    unsafe { seb_webkit_request_quit() };
}

extern "C" fn quit_trampoline(user_data: *mut c_void, reason: *const c_char) {
    if user_data.is_null() || reason.is_null() {
        return;
    }
    let reason_str = unsafe { CStr::from_ptr(reason) }.to_string_lossy().into_owned();
    let slot = unsafe { &mut *(user_data as *mut Option<String>) };
    *slot = Some(reason_str);
}

pub fn run_webkit_browser(opts: &WebkitLaunchOptions) -> Result<String, String> {
    let c_start = CString::new(opts.start_url.as_str())
        .map_err(|e| format!("start_url mengandung null byte: {e}"))?;
    let c_quit = match &opts.quit_url {
        Some(q) => Some(CString::new(q.as_str()).map_err(|e| format!("quit_url invalid: {e}"))?),
        None => None,
    };

    let cfg = SebWebkitConfig {
        start_url: c_start.as_ptr(),
        quit_url: c_quit.as_ref().map_or(std::ptr::null(), |s| s.as_ptr()),
        fullscreen: opts.fullscreen,
        allow_quit: opts.allow_quit,
        allow_devtools: opts.allow_devtools,
        headless_smoke_exit: opts.headless_smoke_exit,
        auto_close_ms: opts.auto_close_ms,
    };

    let mut quit_reason: Option<String> = None;
    let code = unsafe {
        seb_webkit_run(
            &cfg,
            Some(quit_trampoline),
            (&mut quit_reason as *mut Option<String>) as *mut c_void,
        )
    };

    match code {
        0 => Ok(quit_reason.unwrap_or_else(|| "normal_exit".to_string())),
        2 => Err("Runtime GTK4 (libgtk-4.so.1) atau WebKitGTK 6.0 (libwebkitgtk-6.0.so.4) tidak ditemukan".to_string()),
        3 => Err("Gagal menginisialisasi tampilan Wayland/X11 pada GTK4 (pastikan WAYLAND_DISPLAY atau DISPLAY aktif)".to_string()),
        other => Err(format!("WebKitGTK berhenti dengan kode error {other}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_webkitgtk_and_runs_smoke_exit() {
        assert!(
            is_webkitgtk_available(),
            "libgtk-4.so.1 dan libwebkitgtk-6.0.so.4 harus terdeteksi di sistem"
        );
        let opts = WebkitLaunchOptions {
            start_url: "https://safeexambrowser.org".to_string(),
            quit_url: Some("https://safeexambrowser.org/quit".to_string()),
            fullscreen: true,
            allow_quit: true,
            allow_devtools: false,
            headless_smoke_exit: true,
            auto_close_ms: 0,
        };
        let reason = run_webkit_browser(&opts).expect("smoke exit WebKitGTK harus sukses");
        assert_eq!(reason, "headless_smoke_exit");
    }
}
