//! Swarm of Ravens (#1095), Medium, 25 mm base: a knight's grave on a battlefield. A cairn with the greatsword driven
//! into it, the great helm on the pommel, a torn cloak tied to the crossguard and the shield in front. Nine ravens have
//! found it, all from one parametric bird (`raven`) whose wings are built feather by feather.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, modulo, rot, v, M3, UP, V3};
use crate::kits::undead::{even, spline};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, rod, sub, Cone, Displace, Ellipsoid, Field, Func, Local, Op, Prim, Sphere, Tube};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::collections::HashMap;
use std::f64::consts::{PI, TAU};

/// One vane: rounded tip, a raised shaft, turned about its own axis by `tilt` degrees so that it shingles.
/// size: length, half width, half thickness.
fn feather(cfg: &Cfg, root: V3, d: V3, nrm: V3, size: [f64; 3], tilt: f64, droop: f64) -> impl Prim {
    let [l, w, th] = size;
    let d = d.unit();
    let n0 = nrm.perp(d);
    let s0 = n0.cross(d);
    let (st, ct) = tilt.to_radians().sin_cos();
    let (s, n) = (s0 * ct + n0 * st, n0 * ct - s0 * st);
    let shaft_height = cfg.pick(0.09, 0.0);
    let vane = move |p: V3| {
        let q = p - root;
        let (x, y) = (q.dot(d), q.dot(s));
        let u = (x / l).clamp(0.0, 1.0);
        let z = q.dot(n) + droop * u * u * l;
        let hw = w * (0.62 + 0.38 * (u / 0.45).min(1.0));
        let e = (x - (l - w)).max(-x).max(0.0).hypot(y) - hw;
        let shaft = shaft_height * (1.4 - y.abs() / 0.13).clamp(0.0, 1.0);
        let r = th.min(0.3); // rounded rim
        let (a, b) = (e + r, z.abs() - shaft - th + r);
        (a.max(0.0).hypot(b.max(0.0)) + a.max(b).min(0.0) - r) * 0.9
    };
    let mid = root + d * (l / 2.0);
    let ex = M3([d, s, n]).extent(v(l / 2.0 + w, w, th + 0.15 + droop.abs() * l)) + V3::splat(0.05);
    Func(vane, mid - ex, mid + ex)
}

/// Relief of overlapping contour feathers, in rows round the long axis (local y points to the head), and its bound.
fn plumage(cfg: &Cfg, c: V3, m: M3, s: f64) -> (impl Fn(V3) -> f64 + Copy + Send + Sync + 'static, f64) {
    let (amp, cell) = (cfg.pick(0.21, 0.14) * s, cfg.pick(0.8, 1.15));
    let relief = move |p: V3| {
        let q = m.inv(p - c) / s;
        let (a, u) = (q[0].atan2(q[2]) / TAU * 11.0, -q[1] / cell);
        let best = [0.0, 1.0].into_iter().fold(0.0f64, |best, back| {
            let row = u.floor() - back;
            let t = u - row; // 0 at the quill, up to 2 at the tip
            let across = modulo(a + 0.5 * modulo(row, 2.0), 1.0) - 0.5;
            let inside = 1.55 - t - 2.4 * across * across * 1.3;
            best.max((inside / 0.25).clamp(0.0, 1.0) * (0.35 + 0.42 * t))
        });
        -amp * best
    };
    (relief, amp * 1.25)
}

/// Three toes forward, one back, on the plane through ft with normal nrm.
fn foot(cfg: &Cfg, o: &mut Vec<Op>, ft: V3, fwd: V3, nrm: V3, s: f64) {
    let fwd = fwd.perp(nrm);
    let side = fwd.cross(nrm);
    let r = cfg.pick(0.36, 0.6);
    for (a, l) in [(-38.0f64, 1.25), (0.0, 1.45), (38.0, 1.25), (180.0, 1.05)] {
        let (sa, ca) = a.to_radians().sin_cos();
        let d = (fwd * ca + side * sa) * (l * s);
        let toe = [ft + nrm * 0.25, ft + d * 0.6 + nrm * 0.3, ft + d - nrm * 0.25];
        o.push(add(Tube::new(&toe, &[r, r, r * 0.9], false), 0.08));
    }
}

/// Angles of an open wing in degrees: rise of the arm, rise of the hand, sweep forward.
type Spread = (f64, f64, f64);

