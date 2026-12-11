/// Mode tampilan jendela browser SEB (sesuai `browserViewMode` pada format .seb).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserViewMode {
    /// Mode fullscreen/kiosk tanpa dekorasi jendela.
    Fullscreen,
    /// Mode jendela standar dengan kontrol navigasi.
    Windowed,
}

/// Level pencatatan log yang dikonfigurasi dari file `.seb`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
}

/// Pengaturan inti ujian hasil parsing file `.seb`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExamSettings {
    pub start_url: String,
    pub browser_view_mode: BrowserViewMode,
    pub allow_quit: bool,
    pub quit_url: Option<String>,
    pub hashed_quit_password: Option<String>,
    pub enable_logging: bool,
    pub log_level: LogLevel,
    pub allow_developer_tools: bool,
}

impl Default for ExamSettings {
    fn default() -> Self {
        Self {
            start_url: String::from("https://safeexambrowser.org"),
            browser_view_mode: BrowserViewMode::Fullscreen,
            allow_quit: true,
            quit_url: None,
            hashed_quit_password: None,
            enable_logging: true,
            log_level: LogLevel::Info,
            allow_developer_tools: false,
        }
    }
}
