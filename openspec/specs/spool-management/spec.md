# spool-management Specification

## Purpose
Defines spool listing, CRUD, weight metrics, archiving, and the spool list/detail UI.
## Requirements
### Requirement: List spools
The system SHALL provide an endpoint to list spools with server-side filtering, sorting, and pagination. Archived spools SHALL be excluded by default and included only when explicitly requested. The client SHALL support filtering by location by passing `location_id` to the list endpoint.

#### Scenario: List active spools
- **WHEN** GET /api/v1/spool is called without parameters
- **THEN** the response contains all non-archived spools with total count in X-Total-Count header

#### Scenario: List including archived
- **WHEN** GET /api/v1/spool?allow_archived=true is called
- **THEN** the response includes both archived and non-archived spools

#### Scenario: Filter by filament
- **WHEN** GET /api/v1/spool?filament_id=<id> is called
- **THEN** only spools with that filament_id are returned

#### Scenario: Filter by location
- **WHEN** GET /api/v1/spool?location_id=<id> is called
- **THEN** only spools with that location_id are returned

#### Scenario: Sort by field
- **WHEN** GET /api/v1/spool?sort=registered&order=desc is called
- **THEN** spools are returned sorted by registered date descending

### Requirement: Create spool
The system SHALL allow creating a new spool by providing filament_id, colors, initial_weight, and optionally location_id, color_name, net_weight, comment.

#### Scenario: Spool created successfully
- **WHEN** POST /api/v1/spool is called with valid filament_id and initial_weight
- **THEN** a new spool is created with a random u32 id, current_weight set to initial_weight, and registered set to now

#### Scenario: Spool created with net_weight
- **WHEN** POST /api/v1/spool is called with net_weight provided
- **THEN** the spool stores the net_weight and weight percentage metrics are included in the response

#### Scenario: Filament not found
- **WHEN** POST /api/v1/spool is called with a non-existent filament_id
- **THEN** the system returns 404

### Requirement: Edit spool
The system SHALL allow updating every spool field except `id`: filament_id, colors, color_name, swatch_image, finish, location_id, initial_weight, current_weight, net_weight, price, registered, first_used, last_used, comment, archived. A provided `filament_id` SHALL reference an existing filament. A provided `initial_weight` SHALL be applied regardless of the stored value. The spool edit form SHALL by default show only current weight, location, last used and comment, plus initial weight above current weight when the stored initial weight is 0, and SHALL expose all other editable fields (including a non-zero initial weight) in a collapsed "Advanced" section of the same form; the spool ID SHALL be shown read-only there. The system SHALL set `last_used` to now only when `current_weight` is changed to a different value, unless `last_used` is explicitly provided.

#### Scenario: Update current weight
- **WHEN** PATCH /api/v1/spool/<id> is called with a current_weight different from the stored value and no last_used
- **THEN** the spool's current_weight is updated and last_used is set to now

#### Scenario: Unchanged weight does not touch last used
- **WHEN** PATCH /api/v1/spool/<id> is called with a current_weight equal to the stored value and no last_used
- **THEN** last_used (and first_used) are left unchanged

#### Scenario: Quick edit form fields
- **WHEN** the user opens the edit page for a spool with a non-zero initial weight
- **THEN** only current weight, location, last used and comment are visible, and the other fields are inside a collapsed "Advanced" section

#### Scenario: Advanced fields editable
- **WHEN** the user expands "Advanced", changes the price and saves
- **THEN** the price is updated and quick-mode fields are saved with their current values

#### Scenario: Advanced exposes all fields except ID
- **WHEN** the user expands "Advanced" for a spool with a non-zero initial weight
- **THEN** filament, initial weight, net weight, price, colors, color name, finish, registered, first used and archived are editable inputs, and the spool ID is shown read-only

#### Scenario: Unset initial weight shown in quick section
- **WHEN** the user opens the edit page for a spool whose initial weight is 0
- **THEN** the initial weight input is shown above current weight outside "Advanced", and entering it also sets current weight

#### Scenario: Change filament
- **WHEN** PATCH /api/v1/spool/<id> is called with an existing filament_id
- **THEN** the spool's filament_id is updated and the response embeds the new filament

