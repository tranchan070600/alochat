//! Bounds inactivity across preparation, transport, downloads and imports.
use std::{
    future::Future,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use tokio::{sync::watch, time::Instant};

pub(super) const MAX_IDLE: Duration = Duration::from_secs(5 * 60);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum StopReason {
    Cancelled,
    AccountChanged,
    OwnerClosed,
}

impl std::fmt::Display for StopReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Cancelled => "Đã hủy đồng bộ. Tin đã tải vẫn được giữ trên máy.",
            Self::AccountChanged => "Đồng bộ đã dừng vì tài khoản kết nối đã thay đổi.",
            Self::OwnerClosed => "Đồng bộ bị gián đoạn vì phiên ứng dụng đã đóng.",
        })
    }
}

impl std::error::Error for StopReason {}

pub(super) fn request_stop(stop: &watch::Sender<Option<StopReason>>, reason: StopReason) {
    stop.send_if_modified(|current| {
        if current.is_some() {
            return false;
        }
        *current = Some(reason);
        true
    });
}

pub(super) fn was_cancelled(result: &anyhow::Result<()>) -> bool {
    result
        .as_ref()
        .err()
        .and_then(|error| error.downcast_ref::<StopReason>())
        == Some(&StopReason::Cancelled)
}

pub(super) struct RunningGuard(pub Arc<AtomicBool>);

impl Drop for RunningGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

