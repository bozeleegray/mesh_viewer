//! Venomous Snake (#1092), Tiny beast on a 25 mm base: a cobra risen from a snake charmer's basket. The charmer has run out of
//! a slipper and left the show to a mouse in a turban, which stands on the lid of the basket and plays the gourd pipe; the
//! cobra is spellbound. A second mouse has taken the slipper for its box seat. The mice are well over life size so that
//! they print.
use crate::bases::{base_dims, stones};
use crate::geom::{interp, rot, smoothstep, v, M3, UP, V3};
use crate::kits::folk::{at, finish, mouse};
use crate::kits::fur::catmull;
use crate::kits::limbs::limb;
use crate::kits::monster::vrock::scaled;
use crate::kits::place::{Disc, Local};
use crate::kits::sculpt::{ground, step};
use crate::kits::serpent::Serpent;
use crate::kits::snake;
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Field, Func, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const SEED: u64 = 10921;
/// Axis of the basket.
const BASKET: (f64, f64) = (0.6, 3.0);
/// Outer radius of the basket at a height.
const WALL: ([f64; 6], [f64; 6]) = ([0.0, 1.2, 3.4, 5.6, 6.8, 7.6], [4.4, 5.1, 5.6, 5.25, 4.85, 4.75]);
/// Size of the snake's head against that of the kit.
const HEAD: f64 = 1.05;

/// Point at a distance and an angle (degrees, 0 to its left, 90 to the back) from the axis of the basket.
fn round_basket(r: f64, deg: f64, z: f64) -> V3 {
    let a = deg.to_radians();
    at(BASKET.0 + r * a.cos(), BASKET.1 + r * a.sin(), z)
}

/// Coin with a sunken ring on its upper face.
fn coin(cfg: &Cfg, c: V3, axis: V3, r: f64) -> Vec<Op> {
    let (n, t) = (axis.unit(), cfg.pick(0.4, 0.52));
    let mut ops = vec![add(Disc::new(c - n * t, c + n * t, r, r), 0.04)];
    if !cfg.fdm {
        ops.push(sub(Ring(c + n * (t + 0.03), n, r * 0.68, 0.13), 0.03));
    }
    ops
}

// ------------------------------------------------------------------ the bazaar

/// Paving with the charmer's rug: a groove along its border, a lattice in the middle, fringes at both ends.
fn floor(cfg: &Cfg) -> Op {
    let r_top = base_dims(DIAM).2;
    let paving = stones(3.6, SEED, 0.4, 0.35);
    let turn = rot(0.0, 0.0, -7.0);
    let (cut, line, thread) = (cfg.pick(0.16, 0.22), cfg.pick(0.17, 0.26), cfg.pick(0.95, 1.45));
    let groove = move |d: f64| cut * smoothstep(line * 1.6, line * 0.6, d.abs());
    ground(base_dims(DIAM).1, r_top, 1.3, move |x, y| {
        let V3([a, b, _]) = turn.inv(v(x, y, 0.0));
        let (ea, eb) = (a.abs() - 6.5, b.abs() - 7.9);
        let e = ea.max(eb); // below 0 on the rug
        let stone = 0.12 + paving(x, y);
        let mut rug = 0.66 - groove(e + 0.65) - groove(e + 1.7);
        if e < -1.9 {
            let cell = |q: f64| (q / 2.6 - (q / 2.6).round()) * 2.6 / 2f64.sqrt();
            rug -= groove(cell(a + b)).max(groove(cell(a - b)));
        }
        let fringe = if ea < 0.0 { 0.5 * step(1.15, 0.95, eb) * step(-0.25, 0.25, (a * TAU / thread).sin()) } else { 0.0 };
        let on = step(0.12, -0.12, e);
        stone.max(fringe) * (1.0 - on) + rug * on
    })
}

