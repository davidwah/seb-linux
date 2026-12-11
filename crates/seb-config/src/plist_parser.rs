use std::collections::HashMap;

use crate::settings::{BrowserViewMode, ExamSettings, LogLevel, NewWindowPolicy};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlistValue {
    String(String),
    Integer(i64),
    Bool(bool),
}

/// Mem-parse XML plist `<dict>` tingkat atas menjadi peta key-value secara depth-safe.
/// Mendukung penuh format XML buatan macOS (`<true/>`) maupun Windows .NET (`<true />`, `<string />`)
/// serta struktur `<array>` dan `<dict>` bersarang.
pub fn parse_plist_dict(xml: &str) -> Result<HashMap<String, PlistValue>, String> {
    let mut cursor = skip_ws_and_comments(xml);

    // Cari root <dict> atau <dict/>
    let root_dict_pos = find_next_open_tag(cursor, "dict")
        .ok_or_else(|| "Tag <dict> tidak ditemukan pada XML plist".to_string())?;
    cursor = &cursor[root_dict_pos..];

    let (tag_name, is_self_closing, after_open) = read_xml_tag(cursor)?;
    if tag_name != "dict" {
        return Err("Struktur root <dict> plist tidak valid".to_string());
    }
    if is_self_closing {
        return Ok(HashMap::new());
    }
    cursor = after_open;

    let mut map = HashMap::new();

    loop {
        cursor = skip_ws_and_comments(cursor);
        if cursor.is_empty() {
            return Err("Tag penutup </dict> tidak ditemukan".to_string());
        }
        if let Some(after_close) = cursor.strip_prefix("</dict>") {
            let _ = after_close;
            break;
        }

        // Baca <key>...</key>
        let (ktag, kself, after_key_open) = read_xml_tag(cursor)?;
        if ktag != "key" {
            return Err(format!("Mengharapkan <key>, menemukan <{ktag}>"));
        }
        let key = if kself {
            cursor = after_key_open;
            String::new()
        } else {
            let key_end = after_key_open
                .find("</key>")
                .ok_or_else(|| "Tag </key> tidak ditemukan".to_string())?;
            let k = unescape_xml(after_key_open[..key_end].trim());
            cursor = &after_key_open[key_end + "</key>".len()..];
            k
        };

        cursor = skip_ws_and_comments(cursor);
        let (val, next_cursor) = parse_value_element(cursor)?;
        if let Some(v) = val {
            map.insert(key, v);
        }
        cursor = next_cursor;
    }

    Ok(map)
}

fn skip_ws_and_comments(mut s: &str) -> &str {
    loop {
        s = s.trim_start();
        if s.starts_with("<!--") {
            if let Some(end) = s.find("-->") {
                s = &s[end + 3..];
                continue;
            }
        }
        break;
    }
    s
}

fn find_next_open_tag(s: &str, target: &str) -> Option<usize> {
    let mut offset = 0;
    while let Some(lt_rel) = s[offset..].find('<') {
        let pos = offset + lt_rel;
        let rest = &s[pos..];
        if rest.starts_with("<!--") {
            if let Some(end) = rest.find("-->") {
                offset = pos + end + 3;
                continue;
            } else {
                return None;
            }
        }
        if rest.starts_with("<?") || rest.starts_with("<!") || rest.starts_with("</") {
            if let Some(gt) = rest.find('>') {
                offset = pos + gt + 1;
                continue;
            } else {
                return None;
            }
        }
        if let Ok((name, _, _)) = read_xml_tag(rest) {
            if name == target {
                return Some(pos);
            }
        }
        offset = pos + 1;
    }
    None
}

/// Membaca satu tag pembuka `<tag ...>` atau `<tag .../>`, mengembalikan `(nama_tag, is_self_closing, sisa_slice)`.
fn read_xml_tag(s: &str) -> Result<(&str, bool, &str), String> {
    if !s.starts_with('<') || s.starts_with("</") {
        return Err("Bukan tag pembuka XML yang valid".to_string());
    }
    let gt = s
        .find('>')
        .ok_or_else(|| "Tag XML tidak memiliki '>' penutup".to_string())?;
    let inside = s[1..gt].trim();
    let is_self_closing = inside.ends_with('/');
    let clean = if is_self_closing {
        inside[..inside.len() - 1].trim()
    } else {
        inside
    };
    let name = clean.split_whitespace().next().unwrap_or("");
    if name.is_empty() {
        return Err("Nama tag XML kosong".to_string());
    }
    Ok((name, is_self_closing, &s[gt + 1..]))
}

