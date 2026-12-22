# Proposal

## Why

The spool list shows remaining filament and price per kg per spool, but no totals, so the user cannot see how much filament is in stock or what it costs on average without adding up rows by hand.

## What Changes

- Add a summary line at the bottom of the spool table: sum of the Remaining column and average Price/kg.
- The summary covers all spools matching the current filters, not only the current page, and is shown on every page.
- Add a Statistics page (`/statistics`, linked in the sidebar) with the same two values over all spools, ignoring list filters: one overall row and one row per material.
- The Statistics page has two separate views: Current (not archived) and Archived.

## Capabilities

### New Capabilities

- `spool-statistics`: aggregate values over spools, both in the spool list summary line and on the Statistics page.

### Modified Capabilities

None.

## Impact

- `spoolman-types`: a small aggregation function over `SpoolResponse`.
- `spoolman-client`: spool table footer, new statistics page, route, sidebar link, styles.
- No server, API, data file or dependency changes.
