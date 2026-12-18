<p align="center">
  <img src="ZenshiroDev/resources/assets/logo.png" width="180" height="180" alt="Mirrow logo" style="border-radius: 40px; box-shadow: 0 16px 36px rgba(255, 79, 163, 0.35);">
</p>

<h1 align="center">Mirrow</h1>

<h3 align="center">Điện thoại của bạn, ngay trên màn hình PC.</h3>

<p align="center">
  <a href="README.md">English</a> · <b>Tiếng Việt</b> · <a href="https://phanhuynh2606.github.io/mirrow/">Website</a>
</p>

<p align="center">
  <b>Phản chiếu &amp; điều khiển iPhone, iPad và Android trên Windows</b> — viết bằng Rust thuần, giải mã phần cứng H.264 / H.265, mượt mà trong OBS.<br>
  60 fps trên iPhone &amp; iPad, lên tới 120 fps trên Android. Hỗ trợ cả USB lẫn Wi-Fi. Không cần cài app trên Android. Miễn phí &amp; mã nguồn mở.
</p>

<p align="center">
  <a href="../../releases/latest"><img src="https://img.shields.io/badge/⬇_Tải_xuống-Mirrow-FF4FA3?style=for-the-badge" alt="Tải Mirrow"></a>
  <a href="https://github.com/zenvyzenshiro/zenlink"><img src="https://img.shields.io/badge/Upstream-ZenLink-1f1f2e?style=for-the-badge&logo=github&logoColor=white" alt="Upstream: ZenLink"></a>
</p>