/// Mem-parse satu elemen nilai plist dan melompati elemen bersarang (`<dict>`, `<array>`) dengan menghitung depth.
fn parse_value_element(s: &str) -> Result<(Option<PlistValue>, &str), String> {
    let (tag, self_closing, after_open) = read_xml_tag(s)?;
    match tag {
        "true" => {
            if self_closing {
                Ok((Some(PlistValue::Bool(true)), after_open))
            } else {
                let end = after_open
                    .find("</true>")
                    .ok_or_else(|| "Tag </true> tidak ditemukan".to_string())?;
                Ok((Some(PlistValue::Bool(true)), &after_open[end + "</true>".len()..]))
            }
        }
        "false" => {
            if self_closing {
                Ok((Some(PlistValue::Bool(false)), after_open))
            } else {
                let end = after_open
                    .find("</false>")
                    .ok_or_else(|| "Tag </false> tidak ditemukan".to_string())?;
                Ok((Some(PlistValue::Bool(false)), &after_open[end + "</false>".len()..]))
            }
        }
        "string" => {
            if self_closing {
                Ok((Some(PlistValue::String(String::new())), after_open))
            } else {
                let end = after_open
                    .find("</string>")
                    .ok_or_else(|| "Tag </string> tidak ditemukan".to_string())?;
                let val = unescape_xml(&after_open[..end]);
                Ok((Some(PlistValue::String(val)), &after_open[end + "</string>".len()..]))
            }
        }
        "integer" => {
            if self_closing {
                Ok((Some(PlistValue::Integer(0)), after_open))
            } else {
                let end = after_open
                    .find("</integer>")
                    .ok_or_else(|| "Tag </integer> tidak ditemukan".to_string())?;
                let num = after_open[..end]
                    .trim()
                    .parse::<i64>()
                    .map_err(|e| format!("Nilai <integer> tidak valid: {e}"))?;
                Ok((Some(PlistValue::Integer(num)), &after_open[end + "</integer>".len()..]))
            }
        }
        _ => {
            if self_closing {
                Ok((None, after_open))
            } else {
                let after_block = skip_balanced_element(after_open, tag)?;
                Ok((None, after_block))
            }
        }
    }
}

/// Melompati isi elemen `<tag>...</tag>` secara rekursif/depth-safe meskipun terdapat `<tag>` bersarang di dalamnya.
fn skip_balanced_element<'a>(mut s: &'a str, tag_name: &str) -> Result<&'a str, String> {
    let mut depth = 1usize;
    let close_prefix = format!("</{tag_name}>");

    while depth > 0 {
        let lt = s
            .find('<')
            .ok_or_else(|| format!("Tag penutup </{tag_name}> tidak ditemukan"))?;
        s = &s[lt..];

        if s.starts_with("<!--") {
            let end = s
                .find("-->")
                .ok_or_else(|| "Komentar XML tidak ditutup".to_string())?;
            s = &s[end + 3..];
        } else if s.starts_with(&close_prefix) {
            depth -= 1;
            s = &s[close_prefix.len()..];
        } else if s.starts_with("</") {
            let gt = s
                .find('>')
                .ok_or_else(|| "Tag penutup XML rusak".to_string())?;
            s = &s[gt + 1..];
        } else {
            let (name, is_self_closing, after_tag) = read_xml_tag(s)?;
            if name == tag_name && !is_self_closing {
                depth += 1;
            }
            s = after_tag;
        }
    }
    Ok(s)
}

fn unescape_xml(input: &str) -> String {
    input
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// Memetakan dictionary plist SEB ke `ExamSettings`.
pub fn map_to_exam_settings(dict: &HashMap<String, PlistValue>) -> ExamSettings {
    let mut settings = ExamSettings::default();

    if let Some(PlistValue::String(url)) = dict.get("startURL") {
        if !url.trim().is_empty() {
            settings.start_url = url.trim().to_string();
        }
    }

    // Mode layar penuh aktif jika browserViewMode != 0 ATAU mode Kiosk desktop (createNewDesktop / killExplorerShell) aktif.
    let view_mode_fullscreen = match dict.get("browserViewMode") {
        Some(PlistValue::Integer(0)) => false,
        Some(PlistValue::Integer(_)) => true,
        _ => true,
    };
    let create_new_desktop = matches!(dict.get("createNewDesktop"), Some(PlistValue::Bool(true)));
    let kill_explorer_shell = matches!(dict.get("killExplorerShell"), Some(PlistValue::Bool(true)));

    settings.browser_view_mode = if view_mode_fullscreen || create_new_desktop || kill_explorer_shell {
        BrowserViewMode::Fullscreen
    } else {
        BrowserViewMode::Windowed
    };

    if let Some(PlistValue::Bool(allow)) = dict.get("allowQuit") {
        settings.allow_quit = *allow;
    }

    if let Some(PlistValue::Bool(ignore)) = dict.get("ignoreExitKeys") {
        settings.ignore_exit_keys = *ignore;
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

    // SEB menggunakan `allowDeveloperConsole` (Windows/macOS), dukung juga alias `allowDeveloperTools`.
    if let Some(PlistValue::Bool(dev)) = dict
        .get("allowDeveloperConsole")
        .or_else(|| dict.get("allowDeveloperTools"))
    {
        settings.allow_developer_tools = *dev;
    }

    if let Some(PlistValue::Bool(reload)) = dict.get("browserWindowAllowReload") {
        settings.allow_reload = *reload;
    }

    if let Some(PlistValue::Bool(show_reload)) = dict.get("showReloadButton") {
        settings.show_reload_button = *show_reload;
    }

    if let Some(PlistValue::Bool(taskbar)) = dict.get("showTaskBar") {
        settings.show_taskbar = *taskbar;
    }

    if let Some(PlistValue::Bool(show_time)) = dict.get("showTime") {
        settings.show_time = *show_time;
    }

    if let Some(PlistValue::Bool(wlan)) = dict.get("allowWlan") {
        settings.allow_wlan = *wlan;
    }

    if let Some(PlistValue::Integer(policy)) = dict.get("newBrowserWindowByLinkPolicy") {
        settings.new_window_by_link_policy = match policy {
            0 => NewWindowPolicy::Block,
            _ => NewWindowPolicy::OpenInSameWindow,
        };
    }

    settings
}
