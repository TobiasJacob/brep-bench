//! A cast housing: a hollow block whose top is a pocket with a raised rim and a ring of bolt holes,
//! with a round boss and its bolt circle on one side and bolted feet below, filleted throughout. It
//! lies as NIST drew it, in millimetres, from x = −340.01 to 340.01, y = −40.00 to 820.00 and z =
//! −360.00 to 40.16. Its solid is one closed B-rep of 635 faces (314 cylinders, 158 cones, 105 planes,
//! 34 B-spline surfaces and 24 spheres). It fits CTC-04 in an assembly. The file also holds two
//! construction surfaces beside the solid, which are no part of it.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "not built: the case is a reference shape, not a description. It gives the housing's \
         kind, its extent and its count of faces, but none of its dimensions: the walls, the \
         pocket and its rim, the boss, the feet, the bolt holes and the sizes of its many \
         fillets are given nowhere but in the reference STEP file, and taking them from it would \
         be the file taken in, not a build"
            .into(),
    ))
}
