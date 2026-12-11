pub mod wifi;

use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int, c_void};

type SebVerifyPasswordCallback = extern "C" fn(user_data: *mut c_void, candidate: *const c_char) -> bool;
type SebWebkitQuitCallback = extern "C" fn(user_data: *mut c_void, reason: *const c_char);
type SebWifiSummaryFn = extern "C" fn(icon_buf: *mut c_char, icon_cap: usize, label_buf: *mut c_char, label_cap: usize);
type SebWifiScanFn = extern "C" fn(force_rescan: bool, out_buf: *mut c_char, out_cap: usize) -> bool;
type SebWifiConnectFn = extern "C" fn(ssid: *const c_char, password: *const c_char, msg_buf: *mut c_char, msg_cap: usize) -> bool;

#[repr(C)]
struct SebWebkitConfig {
    start_url: *const c_char,
    quit_url: *const c_char,
    fullscreen: bool,
    allow_quit: bool,
    require_quit_password: bool,
    allow_devtools: bool,
    allow_reload: bool,
    show_reload_button: bool,
    show_taskbar: bool,
    show_time: bool,
    allow_wlan: bool,
    open_new_window_in_same: bool,
    headless_smoke_exit: bool,
    auto_close_ms: u32,
    wifi_summary_fn: Option<SebWifiSummaryFn>,
    wifi_scan_fn: Option<SebWifiScanFn>,
    wifi_connect_fn: Option<SebWifiConnectFn>,
}

extern "C" {
    fn seb_webkit_is_available() -> bool;
    fn seb_webkit_run(
        config: *const SebWebkitConfig,
        verify_password: Option<SebVerifyPasswordCallback>,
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
    pub require_quit_password: bool,
    pub allow_devtools: bool,
    pub allow_reload: bool,
    pub show_reload_button: bool,
    pub show_taskbar: bool,
    pub show_time: bool,
    pub allow_wlan: bool,
    pub open_new_window_in_same: bool,
    pub headless_smoke_exit: bool,
    pub auto_close_ms: u32,
}

pub fn is_webkitgtk_available() -> bool {
    unsafe { seb_webkit_is_available() }
}

pub fn request_webkit_quit() {
    unsafe { seb_webkit_request_quit() };
}

fn write_c_buf(dst: *mut c_char, cap: usize, text: &str) {
    if dst.is_null() || cap == 0 {
        return;
    }
    let bytes = text.as_bytes();
    let copy_len = bytes.len().min(cap - 1);
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), dst as *mut u8, copy_len);
        *dst.add(copy_len) = 0;
    }
}

extern "C" fn ffi_wifi_summary(icon_buf: *mut c_char, icon_cap: usize, label_buf: *mut c_char, label_cap: usize) {
    let summary = wifi::query_network_summary();
    write_c_buf(icon_buf, icon_cap, &summary.icon_name);
    write_c_buf(label_buf, label_cap, &summary.label);
}

extern "C" fn ffi_wifi_scan(force_rescan: bool, out_buf: *mut c_char, out_cap: usize) -> bool {
    match wifi::scan_wifi_networks(force_rescan) {
        Ok(list) => {
            let mut tsv = String::new();
            for net in list {
                let clean_ssid = net.ssid.replace(['\t', '\n', '\r'], " ");
                let clean_sec = net.security_label.replace(['\t', '\n', '\r'], " ");
                tsv.push_str(&format!(
                    "{}\t{}\t{}\t{}\t{}\n",
                    if net.in_use { "1" } else { "0" },
                    clean_ssid,
                    net.signal,
                    if net.secured { "1" } else { "0" },
                    clean_sec
                ));
            }
            write_c_buf(out_buf, out_cap, &tsv);
            true
        }
        Err(err) => {
            write_c_buf(out_buf, out_cap, &err);
            false
        }
    }
}

extern "C" fn ffi_wifi_connect(
    ssid: *const c_char,
    password: *const c_char,
    msg_buf: *mut c_char,
    msg_cap: usize,
) -> bool {
    let ssid_str = if ssid.is_null() {
        ""
    } else {
        unsafe { CStr::from_ptr(ssid) }.to_str().unwrap_or("")
    };
    let pwd_str = if password.is_null() {
        ""
    } else {
        unsafe { CStr::from_ptr(password) }.to_str().unwrap_or("")
    };

    match wifi::connect_to_wifi(ssid_str, pwd_str) {
        Ok(msg) => {
            write_c_buf(msg_buf, msg_cap, &msg);
            true
        }
        Err(err) => {
            write_c_buf(msg_buf, msg_cap, &err);
            false
        }
    }
}

struct CallbackState<'a> {
    quit_reason: Option<String>,
    verifier: &'a dyn Fn(&str) -> bool,
}

extern "C" fn verify_password_trampoline(user_data: *mut c_void, candidate: *const c_char) -> bool {
    if user_data.is_null() || candidate.is_null() {
        return false;
    }
    let state = unsafe { &*(user_data as *const CallbackState<'_>) };
    let cand_str = unsafe { CStr::from_ptr(candidate) }.to_string_lossy();
    (state.verifier)(&cand_str)
}

extern "C" fn quit_trampoline(user_data: *mut c_void, reason: *const c_char) {
    if user_data.is_null() || reason.is_null() {
        return;
    }
    let reason_str = unsafe { CStr::from_ptr(reason) }.to_string_lossy().into_owned();
    let state = unsafe { &mut *(user_data as *mut CallbackState<'_>) };
    state.quit_reason = Some(reason_str);
}

pub fn run_webkit_browser<F>(opts: &WebkitLaunchOptions, verify_password: F) -> Result<String, String>
where
    F: Fn(&str) -> bool,
{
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
        require_quit_password: opts.require_quit_password,
        allow_devtools: opts.allow_devtools,
        allow_reload: opts.allow_reload,
        show_reload_button: opts.show_reload_button,
        show_taskbar: opts.show_taskbar,
        show_time: opts.show_time,
        allow_wlan: opts.allow_wlan,
        open_new_window_in_same: opts.open_new_window_in_same,
        headless_smoke_exit: opts.headless_smoke_exit,
        auto_close_ms: opts.auto_close_ms,
        wifi_summary_fn: Some(ffi_wifi_summary),
        wifi_scan_fn: Some(ffi_wifi_scan),
        wifi_connect_fn: Some(ffi_wifi_connect),
    };

    let mut cb_state = CallbackState {
        quit_reason: None,
        verifier: &verify_password,
    };

    let code = unsafe {
        seb_webkit_run(
            &cfg,
            Some(verify_password_trampoline),
            Some(quit_trampoline),
            (&mut cb_state as *mut CallbackState<'_>) as *mut c_void,
        )
    };

    match code {
        0 => Ok(cb_state.quit_reason.unwrap_or_else(|| "normal_exit".to_string())),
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
            require_quit_password: false,
            allow_devtools: false,
            allow_reload: true,
            show_reload_button: true,
            show_taskbar: true,
            show_time: true,
            allow_wlan: true,
            open_new_window_in_same: true,
            headless_smoke_exit: true,
            auto_close_ms: 0,
        };
        let reason = run_webkit_browser(&opts, |_| true).expect("smoke exit WebKitGTK harus sukses");
        assert_eq!(reason, "headless_smoke_exit");
    }
}
