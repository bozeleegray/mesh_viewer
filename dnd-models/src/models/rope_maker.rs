//! Rope Maker (#1737), Medium NPC, 25 mm base: an old hand of the ropewalk leaning back against three strands, both fists
//! on the bar of the laying top. The strands run from the hooks of the strand board into the grooves of the top; the laid
//! rope leaves it past his right hip and falls onto the coil behind him. Combed hemp is wound round his waist, and a gull
//! on the hemp bale has got hold of its loose end. Knitted cap, moustache and beard, jerkin, rolled sleeves, leather palm
//! guards, knife. Base: boards of the walk, strand board, coil, bale, tar bucket with its brush, a hackle with hemp in it.
//! In his own frame (`man`) he faces -y, toward the strand board; x > 0 is his left side.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, modulo, rot, v, M3, UP, V3};
use crate::kits::figure::{arm_ops, grip_ops_end, head_ops};
use crate::kits::sculpt::*;
use crate::noise::Noise2;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const H: f64 = 3.2; // base_dims(DIAM).1
const FLOOR: f64 = 0.3;
const SIDES: [f64; 2] = [-1.0, 1.0];
/// Where he stands and where the post of the strand board does.
const STAND: (f64, f64) = (-1.6, 2.4);
const POST: (f64, f64) = (6.6, -7.0);
/// Center of the laying top in his frame, and of the coil.
const TOP: V3 = v(0.0, -4.5, 10.8);
const COIL: V3 = v(-3.9, 4.4, 0.0);
const HS: f64 = 1.08;

/// Point over the base top.
fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}
/// His frame: origin on the floor under the hips, -y toward the strand board.
fn man() -> Local {
    let (dx, dy) = (POST.0 - STAND.0, POST.1 - STAND.1);
    Local::new(at(STAND.0, STAND.1, 0.0), rot(0.0, 0.0, dx.atan2(-dy).to_degrees()), 1.0)
}
/// Trunk, leaning back from the hips.
fn trunk() -> Local {
    let f = man();
    Local::new(f.p(0.0, 0.4, 7.4), f.r * rot(-20.0, 0.0, 0.0), 1.0)
}
/// Strand board: its third axis points at him.
fn board() -> Local {
    let f = man();
    Local::new(at(POST.0, POST.1, 12.9), f.r * M3([v(-1.0, 0.0, 0.0), UP, v(0.0, 1.0, 0.0)]), 1.0)
}
/// Laying top: its third axis points at the strand board, its second up.
fn top() -> Local {
    let c = man().at(TOP);
    Local::new(c, basis(board().c - c, UP), 1.0)
}
/// The three hooks and grooves, as directions seen along the strands.
fn spoke(k: usize) -> (f64, f64) {
    let a = PI / 2.0 + k as f64 * TAU / 3.0;
    (a.cos(), a.sin())
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, _, r_top) = base_dims(DIAM);
    let mut o = vec![walk(r_top)];
    strand_board(cfg, &mut o);
    coil(cfg, &mut o);
    bucket(cfg, &mut o);
    hackle(cfg, &mut o);
    legs(cfg, &mut o);
    torso(cfg, &mut o);
    arms(cfg, &mut o);
    head(cfg, &mut o);
    laying_top(cfg, &mut o);
    bale_and_gull(cfg, &mut o);
    Ok(finish(cfg, DIAM, 0.1, cfg.pick(0.05, 0.12), &o)?.into())
}

// ---------------------------------------------------------------- base
/// Boards of the walk, laid along the strands, with nails and trodden fiber.
fn walk(r_top: f64) -> Op {
    let (n1, n2) = (Noise2::new(1.0, 1737), Noise2::new(3.0, 1738));
    let f = man();
    ground(H, r_top, 0.9, move |x, y| {
        const W: f64 = 2.7;
        let q = f.local(at(x, y, 0.0));
        let (x, y) = (q[1], q[0]);
        let i = ((y + 0.4) / W).floor();
        let y0 = y + 0.4 - (i + 0.5) * W;
        let x0 = modulo(x + 5.3 * (i * 2.4).sin(), 14.0) - 7.0;
        let gap = (W / 2.0 - y0.abs()).min(7.0 - x0.abs());
        let grain = 0.05 * n1.at(x * 0.35 + i * 7.0, y * 3.2) + 0.03 * (y0 * 9.0 + 1.6 * n2.at(x * 0.6, i * 4.0)).sin();
        let nail = bump((7.0 - x0.abs() - 0.6).hypot(y0.abs() - 0.7), 0.4) * 0.17;
        FLOOR + 0.07 * (i * 5.1).sin() + grain + nail - 0.42 * bump(gap, 0.36)
    })
}

/// Rope laid of three strands along a line (a smooth, thicker one on FDM where it is thin).
fn rope(cfg: &Cfg, line: &[V3], r: f64, o: &mut Vec<Op>) {
    if cfg.fdm && r < 0.6 {
        return o.push(add(Tube::new(line, &vec![r.max(0.5); line.len()], true), 0.05));
    }
    o.push(add(Tube::new(line, &vec![0.74 * r; line.len()], true), 0.04));
    let n = line.len();
    let mut run = 0.0;
    // the frame is carried along the line, so that the lay does not jump where the line turns
    let mut side = v(0.31, 0.22, 0.93);
    let frames: Vec<(M3, f64)> = (0..n).map(|i| {
        run += if i > 0 { (line[i] - line[i - 1]).len() } else { 0.0 };
        let m = basis(line[(i + 1).min(n - 1)] - line[i.saturating_sub(1)], side);
        side = m.0[1];
        (m, run * 0.8 / r)
    }).collect();
    for k in 0..3 {
        let p: Vec<V3> = (0..n).map(|i| {
            let (m, a) = (frames[i].0, frames[i].1 + k as f64 * TAU / 3.0);
            line[i] + (m.0[0] * a.cos() + m.0[1] * a.sin()) * (0.48 * r)
        }).collect();
        o.push(add(Tube::new(&p, &vec![0.54 * r; n], true), 0.02));
    }
}

