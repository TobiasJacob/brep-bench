//! A turned part: a stepped shaft rising from a hub on a wide flange ringed by bolt holes, with flats
//! and a drilled block milled on the shaft. It lies as NIST drew it, its axis along z, from x = −263.53
//! to 263.53, y = −279.40 to 279.40 and z = 0 to 482.60 millimetres; the file is written in inches
//! (10.375, 11 and 19 inches), and the harness reads it in millimetres. Its solid is one closed B-rep
//! of 156 faces (67 cylinders, 62 planes, 13 cones, 6 tori, 4 rational B-spline surfaces and 4
//! spheres).
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "not built: the case is a reference shape, not a description. It gives the part's \
         kind, its extent and its count of faces, but none of its dimensions: the shaft's \
         steps, the hub, the flange and its bolt circle, the flats and the drilled block are \
         given nowhere but in the reference STEP file, and taking them from it would be the \
         file taken in, not a build"
            .into(),
    ))
}
