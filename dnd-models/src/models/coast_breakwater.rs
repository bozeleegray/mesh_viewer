//! Breakwater with a harbor light, 3x1 in two modular pieces: a 2-square straight segment and a
//! 1-square round head. The rubble mound stands 12.5 mm above the water base: armour stones in three
//! courses on each flank, a capstone path along the crest, swash lines along both toes and round the
//! head. The head carries a stone plinth with a small iron light (post, rungs, gallery, glazed lantern,
//! conical cap). Both ends of a segment are cut flat on one profile, so segments chain to any length.
//! Detail pass (#2479), on the head only: a giant moth has fallen in love with the light and hugs it. The goblin that keeps the
//! light tries to lure it off with a hand lantern, a net behind its back; so far only a little moth has come, and sits on its nose.
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::coast::{bollard, stone, wash};
use crate::kits::goblin::{Mood, Trunk, foot_ops, grip_hand_ops, head_ears};
use crate::kits::insect::polygon;
use crate::kits::limbs::FlatCone;
use crate::kits::place::{Disc, Local, two_bone};
use crate::kits::sculpt::vine;
use crate::kits::swamp::{WATER, coil, water_plate};
use crate::kits::village::{G, arange, bx, cone, cyl, diff, hull, prism, revolve, rod, section, solid, sphere, union};
use crate::rng::Rng;
use crate::sdf::{Cone, Field, Func, Op, Prim, Ring, Sphere, add, smax, sub};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// crest path top
const BW_Z: f64 = 12.5;
/// half-width of the crest path
const BW_YT: f64 = 5.6;
/// half-width of the mound at the water
const BW_YB: f64 = 11.6;
/// place of the iron light on the head
const LIGHT_X: f64 = 1.0;
/// origin of the moth: on the axis of the light, about the middle of its glass
const MOTH: V3 = v(LIGHT_X, 0.0, BW_Z + 20.5);
/// soles of the goblin
const KEEPER: V3 = v(-5.8, -0.3, BW_Z - 0.15);
/// the keeper's hand with the lantern
const LURE: V3 = v(-3.2, -4.3, 23.6);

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
    // strong enough for the moth
    let pr = cfg.pick(1.2, 1.5);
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
    parts.push(hull(&[cyl(x, y, zt - 2.2, pr, 0.01, sg), cyl(x, y, zt - 0.01, 3.2, 0.01, sg)]));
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
/// round, with a stone plinth, the iron light, the moth and the keeper on the crest. Its west end matches the segment.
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
    let mut adds = vec![wash(cfg, &pts, rw, rh), iron_light(cfg, xc + LIGHT_X, 0.0, BW_Z)];
    // the keeper shares a field with what it holds, so that hands and handles blend
    let held = net(cfg).into_iter().chain(lure(cfg)).chain(keeper(cfg)).collect();
    for ops in [moth(cfg), held] {
        adds.push(solid(Field::from_ops(&ops, cfg.vox(0.1), 0.5)));
    }
    union(&[vec![water, body], adds].concat())
}

// ---------------------------------------------------------------- the moth and the keeper

/// Outlines of the right half of the wings in the plane of the lantern: (out from the middle, up from `MOTH`).
const FOREWING: [[f64; 2]; 9] =
    [[0.8, 2.2], [4.0, 4.3], [8.0, 6.0], [11.0, 6.6], [11.0, 4.6], [10.0, 2.4], [9.0, 0.2], [5.0, -0.7], [0.8, -0.9]];
const HINDWING: [[f64; 2]; 9] =
    [[0.8, 0.5], [5.0, 0.7], [8.2, -0.3], [9.1, -2.6], [8.0, -5.1], [5.5, -6.8], [3.2, -6.3], [1.6, -3.5], [0.8, -2.2]];

/// A closed outline with its corners cut off three times.
fn softened(outline: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut p = outline.to_vec();
    for _ in 0..3 {
        p = (0..p.len())
            .flat_map(|i| {
                let (a, b) = (p[i], p[(i + 1) % p.len()]);
                [0.25, 0.75].map(|t| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t])
            })
            .collect();
    }
    p
}

