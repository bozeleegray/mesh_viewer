//! Modron Pentadrone (#1067), Large, 50 mm base: the overseer of the clockwork servants of Mechanus, a five-sided drum
//! between two stars, with a face on every side, five arms and five legs. It has picked up a Monodrone that fell out of step.
//! Held upside down by one leg, the Monodrone salutes. The snail it stopped for sits on the overseer's lid, where none of
//! the five eyes can see it.
//!
//! Modeled at the size of the smaller modrons, z = 0 on top of the base, and enlarged by `SCALE` in the end, so that the
//! parts of `kits/modron.rs` fit. The walls come out thicker by the same factor.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, UP, V3, linspace, modulo, rot, v};
use crate::kits::fiend::placed;
use crate::kits::modron::{GEAR_TOP, az, bolts, disc, floor_gear, foot, hand, hourglass, snail, square_face, tube_limb, vane};
use crate::kits::monster::num::one_piece;
use crate::sdf::{Cone, Cuboid, Field, Func, Local, Op, Prim, Ring, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const SCALE: f64 = 1.35;
/// Middle of a side to the axis of the body; half of the body's height.
const A: f64 = 6.0;
const HC: f64 = 4.9;
const SIDES: [f64; 5] = [0.0, 72.0, 144.0, 216.0, 288.0];
const CORNERS: [f64; 5] = [36.0, 108.0, 180.0, 252.0, 324.0];
/// Distance of the feet and the planet gears from the axis of the base.
const R_FOOT: f64 = 11.6;

/// Five-pointed star plate in the xy plane of the frame m round c, one point at the azimuth `first`: radius of the points
/// (blunted) and of the notches, half thickness, depth of the panel sunk into both faces behind a rim.
fn star(c: V3, m: M3, first: f64, big: f64, small: f64, half: f64, sunk: f64) -> impl Prim + 'static {
    let (s, co) = 36f64.to_radians().sin_cos();
    let n = v(small * s, big - small * co, 0.0).unit(); // of the edge from a point to the next notch
    let at = move |p: V3| {
        let V3([x, y, z]) = m.inv(p - c);
        let q = x.hypot(y);
        let a = (modulo(x.atan2(-y).to_degrees() - first + 36.0, 72.0) - 36.0).abs().to_radians();
        let (px, py) = (q * a.cos(), q * a.sin());
        let d = ((px - big) * n[0] + py * n[1]).max(px - big + 0.09 * big);
        let top = half - sunk * ((-d - 0.6) / 0.15).clamp(0.0, 1.0);
        smax(d, z.abs() - top, 0.15) * 0.95
    };
    let e = m.extent(v(big, big, half));
    Func(at, c - e, c + e)
}

fn body_ops(cfg: &Cfg, o: &mut Vec<Op>, bb: &Local) {
    let (depth, b) = (cfg.pick(0.34, 0.3), *bb);
    let normals = SIDES.map(az);
    let corners = CORNERS.map(az);
    let shell = move |p: V3| {
        let q = b.inv(p);
        let mut d = -9.0f64;
        for n in normals {
            // panels are sunk between the posts
            let inside = (3.2 - q.dot(UP.cross(n)).abs()).min(HC - 0.95 - q[2].abs());
            d = smax(d, q.dot(n) - A + (inside / 0.14).clamp(0.0, 1.0) * depth, 0.05);
        }
        let posts = corners.iter().map(|c| q.dot(*c) - 7.15).fold(d, f64::max);
        smax(posts, q[2].abs() - HC, 0.25) * 0.95
    };
    let e = V3::splat(9.3);
    o.push(add(Func(shell, bb.c - e, bb.c + e), 0.0));
    let (rv, m) = (cfg.pick(0.31, 0.6), HC - 0.5);
    for a in SIDES {
        let (n, s) = (az(a), UP.cross(az(a)));
        for t in linspace(-2.8, 2.8, cfg.choose(7, 4)) {
            o.push(add(bb.sphere(n * A + s * t - UP * m, rv), 0.03));
        }
        for z in linspace(-m + 1.0, m - 1.4, cfg.choose(6, 4)) {
            for sg in [-1.0, 1.0] {
                o.push(add(bb.sphere(n * A + s * sg * 3.55 + UP * z, rv), 0.03));
            }
        }
    }
    // the star of its rank, above and below: the points roof the shoulders and carry the hips
    o.push(add(star(bb.p(UP * (HC + 0.35)), bb.r, 36.0, 9.3, 5.9, 0.62, 0.35), 0.05));
    o.push(add(star(bb.p(-UP * (HC + 0.35)), bb.r, 36.0, 8.4, 5.6, 0.62, 0.0), 0.05));
    o.push(add(disc(bb.p(-UP * (HC + 1.1)), bb.r * UP, 3.0, 0.45, 0.12), 0.05));
    // rank plate with five strokes
    let (pp, w) = (bb.p(v(0.0, -A - 0.12, 3.85)), cfg.pick(2.35, 3.35));
    o.push(add(Cuboid(pp, v(w, 0.42, 0.68), 0.1, bb.r), 0.04));
    for i in -2..=2 {
        let x = f64::from(i) * cfg.pick(0.88, 1.2);
        o.push(sub(Cuboid(pp + bb.r * v(x, -0.45, 0.0), v(cfg.pick(0.18, 0.22), 0.26, 0.42), 0.02, bb.r), 0.02));
    }
}

