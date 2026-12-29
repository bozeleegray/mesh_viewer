//! Fallen City and Sewers (#211), batch 5: Monster's Lair (#224), 3x3. A large beast has moved into the vaulted cellar of a
//! ruined house. Pieces: `base`, the cellar with vault ribs that lean in from three walls, a front torn open 53 mm wide,
//! floor space for a 50 mm base, a nest of bones, cloth and treasure in the back right corner, a broken pillar and claw
//! marks; `upper`, what is left of the ground floor and its walls, which lies on the walls and vaults and lifts off.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::{V3, linspace, v};
use crate::kits::infernal::bone;
use crate::kits::ruin::{
    Hole, PH, STOREY, beam, block, course, courses, creeper, drum, flags, gap, mound, paving_plate, pits_spalls,
    rubble, tuft, wall,
};
use crate::kits::ruin_props::{ZF, ZT, fracture, jar, pebbles, place, plan, plan_crack, skull};
use crate::kits::underdark::filled;
use crate::kits::village::{G, T, arange, at, bx, chain, cyl, cyl_x, diff, hull, relief_slab, sphere, torus, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Plate half side and outer faces of the walls.
const C: f64 = 1.5 * G;
const W: f64 = 36.6;
/// Inner face of the walls.
const WI: f64 = W - T;
/// Half width of the torn front.
const GAP: f64 = 26.5;
/// Vault: radius of the ribs and their springing. They lean in by at most 45 degrees and end level with the walls.
const VR: f64 = 30.0;
const VZ: f64 = ZT - VR * std::f64::consts::FRAC_1_SQRT_2;
/// How far the ribs reach in at the top.
const REACH: f64 = VR * (1.0 - std::f64::consts::FRAC_1_SQRT_2);
/// Thickness of the upper floor.
const SLAB: f64 = 2.4;
/// Nest: center and radius.
const NEST: [f64; 3] = [22.6, 22.6, 10.6];
/// Broken pillar.
const PILLAR: [f64; 2] = [-18.4, 20.4];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(224);
    let base = base(cfg, &mut rng);
    filled(vec![("base", base), ("upper", upper(cfg, &mut rng))])
}

fn base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut parts = vec![
        paving_plate(cfg, C, C, rng, 6.4),
        flags(cfg, -W + 1.0, W - 1.0, -W + 0.4, W - 1.0, PH - 0.5, ZF, rng, 6.6, 0.12, 0.3, None),
    ];
    parts.extend(walls(cfg, rng));
    let mut m = union(&parts);
    // gouges in the floor, across the way in
    let floor = [[-8.0, -27.0, 24.0], [11.0, -20.0, -32.0], [-15.0, 2.0, 62.0], [6.0, 12.0, -14.0]]
        .map(|[x, y, a]| claws(cfg, 9.0).rotate(90.0, 0.0, a).translate(x, y, ZF));
    m = diff(&m, &floor);
    let mut on = vec![m, pillar(cfg, rng)];
    on.extend(nest(cfg, rng));
    on.extend(litter(cfg, rng));
    let m = &union(&on) ^ &bx(-C, C, -C, C, 0.0, 80.0);
    let pits = (0..18).map(|_| v(rng.uniform(-32.0, 32.0), W + 0.3, rng.uniform(5.0, 34.0))).collect::<Vec<_>>();
    diff(&m, &pits_spalls(cfg, &pits, &[], rng, 1.0))
}

/// Cutter for four claw marks side by side on a face y = 0 (outward -Y), l long, about the origin, slanting to the right.
fn claws(cfg: &Cfg, l: f64) -> Manifold {
    let (w, d) = (cfg.pick(0.5, 0.65), cfg.pick(0.75, 0.9));
    let n = cfg.choose(4, 3);
    let pitch = cfg.pick(2.0, 2.8);
    let one = |x: f64, k: f64| {
        let ball = |x: f64, z: f64, f: f64| sphere(1.0, 10).scale(w * f, d * f, w * f).translate(x, 0.0, z);
        chain_hull(&[ball(x + 0.22 * l * k, l * 0.5 * k, 0.45), ball(x, 0.0, 1.0), ball(x - 0.16 * l * k, -l * 0.5 * k, 0.4)])
    };
    // the middle claws reach further
    let list = (0..n).map(|i| {
        let q = i as f64 - (n - 1) as f64 / 2.0;
        one(q * pitch, 1.0 - 0.12 * q.abs())
    });
    union(&list.collect::<Vec<_>>())
}

