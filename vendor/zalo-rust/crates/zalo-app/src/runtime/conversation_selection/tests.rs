use super::*;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    sync::Semaphore,
};

const KEY: &str = "MDEyMzQ1Njc4OWFiY2RlZg==";

struct Server {
    url: String,
    task: tokio::task::JoinHandle<()>,
    requested: mpsc::UnboundedReceiver<String>,
    optional: Arc<Semaphore>,
    history: Arc<Semaphore>,
    fail_visible_once: Arc<AtomicBool>,
}

impl Server {
    async fn new(hold_history: bool) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let avatar = format!("{url}/avatar.png");
        let (tx, requested) = mpsc::unbounded_channel();
        let optional = Arc::new(Semaphore::new(0));
        let history = Arc::new(Semaphore::new(if hold_history { 0 } else { 100 }));
        let (og, hg) = (optional.clone(), history.clone());
        let fail_visible_once = Arc::new(AtomicBool::new(false));
        let failure = fail_visible_once.clone();
        let task = tokio::spawn(async move {
            let mut workers = tokio::task::JoinSet::new();
            loop {
                tokio::select! {
                    accepted = listener.accept() => {
                        let (mut socket, _) = accepted.unwrap();
                        let (tx, og, hg, avatar) = (tx.clone(), og.clone(), hg.clone(), avatar.clone());
                        let failure = failure.clone();
                        workers.spawn(async move {
                            let mut request = Vec::new();
                            loop {
                                let mut buf = [0; 8192];
                                let n = socket.read(&mut buf).await.unwrap();
                                if n == 0 { return; }
                                request.extend_from_slice(&buf[..n]);
                                if request.windows(4).any(|w| w == b"\r\n\r\n") { break; }
                            }
                            let line = String::from_utf8_lossy(&request).lines().next().unwrap().to_string();
                            let _ = tx.send(line.clone());
                            if (line.contains("/getprofiles/v2") || line.contains("/getrecentv2"))
                                && failure.swap(false, Ordering::AcqRel)
                            {
                                let body = br#"{"error_code":-999,"error_message":"synthetic transient failure"}"#;
                                let header = format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                                let _ = socket.write_all(header.as_bytes()).await;
                                let _ = socket.write_all(body).await;
                                return;
                            }
                            let (kind, bytes) = if line.contains("/avatar.png") {
                                let image = image::RgbaImage::from_pixel(2, 2, image::Rgba([255, 0, 0, 255]));
                                let mut bytes = Cursor::new(Vec::new());
                                image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
                                ("image/png", bytes.into_inner())
                            } else {
                                let data = if line.contains("/api/cm/getrecentv2") {
                                    let _permit = hg.acquire().await.unwrap();
                                    serde_json::json!({"error":0, "groupMsgs":[{
                                        "msgId":"5002", "cliMsgId":"5002", "msgType":"webchat",
                                        "uidFrom":"20002", "idTo":"9001", "dName":"Fixture",
                                        "ts":1700000002000i64, "content":"History ready without sidebar"
                                    }], "hasMore":0, "lastMsgId":"5002"})
                                } else if line.contains("/getprofiles/v2") {
                                    serde_json::json!({"changed_profiles":{"20002_0":{
                                        "userId":"20002", "displayName":"Fixture peer", "avatar":avatar
                                    }}})
                                } else {
                                    let _permit = og.acquire().await.unwrap();
                                    serde_json::json!({})
                                };
                                let inner = serde_json::json!({"error_code":0,"data":data});
                                let encrypted = zalo_proto::crypto::encode_aes(KEY, &inner.to_string()).unwrap();
                                ("application/json", serde_json::json!({"error_code":0,"data":encrypted}).to_string().into_bytes())
                            };
                            let header = format!("HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", bytes.len());
                            let _ = socket.write_all(header.as_bytes()).await;
                            let _ = socket.write_all(&bytes).await;
                        });
                    }
                    _ = workers.join_next(), if !workers.is_empty() => {}
                }
            }
        });
        Self {
            url,
            task,
            requested,
            optional,
            history,
            fail_visible_once,
        }
    }

    async fn requested(&mut self, path: &str) {
        tokio::time::timeout(Duration::from_secs(5), async {
            while let Some(line) = self.requested.recv().await {
                if line.contains(path) {
                    return;
                }
            }
            panic!("server stopped before {path}");
        })
        .await
        .unwrap();
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.task.abort();
    }
}

