//! Clothes of the arctic people, for Rust figures (Snow-Block Builder, Kayak Hunter, Fish Smoker, Signal Watcher, Hide
//! Scraper, Bone Carver, Fur Trader, Trapper; no Python original): fur trim, coat, hood, boots, sleeves, mittens and hands; a
//! woman's face; a spring trap.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::{curve, grip, hoop, interp, mix, shoe, two_bone, Gown, Local};
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Func, Op, Prim, Sphere, Tube};
use crate::{union, Cfg};
use std::f64::consts::{PI, TAU};

/// Fur trim: a roll through `p` (closed) with tufts that point along `out` and droop by `down`.
pub fn fur(cfg: &Cfg, p: &[V3], out: &[V3], r: f64, l: f64, down: V3, seed: u64) -> Vec<Op> {
    let r = r.max(cfg.pick(0.42, 0.58));
    let l = l * cfg.pick(1.0, 0.45);
    let mut o = vec![add(Tube::new(p, &vec![r; p.len()], true), 0.12)];
    let mut rng = Rng::new(seed);
    let len: f64 = p.windows(2).map(|w| (w[1] - w[0]).len()).sum();
    if cfg.fdm && len < 9.0 {
        // cuffs and boot tops: the few tufts that fit would read as fingers
        o[0] = add(Tube::new(p, &vec![0.72; p.len()], true), 0.12);
        return o;
    }
    let rows = if cfg.fdm { 1 } else { 3 };
    let n = (len / cfg.pick(0.72, 0.95)) as usize;
    for row in 0..rows {
        for i in 0..n {
            let t = (i as f64 + row as f64 / rows as f64 + rng.uniform(-0.12, 0.12)).rem_euclid(n as f64) / n as f64 * (p.len() - 1) as f64;
            let (j, u) = (t as usize, t.fract());
            let k = (j + 1).min(p.len() - 1);
            let (q, x) = (mix(p[j], p[k], u), mix(out[j], out[k], u).unit());
            let side = (p[k] - p[j]).unit();
            let lift = [0.75, 0.2, 1.3][row];
            let d = (x * lift + down + side * rng.uniform(-0.3, 0.3)).unit();
            let a = q + x * (r * 0.3);
            let m = a + d * (r + l * 0.4);
            let e = m + (d + down * 0.5 + side * rng.uniform(-0.3, 0.3)).unit() * (l * rng.uniform(0.35, 0.6));
            let w = cfg.choose([0.46, 0.44, 0.26], [0.62, 0.6, 0.52]);
            o.push(add(Tube::new(&[a, m, e], &w, true), cfg.pick(0.09, 0.25)));
        }
    }
    o
}

/// Closed circle round an axis, and the directions out of it.
pub fn circle(c: V3, m: M3, rx: f64, ry: f64) -> (Vec<V3>, Vec<V3>) {
    linspace(0.0, TAU, 33).map(|a| (c + m * v(rx * a.sin(), -ry * a.cos(), 0.0), m * v(a.sin(), -a.cos(), 0.0))).unzip()
}

/// Folds of a coat: deep at the hem, shallow over the chest.
fn coat_folds(a: f64, z: f64) -> f64 {
    0.2 * (6.0 * a + 0.7 * (2.0 * a).sin()).cos() * ((0.6 - z) / 3.0).clamp(0.0, 1.0)
        + 0.12 * (5.0 * a + 1.1 * z).cos() * ((z - 1.6) / 1.5).clamp(0.0, 1.0) * ((7.0 - z) / 2.0).clamp(0.0, 1.0)
}

/// Coat on the trunk (origin at the pelvis, shoulders at z = 6.9): down to `hem` (below 0), there `flare` mm wider than
/// at the waist, and `grow` mm wider everywhere (for a layer over another).
pub fn coat(trunk: Local, hem: f64, flare: f64, grow: f64) -> Gown<fn(f64, f64) -> f64> {
    let mut rows = vec![
        [hem, 3.0 + flare, 2.55 + 0.95 * flare, 0.0, 0.1],
        [0.42 * hem, 3.0 + 0.6 * flare, 2.55 + 0.55 * flare, 0.0, 0.1],
        [1.2, 3.0, 2.55, 0.0, 0.0],
        [3.4, 3.1, 2.5, 0.0, 0.0],
        [5.7, 3.2, 2.4, 0.0, 0.05],
        [7.4, 2.75, 2.0, 0.0, 0.15],
        [8.7, 1.65, 1.5, 0.0, 0.1],
    ];
    for r in &mut rows {
        r[1] += grow;
        r[2] += grow;
    }
    Gown { rows, folds: coat_folds, frame: trunk }
}

