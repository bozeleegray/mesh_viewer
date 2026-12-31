//! Drowned Colossus (#1579), 2x2. Pieces: colossus, crown.
//!
//! The head of a sunken statue stands in the sand up to its lower lip, and someone lives behind its open mouth. The upturned hand beside
//! it is a perch. Coral grows on its right side, an eel in the eye there. The head comes apart under the nose: the crown lifts off the
//! room.
use crate::geom::{linspace, v, M3, UP, V3};
use crate::kits::coast::stone;
use crate::kits::fey::Round;
use crate::kits::forest::{lancet, lancet_prism};
use crate::kits::reef_growth::*;
use crate::kits::underdark::{ball, filled, lathe, polar, rock, table, urn};
use crate::kits::village::{at, bx, chain, cyl, diff, hull, sphere, torus, union};
use crate::kits::village_dome::seat_plug;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Sphere};
use crate::{Built, Cfg, Manifold, Result};

const LIM: f64 = 25.2;
/// Axis of the head.
const C: [f64; 2] = [-4.5, 5.5];
/// Floor of the room, and the joint under the nose.
const FZ: f64 = 3.0;
const ZS: f64 = 41.0;
/// Radius of the room.
const ROOM: f64 = 13.2;
/// Mouth: width and height.
const DOOR: [f64; 2] = [14.0, 33.5];
/// Middle, radius and half the height of the skull.
const SKULL: [f64; 3] = [50.0, 18.6, 24.0];
/// Middle of the hand, and the height of its palm.
const HAND: [f64; 2] = [12.5, -14.5];
const PALM: f64 = GROUND + 14.6;

/// Jaw and cheeks, up to the joint.
fn jaw() -> Round {
    Round { x: C[0], y: C[1], prof: vec![[1.0, 16.0], [36.0, 17.6], [ZS + 2.0, 17.6]] }
}

fn skull() -> Round {
    let [z, r, h] = SKULL;
    Round { x: C[0], y: C[1], prof: linspace(-0.6, 0.995, 40).map(|t: f64| [z + h * t, r * (1.0 - t * t).sqrt()]).collect() }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1579);
    let rng = &mut rng;
    let statue = union(&[head(cfg), hair(cfg), beard(cfg), overgrown(cfg, rng)]);
    let statue = diff(&statue, &damage(cfg));
    let everywhere = |z0: f64, z1: f64| bx(-LIM, LIM, -LIM, LIM, z0, z1);

    // the lower half with the room
    let jaw = jaw();
    let mut grown = vec![&statue ^ &everywhere(0.0, ZS)];
    let mut cuts = vec![cyl(C[0], C[1], FZ, ROOM, 60.0, cfg.seg(96)), lancet_prism(DOOR[0], DOOR[1], FZ, C[1] - 32.0, C[1] - 6.0).translate(C[0], 0.0, 0.0)];
    for a in [-100.0, 100.0, 176.0] {
        let [ring, hole] = porthole(cfg, &jaw, a, 23.0, 3.3);
        grown.push(ring);
        cuts.push(hole);
    }
    // sand that has drifted against the head
    grown.push(lathe(cfg, &[[0.0, 0.8], [22.0, 0.8], [22.0, 1.8], [19.6, 3.0], [17.4, 4.2], [0.0, 4.2]], C[0], C[1], 0.0, 72));
    cuts.extend(blocks(cfg));
    let shell = diff(&union(&grown), &cuts);
    let fit = &union(&furniture(cfg, rng)) ^ &cyl(C[0], C[1], FZ - 0.5, ROOM + 1.0, ZS - FZ - 4.0, cfg.seg(96));
    let mut all = vec![seabed(cfg, [LIM, LIM], &[[C[0], C[1], 21.0], [C[0], -18.0, 6.0], [HAND[0], HAND[1], 5.6]], 1579), shell, fit, mouth(cfg), hand(cfg)];
    all.extend(garden(cfg, rng));
    let colossus = &union(&all) ^ &everywhere(0.0, 70.0);

    let [plug, hollow] = seat_plug(cfg, C[0], C[1], ZS, ROOM, 3.0);
    let crown = diff(&union(&[&statue ^ &everywhere(ZS, 120.0), plug]), &[hollow]);
    filled(vec![("colossus", colossus), ("crown", crown)])
}

