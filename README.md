# SEB Linux

Klien **Safe Exam Browser (SEB)** untuk Linux berbasis **Rust** dengan backend utama **GTK4 + WebKitGTK 6.0**. Berjalan native di **Wayland** maupun **X11** pada berbagai Desktop Environment (**GNOME, KDE Plasma, Cinnamon, XFCE, MATE**, dll.).

---

## Fitur Utama
- **Kompatibilitas Konfigurasi `.seb` Windows & macOS (`seb-config`)**:
  - Mendukung file `.seb` plain (`plnd`), XML plist langsung, terkompresi `gzip`, maupun terenkripsi password (`pwdd` RNCryptor v3: AES-256-CBC + PBKDF2-HMAC-SHA1 + HMAC-SHA256).
  - Memetakan `createNewDesktop` / `killExplorerShell` / `browserViewMode` otomatis ke mode **Fullscreen / Kiosk**.
- **Footer Taskbar & Menu Pindah Wi-Fi (`seb-webkit-sys`)**:
  - **Menu Jaringan Wi-Fi** terintegrasi di footer menggunakan NetworkManager (`nmcli`) agar siswa dapat memindai SSID dan berpindah Wi-Fi langsung dari dalam jendela SEB tanpa keluar dari sesi ujian.
  - Tombol **Muat Ulang** (`Ctrl+R` / `F5`), indikator **Jam (`HH:MM`)**, serta tombol **Keluar** yang dilindungi **Dialog Quit Password** (`hashedQuitPassword` SHA-256).
  - Sesi browser *ephemeral* (tidak menyimpan riwayat/cookie antar-ujian), blokir klik kanan, blokir DevTools (`F12`, `Ctrl+Shift+I`, `Ctrl+U`) & Print (`Ctrl+P`), serta pembukaan link `target="_blank"` di tampilan utama.
- **Integrasi Desktop Linux**:
  - Asosiasi MIME `*.seb` (`application/seb`) dan Desktop Entry sehingga siswa cukup **klik dua kali file `.seb`** dari File Manager.

---

## Instalasi di Linux

### Opsi 1: Ubuntu (24.04+), Debian (13+), Linux Mint (22+) — Paket `.deb` (Direkomendasikan)
Unduh file `.deb` terbaru dari halaman **[GitHub Releases](https://github.com/davidwah/seb-linux/releases)**, lalu jalankan:

```bash
sudo apt update
sudo apt install ./seb-linux_0.4.0_amd64.deb
```
*(Perintah `apt install ./file.deb` otomatis menginstal dependensi `libgtk-4-1` dan `libwebkitgtk-6.0-4` serta mendaftarkan klik dua kali file `.seb`).*

---

### Opsi 2: Arch Linux / Manjaro / EndeavourOS — `PKGBUILD`
```bash
sudo pacman -S --needed gtk4 webkitgtk-6.0 networkmanager base-devel git rust
git clone https://github.com/davidwah/seb-linux.git
cd seb-linux/packaging/arch
makepkg -si
```

---

### Opsi 3: Tarball Portabel (`install.sh` — Fedora, openSUSE, atau Distro Lainnya)
1. Pasang runtime library GTK4 & WebKitGTK 6.0 sesuai distro, contoh di **Fedora**:
   ```bash
   sudo dnf install gtk4 webkitgtk6.0 NetworkManager
   ```
2. Unduh `seb-linux-v0.4.0-linux-x86_64.tar.gz` dari **[GitHub Releases](https://github.com/davidwah/seb-linux/releases)**, ekstrak, dan pasang:
   ```bash
   tar -xzf seb-linux-v0.4.0-linux-x86_64.tar.gz
   cd seb-linux-v0.4.0-linux-x86_64
   sudo ./install.sh
   ```

---

### Opsi 4: Build & Instal Langsung dari Source Code
Tidak membutuhkan paket `-dev` WebKit/GTK karena menggunakan *dynamic symbol loading* (`dlopen`):

```bash
# 1. Pasang runtime & compiler C++/Rust (contoh Ubuntu/Debian)
sudo apt update
sudo apt install -y libgtk-4-1 libwebkitgtk-6.0-4 network-manager build-essential git

# 2. Clone, build release, dan jalankan installer
git clone https://github.com/davidwah/seb-linux.git
cd seb-linux
cargo build --release
sudo ./install.sh
```

---

## Cara Penggunaan

### 1. Klik Dua Kali File `.seb` (Untuk Siswa)
Setelah terinstal melalui `.deb`, `PKGBUILD`, atau `sudo ./install.sh`, klik dua kali file konfigurasi ujian (misalnya `UJIAN-SKOMDA.seb`) langsung dari File Manager (Nautilus, Dolphin, Nemo, Thunar, Caja).

### 2. Melalui Terminal (CLI)
```bash
# Membuka file .seb langsung
seb-linux UJIAN-SKOMDA.seb

# Membuka file .seb yang dienkripsi password masuk
seb-linux --config ujian_terkunci.seb --password rahasia

# Menentukan lokasi file log khusus
seb-linux --config UJIAN-SKOMDA.seb --log /tmp/seb-ujian.log
```
Lokasi log default: `~/.local/share/seb-linux/logs/seb-runtime.log`.

### Menghapus Instalasi (Uninstall)
- Jika dipasang lewat `.deb`: `sudo apt remove seb-linux`
- Jika dipasang lewat `install.sh`: `sudo ./uninstall.sh`

---

## Pengembangan & Pengujian
```bash
# Menjalankan seluruh unit & integration tests
cargo test --workspace

# Mencoba halaman demo interaktif
cargo run --bin seb-linux -- tests/fixtures/demo_kiosk.seb

# Membuat paket rilis (.deb & .tar.gz) di folder dist/
cargo build --release
./packaging/deb/build-deb.sh 0.4.0
```
