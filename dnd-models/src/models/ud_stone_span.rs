//! Stone Span (#115), 3x1. Pieces: span, clip. Crown 6 mm above the end decks; underside a rough pointed arch.
//! A traffic jam: a giant snail fills the crown and grazes on a toadstool, a goblin with a pack pushes it from behind, and a
//! little snail overtakes on the inside. The big one bends an eye down to look.
use crate::geom::{linspace, v, M3, V3};
use crate::kits::goblin::{self, Mood};
use crate::kits::limbs::FlatCone;
use crate::kits::place::{two_bone, Local};
use crate::kits::cavern::{flags, niche, HY, WALK};
use crate::kits::underdark::{bracket, cave_plate, crystals, filled, fungi, rock, spire, toadstool, turn, PH};
use crate::kits::village::{bx, diff, hull_points, minmax, solid, union};
use crate::kits::village_join::{dogbone_clip, dogbone_socket};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, bounds, sub, Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 115;
    let mut rng = Rng::new(seed as u64);
    let cr = WALK + 6.0;
    let (n1, n2) = (Noise3::new(5.0, seed as u64), Noise3::new(1.7, (seed + 1) as u64));
    let zu = move |ax: f64| if ax < 26.0 { cr - 6.2 - 1.08 * ax } else { cr - 6.2 - 1.08 * 26.0 - (ax - 26.0) * 7.0 };
    let fn_ = move |V3([gx, gy, gz]): V3| {
        let b = 1.3 * n1.at(v(gx, gy, gz * 0.7)) + 0.4 * n2.at(v(gx, gy, gz));
        let hy = 10.6 + 0.6 * (gx / 9.0).cos() + 0.05 * (20.0 - gz).max(0.0);
        let d = (gy.abs() - hy + 0.9 * b).max((zu(gx.abs()) - gz) * 0.68 + 1.2 * b);
        return d.max(gz - cr - 2.0) * 0.8;
    };
    let mut ops = vec![add(Func(fn_, v(-39.0, -13.5, -1.0), v(39.0, 13.5, cr + 2.0)), 1.0)];
    ops.extend(
        [(24.4, -8.6, 15.0, 2.4), (-23.4, 8.4, 18.0, 2.6), (-19.4, -9.2, 8.0, 1.8), (18.6, 9.0, 9.0, 1.8)]
            .into_iter()
            .enumerate()
            .map(|(i, (x, y, h, r))| {
                add(spire(x, y, &[[0.0, r * 1.5], [h * 0.3, r], [h, 0.7]], seed + i as i64, 6.0, 0.6, [0.0, 0.0]), 1.2)
            }),
    );
    let plate = cave_plate(cfg, 3.0, 1.0, seed, &[], &[[-2.0, 0.5, 9.0, 5.4]], &[], ops, 0.7, 0.2);
    let lim = bx(-37.9, 37.9, -HY, HY, 0.0, 200.0);
    let mut cut = Vec::new();
    let n = 4;
    // carved steps
    for s in [-1.0, 1.0] {
        cut.push({
            let p = minmax(s * 27.6, s * 60.0);
            bx(p[0], p[1], -30.0, 30.0, WALK, 100.0)
        });
        for k in 0..n - 1 {
            let (a, b) = (27.6 - 4.4 * k as f64, 27.6 - 4.4 * (k + 1) as f64);
            let z = WALK + 1.5 * (k + 1) as f64;
            cut.push({
                let p = minmax(s * (b - 0.01), s * a);
                bx(p[0], p[1], -30.0, 30.0, z, 100.0)
            });
        }
    }
    cut.push(bx(-14.5, 14.5, -30.0, 30.0, cr, 100.0));
    let mut fr = Vec::new();
    let mut cu = Vec::new();
    let mut inn = Vec::new();
    for (u, a, mot) in [(-32.0, 0.0, "web"), (32.0, 0.0, "spider"), (-32.0, 180.0, "crescent"), (32.0, 180.0, "web")] {
        let (f, k, i) = niche(cfg, u, 13.0, 6.0, 15.0, -11.0, 2.4, mot, &mut rng);
        fr.push(turn(&f, 0.0, 0.0, a));
        cu.push(turn(&k, 0.0, 0.0, a));
        inn.extend(i.iter().map(|q| turn(q, 0.0, 0.0, a)));
    }
    let m = diff(&union(&[vec![&plate ^ &lim], fr].concat()), &[cut, cu].concat());
    let wear = vec![
        flags(cfg, -14.4, 14.4, -8.6, 8.6, cr, 3),
        flags(cfg, -37.9, -27.8, -8.6, 8.6, WALK, 4),
        flags(cfg, 27.8, 37.9, -8.6, 8.6, WALK, 5),
    ];
    let mut nose = Vec::new();
    for s in [-1.0, 1.0] {
        // worn nosing groove on every tread, a crescent on the risers' ends
        for k in 0..n {
            let (x, z) = (s * (27.6 - 4.4 * k as f64), WALK + 1.5 * (k + 1) as f64);
            nose.push(bx(x - s * 1.6 - 0.2, x - s * 1.6 + 0.2, -8.4, 8.4, z - 0.3, z + 1.0));
        }
    }
    let m = diff(&m, &[wear, nose].concat());
    // low broken parapet: rough set stones, some missing or snapped
    let zdeck = |ax: f64| if ax > 27.6 { WALK } else { WALK + 1.5 * (1 + ((27.6 - ax) / 4.4) as i64).min(4) as f64 };
    let mut par = Vec::new();
    for s in [-1.0, 1.0] {
        let mut x = -36.6;
        while x < 35.0 {
            let l = rng.uniform(4.4, 6.6);
            let x1 = (x + l).min(37.4);
            let h = [4.6, 5.2, 5.6, 3.0, 1.6, 0.0][rng.weighted(&[0.25, 0.2, 0.15, 0.15, 0.13, 0.12])];
            if h > 0.0 && x1 - x > 2.5 {
                let zb = zdeck(x.abs()).min(zdeck(x1.abs()));
                let (h0, h1) = (h + rng.uniform(-0.6, 0.5), h + rng.uniform(-0.9, 0.5));
                let za = zdeck(x.abs()).max(zdeck(x1.abs())).max(zdeck(((x + x1) / 2.0).abs()));
                let end = |q: f64, dz: f64| {
                    [[8.4, zb - 1.0], [10.8, zb - 1.0], [8.5, za + dz], [10.7, za + dz - 0.3]].map(|[y, z]| v(q, s * y, z))
                };
                par.push(hull_points(&[end(x + 0.2, h0), end(x1 - 0.2, h1)].concat()));
            }
            x = x1;
        }
        // end posts
        for x in [-36.2_f64, 36.2, -14.2, 14.2] {
            let z = zdeck(x.abs());
            par.push(
                &rock(
                    cfg,
                    &[add(
                        spire(
                            x,
                            s * 10.0,
                            &[[z - 2.0, 1.9], [z + 3.0, 1.6], [z + 8.6, 0.65]],
                            seed + x as i64 + 40,
                            5.0,
                            0.35,
                            [0.0, 0.0],
                        ),
                        0.0,
                    )],
                    0.25,
                ) ^ &lim,
            );
        }
    }
    let grow = vec![
        bracket(cfg, -26.0, -11.2, 27.0, 2.0, 0.0),
        bracket(cfg, -24.8, -11.0, 31.0, 1.7, 0.0),
        bracket(cfg, 25.6, 11.2, 28.0, 2.0, 180.0),
        crystals(cfg, -15.6, 5.0, PH, 5, 9.0, &mut rng, 1.2, 1.8, 26.0),
        fungi(cfg, 14.0, -6.0, PH, &mut rng, 3, 0.95, 3.2),
        toadstool(cfg, -13.6, -7.6, PH, 4.0, 2.2, None, None, 32),
    ];
    // the crown is where the walkway is flat: x from -14.4 to 14.4
    let crown = Local::new(v(0.0, 0.0, cr), M3::ID, 1.0);
    let jam = [
        snail(cfg, &crown, true),
        // in the free lane beside the big one's neck
        snail(cfg, &Local::new(v(-9.0, -6.3, cr), M3::ID, 0.3), false),
        // the meal: bitten where the snail's mouth is, and two more in reach
        toadstool_ops(cfg, crown.p(-13.3, 0.0, 0.0), 2.3, 1.8, &[v(-12.2, 0.0, cr + 3.0), v(-13.0, 1.7, cr + 3.0)]),
        toadstool_ops(cfg, crown.p(-12.7, 3.6, 0.0), 1.7, 1.2, &[]),
        toadstool_ops(cfg, crown.p(-13.2, -2.9, 0.0), 1.5, 1.1, &[]),
        // on the shell
        toadstool_ops(cfg, crown.p(0.6, -1.0, 14.6), 1.6, 1.3, &[]),
        toadstool_ops(cfg, crown.p(2.6, -0.6, 14.1), 1.4, 1.0, &[]),
        slime(&crown),
        pusher(cfg, &crown),
        // the head, one cheek against the shell, looks out over the parapet
        goblin::head_ears(cfg, &Local::new(crown.p(8.55, -1.3, 9.9), M3::ID, 0.9), Mood::Wince, [[2.2, 1.6, 3.2], [3.0, 0.6, 2.6]]),
    ]
    .iter()
    .map(|ops| solid(Field::from_ops(ops, cfg.vox(0.1), 0.5)))
    .collect::<Vec<_>>();
    let span = &union(&[vec![m], par, inn, grow, jam].concat()) ^ &lim;
    let span = diff(
        &span,
        &[
            dogbone_socket(cfg, [38.1, 1.6, 0.0], WALK, 3.0, 2.4, 2.2, 4.0),
            dogbone_socket(cfg, [-38.1, 1.6, 180.0], WALK, 3.0, 2.4, 2.2, 4.0),
        ],
    );
    // the loose clip lies across the west end deck, clear of the snail
    filled(vec![("span", span), ("clip", dogbone_clip(cfg, -32.5, 0.0, WALK + 0.01, 90.0, 3.0, 2.4, 2.2, 4.0))])
}

