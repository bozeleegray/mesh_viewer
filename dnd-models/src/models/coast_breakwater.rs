//! Breakwater with a harbor light, 3x1 in two modular pieces: a 2-square straight segment and a
//! 1-square round head. The rubble mound stands 12.5 mm above the water base: armour stones in three
//! courses on each flank, a capstone path along the crest, swash lines along both toes and round the
//! head. The head carries a stone plinth with a small iron light (post, rungs, gallery, glazed lantern,
//! conical cap). Both ends of a segment are cut flat on one profile, so segments chain to any length.
use crate::geom::{V3, linspace, v};
use crate::kits::coast::{bollard, stone, wash};
use crate::kits::swamp::{WATER, coil, water_plate};
use crate::kits::village::{G, arange, bx, cone, cyl, diff, hull, prism, revolve, rod, section, sphere, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// crest path top
const BW_Z: f64 = 12.5;
/// half-width of the crest path
const BW_YT: f64 = 5.6;
/// half-width of the mound at the water
const BW_YB: f64 = 11.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 270;
    let mut rng = Rng::new(seed as u64);
    let seg = bw_segment(cfg, &mut rng, 2.0 * G).translate(-G / 2.0, 0.0, 0.0);
    let head = bw_head(cfg, &mut Rng::new((seed + 1) as u64)).translate(G, 0.0, 0.0);
    Ok(Built { pieces: vec![("segment", seg), ("head", head)], info: Vec::new() })
}

/// Mound cross-section in (y, z): toe at the water, about 60-degree flanks, flat crest.
fn bw_profile() -> Vec<[f64; 2]> {
    vec![[-BW_YB, 0.0], [BW_YB, 0.0], [BW_YT + 0.6, BW_Z - 0.8], [BW_YT, BW_Z], [-BW_YT, BW_Z], [-BW_YT - 0.6, BW_Z - 0.8]]
}

fn bw_core(x0: f64, x1: f64) -> Manifold {
    prism(&bw_profile(), x0, x1)
}

/// Height of the flank surface at plan offset |y| from the axis.
fn bw_flank(y: f64) -> f64 {
    let y = y.abs();
    if y <= BW_YT {
        return BW_Z;
    }
    WATER.max((BW_YB - y) / (BW_YB - BW_YT - 0.6) * (BW_Z - 0.8))
}

/// Armour stones bedded into both flanks between x0 and x1 (clipped to that slab so the ends stay
/// flat): three staggered courses per flank, large at the toe and smaller toward the crest. round_end:
/// (xc, R) also lays a fan of stones round a semicircular head of radius R centered at x = xc.
fn armour(cfg: &Cfg, x0: f64, x1: f64, rng: &mut Rng, keep: &Manifold, round_end: Option<[f64; 2]>) -> Manifold {
    let mut stones = Vec::new();
    let rows = vec![v(BW_YB - 1.2, 2.4, 2.2), v(BW_YB - 3.4, 2.1, 2.0), v(BW_YT + 1.4, 1.8, 1.7)];
    for sy in [-1.0, 1.0] {
        for V3([yo, r, rz]) in rows.iter().copied() {
            let mut x = x0 - rng.uniform(0.0, r);
            while x < x1 + r {
                let rx = r * rng.uniform(0.85, 1.25);
                let cz = bw_flank(yo) - rz * 0.35;
                stones.push(stone(cfg, x + rx, sy * (yo + rng.uniform(-0.4, 0.4)), cz, rx, r * 0.9, rz, rng, None));
                x += 2.0 * rx * rng.uniform(0.8, 0.95);
            }
        }
    }
    if let Some([xc, _]) = round_end {
        for V3([yo, r, rz]) in rows.iter().copied() {
            let n = (PI * yo / (1.8 * r)) as i64 + 1;
            for a in linspace(-90.0, 90.0, n as usize) {
                let (ca, sa) = (a.to_radians().cos(), a.to_radians().sin());
                let cz = bw_flank(yo) - rz * 0.35;
                stones.push(stone(cfg, xc + yo * ca, yo * sa, cz, r * rng.uniform(0.9, 1.2), r * 0.9, rz, rng, Some(a)));
            }
        }
    }
    &union(&stones) ^ keep
}

