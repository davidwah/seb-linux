# SEB Linux (v1 Vertical Slice)

Implementasi tahap awal (v1) Safe Exam Browser untuk Linux menggunakan Rust dan shim C++ CEF.

## Struktur Workspace
- `crates/seb-config`: Parser format `.seb` (`plnd` dan `pwdd`), dekompresi zlib/gzip, dekripsi RNCryptor (AES-256-CBC + HMAC-SHA256 + PBKDF2), dan parser XML plist.
- `crates/seb-logging`: Logger file *thread-safe* dengan *explicit flush* saat shutdown.
- `crates/seb-cef-sys`: Shim C++ tipis untuk Chromium Embedded Framework (`CEF_ROOT`), dengan fallback backend untuk pengujian offline/headless saat `CEF_ROOT` belum terpasang.
- `crates/seb-runtime`: Binary utama (`seb-linux`) dengan CLI `--config`, *single-instance lockfile*, orkestrasi sesi browser, penanganan `quitURL` & sinyal `SIGTERM`/`SIGINT`, dan *graceful shutdown*.

## Build & Test
```bash
cargo test
```

Untuk membangun dengan CEF Linux asli, ekspor `CEF_ROOT=/path/to/cef_binary` sebelum menjalankan `cargo build`.
