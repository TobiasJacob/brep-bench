//! A machined plate: a dog-bone outline with notches in its long edges, four lugs below, a hexagonal
//! boss on top, slots and through holes, and two side drills ending in conical points. The lug root
//! fillets end on the curved waist walls. It lies as NIST drew it, in millimetres, from x = −400 to
//! 400, y = −225 to 225 and z = −100 to 50. Its solid is one closed B-rep of 117 faces (57 cylinders,
//! 56 planes and 4 cones).
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "not built: the case is a reference shape, not a description. It gives the part's kind, \
         its extent and its count of faces, but none of its dimensions: the dog-bone outline and \
         its notches, the lugs, the hexagonal boss, the slots, the holes and the side drills are \
         given by place and size nowhere but in the reference STEP file, and taking them from it \
         would be the file taken in, not a build"
            .into(),
    ))
}