struct Raven {
    /// Body center, direction of flight, up, size.
    c: V3,
    fwd: V3,
    up: V3,
    s: f64,
    /// Right and left wing; `None`: folded.
    wings: Option<[Spread; 2]>,
    /// Point and normal under the right and the left foot.
    feet: [(V3, V3); 2],
    /// Opening of the beak in degrees, and where it points.
    gape: f64,
    look: V3,
}

/// Adds the bird. Returns the point under the tip of its beak and the axes of its head (side, forward, up).
fn raven(cfg: &Cfg, o: &mut Vec<Op>, bird: &Raven) -> (V3, M3) {
    let (c, s) = (bird.c, bird.s);
    let f = bird.fwd.unit();
    let u = bird.up.perp(f);
    let m = M3([f.cross(u), f, u]);
    let body = Local { c, r: m, s };
    let p = |x: f64, y: f64, z: f64| body.p(v(x, y, z));
    let (rel, amp) = plumage(cfg, c, m, s);
    // trunk
    o.push(add(Displace(Ellipsoid(c, v(1.45, 2.65, 1.45) * s, m), rel, amp), 0.0));
    o.push(add(Displace(Ellipsoid(p(0.0, 0.9, -0.1), v(1.42, 1.5, 1.5) * s, m), rel, amp), 0.35));
    o.push(add(Cone(p(0.0, -1.6, 0.05), p(0.0, -3.2, 0.0), 1.05 * s, 0.6 * s), 0.4));
    // wedge tail, from the outer feathers in
    let half = cfg.choose(3, 2);
    for j in (0..=half).rev() {
        for side in if j > 0 { &[-1.0, 1.0][..] } else { &[0.0] } {
            let out = f64::from(j) / f64::from(half);
            let q = side * out;
            let a = (24.0 * q).to_radians();
            let size = [(4.1 - 0.95 * out) * s, cfg.pick(0.5, 0.68), cfg.pick(0.36, 0.66)];
            o.push(add(feather(cfg, p(0.45 * q, -2.3, 0.1 - 0.12 * out), m * v(a.sin(), -a.cos(), -0.08), u, size, 10.0 * q, 0.0), 0.05));
        }
    }
    // neck, head, shaggy throat
    let hd = bird.look.unit();
    let hu = (u + f * 0.35).perp(hd);
    let hs = hd.cross(hu);
    let hm = M3([hs, hd, hu]);
    let hc = p(0.0, 2.35, 1.35) + hd * 0.55 * s;
    let q = |x: f64, y: f64, z: f64| hc + hm * v(x, y, z) * s;
    o.push(add(Displace(Cone(p(0.0, 1.2, 0.4), hc - hd * 0.3 * s, 1.35 * s, s), rel, amp), 0.45));
    o.push(add(Ellipsoid(hc, v(1.02, 1.25, 1.0) * s, hm), 0.25));
    for (x, y, z) in [(0.0, 0.1, -0.95), (-0.55, -0.15, -0.95), (0.55, -0.15, -0.95), (-0.3, -0.7, -1.35), (0.3, -0.7, -1.35)] {
        let tuft = Cone(q(x, y, z), q(x * 1.15, y - 0.25, z - 0.75), cfg.pick(0.42, 0.5) * s, cfg.pick(0.26, 0.5));
        o.push(add(tuft, cfg.pick(0.1, 0.25)));
    }
    // beak: deep at the base, the ridge curves down to a hook
    let (sg, cg) = bird.gape.to_radians().sin_cos();
    let rb = cfg.pick(0.34, 0.58);
    let lower = |y: f64, z: f64| q(0.0, 0.7 + (y - 0.7) * cg + z * sg, -0.12 - (y - 0.7) * sg + z * cg);
    let ridge = [q(0.0, 0.75, 0.2), q(0.0, 1.7, 0.24), q(0.0, 2.55, 0.08), q(0.0, 3.05, -0.28)];
    o.push(add(Tube::new(&ridge, &[0.66 * s, 0.56 * s, rb.max(0.44 * s), rb], false), cfg.pick(0.12, 0.2)));
    o.push(add(Tube::new(&[lower(0.7, -0.25), lower(1.8, -0.28), lower(2.6, -0.2)], &[0.5 * s, rb.max(0.4 * s), rb], false), 0.1));
    if bird.gape > 0.0 {
        o.push(sub(Cone(q(0.0, 1.1, -0.18), lower(2.6, 0.35), 0.16, 0.3), 0.04));
    } else {
        for sx in [-1.0, 1.0] {
            let mouth = [q(sx * 0.72, 0.75, -0.18), q(sx * 0.55, 1.6, -0.12), q(sx * 0.42, 2.5, -0.16)];
            o.push(sub(Tube::new(&mouth, &[0.13, 0.13, 0.1], false), 0.03));
        }
    }
    for sx in [-1.0, 1.0] {
        o.push(add(Cone(q(sx * 0.3, 0.85, 0.6), q(sx * 0.33, 1.6, 0.5), 0.3 * s, 0.22), 0.06)); // bristles over the nostrils
        let e = q(sx * 0.83, 0.5, 0.3);
        o.push(sub(Sphere(e + hs * (sx * 0.15), 0.42 * s), 0.05));
        o.push(add(Sphere(e - hs * (sx * 0.05), 0.34 * s), 0.0));
        let brow = [q(sx * 0.72, 0.05, 0.62), q(sx * 0.84, 0.5, 0.74), q(sx * 0.62, 0.95, 0.55)];
        o.push(add(Tube::new(&brow, &[0.18, 0.2, 0.18], false), 0.06));
    }
    for (i, sx) in [-1.0, 1.0].into_iter().enumerate() {
        match bird.wings {
            Some(w) => open_wing(cfg, o, &body, sx, w[i]),
            None => folded_wing(cfg, o, &body, sx),
        }
    }
    for ((ft, nrm), sx) in bird.feet.into_iter().zip([-1.0, 1.0]) {
        let nrm = nrm.unit();
        let (hip, ankle) = (p(sx * 0.75, -0.5, -0.7), ft + nrm * 0.25);
        let knee = hip + (ankle - hip) * 0.45 - f * 0.35 * s;
        o.push(add(Cone(hip, knee, 0.95 * s, cfg.pick(0.56, 0.62)), 0.3));
        o.push(add(Cone(knee, ankle, cfg.pick(0.46, 0.62), cfg.pick(0.42, 0.6)), 0.1));
        foot(cfg, o, ft, f, nrm, s);
    }
    (q(0.0, 2.95, -0.75), hm)
}