<p align="center">
  <code>iPhone</code> · <code>iPad</code> · <code>Android</code> · <code>USB</code> · <code>Wi-Fi</code> · <code>AirPlay</code> · <code>scrcpy</code> · <code>OBS</code> · <code>OCR Alt+C</code> · <code>Chuột &amp; bàn phím</code> · <code>Âm thanh đồng bộ</code>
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
> **Mirrow** (`phanhuynh2606/mirrow`) là bản dựng tùy biến dựa trên [**ZenLink**](https://github.com/zenvyzenshiro/zenlink) của **Zenvy Zenshiro** (GPL-3.0), với giao diện tối giản tập trung vào màn hình điện thoại và tích hợp sẵn tiếng Việt. Tên file thực thi nội bộ khi cài vào máy và các script (`ZenLink.exe` trong Program Files, `Start ZenLink.bat`, `%LOCALAPPDATA%\ZenLink-Next`, v.v.) vẫn giữ để tương thích với upstream.

> ### 🛡️ Môi trường đã kiểm thử thực tế
> - 📱 **Thiết bị**: **iPad (thế hệ 11)**, máy thật chạy **iOS 27.0.1**
> - 💻 **PC**: **Windows 11 Pro**, build 26200, 64-bit
> - 🚀 **Đo thực tế**: 60 fps trên iPhone / iPad và lên tới 120 fps trên Android; Mirrow Studio qua cáp 52–56 fps ở 12–30 Mbps; Mirrow Studio qua AirPlay 3108×2160 ~46 fps với độ trễ hình ~16 ms; âm thanh WASAPI ~23 ms

---

### 🌟 Tác giả & Nguồn mã mở nền tảng
> - **Mirrow Maintainer**: **phanhuynh2606** ([GitHub `@phanhuynh2606`](https://github.com/phanhuynh2606)) — rebrand Mirrow, thiết kế lại giao diện tập trung màn hình điện thoại & cài đặt dạng tab, bổ sung bản dịch tiếng Việt tích hợp sẵn, và tự động hóa build Release / GitHub Pages.
> - **Tác giả gốc & Người phát triển chính**: **Zenvy Zenshiro** ([GitHub `@zenvyzenshiro`](https://github.com/zenvyzenshiro) · [Sociabuzz](https://sociabuzz.com/zenvy/tribe)).
>   Người thiết kế và xây dựng ZenLink: các chế độ kết nối Apple kèm trình quản lý driver và khôi phục an toàn, chế độ Studio (QuickTime capture qua libusb0 và AirPlay receiver), Wi-Fi cho Apple Driver không cần Bonjour, client Android, giải mã phần cứng độ trễ thấp, âm thanh WASAPI đồng bộ hình-tiếng, OCR copy, làm mờ màn hình máy (`Alt+D`), đánh thức & mở khóa (`Alt+U`), khay hệ thống và giao diện Liquid Glass.
> - **Các dự án mã nguồn mở nền tảng** (đều sử dụng theo đúng giấy phép riêng):
>   - [**pane-iphone-mirror-windows**](https://github.com/teyboxv1/pane-iphone-mirror-windows) của **teyboxv1** (GPL-3.0) — dự án Pane gốc: phản chiếu iPhone lên Windows qua CoreDevice.
>   - [**pymobiledevice3**](https://github.com/doronz88/pymobiledevice3) của **Doron Zavelevsky** (GPL-3.0) — tham chiếu RemoteXPC / RSD tunnel, CoreDevice screen stream, lockdown và pairing (từ 2.5.12 được thay bằng crate Rust `idevice`).
>   - [**quicktime_video_hack**](https://github.com/danielpaulus/quicktime_video_hack) của **Daniel Paulus** (MIT) — tham chiếu giao thức QuickTime qua USB dùng cho Mirrow Studio (cáp).
>   - [**libusb-win32**](https://sourceforge.net/projects/libusb-win32/) của **Stephan Meyer & Travis Lee Robinson** (driver GPL, thư viện LGPL) — driver libusb0 đóng gói trong `drivers/libusb-win32`.
>   - [**libwdi / Zadig**](https://github.com/pbatard/libwdi) của **Pete Batard** (LGPL / GPL) — phương pháp đóng gói driver.
>   - [**scrcpy**](https://github.com/Genymobile/scrcpy) của **Genymobile & Romain Vimont** (Apache-2.0) — chạy server scrcpy chính thức (v5.0.1) trên Android; client Android được viết bằng Rust.
>   - **Android SDK Platform-Tools `adb`** của **Google** (AOSP, Apache-2.0) — không đóng gói sẵn; ứng dụng tự tải bản zip chính thức từ Google khi cần (kiểm tra SHA-256), xem [ZenshiroDev/docs/THIRD_PARTY.md](ZenshiroDev/docs/THIRD_PARTY.md).
>   - [**UxPlay**](https://github.com/FDH2/UxPlay) của **F. Duncanh** và [**RPiPlay / shairplay**](https://github.com/FD-/RPiPlay) (GPL-3.0) — tham chiếu giao thức AirPlay mirroring; mã **playfair** trong `native/playfair` dùng nguyên bản (GPL-3.0).

---

## 🚀 Tính năng chính

| Tính năng | Mô tả |
| :--- | :--- |
| **🤖 Hỗ trợ Android (v2.5+)** | Android 5.0+ qua USB hoặc Wi-Fi (1 chạm từ kết nối USB, hoặc ghép nối Android 11+ bằng mã QR / mã 6 số). Truyền hình ảnh, âm thanh (Android 11+), điều khiển chuột/bàn phím, clipboard, tự chọn H.264/H.265 thông minh. Dùng `adb` chính thức của Google (tự tải lần đầu ~8 MB) và scrcpy server chính thức. |
| **🪶 Một file duy nhất, gọn nhẹ** | Mọi thứ chạy trong một file Rust duy nhất (`Mirrow.exe` / bản cài là `ZenLink.exe`): Apple Driver, Mirrow Studio, AirPlay, Android và quản lý driver. Không cần Python. Bản cài đặt chỉ ~9.3 MB. |
| **📱 Danh sách thiết bị trực quan** | Liệt kê tất cả iPhone / iPad và Android đang cắm USB hoặc dùng gần đây (kèm phiên bản iOS, trạng thái). Chọn máy rồi bấm **Bắt đầu**. |
| **🧩 Trình mở app Android** | Nút **Ứng dụng** trên thanh điều khiển: tìm kiếm và mở ứng dụng trên màn hình điện thoại hoặc tách thành cửa sổ riêng (Android 10+). |
| **📂 Kéo thả file vào cửa sổ** | Android: file `.apk` tự động cài đặt, các file khác chép vào thư mục Download. iPhone / iPad (Apple Driver): gửi vào app có File Sharing (VLC, Documents…). |
| **⬆️ Cập nhật ngay trong app** | Mục Cài đặt › Cập nhật kiểm tra bản mới trên GitHub (Stable hoặc Beta), kiểm tra SHA-256 và cập nhật giữ nguyên thiết lập. |
| **🔌 Hai chế độ kết nối Apple** | **Apple Driver** (dùng driver Apple, điều khiển toàn phần) hoặc **Mirrow Studio** (chuyên livestream, tương tự TikTok LIVE Studio). Cả hai đều chạy qua **USB** hoặc **Wi-Fi**. |
| **📡 Mirrow Studio qua Wi-Fi (AirPlay)** | Mirrow hoạt động như bộ nhận AirPlay: trên iPhone/iPad mở **Trung tâm điều khiển → Phản chiếu màn hình → MirrowStudio**. Không cần driver, không cần cáp, giữ nguyên chất lượng gốc (HEVC / H.264). |
| **🎥 Mirrow Studio qua cáp USB** | Thu hình QuickTime qua USB bằng H.264 ở độ phân giải gốc với bitrate cao (12–30 Mbps, tới ~56 fps). Chỉ truyền hình và tiếng. |
| **📶 Apple Driver qua Wi-Fi** | Cắm cáp 1 lần ở chế độ Apple Driver để Mirrow tự cấu hình Wi-Fi; các lần sau chỉ cần chọn **Wi-Fi**, hoạt động kể cả khi mạng chặn Bonjour. |
| **📊 Thống kê trực tiếp** | Hiển thị FPS giải mã/hiển thị ngay cạnh tên thiết bị (bật/tắt trong Cài đặt). |
| **⚡ Cửa sổ Rust thuần & Chế độ chỉ màn hình điện thoại** | Giải mã phần cứng Media Foundation (H.264 / HEVC) lên Direct3D 11 swap chain, giao diện Liquid Glass (Slint). Mặc định bật **Chỉ hiện điện thoại khi phản chiếu** (*Phone only while mirroring*): ẩn toàn bộ khung cửa sổ, thanh header pill và thanh dock chỉ nổi lên khi rê chuột vào mép trên/dưới (tắt/bật lại trong Cài đặt › Hình ảnh & âm thanh). Không cần WebView2 hay Visual C++ Runtime. |
| **🗂️ Cài đặt chia tab gọn gàng** | Cài đặt được chia thành 5 tab (**Giao diện**, **Hình ảnh & âm thanh**, **Điều khiển**, **Kết nối**, **Khác**), hướng dẫn OBS đặt gọn sau nút `(i)`. |
| **🎬 Tối ưu cho OBS & TikTok LIVE Studio** | Game Capture cửa sổ `[Mirrow.exe]: Mirrow` giữ khung hình ổn định và tự xoay theo màn hình điện thoại. |
| **🔊 Âm thanh đồng bộ** | Xuất âm thanh qua WASAPI (~22 ms) với bộ đệm thích ứng, khớp hình và tiếng. |
| **🖱️ Cảm ứng, bàn phím & phím cứng** | Chuột thay cảm ứng, gõ bàn phím PC, cuộn, Home / Đa nhiệm / Thông báo / Trung tâm điều khiển, phím âm lượng — tự xoay theo hướng màn hình. |
| **📋 Sao chép chữ bằng OCR & Dán** | `Alt+C` quét chữ trên màn hình điện thoại chép sang PC (Windows OCR). Dán clipboard PC sang máy: `Alt+V` (Apple), `Ctrl+V` (Android). |
| **🌑 Làm mờ máy, mở khóa & khóa máy** | `Alt+D` giảm sáng màn hình điện thoại về 0% nhưng hình trên PC vẫn sáng rõ; `Alt+U` tự đánh thức & nhập mật khẩu (mã hóa bằng Windows DPAPI); `Alt+L` khóa màn hình. |
| **🛠️ Quản lý driver an toàn** | Cài đặt / khôi phục driver chỉ khi bạn xác nhận, có backup và tự rollback nếu lỗi. |
| **📥 Thu gọn khay hệ thống & khởi động cùng Windows** | Có thể thu nhỏ xuống khay hệ thống để giữ kết nối ngầm; tự dọn `adb` khi thoát hoàn toàn; chỉ chạy một phiên bản mỗi lần. |
| **🌐 Đa ngôn ngữ** | Tích hợp sẵn **Tiếng Việt**, **English**, **Bahasa Indonesia**, **Tiếng Trung giản thể**, **Tiếng Nhật**, tự nhận theo ngôn ngữ Windows. Có thể thêm ngôn ngữ mới chỉ bằng 1 file `.po` ([hướng dẫn](#-thêm-ngôn-ngữ)). |

---

## ⌨️ Phím tắt

Danh sách tương tự có sẵn trong **Cài đặt › Phím tắt**. Nhấn chuột vào hình ảnh điện thoại để bắt đầu điều khiển; các phím gõ bình thường đi tới điện thoại, còn phím tắt `Alt` / `Ctrl` do Mirrow xử lý.

| Phím tắt | Tác dụng | Thiết bị |
| :---: | :--- | :--- |
| **`Alt + M`** | Bật / tắt âm thanh trên PC | Cả hai |
| **`F11`** · **`Esc`** · **`Ctrl + ,`** | Toàn màn hình · thoát toàn màn hình · mở Cài đặt | Cả hai |
| **`Alt + H`** | Xoay khung hình (Tự động, 90°, 180°, 270°, 0°) | Cả hai |
| **`Alt + ←`** | Quay lại (Back) | Cả hai |
| **`Alt + C`** · **`Alt + R`** | Quét & sao chép chữ trên màn hình (OCR) · xóa lịch sử OCR | Cả hai |
| **`Alt + L`** | Khóa màn hình (Android: nút nguồn) | Cả hai |
| **`Alt + U`** · **`Alt + D`** · **`Alt + V`** | Đánh thức & mở khóa · làm mờ máy · dán clipboard PC | Apple Driver |
| **`Ctrl + K`** · **`Ctrl + C / X / V / A / Z`** | Bàn phím ảo · sao chép, cắt, dán, chọn tất cả, hoàn tác trên iOS | Apple Driver |
| **`Ctrl + V`** · **`Ctrl + C / X / A / Z`** | Dán clipboard PC · sao chép, cắt, chọn tất cả, hoàn tác trên Android | Android |
| **`Alt + N`** · **`Alt + Q`** · **`Alt + S`** | Thông báo · Cài đặt nhanh · Ứng dụng gần đây | Android |
| **`Alt + ↑ / ↓`** | Tăng / giảm âm lượng điện thoại | Android |

---

## 🧭 Làm quen lần đầu (5 bước)

1. **Cài đặt và mở Mirrow** (dùng bản `Setup.exe` là dễ nhất). Ứng dụng tự nhận ngôn ngữ theo Windows và cho phép đổi bất kỳ lúc nào trong Cài đặt.
2. **Chọn loại thiết bị** ở màn hình đầu tiên: **iPhone / iPad** hoặc **Android Smartphone / Tablet**, sau đó bấm **Tiếp tục**.
3. **Chuẩn bị thiết bị 1 lần:**
   - *iPhone / iPad:* cắm cáp và bấm **Tin cậy máy tính này (Trust This Computer)**. Nếu muốn điều khiển cảm ứng (Apple Driver, iOS 17+), bật **Chế độ nhà phát triển (Developer Mode)** trong Cài đặt → Quyền riêng tư & Bảo mật. Nếu không bật, hãy dùng **Mirrow Studio** (chỉ xem hình & tiếng).
   - *Android:* bật **Gỡ lỗi USB (USB debugging)** (Cài đặt › Giới thiệu điện thoại › chạm 7 lần vào Số bản dựng, sau đó vào Tùy chọn nhà phát triển › Gỡ lỗi USB), cắm cáp và bấm **Cho phép** trên điện thoại. Lần đầu dùng, Mirrow sẽ hỏi **Cài đặt adb** (công cụ chính thức của Google).
4. **Bấm "Bắt đầu phản chiếu".** Màn hình thiết bị hiện lên; bạn có thể click và gõ trực tiếp (trên Apple Driver và Android).
5. **Tùy chọn:** mở Cài đặt (5 tab gọn gàng) để chọn nơi phát âm thanh (PC, điện thoại hoặc cả hai), bật/tắt chế độ **Chỉ hiện điện thoại khi phản chiếu**, chuyển sang Wi-Fi để rút cáp, lưu passcode tự mở khóa (`Alt+U`), hoặc xem hướng dẫn OBS ở nút `(i)`.

Nếu gặp sự cố, màn hình sẽ báo rõ thiếu thành phần nào và cách khắc phục. File log nằm tại: `%LOCALAPPDATA%\ZenLink-Next\logs`.

---

## 📦 Cài đặt & Sử dụng nhanh

### 📋 Yêu cầu hệ thống

- **Windows 10 (1809+) hoặc Windows 11, 64-bit.** Không cần WebView2 hay Visual C++ Runtime. Bản Windows "N" cần cài thêm Media Feature Pack miễn phí của Microsoft (app sẽ tự báo và mở trang tải).
- **Android:** Android 5.0+ bật **USB debugging**, cáp truyền dữ liệu và bấm **Cho phép**. Âm thanh cần Android 11+. Mirrow tự tải `adb` chính thức của Google (~8 MB) ở lần đầu; một số hãng (như Samsung) cần driver USB của hãng (thường tự cài qua Windows Update).
- **iPhone / iPad:** cần cài **Apple Devices** (từ Microsoft Store) hoặc iTunes để có Apple USB Driver và Apple Mobile Device Service.
- **Chế độ Apple Driver:** cần **iOS 17 trở lên** và bật **Developer Mode**. Với iOS 17–26 sẽ chạy **Hybrid Control** (xem bảng bên dưới).
- **Mirrow Studio:** không cần Developer Mode (dùng qua cáp hoặc AirPlay). AirPlay yêu cầu PC và thiết bị chung mạng Wi-Fi; trình cài đặt (hoặc lần chạy đầu của `Start ZenLink.bat`) sẽ hỗ trợ mở rule Windows Firewall.

### 📊 Bảng tương thích iOS

| iOS | Chế độ Apple Driver | Hình ảnh | Điều khiển (cảm ứng, phím) | Kiểm thử thực tế |
| :--- | :--- | :--- | :--- | :--- |
| **27 trở lên** | **Native Control** | CoreDevice DisplayService (HEVC, cáp hoặc Wi-Fi) | CoreDevice HID | ✅ iPad (gen 11), iOS 27.0.1 |
| **17 – 26** | **Hybrid Control** *(Thử nghiệm)* | AirPlay tới Mirrow (cùng Wi-Fi) | CoreDevice HID qua Apple driver (cáp, hoặc Wi-Fi sau khi setup) | ⚠️ Mới qua test mô phỏng |
| **16 trở xuống** | Không hỗ trợ | Dùng Mirrow Studio | — | — |
| **Mọi bản iOS (Mirrow Studio)** | — | QuickTime qua libusb0 (cáp) hoặc AirPlay (Wi-Fi) | Chỉ phản chiếu (không điều khiển) | ✅ Studio cáp và AirPlay |

### Cách 1A: Bản cài đặt Installer (Khuyên dùng)
1. Tải **`Mirrow-vX.Y.Z-Setup.exe`** tại trang [**Releases**](../../releases/latest).
2. Chạy và làm theo hướng dẫn.
   Nếu Smart App Control của Windows 11 chặn, hãy tải **`Mirrow-vX.Y.Z-Setup-Direct.exe`** (~19.6 MB): bản tự cài đặt trực tiếp không qua chương trình phụ.

### Cách 1B: Bản Portable (1 file `.exe`, không cần cài đặt)
1. Tải **`Mirrow-vX.Y.Z-Portable.exe`** tại [**Releases**](../../releases/latest) và đặt ở bất kỳ đâu.
2. Mở để chạy ngay. Thiết lập và log được lưu tại `%LOCALAPPDATA%\ZenLink-Next`.

### Cách 2: Bản ZIP thủ công (kèm mã nguồn, không cần git)
Tải **`Mirrow-vX.Y.Z-Manual.zip`** tại [**Releases**](../../releases/latest), giải nén và chạy **`Start ZenLink.bat`**.

### Cách 3: Chạy từ mã nguồn
```powershell
git clone https://github.com/phanhuynh2606/mirrow.git
cd mirrow
.\"Start ZenLink.bat"
```
Lần chạy đầu sẽ tự biên dịch `Mirrow.exe` (cần cài Rust qua `rustup`). Dùng **`ZenshiroDev\tooling\windows\scripts\run.bat`** để chạy kèm cửa sổ console log.

Chạy unit tests: `cargo test --workspace`.
Tự đóng gói bản release: `powershell -ExecutionPolicy Bypass -File .\build_portable_release.ps1` (cần Rust và Inno Setup 6 cho file Setup).

---

## 🌐 Thêm ngôn ngữ

Mỗi ngôn ngữ là một file văn bản (`<code>.po`, ví dụ `vi.po`). Không cần biết lập trình hay biên dịch lại.

1. Lấy file mẫu `zenlink.pot` trong thư mục cài đặt (`C:\Program Files\ZenLink\lang\`) hoặc [tải trực tiếp](https://raw.githubusercontent.com/phanhuynh2606/mirrow/main/ZenshiroDev/resources/lang/zenlink.pot).
2. Mở bằng [Poedit](https://poedit.net/) (miễn phí): **File → New from POT/PO file…**, chọn ngôn ngữ và lưu thành `<code>.po`.
3. Đặt tên ngôn ngữ trong header, ví dụ: `"Language-Name: Tiếng Việt\n"`.
4. Dịch các chuỗi và giữ nguyên các biến `{device}`…
5. Chép file vào `%LOCALAPPDATA%\ZenLink-Next\lang\`, khởi động lại Mirrow và chọn trong **Cài đặt → Ngôn ngữ**.

Hướng dẫn chi tiết: [`ZenshiroDev/resources/lang/README.md`](ZenshiroDev/resources/lang/README.md).

---

## 🔌 Các chế độ kết nối

| Chế độ | Driver / công cụ | Video | Điều khiển | Lưu ý |
| :--- | :--- | :--- | :--- | :--- |
| **Apple Driver** (Tiêu chuẩn) · cáp hoặc Wi-Fi | Driver gốc của Apple | HEVC, ~4–6 Mbps | Cảm ứng, bàn phím, cử chỉ, nút bấm | Cần iOS 17+ và Developer Mode. iTunes / Apple Devices vẫn hoạt động bình thường. |
| **Mirrow Studio · Cáp USB** | Driver `libusb0` (app tự cài khi bạn đồng ý) | H.264 độ phân giải gốc, 12–30 Mbps, tới ~56 fps | Chỉ hình ảnh & âm thanh | Không cần Developer Mode. Khi đang gắn libusb0, iTunes / Apple Devices tạm thời không thấy máy cho đến khi khôi phục Apple driver. |
| **Mirrow Studio · Wi-Fi** (AirPlay) | Không cần | H.264 / HEVC gốc của thiết bị | Chỉ hình ảnh & âm thanh | Không cần Developer Mode. Trên iPhone/iPad chọn Phản chiếu màn hình → `MirrowStudio`. |
| **Android · Cáp USB** | `adb` của Google | H.264 hoặc H.265, tới 120 fps | Chuột, bàn phím, clipboard, phím cứng | Android 5.0+ bật USB debugging. Âm thanh từ Android 11+. |
| **Android · Wi-Fi** | `adb` của Google | Như bản cáp | Như bản cáp | 1 chạm từ USB, hoặc ghép nối Wi-Fi (Android 11+) bằng QR / mã 6 số. |

---

## 🛠️ Kiến trúc bên dưới

```
iPhone / iPad ─ Apple Driver (RemoteXPC / RSD tunnel) ─┐
              ─ Studio: QuickTime qua libusb0, AirPlay  ┤
                                                        │
Android ─ adb (Google) + scrcpy server ─────────────────┼─ Mirrow (Rust)
                                                        │   • Slint UI, Liquid Glass
                                                        │   • Giải mã Media Foundation → Direct3D 11
                                                        │   • Âm thanh WASAPI, nhịp frame mượt cho OBS
```

1. **Mirrow (Rust)**: một tiến trình duy nhất xử lý cửa sổ, giải mã phần cứng, âm thanh, kết nối Apple và client Android.
2. **Xử lý cục bộ 100%**: hình ảnh, âm thanh, chữ OCR và thao tác bàn phím không bao giờ rời khỏi máy tính của bạn. Không thu thập dữ liệu, không telemetry.

---

## 🔒 Bảo mật & Gỡ cài đặt sạch sẽ

- Mật khẩu cho phím tắt `Alt+U` được mã hóa bằng Windows DPAPI gắn với tài khoản Windows của bạn.
- **Bản Installer**: gỡ từ **Windows Settings → Apps**.
- **Bản Portable**: xóa file `.exe` và thư mục `%LOCALAPPDATA%\ZenLink-Next`.
- **Bản mã nguồn**: chạy **`Uninstall-ZenLink.bat`**.
- Nếu đã dùng Mirrow Studio qua cáp, hãy bấm **Khôi phục driver Apple** trong Cài đặt trước để iTunes / Apple Devices nhận lại thiết bị.

---

## 💖 Ủng hộ tác giả gốc (Zenvy Zenshiro)

Mirrow được phát triển dựa trên **ZenLink**. Nếu công cụ này giúp ích cho công việc hoặc livestream của bạn, bạn có thể ủng hộ tác giả gốc của ZenLink qua **Sociabuzz**:

<p align="left">
  <a href="https://sociabuzz.com/zenvy/tribe" target="_blank">
    <img src="https://img.shields.io/badge/♥_Dukung_Zenvy_Zenshiro_di_Sociabuzz-sociabuzz.com%2Fzenvy%2Ftribe-FF4FA3?style=for-the-badge&logoColor=white" alt="Support Zenvy Zenshiro on Sociabuzz">
  </a>
</p>

* 🔗 **Sociabuzz:** [**https://sociabuzz.com/zenvy/tribe**](https://sociabuzz.com/zenvy/tribe)

---

## 📄 Giấy phép & Ghi công

- **Mirrow Maintainer**: [**phanhuynh2606**](https://github.com/phanhuynh2606) (bản dựng tùy biến dựa trên [ZenLink](https://github.com/zenvyzenshiro/zenlink)).
- **Tác giả gốc**: [**Zenvy Zenshiro**](https://github.com/zenvyzenshiro).
- **Giấy phép**: Mirrow / ZenLink — Copyright © 2026 Zenvy Zenshiro — phần mềm tự do theo giấy phép GNU General Public License v3.0 trở lên ([GPL-3.0](LICENSE)).
- Android là thương hiệu của Google LLC. iPhone, iPad, iOS và AirPlay là thương hiệu của Apple Inc. Mirrow không liên kết với Apple, Google hay TikTok.
