//! Goblin part of the Goblinoid War Camp (#189), batch 2: riding wolves, spiked gates and pen walls, an alarm of pots and
//! bones on a line, a bridge of ropes and planks, an overturned boat, heaps of junk and the head of a small goblin. No
//! Python original.
use crate::geom::{M3, V3, rot, v};
use crate::kits::infernal::bone;
use crate::kits::sewer::rat;
use crate::kits::steppe_camp::wheel;
use crate::kits::underdark::lathe;
use crate::kits::village::{at, bx, chain, cyl, cyl_y, diff, field, hull, prism, solid, sphere, torus, union};
use crate::kits::village_base::barrel;
use crate::kits::village_props::{skull, walks_rope};
use crate::kits::war::{DEEP, along, boards, iron_plate, log, round_shield, stake, tie};
use crate::kits::wolf;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Op, add};
use crate::{Cfg, Manifold};
use std::f64::consts::PI;

/// What a wolf of the pens does.
#[derive(Clone, Copy, PartialEq)]
pub enum Hound {
    /// Lies with its forelegs stretched out and its head up: 13 mm high, y from -12.5 to 12.
    Lying,
    /// Sits and howls: 24 mm high, y from -8 to 11.
    Howling,
}

/// Wolf large enough to carry a goblin, facing -Y, its belly over the origin and its paws at z = 0, in a spiked collar.
pub fn hound(cfg: &Cfg, pose: Hound) -> Manifold {
    let id = M3::ID;
    let e = |c: V3, r: V3| Ellipsoid(c, r, id);
    let tail = |ops: &mut Vec<Op>, p: [V3; 4]| {
        for (w, r) in p.windows(2).zip([[1.3, 1.5], [1.5, 1.4], [1.4, 0.7]]) {
            ops.push(add(Cone(w[0], w[1], r[0], r[1]), 0.5));
        }
    };
    let mut ops = Vec::new();
    // the ruff: center and radii; the head: center and turn; the neck
    let (ruff, size, head, turn, neck);
    match pose {
        Hound::Lying => {
            (ruff, size) = (v(0.0, -4.8, 6.0), v(3.7, 3.2, 3.9));
            (head, turn) = (v(0.0, -7.8, 10.2), rot(6.0, 0.0, 40.0));
            neck = [v(0.0, -4.8, 6.6), v(0.0, -7.3, 9.6)];
            ops.push(add(Cone(v(0.0, 5.2, 3.9), v(0.0, -3.4, 4.7), 3.5, 3.9), 0.0));
            ops.push(add(e(v(0.0, 6.4, 3.7), v(3.9, 3.7, 3.6)), 1.0));
            for q in [-1.0, 1.0] {
                ops.push(add(Cone(v(q * 2.5, -4.4, 4.2), v(q * 3.1, -5.6, 1.3), 1.7, 1.2), 0.8));
                ops.push(add(Cone(v(q * 3.1, -5.6, 1.2), v(q * 2.7, -9.4, 0.95), 1.15, 0.95), 0.4));
                ops.push(add(e(v(q * 2.7, -10.4, 0.75), v(1.25, 1.6, 0.95)), 0.4));
                ops.push(add(e(v(q * 3.5, 5.4, 3.1), v(1.8, 3.3, 3.0)), 0.6));
                ops.push(add(Cone(v(q * 4.2, 6.6, 1.0), v(q * 4.3, 1.8, 0.8), 1.05, 0.95), 0.5));
            }
            tail(&mut ops, [v(0.0, 9.2, 2.8), v(3.0, 10.6, 1.4), v(6.0, 8.6, 1.3), v(6.6, 4.8, 0.9)]);
        }
        Hound::Howling => {
            (ruff, size) = (v(0.0, -2.4, 11.2), v(3.4, 3.1, 3.7));
            (head, turn) = (v(0.0, -4.0, 17.2), rot(-52.0, 0.0, 0.0));
            neck = [v(0.0, -2.4, 12.0), v(0.0, -3.5, 16.0)];
            ops.push(add(Cone(v(0.0, 3.6, 4.6), v(0.0, -1.6, 10.6), 3.6, 3.3), 0.0));
            ops.push(add(e(v(0.0, 4.6, 3.6), v(4.0, 3.7, 3.6)), 1.0));
            for q in [-1.0, 1.0] {
                ops.push(add(Cone(v(q * 2.1, -2.9, 9.4), v(q * 2.3, -4.2, 4.8), 1.7, 1.2), 0.8));
                ops.push(add(Cone(v(q * 2.3, -4.2, 4.8), v(q * 2.3, -4.4, 0.9), 1.15, 0.95), 0.3));
                ops.push(add(e(v(q * 2.3, -5.3, 0.7), v(1.25, 1.7, 0.95)), 0.4));
                ops.push(add(e(v(q * 3.4, 3.4, 3.4), v(1.8, 3.3, 3.1)), 0.6));
                ops.push(add(Cone(v(q * 3.9, 4.6, 0.95), v(q * 3.9, -0.4, 0.75), 1.05, 0.95), 0.5));
            }
            tail(&mut ops, [v(0.0, 7.4, 1.8), v(2.8, 9.4, 1.3), v(5.6, 8.2, 1.2), v(6.6, 4.8, 0.9)]);
        }
    }
    ops.push(add(Ellipsoid(ruff, size, id), 1.0));
    ops.push(add(Cone(neck[0], neck[1], 2.8, 2.0), 0.8));
    // shaggy fur: locks that point backward and down, in rings round the ruff and in a crest over the back
    let r = cfg.r_feature(0.34);
    for (ring, back) in [(0, 0.25), (1, 0.75)] {
        for k in 0..13 {
            let a = 2.0 * PI * (k as f64 + 0.5 * ring as f64) / 13.0;
            let w = (1.0f64 - back * back).sqrt();
            let p = ruff + v(size[0] * w * a.cos(), size[1] * back, size[2] * w * a.sin()) * 0.93;
            ops.push(add(Cone(p, p + v(0.7 * a.cos(), 1.7, 0.7 * a.sin() - 0.5), 0.75, r), 0.15));
        }
    }
    let spine = match pose {
        Hound::Lying => [v(0.0, -2.4, 8.3), v(0.0, 7.4, 7.1)],
        Hound::Howling => [v(0.0, 1.4, 11.6), v(0.0, 7.6, 5.4)],
    };
    for k in 0..6 {
        let p = spine[0].lerp(spine[1], k as f64 / 5.0) - v(0.0, 0.0, 0.5);
        for q in [-1.0, 1.0] {
            ops.push(add(Cone(p + v(q * 0.7, 0.0, 0.0), p + v(q * 1.3, 1.9, 0.3), 0.8, r), 0.15));
        }
    }
    let (body, detail, _) = wolf::head_ops(cfg, head, turn, 1.0, 1.0, 1.0, if pose == Hound::Lying { 16.0 } else { 24.0 }, 0.05);
    ops.extend(body);
    ops.extend(detail);
    ops.extend(wolf::ear_ops(cfg, head, turn, 1.0));
    // collar
    let (c, d) = (neck[0].lerp(neck[1], 0.62), neck[1] - neck[0]);
    let mut band = vec![torus(2.35, cfg.pick(0.55, 0.65), 10, cfg.seg(32))];
    band.extend((0..9).map(|k| {
        let a = 2.0 * PI * k as f64 / 9.0;
        stake(cfg, v(2.0 * a.cos(), 2.0 * a.sin(), 0.0), v(4.0 * a.cos(), 4.0 * a.sin(), 0.0), 0.5)
    }));
    let m = &solid(field(cfg, &ops, cfg.pick(0.24, 0.3), 0.8)) + &along(&union(&band), c, c + d);
    &m ^ &bx(-20.0, 20.0, -20.0, 20.0, -0.4, 40.0)
}

