//! Local-history aggregates. These are not server-wide relationship statistics.
use super::*;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DbThreadActivity {
    pub thread_id: String,
    pub thread_type: i32,
    pub total: i64,
    pub outgoing: i64,
    pub incoming: i64,
    pub last_message_ts: i64,
}

impl ZaloDb {
    /// Aggregate in one query, excluding hidden conversations before returning any metadata.
    pub fn local_message_activity(&self) -> Result<Vec<DbThreadActivity>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare(
            "SELECT m.thread_id, m.thread_type, COUNT(*),
                    SUM(CASE WHEN m.is_self != 0 THEN 1 ELSE 0 END),
                    SUM(CASE WHEN m.is_self = 0 THEN 1 ELSE 0 END), MAX(m.ts)
             FROM messages m WHERE m.is_deleted = 0
               AND NOT EXISTS (SELECT 1 FROM conversations c
                   WHERE c.thread_id = m.thread_id AND c.thread_type = m.thread_type
                     AND c.is_hidden != 0)
             GROUP BY m.thread_id, m.thread_type ORDER BY m.thread_type, m.thread_id",
        )?;
        collect_rows(stmt.query_map([], |row| {
            Ok(DbThreadActivity {
                thread_id: row.get(0)?,
                thread_type: row.get(1)?,
                total: row.get(2)?,
                outgoing: row.get(3)?,
                incoming: row.get(4)?,
                last_message_ts: row.get(5)?,
            })
        })?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_activity_separates_thread_kinds_and_excludes_hidden_and_deleted() {
        let db = ZaloDb::open_in_memory().unwrap();
        for (id, kind, ts, is_self, is_deleted) in [
            ("a", 0, 1000, true, false),
            ("b", 0, 2000, false, false),
            ("c", 1, 3000, false, false),
            ("d", 0, 9000, false, true),
        ] {
            db.upsert_message(&DbMessage {
                msg_id: id.into(),
                cli_msg_id: id.into(),
                thread_id: "same".into(),
                thread_type: kind,
                ts,
                is_self,
                is_deleted,
                content_text: "synthetic".into(),
                ..Default::default()
            })
            .unwrap();
        }
        let rows = db.local_message_activity().unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(
            (
                rows[0].total,
                rows[0].incoming,
                rows[0].outgoing,
                rows[0].last_message_ts
            ),
            (2, 1, 1, 2000)
        );
        assert_eq!((rows[1].thread_type, rows[1].total), (1, 1));
        db.upsert_conversation(&DbConversation {
            thread_id: "same".into(),
            thread_type: 0,
            is_hidden: true,
            ..Default::default()
        })
        .unwrap();
        let rows = db.local_message_activity().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].thread_type, 1);
    }
}
