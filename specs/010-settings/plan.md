# Implementation Plan: Settings — plug-ins, statistics, shortcuts

## Constitution Check
I: imported plug-ins use the existing host and sandbox. II: no shortcut editor; disabling is a set of ids. III: host tests. Pass.

## Structure
- `crates/plugin-host` — `Plugin` cloneable; `PluginHost::add(bytes)` (compile, `info`, refuse duplicate id), `load_dir(dir)` (returns per-file errors), `set_enabled(id, bool)`; lookups skip disabled plug-ins.
- `apps/vitrine/src/settings.rs` — sections: 3D mouse (existing), Plug-ins, Display (statistics), Shortcuts.
- `apps/vitrine/src/main.rs` — load the user folder at start, import copies into it, persist disabled ids and the statistics switch, extended status readout.
