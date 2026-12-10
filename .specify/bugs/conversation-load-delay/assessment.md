# Bug Assessment: Conversation selection loads incompletely

- **Created**: 2026-12-10
- **Source**: user report, both personal and group chats
- **Verdict**: valid latency/retry defects; original account incident not yet reproduced
- **Severity**: medium

## Symptom

Selecting a chat sometimes leaves avatar/content incomplete until another chat is selected and the user returns.

## Evidence and causes

- `runtime.rs::SelectConversation` emits the local page immediately, but its background work awaits unread acknowledgements before missing user profiles, then pins, media preview/files/links and group boards before recent group/cloud history. Independent slow endpoints delay visible content.
- `spawn_load_image` gives avatars the same ten permits as attachment images. Slow attachments can queue avatars behind them.
- `ImageFailed` records a 30-second cooldown. The idle authenticated UI has no wake-up at that cooldown; a visible failed image is retried only on a later unrelated frame, such as selecting another chat.
- Selection refreshes have no request generation check. A slow previous selection can publish a page/scroll instruction after a newer selection of the same chat.

## Remediation

Run profile, history, receipt and ancillary loads independently; publish messages before awaiting receipts. Keep existing group/cloud API scope. Guard selection snapshots against superseded requests. Reserve a bounded avatar image queue and schedule a repaint when failed images become retryable. Preserve cached content, drafts, hidden-chat restrictions and account-scoped event routing.

## Verification

Use synthetic data and loopback media/history responses to cover blocked secondary requests, avatar queue saturation, retry wake-up and superseded selection. Run affected UI/runtime regressions. Do not send messages or claim real-account incident reproduction.