/// Fur along the hem of a coat.
pub fn hem_fur(cfg: &Cfg, g: &Gown<fn(f64, f64) -> f64>, seed: u64) -> Vec<Op> {
    let z = g.rows[0][0] + 0.25;
    let (p, x): (Vec<V3>, Vec<V3>) = linspace(0.0, 360.0, 41).map(|a| g.on(a, z, -0.1)).unzip();
    fur(cfg, &p, &x, 0.55, 0.95, UP * -0.8, seed)
}

/// Leg from the hip to the ankle in a fur boot with a drawstring. The sole is 1.32 mm under the ankle; `pole`: where the
/// knee points.
pub fn boot_leg(cfg: &Cfg, hip: V3, ankle: V3, fwd: V3, pole: V3, seed: u64) -> Vec<Op> {
    let (k, a) = two_bone(hip, ankle, 4.35, 4.2, pole);
    let d = (a - k).unit();
    let top = k + d * 1.3;
    let mut o = vec![add(union![0.4; Cone(hip, k, 1.75, 1.35), Cone(k, a, 1.3, 1.05)], 0.3)];
    o.extend(shoe(a, fwd, 1.08));
    o.push(add(union![0.4; Cone(top, a, 1.42, 1.2), Ellipsoid(a - UP * 0.1, v(1.25, 1.3, 1.1), M3::ID)], 0.12));
    let (p, x) = circle(top, basis(d * -1.0, fwd), 1.32, 1.32);
    o.extend(fur(cfg, &p, &x, 0.5, 0.8, d * 0.8, seed));
    o.push(add(hoop(mix(top, a, 0.88), d, 1.26, cfg.pick(0.26, 0.38)), 0.05));
    o
}

/// Thick mitten closed round a rod of radius rh at c; `out` and `thumb` as in `folk::grip`.
pub fn mitt(cfg: &Cfg, c: V3, axis: V3, out: V3, rh: f64, thumb: f64) -> Vec<Op> {
    let m = basis(axis, out);
    let [u, o, w] = m.0;
    let ring = |z: f64, a: f64, r: f64| c + w * z + (o * a.to_radians().cos() + u * a.to_radians().sin()) * r;
    let roll = |z: f64| Tube::new(&linspace(-30.0, 205.0, 9).map(|a| ring(z, a, rh + 0.42)).collect::<Vec<_>>(), &[0.62; 9], true);
    let mut ops = vec![
        add(union![0.5; Ellipsoid(c + o * (rh + 0.45), v(1.0, 0.7, 1.3), m), roll(-0.62), roll(0.0), roll(0.62)], 0.1),
        add(curve(&[ring(thumb * 0.7, 10.0, rh + 0.7), ring(thumb * 1.4, 60.0, rh + 0.6), ring(thumb * 1.35, 150.0, rh + 0.45)], &[0.62, 0.6, 0.52]), 0.12),
    ];
    if !cfg.fdm {
        // seam round the edge of the mitten
        ops.push(sub(curve(&linspace(-20.0, 190.0, 8).map(|a| ring(-thumb * 0.75, a, rh + 1.02)).collect::<Vec<_>>(), &[0.1]), 0.04));
    }
    ops
}

/// The sleeve of `sleeve` on an arm whose shoulder, elbow and wrist are known, and the bare end of the forearm (radii r0, r1).
pub fn sleeve_on(cfg: &Cfg, [sh, e, w]: [V3; 3], (r0, r1): (f64, f64), seed: u64) -> Vec<Op> {
    let (u, d) = ((e - sh).unit(), (w - e).unit());
    let cuff = w - d * 0.7;
    let mut o = vec![add(union![0.4; Sphere(sh, 1.7), Cone(sh, e, 1.6, 1.42), Cone(e, cuff, 1.42, 1.15)], 0.4)];
    // creases on the inner side of the elbow
    for (p, a, r) in [(mix(sh, e, 0.6), (u + d * 0.25).unit(), 1.68), (mix(sh, e, 0.84), (u + d * 0.5).unit(), 1.64), (mix(e, w, 0.18), (d + u * 0.5).unit(), 1.6)] {
        o.push(sub(hoop(p + (mix(sh, w, 0.5) - e).unit() * 0.13, a, r, 0.18), 0.25));
    }
    let (p, x) = circle(cuff, basis(d, UP + v(0.1, 0.2, 0.0)), 1.14, 1.14);
    o.extend(fur(cfg, &p, &x, 0.48, 0.7, d * -0.35, seed));
    o.push(add(Cone(cuff, w, r0, r1), 0.1));
    o
}

