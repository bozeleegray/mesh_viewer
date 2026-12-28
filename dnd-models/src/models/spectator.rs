//! Spectator, Medium, 25 mm base: a small eye tyrant bound to guard a treasure, hovering watchfully over a locked chest.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{frame, linspace, rot, v, M3, UP, V3};
use crate::kits::limbs::chain;
use crate::kits::monster::num::{arclen, interp3};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, ops_bounds, sub, Cone, Cuboid, Ellipsoid, Field, Func, Local, Op, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

const RAD: V3 = v(7.5, 7.0, 6.7);
const EYE: V3 = v(0.0, -5.0, 1.5);
const EYE_R: f64 = 3.35;
/// Unit direction from degrees: az from the front (-Y) toward its left (+X), el up.
fn dir(az: f64, el: f64) -> V3 {
    let (a, e) = (az.to_radians(), el.to_radians());
    v(a.sin() * e.cos(), -a.cos() * e.cos(), e.sin())
}

fn curve(p0: V3, p1: V3, p2: V3, n: usize) -> Vec<V3> {
    linspace(0.0, 1.0, n).map(|t| p0 * (1.0 - t).powi(2) + p1 * (2.0 * t * (1.0 - t)) + p2 * (t * t)).collect()
}

/// Lidded eyeball: iris ring, cut round pupil, and two lid shells whose edges stand at the given elevations (deg).
fn eye(cfg: &Cfg, c: V3, look: V3, r: f64, up: V3, open_up: f64, open_lo: f64, lid: f64) -> Vec<Op> {
    let (mut u, mut vv, w) = frame(look, up);
    if vv.dot(up) < 0.0 {
        (u, vv) = (-u, -vv);
    }
    let mut ops = vec![add(Sphere(c, r), 0.0)];
    let shell = move |p: V3| {
        let (dx, dy, dz) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let [a, b, d] = [u, vv, w].map(|q| (p - c).dot(q));
        let rad = (dx * dx + dy * dy + dz * dz).sqrt();
        // the opening is an almond: the lid edges meet at the corners
        let s = (1.0 - (a / (r * 0.96)).powi(2)).clamp(0.0, 1.0);
        let (hi, lo) = (r * open_up.to_radians().sin() * s, -r * open_lo.to_radians().sin() * s);
        let gap = (b - hi).max(lo - b).max(-d); // < 0 inside the opening
        (rad - (r + lid)).max(-gap * 0.9)
    };
    let e = r + lid + 0.2;
    ops.push(add(Func(shell, c - V3::splat(e), c + V3::splat(e)), 0.05));
    for [s, op] in [[1.0_f64, open_up], [-1.0, open_lo]] {
        // rolled lid margins
        let mut pts = Vec::new();
        for x in linspace(-0.93, 0.93, 15) {
            let y = s * op.to_radians().sin() * (1.0 - (x / 0.96).powi(2));
            pts.push(c + (u * x + vv * y + w * (1.0 - x * x - y * y).max(0.0).sqrt()) * (r + lid * 0.55));
        }
        ops.extend(even(&pts, cfg.pick(0.3, 0.45).max(lid * 0.62), 0.08));
    }
    let ir = r * 0.5;
    let ring = linspace(0.0, 2.0 * PI, 25)
        .map(|a| c + w * (r * r - ir * ir).sqrt() + (u * a.cos() + vv * a.sin()) * ir)
        .collect::<Vec<_>>();
    ops.extend(
        ring.windows(2)
            .map(|w| (w[0], w[1]))
            .map(|(a, b)| sub(Cone(a, b, (r * 0.045).max(0.13), (r * 0.045).max(0.13)), 0.03))
            .collect::<Vec<_>>(),
    );
    if r > 2.0 {
        for a in linspace(0.0, 2.0 * PI, 19).take(18) {
            // iris rays
            let q = [r * 0.27, r * 0.45]
                .into_iter()
                .map(|m| c + w * (r * r - m * m).sqrt() + (u * a.cos() + vv * a.sin()) * m)
                .collect::<Vec<_>>();
            ops.push(sub(Cone(q[0], q[1], 0.08, 0.13), 0.03));
        }
    }
    ops.push(sub(Sphere(c + w * r * 1.03, r * 0.24), 0.04));
    ops
}

