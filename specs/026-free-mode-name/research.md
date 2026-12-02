# Research: Rename Orbit mode to "Free"

## Where the mode name is shown

- **Decision**: change exactly three literals — `navigation.rs` (mode switcher), `menu.rs` (`MODES`, menu bar), `settings.rs` (shortcut list).
- **Rationale**: a search for string literals containing "Orbit"/"orbit" in `apps/` and `crates/` finds only these three; the mode name is never derived from the enum (`{:?}`) and the ribbon/status bar reuse none of it.
- **Alternatives considered**: renaming `Mode::Orbit` to `Mode::Free` in code — rejected, no user-visible effect and a larger diff (Constitution II).

## Saved settings

- **Decision**: no migration.
- **Rationale**: the navigation mode is not stored in the settings file; the app always starts in this mode.
- **Alternatives considered**: none needed.