fn fixture(url: &str, thread: ThreadKey) -> (SelectionRefresh, mpsc::UnboundedReceiver<AppEvent>) {
    let mut map = serde_json::to_value(zalo_proto::models::ZpwServiceMap::default()).unwrap();
    for value in map.as_object_mut().unwrap().values_mut() {
        if value.is_array() {
            *value = serde_json::json!([url]);
        }
    }
    let client = ZaloClient::from_session_with_proxy(
        zalo_proto::ZaloSession {
            uid: "10001".into(),
            imei: "selection-fixture".into(),
            secret_key: KEY.into(),
            user_agent: "SelectionTest".into(),
            language: "vi".into(),
            api_version: Default::default(),
            computer_name: "Test".into(),
            cookies: vec![],
            login_info: zalo_proto::models::LoginInfo {
                zpw_enk: KEY.into(),
                zpw_service_map_v3: serde_json::from_value(map).unwrap(),
                ..Default::default()
            },
            server_info: Default::default(),
            zpw_chts_new: vec![],
            zpw_ctrs_new: vec![],
        },
        None,
    )
    .unwrap();
    let (ws, _) = WsHandle::connect(
        client.http().clone(),
        zalo_proto::WsConfig {
            uid: client.uid().into(),
            urls: vec!["ws://127.0.0.1:1".into()],
            socket_settings: Default::default(),
            self_listen: false,
            retry_on_close: false,
        },
        Arc::new(std::sync::Mutex::new(Default::default())),
    )
    .unwrap();
    ws.stop();
    let db = ZaloDb::open_in_memory().unwrap();
    if thread.thread_type == ThreadType::Group {
        db.upsert_groups(&[zalo_store::DbGroup {
            group_id: thread.thread_id.clone(),
            name: "Fixture".into(),
            ..Default::default()
        }])
        .unwrap();
    }
    let root = std::env::temp_dir().join(format!(
        "alochat-selection-test-{}",
        chrono::Utc::now().timestamp_nanos_opt().unwrap()
    ));
    let cache = MediaCache::new(root).unwrap();
    let (tx, rx) = mpsc::unbounded_channel();
    (
        SelectionRefresh {
            e2ee_svc: E2eeService::new(db.clone(), client.clone(), ws.clone()),
            client,
            ws,
            db_clone: db,
            cache_clone: cache,
            sticker_meta_clone: Arc::new(std::sync::Mutex::new(HashMap::new())),
            waveform_clone: Arc::new(std::sync::Mutex::new(HashSet::new())),
            active_arc: Arc::new(Mutex::new(Some(thread.clone()))),
            open_popouts: Arc::new(std::sync::Mutex::new(HashSet::new())),
            cloud_cursors: Arc::new(Mutex::new(HashMap::new())),
            user_page_limits: Arc::new(Mutex::new(HashMap::new())),
            board_versions_select: Arc::new(Mutex::new(HashMap::new())),
            pending_seen_bg: Arc::new(std::sync::Mutex::new(HashMap::new())),
            tx_clone: tx,
            ctx_clone: egui::Context::default(),
            key_clone: thread,
            is_locked: false,
            is_cloud: false,
            last_peer_msg: None,
            prev_unread: 1,
            unread_anchor: None,
            selection_generation: Arc::new(AtomicU64::new(1)),
            request_generation: 1,
        },
        rx,
    )
}

#[tokio::test]
async fn history_publishes_while_receipts_and_auxiliary_requests_are_stalled() {
    let mut server = Server::new(false).await;
    let (load, mut rx) = fixture(&server.url, ThreadKey::group("9001"));
    let task = tokio::spawn(load.run());
    server.requested("getrecentv2").await;
    let (thread, messages) = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            if let Some(AppEvent::ThreadMessagesLoaded {
                thread, messages, ..
            }) = rx.recv().await
            {
                break (thread, messages);
            }
        }
    })
    .await
    .expect("history must not wait for optional endpoints");
    assert_eq!(thread, ThreadKey::group("9001"));
    assert_eq!(
        messages.last().unwrap().content_text,
        "History ready without sidebar"
    );
    assert!(!task.is_finished(), "optional requests remain blocked");
    task.abort();
}

#[tokio::test]
async fn personal_profile_publishes_without_waiting_for_unread_acknowledgement() {
    let server = Server::new(false).await;
    let (load, mut rx) = fixture(&server.url, ThreadKey::user("20002"));
    let task = tokio::spawn(load.run());
    let users = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            if let Some(AppEvent::UsersUpdated(users)) = rx.recv().await {
                break users;
            }
        }
    })
    .await
    .expect("profile must not wait for receipts");
    let peer = users.iter().find(|u| u.uid == "20002").unwrap();
    assert_eq!(peer.display_name, "Fixture peer");
    assert_eq!(peer.avatar, format!("{}/avatar.png", server.url));
    assert!(!task.is_finished());
    task.abort();
}