/// Signed distance to a heart that stands on its tip at the origin, about 1.1 high.
fn heart(x: f64, z: f64) -> f64 {
    let x = x.abs();
    if x + z > 1.0 {
        return (x - 0.25).hypot(z - 0.75) - 2.0_f64.sqrt() / 4.0;
    }
    let m = 0.5 * (x + z).max(0.0);
    x.hypot(z - 1.0).min((x - m).hypot(z - m)).copysign(x - z)
}

/// All four wings: upright sheets that sweep back toward the tips, the hindwings in front of the forewings, with a raised heart
/// on each wing on both faces, veins and a groove along the edge (resin).
fn wings(cfg: &Cfg) -> impl Prim + 'static {
    let half = cfg.pick(0.42, 0.6);
    let fdm = cfg.fdm;
    // outline, how far back, tip and size of the heart, root and directions of the veins
    let sheets = [
        (softened(&FOREWING), 4.6, [7.3, 1.2], 2.6, [0.8, 0.6], [32.0, 21.0, 10.0, -2.0]),
        (softened(&HINDWING), 4.0, [6.0, -4.7], 2.0, [0.8, -0.4], [-8.0, -24.0, -42.0, -60.0]),
    ];
    let f = move |p: V3| {
        let q = p - MOTH;
        let (u, z) = (q[0].abs(), q[2]);
        let steep = (0.04 * u).hypot(1.0);
        let mut d = f64::INFINITY;
        for (outline, back, tip, size, root, veins) in &sheets {
            let edge = polygon([u, z], outline);
            let h = heart((u - tip[0]) / size, (z - tip[1]) / size) * size;
            let mut t = half + 0.25 * (0.5 - h / 0.25).clamp(0.0, 1.0);
            if !fdm && h > 0.35 {
                let (x, y) = (u - root[0], z - root[1]);
                for a in veins {
                    let (s, c) = f64::to_radians(*a).sin_cos();
                    if x * c + y * s > 0.0 {
                        t += 0.14 * (-((y * c - x * s) / 0.2).powi(2)).exp();
                    }
                }
                t -= 0.08 * (-((edge + 0.8) / 0.18).powi(2)).exp();
            }
            let sheet = ((q[1] - back - 0.02 * u * u).abs() - t) / steep;
            d = d.min(smax(sheet, edge, 0.15));
        }
        d
    };
    Func(f, MOTH + v(-11.2, 3.0, -7.0), MOTH + v(11.2, 8.0, 6.8))
}

