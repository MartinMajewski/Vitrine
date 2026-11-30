// Adapted from SolidCraft, crates/space-mouse/src/lib.rs
// https://github.com/tangency-labs/solidcraft (Copyright (c) 2026 SolidCraft contributors)
// Licensed under the MIT License or the Apache License, Version 2.0, at your option. See NOTICE.

//! 3D mouse input that doesn't depend on how the device is read or what the motion drives. The
//! app opens the device its own way, passes its report descriptor to [`Descriptor::parse`] and
//! each input report to [`Layout::decode`], and applies the six axes and the buttons it gets back
//! to its own camera.
#![forbid(unsafe_code)]

mod descriptor;

pub use descriptor::{Descriptor, FULL_SCALE, Field, Layout, MAX_BUTTONS, Report};