/// Crest path of rough capstones: slabs with 0.4 mm joints, tops jittered by up to 0.3 mm.
fn cap_stones(cfg: &Cfg, x0: f64, x1: f64, rng: &mut Rng) -> Vec<Manifold> {
    let mut cuts = Vec::new();
    let mut x = x0;
    while x < x1 - 0.5 {
        let ln = rng.uniform(4.5, 7.0);
        cuts.push(bx(x - 0.2, x + 0.2, -BW_YT - 1.0, BW_YT + 1.0, BW_Z - 0.4, BW_Z + 1.0));
        if !cfg.fdm {
            let ys = rng.uniform(-1.6, 1.6);
            cuts.push(bx(x, (x + ln).min(x1), ys - 0.2, ys + 0.2, BW_Z - 0.4, BW_Z + 1.0));
        }
        x += ln;
    }
    cuts
}

/// Water plate with swash lines along both toes of the mound and a few breaking wave crests on the
/// seaward side (-Y).
fn bw_water(cfg: &Cfg, nx: f64, rng: &mut Rng, x0: f64, x1: f64) -> Manifold {
    let plate = water_plate(cfg, nx, 1.0, rng, &[], None, &[]);
    let (rw, rh) = (cfg.fdm_min(0.8, 1.1), cfg.pick(0.35, 0.45));
    let hy = G / 2.0 - 1.0;
    let mut lines = Vec::new();
    for (sy, offs) in [(-1.0, [1.0, 2.6]), (1.0, [vec![1.0][0], vec![1.0][1]])] {
        for o in offs {
            let xs = arange(x0 + 0.8, x1 - 0.7, 2.0);
            let ph = rng.uniform(0.0, 2.0 * PI);
            let pts = xs.iter().copied().map(|x| [x, sy * hy.min(BW_YB + o + 0.35 * (x * 0.7 + ph).sin())]).collect::<Vec<_>>();
            lines.push(wash(cfg, &pts, rw, rh));
        }
    }
    union(&[vec![plate], lines].concat())
}

/// Small harbor light on an iron post standing on a stone plinth at z: a flanged foot, a tapering
/// post with two climbing rungs, a gallery ring on a 45-degree collar, a glazed lantern with four
/// bars, a conical cap and a ball vent.
fn iron_light(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let sg = cfg.seg(32);
    let pr = cfg.pick(1.0, 1.1);
    // plinth drum
    // foot flange
    // post
    let mut parts = vec![
        cone(x, y, z - 0.1, 3.4, 3.0, 2.2, sg),
        cyl(x, y, z + 2.0, 2.0, 0.8, sg),
        cone(x, y, z + 2.6, pr * 1.3, pr, 15.0, cfg.seg(16)),
    ];
    let zt = z + 17.4;
    let rr = cfg.r_haft(0.45);
    // climbing rungs
    for [zr, s] in [[z + 7.0, 1.0], [z + 11.0, -1.0]] {
        parts.push(rod(v(x, y, zr), v(x, y + s * 2.4, zr), rr, cfg.seg(12)));
    }
    // collar
    parts.push(hull(&[cyl(x, y, zt - 2.2, pr, 0.01, sg), cyl(x, y, zt - 0.01, pr + 2.2, 0.01, sg)]));
    // gallery
    parts.push(cyl(x, y, zt - 0.02, 3.0, cfg.pick(0.8, 1.3), sg));
    let gl = 1.9;
    // glass
    parts.push(cyl(x, y, zt + 0.7, gl, 4.0, sg));
    if !cfg.fdm {
        for a in [0.0_f64, 90.0, 180.0, 270.0] {
            let (c, s_) = (a.to_radians().cos(), a.to_radians().sin());
            parts.push(cyl(x + gl * c, y + gl * s_, zt + 0.7, cfg.r_haft(0.4), 4.0, cfg.seg(12)));
        }
    }
    // cap rim
    parts.push(cyl(x, y, zt + 4.6, 2.5, cfg.pick(0.6, 1.1), sg));
    // conical cap
    parts.push(cone(x, y, zt + 5.1, 2.5, 0.6, 2.0, sg));
    // vent ball
    parts.push(sphere(1.0, cfg.seg(14)).scale(0.9, 0.9, 0.9).translate(x, y, zt + 7.3));
    // a handrail ring round the gallery would be too fine to print: four stanchion stubs instead
    if !cfg.fdm {
        for a in [45.0_f64, 135.0, 225.0, 315.0] {
            let (c, s_) = (a.to_radians().cos(), a.to_radians().sin());
            parts.push(cyl(x + 2.5 * c, y + 2.5 * s_, zt + 0.7, 0.35, 1.6, cfg.seg(8)));
        }
    }
    union(&parts)
}

