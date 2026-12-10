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

pub(super) struct RunningGuard(pub Arc<AtomicBool>);

impl Drop for RunningGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

pub(super) async fn supervise(
    work: impl Future<Output = anyhow::Result<()>>,
    stopped: &mut watch::Receiver<bool>,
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
        if *stopped.borrow() {
            anyhow::bail!("cancelled");
        }
        tokio::select! {
            biased;
            result = &mut checked => return result,
            _ = stopped.changed() => anyhow::bail!("cancelled"),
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
        let (_stop, mut stopped) = watch::channel(false);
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
        let (_stop, mut stopped) = watch::channel(false);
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
        let (stop, mut stopped) = watch::channel(false);
        let (_saved, mut saved) = watch::channel(Instant::now());
        let running = Arc::new(AtomicBool::new(true));
        let flag = running.clone();
        let task = tokio::spawn(async move {
            let _guard = RunningGuard(flag);
            supervise(std::future::pending(), &mut stopped, &mut saved, MAX_IDLE).await
        });
        stop.send(true).unwrap();
        assert_eq!(
            tokio::time::timeout(Duration::from_secs(1), task)
                .await
                .unwrap()
                .unwrap()
                .unwrap_err()
                .to_string(),
            "cancelled"
        );
        assert!(!running.load(Ordering::Acquire));
    }

    #[tokio::test]
    async fn worker_panic_becomes_terminal_error_instead_of_stuck_active_flag() {
        let (_stop, mut stopped) = watch::channel(false);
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
        let (_stop, mut stopped) = watch::channel(false);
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
}
