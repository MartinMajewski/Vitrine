// Vendored from foxtrot (https://github.com/Formlabs/foxtrot), triangulate/src/curve.rs,
// rev 69fb376. Copyright (c) 2021 Formlabs. Licensed under the MIT License or the Apache License,
// Version 2.0, at your option. Modified for Vitrine (see NOTICE).

use nalgebra_glm as glm;
use glm::{DVec3, DVec4, DMat4};

use nurbs::{AbstractCurve, NDBSplineCurve, SampledCurve};
use crate::triangulate::surface::Surface;

#[derive(Debug)]
pub enum Curve {
    // TODO: move this to a standalone struct?
    Ellipse {
        eplane_from_world: DMat4,
        world_from_eplane: DMat4,
        radius: f64,
        closed: bool,
        dir: bool
    },
    Line,
    BSplineCurveWithKnots(SampledCurve<3>),
    NURBSCurve(SampledCurve<4>),
}

impl Curve {
    pub fn new_ellipse(location: DVec3, axis: DVec3, ref_direction: DVec3,
                       radius1: f64, radius2: f64, closed: bool, dir: bool)
        -> Self
    {
        // Build a rotation matrix to go from flat (XY) to 3D space
        let world_from_eplane = Surface::make_affine_transform(axis,
            radius1 * ref_direction,
            radius2 * axis.cross(&ref_direction),
            location);
        let eplane_from_world = world_from_eplane
            .try_inverse()
            .expect("Could not invert");
        Self::Ellipse {
            world_from_eplane,
            eplane_from_world,
            radius: radius1.abs().max(radius2.abs()),
            closed, dir
        }
    }

    pub fn new_circle(location: DVec3, axis: DVec3, ref_direction: DVec3,
                      radius: f64, closed: bool, dir: bool) -> Self {
        Self::new_ellipse(location, axis, ref_direction,
                          radius, radius, closed, dir)
    }

    pub fn new_line() -> Self {
        Self::Line
    }

    fn curve_points<const N: usize>(u: DVec3, v: DVec3, curve: &SampledCurve<N>) -> Vec<DVec3>
        where NDBSplineCurve<N>: AbstractCurve
    {
        let t_start = curve.u_from_point(u);
        let t_end = curve.u_from_point(v);
        // Vitrine: double the samples per knot span until the in-between samples of the next
        // level lie within the deviation of this polyline and no corner turns more than the angle.
        let (deviation, angle) = crate::triangulate::tolerance();
        // Edges get half the deviation, so the triangles along them can still meet the limit
        // (a point between an edge's chord and the curve lies outside the face's outline).
        let deviation = deviation / 2.0;
        let mut n = 4;
        let mut c = curve.as_polyline(t_start, t_end, n);
        while n < 1024 {
            let finer = curve.as_polyline(t_start, t_end, 2 * n);
            if polyline_within(&c, &finer, deviation, angle) {
                break;
            }
            n *= 2;
            c = finer;
        }
        c[0] = u;
        *c.last_mut().unwrap() = v;
        c
    }

    pub fn build(&self, u: DVec3, v: DVec3) -> Vec<DVec3> {
        match self {
            Self::Line => vec![u, v],
            Self::BSplineCurveWithKnots(curve) => Self::curve_points(u, v, curve),
            Self::NURBSCurve(curve) => Self::curve_points(u, v, curve),
            Self::Ellipse {
                eplane_from_world, world_from_eplane, radius, closed, dir
            } => {
                // Project from 3D into the "ellipse plane".  In the "eplane",
                // the ellipse lies on the unit circle.
                let u_eplane = eplane_from_world *
                               DVec4::new(u.x, u.y, u.z, 1.0);
                let v_eplane = eplane_from_world *
                               DVec4::new(v.x, v.y, v.z, 1.0);

                // Pick the starting angle in the circle's flat plane
                let u_ang = u_eplane.y.atan2(u_eplane.x);
                let mut v_ang = v_eplane.y.atan2(v_eplane.x);
                const PI2: f64 = 2.0 * std::f64::consts::PI;
                if *closed {
                    if *dir {
                        v_ang = u_ang + PI2;
                    } else {
                        v_ang = u_ang - PI2;
                    }
                } else if *dir && v_ang <= u_ang {
                    v_ang += PI2;
                } else if !*dir && v_ang >= u_ang {
                    v_ang -= PI2;
                }

                let (deviation, angle) = crate::triangulate::tolerance();
                let per_turn = segments_per_turn(*radius, deviation / 2.0, angle) as f64;
                let count = 3.max(
                    (per_turn * (u_ang - v_ang).abs() / PI2).ceil() as usize + 1);

                let mut out_world = vec![u];
                // Walk around the circle, using the true positions for start
                // and end points to improve numerical accuracy.
                for i in 1..(count - 1) {
                    let frac = (i as f64) / ((count - 1) as f64);
                    let ang = u_ang * (1.0 - frac) + v_ang * frac;
                    let pos_eplane = DVec4::new(ang.cos(), ang.sin(), 0.0, 1.0);

                    // Project back into 3D
                    let p = world_from_eplane * pos_eplane;
                    out_world.push(glm::vec4_to_vec3(&p));
                }
                out_world.push(v);
                out_world
            }
        }
    }
}

/// Vitrine: segments a full circle of `radius` needs so that no chord is farther than
/// `deviation` from the arc and no two neighbouring segments turn by more than `angle` (radians).
pub fn segments_per_turn(radius: f64, deviation: f64, angle: f64) -> usize {
    use std::f64::consts::PI;
    let by_angle = (2.0 * PI / angle.max(1e-3)).ceil();
    let by_deviation = if deviation < radius {
        (PI / (1.0 - deviation / radius).acos()).ceil()
    } else {
        0.0
    };
    (by_angle.max(by_deviation) as usize).clamp(4, 4096)
}

/// Vitrine: true when every point of `finer` lies within `deviation` of the segment between its
/// neighbours (so `coarse` follows the curve that closely) and `coarse` never turns by more than
/// `angle` between neighbouring segments.
fn polyline_within(coarse: &[DVec3], finer: &[DVec3], deviation: f64, angle: f64) -> bool {
    let off_segment = |p: DVec3, a: DVec3, b: DVec3| {
        let ab = b - a;
        let t = if ab.norm_squared() > 0.0 { ((p - a).dot(&ab) / ab.norm_squared()).clamp(0.0, 1.0) } else { 0.0 };
        (a + ab * t - p).norm()
    };
    let close = finer.windows(3).all(|w| off_segment(w[1], w[0], w[2]) <= deviation);
    let smooth = coarse.windows(3).all(|w| {
        let (d1, d2) = (w[1] - w[0], w[2] - w[1]);
        d1.norm() == 0.0 || d2.norm() == 0.0 || d1.angle(&d2) <= angle
    });
    close && smooth
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn circle_segments_follow_radius_and_limits() {
        // Ø100 at 0.05 mm: chord sagitta r(1-cos(pi/n)) <= d
        let n = segments_per_turn(50.0, 0.05, 15f64.to_radians());
        let sagitta = 50.0 * (1.0 - (std::f64::consts::PI / n as f64).cos());
        assert!(sagitta <= 0.05 && n >= 24);
        // tiny hole: the angle limit decides (360/15 = 24)
        assert_eq!(segments_per_turn(1.0, 0.05, 15f64.to_radians()), 24);
        // finer limits never give fewer segments
        assert!(segments_per_turn(50.0, 0.01, 5f64.to_radians()) > n);
    }
}
