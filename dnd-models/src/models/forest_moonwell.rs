//! Forest Treetop Village (#314): Moonwell Shrine (#320, `forest_moonwell`, 2x2).
//!
//! A sacred pool in a forest glade. A moss plate carries a round pool ringed by fitted rim stones; its
//! water is a flat slab textured with ripple rings spreading from a drop and a faint wind chop, with the
//! moon's reflection as a shallow crescent and a few floating leaves. Two living boughs grow from
//! buttress-rooted feet in the four corners and arch diagonally over the pool, crossing in a lashed knot
//! from which a crescent-moon charm hangs on a cord; a vine winds round each bough and leaf sprays crowd
//! the upper curves. Five carved standing stones ring the pool (back, sides and two smaller ones
//! flanking the open front), each with a crescent and a ring of dots cut into its inward face. A
//! stepping-stone path runs in from the front edge to a kneeling stone; an offering bowl with fruit
//! stands by the back stone; toadstools, moss tufts and (resin) leaf litter dress the plate.
//!
//! Detail pass (#2423): a badger on the rim rakes the moon's reflection out of the water, because he takes it
//! for a cheese. A mouse with a napkin round its neck holds out the bread for it. Across the pool a young wolf
//! howls at the other moon, the charm on its cord, and the owl on the back stone presses its wings over its ears.
//! Each of the three at the pool has a flat slab on top of the rim stones. FDM leaves out the engraved lines
//! (badger's mouth, wolf's eyes), the hollows of the ears and the feather pattern.
//!
//! One printed piece (solid scenery: figures stand on the plate and the rim stones). Leaf thickness and
//! the moss and toadstool forms follow forest_small.py (#331, #317, #322). Units mm, Z up, front = -Y.
use crate::geom::{linspace, rot, v, V3};
use crate::kits::forest::{crescent_pts, glade_plate, offering_bowl, rock, standing_stone, toadstool, PH};
use crate::kits::limbs::FlatCone;
use crate::kits::place::Local;
use crate::kits::village::{add2, at, bx, chain, cone, cyl, cyl_y, diff, hull, rod, scale2, solid, sphere, sub2, union, G};
use crate::kits::village_organic::leaf;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Displace, Field, Ring, Sphere, Tube};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// bough apex above the plate
const H_ARCH: f64 = 46.0;
/// rim-stone ring radius
const R_RIM: f64 = 13.4;
/// water surface
const ZW: f64 = 3.4;
/// water radius
const R_POOL: f64 = 11.5;
/// top of the slabs on the rim, above the highest rim stone
const Z_SLAB: f64 = 7.3;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(320);
    let feet = vec![[-18.5, -18.5], [18.5, 18.5], [18.5, -18.5], [-18.5, 18.5]];
    let (b1, _) = bough(cfg, feet[0], feet[1], &mut rng, 0.0);
    let (b2, _) = bough(cfg, feet[2], feet[3], &mut rng, 2.0);
    let z_apex = PH + H_ARCH;
    // lashing band
    let mut knot = vec![
        sphere(2.6, cfg.seg(24)).scale(1.0, 1.0, 0.8).translate(0.0, 0.0, z_apex),
        cyl(0.0, 0.0, z_apex - 1.0, 2.75, 2.0, cfg.seg(24)),
    ];
    if !cfg.fdm {
        for z in [z_apex - 0.7, z_apex + 0.25] {
            knot.push(cyl(0.0, 0.0, z, 2.85, 0.45, cfg.seg(24)));
        }
    }
    let charm = moon_charm(cfg, z_apex - 1.6);
    // standing stones: back, two sides, and two smaller ones flanking the open front
    let stones_at = vec![
        [0.0, 20.5, 20.0, 6.2, 3.8],
        [20.8, 1.0, 17.0, 5.6, 3.6],
        [-20.8, -1.0, 18.5, 5.8, 3.6],
        [-8.5, -20.6, 11.0, 4.4, 3.2],
        [8.5, -20.6, 12.5, 4.6, 3.2],
    ];
    let mut stones: Vec<Manifold> = Vec::new();
    for [x, y, h, w, dpt] in stones_at.iter().copied() {
        let face = f64::atan2(-y, -x).to_degrees();
        stones.push(standing_stone(cfg, x, y, h, w, dpt, &mut rng, face));
    }
    let pool_ = pool(cfg, &mut rng);
    let path = stepping_path(cfg, &mut rng);
    let bowl = offering_bowl(cfg, -7.0, 18.0);
    let shrooms = vec![
        toadstool(cfg, 12.0, 21.0, PH - 0.2, 2.2, 1.6),
        toadstool(cfg, 14.3, 22.3, PH - 0.2, 1.5, 1.1),
        toadstool(cfg, -21.5, 9.5, PH - 0.2, 2.0, 1.4),
        toadstool(cfg, 22.3, -9.5, PH - 0.2, 1.8, 1.3),
        toadstool(cfg, -13.5, -22.5, PH - 0.2, 1.6, 1.2),
    ];
    let mut keep_out = [
        vec![[0.0, 0.0, R_RIM + 3.0]],
        feet.iter().copied().map(|[x, y]| [x, y, 5.0]).collect::<Vec<_>>(),
        stones_at.iter().copied().map(|[x, y, _, w, _]| [x, y, w * 0.6 + 1.0]).collect::<Vec<_>>(),
    ]
    .concat();
    keep_out.extend([[0.0, -20.0, 4.5], [-7.0, 18.0, 4.0]]);
    keep_out.extend([[12.5, 21.5, 2.5], [-21.5, 9.5, 2.0], [22.3, -9.5, 2.0], [-13.5, -22.5, 2.0]]);
    let plate = glade_plate(cfg, &mut rng, &keep_out);
    let hx = G - 0.05;
    let visitors = vec![badger(cfg), mouse(cfg), wolf(cfg), owl(cfg)];
    let base = &union(&[vec![plate, pool_, path, bowl, b1, b2], knot, vec![charm], stones, shrooms, visitors].concat())
        ^ &bx(-hx, hx, -hx, hx, 0.0, 100.0);
    Ok(Built { pieces: vec![("base", base)], info: Vec::new() })
}

