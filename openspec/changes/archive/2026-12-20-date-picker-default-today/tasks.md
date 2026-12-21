## 1. Implementation

- [x] 1.1 Add `type="button"` "Today" button beside "Last used" input in `crates/spoolman-client/src/pages/spool.rs` setting `last_used` to today
- [x] 1.2 Add the same button beside "First used"; confirm the was-none prune logic still saves an explicitly set today
- [x] 1.3 Style the button/input row consistently with `frontend-styling` (reuse existing button classes)

## 2. Verification

- [x] 2.1 `cargo check -p spoolman-types -p spoolman-server`; `cargo clippy` (client needs wasm target)
- [x] 2.2 Add Playwright test in `tests/e2e/tests/` for clicking Today on a spool with a past last used date
- [x] 2.3 Update CHANGELOG.md and TODO.md