fn chain_hull(balls: &[Manifold]) -> Manifold {
    union(&balls.windows(2).map(hull).collect::<Vec<_>>())
}

/// Vault on the inner side of a wall (face-local, over u0..u1): the haunch between the ribs, and the ribs on pilasters.
fn vault(cfg: &Cfg, u0: f64, u1: f64, ribs: &[f64]) -> Manifold {
    let s = cfg.seg(160);
    // solid between the wall and an arc about (T + d + VR, VZ)
    let shell = |a: f64, b: f64, back: f64| {
        let yc = T - back + VR;
        diff(&bx(a, b, T - 0.6, T - back + REACH, VZ - 0.01, ZT), &[cyl_x(yc, VZ, VR, a - 1.0, b + 1.0, s)])
    };
    let (g, c) = (gap(cfg), course(cfg));
    let mut web = shell(u0, u1, 0.9);
    if !cfg.fdm {
        // courses of the vault stones
        let yc = T - 0.9 + VR;
        web = diff(
            &web,
            &[7.0, 14.0, 21.0, 28.0, 35.0, 42.0].map(|a: f64| {
                bx(u0 - 1.0, u1 + 1.0, -VR - 0.35, -VR + 1.0, -g / 2.0, g / 2.0).rotate(-a, 0.0, 0.0).translate(0.0, yc, VZ)
            }),
        );
    }
    let mut out = vec![web];
    for &u in ribs {
        let pil = diff(
            &bx(u - 2.0, u + 2.0, T - 0.6, T + 1.2, PH, VZ + 1.0),
            &arange(ZF + c, VZ - 2.0, c)
                .into_iter()
                .map(|z| bx(u - 3.0, u + 3.0, T + 0.85, T + 3.0, z - g / 2.0, z + g / 2.0))
                .collect::<Vec<_>>(),
        );
        let imp = hull(&[
            bx(u - 2.0, u + 2.0, T - 0.5, T + 1.2, VZ - 2.6, VZ - 2.5),
            bx(u - 2.7, u + 2.7, T - 0.5, T + 2.1, VZ - 1.4, VZ),
        ]);
        let rib = union(&[shell(u - 2.0, u + 2.0, -1.2), bx(u - 2.0, u + 2.0, T - 0.6, T + 1.3, VZ - 0.1, VZ + 3.0)]);
        // the rib may not reach further in than the haunch: the lips of the upper piece pass there
        let rib = &rib ^ &bx(u - 3.0, u + 3.0, 0.0, T + REACH, 0.0, ZT);
        let foot = bx(u - 2.7, u + 2.7, T - 0.5, T + 1.9, PH, ZF + 1.4);
        out.extend([pil, imp, rib, foot]);
    }
    union(&out)
}