/// Cooking pot of radius r with a wire handle, which it hangs by: the origin is the top of the handle, the bottom is
/// 2.55 r below it.
pub fn pot(cfg: &Cfg, r: f64) -> Manifold {
    let w = cfg.pick(0.75, 1.05);
    let prof = [
        [0.0, 0.0], [0.6 * r, 0.0], [r, 0.55 * r], [r, r], [0.8 * r, 1.35 * r], [0.95 * r, 1.6 * r], [0.95 * r, 1.75 * r],
        [0.95 * r - w, 1.75 * r], [0.95 * r - w, 1.4 * r], [0.0, 1.4 * r],
    ];
    let wire = cfg.pick(0.4, 0.55);
    let arc: Vec<V3> = (0..=8)
        .map(|k| {
            let a = PI * k as f64 / 8.0;
            v(0.8 * r * a.cos(), 0.0, 1.6 * r + (0.95 * r - wire) * a.sin())
        })
        .collect();
    (&lathe(cfg, &prof, 0.0, 0.0, 0.0, 40) + &chain(&arc, &[wire], 10)).translate(0.0, 0.0, -2.55 * r)
}

/// Alarm: a line from a to b that sags by `sag`, with n things that clatter hanging from it: pots, bones, a lid, a skull.
/// They reach 6 mm below the line.
pub fn alarm(cfg: &Cfg, a: V3, b: V3, sag: f64, n: usize) -> Manifold {
    let cord = cfg.pick(0.45, 0.6);
    let mut out = vec![walks_rope(cfg, a.0, b.0, sag, cord, 1.6)];
    for i in 0..n {
        let t = (i as f64 + 0.7) / (n as f64 + 0.4);
        let p = a + (b - a) * t - v(0.0, 0.0, 4.0 * sag * t * (1.0 - t));
        let hang = |l: f64| cyl(0.0, 0.0, -l, cord, l, 10);
        let m = match i % 4 {
            0 => union(&[hang(1.2), pot(cfg, 1.85).translate(0.0, 0.0, -0.5)]),
            1 => union(&[
                hang(1.6),
                bone(cfg, v(-0.5, 0.0, -1.2), v(-1.0, 0.0, -5.0), 0.5),
                bone(cfg, v(0.5, 0.0, -1.2), v(1.0, 0.0, -4.4), 0.5),
                sphere(0.95, 12).translate(0.0, 0.0, -1.2),
            ]),
            2 => union(&[hang(1.4), cyl_y(0.0, -2.9, 1.75, -0.5, 0.5, cfg.seg(28)), sphere(0.75, 12).translate(0.0, -0.6, -2.9)]),
            _ => union(&[hang(2.0), skull(cfg, 0.0, 0.0, -2.7, 2.7, 15.0)]),
        };
        out.push(at(&m, p));
    }
    union(&out)
}

