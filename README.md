# HustDesk

A minimal, lightweight Linux desktop client built with **Rust** and **Tauri 2** (`webkit2gtk-4.1`) for accessing the official Zalo Web session on Ubuntu.

> **Disclaimer:** HustDesk is an independent open-source project and is not affiliated with, endorsed by, or sponsored by VNG Corporation or Zalo.

## Features

- Opens `https://chat.zalo.me` directly in a standalone desktop window with minimal RAM/CPU overhead.
- Persistent WebView profile stored under `app_data_dir/profile` so QR logins remain intact across restarts.
- HTTPS domain allowlist enforced in `on_navigation` (including `about:blank` and official Zalo auth/CDN domains).
- Zero Tauri IPC permissions exposed to external web content via least-privilege `capabilities/default.json`.
- Custom HustDesk squircle icon set (`32x32`, `128x128`, `128x128@2x`, `512x512`) explicitly bound to the main window.
- Preconfigured Linux packaging for `.deb` and `.AppImage`.

## Ubuntu Prerequisites (22.04 / 24.04)

    sudo apt update && sudo apt install -y \
      libwebkit2gtk-4.1-dev build-essential curl wget file \
      libxdo-dev libssl-dev libayatana-appindicator3-dev \
      librsvg2-dev pkg-config

## Download, Build & Install

    git clone https://github.com/Daiphuc17408/hustdesk.git
    cd hustdesk
    npm install
    npm run tauri build
    sudo dpkg -i src-tauri/target/release/bundle/deb/*.deb

If you download a prebuilt `.deb` from GitHub Releases, install it directly with:

    sudo dpkg -i HustDesk_*.deb
