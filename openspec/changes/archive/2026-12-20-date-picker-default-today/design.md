## Context

`spool.rs` edit form has two `<input type="date">` bound to `last_used` / `first_used` string signals. Native pickers open on the current value, and their position cannot be set programmatically. An unset date is already pre-filled with today on load (`today` closure), and untouched defaults are pruned on save.

## Goals / Non-Goals

**Goals:** one-click way to set either date to today.
**Non-Goals:** custom date picker; changing picker open position; touching the create form or API.

## Decisions

- Explicit "Today" button per input (chosen by the user over prefill-on-focus, which could persist a date the user merely tabbed through). Button sets the signal using the existing `today` formatting (`Utc::now().format("%Y-%m-%d")`).
- Setting the signal makes it differ from the loaded value, so the existing "user-chosen date wins" save logic stores it. Verify the first_used prune logic does not drop an explicit today when the spool had no first date.

## Risks / Trade-offs

- UTC date may differ from the local date near midnight; consistent with existing default behavior.
