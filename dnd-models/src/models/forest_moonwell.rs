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
//! One printed piece (solid scenery: figures stand on the plate and the rim stones). Leaf thickness and
//! the moss and toadstool forms follow forest_small.py (#331, #317, #322). Units mm, Z up, front = -Y.
use crate::geom::{linspace, v, V3};
use crate::kits::forest::{crescent_pts, glade_plate, offering_bowl, rock, standing_stone, toadstool, PH};
use crate::kits::village::{add2, at, bx, chain, cone, cyl, cyl_y, diff, hull, rod, scale2, sphere, sub2, union, G};
use crate::kits::village_organic::leaf;
use crate::rng::Rng;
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
    let base = &union(&[vec![plate, pool_, path, bowl, b1, b2], knot, vec![charm], stones, shrooms].concat())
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