/// The moth: it hangs on the back of the lantern, all six legs round it, and rests its chin on the cap.
fn moth(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(MOTH, M3::ID, 1.0);
    let (leg, thin) = (cfg.r_haft(0.45), cfg.r_feature(0.3));
    let mut o = vec![
        add(k.ell([0.0, 3.7, 0.6], [1.95, 1.9, 2.9]), 0.0),
        add(k.vine(&[[0.0, 3.9, -1.0], [0.0, 4.5, -3.0], [0.0, 4.9, -5.4], [0.0, 4.9, -7.6]], &[1.7, 1.65, 1.3, 0.6]), 0.4),
        add(k.cone([0.0, 3.3, 3.0], [0.0, 1.4, 5.4], 1.25, 1.05), 0.4),
        add(k.sphere([0.0, 1.0, 5.9], 1.5), 0.3),
    ];
    if !cfg.fdm {
        // rings of the abdomen
        for (y, z, r) in [(4.5, -3.0, 1.68), (4.72, -4.2, 1.51), (4.88, -5.4, 1.33), (4.93, -6.5, 1.0)] {
            o.push(sub(Ring(k.p(0.0, y, z), k.dir(0.0, 0.2, -1.0), r, 0.16), 0.08));
        }
    }
    // the fur collar: tufts that point up and out
    let axis = v(0.0, -1.9, 2.4).unit();
    let (a, b) = (v(1.0, 0.0, 0.0), axis.cross(v(1.0, 0.0, 0.0)));
    for (n, r, rise, turn) in cfg.choose(vec![(11, 1.75, -0.9, 0.0), (10, 1.5, 0.0, 0.3)], vec![(7, 1.7, -0.6, 0.0)]) {
        for i in 0..n {
            let (s, c) = (2.0 * PI * f64::from(i) / f64::from(n) + turn).sin_cos();
            let (mid, d) = (v(0.0, 2.7, 3.5) + axis * rise, a * c + b * s);
            let (p, q) = (mid + d * (r - 0.75), mid + d * (r + 0.35) + axis * 0.8);
            o.push(add(k.cone(p.0, q.0, 0.62, thin), 0.12));
        }
    }
    o.push(add(wings(cfg), 0.25));
    for s in [-1.0, 1.0] {
        // front and middle leg round the glass, hind leg on the gallery
        let hug = [
            [[1.3, 2.7, 1.4], [2.9, 1.9, 1.5], [2.2, 0.0, 1.1], [1.69, -1.41, 0.9], [0.57, -2.13, 0.8]].to_vec(),
            [[1.5, 2.6, 0.0], [3.2, 1.7, -0.2], [2.2, 0.0, -0.5], [1.69, -1.41, -0.7]].to_vec(),
            [[1.4, 3.3, -1.2], [3.7, 2.2, -0.6], [2.5, 0.2, -2.1]].to_vec(),
        ];
        for path in hug {
            let path: Vec<_> = path.into_iter().map(|[x, y, z]| [x * s, y, z]).collect();
            o.push(add(k.vine(&path, &[leg]), 0.12));
        }
        // eyes that look down at the light
        o.push(add(k.sphere([0.95 * s, -0.05, 6.2], 0.82), 0.05));
        o.push(sub(k.sphere([0.85 * s, -0.68, 5.68], cfg.pick(0.28, 0.34)), 0.03));
        // feathered antennae
        let (root, mid, tip) = ([0.7 * s, 0.9, 7.0], [2.2 * s, 0.6, 8.4], [4.0 * s, 0.3, 9.6]);
        let flat = cfg.pick(0.65, 1.0);
        let up = v(0.0, 0.0, 1.0);
        let at = |q: [f64; 3]| k.p(q[0], q[1], q[2]);
        o.push(add(FlatCone::new(at(root), at(mid), cfg.pick(0.4, 0.55), 0.85, flat, up), 0.1));
        o.push(add(FlatCone::new(at(mid), at(tip), 0.85, cfg.pick(0.32, 0.5), flat, up), 0.05));
        if !cfg.fdm {
            // barbs of the comb
            let d = (at(tip) - at(root)).unit();
            let out = up.perp(d);
            for t in linspace(0.3, 0.9, 6) {
                let p = at(root).lerp(at(tip), t);
                for side in [-1.0, 1.0] {
                    let l = 1.35 - 1.6 * (t - 0.5).abs();
                    o.push(add(Cone(p, p + out * (side * l) + d * 0.35, 0.3, thin), 0.04));
                }
            }
        }
    }
    // the tongue uncurls for a kiss on the cap
    o.push(add(k.vine(&[[0.0, -0.2, 5.2], [0.0, -1.1, 4.9], [0.0, -1.35, 4.2], [0.0, -0.85, 3.8]], &[thin]), 0.08));
    o
}

fn keeper_frame() -> Local {
    Local::new(KEEPER, rot(0.0, 0.0, 55.0), 1.0)
}

/// Pole of the net from the ground to the hoop, in the frame of the keeper.
const POLE: [V3; 2] = [v(2.9, 2.6, 0.0), v(2.5, 3.7, 8.3)];