/// Gas nozzles, a pressure dome and the winding key on the lid. Returns the point and direction where the key is held.
fn lid(cfg: &Cfg, o: &mut Vec<Op>, bb: &Local) -> (V3, V3) {
    let n = bb.r * UP;
    let r = cfg.pick(1.0, 1.3);
    for a in SIDES {
        let (p, q) = (bb.p(az(a) * 4.0 + UP * (HC + 0.3)), bb.p(az(a) * 5.0 + UP * (HC + 2.7)));
        let d = (q - p).unit();
        o.push(add(Cone(p, q, r, r), 0.12));
        o.push(add(disc(q - d * 0.35, d, r + 0.22, cfg.pick(0.3, 0.45), 0.08), 0.04));
        o.push(sub(disc(q + d * 1.15, d, 2.0, 1.0, 0.05), 0.0)); // flat mouth
        o.push(sub(Cone(q - d * 1.0, q + d * 1.0, cfg.pick(0.5, 0.55), cfg.pick(0.5, 0.55)), 0.03));
    }
    o.push(add(disc(bb.p(UP * (HC + 0.95)), n, 2.5, 0.4, 0.1), 0.05));
    bolts(o, bb.p(UP * (HC + 1.35)), n, 2.1, cfg.pick(10.0, 6.0), cfg.pick(0.3, 0.52), 0.2, 0.03);
    o.push(add(bb.ball(UP * (HC + 1.2), v(1.6, 1.6, 1.35)), 0.06));
    // butterfly key, turned a little so that both wings show from the front
    let (foot, mid) = (v(0.0, 3.0, HC + 0.4), v(0.0, 3.0, HC + 5.0));
    let w = v(-0.342, 0.94, 0.0);
    o.push(add(disc(bb.p(foot + UP * 0.8), n, 1.25, 0.45, 0.1), 0.05));
    o.push(add(bb.cone(foot, mid, 0.75, 0.75), 0.06));
    for s in [-1.0, 1.0] {
        o.push(add(Ring(bb.p(mid + w * s * 1.95), (bb.r * w.cross(UP)).unit(), 1.55, cfg.pick(0.55, 0.62)), 0.1));
    }
    (bb.p(mid + w * 3.5), n)
}

/// Staff with a toothed ring round the five-pointed star, from its foot up to the middle of the ring.
fn standard(cfg: &Cfg, o: &mut Vec<Op>, p: V3, top: f64) {
    let (c, r) = (p.with_z(top), 3.0);
    o.push(add(Cone(p, c - UP * (r - 0.2), cfg.pick(0.52, 0.58), cfg.pick(0.52, 0.58)), 0.03));
    o.push(add(Cone(p, p + UP * 1.3, 0.8, 0.95), 0.05));
    o.push(add(Sphere(c - UP * (r + 1.0), 0.95), 0.05));
    let y = v(0.0, 1.0, 0.0);
    o.push(add(Ring(c, y, r, cfg.pick(0.5, 0.6)), 0.03));
    o.push(add(star(c, M3([v(1.0, 0.0, 0.0), -UP, y]), 0.0, 3.2, cfg.pick(1.4, 1.75), cfg.pick(0.42, 0.5), 0.0), 0.05));
    let n = cfg.choose(12, 9);
    for i in 0..n {
        let a = 360.0 * (f64::from(i) + 0.5) / f64::from(n);
        let m = rot(0.0, a, 0.0);
        o.push(add(Cuboid(c + m * UP * (r + 0.5), v(cfg.pick(0.38, 0.5), cfg.pick(0.38, 0.5), 0.42), 0.06, m), 0.04));
    }
}