fn open_wing(cfg: &Cfg, o: &mut Vec<Op>, body: &Local, sx: f64, (rise, hand, sweep): Spread) {
    let (s, side, f, u) = (body.s, body.r.0[0] * sx, body.r.0[1], body.r.0[2]);
    let [(sa, ca), (sb, cb), (sw, cw)] = [rise, hand, sweep].map(|a| a.to_radians().sin_cos());
    let (e1, e2) = (side * ca + u * sa, side * cb + u * sb); // along the arm and the hand
    let (n1, n2) = (u * ca - side * sa, u * cb - side * sb);
    let shoulder = body.p(v(sx * 0.85, 1.05, 0.65));
    let elbow = shoulder + (e1 * 1.6 - f * 0.35) * s;
    let wrist = shoulder + (e1 * cw + f * sw) * 3.3 * s;
    let tip = wrist + (e2 * 0.93 + f * 0.05) * 1.5 * s;
    let th = cfg.pick(0.36, 0.66);
    let fan = |deg: f64| e2 * deg.to_radians().cos() - f * deg.to_radians().sin();
    // secondaries, then primaries from the innermost out: each one lies over the last
    let n = cfg.choose(6, 4);
    for i in 0..n {
        let t = (f64::from(i) + 0.5) / f64::from(n);
        let size = [(3.1 + 0.25 * t) * s, cfg.pick(0.52, 0.8), th];
        o.push(add(feather(cfg, shoulder.lerp(wrist, 0.05 + 0.93 * t), e1 * (0.12 + 0.18 * t) - f, n1, size, -sx * 14.0, 0.05), 0.04));
    }
    let n = cfg.choose(7, 5);
    for j in 0..n {
        let t = f64::from(j) / f64::from(n - 1);
        let nrm = if j < 3 { n1.lerp(n2, t) } else { n2 };
        let size = [(3.5 + 1.35 * (PI * (0.12 + 0.7 * t)).sin()) * s, cfg.pick(0.44, 0.68), th];
        o.push(add(feather(cfg, wrist.lerp(tip, t * 0.8), fan(72.0 - 74.0 * t), nrm, size, -sx * 12.0, -0.05), 0.04));
    }
    let arm = [shoulder - e1 * 0.5 * s, elbow, wrist, tip];
    o.push(add(Tube::new(&arm, &[0.95 * s, 0.68 * s, cfg.pick(0.42, 0.55).max(0.56 * s), cfg.pick(0.4, 0.64)], false), 0.25));
    if cfg.fdm {
        o.push(add(Ellipsoid(shoulder.lerp(wrist, 0.5) - f * 0.9 * s, v(1.9, 1.5, 0.75) * s, M3([e1, f, n1])), 0.25));
        return;
    }
    for (row, off, n, l) in [(0.0, 0.75, 6, 1.5), (1.0, 0.1, 5, 1.3)] {
        for i in 0..n {
            let t = (f64::from(i) + 0.5) / f64::from(n);
            let root = shoulder.lerp(wrist, t) + (n1 * (0.2 + 0.14 * row) - f * off) * s;
            for (q, under) in [(1.0, 0.0), (-1.0, 0.62 + 0.2 * row)] {
                let d = e1 * (0.2 * t) - f - n1 * (0.06 * q);
                o.push(add(feather(cfg, root - n1 * under * s, d, n1, [l * s, 0.42, 0.3], -sx * 12.0, 0.0), 0.05));
            }
        }
    }
    for i in 0..4 {
        let i = f64::from(i);
        let root = wrist.lerp(tip, i * 0.2) + n2 * 0.22 * s;
        o.push(add(feather(cfg, root, fan(62.0 - 17.0 * i), n2, [1.75 * s, 0.36, 0.3], -sx * 12.0, 0.0), 0.05));
    }
}

