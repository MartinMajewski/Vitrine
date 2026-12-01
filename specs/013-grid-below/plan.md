# Implementation Plan: Grid from below

## Structure
- `crates/render/src/lit.wgsl` `fs_ground`: a `below` flag (eye z < 0) swaps the lit ground for the background, halves line strength, and drops depth and view normal.
- `crates/render/tests/offscreen.rs`: render helper takes a camera; new test from below.

## Constitution Check
II: one branch in one shader. III: GPU test. Pass.