/// Post with braces and the board that carries the three cranked hooks.
fn strand_board(cfg: &Cfg, o: &mut Vec<Op>) {
    let l = board();
    let foot = Local::new(at(POST.0, POST.1, 0.0), l.r * M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, -1.0), v(0.0, 1.0, 0.0)]), 1.0); // z up, y away from him
    let n = Noise2::new(1.0, 1739);
    let timber = move |p: V3| {
        let q = foot.local(p);
        let grain = 0.05 * n.at(q[0] * 3.1 + 9.0 * (q[1] > 0.0) as i32 as f64, q[2] * 0.3) + 0.04 * ((q[0] + q[1]) * 7.0 + (0.6 * q[2]).sin()).sin();
        smax(q[0].abs().max(q[1].abs()) - 0.95 - grain, (q[2] - 15.3).max(-0.2 - q[2]), 0.15) * 0.85
    };
    o.push(add(Func(timber, foot.c - v(1.6, 1.6, 0.2), foot.c + v(1.6, 1.6, 15.6)), 0.03));
    // sill across the walk and a brace on each side
    o.push(add(foot.cuboid([0.0, 0.0, 0.65], [3.0, 1.15, 0.65], 0.15), 0.03));
    for s in SIDES {
        o.push(add(foot.cuboid_r([s * 1.75, 0.0, 2.35], [0.42, 0.6, 1.75], 0.1, rot(0.0, -s * 40.0, 0.0)), 0.04));
        o.push(add(foot.sphere([s * 2.4, -1.15, 0.75], cfg.pick(0.26, 0.32)), 0.03));
        o.push(add(foot.sphere([s * 2.4, 1.15, 0.75], cfg.pick(0.26, 0.32)), 0.03));
    }
    // the board: a rounded slab before the post
    let grain = Noise2::new(1.0, 1740);
    let slab = move |p: V3| {
        let q = l.local(p);
        let (x, y) = (q[0], q[1]);
        let d = (x.abs() - 1.6).max(0.0).hypot((y.abs() - 1.2).max(0.0)) - 1.25;
        let g = 0.05 * grain.at(x * 0.35, y * 3.2) + 0.03 * (y * 8.0 + (0.8 * x).sin()).sin();
        smax(d, (q[2] - 1.15).abs() - 0.55 - g, 0.12) * 0.9
    };
    let e = V3::splat(3.6);
    o.push(add(Func(slab, l.c - e, l.c + e), 0.03));
    for k in 0..3 {
        let (x, y) = spoke(k);
        let (x, y) = (1.75 * x, 1.45 * y);
        let iron = cfg.pick(0.34, 0.5);
        o.push(add(l.disc([x, y, 1.5], [x, y, 1.95], 0.68, 0.6, 0.08), 0.03)); // washer
        o.push(add(l.cone([x, y, 1.6], [x, y, 2.5], iron, iron), 0.04));
        o.push(add(Ring(l.p(x, y, 2.85), l.dir(1.0, 0.0, 0.0), 0.46, cfg.pick(0.27, 0.42)), 0.05)); // eye of the hook
    }
    // cranks at the back, all three turned by one plate
    let plate = -1.75;
    for k in 0..3 {
        let (x, y) = spoke(k);
        o.push(add(l.cone([0.0, 0.0, plate], [1.5 * x, 1.3 * y, plate], 0.55, 0.45), 0.12));
        o.push(add(l.cone([1.5 * x, 1.3 * y, plate - 0.35], [1.5 * x, 1.3 * y, 0.8], cfg.pick(0.36, 0.5), cfg.pick(0.36, 0.5)), 0.05));
    }
    o.push(add(l.cone([0.0, 0.0, -0.5], [0.0, 0.0, plate - 0.4], 0.6, 0.55), 0.05));
    // peg with a spare hank on the side of the post
    let peg = foot.p(-0.9, 0.0, 9.0);
    let out = foot.dir(-1.0, 0.0, 0.25);
    o.push(add(Cone(peg, peg + out * 1.4, 0.42, 0.46), 0.04));
    for (i, t) in [0.45, 0.8, 1.1].into_iter().enumerate() {
        let c = peg + out * t;
        let y = foot.dir(0.0, 1.0, 0.0);
        let w = 0.62 + 0.1 * i as f64;
        let d = 3.5 + 0.35 * i as f64;
        let r = cfg.pick(0.36, 0.45);
        o.push(add(vine(&[c + UP * 0.4, c + y * w - UP * 0.4, c + y * w * 0.9 - UP * (d - 0.7), c - UP * d, c - y * w * 0.9 - UP * (d - 0.7), c - y * w - UP * 0.4, c + UP * 0.4], &[r]), 0.06));
    }
}

/// The finished rope: from the top past his right hip down to the coil.
fn coil(cfg: &Cfg, o: &mut Vec<Op>) {
    let f = man();
    let c = f.at(COIL);
    let r = 0.66;
    let turns = 4;
    let line: Vec<V3> = linspace(0.0, turns as f64 * TAU, 40 * turns + 1).map(|a: f64| {
        let t = a / TAU;
        let rad = 1.75 + 0.1 * (2.3 * t).sin() + 0.05 * (3.0 * a).sin();
        c + v(rad * a.cos(), rad * a.sin(), 0.75 + 0.98 * t)
    }).collect();
    let last = line[line.len() - 1];
    rope(cfg, &line, r, o);
    // inner turns, seen from above
    let inner: Vec<V3> = linspace(0.0, 1.7 * TAU, 60).map(|a: f64| c + v((1.05 - 0.05 * a) * a.cos(), (1.05 - 0.05 * a) * a.sin(), 0.8 + 0.24 * a)).collect();
    rope(cfg, &inner, r, o);
    o.push(add(Cone(c, c + UP * 2.6, 1.3, 1.1), 0.05));
    let t = top();
    let from = t.p(0.0, 0.0, -1.2);
    let way = [from, t.p(0.0, 0.0, -2.2), f.p(-1.9, -2.5, 10.1), f.p(-3.9, -0.7, 9.0), f.p(-4.6, 1.5, 7.9), f.p(-4.9, 3.6, 6.6), last + v(0.1, -1.0, 1.0).perp(UP) + UP * 1.3, last];
    rope(cfg, &spline(&way, 12), r, o);
    // whipped end sticking out of the coil
    let end = [c + v(-1.7, 0.6, 2.3), c + v(-2.3, -0.7, 2.0), c + v(-2.2, -1.9, 1.0), c + v(-1.3, -2.7, 0.75)];
    rope(cfg, &spline(&end, 10), r, o);
    let d = (end[3] - end[2]).unit();
    o.push(add(disc(end[3] - d * 0.45, end[3] + d * 0.3, 0.74, 0.74, 0.12), 0.03));
}

