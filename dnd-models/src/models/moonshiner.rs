//! Moonshiner (#1805), Small NPC, 25 mm base: a halfling stealing away on tiptoe at the sound of the law, the jug hugged
//! in the crook of his left arm, a finger at his lips. Behind him the still drips on, straight into the open mouth of a possum that
//! lies on its back under the spout and hugs its tin cup exactly as he hugs the jug.
//! He stands on his right half of the base; the still, the worm barrel and the possum are on his left.
use crate::bases::{base_dims, heightfield, Style};
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::kits::robed::hand;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Displace, Ellipsoid, Func, Op, Prim, Sphere};
use crate::{union, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const STILL: V3 = v(4.2, 5.4, H);
const BARREL: V3 = v(7.4, -0.9, H);
const BARREL_TALL: f64 = 5.2;
const SACK: V3 = v(-6.6, 5.9, H);

/// Where he stands, turned to his right: he walks out of the picture and looks back at us.
fn stand() -> Local {
    Local(at(-3.6, -0.3, 0.3), rot(0.0, 0.0, -20.0), 1.0)
}

/// Trunk, bent forward over the hips.
fn trunk() -> Local {
    let b = stand();
    let m = b.1 * rot(10.0, 0.0, 0.0);
    Local(b.p(0.0, 0.0, 5.0) - m * v(0.0, 0.0, 5.0), m, 1.0)
}

/// Head, turned back to the front.
fn skull() -> Local {
    Local(trunk().p(0.1, -1.3, 12.4), stand().1 * rot(2.0, -5.0, 14.0), 1.02)
}

/// Jug; its middle at the origin.
fn jug_frame() -> Local {
    let t = trunk();
    Local(t.p(2.95, -3.3, 8.35), t.1 * rot(0.0, 13.0, 0.0), 0.92)
}

/// Possum on its back: x toward the head, z up.
fn possum_frame() -> Local {
    Local(at(4.3, -7.7, 0.2), rot(0.0, 0.0, 36.9), 1.0)
}

/// Back of the possum's open mouth, where the drops fall.
fn mouth() -> V3 {
    possum_frame().p(3.0, 0.0, 1.75)
}

/// Solid turned round the z axis of `l`; profile: (z, radius) with rising z, smoothed.
fn turned(l: Local, profile: &[(f64, f64)], ease: f64) -> impl Prim + 'static {
    let q: Vec<V3> = profile.iter().map(|&(z, r)| v(r, 0.0, z)).collect();
    let table: Vec<(f64, f64)> = spline(&q, 6).iter().map(|q| (q[2], q[0])).collect();
    let (z0, z1) = (profile[0].0, profile[profile.len() - 1].0);
    let r = profile.iter().map(|q| q.1).fold(0.0, f64::max) + 0.3;
    let c = l.p(0.0, 0.0, (z0 + z1) / 2.0);
    let e = l.1.extent(v(r, r, (z1 - z0) / 2.0) * l.2);
    Func(
        move |p: V3| {
            let q = l.1.inv(p - l.0) / l.2;
            let side = q[0].hypot(q[1]) - interp(q[2], &table);
            smax(side * 0.75, (q[2] - z1).max(z0 - q[2]), ease) * l.2
        },
        c - e,
        c + e,
    )
}

/// Ear of corn from a to b, kernels in rows; the tip at b.
fn cob(cfg: &Cfg, a: V3, b: V3, r: f64) -> Op {
    let core = Cone(a, b, r, r * 0.62);
    let m = basis(b - a, v(0.3, 0.2, 1.0));
    let (lo, hi) = core.bbox();
    let amp = cfg.pick(0.09, 0.07);
    let n = cfg.pick(8.0, 6.0);
    let kernels = move |p: V3| {
        let q = m.inv(p - a);
        let row = (n * q[1].atan2(q[0])).cos();
        core.at(p) * 0.9 - amp * (row + 0.7 * (q[2] * TAU / 0.62 + PI * row.signum()).cos()) * (q[0].hypot(q[1]) / r).min(1.0)
    };
    add(Func(kernels, lo - V3::splat(0.2), hi + V3::splat(0.2)), 0.05)
}