/// The book of rules, open on a palm: c is the middle of its spine, x of the frame m runs across both pages.
fn book(cfg: &Cfg, o: &mut Vec<Op>, c: V3, m: M3) {
    let f = Local { c, r: m, s: 1.0 };
    for s in [-1.0, 1.0] {
        let tilt = rot(0.0, -s * 9.0, 0.0);
        let mid = v(s * 1.65, 0.0, 0.26);
        o.push(add(f.cuboid(mid - UP * 0.25, v(1.8, 2.2, 0.32), 0.08, tilt), 0.05)); // cover
        o.push(add(f.cuboid(mid + UP * 0.2, v(1.6, 1.95, 0.42), 0.12, tilt), 0.03)); // pages
        for y in linspace(-1.2, 1.2, cfg.choose(4, 3)) {
            let line = mid + tilt * v(0.0, y, 0.64);
            o.push(sub(f.cuboid(line, v(1.05, cfg.pick(0.13, 0.19), 0.2), 0.02, tilt), 0.02));
        }
    }
}

/// The Monodrone, at its true size beside the Pentadrone: built upright round its middle in the measures of its own figure,
/// then hung upside down at c. The two world points are the knee and ankle of the leg it hangs by.
fn recruit(cfg: &Cfg, o: &mut Vec<Op>, c: V3, held: [V3; 2]) {
    const R: f64 = 4.9;
    const K: f64 = 0.74;
    let m = rot(0.0, 180.0, -12.0);
    let own = |p: V3| m.inv(p - c) / K;
    let turn = |d: V3| m.inv(d);
    let mut q = Vec::new();
    let g = cfg.pick(0.2, 0.24);
    let shell = move |p: V3| {
        let rho = p[0].hypot(p[1]);
        let a = p[0].atan2(-p[1]) / (2.0 * PI);
        let seam = rho * (modulo(a * 5.0, 1.0) - 0.5).abs() / 5.0 * 2.0 * PI;
        let cut = if rho > 2.0 { g * ((0.32 - seam) / 0.14).clamp(0.0, 1.0) } else { 0.0 };
        let band = 0.32 * ((0.95 - (p[2] + 0.9).abs()) / 0.12).clamp(0.0, 1.0);
        p.len() - R + if band == 0.0 { cut } else { 0.0 } - band
    };
    q.push(add(Func(shell, V3::splat(-R - 0.5), V3::splat(R + 0.5)), 0.0));
    let n_rivets = cfg.choose(18, 10);
    for i in 0..n_rivets {
        let a = 360.0 * (f64::from(i) + 0.5) / f64::from(n_rivets);
        q.push(add(Sphere(az(a) * (R + 0.2) - UP * 0.9, cfg.pick(0.36, 0.6)), 0.03));
    }
    // eye, wide open, looking up at its officer: that is down for the Monodrone's own body
    let n = v(0.0, -1.0, 0.1).unit();
    let e = v(0.0, -R + 0.75, 0.9);
    q.push(add(disc(e + n * 0.1, n, cfg.pick(2.75, 3.0), 0.75, 0.2), 0.1));
    q.push(sub(Sphere(e + n * 0.75, 2.12), 0.03));
    let ball = e - n * 0.1;
    q.push(add(Sphere(ball, 2.0), 0.0));
    let look = v(0.42, -1.0, -0.3).unit();
    q.push(sub(Cone(ball + look * 2.3, ball + look * 1.65, 0.8, 0.66), 0.05));
    q.push(add(Sphere(ball + look * 1.6 + v(-0.28, 0.0, -0.3), cfg.pick(0.42, 0.6)), 0.05));
    // small round mouth
    let mouth = v(0.0, -0.8, -0.6).unit() * R;
    q.push(add(Ring(mouth, mouth.unit(), 0.85, cfg.pick(0.34, 0.5)), 0.05));
    q.push(sub(Sphere(mouth, 0.62), 0.03));
    // wings, drooping
    for s in [-1.0, 1.0] {
        let p = v(s * 0.45, 0.85, 0.25).unit() * R;
        q.push(add(Sphere(p, 1.15), 0.1));
        for (d, len) in [(v(s * 0.75, 0.42, 0.62), 5.2), (v(s * 0.95, 0.42, 0.1), 4.6)] {
            q.push(add(vane(p, d, v(-s * 0.4, 1.0, 0.0), len, 1.15, cfg.pick(0.46, 0.62)), 0.05));
        }
    }
    // legs: one in the officer's grip, the other kicking
    let kick = [c + v(3.4, -1.8, 5.4), c + v(2.2, -2.4, 8.2)];
    for (s, [knee, ankle], fwd) in [(1.0, held, 0.0), (-1.0, kick, 20.0)] {
        let (hip, kn, an) = (v(s * 2.1, 0.0, -4.3), own(knee), own(ankle));
        q.push(add(Sphere(hip, 1.4), 0.12));
        tube_limb(cfg, &mut q, hip, kn, 0.95, 1.0);
        tube_limb(cfg, &mut q, kn, an, 0.82, 1.2);
        q.push(add(Sphere(kn, 1.2), 0.06));
        q.push(add(disc(kn, (kn - hip).cross(an - kn).unit(), 0.72, 1.32, 0.12), 0.04));
        foot(&mut q, an, fwd, 0.0, 1.75);
    }
    // arms: one salutes, the other hangs
    let brow = v(1.6, -3.9, 3.0);
    let salute = c + v(-4.1, -3.6, -2.8);
    for (s, elbow, wrist, d) in [
        (1.0, c + v(-5.5, -1.4, -1.8), salute, brow - own(salute)),
        (-1.0, c + v(4.0, -1.0, -3.4), c + v(3.4, -0.4, -6.2), turn(v(-0.1, 0.05, -1.0))),
    ] {
        let (sh, el, wr) = (v(s * (R + 0.5), 0.0, 0.2), own(elbow), own(wrist));
        q.push(add(disc(sh - v(s * 0.5, 0.0, 0.0), v(s, 0.0, 0.0), 1.5, 0.45, 0.12), 0.06));
        q.push(add(Sphere(sh, 1.15), 0.08));
        tube_limb(cfg, &mut q, sh, el, 0.74, 1.0);
        tube_limb(cfg, &mut q, el, wr, 0.68, 1.12);
        q.push(add(Sphere(el, 1.0), 0.05));
        hand(cfg, &mut q, wr, d, v(0.0, 1.0, -0.3), None);
    }
    o.extend(placed(q, K, m, c, 0.0));
}

