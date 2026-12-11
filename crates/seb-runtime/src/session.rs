use std::fs;
use std::path::PathBuf;

use seb_cef_sys::{is_native_cef_enabled, run_browser, BrowserLaunchOptions};
use seb_config::{load_seb_file, verify_quit_password, BrowserViewMode, ExamSettings};
use seb_logging::FileLogger;

use crate::cli::CliArgs;
use crate::shutdown::{install_signal_handlers, was_signal_triggered, InstanceLock};

pub fn default_log_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(home).join(".local/share/seb-linux/logs/seb-runtime.log")
}

pub fn default_lock_path() -> PathBuf {
    let runtime_dir = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(runtime_dir).join("seb-linux.lock")
}

pub fn run_session(args: &CliArgs) -> Result<(), String> {
    let lock_path = args.lock_path.clone().unwrap_or_else(default_lock_path);
    let _lock = InstanceLock::acquire(&lock_path)?;

    let settings: ExamSettings = load_seb_file(&args.config_path, args.password.as_deref())?;

    let log_path = args.log_path.clone().unwrap_or_else(default_log_path);
    let logger = FileLogger::new(&log_path, settings.log_level, settings.enable_logging)?;

    logger.info("Runtime", "Memulai sesi SEB Linux v1");
    logger.info("Config", &format!("Konfigurasi dimuat dari '{}'", args.config_path.display()));
    logger.info(
        "Config",
        &format!(
            "startURL={}, mode={:?}, allowQuit={}, allowDevTools={}",
            settings.start_url,
            settings.browser_view_mode,
            settings.allow_quit,
            settings.allow_developer_tools
        ),
    );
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

    install_signal_handlers();

    let fullscreen = matches!(settings.browser_view_mode, BrowserViewMode::Fullscreen);
    let opts = BrowserLaunchOptions {
        start_url: settings.start_url.clone(),
        quit_url: settings.quit_url.clone(),
        cache_path: Some(cache_dir.to_string_lossy().into_owned()),
        fullscreen,
        allow_devtools: settings.allow_developer_tools,
        headless_smoke_exit: args.headless_smoke_exit,
    };

    let result = run_browser(&opts);
    let _ = fs::remove_dir_all(&cache_dir);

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
