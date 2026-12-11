//! Repeatable synthetic benchmark; never opens a real account database.
use std::time::Instant;
use zalo_store::{DbMessage, ZaloDb};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::env::temp_dir().join(format!(
        "alochat-benchmark-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default()
    ));
    std::fs::create_dir(&root)?;
    let db = ZaloDb::open(root.join("synthetic.db"))?;
    let messages: Vec<_> = (0..50_000)
        .map(|i| DbMessage {
            msg_id: format!("m{i}"),
            cli_msg_id: format!("m{i}"),
            thread_id: format!("t{}", i % 200),
            content_text: if i % 100 == 0 {
                format!("Hẹn cuộc họp dự án ngày mai {i}")
            } else {
                format!("Tin nhắn dữ liệu kiểm thử tổng hợp {i}")
            },
            is_self: i % 3 == 0,
            ts: 1_700_000_000_000 + i,
            ..Default::default()
        })
        .collect();
    db.upsert_messages_batch(&messages)?;
    let mut searches = Vec::new();
    let mut activities = Vec::new();
    for _ in 0..25 {
        let start = Instant::now();
        let found = db.search_all_messages("hen cuoc hop", 50)?;
        searches.push(start.elapsed().as_secs_f64() * 1000.0);
        assert_eq!(found.len(), 50);
        let start = Instant::now();
        let rows = db.local_message_activity()?;
        activities.push(start.elapsed().as_secs_f64() * 1000.0);
        assert_eq!(rows.len(), 200);
    }
    searches.sort_by(f64::total_cmp);
    activities.sort_by(f64::total_cmp);
    println!(
        "{}",
        serde_json::json!({"dataset":"synthetic only","profile":"dev, debug=0","messages":50000,"threads":200,"samples":25,
        "fts_ms":{"median":searches[12],"p95":searches[23],"max":searches[24]},
        "activity_ms":{"median":activities[12],"p95":activities[23],"max":activities[24]}})
    );
    drop(db);
    std::fs::remove_dir_all(&root)?;
    Ok(())
}