#### Scenario: Unknown filament rejected
- **WHEN** PATCH /api/v1/spool/<id> is called with a filament_id that does not exist
- **THEN** the system returns a validation error and the spool is unchanged

#### Scenario: Correct non-zero initial weight
- **WHEN** PATCH /api/v1/spool/<id> is called with an initial_weight for a spool whose stored initial_weight is non-zero
- **THEN** the spool's initial_weight is updated and current_weight is unchanged

#### Scenario: Change registered date
- **WHEN** the user changes the registered date/time in Advanced and saves
- **THEN** the spool's registered timestamp is the chosen value

#### Scenario: Archive from edit form without location
- **WHEN** the user checks "Archived" in Advanced and saves
- **THEN** the save is allowed without a location, the spool is archived and its location is cleared

#### Scenario: Weight change refreshes last used
- **WHEN** the user changes the current weight in the edit form and saves without touching the `last_used` field
- **THEN** the spool's `last_used` becomes today's date

#### Scenario: Save without weight change keeps last used
- **WHEN** the user edits only the location or comment and saves without touching the weight or `last_used`
- **THEN** the spool's `last_used` is unchanged (still unset if it was unset)

#### Scenario: Edit form keeps manually chosen last used
- **WHEN** the user changes the `last_used` field to another date and saves
- **THEN** the spool's `last_used` is the chosen date

#### Scenario: Update net weight
- **WHEN** PATCH /api/v1/spool/<id> is called with a new net_weight
- **THEN** the spool's net_weight is updated and weight percentage metrics reflect the new value

#### Scenario: Spool not found
- **WHEN** PATCH /api/v1/spool/<id> is called with a non-existent id
- **THEN** the system returns 404

### Requirement: Derive weight metrics
The system SHALL derive and return weight metrics in spool responses. Metrics are computed from stored fields, never stored redundantly. `net_weight` is read from the spool, not from the filament. The derived price metric SHALL be named `price_per_kg` and SHALL equal `spool.price / (net_weight_grams / 1000.0)`, using `net_weight` when available and falling back to `initial_weight`.

#### Scenario: Used weight derived
- **WHEN** a spool is retrieved
- **THEN** `used_weight = initial_weight - current_weight` is included in the response

#### Scenario: Remaining filament derived when net_weight known
- **WHEN** a spool is retrieved and the spool has a `net_weight`
- **THEN** `remaining_filament = spool.net_weight - used_weight` is included in the response

#### Scenario: No remaining_filament when net_weight absent
- **WHEN** a spool is retrieved and `spool.net_weight` is `None`
- **THEN** `remaining_filament` is omitted (`None`) from the response

#### Scenario: Price per kg derived when price and weight known
- **WHEN** a spool has `price = 20.0` and `net_weight = 1000 g`
- **THEN** `price_per_kg = 20.0` is included in the response

#### Scenario: Price per kg uses initial_weight fallback
- **WHEN** a spool has `price = 20.0` and no `net_weight` and `initial_weight = 500 g`
- **THEN** `price_per_kg = 40.0` (20.0 / 0.5 kg) is included in the response

#### Scenario: Price per kg absent when no price set
- **WHEN** a spool has no price
- **THEN** `price_per_kg` is `null` in the response

### Requirement: Spool detail view displays price, price per kg, and net weight
The spool detail view SHALL display the following read-only fields: `net_weight` (formatted as grams), purchase `price` (formatted as currency), and `price_per_kg` (formatted as currency). When any field is absent (`None`), it SHALL display as `"—"`.

#### Scenario: Net weight shown when present
- **WHEN** a spool has `net_weight = 1000` g
- **THEN** the detail view shows `"Net weight"` row with value `"1,000 g"` (locale-formatted)

#### Scenario: Net weight shows dash when absent
- **WHEN** a spool has no `net_weight`
- **THEN** the detail view shows `"Net weight"` row with value `"—"`

#### Scenario: Price shown with locale currency symbol
- **WHEN** a spool has `price = 24.99` and `currency_symbol` is `"€"` and the browser locale is `de-DE`
- **THEN** the detail view shows `"Price"` row with value `"24,99 €"`

