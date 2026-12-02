//! A cross of two bars standing on the plane z = 0, each 40 high, with its four walls leaning 2° in
//! from upright as they rise, so that its top is its foot's rectangle stood in by 40 tan 2° on every
//! side. One bar's foot is the rectangle from (−60, −20) to (60, 20), the other's the rectangle from
//! (−20, −60) to (20, 60): the same bar turned a quarter turn about z. Each bar has every one of its
//! twelve edges rounded to radius 8, its corners closed by spheres: it is its frustum shrunk by 8 and
//! grown again by 8.
use crate::prelude::*;
use workpiece_shape::blend_chains;

/// The bar on the foot from (−`x`, −`y`) to (`x`, `y`), 40 high, its
/// walls leaning 2° in as they rise and all its edges rounded to 8.
fn bar(s: &mut Scene, x: f64, y: f64) -> Built {
    let upright = block(s, [-x, -y, 0.0], [x, y, 40.0])?;
    // The walls: the faces not wholly on the foot or the top.
    let level = |z: f64| faces_at(&upright, move |p| near(p.z, z));
    let (foot, top) = (level(0.0), level(40.0));
    let walls: Vec<usize> = (0..upright.faces.len())
        .filter(|f| !foot.contains(f) && !top.contains(f))
        .collect();
    let leaning = done(drafted(
        &upright,
        &walls,
        Point3::Z,
        Point3::ZERO,
        2f64.to_radians(),
        false,
    ))?;
    let edges: Vec<usize> = (0..leaning.edges.len()).collect();
    blended(&leaning, &edges, &round(8.0), true)
}

pub fn build(s: &mut Scene) -> Built {
    let one = bar(s, 60.0, 20.0)?;
    let other = bar(s, 20.0, 60.0)?;
    let cross = apply(Op::Union, &one, &other)?;
    // The four inside creases, where a wall of one bar meets a wall of
    // the other halfway up: each with all it runs on into, tangent.
    let creases = pick(&cross, |_, m, _| {
        near(m.x.abs(), m.y.abs()) && m.z > 8.0 && m.z < 32.0
    });
    done(blend_chains(&cross, "blend", &creases, &round(8.0), true))
}
