#!/usr/bin/env bash
set -euo pipefail

PREFIX="${PREFIX:-/usr/local}"
ShareDir="/usr/share"

if [[ "${EUID}" -ne 0 ]]; then
  echo "Jalankan uninstaller dengan sudo: sudo ./uninstall.sh" >&2
  exit 1
fi

rm -f "${PREFIX}/bin/seb-linux"
rm -f "${ShareDir}/applications/seb-linux.desktop"
rm -f "${ShareDir}/mime/packages/seb-linux.xml"
rm -f "${ShareDir}/icons/hicolor/scalable/apps/seb-linux.svg"

command -v update-mime-database >/dev/null 2>&1 && update-mime-database "${ShareDir}/mime" || true
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "${ShareDir}/applications" || true
command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -f -t "${ShareDir}/icons/hicolor" || true

echo "SEB Linux berhasil dihapus dari sistem."