#### Scenario: Price per kg shown with locale currency symbol
- **WHEN** a spool has `price = 20.0` and `net_weight = 1000 g` and `currency_symbol` is `"$"` and browser locale is `en-US`
- **THEN** the detail view shows `"Price/kg"` row with value `"$20.00"`

### Requirement: Clone spool
The system SHALL allow cloning an existing spool to create a new spool pre-filled with the same filament_id, colors, color_name, net_weight, and initial_weight.

#### Scenario: Clone creates new spool
- **WHEN** POST /api/v1/spool/<id>/clone is called
- **THEN** a new spool is created with a new random id, same filament, color, and net_weight; current_weight set to initial_weight; registered set to now

### Requirement: Archive and unarchive spool
The system SHALL allow marking a spool as archived (no longer in active use) and restoring it.

#### Scenario: Archive spool
- **WHEN** PATCH /api/v1/spool/<id> is called with archived=true
- **THEN** the spool is marked archived and excluded from default list results

#### Scenario: Unarchive spool
- **WHEN** PATCH /api/v1/spool/<id> is called with archived=false
- **THEN** the spool is marked non-archived and included in default list results

### Requirement: Delete spool
The system SHALL allow permanently deleting a spool.

#### Scenario: Delete spool
- **WHEN** DELETE /api/v1/spool/<id> is called
- **THEN** the spool is removed from the store and returns 204

