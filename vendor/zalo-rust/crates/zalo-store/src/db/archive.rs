use super::*;

impl ZaloDb {
    /// Existing locally retained content only; hidden and expired messages stay excluded.
    pub fn local_removed_messages(
        &self,
        before: Option<(i64, i64)>,
        limit: usize,
        now_ms: i64,
    ) -> Result<Vec<DbMessage>> {
        let (ts, id) = before.unwrap_or((i64::MAX, i64::MAX));
        let conn = self.lock()?;
        let sql = format!(
            "SELECT {MESSAGE_COLUMNS_M} FROM messages m
            WHERE (m.is_recalled != 0 OR m.is_deleted != 0)
              AND m.extra_json != '{{\"alochat_archive_erased\":true}}'
              AND (m.ts < ?1 OR (m.ts = ?1 AND m.id < ?2))
              AND (m.ttl <= 0 OR m.ts + m.ttl * 1000 > ?3)
              AND NOT EXISTS (SELECT 1 FROM conversations c WHERE c.thread_id=m.thread_id
                  AND c.thread_type=m.thread_type AND c.is_hidden != 0)
            ORDER BY m.ts DESC,m.id DESC LIMIT ?4"
        );
        let mut stmt = conn.prepare(&sql)?;
        collect_rows(stmt.query_map(
            params![ts, id, now_ms, limit.clamp(1, 100) as i64],
            map_message_row,
        )?)
    }

    /// Clears retained bodies, keeping a tombstone so a later history replay cannot restore them.
    /// This does not delete normal conversations, locked hidden threads, or downloaded files.
    pub fn erase_local_removed_before(&self, cutoff_ms: i64) -> Result<usize> {
        let mut conn = self.lock()?;
        let tx = conn.transaction()?;
        let ids: Vec<i64> = {
            let mut stmt = tx.prepare(
                "SELECT m.id FROM messages m
                WHERE (m.is_recalled != 0 OR m.is_deleted != 0) AND m.ts < ?1
                  AND m.extra_json != '{\"alochat_archive_erased\":true}'
                  AND NOT EXISTS (SELECT 1 FROM conversations c WHERE c.thread_id=m.thread_id
                      AND c.thread_type=m.thread_type AND c.is_hidden != 0)",
            )?;
            collect_rows(stmt.query_map([cutoff_ms], |r| r.get(0))?)?
        };
        for id in &ids {
            tx.execute(
                "UPDATE messages SET content_text='',content_json='',quote_json=NULL,
                reactions_json='[]',extra_json='{\"alochat_archive_erased\":true}' WHERE id=?1",
                [id],
            )?;
            tx.execute("DELETE FROM messages_fts WHERE rowid=?1", [id])?;
        }
        tx.commit()?;
        Ok(ids.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn archive_erasure_survives_duplicate_client_id_merge() {
        for server_cli in ["server-cli", "msg_server"] {
            let db = ZaloDb::open_in_memory().unwrap();
            let server = DbMessage {
                msg_id: "server".into(),
                cli_msg_id: server_cli.into(),
                thread_id: "synthetic".into(),
                ts: 10,
                content_text: "retained body".into(),
                is_recalled: true,
                ..Default::default()
            };
            let local = DbMessage {
                msg_id: String::new(),
                cli_msg_id: "local-cli".into(),
                is_recalled: false,
                ..server.clone()
            };
            db.upsert_message(&server).unwrap();
            db.upsert_message(&local).unwrap();
            assert_eq!(db.erase_local_removed_before(50).unwrap(), 1);
            db.upsert_message(&DbMessage {
                msg_id: "server".into(),
                content_text: "replayed body".into(),
                ..local
            })
            .unwrap();
            assert!(
                db.local_removed_messages(None, 100, 100)
                    .unwrap()
                    .is_empty()
            );
            let conn = db.lock().unwrap();
            let rows: (i64, String, String) = conn
                .query_row(
                    "SELECT COUNT(*),content_text,extra_json FROM messages",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .unwrap();
            assert_eq!(
                rows,
                (1, String::new(), "{\"alochat_archive_erased\":true}".into())
            );
            let leaked: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM messages_fts WHERE messages_fts MATCH 'body'",
                    [],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(leaked, 0);
        }
    }

    #[test]
    fn archive_erasure_is_scoped_and_history_replay_does_not_restore_body() {
        let db = ZaloDb::open_in_memory().unwrap();
        let original = DbMessage {
            msg_id: "old".into(),
            cli_msg_id: "old".into(),
            thread_id: "u".into(),
            ts: 10,
            content_text: "retained text".into(),
            content_json: "{\"title\":\"retained\"}".into(),
            extra_json: "{\"url\":\"https://example.invalid\"}".into(),
            is_recalled: true,
            ..Default::default()
        };
        for message in [
            original.clone(),
            DbMessage {
                msg_id: "normal".into(),
                cli_msg_id: "normal".into(),
                is_recalled: false,
                ..original.clone()
            },
            DbMessage {
                msg_id: "new".into(),
                cli_msg_id: "new".into(),
                ts: 100,
                ..original.clone()
            },
            DbMessage {
                msg_id: "hidden".into(),
                cli_msg_id: "hidden".into(),
                thread_id: "secret".into(),
                ..original.clone()
            },
        ] {
            db.upsert_message(&message).unwrap();
        }
        db.upsert_conversation(&DbConversation {
            thread_id: "secret".into(),
            is_hidden: true,
            ..Default::default()
        })
        .unwrap();
        assert_eq!(db.erase_local_removed_before(50).unwrap(), 1);
        // The replay arrives with the original body/extra data and stale recall state.
        db.upsert_message(&DbMessage {
            is_recalled: false,
            ..original
        })
        .unwrap();
        let rows = db.local_removed_messages(None, 100, 200).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].msg_id, "new");
        let conn = db.lock().unwrap();
        let erased: (String, String, String) = conn
            .query_row(
                "SELECT content_text,content_json,extra_json FROM messages WHERE msg_id='old'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap();
        assert_eq!(
            erased,
            (
                String::new(),
                String::new(),
                "{\"alochat_archive_erased\":true}".into()
            )
        );
        for id in ["normal", "hidden"] {
            let body: String = conn
                .query_row(
                    "SELECT content_text FROM messages WHERE msg_id=?1",
                    [id],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(body, "retained text");
        }
    }
    #[test]
    fn removed_archive_paginates_and_excludes_hidden_expired_and_normal_messages() {
        let db = ZaloDb::open_in_memory().unwrap();
        for (id, thread, ts, recalled, deleted, ttl) in [
            ("a", "u", 10000, true, false, 0),
            ("b", "u", 10000, false, true, 0),
            ("c", "secret", 11000, true, false, 0),
            ("d", "u", 1, true, false, 1),
            ("e", "u", 12000, false, false, 0),
        ] {
            db.upsert_message(&DbMessage {
                msg_id: id.into(),
                cli_msg_id: id.into(),
                thread_id: thread.into(),
                ts,
                is_recalled: recalled,
                is_deleted: deleted,
                ttl,
                content_text: "synthetic retained text".into(),
                ..Default::default()
            })
            .unwrap();
        }
        db.upsert_conversation(&DbConversation {
            thread_id: "secret".into(),
            is_hidden: true,
            ..Default::default()
        })
        .unwrap();
        let first = db.local_removed_messages(None, 1, 20000).unwrap();
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].msg_id, "b");
        let second = db
            .local_removed_messages(Some((first[0].ts, first[0].id)), 100, 20000)
            .unwrap();
        assert_eq!(second.len(), 1);
        assert_eq!(second[0].msg_id, "a");
    }
}