/// Tar bucket of staves with two hoops, the brush standing in it.
fn bucket(cfg: &Cfg, o: &mut Vec<Op>) {
    let c = at(6.3, 4.6, 0.0);
    let seam = cfg.pick(0.16, 0.1);
    let radius = |z: f64| 1.6 + 0.1 * z;
    let staves = move |p: V3| {
        let q = p - c;
        let (r, z, a) = (q[0].hypot(q[1]), q[2], q[1].atan2(q[0]));
        let hoop = (z - 0.95).abs() < 0.32 || (z - 2.75).abs() < 0.32;
        let i = modulo(a / TAU * 13.0, 1.0) - 0.5;
        let w = radius(z) + if hoop { 0.18 } else { -seam * bump(0.5 - i.abs(), 0.2) };
        smax((r - w) * 0.85, (z - 3.9 - 0.1 * (a * 3.0).sin()).max(-0.2 - z), 0.08)
    };
    let e = v(2.4, 2.4, 0.0);
    o.push(add(Func(staves, c - e - UP * 0.2, c + e + UP * 4.2), 0.02));
    o.push(sub(disc(c + UP * 3.0, c + UP * 4.6, 1.3, 1.4, 0.1), 0.05));
    // two long staves with the rope handle between them, fallen to the side
    for s in SIDES {
        let e = c + v(0.6 * s, -1.0 * s, 0.0).unit() * 1.7;
        o.push(add(disc(e + UP * 3.2, e + UP * 4.6, 0.5, 0.42, 0.1), 0.05));
    }
    // brush
    let b = c + v(-0.3, 0.2, 3.0);
    let d = v(-0.42, 0.3, 1.0).unit();
    o.push(add(Cone(b - UP * 0.2, b + d * 4.6, cfg.pick(0.42, 0.5), cfg.pick(0.36, 0.5)), 0.12));
    o.push(add(Sphere(b + d * 4.7, 0.5), 0.05));
    o.push(add(Ellipsoid(b, v(0.95, 0.9, 0.3), M3::ID), 0.2)); // tar heaped round it
    // runs of tar down the outside
    for (a, len) in [(-2.0f64, 2.3), (-1.55, 1.2), (-2.6, 1.5)] {
        let q = |z: f64| c + v(a.cos(), a.sin(), 0.0) * (radius(z) + 0.08) + UP * z;
        o.push(add(vine(&[q(3.95) - v(a.cos(), a.sin(), 0.0) * 0.2, q(3.6), q(3.9 - len)], &[0.34, 0.28, 0.36]), 0.08));
    }
}

/// Hackle: a block with rows of iron teeth, a hank of hemp drawn through them.
fn hackle(cfg: &Cfg, o: &mut Vec<Op>) {
    let l = Local::new(at(-0.9, -8.0, FLOOR), rot(0.0, 0.0, -9.0), 1.0);
    o.push(add(l.cuboid([0.0, 0.0, 0.42], [2.3, 1.25, 0.5], 0.14), 0.03));
    let (nx, ny) = cfg.choose((5, 2), (4, 2));
    let r = cfg.pick(0.36, 0.46);
    for i in 0..nx {
        for j in 0..ny {
            let x = 1.75 * (2.0 * i as f64 / (nx - 1) as f64 - 1.0);
            let y = cfg.pick(0.75, 0.62) * (2.0 * j as f64 / (ny - 1) as f64 - 1.0);
            o.push(add(l.cone([x, y, 0.7], [x, y, 2.5], r, cfg.pick(0.27, 0.38)), 0.05));
        }
    }
    // hemp between the teeth, combed out toward the front
    for i in 0..cfg.choose(8, 6) {
        let t = i as f64 / cfg.pick(7.0, 5.0) * 2.0 - 1.0;
        let w = (i as f64 * 2.7).sin();
        let r = cfg.pick(0.34, 0.45);
        o.push(add(l.vine(&[[0.9 * t + 0.2, 1.9, 0.15 + 0.1 * w], [0.8 * t, 1.1, 1.15], [0.75 * t, 0.0, 1.35 + 0.12 * w], [0.95 * t, -1.1, 1.15], [1.35 * t, -1.9, 0.35], [1.75 * t + 0.2 * w, -2.7 + 0.35 * w, 0.12]], &[r, r, r * 1.1, r, r, cfg.pick(0.27, 0.4)]), 0.08));
    }
}