/// Gate of pointed poles, hung at the origin: from x = 0 to w, its poles in front (y = 0) and its rails behind, h high from
/// z = 0. `spikes`: stakes that point outward (-Y) from it. The poles reach 0.8 mm below z = 0, into the mud.
pub fn gate(cfg: &Cfg, w: f64, h: f64, spikes: bool, rng: &mut Rng) -> Manifold {
    let n = (w / 2.5).round() as usize;
    let mut out = Vec::new();
    for i in 0..n {
        let x = w * (i as f64 + 0.5) / n as f64;
        out.push(stake(cfg, v(x, 0.0, -0.8), v(x + rng.uniform(-0.3, 0.3), 0.0, h + rng.uniform(-1.4, 1.2)), 0.95));
        if spikes && i % 2 == 1 {
            out.push(stake(cfg, v(x, 0.6, 0.45 * h), v(x, -3.6, 0.56 * h), 0.7));
        }
    }
    let (lo, hi) = (0.2 * h, 0.7 * h);
    for z in [lo, hi] {
        out.push(log(cfg, v(-0.6, 1.2, z), v(w + 0.2, 1.2, z + rng.uniform(-0.3, 0.3)), 0.95, rng));
    }
    out.push(log(cfg, v(0.8, 1.3, lo), v(w - 0.8, 1.3, hi), 0.8, rng));
    for (x, z) in [(1.4, lo), (w - 1.4, hi)] {
        out.push(tie(cfg, v(x, 1.2, z), v(1.0, 0.0, 0.0), 1.0));
    }
    union(&out)
}

/// Wall between pens: scrap boards on both sides of a core, 3 mm thick, l long on the origin along X, up to z = h, with a
/// row of stakes along its top.
pub fn pen_wall(cfg: &Cfg, l: f64, h: f64, rng: &mut Rng) -> Manifold {
    let e = l / 2.0;
    let mut out = vec![bx(-e, e, -0.65, 0.65, DEEP, h)];
    for turn in [0.0, 180.0] {
        out.push(boards(cfg, [-e, e], [DEEP, h - 0.2], rng, [0.4, 0.8], false).translate(0.0, -0.65, 0.0).rotate(0.0, 0.0, turn));
    }
    let n = (l / 3.6).round().max(1.0) as usize;
    for i in 0..n {
        let x = -e + l * (i as f64 + 0.5) / n as f64;
        out.push(stake(cfg, v(x, 0.0, h - 2.5), v(x + rng.uniform(-0.6, 0.6), 0.0, h + rng.uniform(2.2, 3.6)), 0.85));
    }
    union(&out)
}