/// Middle of the shell's coil in the frame of its snail, and its largest radius.
const COIL: [f64; 2] = [1.0, 7.4];
const COIL_R: f64 = 9.5;

/// Shell of a snail that crawls toward -x: from the mouth above the neck up over the front and the top, then down behind and
/// inward. Each turn is 1.9 times as large as the one inside it; the coil is 1.7 times as wide as high and slants toward -y.
fn shell(cfg: &Cfg, k: &Local) -> impl Prim + 'static {
    let (turns, n) = (2.6, 72);
    let (mut pts, mut rs) = (Vec::new(), Vec::new());
    for t in linspace(0.0, turns, n) {
        let out = COIL_R * 1.9_f64.powf(-t);
        let (s, c) = (230.0 - 360.0 * t).to_radians().sin_cos();
        pts.push(v(COIL[0] + 0.7 * out * c, -4.0 / 1.7 * (1.0 - out / COIL_R), COIL[1] + 0.7 * out * s));
        rs.push(0.3 * out);
    }
    let coil = Tube::new(&pts, &rs, true);
    let (lo, hi) = coil.bbox();
    let corners = (0..8).map(|i| {
        let q = v([lo, hi][i & 1][0], 1.7 * [lo, hi][i >> 1 & 1][1], [lo, hi][i >> 2][2]);
        (k.at(q), k.at(q))
    });
    let (lo, hi) = bounds(corners);
    // growth lines, on the large shell in resin only
    let line = if cfg.fdm || k.s < 1.0 { 0.0 } else { 0.11 };
    let k = *k;
    let f = move |p: V3| {
        let q = k.local(p);
        let (x, z) = (q[0] - COIL[0], q[2] - COIL[1]);
        let relief = line * (x.hypot(z) / 5.0).min(1.0) * (38.0 * z.atan2(x)).cos();
        (coil.at(v(q[0], q[1] / 1.7, q[2])) + relief) * k.s
    };
    Func(f, lo - V3::splat(0.2), hi + V3::splat(0.2))
}

