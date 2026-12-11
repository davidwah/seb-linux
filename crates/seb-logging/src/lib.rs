pub mod file_logger;

pub use file_logger::FileLogger;
pub use seb_config::LogLevel;

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_log_path(name: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("seb_log_test_{name}_{nanos}.log"))
    }

    #[test]
    fn writes_and_filters_by_level() {
        let path = temp_log_path("filter");
        let logger = FileLogger::new(&path, LogLevel::Info, true).unwrap();
        logger.debug("Test", "pesan debug tersembunyi");
        logger.info("Test", "pesan info tampil");
        logger.error("Test", "pesan error tampil");
        logger.flush();

        let content = fs::read_to_string(&path).unwrap();
        assert!(!content.contains("pesan debug tersembunyi"));
        assert!(content.contains("[INFO] [Test] pesan info tampil"));
        assert!(content.contains("[ERROR] [Test] pesan error tampil"));

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn disabled_logger_does_not_create_file() {
        let path = temp_log_path("disabled");
        let logger = FileLogger::new(&path, LogLevel::Debug, false).unwrap();
        logger.info("Test", "tidak ditulis");
        logger.flush();
        assert!(!path.exists());
    }
}
