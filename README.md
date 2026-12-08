# AloChat

Ứng dụng nhắn tin desktop **native Rust** (`egui`) dành cho **macOS và Windows x64**, tập trung vào hiệu năng cao, dung lượng nhẹ và trải nghiệm mượt mà.

---

## ⚠️ Tuyên bố miễn trừ trách nhiệm (Legal Disclaimer)

> **Vui lòng đọc kỹ trước khi sử dụng hoặc đóng góp mã nguồn:**
>
> 1. **Dự án độc lập & Phi thương mại:** **AloChat** là dự án mã nguồn mở độc lập do cộng đồng phát triển với mục đích nghiên cứu kỹ thuật, học tập ngôn ngữ Rust và tối ưu trải nghiệm desktop. Dự án **không liên kết, không được tài trợ, không được ủy quyền và không đại diện** cho Công ty Cổ phần VNG hay sản phẩm Zalo.
> 2. **Nhãn hiệu & Quyền sở hữu trí tuệ:** Mọi tên gọi, nhãn hiệu hoặc dịch vụ bên thứ ba (nếu được đề cập trong tài liệu) đều thuộc quyền sở hữu của chủ sở hữu hợp pháp tương ứng. Repository này **không chứa và không phân phối** bộ cài đặt gốc, thư viện nhị phân độc quyền, hay tài nguyên đồ họa/logo có bản quyền của VNG / Zalo.
> 3. **Trách nhiệm người dùng:** Phần mềm được cung cấp nguyên trạng (**"AS IS"**), không có bất kỳ bảo đảm nào. Người dùng tự chịu hoàn toàn trách nhiệm khi đăng nhập tài khoản cá nhân, tuân thủ Điều khoản sử dụng (Terms of Service) của nhà cung cấp dịch vụ, cũng như mọi rủi ro phát sinh trong quá trình sử dụng (bao gồm khả năng thay đổi giao thức hoặc hạn chế tài khoản từ phía máy chủ).
> 4. **Liên hệ bản quyền (Takedown Notice):** Nếu bạn là chủ sở hữu quyền hợp pháp và cho rằng nội dung nào trong repository cần điều chỉnh hoặc gỡ bỏ, vui lòng mở Issue hoặc liên hệ trực tiếp với người duy trì repository để được xử lý kịp thời.

---

## ✨ Tính năng chính

- **Giao diện Native Rust (`egui`):** Khởi động nhanh, tiêu thụ RAM thấp, hỗ trợ đa cửa sổ và chế độ sáng/tối.
- **Đăng nhập QR & Khôi phục phiên an toàn:**
  - Quét mã QR từ điện thoại để đăng nhập.
  - Phiên đăng nhập được bảo vệ bằng **Windows DPAPI** hoặc **AES-256-GCM với macOS Keychain**.
- **Đồng bộ dữ liệu tốc độ cao:**
  - Khởi tạo tài khoản, bạn bè, nhóm và xem trước hội thoại **song song** (`tokio::join!` + diff `version` nhóm + batch SQLite transaction).
  - Tự động đồng bộ lịch sử tin nhắn từ điện thoại sau khi đăng nhập QR, tải song song nhiều đợt dữ liệu và **tự động tiếp tục** khi điện thoại khóa màn hình hoặc tạm tắt ứng dụng rồi mở lại.
  - Tự động đối chiếu tên và ảnh đại diện cho hội thoại người lạ / Official Account và thành viên nhóm cộng đồng.
- **Nhắn tin & Đa phương tiện:**
  - Hỗ trợ nhắn tin 1-1, nhóm, tin nhắn ghim (kể cả nhảy tới tin nhắn ở lịch sử xa), mã hóa đầu cuối (E2EE), phản ứng, trả lời, chuyển tiếp.
  - **Kho lưu trữ & Xem tất cả:** Tự động nạp toàn bộ ảnh, video, tệp và liên kết từ bộ nhớ cục bộ lẫn máy chủ; trình xem ảnh & phát video tích hợp (hỗ trợ tốc độ phát, toàn màn hình, làm mới liên kết media cũ).
- **Tích hợp hệ điều hành macOS:**
  - Thông báo native (Notification Center), badge số tin chưa đọc trên Dock, phím tắt và kiểm tra quyền Microphone/Camera trước khi gọi.