/// Back, left and right wall with their vaults; two stubs in front.
fn walls(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let n = (STOREY / course(cfg)).round() as i64;
    let window = |u: f64| Hole { u, z0: 6.0, w: 5.6, h: 9.0, arch: true, ..Default::default() };
    let l = 2.0 * W;
    let crack = |u: f64, z: f64| vec![[u, z], [u + 1.6, z - 7.0], [u - 0.8, z - 13.0], [u + 1.0, z - 21.0]];
    let back = wall(
        cfg, l, PH, n, rng, &[], &[window(-2.0), window(27.0)], 1, T, T, &[crack(-18.0, 37.0), crack(12.0, 30.0)], true,
    );
    // u = -y
    let left = wall(cfg, l, PH, n, rng, &[], &[window(-12.0), window(12.0)], 2, T, T, &[crack(1.0, 36.0), crack(24.0, 34.0)], true);
    // u = y; broken down toward the front
    let right = wall(
        cfg, l, PH, n, rng, &[[-W, 11.0], [-29.0, 16.0], [-22.0, 25.0], [-15.4, ZT], [W, ZT]], &[window(-3.0)], 1, T, T,
        &[crack(9.0, 37.0)], true,
    );
    let left = diff(
        &left,
        &[
            claws(cfg, 9.0).translate(-24.0, 0.0, 22.0),
            claws(cfg, 11.0).rotate(0.0, 0.0, 180.0).translate(20.4, T + 0.1, 11.4),
        ],
    );
    let right = diff(&right, &[claws(cfg, 11.0).rotate(0.0, 0.0, 180.0).translate(-18.0, T + 0.1, 12.0)]);
    let vine = |rng: &mut Rng, u: f64| {
        creeper(cfg, &[[u, PH], [u - 1.4, 10.0], [u + 0.8, 18.0], [u - 1.0, 27.0], [u + 0.6, 35.0]], rng, None, None, 1.7)
    };
    let (v1, v2, v3) = (vine(rng, 20.0), vine(rng, -30.0), vine(rng, 20.4));
    let e = WI - 0.2;
    let (n0, w0) = (courses(cfg, STOREY), W - GAP);
    let x = GAP + w0 / 2.0;
    // the stubs keep clear of the way in
    let stub_l = wall(cfg, w0, PH, n0, rng, &[[-5.05, ZT], [-1.0, 36.0], [2.0, 27.0], [5.05, 14.0]], &[], 1, T, 0.0, &[], true);
    let stub_r = wall(cfg, w0, PH, n0, rng, &[[-5.05, 6.0], [0.0, 10.0], [5.05, 13.0]], &[], 0, T, 0.0, &[], true);
    let stub_l = diff(&stub_l, &[claws(cfg, 8.0).translate(-0.4, 0.0, 14.0)]);
    vec![
        place(&union(&[back, v1, v2, vault(cfg, -e, e, &[-22.0, 6.0, 20.0])]), "back", 0.0, W),
        place(&union(&[left, v3, vault(cfg, -e, e, &[-20.0, 0.0, 28.0])]), "left", -W, 0.0),
        place(&union(&[right, vault(cfg, -11.0, e, &[-9.0, 9.0])]), "right", W, 0.0),
        place(&stub_l, "front", -x, -W),
        place(&stub_r, "front", x, -W),
    ]
}

/// The pillar that carried the vault: broken off at the height of the beast's shoulder, clawed all round.
fn pillar(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [x, y] = PILLAR;
    let (r, h, c, g) = (3.4, 21.0, course(cfg), gap(cfg));
    let oct = |r: f64, z0: f64, z1: f64| cyl(0.0, 0.0, z0, r / (PI / 8.0).cos(), z1 - z0, 8).rotate(0.0, 0.0, 22.5);
    let mut cuts = fracture(v(0.0, 0.0, h), v(0.25, -0.35, 1.0), rng, 4, 0.55, 1.6);
    cuts.extend(arange(ZF + c, h, c).into_iter().map(|z| diff(&oct(r + 1.0, z - g / 2.0, z + g / 2.0), &[oct(r - 0.35, 0.0, 60.0)])));
    for (a, z) in [(0.0, 12.0), (90.0, 9.6), (-90.0, 14.0)] {
        cuts.push(claws(cfg, 8.0).translate(0.0, -r, z).rotate(0.0, 0.0, a));
    }
    let foot = union(&[
        oct(r + 1.5, PH, ZF + 1.4),
        hull(&[oct(r + 1.5, ZF + 1.3, ZF + 1.4), oct(r, ZF + 2.8, ZF + 2.9)]),
    ]);
    union(&[diff(&oct(r, PH, h + 4.0), &cuts), foot]).translate(x, y, 0.0)
}