/// Foot bridge of planks on two ropes from a to b (both at the same y, a.x < b.x), w wide, with a handrail of rope on each
/// side and a post at each corner that reaches `foot` below it. One plank is missing.
pub fn rope_bridge(cfg: &Cfg, a: V3, b: V3, w: f64, sag: f64, foot: f64, rng: &mut Rng) -> Manifold {
    let r = cfg.pick(0.5, 0.65);
    let on = |t: f64| a + (b - a) * t - v(0.0, 0.0, 4.0 * sag * t * (1.0 - t));
    let (y, up) = (v(0.0, w / 2.0 - 0.7, 0.0), v(0.0, 0.0, 4.6));
    let mut out = Vec::new();
    for q in [-1.0, 1.0] {
        let side = y * q;
        out.push(walks_rope(cfg, (a + side).0, (b + side).0, sag, r, 1.6));
        out.push(walks_rope(cfg, (a + side + up).0, (b + side + up).0, sag, r, 1.6));
        for t in [0.28, 0.5, 0.72] {
            out.push(chain(&[on(t) + side, on(t) + side + up], &[cfg.pick(0.4, 0.55)], 10));
        }
        for p in [a, b] {
            out.push(stake(cfg, p + side - v(0.0, 0.0, foot), p + side + up + v(0.0, 0.0, 2.4), 0.95));
            out.push(tie(cfg, p + side + up, v(0.0, 0.0, 1.0), 0.95));
        }
    }
    let n = ((b - a).len() / 2.1).round() as usize;
    for i in 0..n {
        if i != 2 * n / 3 {
            let p = on((i as f64 + 0.5) / n as f64);
            let (e, k) = (w / 2.0 + rng.uniform(-0.1, 0.7), w / 2.0 + rng.uniform(-0.1, 0.7));
            out.push(at(&bx(-0.8, 0.8, -e, k, -0.45, 0.65).rotate(0.0, 0.0, rng.uniform(-5.0, 5.0)), p));
        }
    }
    union(&out)
}

/// Rowing boat lying upside down on z = 0, solid, its keel up: l long along X with the bow at +X, 2 w wide, h high. A hole
/// in its side is covered with a sheet of iron.
pub fn boat(cfg: &Cfg, l: f64, w: f64, h: f64, rng: &mut Rng) -> Manifold {
    let n = cfg.choose(16, 12);
    // width and height of the section at t = -1 (stern) to 1 (bow)
    let shape = |t: f64| [if t < 0.0 { 1.0 - 0.14 * t * t } else { 1.0 - 0.9 * t.powf(2.2) }, 1.0 - 0.16 * t * t];
    let rows: Vec<(f64, [f64; 2])> = (0..=n).map(|i| 2.0 * i as f64 / n as f64 - 1.0).map(|t| (t * l / 2.0, shape(t))).collect();
    let disc = |&(x, [a, b]): &(f64, [f64; 2])| {
        let p = [[-w * a, 0.0], [w * a, 0.0], [0.72 * w * a, 0.5 * h * b], [0.0, h * b], [-0.72 * w * a, 0.5 * h * b]];
        prism(&p, x - 0.01, x + 0.01)
    };
    let mut out: Vec<Manifold> = rows.windows(2).map(|r| hull(&[disc(&r[0]), disc(&r[1])])).collect();
    // edges of the strakes, and the keel
    let line = |y: f64, z: f64, r: f64| {
        let pts: Vec<V3> = rows.iter().map(|&(x, [a, b])| v(x, y * w * a, z * h * b)).collect();
        chain(&pts, &[r], 10)
    };
    let r = cfg.pick(0.45, 0.6);
    for q in [-1.0, 1.0] {
        out.extend([line(q * 0.99, 0.06, r + 0.1), line(q * 0.86, 0.26, r), line(q * 0.72, 0.5, r), line(q * 0.36, 0.75, r)]);
    }
    out.push(line(0.0, 1.0, 0.8));
    let pitch = (0.5 * h).atan2(0.72 * w).to_degrees();
    out.push(iron_plate(cfg, 5.6, 4.2, rng).rotate(pitch - 90.0, 0.0, 0.0).translate(-0.12 * l, -0.36 * w, 0.75 * h));
    union(&out)
}

