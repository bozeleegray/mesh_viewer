//! Fish Drying Racks (2x1). Piece: base.
use crate::geom::v;
use crate::kits::arctic_village::{G, H, drift, lying_fish, snow_cap};
use crate::kits::desert::basket;
use crate::kits::swamp::round_pile;
use crate::kits::village::{bevel_plate, bx, cyl, diff, flat_rod, hull, rod, sphere, union};
use crate::kits::village_props::stilts_lashing;
use crate::kits::village_terrain::SNOW;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// post x positions: 12.7 mm pitch, quarter-square offset
const XP: [f64; 4] = [-19.05, -6.35, 6.35, 19.05];
/// rail radius
const RR: f64 = 0.8;
/// rail centre heights (low, middle, top)
const ZR: [f64; 3] = [SNOW + 5.0, SNOW + 13.5, SNOW + 22.0];
/// rail ends
const XE: f64 = G - 0.15;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 195;
    let mut rng = Rng::new(seed);
    let (hx, hy) = (G, H);
    let keep = union(
        &[
            vec![bx(-hx, hx, -2.5, 2.5, 0.0, 40.0)],
            XP.into_iter().map(|x| bx(x - 2.0, x + 2.0, -hy, hy, 0.0, 40.0)).collect::<Vec<_>>(),
            vec![cyl(-12.0, -7.5, 0.0, 3.6, 40.0, cfg.seg(24)), cyl(12.5, -7.5, 0.0, 4.0, 40.0, cfg.seg(24))],
        ]
        .concat(),
    );
    let mut parts = vec![rect_snow_plate(cfg, hx, hy, &mut rng, &keep)];
    let zt = ZR[2];
    let pr = 1.3;
    let br = cfg.r_haft(0.6);
    for x in XP {
        parts.push(round_pile(cfg, x, 0.0, SNOW - 0.4, zt - RR + 0.2, pr, &mut rng, false));
        // fork prongs either side of the top rail
        for sy in [-1.0, 1.0] {
            parts.push(rod(v(x, 0.0, zt - RR - 0.6), v(x, sy * 1.7, zt + 2.2), cfg.pick(0.5, 0.55), cfg.seg(12)));
            // raking props from the ground up to the middle rail
            parts.push(rod(v(x, sy * 8.6, SNOW - 0.3), v(x, sy * 0.6, ZR[1] - 1.2), br, cfg.seg(12)));
            parts.push(drift(cfg, x, sy * 8.4, SNOW - 0.1, 1.6, 1.3, 1.0, 90.0));
        }
        for &z in &ZR[..2] {
            parts.push(stilts_lashing(cfg, x, 0.0, z - 0.9, pr * 1.02, 2));
        }
        // windward drift at the foot
        parts.push(drift(cfg, x, 0.9, SNOW - 0.1, 2.6, 1.8, cfg.pick(1.3, 1.4), 90.0));
        parts.push(snow_cap(cfg, x, 0.0, SNOW - 0.1, pr + 1.1, pr + 1.1, 1.0));
    }
    for z in ZR {
        parts.push(rod(v(-XE, 0.0, z), v(XE, 0.0, z), RR, cfg.seg(16)));
    }
    for x in fish_xs() {
        parts.push(hung_fish(cfg, x, ZR[2], ZR[1]));
        parts.push(hung_fish(cfg, x, ZR[1], ZR[0]));
    }
    // basket of fish and the gutting block in front
    parts.push(basket(cfg, -12.0, -7.5, SNOW - 0.1, 3.0, 2.6, false));
    // catch filling the basket
    parts.push(cyl(-12.0, -7.5, SNOW, 3.0 - cfg.pick(0.6, 1.0) + 0.05, 1.4, cfg.seg(32)));
    for (i, [dx, dy, yaw]) in [[-0.5, -0.6, 20.0], [0.5, 0.7, 200.0]].into_iter().enumerate() {
        parts.push(lying_fish(cfg, -12.0 + dx, -7.5 + dy, SNOW + 1.3 + i as f64 * 0.5, yaw, 4.4));
    }
    parts.push(gut_block(cfg, 12.5, -7.5));
    Ok(Built { pieces: vec![("base", &union(&parts) ^ &bx(-hx, hx, -hy, hy, 0.0, 200.0))], info: Vec::new() })
}

