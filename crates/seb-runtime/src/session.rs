use std::fs;
use std::path::{Path, PathBuf};

use seb_cef_sys::{is_native_cef_enabled, run_browser, BrowserLaunchOptions};
use seb_config::{
    load_seb_file, verify_quit_password, BrowserViewMode, ExamSettings, NewWindowPolicy,
};
use seb_logging::FileLogger;
use seb_webkit_sys::{is_webkitgtk_available, run_webkit_browser, WebkitLaunchOptions};

use crate::cli::{BackendChoice, CliArgs};
use crate::shutdown::{install_signal_handlers, was_signal_triggered, InstanceLock};

pub fn default_log_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(home).join(".local/share/seb-linux/logs/seb-runtime.log")
}

pub fn default_lock_path() -> PathBuf {
    let runtime_dir = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(runtime_dir).join("seb-linux.lock")
}

fn resolve_start_url(raw_url: &str, config_path: &Path) -> String {
    if let Some(rel) = raw_url.strip_prefix("file://./") {
        let base_dir = config_path
            .parent()
            .and_then(|p| fs::canonicalize(p).ok())
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(|| PathBuf::from("."));
        let target = base_dir.join(rel);
        format!("file://{}", target.display())
    } else {
        raw_url.to_string()
    }
}

pub fn run_session(args: &CliArgs) -> Result<(), String> {
    let lock_path = args.lock_path.clone().unwrap_or_else(default_lock_path);
    let _lock = InstanceLock::acquire(&lock_path)?;

    let settings: ExamSettings = load_seb_file(&args.config_path, args.password.as_deref())?;
    let resolved_url = resolve_start_url(&settings.start_url, &args.config_path);

    let log_path = args.log_path.clone().unwrap_or_else(default_log_path);
    let logger = FileLogger::new(&log_path, settings.log_level, settings.enable_logging)?;

    logger.info("Runtime", "Memulai sesi SEB Linux v0.4");
    logger.info("Config", &format!("Konfigurasi dimuat dari '{}'", args.config_path.display()));
    logger.info(
        "Config",
        &format!(
            "startURL={}, mode={:?}, allowQuit={}, quitPasswordRequired={}, allowDevTools={}, showTaskBar={}, allowWlan={}",
            resolved_url,
            settings.browser_view_mode,
            settings.allow_quit,
            settings.hashed_quit_password.is_some(),
            settings.allow_developer_tools,
            settings.show_taskbar,
            settings.allow_wlan
        ),
    );

    install_signal_handlers();

    let fullscreen = matches!(settings.browser_view_mode, BrowserViewMode::Fullscreen);
    let use_webkit = match args.backend {
        BackendChoice::Webkit => true,
        BackendChoice::Cef => false,
        BackendChoice::Auto => is_webkitgtk_available(),
    };

    let result = if use_webkit {
        logger.info("Browser", "Backend browser: GTK4 + WebKitGTK 6.0 (Wayland/X11)");
        let wk_opts = WebkitLaunchOptions {
            start_url: resolved_url,
            quit_url: settings.quit_url.clone(),
            fullscreen,
            allow_quit: settings.allow_quit,
            require_quit_password: settings.hashed_quit_password.is_some(),
            allow_devtools: settings.allow_developer_tools,
            allow_reload: settings.allow_reload,
            show_reload_button: settings.show_reload_button,
            show_taskbar: settings.show_taskbar,
            show_time: settings.show_time,
            allow_wlan: settings.allow_wlan,
            open_new_window_in_same: matches!(
                settings.new_window_by_link_policy,
                NewWindowPolicy::OpenInSameWindow
            ),
            headless_smoke_exit: args.headless_smoke_exit,
            auto_close_ms: args.auto_close_ms,
        };
        run_webkit_browser(&wk_opts, |candidate| {
            let valid = verify_quit_password(&settings, candidate);
            if valid {
                logger.info("Security", "Verifikasi Quit Password berhasil");
            } else {
                logger.warn("Security", "Percobaan Quit Password gagal (password salah)");
            }
            valid
        })
    } else {
        logger.info(
            "Browser",
            if is_native_cef_enabled() {
                "Backend browser: CEF Native Linux"
            } else {
                "Backend browser: CEF Fallback Stub (CEF_ROOT belum disetel)"
            },
        );
        let cache_dir = std::env::temp_dir().join(format!("seb-linux-cache-{}", std::process::id()));
        let _ = fs::create_dir_all(&cache_dir);
        let cef_opts = BrowserLaunchOptions {
            start_url: resolved_url,
            quit_url: settings.quit_url.clone(),
            cache_path: Some(cache_dir.to_string_lossy().into_owned()),
            fullscreen,
            allow_devtools: settings.allow_developer_tools,
            headless_smoke_exit: args.headless_smoke_exit,
        };
        let res = run_browser(&cef_opts);
        let _ = fs::remove_dir_all(&cache_dir);
        res
    };

    match result {
        Ok(reason) => {
            if was_signal_triggered() {
                logger.warn("Shutdown", "Sinyal terminasi OS diterima; keluar dengan aman");
            } else {
                logger.info("Shutdown", &format!("Browser ditutup dengan aman (alasan: {reason})"));
            }
            logger.info("Runtime", "Sesi SEB Linux selesai dengan bersih");
            logger.flush();
            Ok(())
        }
        Err(e) => {
            logger.error("Runtime", &format!("Sesi berakhir dengan error: {e}"));
            logger.flush();
            Err(e)
        }
    }
}

/// Helper validasi izin keluar saat pengguna meminta keluar secara interaktif.
#[allow(dead_code)]
pub fn can_exit_session(settings: &ExamSettings, provided_password: Option<&str>) -> bool {
    if !settings.allow_quit {
        return false;
    }
    match provided_password {
        Some(pwd) => verify_quit_password(settings, pwd),
        None => settings.hashed_quit_password.is_none(),
    }
}
