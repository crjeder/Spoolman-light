# Tasks

## 1. Aggregation

- [x] 1.1 Add `summarize` over `&SpoolResponse` items in `crates/spoolman-types/src/responses.rs` with a unit test (unknown remaining, unpriced spool, empty input); verify with `cargo test -p spoolman-types`

## 2. Summary line

- [x] 2.1 Add a `<tfoot>` to the spool table in `crates/spoolman-client/src/pages/spool.rs`, computed from `filtered()`, with styling in `style/spoolman.css`; verify with `cargo check -p spoolman-client --target wasm32-unknown-unknown`
- [x] 2.2 Add `tests/e2e/tests/spool-summary.spec.ts`: footer values unchanged across pages and updated by the material filter; verify with `./scripts/run-e2e.sh`

## 3. Statistics page

- [x] 3.1 Add `crates/spoolman-client/src/pages/statistics.rs` (Current / Archived toggle, overall row, per-material rows, "Unknown" for no material), register it in `pages/mod.rs`, add the `/statistics` route in `app.rs` and the sidebar link in `components/layout.rs`; verify with the wasm `cargo check`
- [x] 3.2 Add `tests/e2e/tests/statistics.spec.ts`: sidebar navigation, material rows, toggle to Archived; verify with `./scripts/run-e2e.sh`
- [x] 3.3 Mention the summary line and Statistics page in `pages/help.rs`; verify by opening `/help`

## Workflow follow-up

- When archiving, add a CHANGELOG.md entry under a new version.