/// One half of a split fish hanging on side (+1 / -1 in Y) from the rail at zt to the rail at zb
/// (rail centers), touching both rails: a thin tapered slab with a raised backbone.
fn split_half(cfg: &Cfg, xc: f64, side: f64, zt: f64, zb: f64) -> Manifold {
    let t = cfg.pick(0.9, 1.2);
    let y0 = side * (RR + t / 2.0 - 0.2);
    let s = sphere(1.0, cfg.seg(16));
    let l = zt - zb;
    let prof = [[0.0, 0.5], [0.18, 1.05], [0.5, 1.25], [0.82, 1.0], [1.0, 0.75]];
    let body =
        hull(&prof.iter().copied().map(|[f, hw]| s.scale(hw, t / 2.0, 0.6).translate(xc, y0, zt - f * l)).collect::<Vec<_>>());
    let yo = y0 + side * (t / 2.0 - 0.05);
    let spine =
        flat_rod(cfg, v(xc, yo, zt - 1.6), v(xc, yo, zb + 1.4), cfg.pick(0.35, 0.55), cfg.pick(0.25, 0.4), v(0.0, side, 0.0));
    union(&[body, spine])
}

fn hung_fish(cfg: &Cfg, xc: f64, zt: f64, zb: f64) -> Manifold {
    let t = cfg.pick(0.8, 1.1);
    let s = sphere(1.0, cfg.seg(12)).scale(0.4, t / 2.0, 0.4);
    let zf = zt + RR - 0.3;
    let tail = hull(&[s.translate(xc, 0.0, zf), s.translate(xc - 1.0, 0.0, zf + 1.4), s.translate(xc + 1.0, 0.0, zf + 1.4)]);
    union(&[split_half(cfg, xc, -1.0, zt, zb), split_half(cfg, xc, 1.0, zt, zb), tail])
}

/// Fish positions along the rails: three per bay at 3.0 mm pitch and one in each end bay, all at
/// least 2.9 mm clear of every post, symmetric about the center.
fn fish_xs() -> Vec<f64> {
    // one in each end bay
    let mut xs = vec![-22.9, 22.9];
    for (a, b) in XP[..3].iter().copied().zip(XP[1..].iter().copied()) {
        let c = (a + b) / 2.0;
        xs.extend([c - 3.0, c, c + 3.0]);
    }
    xs.sort_by(f64::total_cmp);
    xs
}

fn rect_snow_plate(cfg: &Cfg, hx: f64, hy: f64, rng: &mut Rng, keep: &Manifold) -> Manifold {
    let mut parts = vec![bevel_plate(-hx, hx, -hy, hy, SNOW, 0.6)];
    for _ in 0..5 {
        let (a, b, c) = (rng.uniform(4.0, 7.0), rng.uniform(2.0, 3.0), rng.uniform(0.8, 1.3));
        for _ in 0..100 {
            let x = rng.uniform(-hx + 1.0 + a, hx - 1.0 - a);
            let y = rng.uniform(-hy + 1.0 + b, hy - 1.0 - b);
            let m =
                sphere(1.0, cfg.seg(32)).scale(a, b, c).rotate(0.0, 0.0, rng.uniform(-20.0, 20.0)).translate(x, y, SNOW - 0.2);
            if (&m ^ keep).is_empty() {
                parts.push(m);
                break;
            }
        }
    }
    union(&parts)
}

/// Log-round gutting block with a knife and a fish lying on top.
fn gut_block(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let (r, h) = (2.8, 3.2);
    let blk = cyl(x, y, SNOW - 0.2, r, h + 0.2, cfg.seg(32));
    let zt = SNOW + h;
    let mut parts = vec![blk.clone()];
    if !cfg.fdm {
        parts = vec![diff(
            &blk,
            &[&cyl(x, y, zt - 0.25, r - 0.6, 0.5, cfg.seg(32)) - &cyl(x, y, zt - 1.0, r - 0.95, 2.0, cfg.seg(32))],
        )];
    }
    let bt = cfg.pick(0.7, 1.1);
    let s = sphere(1.0, cfg.seg(16));
    let blade = hull(&[
        s.scale(0.6, 0.6, bt / 2.0).translate(0.0, 0.0, 0.0),
        s.scale(0.6, 0.35, bt / 2.0).translate(3.2, -0.25, 0.0),
        s.scale(0.3, 0.3, bt / 2.0).translate(4.2, 0.2, 0.0),
    ]);
    let rh = cfg.pick(0.55, 0.6);
    let handle = rod(v(-3.0, 0.0, 0.0), v(0.2, 0.0, 0.0), rh, cfg.seg(12));
    let knife = union(&[blade.translate(0.0, 0.0, bt / 2.0 - 0.1), handle.translate(0.0, 0.0, rh - 0.1)]);
    parts.push(knife.rotate(0.0, 0.0, 35.0).translate(x - 1.0, y - 1.2, zt));
    parts.push(lying_fish(cfg, x + 0.4, y + 1.0, zt, -15.0, 4.6));
    union(&parts)
}