/// A snail that crawls toward -x, k on the ground under its middle: 23 units long, 15 high. `big`: with folds and warts, grazing,
/// one eye bent down toward its right side.
fn snail(cfg: &Cfg, k: &Local, big: bool) -> Vec<Op> {
    let thin = |r: f64| cfg.r_feature(r * k.s) / k.s;
    let mut o = vec![add(k.ell([-1.2, 0.0, 0.5], [11.5, 3.6, 1.9]), 0.0)];
    if big && !cfg.fdm {
        // folds round the edge of the foot
        for a in linspace(0.0, std::f64::consts::TAU, 45).skip(1) {
            let (s, c) = a.sin_cos();
            let at = |f: f64, z: f64| [-1.2 + 11.5 * f * c, 3.6 * f * s, z];
            o.push(sub(k.cone(at(1.02, 0.4), at(0.75, 1.9), 0.17, 0.1), 0.06));
        }
    }
    o.push(add(k.cone([-5.0, 0.0, 2.6], [-10.0, 0.0, 3.3], 2.7, 2.0), 0.9 * k.s));
    o.push(add(k.ell([-10.9, 0.0, 3.1], [1.9, 1.9, 1.7]), 0.5 * k.s));
    if big && !cfg.fdm {
        // warts on the neck, in staggered rows
        for (i, u) in linspace(0.3, 0.95, 6).enumerate() {
            for a in linspace(-75.0, 75.0, 6) {
                let (s, c) = (a + if i % 2 == 0 { 0.0 } else { 15.0 }).to_radians().sin_cos();
                let r = 2.7 - 0.7 * u;
                o.push(add(k.sphere([-5.0 - 5.0 * u, r * s, 2.6 + 0.7 * u + r * c], 0.3), 0.12));
            }
        }
    }
    let left = [[-11.2, 0.9, 4.0], [-12.0, 1.5, 6.8], [-12.6, 2.2, 9.2]];
    let ahead = left.map(|[x, y, z]| [x, -y, z]);
    let aside = [[-11.0, -0.9, 4.0], [-10.9, -2.2, 7.0], [-10.3, -3.6, 8.4], [-9.6, -4.6, 7.8]];
    // stalk, and which way its eye looks
    for (path, look) in [(&left[..], [-1.0, 0.2, 0.1]), (if big { &aside[..] } else { &ahead[..] }, if big { [0.1, -0.7, -0.7] } else { [-1.0, -0.2, 0.1] })] {
        o.push(add(k.vine(path, &[0.62, 0.48, 0.44].map(thin)), 0.25 * k.s));
        let (q, r) = (path[path.len() - 1], thin(0.78).max(0.42 / k.s));
        o.push(add(k.sphere(q, r), 0.05));
        if big {
            let d = V3(look).unit() * r;
            o.push(sub(k.sphere([q[0] + d[0], q[1] + d[1], q[2] + d[2]], cfg.pick(0.27, 0.34)), 0.03));
        }
    }
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([-11.9, 1.1 * s, 3.0], [-13.0, 2.3 * s, 3.1], thin(0.42), thin(0.36)), 0.15 * k.s));
    }
    o.push(add(shell(cfg, k), 0.15 * k.s));
    o
}

