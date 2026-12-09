use super::*;
use base64::Engine as _;
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

type Capture = (usize, HashMap<String, String>, u16);

struct Server {
    client: ZaloClient,
    requests: Arc<Mutex<Vec<Capture>>>,
    task: tokio::task::JoinHandle<()>,
}

impl Drop for Server {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn server(max_target: usize, forced_status: Option<u16>) -> Server {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let key = base64::engine::general_purpose::STANDARD.encode([7u8; 16]);
    let requests = Arc::new(Mutex::new(Vec::new()));
    let captures = requests.clone();
    let server_key = key.clone();
    let task = tokio::spawn(async move {
        loop {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut bytes = Vec::new();
            while !bytes.windows(4).any(|w| w == b"\r\n\r\n") {
                let mut chunk = [0; 4096];
                let n = socket.read(&mut chunk).await.unwrap();
                assert!(n > 0 && bytes.len() < 100_000);
                bytes.extend_from_slice(&chunk[..n]);
            }
            let header = std::str::from_utf8(&bytes).unwrap();
            let mut line = header.lines().next().unwrap().split_whitespace();
            assert_eq!(line.next(), Some("GET"));
            let target = line.next().unwrap();
            let url = url::Url::parse(&format!("http://localhost{target}")).unwrap();
            assert_eq!(url.path(), "/api/preloadconvers/get-last-msgs");
            let encrypted = url.query_pairs().find(|(k, _)| k == "params").unwrap().1;
            let params: serde_json::Value =
                serde_json::from_str(&crypto::decode_aes(&server_key, &encrypted).unwrap())
                    .unwrap();
            let cursors: HashMap<String, String> =
                serde_json::from_str(params["threadIdLocalMsgId"].as_str().unwrap()).unwrap();
            let status = forced_status.unwrap_or(if target.len() > max_target { 414 } else { 200 });
            captures
                .lock()
                .unwrap()
                .push((target.len(), cursors.clone(), status));
            let body = if status == 200 {
                let mut msgs: Vec<_> = cursors
                    .iter()
                    .map(|(thread, msg)| {
                        serde_json::json!({
                            "msgId": msg, "cliMsgId": msg, "msgType": "webchat",
                            "uidFrom": thread.split('_').next().unwrap(), "idTo": "0",
                            "ts": 1700000000, "content": "synthetic incoming text"
                        })
                    })
                    .collect();
                msgs.push(serde_json::json!({
                    "msgId": "901", "cliMsgId": "902", "msgType": "chat.delete",
                    "uidFrom": "20002", "idTo": "0", "ts": 1700000001,
                    "content": [{"clientDelMsgId": "3", "globalDelMsgId": "4", "type": 1}]
                }));
                let data = serde_json::json!({
                    "msgs": msgs,
                    "groupMsgs": [
                        {"msgId": "910", "cliMsgId": "911", "msgType": "webchat", "uidFrom": "30003", "idTo": "90009", "ts": 1700000002, "content": "group"},
                        {"msgId": "912", "cliMsgId": "913", "msgType": "chat.undo", "uidFrom": "30003", "idTo": "90009", "ts": 1700000003, "content": {"globalMsgId": 910, "cliMsgId": 911, "deleteMsg": 1, "srcId": 30003, "destId": 90009}}
                    ],
                    "pageMsgs": [{"msgId": "920", "cliMsgId": "921", "msgType": "webchat", "uidFrom": "40004", "idTo": "0", "ts": 1700000004, "content": "page"}],
                    "clearUnreads": [{"idTo": "40004", "lastMsgId": "920", "isGroup": 0}]
                });
                let inner = serde_json::json!({"error_code": 0, "data": data});
                serde_json::json!({"error_code": 0, "data": crypto::encode_aes(&server_key, &inner.to_string()).unwrap()}).to_string()
            } else {
                "synthetic HTTP failure".to_string()
            };
            let response = format!(
                "HTTP/1.1 {status} Test\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            socket.write_all(response.as_bytes()).await.unwrap();
        }
    });
    let mut session = crate::auth::ZaloSession {
        uid: "10001".into(),
        imei: "synthetic-imei".into(),
        secret_key: key,
        language: "vi".into(),
        user_agent: "test".into(),
        api_version: crate::version::ApiVersionInfo::default(),
        computer_name: String::new(),
        cookies: Vec::new(),
        login_info: crate::models::LoginInfo::default(),
        server_info: crate::models::ServerInfo::default(),
        zpw_chts_new: Vec::new(),
        zpw_ctrs_new: Vec::new(),
    };
    session.login_info.zpw_service_map_v3.conversation = vec![format!("http://{addr}")];
    Server {
        client: ZaloClient::from_session(session).unwrap(),
        requests,
        task,
    }
}

fn cursors(count: usize) -> HashMap<String, String> {
    (0..count)
        .map(|i| {
            (
                format!("{}_0", 1000000000000000000u64 + i as u64),
                format!("{}", 8000000000000000000u64 + i as u64),
            )
        })
        .collect()
}

#[tokio::test]
async fn preload_batches_preserve_every_cursor_and_response_category() {
    let server = server(6000, None).await;
    let cursors = cursors(150);
    let result = tokio::time::timeout(
        std::time::Duration::from_secs(10),
        server
            .client
            .get_last_messages_for_preview_with_cursors(&cursors),
    )
    .await
    .unwrap()
    .unwrap();
    let requests = server.requests.lock().unwrap();
    assert!(requests.len() > 1);
    assert!(
        requests
            .iter()
            .all(|(len, _, status)| *len <= 6000 && *status == 200)
    );
    let sent: HashMap<_, _> = requests.iter().flat_map(|(_, c, _)| c.clone()).collect();
    assert_eq!(sent, cursors);
    assert_eq!(requests.iter().map(|(_, c, _)| c.len()).sum::<usize>(), 150);
    assert_eq!(result.user_msgs.len(), 150);
    assert_eq!(result.group_msgs.len(), 1);
    assert_eq!(result.page_msgs.len(), 1);
    assert_eq!(result.undos.len(), 1);
    assert_eq!(result.deletes.len(), 1);
    assert_eq!(result.clear_unreads.len(), 1);
}

#[tokio::test]
async fn preload_splits_further_after_server_414() {
    let server = server(1000, None).await;
    let cursors = cursors(18);
    let result = server
        .client
        .get_last_messages_for_preview_with_cursors(&cursors)
        .await
        .unwrap();
    assert_eq!(result.user_msgs.len(), cursors.len());
    let requests = server.requests.lock().unwrap();
    assert!(requests.iter().any(|(_, _, code)| *code == 414));
    let successful: HashMap<_, _> = requests
        .iter()
        .filter(|(_, _, code)| *code == 200)
        .flat_map(|(_, c, _)| c.clone())
        .collect();
    assert_eq!(successful, cursors);
    assert!(requests.len() <= 2 * cursors.len() - 1);
}

#[tokio::test]
async fn preload_empty_map_still_fetches_latest_messages() {
    let server = server(6000, None).await;
    let result = server.client.get_last_messages_for_preview().await.unwrap();
    assert_eq!(result.page_msgs.len(), 1);
    assert_eq!(server.requests.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn preload_propagates_unrelated_and_unsplittable_errors() {
    for (count, status) in [(12, 500), (1, 414), (0, 414)] {
        let server = server(6000, Some(status)).await;
        let err = server
            .client
            .get_last_messages_for_preview_with_cursors(&cursors(count))
            .await
            .unwrap_err();
        assert!(matches!(err, ZaloError::Api { code: Some(c), .. } if c == i64::from(status)));
        assert_eq!(server.requests.lock().unwrap().len(), 1);
    }
}

#[tokio::test]
async fn preload_bounds_encoded_bytes_not_just_cursor_count() {
    let server = server(6000, None).await;
    let cursors: HashMap<_, _> = (0..8)
        .map(|i| {
            (
                format!("{}_0", 20000 + i),
                format!("{i}{}", "界\"\\".repeat(90)),
            )
        })
        .collect();
    let result = server
        .client
        .get_last_messages_for_preview_with_cursors(&cursors)
        .await
        .unwrap();
    assert_eq!(result.user_msgs.len(), 8);
    assert!(
        server
            .requests
            .lock()
            .unwrap()
            .iter()
            .all(|(n, _, s)| *n <= 6000 && *s == 200)
    );
}

#[tokio::test]
async fn preload_rejects_one_oversized_cursor_without_sending_it() {
    let server = server(6000, None).await;
    let cursors = HashMap::from([("20002_0".into(), "x".repeat(10_000))]);
    let err = server
        .client
        .get_last_messages_for_preview_with_cursors(&cursors)
        .await
        .unwrap_err();
    assert!(matches!(err, ZaloError::InvalidArgument(_)));
    assert!(server.requests.lock().unwrap().is_empty());
}
