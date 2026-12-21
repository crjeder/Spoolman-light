# Proposal

## Why

Issue #175: the spool edit form's date pickers do not make it easy to get to today's date. When a date is already set, the native picker opens on that date, so the user must navigate back to the current month to record "used today".

## What Changes

- Add a "Today" button next to the "Last used" and "First used" date inputs on the spool edit form.
- Clicking it sets the input to today's date (same UTC date the form already uses for its auto-filled default).
- The value is treated as a user edit, so it is saved like any other manually chosen date.

## Capabilities

### New Capabilities

### Modified Capabilities
- `spool-management`: edit form date inputs gain a "Today" shortcut.

## Impact

- `crates/spoolman-client/src/pages/spool.rs` (edit form only). No API, data model or dependency changes.