/// Wicker basket with a braided rim and two loops to carry it, hollow at the top for the coils.
fn basket(cfg: &Cfg) -> Vec<Op> {
    let (n, row, amp) = (cfg.pick(16.0, 11.0), cfg.pick(0.95, 1.27), cfg.pick(0.3, 0.36));
    let c = round_basket(0.0, 0.0, 0.0);
    // the canes run over and under the uprights in turn
    let wicker = move |p: V3| {
        let q = p - c;
        let (r, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let level = (q[2] / row).floor();
        let cane = (PI * (q[2] / row - level)).sin();
        let over = 0.55 + 0.45 * (a * n / 2.0 + PI * level).cos();
        let side = r - interp(q[2], &WALL.0, &WALL.1) - amp * cane * over;
        (0.7 * side).max(q[2] - 7.6).max(-0.5 - q[2])
    };
    let mut ops = vec![
        add(Func(wicker, c - v(6.3, 6.3, 0.6), c + v(6.3, 6.3, 7.8)), 0.1),
        sub(Disc::new(c + UP * 5.7, c + UP * 9.0, 3.9, 4.0), 0.1),
    ];
    // rim of two canes twisted together
    let braid = move |p: V3| {
        let q = p - c;
        0.09 * (12.0 * q[1].atan2(q[0]) + (q[2] - 7.6).atan2(q[0].hypot(q[1]) - 4.6)).cos()
    };
    ops.push(add(Displace(Ring(c + UP * 7.6, UP, 4.6, 0.55), braid, 0.09), 0.05));
    for deg in [165.0, 285.0] {
        let r = cfg.pick(0.38, 0.52);
        let (a, b) = (round_basket(4.8, deg - 13.0, 6.0), round_basket(4.8, deg + 13.0, 6.0));
        let (m, n) = (round_basket(6.3, deg - 8.0, 5.6), round_basket(6.3, deg + 8.0, 5.6));
        ops.push(add(limb(&[a, m, n, b], &[r, r], 6), 0.1));
    }
    ops
}

/// Lid of the basket, which serves as the stage.
fn lid(cfg: &Cfg, c: V3) -> Vec<Op> {
    let top = c + UP * 1.25;
    let mut ops = vec![add(Disc::new(c + UP * 0.2, top, 3.05, 3.05), 0.06), add(Ring(c + UP * 0.85, UP, 2.95, cfg.pick(0.42, 0.52)), 0.05)];
    for r in [0.75, 1.5, 2.25] {
        ops.push(sub(Ring(top + UP * 0.05, UP, r, cfg.pick(0.17, 0.26)), 0.04));
    }
    ops
}

/// The slipper the charmer ran out of, its toe curled up. It points along local -y.
fn slipper(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let r = cfg.pick(0.42, 0.52);
    let mut ops = vec![
        add(l.ell([0.0, 1.5, 1.4], [1.65, 2.05, 1.75]), 0.0), // heel
        add(l.ell([0.0, -1.3, 0.95], [1.55, 2.4, 1.15]), 0.4), // toe
        add(l.tube(&[[0.0, -2.8, 0.75], [0.0, -4.0, 0.95], [0.0, -4.55, 1.9], [0.0, -4.0, 2.75], [0.0, -3.3, 2.45]], &[0.85, 0.65, 0.52, r, r]), 0.2),
        add(l.sphere([0.0, -3.3, 2.4], cfg.pick(0.56, 0.62)), 0.05), // bell
        sub(l.ell([0.0, 1.2, 2.75], [1.1, 1.75, 1.8]), 0.1),
        add(l.ell([0.0, 0.2, 0.2], [1.5, 3.4, 0.42]), 0.08), // sole
    ];
    for (y, z) in [(-2.3, 2.0), (-1.65, 2.09), (-1.0, 2.09)] {
        ops.push(add(l.sphere([0.0, y, z], cfg.pick(0.3, 0.4)), 0.04)); // beads on the toe cap
    }
    ops
}

/// The charmer's water jug.
fn jug(cfg: &Cfg, c: V3) -> Vec<Op> {
    let r = cfg.pick(0.38, 0.52);
    let side = v(-0.35, -0.94, 0.0);
    vec![
        add(Ellipsoid(c + UP * 1.75, v(1.75, 1.75, 1.75), M3::ID), 0.0),
        add(Cone(c, c + UP * 0.6, 1.15, 1.2), 0.15),
        add(Cone(c + UP * 3.0, c + UP * 4.3, 0.85, 0.8), 0.25),
        add(Ring(c + UP * 4.55, UP, 0.78, cfg.pick(0.36, 0.42)), 0.08),
        sub(Cone(c + UP * 4.2, c + UP * 5.6, 0.42, 0.55), 0.05),
        add(limb(&[c + UP * 4.3 + side * 0.8, c + UP * 4.2 + side * 1.75, c + UP * 3.1 + side * 2.0, c + UP * 2.1 + side * 1.5], &[r, r], 5), 0.08),
        sub(Ring(c + UP * 2.6, UP, 1.6, cfg.pick(0.14, 0.24)), 0.05),
    ]
}

// ------------------------------------------------------------------ the cobra

/// The way the snake looks: down at the player.
fn gaze() -> V3 {
    v(-0.42, -0.84, -0.34).unit()
}

/// Its body from the tail to the neck: up the outside of the basket, over the rim, once round inside, and up.
fn body(cfg: &Cfg, f: &mut Field) -> Vec<V3> {
    let coil = [
        (8.0, -20.0, 0.95), (7.4, -5.0, 1.05), (6.25, 8.0, 2.3), (6.1, 22.0, 4.6), (5.6, 34.0, 7.0), (5.0, 46.0, 9.1), (3.6, 66.0, 8.8),
        (2.75, 100.0, 7.7), (2.65, 150.0, 6.8), (2.65, 205.0, 6.6), (2.65, 260.0, 6.6), (2.6, 315.0, 6.7), (2.4, 360.0, 7.2), (1.6, 405.0, 8.8),
        (0.95, 440.0, 11.0),
    ];
    let mut ctrl: Vec<V3> = coil.iter().map(|&(r, a, z)| round_basket(r, a, z)).collect();
    ctrl.extend([at(0.55, 4.9, 13.2), at(0.2, 5.1, 15.8), at(-0.1, 4.2, 18.3), at(-0.45, 2.6, 20.4), at(-0.75, 1.2, 21.4), at(-1.0, 0.3, 21.5)]);
    let (line, u) = catmull(&ctrl, 260);
    let tail = cfg.r_haft(0.42);
    let r: Vec<f64> = u.iter().map(|&t| interp(t, &[0.0, 0.1, 0.22, 0.36, 0.6, 0.75, 0.9, 1.0], &[tail, tail.max(0.6), 0.88, 1.15, 1.22, 1.12, 0.98, 0.95])).collect();
    // its back: away from the basket where the tail hangs down, up in the coil, to the rear along the neck
    let (p, rear) = (line.clone(), -gaze().with_z(0.0).unit());
    let back = move |t: f64| {
        let q = p[((t * (p.len() - 1) as f64).round() as usize).min(p.len() - 1)];
        let z = q[2] - base_dims(DIAM).1;
        if t > 0.5 {
            return UP.lerp(rear, smoothstep(8.0, 11.0, z));
        }
        let out = (q - round_basket(0.0, 0.0, z)).with_z(0.0).unit();
        UP.lerp(out, smoothstep(0.32, 0.25, t) * smoothstep(1.2, 3.0, z))
    };
    f.add(Serpent::new(cfg, line.clone(), r, 0.0, back), 0.05);
    line
}

/// Spread hood, cupped to the front, with ribs, and the spectacles on its back.
fn hood(cfg: &Cfg, f: &mut Field, line: &[V3]) {
    let mid = at(0.0, 0.0, 15.9)[2];
    let i = line.iter().rposition(|p| p[2] < mid).unwrap_or(line.len() / 2).clamp(3, line.len() - 4);
    let (c, axis) = (line[i], (line[i + 3] - line[i - 3]).unit());
    let front = gaze().perp(axis);
    let side = axis.cross(front);
    let (w, len, th, ribs) = (3.5, 7.4, cfg.pick(0.52, 0.66), cfg.pick(0.12, 0.0));
    let shape = move |p: V3| {
        let V3([x, y, z]) = M3([side, front, axis]).inv(p - c);
        let t = z / (0.5 * len);
        let half = w * (1.0 - t * t).clamp(1e-4, 1.0).sqrt() * (1.0 + 0.18 * t); // broader near the head
        let y = y - 0.15 * x * x / w - 0.2;
        let rib = ribs * (0.5 + 0.5 * (TAU * z + 0.9 * x.abs()).cos()) * smoothstep(0.6, 1.4, x.abs());
        let e = (x.abs() - (half - th)).max(0.0).hypot(y) - th;
        (e + rib).max(z.abs() - 0.5 * len) * 0.75
    };
    let reach = side.abs() * (w * 1.3) + front.abs() * 1.9 + axis.abs() * (0.5 * len + 0.1);
    f.apply_ops(&[add(Func(shape, c - reach, c + reach), 0.35)]);
    let mut marks = Vec::new();
    let (r, t) = (cfg.pick(0.62, 0.72), cfg.pick(0.2, 0.3));
    for s in [-1.0, 1.0] {
        if let Some(q) = f.surface_point(c + side * (s * 1.75) + axis * 0.9, -front, 3.0) {
            marks.push(add(Ring(q, front, r, t), 0.05));
            marks.push(add(Sphere(q + front * 0.05, t * 1.1), 0.05));
        }
    }
    // the bow between the two rings
    let bow: Vec<V3> = [(-1.4, 0.35), (-0.8, -0.7), (0.0, -1.15), (0.8, -0.7), (1.4, 0.35)]
        .iter()
        .filter_map(|&(x, z)| f.surface_point(c + side * x + axis * z, -front, 3.0))
        .collect();
    if bow.len() > 2 {
        marks.push(add(limb(&bow, &[t, t], 5), 0.05));
    }
    f.apply_ops(&marks);
}

/// The head, mouth shut, tongue out, eyes wide. Returns the height of its crown.
fn head(cfg: &Cfg, f: &mut Field, line: &[V3]) -> Option<f64> {
    let n = line.len();
    let (fwd, end, along) = (gaze(), line[n - 1], (line[n - 1] - line[n - 4]).unit());
    let up = UP.perp(fwd);
    let side = up.cross(fwd);
    let c = end + fwd * HEAD;
    let mut h = snake::head(cfg, V3::default(), fwd, up, side, 0.0);
    h.detail.drain(..2 * h.fangs[0].len() + 2); // fangs and glottis: not to be seen in a shut mouth
    h.body.push(add(Ellipsoid(fwd * 1.4 - up * 0.12, v(0.85, 0.42, 2.0), M3([side, up, fwd])), 0.1));
    for s in [-1.0, 1.0] {
        // spellbound: large round eyes with a ring in them
        let eye = h.upper(s * 1.02, 0.42, 1.28);
        let out = (eye - h.upper(0.0, 0.25, 1.1)).unit();
        h.detail.push(add(Sphere(eye, 0.64), 0.05));
        if !cfg.fdm {
            h.detail.push(sub(Ring(eye + out * 0.54, out, 0.34, 0.11), 0.03));
        }
    }
    let tongue = h.upper(0.0, -0.25, 2.8);
    let mut ops = vec![add(Cone(end - along * 0.4, c - fwd * 0.2, 0.97, 0.95 * HEAD), 0.3)];
    ops.extend(scaled(h.body, c, HEAD));
    ops.extend(scaled(h.detail, c, HEAD));
    if !cfg.fdm {
        let (a, r) = (c + tongue * HEAD, 0.3);
        let (d, m) = (fwd - up * 0.1, a + (fwd - up * 0.1) * 2.2);
        ops.push(add(limb(&[a, a.lerp(m, 0.5) + up * 0.12, m], &[r * 1.1, r, r], 5), 0.08));
        for s in [-1.0, 1.0] {
            let fork = [m, m + d * 0.55 + side * (s * 0.28) + up * 0.1, m + d * 1.0 + side * (s * 0.62) + up * 0.32];
            ops.push(add(limb(&fork, &[r, r, r * 0.95], 3), 0.05));
        }
    }
    let grow = cfg.pick(0.04, 0.14); // thin jaws, brows and forks up to the least that prints
    for op in ops.iter_mut().filter(|op| !op.cut) {
        let thin = std::mem::replace(&mut op.prim, Box::new(Sphere(c, 0.0)));
        op.prim = Box::new(Displace(thin, move |_: V3| -grow, grow));
    }
    f.apply_ops(&ops);
    f.surface_point(c, UP, 4.0).map(|p| p[2] - base_dims(DIAM).1)
}

// ------------------------------------------------------------------ the mice

/// The player: a mouse in a turban, the gourd of its pipe between its paws.
fn player(cfg: &Cfg, stage: V3) -> Vec<Op> {
    let l = Local::new(stage + UP * 1.2, rot(0.0, 0.0, 120.0), 1.75); // turned to the snake
    let mut ops = mouse(cfg, &l, &[[0.0, 0.7, 0.3], [0.6, 1.25, 0.18], [1.2, 0.9, 0.12], [1.3, 0.1, 0.12]]);
    let r = cfg.pick(0.19, 0.3);
    ops.push(add(l.cone([0.0, -0.86, 1.26], [0.0, -1.12, 0.85], r, r), 0.05)); // mouthpiece
    ops.push(add(l.ell([0.0, -1.05, 0.76], [0.42, 0.42, 0.4]), 0.05)); // gourd
    for s in [-1.0, 1.0] {
        ops.push(add(l.cone([s * 0.14, -1.2, 0.68], [s * 0.24, -2.05, 0.45], r, r + 0.03), 0.04));
    }
    ops.push(add(l.ell([0.0, 0.08, 2.16], [0.56, 0.6, 0.34]), 0.05)); // turban
    ops.push(add(l.ell([0.0, 0.08, 2.44], [0.34, 0.36, 0.24]), 0.05));
    if !cfg.fdm {
        ops.push(sub(Ring(l.p(0.0, 0.08, 2.32), l.dir(0.25, 0.1, 1.0), 0.8, 0.11), 0.04));
    }
    ops.push(add(l.sphere([0.0, -0.46, 2.3], cfg.pick(0.17, 0.3)), 0.03)); // its jewel
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let r = base_dims(DIAM).0;
    let mut f = Field::new(at(-r, -r, -0.7), at(r, r, 24.5), cfg.vox(0.1));
    f.apply_ops(&[floor(cfg)]);
    f.apply_ops(&basket(cfg));
    let stage = at(-4.9, -6.0, 0.2);
    f.apply_ops(&lid(cfg, stage));
    f.apply_ops(&jug(cfg, at(-7.7, 4.4, 0.0)));
    let shoe = Local::new(at(5.8, -5.8, 0.4), rot(0.0, 0.0, -45.0), 1.0);
    f.apply_ops(&slipper(cfg, &shoe));
    let line = body(cfg, &mut f);
    hood(cfg, &mut f, &line);
    let top = head(cfg, &mut f, &line).ok_or("no head")?;
    f.apply_ops(&player(cfg, stage));
    // the audience, turned to the stage
    let seat = Local::new(shoe.p(0.0, 1.1, 0.95), rot(0.0, 0.0, -80.0), 1.35);
    f.apply_ops(&mouse(cfg, &seat, &[[0.0, 0.6, 0.4], [0.2, 0.7, 0.9]]));
    let mut coins = Vec::new();
    for (x, y, z, tx, ty) in [(-0.7, -8.8, 0.85, 6.0, -8.0), (0.4, -6.4, 0.85, -7.0, 5.0), (0.9, -7.6, 1.3, 24.0, 12.0), (-9.6, -0.6, 0.6, 8.0, 10.0)] {
        coins.extend(coin(cfg, at(x, y, z), rot(tx, ty, 0.0) * UP, 1.15));
    }
    f.apply_ops(&coins);
    figure(finish(cfg, f, DIAM)?, &[("top", top)])
}