/// Hand whose fingers are bent one by one: palm center c, fingers along `fwd`, a left or a right one. fingers: from the
/// index to the little finger, the bend at each joint in degrees and the length (1; a stump about 0.35). thumb: 0 spread,
/// 1 laid across the palm.
#[allow(clippy::too_many_arguments)]
pub fn hand(cfg: &Cfg, c: V3, fwd: V3, palm: V3, s: f64, left: bool, fingers: [(f64, f64); 4], thumb: f64) -> Vec<Op> {
    let f = fwd.unit();
    let pn = palm.perp(f);
    let sd = pn.cross(f) * if left { -1.0 } else { 1.0 }; // away from the thumb
    let r = cfg.pick(0.27, 0.42) * s;
    let mut o = vec![add(Ellipsoid(c, v(0.88, 0.42, 0.95) * s, M3([sd, pn, f])), 0.18 * s)];
    for (i, (bend, long)) in fingers.into_iter().enumerate() {
        let x = -0.63 + 0.42 * i as f64;
        let mut p = c + sd * (x * s) + f * (0.72 * s);
        let d = (f + sd * (0.22 * x)).unit();
        o.push(add(Sphere(p, 1.15 * r), 0.05));
        let mut a = 0.0f64;
        for l in [0.68, 0.55, 0.44] {
            a += bend.to_radians();
            let q = p + (d * a.cos() + pn * a.sin()) * (l * long * s * if i == 3 { 0.85 } else { 1.0 });
            o.push(add(Cone(p, q, r, 0.95 * r), 0.04));
            p = q;
        }
    }
    let a = c - sd * (0.62 * s) - f * (0.3 * s);
    let b = a - sd * ((0.5 - 0.35 * thumb) * s) + f * (0.6 * s) + pn * ((0.25 + 0.45 * thumb) * s);
    o.push(add(Cone(a, b, 0.36 * s, 0.3 * s), 0.12));
    o.push(add(Cone(b, b + (f * (1.0 - 0.6 * thumb) + pn * 0.3 + sd * (1.2 * thumb)).unit() * (0.62 * s), 0.3 * s, r), 0.05));
    o
}

/// Hood drawn over the head l, cut off in front of the ears, with fur round the opening.
pub fn hood(cfg: &Cfg, l: &Local, seed: u64) -> Vec<Op> {
    let l = *l;
    let bag = union![0.8; l.ell([0.0, 0.55, 0.35], [2.55, 2.45, 2.6]), l.sphere([0.0, 1.5, 2.0], 1.1), l.ell([0.0, 0.9, -1.8], [2.2, 1.9, 1.5])];
    let (lo, hi) = bag.bbox();
    let mut o = vec![add(Func(move |p: V3| smax(bag.at(p), (l.c + l.r * v(0.0, -0.95 * l.s, 0.0) - p).dot(l.r.0[1]), 0.3), lo, hi), 0.12)];
    let m = l.r * M3([v(1.0, 0.0, 0.0), UP, v(0.0, -1.0, 0.0)]);
    let (p, x) = circle(l.p(0.0, -0.95, 0.05), m, 2.35 * l.s, 2.58 * l.s);
    o.extend(fur(cfg, &p, &x, 0.52, 0.9, l.dir(0.0, -1.0, 0.0) * 0.4, seed));
    o
}

/// Relief of a coat of fur, 0 to 1: locks w wide and `len` long that lie along v (u: across them).
pub fn locks(u: f64, v: f64, w: f64, len: f64) -> f64 {
    let i = (u / w).floor();
    let x = 2.0 * (u / w - i) - 1.0;
    (v / len + 0.618 * i + 0.2 * x * x).rem_euclid(1.0) * (1.0 - x * x)
}

