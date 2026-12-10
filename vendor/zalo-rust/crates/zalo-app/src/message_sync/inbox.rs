//! Nonblocking control delivery while history batches are downloading/importing.
//! Only metadata for the current request is retained; duplicates/status bursts
//! cannot crowd out batches. There is one receiver and no per-event spawned task.
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, Mutex},
};
use tokio::sync::Notify;

pub(super) const MAX_BATCHES: u64 = 10_000;
const MAX_QUEUED_BYTES: usize = 16 * 1024 * 1024;
type Event = (String, Value);

#[derive(Default)]
struct Pending {
    session: Option<String>,
    batches: BTreeMap<u32, (Value, usize)>,
    seen: BTreeSet<u32>,
    status: Option<(Value, usize)>,
    terminal: Option<Event>,
    error: Option<&'static str>,
    bytes: usize,
    closed: bool,
}

struct Shared {
    pending: Mutex<Pending>,
    ready: Notify,
    byte_limit: usize,
}

pub(super) struct Sender(Arc<Shared>);
pub(super) struct Receiver(Arc<Shared>);

pub(super) fn channel() -> (Sender, Receiver) {
    let shared = Arc::new(Shared {
        pending: Mutex::new(Pending::default()),
        ready: Notify::new(),
        byte_limit: MAX_QUEUED_BYTES,
    });
    (Sender(shared.clone()), Receiver(shared))
}

impl Sender {
    pub(super) fn send(&self, act: String, payload: Value) {
        let mut pending = self.0.pending.lock().unwrap_or_else(|e| e.into_inner());
        if pending.closed
            || pending.session.is_none()
            || payload.get("syncId").and_then(Value::as_str) != pending.session.as_deref()
            || pending.error.is_some()
            || pending.terminal.is_some()
        {
            return;
        }
        let terminal = match act.as_str() {
            "transfer_status" => {
                if payload.get("fromDevice").and_then(Value::as_i64) != Some(0) {
                    return;
                }
                (6..=10).contains(&payload.get("status").and_then(Value::as_i64).unwrap_or(0))
            }
            "transfer_error" => true,
            "upload_batch" => payload
                .get("err")
                .or_else(|| payload.get("errorCode"))
                .and_then(Value::as_i64)
                .is_some_and(|code| code != 0),
            _ => return,
        };
        let batch_index = if act == "upload_batch" && !terminal {
            match payload.get("idx").and_then(Value::as_u64) {
                Some(idx) if idx < MAX_BATCHES => {
                    if pending.seen.contains(&(idx as u32)) {
                        return;
                    }
                    Some(idx as u32)
                }
                _ => {
                    pending.error = Some("Số thứ tự đợt đồng bộ không hợp lệ. Hãy thử lại.");
                    self.0.ready.notify_one();
                    return;
                }
            }
        } else {
            None
        };
        // Replace informational status rather than charging each repeated update.
        if act == "transfer_status"
            && !terminal
            && let Some((_, bytes)) = pending.status.take()
        {
            pending.bytes -= bytes;
        }
        let bytes = payload.to_string().len();
        if bytes > self.0.byte_limit.saturating_sub(pending.bytes) {
            pending.error = Some(
                "Dữ liệu điều khiển đồng bộ vượt giới hạn bộ nhớ. Tin đã lưu được giữ nguyên; hãy thử lại.",
            );
        } else if terminal {
            pending.bytes += bytes;
            pending.terminal = Some((act, payload));
        } else if let Some(idx) = batch_index {
            pending.bytes += bytes;
            pending.seen.insert(idx);
            pending.batches.insert(idx, (payload, bytes));
        } else {
            pending.bytes += bytes;
            pending.status = Some((payload, bytes));
        }
        self.0.ready.notify_one();
    }
}

impl Receiver {
    /// Register before sending the request so its first response is never lost.
    pub(super) fn begin_session(&mut self, id: &str) {
        *self.0.pending.lock().unwrap_or_else(|e| e.into_inner()) = Pending {
            session: Some(id.into()),
            ..Pending::default()
        };
    }

    pub(super) async fn recv(&mut self) -> anyhow::Result<Event> {
        loop {
            {
                let mut pending = self.0.pending.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(error) = pending.error {
                    anyhow::bail!(error);
                }
                if let Some(event) = pending.terminal.take() {
                    pending.bytes -= event.1.to_string().len();
                    return Ok(event);
                }
                if let Some((_, (payload, bytes))) = pending.batches.pop_first() {
                    pending.bytes -= bytes;
                    return Ok(("upload_batch".into(), payload));
                }
                if let Some((payload, bytes)) = pending.status.take() {
                    pending.bytes -= bytes;
                    return Ok(("transfer_status".into(), payload));
                }
            }
            // notify_one retains a permit when delivery races with this await.
            self.0.ready.notified().await;
        }
    }
}

impl Drop for Receiver {
    fn drop(&mut self) {
        *self.0.pending.lock().unwrap_or_else(|e| e.into_inner()) = Pending {
            closed: true,
            ..Pending::default()
        };
    }
}

#[cfg(test)]
mod tests;