/// Bale of combed hemp tied in the middle, and the gull on it pulling at the hemp round his waist.
fn bale_and_gull(cfg: &Cfg, o: &mut Vec<Op>) {
    let l = Local::new(at(-7.2, -3.9, 1.75), rot(0.0, 0.0, 28.0) * M3([UP, v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0)]), 1.0); // third axis along it, first up
    let radius = |z: f64| 1.95 - 0.62 * bump(z, 0.9) - 0.25 * step(2.0, 3.3, z.abs());
    let hemp = move |p: V3| {
        let q = l.local(p);
        let (r, z, a) = (q[0].hypot(q[1]), q[2], q[1].atan2(q[0]));
        let lay = 0.1 * (15.0 * a + 0.9 * (1.4 * z).sin()).sin() + 0.06 * (7.0 * a - 0.8 * z).sin();
        let lay = lay * step(0.3, 1.2, r);
        let end = 3.3 + 0.16 * (9.0 * a).sin() * step(0.3, 1.2, r) + 0.12 * (5.0 * r).sin();
        smax((r - radius(z) - lay) * 0.75, (z.abs() - end) * 0.8, 0.25)
    };
    let e = l.r.extent(v(2.4, 2.4, 3.8));
    o.push(add(Func(hemp, l.c - e, l.c + e), 0.05));
    for z in [-0.26, 0.26] {
        o.push(add(Ring(l.p(0.0, 0.0, z), l.dir(0.0, 0.0, 1.0), 1.42, cfg.pick(0.32, 0.42)), 0.05));
    }
    o.push(add(l.ell([1.5, -0.35, 0.0], [0.42, 0.5, 0.55]), 0.05));

    // the gull: heels dug in, neck stretched, wings half lifted
    let waist = trunk().p(-1.7, -2.75, 1.2);
    let stand = l.p(1.6, 0.0, 1.3);
    let d = (waist - stand).perp(UP).unit();
    let g = Local::new(stand + UP * 2.35 - d * 0.35, basis(UP, -d), cfg.pick(0.95, 1.0)); // -y ahead, z up
    let tilt = rot(-20.0, 0.0, 0.0);
    o.push(add(g.ell_r([0.0, 0.2, 0.0], [1.15, 1.95, 1.12], tilt), 0.05));
    o.push(add(g.ell([0.0, -0.95, 0.35], [0.95, 1.0, 1.0]), 0.3)); // breast
    o.push(add(g.vine(&[[0.0, -1.1, 0.7], [0.0, -1.75, 1.4], [0.0, -2.35, 1.75]], &[0.82, 0.62, 0.6]), 0.3));
    let h = Local::new(g.p(0.0, -2.55, 1.85), g.r * rot(6.0, 0.0, 0.0), g.s);
    o.push(add(h.ell([0.0, 0.0, 0.0], [0.68, 0.88, 0.68]), 0.15));
    let b = cfg.pick(0.22, 0.42);
    o.push(add(h.cone([0.0, -0.5, 0.02], [0.0, -1.7, 0.02], 0.4, b), 0.08));
    o.push(add(h.sphere([0.0, -1.72, -0.12], b * 1.15), 0.05)); // hooked tip
    for s in SIDES {
        o.push(add(h.sphere([s * 0.56, -0.32, 0.2], 0.16), 0.02));
        if !cfg.fdm {
            o.push(sub(Ring(h.p(s * 0.58, -0.32, 0.2), h.dir(1.0, 0.0, 0.0), 0.23, 0.07), 0.02));
            o.push(sub(h.cone([s * 0.32, -0.75, -0.08], [s * 0.2, -1.55, -0.06], 0.07, 0.06), 0.02)); // gape
        }
        // wing, lifted off the back: coverts and long primaries
        let w = Local::new(g.p(s * 1.0, -0.45, 0.65), g.r * rot(16.0, s * 38.0, s * 14.0), g.s);
        o.push(add(w.ell([0.0, 1.0, 0.15], [0.42, 1.55, 0.95]), 0.12));
        for i in 0..cfg.choose(5, 3) {
            let t = i as f64 / cfg.pick(4.0, 2.0);
            let r = cfg.pick(0.28, 0.46);
            o.push(add(w.vine(&[[s * 0.12, 0.4, 0.75 - 1.1 * t], [s * 0.2, 2.0, 0.8 - 1.25 * t], [s * 0.08, 3.9 - 1.0 * t, 0.75 - 1.15 * t]], &[0.42, r * 1.25, cfg.pick(0.26, 0.42)]), 0.06));
        }
        // legs braced forward
        let foot = [s * 0.55, -0.75, -2.42];
        let r = cfg.pick(0.27, 0.45);
        o.push(add(g.cone([s * 0.5, 0.25, -0.7], [s * 0.52, 0.0, -1.35], 0.55, r * 1.2), 0.15));
        o.push(add(g.cone([s * 0.52, 0.0, -1.35], foot, r, r), 0.05));
        for a in [-0.42, 0.0, 0.42] {
            o.push(add(g.cone(foot, [foot[0] + a, foot[1] - 0.75, foot[2] - 0.15], r, cfg.pick(0.26, 0.4)), 0.12));
        }
    }
    // tail
    for i in 0..cfg.choose(5, 3) {
        let t = i as f64 / cfg.pick(4.0, 2.0) * 2.0 - 1.0;
        o.push(add(g.vine(&[[0.25 * t, 1.4, -0.25], [0.5 * t, 2.5, -0.65], [0.75 * t, 3.3 - 0.2 * t * t, -0.85]], &[0.5, 0.36, cfg.pick(0.24, 0.42)]), 0.1));
    }
    // the loose end, taut between beak and waist, its tuft hanging out of the beak
    let beak = h.p(0.0, -1.5, -0.1);
    let r = cfg.pick(0.34, 0.5);
    for k in 0..cfg.choose(3, 1) {
        let a = k as f64 * TAU / 3.0;
        let off = |t: f64| v((a + 3.0 * t).cos(), 0.0, (a + 3.0 * t).sin()) * cfg.pick(0.2, 0.0);
        let p = |t: f64| beak + (waist - beak) * t - UP * (0.5 * t * (1.0 - t)) + off(t);
        o.push(add(vine(&[p(0.0), p(0.3), p(0.65), p(1.0)], &[r, r, r, r * 1.3]), 0.08));
    }
    for s in SIDES {
        o.push(add(h.vine(&[[0.0, -1.4, -0.1], [s * 0.55, -1.45, -0.45], [s * 0.75, -1.35, -1.2]], &[r, r, cfg.pick(0.26, 0.42)]), 0.06));
    }
}