/// Points of an arch from foot a = (x, y) to foot b, rising to H_ARCH at mid-span; the legs rise
/// steeply (sin^0.7) so the crown stays broad over the pool.
fn bough_path(a: [f64; 2], b: [f64; 2], n: usize) -> Vec<V3> {
    let (a, b) = (a, b);
    let mut pts: Vec<V3> = Vec::new();
    for t in linspace(0.0, 1.0, n) {
        let xy = add2(a, scale2(sub2(b, a), t));
        let z = PH + H_ARCH * (PI * t).sin().powf(0.7);
        pts.push(v(xy[0], xy[1], z));
    }
    pts
}

/// Living bough arching from foot a to foot b: a tapered barked limb (radius 3.0 mm at the feet,
/// 1.7 mm at the crown) with knots, a winding vine, buttress roots at both feet and leaf sprays on the
/// upper curve. Returns (bough, path).
fn bough(cfg: &Cfg, a: [f64; 2], b: [f64; 2], rng: &mut Rng, phase: f64) -> (Manifold, Vec<V3>) {
    let pts = bough_path(a, b, 22);
    let n = pts.len();
    let rs = (0..n).map(|k| 1.7 + 1.3 * (2.0 * k as f64 / (n as f64 - 1.0) - 1.0).abs().powf(1.6)).collect::<Vec<_>>();
    let limb = chain(&pts, &rs, cfg.seg(24));
    let mut parts = vec![limb];
    // flared foot at each end
    for (p, _) in [(pts[0], 1.0), (pts[pts.len() - 1], -1.0)] {
        parts.push(cone(p[0], p[1], PH - 0.3, 4.6, 3.0, 4.5, cfg.seg(32)));
    }
    // bark ridges: thin chains offset round the limb
    let rr = cfg.r_haft(0.5);
    let big_p = pts.clone();
    for j in 0..6 {
        let ang = 2.0 * PI * j as f64 / 6.0 + rng.uniform(-0.2, 0.2);
        let (k0, k1) = (rng.integers(0, 3), (n - 1) as i64 - rng.integers(0, 3));
        let mut rp: Vec<V3> = Vec::new();
        for k in k0..k1 + 1 {
            let mut tng = big_p[(k + 1).min((n - 1) as i64) as usize] - big_p[(k - 1).max(0) as usize];
            tng = tng / tng.len();
            let side = tng.cross(v(0.0, 0.0, 1.0));
            let side = side / (side.len() + 1e-09);
            let up = side.cross(tng);
            let off = (side * ang.cos() + up * ang.sin()) * (rs[k as usize] + 0.35 - rr);
            rp.push(big_p[k as usize] + off);
        }
        // split into the two legs so no ridge runs over the crown knot
        let mid = (n / 2) as i64 - k0;
        for seg in [rp[..(mid - 1) as usize].to_vec(), rp[(mid + 1) as usize..].to_vec()] {
            if seg.len() > 3 {
                parts.push(chain(&seg, &[rr], cfg.seg(12)));
            }
        }
    }
    // knots
    for k in [4, (n - 6) as i64] {
        parts.push(at(&sphere(rs[k as usize] * 0.55, cfg.seg(16)), big_p[k as usize] + V3([0.0, 0.0, rs[k as usize] * 0.7])));
    }
    // vine: a helix round the limb, rising from one foot to the crown
    let vr = cfg.r_haft(0.55);
    let mut vine: Vec<V3> = Vec::new();
    for k in 1..n / 2 + 2 {
        let mut tng = big_p[(k + 1).min(n - 1)] - big_p[k - 1];
        tng = tng / tng.len();
        let side = tng.cross(v(0.0, 0.0, 1.0));
        let side = side / (side.len() + 1e-09);
        let up = side.cross(tng);
        let ang = phase + k as f64 * 1.1;
        vine.push(big_p[k] + (side * ang.cos() + up * ang.sin()) * (rs[k] + vr * 0.6));
    }
    parts.push(chain(&vine, &[vr], cfg.seg(12)));
    // leaf canopy on the upper curve (above 55% of the apex): leafy twigs forking off both flanks of
    // the limb, and sprays of leaves pitched up 25-42 degrees round the limb itself
    let mut leaves: Vec<Manifold> = Vec::new();
    let tr = cfg.r_haft(0.6);
    for k in 2..n - 2 {
        if big_p[k][2] < PH + 0.55 * H_ARCH {
            continue;
        }
        let mut tng = big_p[k + 1] - big_p[k - 1];
        tng = tng / tng.len();
        let side = tng.cross(v(0.0, 0.0, 1.0));
        let side = side / (side.len() + 1e-09);
        for _ in 0..3 {
            let yaw = rng.uniform(0.0, 360.0);
            let p = big_p[k] + v(0.0, 0.0, rs[k] * 0.5);
            leaves.push(leaf(cfg, p, yaw, rng.uniform(25.0, 42.0), rng.uniform(2.2, 3.0)));
        }
        if k % 2 == 0 {
            let sgn = if k / 2 % 2 != 0 { 1 } else { -1 };
            let tip = big_p[k] + side * sgn as f64 * rng.uniform(5.0, 6.5) + v(0.0, 0.0, rng.uniform(1.5, 3.0));
            leaves.push(chain(&[big_p[k], (big_p[k] + tip) / 2.0 + v(0.0, 0.0, 0.6), tip], &[tr], cfg.seg(12)));
            let ya = (side[1] * sgn as f64).atan2(side[0] * sgn as f64).to_degrees();
            for da in [-55.0, -15.0, 25.0, 65.0] {
                leaves.push(leaf(cfg, tip, ya + da + rng.uniform(-10.0, 10.0), rng.uniform(25.0, 40.0), rng.uniform(2.4, 3.2)));
            }
        }
    }
    parts.extend(leaves);
    // buttress roots at both feet, spreading away from the arch
    for [p, q] in [[big_p[0], big_p[3]], [big_p[big_p.len() - 1], big_p[big_p.len() - 4]]] {
        let away = (p[1] - q[1]).atan2(p[0] - q[0]).to_degrees();
        for da in [-75.0, -20.0, 35.0, 95.0] {
            let ang = (away + da + rng.uniform(-10.0, 10.0)).to_radians();
            let (c, s) = (ang.cos(), ang.sin());
            let l = rng.uniform(3.5, 5.0);
            let inner = sphere(1.8, cfg.seg(16)).translate(p[0] + 2.6 * c, p[1] + 2.6 * s, PH + 3.6);
            let mid = sphere(1.0, cfg.seg(16)).scale(1.8, 1.8, 1.2).translate(
                p[0] + (2.6 + 0.45 * l) * c,
                p[1] + (2.6 + 0.45 * l) * s,
                PH + 1.0,
            );
            let tip =
                sphere(1.0, cfg.seg(16)).scale(1.2, 1.2, 0.7).translate(p[0] + (2.6 + l) * c, p[1] + (2.6 + l) * s, PH - 0.1);
            parts.extend([hull(&[inner, mid.clone()]), hull(&[mid, tip])]);
        }
    }
    (union(&parts), pts)
}