/// The keeper without what it holds.
fn keeper(cfg: &Cfg) -> Vec<Op> {
    let k = keeper_frame();
    let t = Trunk::new(k);
    let thin = cfg.r_haft(0.45);
    let mut o = vec![
        add(k.ell([0.0, 0.4, 4.5], [1.7, 1.45, 1.3]), 0.0),
        add(k.ell([0.0, -0.15, 5.9], [1.8, 1.75, 1.5]), 0.5),
        add(k.ell_r([0.0, -0.05, 7.8], [2.0, 1.45, 1.7], rot(9.0, 0.0, 0.0)), 0.5),
        add(k.cone([0.0, 0.0, 8.8], [0.0, -0.3, 10.4], 1.05, 0.95), 0.4),
    ];
    let mut toes = Vec::new();
    for s in [-1.0, 1.0] {
        let (hip, knee, ankle) = ([0.8 * s, 0.4, 4.2], [1.35 * s, -0.7, 2.6], [1.05 * s, 0.6, 0.95]);
        o.push(add(k.cone(hip, knee, 1.05, 0.68), 0.35));
        o.push(add(k.cone(knee, ankle, 0.66, thin), 0.15));
        let shin = k.at(V3(knee)) - k.at(V3(ankle));
        let (foot, det) = foot_ops(cfg, k.at(V3(ankle)), k.dir(0.15 * s, -1.0, 0.0), KEEPER[2], s, 0.0, 0.8, shin);
        o.extend(foot);
        toes.extend(det);
        o.push(add(k.sphere([1.85 * s, 0.0, 8.6], 0.85), 0.3)); // shoulder
    }
    o.extend(toes);
    // right hand: the lantern, held out toward the moth
    let (axis, out) = lure_grip();
    arm(cfg, &mut o, k.p(-1.85, 0.0, 8.6), LURE, axis, out, k.dir(-0.6, -0.2, -1.0), 2.85, 1.0);
    // left hand: the net, behind its back
    let (a, b) = (k.at(POLE[0]), k.at(POLE[1]));
    arm(cfg, &mut o, k.p(1.85, 0.0, 8.6), a.lerp(b, 0.66), b - a, k.dir(0.75, -0.65, 0.0), k.dir(1.0, 0.1, -0.2), 2.6, 1.0);

    // belt and loincloth
    let belt: Vec<V3> = linspace(0.0, 2.0 * PI, 17).map(|w| t.on(w, 4.9, 0.05)).collect();
    o.push(add(vine(&belt, &[cfg.r_feature(0.34)]), 0.05));
    let across = k.dir(1.0, 0.0, 0.0);
    let cloth = cfg.pick(0.65, 1.0);
    o.push(add(FlatCone::new(t.on(0.0, 4.7, 0.1), k.p(0.0, -1.25, 2.6), 0.85, 0.95, cloth, across), 0.08));
    o.push(add(FlatCone::new(t.on(PI, 4.7, 0.1), k.p(0.0, 1.9, 2.4), 0.95, 1.05, cloth, across), 0.08));
    // a woollen scarf: it lives with moths, so there are holes in it
    o.push(add(Ring(k.p(0.0, -0.1, 9.45), k.dir(0.0, -0.15, 1.0), 1.1, 0.55), 0.08));
    let (w, top, end) = (-0.3, t.on(-0.3, 9.0, 0.3), t.on(-0.3, 5.5, 0.4));
    o.push(add(FlatCone::new(top, end, 0.75, 0.95, cloth, across), 0.06));
    let through = k.dir(f64::sin(w), -f64::cos(w), 0.0);
    let hole = cfg.pick(0.27, 0.36);
    for (f, x) in cfg.choose(vec![(0.35, 0.2), (0.62, -0.35), (0.8, 0.35), (1.18, -0.5)], vec![(0.45, 0.1), (1.15, -0.5)]) {
        let c = top.lerp(end, f) + across * x;
        o.push(sub(Cone(c - through * 0.1, c + through * 0.9, hole, hole), 0.04));
    }

    // head, up toward the moth; its eyes are on the little one
    let h = Local::new(k.p(0.0, -0.6, 11.2), rot(0.0, 0.0, 74.0) * rot(-14.0, 0.0, 0.0), 0.95);
    o.extend(head_ears(cfg, &h, Mood::Stare, [[3.7, 0.7, 2.3], [3.8, 0.5, 1.6]]));
    let body = cfg.r_feature(0.34);
    o.push(add(h.cone([0.0, -2.0, 0.55], [0.0, -2.9, 0.45], body, body), 0.05));
    for s in [-1.0, 1.0] {
        // wings folded like a roof
        let (p, q) = (h.p(0.12 * s, -2.75, 0.65), h.p(1.15 * s, -1.75, 1.45));
        o.push(add(FlatCone::new(p, q, 0.35, 0.75, cfg.pick(0.6, 1.0), h.dir(0.7 * s, 0.7, -0.3)), 0.05));
    }
    o
}

