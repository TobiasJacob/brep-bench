//! A sheet-metal bracket: a slotted and pierced web with flanges bent off it, among them an angled tab
//! with a large hole, from a sheet 1.9075 mm (0.0751 in) thick bent to inside radii of 6.35 mm (1/4
//! in); its round holes and slot ends are of inch sizes, 3/16 in to 2 in across. It lies as NIST drew
//! it, in millimetres, from x = −249.56 to 53.40, y = 0 to 485.44 and z = 0 to 162.69. Its solid is one
//! closed B-rep of 120 faces (62 planes and 58 cylinders).
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "not built: the case is a reference shape, not a description. It gives the sheet's \
         thickness, the bends' inside radius and the range of the holes' sizes, but not the \
         web's outline, the flanges' lengths and angles, nor where each hole and slot is or how \
         large: those are given nowhere but in the reference STEP file, and taking them from it \
         would be the file taken in, not a build"
            .into(),
    ))
}
