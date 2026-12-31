//! Gummy Bear, Large, 50 mm base: a bear of cherry gelatin that sits as it came out of the mold, with a meal that will not
//! stay down. The knight it swallowed is cutting his way out: his face and hands push its belly out from inside and his
//! sword has come through its back. It tries to press him back in; in its other paw a gingerbread man, one leg gone, waits
//! for his turn. An older meal, a skull and an arm, lies deeper in its back.
//!
//! Base: frosting, a puddle of melted gelatin, the knight's helm, the gingerbread leg, a wall of sugar cubes, sprinkles.
//! Stand-in stat block: Brown Bear.
use crate::bases::{base_dims, one_body, textured_base, Style};
use crate::geom::{interp, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::candy::{self, frosting, gumdrop, mint, sprinkles, sugar};
use crate::kits::common::Blade;
use crate::kits::foliage::scatter;
use crate::kits::fur::{weight, Cap, Coat, LockFur};
use crate::kits::gingerbread::{self, strokes, Cookie};
use crate::kits::limbs::limb;
use crate::kits::parts::{small_skull, tapered};
use crate::kits::place::Local;
use crate::kits::prims::Stretched;
use crate::kits::props;
use crate::noise::{bubbles, Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Field, Func, Op, Ring, Sphere};
use crate::{Built, Cfg, Result};

const DIAM: f64 = 50.0;
const H: f64 = 3.2; // height of the base
const SEED: u64 = 2135;
const SIDES: [f64; 2] = [-1.0, 1.0];

/// A point with z above the base top.
const fn above(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

fn egg(c: V3, r: [f64; 3], m: M3) -> Ellipsoid {
    Ellipsoid(c, V3(r), m)
}

/// Axes of a face, hand or paw: -y along `front`, z near `up`.
fn facing(front: V3, up: V3) -> M3 {
    let y = -front.unit();
    let z = up.perp(y).unit();
    M3([y.cross(z), y, z])
}

/// The bear's head: -y forward, z up.
fn head() -> Local {
    Local::new(above(0.5, -2.2, 27.6), rot(5.0, 7.0, 5.0), 1.0)
}

/// Shoulder, elbow and paw: the right arm holds up the gingerbread man, the left one presses on the belly.
const RIGHT: [V3; 3] = [above(-5.6, 1.4, 20.4), above(-12.2, -0.4, 17.4), above(-15.2, -5.6, 21.6)];
const LEFT: [V3; 3] = [above(5.6, 1.4, 20.4), above(12.8, -1.8, 16.6), above(7.4, -8.0, 15.4)];
/// Middle of a foot (its left one).
const FOOT: V3 = above(11.0, -11.4, 4.5);
/// The knight's face, and where his hands press against the skin of the belly.
const FACE: V3 = above(-1.6, -7.7, 11.6);

fn foot_frame(sx: f64) -> M3 {
    facing(v(sx * 0.3, -1.0, 0.24), UP)
}

/// Trunk, legs, arms and head as soft masses that sag into one another.
fn masses() -> Vec<Op> {
    let mut ops = vec![
        add(egg(above(0.0, 2.6, 8.0), [9.8, 8.6, 8.2], M3::ID), 0.0),
        add(egg(above(0.0, -1.0, 10.4), [7.9, 7.0, 7.2], M3::ID), 2.0),
        add(egg(above(0.0, 2.0, 18.0), [7.0, 5.9, 6.4], M3::ID), 2.4),
        // rolls at the waist and the neck
        add(egg(above(0.0, 2.2, 14.3), [8.7, 7.3, 1.9], M3::ID), 0.9),
        add(egg(above(0.1, 0.4, 23.0), [5.9, 5.2, 1.7], M3::ID), 0.8),
        add(Sphere(above(0.0, 11.0, 5.4), 2.4), 0.7),
    ];
    for sx in SIDES {
        let f = v(sx * FOOT[0], FOOT[1], FOOT[2]);
        ops.push(add(limb(&[above(sx * 5.6, -0.5, 5.2), above(sx * 9.4, -5.6, 4.3), f + v(-sx * 0.3, 1.0, -0.4)], &[5.0, 4.3, 3.4], 8), 1.1));
        ops.push(add(egg(f, [3.5, 2.2, 4.1], foot_frame(sx)), 0.8));
        for a in [-0.85, 0.0, 0.85_f64] {
            let q = f + foot_frame(sx) * v(2.75 * a.sin(), -0.4, 3.6 * a.cos());
            ops.push(add(Sphere(q, 1.35), 0.45));
        }
    }
    ops.push(add(limb(&RIGHT, &[4.0, 3.4, 2.9], 8), 1.1));
    ops.push(add(limb(&LEFT, &[4.0, 3.4, 2.7], 8), 0.7));
    let l = head();
    ops.push(add(l.ell([0.0, 0.4, 0.4], [5.5, 5.0, 4.9]), 0.8));
    ops.push(add(l.ell([0.0, -5.0, -0.5], [2.45, 3.7, 1.85]), 0.9));
    for sx in SIDES {
        ops.push(add(l.ell([sx * 3.1, -0.9, -1.5], [2.2, 2.4, 2.1]), 0.9)); // cheeks
        ops.push(add(l.ell_r([sx * 4.5, 0.7, 4.3], [2.5, 1.35, 2.5], rot(0.0, 0.0, sx * 14.0)), 0.6));
    }
    ops.push(add(l.ell_r([0.0, -2.9, -4.8], [2.5, 3.7, 1.35], rot(32.0, 0.0, 0.0)), 0.7));
    ops
}

/// The molded coat: broad soft locks, a seam where the halves of the mold met, bubbles under the skin.
fn coat(cfg: &Cfg, f: &mut Field) {
    let l = head();
    let bare: Vec<Cap> = [
        (FACE, FACE, 5.4),
        (LEFT[2], LEFT[2], 3.4),
        (RIGHT[2], RIGHT[2], 3.4),
        (l.p(0.0, -4.0, -1.0), l.p(0.0, -7.0, -1.5), 3.8),
        (l.p(-2.2, -3.5, 1.8), l.p(2.2, -3.5, 1.8), 2.0),
        (above(-4.0, -7.0, 7.0), above(-4.0, -7.0, 7.0), 3.4),
        (above(-6.5, -5.5, 15.0), above(-6.5, -5.5, 15.0), 2.6),
        (above(3.6, -7.0, 8.6), above(3.6, -7.0, 8.6), 2.6),
    ]
    .into_iter()
    .chain(SIDES.map(|s| (v(s * 11.4, -13.0, H + 4.5), v(s * 11.4, -14.0, H + 4.5), 4.6)))
    .collect();
    let (w, len, deep) = (cfg.pick(1.05, 1.4), cfg.pick(2.9, 3.4), cfg.pick(0.34, 0.4));
    let down = LockFur::plain(&[], v(0.0, 0.25, -1.0), w, len, deep, SEED);
    let back = LockFur::plain(&[], l.r * v(0.0, 1.0, -0.45), w, len * 0.8, deep * 0.85, SEED + 1);
    f.ripple(1.2, |p| {
        let q = l.local(p);
        let on_head = smoothstep(7.4, 6.2, q.len());
        let hair = down.value(p) * (1.0 - on_head) + back.value(p) * on_head;
        hair * (1.0 - weight(p, &bare)) * smoothstep(H + 0.8, H + 2.2, p[2])
    });
    f.blur(0.17 / f.h);
    f.ripple(0.9, |p| {
        let q = l.local(p);
        let w = cfg.pick(0.3, 0.45);
        let line = |off: f64| smoothstep(w * 1.5, w * 0.6, off.abs());
        let head = line(q[1] - 0.9) * smoothstep(7.6, 6.9, q.len()) * smoothstep(-3.4, -2.0, q[2]);
        let trunk = line(p[1] - 2.4) * smoothstep(10.6, 9.6, p[0].abs()) * smoothstep(H + 0.5, H + 1.6, p[2]) * smoothstep(H + 17.0, H + 15.0, p[2]);
        -0.34 * head.max(trunk)
    });
    let mut rng = Rng::new(SEED + 2);
    for (p, n) in scatter(f, cfg.pick(5.2, 6.5), &mut rng, |p| p[2] > H + 1.5 && weight(p, &bare) < 0.1) {
        let r = rng.uniform(0.35, 0.7);
        if rng.unit() < 0.5 {
            f.add(Sphere(p - n * r * 0.45, r * cfg.pick(1.0, 1.3)), 0.2);
        } else {
            f.sub(Sphere(p + n * r * 0.35, r), 0.12); // burst
        }
    }
}

/// Eyes wide with alarm, mouth open in a hiccup, one ear bitten.
fn face(cfg: &Cfg, f: &mut Field) {
    let l = head();
    let j = Local::new(l.p(0.0, -0.9, -3.0), l.r * rot(33.0, 0.0, 0.0), 1.0);
    let mut ops = vec![
        add(l.ell([0.0, -8.0, 0.75], [1.35, 0.85, 0.8]), 0.2),
        // the mouth, its floor and the tongue
        sub(l.ell_r([0.0, -4.9, -3.3], [2.0, 4.7, 1.75], rot(16.0, 0.0, 0.0)), 0.35),
        add(j.ell([0.0, -2.8, -0.2], [1.15, 2.5, 0.65]), 0.25),
        sub(j.cone([0.0, -1.4, 0.58], [0.0, -4.9, 0.5], 0.17, 0.17), 0.12),
    ];
    for sx in SIDES {
        // cupped ear
        let m = rot(0.0, 0.0, sx * 14.0);
        ops.push(sub(l.ell_r([sx * 4.75, -0.75, 4.35], [1.5, 0.95, 1.5], m), 0.3));
        // bulging eye in a socket, the pupil turned down to the belly
        ops.push(sub(l.sphere([sx * 1.95, -4.75, 1.9], 1.35), 0.25));
        ops.push(add(l.sphere([sx * 1.95, -4.05, 1.9], 1.28), 0.12));
        ops.push(sub(l.sphere([sx * 1.72, -5.35, 1.45], 0.55), 0.12));
        // brows raised in the middle
        ops.push(add(tapered(&[l.p(sx * 0.7, -3.3, 3.95), l.p(sx * 2.0, -3.1, 3.75), l.p(sx * 3.6, -2.7, 2.6)], &[0.75, 0.9, 0.55], 6), 0.4));
        ops.push(sub(l.ell([sx * 0.62, -8.75, 0.6], [0.3, 0.42, 0.2]), 0.08));
        // lip
        ops.push(add(tapered(&[l.p(sx * 0.15, -8.1, -1.35), l.p(sx * 1.4, -7.2, -1.7), l.p(sx * 2.1, -4.8, -2.2), l.p(sx * 2.4, -2.5, -3.1)], &[0.42, 0.45, 0.45, 0.35], 6), 0.25));
        let t = cfg.pick(0.2, 0.58);
        for (x, y, r, len) in [(1.15, -7.1, 0.62, 1.75), (0.42, -7.6, cfg.pick(0.42, 0.6), 0.8)] {
            ops.push(add(l.cone([sx * x, y, -1.7], [sx * x * 0.96, y - 0.1, -1.7 - len], r, t.max(0.25 * r)), 0.1));
        }
        for (x, y, r, len) in [(1.15, -5.0, 0.58, 1.5), (0.4, -5.5, cfg.pick(0.42, 0.6), 0.8)] {
            ops.push(add(j.cone([sx * x, y, -0.1], [sx * x * 0.96, y - 0.15, -0.1 + len], r, t.max(0.25 * r)), 0.1));
        }
    }
    // a bite out of the right ear, scalloped by small teeth
    for a in linspace(-70.0, 80.0, 6).map(f64::to_radians) {
        ops.push(sub(l.sphere([-7.3 + 1.6 * a.cos(), 0.6, 5.0 + 1.6 * a.sin()], 0.62), 0.08));
        ops.push(sub(l.sphere([-7.3 + 1.6 * a.cos(), -0.4, 5.0 + 1.6 * a.sin()], 0.62), 0.08));
    }
    ops.push(sub(l.ell([-7.3, 0.4, 5.0], [1.75, 3.0, 1.75]), 0.08));
    // drool
    for (x, y, len) in [(2.0, -3.6, 2.6), (-1.7, -4.4, 1.2)] {
        let a = j.p(x, y, -0.5);
        ops.extend([add(Cone(a, a - UP * len, 0.7, cfg.pick(0.38, 0.6)), 0.5), add(Sphere(a - UP * len, 0.62), 0.25)]);
    }
    f.apply_ops(&ops);
}

/// Pads and claws of the feet, digits of the forepaws.
fn paws(cfg: &Cfg, f: &mut Field) {
    let tip = cfg.pick(0.2, 0.58);
    for sx in SIDES {
        let l = Local::new(v(sx * FOOT[0], FOOT[1], FOOT[2]), foot_frame(sx), 1.0);
        f.add(l.ell([0.0, -1.95, -0.9], [2.0, 0.75, 1.75]), 0.12);
        for a in [-0.85, 0.0, 0.85_f64] {
            let (x, z) = (2.75 * a.sin(), 3.6 * a.cos());
            f.add(l.ell([x, -1.65, z - 0.1], [0.78, 0.5, 0.78]), 0.1);
            f.add(tapered(&[l.p(x * 1.1, -0.3, z + 0.8), l.p(x * 1.2, -0.7, z + 1.9), l.p(x * 1.2, -1.6, z + 2.5)], &[0.72, 0.55, tip], 6), 0.12);
        }
        // creases where the leg folds
        f.sub(Ring(l.p(0.0, 2.3, -0.2), l.dir(0.0, 1.0, 0.0), 3.75, 0.2), 0.25);
    }
    // the left paw flat on the belly, over the knight's brow
    let l = Local::new(LEFT[2], facing(v(-0.95, -0.3, -0.12), v(0.25, -1.0, 0.25)), 1.0);
    for (i, x) in [-1.95, -0.7, 0.6, 1.8].into_iter().enumerate() {
        let y = [-2.3, -2.75, -2.7, -2.2][i];
        f.add(l.ell([x, y, 0.1], [0.82, 1.3, 0.95]), 0.25);
        f.add(tapered(&[l.p(x, y - 0.8, 0.45), l.p(x, y - 1.8, 0.6), l.p(x, y - 2.6, -0.1)], &[0.62, 0.5, tip], 6), 0.1);
    }
}

/// Everything of the knight that shows through: face, two hands, a knee.
fn knight(cfg: &Cfg, f: &mut Field) {
    let l = Local::new(FACE, facing(v(-0.12, -1.0, 0.3), v(-0.14, 0.0, 1.0)), 1.38);
    // the skin is stretched over the head and drawn tight under chin and brow
    f.add(l.ell([0.0, 0.3, 0.2], [2.1, 2.3, 2.75]), 1.3);
    f.add(l.ell([0.0, -0.75, -1.75], [1.25, 1.2, 1.2]), 0.6);
    let mut ops = vec![
        add(l.cone([-1.15, -1.6, 1.0], [1.15, -1.6, 1.0], 0.5, 0.5), 0.35),
        add(l.cone([0.0, -1.9, 0.8], [0.0, -2.6, -0.3], 0.3, 0.38), 0.25),
        sub(l.ell([0.0, -2.0, -1.55], [0.74, cfg.pick(1.0, 0.75), 0.92]), 0.2),
    ];
    for sx in SIDES {
        ops.push(sub(l.ell([sx * 0.88, -2.1, 0.32], [0.58, 0.55, 0.42]), 0.2));
        ops.push(add(l.ell([sx * 0.86, -1.62, 0.3], [0.42, 0.42, 0.32]), 0.1));
        ops.push(add(l.ell([sx * 1.2, -1.15, -0.35], [0.65, 0.62, 0.4]), 0.55));
        ops.push(sub(l.cone([sx * 0.72, -2.2, -0.35], [sx * 1.15, -1.75, -1.4], 0.13, 0.13), 0.2));
    }
    f.apply_ops(&ops);
    // hands: palm and spread fingers, flat against the skin
    let inside = above(0.0, 0.0, 11.0);
    for (to, up, thumb) in [(above(-7.4, -6.0, 15.4), v(-0.5, 0.0, 1.0), 1.0), (above(4.4, -8.6, 7.0), v(0.8, 0.0, 0.5), -1.0)] {
        let d = (to - inside).unit();
        let Some(p) = f.surface_point(inside, d, 14.0) else { continue };
        let h = Local::new(p, facing(d, up), 1.28);
        f.add(h.ell([0.0, 0.0, 0.0], [1.15, 0.65, 1.2]), 0.5);
        for (x, z, lean) in [(-0.95, 2.35, -0.45), (-0.33, 2.75, -0.15), (0.33, 2.7, 0.15), (0.95, 2.25, 0.45)] {
            let r = cfg.pick(0.4, 0.58);
            let tip = h.p(x + lean, cfg.pick(-0.12, 0.1), z);
            f.add(limb(&[h.p(x, -0.35, 0.7), h.p(x + lean * 0.5, -0.5, 0.5 + z * 0.5), tip], &[r, r, r * 0.95], 6), 0.22);
        }
        f.add(limb(&[h.p(thumb * 0.8, -0.2, -0.3), h.p(thumb * 1.6, -0.35, 0.35), h.p(thumb * 1.95, -0.15, 1.05)], &[0.45, 0.42, 0.38], 5), 0.22);
    }
    f.add(egg(above(-5.0, -6.9, 6.6), [2.0, 2.2, 2.0], M3::ID), 1.6);
    f.add(egg(above(-5.2, -8.6, 7.0), [1.15, 0.85, 1.25], M3::ID), 0.6);
}

/// The gelatin round everything that pushes from inside: drawn into folds that run away from it, and dimpled all over like
/// the starch mold it was poured in.
fn strain(cfg: &Cfg, f: &mut Field) {
    // where, from which to which distance, how many folds
    let pulls = [(FACE, 3.7, 7.6, 15.0), (above(-7.4, -6.0, 15.4), 2.9, 5.2, 11.0), (above(4.4, -8.6, 7.0), 2.9, 5.4, 11.0), (above(-5.2, -8.4, 7.0), 2.0, 4.4, 9.0)];
    let depth = cfg.pick(0.2, 0.12);
    let mold = Noise3::new(0.9, SEED + 12);
    let skin = cfg.pick(0.05, 0.0);
    f.ripple(0.9, |p| {
        let fold: f64 = pulls
            .iter()
            .map(|&(c, near, far, n)| {
                let q = p - c;
                let d = q.len();
                if d > far || p[1] > -1.0 {
                    return 0.0;
                }
                let on = smoothstep(near, near + 0.9, d) * smoothstep(far, near + 1.0, d);
                on * depth * (n * q[2].atan2(q[0]) + 0.5 * d + 0.8 * (2.0 * q[2].atan2(q[0])).sin()).sin()
            })
            .sum();
        fold + skin * mold.at(p)
    });
}

/// The sword out of the back, the shield in the flank, the older meal.
fn swallowed(cfg: &Cfg, f: &mut Field) {
    let (from, d) = (above(3.4, 3.2, 18.4), v(0.34, 0.52, 0.8).unit());
    let flat = v(0.25, -1.0, 0.0).perp(d).unit();
    let at = |t: f64| from + d * t;
    // the skin drawn out along the blade, torn below it
    f.add(Cone(at(2.0), at(5.6), 2.1, 1.0), 1.4);
    let t = cfg.pick(0.9, 1.5);
    f.add(Blade::new(&[at(0.0), at(9.0), at(11.6), at(13.6)], &[1.35, 1.25, 1.05, cfg.pick(0.22, 0.6)], t, flat), 0.1);
        for s in SIDES {
        f.sub(Cone(at(4.0) + flat * s * (0.5 * t + 0.16), at(10.6) + flat * s * (0.5 * t + 0.16), 0.32, 0.26), 0.05);
    }
    for (u, len) in [(6.0, 1.5), (7.6, 2.3), (9.6, 1.0)] {
        let a = at(u) - UP * 0.7;
        f.add(Cone(a + UP * 0.3, a - UP * len, 0.6, cfg.pick(0.36, 0.6)), 0.35);
        f.add(Sphere(a - UP * len, cfg.pick(0.56, 0.75)), 0.25);
    }
    let tear = at(5.0) - UP * 1.4;
    f.sub(Cone(tear, tear - UP * 2.2 + v(-0.5, 0.5, 0.0), 0.5, 0.12), 0.25);

    // half drowned shield
    let n = v(-1.0, 0.42, 0.28).unit();
    if let Some(p) = f.surface_point(above(0.0, 3.4, 9.6), n, 16.0) {
        let c = p + n * 0.15;
        let mut s = Field::new(c - V3::splat(6.0), c + V3::splat(6.0), f.h);
        props::shield(cfg, &mut s, c, n, v(0.3, 0.2, 1.0), SEED + 4);
        // gelatin has closed over its lower edge
        for (a, r) in [(195.0, 1.7), (225.0, 2.1), (258.0, 2.3), (290.0, 2.1), (320.0, 1.6)] {
            let (a, m): (f64, M3) = (f64::to_radians(a), facing(-n, UP));
            f.add(egg(c + m * v(4.6 * a.cos(), 0.0, 4.6 * a.sin()), [r, 0.8, r], m), 1.3);
        }
        f.add(Func(move |q| s.sample(q), c - V3::splat(5.6), c + V3::splat(5.6)), 0.12);
    }

    // skull and arm of somebody long digested
    let n = v(-0.12, 0.9, 0.2).unit();
    if let Some(p) = f.surface_point(above(0.0, 2.0, 15.6), n, 14.0) {
        let mut s = Field::new(p - V3::splat(5.2), p + V3::splat(5.2), f.h);
        let yaw = n[0].atan2(-n[1]).to_degrees();
        s.apply_ops(&small_skull(cfg, p + n * 0.5, yaw, -14.0, 16.0, cfg.pick(1.3, 1.45), !cfg.fdm, None));
        f.add(Func(move |q| s.sample(q), p - V3::splat(4.8), p + V3::splat(4.8)), 0.35);
    }
    let (from, d) = (above(4.6, 6.6, 9.0), v(0.45, 0.8, 0.3).unit());
    if let Some(p) = f.surface_point(from, d, 9.0) {
        let l = Local::new(p, facing(v(0.35, 0.62, 0.72), v(0.6, 0.4, -0.6)), 1.0);
        let r = cfg.pick(0.45, 0.62);
        f.add(Cone(p - d * 1.2, p + d * 0.7, 1.5, 0.9), 0.9);
        f.add(l.cone([-0.5, 1.5, 0.0], [-0.42, -2.6, 0.0], r, r), 0.12);
        f.add(l.cone([0.5, 1.5, 0.15], [0.42, -2.6, 0.0], r, r), 0.12);
        f.add(l.ell([0.0, -3.1, 0.0], [0.95, 0.75, 0.6]), 0.12);
        let e = cfg.pick(0.36, 0.62);
        for (x, len) in [(-1.0, 0.85), (-0.34, 1.0), (0.34, 0.97), (0.98, 0.8)] {
            let q = |y: f64, z: f64, w: f64| l.p(x * w, -3.3 - y * len, z);
            let joint = [q(0.0, 0.0, 0.8), q(1.5, -0.25, 1.15), q(2.5, 0.35, 1.35), q(2.9, 1.25, 1.4)];
            f.add(limb(&joint, &[e, e, e * 0.95, e * 0.9], 5), 0.08);
            for k in &joint[1..3] {
                f.add(Sphere(*k, e + 0.12), 0.06);
            }
        }
        f.add(limb(&[l.p(1.0, -2.7, 0.1), l.p(2.0, -3.4, 0.5), l.p(2.3, -4.1, 1.2)], &[e, e, e], 5), 0.08);
    }
}

/// The gingerbread man at three fifths of his size, arms up; the bear has eaten a leg.
fn snack(cfg: &Cfg, f: &mut Field) {
    let s = 0.64;
    let m = rot(-6.0, -12.0, -8.0);
    let c = RIGHT[2] + v(-0.4, -2.7, 0.0) - m * v(0.0, 0.0, 11.4 * s);
    let head = (0.6, 20.6);
    let outline = strokes(((-6.4, 16.6), (-7.6, 20.8)), ((6.2, 17.0), (8.2, 21.0)), head);
    let ck = Cookie::new(V3::default(), M3::ID, outline, 0.0, &[((-3.4, 1.0), 2.4), ((-1.6, 2.9), 1.7), ((-4.6, 3.6), 2.1), ((-3.2, 5.0), 1.5)], SEED + 5);
    let mut ops = vec![add(ck.clone(), 0.0)];
    for sx in SIDES {
        ops.extend(gingerbread::eye(&ck, head.0 + sx * 1.5, head.1 + 0.7));
    }
    let o = ck.pt(head.0, head.1 - 1.9, -0.1, -1.0);
    ops.push(add(Ring(o, v(0.0, 1.0, 0.0), 0.95, cfg.pick(0.42, 0.7)), 0.05));
    ops.extend(gingerbread::trim(cfg, &ck, &[(0.2, 15.0)], &[((1.9, 3.1), (4.3, 2.5)), ((-8.3, 19.0), (-6.3, 18.6)), ((8.7, 19.2), (6.7, 18.8))]));
    let ops: Vec<Op> = ops.into_iter().map(|o| Op { prim: Box::new(Stretched::new(o.prim, c, m, V3::splat(s))), k: o.k * s, cut: o.cut }).collect();
    let mut g = f.like();
    g.apply_ops(&ops);
    f.merge(&g);
    // the bear's digits closed round him
    let tip = cfg.pick(0.2, 0.58);
    for (z, a) in [(1.75, 0.95), (0.35, 1.1), (-1.05, 1.05), (-2.35, 0.9)] {
        let p = |x: f64, y: f64| RIGHT[2] + m * v(x, y, z);
        f.add(limb(&[p(-2.2, -0.4), p(-3.3, -2.5), p(-2.4 + a, -4.1)], &[1.0, 0.95, 0.85], 6), 0.25);
        f.add(tapered(&[p(-2.3 + a, -4.3), p(-1.3 + a, -4.75), p(-0.4 + a, -4.35)], &[0.6, 0.5, tip], 5), 0.1);
    }
    let p = |x: f64, y: f64, z: f64| RIGHT[2] + m * v(x, y, z);
    f.add(limb(&[p(1.8, -0.4, 0.4), p(3.2, -2.4, 0.9), p(2.3, -4.0, 1.2)], &[1.1, 1.0, 0.85], 6), 0.25);
    // strings of gelatin under the arm
    for (t, len) in [(0.15, 3.2), (0.5, 2.0), (0.85, 3.8)] {
        let a = RIGHT[0].lerp(RIGHT[1], 0.55 + 0.45 * t) - UP * 2.8;
        f.add(Cone(a, a - UP * len, 1.1, 0.42), 0.9);
        f.add(Sphere(a - UP * len, 0.75), 0.35);
    }
}

/// Great helm on its side: the crown away from the viewer, the sights and breaths toward him.
fn helm(cfg: &Cfg, c: V3, m: M3) -> Vec<Op> {
    let l = Local::new(c, m, 1.0);
    let wall = cfg.pick(0.65, 1.25);
    let shell = move |p: V3| {
        let q = l.local(p);
        let r = q[0].hypot(q[1] * 0.92);
        let size = interp(q[2], &[-2.6, 0.0, 1.9, 2.7], &[2.25, 2.3, 2.1, 1.7]);
        let plates = if q[2] > 0.35 { -0.14 } else { 0.0 };
        let out = smax(r - size + plates, q[2].abs() - 2.6, 0.25);
        smax(out, -smax(r - size + wall, q[2] - 1.9, 0.2), 0.1) * 0.9
    };
    let e = V3::splat(4.2);
    let mut ops = vec![add(Func(shell, c - e, c + e), 0.05)];
    let r = cfg.pick(0.3, 0.45);
    // cross of brass on the face
    ops.push(add(l.cone([0.0, -2.45, -2.3], [0.0, -2.35, 2.3], r, r), 0.08));
    for sx in SIDES {
        ops.push(add(l.cone([0.0, -2.45, 0.3], [sx * 1.75, -1.75, 0.3], r, r), 0.08));
        ops.push(sub(l.cone([sx * 0.55, -2.6, 0.95], [sx * 1.6, -2.0, 0.95], 0.26, 0.26), 0.04));
        for (x, z) in [(0.75, -0.7), (1.35, -0.7), (0.75, -1.5), (1.35, -1.5)] {
            if !cfg.fdm {
                ops.push(sub(l.sphere([sx * x, -2.5 + 0.28 * x, z], 0.2), 0.03));
            }
        }
    }
    ops
}

fn ground(cfg: &Cfg, r_top: f64) -> Vec<Op> {
    let mut ops = vec![frosting(H, r_top, SEED, 0.7, 1.0)];
    // the puddle: it has run out in tongues between the ridges
    let n = Noise2::new(3.0, SEED + 6);
    let (burst, blister) = (bubbles(2.7, 0.3, (0.35, 0.7), SEED + 10), bubbles(3.3, 0.3, (0.5, 1.0), SEED + 11));
    let pool = move |p: V3| {
        let (x, y) = (p[0], p[1] + 1.0);
        let a = y.atan2(x);
        let edge = 14.6 + 1.5 * (3.0 * a + 0.8).sin() + 1.1 * (5.0 * a + 2.0).sin() + 0.8 * (9.0 * a).sin();
        // the skin has wrinkled as it ran, in curves round the bear; bubbles stand in it and have burst
        let q = x.hypot(y);
        let wrinkle = 0.07 * (3.6 * q + 1.8 * n.at(1.3 * p[0], 1.3 * p[1]) + 0.7 * (4.0 * a).sin()).sin() * smoothstep(8.0, 11.0, q);
        let top = H + 1.35 + 0.12 * n.at(p[0], p[1]) + wrinkle - 0.3 * burst(p) + 0.26 * blister(p);
        smax((p[2] - top) * 0.9, (x.hypot(y) - edge) * 0.8, 1.1)
    };
    ops.push(add(Func(pool, above(-19.0, -20.0, -0.9), above(19.0, 19.0, 2.1)), 0.25));
    for (x, y, r) in [(-19.4, 2.0, 1.1), (18.8, -8.6, 0.9), (5.0, 18.8, 1.2), (-8.6, -19.2, 0.9)] {
        ops.push(add(egg(above(x, y, 0.75), [r, r * 0.85, 0.75], M3::ID), 0.25));
    }
    // a wall of sugar cubes, broken off
    let base = rot(0.0, 0.0, -42.0);
    let c = above(14.0, 13.2, 0.0);
    for (x, y, z, a, e) in [(-3.7, 0.0, 2.2, 3.0, 1.8), (0.0, 0.1, 2.2, -4.0, 1.8), (3.7, -0.1, 2.2, 5.0, 1.75), (-1.9, 0.0, 5.75, 6.0, 1.75), (1.75, 0.15, 5.7, -8.0, 1.7), (-1.6, 0.1, 9.1, 20.0, 1.65)] {
        ops.push(add(sugar(Cuboid(c + base * v(x, y, z), V3::splat(e), 0.28, base * rot(0.0, 0.0, a)), SEED, 0.1), 0.05));
    }
    // icing for mortar
    for (x, y, z, r) in [(-1.9, -1.2, 3.95, 0.75), (1.0, -1.35, 3.95, 0.65), (3.2, -1.2, 4.0, 0.7), (-2.6, -1.3, 7.5, 0.6), (0.0, 1.3, 4.0, 0.8), (-1.6, 1.3, 7.4, 0.7), (0.4, -1.2, 7.4, 0.55)] {
        ops.push(add(egg(c + base * v(x, y, z), [r * 1.5, r, r * 0.6], base), 0.2));
        ops.push(add(Cone(c + base * v(x, y * 1.35, z), c + base * v(x, y * 1.4, z - r * 1.5), r * 0.6, r * 0.5), 0.2));
    }
    ops.push(add(sugar(Cuboid(above(18.9, 4.6, 2.0), V3::splat(1.7), 0.28, rot(8.0, 14.0, 25.0)), SEED + 1, 0.1), 0.05));
    ops.extend(helm(cfg, above(1.4, -18.0, 3.0), rot(0.0, 104.0, 0.0) * rot(18.0, 0.0, 0.0)));
    // the gingerbread leg with the marks of teeth, and crumbs
    let leg = Local::new(above(-17.0, -10.4, 1.9), rot(80.0, 0.0, 0.0) * rot(0.0, 35.0, 0.0), 1.0);
    ops.push(add(leg.ell([0.0, 0.0, -1.0], [1.7, 0.95, 1.75]), 0.0));
    ops.push(add(leg.ell([0.0, 0.0, 1.0], [1.45, 0.95, 1.7]), 0.5));
    for x in [-1.0, 0.1, 1.1] {
        ops.push(sub(Sphere(leg.p(x, 0.0, 2.7), 0.8), 0.06));
    }
    ops.push(add(tapered(&[leg.p(-1.3, -1.0, -0.4), leg.p(-0.5, -1.05, -0.9), leg.p(0.3, -1.05, -0.4), leg.p(1.2, -1.0, -0.8)], &[cfg.pick(0.32, 0.5); 4], 6), 0.05));
    let mut rng = Rng::new(SEED + 7);
    for _ in 0..7 {
        let (x, y, r) = (rng.uniform(-20.5, -14.5), rng.uniform(-9.0, -5.8), rng.uniform(0.4, 0.75));
        ops.push(add(Cuboid(above(x, y, 1.0), v(r, r * 0.8, r * 0.7), 0.15, rot(rng.uniform(0.0, 60.0), 20.0, rng.uniform(0.0, 180.0))), 0.06));
    }
    ops.push(gumdrop(above(-16.6, 10.6, 0.6), 2.0, SEED + 8));
    ops.push(gumdrop(above(-13.4, 14.6, 0.6), 1.6, SEED + 9));
    ops.push(add(mint(above(-18.2, 6.6, 1.5), v(-0.35, -0.25, 1.0), 2.1, 1.2, 6.0, 0.24), 0.05));
    let clear = [(0.0, -1.0, 15.6), (14.0, 13.2, 6.4), (18.9, 4.6, 2.8), (1.4, -18.0, 3.6), (-17.0, -9.0, 4.0), (-16.6, 10.6, 2.6), (-13.4, 14.6, 2.3), (-18.2, 6.6, 2.7)];
    ops.extend(sprinkles(cfg, H, r_top, 60, SEED, &clear, 0.7));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let r_top = base_dims(DIAM).2;
    let mut f = candy::open_field(cfg, &masses(), H, cfg.pick(0.125, 0.14), 7.5);
    coat(cfg, &mut f);
    face(cfg, &mut f);
    knight(cfg, &mut f);
    strain(cfg, &mut f);
    paws(cfg, &mut f);
    swallowed(cfg, &mut f);
    snack(cfg, &mut f);
    f.within(DIAM / 2.0 - 0.3);
    f.fill_voids();
    let mut all = vec![textured_base(DIAM, Style::Earth, SEED, cfg)?];
    for mut part in [Field::from_ops(&ground(cfg, r_top), cfg.vox(0.12), 0.6), f] {
        part.floor(H - 0.6);
        all.push(part.to_solid()?.simplify(0.008));
    }
    Ok(one_body(&all)?.into())
}