/// Charm hung from the crown knot: a cord, a binding bead and a crescent moon disc 1.2 mm (resin) /
/// 1.6 mm (FDM) thick, standing on edge so it reads from the front.
fn moon_charm(cfg: &Cfg, z_top: f64) -> Manifold {
    let t = cfg.pick(1.2, 1.6);
    let l = 7.5;
    let cord = rod(v(0.0, 0.0, z_top + 0.5), v(0.0, 0.0, z_top - l), cfg.r_haft(0.45), cfg.seg(24));
    let bead = sphere(cfg.pick(0.8, 0.9), cfg.seg(16)).translate(0.0, 0.0, z_top - l);
    let r = 3.2;
    let zc = z_top - l - r + 0.6;
    let discs = crescent_pts(r - 1.0, cfg.pick(0.6, 0.75), cfg.pick(1.1, 1.3), 9, 55.0, 305.0)
        .into_iter()
        .map(|[x, z, w]| cyl_y(x, zc + z, w, -t / 2.0, t / 2.0, cfg.seg(20)))
        .collect::<Vec<_>>();
    let cres = union(&discs.windows(2).map(|w| (&w[0], &w[1])).map(|(a, b)| hull(&[a.clone(), b.clone()])).collect::<Vec<_>>());
    // small star bead below the moon's lower horn
    let star = sphere(cfg.pick(0.7, 0.85), cfg.seg(16)).translate(-0.6, 0.0, zc - r - 0.2);
    let tie = rod(v(-0.6, 0.0, zc - r + 0.6), v(-0.6, 0.0, zc - r - 0.2), cfg.r_haft(0.4), cfg.seg(24));
    union(&[cord, bead, cres, star, tie])
}