#[tokio::test]
async fn superseded_selection_does_not_publish_a_page_or_scroll_request() {
    let mut server = Server::new(true).await;
    let (mut load, mut rx) = fixture(&server.url, ThreadKey::group("9001"));
    load.is_locked = true;
    let generation = load.selection_generation.clone();
    let db = load.db_clone.clone();
    let task = tokio::spawn(load.run());
    server.requested("getrecentv2").await;
    generation.store(3, Ordering::Release); // A -> B -> A before A's first result.
    server.history.add_permits(100);
    server.optional.add_permits(100);
    tokio::time::timeout(Duration::from_secs(10), task)
        .await
        .unwrap()
        .unwrap();
    assert!(
        !db.get_messages("9001", thread_type::GROUP, 10, None)
            .unwrap()
            .is_empty()
    );
    while let Ok(event) = rx.try_recv() {
        assert!(
            !matches!(event, AppEvent::ThreadMessagesLoaded { .. }),
            "stale page must not replace the new selection"
        );
    }
}

#[test]
fn sticker_thumbnail_uses_only_the_first_sprite_and_separate_queue() {
    let sheet = image::RgbaImage::from_fn(64, 32, |x, _| {
        image::Rgba([if x < 32 { 255 } else { 0 }, 0, 0, 255])
    });
    let mut png = std::io::Cursor::new(Vec::new());
    sheet.write_to(&mut png, image::ImageFormat::Png).unwrap();
    let (w, h, rgba) = decode_sticker_thumbnail(png.get_ref(), Some((2, 100))).unwrap();
    assert_eq!((w, h), (32, 32));
    assert!(rgba.chunks_exact(4).all(|p| p == [255, 0, 0, 255]));

    let thumbs = image_load_semaphore("stk_thumb:one");
    assert!(std::ptr::eq(thumbs, image_load_semaphore("stk_cat:two")));
    assert!(!std::ptr::eq(thumbs, image_load_semaphore("stk:one")));
    assert!(!std::ptr::eq(thumbs, image_load_semaphore("avt:two")));
}

#[tokio::test]
async fn avatar_decodes_even_when_attachment_image_queue_is_full() {
    let server = Server::new(false).await;
    let (load, mut rx) = fixture(&server.url, ThreadKey::user("20002"));
    let _busy = image_load_semaphore("msg:test")
        .acquire_many(10)
        .await
        .unwrap();
    assert!(image_load_semaphore("msg:test").try_acquire().is_err());
    let url = format!("{}/avatar.png", server.url);
    spawn_load_image(
        format!("avt:{url}"),
        url,
        0,
        None,
        load.cache_clone,
        load.sticker_meta_clone,
        load.tx_clone,
        load.ctx_clone,
    );
    let event = tokio::time::timeout(Duration::from_secs(5), rx.recv())
        .await
        .unwrap()
        .unwrap();
    assert!(
        matches!(event, AppEvent::ImageDecoded(image) if image.width == 2 && image.height == 2)
    );
}

#[tokio::test]
async fn a_transient_profile_or_history_failure_recovers_without_reselecting() {
    for thread in [ThreadKey::user("20002"), ThreadKey::group("9001")] {
        let mut server = Server::new(false).await;
        server.fail_visible_once.store(true, Ordering::Release);
        let group = thread.thread_type == ThreadType::Group;
        let (load, mut rx) = fixture(&server.url, thread);
        let task = tokio::spawn(load.run());
        tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                match rx.recv().await.unwrap() {
                    AppEvent::ThreadMessagesLoaded { messages, .. } if group => {
                        assert_eq!(
                            messages.last().unwrap().content_text,
                            "History ready without sidebar"
                        );
                        break;
                    }
                    AppEvent::UsersUpdated(users) if !group => {
                        assert!(
                            users
                                .iter()
                                .any(|u| u.uid == "20002" && !u.avatar.is_empty())
                        );
                        break;
                    }
                    _ => {}
                }
            }
        })
        .await
        .expect("one bounded retry must recover without another selection");
        let path = if group {
            "getrecentv2"
        } else {
            "getprofiles/v2"
        };
        let count = std::iter::from_fn(|| server.requested.try_recv().ok())
            .filter(|line| line.contains(path))
            .count();
        assert_eq!(count, 2);
        task.abort();
    }
}

#[test]
fn failed_visible_images_have_an_idle_retry_deadline() {
    let mut state = AppState::new(ThemeMode::Dark);
    state
        .failed_image_timestamps
        .insert("avt:fixture".into(), 1000);
    state
        .failed_image_timestamps
        .insert("msg:fixture".into(), 2000);
    assert_eq!(
        state.next_image_retry_delay(1000),
        Some(Duration::from_secs(30))
    );
    assert!(state.is_image_failed("avt:fixture", 30999));
    assert!(!state.is_image_failed("avt:fixture", 31000));
    assert_eq!(
        state.next_image_retry_delay(31000),
        Some(Duration::from_secs(1))
    );
    assert_eq!(state.next_image_retry_delay(32000), None);
}
