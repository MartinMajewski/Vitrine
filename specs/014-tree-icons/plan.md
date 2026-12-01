# Implementation Plan: Eye and ghost icons

## Structure
- `crates/theme/assets/Phosphor.ttf` (Phosphor Icons regular, MIT, from github.com/phosphor-icons/web) added as the last fallback of the proportional family; `vitrine_theme::icons::{EYE, EYE_SLASH, GHOST, HOUSE}`.
- `apps/vitrine/src/scene_tree.rs`: toggles use the icons.
- `NOTICE`: Phosphor entry.

## Constitution Check
II: a font file instead of a new crate (egui-phosphor needs egui 0.36). Pass.
