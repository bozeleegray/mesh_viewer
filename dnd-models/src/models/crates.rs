//! `crates` (1x1): four braced crates, one on top of two others.
use crate::kits::village::{bx, diff, union};
use crate::kits::village_base::{PH, S, plate};
use crate::{Built, Cfg, Manifold, Result};

fn crate_box(s: f64) -> Manifold {
    let h = s / 2.0;
    let core = bx(-h, h, -h, h, 0.0, s);
    let mut g = Vec::new();
    for k in 1..4 {
        let z = s * k as f64 / 4.0;
        g.extend([
            bx(-h - 1.0, h + 1.0, -h - 0.2, -h + 0.25, z - 0.15, z + 0.15),
            bx(-h - 1.0, h + 1.0, h - 0.25, h + 0.2, z - 0.15, z + 0.15),
            bx(-h - 0.2, -h + 0.25, -h - 1.0, h + 1.0, z - 0.15, z + 0.15),
            bx(h - 0.25, h + 0.2, -h - 1.0, h + 1.0, z - 0.15, z + 0.15),
        ]);
        let x = -h + s * k as f64 / 4.0;
        g.push(bx(x - 0.15, x + 0.15, -h - 1.0, h + 1.0, s - 0.25, s + 0.2));
    }
    let core = diff(&core, &g);
    let (e, p) = (1.0, 0.4);
    let mut edges = Vec::new();
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            edges.push(bx(
                (sx * (h - e + 0.1)).min(sx * (h + p)),
                (sx * (h - e + 0.1)).max(sx * (h + p)),
                (sy * (h - e + 0.1)).min(sy * (h + p)),
                (sy * (h - e + 0.1)).max(sy * (h + p)),
                0.0,
                s,
            ));
        }
    }
    for z0 in [0.0, s - e] {
        edges.push(&bx(-h - p, h + p, -h - p, h + p, z0, z0 + e) - &bx(-h + e, h - e, -h + e, h - e, z0 - 1.0, z0 + e + 1.0));
    }
    // diagonal braces on two faces
    for sy in [-1.0, 1.0] {
        let l = (s - 2.0 * e).hypot(s - 2.0 * e);
        let br = bx(-l / 2.0, l / 2.0, -0.5, 0.5, -0.5, 0.5).rotate(0.0, -45.0, 0.0).translate(0.0, sy * (h + p - 0.5), s / 2.0);
        edges.push(&br ^ &bx(-h, h, -h - p - 1.0, h + p + 1.0, e - 0.1, s - e + 0.1));
    }
    union(&[vec![core], edges].concat())
}

pub fn build(_cfg: &Cfg) -> Result<Built> {
    let c1 = crate_box(9.0).translate(-5.0, -3.0, PH);
    let c2 = crate_box(9.0).rotate(0.0, 0.0, 8.0).translate(5.2, -2.6, PH);
    let c3 = crate_box(8.0).rotate(0.0, 0.0, -12.0).translate(0.0, -2.8, PH + 9.0);
    let c4 = crate_box(7.0).rotate(0.0, 0.0, 25.0).translate(3.5, 6.5, PH);
    Ok(Built { pieces: vec![("prop", union(&[plate(S, S), c1, c2, c3, c4]))], info: Vec::new() })
}
