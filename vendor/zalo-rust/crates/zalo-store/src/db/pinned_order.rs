use super::*;

pub(super) const KEY: &str = "conversation_pin_order_v1";

pub(super) fn list_conversations(conn: &Connection) -> Result<Vec<DbConversation>> {
    let sql = format!(
        "SELECT {CONVERSATION_COLUMNS} FROM conversations \
        ORDER BY is_pinned DESC, last_msg_ts DESC, title COLLATE NOCASE ASC"
    );
    let mut stmt = conn.prepare(&sql)?;
    let mut conversations = collect_rows(stmt.query_map([], map_conversation_row)?)?;
    let raw: Option<String> = conn
        .query_row("SELECT value FROM kv_meta WHERE key = ?1", [KEY], |row| {
            row.get(0)
        })
        .optional()?;
    if let Some(raw) = raw {
        // A damaged/older preference must not prevent the conversation list loading.
        let order: Vec<(String, i32)> = serde_json::from_str(&raw).unwrap_or_default();
        let ranks: HashMap<_, _> = order
            .into_iter()
            .enumerate()
            .map(|(index, key)| (key, index))
            .collect();
        conversations.sort_by_key(|c| {
            (
                !c.is_pinned,
                if c.is_pinned {
                    ranks
                        .get(&(c.thread_id.clone(), c.thread_type))
                        .copied()
                        .unwrap_or(usize::MAX)
                } else {
                    usize::MAX
                },
            )
        });
    }
    Ok(conversations)
}

impl ZaloDb {
    /// Move one pin relative to another without changing membership or message timestamps.
    /// Computing and storing the complete order in one transaction preserves hidden/filtered pins.
    pub fn move_pinned_conversation(
        &self,
        source: (&str, i32),
        target: (&str, i32),
        before: bool,
    ) -> Result<bool> {
        if source == target {
            return Ok(false);
        }
        let mut conn = self.lock()?;
        let tx = conn.transaction()?;
        let mut order: Vec<(String, i32)> = list_conversations(&tx)?
            .into_iter()
            .filter(|c| c.is_pinned)
            .map(|c| (c.thread_id, c.thread_type))
            .collect();
        let original = order.clone();
        let Some(source_index) = order
            .iter()
            .position(|(id, kind)| (id.as_str(), *kind) == source)
        else {
            return Ok(false);
        };
        if !order
            .iter()
            .any(|(id, kind)| (id.as_str(), *kind) == target)
        {
            return Ok(false);
        }
        let moved = order.remove(source_index);
        let target_index = order
            .iter()
            .position(|(id, kind)| (id.as_str(), *kind) == target)
            .expect("validated target");
        order.insert(target_index + usize::from(!before), moved);
        if order == original {
            return Ok(false);
        }
        tx.execute(
            "INSERT INTO kv_meta (key, value) VALUES (?1, ?2) \
            ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![KEY, serde_json::to_string(&order)?],
        )?;
        tx.commit()?;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seed(db: &ZaloDb) {
        for (id, kind, pinned, hidden, timestamp) in [
            ("shared", 0, true, false, 400),
            ("shared", 1, true, false, 300),
            ("hidden", 0, true, true, 200),
            ("last", 0, true, false, 100),
            ("ordinary", 0, false, false, 1000),
        ] {
            db.upsert_conversation(&DbConversation {
                thread_id: id.into(),
                thread_type: kind,
                title: id.into(),
                is_pinned: pinned,
                is_hidden: hidden,
                last_msg_ts: timestamp,
                ..Default::default()
            })
            .unwrap();
        }
    }

    fn keys(db: &ZaloDb) -> Vec<(String, i32)> {
        db.list_conversations()
            .unwrap()
            .into_iter()
            .map(|c| (c.thread_id, c.thread_type))
            .collect()
    }

    #[test]
    fn pinned_order_survives_database_reopen_and_new_messages() {
        let path = std::env::temp_dir().join(format!(
            "alochat-pin-order-{}-{}.sqlite",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let db = ZaloDb::open(&path).unwrap();
        seed(&db);
        assert!(
            db.move_pinned_conversation(("shared", 0), ("last", 0), false)
                .unwrap()
        );
        let expected = vec![
            ("shared".into(), 1),
            ("hidden".into(), 0),
            ("last".into(), 0),
            ("shared".into(), 0),
            ("ordinary".into(), 0),
        ];
        assert_eq!(keys(&db), expected);
        drop(db);
        let db = ZaloDb::open(&path).unwrap();
        assert_eq!(keys(&db), expected);
        let mut updated = db.get_conversation("shared", 0).unwrap().unwrap();
        updated.last_msg_ts = 50_000;
        db.upsert_conversation(&updated).unwrap();
        assert_eq!(keys(&db), expected);
        assert!(db.get_conversation("shared", 0).unwrap().unwrap().is_pinned);
        drop(db);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn pinned_moves_preserve_unseen_pins_and_are_isolated_per_account() {
        let db = ZaloDb::open_in_memory().unwrap();
        let other = ZaloDb::open_in_memory().unwrap();
        seed(&db);
        seed(&other);
        let untouched = keys(&other);
        assert!(
            db.move_pinned_conversation(("last", 0), ("shared", 1), true)
                .unwrap()
        );
        assert_eq!(
            keys(&db),
            vec![
                ("shared".into(), 0),
                ("last".into(), 0),
                ("shared".into(), 1),
                ("hidden".into(), 0),
                ("ordinary".into(), 0)
            ]
        );
        assert_eq!(keys(&other), untouched);
        assert!(db.get_conversation("hidden", 0).unwrap().unwrap().is_hidden);
        db.bulk_sync_pins(&[
            ("shared".into(), 0),
            ("shared".into(), 1),
            ("hidden".into(), 0),
            ("last".into(), 0),
        ])
        .unwrap();
        assert_eq!(keys(&db)[1], ("last".into(), 0));
    }

    #[test]
    fn invalid_pin_moves_and_damaged_preferences_do_not_change_membership() {
        let db = ZaloDb::open_in_memory().unwrap();
        seed(&db);
        let original = keys(&db);
        for (source, target) in [
            (("shared", 0), ("ordinary", 0)),
            (("ordinary", 0), ("shared", 0)),
            (("missing", 0), ("last", 0)),
            (("last", 0), ("last", 0)),
        ] {
            assert!(!db.move_pinned_conversation(source, target, true).unwrap());
        }
        assert!(db.get_kv(KEY).unwrap().is_none());
        db.set_kv(KEY, "invalid json").unwrap();
        assert_eq!(keys(&db), original);
        db.set_pinned("last", 0, false).unwrap();
        assert!(
            !db.move_pinned_conversation(("last", 0), ("shared", 0), true)
                .unwrap()
        );
        assert!(!db.get_conversation("last", 0).unwrap().unwrap().is_pinned);
    }
}
