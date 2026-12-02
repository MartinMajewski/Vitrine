// Vendored from foxtrot (https://github.com/Formlabs/foxtrot), triangulate/src/stats.rs,
// rev 69fb376. Copyright (c) 2021 Formlabs. Licensed under the MIT License or the Apache License,
// Version 2.0, at your option. Modified for Vitrine (see NOTICE).

#[derive(Default)]
pub struct Stats {
    pub num_shells: usize,
    pub num_faces: usize,
    pub num_errors: usize,
    pub num_panics: usize,
    /// Vitrine: the largest distance between a final triangle's centroid and its surface.
    pub max_deviation: f64,
}

impl Stats {
    // Combine two triangulations with an associative binary operator
    // (why yes, this _is_ a monoid)
    pub fn combine(mut a: Self, b: Self) -> Self {
        a.num_shells += b.num_shells;
        a.num_faces += b.num_faces;
        a.num_errors += b.num_errors;
        a.num_panics += b.num_panics;
        a.max_deviation = a.max_deviation.max(b.max_deviation);
        a
    }
}