fn folded_wing(cfg: &Cfg, o: &mut Vec<Op>, body: &Local, sx: f64) {
    let (s, side, f, u) = (body.s, body.r.0[0] * sx, body.r.0[1], body.r.0[2]);
    o.push(add(body.ell(v(sx * 1.2, 0.3, 0.35), v(0.62, 1.75, 1.1), rot(-12.0, 0.0, 0.0)), 0.15));
    for (row, y, l, n) in [(0.0, 0.1, 5.0, 4), (1.0, 0.7, 2.6, 4), (2.0, 1.4, 1.7, 3)] {
        for i in 0..n {
            let i = f64::from(i);
            let root = body.p(v(sx * (1.28 + 0.14 * row - 0.1 * (i - 1.2f64).abs()), y - 0.12 * i, 0.95 - 0.52 * i));
            let (tuck, shorter) = if row == 0.0 { (0.2, 0.45 * i) } else { (0.04, 0.0) };
            let d = -f - u * (0.12 - 0.09 * i) - side * tuck;
            let size = [(l - shorter) * s, cfg.pick(0.44, 0.58), cfg.pick(0.36, 0.62)];
            o.push(add(feather(cfg, root, d, side + u * (0.35 - 0.25 * i), size, 8.0 * sx, 0.0), 0.05));
        }
    }
}

/// Field stone: an ellipsoid with flats knocked off it.
fn stone(c: V3, rad: V3, rng: &mut Rng) -> impl Prim {
    let (rx, ry, rz) = (rng.uniform(-18.0, 18.0), rng.uniform(-18.0, 18.0), rng.uniform(0.0, 180.0));
    let r = rot(rx, ry, rz);
    let rough = Noise3::with_size(1.1, rng.integers(0, 1 << 30) as u64, 24);
    let flats: Vec<(V3, f64)> = (0..9).map(|_| (rng.normal3(0.0, 1.0).unit(), rng.uniform(0.72, 0.9))).collect();
    let least = rad[0].min(rad[1]).min(rad[2]);
    let e = r.extent(rad) + V3::splat(0.1);
    let shape = move |p: V3| {
        let q = r.inv(p - c).zip(rad, |a, b| a / b);
        flats.iter().fold(q.len() - 1.0, |d, (n, h)| d.max(n.dot(q) - h)) * least * 0.9 + 0.07 * rough.at(p)
    };
    Func(shape, c - e, c + e)
}