/// Water slab (top at ZW) with ripple rings spreading from a drop, a light wind chop, a shallow
/// crescent moon reflection and floating leaves; ringed by fitted rim stones standing 2-3 mm above it.
fn pool(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let sg = cfg.seg(96);
    let water = cyl(0.0, 0.0, PH - 0.3, R_RIM, ZW - PH + 0.3, sg);
    // ripple rings round the drop point: raised round-topped rings (resin 0.7 wide, FDM 1.2)
    let (dx, dy) = (3.0, 2.0);
    let rw = cfg.pick(0.7, 1.2);
    let rh = cfg.pick(0.25, 0.35);
    let mut rings: Vec<Manifold> = Vec::new();
    for (k, rr) in [1.6, 3.6, 5.8, 8.2].into_iter().enumerate() {
        let ring = &cyl(dx, dy, ZW - 0.1, rr + rw / 2.0, rh + 0.1 - 0.05 * k as f64, sg)
            - &cyl(dx, dy, ZW - 1.0, rr - rw / 2.0, 3.0, sg);
        rings.push(&ring ^ &cyl(0.0, 0.0, ZW - 1.0, R_POOL - 0.6, 3.0, sg));
    }
    let drop = sphere(cfg.pick(0.55, 0.7), cfg.seg(16)).translate(dx, dy, ZW + 0.1);
    // wind chop: a few short low swells on the far side of the pool
    let mut chop: Vec<Manifold> = Vec::new();
    for _ in 0..40 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(4.0, R_POOL - 1.5));
        let (x, y) = (r * a.cos(), r * a.sin());
        if (x - dx).hypot(y - dy) < 9.5 {
            continue;
        }
        chop.push(sphere(1.0, cfg.seg(12)).scale(1.8, cfg.pick(0.5, 0.7), 0.25).rotate(0.0, 0.0, 25.0).translate(
            x,
            y,
            ZW - 0.05,
        ));
        if chop.len() >= 12 {
            break;
        }
    }
    // the moon's reflection: a crescent sunk 0.3 mm (resin) / 0.5 mm (FDM)
    let (mx, my, mr) = (-5.0, -3.0, 3.2);
    let cd = cfg.pick(0.3, 0.5);
    let crescent = &cyl(mx, my, ZW - cd, mr, 2.0, cfg.seg(48)) - &cyl(mx + 1.4, my + 0.9, ZW - 2.0, mr * 0.85, 4.0, cfg.seg(48));
    let water = diff(&union(&[vec![water], rings.clone(), chop, vec![drop]].concat()), &[crescent]);
    let mut floats: Vec<Manifold> = Vec::new();
    for [x, y, a] in [[6.5, -6.5, 30.0], [-7.5, 5.0, 120.0], [-1.0, 8.2, 75.0]] {
        floats.push(leaf(cfg, v(x, y, ZW - 0.2), a, 0.0, 1.9));
    }
    // rim stones: a ring of rounded stones, each wedge-shaped round the circle, touching its neighbors
    let mut stones: Vec<Manifold> = Vec::new();
    let n = 18;
    for k in 0..n {
        let a = 2.0 * PI * (k as f64 + rng.uniform(-0.12, 0.12)) / n as f64;
        let r = R_RIM + rng.uniform(-0.2, 0.3);
        let h = rng.uniform(2.4, 3.4);
        let st = {
            let rx_a = rng.uniform(2.6, 3.0);
            let ry_a = rng.uniform(1.9, 2.3);
            rock(cfg, 0.0, 0.0, 0.0, rx_a, ry_a, h + ZW - PH, rng, 0.0)
        };
        stones.push(st.rotate(0.0, 0.0, a.to_degrees() + 90.0).translate(r * a.cos(), r * a.sin(), PH - 0.3));
    }
    // mossy cushions on a few rim stones
    for k in [2.0, 7.0, 12.0, 15.0] {
        let a = 2.0 * PI * k / n as f64;
        stones.push(sphere(1.0, cfg.seg(16)).scale(1.6, 1.3, 0.6).translate(R_RIM * a.cos(), R_RIM * a.sin(), ZW + 2.2));
    }
    union(&[vec![water], rings, floats, stones].concat())
}