/// Copper pot on a ring of stones with the fire still in, its cap, and the arm over to the worm.
fn still(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let mut rng = Rng::new(1805);
    for (i, a) in round(8, 0.3).enumerate() {
        // stones; the gap toward the front is the stoke hole
        if i == 5 {
            continue;
        }
        let r = v(rng.uniform(1.15, 1.35), rng.uniform(0.95, 1.1), rng.uniform(0.95, 1.2));
        o.push(add(boulder(STILL + v(a.cos() * 3.0, a.sin() * 3.0, 0.55), r, rot(0.0, 0.0, a.to_degrees() + 90.0), 40 + i as u64), 0.05));
    }
    o.push(add(Ellipsoid(STILL + UP * 0.5, v(2.8, 2.8, 1.1), M3::ID), 0.1)); // ash
    let a: f64 = 0.3 + TAU * 5.0 / 8.0;
    let out = v(a.cos(), a.sin(), 0.0);
    let side = v(-out[1], out[0], 0.0);
    for (x, h) in [(-0.62, 1.5), (0.0, 2.1), (0.62, 1.6)] {
        o.push(tongue(cfg, STILL + out * 2.75 + side * x + UP * 0.35, side * 0.2 - out * 0.25, h, 0.42));
    }
    for (x, l) in [(-0.45, 1.6), (0.4, 2.0)] {
        // sticks pushed in
        let p = STILL + out * 2.4 + side * x + UP * 0.55;
        o.push(add(Cone(p, p + out * l - UP * 0.15 + side * (x * 0.6), 0.42, 0.42), 0.06));
    }

    let l = Local(STILL + UP * 0.8, M3::ID, 1.0);
    o.push(add(turned(l, &[(0.0, 2.45), (0.7, 2.8), (1.8, 3.0), (2.9, 2.85), (3.8, 2.2), (4.4, 1.45)], 0.2), 0.05));
    o.push(add(turned(l, &[(4.2, 1.3), (4.9, 1.35), (5.4, 1.75), (6.1, 1.85), (6.8, 1.35), (7.3, 0.7), (7.7, 0.55)], 0.12), 0.08));
    let band = cfg.pick(0.3, 0.42);
    for (z, r) in [(1.75, 2.98), (4.5, 1.42)] {
        o.push(add(hoop(l.p(0.0, 0.0, z), UP, r, band), 0.05));
    }
    for a in round(cfg.choose(20, 12), 0.1) {
        // rivets above the seam
        o.push(add(Sphere(l.p(2.93 * a.cos(), 2.93 * a.sin(), 2.45), cfg.pick(0.25, 0.36)), 0.03));
    }
    // a patch where it blew last time
    let n = v(-0.75, -0.66, 0.0);
    let f = Local(l.p(0.0, 0.0, 3.05) + n * 2.72, M3([UP.cross(n), v(-0.35, -0.31, 0.88).unit(), v(-0.67, -0.59, -0.45).unit()]), 1.0);
    o.push(add(f.ell([0.0, 0.0, 0.05], [0.75, 0.62, 0.3]), 0.03));

    // arm: out of the cap, over, and down to the top turn of the worm
    let r = cfg.r_haft(0.5);
    let top = worm(0.0);
    let line = [l.p(0.0, 0.0, 7.2), l.p(0.1, -0.2, 8.5), l.p(0.9, -1.8, 9.5), mix(l.p(0.0, 0.0, 9.6), top, 0.62) + UP * 0.45, top + v(-0.3, 0.75, 0.75), top];
    o.push(add(curve(&line, &[r * 1.25, r * 1.1, r, r, r, r * 0.9]), 0.1));
    let joint = l.p(0.03, -0.06, 7.95);
    o.push(add(hoop(joint, v(0.05, -0.15, 1.0), 0.55, cfg.pick(0.32, 0.42)), 0.06));
    // the rag that seals the joint, its ends hanging
    for (x, y, len) in [(-0.35, -0.45, 1.5), (0.1, -0.6, 1.1)] {
        let p = joint + v(x, y, 0.0);
        o.push(add(curve(&[p + v(-x, -y, 0.0) * 0.4, p + v(x, y, 0.0) * 0.45, p + v(x, y, 0.0) * 0.75 - UP * (len * 0.6), p + v(x, y, 0.0) * 0.8 - UP * len], &[cfg.pick(0.33, 0.48)]), 0.08));
    }
    o
}

/// Point of the worm: t = 0 at the top end, 1 where it dips into the water.
fn worm(t: f64) -> V3 {
    let a = 2.0 + TAU * 3.4 * t;
    BARREL + v(1.35 * a.cos(), 1.35 * a.sin(), 8.3 - 3.5 * t)
}

