/// Mode tampilan jendela browser SEB.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserViewMode {
    /// Mode fullscreen/kiosk tanpa dekorasi jendela OS.
    Fullscreen,
    /// Mode jendela standar dengan dekorasi jendela OS.
    Windowed,
}

/// Kebijakan ketika link mencoba membuka jendela baru (`target="_blank"`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NewWindowPolicy {
    /// Blokir sepenuhnya (`0`).
    Block,
    /// Buka di dalam jendela browser utama yang sama (`1` atau `2` pada mode single-window SEB Linux).
    OpenInSameWindow,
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
    pub ignore_exit_keys: bool,
    pub quit_url: Option<String>,
    pub hashed_quit_password: Option<String>,
    pub enable_logging: bool,
    pub log_level: LogLevel,
    pub allow_developer_tools: bool,
    pub allow_reload: bool,
    pub show_reload_button: bool,
    pub show_taskbar: bool,
    pub show_time: bool,
    pub allow_wlan: bool,
    pub new_window_by_link_policy: NewWindowPolicy,
}

impl Default for ExamSettings {
    fn default() -> Self {
        Self {
            start_url: String::from("https://safeexambrowser.org"),
            browser_view_mode: BrowserViewMode::Fullscreen,
            allow_quit: true,
            ignore_exit_keys: true,
            quit_url: None,
            hashed_quit_password: None,
            enable_logging: true,
            log_level: LogLevel::Info,
            allow_developer_tools: false,
            allow_reload: true,
            show_reload_button: true,
            show_taskbar: true,
            show_time: true,
            allow_wlan: true,
            new_window_by_link_policy: NewWindowPolicy::OpenInSameWindow,
        }
    }
}