/// A point of the head at an angle and a height, `off` in front of its surface.
fn face(a: f64, z: f64, off: f64) -> V3 {
    let (p, n) = if z < ZS { jaw().on(a, z) } else { skull().on(a, z) };
    p + n * off
}

/// Skull, jaw, cheekbones, brow, nose, and the eyes: one is carved, the other one an empty socket.
fn head(cfg: &Cfg) -> Manifold {
    let [zc, r, h] = SKULL;
    let c = |x: f64, y: f64, z: f64| v(C[0] + x, C[1] + y, z);
    let mut o = vec![add(Ellipsoid(c(0.0, 0.0, zc), v(r, r, h), M3::ID), 0.0), add(Cone(c(0.0, 0.0, 0.0), c(0.0, 0.0, 36.0), 16.0, 17.6), 2.0)];
    for s in [-1.0, 1.0] {
        o.push(add(Ellipsoid(face(34.0 * s, 45.5, -2.4), v(4.6, 4.2, 3.6), M3::ID), 2.5));
        // brow
        o.push(add(Cone(face(5.0 * s, 56.0, 0.1), face(20.0 * s, 58.4, 0.3), 1.9, 2.0), 1.4));
        o.push(add(Cone(face(20.0 * s, 58.4, 0.3), face(38.0 * s, 55.6, -0.2), 2.0, 1.5), 1.2));
    }
    // nose
    o.push(add(Cone(c(0.0, -17.6, 57.0), c(0.0, -21.2, 46.4), 2.1, 3.0), 1.4));
    for s in [-1.0, 1.0] {
        o.push(add(Sphere(c(2.6 * s, -19.4, 45.4), 2.1), 0.8));
        o.push(sub(Sphere(c(1.5 * s, -21.4, 43.4), 0.8), 0.3));
    }
    // sockets
    o.push(sub(Ellipsoid(face(21.0, 51.4, 0.6), v(4.6, 4.0, 2.7), M3::ID), 0.6));
    o.push(sub(Ellipsoid(face(-21.0, 51.4, -0.4), v(4.6, 5.0, 3.2), M3::ID), 0.6));
    o.push(add(Sphere(face(21.0, 51.4, -3.6), 3.6), 0.1));
    let mut out = vec![rock(cfg, &o, 0.32)];
    // lids round the carved eye, its iris
    let ring = |a0: f64, a1: f64, up: f64| linspace(a0, a1, 9).map(|a: f64| face(21.0 + 14.0 * a.to_radians().cos(), 51.4 + up * a.to_radians().sin(), 0.1)).collect::<Vec<_>>();
    out.push(chain(&ring(0.0, 180.0, 2.9), &[cfg.pick(0.85, 0.95)], cfg.seg(12)));
    out.push(chain(&ring(180.0, 360.0, 2.6), &[cfg.pick(0.7, 0.8)], cfg.seg(12)));
    let (_, n) = skull().on(21.0, 51.4);
    out.push(crate::kits::village::place(&torus(1.35, cfg.pick(0.4, 0.5), 10, 28), facing(n), face(21.0, 51.4, -0.35)));
    // the eel that lives in the other one looks out
    let (_, n) = skull().on(-21.0, 51.4);
    let e = |d: f64, x: f64, z: f64| face(-21.0, 51.4, 0.0) + n * d + v(x, 0.0, z);
    out.push(eel(cfg, &[e(-7.0, 0.0, 0.0), e(-3.0, 0.6, -0.8), e(0.6, 0.6, -0.6), e(3.4, -0.4, 0.8), e(5.8, -1.4, 0.4)], 1.4));
    // ears
    for s in [-1.0, 1.0] {
        let line = [[84.0, 45.0], [88.0, 44.0], [94.0, 46.4], [99.0, 50.6], [98.0, 54.4], [91.0, 56.0], [84.0, 53.6], [84.0, 49.6]].map(|[a, z]| face(s * a, z, 0.4));
        out.push(chain(&line, &[1.3, 1.4, 1.4, 1.4, 1.4, 1.4, 1.2, 1.0], cfg.seg(14)));
    }
    union(&out)
}

