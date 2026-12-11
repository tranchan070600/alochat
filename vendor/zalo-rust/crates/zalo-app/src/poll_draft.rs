//! Build an editable new poll without reusing server identity or votes.
use zalo_proto::models::PollDetail;

use crate::state::ModalKind;

pub(crate) fn duplicate_poll(group_id: &str, poll: &PollDetail) -> ModalKind {
    let mut options: Vec<String> = poll.options.iter().map(|o| o.content.clone()).collect();
    options.resize(options.len().max(2), String::new());
    ModalKind::CreatePoll {
        group_id: group_id.to_owned(),
        question: poll.question.clone(),
        options,
        allow_multi: poll.allow_multi_choices,
        allow_add_option: poll.allow_add_new_option,
        anonymous: poll.is_anonymous,
        expired_days: 0,
        is_hide_vote_preview: poll.is_hide_vote_preview,
        pin_to_board: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zalo_proto::models::PollOption;

    #[test]
    fn duplicate_closed_poll_is_an_editable_fresh_draft() {
        let poll = PollDetail {
            poll_id: 42,
            group_id: "stale-group".into(),
            question: "Lunch?".into(),
            options: vec![
                PollOption {
                    option_id: 99,
                    content: "Rice".into(),
                    votes: 8,
                    voted: true,
                    voters: vec!["old-voter".into()],
                },
                PollOption {
                    content: "Noodles".into(),
                    ..Default::default()
                },
            ],
            allow_multi_choices: true,
            allow_add_new_option: true,
            is_anonymous: true,
            is_hide_vote_preview: true,
            is_closed: true,
            expired_time: 1,
            ..Default::default()
        };
        let ModalKind::CreatePoll {
            group_id,
            question,
            mut options,
            allow_multi,
            allow_add_option,
            anonymous,
            expired_days,
            is_hide_vote_preview,
            pin_to_board,
        } = duplicate_poll("current-group", &poll)
        else {
            panic!("expected draft")
        };
        assert_eq!(group_id, "current-group");
        assert_eq!(question, "Lunch?");
        assert_eq!(options, ["Rice", "Noodles"]);
        assert!(allow_multi && allow_add_option && anonymous && is_hide_vote_preview);
        assert_eq!(expired_days, 0);
        assert!(!pin_to_board);
        options[0] = "Changed".into();
        assert_eq!(poll.options[0].content, "Rice");
    }

    #[test]
    fn empty_source_still_has_two_editable_choices() {
        let ModalKind::CreatePoll { options, .. } = duplicate_poll("g", &PollDetail::default())
        else {
            panic!("expected draft")
        };
        assert_eq!(options, ["", ""]);
    }
}
