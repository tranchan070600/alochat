//! Bound GIF requests and keep failures distinct from a valid empty search.
use crate::state::GifLoadFailure;
use std::{future::Future, time::Duration};
use zalo_proto::{
    error::{Result, ZaloError},
    models::GifItem,
};

pub(super) async fn load(
    query: String,
    offset: u32,
    request: impl Future<Output = Result<Vec<GifItem>>>,
) -> std::result::Result<Vec<GifItem>, GifLoadFailure> {
    with_timeout(query, offset, Duration::from_secs(20), request).await
}

async fn with_timeout(
    query: String,
    offset: u32,
    timeout: Duration,
    request: impl Future<Output = Result<Vec<GifItem>>>,
) -> std::result::Result<Vec<GifItem>, GifLoadFailure> {
    let message = match tokio::time::timeout(timeout, request).await {
        Ok(Ok(items)) => return Ok(items),
        Err(_) | Ok(Err(ZaloError::Timeout(_))) => "Tải GIF quá lâu. Vui lòng thử lại.",
        Ok(Err(ZaloError::NotLoggedIn)) => "Phiên đăng nhập đã hết hạn. Đăng nhập lại để tải GIF.",
        Ok(Err(_)) => "Không tải được GIF. Kiểm tra kết nối rồi thử lại.",
    };
    Err(GifLoadFailure {
        query,
        offset,
        message: message.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn empty_results_errors_and_timeouts_remain_distinct() {
        assert!(
            load("cr7".into(), 0, std::future::ready(Ok(vec![])))
                .await
                .unwrap()
                .is_empty()
        );
        let failed = load(
            "cr7".into(),
            30,
            std::future::ready(Err(ZaloError::api(Some(500), "internal details"))),
        )
        .await
        .unwrap_err();
        assert_eq!(failed.query, "cr7");
        assert_eq!(failed.offset, 30);
        assert!(!failed.message.contains("internal details"));
        let timeout = with_timeout(
            String::new(),
            0,
            Duration::from_millis(1),
            std::future::pending(),
        )
        .await
        .unwrap_err();
        assert!(timeout.message.contains("quá lâu"));
        let item = GifItem {
            id: "g1".into(),
            url: "https://cdn.test/1.gif".into(),
            ..Default::default()
        };
        assert_eq!(
            load("cr7".into(), 0, std::future::ready(Ok(vec![item.clone()])))
                .await
                .unwrap(),
            vec![item]
        );
    }
}
