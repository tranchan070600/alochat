use super::*;

fn fixture() -> (
    MobileSyncHandle,
    inbox::Receiver,
    watch::Receiver<Option<lifecycle::StopReason>>,
) {
    let client = ZaloClient::from_session(zalo_proto::ZaloSession {
        uid: "self".into(),
        imei: "test-imei".into(),
        secret_key: zalo_proto::signal::encode_wire_b64(&[7; 16]),
        user_agent: "SyncControlTest".into(),
        language: "vi".into(),
        api_version: zalo_proto::ApiVersionInfo::desktop_windows(),
        computer_name: "Test".into(),
        cookies: Vec::new(),
        login_info: Default::default(),
        server_info: Default::default(),
        zpw_chts_new: Vec::new(),
        zpw_ctrs_new: Vec::new(),
    })
    .unwrap();
    let (ws, _) = WsHandle::connect(
        client.http().clone(),
        zalo_proto::WsConfig {
            uid: "self".into(),
            urls: vec!["ws://127.0.0.1:1".into()],
            socket_settings: Default::default(),
            self_listen: false,
            retry_on_close: false,
        },
        Arc::new(std::sync::Mutex::new(Default::default())),
    )
    .unwrap();
    ws.stop();
    let (input, mut receiver) = inbox::channel();
    receiver.begin_session("fixture");
    let (stop, stopped) = watch::channel(None);
    (
        MobileSyncHandle {
            input,
            stop,
            running: Arc::new(AtomicBool::new(true)),
            transport: SyncTransport::new(client, ws),
        },
        receiver,
        stopped,
    )
}

#[tokio::test]
async fn batch_burst_during_import_does_not_cancel() {
    let (handle, mut receiver, stopped) = fixture();
    for idx in 0..1024 {
        handle.control(
            "upload_batch".into(),
            serde_json::json!({"syncId":"fixture", "idx":idx}),
        );
    }
    assert!(
        stopped.borrow().is_none(),
        "a data burst must not request cancellation"
    );
    for idx in 0..1024 {
        assert_eq!(receiver.recv().await.unwrap().1["idx"], idx);
    }
}

#[tokio::test]
async fn late_event_after_receiver_closed_does_not_cancel() {
    let (handle, receiver, stopped) = fixture();
    drop(receiver);
    handle.control(
        "transfer_status".into(),
        serde_json::json!({"syncId":"fixture", "status":5}),
    );
    assert!(
        stopped.borrow().is_none(),
        "a late event must not change the terminal result"
    );
}

#[tokio::test]
async fn explicit_cancel_survives_handle_drop_and_owner_close_is_distinct() {
    let (handle, _receiver, stopped) = fixture();
    handle.cancel();
    drop(handle);
    assert_eq!(*stopped.borrow(), Some(lifecycle::StopReason::Cancelled));
    let (handle, _receiver, stopped) = fixture();
    handle.interrupt();
    assert_eq!(*stopped.borrow(), Some(lifecycle::StopReason::OwnerClosed));
    drop(handle);
    assert_eq!(*stopped.borrow(), Some(lifecycle::StopReason::OwnerClosed));
}
