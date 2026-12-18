<p align="center">
  <img src="ZenshiroDev/resources/assets/logo.png" width="180" height="180" alt="Mirrow logo" style="border-radius: 40px; box-shadow: 0 16px 36px rgba(255, 79, 163, 0.35);">
</p>

<h1 align="center">Mirrow</h1>

<h3 align="center">Your phone, on your PC.</h3>

<p align="center">
  <b>English</b> · <a href="README.vi.md">Tiếng Việt</a> · <a href="https://phanhuynh2606.github.io/mirrow/">Website</a>
</p>

<p align="center">
  <b>iPhone, iPad &amp; Android screen mirroring for Windows</b> — native Rust, hardware-decoded H.264 / H.265, smooth in OBS.<br>
  60 fps on iPhone &amp; iPad, up to 120 fps on Android. Cable or Wi-Fi. No app on Android. Free and open source.
</p>

<p align="center">
  <a href="../../releases/latest"><img src="https://img.shields.io/badge/⬇_Download-Mirrow-FF4FA3?style=for-the-badge" alt="Download Mirrow"></a>
  <a href="https://github.com/zenvyzenshiro/zenlink"><img src="https://img.shields.io/badge/Upstream-ZenLink-1f1f2e?style=for-the-badge&logo=github&logoColor=white" alt="Upstream: ZenLink"></a>
</p>

<p align="center">
  <code>iPhone</code> · <code>iPad</code> · <code>Android</code> · <code>USB</code> · <code>Wi-Fi</code> · <code>AirPlay</code> · <code>scrcpy</code> · <code>OBS</code> · <code>OCR Alt+C</code> · <code>Mouse &amp; keyboard</code> · <code>Synced sound</code>
</p>

<p align="center">
  <a href="https://github.com/phanhuynh2606/mirrow"><img src="https://img.shields.io/badge/Maintainer-phanhuynh2606-FF4FA3?style=flat-square&logo=github" alt="Maintainer: phanhuynh2606"></a>
  <a href="https://github.com/zenvyzenshiro/zenlink"><img src="https://img.shields.io/badge/Based%20on-ZenLink%20(Zenvy%20Zenshiro)-1f1f2e?style=flat-square&logo=github" alt="Based on ZenLink"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-GPL--3.0-green.svg?style=flat-square" alt="License: GPL-3.0"></a>
  <img src="https://img.shields.io/badge/Verified%20OS-Windows%2011%20(Build%2026200%2C%2064--bit)-0078D4.svg?style=flat-square&logo=windows" alt="Verified OS: Windows 11 build 26200">
  <img src="https://img.shields.io/badge/Verified%20Device-iPad%20(11th%20gen%2C%20iOS%2027.0.1)-000000.svg?style=flat-square&logo=apple" alt="Verified device: iPad (11th gen), iOS 27.0.1">
  <a href="../../releases/latest"><img src="https://img.shields.io/github/v/release/phanhuynh2606/mirrow?style=flat-square&color=FF4FA3" alt="Latest release"></a>
  <a href="../../releases"><img src="https://img.shields.io/github/downloads/phanhuynh2606/mirrow/total?style=flat-square&color=FF4FA3&label=Downloads" alt="Total downloads"></a>
  <a href="../../stargazers"><img src="https://img.shields.io/github/stars/phanhuynh2606/mirrow?style=flat-square&color=FF4FA3" alt="GitHub stars"></a>
</p>

