use std::fs::{self, File, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use seb_config::LogLevel;

/// Logger file *thread-safe* untuk siklus hidup SEB Linux.
pub struct FileLogger {
    path: PathBuf,
    min_level: LogLevel,
    writer: Mutex<Option<BufWriter<File>>>,
}

impl FileLogger {
    /// Membuat atau membuka file log pada `path`. Direktori induk dibuat otomatis jika belum ada.
    pub fn new(path: impl AsRef<Path>, min_level: LogLevel, enabled: bool) -> Result<Self, String> {
        let path_buf = path.as_ref().to_path_buf();
        if !enabled {
            return Ok(Self {
                path: path_buf,
                min_level,
                writer: Mutex::new(None),
            });
        }

        if let Some(parent) = path_buf.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Gagal membuat direktori log '{}': {e}", parent.display()))?;
        }

        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path_buf)
            .map_err(|e| format!("Gagal membuka file log '{}': {e}", path_buf.display()))?;

        Ok(Self {
            path: path_buf,
            min_level,
            writer: Mutex::new(Some(BufWriter::new(file))),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn log(&self, level: LogLevel, component: &str, message: &str) {
        if !should_log(self.min_level, level) {
            return;
        }
        let ts = unix_timestamp_millis();
        let line = format!("[{ts}] [{}] [{component}] {message}\n", level_label(level));
        if let Ok(mut guard) = self.writer.lock() {
            if let Some(w) = guard.as_mut() {
                let _ = w.write_all(line.as_bytes());
                let _ = w.flush();
            }
        }
    }

    pub fn info(&self, component: &str, message: &str) {
        self.log(LogLevel::Info, component, message);
    }

    pub fn warn(&self, component: &str, message: &str) {
        self.log(LogLevel::Warn, component, message);
    }

    pub fn error(&self, component: &str, message: &str) {
        self.log(LogLevel::Error, component, message);
    }

    pub fn debug(&self, component: &str, message: &str) {
        self.log(LogLevel::Debug, component, message);
    }

    /// Memastikan seluruh buffer tertulis ke disk saat aplikasi keluar.
    pub fn flush(&self) {
        if let Ok(mut guard) = self.writer.lock() {
            if let Some(w) = guard.as_mut() {
                let _ = w.flush();
            }
        }
    }
}

impl Drop for FileLogger {
    fn drop(&mut self) {
        self.flush();
    }
}

fn level_rank(level: LogLevel) -> u8 {
    match level {
        LogLevel::Error => 0,
        LogLevel::Warn => 1,
        LogLevel::Info => 2,
        LogLevel::Debug => 3,
    }
}

fn should_log(min_level: LogLevel, msg_level: LogLevel) -> bool {
    level_rank(msg_level) <= level_rank(min_level)
}

fn level_label(level: LogLevel) -> &'static str {
    match level {
        LogLevel::Error => "ERROR",
        LogLevel::Warn => "WARN",
        LogLevel::Info => "INFO",
        LogLevel::Debug => "DEBUG",
    }
}

fn unix_timestamp_millis() -> String {
    let dur = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    format!("{}.{:03}", dur.as_secs(), dur.subsec_millis())
}
