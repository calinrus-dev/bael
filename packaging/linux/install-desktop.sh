#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/../.." && pwd)"

BIN_DIR="${HOME}/.local/bin"
APP_DIR="${HOME}/.local/share/applications"
ICON_DIR="${HOME}/.local/share/icons/hicolor/scalable/apps"

BUILD_MODE="${BAEL_BUILD_MODE:-release}"
CARGO_FLAG=""
PROFILE_DIR="debug"
if [[ "${BUILD_MODE}" == "release" ]]; then
  CARGO_FLAG="--release"
  PROFILE_DIR="release"
fi

echo "==> Installing Bael CLI and Desktop app (${BUILD_MODE})..."
mkdir -p "${BIN_DIR}" "${APP_DIR}" "${ICON_DIR}"

CLI_BIN="${REPO_ROOT}/target/${PROFILE_DIR}/bael"
if [[ ! -x "${CLI_BIN}" ]]; then
  echo "==> Building bael CLI..."
  (cd "${REPO_ROOT}" && cargo build -p bael-cli ${CARGO_FLAG})
fi
install -m 0755 "${CLI_BIN}" "${BIN_DIR}/bael"
echo "    Installed CLI -> ${BIN_DIR}/bael"

DESKTOP_BIN="${REPO_ROOT}/apps/bael-desktop/src-tauri/target/${PROFILE_DIR}/bael-desktop"
if [[ ! -x "${DESKTOP_BIN}" ]]; then
  echo "==> Building bael-desktop frontend & Tauri binary..."
  (cd "${REPO_ROOT}/apps/bael-desktop" && pnpm install --frozen-lockfile && pnpm build)
  (cd "${REPO_ROOT}/apps/bael-desktop/src-tauri" && cargo build ${CARGO_FLAG})
fi
install -m 0755 "${DESKTOP_BIN}" "${BIN_DIR}/bael-desktop"
echo "    Installed Desktop -> ${BIN_DIR}/bael-desktop"

install -m 0644 "${SCRIPT_DIR}/bael.svg" "${ICON_DIR}/bael.svg"
sed "s|^Exec=bael-desktop$|Exec=${BIN_DIR}/bael-desktop|" \
  "${SCRIPT_DIR}/bael.desktop" > "${APP_DIR}/bael.desktop"
chmod 0644 "${APP_DIR}/bael.desktop"

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "${APP_DIR}" >/dev/null 2>&1 || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -f -t "${HOME}/.local/share/icons/hicolor" >/dev/null 2>&1 || true
fi

echo "==> Done! Launch Bael from your application menu or run: bael-desktop"