- **Tích hợp Windows:** tray, thông báo native, clipboard, DPI và media thông qua các API Windows đã có trong ứng dụng.

---

## 📁 Cấu trúc dự án

```text
.
├── README.md
├── THIRD_PARTY_NOTICES.md
├── scripts/
│   ├── package-macos.py          # Đóng gói bundle AloChat.app (debug/release) & ký ad-hoc
│   ├── test-package-macos.py     # Kiểm thử đóng gói macOS trong môi trường cô lập
│   ├── package-windows.py        # ZIP Windows x64 và installer Inno Setup
│   └── test-package-windows.py   # Kiểm thử đóng gói Windows bằng dữ liệu giả
├── packaging/windows/AloChat.iss # Installer theo user, không yêu cầu quyền admin
├── rust/                         # Workspace/tài liệu nghiên cứu giao thức Rust thuần
└── vendor/zalo-rust/
    ├── Cargo.toml
    ├── Cargo.lock
    ├── LICENSE                   # Giấy phép MIT của dự án nền ZaloRust
    └── crates/
        ├── zalo-proto/           # Giao thức mạng, xác thực, WebSocket, giải mã sync
        ├── zalo-store/           # Lưu trữ SQLite (WAL) & mã hóa session vault
        └── zalo-app/             # Ứng dụng desktop egui, runtime & đồng bộ
```

---

## 🚀 Yêu cầu & Hướng dẫn Build / Cài đặt (macOS)

### Yêu cầu hệ thống
- **macOS 14.0+** (Apple Silicon / Intel)
- **Xcode Command Line Tools** (`xcode-select --install`)
- **Rust toolchain** (khuyến nghị bản ổn định mới nhất, đi kèm `cargo`)
- **Python 3** (dùng cho script đóng gói `AloChat.app`)

### Build bản Release & Đóng gói `.app`

```sh
# 1. Biên dịch bản release tối ưu
cargo build --locked --release --manifest-path vendor/zalo-rust/Cargo.toml

# 2. Đóng gói ra dist/AloChat.app
python3 scripts/package-macos.py release

# 3. (Tuỳ chọn) Cài vào thư mục Applications
cp -R dist/AloChat.app /Applications/AloChat.app
```

> **Lưu ý khi build local (ad-hoc codesign):**  
> Bản build cục bộ được ký ad-hoc (`codesign --sign -`), chưa qua Apple Notarization. Mỗi lần thay đổi binary mới, macOS có thể yêu cầu bạn cấp lại quyền **Keychain** hoặc **Thông báo / Micro / Camera** một lần.

---

## 🪟 Build / Cài đặt (Windows x64)

### Yêu cầu