### Requirement: NFC tag URL
Each spool SHALL be addressable at a stable URL suitable for use as the OpenTag3D Online Data URL field (stored without https:// prefix).

#### Scenario: Spool API URL
- **WHEN** an NFC tag is written for a spool with id 12345
- **THEN** the Online Data URL field contains "<host>/api/v1/spool/12345"

### Requirement: Spool list UI
The frontend SHALL provide a spool list page with sortable columns, server-side filtering, pagination, and column visibility toggle. Archived spools SHALL be togglable via a button. The spool table SHALL be rendered at `"/spools"`. The `"/"` route SHALL render a list view directly, without a redirect: the spool table when `default_view` is `spool` (the default), or the colour swatch grid when `default_view` is `color`. The Spools navigation link SHALL appear active when the current path is `"/spools"`, or when the current path is `"/"` and `default_view` is `spool`. The page SHALL include a text search input labeled "Search" (placeholder "Search…") that filters rows client-side. A clear ("×") button SHALL appear inside the search input when it has a value; clicking it SHALL empty the input and reset the list. The table SHALL NOT include a column displaying the internal spool ID. Each row SHALL have an actions cell containing three icon buttons: View (navigates to the spool detail page), Edit (navigates to the spool edit page), and Delete (initiates inline confirmation). Icon buttons SHALL use icon characters or inline SVG — no text labels. The Delete button SHALL use a two-step confirmation: the first click arms it, the second click executes the delete; a Cancel button SHALL disarm it.

#### Scenario: Default list shows active spools
- **WHEN** the spool list page loads
- **THEN** only non-archived spools are shown with sensible default sort (by registered date, descending)

#### Scenario: Table state is optionally persisted
- **WHEN** the user changes sort or filter and returns to the page
- **THEN** the previous state is restored from localStorage if persistence is enabled

#### Scenario: Root path renders a list without redirect
- **WHEN** the user navigates to `"/"`
- **THEN** the view named by `default_view` is displayed without a redirect and the URL remains `"/"`

#### Scenario: Root path renders the spool table by default
- **WHEN** the user navigates to `"/"` and no `default_view` has been saved
- **THEN** the spool table is displayed, unchanged from previous behaviour

#### Scenario: Nav link is active at root path
- **WHEN** the current path is `"/"` and `default_view` is `spool`
- **THEN** the Spools navigation link is highlighted as active

#### Scenario: Nav link is not active at root path when the colour view is default
- **WHEN** the current path is `"/"` and `default_view` is `color`
- **THEN** the Spools navigation link is not highlighted as active

#### Scenario: Search filters spools
- **WHEN** the user types in the search input
- **THEN** only spools whose display name contains the typed text (case-insensitive) are shown

#### Scenario: Clear button appears with input
- **WHEN** the search input contains at least one character
- **THEN** a "×" clear button is visible inside the input

#### Scenario: Clear button hidden when empty
- **WHEN** the search input is empty
- **THEN** no clear button is shown

#### Scenario: Clear button resets list
- **WHEN** the user clicks the "×" clear button
- **THEN** the search input is emptied and all spools are shown

#### Scenario: ID column not shown in spool list
- **WHEN** the spool list table is rendered
- **THEN** no column with the internal spool ID is present in the table

#### Scenario: View button navigates to detail page
- **WHEN** the user clicks the View icon button in a spool row
- **THEN** the browser navigates to `/spools/:id` for that spool

#### Scenario: Edit button navigates to edit page
- **WHEN** the user clicks the Edit icon button in a spool row
- **THEN** the browser navigates to `/spools/:id/edit` for that spool

#### Scenario: Delete button arms on first click
- **WHEN** the user clicks the Delete icon button in a spool row
- **THEN** a confirmation state is shown with a confirm icon/button and a Cancel button; no deletion occurs yet

#### Scenario: Delete confirmed on second click
- **WHEN** the delete is armed and the user clicks the confirm button
- **THEN** the spool is deleted and the row is removed from the list

#### Scenario: Delete cancelled
- **WHEN** the delete is armed and the user clicks Cancel
- **THEN** the row returns to its normal state with no deletion

#### Scenario: Action buttons show no text labels
- **WHEN** the spool list table is rendered
- **THEN** the actions column buttons display only icons (no "Edit", "Delete", or "View" text)

### Requirement: Location required in spool forms
The spool create and edit forms SHALL require a location to be selected before submission. The submit button SHALL be disabled when no location is selected.

#### Scenario: Submit disabled without location on create
- **WHEN** the spool create form is open and no location is selected
- **THEN** the submit button is disabled

#### Scenario: Submit enabled after location selected on create
- **WHEN** the user selects a location in the spool create form
- **THEN** the submit button becomes enabled

#### Scenario: Submit disabled without location on edit
- **WHEN** the spool edit form is open and no location is selected
- **THEN** the submit button is disabled

#### Scenario: Submit enabled after location selected on edit
- **WHEN** the user selects a location in the spool edit form
- **THEN** the submit button becomes enabled

### Requirement: Date-only timestamp display
The frontend SHALL display all spool timestamps (`registered`, `first_used`, `last_used`) as date-only values in `YYYY-MM-DD` format. Time-of-day SHALL NOT be shown anywhere in the spool UI.

#### Scenario: Registered date shown without time
- **WHEN** a spool's detail panel is open
- **THEN** `registered` is displayed as `YYYY-MM-DD` with no time component

#### Scenario: First used shown without time
- **WHEN** a spool has a `first_used` value and the detail panel is open
- **THEN** `first_used` is displayed as `YYYY-MM-DD` with no time component

#### Scenario: Last used shown without time
- **WHEN** a spool has a `last_used` value and the detail panel is open
- **THEN** `last_used` is displayed as `YYYY-MM-DD` with no time component

### Requirement: Date-only edit inputs for spool timestamps
The spool edit form SHALL use date-only inputs (not datetime-local) for `first_used` and `last_used`. When those values are submitted to the API, the time component SHALL be fixed to `00:05:00 UTC`.

#### Scenario: Edit form shows date picker for first_used
- **WHEN** the spool edit form is open
- **THEN** the `first_used` field is a date input (not a datetime-local input)

#### Scenario: Edit form shows date picker for last_used
- **WHEN** the spool edit form is open
- **THEN** the `last_used` field is a date input (not a datetime-local input)

#### Scenario: Submitted date gets fixed time component
- **WHEN** the user sets `first_used` to `2024-03-15` and saves
- **THEN** the API receives `2024-03-15T00:05:00Z` for `first_used`

#### Scenario: Existing datetime populates date field
- **WHEN** a spool with `first_used = 2024-03-15T14:32:00Z` is loaded into the edit form
- **THEN** the date input shows `2024-03-15` (date only, time discarded)

### Requirement: Location filter on spool list page
The frontend spool list page SHALL display a location filter dropdown populated from the locations API. Selecting a location reloads the spool list showing only spools in that location. Selecting the empty option clears the filter.

#### Scenario: No filter selected
- **WHEN** user opens the spool list page without selecting a location filter
- **THEN** all non-archived spools are displayed

#### Scenario: Filter by location
- **WHEN** user selects a location from the filter dropdown
- **THEN** the spool list reloads showing only spools with that location_id

#### Scenario: Clear location filter
- **WHEN** user selects the empty option in the location filter dropdown
- **THEN** the spool list reloads showing all non-archived spools

### Requirement: Location name in spool list table
The spool list table Location column SHALL display the location name rather than the raw location_id integer. The name SHALL be resolved from the locations list fetched on page load.

#### Scenario: Location name shown
- **WHEN** a spool has a location_id and locations have been loaded
- **THEN** the Location column shows the location name

#### Scenario: No location assigned
- **WHEN** a spool has no location_id
- **THEN** the Location column shows an empty value or dash

### Requirement: Multi-color editor in spool forms
The spool create and edit forms SHALL allow entering between 1 and 4 spool colors. The color section SHALL render one row per color, each row containing a native color input, a hex text input, and an opacity slider. A "+" button at the end of the last color row SHALL append a new color row, defaulting to `#000000` at full opacity. The "+" button SHALL be hidden or disabled once 4 rows are present. Every row except the first SHALL have a "−" button that removes that row. On submit, the form SHALL send all rows as the `colors` array in top-to-bottom order. The single `color_name` field SHALL remain unchanged and describes the spool's overall color.

#### Scenario: Add a second color
- **WHEN** the user opens the spool edit form and clicks the "+" button on the color row
- **THEN** a second color row appears with its own color input, hex input, and opacity slider

#### Scenario: Cap at four colors
- **WHEN** the form already shows 4 color rows
- **THEN** no "+" button is available to add a fifth row

#### Scenario: Remove an added color
- **WHEN** the form shows 2 or more color rows and the user clicks the "−" button on the second row
- **THEN** that row is removed and the remaining rows keep their values and order

#### Scenario: First color row cannot be removed
- **WHEN** the form shows exactly one color row
- **THEN** that row has no "−" button

#### Scenario: All colors saved in order
- **WHEN** the user sets row 1 to `#ff0000`, row 2 to `#00ff00`, row 3 to `#0000ff` and saves
- **THEN** the spool's `colors` array is `[#ff0000, #00ff00, #0000ff]` in that order

#### Scenario: Existing multi-color spool populates all rows
- **WHEN** a spool with `colors = [#ff0000, #00ff00]` is loaded into the edit form
- **THEN** the form shows two color rows pre-filled with `#ff0000` and `#00ff00`

### Requirement: Spool detail view action icon buttons
The spool detail view SHALL display its action buttons (Edit, Clone, Delete) as icon-only buttons using the standard icon set, consistent with the spool list row actions. The Delete button SHALL use a two-step inline confirmation. All icon buttons SHALL carry `title` attributes. Form submit buttons on the create and edit forms ("Create", "Save", "Cancel") are NOT icon buttons and SHALL remain as labelled `.btn` elements.

#### Scenario: Edit button navigates to spool edit page from detail view
- **WHEN** the user clicks the ✏ icon button on the spool detail view
- **THEN** the browser navigates to `/spools/:id/edit`

#### Scenario: Clone button triggers clone action
- **WHEN** the user clicks the ⧉ icon button on the spool detail view
- **THEN** a new spool is created as a clone and the user is navigated to the new spool's page

#### Scenario: Delete button arms on first click in detail view
- **WHEN** the user clicks the 🗑 icon button on the spool detail view
- **THEN** a confirmation state appears with a confirm 🗑 button and a ✕ cancel button; no deletion occurs yet

#### Scenario: Delete confirmed from detail view
- **WHEN** the delete is armed on the detail view and the user clicks the confirm button
- **THEN** the spool is deleted and the browser navigates to the spool list

#### Scenario: No text labels on detail view action buttons
- **WHEN** the user views the spool detail page
- **THEN** the action buttons display only icon characters — no "Edit", "Clone", "Delete", or "Cancel" text is visible

### Requirement: Location is required on spool create form
The spool create form SHALL require a location to be selected before submission is allowed. The submit button SHALL be disabled when no location is selected.

#### Scenario: Submit disabled without location
- **WHEN** the spool create form is open and no location is selected
- **THEN** the submit button is disabled and the form cannot be submitted

#### Scenario: Submit enabled after location selected
- **WHEN** the user selects a location in the spool create form
- **THEN** the submit button becomes enabled

### Requirement: Location is required on spool edit form
The spool edit form SHALL require a location to be selected before submission is allowed. The submit button SHALL be disabled when no location is selected.

#### Scenario: Submit disabled without location in edit form
- **WHEN** the spool edit form is open and no location is selected
- **THEN** the submit button is disabled and the form cannot be submitted

#### Scenario: Submit enabled after location selected in edit form
- **WHEN** the user selects a location in the spool edit form
- **THEN** the submit button becomes enabled

### Requirement: Archive button in spool UI
The spool list row actions cell and the spool detail page header SHALL each provide an icon-only Archive button for non-archived spools and an icon-only Unarchive button for archived spools. Activating it SHALL call the update endpoint with `archived` set to the opposite of the current value and refresh the view. Unarchiving SHALL NOT require confirmation.

#### Scenario: Archive an empty spool
- **WHEN** the user clicks Archive on a non-archived spool that is empty
- **THEN** the spool is archived immediately and, unless "Show archived" is on, disappears from the list

#### Scenario: Unarchive a spool
- **WHEN** the user clicks Unarchive on an archived spool
- **THEN** the spool is restored to non-archived without confirmation

### Requirement: Warn when archiving a non-empty spool
A spool is empty when its remaining filament (net weight minus used weight) is 0 or less; when net weight is unknown, it is empty when `current_weight` is 0 or less. When the user clicks Archive on a spool that is not empty, the UI SHALL NOT archive immediately. It SHALL show a warning stating the spool still has filament weight and require a second click on a confirm button; a Cancel button SHALL abort. The row actions cell SHALL reserve width so the confirm state does not shift neighbouring buttons.

#### Scenario: Warning on non-empty spool
- **WHEN** the user clicks Archive on a spool with remaining filament > 0
- **THEN** a warning is shown with Confirm and Cancel buttons and the spool is not yet archived

#### Scenario: Warning falls back to current weight
- **WHEN** the user clicks Archive on a spool with no net weight and `current_weight` > 0
- **THEN** a warning is shown with Confirm and Cancel buttons and the spool is not yet archived

#### Scenario: Confirm archive
- **WHEN** the warning is shown and the user clicks Confirm
- **THEN** the spool is archived

#### Scenario: Cancel archive
- **WHEN** the warning is shown and the user clicks Cancel
- **THEN** the spool remains non-archived and the warning is dismissed

### Requirement: Swatch image in spool list and detail view
When a spool has a `swatch_image` reference, the spool list table's color cell and the spool detail view's Colors field SHALL render the stored swatch image instead of the flat color chip. Spools without a `swatch_image` SHALL continue to render the flat color chip as before.

#### Scenario: List shows swatch image when present
- **WHEN** a spool with a `swatch_image` reference is rendered in the spool list table
- **THEN** its color cell displays the stored swatch image

#### Scenario: Detail view shows swatch image when present
- **WHEN** a spool with a `swatch_image` reference is rendered in the spool detail view
- **THEN** its Colors field displays the stored swatch image

#### Scenario: No swatch image falls back to chip
- **WHEN** a spool has no `swatch_image` reference
- **THEN** the list and detail views render the flat color chip as before this feature existed

### Requirement: Today shortcut on spool date inputs
The spool edit form SHALL provide a "Today" control next to each date input ("Last used" and "First used") that sets the input to the current date.

#### Scenario: Set last used to today
- **WHEN** the user clicks "Today" next to "Last used" on a spool whose last used date is in the past
- **THEN** the "Last used" input shows today's date and saving stores it as the spool's `last_used`

#### Scenario: Set first used to today
- **WHEN** the user expands "Advanced" and clicks "Today" next to "First used"
- **THEN** the "First used" input shows today's date and saving stores it as the spool's `first_used`
