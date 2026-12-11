//! Strings for the additive parity features; Vietnamese remains the source language.
pub(super) fn translate(vi: &str) -> Option<&'static str> {
    Some(match vi {
        "Thu gọn thanh bên" => "Collapse sidebar",
        "Mở rộng thanh bên" => "Expand sidebar",
        "Tương tác" => "Activity",
        "Quản lý tương tác" => "Manage activity",
        "Chỉ tính lịch sử đã lưu trên máy. Chưa đồng bộ đủ không có nghĩa là chưa từng trò chuyện." => {
            "Counts use history saved on this device. Missing local history does not mean you have never chatted."
        }
        "Mọi mức tương tác" => "All activity",
        "Chưa có tin trên máy" => "No local messages",
        "Dưới 10 tin trên máy" => "Under 10 local messages",
        "Không có tin trong 90 ngày" => "No messages in 90 days",
        "Không có tin trong 180 ngày" => "No messages in 180 days",
        "Không có tin trong 365 ngày" => "No messages in 365 days",
        "Tên A-Z" => "Name A–Z",
        "Ít tin nhất" => "Fewest messages",
        "Nhiều tin nhất" => "Most messages",
        "Tương tác cũ nhất" => "Oldest activity",
        "Tương tác mới nhất" => "Newest activity",
        "Mọi phân loại" => "All labels",
        "Đang đọc lịch sử trên máy..." => "Reading local history...",
        "Không đọc được thống kê tương tác" => "Could not read activity statistics",
        "Chọn các mục đang hiện" => "Select matching items",
        "kết quả" => "results",
        "tin" => "messages",
        "đã gửi" => "sent",
        "đã nhận" => "received",
        "Mở chat" => "Open chat",
        "Đang xử lý từng mục..." => "Processing one item at a time...",
        "Dừng các mục còn lại" => "Stop remaining items",
        "Xác nhận rời các nhóm đã chọn?" => "Leave the selected groups?",
        "Xác nhận xóa bạn bè đã chọn?" => "Remove the selected friends?",
        "Xác nhận thực hiện" => "Confirm action",
        "Rời nhóm đã chọn..." => "Leave selected groups...",
        "Xóa bạn đã chọn..." => "Remove selected friends...",
        "thành công" => "succeeded",
        "thất bại" => "failed",
        "Chi tiết lỗi" => "Error details",
        "Nhân bản bình chọn" => "Duplicate poll",
        "Tạo bản nháp mới để chỉnh sửa trước khi gửi" => {
            "Create a new draft to edit before sending"
        }
        "Gửi trạng thái 'Đã nhận' từ máy này" => {
            "Send delivered receipts from this device"
        }
        "Gửi trạng thái 'Đã xem' từ máy này" => "Send read receipts from this device",
        "Tin đã thu hồi / đã xóa" => "Recalled / deleted messages",
        "Chỉ hiển thị nội dung còn lưu trên máy; không khôi phục được tin chưa từng nhận hoặc đã xóa hẳn." => {
            "Only content still saved on this device is shown. Messages never received or permanently erased cannot be recovered."
        }
        "Tìm trong các tin đã tải" => "Search loaded messages",
        "Đã xóa cục bộ" => "Deleted locally",
        "Tin đa phương tiện hoặc không còn nội dung văn bản" => {
            "Media message or text no longer available"
        }
        "Dọn nội dung trong kho" => "Clear archived content",
        "Chỉ xóa bản nội dung đã thu hồi/xóa cục bộ trong kho trên máy này. Hội thoại ẩn và tệp đã tải không bị ảnh hưởng." => {
            "Clears archived recalled/deleted content on this device. Hidden chats and downloaded files are unchanged."
        }
        "Cũ hơn" => "Older than",
        "ngày" => "days",
        "Xóa nội dung cũ..." => "Clear older content...",
        "Nội dung trong kho đã xóa sẽ không xem lại được. Tiếp tục?" => {
            "Cleared archive content will no longer be viewable. Continue?"
        }
        "Xác nhận xóa nội dung" => "Confirm clearing content",
        "Đang xóa nội dung trong kho..." => "Clearing archive content...",
        "Từ chối và soạn trả lời" => "Decline and draft a reply",
        "Mình đang bận, lát nữa gọi lại nhé." => {
            "I'm busy right now. Please call back later."
        }
        "Mình sẽ nhắn lại sau nhé." => "I'll message you later.",
        _ => return None,
    })
}
