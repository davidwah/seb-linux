use std::collections::HashMap;

use crate::settings::{BrowserViewMode, ExamSettings, LogLevel};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlistValue {
    String(String),
    Integer(i64),
    Bool(bool),
}

/// Mem-parse XML plist `<dict>` tingkat atas menjadi peta key-value.
pub fn parse_plist_dict(xml: &str) -> Result<HashMap<String, PlistValue>, String> {
    let dict_start = xml
        .find("<dict>")
        .ok_or_else(|| "Tag <dict> tidak ditemukan pada XML plist".to_string())?;
    let dict_end = xml
        .rfind("</dict>")
        .ok_or_else(|| "Tag </dict> tidak ditemukan pada XML plist".to_string())?;
    if dict_end <= dict_start {
        return Err("Struktur <dict> plist tidak valid".to_string());
    }

    let body = &xml[dict_start + "<dict>".len()..dict_end];
    let mut map = HashMap::new();
    let mut rest = body;

    while let Some(key_start) = rest.find("<key>") {
        let after_key_open = &rest[key_start + "<key>".len()..];
        let key_end = after_key_open
            .find("</key>")
            .ok_or_else(|| "Tag </key> tidak ditemukan".to_string())?;
        let key = unescape_xml(after_key_open[..key_end].trim());
        rest = after_key_open[key_end + "</key>".len()..].trim_start();

        let (val, consumed) = parse_next_value(rest)?;
        if let Some(v) = val {
            map.insert(key, v);
        }
        rest = &rest[consumed..];
    }

    Ok(map)
}

fn parse_next_value(s: &str) -> Result<(Option<PlistValue>, usize), String> {
    if s.starts_with("<true/>") {
        Ok((Some(PlistValue::Bool(true)), "<true/>".len()))
    } else if s.starts_with("<false/>") {
        Ok((Some(PlistValue::Bool(false)), "<false/>".len()))
    } else if let Some(after) = s.strip_prefix("<string>") {
        let end = after
            .find("</string>")
            .ok_or_else(|| "Tag </string> tidak ditemukan".to_string())?;
        let val = unescape_xml(&after[..end]);
        Ok((Some(PlistValue::String(val)), "<string>".len() + end + "</string>".len()))
    } else if s.starts_with("<string/>") {
        Ok((Some(PlistValue::String(String::new())), "<string/>".len()))
    } else if let Some(after) = s.strip_prefix("<integer>") {
        let end = after
            .find("</integer>")
            .ok_or_else(|| "Tag </integer> tidak ditemukan".to_string())?;
        let num = after[..end]
            .trim()
            .parse::<i64>()
            .map_err(|e| format!("Nilai <integer> tidak valid: {e}"))?;
        Ok((Some(PlistValue::Integer(num)), "<integer>".len() + end + "</integer>".len()))
    } else if let Some(gt) = s.find('>') {
        // Lewati tag yang belum dibutuhkan pada v1 (mis. <array>, <data>, <dict> bersarang).
        let tag_header = &s[1..gt];
        let tag_name = tag_header.split_whitespace().next().unwrap_or("");
        if tag_header.ends_with('/') {
            Ok((None, gt + 1))
        } else {
            let close_tag = format!("</{tag_name}>");
            if let Some(end) = s.find(&close_tag) {
                Ok((None, end + close_tag.len()))
            } else {
                Ok((None, gt + 1))
            }
        }
    } else {
        Err("Format nilai plist tidak dikenali".to_string())
    }
}

fn unescape_xml(input: &str) -> String {
    input
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}

/// Memetakan dictionary plist SEB ke `ExamSettings`.
pub fn map_to_exam_settings(dict: &HashMap<String, PlistValue>) -> ExamSettings {
    let mut settings = ExamSettings::default();

    if let Some(PlistValue::String(url)) = dict.get("startURL") {
        if !url.trim().is_empty() {
            settings.start_url = url.trim().to_string();
        }
    }

    // SEB convention: browserViewMode 0 = Windowed, 1 = Fullscreen (juga support bool/int lain)
    if let Some(PlistValue::Integer(mode)) = dict.get("browserViewMode") {
        settings.browser_view_mode = match mode {
            0 => BrowserViewMode::Windowed,
            _ => BrowserViewMode::Fullscreen,
        };
    }

    if let Some(PlistValue::Bool(allow)) = dict.get("allowQuit") {
        settings.allow_quit = *allow;
    }

    if let Some(PlistValue::String(qurl)) = dict.get("quitURL") {
        let trimmed = qurl.trim();
        if !trimmed.is_empty() {
            settings.quit_url = Some(trimmed.to_string());
        }
    }

    if let Some(PlistValue::String(hash)) = dict.get("hashedQuitPassword") {
        let trimmed = hash.trim();
        if !trimmed.is_empty() {
            settings.hashed_quit_password = Some(trimmed.to_lowercase());
        }
    }

    if let Some(PlistValue::Bool(enable_log)) = dict.get("enableLogging") {
        settings.enable_logging = *enable_log;
    }

    if let Some(PlistValue::Integer(lvl)) = dict.get("logLevel") {
        settings.log_level = match lvl {
            0 => LogLevel::Error,
            1 => LogLevel::Warn,
            2 => LogLevel::Info,
            _ => LogLevel::Debug,
        };
    }

    if let Some(PlistValue::Bool(dev)) = dict.get("allowDeveloperTools") {
        settings.allow_developer_tools = *dev;
    }

    settings
}