- Windows 10/11 x64 và driver đồ họa hỗ trợ DirectX 12 hoặc Vulkan.
- Khi chạy bản cài/ZIP: cần [Microsoft Visual C++ Redistributable x64](https://aka.ms/vs/17/release/vc_redist.x64.exe) (`VCRUNTIME140.dll`). Bộ cài AloChat hiện không cài kèm runtime này; máy có Visual Studio thường đã có sẵn.
- [Rust stable](https://rustup.rs/) **1.95 trở lên**, target `x86_64-pc-windows-msvc`.
- Visual Studio 2022 / Build Tools: workload **Desktop development with C++**, MSVC, Windows SDK và **C++ CMake tools for Windows**. Nếu CMake chưa nằm trong PATH, chạy từ Developer PowerShell của Visual Studio.
- Python **3.11+** để đóng gói. [Inno Setup 6](https://jrsoftware.org/isinfo.php) nếu cần installer.

Chạy tại thư mục gốc repository:

```powershell
cargo build --locked --release --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app
python scripts/package-windows.py release --installer
```

Kết quả trong `dist/`:

- `AloChat-windows-x86_64-setup.exe`: cài vào `%LOCALAPPDATA%\Programs\AloChat`, có shortcut Start Menu và trình gỡ cài đặt; không xóa profile khi gỡ.
- `AloChat-windows-x86_64.zip`: giải nén vào thư mục có quyền ghi và chạy `ZaloRust.exe`. Tên executable được giữ để tương thích phần tích hợp Windows.

Chỉ cần ZIP thì bỏ `--installer`. Nếu Inno Setup cài ở vị trí riêng, thêm `--iscc "C:\path\ISCC.exe"`. Nếu build có `--target x86_64-pc-windows-msvc`, truyền cùng `--target` cho script đóng gói. Script hỗ trợ `CARGO_TARGET_DIR` hoặc `--target-dir PATH`.

Các gói build hiện chưa ký Authenticode. Không cần WebView2 vì giao diện là native egui. Profile vẫn nằm tại `%LOCALAPPDATA%\ZaloRust`; bản ZIP cũng dùng profile này.

### Cập nhật

Updater chọn đúng gói cho nền tảng, ưu tiên installer Windows x64. Trên Windows, nút **Tải bản cập nhật** lưu file vào thư mục tạm và mở thư mục đó. Đóng AloChat rồi chạy bộ cài; nếu dùng ZIP, giải nén thay bản cũ sau khi đóng app. Nếu release chưa có gói Windows, app hiển thị rõ thay vì tải gói macOS.

Khi chuẩn bị release có version khác Cargo workspace, đặt `$env:ALOCHAT_VERSION="v1.2.3"` **trước cả lệnh build và đóng gói**. Workflow release truyền cùng version cho binary và installer. Version phát hành dùng dạng `vMAJOR.MINOR.PATCH`.

## 🧪 Kiểm thử (Testing)

Chạy các bộ kiểm thử đơn vị và kiểm thử đóng gói:

```sh
# Kiểm thử giao thức & lưu trữ SQLite
cargo test --locked --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-proto -p zalo-store

# Kiểm thử runtime & đồng bộ tin nhắn trên app
cargo test --locked --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app runtime::tests
cargo test --locked --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app message_sync::tests

# Kiểm thử quy trình đóng gói macOS bundle
python3 scripts/test-package-macos.py
```

Trên Windows:

```powershell
cargo test --locked --manifest-path vendor/zalo-rust/Cargo.toml --workspace
python scripts/test-package-windows.py
```

Root CI kiểm thử cả Windows và macOS; test đóng gói macOS chỉ chạy trên macOS. Workflow release build cả hai nền tảng rồi mới tải các gói lên cùng một GitHub Release. Workflow dưới `vendor/zalo-rust/.github` chỉ là tài liệu từ upstream, không phải workflow của repository này.

---

## 🔒 Dữ liệu cục bộ & Quyền riêng tư

- Toàn bộ tin nhắn, danh bạ và cache media được lưu **cục bộ trên máy người dùng** (SQLite WAL + thư mục profile ứng dụng).
- Thông tin đăng nhập nhạy cảm được mã hóa trước khi ghi xuống đĩa bằng **Windows DPAPI** hoặc **AES-256-GCM với macOS Keychain**.
- Ứng dụng không gửi dữ liệu cá nhân hay telemetry tới bất kỳ máy chủ trung gian nào của bên thứ ba.

---

## 🤝 Đóng góp (Contributing)

Rất hoan nghênh cộng đồng đóng góp Pull Request, báo lỗi (Issue) hoặc đề xuất tối ưu hiệu năng/giao diện!

Khi đóng góp mã nguồn, vui lòng tuân thủ:
1. Chạy các lệnh test tương ứng nền tảng ở trên trước khi gửi PR; ghi rõ những kiểm tra cần tài khoản thật hoặc runner macOS.
2. **Tuyệt đối không commit** bất kỳ tệp nào chứa dữ liệu cá nhân (`*.db`, `session.dat`, `accounts.dat`, `cookies.json`) hoặc tài nguyên/binary/bộ cài độc quyền của bên thứ ba (`*.dmg`, `*.node`, logo thương hiệu gốc).
3. Giữ nguyên các thông báo bản quyền và giấy phép mã nguồn mở hiện có.

---

## 📄 Bản quyền & Ghi nhận bên thứ ba

- Phần lõi desktop `vendor/zalo-rust` kế thừa và phát triển trên nền tảng [PhamTriHien/ZaloRust](https://github.com/PhamTriHien/ZaloRust) theo giấy phép **MIT** — xem chi tiết tại [vendor/zalo-rust/LICENSE](vendor/zalo-rust/LICENSE).
- Danh sách đầy đủ các công cụ và ghi nhận bên thứ ba xem tại [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
