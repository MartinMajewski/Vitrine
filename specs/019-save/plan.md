# Implementation Plan: Save and Save As

## Structure
- `apps/vitrine/src/menu.rs`: `Action::Save`, `Action::SaveAs` replace `Export`; items `save` ⌘S, `save_as` ⇧⌘S, both enabled with a model.
- `apps/vitrine/src/main.rs`: `scene` keeps the open file's `PathBuf` instead of its name. `export_dialog` becomes `save_as`; its body after the dialog moves to `save_to(path)`, which `save` calls with the open path. `Done::Saved` carries the path; on success the open path becomes it.
- `apps/vitrine/src/settings.rs`: shortcut rows.

## Constitution Check
I: no format code. II: one function split, no new types. III: menu id mapping covered by the existing menu test style; the rest is checked in the app. Pass.