pub(super) async fn supervise(
    work: impl Future<Output = anyhow::Result<()>>,
    stopped: &mut watch::Receiver<Option<StopReason>>,
    persisted: &mut watch::Receiver<Instant>,
    max_idle: Duration,
) -> anyhow::Result<()> {
    tokio::pin!(work);
    // Catch a worker panic without losing the transfer's persisted counts or
    // bypassing its terminal status. No panic payload/account data is exposed.
    let checked = std::future::poll_fn(|cx| {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work.as_mut().poll(cx))) {
            Ok(result) => result,
            Err(_) => std::task::Poll::Ready(Err(anyhow::anyhow!(
                "Đồng bộ gặp lỗi xử lý. Tin đã lưu được giữ nguyên; hãy thử lại."
            ))),
        }
    });
    tokio::pin!(checked);
    let deadline = tokio::time::sleep_until(*persisted.borrow() + max_idle);
    tokio::pin!(deadline);
    let mut activity_open = true;
    loop {
        if let Some(reason) = *stopped.borrow_and_update() {
            return Err(reason.into());
        }
        tokio::select! {
            biased;
            result = &mut checked => return result,
            change = stopped.changed() => {
                if change.is_err() {
                    return Err(StopReason::OwnerClosed.into());
                }
            }
            change = persisted.changed(), if activity_open => {
                if change.is_ok() {
                    deadline.as_mut().reset(*persisted.borrow_and_update() + max_idle);
                } else {
                    activity_open = false;
                }
            }
            _ = &mut deadline => anyhow::bail!(
                "Đồng bộ đã dừng vì không nhận và lưu thêm dữ liệu trong 5 phút. Mở Zalo trên điện thoại, kiểm tra kết nối rồi thử lại."
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    #[tokio::test]
    async fn no_persisted_progress_times_out_even_with_repeated_status_updates() {
        let (_stop, mut stopped) = watch::channel(None);
        let (_saved, mut saved) = watch::channel(Instant::now());
        let statuses = AtomicUsize::new(0);
        let work = async {
            loop {
                statuses.fetch_add(1, Ordering::Relaxed);
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        };
        let error = supervise(work, &mut stopped, &mut saved, Duration::from_millis(80))
            .await
            .unwrap_err();
        assert!(error.to_string().contains("không nhận và lưu thêm dữ liệu"));
        assert!(statuses.load(Ordering::Relaxed) > 0);
    }

    #[tokio::test]
    async fn persisted_batches_extend_idle_deadline_and_success_finishes() {
        let (_stop, mut stopped) = watch::channel(None);
        let (saved_tx, mut saved) = watch::channel(Instant::now());
        let start = Instant::now();
        let work = async {
            for _ in 0..8 {
                tokio::time::sleep(Duration::from_millis(40)).await;
                saved_tx.send_replace(Instant::now());
            }
            Ok(())
        };
        supervise(work, &mut stopped, &mut saved, Duration::from_millis(200))
            .await
            .unwrap();
        assert!(start.elapsed() > Duration::from_millis(200));
    }

    #[tokio::test]
    async fn cancellation_interrupts_stalled_download_and_releases_running_flag() {
        let (stop, mut stopped) = watch::channel(None);
        let (_saved, mut saved) = watch::channel(Instant::now());
        let running = Arc::new(AtomicBool::new(true));
        let flag = running.clone();
        let task = tokio::spawn(async move {
            let _guard = RunningGuard(flag);
            supervise(std::future::pending(), &mut stopped, &mut saved, MAX_IDLE).await
        });
        request_stop(&stop, StopReason::Cancelled);
        assert_eq!(
            tokio::time::timeout(Duration::from_secs(1), task)
                .await
                .unwrap()
                .unwrap()
                .unwrap_err()
                .to_string(),
            StopReason::Cancelled.to_string()
        );
        assert!(!running.load(Ordering::Acquire));
    }

    #[tokio::test]
    async fn worker_panic_becomes_terminal_error_instead_of_stuck_active_flag() {
        let (_stop, mut stopped) = watch::channel(None);
        let (_saved, mut saved) = watch::channel(Instant::now());
        let running = Arc::new(AtomicBool::new(true));
        let result = {
            let _guard = RunningGuard(running.clone());
            supervise(
                async { panic!("synthetic worker panic") },
                &mut stopped,
                &mut saved,
                MAX_IDLE,
            )
            .await
        };
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("Đồng bộ gặp lỗi xử lý")
        );
        assert!(!running.load(Ordering::Acquire));
    }

    #[tokio::test]
    async fn normal_worker_error_is_preserved_and_closed_activity_cannot_spin() {
        let (_stop, mut stopped) = watch::channel(None);
        let (saved_tx, mut saved) = watch::channel(Instant::now());
        drop(saved_tx);
        let failure = supervise(
            async { anyhow::bail!("fixture failure") },
            &mut stopped,
            &mut saved,
            MAX_IDLE,
        )
        .await;
        assert_eq!(failure.unwrap_err().to_string(), "fixture failure");
        let stalled = supervise(
            std::future::pending(),
            &mut stopped,
            &mut saved,
            Duration::from_millis(30),
        )
        .await;
        assert!(stalled.is_err());
    }

    #[tokio::test]
    async fn late_cancel_cannot_relabel_completed_or_failed_worker() {
        for success in [true, false] {
            let (stop, mut stopped) = watch::channel(None);
            let (_saved, mut saved) = watch::channel(Instant::now());
            let result = supervise(
                async {
                    // A control event can race with the worker's final poll.
                    request_stop(&stop, StopReason::Cancelled);
                    if success {
                        Ok(())
                    } else {
                        anyhow::bail!("import failed")
                    }
                },
                &mut stopped,
                &mut saved,
                MAX_IDLE,
            )
            .await;
            assert_eq!(result.is_ok(), success);
            assert!(!was_cancelled(&result));
            if !success {
                assert_eq!(result.unwrap_err().to_string(), "import failed");
            }
        }
    }

    #[tokio::test]
    async fn account_interruption_and_closed_owner_are_not_user_cancellation() {
        for reason in [
            StopReason::AccountChanged,
            StopReason::OwnerClosed,
            StopReason::Cancelled,
        ] {
            let (stop, mut stopped) = watch::channel(None);
            let (_saved, mut saved) = watch::channel(Instant::now());
            request_stop(&stop, reason);
            let result =
                supervise(std::future::pending(), &mut stopped, &mut saved, MAX_IDLE).await;
            assert_eq!(was_cancelled(&result), reason == StopReason::Cancelled);
            assert_eq!(
                result.unwrap_err().downcast_ref::<StopReason>(),
                Some(&reason)
            );
        }
        let (stop, mut stopped) = watch::channel(None);
        let (_saved, mut saved) = watch::channel(Instant::now());
        drop(stop);
        let result = tokio::time::timeout(
            Duration::from_secs(1),
            supervise(std::future::pending(), &mut stopped, &mut saved, MAX_IDLE),
        )
        .await
        .unwrap();
        assert!(!was_cancelled(&result));
        assert_eq!(
            result.unwrap_err().downcast_ref::<StopReason>(),
            Some(&StopReason::OwnerClosed)
        );
    }
}