/// Ringed fleshy stalk from root (leaving along d) to a lidded eye at end.
fn stalk(cfg: &Cfg, root: V3, d: V3, end: V3, look: V3, r_eye: f64) -> Vec<Op> {
    let qq = curve(root - d * 0.7, root + d * (end - root).len() * 0.62, end, 40);
    let rs = linspace(1.15, 0.78, 40).collect::<Vec<_>>();
    let mut ops = [vec![add(Cone(root - d * 0.8, root + d * 0.5, 1.9, 1.2), 0.6)], chain(&qq, &rs, 0.0)]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
    let n = (qq.windows(2).map(|w| (w[1] - w[0]).len()).sum::<f64>() / 0.85) as usize;
    for i in 1..n {
        // soft folds
        let j = (i as f64 * 39.0 / n as f64) as usize;
        let t = (qq[(j + 1).min(39)] - qq[j.saturating_sub(1)]).unit();
        let (u, vv, w) = frame(t, UP);
        let r = rs[j] + 0.17;
        ops.push(add(Ellipsoid(qq[j], v(r, r, 0.34), M3([u, vv, w])), 0.12));
    }
    let look = look.unit();
    let c = end + look * 0.35;
    ops.push(add(Sphere(end - look * 0.15, r_eye * 0.98), 0.4));
    [ops, eye(cfg, c, look, r_eye, v(0.0, 0.0, 1.0), 42.0, 34.0, cfg.pick(0.32, 0.5))].into_iter().flatten().collect::<Vec<_>>()
}

/// Apply ops to f, enlarging its box first so that parts reaching outside are not clipped.
fn merge(f: &Field, ops: &[Op]) -> Field {
    let (lo, hi) = ops_bounds(ops);
    let top = |i: usize| f.lo[i] + f.h * (f.n[i] - 1) as f64;
    let a = [0, 1, 2].map(|i| ((f.lo[i] - lo[i] + 0.8) / f.h).ceil().max(0.0) as usize);
    let b = [0, 1, 2].map(|i| ((hi[i] + 0.8 - top(i)) / f.h).ceil().max(0.0) as usize);
    let n = [0, 1, 2].map(|i| f.n[i] + a[i] + b[i]);
    let mut d = vec![f.d.iter().copied().fold(f32::MIN, f32::max); n.iter().product()];
    for (row, from) in f.d.chunks(f.n[2]).enumerate() {
        let (x, y) = (row / f.n[1] + a[0], row % f.n[1] + a[1]);
        let at = (x * n[1] + y) * n[2] + a[2];
        d[at..at + from.len()].copy_from_slice(from);
    }
    let mut g = Field { lo: f.lo - V3(a.map(|i| i as f64 * f.h)), h: f.h, n, d };
    g.apply_ops(ops);
    g
}

/// Disc of radius r and half thickness hz, axis r.0[2].
fn disc(c: V3, rr: M3, r: f64, hz: f64) -> impl Fn(V3) -> f64 + Sync + Send {
    move |p: V3| {
        let V3([x, y, z]) = rr.inv(p - c);
        (x.hypot(y) - r).max(z.abs() - hz)
    }
}

/// A coin lying on what is below it, with a dished face.
fn coin(cfg: &Cfg, c: V3, tilt: M3) -> [Op; 2] {
    let r = 0.85;
    let span = |m: f64| (c - V3::splat(r + m), c + V3::splat(r + m));
    let ((a, b), (a1, b1)) = (span(0.3), span(0.4));
    let face = disc(c + tilt.0[2] * cfg.pick(0.4, 0.56), tilt, r * 0.62, 0.13);
    [add(Func(disc(c, tilt, r, cfg.pick(0.36, 0.52)), a, b), 0.02), sub(Func(face, a1, b1), 0.02)]
}