/// Iron spring trap in the frame l (origin on the ground, the springs at both ends of x), jaws of radius r: spread flat round
/// the plate, or shut and upright.
pub fn trap(cfg: &Cfg, l: &Local, r: f64, open: bool) -> Vec<Op> {
    let t = cfg.pick(0.36, 0.5);
    let mut o = vec![
        add(l.cone([-r - 1.3, 0.0, 0.3], [r + 1.3, 0.0, 0.3], t + 0.08, t + 0.08), 0.06),
        add(l.cone([0.0, -r, 0.3], [0.0, r, 0.3], t, t), 0.06),
        add(l.ell([0.0, 0.0, 0.62], [0.85, 0.85, cfg.pick(0.32, 0.42)]), 0.05),
    ];
    for s in [-1.0, 1.0] {
        // leaf spring, pressed down or sprung up against the jaws
        let up = if open { 0.55 } else { 1.3 };
        o.push(add(l.tube(&[[s * (r - 0.1), 0.0, up], [s * (r + 0.8), 0.0, up + 0.25], [s * (r + 1.45), 0.0, 0.4]], &[t]), 0.06));
        let lean = if open { 84.0 } else { cfg.pick(5.0, 8.0) };
        let m = l.r * rot(s * lean, 0.0, 0.0);
        let q = |a: f64, k: f64| l.p(0.0, 0.0, 0.5) + m * v(k * a.sin(), 0.0, k * a.cos());
        o.push(add(Tube::new(&linspace(-PI / 2.0, PI / 2.0, 17).map(|a| q(a, r)).collect::<Vec<_>>(), &[t; 17], true), 0.05));
        // teeth, those of one jaw between those of the other
        let n = cfg.choose(6, 3);
        for i in 0..n {
            let a = -1.15 + 2.3 * (i as f64 + 0.25 + if s > 0.0 { 0.5 } else { 0.0 }) / n as f64;
            let p = q(a, r);
            let e = if open { p + l.dir(0.0, 0.0, 1.0) * 0.95 } else { q(a, r - 1.0) };
            o.push(add(Cone(p, e, t, cfg.tip(0.14)), 0.04));
        }
    }
    o
}

/// Half width of a snowshoe at y (its nose at -4.2, the end of its tail at 4.6), 0 beyond.
pub fn snowshoe_half(y: f64) -> f64 {
    interp(y, &[(-4.25, 0.0), (-4.0, 0.65), (-3.4, 1.2), (-2.4, 1.6), (-1.2, 1.7), (0.4, 1.45), (2.0, 0.85), (3.2, 0.4), (4.6, 0.2), (4.61, 0.0)])
}

/// Snowshoe in the frame l, its nose toward -y, between y0 and y1: bent frame, webbing, two bars. The ends are splintered
/// where it is broken.
pub fn snowshoe(cfg: &Cfg, l: Local, y0: f64, y1: f64) -> Vec<Op> {
    let r = cfg.pick(0.4, 0.52);
    let th = cfg.pick(0.27, 0.42);
    let web = cfg.pick(0.13, 0.08);
    let net = move |p: V3| {
        let q = l.local(p);
        let cords = web * (5.2 * (q[0] + q[1])).cos().max((5.2 * (q[0] - q[1])).cos());
        let torn = 0.3 * (6.0 * q[0]).sin();
        smax(smax((q[0].abs() - snowshoe_half(q[1])) * 0.7, (y0 - q[1] + torn).max(q[1] - y1 + torn), 0.1), q[2].abs() - th - cords, 0.1) * 0.8
    };
    let c = l.p(0.0, 0.5 * (y0 + y1), 0.0);
    let e = l.r.extent(v(2.0, 0.5 * (y1 - y0) + 0.4, 0.7));
    let mut o = vec![add(Func(net, c - e, c + e), 0.05)];
    let (a, b) = (y0.max(-4.1), y1.min(4.6));
    for s in [-1.0, 1.0] {
        let line: Vec<V3> = linspace(a, b, 15).map(|y| l.p(s * snowshoe_half(y), y, 0.0)).collect();
        o.push(add(curve(&line, &[r]), 0.06));
        for (y, dir) in [(y0, -1.0), (y1, 1.0)] {
            if y > -4.0 && y < 4.5 {
                // splinters
                let x = s * snowshoe_half(y);
                o.push(add(l.cone([x, y, 0.0], [x + 0.25 * s, y + dir * (0.9 + 0.3 * s), 0.25], r, cfg.tip(0.12)), 0.05));
                o.push(add(l.cone([x, y, 0.0], [x - 0.3 * s, y + dir * 0.7, -0.05], 0.8 * r, cfg.tip(0.12)), 0.05));
            }
        }
    }
    for y in [-2.3, 0.6] {
        if y > a && y < b {
            o.push(add(l.cone([-snowshoe_half(y), y, 0.05], [snowshoe_half(y), y, 0.05], r, r), 0.05));
        }
    }
    o
}

