# spool-statistics Specification

## Purpose

Shows how much filament is left and what it costs on average, for the filtered spool list and for the whole inventory by material.

## Requirements

### Requirement: Spool table shows a summary line
The spool table SHALL end with a summary line showing the sum of remaining filament in the Remaining column and the average price per kg in the Price/kg column, formatted like the values in those columns. The Color view SHALL NOT show a summary line.

#### Scenario: Summary of listed spools
- **WHEN** the table lists spools with 500 g at 20 per kg and 300 g at 30 per kg
- **THEN** the summary line shows 800 g and an average price of 25 per kg

### Requirement: Summary covers all filtered spools
The summary line SHALL be computed over every spool matching the active filters, including "Show archived", independent of page, page size and sort order.

#### Scenario: Multiple pages
- **WHEN** the filtered spools span three pages
- **THEN** every page shows the same summary values, computed over all three pages

#### Scenario: Filter changes
- **WHEN** the user filters the table to one material
- **THEN** the summary line reflects only the spools of that material

#### Scenario: Location grouping
- **WHEN** the table is sorted by Location and groups are collapsed
- **THEN** the summary line still covers all filtered spools

### Requirement: Missing values are left out of aggregates
The sum SHALL skip spools with unknown remaining filament. The average SHALL be the unweighted mean over spools that have a price per kg. With no priced spool the average SHALL show "—"; with no known remaining filament the sum SHALL be 0 g.

#### Scenario: Unpriced spool
- **WHEN** two spools cost 20 and 30 per kg and a third has no price
- **THEN** the average is 25 per kg

#### Scenario: Nothing matches
- **WHEN** the filters match no spool
- **THEN** the summary line shows 0 g and "—"

### Requirement: Statistics page shows inventory aggregates
The system SHALL provide a Statistics page, reachable from the sidebar, showing the sum of remaining filament and the average price per kg over all spools and per material. Spool list filters SHALL NOT affect it. Aggregates SHALL follow the same rules as the summary line.

#### Scenario: Overall and per material
- **WHEN** the inventory holds PLA and PETG spools
- **THEN** the page shows an overall row, a PLA row and a PETG row

#### Scenario: Spool without material
- **WHEN** a spool's filament has no material
- **THEN** it is counted in the overall row and in an "Unknown" row

#### Scenario: List filter is ignored
- **WHEN** the spool list is filtered to PLA and the user opens the Statistics page
- **THEN** all materials are shown

### Requirement: Statistics page separates current and archived spools
The Statistics page SHALL offer two views, Current and Archived, each computed only from spools in that state. Current SHALL be selected when the page opens.

#### Scenario: Default view
- **WHEN** the user opens the Statistics page
- **THEN** only spools that are not archived are counted

#### Scenario: Archived view
- **WHEN** the user selects Archived
- **THEN** only archived spools are counted
