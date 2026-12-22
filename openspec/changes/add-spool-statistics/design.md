# Design

## Context

`SpoolList` (`pages/spool.rs`) already loads every matching spool from `GET /api/v1/spool` without a limit and filters, sorts and paginates in the browser. `SpoolResponse` already carries `remaining_filament` and `price_per_kg`.

## Goals / Non-Goals

**Goals:** one aggregation function shared by the footer and the Statistics page.

**Non-Goals:** server statistics endpoint, charts, spool counts, used weight, stock value.

## Decisions

- **Aggregate in the client.** All data is already there. A server endpoint would duplicate the client-side filter logic.
- **Function lives in `spoolman-types`** next to `SpoolResponse`, returning `(remaining_sum, Option<avg_price_per_kg>)`. It is testable with plain `cargo test`, without a wasm target.
- **Footer is a `<tfoot>`** in the existing table, fed from `filtered()` rather than `page_items()`. Columns align without extra CSS.
- **Unweighted mean**, as requested ("average of the price/kg"). A weight-weighted price was rejected: it answers a different question (value of stock).
- **Statistics page fetches once** with `list_spools(true, None)` and splits on `spool.archived`.
- **Current / Archived is a two-button toggle** on one route, not two routes. The selection is not persisted.

## Risks / Trade-offs

- A negative remaining value (more used than net weight) lowers the sum → the sum matches what the column shows; no clamping.
- Filaments with different diameters or prices in one material are averaged together → acceptable for an overview.