/// The barrel with the worm in its water, and the spout.
fn barrel(cfg: &Cfg) -> Vec<Op> {
    let radius = |z: f64| 2.1 + 0.4 * (1.0 - (z / BARREL_TALL * 2.0 - 1.0).powi(2));
    let n = cfg.pick(14.0, 10.0);
    let groove = cfg.pick(0.13, 0.16);
    let staves = move |p: V3| {
        let q = p - BARREL;
        let (r, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let joint = (1.0 - (0.5 * n * a).sin().abs() / 0.28).max(0.0);
        let wall = r - radius(q[2].clamp(0.0, BARREL_TALL)) + groove * joint;
        // sunk water, rings running out from the worm
        let water = BARREL_TALL - 0.75 + 0.06 * (4.2 * r).cos();
        smax(smax(wall * 0.9, q[2] - BARREL_TALL, 0.12), -(r - 1.72).max(water - q[2]) * 0.8, 0.08)
    };
    let e = v(2.8, 2.8, 0.0);
    let mut o = vec![add(Func(staves, BARREL - e - UP * 0.6, BARREL + e + UP * (BARREL_TALL + 0.2)), 0.0)];
    for z in [0.95, 4.3] {
        let g = move |p: V3| {
            let q = p - BARREL;
            ((q[0].hypot(q[1]) - radius(z)).abs() - 0.24).max((q[2] - z).abs() - 0.36) * 0.9
        };
        o.push(add(Func(g, BARREL - e + UP * (z - 0.4), BARREL + e + UP * (z + 0.4)), 0.04));
    }
    // the turns lie close together round a post, so that they print
    let line: Vec<V3> = linspace(0.0, 1.0, cfg.choose(76, 60)).map(worm).collect();
    let r = cfg.pick(0.46, 0.5);
    o.push(add(Disc(BARREL + UP * 4.0, BARREL + UP * 8.2, 1.22, 0.2), 0.03));
    o.push(add(crate::sdf::Tube::new(&line, &vec![r; line.len()], true), 0.05));

    // spout: out of the barrel, over and down; the drops run together into a thread that ends in the possum
    let m = mouth();
    let d = v(m[0] - BARREL[0], m[1] - BARREL[1], 0.0).unit();
    let root = BARREL + d * 2.2 + UP * 3.1;
    let tip = m.with_z(H + 3.7);
    let r = cfg.r_haft(0.46);
    o.push(add(curve(&[root, root + d * 1.0 + UP * 0.35, tip + UP * 0.75 - d * 0.6, tip], &[r]), 0.08));
    o.push(add(hoop(BARREL + d * 2.45 + UP * 3.12, d, 0.5, cfg.pick(0.3, 0.42)), 0.06));
    o.push(add(hoop(tip + UP * 0.05, UP, 0.34, cfg.pick(0.24, 0.3)), 0.04));
    let thread = cfg.pick(0.31, 0.5);
    o.push(add(curve(&[tip, mix(tip, m, 0.45), m - UP * 0.3], &[thread, thread * 1.1, thread * 1.25]), 0.05));
    o
}

/// Possum dead drunk on its back, the cup in its arms.
fn possum(cfg: &Cfg) -> Vec<Op> {
    let l = possum_frame();
    let mut o = Vec::new();
    let nz = Noise3::new(0.55, 58);
    let coat = union![0.6; l.ell([-0.35, 0.0, 1.35], [2.05, 1.5, 1.32]), l.ell([1.2, 0.0, 1.3], [1.35, 1.2, 1.1])];
    let amp = cfg.pick(0.16, 0.1);
    // hair: noise drawn out along the body
    let hair = move |p: V3| {
        let q = l.1.inv(p - l.0);
        amp * nz.at(v(q[0] * 0.35, q[1] * 1.5, q[2] * 1.5))
    };
    o.push(add(Displace(coat, hair, 0.2), 0.1));

    // head thrown back: d along the muzzle, u over the skull
    let (d, u) = (v(0.45, 0.0, 0.89), v(0.89, 0.0, -0.45));
    let c = v(2.65, 0.0, 1.2);
    let q = |a: f64, y: f64, b: f64| (c + d * a + u * b + v(0.0, y, 0.0)).0;
    o.push(add(l.sphere(c.0, 1.02), 0.25));
    o.push(add(l.cone(q(0.3, 0.0, 0.2), q(1.55, 0.0, 0.42), 0.68, cfg.pick(0.3, 0.42)), 0.12)); // upper jaw
    o.push(add(l.cone(q(0.3, 0.0, -0.45), q(1.2, 0.0, -0.85), 0.5, cfg.pick(0.27, 0.42)), 0.1)); // lower jaw
    o.push(add(l.sphere(q(1.72, 0.0, 0.5), cfg.pick(0.31, 0.44)), 0.04)); // nose
    o.push(sub(l.cone(q(0.95, 0.0, -0.18), q(1.7, 0.0, -0.3), 0.2, 0.34), 0.06)); // mouth
    // tongue over the side of the jaw
    o.push(add(l.tube(&[q(0.75, 0.0, -0.3), q(1.12, -0.35, -0.4), q(0.95, -0.72, -0.45), q(0.4, -0.88, -0.5)], &[cfg.pick(0.27, 0.45), cfg.pick(0.3, 0.45)]), 0.05));
    for s in [-1.0, 1.0] {
        let ear = basis(l.1 * d, l.1 * v(0.0, 1.0, 0.0));
        let root = l.0 + l.1 * V3(q(0.05, s * 0.98, 0.52));
        o.push(add(Ellipsoid(root, v(0.62, 0.62, cfg.pick(0.3, 0.45)), ear), 0.08));
        if !cfg.fdm {
            // eyes: crosses, like the marks on the jug
            let e = d * 0.5 + u * 0.62 + v(0.0, s * 0.6, 0.0);
            let n = e.unit();
            let (a, b) = (v(0.0, 1.0, 0.0).perp(n), n.cross(v(0.0, 1.0, 0.0)).unit());
            for k in [-1.0, 1.0] {
                let w = (a + b * k).unit() * 0.24;
                o.push(sub(l.cone((c + n * 1.05 - w).0, (c + n * 1.05 + w).0, 0.13, 0.13), 0.02));
            }
        }
        // forelegs round the cup, hind legs in the air
        let r = cfg.pick(0.4, 0.52);
        o.push(add(l.tube(&[[1.5, s * 0.85, 1.7], [1.25, s * 1.35, 2.5], [0.45, s * 1.12, 3.0]], &[r * 1.2, r, r * 0.95]), 0.12));
        o.push(add(l.tube(&[[-1.35, s * 0.85, 1.7], [-1.75, s * 1.4, 2.5], [-2.35, s * 1.5, 3.05]], &[r * 1.55, r * 1.15, r * 0.9]), 0.15));
        for y in [-0.28, 0.0, 0.28] {
            if cfg.fdm && y != 0.0 {
                continue;
            }
            o.push(add(l.cone([-2.35, s * 1.5 + y * 0.6, 3.05], [-2.62, s * 1.5 + y * 1.6, 3.55], cfg.pick(0.27, 0.45), cfg.pick(0.24, 0.45)), 0.04)); // toes
            o.push(add(l.cone([0.5, s * 1.08, 3.0 + y * 0.7], [0.0, s * 1.02, 3.0 + y * 1.4], cfg.pick(0.25, 0.42), cfg.pick(0.24, 0.42)), 0.04)); // fingers
        }
        // ruff
        for (x, z, h) in [(1.9, 1.7, 0.35), (1.95, 1.05, 0.0), (1.9, 0.5, -0.2)] {
            o.push(add(l.cone([x, s * 0.8, z], [x - 0.35, s * 1.4, z + h], 0.42, cfg.pick(0.26, 0.46)), 0.1));
        }
    }
    // bare tail along the ground, ringed; the end has hold of an ear of corn
    o.push(cob(cfg, l.p(-4.15, 1.5, 0.65), l.p(-3.65, 4.4, 0.65), cfg.pick(0.68, 0.78)));
    let tail = [[-1.9, 0.0, 0.9], [-2.9, 0.1, 0.5], [-4.2, 0.9, 0.4], [-4.95, 2.2, 0.5], [-4.55, 3.0, 1.1], [-3.9, 3.1, 1.6], [-3.2, 2.95, 1.05]];
    let line: Vec<V3> = spline(&tail.map(|q| l.p(q[0], q[1], q[2])), 5);
    o.push(add(curve(&tail.map(|q| l.p(q[0], q[1], q[2])), &[0.62, 0.52, cfg.pick(0.48, 0.55), cfg.pick(0.42, 0.52), cfg.pick(0.36, 0.5)]), 0.1));
    if !cfg.fdm {
        for w in line.windows(2).skip(6) {
            o.push(sub(hoop(mix(w[0], w[1], 0.5), w[1] - w[0], 0.55, 0.12), 0.05));
        }
    }

    // tin cup on its belly
    let k = Local(l.p(0.3, 0.0, 2.5), l.1 * rot(0.0, 10.0, 0.0), 1.0);
    let wall = cfg.pick(0.36, 0.5);
    o.push(add(Disc(k.p(0.0, 0.0, 0.0), k.p(0.0, 0.0, 1.75), 1.02, 0.1), 0.04));
    o.push(add(hoop(k.p(0.0, 0.0, 1.62), k.1.0[2], 0.95, cfg.pick(0.24, 0.3)), 0.04));
    o.push(sub(Disc(k.p(0.0, 0.0, 0.75), k.p(0.0, 0.0, 2.4), 1.1 - wall, 0.05), 0.05));
    let r = cfg.pick(0.3, 0.46);
    o.push(add(k.tube(&[[-0.85, 0.0, 1.35], [-1.6, 0.0, 1.35], [-1.65, 0.0, 0.65], [-0.85, 0.0, 0.4]], &[r]), 0.05));
    o
}

/// Open sack of corn, a gnawed cob on the ground, and cattails.
fn swamp(cfg: &Cfg) -> Vec<Op> {
    let l = Local(SACK, rot(0.0, 0.0, 25.0), 1.0);
    let bag = union![0.9; l.ell([0.0, 0.0, 1.5], [2.25, 2.05, 1.75]), l.cone([0.0, 0.0, 2.2], [0.1, 0.0, 4.2], 1.85, 1.65)];
    let (lo, hi) = bag.bbox();
    let cloth = move |p: V3| {
        let q = l.1.inv(p - l.0);
        let a = q[1].atan2(q[0]);
        let far = (q[0].hypot(q[1]) / 1.2).min(1.0);
        // it sags in rolls, and is drawn in below the mouth
        smax(bag.at(p) * 0.85 + 0.13 * far * (5.0 * a + 1.6 * q[2]).cos() * ((q[2] - 0.4) / 2.0).clamp(0.0, 1.0), q[2] - 4.6, 0.1)
    };
    let mut o = vec![add(Func(cloth, lo, hi), 0.0)];
    let rim: Vec<[f64; 3]> = linspace(0.0, TAU, 25).map(|a| [0.1 + 1.72 * a.cos(), 1.66 * a.sin(), 4.55 + 0.16 * (3.0 * a).sin()]).collect();
    o.push(sub(l.ell([0.1, 0.0, 5.1], [1.45, 1.4, 0.9]), 0.1));
    o.push(add(l.tube(&rim, &[cfg.pick(0.42, 0.5)]), 0.08)); // rolled edge
    let r = cfg.pick(0.68, 0.78);
    for (x, y, lx, ly, len) in [(-0.6, -0.5, -0.3, -0.25, 2.9), (0.65, -0.55, 0.3, -0.3, 2.6), (0.05, 0.6, 0.05, 0.25, 3.3)] {
        let (a, d) = (l.p(x, y, 3.7), l.dir(lx, ly, 1.0));
        o.push(cob(cfg, a, a + d * len, r));
        for turn in [0.4, 2.5, 4.6] {
            // husk, turned back
            let m = basis(d, l.dir(1.0, 0.0, 0.1));
            let s = m.0[0] * f64::cos(turn) + m.0[1] * f64::sin(turn);
            o.push(add(curve(&[a + s * (r * 0.7) + d * 0.4, a + s * (r + 0.1) + d * 1.1, a + s * (r + 0.45) + d * 1.7], &[0.4, 0.36, cfg.pick(0.27, 0.46)]), 0.06));
        }
    }
    // a cob fallen on the way, gnawed half bare
    o.push(cob(cfg, at(-7.9, -3.9, 0.75), at(-6.4, -5.9, 0.7), r));
    o.push(add(Cone(at(-8.6, -2.9, 0.6), at(-7.7, -4.1, 0.7), cfg.pick(0.34, 0.48), 0.4), 0.08));

    // cattails behind the still
    o.push(add(Ellipsoid(at(-0.4, 9.3, 0.3), v(1.7, 1.2, 0.8), M3::ID), 0.3));
    let r = cfg.r_haft(0.45);
    for (x, y, lx, ly, h) in [(-0.9, 9.2, -0.10, 0.02, 10.4), (0.1, 9.6, 0.05, 0.03, 12.0), (0.5, 8.9, 0.12, -0.02, 8.8)] {
        let (a, d) = (at(x, y, 0.2), v(lx, ly, 1.0));
        o.push(add(curve(&[a, a + d * (h * 0.5) - v(lx, 0.0, 0.0), a + d * h], &[r * 1.15, r]), 0.1));
        o.push(add(Cone(a + d * (h - 2.7), a + d * (h - 0.9), 0.78, 0.74), 0.05));
    }
    for (x, y, lx, ly, h) in [(-1.3, 9.3, -1.9, -0.3, 5.6), (-0.3, 8.9, -0.5, -0.5, 7.4), (0.3, 9.7, 0.9, 0.3, 6.6), (0.9, 9.3, 1.5, 0.4, 4.8)] {
        // leaves
        let a = at(x, y, 0.2);
        o.push(add(curve(&[a, a + v(lx * 0.25, ly * 0.25, h * 0.5), a + v(lx * 0.7, ly * 0.7, h * 0.88), a + v(lx * 1.2, ly * 1.2, h)], &[0.58, 0.52, 0.45, cfg.pick(0.3, 0.5)]), 0.1));
    }
    o
}

/// Bare foot up on its toes, hairy: ankle, direction, ground.
fn tiptoe(cfg: &Cfg, a: V3, fwd: V3, ground: f64) -> Vec<Op> {
    let f = v(fwd[0], fwd[1], 0.0).unit();
    let side = UP.cross(f);
    let ball = (a + f * 1.75).with_z(ground + 0.5);
    let heel = a - f * 0.4 - UP * 0.6;
    let mut o = vec![
        add(union![0.4; Cone(heel, ball, 0.72, 0.6), Cone(a, ball + UP * 0.1, 0.7, 0.55), Ellipsoid(ball, v(1.08, 0.8, 0.52), M3([side, f, UP]))], 0.2),
    ];
    // the big toe is on the inner side; both feet use an even row, the ends of which are larger
    let toes: &[(f64, f64)] = if cfg.fdm { &[(-0.72, 0.5), (0.0, 0.52), (0.72, 0.5)] } else { &[(-0.8, 0.34), (-0.4, 0.31), (0.0, 0.31), (0.4, 0.31), (0.8, 0.34)] };
    for &(x, r) in toes {
        let p = ball + side * x + f * 0.35 - UP * 0.1;
        let e = (p + side * (x * 0.3) + f * (0.95 - 0.3 * x.abs())).with_z(ground + 0.3);
        o.push(add(Cone(p, e, r, r), 0.06));
        o.push(add(Sphere(e, r * 1.1), 0.05));
    }
    for x in [-0.42, 0.0, 0.42] {
        // hair on the instep
        let p = mix(a, ball, 0.3) + side * x + (f + UP * 0.8).unit() * 0.5;
        o.push(add(curve(&[p, p + f * 0.45 + UP * 0.12 + side * (x * 0.3), p + f * 0.95 - UP * 0.35 + side * (x * 0.6)], &[cfg.pick(0.32, 0.46), cfg.pick(0.27, 0.46)]), 0.08));
    }
    o
}

/// Jug with a cork, three crosses scratched on it.
fn jug(cfg: &Cfg) -> Vec<Op> {
    let j = jug_frame();
    let mut o = vec![add(turned(j, &[(-2.2, 1.35), (-1.75, 1.6), (-0.6, 1.7), (0.6, 1.6), (1.4, 1.12), (1.95, 0.64), (2.5, 0.58), (2.85, 0.6)], 0.15), 0.04)];
    o.push(add(hoop(j.p(0.0, 0.0, 2.75), j.1.0[2], 0.55, cfg.pick(0.27, 0.36)), 0.05)); // lip
    o.push(add(j.cone([0.0, 0.0, 2.8], [0.05, 0.0, 3.45], 0.42, cfg.pick(0.42, 0.5)), 0.03)); // cork
    let (s, c) = 45.0f64.to_radians().sin_cos();
    let h = |r: f64, z: f64| [r * s, -r * c, z];
    o.push(add(j.tube(&[h(0.55, 2.3), h(1.35, 2.45), h(1.85, 1.75), h(1.75, 0.95), h(1.4, 0.65)], &[cfg.pick(0.32, 0.48)]), 0.08));
    let (cut, high) = (cfg.pick(0.15, 0.22), cfg.pick(0.36, 0.42));
    for deg in [-62.0, -24.0, 14.0f64] {
        let on = |x: f64, z: f64| {
            let (s, c) = (deg + 13.0 * x).to_radians().sin_cos();
            let r = 1.68 - 0.1 * (z - 0.2);
            [r * s, -r * c, z]
        };
        for k in [-1.0, 1.0] {
            o.push(sub(j.tube(&[on(-k, 0.25 - high), on(0.0, 0.25), on(k, 0.25 + high)], &[cut]), 0.04));
        }
    }
    o
}

/// Arm with the sleeve rolled above the elbow; returns the parts and the wrist.
fn arm(cfg: &Cfg, sh: V3, wrist: V3, pole: V3) -> (Vec<Op>, V3) {
    let (e, w) = two_bone(sh, wrist, 3.25, 3.2, pole);
    let (d1, d2) = ((e - sh).unit(), (w - e).unit());
    let cuff = mix(sh, e, 0.66);
    let mut o = vec![add(union![0.4; Sphere(sh, 1.38), Cone(sh, cuff, 1.32, 1.25)], 0.35)];
    for (z, r) in [(0.0, 1.0), (0.42, 0.93)] {
        o.push(add(hoop(cuff + d1 * z, d1, r, cfg.pick(0.38, 0.48)), 0.06));
    }
    o.push(add(union![0.4; Cone(cuff, e, 0.92, 0.84), Ellipsoid(mix(e, w, 0.32), v(0.95, 0.95, 1.3), basis(d2, UP)), Cone(e, w, 0.84, 0.6)], 0.12));
    (o, w)
}

fn moonshiner(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (stand(), trunk());
    let mut o = Vec::new();
    // legs: the left one feels its way ahead, the right one pushes off; trousers rolled to the calf
    for (s, ankle) in [(1.0, [1.5, -3.55, 2.2]), (-1.0, [-1.5, 2.5, 2.2])] {
        let (hip, a, f) = (b.p(s * 1.35, 0.2, 5.2), b.p(ankle[0], ankle[1], ankle[2]), b.dir(s * 0.12, -1.0, 0.0));
        let (k, a) = two_bone(hip, a, 2.5, 2.5, f + UP * 0.2);
        let d = (a - k).unit();
        let cuff = mix(k, a, 0.42);
        o.push(add(union![0.4; Cone(hip, k, 1.7, 1.38), Cone(k, cuff, 1.38, 1.22)], 0.3));
        for z in [0.0, 0.4] {
            o.push(add(hoop(cuff + d * z, d, 1.05 - 0.12 * z, cfg.pick(0.36, 0.46)), 0.07));
        }
        o.push(add(Cone(cuff, a, 0.86, 0.68), 0.1));
        o.extend(tiptoe(cfg, a, f, H + 0.3));
        // patch on the knee, with its stitches
        let n = (f + UP * 0.35 - d * 0.2).unit();
        let q = Local(k + n * 1.22, basis(n, UP), 1.0);
        o.push(add(q.cuboid([0.0, 0.0, 0.0], [0.82, 0.78, 0.36], 0.12), 0.05));
        if !cfg.fdm {
            for x in [-0.5, 0.0, 0.5] {
                for z in [-1.0, 1.0] {
                    o.push(add(q.cone([x, z * 0.55, 0.3], [x, z * 0.95, 0.12], 0.21, 0.21), 0.03));
                }
            }
        }
    }

    let shirt = Gown {
        rows: vec![[5.0, 2.8, 2.6, 0.0, -0.1], [7.0, 2.85, 2.6, 0.0, -0.15], [9.0, 2.75, 2.05, 0.0, 0.1], [10.2, 2.25, 1.6, 0.0, 0.25], [11.0, 1.2, 1.1, 0.0, 0.15]],
        folds: |a: f64, z: f64| 0.09 * (5.0 * a + 2.3 * z).cos() * ((10.4 - z) / 1.5).clamp(0.0, 1.0),
        frame: t,
    };
    let trousers = Gown {
        rows: vec![[3.5, 2.7, 2.5, 0.0, 0.15], [4.6, 3.1, 2.9, 0.0, 0.0], [5.9, 3.2, 3.0, 0.0, -0.15], [7.0, 3.05, 2.8, 0.0, -0.2], [7.7, 3.0, 2.68, 0.0, -0.15]],
        folds: |a: f64, z: f64| 0.1 * (7.0 * a + (3.0 * a).sin()).cos() * ((7.2 - z) / 2.0).clamp(0.0, 1.0),
        frame: t,
    };
    let bib = Gown {
        rows: vec![[6.8, 3.15, 2.9, 0.0, -0.2], [8.2, 3.02, 2.48, 0.0, -0.05], [9.6, 2.85, 2.1, 0.0, 0.12]],
        folds: |_: f64, _: f64| 0.0,
        frame: t,
    };
    let front = Func(
        move |p: V3| {
            let q = t.1.inv(p - t.0);
            (q[0].abs() - interp(q[2], &[(7.0, 2.0), (9.5, 1.5)])).max(q[1] + 0.8).max(q[2] - 9.45)
        },
        t.p(0.0, 0.0, 8.0) - V3::splat(5.0),
        t.p(0.0, 0.0, 8.0) + V3::splat(5.0),
    );
    let trim = bib.line(&[(-33.0, 9.3), (0.0, 9.35), (33.0, 9.3)], 0.03);
    let waist = trousers.band(-180.0, 180.0, 7.5, 0.0, cfg.pick(0.3, 0.44));
    let strap = cfg.pick(0.36, 0.48);
    // left strap over the shoulder; the right one has come undone and hangs down behind
    let held = [bib.on(30.0, 9.2, 0.12).0, t.p(1.6, -0.85, 10.25), t.p(1.45, 0.5, 10.55), shirt.on(150.0, 9.6, 0.1).0, shirt.on(170.0, 8.5, 0.1).0, trousers.on(184.0, 7.5, 0.1).0];
    let loose = [trousers.on(190.0, 7.5, 0.1), trousers.on(214.0, 7.1, 0.25), trousers.on(226.0, 5.9, 0.25), trousers.on(231.0, 4.6, 0.25)];
    let (end, en) = loose[3];
    let buttons = [bib.on(30.0, 8.95, 0.15), bib.on(-30.0, 8.95, 0.15)];
    let seat = trousers.on(158.0, 5.4, 0.05);
    let fly = trousers.line(&[(0.0, 7.3), (2.0, 6.0), (0.0, 4.6)], 0.0);
    let pocket = trousers.line(&[(-48.0, 7.2), (-62.0, 6.5), (-86.0, 6.2)], 0.02);
    o.push(add(shirt, 0.15));
    o.push(add(trousers, 0.12));
    o.push(add(Clip(bib, front, 0.12), 0.05));
    o.push(add(curve(&trim, &[cfg.pick(0.26, 0.4)]), 0.07));
    o.push(add(waist, 0.08));
    o.push(add(curve(&held, &[strap]), 0.08));
    o.push(add(curve(&loose.map(|q| q.0), &[strap]), 0.1));
    o.push(add(hoop(end - UP * 0.4 + en * 0.1, en, cfg.pick(0.42, 0.5), cfg.pick(0.27, 0.4)), 0.06));
    for (p, n) in buttons {
        o.push(add(Disc(p - n * 0.3, p + n * 0.28, cfg.pick(0.48, 0.58), 0.12), 0.03));
    }
    if !cfg.fdm {
        o.push(sub(curve(&fly, &[0.12]), 0.05));
    }
    o.push(add(curve(&pocket, &[cfg.pick(0.25, 0.4)]), 0.07));
    // patch on the seat
    let q = Local(seat.0, basis(seat.1, UP), 1.0);
    o.push(add(q.cuboid([0.0, 0.0, 0.0], [0.95, 0.85, 0.36], 0.12), 0.05));

    // left arm: the jug stands on the forearm, the hand under it with the fingers up its front
    let (parts, w) = arm(cfg, t.p(2.5, 0.0, 9.4), t.p(3.0, -3.0, 5.8), t.dir(0.45, 0.8, -0.6));
    o.extend(parts);
    o.extend(hand(cfg, w, t.dir(-0.12, -1.0, 0.12), t.dir(0.0, 0.0, 1.0), [66.0, 72.0, 76.0, 80.0], 0.06, 1.0, 1.0));

    // right arm: the elbow down at his side, the finger at his lips
    let l = skull();
    let (parts, w) = arm(cfg, t.p(-2.5, 0.0, 9.4), l.p(-1.35, -3.0, -4.1), t.dir(-0.75, 0.1, -1.0));
    o.extend(parts);
    o.extend(hush(cfg, &l, w));
    o.extend(head(cfg, &t, &l));
    o
}

/// Right hand in front of the mouth, in the frame of the head: a fist seen from the thumb side, the forefinger up.
fn hush(cfg: &Cfg, l: &Local, wrist: V3) -> Vec<Op> {
    let rf = cfg.pick(0.32, 0.5);
    let palm = [-0.5, -3.25, -3.35];
    let mut o = vec![
        add(Cone(wrist, l.p(-0.65, -3.15, -3.6), 0.6, 0.64), 0.15),
        add(l.ell(palm, [0.52, 0.98, 0.95]), 0.2),
        // forefinger: from the knuckle nearest the face up across the lips
        add(l.tube(&[[-0.42, -2.78, -2.75], [-0.25, -2.74, -1.95], [-0.05, -2.68, -1.05]], &[rf * 1.15, rf * 1.05, rf * 0.95]), 0.06),
    ];
    let rest: &[(f64, f64)] = if cfg.fdm { &[(-3.4, 1.0), (-4.05, 0.92)] } else { &[(-3.25, 1.0), (-3.72, 0.97), (-4.15, 0.88)] };
    for &(y, k) in rest {
        // folded over to the palm
        let top = -3.35 + 0.95 * k;
        o.push(add(l.tube(&[[-0.5, y, top - 0.1], [0.05, y, top + 0.12], [0.42, y + 0.02, top - 0.35], [0.22, y + 0.03, top - 0.85]], &[rf * 1.1, rf * 1.08, rf, rf * 0.92]), 0.04));
    }
    // thumb across them
    o.push(add(l.tube(&[[-0.2, -2.7, -4.0], [0.3, -2.75, -3.5], [0.62, -3.2, -3.05]], &[rf * 1.25, rf * 1.15, rf]), 0.06));
    o
}

fn head(cfg: &Cfg, t: &Local, l: &Local) -> Vec<Op> {
    let mut o = vec![add(Cone(t.p(0.0, 0.2, 10.4), l.p(0.0, 0.3, -0.8), 1.3, 1.25), 0.35)];
    // eyes to his left, where the noise came from
    o.extend(face(cfg, l, Mouth::Purse, (0.17, 0.03), (0.5, 0.44), 0.35));
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([s * 1.98, 0.25, 0.2], [s * 2.3, 0.6, 0.85], 0.36, cfg.pick(0.25, 0.46)), 0.12)); // ear tips
        o.extend(lock(cfg, l, &[[s * 0.28, -2.1, 0.82], [s * 0.8, -2.12, 1.02], [s * 1.4, -1.68, 0.72]], [0.0, 0.0, 1.0], 0.13, 2, (0.27, 0.22), 0.07)); // brows up
        // whiskers down the jaw
        for (x, y, z) in [(1.76, -0.75, 0.3), (1.72, -0.95, -0.5), (1.5, -1.2, -1.2)] {
            o.extend(lock(cfg, l, &[[s * x, y, z], [s * (x + 0.12), y - 0.1, z - 0.6], [s * (x + 0.1), y - 0.05, z - 1.15]], [0.0, 1.0, 0.0], 0.26, 2, (0.32, 0.24), 0.09));
        }
    }
    // uncombed hair below the hat
    let mut rng = Rng::new(5);
    for a in linspace(74.0, 286.0, if cfg.fdm { 9 } else { 14 }) {
        let (s, c) = (a + rng.uniform(-3.0, 3.0)).to_radians().sin_cos();
        if s.abs() > 0.93 {
            continue; // the ears
        }
        let k = rng.uniform(0.0, 0.4);
        let p = [[1.85 * s, 0.1 - 2.05 * c, 1.0], [2.0 * s, 0.15 - 2.2 * c, 0.0], [1.9 * s, 0.2 - 2.15 * c, -1.1], [2.1 * s, 0.25 - 2.45 * c, -1.7 - k]];
        o.extend(lock(cfg, l, &p, [c, s, 0.0], 0.22, 2, (0.33, 0.25), 0.1));
    }
    o.extend(hat(cfg, l));
    o
}

