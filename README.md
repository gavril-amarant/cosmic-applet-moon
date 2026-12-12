# Moon Phase (for Linux COSMIC Desktop & Windows)

A lightweight, 100% offline widget/applet for **Windows** and Linux ([COSMIC Desktop Environment](https://system76.com/cosmic)) that displays the current lunar phase, illumination, upcoming moon events, and local moon/sun rise and set times. I built this for myself since there was nothing out there free and simple to use. Enjoy.

<p align="center">
  <img src="assets/screenshots/moon_icon.png" alt="Moon Phase in the top panel" width="620">
</p>

<p align="center">
  <img src="assets/screenshots/moon_info.png" alt="Moon Phase popup info" width="620">
</p>

<p align="center">
  <img src="assets/screenshots/notification.png" alt="Moon Phase notification" width="620">
</p>

## Contents

- [Contents](#contents)
- [Features](#features)
- [Windows Installation](#windows-installation)
  - [Step 1 - Download \& Run the Widget](#step-1---download--run-the-widget)
  - [Step 2 - Pin the Moon Icon to Your Taskbar](#step-2---pin-the-moon-icon-to-your-taskbar)
- [Linux Installation for COSMIC Desktop](#linux-installation-for-cosmic-desktop)
  - [Step 1 - Install the Applet](#step-1---install-the-applet)
  - [Step 2 - Show the Applet in Your Panel or Dock](#step-2---show-the-applet-in-your-panel-or-dock)
- [Uninstalling](#uninstalling)
  - [Windows:](#windows)
  - [Pop!\_OS / Ubuntu / Debian (`.deb`):](#pop_os--ubuntu--debian-deb)
  - [Fedora / Arch / Pop!\_OS / Ubuntu / Debian (`just install`):](#fedora--arch--pop_os--ubuntu--debian-just-install)
- [Building from Source](#building-from-source)
  - [Dependencies](#dependencies)
  - [Build \& Install](#build--install)
    - [Option 1 - Install on any Linux distro](#option-1---install-on-any-linux-distro)
    - [Option 2 - Build \& install `.deb` for Debian / Ubuntu / Pop!\_OS](#option-2---build--install-deb-for-debian--ubuntu--pop_os)
    - [Option 3 - Build the Windows `.exe`](#option-3---build-the-windows-exe)

## Features

- **Live System Tray / Panel Icon:** Displays the real-time moon phase directly in your Windows system tray or COSMIC panel/dock.
- **Desktop Notifications:** Reminds you before Full and New moons using native system notifications, configurable from `1 hour` up to `14 days` in advance.
- **Moon Phase & Illumination:** Shows current phase name, illumination percentage, lunar age, and countdown to the next Full Moon or New Moon.
- **Today & Tomorrow Horizon Times:** Calculates local moonrise, moonset, sunrise, and sunset times for both today and tomorrow.
- **Intuitive Distance Metrics:** Displays Earth–Moon and Earth–Sun distances in kilometers as well as how many Moons, Earths, or Suns fit in the gap between them.
- **Automatic or Manual Location:** Automatically detects your OS timezone and coordinates from bundled IANA timezone data (`zone1970.tab` & `iso3166.tab`), or lets you search and select any city worldwide in its own local timezone.

## Windows Installation

### Step 1 - Download & Run the Widget
1. Download **[moon-phase-windows-x86_64.exe](https://github.com/gavril-amarant/cosmic-applet-moon/releases/latest/download/moon-phase-windows-x86_64.exe)**.
2. Move `moon-phase-windows-x86_64.exe` to a permanent folder (such as `Documents` or `Programs`) so it isn't accidentally deleted when clearing `Downloads`.
3. Double-click **moon-phase-windows-x86_64.exe** to start it (no installation wizard required—autostart with Windows is enabled automatically on first run and can be toggled inside the popup).

### Step 2 - Pin the Moon Icon to Your Taskbar
- Windows 11 places new system tray icons inside the overflow menu (`^`) next to the clock by default.
- Click **`^`** in the bottom-right corner of your taskbar and **drag the moon icon onto the taskbar** so the live moon phase stays visible at all times.
- **Left-click** the moon icon to open the info popup, or **right-click** it to open the menu or quit.

## Linux Installation for COSMIC Desktop

### Step 1 - Install the Applet
- **Pop!_OS / Ubuntu / Debian:**
  - Download **[cosmic-applet-moon_amd64.deb](https://github.com/gavril-amarant/cosmic-applet-moon/releases/latest/download/cosmic-applet-moon_amd64.deb)**.
  - Double-click the downloaded file and click **Install**, or run in terminal:
    ```bash
    sudo apt install --reinstall ~/Downloads/cosmic-applet-moon_amd64.deb
    ```
- **Fedora:**
  ```bash
  sudo dnf install just
  git clone --depth 1 https://github.com/gavril-amarant/cosmic-applet-moon.git /tmp/cosmic-applet-moon
  cd /tmp/cosmic-applet-moon
  just install
  rm -rf /tmp/cosmic-applet-moon
  ```
- **Arch Linux:**
  ```bash
  sudo pacman -S just
  git clone --depth 1 https://github.com/gavril-amarant/cosmic-applet-moon.git /tmp/cosmic-applet-moon
  cd /tmp/cosmic-applet-moon
  just install
  rm -rf /tmp/cosmic-applet-moon
  ```

### Step 2 - Show the Applet in Your Panel or Dock
1. Open **COSMIC Settings** → **Desktop** → **Panel** (or **Dock**).
<p align="center">
  <img src="assets/screenshots/settings1.png" alt="COSMIC Settings Panel" width="620">
</p>

2. Scroll down and click **Configure panel applets** (or **Add applet**).
<p align="center">
  <img src="assets/screenshots/settings2.png" alt="Configure panel applets" width="620">
</p>
<p align="center">
  <img src="assets/screenshots/settings3.png" alt="Add applet" width="620">
</p>

3. Select **Moon Phase** from the list and place it in your preferred panel section (Left, Center, or Right).
<p align="center">
  <img src="assets/screenshots/settings4.png" alt="Select Moon Phase" width="620">
</p>
<p align="center">
  <img src="assets/screenshots/settings5.png" alt="Installation done" width="620">
</p>

## Uninstalling

### Windows:
  1. Right-click the moon icon in the system tray and click **Quit**.
  3. Delete `moon-phase-windows-x86_64.exe` (and optionally `%APPDATA%\io.github.gavril_amarant.cosmic-ext-applet-moon`).

### Pop!_OS / Ubuntu / Debian (`.deb`):
  ```bash
  sudo apt remove -y cosmic-applet-moon
  ```

### Fedora / Arch / Pop!_OS / Ubuntu / Debian (`just install`):
  ```bash
  rm -f ~/.local/bin/cosmic-applet-moon
  rm -f ~/.local/share/applications/io.github.gavril_amarant.cosmic-ext-applet-moon.desktop
  rm -f ~/.local/share/icons/hicolor/128x128/apps/io.github.gavril_amarant.cosmic-ext-applet-moon.png
  gtk-update-icon-cache -f -t ~/.local/share/icons/hicolor 2>/dev/null || true
  ```
  *Note: If the applet is running, it will remain visible until you restart/relogin or remove it manually from COSMIC Settings.*

---

# For Developers

## Building from Source

### Dependencies

- **Pop!_OS / Ubuntu / Debian:**
  ```bash
  sudo apt install cargo rustc just libxkbcommon-dev libwayland-dev pkg-config
  ```
- **Fedora:**
  ```bash
  sudo dnf install cargo rust just libxkbcommon-devel wayland-devel pkgconf-pkg-config
  ```
- **Arch Linux:**
  ```bash
  sudo pacman -S rust just libxkbcommon wayland pkgconf
  ```

### Build & Install

```bash
git clone https://github.com/gavril-amarant/cosmic-applet-moon.git
cd cosmic-applet-moon
```

#### Option 1 - Install on any Linux distro
```bash
just install
```

#### Option 2 - Build & install `.deb` for Debian / Ubuntu / Pop!_OS
```bash
cargo install cargo-deb
cargo deb -p cosmic-applet-moon
sudo apt install --reinstall ./target/debian/cosmic-applet-moon_*_amd64.deb
```

#### Option 3 - Build the Windows `.exe`
- **Native on Windows:**
  ```powershell
  cargo build --release -p moon-windows
  ```
- **Cross-compile from Linux (Ubuntu/Debian):**
  ```bash
  rustup target add x86_64-pc-windows-gnu
  sudo apt install -y mingw-w64
  just build-windows
  ```
