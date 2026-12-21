## ADDED Requirements

### Requirement: Today shortcut on spool date inputs
The spool edit form SHALL provide a "Today" control next to each date input ("Last used" and "First used") that sets the input to the current date.

#### Scenario: Set last used to today
- **WHEN** the user clicks "Today" next to "Last used" on a spool whose last used date is in the past
- **THEN** the "Last used" input shows today's date and saving stores it as the spool's `last_used`

#### Scenario: Set first used to today
- **WHEN** the user expands "Advanced" and clicks "Today" next to "First used"
- **THEN** the "First used" input shows today's date and saving stores it as the spool's `first_used`
