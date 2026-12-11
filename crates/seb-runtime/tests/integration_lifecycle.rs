use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn unique_tmp(name: &str) -> PathBuf {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    std::env::temp_dir().join(format!("seb_linux_it_{name}_{nanos}"))
}

#[test]
fn lifecycle_kiosk_config_logs_and_cleans_up() {
    let bin = env!("CARGO_BIN_EXE_seb-linux");
    let workspace_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cfg_path = workspace_root.join("tests/fixtures/plain_kiosk.seb");
    let log_path = unique_tmp("kiosk.log");
    let lock_path = unique_tmp("kiosk.lock");

    let output = Command::new(bin)
        .arg("--config")
        .arg(&cfg_path)
        .arg("--log")
        .arg(&log_path)
        .arg("--lock")
        .arg(&lock_path)
        .arg("--smoke-exit")
        .output()
        .expect("gagal menjalankan seb-linux");

    assert!(
        output.status.success(),
        "seb-linux gagal: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!lock_path.exists(), "lockfile harus sudah dihapus saat keluar");

    let log_content = fs::read_to_string(&log_path).expect("file log harus ada");
    assert!(log_content.contains("Memulai sesi SEB Linux"));
    assert!(log_content.contains("startURL=https://exam.example.edu/kiosk, mode=Fullscreen"));
    assert!(log_content.contains("Backend browser: GTK4 + WebKitGTK 6.0"));
    assert!(log_content.contains("Sesi SEB Linux selesai dengan bersih"));

    let _ = fs::remove_file(&log_path);
}

#[test]
fn fails_safely_on_missing_config_without_leaving_lock() {
    let bin = env!("CARGO_BIN_EXE_seb-linux");
    let log_path = unique_tmp("missing.log");
    let lock_path = unique_tmp("missing.lock");

    let output = Command::new(bin)
        .arg("--config")
        .arg("/tmp/tidak-ada-seb-config-xyz.seb")
        .arg("--log")
        .arg(&log_path)
        .arg("--lock")
        .arg(&lock_path)
        .arg("--smoke-exit")
        .output()
        .expect("gagal menjalankan seb-linux");

    assert!(!output.status.success());
    assert!(!lock_path.exists());
    assert!(!log_path.exists());
}
