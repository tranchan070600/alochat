use super::*;
use zalo_proto::models::{PollDetail, PollOption};

fn button(h: &Harness, text: &str) -> Pos2 {
    h.widgets
        .iter()
        .find(|(label, _)| label == text)
        .unwrap_or_else(|| panic!("missing {text}: {:?}", h.widgets))
        .1
        .center()
}

fn poll() -> Harness {
    let mut h = Harness::new(1);
    h.show_modals = true;
    h.preview = Some(preview::Capture::default());
    h.state.poll_details.insert(
        42,
        PollDetail {
            poll_id: 42,
            group_id: "synthetic-group".into(),
            question: "Chọn giờ họp tuần tới".into(),
            options: vec![
                PollOption {
                    content: "09:00".into(),
                    votes: 5,
                    voted: true,
                    ..Default::default()
                },
                PollOption {
                    content: "14:00".into(),
                    votes: 2,
                    ..Default::default()
                },
            ],
            is_closed: true,
            expired_time: 1,
            ..Default::default()
        },
    );
    h.state.modal = ModalKind::PollVoters {
        group_id: "synthetic-group".into(),
        poll_id: 42,
    };
    h.settle();
    h
}

#[test]
fn parity_poll_duplicate_cancel_never_sends_and_create_sends_only_new_draft() {
    let mut h = poll();
    h.preview
        .as_ref()
        .unwrap()
        .save("parity-poll-duplicate", h.screen_size);
    h.clear_commands();
    h.click(button(&h, "Nhân bản bình chọn"));
    h.settle();
    assert!(
        matches!(
            h.state.modal,
            ModalKind::CreatePoll {
                expired_days: 0,
                ..
            }
        ),
        "{:?}",
        h.state.modal
    );
    assert!(
        !std::iter::from_fn(|| h._commands.try_recv().ok())
            .any(|c| matches!(c, UiCommand::CreatePoll { .. }))
    );
    h.click(button(&h, "Hủy"));
    h.settle();
    assert!(matches!(h.state.modal, ModalKind::None));
    assert!(
        !std::iter::from_fn(|| h._commands.try_recv().ok())
            .any(|c| matches!(c, UiCommand::CreatePoll { .. }))
    );
    let p = h.state.poll_details[&42].clone();
    h.state.modal = crate::poll_draft::duplicate_poll("synthetic-group", &p);
    if let ModalKind::CreatePoll { question, .. } = &mut h.state.modal {
        *question = "Giờ họp đã chỉnh".into();
    }
    h.settle();
    h.clear_commands();
    h.click(button(&h, "Tạo bình chọn"));
    let sent: Vec<_> = std::iter::from_fn(|| h._commands.try_recv().ok())
        .filter_map(|c| {
            if let UiCommand::CreatePoll { group_id, options } = c {
                Some((group_id, options))
            } else {
                None
            }
        })
        .collect();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].0, "synthetic-group");
    assert_eq!(sent[0].1.question, "Giờ họp đã chỉnh");
    assert_eq!(sent[0].1.expired_time, 0);
}

#[test]
fn parity_activity_hides_hidden_contacts_and_renders_compact_and_scaled() {
    for scale in [1.0, theme::FONT_SCALE_MAX] {
        let mut h = Harness::new(0);
        h.screen_size = vec2(900.0, 700.0);
        h.show_modals = true;
        h.preview = Some(preview::Capture::default());
        theme::apply_theme_with_scale(&h.ctx, theme::ThemeMode::Dark, scale);
        h.state.contact_activity.loaded = true;
        for (uid, name) in [
            ("test-visible", "Đồng nghiệp kiểm thử"),
            ("test-hidden", "Hidden secret name"),
        ] {
            h.state.users.insert(
                uid.into(),
                zalo_store::DbUser {
                    uid: uid.into(),
                    display_name: name.into(),
                    is_friend: true,
                    ..Default::default()
                },
            );
        }
        h.state.conversations.push(DbConversation {
            thread_id: "test-hidden".into(),
            is_hidden: true,
            ..Default::default()
        });
        h.state.modal = ModalKind::ContactActivity;
        h.settle();
        assert!(
            h.text
                .iter()
                .any(|(s, _)| s.contains("Đồng nghiệp kiểm thử"))
        );
        assert!(!h.text.iter().any(|(s, _)| s.contains("Hidden secret")));
        let title = h
            .text
            .iter()
            .find(|(s, _)| s == "Đồng nghiệp kiểm thử")
            .unwrap()
            .1;
        assert!(
            title.left() < h.screen_size.x * 0.25,
            "contact title must align with the checkbox, not the center: {title:?}"
        );
        let p = button(&h, "Đóng");
        assert!(p.y < h.screen_size.y);
        h.preview.as_ref().unwrap().save(
            if scale == 1.0 {
                "parity-activity"
            } else {
                "parity-activity-scaled"
            },
            h.screen_size,
        );
    }
}

