//! Haunted Gothic Town (#141), batch 7: Hanging Tree (#160), 1x1, solid scenery 75 mm high. A dead tree, twisted as if it had
//! been wrung, with a face in the hollow of its trunk. An iron cage with its last guest hangs from the longest limb over a
//! small grave between the roots, out of which a hand reaches; crows wait.
//!
//! Units mm, Z up, front = -Y. One piece.
use crate::geom::{M3, V3, interp, rot, v};
use crate::kits::gothic::{ZG, grave};
use crate::kits::gothic_outskirts::{cage, dead_hand, earth, leaves};
use crate::kits::underdark::filled;
use crate::kits::village::{G, chain, field, solid, torus, union};
use crate::kits::village_props::crow;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Op, add, sub};
use crate::{Built, Cfg, Manifold, Result};

const H: f64 = G / 2.0;
/// Middle line of the trunk from the ground to the fork: height, x, y, radius.
const TRUNK: [[f64; 4]; 6] =
    [[1.0, 4.2, 3.4, 4.7], [6.0, 3.8, 3.2, 3.7], [14.0, 3.4, 2.8, 3.4], [23.0, 4.4, 2.0, 3.5], [32.0, 3.8, 1.4, 2.9], [41.0, 2.8, 1.2, 2.6]];
/// Hook on the long limb, from which the cage hangs; radius and height of the cage.
const HOOK: [f64; 3] = [-7.6, -4.4, 47.4];
const CAGE: [f64; 2] = [3.4, 11.5];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(160);
    let rng = &mut rng;
    let ground = earth(cfg, H, H, 1600, |x, y, z| {
        // the grave: a low mound, sunk in the middle
        let q = ((x + 6.8) / 3.4).powi(2) + ((y + 6.6) / 5.2).powi(2);
        z + 1.5 * (1.0 - q).max(0.0).sqrt() - 0.5 * (1.0 - 4.0 * q).max(0.0)
    });
    let k = cfg.pick(1.0, 1.25);
    let parts = [
        ground,
        tree(cfg),
        hanging(cfg),
        grave(cfg, 2, 8.4).rotate(4.0, 5.0, 6.0).translate(-6.8, -1.0, ZG),
        dead_hand(cfg).rotate(0.0, 0.0, -20.0).translate(-6.4, -7.6, ZG + 0.6),
        // on the gravestone, on the limb over the cage, on the highest fork
        crow(cfg, -6.1, -1.6, ZG + 8.0, 250.0),
        crow(cfg, -2.2, -2.0, 48.6, 215.0),
        crow(cfg, 6.6, 3.7, 50.2 + 0.4 * k, 330.0),
        leaves(cfg, 6, [H, H, ZG], rng, |x, y| (x - 4.0).hypot(y - 3.4) > 7.5 && (x > 0.0 || y > 3.0)),
    ];
    filled(vec![("tree", union(&parts))])
}

/// Middle of the trunk at the height z.
fn axis(z: f64) -> V3 {
    let col = |i: usize| TRUNK.map(|t| t[i]);
    v(interp(z, &col(0), &col(1)), interp(z, &col(0), &col(2)), z)
}