/// Flat stepping stones from the front edge to a broad kneeling stone at the rim.
fn stepping_path(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    for [x, y, rx, ry, yaw] in [[0.8, -23.0, 2.8, 2.0, 15.0], [-0.9, -19.6, 2.6, 2.0, -20.0], [0.5, -16.6, 3.4, 1.7, 5.0]] {
        out.push(rock(cfg, x, y, PH - 0.3, rx, ry, 1.1, rng, yaw));
    }
    union(&out)
}

/// Flat slab lying on the rim stones, its top at Z_SLAB: half sizes rx, ry in the frame of the animal on it.
fn slab(cfg: &Cfg, k: &Local, y: f64, rx: f64, ry: f64) -> Manifold {
    let disc = |f: f64, z0: f64, z1: f64| {
        cyl(0.0, 0.0, z0, 1.0, z1 - z0, cfg.seg(28)).scale(rx * f, ry * f, 1.0).translate(0.0, y, 0.0)
    };
    let front = k.dir(0.0, -1.0, 0.0);
    let yaw = front[0].atan2(-front[1]).to_degrees();
    hull(&[disc(0.62, -3.0, -2.9), disc(1.0, -1.1, -0.35), disc(0.93, -0.1, 0.0)]).rotate(0.0, 0.0, yaw).translate(
        k.c[0],
        k.c[1],
        Z_SLAB,
    )
}

/// Fur of depth amp, its tufts longer than wide.
fn fur(amp: f64, seed: u64) -> impl Fn(V3) -> f64 + Clone + Send + Sync + 'static {
    let n = Noise3::new(0.7, seed);
    move |p: V3| amp * n.at(v(1.3 * p[0], 1.3 * p[1], 0.6 * p[2]))
}

/// Badger on his hind legs at the left of the pool. He leans back and pulls; the head of his rake lies in the water
/// just past the moon's reflection.
fn badger(cfg: &Cfg) -> Manifold {
    let k = Local::new(v(-12.9, -4.6, Z_SLAB), rot(0.0, 0.0, 101.0), 1.0);
    let coat = fur(cfg.pick(0.16, 0.06), 2423);
    let fat = |r: f64| cfg.r_haft(r);

    // the head comes first: its cuts must not touch the rest. It looks down at the moon and a little to the front.
    let h = Local::new(k.p(0.0, 0.3, 10.6), rot(0.0, 0.0, 101.0) * rot(18.0, 0.0, -20.0), 1.0);
    let mut o = vec![
        add(h.ell([0.0, 0.0, 0.0], [1.75, 1.6, 1.5]), 0.0),
        add(h.cone([0.0, -1.0, -0.2], [0.0, -2.7, -0.55], 1.0, 0.55), 0.35),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([1.1 * s, -0.1, -0.55], [0.75, 0.95, 0.8]), 0.25)); // cheek
        // the dark stripe from the snout over the eye to the ear, sunk between the white ones
        let line = [
            [0.35 * s, -2.5, 0.1],
            [0.5 * s, -1.8, 0.37],
            [0.93 * s, -0.95, 1.06],
            [1.0 * s, -0.1, 1.38],
            [0.95 * s, 0.7, 1.23],
        ];
        o.push(sub(h.vine(&line, &[0.25, 0.3, 0.4, 0.42, 0.3]), 0.06));
        o.push(add(h.sphere([0.72 * s, -1.34, 0.56], cfg.pick(0.27, 0.36)), 0.03)); // eye
        o.push(add(h.sphere([1.4 * s, 0.35, 1.15], 0.58), 0.12)); // ear
        if !cfg.fdm {
            o.push(sub(h.sphere([1.55 * s, -0.12, 1.3], 0.28), 0.05));
            o.push(sub(h.cone([0.0, -3.05, -0.85], [0.75 * s, -1.75, -0.95], 0.1, 0.1), 0.03)); // mouth
        }
    }
    o.push(add(h.sphere([0.0, -3.1, -0.4], cfg.pick(0.42, 0.52)), 0.06)); // nose

    // body
    o.extend([
        add(Cone(h.p(0.0, 0.4, -0.4), k.p(0.0, 0.9, 8.4), 1.35, 1.7), 0.35),
        add(Displace(k.ell([0.0, 0.9, 7.3], [2.3, 2.0, 2.2]), coat.clone(), 0.2), 0.4),
        add(Displace(k.ell([0.0, 0.3, 4.2], [2.9, 2.5, 3.2]), coat.clone(), 0.2), 0.5),
        add(Displace(k.cone([0.0, 2.3, 2.0], [0.0, 3.3, 1.1], 0.95, 0.6), coat.clone(), 0.2), 0.3), // tail
    ]);
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([1.6 * s, -0.2, 2.1], [1.2, 1.45, 1.7]), 0.3));
        o.push(add(k.cone([1.65 * s, 0.5, 0.5], [1.8 * s, -1.9, 0.45], 0.65, 0.6), 0.2));
        for d in cfg.choose(vec![-0.42, 0.0, 0.42], vec![]) {
            o.push(add(k.cone([1.8 * s + d, -2.2, 0.35], [1.85 * s + 1.2 * d, -2.85, 0.2], 0.24, 0.17), 0.05)); // claw
        }
    }

    // the rake: `head` is the middle of its bar in the water, `end` the end of the handle beside his right ear
    let (head, end) = (v(-1.1, -2.2, ZW + 1.5), k.p(-3.0, 0.2, 10.0));
    let run = (end - head).unit();
    let across = run.cross(v(0.0, 0.0, 1.0)).unit();
    let wood = cfg.pick(0.52, 0.62);
    o.push(add(Cone(head, end, wood, wood), 0.0));
    let half = 2.5;
    o.push(add(Cone(head - across * half, head + across * half, cfg.pick(0.55, 0.65), cfg.pick(0.55, 0.65)), 0.1));
    for s in [-1.0, 1.0] {
        // braces from the handle to the bar
        o.push(add(Cone(head + run * 2.4, head + across * (1.6 * s), fat(0.42), fat(0.42)), 0.08));
    }
    for t in linspace(-half, half, cfg.choose(5, 4)) {
        let root = head + across * t;
        o.push(add(Cone(root, v(root[0], root[1], ZW - 0.3), fat(0.45), cfg.pick(0.36, 0.5)), 0.08));
    }

    // arms: the right hand near the end of the handle, the left one reaches across the belly
    for (shoulder, elbow, u) in
        [([-1.9, 0.4, 8.2], [-3.5, 0.9, 6.7], 0.87), ([1.9, 0.2, 8.0], [0.8, -2.9, 6.6], 0.7)]
    {
        let hand = head.lerp(end, u);
        let (a, b) = (k.p(shoulder[0], shoulder[1], shoulder[2]), k.p(elbow[0], elbow[1], elbow[2]));
        o.push(add(Displace(Cone(a, b, 1.05, 0.85), coat.clone(), 0.2), 0.35));
        o.push(add(Cone(b, hand, 0.8, 0.62), 0.15));
        o.push(add(Sphere(hand, 0.82), 0.15));
        for d in cfg.choose(vec![-0.55, 0.0, 0.55], vec![-0.45, 0.45]) {
            o.push(add(Ring(hand + run * d, run, wood + 0.2, cfg.pick(0.3, 0.42)), 0.04)); // fingers
        }
    }
    &solid(Field::from_ops(&o, cfg.vox(0.1), 0.5)) + &slab(cfg, &k, 0.6, 3.4, 3.9)
}

