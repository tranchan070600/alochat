//! Account-local contact management state and deterministic filtering.
use crate::state::{AppState, ThreadKey};
use std::collections::{HashMap, HashSet, VecDeque};
use zalo_store::{DbThreadActivity, fold_vietnamese};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ActivityFilter {
    #[default]
    All,
    NoHistory,
    UnderTen,
    Inactive90,
    Inactive180,
    Inactive365,
}
impl ActivityFilter {
    pub fn matches(self, stats: &DbThreadActivity, now: i64) -> bool {
        match self {
            Self::All => true,
            Self::NoHistory => stats.total == 0,
            Self::UnderTen => stats.total > 0 && stats.total < 10,
            _ => {
                let days: i64 = match self {
                    Self::Inactive90 => 90,
                    Self::Inactive180 => 180,
                    _ => 365,
                };
                stats.total > 0
                    && stats.last_message_ts > 0
                    && stats.last_message_ts <= now.saturating_sub(days * 86_400_000)
            }
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "Mọi mức tương tác",
            Self::NoHistory => "Chưa có tin trên máy",
            Self::UnderTen => "Dưới 10 tin trên máy",
            Self::Inactive90 => "Không có tin trong 90 ngày",
            Self::Inactive180 => "Không có tin trong 180 ngày",
            Self::Inactive365 => "Không có tin trong 365 ngày",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ActivitySort {
    #[default]
    Name,
    Least,
    Most,
    Oldest,
    Newest,
}
impl ActivitySort {
    pub fn label(self) -> &'static str {
        match self {
            Self::Name => "Tên A-Z",
            Self::Least => "Ít tin nhất",
            Self::Most => "Nhiều tin nhất",
            Self::Oldest => "Tương tác cũ nhất",
            Self::Newest => "Tương tác mới nhất",
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ActivityState {
    pub loading: bool,
    pub loaded: bool,
    pub error: Option<String>,
    pub request_id: u64,
    pub stats: HashMap<ThreadKey, DbThreadActivity>,
    pub filter: ActivityFilter,
    pub sort: ActivitySort,
    pub query: String,
    pub groups: bool,
    pub label: Option<String>,
    pub selected: HashSet<ThreadKey>,
    pub confirming: bool,
    pub batch: Option<ActivityBatch>,
}

#[derive(Debug, Clone, Default)]
pub struct ActivityBatch {
    pub pending: VecDeque<ThreadKey>,
    pub in_flight: Option<ThreadKey>,
    pub completed: usize,
    pub failures: Vec<String>,
    pub stopped: bool,
}

impl ActivityState {
    pub fn busy(&self) -> bool {
        self.batch
            .as_ref()
            .is_some_and(|b| b.in_flight.is_some() || !b.pending.is_empty())
    }
    pub fn next_action(&mut self) -> Option<crate::state::UiCommand> {
        let batch = self.batch.as_mut()?;
        if batch.stopped || batch.in_flight.is_some() {
            return None;
        }
        let thread = batch.pending.pop_front()?;
        batch.in_flight = Some(thread.clone());
        Some(crate::state::UiCommand::ApplyContactAction {
            request_id: self.request_id,
            thread,
        })
    }
    pub fn stop_batch(&mut self) {
        if let Some(batch) = &mut self.batch {
            batch.stopped = true;
            batch.pending.clear();
        }
    }
    pub fn complete_action(&mut self, thread: &ThreadKey, result: Result<(), String>) -> bool {
        let Some(batch) = &mut self.batch else {
            return false;
        };
        if batch.in_flight.as_ref() != Some(thread) {
            return false;
        }
        batch.in_flight = None;
        match result {
            Ok(()) => {
                batch.completed += 1;
                self.selected.remove(thread);
            }
            Err(error) => batch
                .failures
                .push(format!("{}: {error}", thread.thread_id)),
        }
        true
    }
}

#[derive(Debug, Clone)]
pub struct ActivityRow {
    pub thread: ThreadKey,
    pub name: String,
    pub stats: DbThreadActivity,
}

pub fn rows(state: &AppState, now: i64) -> Vec<ActivityRow> {
    let manager = &state.contact_activity;
    let hidden: HashSet<_> = state
        .conversations
        .iter()
        .filter(|c| c.is_hidden)
        .map(|c| ThreadKey::from_db(&c.thread_id, c.thread_type))
        .collect();
    let candidates: Vec<(ThreadKey, String)> = if manager.groups {
        state
            .groups
            .values()
            .map(|g| (ThreadKey::group(&g.group_id), g.name.clone()))
            .collect()
    } else {
        state
            .users
            .values()
            .filter(|u| u.is_friend && u.uid != state.self_uid)
            .map(|u| {
                (
                    ThreadKey::user(&u.uid),
                    state.user_display_label(&u.uid, &u.display_name),
                )
            })
            .collect()
    };
    let query = fold_vietnamese(manager.query.trim());
    let mut result: Vec<_> = candidates
        .into_iter()
        .filter_map(|(thread, name)| {
            if hidden.contains(&thread) || !fold_vietnamese(&name).contains(&query) {
                return None;
            }
            if let Some(label) = &manager.label {
                let matches = state.conversations.iter().any(|c| {
                    c.thread_id == thread.thread_id
                        && c.thread_type == thread.db_type()
                        && AppState::conversation_label_ids(c).contains(label)
                });
                let prefix = if manager.groups { "g" } else { "u" };
                let encoded = format!("{}_{}", thread.db_type(), thread.thread_id);
                let listed = state
                    .labels
                    .iter()
                    .find(|l| &l.id == label)
                    .is_some_and(|l| {
                        l.conversations.iter().any(|id| {
                            id == &thread.thread_id
                                || id == &format!("{prefix}{}", thread.thread_id)
                                || id == &encoded
                        })
                    });
                if !matches && !listed {
                    return None;
                }
            }
            let stats = manager.stats.get(&thread).cloned().unwrap_or_default();
            manager.filter.matches(&stats, now).then_some(ActivityRow {
                thread,
                name,
                stats,
            })
        })
        .collect();
    result.sort_by(|a, b| {
        let primary = match manager.sort {
            ActivitySort::Name => std::cmp::Ordering::Equal,
            ActivitySort::Least => a.stats.total.cmp(&b.stats.total),
            ActivitySort::Most => b.stats.total.cmp(&a.stats.total),
            ActivitySort::Oldest => a.stats.last_message_ts.cmp(&b.stats.last_message_ts),
            ActivitySort::Newest => b.stats.last_message_ts.cmp(&a.stats.last_message_ts),
        };
        primary
            .then_with(|| fold_vietnamese(&a.name).cmp(&fold_vietnamese(&b.name)))
            .then_with(|| a.thread.thread_id.cmp(&b.thread.thread_id))
    });
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn batch_requires_one_result_before_next_and_cancel_stops_pending_actions() {
        let a = ThreadKey::user("a");
        let b = ThreadKey::group("b");
        let mut manager = ActivityState {
            request_id: 7,
            batch: Some(ActivityBatch {
                pending: vec![a.clone(), b.clone()].into(),
                ..Default::default()
            }),
            ..Default::default()
        };
        assert!(manager.next_action().is_some());
        assert!(manager.next_action().is_none());
        assert!(!manager.complete_action(&b, Ok(())));
        manager.stop_batch();
        assert!(manager.complete_action(&a, Ok(())));
        assert!(manager.next_action().is_none());
        assert!(!manager.busy());
        assert_eq!(manager.batch.as_ref().unwrap().completed, 1);
    }
    #[test]
    fn unknown_history_is_not_inactivity_and_thresholds_are_explicit() {
        let now = 2_000_000_000_000;
        assert!(ActivityFilter::NoHistory.matches(&DbThreadActivity::default(), now));
        assert!(!ActivityFilter::Inactive90.matches(&DbThreadActivity::default(), now));
        let mut s = DbThreadActivity {
            total: 9,
            last_message_ts: now - 90 * 86_400_000,
            ..Default::default()
        };
        assert!(ActivityFilter::Inactive90.matches(&s, now));
        assert!(ActivityFilter::UnderTen.matches(&s, now));
        s.total = 10;
        assert!(!ActivityFilter::UnderTen.matches(&s, now));
        s.last_message_ts = now + 1;
        assert!(!ActivityFilter::Inactive90.matches(&s, now));
    }
}