/// Locks that run back from the forehead and down to the neck, under a diadem with broken rays.
fn hair(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let mut out = vec![at(&sphere(3.4, cfg.seg(24)).scale(1.0, 1.0, 0.6), v(C[0], C[1], 73.4))];
    let n = 26;
    for k in 0..n {
        let a = -180.0 + 360.0 * (f64::from(k) + 0.5) / f64::from(n);
        // short above the forehead, long behind the ears
        let low = if a.abs() < 60.0 { 61.4 } else if a.abs() < 104.0 { 58.0 } else { 42.0 };
        let m = ((73.0 - low) / 1.9) as usize;
        let turn = if a > 0.0 { 1.0 } else { -1.0 };
        let line: Vec<V3> = linspace(73.0, low, m + 1)
            .map(|z| {
                let q = (73.0 - z) / 6.4;
                face(a + turn * 4.6 * (q * 2.4).sin(), z.max(ZS), 0.25)
            })
            .collect();
        out.push(chain(&line, &[1.0, 1.35, 1.6, 1.8], s));
        // the end curls
        let end = face(a + turn * 3.0, low + 0.6, 0.8);
        out.push(at(&sphere(1.9, s), end));
    }
    let z = 65.6;
    let band: Vec<V3> = linspace(0.0, 360.0, 61).map(|a| face(a, z, 1.1)).collect();
    out.push(chain(&band, &[1.55], s));
    for (a, l) in [(-72.0, 3.2), (-48.0, 8.4), (-24.0, 9.4), (0.0, 10.0), (24.0, 4.4), (48.0, 8.6), (72.0, 7.6)] {
        let (_, n) = skull().on(a, z);
        let p = face(a, z, 1.2);
        let d = (n.with_z(0.0).unit() * 0.5 + UP).unit();
        let tip = if l < 5.0 { 1.15 } else { cfg.pick(0.6, 0.75) };
        out.push(chain(&[p, p + d * l], &[1.5, tip], s));
        out.push(at(&sphere(1.1, s), face(a + 12.0, z, 2.5)));
    }
    union(&out)
}

/// Moustache and beard: locks on both sides of the mouth that run into the sand.
fn beard(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let mut out = Vec::new();
    for q in [-1.0, 1.0] {
        let line = [[2.0, 39.2], [9.0, 38.8], [17.0, 36.6], [25.0, 33.2], [33.0, 31.4], [40.0, 32.6], [42.0, 35.4], [38.0, 36.4]].map(|[a, z]| face(q * a, z, 0.4));
        out.push(chain(&line, &[1.2, 1.5, 1.8, 1.9, 1.7, 1.5, 1.3, 1.1], s));
        for (k, a) in [34.5, 44.0, 53.5, 63.0, 72.5].into_iter().enumerate() {
            let top = 29.5 + 1.2 * k as f64;
            let line: Vec<V3> = linspace(top, 1.4, 16).map(|z| face(q * (a + 3.2 * (0.42 * z + 1.3 * k as f64).sin()), z, 0.3)).collect();
            out.push(chain(&line, &[1.3, 1.7, 1.9], s));
        }
    }
    union(&out)
}