/// Mouse at the back of the pool, ready for the cheese: napkin round its neck, a slice of bread held out. It has
/// already taken a bite.
fn mouse(cfg: &Cfg) -> Manifold {
    let turn = rot(0.0, 0.0, 11.0);
    let k = Local::new(v(-7.6, 10.9, Z_SLAB), turn, 1.0);
    let h = Local::new(k.p(0.0, -0.25, 4.0), turn * rot(8.0, 0.0, 0.0), 1.0);
    let mut o = vec![
        add(h.ell([0.0, 0.0, 0.0], [1.15, 1.15, 1.05]), 0.0),
        add(h.cone([0.0, -0.7, -0.2], [0.0, -1.65, -0.35], 0.68, cfg.pick(0.36, 0.5)), 0.2),
        add(h.sphere([0.0, -1.98, -0.25], cfg.pick(0.28, 0.45)), 0.04),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([1.2 * s, 0.35, 1.15], [0.98, cfg.pick(0.42, 0.56), 0.98]), 0.12)); // ear
        if !cfg.fdm {
            o.push(sub(h.ell([1.25 * s, -0.12, 1.2], [0.62, 0.22, 0.62]), 0.05));
        }
        o.push(add(h.sphere([0.55 * s, -0.88, 0.3], cfg.pick(0.26, 0.34)), 0.03)); // eye
    }
    o.push(add(k.ell([0.0, 0.3, 1.7], [1.5, 1.4, 1.75]), 0.15));
    // napkin: rolled round the neck, a point on the chest, two ends of the knot behind
    let hem = cfg.pick(0.32, 0.45);
    o.push(add(Ring(k.p(0.0, 0.0, 3.05), k.dir(0.0, 0.15, 1.0), 0.98, hem), 0.04));
    let cloth = cfg.pick(0.62, 1.0);
    o.push(add(
        FlatCone::new(k.p(0.0, -0.9, 2.95), k.p(0.0, -1.3, 1.6), 0.88, cfg.pick(0.35, 0.5), cloth, k.dir(1.0, 0.0, 0.0)),
        0.05,
    ));
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([0.0, 1.0, 3.05], [0.85 * s, 1.5, 3.5], hem, cfg.pick(0.38, 0.5)), 0.05));
        // hind feet and arms
        let limb = cfg.r_haft(0.42);
        o.push(add(k.cone([0.8 * s, -0.5, 0.4], [0.9 * s, -1.9, 0.36], 0.5, limb), 0.12));
        o.push(add(k.cone([1.05 * s, -0.4, 2.6], [1.6 * s, -1.3, 1.9], 0.5, limb), 0.12));
        o.push(add(k.cone([1.6 * s, -1.3, 1.9], [1.3 * s, -2.4, 2.1], limb, limb), 0.06));
    }
    let bread = [0.0, -2.9, 2.6];
    o.push(add(k.cuboid_r(bread, [1.55, 1.15, cfg.pick(0.42, 0.55)], 0.2, rot(6.0, 0.0, 0.0)), 0.04));
    o.push(sub(k.sphere([1.35, -4.0, 2.7], 0.7), 0.03)); // the bite
    // tail, round to the front along the slab
    let tail = [[0.0, 1.5, 0.6], [-1.2, 2.0, 0.42], [-2.1, 1.3, 0.38], [-2.35, 0.2, 0.36], [-2.0, -0.7, 0.36]];
    o.push(add(k.vine(&tail, &[cfg.r_haft(0.48); 5]), 0.1));
    &solid(Field::from_ops(&o, cfg.vox(0.08), 0.5)) + &slab(cfg, &k, 0.2, 3.0, 2.7)
}

