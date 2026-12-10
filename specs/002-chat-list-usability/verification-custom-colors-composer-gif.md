# Custom colors, composer sizing and GIF verification

Date: 2026-12-10. Scope: source changes only on `feat/windows-support`.

## Custom classification colors

- FR-C01: all eight existing swatches retained in the same order. UI clicks on every swatch emitted its original exact color.
- FR-C02–C03: the opaque picker, HEX and RGB controls synchronize. Six-digit HEX accepts optional `#` and normalizes case; invalid/incomplete input remains editable, retains the previous preview and blocks saving.
- FR-C04: create/update commands preserve the existing contract. Existing custom colors load; cancel-edit and close/reopen reset the draft correctly.
- FR-C05: short/light and enlarged-text/dark captures inspected. The HEX field shows the complete value; Save/Close remain inside the viewport. The body scrolls independently of footer actions.
- Focused verification: five passing tests in `dist/label-color-tests.log` using `cargo test --locked --offline --manifest-path vendor/zalo-rust/Cargo.toml -p zalo-app --lib label_color -- --test-threads=1`.
- Actual rendering evidence: `dist/color-composer-final/label-colors-presets-dark.png`, `label-colors-light-short.png`, `label-colors-scaled.png`, `label-colors-picker.png`, `label-colors-invalid.png`.

## Composer

See `.specify/bugs/composer-bottom-clipping/test.md`: four focused regressions passed, including actual clip bounds and typing/actions. The final renders show the full lower border.

## GIF

See `.specify/bugs/gif-search-empty/test.md`: six protocol tests and five app/runtime/decoding tests passed. The `data_list`/nested-media mismatch failed before and passed after the fix. Remote availability and real sending have not been tested.

## Final checks and convergence

- Final affected conversation-list regression run: 78 passed, zero failures in 46.70s (`dist/ui-regression-final.log`).
- `git diff --check`: passed.
- Impeccable detector: no findings; native Rust rendering was checked manually since web detectors do not establish native layout correctness.
- Spec Kit prerequisites resolved `specs/002-chat-list-usability` via explicit directory override without changing the persisted feature selection. No extension hooks are configured.
- No dependency, database schema or platform-specific API change. Existing personal data and installed AloChat 1.0.11 remain untouched. No release package, installation, commit or push is included.
- Convergence: FR-C01–C05 and the composer acceptance conditions are implemented and verified. T051–T057 are complete within their stated synthetic/source-only scope; no additional implementation tasks required. Installed-build and live-service checks remain explicitly outside this request.
