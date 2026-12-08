# Implementation plan

Use existing egui/Rust controls without new dependencies. Bound the resizable panel's content so child minimum sizes cannot rewrite its width. Render an avatar-only list below the compact threshold. Add a thread-specific, one-shot composer focus request consumed after TextEdit rendering. Use the conversation ScrollArea's measured offset to display a floating return-to-top control and reset only that scroll area.

Tests drive real egui frames, pointer events and typing with synthetic conversations and a test-only RuntimeHandle that captures commands without account/network/storage workers. Reuse the existing Windows toolchain and release packaging. Record bug reports and verification locally; keep the current installation untouched.

The subsequently requested pinned reordering uses a typed egui drag payload and insertion indicator, a local runtime command, and an atomic key-value preference inside each existing account database. Conversation-list refreshes apply saved pin ranks before falling back to the existing recency ordering. No database schema or server pin-membership change is needed. Test durable reload and filtering/account isolation in addition to actual row gestures. The initial release build was stopped when scope expanded; the final installer must include all four requests.