/// Young wolf at the right of the pool: sits, eyes shut, and howls at the moon on the cord.
fn wolf(cfg: &Cfg) -> Manifold {
    let turn = rot(0.0, 0.0, -62.0);
    let k = Local::new(v(12.0, 6.4, Z_SLAB), turn, 1.0);
    let coat = fur(cfg.pick(0.2, 0.07), 77);
    let h = Local::new(k.p(0.0, -1.0, 9.4), turn * rot(-58.0, 0.0, 0.0), 1.0);
    let mut o = vec![
        add(h.ell([0.0, 0.0, 0.0], [1.25, 1.3, 1.1]), 0.0),
        add(h.cone([0.0, -0.9, 0.05], [0.0, -2.75, 0.1], 0.72, cfg.pick(0.42, 0.52)), 0.2),
        // the lower jaw hangs open
        add(h.cone([0.0, -0.6, -0.6], [0.0, -1.8, -1.6], 0.52, cfg.pick(0.36, 0.5)), 0.12),
        add(h.sphere([0.0, -3.1, 0.25], cfg.pick(0.34, 0.5)), 0.05),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(h.cone([0.75 * s, 0.4, 0.7], [1.05 * s, 1.75, 1.05], 0.55, cfg.pick(0.32, 0.5)), 0.1)); // ear, laid back
        if !cfg.fdm {
            // lids pressed together
            o.push(sub(h.vine(&[[0.45 * s, -1.02, 0.62], [0.82 * s, -0.8, 0.62], [1.1 * s, -0.4, 0.42]], &[0.12, 0.15, 0.1]), 0.04));
        }
    }
    o.extend([
        add(Displace(k.cone([0.0, -0.95, 8.7], [0.0, -0.6, 6.4], 1.1, 1.5), coat.clone(), 0.25), 0.3),
        add(Displace(k.ell([0.0, -1.0, 5.7], [1.6, 1.5, 2.0]), coat.clone(), 0.25), 0.3), // ruff on the chest
        add(
            Displace(
                Tube::new(&[k.p(0.0, 1.9, 2.2), k.p(0.0, 0.6, 4.4), k.p(0.0, -0.6, 6.3)], &[1.75, 1.75, 1.5], false),
                coat.clone(),
                0.25,
            ),
            0.3,
        ),
        add(Displace(k.ell([0.0, 1.9, 1.9], [1.9, 1.9, 1.95]), coat.clone(), 0.25), 0.3),
        // brush, laid round to the side of the viewer
        add(
            Displace(
                Tube::new(
                    &[k.p(0.0, 3.2, 0.9), k.p(1.6, 3.2, 0.75), k.p(2.7, 2.0, 0.7), k.p(2.85, 0.6, 0.6), k.p(2.6, -0.4, 0.5)],
                    &[0.7, 0.88, 0.88, 0.7, cfg.pick(0.45, 0.5)],
                    false,
                ),
                coat,
                0.25,
            ),
            0.2,
        ),
    ]);
    let leg = cfg.r_haft(0.5);
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([0.95 * s, -0.9, 4.6], [0.95 * s, -1.5, 2.4], 0.85, 0.6), 0.25));
        o.push(add(k.cone([0.95 * s, -1.5, 2.4], [0.9 * s, -1.6, 0.5], 0.6, leg), 0.1));
        o.push(add(k.ell([0.9 * s, -2.0, 0.42], [0.6, 0.85, 0.46]), 0.15));
        o.push(add(k.ell([1.5 * s, 1.2, 1.7], [0.85, 1.7, 1.5]), 0.2)); // thigh
        o.push(add(k.cone([1.65 * s, 1.2, 0.45], [1.7 * s, -0.4, 0.42], leg, 0.55), 0.12));
    }
    &solid(Field::from_ops(&o, cfg.vox(0.1), 0.5)) + &slab(cfg, &k, 0.6, 3.6, 3.9)
}

