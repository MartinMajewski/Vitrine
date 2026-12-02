// Vendored from foxtrot (https://github.com/Formlabs/foxtrot), triangulate/src/lib.rs,
// rev 69fb376. Copyright (c) 2021 Formlabs. Licensed under the MIT License or the Apache License,
// Version 2.0, at your option. Modified for Vitrine (see NOTICE).

pub mod mesh;
pub mod stats;
pub mod surface;
pub mod triangulate;
pub mod curve;

#[derive(thiserror::Error, Debug, Eq, PartialEq)]
pub enum Error {
    #[error("Could not lower point to 2D for triangulation")]
    CouldNotLower,

    #[error("Could not convert into a Surface")]
    UnknownSurfaceType,

    #[error("Could not convert into a Curve")]
    UnknownCurveType,

    #[error("Closed NURBS and b-spline surfaces are not implemented")]
    ClosedSurface,

    #[error("Self-intersecting NURBS and b-spline surfaces are not implemented")]
    SelfIntersectingSurface,

    #[error("Closed NURBS and b-spline curves are not implemented")]
    ClosedCurve,

    #[error("Self-intersecting NURBS and b-spline curves are not implemented")]
    SelfIntersectingCurve,
}

// Vitrine: meshing limits for the current import.
use std::cell::Cell;
thread_local! {
    static TOLERANCE: Cell<(f64, f64)> = const { Cell::new((0.05, 15.0 * std::f64::consts::PI / 180.0)) };
}
/// Sets the max. deviation (file units) and max. angle (radians) for the next meshing.
// shortcut: a thread-local set once per import; pass the limits explicitly if meshing ever runs in parallel.
pub fn set_tolerance(deviation: f64, angle: f64) {
    TOLERANCE.with(|t| t.set((deviation, angle)));
}
pub fn tolerance() -> (f64, f64) {
    TOLERANCE.with(|t| t.get())
}