/// Straw hat pushed to the back of the head, its tall crown caved in, a row of teeth missing from the brim.
fn hat(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let h = Local(l.p(0.0, 0.3, 1.45), l.1 * rot(-13.0, 5.0, 0.0), 1.0);
    let t = cfg.pick(0.38, 0.52);
    let grooves = cfg.pick(0.055, 0.0);
    let warp = |x: f64, y: f64| 0.3 * (x.hypot(y) / 3.6).powi(2) * (2.0 * y.atan2(x) + 0.5).sin() - 0.02 * (x * x + y * y);
    let brim = move |p: V3| {
        let q = h.1.inv(p - h.0);
        let (r, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let edge = r - 3.65 - 0.06 * (9.0 * a).sin() - 0.03 * (23.0 * a + 1.0).sin();
        // three teeth wide, on the right of the front
        let bite = [(-3.35, -1.75), (-2.85, -2.35), (-2.2, -2.95)].iter().map(|c| 0.62 - (q[0] - c.0).hypot(q[1] - c.1)).fold(-9.0, f64::max);
        let weave = grooves * (TAU * r / 0.52).cos();
        smax(smax((q[2] - warp(q[0], q[1])).abs() - t - weave, edge, 0.15), bite, 0.1) * 0.8
    };
    let crown = move |p: V3| {
        let q = h.1.inv(p - h.0);
        let z = q[2].clamp(0.0, 3.0);
        // it leans to his left as it rises
        let (x, y) = (q[0] - 0.09 * z * z, q[1] - 0.05 * z * z);
        let r = x.hypot(y * 1.03);
        let weave = grooves * (TAU * q[2] / 0.52).cos();
        let dent = 0.75 * (-(x * x + (y + 0.5).powi(2)) / 0.9).exp();
        smax(r - 2.1 + 0.2 * z - weave, q[2] - 2.75 + dent, 0.6).max(-0.3 - q[2]) * 0.8
    };
    let e = V3::splat(4.4);
    let mut o = vec![add(Func(brim, h.0 - e, h.0 + e), 0.0), add(Func(crown, h.0 - e, h.0 + e), 0.1)];
    let cord: Vec<[f64; 3]> = linspace(0.0, TAU, 25).map(|a| [2.05 * a.cos(), 2.0 * a.sin(), 0.5]).collect();
    o.push(add(h.tube(&cord, &[cfg.pick(0.32, 0.45)]), 0.05));
    for (a, k) in [(2.6, 0.9), (1.3, 0.8), (5.6, 1.0), (0.3, 0.7)] {
        // loose straws
        let p = |r: f64| h.p(r * f64::cos(a), r * f64::sin(a), warp(r * f64::cos(a), r * f64::sin(a)));
        o.push(add(Cone(p(3.1), p(3.7 + k * 0.7), cfg.pick(0.31, 0.5), cfg.pick(0.3, 0.5)), 0.05));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let relief = heightfield(Style::Earth, 1805);
    let mut ops = vec![ground(base_dims(DIAM).2, 1.2, move |x, y| relief(x, y))];
    ops.extend(swamp(cfg));
    ops.extend(still(cfg));
    ops.extend(barrel(cfg));
    ops.extend(possum(cfg));
    ops.extend(jug(cfg));
    ops.extend(moonshiner(cfg));
    let mut f = field(cfg, &ops, 0.12);
    let fuller = cfg.pick(0.015, 0.045); // for the wall-thickness limit
    f.map(|_, d| d - fuller);
    Ok(finish(cfg, f, DIAM)?.into())
}