fn tree(cfg: &Cfg) -> Manifold {
    let tip = cfg.pick(0.55, 0.75);
    let mut ops: Vec<Op> = TRUNK
        .windows(2)
        .map(|w| add(Cone(v(w[0][1], w[0][2], w[0][0]), v(w[1][1], w[1][2], w[1][0]), w[0][3], w[1][3]), 0.6))
        .collect();
    // roots that grip the ground
    for &[a, reach, z] in &[[-100.0, 8.6, 2.6], [-55.0, 8.0, 2.0], [-10.0, 7.0, 2.8], [50.0, 7.6, 2.2], [105.0, 7.6, 2.6], [160.0, 9.2, 2.4], [205.0, 7.0, 2.0]] {
        let (s, c) = f64::to_radians(a).sin_cos();
        let p = |f: f64, z: f64| {
            let q = TRUNK[0];
            v((q[1] + c * f).clamp(1.2 - H, H - 1.2), (q[2] + s * f).clamp(1.2 - H, H - 1.2), z)
        };
        ops.push(add(Cone(p(2.0, 5.4), p(reach * 0.6, z), 1.7, 1.15), 0.9));
        ops.push(add(Cone(p(reach * 0.6, z), p(reach, 1.2), 1.15, 0.7), 0.4));
    }
    let mut limb = |pts: &[[f64; 3]], rs: &[f64]| {
        for i in 1..pts.len() {
            ops.push(add(Cone(V3(pts[i - 1]), V3(pts[i]), rs[i - 1].max(tip), rs[i].max(tip)), 0.35));
        }
    };
    // the long limb, the right one, the crown
    limb(&[[2.9, 1.2, 38.0], [-0.8, -1.0, 45.4], [-4.6, -3.0, 48.6], [-7.6, -4.4, 48.2], [-9.8, -5.0, 49.6], [-10.8, -4.6, 53.4]], &[2.3, 1.8, 1.5, 1.25, 0.8, 0.5]);
    limb(&[[2.8, 1.2, 40.0], [5.4, 2.8, 47.0], [8.6, 4.6, 51.4], [9.4, 7.6, 56.6], [10.8, 8.6, 62.0]], &[2.2, 1.6, 1.2, 0.85, 0.5]);
    limb(&[[2.8, 1.2, 40.0], [1.0, 1.0, 50.0], [3.0, 3.0, 58.0], [1.0, 1.4, 65.0], [3.2, 2.8, 70.4], [2.6, 1.6, 75.0]], &[2.4, 1.9, 1.4, 1.05, 0.75, 0.5]);
    // broken stump at the back
    limb(&[[4.0, 2.0, 30.0], [6.0, 6.0, 34.0], [6.6, 8.2, 37.4]], &[1.8, 1.4, 1.2]);
    let (a, b) = (0.75, 0.5);
    for pts in [
        [[-4.6, -3.0, 48.6], [-5.4, -0.4, 53.0], [-8.2, 0.8, 57.0]],
        [[-5.2, -1.0, 52.0], [-3.4, 0.2, 56.0], [-4.4, -1.2, 60.0]],
        [[-0.8, -1.0, 45.4], [-1.6, -5.0, 50.4], [0.6, -7.4, 55.0]],
        [[-1.4, -4.2, 49.4], [-4.0, -7.0, 53.6], [-3.4, -9.4, 57.4]],
        [[8.6, 4.6, 51.4], [10.8, 1.4, 54.6], [10.0, -1.4, 59.2]],
        [[9.4, 7.6, 56.6], [6.6, 9.8, 60.4], [6.8, 10.6, 65.0]],
        [[5.4, 2.8, 47.0], [4.6, 7.2, 51.8], [1.8, 9.6, 56.6]],
        [[1.0, 1.0, 50.0], [-3.0, 3.6, 55.0], [-6.2, 4.6, 60.6]],
        [[-3.0, 3.6, 55.0], [-2.8, 7.2, 59.0], [-5.0, 9.4, 63.0]],
        [[3.0, 3.0, 58.0], [6.0, 1.0, 62.6], [7.6, 2.4, 67.6]],
        [[6.0, 1.0, 62.6], [6.4, -2.6, 65.6], [4.8, -4.4, 69.6]],
        [[1.0, 1.4, 65.0], [-2.4, 0.4, 68.4], [-4.0, 2.0, 72.4]],
    ] {
        limb(&pts, &[1.0, a, b]);
    }
    // the face: brow, nose and cheeks stand out, eyes slant, the mouth gapes
    let c = axis(23.0);
    let front = |x: f64, d: f64, z: f64| v(c[0] + x, c[1] - 3.4 - d, z);
    for s in [-1.0, 1.0] {
        ops.push(add(Cone(front(s * 0.5, 0.2, 27.0), front(s * 2.5, -0.9, 28.8), 0.75, 0.6), 0.4));
        ops.push(add(Ellipsoid(front(s * 2.0, -0.7, 22.6), v(0.9, 0.9, 1.4), M3::ID), 0.5));
        ops.push(sub(Ellipsoid(front(s * 1.45, 0.0, 26.0), v(1.05, 1.9, 0.75), rot(0.0, -s * 28.0, 0.0)), 0.15));
    }
    ops.push(add(Cone(front(0.0, 0.1, 26.6), front(0.2, 0.7, 23.6), 0.55, 0.8), 0.35));
    ops.push(sub(Ellipsoid(front(0.1, -0.1, 19.6), v(1.5, 2.2, 2.7), rot(0.0, 6.0, 0.0)), 0.2));
    let mut f = field(cfg, &ops, 0.32, 1.0);
    // bark wrung round the trunk; it dies away in the limbs
    f.map(|p, d| {
        let q = p - axis(p[2].min(41.0));
        let deep = 0.42 * ((46.0 - p[2]) / 10.0).clamp(0.0, 1.0);
        let turn = 7.0 * q[1].atan2(q[0]) + 0.24 * p[2];
        // not inside the features of the face
        let face = (1.0 - ((p[0] - 4.2) / 3.0).powi(2) - ((p[2] - 23.0) / 6.5).powi(2)).clamp(0.0, 1.0) * if q[1] < 0.0 { 1.0 } else { 0.0 };
        d + deep * (1.0 - face) * (1.0 - (0.5 * turn).sin().abs()).powi(2)
    });
    f.floor(1.0);
    solid(f)
}

/// Chain and cage.
fn hanging(cfg: &Cfg) -> Manifold {
    let [x, y, z] = HOOK;
    let [r, h] = CAGE;
    let low = 25.0;
    let ring = |z: f64, a: f64| torus(1.0, cfg.pick(0.45, 0.6), 8, 20).rotate(90.0, 0.0, a).translate(x, y, z);
    // links on a core, so that nothing hangs by a single wire
    let (top, first) = (z + 0.4, low + h + 4.6);
    let n = ((top - first) / 1.7).ceil() as usize;
    let links: Vec<Manifold> = (0..=n).map(|k| ring(first + (top - first) * k as f64 / n as f64, 90.0 * (k % 2) as f64)).collect();
    union(&[
        cage(cfg, r, h).rotate(0.0, 0.0, -25.0).translate(x, y, low),
        chain(&[v(x, y, first), v(x, y, top)], &[cfg.pick(0.5, 0.65)], 12),
        union(&links),
    ])
}
