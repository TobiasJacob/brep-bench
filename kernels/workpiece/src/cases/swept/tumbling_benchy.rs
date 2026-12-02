//! The solid #3DBenchy fills as it tumbles through space: it rolls, pitches and yaws at three rates at
//! once while it is carried along a spline.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "not built: the body tumbled is the boat of integration/benchy as this kernel builds it, \
         and Workpiece does not build that case (its 1385 faces have not been remodelled), so \
         there is no boat to sweep"
            .into(),
    ))
}
