# Bug Assessment: Composer More menu lacks action icons

- Slug: composer-overflow-icons (derived from the report)
- Created: 2026-12-10
- Source: user screenshots of the composer More menu and conversation context menu
- Verdict: valid
- Severity: low — actions are harder to scan and inconsistent with existing menus.

## Reproduction and cause

Open a chat with the compact composer toolbar and click More above the text editor. Most actions are plain `ui.button`/`Button::new` rows, while only newly overflowed picker actions use `ui/action_menu.rs`. The conversation context menu already uses a consistent icon/text grid and native submenu arrows.

## Remediation

Reuse the existing action-menu configuration and icon rows for every composer More action, including disabled/toggled actions and Recent Files. Add light grouping and bound the menu to the viewport with scrolling when needed. Preserve labels, command handlers, permissions, draft text and submenu behavior. Use existing vector icons consistent with the corresponding toolbar actions; no new dependencies.

## Verification

Inspect actual egui captures in dark/light themes and narrow/short windows. Exercise representative direct commands, format/priority toggles, a nested menu, and disabled actions with the synthetic runtime. Run existing composer overflow regressions. Do not send messages or access real recent files for testing. Build/install/push are separate requests.