/// Owl on the back stone. It glares at the wolf and holds its wings over its ears.
fn owl(cfg: &Cfg) -> Manifold {
    // the body sinks 0.9 mm into the top of the stone, which is 21.7 mm high there
    let k = Local::new(v(0.7, 20.4, 20.6), rot(0.0, 0.0, 10.0), 1.0);
    let h = Local::new(k.p(0.0, 0.0, 6.0), rot(6.0, 0.0, 0.0), 1.0);
    let h = Local::new(h.c, rot(0.0, 0.0, 38.0) * h.r, 1.0);
    let mut o = vec![add(h.ell([0.0, 0.0, 0.0], [2.0, 1.7, 1.6]), 0.0)];
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([0.82 * s, -1.25, 0.05], [0.98, 0.5, 1.05]), 0.06)); // disc of the face
        o.push(sub(h.sphere([0.8 * s, -2.05, 0.05], 0.6), 0.05));
        o.push(add(h.sphere([0.78 * s, -1.5, 0.05], cfg.pick(0.5, 0.56)), 0.02));
        if !cfg.fdm {
            o.push(sub(h.sphere([0.75 * s, -2.02, 0.0], 0.2), 0.02));
        }
        // brows, drawn down over the beak, and the tufts
        let brow = cfg.pick(0.3, 0.45);
        o.push(add(h.cone([0.15 * s, -1.85, 0.3], [1.5 * s, -1.4, 0.95], brow, brow), 0.08));
        o.push(add(h.cone([1.1 * s, -0.3, 1.1], [1.65 * s, -0.1, 2.4], 0.55, cfg.pick(0.3, 0.5)), 0.12));
    }
    o.push(add(h.cone([0.0, -1.75, -0.1], [0.0, -2.1, -0.85], cfg.pick(0.38, 0.5), cfg.pick(0.26, 0.5)), 0.05)); // beak

    // rows of round feathers on the breast
    let amp = cfg.pick(0.16, 0.0);
    let g = k;
    let feathers = move |p: V3| {
        let q = g.local(p);
        let row = q[2] / 0.75;
        let shift = if row.floor().rem_euclid(2.0) < 1.0 { 0.0 } else { 0.5 };
        let arc = (PI * (2.2 * q[0].atan2(-q[1] + 1.0) + shift)).sin().abs();
        amp * (row + 0.45 * arc).rem_euclid(1.0) - 0.5 * amp
    };
    o.push(add(Displace(k.ell([0.0, 0.3, 2.9], [2.0, 1.8, 2.75]), feathers, 0.2), 0.25));
    let thick = cfg.pick(0.9, 1.15);
    let flat = k.dir(0.0, 1.0, 0.0);
    // tail down the back of the stone
    o.push(add(FlatCone::new(k.p(0.0, 1.5, 1.6), k.p(0.0, 2.1, -1.6), 1.1, 0.9, thick, k.dir(1.0, 0.0, 0.0)), 0.2));
    for s in [-1.0, 1.0] {
        // wing: out to the elbow and back up to the ear. The ears are where the head has turned them.
        let (root, elbow) = (k.p(1.6 * s, 0.4, 4.4), k.p(3.4 * s, 0.4, 4.1));
        let ear = h.p(2.15 * s, -0.1, 0.5);
        o.push(add(FlatCone::new(root, elbow, 1.0, 0.95, thick, flat), 0.25));
        o.push(add(FlatCone::new(elbow, ear, 0.95, 0.8, thick, flat), 0.15));
        let from = elbow.lerp(ear, 0.6);
        for (y, z) in cfg.choose(vec![(-0.95, 0.85), (-0.25, 1.15), (0.5, 1.1)], vec![(-0.7, 0.9), (0.45, 1.1)]) {
            let r = cfg.pick(0.42, 0.55);
            o.push(add(Cone(from, h.p(1.75 * s, y, z), r, cfg.pick(0.32, 0.5)), 0.05)); // feathers, spread like fingers
        }
        for d in cfg.choose(vec![-0.3, 0.3], vec![0.0]) {
            let r = cfg.pick(0.32, 0.5);
            o.push(add(k.cone([0.75 * s + d, -1.0, 0.7], [0.75 * s + 1.3 * d, -1.7, 0.55], r, r), 0.08)); // talon
        }
    }
    solid(Field::from_ops(&o, cfg.vox(0.08), 0.5))
}