/// Nest: a ring of bones, sticks and rags round a hollow with the hoard in it.
fn nest(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let [x, y, r] = NEST;
    let xs: Vec<f64> = linspace(-r - 1.0, r + 1.0, cfg.choose(46, 34)).collect();
    let wave: Vec<f64> = (0..3).map(|_| rng.uniform(0.0, 6.0)).collect();
    // height of the ring, and of the rags in its hollow
    let height = move |x: f64, y: f64| {
        let (d, a) = (x.hypot(y) / r, y.atan2(x));
        let rim = 5.2 + 0.7 * (3.0 * a + wave[0]).sin() + 0.4 * (7.0 * a + wave[1]).sin();
        let ring = rim * (1.0 - ((d - 0.72) / 0.29).powi(2)).max(0.0).sqrt();
        let bed = if d < 0.8 { 1.8 + 0.3 * (1.3 * x + wave[2]).sin() + 0.25 * (1.7 * y).cos() } else { 0.0 };
        ring.max(bed)
    };
    let mut out = vec![relief_slab(&xs, &xs, -0.6, |x, y| height(x, y) - 0.3).translate(x, y, ZF)];
    // bones and sticks lie along the ring, crossing each other
    let n = cfg.choose(26, 16);
    for i in 0..n {
        let a = 2.0 * PI * (i as f64 + rng.uniform(-0.3, 0.3)) / n as f64;
        let d = r * rng.uniform(0.62, 0.84);
        let l = rng.uniform(4.0, 7.0);
        let t = a + PI / 2.0 + rng.uniform(-0.55, 0.55);
        let m = v(d * a.cos(), d * a.sin(), 0.0);
        let half = v(t.cos(), t.sin(), rng.uniform(-0.2, 0.2)) * (l / 2.0);
        let z = height(m[0], m[1]) + rng.uniform(-0.25, 0.15);
        let c = v(x + m[0], y + m[1], ZF + z);
        if i % 3 == 2 {
            out.push(beam(cfg, c - half * 1.2, c + half * 1.2, cfg.pick(1.0, 1.3), rng, [true, true], false, None, 20.0));
        } else {
            out.push(bone(cfg, c - half, c + half, 0.55));
        }
    }
    // rags hang over the ring
    for (a, w) in [(200.0, 4.6), (262.0, 5.2), (128.0, 4.2)] {
        let (a, t) = (f64::to_radians(a), cfg.pick(0.75, 1.05));
        let (us, ds): (Vec<f64>, Vec<f64>) = (linspace(-w / 2.0, w / 2.0, 10).collect(), linspace(0.42 * r, 1.02 * r, 18).collect());
        let top = |u: f64, d: f64| {
            let (px, py) = (d * a.cos() - u * a.sin(), d * a.sin() + u * a.cos());
            height(px, py).max(0.2) + t + 0.2 * (u * 2.2).sin()
        };
        let m = a.to_degrees() - 90.0;
        out.push(relief_slab(&us, &ds, -0.4, |u, d| top(-u, d)).rotate(0.0, 0.0, m).translate(x, y, ZF));
    }
    out.extend(hoard(cfg, rng).into_iter().map(|m| m.translate(x, y, ZF + 1.6)));
    // skulls on the ring
    for (a, s, turn) in [(232.0, 1.3, -52.0), (172.0, 1.15, -96.0)] {
        let (p, q) = (0.72 * r * f64::to_radians(a).cos(), 0.72 * r * f64::to_radians(a).sin());
        out.push(skull(x + p, y + q, ZF + height(p, q) - 0.4, s, turn));
    }
    out
}