/// Cracks, a piece knocked out of the crown behind, a chip in the brow.
fn damage(cfg: &Cfg) -> Vec<Manifold> {
    let r = cfg.pick(0.5, 0.62);
    let crack = |pts: &[[f64; 2]]| {
        let line: Vec<V3> = pts.windows(2).flat_map(|w| (0..4).map(move |i| f64::from(i) / 4.0).map(move |t| [w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t])).map(|[a, z]| face(a, z, -0.5)).collect();
        // wide enough to go through the locks as well
        union(&[chain(&line, &[1.3 * r, r], 10), chain(&line.iter().map(|p| *p + (*p - v(C[0], C[1], p[2])).with_z(0.0).unit() * 1.4).collect::<Vec<_>>(), &[1.3 * r, r], 10)])
    };
    let mut out = vec![
        crack(&[[12.0, 71.0], [18.0, 66.0], [10.0, 62.0], [15.0, 58.6], [33.0, 55.0], [40.0, 50.0], [36.0, 46.0], [46.0, 42.4]]),
        crack(&[[33.0, 55.0], [48.0, 57.0], [56.0, 61.0]]),
        crack(&[[46.0, 40.4], [50.0, 36.0], [44.0, 32.6]]),
        crack(&[[140.0, 58.0], [150.0, 52.0], [142.0, 47.0], [152.0, 42.4]]),
    ];
    let p = face(132.0, 64.5, 2.4);
    out.push(at(&bx(-5.0, 5.0, -4.2, 4.2, -4.4, 4.4).rotate(24.0, 32.0, 18.0), p));
    out.push(at(&bx(-3.4, 3.4, -3.0, 3.0, -3.0, 3.0).rotate(-20.0, 15.0, 50.0), p + v(-3.6, 3.2, -3.4)));
    out
}

/// Joints of the masonry in the wall of the room, and flags in its floor.
fn blocks(cfg: &Cfg) -> Vec<Manifold> {
    let r = cfg.pick(0.32, 0.45);
    let c = v(C[0], C[1], 0.0);
    let mut out = Vec::new();
    for i in 0..6 {
        let z = FZ + 5.0 + 5.4 * f64::from(i);
        out.push(at(&torus(ROOM + 0.1, r, 8, cfg.seg(96)), c + UP * z));
        for k in 0..9 {
            let [x, y] = polar(C[0], C[1], ROOM + 0.1, 40.0 * (f64::from(k) + 0.5 * f64::from(i % 2)));
            out.push(cyl(x, y, z - if i == 0 { 5.0 } else { 5.4 }, r, if i == 0 { 5.0 } else { 5.4 }, 8));
        }
    }
    for q in [4.6, 9.2] {
        out.push(at(&torus(q, r, 8, cfg.seg(64)), c + UP * (FZ + 0.1)));
    }
    for (q0, q1, n) in [(4.6, 9.2, 7), (9.2, ROOM, 11)] {
        for k in 0..n {
            let p = |q: f64| {
                let [x, y] = polar(C[0], C[1], q, 360.0 * f64::from(k) / f64::from(n));
                v(x, y, FZ + 0.1)
            };
            out.push(chain(&[p(q0), p(q1)], &[r], 8));
        }
    }
    out
}

/// Lips, the teeth of the upper jaw, and the tongue as the doorstep.
fn mouth(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(16);
    let r = |z: f64| jaw().r(z);
    let on = |u: f64, z: f64, off: f64| face((u / r(z)).asin().to_degrees(), z, off);
    let mut lip: Vec<V3> = lancet(DOOR[0] + 2.6, DOOR[1] + 1.4, FZ, 9)[1..].iter().map(|p| on(p[0], p[1], 0.2)).collect();
    lip.push(on(-0.5 * DOOR[0] - 1.3, FZ - 1.0, 0.2));
    lip.insert(0, on(0.5 * DOOR[0] + 1.3, FZ - 1.0, 0.2));
    let mut out = vec![chain(&lip, &[1.5], s)];
    for p in lancet(DOOR[0], DOOR[1], FZ, 12).iter().filter(|p| p[1] > 22.0 && p[1] < FZ + DOOR[1] - 0.8) {
        let q = on(p[0] + 0.5 * p[0].signum(), p[1], -2.0);
        out.push(ball(cfg, q[0], q[1], q[2], 1.15, [0.8, 1.0, 1.1], 14));
    }
    let x = C[0];
    let tongue = hull(&[ball(cfg, x, -10.4, 1.9, 4.6, [1.0, 0.8, 0.3], 32), ball(cfg, x, -17.4, 1.5, 4.2, [1.0, 1.1, 0.34], 32)]);
    let groove = chain(&[v(x, -9.0, 3.6), v(x, -15.0, 3.55), v(x, -19.6, 3.0)], &[cfg.pick(0.4, 0.5)], 10);
    out.push(&tongue - &groove);
    &union(&out) ^ &bx(-LIM, LIM, -LIM, LIM, 0.8, ZS)
}

