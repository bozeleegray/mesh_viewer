//! Flat roofs and their hatches, from `village/vkit_flat.py`.
use crate::geom::linspace;
use crate::kits::village::{bx, cyl, diff, union};
use crate::{Cfg, Manifold};

/// Open hatch through a floor whose top is z: returns (hole cutter, lid). The plank lid lies
/// flipped back on the floor on lid_side ('+x' or '-y'), with two straps and a ring.
/// Returns (hole cutter, lid). Shared from the Stone Guard Tower (#175).
pub fn roof_hatch(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, lid_side: &str, depth: f64) -> [Manifold; 2] {
    let hole = bx(x0, x1, y0, y1, z - depth - 1.0, z + 1.0);
    let th = cfg.fdm_min(0.9, 1.0);
    let lx0: f64;
    let lx1: f64;
    let ly0: f64;
    let ly1: f64;
    if lid_side == "+x" {
        lx0 = x1 + 0.4;
        lx1 = x1 + 0.4 + (x1 - x0);
        ly0 = y0;
        ly1 = y1;
    } else {
        lx0 = x0;
        lx1 = x1;
        ly0 = y0 - 0.4 - (y1 - y0);
        ly1 = y0 - 0.4;
    }
    let lid = bx(lx0, lx1, ly0, ly1, z - 0.05, z + th);
    let gw = cfg.pick(0.34, 0.55);
    let along_x = lid_side == "+x";
    let g: Vec<Manifold>;
    let st: Vec<Manifold>;
    let ring: Manifold;
    if along_x {
        g = linspace(ly0, ly1, 4).collect::<Vec<_>>()[1..linspace(ly0, ly1, 4).collect::<Vec<_>>().len() - 1]
            .iter()
            .copied()
            .map(|y| bx(lx0 - 1.0, lx1 + 1.0, y - gw / 2.0, y + gw / 2.0, z + th - 0.3, z + th + 1.0))
            .collect::<Vec<_>>();
        st = [lx0 + 1.3, lx1 - 1.3]
            .into_iter()
            .map(|x| bx(x - 0.5, x + 0.5, ly0 - 0.15, ly1 + 0.15, z - 0.05, z + th + 0.3))
            .collect::<Vec<_>>();
        ring = cyl(lx1 - 1.4, (ly0 + ly1) / 2.0, z + th - 0.05, 0.8, 0.45, 16);
    } else {
        g = linspace(lx0, lx1, 4).collect::<Vec<_>>()[1..linspace(lx0, lx1, 4).collect::<Vec<_>>().len() - 1]
            .iter()
            .copied()
            .map(|x| bx(x - gw / 2.0, x + gw / 2.0, ly0 - 1.0, ly1 + 1.0, z + th - 0.3, z + th + 1.0))
            .collect::<Vec<_>>();
        st = [ly0 + 1.3, ly1 - 1.3]
            .into_iter()
            .map(|y| bx(lx0 - 0.15, lx1 + 0.15, y - 0.5, y + 0.5, z - 0.05, z + th + 0.3))
            .collect::<Vec<_>>();
        ring = cyl((lx0 + lx1) / 2.0, ly0 + 1.4, z + th - 0.05, 0.8, 0.45, 16);
    }
    [hole, union(&[vec![diff(&lid, &g)], st, vec![ring]].concat())]
}