/// The treasure in the hollow, about the origin: coins, a chest, a crown, a goblet and a sword.
fn hoard(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let s = cfg.seg(24);
    let mut out = vec![sphere(1.0, s).scale(4.4, 4.2, 1.9)];
    let (cr, ch) = (cfg.pick(0.75, 1.05), cfg.pick(0.4, 0.65));
    for _ in 0..cfg.choose(34, 16) {
        let (a, d) = (rng.uniform(0.0, 2.0 * PI), rng.unit().sqrt() * 0.94);
        let p = v(4.4 * d * a.cos(), 4.2 * d * a.sin(), 1.9 * (1.0 - d * d).sqrt());
        let coin = cyl(0.0, 0.0, -ch / 2.0, cr, ch, 12).rotate(rng.uniform(-35.0, 35.0), rng.uniform(-35.0, 35.0), 0.0);
        out.push(at(&coin, p));
    }
    // chest with a round lid that stands open
    let e = cfg.pick(0.5, 0.8);
    let body = diff(&bx(-2.6, 2.6, -1.7, 1.7, -0.8, 2.6), &[bx(-2.6 + e, 2.6 - e, -1.7 + e, 1.7 - e, 1.7, 5.0)]);
    let lid = &cyl_x(0.0, 0.0, 1.7, -2.6, 2.6, s) ^ &bx(-9.0, 9.0, -3.0, 3.0, 0.0, 3.0);
    let lid = lid.rotate(-104.0, 0.0, 0.0).translate(0.0, 1.9, 3.6);
    let bands = [-1.7, 1.7].map(|x| bx(x - 0.4, x + 0.4, -1.95, -1.5, -0.8, 2.6));
    let gold = sphere(1.0, s).scale(2.0, 1.2, 0.9).translate(0.0, 0.0, 1.9);
    out.push(union(&[vec![body, lid, gold], bands.to_vec()].concat()).rotate(0.0, 0.0, -38.0).translate(1.8, 2.2, 0.9));
    // crown, tilted on the coins
    let (r, t) = (1.7, cfg.pick(0.6, 1.0));
    let mut crown = vec![diff(&cyl(0.0, 0.0, 0.0, r, 1.1, s), &[cyl(0.0, 0.0, -1.0, r - t, 4.0, s)])];
    for k in 0..5 {
        let a = 2.0 * PI * k as f64 / 5.0;
        let q = r - t / 2.0;
        crown.push(cyl(q * a.cos(), q * a.sin(), 0.8, t / 2.0, 1.2, 10));
        crown.push(sphere(cfg.pick(0.45, 0.65), 10).translate(q * a.cos(), q * a.sin(), 2.1));
    }
    out.push(union(&crown).rotate(-24.0, 14.0, 0.0).translate(-2.0, -1.5, 1.2));
    // goblet lying on its side
    let cup = union(&[
        Manifold::cylinder(1.6, 0.7, 1.2, s as i32, false).translate(0.0, 0.0, 1.6),
        cyl(0.0, 0.0, 0.2, cfg.pick(0.45, 0.6), 1.6, 12),
        cyl(0.0, 0.0, 0.0, 1.0, cfg.pick(0.5, 0.7), s),
    ]);
    out.push(cup.rotate(78.0, 0.0, 40.0).translate(1.4, -2.0, 1.7));
    // sword thrust into the heap
    let (w, d) = (cfg.pick(0.65, 0.85), cfg.pick(0.38, 0.55));
    let sword = union(&[
        bx(-w, w, -d, d, 0.0, 7.6),
        bx(-1.9, 1.9, -0.55, 0.55, 7.2, 8.3),
        cyl(0.0, 0.0, 8.0, 0.6, 2.6, 12),
        sphere(0.95, 12).translate(0.0, 0.0, 10.8),
    ]);
    out.push(sword.rotate(-10.0, -16.0, 20.0).translate(-1.2, 1.6, -0.4));
    out
}

