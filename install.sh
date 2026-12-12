#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PREFIX="${PREFIX:-/usr/local}"
ShareDir="/usr/share"

if [[ "${EUID}" -ne 0 ]]; then
  echo "Jalankan installer dengan sudo: sudo ./install.sh" >&2
  exit 1
fi

BIN_SRC=""
if [[ -x "${SCRIPT_DIR}/bin/seb-linux" ]]; then
  BIN_SRC="${SCRIPT_DIR}/bin/seb-linux"
elif [[ -x "${SCRIPT_DIR}/target/release/seb-linux" ]]; then
  BIN_SRC="${SCRIPT_DIR}/target/release/seb-linux"
else
  echo "Binary release belum ada. Jalankan 'cargo build --release' terlebih dahulu atau gunakan tarball rilis." >&2
  exit 1
fi

echo "[1/4] Memasang binary ke ${PREFIX}/bin/seb-linux ..."
install -Dm755 "${BIN_SRC}" "${PREFIX}/bin/seb-linux"

echo "[2/4] Memasang ikon aplikasi dan Desktop Entry ..."
install -Dm644 "${SCRIPT_DIR}/packaging/icons/seb-linux.svg" "${ShareDir}/icons/hicolor/scalable/apps/seb-linux.svg"
install -Dm644 "${SCRIPT_DIR}/packaging/desktop/seb-linux.desktop" "${ShareDir}/applications/seb-linux.desktop"
sed -i "s|^Exec=seb-linux %u|Exec=${PREFIX}/bin/seb-linux %u|g" "${ShareDir}/applications/seb-linux.desktop"
sed -i "s|^TryExec=seb-linux|TryExec=${PREFIX}/bin/seb-linux|g" "${ShareDir}/applications/seb-linux.desktop"

echo "[3/4] Mendaftarkan asosiasi file *.seb (MIME database) ..."
install -Dm644 "${SCRIPT_DIR}/packaging/mime/seb-linux.xml" "${ShareDir}/mime/packages/seb-linux.xml"

echo "[4/4] Memperbarui cache sistem desktop ..."
command -v update-mime-database >/dev/null 2>&1 && update-mime-database "${ShareDir}/mime" || true
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "${ShareDir}/applications" || true
command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -f -t "${ShareDir}/icons/hicolor" || true

echo "Instalasi SEB Linux selesai. Anda sekarang bisa klik 2x file .seb atau menjalankan 'seb-linux <file.seb>'."