#[test]
fn parity_activity_cancel_confirmation_sends_nothing_and_batch_waits_for_result() {
    let mut h = Harness::new(0);
    h.show_modals = true;
    h.state.contact_activity.loaded = true;
    for uid in ["first", "second"] {
        h.state.users.insert(
            uid.into(),
            zalo_store::DbUser {
                uid: uid.into(),
                display_name: uid.into(),
                is_friend: true,
                ..Default::default()
            },
        );
    }
    h.state.modal = ModalKind::ContactActivity;
    h.settle();
    h.clear_commands();
    h.click(button(&h, "Chọn các mục đang hiện"));
    h.settle();
    h.click(button(&h, "Xóa bạn đã chọn..."));
    h.settle();
    assert!(h.state.contact_activity.confirming);
    assert!(h._commands.try_recv().is_err());
    h.click(button(&h, "Hủy"));
    h.settle();
    assert!(h._commands.try_recv().is_err());
    h.click(button(&h, "Xóa bạn đã chọn..."));
    h.settle();
    h.click(button(&h, "Xác nhận thực hiện"));
    h.settle();
    let sent: Vec<_> = std::iter::from_fn(|| h._commands.try_recv().ok()).collect();
    assert_eq!(sent.len(), 1);
    assert!(
        matches!(&sent[0],UiCommand::ApplyContactAction {thread,..} if thread.thread_id=="first")
    );
    h.click(button(&h, "Dừng các mục còn lại"));
    h.settle();
    assert!(
        h.state
            .contact_activity
            .batch
            .as_ref()
            .unwrap()
            .pending
            .is_empty()
    );
    assert!(h._commands.try_recv().is_err());
    let in_flight_id = h.state.contact_activity.request_id;
    h.state.modal = ModalKind::None;
    h.settle();
    h.state.contact_activity.loaded = false;
    h.state.modal = ModalKind::ContactActivity;
    h.settle();
    assert_eq!(h.state.contact_activity.request_id, in_flight_id);
    assert!(h._commands.try_recv().is_err());
}

#[test]
fn parity_archive_hides_locked_and_expired_rows_and_erase_requires_confirmation() {
    let mut h = Harness::new(0);
    h.show_modals = true;
    h.preview = Some(preview::Capture::default());
    h.state.removed_archive.loaded = true;
    h.state.removed_archive.messages = vec![
        DbMessage {
            id: 1,
            thread_id: "visible".into(),
            sender_name: "Liên hệ kiểm thử".into(),
            content_text: "Nội dung đã nhận trên máy".into(),
            is_recalled: true,
            ts: chrono::Utc::now().timestamp_millis(),
            ..Default::default()
        },
        DbMessage {
            id: 2,
            thread_id: "hidden".into(),
            content_text: "SECRET ARCHIVE".into(),
            is_recalled: true,
            ..Default::default()
        },
        DbMessage {
            id: 3,
            thread_id: "visible".into(),
            content_text: "EXPIRED ARCHIVE".into(),
            is_recalled: true,
            ttl: 1,
            ts: 1,
            ..Default::default()
        },
    ];
    h.state.conversations.push(DbConversation {
        thread_id: "hidden".into(),
        is_hidden: true,
        ..Default::default()
    });
    h.state.modal = ModalKind::RemovedArchive;
    h.settle();
    h.clear_commands();
    assert!(h.text.iter().any(|(s, _)| s.contains("Nội dung đã nhận")));
    assert!(
        !h.text
            .iter()
            .any(|(s, _)| s.contains("SECRET ARCHIVE") || s.contains("EXPIRED ARCHIVE"))
    );
    h.preview
        .as_ref()
        .unwrap()
        .save("parity-archive", h.screen_size);
    h.click(button(&h, "Dọn nội dung trong kho"));
    h.settle();
    h.click(button(&h, "Xóa nội dung cũ..."));
    h.settle();
    assert!(h._commands.try_recv().is_err());
    h.click(button(&h, "Hủy"));
    h.settle();
    assert!(h._commands.try_recv().is_err());
    h.click(button(&h, "Xóa nội dung cũ..."));
    h.settle();
    h.click(button(&h, "Xác nhận xóa nội dung"));
    h.settle();
    let sent: Vec<_> = std::iter::from_fn(|| h._commands.try_recv().ok()).collect();
    assert_eq!(sent.len(), 1);
    assert!(matches!(sent[0], UiCommand::EraseRemovedArchive { .. }));
}

#[test]
fn parity_activity_virtualizes_large_contact_lists() {
    let mut h = Harness::new(0);
    h.show_modals = true;
    h.state.contact_activity.loaded = true;
    for index in 0..1000 {
        let uid = format!("synthetic-{index:04}");
        h.state.users.insert(
            uid.clone(),
            zalo_store::DbUser {
                uid: uid.clone(),
                display_name: uid,
                is_friend: true,
                ..Default::default()
            },
        );
    }
    h.state.modal = ModalKind::ContactActivity;
    h.settle();
    let rendered = h.widgets.iter().filter(|(s, _)| s == "Mở chat").count();
    assert!(rendered > 0 && rendered < 20, "rendered {rendered} rows");
}

#[test]
fn parity_decline_reply_preserves_draft_and_never_sends_a_message() {
    let mut h = Harness::new(0);
    h.show_modals = true;
    let thread = ThreadKey::user("caller");
    h.state.drafts.entry(thread.clone()).or_default().text = "Bản nháp trước cuộc gọi".into();
    h.state.modal = ModalKind::IncomingCall(zalo_proto::models::VoipCallDetail {
        caller_id: Some("caller".into()),
        uid: "caller".into(),
        call_id: Some("synthetic-call".into()),
        ..Default::default()
    });
    h.settle();
    h.clear_commands();
    h.click(button(&h, "Từ chối và soạn trả lời"));
    h.settle();
    h.click(button(&h, "Mình sẽ nhắn lại sau nhé."));
    h.settle();
    let commands: Vec<_> = std::iter::from_fn(|| h._commands.try_recv().ok()).collect();
    assert!(commands.iter().any(|c| matches!(
        c,
        UiCommand::SendCallAction {
            action: crate::state::CallSignalingAction::Cancel,
            ..
        }
    )));
    assert!(
        !commands
            .iter()
            .any(|c| matches!(c, UiCommand::SendMessage { .. }))
    );
    assert!(
        h.state.drafts[&thread]
            .text
            .starts_with("Bản nháp trước cuộc gọi\n")
    );
    assert!(
        h.state.drafts[&thread]
            .text
            .ends_with("Mình sẽ nhắn lại sau nhé.")
    );
}