// ---------------------------------------------------------------- the rope maker
/// Baggy trousers and boots: the right heel dug in before him, the left leg set back and bent.
fn legs(cfg: &Cfg, o: &mut Vec<Op>) {
    let f = man();
    // (side, heel on the floor, turned out, toes lifted)
    for (s, heel, turn, lift) in [(-1.0, (-1.75, -4.3), -6.0, 17.0), (1.0, (2.0, 4.9), 24.0, 0.0)] {
        let hip = f.p(1.35 * s, 0.55, 7.3);
        let m = f.r * rot(0.0, 0.0, turn) * rot(-lift, 0.0, 0.0);
        let sole = f.p(heel.0, heel.1, FLOOR);
        let b = Local::new(sole - m * v(0.0, 1.0, -0.05) * 1.12, m, 1.12);
        let ankle = b.p(0.0, 0.1, 1.5);
        let (knee, _) = two_bone(hip, ankle, 4.05, 3.95, f.dir(0.25 * s, -1.0, 0.15));
        let (thigh, shin) = ((knee - hip).unit(), (ankle - knee).unit());
        let back = f.dir(0.0, 1.0, 0.0).perp(shin).unit();
        let first = o.len();
        o.push(add(Ellipsoid(hip + f.dir(0.0, 1.0, 0.0) * 0.55 + UP * 0.1, v(1.75, 1.75, 1.65), M3::ID), 0.5));
        o.push(add(Union(vec![Box::new(Cone(hip, knee, 1.72, 1.28)), Box::new(Cone(knee, ankle + UP * 0.35, 1.25, 1.12))], 0.5), 0.45));
        o.push(add(Ellipsoid(knee + (ankle - knee) * 0.32 + back * 0.4, v(1.1, 1.1, 1.4), basis(shin, back)), 0.4));
        // the cloth bunches over the boot
        for k in 0..3 {
            let k = k as f64;
            let c = ankle - shin * (0.05 + 0.5 * k);
            let ax = (-shin + f.dir(0.12 * (2.0 * k).sin(), 0.14 * (1.7 * k).cos(), 0.0)).unit();
            o.push(add(Ring(c, ax, 0.95 + 0.03 * k, cfg.pick(0.36, 0.42)), 0.14));
        }
        if !cfg.fdm {
            // creases round the knee and the lap, a patch on the knee
            let field = Field::from_ops(&o[first..], cfg.vox(0.16), 0.8);
            let mut line = |pts: &[(f64, f64)], r: &[f64], k: f64| {
                let p: Vec<V3> = pts.iter().filter_map(|&(t, deg)| {
                    let (d, c) = if t < 0.0 { (thigh, knee + thigh * t) } else { (shin, knee + shin * t) };
                    let n = (-back).perp(d).unit();
                    let a: f64 = f64::to_radians(deg);
                    on(&field, c, n * a.cos() + d.cross(n) * a.sin(), 4.0).map(|(p, _)| p)
                }).collect();
                if p.len() > 2 {
                    o.push(sub(vine(&p, r), k));
                }
            };
            let fade = [0.05, 0.17, 0.2, 0.15, 0.04];
            for (t, a) in [(-2.8, 5.0), (-2.0, -12.0), (0.85, 5.0), (1.6, -10.0), (-0.9, 180.0), (-0.2, 172.0), (0.6, 185.0), (1.7, 180.0)] {
                line(&[(t, a - 65.0), (t + 0.22, a - 32.0), (t + 0.3, a), (t + 0.16, a + 32.0), (t - 0.05, a + 62.0)], &fade, 0.2);
            }
            if s < 0.0 {
                let (t0, t1, w) = (-1.2, -0.1, 30.0);
                line(&[(t0, -w), (t0, 0.0), (t0, w)], &[0.09], 0.02);
                line(&[(t1, -w), (t1, 0.0), (t1, w)], &[0.09], 0.02);
                for x in [-w, w] {
                    line(&[(t0, x), (-0.65, x), (t1, x)], &[0.09], 0.02);
                    for t in [-1.0, -0.65, -0.3] {
                        line(&[(t, x - 7.0), (t, x), (t, x + 7.0)], &[0.09], 0.02);
                    }
                }
            }
        }
        // boot
        o.push(add(b.ell([0.0, -0.85, 0.72], [0.98, 1.8, 0.8]), 0.12));
        o.push(add(b.ell([0.0, -1.85, 0.62], [0.95, 0.95, 0.68]), 0.12));
        o.push(add(b.cuboid([0.0, -0.95, 0.13], [0.98, 1.9, 0.2], 0.12), 0.03));
        o.push(add(b.cuboid([0.0, 0.55, 0.12], [0.8, 0.5, 0.3], 0.1), 0.04));
        o.push(add(b.cone([0.0, 0.1, 0.7], [0.0, 0.12, 1.6], 1.0, 0.95), 0.12));
        if !cfg.fdm {
            for (y, z) in [(-1.55, 1.36), (-1.15, 1.52)] {
                o.push(add(b.vine(&[[-0.5, y + 0.1, z - 0.2], [0.0, y - 0.05, z], [0.5, y + 0.1, z - 0.2]], &[0.15]), 0.03));
            }
        }
        // the raised sole rests on a wedge of trodden hemp
        if lift > 0.0 {
            for (x, y) in [(-0.45, 0.0), (0.45, -0.1), (0.0, -0.9)] {
                o.push(add(Ellipsoid(f.p(heel.0 + x, heel.1 - 1.3 + y, FLOOR + 0.1), v(0.7, 0.8, 0.5), M3::ID), 0.2));
            }
        }
    }
}

