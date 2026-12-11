use super::*;

/// One explicit selected action. The UI dispatches the next only after completion,
/// so canceling the queue never leaves a second network mutation in flight.
pub(super) async fn apply(
    client: &ZaloClient,
    db: &ZaloDb,
    thread: &ThreadKey,
) -> anyhow::Result<()> {
    anyhow::ensure!(
        !db.get_conversation(&thread.thread_id, thread.db_type())?
            .is_some_and(|c| c.is_hidden),
        "Không thao tác hội thoại ẩn từ quản lý tương tác"
    );
    match thread.thread_type {
        ThreadType::User => {
            let user = db
                .get_user(&thread.thread_id)?
                .ok_or_else(|| anyhow::anyhow!("Không tìm thấy liên hệ"))?;
            anyhow::ensure!(
                user.is_friend && user.uid != client.uid(),
                "Liên hệ không còn là bạn bè"
            );
            client.remove_friend(&thread.thread_id).await?;
            db.set_user_friend(&thread.thread_id, false)?;
        }
        ThreadType::Group => {
            let group = db
                .get_group(&thread.thread_id)?
                .ok_or_else(|| anyhow::anyhow!("Không tìm thấy nhóm"))?;
            anyhow::ensure!(
                group.creator_id != client.uid(),
                "Cần chuyển quyền trưởng nhóm trước khi rời nhóm"
            );
            client.leave_group(&thread.thread_id, false).await?;
            db.delete_group(&thread.thread_id)?;
            db.delete_conversation(&thread.thread_id, thread_type::GROUP)?;
            db.clear_thread_media_store(&thread.thread_id, thread_type::GROUP)?;
        }
    }
    Ok(())
}
/// Read-only local queries must leave the loading state even when storage is busy.
pub(super) async fn local_query<T, F>(query: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce() -> zalo_store::Result<T> + Send + 'static,
{
    tokio::time::timeout(
        std::time::Duration::from_secs(15),
        tokio::task::spawn_blocking(query),
    )
    .await
    .map_err(|_| "Đọc dữ liệu quá lâu. Hãy thử lại sau khi đồng bộ hoàn tất.".to_string())?
    .map_err(|error| error.to_string())?
    .map_err(|error| error.to_string())
}
