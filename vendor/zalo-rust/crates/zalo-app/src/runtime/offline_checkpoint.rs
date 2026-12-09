//! Offline-page progress must never be inferred from a newer live message.
use super::{ZaloDb, is_numeric_id_newer, ws_queue_kv_key};

fn page_key(cmd: u16) -> String {
    // Legacy ws_q_*_action and last_*_msg_id may already have skipped gaps.
    // Start one server-available replay instead of migrating those unsafe values.
    format!("ws_offline_{cmd}_action_v1")
}

pub(super) fn resume_cursor(db: &ZaloDb, cmd: u16, sub_cmd: u8) -> Option<String> {
    let key = if matches!(cmd, 510 | 511) {
        page_key(cmd)
    } else {
        ws_queue_kv_key(cmd, sub_cmd)
    };
    db.get_kv(&key)
        .ok()
        .flatten()
        .filter(|s| !s.trim().is_empty())
}

pub(super) fn commit_page(db: &ZaloDb, cmd: u16, action_id: &str) -> zalo_store::Result<()> {
    if matches!(cmd, 510 | 511) {
        let key = page_key(cmd);
        let current = db.get_kv(&key)?;
        if is_numeric_id_newer(action_id, current.as_deref()) {
            db.set_kv(&key, action_id)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::maybe_update_cursor_kv;

    #[test]
    fn newer_live_and_legacy_cursors_cannot_skip_an_offline_gap() {
        let db = ZaloDb::open_in_memory().unwrap();
        commit_page(&db, 510, "100").unwrap();
        for key in [
            "ws_q_501_0",
            "ws_q_510_1",
            "ws_q_510_action",
            "last_user_msg_id",
        ] {
            maybe_update_cursor_kv(&db, key, "900");
        }
        // A reconnect must replay the gap after 100, even if live item 900 arrived.
        assert_eq!(resume_cursor(&db, 510, 1).as_deref(), Some("100"));
        commit_page(&db, 510, "200").unwrap();
        assert_eq!(resume_cursor(&db, 510, 1).as_deref(), Some("200"));
    }

    #[test]
    fn upgrade_does_not_trust_legacy_live_or_message_id_fallbacks() {
        let db = ZaloDb::open_in_memory().unwrap();
        for key in [
            "ws_q_510_action",
            "ws_q_510_1",
            "last_user_msg_id",
            "ws_q_511_action",
            "ws_q_511_1",
            "last_group_msg_id",
        ] {
            db.set_kv(key, "9999").unwrap();
        }
        assert_eq!(resume_cursor(&db, 510, 1), None);
        assert_eq!(resume_cursor(&db, 511, 1), None);
    }

    #[test]
    fn page_progress_is_monotonic_and_separate_for_user_and_group_queues() {
        let db = ZaloDb::open_in_memory().unwrap();
        commit_page(&db, 510, "200").unwrap();
        commit_page(&db, 511, "300").unwrap();
        commit_page(&db, 510, "150").unwrap();
        commit_page(&db, 510, " ").unwrap();
        assert_eq!(resume_cursor(&db, 510, 0).as_deref(), Some("200"));
        assert_eq!(resume_cursor(&db, 511, 1).as_deref(), Some("300"));
        db.set_kv("ws_q_610_1", "400").unwrap();
        assert_eq!(resume_cursor(&db, 610, 1).as_deref(), Some("400"));
    }

    #[test]
    fn replayed_messages_are_upserted_once_and_progress_survives_reopen() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("alochat-offline-{}-{nonce}.db", std::process::id()));
        {
            let db = ZaloDb::open(&path).unwrap();
            let message = zalo_store::DbMessage {
                thread_id: "peer".into(),
                msg_id: "150".into(),
                cli_msg_id: "151".into(),
                content_text: "synthetic text".into(),
                ts: 1700000000000,
                ..Default::default()
            };
            db.upsert_messages_batch(std::slice::from_ref(&message))
                .unwrap();
            db.upsert_messages_batch(&[message]).unwrap();
            commit_page(&db, 510, "200").unwrap();
        }
        {
            let db = ZaloDb::open(&path).unwrap();
            assert_eq!(resume_cursor(&db, 510, 1).as_deref(), Some("200"));
            assert_eq!(db.get_messages("peer", 0, 10, None).unwrap().len(), 1);
        }
        std::fs::remove_file(path).unwrap();
    }
}