/// Heap of stolen junk about r in radius on the ground: a cart wheel, a cask, a dented shield, a pot, a boot, planks, bones,
/// and a rat on top.
pub fn junk_heap(cfg: &Cfg, r: f64, rng: &mut Rng) -> Manifold {
    let h = 0.5 * r;
    let on = |x: f64, y: f64| h * (1.0 - x * x - y * y).max(0.0).sqrt();
    let put = |m: &Manifold, x: f64, y: f64, dz: f64| m.translate(x * r, y * r, on(x, y) + dz);
    let mut out = vec![&sphere(1.0, cfg.seg(28)).scale(r, r, h) ^ &bx(-r, r, -r, r, -0.6, h)];
    out.push(put(&wheel(cfg, 0.0, 0.0, -2.2, 0.72 * r, 7).rotate(0.0, 24.0, 35.0), -0.3, 0.3, 0.0));
    out.push(put(&barrel(cfg, 0.0, 0.0, -1.6, 0.36 * r, 0.95 * r).rotate(58.0, 0.0, 30.0), 0.42, 0.3, 0.0));
    out.push(put(&round_shield(cfg, 0.46 * r).rotate(-35.0, 0.0, 20.0), 0.2, -0.5, 0.2));
    let p = 0.33 * r;
    out.push(put(&pot(cfg, p).rotate(0.0, 28.0, 0.0), -0.5, -0.42, 2.2 * p));
    let boot = union(&[cyl(0.0, 0.0, 0.0, 0.8, 2.6, 14), hull(&[sphere(0.85, 14), sphere(0.65, 14).translate(0.0, -1.7, -0.1)])]);
    out.push(put(&boot, 0.62, -0.12, 0.3));
    for (x, y, a) in [(-0.1, 0.62, 100.0), (0.2, 0.55, 60.0), (-0.62, 0.0, 170.0)] {
        let a = f64::to_radians(a);
        let c = v(x * r, y * r, on(x, y) - 1.2);
        let plank = bx(-0.7, 0.7, -0.5, 0.5, 0.0, rng.uniform(1.1, 1.5) * r);
        out.push(along(&plank, c, c + v(0.4 * a.cos(), 0.4 * a.sin(), 1.0)));
    }
    for (x, y, a) in [(0.05, -0.8, 10.0), (-0.75, -0.2, 80.0), (0.75, 0.2, 60.0)] {
        let d = v(f64::to_radians(a).cos(), f64::to_radians(a).sin(), 0.0) * 1.7;
        let c = v(x * r, y * r, on(x, y) + 0.1);
        out.push(bone(cfg, c - d, c + d, 0.52));
    }
    out.push(rat(cfg, 0.0, 0.0, h, 200.0, 0.75));
    union(&out)
}

/// Roof mass of a hut with inner half sizes hx, hy: `outer`, which lies on the walls at z1, and a filling that starts `d`
/// below z1 between the walls, less a hollow that rises from all four walls to the point (x, 0, z1 + up).
pub fn hollowed(outer: &Manifold, [hx, hy]: [f64; 2], z1: f64, d: f64, [x, up]: [f64; 2]) -> Manifold {
    let fill = bx(-hx - 0.3, hx + 0.3, -hy - 0.3, hy + 0.3, z1 - d, z1 + 0.3);
    let hollow = hull(&[bx(-hx, hx, -hy, hy, z1 - d - 0.02, z1 - d), bx(x - 0.3, x + 0.3, -0.5, 0.5, z1 + up - 0.02, z1 + up)]);
    diff(&union(&[outer.clone(), fill]), &[hollow])
}