/// Straight breakwater segment, L long and 1 square wide, centered on the origin. Both ends are cut
/// flat on the same profile, so segments butt end to end in any number (and the head on the east).
fn bw_segment(cfg: &Cfg, rng: &mut Rng, l: f64) -> Manifold {
    let hx = l / 2.0;
    let water = bw_water(cfg, l / G, rng, -hx + 0.2, hx - 0.2);
    let slab = bx(-hx + 0.2, hx - 0.2, -G / 2.0 + 0.2, G / 2.0 - 0.2, 0.0, 40.0);
    let core = bw_core(-hx + 0.2, hx - 0.2);
    let armour_ = armour(cfg, -hx + 0.2, hx - 0.2, rng, &slab, None);
    let body = diff(&union(&[core, armour_]), &cap_stones(cfg, -hx + 3.0, hx - 0.5, rng));
    // a bollard and a mooring ring on the harbor (+Y) side; wrack on a stone
    let adds = vec![bollard(cfg, -hx + 9.0, BW_YT - 2.2, BW_Z), coil(cfg, hx - 10.0, 1.4, BW_Z - 0.1, 2.8, 3)];
    union(&[vec![water, body], adds].concat())
}

/// Breakwater head, 1 square, centered on the origin: the mound ends in a round head armoured all
/// round, with a stone plinth and the iron light on the crest. Its west end matches the segment.
fn bw_head(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let h = G / 2.0;
    let x0 = -h + 0.2;
    let xc = 0.0;
    let water = bw_water(cfg, 1.0, rng, x0, h - 0.2);
    // core: the straight profile to xc, then a revolved head
    let core = bw_core(x0, xc);
    let cs = section(&[[0.0, 0.0], [BW_YB, 0.0], [BW_YT + 0.6, BW_Z - 0.8], [BW_YT, BW_Z], [0.0, BW_Z]]);
    let head = &revolve(&cs, cfg.seg(64)).translate(xc, 0.0, 0.0) ^ &bx(xc, h, -G, G, -1.0, 40.0);
    let keep = bx(x0, h - 0.2, -h + 0.2, h - 0.2, 0.0, 40.0);
    let armour_ = armour(cfg, x0, xc, rng, &keep, Some([xc, BW_YB]));
    let body = diff(&union(&[core, head, &armour_ ^ &keep]), &cap_stones(cfg, x0 + 2.5, xc - 4.0, rng));
    // swash round the head too
    let (rw, rh) = (cfg.fdm_min(0.8, 1.1), cfg.pick(0.35, 0.45));
    let pts = arange(-85.0, 86.0, 12.0)
        .into_iter()
        .map(f64::to_radians)
        .collect::<Vec<_>>()
        .into_iter()
        .map(|a| [xc + (BW_YB + 1.0) * a.cos(), (BW_YB + 1.0) * a.sin()])
        .collect::<Vec<_>>();
    let pts = pts.iter().copied().map(|[px, py]| [px.min(h - 1.0), (-h + 1.0).max((h - 1.0).min(py))]).collect::<Vec<_>>();
    let adds = vec![wash(cfg, &pts, rw, rh), iron_light(cfg, xc + 1.0, 0.0, BW_Z)];
    union(&[vec![water, body], adds].concat())
}