/// A toadstool with its foot at p: height of the cap's edge, radius of the cap, and bites out of it (centers, 1 mm in radius).
fn toadstool_ops(cfg: &Cfg, p: V3, h: f64, r: f64, bites: &[V3]) -> Vec<Op> {
    let up = |z: f64| p + v(0.0, 0.0, z);
    let mut o = vec![
        add(Ellipsoid(up(h), v(r, r, 0.75 * r), M3::ID), 0.0),
        sub(Cuboid(up(h - r), v(r + 0.3, r + 0.3, r), 0.05, M3::ID), 0.05),
        // the underside widens toward the edge, so the cap needs little support
        add(Cone(up(h - 0.35 * r), up(h + 0.1), 0.35 * r, 0.6 * r), 0.1),
    ];
    o.extend(bites.iter().map(|&b| sub(Sphere(b, 1.0), 0.04)));
    o.push(add(Cone(up(-0.7), up(h), cfg.r_haft(0.3 * r), cfg.r_haft(0.24 * r)), 0.15));
    o
}

/// The trail behind the snail, down the steps to the end deck: a thin film that runs over each edge.
fn slime(k: &Local) -> Vec<Op> {
    let mut o = vec![add(k.ell([10.2, 0.0, 0.0], [4.0, 2.9, 0.4]), 0.0)];
    for (i, w) in [2.7, 2.5, 2.6].into_iter().enumerate() {
        let (x, z) = (14.4 + 4.4 * i as f64, -1.5 * i as f64);
        o.push(add(k.ell([x + 0.05, 0.0, z - 0.75], [0.4, w - 0.5, 1.0]), 0.2));
        o.push(add(k.ell([x + 2.1, 0.15 * (i as f64 - 1.0), z - 1.5], [2.25, w, 0.4]), 0.2));
    }
    o.push(add(k.ell([27.65, 0.0, -5.25], [0.4, 1.9, 1.0]), 0.2));
    o.push(add(k.ell([29.6, 0.2, -6.0], [2.6, 2.3, 0.4]), 0.2));
    o
}

