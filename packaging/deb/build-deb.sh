#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
VERSION="${1:-0.4.0}"
ARCH="amd64"
PKG_NAME="seb-linux"
DIST_DIR="${ROOT_DIR}/dist"
STAGE_DEB="${DIST_DIR}/stage-deb/${PKG_NAME}_${VERSION}_${ARCH}"
STAGE_TAR="${DIST_DIR}/stage-tar/${PKG_NAME}-v${VERSION}-linux-x86_64"

BIN_PATH="${ROOT_DIR}/target/release/seb-linux"
if [[ ! -x "${BIN_PATH}" ]]; then
  echo "Binary release tidak ditemukan di ${BIN_PATH}. Jalankan 'cargo build --release' terlebih dahulu." >&2
  exit 1
fi

rm -rf "${DIST_DIR}"
mkdir -p "${STAGE_DEB}/DEBIAN"
mkdir -p "${STAGE_DEB}/usr/bin"
mkdir -p "${STAGE_DEB}/usr/share/applications"
mkdir -p "${STAGE_DEB}/usr/share/mime/packages"
mkdir -p "${STAGE_DEB}/usr/share/icons/hicolor/scalable/apps"

install -Dm755 "${BIN_PATH}" "${STAGE_DEB}/usr/bin/seb-linux"
strip --strip-unneeded "${STAGE_DEB}/usr/bin/seb-linux" || true
install -Dm644 "${ROOT_DIR}/packaging/desktop/seb-linux.desktop" "${STAGE_DEB}/usr/share/applications/seb-linux.desktop"
install -Dm644 "${ROOT_DIR}/packaging/mime/seb-linux.xml" "${STAGE_DEB}/usr/share/mime/packages/seb-linux.xml"
install -Dm644 "${ROOT_DIR}/packaging/icons/seb-linux.svg" "${STAGE_DEB}/usr/share/icons/hicolor/scalable/apps/seb-linux.svg"

INSTALLED_KB="$(du -sk "${STAGE_DEB}/usr" | cut -f1)"

cat > "${STAGE_DEB}/DEBIAN/control" <<EOF
Package: ${PKG_NAME}
Version: ${VERSION}
Section: education
Priority: optional
Architecture: ${ARCH}
Installed-Size: ${INSTALLED_KB}
Depends: libc6, libstdc++6, libgtk-4-1, libwebkitgtk-6.0-4
Recommends: network-manager, shared-mime-info, desktop-file-utils
Maintainer: David Wahyu Pratomo <davidwahyuyu@gmail.com>
Homepage: https://github.com/davidwah/seb-linux
Description: Safe Exam Browser (SEB) client for Linux
 Native Linux client for Safe Exam Browser built in Rust with GTK4 and
 WebKitGTK 6.0. Supports Wayland and X11 desktop environments, .seb exam
 configurations (plain and RNCryptor password-encrypted), fullscreen kiosk
 mode, quit password verification, and integrated Wi-Fi switching.
EOF

cat > "${STAGE_DEB}/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
if command -v update-mime-database >/dev/null 2>&1; then
  update-mime-database /usr/share/mime || true
fi
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database /usr/share/applications || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -f -t /usr/share/icons/hicolor || true
fi
exit 0
EOF

cat > "${STAGE_DEB}/DEBIAN/postrm" <<'EOF'
#!/bin/sh
set -e
if command -v update-mime-database >/dev/null 2>&1; then
  update-mime-database /usr/share/mime || true
fi
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database /usr/share/applications || true
fi
exit 0
EOF

chmod 0755 "${STAGE_DEB}/DEBIAN/postinst" "${STAGE_DEB}/DEBIAN/postrm"
find "${STAGE_DEB}" -type d -exec chmod 0755 {} +

DEB_OUT="${DIST_DIR}/${PKG_NAME}_${VERSION}_${ARCH}.deb"
dpkg-deb --build --root-owner-group "${STAGE_DEB}" "${DEB_OUT}"

# Build portable tarball for non-Debian distros (Arch, Fedora, openSUSE, etc.)
mkdir -p "${STAGE_TAR}/bin"
mkdir -p "${STAGE_TAR}/packaging/desktop"
mkdir -p "${STAGE_TAR}/packaging/mime"
mkdir -p "${STAGE_TAR}/packaging/icons"

install -Dm755 "${STAGE_DEB}/usr/bin/seb-linux" "${STAGE_TAR}/bin/seb-linux"
install -Dm755 "${ROOT_DIR}/install.sh" "${STAGE_TAR}/install.sh"
install -Dm755 "${ROOT_DIR}/uninstall.sh" "${STAGE_TAR}/uninstall.sh"
install -Dm644 "${ROOT_DIR}/README.md" "${STAGE_TAR}/README.md"
install -Dm644 "${ROOT_DIR}/packaging/desktop/seb-linux.desktop" "${STAGE_TAR}/packaging/desktop/seb-linux.desktop"
install -Dm644 "${ROOT_DIR}/packaging/mime/seb-linux.xml" "${STAGE_TAR}/packaging/mime/seb-linux.xml"
install -Dm644 "${ROOT_DIR}/packaging/icons/seb-linux.svg" "${STAGE_TAR}/packaging/icons/seb-linux.svg"

TAR_OUT="${DIST_DIR}/${PKG_NAME}-v${VERSION}-linux-x86_64.tar.gz"
tar -C "${DIST_DIR}/stage-tar" -czf "${TAR_OUT}" "${PKG_NAME}-v${VERSION}-linux-x86_64"

rm -rf "${DIST_DIR}/stage-deb" "${DIST_DIR}/stage-tar"

(
  cd "${DIST_DIR}"
  sha256sum "$(basename "${DEB_OUT}")" "$(basename "${TAR_OUT}")" > SHA256SUMS
)

echo "Paket rilis selesai dibuat di ${DIST_DIR}:"
ls -lh "${DIST_DIR}"
