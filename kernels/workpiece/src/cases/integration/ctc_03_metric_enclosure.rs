//! A metric re-authoring with a 240 × 370 mm deck, 2 mm stock, and seven formed bends with 6 mm
//! inside radii. It has opposed mounting flanges, a recessed side wall with an inset attachment for a
//! 45° service flange, and 17 openings. Each ventilation slot is 20 mm wide with a 90 mm straight run
//! and 110 mm overall length. The reference is the formed enclosure in millimetres, in its published
//! assembly frame with the deck parallel to XY.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "not built: the description gives the deck (240 by 370), the stock (2), the bends' inside \
         radius (6), one flange's angle (45°) and the ventilation slots' size, but not the \
         flanges' and walls' lengths, which way and where each of the seven bends goes, how deep \
         the side wall is recessed, nor where the 17 openings are or (but for the slots) how \
         large: the part is given in full only by the reference STEP file, and taking it from \
         that would be the file taken in, not a build"
            .into(),
    ))
}
