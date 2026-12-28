use crate::geom::v;
use crate::kits::arctic_village::snow_cap;
use crate::kits::swamp::round_pile;
use crate::kits::village::{arange, bevel_plate, bx, cyl, diff, rod, sphere, union};
use crate::kits::village_terrain::SNOW;
use crate::rng::Rng;
use crate::{Cfg, Manifold};

pub const G: f64 = 25.4;
pub const H: f64 = G / 2.0;
/// deck y range
pub const JY0: f64 = -2.6;
/// deck y range
pub const JY1: f64 = 7.4;
/// pile rows
pub const PYS: [f64; 2] = [-1.3, 6.1];
/// deck underside (stringer tops)
pub const ZS: f64 = SNOW + 8.0;
/// deck top
pub const ZT: f64 = ZS + 1.8;
/// pile radius
pub const PR: f64 = 1.3;

pub fn ice(cfg: &Cfg, hx: f64, rng: &mut Rng, keep: &Manifold) -> Manifold {
    let plate = bevel_plate(-hx, hx, -H, H, SNOW, 0.6);
    if cfg.fdm {
        return plate;
    }
    let mut cuts = Vec::new();
    let cr = 0.25;
    for _ in 0..(hx / 4.0) as i64 {
        let mut p = [rng.uniform(-hx + 2.0, hx - 2.0), rng.uniform(-H + 1.5, H - 1.5)];
        let mut a = rng.uniform(0.0, 360.0);
        for _ in 0..3 {
            a += rng.uniform(-35.0, 35.0);
            let len = rng.uniform(2.0, 3.5);
            let q = [p[0] + len * a.to_radians().cos(), p[1] + len * a.to_radians().sin()];
            let seg = rod(v(p[0], p[1], SNOW), v(q[0], q[1], SNOW), cr, cfg.seg(8));
            if q[0].abs() > hx - 1.2 || q[1].abs() > H - 1.2 || !(&seg ^ keep).is_empty() {
                break;
            }
            cuts.extend([seg, sphere(cr, cfg.seg(8)).translate(q[0], q[1], SNOW)]);
            p = q;
        }
    }
    diff(&plate, &cuts)
}

/// Pile pair at x: two log piles with heave collars and snow caps in the ice and a cross brace.
pub fn bent(cfg: &Cfg, x: f64, rng: &mut Rng) -> Manifold {
    let mut parts = Vec::new();
    for py in PYS {
        parts.push(round_pile(cfg, x, py, SNOW - 0.4, ZS - 1.8, PR, rng, false));
        parts.push(cyl(x, py, SNOW - 0.2, PR + 0.9, cfg.pick(0.8, 0.9), cfg.seg(28)));
        parts.push(snow_cap(cfg, x, py, SNOW + 0.5, PR + 0.8, PR + 0.8, 0.6));
    }
    let br = cfg.r_haft(0.5);
    parts.push(rod(v(x, PYS[0], SNOW + 1.2), v(x, PYS[1], ZS - 2.2), br, cfg.seg(12)));
    union(&parts)
}

/// Stringers on the pile rows and a cross-planked deck from x0 to x1.
pub fn deck(cfg: &Cfg, x0: f64, x1: f64, rng: &mut Rng) -> Manifold {
    let parts = PYS.into_iter().map(|py| bx(x0, x1, py - 1.0, py + 1.0, ZS - 2.0, ZS + 0.1)).collect::<Vec<_>>();
    let mut deck = bx(x0, x1, JY0, JY1, ZS, ZT);
    if !cfg.fdm {
        let mut cuts = arange(x0 + 2.8, x1 - 0.5, 2.8)
            .into_iter()
            .map(|x| bx(x - 0.17, x + 0.17, JY0 - 1.0, JY1 + 1.0, ZT - 0.3, ZT + 1.0))
            .collect::<Vec<_>>();
        // ragged plank ends along both deck edges
        let edges = [vec![x0], arange(x0 + 2.8, x1 - 0.5, 2.8).into_iter().collect::<Vec<_>>(), vec![x1]].concat();
        for (xa, xb) in edges[..edges.len() - 1].iter().copied().zip(edges[1..].iter().copied()) {
            for [ye, sg] in [[JY0, 1.0], [JY1, -1.0]] {
                let d = rng.uniform(0.0, 0.5);
                if d > 0.15 {
                    cuts.push(bx(
                        xa + 0.17,
                        xb - 0.17,
                        ye.min(ye + sg * d) - 0.01,
                        ye.max(ye + sg * d) + 0.01,
                        ZT - 0.6,
                        ZT + 1.0,
                    ));
                }
            }
        }
        deck = diff(&deck, &cuts);
    }
    union(&[parts, vec![deck]].concat())
}
