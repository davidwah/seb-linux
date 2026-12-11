use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int, c_void};

#[repr(C)]
struct SebCefConfig {
    start_url: *const c_char,
    quit_url: *const c_char,
    cache_path: *const c_char,
    fullscreen: bool,
    allow_devtools: bool,
    headless_smoke_exit: bool,
}

type SebQuitCallback = extern "C" fn(user_data: *mut c_void, reason: *const c_char);

extern "C" {
    fn seb_cef_run(config: *const SebCefConfig, on_quit: Option<SebQuitCallback>, user_data: *mut c_void) -> c_int;
    fn seb_cef_request_quit();
    fn seb_cef_is_native_enabled() -> bool;
}

pub struct BrowserLaunchOptions {
    pub start_url: String,
    pub quit_url: Option<String>,
    pub cache_path: Option<String>,
    pub fullscreen: bool,
    pub allow_devtools: bool,
    pub headless_smoke_exit: bool,
}

pub fn is_native_cef_enabled() -> bool {
    unsafe { seb_cef_is_native_enabled() }
}

pub fn request_browser_quit() {
    unsafe { seb_cef_request_quit() };
}

extern "C" fn quit_trampoline(user_data: *mut c_void, reason: *const c_char) {
    if user_data.is_null() || reason.is_null() {
        return;
    }
    let reason_str = unsafe { CStr::from_ptr(reason) }.to_string_lossy().into_owned();
    let slot = unsafe { &mut *(user_data as *mut Option<String>) };
    *slot = Some(reason_str);
}

/// Menjalankan CEF browser (atau fallback stub) hingga keluar, mengembalikan alasan keluar.
pub fn run_browser(opts: &BrowserLaunchOptions) -> Result<String, String> {
    let c_start = CString::new(opts.start_url.as_str())
        .map_err(|e| format!("start_url mengandung null byte: {e}"))?;
    let c_quit = match &opts.quit_url {
        Some(q) => Some(CString::new(q.as_str()).map_err(|e| format!("quit_url invalid: {e}"))?),
        None => None,
    };
    let c_cache = match &opts.cache_path {
        Some(c) => Some(CString::new(c.as_str()).map_err(|e| format!("cache_path invalid: {e}"))?),
        None => None,
    };

    let cfg = SebCefConfig {
        start_url: c_start.as_ptr(),
        quit_url: c_quit.as_ref().map_or(std::ptr::null(), |s| s.as_ptr()),
        cache_path: c_cache.as_ref().map_or(std::ptr::null(), |s| s.as_ptr()),
        fullscreen: opts.fullscreen,
        allow_devtools: opts.allow_devtools,
        headless_smoke_exit: opts.headless_smoke_exit,
    };

    let mut quit_reason: Option<String> = None;
    let code = unsafe {
        seb_cef_run(
            &cfg,
            Some(quit_trampoline),
            (&mut quit_reason as *mut Option<String>) as *mut c_void,
        )
    };

    if code != 0 {
        return Err(format!("Browser berhenti dengan kode error {code}"));
    }

    Ok(quit_reason.unwrap_or_else(|| "normal_exit".to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_runs_and_exits_cleanly_in_fallback_mode() {
        let opts = BrowserLaunchOptions {
            start_url: "https://exam.example.edu".to_string(),
            quit_url: Some("https://exam.example.edu/quit".to_string()),
            cache_path: None,
            fullscreen: true,
            allow_devtools: false,
            headless_smoke_exit: true,
        };
        let reason = run_browser(&opts).expect("browser smoke run harus keluar bersih");
        assert_eq!(reason, "headless_smoke_exit");
    }
}
