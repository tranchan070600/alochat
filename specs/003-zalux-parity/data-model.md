# Data model / contracts
## Poll duplicate
PollDetail + current group ID -> CreatePoll draft. Copy question/option strings/policies only. At least two editable choices. Deadline reset, pin off. Conversion sends no command.
## Activity
Per account/thread: thread_id, thread_type, total, outgoing, incoming, last_message_ts. Count locally stored non-deleted messages. Exclude hidden threads. Missing row means no local history, not no real interaction. Async load/error/retry.
## Verified update
Versioned manifest: tag, OS, architecture, approved filename, byte size, SHA256. Signature covers canonical domain-separated fields. Embedded public key, never downloaded trust. Verify before persisting/installing. Bound size and timeout. Missing/invalid fields fail closed.
## Privacy
Background results bound to account. Archive/activity exclude locked hidden chats. Suppressing read receipts must not suppress websocket transport ACK, persistence or incoming processing.