/// Round cones of one radius through pts.
fn even(pts: &[V3], r: f64, k: f64) -> Vec<Op> {
    chain(pts, &vec![r; pts.len()], k)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1160;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let mm = rot(7.0, 0.0, 8.0) * rot(0.0, 5.0, 0.0); // peering down past the chest, head cocked
    let ll = Local { c: v(0.3, 1.3, hh + 14.0), r: mm, s: 1.0 };
    let pp = |q: V3| ll.p(q);
    // body
    // globe, jowls sagging belly
    let mut ops = vec![
        add(ll.ell(v(0.0, 0.0, 0.0), RAD, M3::ID), 0.0),
        add(ll.ell(v(0.0, -2.6, -3.2), v(6.2, 4.9, 3.7), M3::ID), 1.6),
        add(ll.ell(v(0.0, 0.8, -4.6), v(4.4, 4.4, 3.0), M3::ID), 1.5),
    ];
    ops.push(add(ll.sphere(EYE + v(0.0, 1.0, 0.0), EYE_R + 0.75), 1.4)); // orbit
    let mut f = Field::from_ops(&ops, cfg.vox(cfg.pick(0.125, 0.13)), 2.6);
    // creases: rings about the eye axis, warped, fading at the face, plus soft lumps
    let (warp, lumps) = (Noise3::new(3.4, seed), Noise3::new(1.1, seed + 1));
    f.map(|p, d| {
        if d.abs() >= 2.0 {
            return d;
        }
        let dist = (mm.inv(p - ll.c) - EYE).len();
        let fold = ((dist + warp.at(p) * 1.1) * PI / 2.1).sin().abs().powf(0.7);
        d + ((dist - 5.2) / 2.0).clamp(0.0, 1.0) * (0.42 - 0.5 * fold) + 0.07 * lumps.at(p)
    });
    let mut det = Vec::new();
    for _ in 0..95 {
        // warts, thicker over the crown and flanks
        let d = dir(rng.uniform(35.0, 325.0), rng.uniform(-35.0, 75.0));
        if let Some(p) = f.surface_point(ll.c, mm * d, 40.0) {
            let r = rng.uniform(0.28, 0.62);
            det.push(add(Sphere(p - mm * d * r * 0.35, r), 0.14));
        }
    }
    // mouth: a long shut line curling up at the corners, with swollen lips
    let mut line = Vec::new();
    for a in linspace(-68.0, 68.0, 25) {
        let w = a.abs() / 68.0;
        let p = f.surface_point(ll.c, mm * dir(a, -35.0 + 20.0 * w.powf(2.2)), 40.0).ok_or("no skin where p belongs")?;
        line.push(p);
    }
    let out = line.iter().copied().map(|p| (p - ll.c).unit()).collect::<Vec<_>>();
    let up = mm * v(0.0, 0.0, 1.0);
    det.extend(even(
        &line.iter().copied().zip(out.iter().copied()).map(|(p, o)| p + up * 0.62 - o * 0.1).collect::<Vec<_>>(),
        0.62,
        0.35,
    ));
    det.extend(even(
        &line.iter().copied().zip(out.iter().copied()).map(|(p, o)| p - up * 0.66 + o * 0.1).collect::<Vec<_>>(),
        0.72,
        0.35,
    ));
    det.extend(
        (1..line.len())
            .map(|i| (line[i - 1], line[i], out[i - 1], out[i]))
            .map(|(a, b, p, q)| sub(Cone(a + p * 0.35, b + q * 0.35, 0.34, 0.34), 0.08))
            .collect::<Vec<_>>(),
    );
    for i in [0, line.len() - 1] {
        // dimpled corners
        det.push(add(Sphere(line[i] - out[i] * 0.2, 0.85), 0.5));
    }
    for (i, ln) in [(3, 1.3), (6, 2.2), (9, 1.2), (11, 1.0), (13, 1.1), (15, 1.25), (18, 2.3), (21, 1.2)] {
        // underbite
        let (p, o) = (line[i], out[i]);
        let a = p - up * 0.6 + o * 0.25;
        let r = if ln > 2.0 { 0.62 } else { cfg.pick(0.5, 0.6) };
        det.extend(chain(
            &[a, a + up * (0.45 + ln * 0.4) + o * 0.4, a + up * (0.5 + ln) + o * 0.12],
            &[r, r * 0.92, cfg.pick(0.24, 0.5)],
            0.05,
        ));
    }
    // barbels under the chin
    for [x, y, l, sw] in [[-2.6, -4.6, 2.2, -0.8], [-0.9, -5.2, 3.0, 0.5], [1.0, -5.1, 2.5, 0.9], [2.8, -4.4, 2.0, 0.9]] {
        let q = curve(pp(v(x, y, -5.0)), pp(v(x * 1.05, y - 0.5, -6.0 - l * 0.6)), pp(v(x + sw * 0.6, y - 0.9, -5.8 - l)), 9);
        det.extend(chain(&q, &linspace(0.75, cfg.pick(0.36, 0.5), 9).collect::<Vec<_>>(), 0.3));
        det.push(add(Sphere(q[q.len() - 1], cfg.pick(0.45, 0.56)), 0.15));
    }
    // side fins: three rays with a web between them
    for sx in [-1.0, 1.0] {
        let o = pp(v(sx * 6.5, 1.0, 0.2));
        let tips = vec![pp(v(sx * 9.6, 1.9, 4.2)), pp(v(sx * 10.4, 3.2, 1.0)), pp(v(sx * 9.4, 3.6, -2.2))];
        for t in tips.iter().copied() {
            let mid = (o + t) / 2.0 + mm * v(0.0, -0.5, 0.0);
            det.extend(chain(&curve(o, mid, t, 8), &linspace(0.8, cfg.pick(0.42, 0.55), 8).collect::<Vec<_>>(), 0.25));
        }
        for (a, b) in tips.windows(2).map(|w| (w[0], w[1])) {
            // web: fan of round struts merged into a membrane
            let m0 = o + ((a + b) / 2.0 - o) * 0.76; // scalloped edge
            let edge = curve(a, m0 * 2.0 - (a + b) / 2.0, b, 13);
            det.extend(
                edge.into_iter().map(|e| add(Cone(o, o + (e - o) * 0.97, 0.6, cfg.pick(0.36, 0.52)), 0.12)).collect::<Vec<_>>(),
            );
        }
    }
    // crest down the back
    for (i, el) in [66.0, 48.0, 30.0, 12.0, -6.0, -22.0].into_iter().enumerate() {
        let d = mm * dir(180.0, el);
        let p = f.surface_point(ll.c, d, 40.0).ok_or("no skin where p belongs")?;
        let h = 1.9 - 0.2 * i as f64;
        det.push(add(Cone(p - d * 0.6, p + d * h + v(0.0, 0.0, 0.5), 0.95, cfg.pick(0.28, 0.5)), 0.3));
    }
    // brow roll over the central eye
    let brow = linspace(-72.0, 72.0, 15)
        .map(f64::to_radians)
        .collect::<Vec<_>>()
        .into_iter()
        .map(|a| EYE + v(a.sin() * 1.05, -0.3 + 0.12 * a.cos(), a.cos() * 0.9) * (EYE_R + 0.55))
        .collect::<Vec<_>>();
    let brow = brow.iter().copied().map(|q| pp(q)).collect::<Vec<_>>();
    det.extend(chain(&brow, &(0..15).map(|i| 0.45 + 0.4 * (PI * i as f64 / 14.0).sin()).collect::<Vec<_>>(), 0.9));
    let mut f = merge(&f, &det);
    let top = f.surface_point(ll.c, v(0.0, 0.0, 1.0), 40.0).ok_or("no skin where top belongs")?;
    let head_top = top[2] - hh;
    f.apply_ops(&eye(cfg, pp(EYE), mm * v(0.0, -1.0, -0.1).unit(), EYE_R, up, 36.0, 40.0, 0.5));
    // four eyestalks: root azimuth/elevation, tip offset (body frame), look, eye radius
    let mut sops = Vec::new();
    for (az, el, off, [la, le], re) in [
        (-48.0, 54.0, v(-3.8, -2.3, 5.8), [-28.0, -12.0], 1.55),
        (46.0, 58.0, v(3.0, -2.2, 7.6), [22.0, 6.0], 1.55),
        (-122.0, 52.0, v(-3.4, 2.4, 7.4), [-105.0, 4.0], 1.45),
        (128.0, 50.0, v(3.6, 2.9, 5.2), [142.0, 2.0], 1.45),
    ] {
        let d = mm * dir(az, el);
        let root = f.surface_point(ll.c, d, 40.0).ok_or("no skin where root belongs")?;
        sops.extend(stalk(cfg, root, (d + v(0.0, 0.0, 0.35)).unit(), root + mm * off, mm * dir(la, le), re));
    }
    let stalks = Field::from_ops(&sops, cfg.vox(cfg.pick(0.12, 0.128)), 0.6);
    // the column stump
    let (cx, cy) = (0.6, 3.0);
    let ztop = hh + 8.8;
    let shaft = move |p: V3| {
        let (dx, dy) = (p[0] - cx, p[1] - cy);
        let (r, th) = ((dx * dx + dy * dy).sqrt(), dy.atan2(dx));
        let rr = 3.1 - 0.3 * (12.0 * th).cos().clamp(0.0, 1.0).powf(0.7);
        let brk = ztop - 0.35 * (3.0 * th + 1.0).sin() - 0.25 * (7.0 * th).sin();
        ((r - rr) * 0.8).max((p[2] - brk).max(hh - 0.5 - p[2]))
    };
    let mut g = vec![
        add(Func(shaft, v(cx - 3.6, cy - 3.6, hh - 0.6), v(cx + 3.6, cy + 3.6, ztop + 0.8)), 0.0),
        add(Cuboid(v(cx, cy, hh + 0.5), v(4.3, 4.3, 0.8), 0.15, M3::ID), 0.05),
    ];
    for [z, r] in [[1.75, 3.55], [2.65, 3.25]] {
        // torus mouldings
        let ring = move |p: V3| ((p[0] - cx).hypot(p[1] - cy) - r + 0.2).max(0.0).hypot(p[2] - hh - z) - 0.55;
        g.push(add(Func(ring, v(cx - 4.4, cy - 4.4, hh + z - 0.7), v(cx + 4.4, cy + 4.4, hh + z + 0.7)), 0.12));
    }
    for [az, _] in [[62.0, 0.0], [-70.0, 1.0], [180.0, 0.0]] {
        // smoothed panels carrying the tally marks
        let d = dir(az, 0.0);
        let s = v(-d[1], d[0], 0.0);
        let c = v(cx, cy, hh + 5.6) + d * 2.45;
        g.push(add(Cuboid(c, v(0.85, 1.75, 1.75), 0.2, M3([d, s, v(0.0, 0.0, 1.0)])), 0.08));
        let face = c + d * 0.87;
        for (_, x) in [-1.05, -0.35, 0.35, 1.05].into_iter().enumerate() {
            g.push(sub(
                Cone(
                    face + s * x + v(0.0, 0.0, -1.05),
                    face + s * x + v(0.0, 0.0, 1.05),
                    cfg.pick(0.19, 0.24),
                    cfg.pick(0.19, 0.24),
                ),
                0.03,
            ));
        }
        if az != -70.0 {
            // a five; the watch is still counting on the right side
            g.push(sub(
                Cone(
                    face - s * 1.35 + v(0.0, 0.0, -0.75),
                    face + s * 1.35 + v(0.0, 0.0, 0.75),
                    cfg.pick(0.19, 0.24),
                    cfg.pick(0.19, 0.24),
                ),
                0.03,
            ));
        }
    }
    // iron-bound chest
    let cc = Local { c: v(-1.6, -6.4, hh + 0.1), r: rot(0.0, 0.0, -14.0), s: 1.0 };
    let (hx, hy) = (3.5, 2.2);
    g.push(add(cc.cuboid(v(0.0, 0.0, 1.3), v(hx, hy, 1.5), 0.12, M3::ID), 0.0));
    let (at, turn) = (cc.c, cc.r);
    let lid = move |grow: f64, x0: f64, x1: f64| {
        move |p: V3| {
            let V3([x, y, z]) = turn.inv(p - at);
            let z = z - 2.75;
            let r = ((y / (hy + 0.12)).powi(2) + (z / 1.75).powi(2)).sqrt();
            ((r - 1.0) * 1.75 - grow).max(-z - 0.1).max((x0 - x).max(x - x1))
        }
    };
    let q = cc.p(v(0.0, 0.0, 2.7));
    g.push(add(Func(lid(0.0, -hx, hx), q - V3::splat(5.0), q + V3::splat(5.0)), 0.02));
    for x in linspace(-1.5, 1.5, 3).map(|tt| tt * 1.45) {
        // iron bands over lid and front
        g.push(add(Func(lid(0.24, x - 0.45, x + 0.45), q - V3::splat(5.0), q + V3::splat(5.0)), 0.0));
        g.push(add(cc.cuboid(v(x, 0.0, 1.3), v(0.45, hy + 0.24, 1.5), 0.08, M3::ID), 0.0));
        for z in [0.6, 1.9] {
            for sy in [-1.0, 1.0] {
                g.push(add(cc.sphere(v(x, sy * (hy + 0.2), z), 0.26), 0.04));
            }
        }
    }
    for z in [0.75, 1.7] {
        // plank seams
        for sy in [-1.0, 1.0] {
            g.push(sub(cc.cone(v(-hx, sy * (hy + 0.05), z), v(-2.75, sy * (hy + 0.05), z), 0.13, 0.13), 0.02));
            for [x0, x1] in [[-1.6, -0.6], [0.6, 1.6], [2.75, hx]] {
                g.push(sub(cc.cone(v(x0, sy * (hy + 0.05), z), v(x1, sy * (hy + 0.05), z), 0.13, 0.13), 0.02));
            }
        }
    }
    for sx in [-1.0, 1.0] {
        // drop handles and seams on the ends
        g.push(sub(cc.cone(v(sx * (hx + 0.05), -1.9, 2.75), v(sx * (hx + 0.05), 1.9, 2.75), 0.14, 0.14), 0.02));
        let h = linspace(0.0, PI, 9).map(|a| cc.p(v(sx * (hx + 0.12), 0.95 * a.cos(), 2.0 - 0.8 * a.sin()))).collect::<Vec<_>>();
        g.extend(even(&h, cfg.pick(0.32, 0.45), 0.03));
        g.extend([h[0], h[h.len() - 1]].into_iter().map(|q| add(Sphere(q, cfg.pick(0.42, 0.52)), 0.03)).collect::<Vec<_>>());
    }
    // padlock with a keyhole
    g.push(add(cc.cuboid(v(0.0, -hy - 0.45, 1.75), v(0.85, 0.5, 0.8), 0.2, M3::ID), 0.03));
    g.extend(even(
        &linspace(0.0, PI, 9).map(|a| cc.p(v(0.55 * a.cos(), -hy - 0.4, 2.5 + 0.65 * a.sin()))).collect::<Vec<_>>(),
        cfg.pick(0.3, 0.42),
        0.03,
    ));
    g.push(sub(cc.sphere(v(0.0, -hy - 0.98, 1.95), 0.24), 0.02));
    g.push(sub(cc.cone(v(0.0, -hy - 0.98, 1.9), v(0.0, -hy - 0.98, 1.4), 0.15, 0.15), 0.02));
    // chain over the lid from floor to floor
    let mut path = Vec::new();
    for t in linspace(0.0, PI, 13) {
        path.push(cc.p(v(2.95, -(hy + 0.35) * t.cos(), 2.75 + 1.95 * t.sin())));
    }
    let path = [
        [[0.3, 1.1, 1.9].into_iter().map(|z| cc.p(v(2.95, -hy - 0.35, z))).collect::<Vec<_>>(), path].concat(),
        [1.9, 1.1, 0.3].into_iter().map(|z| cc.p(v(2.95, hy + 0.35, z))).collect::<Vec<_>>(),
    ]
    .concat();
    let seg = arclen(&path);
    let n = (seg[seg.len() - 1] / 0.95) as usize;
    let pts = linspace(0.0, seg[seg.len() - 1], n).map(|s| interp3(s, &seg, &path)).collect::<Vec<_>>();
    let ax = cc.r * v(1.0, 0.0, 0.0);
    for i in 0..n - 1 {
        // alternating flat and edge-on links
        let t = (pts[i + 1] - pts[i]).unit();
        let nr = t.cross(ax);
        let m = (pts[i] + pts[i + 1]) / 2.0;
        let [wide, thin] = if i % 2 == 0 { [ax, nr] } else { [nr, ax] };
        g.push(add(Ellipsoid(m, v(0.52, cfg.pick(0.36, 0.5), 0.72), M3([wide, t.cross(wide), t])), 0.03));
        if i % 2 == 0 && !cfg.fdm {
            for s in [1.0, -1.0] {
                g.push(sub(Sphere(m + thin * s * 0.36, 0.17), 0.02));
            }
        }
    }
    // coins, goblet, dagger
    for [x, y, z, rx, ry] in [
        [4.4, -7.2, 0.45, 5.0, 0.0],
        [5.3, -6.3, 0.45, 0.0, 6.0],
        [4.6, -6.2, 0.95, 8.0, -6.0],
        [5.0, -7.0, 1.35, -6.0, 10.0],
        [6.4, -7.4, 0.4, 0.0, -5.0],
        [3.4, -9.0, 0.45, 6.0, 3.0],
        [6.9, -5.4, 0.45, -5.0, 8.0],
        [-7.4, -4.6, 0.45, 4.0, 4.0],
        [-7.9, -3.4, 0.5, -8.0, 10.0],
        [-6.4, -8.0, 0.4, 0.0, 5.0],
        [1.2, -10.2, 0.4, 5.0, 0.0],
    ] {
        g.extend(coin(cfg, v(x, y, hh + z), rot(rx, ry, rng.uniform(0.0, 90.0))));
    }
    // goblet on its side
    let gg = Local { c: v(8.3, -2.2, hh + 1.35), r: rot(0.0, 0.0, 25.0) * rot(96.0, 0.0, 0.0), s: 1.0 };
    g.push(add(gg.ell(v(0.0, 0.0, 1.2), v(1.5, 1.5, 1.8), M3::ID), 0.05));
    g.push(sub(gg.cuboid(v(0.0, 0.0, 3.0), v(2.0, 2.0, 0.9), 0.0, M3::ID), 0.05));
    g.push(sub(gg.ell(v(0.0, 0.0, 2.2), v(cfg.pick(0.75, 0.45), cfg.pick(0.75, 0.45), 1.1), M3::ID), 0.05));
    g.push(add(gg.cone(v(0.0, 0.0, -1.7), v(0.0, 0.0, 0.2), 0.45, 0.45), 0.2));
    g.push(add(gg.sphere(v(0.0, 0.0, -0.8), 0.68), 0.1));
    g.push(add(gg.ell(v(0.0, 0.0, -1.9), v(1.25, 1.25, cfg.pick(0.5, 0.68)), M3::ID), 0.1));
    let kk = Local { c: v(-8.4, 2.4, hh + 0.62), r: rot(0.0, 0.0, 74.0), s: 1.0 }; // dagger
    g.push(add(kk.ell(v(2.4, 0.0, 0.0), v(3.0, 0.8, cfg.pick(0.45, 0.6)), M3::ID), 0.03));
    g.push(add(kk.cone(v(-0.3, -1.15, 0.0), v(-0.3, 1.15, 0.0), 0.42, 0.42), 0.03));
    g.push(add(kk.cone(v(-0.3, 0.0, 0.0), v(-2.1, 0.0, 0.0), 0.42, 0.42), 0.03));
    g.push(add(kk.sphere(v(-2.4, 0.0, 0.0), 0.62), 0.05));
    for _ in 0..16 {
        // chips fallen from the column
        let (a, r) = (rng.uniform(0.0, PI), rng.uniform(6.4, r_top - 1.1));
        let s = rng.uniform(0.4, 0.85).max(cfg.pick(0.4, 0.7));
        g.push(add(
            Cuboid(
                v(r * a.cos(), r * a.sin(), hh + 0.25),
                v(s, s * 0.8, s * 0.75),
                0.12,
                rot(rng.uniform(-30.0, 30.0), rng.uniform(-30.0, 30.0), rng.uniform(0.0, 90.0)),
            ),
            0.03,
        ));
    }
    let mut ground = Field::from_ops(&g, cfg.vox(cfg.pick(0.125, 0.13)), 0.5);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.15);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&f.to_solid()?).union(&stalks.to_solid()?), &[("head_top", head_top)])
}