/// Shirt, open leather jerkin, the hemp wound round his waist and the knife stuck into its belt.
fn torso(cfg: &Cfg, o: &mut Vec<Op>) {
    let l = trunk();
    let shape = Profile(vec![
        [-1.0, 2.6, 2.2, 0.0, 0.25], [0.6, 2.85, 2.35, 0.0, 0.1], [2.0, 2.8, 2.25, 0.0, -0.05], [3.2, 2.85, 2.2, 0.0, -0.05],
        [4.6, 3.15, 2.35, 0.0, 0.0], [5.8, 3.4, 2.4, 0.0, 0.05], [6.9, 3.1, 2.0, 0.0, 0.1], [7.8, 2.0, 1.55, 0.0, 0.0], [8.8, 1.2, 1.2, 0.0, -0.2],
    ]);
    let e = l.r.extent(v(4.9, 4.4, 5.6));
    let (lo, hi) = (l.p(0.0, 0.0, 3.9) - e, l.p(0.0, 0.0, 3.9) + e);
    let mut t: Vec<Op> = Vec::new();
    let s = shape.clone();
    // shirt, bunched above the hemp
    t.push(add(Func(move |p: V3| {
        let q = l.local(p);
        let (a, r, rc) = s.polar(q[0], q[1], q[2]);
        let z = q[2];
        let fold = 0.12 * step(0.6, 1.4, r) * (7.0 * a + 0.8 * z).sin() * step(6.4, 4.0, z);
        let blouse = 0.25 * bump(z - 2.8, 1.0);
        smax((r - rc - fold - blouse) * 0.8, (-1.0 - z).max((z - 8.05 + 0.9 * bump(a, 0.6)) * 0.8), 0.3)
    }, lo, hi), 0.4));
    // neck and the top of the chest
    let s = shape.clone();
    t.push(add(Func(move |p: V3| {
        let q = l.local(p);
        let (_, r, rc) = s.polar(q[0], q[1], q[2]);
        smax((r - rc + 0.16) * 0.8, (6.0 - q[2]).max(q[2] - 8.9), 0.3)
    }, lo, hi), 0.05));
    // jerkin: thick leather, open in front, its armholes cut deep
    let s = shape.clone();
    let thick = cfg.pick(0.42, 0.5);
    t.push(add(Func(move |p: V3| {
        let q = l.local(p);
        let (a, r, rc) = s.polar(q[0], q[1], q[2]);
        let z = q[2];
        let open = 0.8 + 0.09 * (z - 2.0) + 0.25 * bump(z - 5.6, 1.6);
        let edge = open - q[0].abs() + if q[1] > 0.0 { -9.0 } else { 0.0 };
        let hole = 1.75 - (q[1] - 0.1).hypot(z - 6.0) - if q[0].abs() < 1.8 { 9.0 } else { 0.0 };
        let seam = 0.12 * bump(a.abs() - 1.75, 0.16) + 0.1 * bump(z - 5.35, 0.14) * (a.abs() > 2.0) as i32 as f64;
        let wear = 0.06 * (4.0 * a + 1.3 * z).sin() + 0.1 * (2.3 * z - 1.6 * bump(PI - a.abs(), 1.4)).sin() * step(5.0, 3.0, z);
        smax((r - rc - thick - wear + seam) * 0.8, (1.6 - z).max((z - 7.6) * 0.85).max(edge * 0.9).max(hole * 0.8), 0.14)
    }, lo, hi), 0.0));
    let probe = Field::from_ops(&t, cfg.vox(0.16), 0.8);
    let spot = |deg: f64, z: f64| {
        let (c, d) = shape.ray(deg, z);
        on(&probe, l.at(c), l.r * d, 5.0).map(|(p, n)| Local::new(p, basis(l.dir(0.0, 0.0, 1.0), -n), 1.0)) // -y is outward
    };
    o.extend(t);
    // turned-up collar
    let line: Vec<V3> = linspace(28.0, 332.0, 31).filter_map(|deg| spot(deg, 7.75 - 0.75 * bump(f64::to_radians(modulo(deg + 180.0, 360.0) - 180.0), 1.0)).map(|l| l.c)).collect();
    o.push(add(Tube::new(&line, &vec![cfg.pick(0.34, 0.44); line.len()], false), 0.08));
    // toggles down the edge of the jerkin
    for z in [3.0, 4.2, 5.4] {
        if let Some(b) = spot(33.0, z) {
            o.push(add(b.cone([-0.35, -0.1, 0.0], [0.35, -0.1, 0.0], cfg.pick(0.24, 0.4), cfg.pick(0.24, 0.4)), 0.03));
        }
    }
    // hemp: a thick girdle of combed fiber, wound a little askew
    let s = shape.clone();
    let deep = cfg.pick(0.12, 0.1);
    o.push(add(Func(move |p: V3| {
        let q = l.local(p);
        let (a, r, rc) = s.polar(q[0], q[1], q[2]);
        let z = q[2] - 1.15 - 0.22 * a.sin();
        let lay = deep * (6.5 * z + 1.1 * (2.0 * a).sin() + 0.5 * (5.0 * a).sin()).sin() + 0.05 * (13.0 * z + 2.0 * (3.0 * a).cos()).sin();
        let d = ((r - rc + 0.1) / 1.25).hypot(z / 1.35);
        ((d - 1.0) * 1.2 - lay) * 0.7
    }, lo, hi), 0.05));
    // its tucked ends
    let g = |a: f64, z: f64, off: f64| {
        let [rx, ry, cx, cy] = shape.at(z);
        l.p(cx + (rx + off) * a.sin(), cy - (ry + off) * a.cos(), z)
    };
    for (i, (a, len)) in [(0.62f64, 3.0), (0.78, 2.4), (0.95, 3.3), (-2.5, 2.8), (-2.32, 2.2)].into_iter().enumerate() {
        let w = 0.12 * (i as f64 * 2.1).sin();
        o.push(add(vine(&[g(a - 0.12, 1.6, 1.0), g(a, 0.7, 1.35), g(a + w, -0.5 * len + 0.6, 1.15), g(a + 1.6 * w, 0.4 - len, 0.75)], &[0.36, 0.46, 0.42, cfg.pick(0.26, 0.42)]), 0.08));
    }
    // knife in its sheath behind the left hip
    let k = Local::new(g(2.35, 0.3, 1.25), l.r * rot(0.0, 0.0, 135.0) * rot(0.0, 14.0, 0.0), 1.0);
    o.push(add(k.cuboid([0.0, 0.0, -0.9], [0.55, 0.36, 1.5], 0.2), 0.05));
    o.push(add(k.cone([0.0, 0.0, -2.1], [0.0, 0.0, -2.9], 0.44, 0.34), 0.1));
    o.push(add(k.cuboid([0.0, 0.0, 0.65], [0.66, 0.45, 0.17], 0.08), 0.03));
    o.push(add(k.cone([0.0, 0.0, 0.7], [0.0, -0.1, 2.3], cfg.pick(0.36, 0.42), cfg.pick(0.42, 0.48)), 0.05));
    o.push(add(k.sphere([0.0, -0.1, 2.4], 0.5), 0.05));
}

