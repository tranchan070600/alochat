use super::*;
use serde_json::json;
use std::time::Duration;

fn batch(idx: u64) -> Value {
    json!({"syncId":"current", "idx":idx, "batchType":1, "msgUrl":"fixture"})
}

fn status(code: i64) -> Value {
    json!({"syncId":"current", "status":code, "fromDevice":0})
}

#[tokio::test]
async fn full_valid_batch_range_survives_status_and_duplicate_bursts() {
    let (tx, mut rx) = channel();
    rx.begin_session("current");
    for idx in (0..MAX_BATCHES).rev() {
        tx.send("transfer_status".into(), status(4));
        tx.send("upload_batch".into(), batch(idx));
        tx.send("upload_batch".into(), batch(idx));
    }
    for idx in 0..MAX_BATCHES {
        let (act, payload) = rx.recv().await.unwrap();
        assert_eq!(act, "upload_batch");
        assert_eq!(payload["idx"], idx);
    }
    assert_eq!(rx.recv().await.unwrap().1["status"], 4);
    assert_eq!(tx.0.pending.lock().unwrap().bytes, 0);
    assert!(
        tokio::time::timeout(Duration::from_millis(20), rx.recv())
            .await
            .is_err()
    );
}

#[tokio::test]
async fn old_sessions_unknown_events_and_consumed_duplicates_are_ignored() {
    let (tx, mut rx) = channel();
    tx.send("upload_batch".into(), batch(0));
    rx.begin_session("old");
    tx.send("upload_batch".into(), json!({"syncId":"old", "idx":0}));
    rx.begin_session("current");
    for _ in 0..1000 {
        tx.send("upload_batch".into(), json!({"syncId":"old", "idx":1}));
        tx.send("unknown".into(), batch(3));
        tx.send(
            "transfer_status".into(),
            json!({"syncId":"current", "status":7, "fromDevice":1}),
        );
    }
    tx.send("upload_batch".into(), batch(0));
    assert_eq!(rx.recv().await.unwrap().1["idx"], 0);
    tx.send("upload_batch".into(), batch(0));
    tx.send("upload_batch".into(), batch(1));
    assert_eq!(rx.recv().await.unwrap().1["idx"], 1);
    assert!(
        tokio::time::timeout(Duration::from_millis(20), rx.recv())
            .await
            .is_err()
    );
}

#[tokio::test]
async fn terminal_phone_error_cannot_be_overwritten_by_later_success_status() {
    for act in ["transfer_status", "transfer_error", "upload_batch"] {
        let (tx, mut rx) = channel();
        rx.begin_session("current");
        tx.send("upload_batch".into(), batch(0));
        let error = json!({"syncId":"current", "status":7, "fromDevice":0, "err":-1});
        tx.send(act.into(), error.clone());
        tx.send("transfer_status".into(), status(5));
        assert_eq!(rx.recv().await.unwrap(), (act.into(), error));
    }
}

#[tokio::test]
async fn metadata_budget_and_invalid_index_fail_explicitly_without_panicking() {
    let shared = Arc::new(Shared {
        pending: Mutex::new(Pending::default()),
        ready: Notify::new(),
        byte_limit: 150,
    });
    let (tx, mut rx) = (Sender(shared.clone()), Receiver(shared));
    rx.begin_session("current");
    for _ in 0..1000 {
        tx.send("transfer_status".into(), status(4));
    }
    assert_eq!(rx.recv().await.unwrap().1["status"], 4);
    tx.send("upload_batch".into(), batch(0));
    assert_eq!(rx.recv().await.unwrap().1["idx"], 0);
    tx.send("upload_batch".into(), batch(1));
    assert_eq!(rx.recv().await.unwrap().1["idx"], 1);
    for idx in 2..5 {
        tx.send("upload_batch".into(), batch(idx));
    }
    let error = rx.recv().await.unwrap_err();
    assert!(error.to_string().contains("giới hạn bộ nhớ"));
    assert!(
        error
            .downcast_ref::<crate::message_sync::lifecycle::StopReason>()
            .is_none()
    );
    rx.begin_session("current");
    tx.send("upload_batch".into(), batch(MAX_BATCHES));
    assert!(
        rx.recv()
            .await
            .unwrap_err()
            .to_string()
            .contains("Số thứ tự")
    );
}

#[tokio::test]
async fn waiting_receiver_wakes_and_closed_receiver_drops_late_events() {
    let (tx, mut rx) = channel();
    rx.begin_session("current");
    let delivery = async {
        tokio::task::yield_now().await;
        tx.send("upload_batch".into(), batch(0));
    };
    let (_, received) = tokio::time::timeout(Duration::from_secs(1), async {
        tokio::join!(delivery, rx.recv())
    })
    .await
    .unwrap();
    assert_eq!(received.unwrap().1["idx"], 0);
    drop(rx);
    tx.send("upload_batch".into(), batch(1));
    let pending = tx.0.pending.lock().unwrap();
    assert!(pending.closed);
    assert!(pending.batches.is_empty());
    assert_eq!(pending.bytes, 0);
}
