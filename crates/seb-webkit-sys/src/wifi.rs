use std::collections::HashMap;
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WifiNetwork {
    pub ssid: String,
    pub signal: u8,
    pub secured: bool,
    pub security_label: String,
    pub in_use: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkSummary {
    pub icon_name: String,
    pub label: String,
}

/// Memisahkan satu baris output `nmcli -t -e yes` dengan menghormati escape `\:` dan `\\`.
pub fn split_nmcli_terse_line(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut chars = line.chars();

    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(next_c) = chars.next() {
                current.push(next_c);
            }
        } else if c == ':' {
            fields.push(std::mem::take(&mut current));
        } else {
            current.push(c);
        }
    }
    fields.push(current);
    fields
}

/// Mem-parse output `nmcli -t -e yes -f IN-USE,SSID,SIGNAL,SECURITY dev wifi list`,
/// melakukan deduplikasi BSSID (mesh AP kampus/sekolah), dan mengurutkan berdasarkan status aktif & sinyal.
pub fn parse_wifi_list_output(output: &str) -> Vec<WifiNetwork> {
    let mut by_ssid: HashMap<String, WifiNetwork> = HashMap::new();

    for raw_line in output.lines() {
        let line = raw_line.trim_end_matches('\r');
        if line.trim().is_empty() {
            continue;
        }
        let cols = split_nmcli_terse_line(line);
        if cols.len() < 4 {
            continue;
        }
        let in_use = cols[0].trim() == "*";
        let ssid = cols[1].trim().to_string();
        if ssid.is_empty() {
            continue;
        }
        let signal = cols[2].trim().parse::<u8>().unwrap_or(0).min(100);
        let sec_raw = cols[3].trim();
        let secured = !sec_raw.is_empty() && sec_raw != "--";
        let security_label = if secured {
            sec_raw.to_string()
        } else {
            "Terbuka".to_string()
        };

        by_ssid
            .entry(ssid.clone())
            .and_modify(|existing| {
                if in_use {
                    existing.in_use = true;
                }
                if signal > existing.signal {
                    existing.signal = signal;
                }
                if secured && !existing.secured {
                    existing.secured = true;
                    existing.security_label = security_label.clone();
                }
            })
            .or_insert(WifiNetwork {
                ssid,
                signal,
                secured,
                security_label,
                in_use,
            });
    }

    let mut list: Vec<WifiNetwork> = by_ssid.into_values().collect();
    list.sort_by(|a, b| {
        b.in_use
            .cmp(&a.in_use)
            .then_with(|| b.signal.cmp(&a.signal))
            .then_with(|| a.ssid.cmp(&b.ssid))
    });
    list
}

/// Mem-parse ringkasan koneksi aktif dari `nmcli -t -e yes -f TYPE,STATE,CONNECTION dev status`.
pub fn parse_dev_status_summary(output: &str) -> NetworkSummary {
    let mut ethernet_connected: Option<String> = None;

    for raw_line in output.lines() {
        let cols = split_nmcli_terse_line(raw_line.trim_end_matches('\r'));
        if cols.len() < 3 {
            continue;
        }
        let dev_type = cols[0].trim();
        let state = cols[1].trim();
        let conn = cols[2].trim();

        if dev_type == "wifi" && state == "connected" && !conn.is_empty() {
            return NetworkSummary {
                icon_name: "network-wireless-signal-excellent-symbolic".to_string(),
                label: conn.to_string(),
            };
        }
        if dev_type == "ethernet" && state == "connected" {
            ethernet_connected = Some(if conn.is_empty() {
                "Ethernet".to_string()
            } else {
                conn.to_string()
            });
        }
    }

    if let Some(eth) = ethernet_connected {
        return NetworkSummary {
            icon_name: "network-wired-symbolic".to_string(),
            label: eth,
        };
    }

    NetworkSummary {
        icon_name: "network-wireless-offline-symbolic".to_string(),
        label: "Wi-Fi Terputus".to_string(),
    }
}

/// Membaca ringkasan status jaringan saat ini dari NetworkManager.
pub fn query_network_summary() -> NetworkSummary {
    let out = Command::new("nmcli")
        .args(["-t", "-e", "yes", "-f", "TYPE,STATE,CONNECTION", "dev", "status"])
        .output();

    match out {
        Ok(res) if res.status.success() => {
            let text = String::from_utf8_lossy(&res.stdout);
            parse_dev_status_summary(&text)
        }
        _ => NetworkSummary {
            icon_name: "network-wireless-offline-symbolic".to_string(),
            label: "Jaringan".to_string(),
        },
    }
}

