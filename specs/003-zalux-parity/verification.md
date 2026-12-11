# Kiểm chứng ngày 10/12/2026

Mốc trước khi người dùng yêu cầu build/cài. Kết quả bản 1.0.13 đã cài và tính năng gộp thanh bên được ghi tiếp tại [verification-1.0.13.md](verification-1.0.13.md).

## Bảo toàn bản hiện tại

- Checkout làm việc: `C:/Users/Admin/.codex/worktrees/zalux-r-parity/ZALO_RUST`, nhánh `feat/zalux-r-parity`.
- `F:/Java/ZALO_RUST` vẫn ở `feat/windows-support`; `git status --porcelain=v1` không có thay đổi.
- SHA-256 của `C:/Users/Admin/AppData/Local/Programs/AloChat/ZaloRust.exe` không đổi: `01099C6F53D7D4F0055A62B5EDF689BD07B0680878E1FD1504FD38408FBB9EBC`.
- Chưa build installer mới, chưa gỡ/cài đè, chưa commit/push. Không mở DB/profile thật bằng bản dev; không gửi tin/gọi/xóa bạn/rời nhóm thật.

## Kết quả thực thi

Các lệnh dùng `--offline --manifest-path vendor/zalo-rust/Cargo.toml`; bộ ứng dụng chạy `--test-threads=1` vì theme/font scale dùng biến toàn cục.

| Lệnh / phạm vi | Kết quả | Log cục bộ trong `dist/` |
|---|---|---|
| `cargo test -p zalo-app --lib -- --test-threads=1` | 441 passed, 0 failed | `parity-app-tests.log` |
| `cargo test -p zalo-app --lib parity_ -- --test-threads=1` sau chỉnh căn lề cuối | 6 passed, 0 failed | `parity-ui-tests.log` |
| `cargo test -p zalo-proto --lib` | 192 passed, 2 ignored, 0 failed | `parity-proto-tests.log` |
| `cargo test -p zalo-store --lib` sau sửa guard profile | 134 passed, 0 failed | `parity-store-tests.log` |
| `cargo test -p zalo-store --features sqlcipher --lib` | 135 passed, 0 failed | `parity-sqlcipher-tests.log` |
| `cargo check -p zalo-app --bins --features sqlcipher` | Pass Windows | `parity-sqlcipher-app-check.log` |
| `cargo check -p zalo-store --examples --features sqlcipher` | Pass | `parity-examples-check.log` |
| `dist/signing-venv/Scripts/python.exe tools/test-sign-update-manifest.py` | 3 passed | Chạy trong môi trường Python riêng |
| `git diff --check` | Pass | Kiểm tra trực tiếp |

Các suite có kiểm thử trùng chức năng giữa cấu hình thường/SQLCipher; không cộng thành số lượng test độc lập. Toàn bộ 441 test ứng dụng chạy trước chỉnh căn lề cuối và guard DB cuối; sau đó chạy lại 6 test UI bị ảnh hưởng và cả hai suite DB. Không có thay đổi logic giao thức sau suite 192 test.

Lần chạy app song song ban đầu có 1 test submenu Tệp gần đây lỗi; chạy riêng nhóm UI song song cũng từng lỗi click nhân bản poll. Các test thay đổi cỡ chữ toàn cục có thể làm đổi tọa độ giữa frame. Chạy tuần tự giải quyết cả hai; không sửa logic sản phẩm hay bỏ assertion để che lỗi. Những kiểm thử native bổ sung cần tiếp tục chạy tuần tự cho đến khi loại bỏ trạng thái theme dùng chung.

SQLCipher ghi lỗi HMAC khi cố tình thử sai khóa; đây là trường hợp âm tính đã được assert. Có các cảnh báo compiler/linker sẵn có (biến chưa dùng và PDB OpenSSL); build/test hoàn tất, không coi warning là pass cho các nền tảng chưa chạy.

## Hành vi mới đã kiểm tra

- Poll: đóng/hết hạn vẫn nhân bản được thành draft mới; không copy vote/ID/deadline cũ; Hủy không gửi, Tạo phát đúng một command mới.
- Manager: lọc dữ liệu local, loại hội thoại ẩn, thứ tự ổn định; xác nhận/hủy, một lệnh đang chạy tại một thời điểm, dừng hàng chờ; đóng/mở modal không làm mất request đang chờ. Danh sách 1.000 mục chỉ tạo widget cho hàng nhìn thấy.
- Quyền riêng tư receipt: hai flag độc lập, normal/E2EE, các clone nền và client thay thế; giữ transport ACK và ACK lỗi giải mã.
- Archive: tin thường/ẩn/hết hạn bị loại, phân trang đúng khi timestamp trùng; xóa nội dung có xác nhận; replay và gộp client ID trùng không phục hồi body hoặc FTS đã xóa.
- Updater: dữ liệu/chữ ký bị đổi, sai platform/version/key/size/digest bị từ chối; fixture tool Python xác thực bằng Rust. Timeout/HTTPS/giới hạn bytes được cấu hình trong downloader; chưa có test tải package qua server HTTPS thật.
- SQLCipher: dữ liệu mã hóa mở lại đúng, sai/mất khóa fail; file pending/thiếu DB/DB rỗng không bị tạo lại; không ghi đè destination. Bản copy file legacy không chạy migration và giữ nguyên bytes nguồn; giữ `user_version`. Bản build thường cũng từ chối sidecar mã hóa khi DB thiếu.
- Từ chối + soạn trả lời: giữ draft đang gõ, thêm câu mẫu; không tự gửi tin.

## Giao diện native

Capture từ production egui qua test harness, vẽ tam giác egui thành PNG bằng CPU; fake runtime commands và tài khoản giả. Không chạy UI đăng nhập thật và không giả lập bản thiết kế HTML.

Đã xem `dist/parity-preview/parity-activity.png`, `parity-activity-scaled.png`, `parity-archive.png` và các capture poll trước đó. Màn manager 900×700, font 100% và 150%: hàng đủ cao, chữ canh trái, nút mở chat một dòng, không đè footer. Assert kiểm tra vị trí title và nút đóng; test tương tác kiểm tra cả xác nhận/hủy. Accessibility widget metadata được giữ; chưa chạy screen reader/DPI desktop thật.

## Đo hiệu năng có giới hạn

`local_history_benchmark` tạo DB tạm với 50.000 tin và 200 hội thoại, chạy 25 mẫu, rồi xóa dữ liệu giả. Cấu hình dev/debug=0. Kết quả `dist/parity-performance.log`:

| Truy vấn | Median | p95 | Max |
|---|---:|---:|---:|
| FTS không dấu, query cố định trả 50 kết quả | 9,89 ms | 14,07 ms | 14,51 ms |
| Tổng hợp tương tác 200 hội thoại | 131,19 ms | 169,34 ms | 182,90 ms |

Query tương tác chạy `spawn_blocking`, giới hạn chờ UI 15 giây. Đây không phải phép đo cold-start/RAM, dữ liệu thật, nhiều kích thước DB hoặc khả năng luôn tìm dưới 50 ms.

## Chưa kiểm chứng / chưa hoàn thành

Gọi thoại/video thật, nhóm/SFU, chia sẻ màn hình/âm thanh hệ thống; Android/iOS sync; truyền tệp lớn thật; macOS/Linux; PIN Argon2id; migration/recovery SQLCipher trong UI; provision khóa và phát hành signed updater. Hai test proto vốn đánh dấu ignored vẫn chưa chạy. Xem `review.md` và các task còn mở; không coi việc suite pass là đầy đủ tính năng ngang Zalux.