> [!NOTE]
> **Mirrow** (`phanhuynh2606/mirrow`) is a customized build based on [**ZenLink**](https://github.com/zenvyzenshiro/zenlink) by **Zenvy Zenshiro** (GPL-3.0), with a phone-first mirroring UI and built-in Vietnamese support. Internal installed binary and script names (`ZenLink.exe` in Program Files, `Start ZenLink.bat`, `%LOCALAPPDATA%\ZenLink-Next`, etc.) are kept compatible with upstream.

> ### 🛡️ Tested & Verified Environment
> - 📱 **Device**: **iPad (11th generation)**, physical device running **iOS 27.0.1**
> - 💻 **PC**: **Windows 11 Pro**, build 26200, 64-bit
> - 🚀 **Measured**: 60 fps on iPhone / iPad and up to 120 fps on Android (tested on real devices); Mirrow Studio cable 52–56 fps at 12–30 Mbps; Mirrow Studio AirPlay 3108×2160 at ~46 fps with ~16 ms picture delay; native sound output ~23 ms (WASAPI)

---

### 🌟 Author, Attribution & Open-Source Lineage
> - **Mirrow Maintainer**: **phanhuynh2606** ([GitHub `@phanhuynh2606`](https://github.com/phanhuynh2606)) — Mirrow rebrand, phone-first UI & tabbed settings, built-in Vietnamese translation, and release/Pages automation.
> - **Original Creator & Lead Developer**: **Zenvy Zenshiro** ([GitHub `@zenvyzenshiro`](https://github.com/zenvyzenshiro) · [Sociabuzz](https://sociabuzz.com/zenvy/tribe)).
>   Designed and built ZenLink: the Apple connection modes with a driver manager and safe rollback, Studio mode (QuickTime capture over libusb0, and an AirPlay screen-mirroring receiver), Wi-Fi for Apple Driver mode without Bonjour, the Android client, hardware-decoded low-latency playback, native WASAPI sound with lip sync and a Wi-Fi jitter buffer, OCR copy, stealth dim, wake & unlock, the system tray, and the Liquid Glass interface.
> - **Original open-source projects it builds on** (all used under their own licenses):
>   - [**pane-iphone-mirror-windows**](https://github.com/teyboxv1/pane-iphone-mirror-windows) by **teyboxv1** (GPL-3.0) — the original Pane project: iPhone mirroring on Windows through CoreDevice.
>   - [**pymobiledevice3**](https://github.com/doronz88/pymobiledevice3) by **Doron Zavelevsky** (GPL-3.0) — RemoteXPC / RSD tunnel, CoreDevice screen stream, lockdown and pairing. Used up to 2.5.11; since 2.5.12 the Rust crate `idevice` does this work inside the app.
>   - [**quicktime_video_hack**](https://github.com/danielpaulus/quicktime_video_hack) by **Daniel Paulus** (MIT) — reference for the QuickTime screen-capture USB protocol used by Mirrow Studio (cable).
>   - [**libusb-win32**](https://sourceforge.net/projects/libusb-win32/) by **Stephan Meyer & Travis Lee Robinson** (driver GPL, library LGPL) — the libusb0 driver bundled in `drivers/libusb-win32` (unmodified, signed binaries; source at the link).
>   - [**libwdi / Zadig**](https://github.com/pbatard/libwdi) by **Pete Batard** (LGPL / GPL) — the driver-package approach followed here; Zadig itself is not bundled.
>   - [**scrcpy**](https://github.com/Genymobile/scrcpy) by **Genymobile & Romain Vimont** (Apache-2.0) — the official scrcpy server (v5.0.1, unmodified) runs on the Android phone; the Android client is native Rust code.
>   - **Android SDK Platform-Tools `adb`** by **Google** (Android Open Source Project, Apache-2.0; `NOTICE.txt` included) — not bundled: Mirrow downloads Google's official, unmodified zip on request (SHA-256 checked), see [ZenshiroDev/docs/THIRD_PARTY.md](ZenshiroDev/docs/THIRD_PARTY.md).
>   - [**UxPlay**](https://github.com/FDH2/UxPlay) by **F. Duncanh** and [**RPiPlay / shairplay**](https://github.com/FD-/RPiPlay) (GPL-3.0) — the AirPlay mirroring protocol reference. The AirPlay receiver is written in Rust; the **playfair** FairPlay code in `native/playfair` is used unmodified (GPL-3.0).

---

## 🚀 Key Features

| Feature | Description |
| :--- | :--- |
| **🤖 Android (v2.5+)** | Android 5.0+ over USB, or Wi-Fi (one click from a USB connection, or Android 11+ wireless debugging: scan a QR code shown by Mirrow, or enter a pairing code). Picture, sound (Android 11+), mouse/keyboard control, clipboard, real device names, per-device settings, video profiles and Smart Encoder Detection (H.264 by default; H.265 only when both phone and Windows decode it, with automatic fallback). Uses Google's official `adb` (downloaded on first use, ~8 MB) and the official scrcpy server (bundled). |
| **🪶 One program, small download (v2.5.12+)** | Everything runs inside one native Rust binary (`Mirrow.exe` / installed as `ZenLink.exe`): Apple Driver, Mirrow Studio, AirPlay, Android and driver settings. No Python helper. Setup is ~9.3 MB. |
| **📱 Device picker** | Lists every connected iPhone / iPad (USB or Wi-Fi, iOS version, status) and previously used devices; Android phones work the same way. Pick a device, then press Start. |
| **🧩 Android apps launcher** | **Apps** in the dock: a searchable grid of the phone's apps. Open one on the phone's screen or, on Android 10+, in its own window. |
| **📂 Drop files on the window** | Android: an `.apk` is installed, other files go to Downloads. iPhone / iPad (Apple Driver): files land in an app with File Sharing (VLC, Documents…). |
| **⬆️ In-app updates** | Settings › Updates checks GitHub (Stable or Beta), verifies SHA-256 and updates in place, keeping your settings. |
| **🔌 Two Apple connection modes** | Choose before connecting: **Apple Driver** (Apple's own driver, full control) or **Mirrow Studio** (for live streaming, like TikTok LIVE Studio). Each works **wired (USB)** or over **Wi-Fi**. "Remember my choice" skips the prompt next time. |
| **📡 Mirrow Studio over Wi-Fi (AirPlay)** | Mirrow acts as an AirPlay receiver: on the iPhone/iPad open **Control Center → Screen Mirroring → MirrowStudio**. No driver, no cable. The device's stream is passed through untouched (HEVC or H.264, up to native resolution). |
| **🎥 Mirrow Studio over the cable** | QuickTime capture over USB in H.264 at the device's full native resolution and high bitrate (measured 2360×1640 on iPad 11th gen, 12–30 Mbps, up to ~56 fps). Picture and sound only. |
| **📶 Apple Driver over Wi-Fi** | Plug the device in once in Apple Driver mode and Mirrow sets up Wi-Fi automatically; afterwards choose **Wi-Fi**. Works even where Windows gets no Bonjour replies. |
| **📊 Live stats** | Measured decode and display FPS next to the device name (toggleable in Settings). |
| **⚡ Native window & Phone-only look (Rust)** | Media Foundation hardware decoding (H.264 / HEVC) into a Direct3D 11 swap chain, one frame per refresh, Liquid Glass UI (Slint). While mirroring, **Phone only while mirroring** is on by default: no window frame — just the phone screen, with floating header & dock bars appearing on top/bottom edge hover (toggleable in Settings › Picture & sound). No WebView2, no Visual C++ runtime needed. |
| **🗂️ Tabbed settings** | Settings are organized into 5 clean tabs (**Appearance**, **Picture & sound**, **Control**, **Connection**, **More**) with OBS setup steps tucked cleanly behind `(i)`. |
| **🎬 OBS & TikTok LIVE Studio ready** | Game Capture of the `[Mirrow.exe]: Mirrow` window stays smooth and survives rotation. |
| **🔊 Synced sound** | Native WASAPI output (~22 ms) with an adaptive buffer and lip sync, so picture and sound arrive together. |
| **🖱️ Touch, keyboard & buttons** | Mouse as touch, PC keyboard typing, scrolling, Home / Recent Apps / Notifications / Control Center or Quick Settings, hardware buttons — follows rotation. |
| **📋 OCR copy & paste** | `Alt+C` copies the text on the device screen to the PC (Windows OCR, stitches scrolled pages). Paste the PC clipboard: `Alt+V` (Apple), `Ctrl+V` (Android). |
| **🌑 Stealth dim, wake & lock** | `Alt+D` dims the device to 0% while the picture stays bright; `Alt+U` wakes and types your passcode (DPAPI-encrypted); `Alt+L` locks. |
| **🛠️ Safe driver manager** | Install / restore drivers only after you confirm, with UAC, a backup and automatic rollback. Never stacks a libusb0 filter on Apple's driver. |
| **📥 Closing, tray & start with Windows** | Closing asks whether to minimize Mirrow to the system tray (session keeps running) or quit, with "Remember my choice". Quitting also stops the `adb` server Mirrow started. Single-instance: opening it again brings the window back. |
| **🌐 Languages as files** | **English**, **Tiếng Việt (Vietnamese)**, **Bahasa Indonesia**, **Simplified Chinese**, and **Japanese** built in, following your Windows language. Anyone can add a language with one `.po` file, no build needed ([how](#-add-a-language)). Liquid Glass Dark by default; Light and System too. |

---

## ⌨️ Keyboard Shortcuts

The same list is in **Settings › Keyboard shortcuts**. Click the picture first so keys go to Mirrow; while the PC keyboard types on the device, plain keys go to the device and Alt / Ctrl shortcuts stay with Mirrow.

| Shortcut | Action | Platform |
| :---: | :--- | :--- |
| **`Alt + M`** | Sound on the PC on / off | both |
| **`F11`** · **`Esc`** · **`Ctrl + ,`** | Full screen · leave full screen · Settings | both |
| **`Alt + H`** | Rotate the view (Auto, 90°, 180°, 270°, 0°) | both |
| **`Alt + ←`** | Back | both |
| **`Alt + C`** · **`Alt + R`** | Copy the text on the screen to the PC (OCR) · clear the copied-text history | both |
| **`Alt + L`** | Lock (Android: power button) | both |
| **`Alt + U`** · **`Alt + D`** · **`Alt + V`** | Wake & unlock (saved passcode) · stealth dim · type the PC clipboard | Apple Driver |
| **`Ctrl + K`** · **`Ctrl + C / X / V / A / Z`** | On-screen keyboard · copy, cut, paste, select all, undo in iOS | Apple Driver |
| **`Ctrl + V`** · **`Ctrl + C / X / A / Z`** | Paste the PC clipboard · copy, cut, select all, undo on the phone | Android |
| **`Alt + N`** · **`Alt + Q`** · **`Alt + S`** | Notifications · Quick Settings · Recent Apps | Android |
| **`Alt + ↑ / ↓`** | Phone volume up / down | Android |

---

## 🧭 First Time Flow (5 Steps)

1. **Install and open Mirrow** (`Setup.exe` is easiest, see Quick Start below). The app follows your Windows language automatically; switch any time in Settings.
2. **Pick your device type** on the welcome screen: **iPhone / iPad** or **Android Smartphone / Tablet**, then press **Continue**.
3. **Prepare the device once:**
   - *iPhone / iPad:* plug in the cable and tap **Trust This Computer**. For touch control (Apple Driver mode, iOS 17+), turn on **Developer Mode** (Settings → Privacy & Security). Without it, use **Mirrow Studio** (picture and sound).
   - *Android:* turn on **USB debugging** (Settings › About phone › tap Build number 7×, then Developer options › USB debugging), plug in the cable and tap **Allow** on the phone. The first time, Mirrow asks to **Install adb** (Google's official tool) and shows a progress bar.
4. **Press "Start mirroring".** The device's screen appears; click and type on it to control it (Apple Driver mode and Android).
5. **Optional:** open Settings (5 tabs: Appearance, Picture & sound, Control, Connection, More) to choose where sound plays (Windows, device or both), toggle **Phone only while mirroring**, switch to Wi-Fi, save a passcode for auto unlock, or check OBS steps behind `(i)`.

Stuck? Every screen explains what is missing (driver, Developer Mode, USB debugging) and how to fix it. Logs: `%LOCALAPPDATA%\ZenLink-Next\logs`.

---

## 📦 Quick Start

### 📋 Requirements

- **Windows 10 (1809+) or Windows 11, 64-bit.** No WebView2 and no Visual C++ runtime needed. Windows "N" editions need Microsoft's free Media Feature Pack (Mirrow tells you and opens the page).
- **Android:** Android 5.0+ with **USB debugging** on (Settings › About phone › tap Build number 7×, then Developer options › USB debugging), a data cable, and **Allow** on the phone. Sound needs Android 11+. Mirrow downloads Google's official `adb` the first time you pick Android (one click, ~8 MB); some phones (e.g. Samsung) need the maker's USB driver, which Windows Update usually installs.
- **iPhone / iPad: Apple Devices** (Microsoft Store) or iTunes, for Apple's USB driver and Apple Mobile Device Service.
- **Apple Driver mode** needs **iOS 17 or newer** with **Developer Mode** on: connect the cable, tap **Trust This Computer**, then **Settings → Privacy & Security → Developer Mode → On** and restart. On iOS 17–26 it runs **Hybrid Control** (see the matrix below).
- **Mirrow Studio** works without Developer Mode (cable or AirPlay). AirPlay needs the PC and the device on the same network; the installer (or the first run of `Start ZenLink.bat`) offers to allow the app through Windows Firewall.

### 📊 iOS Compatibility Matrix

| iOS | Apple Driver mode | Picture | Control (touch, keyboard, buttons) | Tested on a real device |
| :--- | :--- | :--- | :--- | :--- |
| **27 and newer** | **Native Control** | CoreDevice DisplayService (HEVC, cable or Wi-Fi) | CoreDevice HID | ✅ iPad (11th gen), iOS 27.0.1 |
| **17 – 26** | **Hybrid Control** *(Experimental)* | AirPlay to Mirrow (same Wi-Fi) | CoreDevice HID over the Apple driver (cable, or Wi-Fi after setup) | ⚠️ Simulated tests only |
| **16 and older** | Unsupported | Use Mirrow Studio | — | — |
| **Any (Mirrow Studio)** | — | QuickTime capture over libusb0 (cable) or AirPlay (Wi-Fi) | Mirroring only | ✅ Studio cable and AirPlay |

**How Hybrid Control works.** Apple's screen service only sends frames from iOS 27, but older iOS still accepts the stream request, and CoreDevice HID services only deliver touches while such a stream is open. Hybrid opens that stream just to hold the input path open (discarding its frames), shows the picture from AirPlay instead, and maps touches through the device's orientation. Both paths run at once without involving libusb0.

**Not available on any version:** forcing the device to rotate (Mirrow follows the device's orientation instead) and Bluetooth HID control from Windows.

### Option 1A: Installer (Recommended)
1. Download **`Mirrow-vX.Y.Z-Setup.exe`** from [**Releases**](../../releases/latest).
2. Run it and follow the steps.
   Windows 11 Smart App Control blocks it? Use **`Mirrow-vX.Y.Z-Setup-Direct.exe`** instead (~19.6 MB): a self-installing portable executable with no helper program.

### Option 1B: Portable (one `.exe`, no installation)
1. Download **`Mirrow-vX.Y.Z-Portable.exe`** from [**Releases**](../../releases/latest) and put it anywhere.
2. Double-click it. Nothing is installed; settings and logs are kept in `%LOCALAPPDATA%\ZenLink-Next`.

### Option 2: Manual (source code, no git)
Download **`Mirrow-vX.Y.Z-Manual.zip`** from [**Releases**](../../releases/latest), extract it and run **`Start ZenLink.bat`**.

### Option 3: Run from Source
```powershell
git clone https://github.com/phanhuynh2606/mirrow.git
cd mirrow
.\"Start ZenLink.bat"
```
The first run builds `Mirrow.exe` (needs Rust via `rustup`), then offers Apple Devices (for Apple Driver mode) and the firewall permission for AirPlay. **`ZenshiroDev\tooling\windows\scripts\run.bat`** starts the app with a visible console log. Settings of a source checkout are kept in `data\` (ignored by git).

Tests: `cargo test --workspace` (no device needed; `ZenshiroDev\tooling\dev\airplay_sim.py` simulates an iPhone mirroring over AirPlay).

To build the release files yourself: `powershell -ExecutionPolicy Bypass -File .\build_portable_release.ps1` (requires Rust and Inno Setup 6 for the installer). Everything it builds goes to `out\`.

### Repository Layout

| Folder | What it holds |
|---|---|
| `apps/desktop/` | `Mirrow.exe`: the Rust + Slint app (crate `zenlink-app`): window, Apple modes, Mirrow Studio, AirPlay, drivers. |
| `ZenshiroDev/crates/` | Shared Rust libraries: `zenlink-core` (in-process API, updates), `zenlink-apple` (Apple Driver, USB Direct), `zenlink-airplay`, `zenlink-video` (decode + D3D11), `zenlink-audio`, `zenlink-android` (ADB, scrcpy client). |
| `ZenshiroDev/resources/` | `assets/` (icons, logos), `lang/` (built-in `.po` translations & `zenlink.pot`), `third_party/` (pinned scrcpy server), `windows/drivers` (libusb-win32), `windows/native` (playfair, zlaac: sources and DLLs). |
| `ZenshiroDev/tooling/` | `windows/packaging` (installer, MSIX), `windows/tools` (PowerShell helpers), `windows/scripts` (console run, desktop shortcut), `dev/` (window build helper, AirPlay simulator, fixture generator). |
| `ZenshiroDev/docs/` | Technical notes: Android, Rust, size audit, third-party notices, release notes. |
| `docs/` | The website ([GitHub Pages](https://phanhuynh2606.github.io/mirrow/)). |

`Cargo.toml` at the root is the Rust workspace. The root also holds the three entry scripts: `Start ZenLink.bat`, `Uninstall-ZenLink.bat` and `build_portable_release.ps1`.

Dev outputs go to ignored folders in the checkout: `target/` (Rust), `data/` (settings of a source run) and `out/` (release build). To keep them outside, put a `Start ZenLink.local.bat` next to `Start ZenLink.bat` or in its parent folder that sets `CARGO_TARGET_DIR`, `ZENLINK_DATA_DIR` and `ZENLINK_OUT_DIR`.

---

## 🌐 Add a Language

Each language is one text file (`<code>.po`, for example `ja.po`). No programming and no build are needed.

**With the installer or Portable (easiest):**
1. Get the template `zenlink.pot`: in the install folder (`C:\Program Files\ZenLink\lang\`), or [download it](https://raw.githubusercontent.com/phanhuynh2606/mirrow/main/ZenshiroDev/resources/lang/zenlink.pot) (right-click → Save link as).
2. Open it in [Poedit](https://poedit.net/) (free): **File → New from POT/PO file…**, pick your language, save as `<code>.po`.
3. Put your language's own name in the header: `"Language-Name: Tiếng Việt\n"`.
4. Translate each text. Keep `{placeholders}` such as `{device}` exactly, and keep names (Mirrow, AirPlay, iPhone, USB, Wi-Fi…) intact. An empty translation falls back to English.
5. Put the file in `%LOCALAPPDATA%\ZenLink-Next\lang\` (create the `lang` folder; it survives updates), restart Mirrow, and pick the language in **Settings → Language**.
6. Share it: open an issue and attach the file, or send a pull request.

**From the repository (source):** add `ZenshiroDev/resources/lang/<code>.po` (copied from `zenlink.pot`), test it as in step 5 or with `Start ZenLink.bat`, and open a pull request. To build it into the binary, also add it to `BUILT_IN` in `apps/desktop/src/i18n.rs`. After changing texts in the code, `python ZenshiroDev/tooling/dev/extract_texts.py` updates the template and every `.po` file.

Full guide, including right-to-left languages: [`ZenshiroDev/resources/lang/README.md`](ZenshiroDev/resources/lang/README.md).

---

## 🔌 Connection Modes

Five ways to connect. Pick one on the home screen and switch any time in **Settings → Connection & Drivers**.

| Mode | Driver / tool | Video | Control | Good to know |
| :--- | :--- | :--- | :--- | :--- |
| **Apple Driver** (Standard) · wired or Wi-Fi | Apple's own driver, nothing to install | HEVC, about 4–6 Mbps (device limit) | Touch, keyboard, gestures, buttons | iOS 17+ with Developer Mode. Wi-Fi sets itself up once over the cable. Apple apps (iTunes, Apple Devices) keep working. |
| **Mirrow Studio · Wired** (USB) | libusb0 as the device's driver, installed after you confirm | H.264 at native resolution, 12–30 Mbps, up to ~56 fps | Picture and sound only | No Developer Mode needed. Apple apps can't see the device until you restore Apple's driver. |
| **Mirrow Studio · Wi-Fi** (AirPlay) | None | The device's own H.264 / HEVC, up to native resolution | Picture and sound only | No Developer Mode needed. On the device: Control Center → Screen Mirroring → MirrowStudio, on the same network as the PC. |
| **Android · Wired** (USB) | Google's `adb`, downloaded once | H.264, or H.265 when both sides support it; up to 120 fps | Mouse, keyboard, clipboard, buttons | Android 5.0+ with USB debugging. Sound on Android 11+. Nothing is installed on the phone. |
| **Android · Wi-Fi** | Google's `adb` | Same as wired | Same as wired | One click from a USB connection, or Android 11+ wireless debugging (QR code or pairing code). |

Changing the Apple driver asks for administrator permission, saves a backup and rolls back on failure; unplug and reconnect the cable afterwards.

---

## 🛠️ Under the Hood

```
iPhone / iPad ─ Apple Driver (RemoteXPC / RSD tunnel) ─┐
              ─ Studio: QuickTime over libusb0, AirPlay ┤
                                                        │
Android ─ adb (Google) + scrcpy server ─────────────────┼─ Mirrow (Rust)
                                                        │   • Slint UI, Liquid Glass
                                                        │   • Media Foundation decode → Direct3D 11
                                                        │   • WASAPI sound, OBS-friendly frame pacing
```

1. **Mirrow (Rust)**: one process for the window, settings, hardware decoding, rendering, Android client (ADB host protocol + scrcpy protocol) and sound.
2. **Apple**: `idevice` for Apple Driver mode (CoreDevice tunnel and DisplayService stream), the QuickTime USB protocol (libusb0) for Mirrow Studio over the cable, and an AirPlay receiver for Studio over Wi-Fi.
3. **Android**: pushes the official scrcpy server (v5.0.1) to the phone and reads its video, audio and control sockets through `adb`. Nothing is installed on the phone; the server is removed when the session ends.
4. **Local only**: video, sound, OCR and keystrokes never leave your PC. No telemetry.

---

## 🔒 Privacy & Clean Uninstall

- The passcode for `Alt+U` is encrypted with Windows DPAPI for your account only; remove it any time in Settings.
- **Installer version**: uninstall from **Windows Settings → Apps**.
- **Portable exe**: delete the `.exe` and the `%LOCALAPPDATA%\ZenLink-Next` folder.
- **Source**: run **`Uninstall-ZenLink.bat`** — it closes the app, deletes its settings, passcode and logs, removes the shortcuts and can delete the folder.
- If you used Mirrow Studio over the cable, press **Restore Apple driver** in Settings first so Apple apps see the device again.

---

## 💖 Support Upstream Author (Zenvy Zenshiro)

Mirrow is built on **ZenLink**. If this tool helps your streaming, work, or gaming on Windows, you can support the original ZenLink creator via **Sociabuzz**:

<p align="left">
  <a href="https://sociabuzz.com/zenvy/tribe" target="_blank">
    <img src="https://img.shields.io/badge/♥_Dukung_Zenvy_Zenshiro_di_Sociabuzz-sociabuzz.com%2Fzenvy%2Ftribe-FF4FA3?style=for-the-badge&logoColor=white" alt="Support Zenvy Zenshiro on Sociabuzz">
  </a>
</p>

* 🔗 **Sociabuzz:** [**https://sociabuzz.com/zenvy/tribe**](https://sociabuzz.com/zenvy/tribe)

---

## 📄 License & Credits

- **Mirrow Maintainer**: [**phanhuynh2606**](https://github.com/phanhuynh2606) (customized build based on [ZenLink](https://github.com/zenvyzenshiro/zenlink)).
- **Original Creator & Lead Developer**: [**Zenvy Zenshiro**](https://github.com/zenvyzenshiro).
- **License**: Mirrow / ZenLink — Copyright © 2026 Zenvy Zenshiro — is free software under the GNU General Public License v3.0 or later ([GPL-3.0](LICENSE)). It comes with ABSOLUTELY NO WARRANTY.
- **Built on**: [pane-iphone-mirror-windows](https://github.com/teyboxv1/pane-iphone-mirror-windows) (teyboxv1, GPL-3.0) · [pymobiledevice3](https://github.com/doronz88/pymobiledevice3) (Doron Zavelevsky, GPL-3.0) · [quicktime_video_hack](https://github.com/danielpaulus/quicktime_video_hack) (Daniel Paulus, MIT) · [libusb-win32](https://sourceforge.net/projects/libusb-win32/) (GPL / LGPL) · [libwdi](https://github.com/pbatard/libwdi) (Pete Batard) · [UxPlay](https://github.com/FDH2/UxPlay) / playfair (GPL-3.0) · [scrcpy](https://github.com/Genymobile/scrcpy) server (Genymobile, Apache-2.0) · Android platform-tools `adb` (Google, AOSP Apache-2.0).
- **Libraries**: [Slint](https://github.com/slint-ui/slint) (GPL-3.0 option) · [idevice](https://github.com/jkcoxson/idevice) (MIT) · [tokio](https://github.com/tokio-rs/tokio) (MIT) · [mdns-sd](https://github.com/keepsimple1/mdns-sd) (Apache-2.0 / MIT) · [RustCrypto](https://github.com/RustCrypto) and [dalek](https://github.com/dalek-cryptography) (Apache-2.0 / MIT / BSD-3) · [plist](https://github.com/ebarnard/rust-plist) (MIT) · [windows-rs](https://github.com/microsoft/windows-rs) (Apache-2.0 / MIT).
- Android is a trademark of Google LLC. iPhone, iPad and iOS are trademarks of Apple Inc. AirPlay is a trademark of Apple Inc. Mirrow is not affiliated with Apple, Google or TikTok.