/// Fur-trimmed sleeve from the shoulder sh, and the hand (or a mitten) round a rod of radius rh at c. s: -1 right, +1 left;
/// the thumb lies toward `axis` * s. `pole`: where the elbow points.
#[allow(clippy::too_many_arguments)]
pub fn sleeve(cfg: &Cfg, s: f64, sh: V3, c: V3, axis: V3, rh: f64, pole: V3, mitten: bool, seed: u64) -> Vec<Op> {
    let axis = axis.unit();
    let mut f = (c - sh).unit();
    let (mut e, mut w, mut out) = (c, c, c);
    for _ in 0..4 {
        f = f.perp(axis);
        out = axis.cross(f);
        (e, w) = two_bone(sh, c - f * 1.2 + out * (rh + 0.3), 4.5, 4.2, pole);
        f = (w - e).unit();
    }
    let (r0, r1) = if mitten { (0.9, 0.85) } else { (0.72, 0.6) };
    let mut o = sleeve_on(cfg, [sh, e, w], (r0, r1), seed);
    o.push(add(Cone(w, c + out * (rh + 0.4) - f.perp(axis) * 0.2, r1, r1 - 0.05), 0.2));
    o.extend(if mitten { mitt(cfg, c, axis, out, rh, s) } else { grip(cfg, c, axis, out, rh, 1.08, s) });
    o
}

/// Eyes of `woman`.
#[derive(Clone, Copy, PartialEq)]
pub enum Eyes {
    /// Where the pupils point (left, up), 0.2 at most.
    Open(f64, f64),
    /// Shut tight, wrinkles at the corners.
    Squeezed,
}

/// Woman's face and skull in the frame of the head, about 3.6 units wide and 4.5 high, the origin between the ears; hair or
/// a hood go over it. brows: height and arch of the right and the left eyebrow. mouth: the line between the lips.
pub fn woman(cfg: &Cfg, l: &Local, eyes: Eyes, brows: [(f64, f64); 2], mouth: &[[f64; 3]]) -> Vec<Op> {
    let mut o = vec![
        add(l.ell([0.0, 0.3, 0.2], [1.78, 2.12, 2.1]), 0.2),
        add(l.ell([0.0, -0.72, -0.75], [1.45, 1.35, 1.55]), 0.6),
        add(l.sphere([0.0, -1.56, -1.95], 0.45), 0.45),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 0.95, -1.45, -0.68], 0.55), 0.35));
        o.push(sub(l.ell([s * 0.68, -2.2, 0.04], [0.5, 0.36, 0.36]), 0.2));
        o.push(add(l.ell([s * 0.68, -1.74, 0.03], [0.43, 0.32, 0.37]), 0.04));
        match eyes {
            Eyes::Open(x, z) if !cfg.fdm => {
                o.push(sub(l.sphere([s * 0.68 + x, -2.08, z], 0.16), 0.02));
                for (h, r) in [(0.33, 0.14), (-0.32, 0.09)] {
                    let lid: Vec<[f64; 3]> = linspace(-80.0, 80.0, 7)
                        .map(|a: f64| {
                            let (n, c) = a.to_radians().sin_cos();
                            [s * (0.68 + 0.46 * n), -2.0 + 0.2 * n.abs(), 0.03 + h * c]
                        })
                        .collect();
                    o.push(add(l.tube(&lid, &[r]), 0.03));
                }
            }
            Eyes::Open(..) => {}
            Eyes::Squeezed => {
                o.push(sub(l.tube(&[[s * 0.28, -1.95, -0.04], [s * 0.68, -2.07, -0.02], [s * 1.12, -1.8, 0.12]], &[cfg.pick(0.12, 0.18)]), 0.03));
                if !cfg.fdm {
                    for (z, dz) in [(0.24, 0.16), (0.08, 0.0), (-0.08, -0.16)] {
                        o.push(sub(l.tube(&[[s * 1.22, -1.68, z], [s * 1.52, -1.42, z + dz]], &[0.08]), 0.03));
                    }
                }
            }
        }
        if !cfg.fdm {
            let (lift, arch) = if s > 0.0 { brows[1] } else { brows[0] };
            let brow: Vec<[f64; 3]> = linspace(0.25, 1.2, 6)
                .map(|x: f64| [s * x, -2.0 + 0.27 * x * x, lift + arch * (PI * x / 1.3).sin()])
                .collect();
            o.push(add(l.tube(&brow, &[0.11, 0.13, 0.09]), 0.08));
        }
        o.push(add(l.sphere([s * 0.19, -2.17, -0.66], 0.19), 0.1));
    }
    o.push(add(l.cone([0.0, -1.88, 0.3], [0.0, -2.36, -0.54], 0.19, 0.21), 0.16));
    o.push(add(l.sphere([0.0, -2.38, -0.56], 0.25), 0.1));
    o.push(add(l.ell([0.0, -1.87, -1.22], [0.48, 0.24, 0.14]), 0.08));
    o.push(add(l.ell([0.0, -1.84, -1.48], [0.42, 0.27, 0.17]), 0.08));
    o.push(sub(l.tube(mouth, &[cfg.pick(0.08, 0.13)]), 0.03));
    o
}