/// Both arms drawn out straight by the pull; sleeves rolled over the elbow, leather guards strapped round the palms.
fn arms(cfg: &Cfg, o: &mut Vec<Op>) {
    let (f, l) = (man(), trunk());
    let bar = cfg.pick(0.46, 0.54);
    for s in SIDES {
        let sh = l.p(3.3 * s, -0.1, 6.6);
        let c = f.at(TOP + v(2.55 * s, 0.0, 0.0));
        let out = f.dir(0.0, 0.62, 0.78);
        let axis = f.dir(-1.0, 0.0, 0.0);
        let (el, wr) = two_bone(sh, c + out * 0.9 + f.dir(0.0, 1.0, 0.3) * 0.75, 3.8, 3.6, f.dir(0.75 * s, 0.1, -1.0));
        let mut a = arm_ops(1.18, s, sh, el, wr, 1.0);
        a.push(add(Sphere(sh, 1.45), 0.5));
        let (u, w) = ((el - sh).unit(), (wr - el).unit());
        // sleeve
        a.push(add(Cone(sh, el - u * 0.25, 1.42, 1.2), 0.25));
        let probe = Field::from_ops(&a, cfg.vox(0.16), 0.6);
        o.extend(a);
        // binding of the jerkin's armhole
        let hole: Vec<V3> = linspace(0.0, TAU, 33).filter_map(|a| on(&probe, sh + u * 0.1 - l.dir(s, 0.0, 0.0) * 0.35, l.dir(0.0, a.cos(), a.sin()), 3.0).map(|(p, _)| p)).collect();
        o.push(add(Tube::new(&hole, &vec![cfg.pick(0.3, 0.42); hole.len()], false), 0.1));
        for k in 0..2 {
            let c = el - u * (0.15 + 0.5 * k as f64);
            o.push(add(Ring(c, (u + f.dir(0.1, 0.0, 0.15 * k as f64)).unit(), 1.12, cfg.pick(0.38, 0.44)), 0.07));
        }
        if !cfg.fdm {
            // creases of the drawn sleeve, spiraling from the shoulder; veins of the forearm
            let m = basis(u, UP);
            for (i, a0) in [-1.4f64, -0.5, 0.5, 1.5, 2.6, 3.7].into_iter().enumerate() {
                let t0 = 0.25 + 0.3 * (i as f64 * 2.2).sin();
                let p: Vec<V3> = linspace(0.0, 1.0, 9).filter_map(|t| {
                    let a = a0 + 0.85 * s * t;
                    on(&probe, sh + u * (t0 + 2.6 * t), m.0[0] * a.sin() + m.0[1] * a.cos(), 3.0).map(|(p, _)| p)
                }).collect();
                if p.len() > 2 {
                    o.push(sub(Tube::new(&p, &ramp(&[0.05, 0.17, 0.2, 0.15, 0.05], p.len()), false), 0.2));
                }
            }
            let up = UP.perp(w).unit();
            let side = w.cross(up);
            o.push(add(vine(&[el + w * 0.9 + up * 0.92, el + w * 1.7 + up * 0.84 + side * 0.2, el + w * 2.7 + up * 0.6]
                , &[0.1, 0.14, 0.1]), 0.08));
        }
        o.push(add(Cone(wr, c + out * 0.85, 0.66, 0.62), 0.2));
        o.extend(grip_ops_end(cfg, c, axis, out, bar, 1.2, s));
        // palm guard: a cuff round the wrist and a flap over the back of the hand
        o.push(add(disc(wr - w * 0.95, wr + w * 0.1, 0.86, 0.8, 0.12), 0.04));
        o.push(add(Ring(wr - w * 0.42, w, 0.8, cfg.pick(0.2, 0.3)), 0.04));
        let m = M3([axis, out.cross(axis), out]);
        o.push(add(Ellipsoid(c + out * (bar + 0.62), v(0.95, 0.75, 0.42), m), 0.1));
    }
}

/// The laying top: a grooved wooden cone on its bar, the strands coming in from the hooks.
fn laying_top(cfg: &Cfg, o: &mut Vec<Op>) {
    let (t, b) = (top(), board());
    let radius = |z: f64| 0.85 + 0.62 * step(-1.7, 0.9, z);
    let wood = move |p: V3| {
        let q = t.local(p);
        let (r, z) = (q[0].hypot(q[1]), q[2]);
        smax((r - radius(z) + 0.04 * (z * 9.0).sin()) * 0.85, (z - 1.6).max(-1.7 - z), 0.35)
    };
    let e = V3::splat(2.7);
    o.push(add(Func(wood, t.c - e, t.c + e), 0.02));
    // bar
    let r = cfg.pick(0.46, 0.54);
    let f = man();
    let end = |s: f64| f.at(TOP + v(3.95 * s, 0.0, 0.0));
    o.push(add(Cone(end(-1.0), end(1.0), r, r), 0.04));
    for s in SIDES {
        o.push(add(Sphere(end(s), r + 0.17), 0.06));
    }
    for k in 0..3 {
        let (x, y) = spoke(k);
        let hook = b.p(-1.75 * x, 1.45 * y, 3.2);
        let hook = if (hook - t.c).dot(t.dir(1.0, 0.0, 0.0)) * x < -0.1 { b.p(1.75 * x, 1.45 * y, 3.2) } else { hook };
        let way = [hook, t.p(1.55 * x, 1.55 * y, 2.0), t.p(1.45 * x, 1.45 * y, 0.9), t.p(0.95 * x, 0.95 * y, -1.0), t.p(0.35 * x, 0.35 * y, -2.2)];
        let line = spline(&way, 14);
        o.push(sub(Tube::new(&line[14..], &vec![0.62; line.len() - 14], false), 0.05));
        rope(cfg, &line, 0.5, o);
        // bend round the eye of the hook, its end seized
        let d = (line[6] - line[0]).unit();
        o.push(add(Sphere(hook, 0.62), 0.08));
        o.push(add(disc(hook + d * 0.55, hook + d * 1.25, 0.66, 0.64, 0.12), 0.03));
    }
}