/// Great helm: flat-topped, a ridge down the front, eye slits under a riveted cross, breaths.
fn helm(cfg: &Cfg, o: &mut Vec<Op>, c: V3, m: M3) {
    const H: f64 = 3.3;
    let (relief, slit) = (cfg.pick(0.2, 0.15), cfg.pick(0.2, 0.28));
    let (hole, xs, zs) = cfg.choose((0.24, &[0.95, 1.75][..], &[-0.55, -1.3, -2.05][..]), (0.4, &[1.4][..], &[-0.6, -1.95][..]));
    let shape = move |p: V3| {
        let V3([x, y, z]) = m.inv(p - c);
        let (a, front) = (x.abs(), y < 0.0);
        let taper = 1.0 - 0.13 * (z / H).clamp(-0.2, 1.0).powi(2) - if z < -0.4 { 0.05 } else { 0.0 };
        let r = (x / 2.75).hypot((if front { y * 0.93 + 0.28 * a } else { y }) / 3.1) / taper;
        let mut d = (r - 1.0) * 2.75;
        if (z - 0.75).abs() < 0.42 || (a < 0.42 && front) || (z - H + 0.35).abs() < 0.3 || (z + H - 0.35).abs() < 0.35 {
            d -= relief;
        }
        if front {
            if (z - 0.75).abs() < slit && a > 0.5 && a < 2.1 {
                d += 0.7;
            }
            for bx in xs {
                for bz in zs {
                    d = d.max((hole - (a - bx).hypot(z - bz)).min(d + 0.7));
                }
            }
        }
        let cap = z - H - 0.25 * (1.0 - r.clamp(0.0, 1.0).powi(2));
        d.max(cap).max(-z - H) * 0.8
    };
    let e = v(4.0, 4.0, 4.4);
    o.push(add(Func(shape, c - e, c + e), 0.0));
    for (x, y, z) in [(0.0, -3.15, 0.75), (-2.3, -2.2, 0.75), (2.3, -2.2, 0.75), (0.0, -2.91, 2.4), (0.0, -3.15, -2.3)] {
        o.push(add(Sphere(c + m * v(x, y, z), 0.3), 0.04)); // rivets
    }
}

/// Cloth: a dense set of surface points with a ball of radius th round each. Farther than 1 mm off, the distance is cut
/// to 1 mm, so blend it with a small k only.
fn sheet(pts: Vec<V3>, th: f64) -> impl Prim {
    let cell = |p: V3| p.0.map(|a| a.floor() as i32);
    let lo = pts.iter().copied().reduce(V3::min).expect("no points") - V3::splat(th);
    let hi = pts.iter().copied().reduce(V3::max).expect("no points") + V3::splat(th);
    let mut cells: HashMap<[i32; 3], Vec<V3>> = HashMap::new();
    pts.into_iter().for_each(|p| cells.entry(cell(p)).or_default().push(p));
    let dist = move |p: V3| {
        let [x, y, z] = cell(p);
        let mut d2 = 1.0f64;
        for i in 0..27 {
            if let Some(near) = cells.get(&[x + i / 9 - 1, y + i / 3 % 3 - 1, z + i % 3 - 1]) {
                d2 = near.iter().fold(d2, |b, q| b.min((p - *q).dot(p - *q)));
            }
        }
        d2.sqrt() - th
    };
    Func(dist, lo, hi)
}