/// Head of a goblin, 3 mm high, its mouth wide open. It faces -Y with the origin in the middle. It laughs with its eyes
/// shut, or it stares in terror. `ears`: middle and tip of the right ear, mirrored for the left one.
pub fn goblin_head(cfg: &Cfg, laughs: bool, ears: [V3; 2]) -> Manifold {
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let mut out = vec![
        e([0.0, 0.0, 0.0], [1.65, 1.5, 1.5]),
        e([0.0, -0.7, -0.95], [0.95, 0.8, 0.8]),
        chain(&[v(0.0, -1.3, -0.05), v(0.0, -2.3, -0.35)], &[0.5, cfg.pick(0.4, 0.5)], 12),
    ];
    let mouth = if laughs { [0.62, 0.45, 0.42] } else { [0.42, 0.45, 0.5] };
    let mut cut = vec![e([0.0, -1.6, -1.1], mouth)];
    for q in [-1.0, 1.0] {
        let side = |p: V3| v(q * p[0], p[1], p[2]);
        out.push(chain(&[v(q * 1.2, 0.2, 0.0), side(ears[0]), side(ears[1])], &[0.85, 0.65, cfg.pick(0.35, 0.55)], 12));
        if laughs {
            let lid = [v(q * 0.4, -1.38, 0.45), v(q * 0.75, -1.2, 0.75), v(q * 1.1, -1.05, 0.45)];
            cut.push(chain(&lid, &[cfg.pick(0.2, 0.3)], 8));
        } else {
            out.push(sphere(0.52, 14).translate(q * 0.7, -1.2, 0.55));
            cut.push(sphere(cfg.pick(0.22, 0.3), 10).translate(q * 0.7, -1.72, 0.55));
        }
    }
    diff(&union(&out), &cut)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    /// Each part is one closed body at both print targets, and keeps within the space the buildings leave for it.
    #[test]
    fn parts_are_one_body() {
        let mut wrong = Vec::new();
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let rng = &mut Rng::new(193);
            let parts = [
                ("lying", hound(cfg, Hound::Lying), [-8.5, -12.8, -0.5, 8.5, 12.3, 15.0]),
                ("howling", hound(cfg, Hound::Howling), [-8.5, -10.0, -0.5, 8.5, 12.0, 24.5]),
                ("pot", pot(cfg, 1.9), [-2.1, -2.0, -4.9, 2.1, 2.0, 0.1]),
                ("alarm", alarm(cfg, v(0.0, 0.0, 30.0), v(24.0, 0.0, 30.0), 1.4, 5), [-0.7, -2.0, 22.0, 24.7, 2.0, 30.7]),
                ("gate", gate(cfg, 12.0, 14.0, true, rng), [-0.7, -3.8, -0.9, 12.4, 3.1, 15.3]),
                ("pen_wall", pen_wall(cfg, 26.0, 13.0, rng), [-13.7, -2.0, 0.9, 13.7, 2.0, 16.7]),
                (
                    "rope_bridge",
                    rope_bridge(cfg, v(-11.0, 0.0, 30.0), v(11.0, 0.0, 29.0), 5.4, 1.5, 4.0, rng),
                    [-12.8, -4.0, 24.9, 12.8, 4.0, 37.1],
                ),
                ("boat", boat(cfg, 16.0, 8.0, 7.5, rng), [-8.9, -8.8, -0.7, 8.9, 8.8, 8.4]),
                ("junk_heap", junk_heap(cfg, 4.4, rng), [-6.5, -6.5, -0.7, 6.5, 6.5, 9.0]),
            ];
            for (name, m, room) in parts {
                m.status().unwrap();
                let bodies: Vec<f64> = m.decompose().iter().map(Manifold::volume).filter(|x| *x > 0.01).collect();
                if bodies.len() != 1 {
                    wrong.push(format!("{name}, fdm {fdm}: bodies {bodies:?}"));
                }
                let b = bounds(&m);
                if (0..3).any(|i| b[i] < room[i] || b[i + 3] > room[i + 3]) {
                    wrong.push(format!("{name}, fdm {fdm}: {b:.1?} outside {room:?}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// The wolves in print quality: their finer grid could part a tooth or a lock of fur that the draft joins.
    #[test]
    fn wolves_are_one_body_in_print_quality() {
        for (fdm, pose) in [(false, Hound::Lying), (false, Hound::Howling), (true, Hound::Lying), (true, Hound::Howling)] {
            let m = hound(&Cfg { fdm, ..Cfg::default() }, pose);
            let bodies: Vec<f64> = m.decompose().iter().map(Manifold::volume).filter(|x| *x > 0.01).collect();
            assert_eq!(bodies.len(), 1, "fdm {fdm}: {bodies:?}");
            assert!(m.num_tri() < 200_000, "fdm {fdm}: {} triangles", m.num_tri());
        }
    }
}