/// Memindai daftar jaringan Wi-Fi yang tersedia melalui `nmcli`.
pub fn scan_wifi_networks(force_rescan: bool) -> Result<Vec<WifiNetwork>, String> {
    let rescan_mode = if force_rescan { "yes" } else { "auto" };
    let out = Command::new("nmcli")
        .args([
            "-t",
            "-e",
            "yes",
            "-f",
            "IN-USE,SSID,SIGNAL,SECURITY",
            "dev",
            "wifi",
            "list",
            "--rescan",
            rescan_mode,
        ])
        .output()
        .map_err(|e| format!("NetworkManager (nmcli) tidak dapat dijalankan: {e}"))?;

    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() {
            "Gagal memindai jaringan Wi-Fi".to_string()
        } else {
            err
        });
    }

    let text = String::from_utf8_lossy(&out.stdout);
    Ok(parse_wifi_list_output(&text))
}

fn has_saved_wifi_profile(ssid: &str) -> bool {
    let Ok(out) = Command::new("nmcli")
        .args(["-t", "-e", "yes", "-f", "NAME,TYPE", "connection", "show"])
        .output()
    else {
        return false;
    };
    if !out.status.success() {
        return false;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        let cols = split_nmcli_terse_line(line.trim_end_matches('\r'));
        if cols.len() >= 2 && cols[1].trim() == "802-11-wireless" && cols[0].trim() == ssid {
            return true;
        }
    }
    false
}

/// Menghubungkan laptop ke SSID Wi-Fi yang dipilih tanpa melalui shell (`sh -c`), aman dari command injection.
pub fn connect_to_wifi(ssid: &str, password: &str) -> Result<String, String> {
    let clean_ssid = ssid.trim();
    if clean_ssid.is_empty() {
        return Err("Nama SSID tidak boleh kosong".to_string());
    }

    if password.is_empty() && has_saved_wifi_profile(clean_ssid) {
        if let Ok(up) = Command::new("nmcli")
            .args(["connection", "up", "id", clean_ssid])
            .output()
        {
            if up.status.success() {
                return Ok(format!("Terhubung ke '{clean_ssid}'"));
            }
        }
    }

    let mut cmd = Command::new("nmcli");
    cmd.args(["dev", "wifi", "connect", clean_ssid]);
    if !password.is_empty() {
        cmd.args(["password", password]);
    }

    let out = cmd
        .output()
        .map_err(|e| format!("Gagal memanggil nmcli: {e}"))?;

    if out.status.success() {
        Ok(format!("Terhubung ke '{clean_ssid}'"))
    } else {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let detail = if !stderr.is_empty() { stderr } else { stdout };
        Err(if detail.is_empty() {
            format!("Gagal menghubungkan ke '{clean_ssid}'")
        } else {
            format!("Gagal: {detail}")
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_escaped_colons_and_deduplicates_campus_bssids() {
        let sample = "\
 :SKOMDA-EXAM:62:WPA2
*:SKOMDA\\:LAB-1:78:WPA2 WPA3
 :SKOMDA-EXAM:88:WPA2
 : Tamu-Terbuka :45:--
 :  :90:WPA2
";
        let list = parse_wifi_list_output(sample);
        assert_eq!(list.len(), 3);

        // Aktif selalu di urutan pertama dan escape `\:` terurai menjadi `:`
        assert_eq!(list[0].ssid, "SKOMDA:LAB-1");
        assert!(list[0].in_use);
        assert_eq!(list[0].signal, 78);
        assert!(list[0].secured);

        // BSSID ganda SKOMDA-EXAM digabung dengan sinyal tertinggi (88)
        assert_eq!(list[1].ssid, "SKOMDA-EXAM");
        assert_eq!(list[1].signal, 88);
        assert!(!list[1].in_use);

        // Jaringan terbuka
        assert_eq!(list[2].ssid, "Tamu-Terbuka");
        assert!(!list[2].secured);
        assert_eq!(list[2].security_label, "Terbuka");
    }

    #[test]
    fn summarizes_wifi_ethernet_and_offline_states() {
        let wifi_active = "wifi:connected:SKOMDA-EXAM\nethernet:unavailable:\n";
        let s1 = parse_dev_status_summary(wifi_active);
        assert_eq!(s1.label, "SKOMDA-EXAM");
        assert_eq!(s1.icon_name, "network-wireless-signal-excellent-symbolic");

        let eth_only = "ethernet:connected:Wired connection 1\nwifi:disconnected:\n";
        let s2 = parse_dev_status_summary(eth_only);
        assert_eq!(s2.label, "Wired connection 1");
        assert_eq!(s2.icon_name, "network-wired-symbolic");

        let offline = "wifi:disconnected:\nethernet:unavailable:\n";
        let s3 = parse_dev_status_summary(offline);
        assert_eq!(s3.label, "Wi-Fi Terputus");
        assert_eq!(s3.icon_name, "network-wireless-offline-symbolic");
    }
}