/// An arm from the shoulder to a fist round a bar at `grip`: `out` is where the back of the hand is, `pole` where the elbow is.
#[allow(clippy::too_many_arguments)]
fn arm(cfg: &Cfg, o: &mut Vec<Op>, shoulder: V3, grip: V3, axis: V3, out: V3, pole: V3, bone: f64, thumb: f64) {
    let r = cfg.r_haft(0.45);
    let (elbow, wrist) = two_bone(shoulder, grip + out * (r + 0.75), bone, bone, pole);
    o.push(add(Cone(shoulder, elbow, 0.78, 0.56), 0.2));
    o.push(add(Cone(elbow, wrist, 0.56, r), 0.1));
    o.push(add(Sphere(grip + out * (r + 0.15), 0.4), 0.1)); // the palm, pressed on the bar
    o.extend(grip_hand_ops(cfg, grip, axis, out, r, thumb, 235.0));
}

/// Direction of the handle of the lantern, level and across the arm, and of the back of the hand on it.
fn lure_grip() -> (V3, V3) {
    let k = keeper_frame();
    let reach = LURE - k.p(-1.85, 0.0, 8.6);
    let axis = v(-reach[1], reach[0], 0.0).unit();
    (axis, (v(0.0, 0.0, 1.0) - v(reach[0], reach[1], 0.0).unit()).unit())
}

/// The hand lantern.
fn lure(cfg: &Cfg) -> Vec<Op> {
    let r = cfg.r_haft(0.45);
    let axis = lure_grip().0;
    let at = |a: f64, z: f64| LURE + axis * a + v(0.0, 0.0, z);
    let d = |z0: f64, z1: f64, r0: f64, r1: f64| add(Disc::new(at(0.0, z0), at(0.0, z1), r0, r1), 0.03);
    let mut o = vec![d(-5.1, -4.5, 1.2, 1.2), d(-4.6, -2.5, 0.85, 0.85), d(-2.7, -2.2, 1.25, 1.25), d(-2.3, -1.5, 1.2, 0.5)];
    if !cfg.fdm {
        // guard wires round the glass
        for i in 0..4 {
            let (s, c) = (90.0 * f64::from(i)).to_radians().sin_cos();
            let e = v(0.9 * c, 0.9 * s, 0.0);
            o.push(add(Cone(at(0.0, -4.7) + e, at(0.0, -2.4) + e, 0.3, 0.3), 0.03));
        }
    }
    let bail = [at(-1.0, -2.3), at(-1.35, -1.1), at(-0.9, 0.0), at(0.0, 0.0), at(0.9, 0.0), at(1.35, -1.1), at(1.0, -2.3)];
    o.push(add(vine(&bail, &[r]), 0.05));
    o
}

/// The butterfly net: a pole on the ground, a hoop, a bag that sags behind it.
fn net(cfg: &Cfg) -> Vec<Op> {
    let k = keeper_frame();
    let r = cfg.r_haft(0.45);
    let up = (POLE[1] - POLE[0]).unit();
    let mid = POLE[1] + up * 2.3;
    let back = v(0.0, 1.0, 0.0).perp(up).unit();
    let to = |t: f64| k.at(mid + back * t);
    let tip = k.at(mid + v(0.0, 3.2, -1.7));
    let mut o = vec![
        add(Disc::new(to(0.0), to(1.8), 2.3, 1.6), 0.0),
        add(Cone(to(1.3), tip, 1.5, 0.75), 0.4),
        sub(Disc::new(to(-0.5), to(1.3), cfg.pick(1.7, 1.5), cfg.pick(0.95, 0.7)), 0.1),
    ];
    let n = k.at(mid + back) - k.at(mid);
    if !cfg.fdm {
        // meshes: grooves round the bag and along it
        for (t, q) in [(0.7, 2.06), (1.3, 1.83)] {
            o.push(sub(Ring(to(t), n, q, 0.13), 0.03));
        }
        let (a, b) = (k.dir(1.0, 0.0, 0.0), k.dir(up[0], up[1], up[2]));
        for i in 0..10 {
            let (s, c) = (36.0 * f64::from(i)).to_radians().sin_cos();
            let d = a * c + b * s;
            o.push(sub(Cone(to(0.3) + d * 2.2, to(1.8) + d * 1.62, 0.13, 0.13), 0.03));
        }
    }
    o.push(add(Ring(to(0.0), n, 2.3, r), 0.05));
    o.push(add(Cone(k.at(POLE[0]) - v(0.0, 0.0, 0.3), k.at(POLE[1]), r, r), 0.08));
    // a knot in the end of the bag
    o.push(add(Sphere(tip, 0.8), 0.1));
    o
}