/// The goblin without its head: it leans against the back of the shell, one foot on the crown, the other sliding off the step
/// below. k on the crown in the middle of the bridge.
fn pusher(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let y0 = -1.2;
    let (hips, chest) = (v(13.3, y0, 4.8), v(11.1, y0, 7.5));
    let d = (chest - hips).unit();
    // the trunk: across, up along the back, out of the back
    let m = M3([v(0.0, 1.0, 0.0), d, v(0.0, 1.0, 0.0).cross(d)]);
    let back = m.0[2];
    let ell = |q: V3, r: [f64; 3]| Ellipsoid(k.at(q), V3(r), m);
    let mut o = vec![
        add(ell(hips, [1.65, 1.35, 1.4]), 0.0),
        add(ell(hips.lerp(chest, 0.5) - back * 0.25, [1.7, 1.5, 1.5]), 0.5),
        add(ell(chest, [2.05, 1.6, 1.45]), 0.5),
        add(Cone(k.p(10.7, y0, 8.4), k.p(9.1, -1.2, 9.4), 1.0, 0.95), 0.3),
    ];
    let mut feet = Vec::new();
    for (s, ankle, ground, lift) in [(1.0, v(12.9, 1.5, 0.95), 0.0, 0.0), (-1.0, v(17.5, -2.0, -0.45), -1.5, 0.35)] {
        let hip = v(13.4, y0 + 0.9 * s, 4.6);
        let (knee, end) = two_bone(hip, ankle, 3.5, 3.5, v(-1.0, 0.25 * s, 0.4));
        o.push(add(Cone(k.at(hip), k.at(knee), 1.05, 0.68), 0.3));
        o.push(add(Cone(k.at(knee), k.at(knee.lerp(end, 0.4)), 0.66, 0.62), 0.12));
        o.push(add(Cone(k.at(knee.lerp(end, 0.4)), k.at(end), 0.62, cfg.r_haft(0.42)), 0.12));
        let (body, det) = goblin::foot_ops(cfg, k.at(end), v(-1.0, 0.0, 0.0), k.c[2] + ground, s, lift, 0.85, knee - end);
        o.extend(body);
        feet.extend(det);
    }
    o.extend(feet);
    for (s, palm) in [(1.0, v(6.95, 0.0, 6.0)), (-1.0, v(6.95, -2.6, 5.8))] {
        // arm, then the flat hand with its fingers spread on the shell
        let shoulder = v(10.8, y0 + 1.95 * s, 7.9);
        let wrist = palm + v(0.55, 0.0, -0.35);
        let (elbow, wrist) = two_bone(shoulder, wrist, 2.35, 2.35, v(0.2, s, -0.7));
        o.push(add(Cone(k.at(shoulder), k.at(elbow), 0.85, 0.56), 0.3));
        o.push(add(Cone(k.at(elbow), k.at(wrist), 0.58, cfg.r_haft(0.42)), 0.12));
        o.push(add(Cone(k.at(wrist), k.at(palm), 0.45, 0.45), 0.1));
        o.push(add(k.ell([palm[0], palm[1], palm[2]], [0.45, 0.8, 0.85]), 0.15));
        let r = cfg.pick(0.3, 0.5);
        for (a, l) in cfg.choose(vec![(-24.0, 1.6), (-8.0, 1.9), (8.0, 1.9), (24.0, 1.6)], vec![(-26.0, 1.6), (0.0, 1.9), (26.0, 1.6)]) {
            let (sn, c) = f64::to_radians(a).sin_cos();
            let at = |t: f64| k.at(palm + v(0.0, 0.5 * a / 24.0 + t * sn, 0.3 + t * c));
            o.push(add(Cone(at(0.0), at(l), r, r), 0.06));
            if !cfg.fdm {
                o.push(add(Sphere(at(0.55 * l), 0.35), 0.05)); // knuckle
            }
        }
        // thumb, toward the other hand
        o.push(add(Cone(k.at(palm + v(0.0, -0.4 * s, 0.0)), k.at(palm + v(0.0, -1.25 * s, 0.6)), r + 0.05, r), 0.08));
    }
    // belt and a ragged loincloth
    let t = cfg.pick(0.6, 1.0);
    let wide = v(0.0, 1.0, 0.0);
    o.push(add(FlatCone::new(k.p(14.4, y0, 5.2), k.p(15.2, y0, 2.5), 1.15, 0.9, t, wide), 0.12));
    o.push(add(FlatCone::new(k.p(12.2, y0, 4.6), k.p(12.0, y0, 2.2), 1.0, 0.8, t, wide), 0.12));
    if !cfg.fdm {
        for (y, z) in [(-0.45, 3.3), (0.35, 2.9)] {
            o.push(sub(Cone(k.p(15.3, y0 + y, 1.4), k.p(15.05, y0 + 0.8 * y, z), 0.24, 0.1), 0.03));
        }
    }
    o.push(add(Ring(k.at(hips.lerp(chest, 0.22)), d, 1.55, cfg.pick(0.34, 0.5)), 0.05));
    // pack with flap and buckle, a rolled blanket on top
    let pack = chest + back * 2.35 - d * 0.1;
    let on = |x: f64, u: f64, out: f64| k.at(pack + wide * x + d * u + back * out);
    o.push(add(Cuboid(on(0.0, 0.0, 0.0), v(1.7, 1.6, 1.05), 0.45, m), 0.06));
    o.push(add(Cuboid(on(0.0, 0.75, 0.25), v(1.85, 1.0, 1.05), 0.35, m), 0.03));
    o.push(add(Cuboid(on(0.0, -0.3, 1.2), v(0.4, 0.45, 0.35), 0.1, m), 0.03));
    o.push(add(Cone(on(-2.0, 2.15, 0.1), on(2.0, 2.15, 0.1), 0.85, 0.85), 0.05));
    for x in [-1.1, 1.1] {
        o.push(add(Ring(on(x, 2.15, 0.1), wide, 0.85, cfg.pick(0.2, 0.32)), 0.03));
        // shoulder strap
        let strap = [[12.6, y0 + x, 9.0], [11.2, y0 + x, 8.9], [10.1, y0 + x, 8.2], [9.75, y0 + x, 7.3]];
        o.push(add(k.vine(&strap, &[cfg.pick(0.32, 0.5)]), 0.04));
    }
    o
}