/// Fallen drums of the pillar, what the beast has eaten, rubble in the corners and weeds outside.
fn litter(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = vec![
        drum(cfg, -31.0, 13.6, ZF, 2.9, 5.0, 84.0),
        rubble(
            cfg, &mound(-29.6, 29.6, 7.6, 7.0, 4.2), [-34.4, -21.6, 22.0, 34.4], rng, cfg.choose(16, 10), [2.0, 3.6], ZF, &[], 0.4,
            &[],
        ),
        rubble(
            cfg, &mound(31.4, -26.0, 4.6, 8.6, 5.0), [26.8, 34.4, -34.4, -17.0], rng, cfg.choose(18, 10), [2.0, 3.4], ZF, &[], 0.4,
            &[],
        ),
    ];
    // rib cage of a large animal by the left wall: ribs curve up from a backbone
    let (rr, n) = (cfg.pick(0.5, 0.7), cfg.choose(5, 4));
    let mut cage = vec![bone(cfg, v(0.0, -6.0, 0.4), v(0.0, 6.0, 0.4), 0.9)];
    for k in 0..n {
        let y = -4.4 + 8.8 * k as f64 / (n - 1) as f64;
        let f = 1.0 - 0.08 * (k as f64 - 1.5).abs();
        for q in [-1.0, 1.0] {
            let pts: Vec<V3> = [(0.0, 0.5), (1.9, 0.9), (2.9, 2.4), (2.7, 4.0), (1.7, 5.0)]
                .map(|(a, z): (f64, f64)| v(q * a * f, y + 0.25 * z, z * f))
                .to_vec();
            cage.push(chain(&pts, &[rr], 12));
        }
    }
    out.push(union(&cage).rotate(0.0, 0.0, 9.0).translate(-29.4, -3.4, ZF));
    out.push(skull(-28.4, -13.2, ZF - 0.1, 1.5, 40.0));
    out.extend([
        bone(cfg, v(-31.6, -17.0, ZF + 0.35), v(-26.8, -19.6, ZF + 0.35), 0.6),
        bone(cfg, v(8.6, 27.0, ZF + 0.35), v(5.0, 30.6, ZF + 0.35), 0.6),
        bone(cfg, v(28.4, 5.0, ZF + 0.35), v(31.6, 0.8, ZF + 0.35), 0.6),
        bone(cfg, v(-9.4, 29.4, ZF + 0.35), v(-5.0, 27.6, ZF + 0.35), 0.6),
    ]);
    // shield and helmet of the last visitor
    let s = cfg.seg(36);
    let shield = union(&[
        cyl(0.0, 0.0, 0.0, 3.4, 1.0, s),
        torus(3.0, cfg.pick(0.45, 0.6), 10, s).translate(0.0, 0.0, 1.0),
        sphere(1.1, 18).translate(0.0, 0.0, 0.9),
    ]);
    let shield = diff(&shield, &[claws(cfg, 5.0).rotate(90.0, 0.0, 20.0).translate(0.0, 0.0, 1.1)]);
    out.push(shield.rotate(0.0, -62.0, 0.0).translate(32.6, -7.4, ZF + 2.9));
    let helmet = union(&[
        &sphere(1.8, cfg.seg(28)).scale(1.0, 1.1, 1.1) ^ &bx(-3.0, 3.0, -3.0, 3.0, 0.0, 3.0),
        cyl(0.0, 0.0, -0.5, 2.15, 0.9, cfg.seg(28)),
    ]);
    out.push(helmet.rotate(18.0, 0.0, 30.0).translate(29.4, -11.8, ZF + 0.6));
    out.push(jar(cfg, 0.6, 31.4, ZF, 1.7, 4.6, 1.0, rng));
    out.extend(pebbles(cfg, &[[-23.0, 9.6], [-12.0, 27.0], [12.6, 31.0], [24.0, 9.0], [-31.6, -26.0]], rng, [1.5, 2.6], ZF));
    out.extend([tuft(cfg, -30.6, -30.8, ZF, rng, 2.8, None), tuft(cfg, 24.6, -34.0, ZF, rng, 2.6, None)]);
    out
}

