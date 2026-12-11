# Đối chiếu AloChat và Zalux

Ngày 10/12/2026. Bản nền AloChat 1.0.12, commit `0aa78c08c9b679688bd5a3a9cc61680e1cbd75ba`. Mã bổ sung ở nhánh `feat/zalux-r-parity`, checkout riêng; chưa cài lên bản đang sử dụng.

Nguồn tham khảo: [todo-laterx/zalux-r](https://github.com/todo-laterx/zalux-r), bản mã đã lấy tại commit `2bf9efbcdc8ce21a76f57f797795a8038cd17167`. Lần truy cập web trả 404; kết luận dưới đây dựa trên snapshot có sẵn ở `F:/Java/ZALO_RUST/dist/reference-zalux-r`, không khẳng định đây là trạng thái remote mới nhất. README mô tả khả năng của Zalux; chưa chạy Zalux để chứng thực các tuyên bố hiệu năng của dự án đó. Chỉ tham khảo hành vi; các phần bổ sung được viết riêng cho Rust/egui của AloChat.

## Kết quả

Đã đối chiếu tất cả nhóm trong README tham khảo. AloChat đã có nhiều tính năng tương ứng. Phần bổ sung chạy qua kiểm thử dữ liệu giả, giao diện native và biên dịch Windows. **Chưa đạt đầy đủ tính năng ngang Zalux**: engine gọi độc lập, Linux, migration mã hóa sử dụng hằng ngày và PIN Argon2id còn thiếu. Khóa ký phát hành thật chưa được cấu hình.

Đường dẫn mã trong bảng tính từ `vendor/zalo-rust/crates/`.

| Nhóm | Trạng thái trong AloChat | Bằng chứng / giới hạn |
|---|---|---|
| QR, phiên đăng nhập, tài khoản | Đã có | `zalo-store/src/session.rs`; DPAPI Windows, vault Keychain macOS. Giữ nguyên profile đang dùng. |
| Nhắn tin, văn bản định dạng | Đã có | `zalo-app/src/platform/mod.rs::parse_cf_html_to_rich_text`, `ui/chat_view.rs::apply_markdown_styles_with_spans`; dán HTML và hiển thị Markdown. Chưa xác nhận mọi định dạng từ Word/Excel. |
| Ảnh/video thành cụm, lightbox | Đã có | Grid ảnh trong `ui/chat_view.rs`; `ui/modals.rs::draw_image_lightbox_modal` có zoom, xoay, thumbnail và fullscreen. |
| Tệp lớn, tiến độ và hủy upload | Đã có | `zalo-proto/src/api/messaging.rs::upload_attachment_inner` đọc file theo chunk, giới hạn theo server và kiểm tra hủy giữa các chunk. Chưa đo truyền file lớn qua mạng thật. |
| GIF, emoji, sticker động | Đã có | Giữ các sửa lỗi 1.0.12; bộ test app kiểm tra picker và chuỗi tương tác. Kết quả tìm kiếm dịch vụ bên ngoài còn phụ thuộc mạng. |
| Bình chọn | **Đã thêm nhân bản** | `zalo-app/src/poll_draft.rs`; mở bản nháp sửa được, không sao chép lượt vote/ID/ghim/hạn đã hết. Hủy không gửi; Tạo mới mới phát lệnh. |
| Nhắc hẹn, lịch gửi, công việc | Đã có | Các modal/command tương ứng trong `state.rs`, `ui/modals.rs`, `runtime.rs`. Chưa tạo nhắc hẹn trên tài khoản thật trong lần này. |
| OA, rich card, ngân hàng/VietQR | Đã có nền tảng tương ứng | `chat_view.rs::parse_bank_transfer_card_info`, `draw_bank_transfer_card`, Zinstant/rich-card rendering; `runtime.rs` có list/create/update/send bank card. Chưa kiểm thử mọi mẫu thẻ trên dịch vụ thật. |
| Folder/phân loại, huy hiệu, kéo sắp xếp | Đã có | Giữ toàn bộ cải tiến trước của người dùng; không thay giao diện bằng GPUI của Zalux. |
| Quản lý tương tác bạn bè/nhóm | **Đã thêm** | `zalo-store/src/db/activity.rs`, `zalo-app/src/contact_activity.rs`, `ui/modals/contact_activity.rs`. Lọc không có lịch sử cục bộ, dưới 10 tin, vắng 90/180/365 ngày; lọc nhãn/tên không dấu; sắp xếp theo tên/số tin/thời gian. |
| Thao tác nhiều liên hệ | **Đã thêm** | Chọn → xác nhận → xử lý từng mục; dừng hàng chờ, hiển thị kết quả từng lần. Chặn hội thoại ẩn, bản thân, nhóm do mình làm trưởng nhóm. Không thực hiện thao tác quan hệ trên tài khoản thật khi kiểm thử. |
| Trạng thái đang soạn | Đã có | `AppSettings.send_typing_enabled`. |
| Trạng thái đã nhận / đã xem | **Đã thêm** | Hai tùy chọn độc lập; áp dụng cho client nền, kết nối thay thế và đường nhận thường/E2EE. ACK vận chuyển vẫn hoạt động. Mặc định giữ hành vi cũ. |
| Kho tin đã thu hồi / đã xóa | **Đã thêm** | Menu Công cụ → Tin đã thu hồi / đã xóa. Chỉ đọc nội dung còn lưu cục bộ; không lấy lại tin chưa từng nhận. Phân trang theo timestamp + ID; lọc thu hồi/xóa; loại hội thoại ẩn và tin hết hạn. |
| Dọn kho tin | **Đã thêm** | Xác nhận xóa nội dung cũ hơn 30/90/365 ngày. Xóa cả chỉ mục tìm kiếm; lưu dấu xóa để replay/gộp bản trùng không làm sống lại nội dung. Không xóa file media đã tải. |
| PIN hội thoại ẩn | **Còn thiếu hardening** | AloChat hiện dùng MD5 tương thích server (`hidden_pin_md5`). Khóa ứng dụng có PBKDF2/OS vault là cơ chế khác, không được coi là PIN Argon2id. Cần tách chứng thực PIN local khỏi hash trao đổi với server và thiết kế migration. |
| SQLCipher | **Bổ sung một phần** | Feature `sqlcipher`, `db/encryption.rs`, ví dụ `encrypt_profile_copy.rs`: xuất bản DB mã hóa riêng, khóa ngẫu nhiên được OS bảo vệ, kiểm tra integrity và mở lại. Không tự thay DB hiện hành. Chưa có UI chuyển đổi/rollback, phục hồi khóa sang máy khác, hay mã hóa mặc định. |
| Tìm kiếm không dấu | Đã có; đã đo | FTS5 trên dữ liệu giả 50.000 tin/200 hội thoại: median 9,89 ms, p95 14,07 ms cho truy vấn cố định; không phải cam kết mọi truy vấn dưới 50 ms. |
| Đồng bộ điện thoại | Đã có | Giữ logic timeout/cancel/trạng thái terminal của nhánh Windows. Không có phiên Android/iOS thực tế mới trong lần đối chiếu này; không tuyên bố đã xử lý mọi lỗi Samsung. |
| Dọn cache, dung lượng theo hội thoại | Đã có | Modal storage và `db.rs::get_storage_breakdown_by_thread`; cần cải thiện nhãn để người dùng phân biệt cache, media và lịch sử. |
| Tự cập nhật | **Đã thêm xác thực** | SHA-256 + Ed25519 cho version/OS/arch/name/URL/size; timeout, HTTPS, giới hạn dung lượng; thiếu khóa/chữ ký thì dừng. Có tool ký và fixture liên thông Python–Rust. Chưa có khóa phát hành thật hoặc tích hợp ký vào workflow phát hành. |
| Gọi 1:1 / nhóm | **Có bridge, chưa ngang engine độc lập** | `voip_bridge.rs` hỗ trợ các loại Audio1v1/Video1v1/GroupAudio/GroupVideo thông qua ZaloCall. Không phải pipeline Rust Opus/H.264/SRTP/SFU độc lập. Screen/system-audio cần kiểm thử riêng trên thiết bị. |
| Từ chối và trả lời nhanh | **Đã thêm soạn trả lời** | Hủy cuộc gọi, mở chat và thêm câu mẫu vào bản nháp; giữ phần đã gõ. Người dùng tự gửi. Test xác nhận không phát `SendMessage`. |
| Windows / macOS / Linux | Windows đã kiểm tra biên dịch; macOS chưa chạy; Linux còn thiếu | Session protection Linux hiện trả lỗi, platform integrations còn fallback. Cần Secret Service/keyring, clipboard/tray/capture và đóng gói thực tế; tạo file AppImage đơn thuần chưa đủ. |
| RAM và thời gian khởi động | Chưa đo đại diện | Không dùng con số ~270 MB trong README Zalux để kết luận AloChat. Benchmark truy vấn không đo bộ nhớ ứng dụng hay tốc độ startup. |

## Đề xuất UI/UX theo mức ưu tiên

| Ưu tiên | Vấn đề và bằng chứng | Đề xuất, tiêu chí đạt |
|---|---|---|
| P1 | Dải Đồng bộ có thể chiếm nhiều chiều cao khi lỗi nhiều dòng; ảnh người dùng trước đó và `conversation_list.rs` | Một dòng trạng thái + thao tác chính; chi tiết bung riêng. Luôn có trạng thái kết thúc rõ ràng, thời điểm đồng bộ gần nhất và nút thử lại. Không che search/tab ở cửa sổ thấp. |
| P1 | Nhiều công cụ dồn trong menu ba chấm của composer, khó tìm dù đã có icon | Nhóm theo Gửi nội dung / Lịch và công việc / Định dạng. Giữ các nút người dùng dùng thường xuyên; thử tìm kiếm thao tác khi số mục tăng. Bàn phím đi được mọi mục và submenu không đóng giữa đường hover. |
| P1 | Icon gọi bị vô hiệu hóa khó hiểu khi thiếu ZaloCall | Hiện lý do cụ thể trong menu/cài đặt gọi, nút kiểm tra thiết bị và tình trạng hỗ trợ; không chỉ dựa vào tooltip. Chưa mô tả các thao tác gọi là khả dụng khi chưa có engine hoặc bridge. |
| P1 | Thao tác quản lý tương tác có thể gây thay đổi quan hệ dựa trên lịch sử chưa đầy đủ | Đã thêm giải thích lịch sử local và xác nhận tên trước khi xử lý. Nên thêm ngày đồng bộ gần nhất cạnh số liệu. Giữ nút dừng/đóng nhìn thấy khi danh sách dài và font lớn. |
| P1 | Mã hóa có file khóa ràng buộc với máy/tài khoản hệ điều hành | Trước UI bật mã hóa cần luồng giải thích sao lưu khóa, kiểm tra phục hồi, rollback và lỗi thiếu khóa. Không dùng một switch bật/tắt khi chưa có recovery. |
| P2 | Tên gọi “dữ liệu/cache/lịch sử” dễ gây hiểu nhầm khi dọn dung lượng | Mỗi nhóm hiển thị dung lượng và tác động: có tải lại được không, có mất nội dung hay không. Preview số file trước khi xóa. |
| P2 | Tìm trong kho thu hồi chỉ áp dụng các trang đã tải | Đã ghi “Tìm trong các tin đã tải”. Có thể chuyển sang query DB phân trang, giữ cùng bộ lọc quyền riêng tư, để tìm toàn kho mà không tải hàng nghìn tin lên UI. |
| P2 | Manager mới lọc/sắp xếp lại danh sách trên mỗi frame | Query DB đã chạy ngoài UI thread và danh sách đã virtualize. Nên cache hàng hiển thị theo revision/query/filter khi kiểm tra danh bạ thực tế lớn; đo trước khi tối ưu thêm. |
| P2 | Theme/font dùng trạng thái toàn cục, dễ gây nhiễu các test UI song song | Chạy bộ egui tuần tự hiện tại; về lâu dài truyền scale theo context. Kiểm tra cả light/dark, DPI 125–200%, bàn phím và screen reader trong app thật. Chưa coi ảnh render giả là kiểm chứng accessibility hoàn chỉnh. |

Đã chỉnh trong các màn hình mới: hàng tương tác canh trái, nút mở chat một dòng, chiều cao hàng tăng theo font, danh sách virtualize, vùng xác nhận/hủy tách khỏi phần nội dung cuộn. Ảnh kiểm tra dùng renderer egui thật với tài khoản giả; không phải ảnh chụp app đã đăng nhập.

## Phần còn phải làm để đủ phạm vi

1. Engine gọi độc lập và kiểm thử 1:1/nhóm/video/chia sẻ màn hình/âm thanh hệ thống với các endpoint đồng ý tham gia.
2. PIN local băm chậm và tách khỏi hash giao thức, migration tương thích; SQLCipher có UI opt-in, rollback và recovery đã kiểm thử.
3. Linux keyring/integrations, gói cài và chạy thật trên Wayland/X11; hồi quy macOS trên thiết bị phù hợp.
4. Chủ phát hành cấp khóa Ed25519 và wiring ký release; smoke test gói cập nhật có chữ ký trước khi bật trong bản phát hành.
5. Kiểm tra đồng bộ Android/iOS, media lớn và cuộc gọi thật; đo startup/RAM với bộ dữ liệu đại diện. Chưa thực hiện vì lần này giữ nguyên app/profile và chỉ dùng dữ liệu giả.

Các mục này còn mở trong `tasks.md`; các đề xuất UI/UX ở trên chưa tự động áp dụng lên toàn bộ sản phẩm.