/// The upturned hand: a level palm 13 mm across between the fingers; one of them has broken off.
fn hand(cfg: &Cfg) -> Manifold {
    let [x, y] = HAND;
    let s = cfg.seg(24);
    let h = PALM - GROUND;
    let palm = lathe(cfg, &[[0.0, -1.0], [5.2, -1.0], [4.4, 2.6], [4.0, h - 6.6], [8.0, h - 2.4], [8.4, h - 1.2], [7.8, h - 0.2], [6.8, h], [0.0, h]], x, y, GROUND, 48);
    let p = |a: f64, q: f64, z: f64| {
        let [a, b] = polar(x, y, q, a);
        v(a, b, PALM + z)
    };
    let mut out = vec![at(&torus(4.2, 0.9, 14, cfg.seg(48)), v(x, y, GROUND + 5.0))];
    for (i, a) in [50.0, 85.0, 120.0].into_iter().enumerate() {
        let l = [0.92, 1.0, 0.95][i];
        let line = [[6.4, -1.6], [9.2, 1.4], [10.2, 6.0], [9.4, 10.4], [7.6, 12.8]].map(|[q, z]| p(a, q, if z > 0.0 { l * z } else { z }));
        out.push(chain(&line, &[2.1, 2.05, 1.9, 1.75, 1.45], s));
        // nail
        let t = line[4];
        let back = (line[3] - v(x, y, line[3][2])).with_z(0.0).unit();
        out.push(at(&sphere(1.0, 16).scale(0.9, 0.9, 1.1), t + back * 0.7 + UP * 0.3));
    }
    let stump = chain(&[p(155.0, 6.4, -1.6), p(155.0, 9.0, 1.4), p(155.0, 9.7, 4.6)], &[2.1, 2.0, 1.9], s);
    let break_ = at(&bx(-5.0, 5.0, -5.0, 5.0, 0.0, 6.0).rotate(22.0, -14.0, 0.0), p(155.0, 9.6, 3.6));
    out.push(&stump - &break_);
    out.push(chain(&[p(-45.0, 5.8, -2.6), p(-45.0, 8.6, 0.4), p(-45.0, 9.4, 4.6), p(-45.0, 8.4, 8.0)], &[2.2, 2.1, 1.9, 1.5], s));
    // lines of the palm, a crack in the wrist
    let g = cfg.pick(0.35, 0.45);
    let cuts = [
        chain(&[p(-20.0, 6.0, 0.05), p(40.0, 2.0, 0.05), p(140.0, 5.6, 0.05)], &[g], 8),
        chain(&[p(-70.0, 5.6, 0.05), p(-120.0, 2.4, 0.05), p(170.0, 5.8, 0.05)], &[g], 8),
        chain(&[v(x - 1.0, y - 4.5, 5.0), v(x + 0.6, y - 4.3, 7.4), v(x - 0.8, y - 4.4, 9.4), v(x + 0.4, y - 5.4, 11.6)], &[g], 8),
    ];
    union(&[diff(&palm, &cuts), union(&out)])
}

/// Coral, barnacles and weed on its right side and up into the hair.
fn overgrown(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let jaw = jaw();
    let skull = skull();
    let on = |a: f64, z: f64| jaw.on(a, z);
    let high = |a: f64, z: f64| skull.on(a, z);
    let du = (1.0 / 17.0f64).to_degrees();
    let mut out = Vec::new();
    for (a, z) in [(-82.0, 33.0), (-122.0, 38.0), (-144.0, 32.0)] {
        out.push(climbing(cfg, &on, a, [1.4, z], du, cfg.pick(1.25, 1.4), rng));
    }
    for (a, z, n) in [(-58.0, 35.6, 7), (-76.0, 37.0, 6), (-128.0, 10.0, 7), (-110.0, 34.6, 6), (150.0, 9.0, 5)] {
        out.push(barnacles(cfg, &on, a, z, du, n, rng));
    }
    for (a, z, n) in [(-40.0, 45.6, 7), (-54.0, 50.0, 7), (-66.0, 47.0, 6), (-76.0, 60.0, 6), (-60.0, 56.4, 5)] {
        out.push(barnacles(cfg, &high, a, z, du, n, rng));
    }
    // corals that stand on the diadem and in the hair
    for (a, z, l) in [(-92.0, 63.0, 8.0), (-122.0, 60.0, 9.0), (-150.0, 66.0, 8.0)] {
        let (p, n) = high(a, z);
        out.push(branch_coral(cfg, p - n * 0.4, (n * 0.5 + UP).unit(), l, cfg.pick(1.25, 1.4), rng));
    }
    let (p, n) = high(-112.0, 50.0);
    out.push(starfish(cfg, p + n * 1.5, n, 2.8, 10.0));
    let (p, n) = on(-112.0, 13.0);
    out.push(starfish(cfg, p + n * 0.3, n, 2.4, 40.0));
    union(&out)
}

