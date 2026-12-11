# SEB Linux (v0.3.0)

Implementasi Safe Exam Browser untuk Linux berbasis **Rust** dengan backend utama **GTK4 + WebKitGTK 6.0** (berjalan native lintas Wayland & X11 di GNOME, KDE Plasma, Cinnamon, XFCE, MATE, dll.) serta dukungan opsional shim C++ CEF.

## Fitur Utama v0.3.0
- **Kompatibilitas Penuh XML Plist SEB Windows & macOS (`seb-config`)**:
  - Mendukung `.seb` plain (`plnd`), XML langsung, gzip, dan terenkripsi password (`pwdd` RNCryptor v3).
  - Parser XML *depth-safe* untuk `<array>`/`<dict>` bersarang dan tag `<true />` / `<false />` / `<string />`.
  - Memetakan `createNewDesktop` / `killExplorerShell` otomatis ke mode **Fullscreen / Kiosk**.
- **Footer Taskbar & Menu Wi-Fi Interaktif (`seb-webkit-sys`)**:
  - **Menu Jaringan Wi-Fi** terintegrasi di footer menggunakan NetworkManager (`nmcli`): siswa dapat memindai SSID dan berpindah jaringan Wi-Fi (terbuka maupun WPA2/WPA3) langsung dari dalam jendela SEB tanpa keluar dari sesi ujian.
  - Tombol **Muat Ulang** (`Ctrl+R` / `F5`), indikator **Jam**, dan tombol **Keluar** yang dilindungi **Dialog Quit Password** (`hashedQuitPassword` SHA-256).
  - Dukungan pembukaan link `target="_blank"` di dalam tampilan utama (`newBrowserWindowByLinkPolicy`) untuk kompatibilitas LMS/Moodle, blokir klik kanan, dan blokir DevTools/Print.
- **Logging & Clean Lifecycle (`seb-logging`, `seb-runtime`)**:
  - *Single-instance lockfile*, sesi browser *ephemeral*, handler `SIGINT`/`SIGTERM`, dan *explicit log flush*.

## Menjalankan Pengujian Otomatis
```bash
cargo test --workspace
```

## Mencoba Jendela Browser GUI Secara Langsung
Mode Demo Interaktif:
```bash
cargo run --bin seb-linux -- --config tests/fixtures/demo_kiosk.seb
```

Membuka File Konfigurasi Ujian Sekolah (`.seb`):
```bash
cargo run --bin seb-linux -- --config ../UJIAN-SKOMDA.seb
```