/// Sun gear with five planets, a foot on each, and what lies in the gaps between them.
fn ground(cfg: &Cfg, o: &mut Vec<Op>, rc: f64) {
    let (n1, n2) = cfg.choose((18.0, 16.0), (14.0, 12.0));
    let sum = R_FOOT - 0.12;
    let (r1, r2, ph1) = (sum * n1 / (n1 + n2), sum * n2 / (n1 + n2), 0.07);
    o.push(add(floor_gear(cfg, [0.0, 0.0], r1, n1, ph1, -0.6, GEAR_TOP, 5.0, rc), 0.0));
    for a in CORNERS {
        let (c, th) = (az(a) * R_FOOT, (a - 90.0).to_radians());
        let ph2 = th + PI - (n1 * (ph1 - th) + PI) / n2; // teeth of the planet in the gaps of the sun
        o.push(add(floor_gear(cfg, [c[0], c[1]], r2, n2, ph2, -0.6, GEAR_TOP, 5.0, rc), 0.0));
    }
    o.push(add(disc(UP * GEAR_TOP, UP, 1.7, 0.4, 0.12), 0.05));
    bolts(o, UP * (GEAR_TOP + 0.35), UP, 1.15, 5.0, cfg.pick(0.32, 0.5), 0.0, 0.03);
    for a in &SIDES[1..] {
        let c = az(*a) * 15.4;
        o.push(add(disc(c, UP, 1.5, 0.45, 0.12), 0.0)); // floor bolts
        o.push(add(disc(c + UP * 0.5, UP, 0.8, 0.45, 0.2), 0.05));
    }
    // a small cog the Monodrone has lost
    let c = v(0.3, -15.0, 0.25);
    let m = rot(6.0, -5.0, 0.0);
    o.push(add(disc(c, m * UP, 1.25, 0.6, 0.08), 0.0));
    for i in 0..7 {
        let q = az(360.0 / 7.0 * f64::from(i));
        let turn = rot(0.0, 0.0, 360.0 / 7.0 * f64::from(i));
        o.push(add(Cuboid(c + m * q * 1.4, v(0.38, 0.35, 0.58), 0.06, m * turn), 0.03));
    }
    o.push(sub(Cone(c + UP * 0.3, c + UP * 2.0, 0.5, 0.5), 0.03));
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let rt = r_top / SCALE;
    let mut o = Vec::new();
    let bb = Local { c: v(0.0, 0.4, 17.6), r: rot(4.0, 0.0, 0.0), s: 1.0 };
    body_ops(cfg, &mut o, &bb);
    // the culprit, the book, nothing (half asleep), the hourglass, the standard
    for (a, drop, look) in [
        (0.0, 0.35, [0.5, 0.0]),
        (72.0, 0.75, [0.4, -0.1]),
        (144.0, 0.0, [0.1, -0.1]),
        (216.0, 0.6, [0.35, 0.1]),
        (288.0, 0.95, [0.5, 0.1]),
    ] {
        square_face(cfg, &mut o, &bb, A, a, drop, &look);
    }
    let (key, key_ax) = lid(cfg, &mut o, &bb);
    snail(cfg, &mut o, bb.p(az(324.0) * 6.2 + UP * (HC + 0.5)), 324.0);
    for a in CORNERS {
        let (hip, kn, an) = (bb.p(az(a) * 6.6 - UP * (HC + 1.2)), az(a) * 10.6 + UP * 8.6, az(a) * R_FOOT + UP * (GEAR_TOP + 1.75));
        o.push(add(Sphere(hip, 1.4), 0.12));
        tube_limb(cfg, &mut o, hip, kn, 0.95, 1.0);
        tube_limb(cfg, &mut o, kn, an, 0.85, 1.2);
        o.push(add(Sphere(kn, 1.2), 0.06));
        o.push(add(disc(kn, (kn - hip).cross(UP).unit(), 0.75, 1.35, 0.12), 0.04));
        foot(&mut o, an, a, 0.0, 1.75);
    }
    // what the five hands hold: the Monodrone, the book, the key in its own lid, an hourglass and the standard
    let leg = [v(8.6, -9.9, 21.2), v(9.3, -9.5, 26.1)];
    recruit(cfg, &mut o, v(9.4, -9.6, 15.4), leg);
    let g_leg = leg[0].lerp(leg[1], 0.6);
    book(cfg, &mut o, v(13.3, 0.9, 18.1), rot(0.0, 0.0, 80.0));
    let glass = v(-14.2, 2.0, 22.6);
    hourglass(cfg, &mut o, glass, UP);
    let g_glass = glass - UP * 4.8;
    o.push(add(Cone(glass - UP * 3.0, glass - UP * 6.5, 0.6, 0.6), 0.08));
    o.push(add(Sphere(glass - UP * 6.6, 0.85), 0.05));
    let staff = v(-10.4, -9.8, 1.0);
    standard(cfg, &mut o, staff, 29.0);
    let g_staff = staff.with_z(17.2);
    let arms = [
        (36.0, v(9.6, -5.4, 20.2), g_leg + v(-0.1, 1.4, -0.3), Some((g_leg, (leg[1] - leg[0]).unit()))),
        (108.0, v(11.6, 7.0, 16.6), v(13.6, 3.4, 17.3), None),
        (180.0, v(0.9, 12.7, 24.6), key + v(0.35, 1.55, -0.3), Some((key, key_ax))),
        (252.0, v(-11.4, 6.6, 15.6), g_glass + v(0.9, 1.15, -0.1), Some((g_glass, UP))),
        (324.0, v(-9.6, -4.8, 16.2), g_staff + v(0.3, 1.4, -0.2), Some((g_staff, UP))),
    ];
    for (a, el, wr, grip) in arms {
        let sh = bb.p(az(a) * 8.7 + UP * 2.3);
        o.push(add(disc(bb.p(az(a) * 7.4 + UP * 2.3), bb.r * az(a), 1.5, 0.6, 0.12), 0.06));
        o.push(add(Sphere(sh, 1.25), 0.08));
        tube_limb(cfg, &mut o, sh, el, 0.85, 1.0);
        tube_limb(cfg, &mut o, el, wr, 0.76, 1.1);
        o.push(add(Sphere(el, 1.1), 0.05));
        o.push(add(disc(el, (el - sh).cross(wr - el).unit(), 0.65, 1.22, 0.1), 0.04));
        match grip {
            Some((g, _)) => hand(cfg, &mut o, wr, g - wr, UP.cross(g - wr), grip),
            None => hand(cfg, &mut o, wr, v(-0.1, -1.0, 0.0), UP, None),
        }
    }
    ground(cfg, &mut o, rt - 0.2);
    let mut f = Field::new(v(-18.8, -18.8, -0.7), v(18.8, 18.8, 34.0), cfg.vox(0.125));
    f.apply_ops(&o);
    f.floor(-0.6);
    // the gears end inside the base's top; higher up nothing may reach past its outer edge
    let edge = diam / 2.0 / SCALE - 0.05;
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (rt - 0.15) - (edge - rt + 0.15) * ((p[2] - 1.6) / 2.0).clamp(0.0, 1.0)));
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    f.fill_voids();
    let solid = f.to_solid()?.scale(SCALE, SCALE, SCALE).translate(0.0, 0.0, hh);
    figure(one_piece(bevel_base(diam, cfg).union(&solid))?, &[])
}
