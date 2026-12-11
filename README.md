# SEB Linux

Implementasi Safe Exam Browser untuk Linux berbasis **Rust** dengan backend utama **GTK4 + WebKitGTK 6.0** (lintas Wayland & X11 untuk GNOME, KDE Plasma, Cinnamon, XFCE, MATE, dll.) serta dukungan opsional shim C++ CEF.

## Struktur Workspace
- `crates/seb-config`: Parser format `.seb` (`plnd` dan `pwdd`), dekompresi zlib/gzip, dekripsi RNCryptor v3 (AES-256-CBC + HMAC-SHA256 + PBKDF2), dan parser XML plist.
- `crates/seb-logging`: Logger file *thread-safe* dengan *explicit flush* saat shutdown.
- `crates/seb-webkit-sys`: Backend utama GUI Linux berbasis dynamic loading (`dlopen`) `libgtk-4.so.1` + `libwebkitgtk-6.0.so.4` (mendukung sesi ephemeral, fullscreen/windowed, blokir klik kanan/DevTools/popup, User-Agent `SEB/0.2.0`, serta pencegatan `quitURL` & `Ctrl+Q`).
- `crates/seb-cef-sys`: Shim C++ opsional untuk Chromium Embedded Framework (`CEF_ROOT`).
- `crates/seb-runtime`: Binary utama (`seb-linux`) dengan CLI `--config`, *single-instance lockfile*, penanganan sinyal `SIGTERM`/`SIGINT`, dan *graceful shutdown*.

## Menjalankan Pengujian Otomatis
```bash
cargo test --workspace
```

## Mencoba Jendela Browser GUI Secara Langsung
Mode Windowed:
```bash
cargo run --bin seb-linux -- --config tests/fixtures/demo_windowed.seb
```

Mode Fullscreen / Kiosk (keluar melalui tombol **quitURL** di halaman atau `Ctrl+Q`):
```bash
cargo run --bin seb-linux -- --config tests/fixtures/demo_kiosk.seb
```