/// Bed of sponge, table, shelves with urns, a clam and a lamp.
fn furniture(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let [x, y] = C;
    let mut out = vec![
        ball(cfg, x - 6.6, y + 5.4, FZ + 1.0, 5.6, [1.0, 0.86, 0.42], 36),
        ball(cfg, x - 9.6, y + 6.6, FZ + 3.2, 2.1, [0.8, 1.3, 0.7], 20),
        table(cfg, x + 7.6, y + 3.6, FZ, 3.4, 7.2),
        sponge(cfg, x + 3.0, y + 5.6, FZ, 1.8, 4.6),
        clam_chest(cfg, x + 7.4, y - 5.4, FZ, 2.7, 60.0),
    ];
    for a in [140.0, 212.0] {
        let [px, py] = polar(x, y, ROOM + 0.2, a);
        out.push(perch(cfg, v(px, py, 18.0), 3.9));
        let [px, py] = polar(x, y, ROOM - 1.6, a);
        out.push(urn(cfg, px, py, 18.0, 1.3, 3.8));
    }
    let [px, py] = polar(x, y, ROOM - 0.1, -62.0);
    out.push(pearl_lamp(cfg, v(px, py, 17.0), v(x - px, y - py, 0.0)));
    out.push(sponges(cfg, x - 9.4, y - 3.6, FZ, 1.4, 6.4, 3, rng));
    out
}

/// What fell off the statue, and what grows in the sand.
fn garden(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let g = GROUND;
    let mut out = vec![
        branch_coral(cfg, v(-21.6, -13.4, g - 0.2), UP, 15.0, 1.6, rng),
        fan_coral(cfg, v(-21.0, 21.6, g), v(1.0, 1.0, 0.0), 7.6, 12.0, rng),
        sponges(cfg, -16.6, -20.4, g, 1.6, 7.6, 4, rng),
        anemone(cfg, -21.8, -21.0, g, 2.2, rng),
        brain_ball(cfg, v(-22.0, -7.2, g + 0.4), 2.2, 8),
        branch_coral(cfg, v(20.8, 21.0, g - 0.2), UP, 9.0, 1.4, rng),
        anemone(cfg, 22.2, 14.8, g, 1.9, rng),
        starfish(cfg, v(1.6, -22.6, g + 0.2), UP, 1.9, 15.0),
        scallop(cfg, v(-10.8, -22.8, g), UP, 1.4, -20.0),
    ];
    // the lost finger, and the splinter of the crown
    out.push(chain(&[v(18.0, 3.6, g + 0.8), v(20.6, 7.6, g + 1.2), v(20.8, 10.6, g + 0.9)], &[1.9, 1.75, 1.45], cfg.seg(20)));
    for [x, y, a, b, h] in [[16.6, 19.6, 2.6, 2.0, 2.6], [21.8, 0.6, 2.0, 1.6, 1.8], [13.8, 22.8, 1.5, 1.2, 1.4]] {
        out.push(stone(cfg, x, y, g + 0.3, a, b, h, rng, None));
    }
    for [x, y] in [[22.8, -4.4], [-6.0, -23.2], [22.6, 18.4], [4.6, 23.2], [-23.0, 15.0]] {
        out.push(sea_grass(cfg, x, y, g, rng.uniform(4.5, 7.0), 6, rng));
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }
}