/// The ruined ground floor: a paved gallery on three sides of the hole, stumps of its walls, lips under it.
fn upper(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let top = ZT + SLAB;
    // open to the front, and at the front right where the wall below is gone
    let hole = [
        [-16.0, -45.0], [45.0, -45.0], [45.0, -9.0], [33.0, -8.2], [28.0, -5.0], [22.0, -7.4], [18.0, 1.0], [11.0, 6.0], [2.0, 4.6],
        [-5.0, 9.6], [-10.6, 2.0], [-13.0, -8.0], [-17.4, -15.0], [-14.6, -26.0],
    ];
    let cut = plan(&hole, 0.0, 90.0);
    let floor = flags(cfg, -W, W, -W, W, ZT, top, rng, 6.4, 0.1, 0.35, None);
    // the edge breaks off in steps: the paving is gone 1.4 mm further back than the vault under it
    let worn = plan(&hole.map(|[x, y]| [x - 1.3 * f64::from(x < 0.0) + 0.4, y + 1.2]), top - 0.9, 90.0);
    let floor = diff(&floor, &[cut.clone(), worn]);
    // lips that keep it in place between the vaults
    let (a, w) = (WI - REACH - 0.5, 2.2);
    let lip = union(&[
        bx(-a, -a + w, -30.0, a, ZT - 3.0, ZT + 0.5),
        bx(-a, a, a - w, a, ZT - 3.0, ZT + 0.5),
        bx(a - w, a, 0.0, a, ZT - 3.0, ZT + 0.5),
    ]);
    // walls
    let c = course(cfg);
    let z0 = top - 0.4;
    let n = courses(cfg, 25.0);
    let z1 = z0 + n as f64 * c;
    let l = 2.0 * W;
    let win = |u: f64| Hole { u, z0: top + 5.6, w: 6.4, h: 11.6, arch: true, ..Default::default() };
    let back = wall(
        cfg, l, z0, n, rng,
        &[[-W, z0 + 8.0], [-30.0, z0 + 11.0], [-22.0, z0 + 5.0], [-12.0, z0 + 7.0], [-4.0, z0 + 16.0], [4.0, z1], [W, z1]],
        &[win(16.6)], 0, T, T, &[vec![[27.0, z1], [25.4, z0 + 17.0], [27.4, z0 + 9.0]]], true,
    );
    // u = -y
    let left = wall(
        cfg, l, z0, n, rng,
        &[[-W, z1], [-14.0, z1], [-6.0, z0 + 16.0], [3.0, z0 + 10.0], [14.0, z0 + 5.0], [24.0, z0 + 7.4], [W, z0 + 3.6]],
        &[win(-21.0)], 1, T, T, &[], true,
    );
    // u = y; only the part behind the break
    let lr = W + 7.0;
    let right = wall(
        cfg, lr, z0, n, rng, &[[-lr / 2.0, z0 + 3.6], [-10.0, z0 + 7.4], [2.0, z0 + 4.0], [12.0, z0 + 7.0], [lr / 2.0, z0 + 8.0]], &[], 2,
        T, T, &[], true,
    );
    let vine = creeper(cfg, &[[30.6, z0], [29.0, z0 + 8.0], [31.0, z0 + 15.0], [29.6, z0 + 21.0]], rng, None, None, 1.7);
    let mut out = vec![
        floor,
        diff(&lip, &[plan(&hole.map(|[x, y]| [x - 0.6, y + 0.6]), 0.0, 90.0)]),
        place(&union(&[back, vine]), "back", 0.0, W),
        place(&left, "left", -W, 0.0),
        place(&right, "right", W, (W - 7.0) / 2.0),
        // corner of a hearth, a fallen beam, rubble along the walls
        rubble(
            cfg, &mound(27.0, 28.6, 7.6, 6.6, 3.8), [19.0, 34.4, 21.6, 34.4], rng, cfg.choose(18, 10), [2.0, 3.6], top, &[], 0.4, &[],
        ),
        rubble(
            cfg, &mound(-30.0, -22.0, 5.4, 7.0, 3.0), [-34.4, -24.4, -29.4, -14.6], rng, cfg.choose(12, 8), [1.8, 3.2], top, &[], 0.35,
            &[],
        ),
        beam(cfg, v(34.8, 6.0, top + 7.3), v(14.6, 13.0, top + 0.9), 2.4, rng, [true, true], false, None, 0.0),
        tuft(cfg, 5.0, 31.6, top, rng, 3.0, None),
        tuft(cfg, -31.6, 4.6, top, rng, 2.6, None),
        tuft(cfg, 31.0, -1.6, top, rng, 2.4, None),
        jar(cfg, 13.0, 31.0, top, 1.6, 4.4, 0.0, rng),
    ];
    for [x, y, s] in [[-28.6, -8.0, 2.8], [-22.0, 6.0, 2.2], [9.6, 18.0, 2.6], [-6.4, 30.8, 2.8], [25.4, 1.6, 2.4]] {
        out.push(block(cfg, x, y, top + 0.2 * s, s, rng, 14.0));
    }
    let cracks = [
        plan_crack(&[[-10.0, 3.0], [-15.0, 9.0], [-14.0, 16.0], [-20.0, 22.0]], gap(cfg), top - 0.7, top + 0.05),
        plan_crack(&[[11.0, 6.4], [13.6, 14.0], [11.0, 21.0]], gap(cfg), top - 0.7, top + 0.05),
    ];
    &diff(&union(&out), &cracks) ^ &bx(-W - 1.4, W + 1.4, -W - 1.4, W + 1.4, 0.0, 120.0)
}