/// Heater shield with a rim, a cross and a sword cut; w: half width, h: height above its center.
fn shield(cfg: &Cfg, c: V3, m: M3, w: f64, h: f64) -> impl Prim {
    let (th, cut) = (cfg.pick(0.5, 0.72), cfg.pick(0.17, 0.0));
    let shape = move |p: V3| {
        let V3([x, y, z]) = m.inv(p - c);
        let y = y - 0.07 * x * x;
        let t = ((h * 0.35 - z) / (h * 1.35)).clamp(0.0, 1.0);
        let half = w * (1.0 - t.powf(2.2)).max(0.0).sqrt();
        let e = ((x.abs() - half) * 0.8).max(z - h);
        let front = y < 0.0;
        let rim = if e > -0.6 { 0.2 } else { 0.0 };
        let cross = if front && (x.abs() < 0.55 || (z - h * 0.35).abs() < 0.55) { 0.22 } else { 0.0 };
        let gash = if front && (x * 0.8 + z * 0.6 - 2.4).abs() < cut { 0.32 } else { 0.0 };
        e.max(y.abs() - th - f64::max(rim, cross) + gash) * 0.85
    };
    let e = m.extent(v(w + 0.3, 1.8, h * 1.05));
    Func(shape, c - e, c + e)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 1095;
    let (r, h, r_top) = base_dims(DIAM);
    let at = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let mut rng = Rng::new(SEED);
    let mut o: Vec<Op> = Vec::new();

    // cairn
    o.push(add(Ellipsoid(at(0.0, 1.0, 0.0), v(6.3, 5.6, 5.0), M3::ID), 0.0));
    for (n, ring, z, q) in [(13, 7.0, 0.9, 1.9), (10, 5.3, 2.7, 1.8), (7, 3.4, 4.4, 1.7), (3, 1.3, 5.3, 1.6)] {
        for i in 0..n {
            let a = TAU * (f64::from(i) + rng.uniform(-0.2, 0.2)) / f64::from(n) + ring;
            let rad = V3(std::array::from_fn(|_| rng.uniform(0.85, 1.15))).zip(v(q, q * 0.85, q * 0.68), |a, b| a * b);
            o.push(add(stone(at(ring * a.cos(), 1.0 + ring * 0.9 * a.sin(), z), rad, &mut rng), 0.06));
        }
    }

    // greatsword, point down; j: a point in its frame, z along the blade from the ground up
    let sm = rot(0.0, 4.0, -10.0);
    let s0 = at(0.0, 1.2, 4.0);
    let j = |x: f64, y: f64, z: f64| s0 + sm * v(x, y, z);
    let thick = cfg.pick(0.75, 0.95);
    let blade = move |p: V3| {
        let V3([x, y, z]) = sm.inv(p - s0);
        let notch = if x > 0.0 && (z - 4.4 - 0.4 * x).abs() < 0.25 {
            0.35
        } else if x < 0.0 && (z - 7.1 + 0.4 * x).abs() < 0.22 {
            0.3
        } else {
            0.0
        };
        let t = thick - 0.24 * ((x.abs() - 0.5) / 0.9).clamp(0.0, 1.0) - if x.abs() < 0.33 { 0.2 } else { 0.0 };
        ((x.abs() - 1.45 + notch).max(y.abs() - t) * 0.85).max((z - 5.0).abs() - 6.5)
    };
    o.push(add(Func(blade, s0 + v(-2.6, -2.6, -2.0), s0 + v(2.6, 2.6, 12.0)), 0.0));
    let guard = [(-5.4, 10.6), (-2.5, 11.1), (0.0, 11.2), (2.5, 11.1), (5.4, 10.6)].map(|(x, z)| j(x, 0.0, z));
    o.push(add(Tube::new(&guard, &[0.85, 0.68, 0.8, 0.68, 0.85], false), 0.1));
    o.push(add(rod(j(0.0, 0.0, 11.0), j(0.0, 0.0, 14.0), 0.8), 0.1));
    let (hc, hm) = (j(0.0, -0.2, 15.6), sm * rot(7.0, -5.0, 12.0));
    helm(cfg, &mut o, hc, hm);

    // cloak tied to the crossguard, blown to the back; a: across, t: down
    let ph = rng.uniforms(0.0, 6.28, 3);
    let mut cloak = Vec::new();
    for a in linspace(-1.0, 1.0, 110) {
        for t in linspace(0.0, 1.0, 110) {
            let end = 0.9 + 0.1 * (9.0 * a + ph[1]).sin() + 0.05 * (23.0 * a + ph[2]).sin();
            if t > end || ((a - 0.45) * 5.0).hypot((t - 0.62) * 9.0) < 0.75 {
                continue; // below the torn hem, or in the hole
            }
            let folds = (0.25 + 0.7 * t) * (6.5 * a + ph[0] + 0.8 * t).sin() + 0.25 * (14.0 * a + 2.0 * t).sin();
            let y = 1.0 + 0.6 * (t * 6.0).min(1.0) + 4.4 * t.powf(1.2) + folds;
            cloak.push(at(a * (4.2 + 2.0 * t) + 0.8 * t, y, 14.9 - 0.7 * a * a * (1.0 - t) - 10.8 * t));
        }
    }
    o.push(add(sheet(cloak, cfg.pick(0.48, 0.78)), 0.15));
    for sx in [-1.0, 1.0] {
        for q in [-0.35, 0.35] {
            let knot: Vec<V3> = linspace(0.0, TAU, 10).map(|k| j(sx * 3.7 + q, 0.98 * k.cos(), 10.95 + 0.98 * k.sin())).collect();
            o.push(add(even(&knot, cfg.pick(0.36, 0.55)), 0.08));
        }
    }
    let shm = rot(-24.0, 0.0, 34.0) * rot(0.0, 8.0, 0.0);
    let shc = at(5.0, -4.7, 3.9);
    o.push(add(shield(cfg, shc, shm, 2.9, 3.5), 0.0));

    // ravens
    const S: f64 = 0.92;
    let top = hc + hm * v(0.0, 0.0, 3.5); // croaking on the helm
    let [hx, hy, hz] = hm.0;
    raven(cfg, &mut o, &Raven {
        c: top + v(0.0, 0.35, 3.6), fwd: v(-0.12, -0.85, 0.42), up: UP, s: 1.05,
        wings: Some([(44.0, 66.0, 8.0), (40.0, 62.0, 8.0)]), gape: 30.0, look: v(-0.2, -0.9, 0.5),
        feet: [(top - hx * 1.05 - hy * 0.2, hz), (top + hx * 1.05 - hy * 0.2, hz)],
    });
    let g = j(5.2, 0.0, 11.5); // on the left end of the crossguard
    raven(cfg, &mut o, &Raven {
        c: g + v(0.7, -0.7, 3.2), fwd: v(0.75, -0.6, 0.12), up: UP, s: S,
        wings: Some([(62.0, 78.0, 0.0), (24.0, 48.0, 6.0)]), gape: 24.0, look: v(0.45, -0.9, -0.15),
        feet: [(g + v(-0.3, -0.2, 0.0), UP), (g + v(0.5, 0.0, -0.1), UP)],
    });
    let g = j(-5.0, 0.0, 11.5); // on the right end, picking at the eye slit
    raven(cfg, &mut o, &Raven {
        c: g + v(-1.3, -1.7, 3.0), fwd: v(0.62, -0.3, 0.42), up: UP, s: S,
        wings: Some([(58.0, 74.0, 0.0), (34.0, 58.0, 0.0)]), gape: 0.0, look: v(0.93, 0.12, 0.32),
        feet: [(g + v(0.3, -0.2, 0.0), UP), (g + v(-0.5, 0.0, -0.1), UP)],
    });
    let st = shc + shm * v(0.0, 0.1, 3.5); // landing on the shield
    raven(cfg, &mut o, &Raven {
        c: st + v(0.5, -0.3, 3.0), fwd: v(0.45, -0.85, -0.1), up: v(0.1, 0.1, 1.0), s: S,
        wings: Some([(42.0, 66.0, 14.0), (30.0, 56.0, 14.0)]), gape: 0.0, look: v(0.1, -0.9, -0.35),
        feet: [(st - shm.0[0] * 0.8, UP), (st + shm.0[0] * 0.8, UP)],
    });
    raven(cfg, &mut o, &Raven { // jumping off the stones
        c: at(-6.6, -2.4, 9.6), fwd: v(-0.5, -0.75, 0.45), up: UP, s: S,
        wings: Some([(30.0, 50.0, 10.0), (48.0, 66.0, 10.0)]), gape: 20.0, look: v(-0.5, -0.85, 0.15),
        feet: [(at(-6.0, -1.7, 5.3), v(-0.5, -0.5, 0.7)), (at(-4.6, -2.8, 5.1), v(-0.5, -0.5, 0.7))],
    });
    raven(cfg, &mut o, &Raven { // climbing away from the cloak
        c: at(-2.8, 7.0, 13.0), fwd: v(-0.45, 0.75, 0.5), up: UP, s: S,
        wings: Some([(34.0, 56.0, 10.0), (26.0, 50.0, 10.0)]), gape: 22.0, look: v(-0.3, 0.95, 0.2),
        feet: [(at(-1.6, 5.2, 10.6), v(-0.1, 0.9, 0.3)), (at(-3.4, 5.2, 10.6), v(-0.1, 0.9, 0.3))],
    });
    raven(cfg, &mut o, &Raven { // tearing at the hem
        c: at(2.8, 7.6, 4.6), fwd: v(-0.85, -0.12, 0.42), up: UP, s: S,
        wings: Some([(58.0, 74.0, 0.0), (76.0, 96.0, 0.0)]), gape: 0.0, look: v(-0.75, -0.6, 0.45),
        feet: [(at(3.3, 7.0, 1.6), UP), (at(3.5, 8.8, 1.0), UP)],
    });

    // ribbon tied to the helm, in the claws of the one that leaves with it
    let tie = hc + hm * v(1.9, 2.0, 1.6);
    let rb = at(4.6, 5.0, 22.6);
    let line = spline(&[tie, tie + v(1.4, 1.2, 0.6), tie.lerp(rb, 0.5) + v(0.3, 1.3, -0.2), rb + v(0.0, 0.0, -0.1),
        rb + v(0.6, 1.3, -1.4), rb + v(0.0, 1.9, -3.2)], 12);
    let mut ribbon = Vec::new();
    for a in linspace(-1.0, 1.0, 14) {
        for t in linspace(0.0, 1.0, 160) {
            let (s, c) = (5.0 * t).sin_cos();
            ribbon.push(line[(t * (line.len() - 1) as f64) as usize] + v(0.4 * s, -0.3 * s, c * 0.9 + 0.2) * (a * 0.75));
        }
    }
    o.push(add(sheet(ribbon, cfg.pick(0.4, 0.66)), 0.08));
    raven(cfg, &mut o, &Raven {
        c: rb + v(0.3, 0.5, 2.8), fwd: v(0.62, 0.2, 0.62), up: UP, s: S,
        wings: Some([(30.0, 55.0, 6.0), (46.0, 66.0, 6.0)]), gape: 0.0, look: v(0.75, -0.25, 0.3),
        feet: [(rb + v(0.1, 0.2, 0.2), UP), (rb + v(-0.4, -0.2, 0.2), UP)],
    });

    // the one in front, with the signet ring
    let fr = at(-1.9, -7.0, 0.0);
    let (beak, head) = raven(cfg, &mut o, &Raven {
        c: fr + v(0.0, 0.0, 5.2), fwd: v(-0.8, -0.42, 0.34), up: UP, s: S,
        wings: None, gape: 0.0, look: v(-0.35, -0.9, 0.0),
        feet: [(fr + v(0.2, 0.7, 2.0), UP), (fr + v(-0.3, -0.8, 2.0), UP)],
    });
    let (c, rr) = (beak - head.0[2] * 0.55, cfg.pick(0.9, 1.15));
    let ring: Vec<V3> = linspace(0.0, TAU, 18).map(|k| c + (head.0[0] * k.cos() + head.0[2] * k.sin()) * rr).collect();
    o.push(add(even(&ring, cfg.pick(0.36, 0.6)), 0.05));
    o.push(add(Ellipsoid(c - head.0[2] * (rr + 0.15), v(0.75, 0.75, 0.5), M3::ID), 0.05));
    o.push(add(stone(at(-2.6, -7.8, 0.8), v(3.0, 2.3, 1.5), &mut rng), 0.12));

    let w = r + 0.2;
    let mut f = Field::new(v(-w, -w, h - 0.7), v(w, w, h + 38.0), cfg.vox(cfg.pick(0.145, 0.148)));
    f.apply_ops(&o);
    f.map(|p, d| {
        let rim = r_top - 0.2 + 0.95 * ((p[2] - h - 1.0) / 3.0).clamp(0.0, 1.0); // may overhang higher up
        let d = d.max(h - 0.6 - p[2]).max(p[0].hypot(p[1]) - rim);
        if d == 0.0 { 1e-4 } else { d }
    });
    f.fill_voids();
    let highest = f.d.iter().enumerate().filter(|(_, d)| **d < 0.0).map(|(i, _)| i % f.n[2]).max().unwrap_or(0);
    let crown = f.lo[2] + f.h * highest as f64 - h;
    let mut parts = textured_base(DIAM, Style::Earth, SEED, cfg)?.union(&f.to_solid()?).decompose();
    parts.sort_by(|a, b| b.volume().total_cmp(&a.volume()));
    if let Some(p) = parts.iter().skip(1).find(|p: &&Manifold| p.volume() > 0.05) {
        return Err(format!("loose part of {:.2} mm3 at {:?}", p.volume(), p.bounding_box().map(|b| b.min())).into());
    }
    figure(parts.swap_remove(0), &[("figure_height", crown)])
}
