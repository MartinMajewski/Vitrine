# Implementation Plan: Focus lock and a pan-free turntable

## Structure
- `apps/vitrine/src/navigation.rs`: `selected_center` → `locked: Option<Vec3>` (the locked part's centre). `select_part` only notes the key and unlocks on change. New `focus_part(scene, key)`: frames the part bounds (`part_bounds`, was `part_center`), sets pivot, locks. `update`: pivot = lock or last pivot; Orbit unlocks when the target moved by a pan; Turntable sets the target to the model centre and skips every pan. `frame_model` and Home unlock.
- `apps/vitrine/src/main.rs`: on a double click in Orbit, after the pick, `nav.focus_part` with the picked part.

## Constitution Check
II: one field replaced, one function added. III: focus test rewritten for the new rules. Pass.
