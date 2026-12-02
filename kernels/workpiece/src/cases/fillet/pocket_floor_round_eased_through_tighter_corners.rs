//! A block 80 by 80 by 16, from (−40, −40, 0) to (40, 40, 16), with a pocket cut down into its top:
//! the square from (−25, −25) to (25, 25) with its four corners rounded to radius 4, cut 10 deep, so
//! that its floor is the plane z = 6 and its walls are four planes and four quarter cylinders of
//! radius 4, about the upright lines x = ±21, y = ±21.
use crate::blends::*;
use crate::prelude::*;
use workpiece_core::math::Point2;
use workpiece_shape::blend_varying;

pub fn build(s: &mut Scene) -> Built {
    let p = Point2::new;
    let (n, e, so, w) = (p(0.0, 1.0), p(1.0, 0.0), p(0.0, -1.0), p(-1.0, 0.0));
    let mut outline = hand::Sided::default();
    outline.line(p(-21.0, -25.0), p(21.0, -25.0));
    outline.arc(p(21.0, -21.0), 4.0, so, e);
    outline.line(p(25.0, -21.0), p(25.0, 21.0));
    outline.arc(p(21.0, 21.0), 4.0, e, n);
    outline.line(p(21.0, 25.0), p(-21.0, 25.0));
    outline.arc(p(-21.0, 21.0), 4.0, n, w);
    outline.line(p(-25.0, 21.0), p(-25.0, -21.0));
    outline.arc(p(-21.0, -21.0), 4.0, w, so);
    let whole = block(s, [-40.0, -40.0, 0.0], [40.0, 40.0, 16.0])?;
    let pocket = prism(outline, 6.0, 17.0, 100.0)?;
    let pocketed = apply(Op::Cut, &whole, &pocket)?;
    let floor = level(&pocketed, 6.0);
    // The radius: 4 where each side meets its corners' quarter circles,
    // 6 at each side's middle.
    let mut sizes = Vec::new();
    for (x, y) in [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)] {
        let (along, across) = (Point3::new(-y, x, 0.0), Point3::new(x, y, 0.0));
        let middle = across * 25.0 + Point3::new(0.0, 0.0, 6.0);
        sizes.push((middle, 6.0));
        sizes.push((middle + along * 21.0, 4.0));
        sizes.push((middle - along * 21.0, 4.0));
    }
    blend_varying(&pocketed, "blend", &floor, &round(4.0), &sizes)
        .map_err(|why| Grade::Refused(format!("{why:#}")))
}
