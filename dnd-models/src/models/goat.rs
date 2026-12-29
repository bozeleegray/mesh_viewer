//! Goat (#1088), Medium, 25 mm base: a nanny goat has found a wizard's things in the grass. She stands with her forehooves on his
//! spellbooks and eats his scroll from the top down, his pointed hat on her head with the horns come out through its sides. Her
//! kid has climbed onto her back and has the tip of the hat in its mouth.
use crate::bases::{base_dims, on_base, Style};
use crate::geom::{basis, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::common::parts_over;
use crate::kits::foliage::Leaf;
use crate::kits::fur::{fur_pass, limb_regions, patch, Cap, LockFur};
use crate::kits::limbs::limb;
use crate::kits::place::{facing, Local};
use crate::kits::temple_folk::strip;
use crate::kits::undead::spline;
use crate::kits::{deer, folk, props};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{self, add, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const H: f64 = 3.2; // height of the base
const SEED: u64 = 10882;
/// The goat is laid out at the size of the Elk and scaled by this; her head is larger.
const S: f64 = 0.64;
const HEAD: f64 = 0.74;
/// Upper side of the two books under her forehooves, above the base top.
const BOOKS: f64 = 3.6;

/// A point in millimeters, z above the base top.
fn above(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// A point of the goat, in the Elk's millimeters above the base top.
fn beast(x: f64, y: f64, z: f64) -> V3 {
    above(x * S, y * S, z * S)
}

/// The same for a point of the trunk, given as if she stood on level ground: raised in front, turning at the hips.
fn trunk(x: f64, y: f64, z: f64) -> V3 {
    let (s, c) = 22.0_f64.to_radians().sin_cos();
    let (dy, dz) = (y - 9.0, z - 15.0);
    beast(x, 9.0 + dy * c + dz * s, 15.0 + dz * c - dy * s)
}

/// The head's frame: it looks along local -y, up is z. Nose a little down, turned a little to her left.
fn head_frame() -> Local {
    Local::new(beast(0.0, -7.4, 30.3), rot(12.0, 0.0, 14.0), HEAD)
}

/// The kid's head: it looks along local -y, nose a little up.
fn kid_head(cfg: &Cfg) -> Local {
    Local::new(above(0.0, 0.7, 22.4), rot(-6.0, 0.0, 0.0), cfg.pick(0.42, 0.48))
}

/// Joints of a leg from the shoulder or hip down to the fetlock, and the middle of the hoof's sole.
fn leg(front: bool, side: f64) -> ([V3; 4], V3) {
    let step = side * if front { 0.6 } else { -0.9 };
    if front {
        let sole = BOOKS / S + 0.15;
        let q = |x: f64, y: f64, z: f64| beast(side * x, y + step, sole + z);
        ([trunk(side * 2.0, -3.8, 14.2), trunk(side * 2.4, -2.6, 10.6), q(2.3, -4.2, 5.2), q(2.25, -4.4, 1.9)], q(2.25, -4.9, 0.0))
    } else {
        let q = |x: f64, y: f64, z: f64, t: f64| beast(side * x, y + step * t, z);
        ([trunk(side * 1.9, 9.0, 15.2), q(2.7, 6.6, 11.0, 0.2), q(2.6, 11.2, 7.0, 0.7), q(2.6, 10.6, 2.0, 0.95)], q(2.6, 10.0, 0.1, 1.0))
    }
}

fn nanny(cfg: &Cfg, f: &mut Field) {
    let l = head_frame();
    let ctrl = [trunk(0.0, 12.9, 14.6), trunk(0.0, 11.2, 15.4), trunk(0.0, 7.4, 15.4), trunk(0.0, 2.4, 14.7), trunk(0.0, -2.4, 15.2), trunk(0.0, -5.2, 16.4),
        beast(0.0, -5.4, 24.4), beast(0.0, -6.5, 26.9), beast(0.0, -7.1, 28.9), beast(0.0, -7.3, 30.1)];
    // (half width, half height) at the control points: a barrel of a belly
    const WIDE: [(f64, f64); 10] = [(1.6, 2.1), (2.9, 3.3), (3.7, 4.2), (4.5, 5.0), (3.8, 4.7), (2.9, 4.0), (2.1, 2.9), (1.7, 2.3), (1.5, 1.9), (1.45, 1.6)];
    let mut ops = deer::torso(&ctrl, &WIDE, S);
    let ell = |c: V3, r: V3, m: M3, k: f64| add(Ellipsoid(c, r * S, m), k * S);
    ops.push(ell(trunk(0.0, -2.6, 18.2), v(1.4, 2.8, 1.7), rot(-22.0, 0.0, 0.0), 1.3)); // withers
    for s in [-1.0, 1.0] {
        ops.push(ell(trunk(s * 1.7, 10.4, 17.2), v(1.0, 1.3, 1.0), M3::ID, 0.9)); // hip bones
    }
    // the tail, short and cocked
    let (root, tip) = (trunk(0.0, 13.3, 15.9), trunk(0.0, 15.0, 19.4));
    ops.push(add(Cone(trunk(0.0, 12.2, 15.4), root, 1.0 * S, 0.95 * S), 0.6 * S));
    ops.push(add(Ellipsoid(root.lerp(tip, 0.45), v(1.25, 0.95, 2.2) * S, basis(tip - root, v(0.0, 1.0, 0.0))), 0.4 * S));
    let mut segs: Vec<Cap> = Vec::new();
    let mut feet = Vec::new();
    for front in [true, false] {
        for s in [-1.0, 1.0] {
            let (joints, sole) = leg(front, s);
            ops.extend(deer::leg(&joints, front, s, 10.0, S));
            let [a, b, c, d] = joints;
            // a goat's legs are sturdier than a deer's
            ops.push(add(limb(&[b, c, d], &[1.5 * S, 1.2 * S, cfg.r_haft(1.0 * S)], 7), 0.3 * S));
            segs.extend([(a, b, 2.4 * S), (b, c, 1.7 * S), (c, d, 1.1 * S)]);
            feet.push((sole, d));
        }
    }
    ops.extend(deer::head(&l, [[0.0, -0.8, -0.95], [0.0, -5.2, -1.15], [0.0, -5.6, -1.15]]));
    f.apply_ops(&ops);

    // a rough coat that hangs from the backbone, longest on the flanks
    let fur = |caps: Vec<Cap>, flow: V3, w: f64, len: f64, amp: f64, s: u64| LockFur::new(cfg, caps, flow.unit(), w, len, amp, SEED + s).strands(cfg, SEED + s, 0.8, 0.26);
    let mut reg = vec![
        fur(vec![(ctrl[8], ctrl[6], 2.0)], v(0.0, 0.3, -1.0), 0.65, 1.8, 0.1, 1),
        fur(vec![(ctrl[6], ctrl[5], 2.8)], v(0.0, 0.3, -1.0), 0.7, 2.1, 0.13, 2),
        fur(vec![(ctrl[4], ctrl[3], 3.6)], v(0.0, 0.4, -1.0), 0.75, 2.2, 0.14, 3),
        fur(vec![(ctrl[3], ctrl[1], 3.4)], v(0.0, 0.5, -1.0), 0.75, 2.2, 0.14, 4),
        fur(vec![(root, tip, 1.1)], tip - root, 0.6, 1.5, 0.12, 5),
    ];
    reg.extend(limb_regions(cfg, &segs, SEED + 20, 0.6, 1.5, 0.06));
    let rest = fur(Vec::new(), v(0.0, 0.6, -1.0), 0.55, 1.4, 0.06, 40);
    fur_pass(f, &reg, &rest, &[(l.p(0.0, -2.2, -0.3), l.p(0.0, -6.4, -0.4), 1.8 * HEAD)], 0.9);

    // hooves; the udder, smooth, between the hind legs
    let mut det: Vec<Op> = feet.iter().flat_map(|&(c, d)| deer::hoof(cfg, c, v(0.0, -1.0, 0.0), UP, d, S)).collect();
    let bag = trunk(0.0, 7.2, 10.9);
    det.push(add(Ellipsoid(bag, v(1.05, 1.25, 1.05), M3::ID), 0.3));
    for s in [-1.0, 1.0] {
        let t = bag + v(s * 0.55, -0.25, -0.75);
        det.push(add(Cone(t, t + v(s * 0.12, -0.1, -0.75), cfg.pick(0.42, 0.52), cfg.r_feature(0.32)), 0.12));
        det.push(sub(l.cone([s * 0.98, -4.0, -0.85], [s * 0.72, -6.0, -0.72], 0.14, 0.16), 0.05)); // lips
    }
    f.apply_ops(&det);
    deer::face(f, &l, (v(1.0, 0.15, -0.35), v(0.1, -0.85, -0.45))); // ears out below the brim, open to the front
    if cfg.fdm {
        // the kit's ears are too thin for the nozzle at this size: thicken their backs
        for t in [-1.0, 1.0] {
            let turned = |q: V3| l.dir(t * q[0], q[1], q[2]);
            let d = turned(v(1.0, 0.15, -0.35));
            let m = basis(d, turned(v(0.1, -0.85, -0.45)));
            f.add(Ellipsoid(l.p(t * 1.25, 0.7, 0.55) + (d * 1.9 - m.0[1] * 0.35) * HEAD, v(0.95, 0.65, 1.8) * HEAD, m), 0.1);
        }
    }

    // the beard: a wizard's, in five locks
    let chin = l.p(0.0, -4.7, -1.2);
    let mut beard = vec![add(Cone(chin + UP * 0.3, chin - UP * 1.6, 0.62, 0.5), 0.3)];
    for (x, y, len) in [(0.0, -0.18, 4.2), (-0.38, 0.0, 3.4), (0.38, 0.05, 3.6), (-0.18, 0.32, 3.0), (0.22, 0.34, 2.8)] {
        let a = chin + v(x, y, 0.0);
        let r = cfg.r_feature(0.3);
        beard.push(add(limb(&[a, a + v(x * 0.7, 0.1, -0.5 * len), a + v(x * 0.2 + 0.1, 0.35, -len)], &[0.42, 0.38, r], 6), 0.07));
    }
    f.apply_ops(&beard);
}

/// A collar that lies on the coat of the neck, with a bell in front.
fn collar(cfg: &Cfg, f: &mut Field) {
    let (a, b) = (beast(0.0, -5.4, 24.4), beast(0.0, -6.5, 26.9));
    let m = basis(b - a, v(0.0, -1.0, 0.0));
    let c = a.lerp(b, 0.3);
    let around = |t: f64| m.0[0] * t.sin() + m.0[1] * t.cos(); // 0: the throat
    let line: Vec<V3> = linspace(0.0, 2.0 * PI, 33).filter_map(|t| f.surface_point(c, around(t), 3.2)).collect();
    let Some(&throat) = line.first() else { return };
    let r = cfg.pick(0.4, 0.52);
    let mut ops = vec![add(Tube::new(&line, &vec![r; line.len()], true), 0.05)];
    let bell = Local::new(throat + v(0.0, -0.45, -0.35), rot(-12.0, 0.0, 0.0), 1.0);
    ops.push(add(bell.cone([0.0, 0.0, 0.0], [0.0, 0.0, -1.15], 0.5, 0.78), 0.08));
    ops.push(add(Ring(bell.p(0.0, 0.0, -1.35), bell.dir(0.0, 0.0, 1.0), 0.72, cfg.r_feature(0.3)), 0.05));
    ops.push(add(bell.sphere([0.0, 0.0, -1.75], 0.42), 0.05)); // clapper
    f.apply_ops(&ops);
}

/// The wizard's hat, her horns out through its sides; its tip hangs over into the kid's mouth.
fn hat(cfg: &Cfg, f: &mut Field) {
    const R: f64 = 2.9;
    let l = head_frame();
    let h = Local::new(l.p(0.0, 0.1, 1.5), l.r * rot(-12.0, 0.0, 0.0), 1.0);
    let t = cfg.pick(0.34, 0.52); // half thickness of the brim
    let brim = move |p: V3| {
        let q = h.local(p);
        let (rad, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let z = q[2] - 0.2 * (3.0 * a + 0.9).sin() * smoothstep(1.4, R, rad);
        0.75 * (z.abs() - t).max(rad - R - 0.1 * (5.0 * a).sin())
    };
    let e = V3::splat(R + 0.8);
    let mouth = kid_head(cfg).p(0.0, -5.7, -0.55);
    let cone = [h.c, above(0.05, -4.6, 22.5), above(0.0, -4.1, 24.3), above(-0.1, -3.1, 25.1), above(0.0, -2.1, 24.3), mouth, mouth + v(0.15, -0.15, -1.0)];
    let r = cfg.r_haft(0.45);
    let folds = Noise3::new(0.9, SEED + 60);
    // creases across the cone, where it has slumped
    let slump = move |p: V3| 0.17 * (1.0 - folds.at(v(p[0] * 0.5, p[1] * 0.5, p[2] * 1.5)).abs() * 3.0).max(0.0);
    let mut ops = vec![
        add(Func(brim, h.c - e, h.c + e), 0.06),
        add(Displace(limb(&cone, &[1.6, 1.25, 0.92, 0.72, 0.56, r, r], 8), slump, 0.18), 0.12),
        add(Ring(h.p(0.0, 0.0, t + 0.3), h.dir(0.0, 0.0, 1.0), 1.5, cfg.pick(0.34, 0.5)), 0.05), // the band
    ];
    f.apply_ops(&ops);
    ops.clear();
    // a crescent moon on the front
    let from = above(0.0, -4.6, 22.0);
    if let Some(p) = f.surface_point(from, h.dir(0.0, -1.0, 0.0), 3.0) {
        let m = Local::new(p, facing(h.dir(0.0, -1.0, 0.0), UP), 1.0);
        for i in 0..9 {
            let u = f64::from(i) / 4.0 - 1.0;
            let a = u * 2.0 + PI; // open toward her left
            ops.push(add(m.sphere([a.cos() * 0.62, 0.12, a.sin() * 0.62], cfg.pick(0.34, 0.42) - 0.12 * u.abs()), 0.05));
        }
    }
    // the horns, ringed, out and back past the kid
    for s in [-1.0, 1.0] {
        let (line, rs) = deer::tine(l.p(s * 0.75, 0.3, 0.9), v(s * 0.8, 0.2, 0.6), v(s * 0.3, 0.85, 0.5), 7.0, 0.78, cfg.r_feature(0.34));
        ops.push(add(limb(&line, &rs, 4), 0.08));
        if !cfg.fdm {
            for i in 3..line.len() - 1 {
                let d = (line[i + 1] - line[i - 1]).unit();
                ops.push(add(Ring(line[i], d, rs[i] - 0.03, 0.16), 0.05));
            }
        }
        // the torn cloth round the horn
        let (p, d) = (line[2].lerp(line[3], 0.2), (line[3] - line[2]).unit());
        let m = basis(d, UP);
        for i in 0..5 {
            let a = 2.0 * PI * f64::from(i) / 5.0 + 0.4;
            let o = m.0[0] * a.cos() + m.0[1] * a.sin();
            ops.push(add(Cone(p + o * 0.55 - d * 0.35, p + o * 1.0 + d * 0.3, 0.42, cfg.r_feature(0.3)), 0.08));
        }
    }
    f.apply_ops(&ops);
}

/// The scroll, from her mouth down to its roller on the ground, with writing on the outer side.
fn scroll(cfg: &Cfg, f: &mut Field) {
    let l = head_frame();
    let mut rng = Rng::new(SEED + 2);
    let (t, w) = (cfg.pick(0.35, 0.52), 1.7);
    let roll = above(0.2, -9.0, 1.05);
    let path = [l.p(0.0, -5.2, -0.72), l.p(0.0, -6.4, -0.72), above(1.2, -9.9, 16.7), above(1.1, -10.1, 13.6), above(0.7, -9.7, 10.0), above(0.4, -9.8, 6.0), above(0.2, -10.0, 2.8), roll - v(0.0, 0.78, 0.0)];
    let line = spline(&path, 7);
    let side = l.dir(1.0, 0.0, 0.0).lerp(v(1.0, 0.0, 0.0), 0.5);
    let mut ops = strip(&line, side, w, t);
    // bitten edges near her lips
    for (i, s, r) in [(10usize, -1.0, 0.75), (15, 1.0, 0.8), (18, -1.0, 0.6)] {
        ops.push(sub(Sphere(line[i] + side.unit() * (s * (w + 0.2)), r), 0.05));
    }
    if !cfg.fdm {
        // lines of writing, some of them short
        let mut run = 0.0;
        for i in 20..line.len() - 5 {
            run += (line[i] - line[i - 1]).len();
            if run < 0.85 {
                continue;
            }
            run = 0.0;
            let d = (line[i + 1] - line[i - 1]).unit();
            let x = side.perp(d);
            let n = x.cross(d);
            let n = if n[1] < 0.0 { n } else { -n };
            let (a, b) = (-w + 0.35, w - 0.35 - rng.uniform(0.0, 1.1));
            let gap = rng.uniform(-0.4, 0.4);
            for (a, b) in [(a, gap - 0.16), (gap + 0.16, b)] {
                if b - a > 0.2 {
                    let p = line[i] + n * (t + 0.03);
                    ops.push(sub(Cone(p + x * a, p + x * b, 0.13, 0.13), 0.03));
                }
            }
        }
    }
    // the rest, still rolled up on its rod
    let x = v(1.0, 0.0, 0.0);
    let m = basis(x, UP);
    ops.push(add(props::cyl(&sdf::Local { c: roll, r: m, s: 1.0 }, -w, w, 1.1, 1.1, 0.12), 0.05));
    for s in [-1.0, 1.0] {
        ops.push(sub(Ring(roll + x * (s * w), x, 0.76, 0.12), 0.03));
        ops.push(add(Cone(roll, roll + x * (s * 2.5), 0.45, 0.45), 0.03));
        ops.push(add(Sphere(roll + x * (s * 2.6), 0.66), 0.08));
    }
    ops.push(add(Cuboid(roll - UP * 0.85, v(w, 0.5, 0.5), 0.1, M3::ID), 0.1)); // rooted in the ground
    f.apply_ops(&ops);
}

/// The kid on her back, stretched up to the tip of the hat.
fn kid(cfg: &Cfg, f: &mut Field) {
    let back = |f: &Field, x: f64, y: f64, z: f64| f.surface_point(above(x, y, z - 3.0), UP, 4.5).unwrap_or(above(x, y, z));
    let r = cfg.r_haft(0.46);
    let mut ops = vec![
        add(limb(&[above(0.0, 5.1, 17.5), above(0.0, 3.3, 18.0), above(0.0, 1.6, 18.8), above(0.0, 0.8, 19.8), above(0.0, 0.7, 21.0), above(0.0, 0.8, 22.2)], &[1.1, 1.35, 1.35, 1.05, 0.78, 0.68], 8), 0.3),
        add(Cone(above(0.0, 5.7, 18.0), above(0.0, 6.7, 19.4), 0.6, r), 0.25), // tail
    ];
    for s in [-1.0, 1.0] {
        let (a, b) = (back(f, s * 0.9, 1.3 + 0.2 * s, 14.9), back(f, s * 0.9, 4.8 - 0.3 * s, 13.1));
        ops.push(add(limb(&[above(s * 0.7, 1.4, 18.6), above(s * 0.95, 1.3, 16.8), a + UP * 0.4], &[0.85, 0.52, r], 7), 0.25));
        ops.push(add(limb(&[above(s * 0.65, 4.9, 17.4), above(s * 1.0, 4.2, 16.0), b + v(0.0, 0.6, 1.6), b + UP * 0.4], &[1.0, 0.68, r, r], 7), 0.25));
        for p in [a, b] {
            ops.push(add(Cone(p + UP * 0.45, p - UP * 0.2, 0.48, 0.62), 0.08));
            if !cfg.fdm {
                ops.push(sub(Cone(p + v(0.0, -0.62, 0.5), p + v(0.0, -0.75, -0.1), 0.1, 0.13), 0.03)); // cloven
            }
        }
    }
    let l = kid_head(cfg);
    ops.extend(deer::head(&l, [[0.0, -0.8, -0.95], [0.0, -5.2, -1.15], [0.0, -5.6, -1.15]]));
    f.apply_ops(&ops);
    // a short coat
    let near: Vec<Cap> = vec![(above(0.0, 5.1, 17.5), above(0.0, 1.6, 18.8), 1.7), (above(0.0, 1.6, 18.8), above(0.0, 0.7, 21.0), 1.3)];
    let coat = LockFur::new(cfg, near, v(0.0, 0.6, -1.0).unit(), 0.5, 1.1, 0.06, SEED + 50);
    patch(f, &coat, &[], 0.5);

    let mut det = Vec::new();
    let t = cfg.pick(0.32, 0.5);
    for s in [-1.0, 1.0] {
        let (a, d) = (l.p(s * 1.2, 0.5, 0.5), l.dir(s, 0.35, -0.1));
        det.push(add(Ellipsoid(a + d * 0.9, v(0.62, t, 1.2), basis(d, l.dir(0.0, -1.0, 0.3))), 0.12)); // ears
        let bud = l.p(s * 0.75, 0.2, 1.4);
        det.push(add(Cone(bud, bud + UP * 0.6, cfg.r_feature(0.36), cfg.r_feature(0.3)), 0.08));
        det.push(add(l.sphere([s * 1.2, -1.9, 0.35], 0.68), 0.05)); // eye
        if !cfg.fdm {
            det.push(sub(l.sphere([s * 1.98, -2.15, 0.45], 0.3), 0.03));
        }
    }
    f.apply_ops(&det);
}

/// What the wizard left in the grass: two books under her hooves, an open one she has tried, ink and a quill, scraps.
fn belongings(cfg: &Cfg, f: &mut Field) {
    let mut ops = Vec::new();
    // 0.15 mm into the ground and into each other
    for (c, turn, e) in [(above(0.2, -3.7, 0.8), 6.0, [4.3, 3.1, 0.95]), (above(-0.1, -3.4, 2.7), -9.0, [3.7, 2.75, 0.9])] {
        ops.extend(folk::book(cfg, &Local::new(c, rot(0.0, 0.0, turn), 1.0), e));
    }
    f.apply_ops(&ops);

    let open = sdf::Local { c: above(7.5, 1.8, 0.45), r: rot(0.0, 0.0, 78.0), s: 1.0 };
    let mut ops = props::open_book(cfg, &open, 2.2, 1.9, 0.4);
    for (x, y, r) in [(2.3, 1.9, 0.75), (1.4, 2.25, 0.65), (2.55, 1.0, 0.6)] {
        ops.push(sub(Sphere(open.p(v(x, y, 1.0)), r), 0.05)); // a corner is gone
    }
    // the inkwell, a quill in it
    let ink = sdf::Local { c: above(-7.6, 1.2, 0.0), r: M3::ID, s: 1.0 };
    ops.push(add(props::cyl(&ink, -0.4, 1.5, 1.25, 1.1, 0.25), 0.1));
    ops.push(add(props::cyl(&ink, 1.2, 2.1, 0.75, 0.75, 0.1), 0.12));
    ops.push(add(Ring(ink.p(v(0.0, 0.0, 2.0)), UP, 0.72, cfg.r_feature(0.3)), 0.04));
    let (nib, d) = (ink.p(v(0.0, 0.0, 1.6)), v(-0.12, 0.28, 1.0).unit());
    ops.push(add(Cone(nib, nib + d * 2.4, cfg.r_haft(0.42), cfg.r_haft(0.42)), 0.1));
    ops.push(add(Leaf::new(nib + d * 1.2, d, v(-0.6, -1.0, 0.1), 5.2, 0.95, cfg.pick(0.36, 0.52), 0.7), 0.1));
    // scraps of pages, flat on the ground
    for (x, y, a, e) in [(-7.2, -4.6, 25.0, 1.2), (6.7, -5.6, -35.0, 1.05), (-5.2, 6.6, 60.0, 0.95)] {
        let k = Local::new(above(x, y, 0.3), rot(5.0, -4.0, a), 1.0);
        ops.push(add(k.cuboid([0.0, 0.0, 0.0], [e, e * 1.2, cfg.pick(0.34, 0.5)], 0.08), 0.05));
        ops.push(sub(k.sphere([e, e * 1.2, 0.2], 0.7), 0.04));
        ops.push(sub(k.sphere([e * 1.1, e * 0.3, 0.2], 0.5), 0.04));
        if !cfg.fdm {
            for y in [-0.7, -0.1, 0.5] {
                ops.push(sub(k.cone([-e * 0.7, y, 0.38], [e * 0.35, y, 0.38], 0.13, 0.13), 0.03));
            }
        }
    }
    f.apply_ops(&ops);
}

/// Grass, and what a goat leaves behind.
fn meadow(cfg: &Cfg, f: &mut Field) {
    let mut rng = Rng::new(SEED);
    let mut ops = Vec::new();
    for (x, y) in [(9.3, -2.6), (-9.8, -1.6), (4.6, 9.0), (-3.4, 9.6), (5.6, -8.6), (-5.6, -8.3), (-9.0, 4.4), (8.4, 6.2), (-4.4, 2.6)] {
        ops.extend(deer::grass(cfg, above(x, y, -0.3), &mut rng));
    }
    for (x, y) in [(0.1, 9.6), (0.9, 9.0), (-0.7, 9.0), (0.5, 10.2), (1.4, 10.0)] {
        ops.push(add(Sphere(above(x, y, 0.2), 0.45), 0.05));
    }
    f.apply_ops(&ops);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top - 0.4, -r_top - 0.4, H - 0.8), v(r_top + 0.4, r_top + 0.4, 30.5), cfg.vox(cfg.pick(0.1, 0.11)));
    nanny(cfg, &mut f);
    let withers = f.surface_point(trunk(0.0, -2.6, 16.0), UP, 5.0).ok_or("no withers")?[2] - H;
    collar(cfg, &mut f);
    // the kid's hooves look for her bare back, so it comes before the hat
    kid(cfg, &mut f);
    hat(cfg, &mut f);
    scroll(cfg, &mut f);
    belongings(cfg, &mut f);
    meadow(cfg, &mut f);
    // what stands on the ground ends at the rim
    f.map(|p, d| {
        let rim = if p[2] < H + 5.0 { p[0].hypot(p[1]) - r_top + 0.3 } else { f64::MIN };
        d.max(H - 0.6 - p[2]).max(rim)
    });
    let solid = parts_over(f.to_solid()?, 1.0);
    figure(on_base(cfg, DIAM, Style::Earth, SEED, &[solid])?, &[("top", withers)])
}