/// Weathered face over the strain: narrowed eyes, thick moustache, short beard, knitted cap.
fn head(cfg: &Cfg, o: &mut Vec<Op>) {
    let (f, t) = (man(), trunk());
    let l = Local::new(f.p(-0.1, 2.55, 17.1), f.r * rot(3.0, -5.0, -16.0), HS);
    o.push(add(Cone(t.p(0.0, 0.1, 7.2), l.p(0.0, 0.5, -1.2), 1.4, 1.3), 0.4));
    for s in SIDES {
        o.push(add(Cone(t.p(s * 1.7, 0.4, 7.2), l.p(s * 0.7, 0.9, -1.2), 0.7, 0.58), 0.45));
    }
    let (body, det) = head_ops(cfg, l.c, l.r, HS, 1.12);
    o.extend(body);
    o.extend(det);
    o.push(add(l.ell([0.0, -2.42, -0.72], [0.46, 0.44, 0.36]), 0.15)); // weathered nose
    for s in SIDES {
        // narrowed eyes under thick brows, crow's feet
        let r = cfg.pick(0.27, 0.46);
        o.push(add(l.vine(&[[s * 0.28, -2.4, 0.4], [s * 0.8, -2.28, 0.6], [s * 1.38, -1.7, 0.42]], &[r, r, cfg.pick(0.25, 0.42)]), 0.08));
        o.push(add(l.ell([s * 0.98, -1.88, -0.52], [0.46, 0.38, 0.32]), 0.2));
        if !cfg.fdm {
            for z in [0.2, -0.05, -0.3] {
                o.push(sub(l.cone([s * 1.12, -1.88, 0.45 * z], [s * 1.52, -1.4, 1.2 * z], 0.06, 0.05), 0.03));
            }
        }
        // ear
        o.push(add(l.ell_r([s * 1.86, 0.2, -0.45], [0.32, 0.58, 0.8], rot(-12.0, 0.0, s * 24.0)), 0.1));
        if !cfg.fdm {
            o.push(sub(l.ell_r([s * 2.12, 0.05, -0.4], [0.14, 0.28, 0.44], rot(-12.0, 0.0, s * 24.0)), 0.08));
        }
        // moustache, brushed out to the sides
        let n = cfg.choose(4, 2);
        for i in 0..n {
            let k = i as f64 / (n - 1) as f64;
            let r = cfg.pick(0.24, 0.44);
            o.push(add(l.vine(&[[s * 0.1, -2.5 + 0.05 * k, -1.08 - 0.16 * k], [s * 0.6, -2.4, -1.2 - 0.26 * k], [s * 1.12, -1.98, -1.45 - 0.42 * k], [s * (1.45 - 0.1 * k), -1.72, -1.4 - 0.75 * k]], &[r, r * 1.2, r, cfg.pick(0.22, 0.4)]), 0.06));
        }
    }
    // beard: locks from the jaw, in two rows
    let n = cfg.choose(11, 6);
    for (row, (len, up)) in [(1.35, 0.0), (0.95, 0.5)].into_iter().enumerate() {
        for i in 0..n {
            let a = (i as f64 + 0.5 * (row % 2) as f64) / (n - 1) as f64 * 2.0 - 1.0;
            if a > 1.0 {
                continue;
            }
            let g = 1.45 * a;
            let (x, y) = (1.42 * g.sin(), -0.75 - 1.25 * g.cos());
            let z = -1.95 + up + 0.75 * a * a;
            let len = len * (1.0 - 0.45 * a * a) + 0.12 * (i as f64 * 2.3).sin();
            let r = cfg.pick(0.34, 0.5);
            o.push(add(l.vine(&[[x * 0.92, y + 0.15, z + 0.35], [x * 1.05, y - 0.18, z - 0.3], [x * 0.9 + 0.1 * (i as f64 * 1.9).cos(), y - 0.12, z - len]], &[r, r * 1.05, cfg.pick(0.25, 0.42)]), 0.09));
        }
    }
    // hair at the nape
    let n = cfg.choose(9, 5);
    for (i, x) in linspace(-1.55, 1.55, n).enumerate() {
        let y = 2.3 - 0.4 * x * x;
        let e = -1.9 - 0.3 * (i as f64 * 2.3).sin();
        o.push(add(l.vine(&[[x, y - 0.4, 0.0], [x * 1.08, y + 0.05, -0.9], [x * 1.12, y + 0.15, e]], &[0.5, 0.42, cfg.pick(0.25, 0.42)]), 0.1));
    }
    // knitted cap: ribs running to a slack crown, a rolled brim
    let k = l;
    let ribs = cfg.pick(26.0, 16.0);
    let depth = cfg.pick(0.09, 0.1);
    let cap = move |p: V3| {
        let q = k.local(p);
        // the crown slumps backward
        let lean = 0.28 * (q[2] - 1.0).max(0.0);
        let e = v(q[0] / 2.08, (q[1] - 0.3 - lean) / 2.45, (q[2] - 0.35) / 2.55);
        let a = q[0].atan2(-(q[1] - 0.3 - lean));
        let rib = depth * (ribs * a).cos() * step(0.25, 0.7, e[0].hypot(e[1])) - 0.09 * bump(modulo(q[2] - 0.25 * q[1], 0.95) - 0.47, 0.2);
        smax((e.len() - 1.0) * 2.1 - rib, (0.95 - 0.34 * q[1] - q[2]) * 0.92, 0.12) * k.s * 0.8
    };
    let e = V3::splat(3.6);
    o.push(add(Func(cap, l.c - e, l.c + e), 0.04));
    let hem = |a: f64, off: f64| {
        let (y, x) = (0.3 - (2.42 + off) * a.cos(), (2.06 + off) * a.sin());
        l.p(x, y, 1.05 - 0.34 * y)
    };
    let line: Vec<V3> = linspace(0.0, TAU, 73).map(|a| hem(a, 0.0)).collect();
    o.push(add(Tube::new(&line, &[0.52; 73], false), 0.05));
    if !cfg.fdm {
        for i in 0..30 {
            let a = i as f64 / 30.0 * TAU;
            let d = l.r * (basis(v(0.0, 0.34, 1.0), v(0.0, 1.0, 0.0)) * v(0.0, 0.0, 0.42));
            o.push(sub(Cone(hem(a, 0.5) - d, hem(a, 0.5) + d, 0.1, 0.1), 0.05));
        }
    }
}
