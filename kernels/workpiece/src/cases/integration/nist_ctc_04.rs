//! A machined plate: a flanged plate ringed by bolt holes, its top cut into filleted pockets and
//! islands, with a raised block of drilled holes. It lies as NIST drew it, in millimetres, from x =
//! −250 to 250, y = 0 to 780 and z = −100.64 to 30. Its solid is one closed B-rep of 483 faces (228
//! cylinders, 116 cones, 88 planes, 29 tori and 22 spheres). It fits CTC-02 in an assembly. The file
//! also holds a construction surface beside the solid, which is no part of it.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "not built: the case is a reference shape, not a description. It gives the plate's \
         kind, its extent and its count of faces, but none of its dimensions: the flange, the \
         pockets and islands, the raised block, the holes and the sizes of the fillets are given \
         nowhere but in the reference STEP file, and taking them from it would be the file taken \
         in, not a build"
            .into(),
    ))
}
