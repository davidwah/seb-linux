pub mod crypto;
pub mod plist_parser;
pub mod settings;

use std::fs;
use std::path::Path;

pub use settings::{BrowserViewMode, ExamSettings, LogLevel};

/// Membaca dan mem-parse file `.seb` dari disk.
pub fn load_seb_file(path: &Path, password: Option<&str>) -> Result<ExamSettings, String> {
    let raw = fs::read(path).map_err(|e| format!("Gagal membaca file konfigurasi '{}': {e}", path.display()))?;
    parse_seb_bytes(&raw, password)
}

/// Mem-parse byte mentah format `.seb` (`plnd`, `pwdd`, gzip, atau XML plist langsung).
pub fn parse_seb_bytes(raw: &[u8], password: Option<&str>) -> Result<ExamSettings, String> {
    if raw.len() < 4 {
        return Err("File konfigurasi terlalu pendek".to_string());
    }

    let decompressed = maybe_decompress_outer(raw)?;
    let xml_bytes = if decompressed.starts_with(b"plnd") {
        crypto::maybe_decompress_gzip(&decompressed[4..])?
    } else if decompressed.starts_with(b"pwdd") {
        let pwd = password.ok_or_else(|| "Konfigurasi terenkripsi membutuhkan password".to_string())?;
        let decrypted = crypto::decrypt_rncryptor_v3(&decompressed[4..], pwd)?;
        crypto::maybe_decompress_gzip(&decrypted)?
    } else if decompressed.starts_with(b"pkhs") {
        return Err("Dekripsi public-key (pkhs) belum didukung pada v1".to_string());
    } else {
        decompressed
    };

    let xml = String::from_utf8(xml_bytes).map_err(|e| format!("XML plist bukan UTF-8 valid: {e}"))?;
    let dict = plist_parser::parse_plist_dict(&xml)?;
    Ok(plist_parser::map_to_exam_settings(&dict))
}

fn maybe_decompress_outer(raw: &[u8]) -> Result<Vec<u8>, String> {
    crypto::maybe_decompress_gzip(raw)
}

/// Memverifikasi password keluar terhadap `hashedQuitPassword` (SHA-256 hex lowercase).
pub fn verify_quit_password(settings: &ExamSettings, input_password: &str) -> bool {
    match &settings.hashed_quit_password {
        None => true,
        Some(expected_hex) => {
            let actual = crypto::sha256_hex(input_password.as_bytes());
            actual.eq_ignore_ascii_case(expected_hex)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_PLIST: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>startURL</key>
    <string>https://exam.example.edu/quiz</string>
    <key>browserViewMode</key>
    <integer>0</integer>
    <key>allowQuit</key>
    <true/>
    <key>quitURL</key>
    <string>https://exam.example.edu/quit</string>
    <key>enableLogging</key>
    <true/>
    <key>logLevel</key>
    <integer>3</integer>
    <key>allowDeveloperTools</key>
    <false/>
</dict>
</plist>"#;

    #[test]
    fn parses_plain_plnd_config() {
        let mut data = b"plnd".to_vec();
        data.extend_from_slice(SAMPLE_PLIST.as_bytes());
        let cfg = parse_seb_bytes(&data, None).expect("harus berhasil parse plnd");
        assert_eq!(cfg.start_url, "https://exam.example.edu/quiz");
        assert_eq!(cfg.browser_view_mode, BrowserViewMode::Windowed);
        assert!(cfg.allow_quit);
        assert_eq!(cfg.quit_url.as_deref(), Some("https://exam.example.edu/quit"));
        assert_eq!(cfg.log_level, LogLevel::Debug);
        assert!(!cfg.allow_developer_tools);
    }

    #[test]
    fn parses_and_rejects_encrypted_pwdd_config() {
        let enc = crypto::encrypt_rncryptor_v3(
            SAMPLE_PLIST.as_bytes(),
            "secret123",
            [1, 2, 3, 4, 5, 6, 7, 8],
            [8, 7, 6, 5, 4, 3, 2, 1],
            [0x11; 16],
        );
        let mut data = b"pwdd".to_vec();
        data.extend_from_slice(&enc);

        assert!(parse_seb_bytes(&data, None).is_err());
        assert!(parse_seb_bytes(&data, Some("wrong")).is_err());

        let cfg = parse_seb_bytes(&data, Some("secret123")).expect("password benar harus berhasil");
        assert_eq!(cfg.start_url, "https://exam.example.edu/quiz");
    }

    #[test]
    fn verifies_quit_password_sha256() {
        let mut settings = ExamSettings::default();
        settings.hashed_quit_password = Some(crypto::sha256_hex(b"exit-now"));
        assert!(verify_quit_password(&settings, "exit-now"));
        assert!(!verify_quit_password(&settings, "wrong"));
    }
}
