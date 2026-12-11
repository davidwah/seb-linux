use std::fs;
use std::os::raw::c_int;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

static SHUTDOWN_TRIGGERED: AtomicBool = AtomicBool::new(false);

const SIGINT: c_int = 2;
const SIGTERM: c_int = 15;

extern "C" {
    fn signal(sig: c_int, handler: extern "C" fn(c_int)) -> usize;
}

extern "C" fn handle_os_signal(_sig: c_int) {
    SHUTDOWN_TRIGGERED.store(true, Ordering::SeqCst);
    seb_webkit_sys::request_webkit_quit();
    seb_cef_sys::request_browser_quit();
}

/// Mendaftarkan handler SIGINT dan SIGTERM agar keluar tetap aman.
pub fn install_signal_handlers() {
    SHUTDOWN_TRIGGERED.store(false, Ordering::SeqCst);
    unsafe {
        signal(SIGINT, handle_os_signal);
        signal(SIGTERM, handle_os_signal);
    }
}

pub fn was_signal_triggered() -> bool {
    SHUTDOWN_TRIGGERED.load(Ordering::SeqCst)
}

/// Penjaga *single-instance* berbasis lockfile atomik (`create_new`).
pub struct InstanceLock {
    path: PathBuf,
}

impl InstanceLock {
    pub fn acquire(path: impl AsRef<Path>) -> Result<Self, String> {
        let p = path.as_ref().to_path_buf();
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Gagal membuat direktori lock '{}': {e}", parent.display()))?;
        }

        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&p)
            .map_err(|e| format!("Instance SEB lain mungkin sudah berjalan (lock '{}'): {e}", p.display()))?;

        Ok(Self { path: p })
    }
}

impl Drop for InstanceLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}
