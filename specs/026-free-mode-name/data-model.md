# Data Model: Rename Orbit mode to "Free"

No data changes. The navigation mode (`Free` shown to the user, `Mode::Orbit` internally; also Turntable, Game) is runtime state only and is not saved. Its states and transitions (keys 1/2/3, Tab cycle Free → Turntable → Game → Free) are unchanged.
