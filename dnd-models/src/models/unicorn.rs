//! Unicorn, Large, 50 mm base: a proud white unicorn stepping through a woodland glade, its left foreleg
//! raised and its head held high, the long spiral horn pointing forward. It has a flowing mane, a goat-like
//! tuft of beard, a lion's tasselled tail and cloven hooves.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, frame, interp, linspace, rot, v};
use crate::kits::common::gradient;
use crate::kits::horse::whole_horse;
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Prim, Sphere, Tube, add, smax, sub};
use crate::{Built, Cfg, Manifold, Result, figure};
use std::f64::consts::PI;

fn tube(pts: &[V3], r0: f64, r1: f64, n: usize, belly: f64) -> impl Prim {
    let qq = spline(pts, n);
    let t = linspace(0.0, 1.0, qq.len()).collect::<Vec<_>>();
    Tube::new(&qq, &t.iter().copied().map(|tt| r0 + (r1 - r0) * tt + belly * (PI * tt).sin()).collect::<Vec<_>>(), true)
}

/// Fluted spiral horn: a cone whose section is a two-lobed twist.
fn horn(cfg: &Cfg, base: V3, d: V3, ll: f64, r0: f64, r1: f64) -> impl Prim + 'static {
    let (u, vv, w) = frame(d, UP);
    let turns = cfg.pick(5.0, 4.0);
    let fn_ = move |p: V3| {
        let q = p - base;
        let (h, x, y) = (q.dot(w), q.dot(u), q.dot(vv));
        let t = (h / ll).clamp(0.0, 1.0);
        let r = r0 + (r1 - r0) * t;
        let a = y.atan2(x);
        let lobe = (a - PI * 2.0 * turns * t.powf(0.92)).sin().abs();
        let tip = (x * x + y * y + (h - ll).max(0.0).powi(2)).sqrt();
        (tip - r * (0.84 + 0.3 * lobe)).max(-h - 1.2) * 0.75
    };
    Func(fn_, base - V3::splat(ll + 1.5), base + V3::splat(ll + 1.5))
}

/// Fallen log, ferns, daisies, toadstools and stones.
fn glade(cfg: &Cfg, hhh: f64, r_top: f64, rng: &mut Rng, seed: u64) -> Result<Manifold> {
    let mut gops = Vec::new();
    let (aa, bb) = (v(9.0, 17.6, hhh + 1.35), v(18.8, 5.6, hhh + 1.2));
    let w = (bb - aa).unit();
    let (lu, lv, _) = frame(w, UP);
    let ll = (bb - aa).len();
    let nz = Noise3::new(1.8, seed + 5);
    let log = move |p: V3| {
        let c = p - aa;
        let (h, x, y) = (c.dot(w), c.dot(lu), c.dot(lv));
        let (r, a) = ((x * x + y * y).sqrt(), y.atan2(x));
        let q = nz.at(p);
        let bark = 0.2 * (6.5 * a + 1.8 * q).sin().abs() + 0.12 * q;
        // sawn end, splintered end
        let ends = (-h).max(h - ll) + (if h > ll / 2.0 { 0.25 * (5.0 * a).sin() } else { 0.0 });
        let rings = if (r * 9.0).sin() > 0.2 { 0.12 } else { 0.0 };
        smax(r - (1.95 - 0.02 * h) + bark, ends + rings, 0.12) * 0.85
    };
    gops.push(add(Func(log, aa.min(bb) - V3::splat(2.6), aa.max(bb) + V3::splat(2.6)), 0.0));
    let m = aa + w * ll * 0.42;
    // snapped limb
    gops.push(add(Tube::new(&[m, m + v(-1.4, -1.2, 1.3), m + v(-2.0, -1.9, 3.0)], &[0.9, 0.7, 0.55], false), 0.3));
    for [t, o] in [[0.62, -0.5], [0.7, 0.3], [0.55, 0.4], [0.8, -0.1], [0.2, 0.5]] {
        // moss cushions
        let c = aa + w * ll * t + lu * o + v(0.0, 0.0, 1.65);
        gops.push(add(Ellipsoid(c, v(1.1, 0.95, 0.5), M3::ID), 0.3));
    }
    let mut keep = vec![
        [9.0, 17.0],
        [14.0, 11.5],
        [18.5, 5.5],
        [-3.0, -8.7],
        [3.0, -11.0],
        [-3.2, 14.3],
        [3.2, 14.3],
        [5.0, 19.0],
        [3.0, -5.0],
    ];
    let spot = |rng: &mut Rng, keep: &mut Vec<[f64; 2]>, rmin: f64, gap: f64| {
        for _ in 0..300 {
            let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(rmin, r_top - 2.2));
            let p = [r * a.cos(), r * a.sin()];
            if keep.iter().all(|[x, y]| (p[0] - x).hypot(p[1] - y) > gap) {
                keep.push(p);
                return Some(v(p[0], p[1], hhh));
            }
        }
        None
    };
    for [x, y, hh, rc] in
        [[-16.4, 8.6, 3.4, 1.75], [-14.6, 11.4, 2.3, 1.3], [-18.4, 5.6, 1.8, 1.1], [16.6, -7.8, 2.5, 1.4], [18.4, -5.2, 1.7, 1.0]]
    {
        // toadstools
        keep.push([x, y]);
        let q = v(x, y, hhh - 0.2);
        let t = q + v(0.3, -0.2, hh);
        gops.push(add(Tube::new(&[q, (q + t) / 2.0 + v(0.2, 0.1, 0.0), t], &[0.62, 0.5, 0.48], false), 0.15));
        gops.push(add(Ellipsoid(t + v(0.0, 0.0, 0.1), v(rc, rc, rc * 0.72), M3::ID), 0.12));
        gops.push(sub(Ellipsoid(t - v(0.0, 0.0, rc * 0.62), v(rc * 1.1, rc * 1.1, rc * 0.5), M3::ID), 0.1));
        gops.push(add(Cone(q, t, 0.55, 0.48), 0.1));
        for j in 0..5 {
            let a = 2.0 * PI * j as f64 / 5.0 + x;
            gops.push(add(Sphere(t + v(rc * 0.55 * a.cos(), rc * 0.55 * a.sin(), 0.1 + rc * 0.58), cfg.r_feature(0.2)), 0.05));
        }
    }
    for _ in 0..4 {
        // ferns: arched fronds with paired leaflets
        let c = spot(rng, &mut keep, 12.0, 3.8);
        let Some(c) = c else { continue };
        for j in 0..5 {
            let a = 2.0 * PI * j as f64 / 5.0 + rng.uniform(-0.3, 0.3);
            let (d, e) = (v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0));
            let qq = spline(
                &[
                    c - v(0.0, 0.0, 0.3),
                    c + d * 0.7 + v(0.0, 0.0, 1.3),
                    c + d * 1.9 + v(0.0, 0.0, 1.7),
                    c + d * 2.9 + v(0.0, 0.0, 0.9),
                ],
                5,
            );
            gops.push(add(
                Tube::new(&qq, &linspace(cfg.r_feature(0.36), cfg.r_feature(0.3), qq.len()).collect::<Vec<_>>(), false),
                0.08,
            ));
            for i in (4..qq.len() - 1).step_by(2) {
                gops.push(add(
                    Tube::new(
                        &[
                            qq[i] - e * 0.8 * (1.15 - i as f64 / 22.0) - v(0.0, 0.0, 0.15),
                            qq[i],
                            qq[i] + e * 0.8 * (1.15 - i as f64 / 22.0) - v(0.0, 0.0, 0.15),
                        ],
                        &[cfg.r_feature(0.24), cfg.r_feature(0.3), cfg.r_feature(0.24)],
                        false,
                    ),
                    0.06,
                ));
            }
        }
    }
    for _ in 0..8 {
        // daisies
        let c = spot(rng, &mut keep, 8.0, 2.9);
        let Some(c) = c else { continue };
        let tip = c + v(rng.normal(0.0, 1.0) * 0.3, rng.normal(0.0, 1.0) * 0.3, rng.uniform(1.5, 2.3));
        let n = v(rng.normal(0.0, 1.0) * 0.25, -0.45, 1.0).unit();
        let (u, vv, _) = frame(n, UP);
        gops.push(add(Cone(c - v(0.0, 0.0, 0.3), tip, 0.45, cfg.r_feature(0.4)), 0.1));
        for j in 0..7 {
            let a = 2.0 * PI * j as f64 / 7.0;
            let o = u * a.cos() + vv * a.sin();
            gops.push(add(
                Ellipsoid(tip + o * 0.75 + n * 0.05, v(0.62, cfg.r_feature(0.27), cfg.r_feature(0.26)), M3([o, n.cross(o), n])),
                0.05,
            ));
        }
        gops.push(add(Sphere(tip + n * 0.22, 0.42), 0.04));
    }
    for (c, r) in [([-18.0, -6.0], 1.4), ([5.0, -20.0], 1.0), ([-6.0, 19.0], 1.1)] {
        gops.push(add(Ellipsoid(v(c[0], c[1], hhh + 0.2), v(r * 1.3, r, r * 0.75), rot(0.0, 8.0, 30.0 * r)), 0.2));
    }
    let mut g = Field::from_ops(&gops, cfg.vox(0.112), 0.8);
    g.floor(hhh - 0.6);
    g.within(r_top - 0.2);
    g.to_solid()
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1531;
    let diam = 50.0;
    let (rr, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.117);
    let mut rng = Rng::new(seed);
    let s = 1.3;
    let y0 = 3.5;
    let ss = |q: V3| v(q[0] * s, y0 + q[1] * s, hh + q[2] * s);
    let (mut ops, tr, neck) = whole_horse(cfg, hh, 1.0, 58.0, 1.0, s, y0);
    let poll = neck.poll;
    let fwd = v(0.0, -58f64.to_radians().cos(), -58f64.to_radians().sin());
    let muz = poll + fwd * 8.8 * s;
    let side = v(1.0, 0.0, 0.0);
    let up = fwd.cross(side);
    let h_r = M3([side, -fwd, up]);
    // fill the loin and the belly line, and set the muscles of the shoulder and quarter
    ops.extend([
        add(Ellipsoid(ss(v(0.0, 3.6, 16.4)), v(3.8, 6.0, 3.6) * s, M3::ID), 1.6),
        add(Ellipsoid(ss(v(0.0, 0.4, 13.2)), v(3.8, 8.6, 3.0) * s, M3::ID), 1.6),
    ]);
    for sx in [-1.0, 1.0] {
        // triceps quadriceps hamstring
        ops.extend([
            add(
                tube(
                    &[
                        ss(v(sx * 2.2, -5.6, 19.0)),
                        ss(v(sx * 3.5, -7.2, 16.6)),
                        ss(v(sx * 3.2, -8.8, 13.6)),
                        ss(v(sx * 2.6, -7.8, 11.4)),
                    ],
                    0.7,
                    0.8,
                    5,
                    0.5,
                ),
                1.0,
            ),
            add(Ellipsoid(ss(v(sx * 3.1, -5.4, 13.0)), v(1.2, 1.7, 2.3) * s, rot(25.0, 0.0, 0.0)), 0.9),
            add(Ellipsoid(ss(v(sx * 3.3, 6.0, 14.8)), v(1.2, 2.0, 3.4) * s, rot(-24.0, 0.0, 0.0)), 1.0),
            add(Ellipsoid(ss(v(sx * 2.6, 9.6, 14.6)), v(1.3, 1.6, 2.8) * s, rot(12.0, 0.0, 0.0)), 0.9),
        ]);
        // leaf-shaped ears, cupped forward and out
        let er = h_r * rot(8.0, sx * 16.0, sx * 28.0);
        let ec = poll + (muz - poll) * -0.06 + (side * sx * 0.95 + up * 2.2) * s;
        let t = cfg.pick(0.36, 0.55);
        ops.extend([
            add(Ellipsoid(ec, v(0.62, t, 1.5) * s, er), 0.2),
            sub(Ellipsoid(ec + er * v(0.0, -t, 0.1) * s, v(0.36, t * 0.75, 1.0) * s, er), 0.08),
        ]);
    }
    let hb = poll + (muz - poll) * 0.17 + up * 1.15 * s;
    let hd = v(0.0, -0.6, 0.8).unit();
    ops.push(add(horn(cfg, hb, hd, 11.5, 0.95, cfg.pick(0.36, 0.52)), 0.22));
    let mut f = Field::from_ops(&ops, h, 5.5);
    let fine = Noise3::new(0.5, seed);
    f.ripple(0.5, |p| 0.02 * fine.at(p));
    let skin = f.clone(); // the bare neck: locks are laid on this, not on each other
    let r_s = |r: f64| r.max(cfg.pick(0.34, 0.5));
    // mane
    let crest = &spline(&neck.crest, 6)[4..];
    let tt = gradient(crest);
    let lock = |f: &mut Field, i: usize, sx: f64, ln: f64, seedd: u64| {
        let mut g = Rng::new(seedd);
        let root = crest[i];
        let mut inward = tt[i].cross(v(1.0, 0.0, 0.0)).unit();
        if inward[2] > 0.0 {
            inward = -inward;
        }
        let top = skin.surface_point(root + inward * 1.2, -inward, 3.0);
        let root = top.map_or(root, |top| top + inward * 0.05);
        let fall = (inward * 0.55 + v(0.0, 0.18, -1.0)).unit();
        let (ph, amp) = (g.uniform(0.0, 2.0 * PI), g.uniform(0.35, 0.7));
        for m in 0..3 {
            // three strands, braiding loosely past each other
            let mut pts = vec![root + tt[i] / tt[i].len() * (m as f64 - 1.0) * 0.4 + v(sx * 0.15, 0.0, 0.0)];
            let l = ln * [1.0, 0.86, 1.1][m];
            for q in linspace(0.1, 1.0, 8) {
                let p = root + inward * 0.12 + fall * l * q;
                let p = p + v(0.0, 1.0, 0.25)
                    * (amp * (ph + 5.2 * q).sin() * q.powf(0.5)
                        + (m as f64 - 1.0) * 0.42 * (3.6 * q + m as f64).cos()
                        + 0.5 * q * q);
                let o = v(0.0, p[1], p[2]);
                let c = if skin.sample(o) < 0.0 { skin.surface_point(o, v(sx, 0.0, 0.0), 7.0) } else { None };
                let x = c.map_or(pts[pts.len() - 1][0].abs() * 0.96, |c| (c[0].abs() + 0.22).max(0.5));
                pts.push(v(sx * x, p[1], p[2]));
            }
            f.add(tube(&pts, r_s(0.5), r_s(0.3), 4, 0.14), 0.14);
        }
    };
    let n = crest.len();
    for j in 0..17 {
        let t = j as f64 / 16.0;
        lock(
            &mut f,
            (t * (n as f64 - 2.0)) as usize,
            1.0,
            6.6 + 3.6 * (PI * (0.25 + 0.6 * t)).sin() + rng.uniform(-0.7, 0.7),
            seed + j,
        );
        if j % 2 == 0 {
            lock(&mut f, (t * (n as f64 - 3.0)) as usize, -1.0, 3.2 + rng.uniform(-0.4, 1.0), seed + 50 + j);
        }
    }
    for (j, x) in [-1.0, -0.55, 0.6, 1.05].into_iter().enumerate() {
        // forelock, parted by the horn
        let a = poll + up * 1.35 * s + side * x * 0.45;
        f.add(
            tube(
                &[
                    a,
                    a + fwd * 1.6 + side * x * 0.75 + up * 0.15,
                    a + fwd * 3.3 + side * x * 1.0 - up * 0.35,
                    a + fwd * (4.7 + 0.5 * (j % 2) as f64) + side * x * 0.75 - up * 0.55,
                ],
                r_s(0.5),
                r_s(0.28),
                5,
                0.0,
            ),
            0.15,
        );
    }
    // goat's beard
    let ch = poll + (muz - poll) * 0.6 - up * 1.45 * s;
    for j in 0..5 {
        let x = (j as f64 - 2.0) * 0.3;
        f.add(
            tube(
                &[
                    ch + side * x + fwd * 0.1 * (j as f64 - 2.0).abs() + up * 0.4,
                    ch + side * x * 1.1 + v(0.0, -0.15, -1.2),
                    ch + side * x * 0.8 + v(0.0, 0.25, -2.4),
                    ch + side * x * 0.5 + v(0.0, -0.1, -3.6 + 0.5 * (j as f64 - 2.0).abs()),
                ],
                r_s(0.45),
                r_s(0.26),
                5,
                0.0,
            ),
            0.15,
        );
    }
    // lion's tail
    let tl = spline(
        &[tr - v(0.0, 0.8, 0.0), tr + v(0.1, 1.5, 0.0), tr + v(0.7, 2.7, -3.6), tr + v(1.7, 2.0, -8.0), tr + v(2.9, 1.6, -11.6)],
        8,
    );
    f.add(
        Tube::new(
            &tl,
            &linspace(0.0, 1.0, tl.len()).map(|t| interp(t, &[0.0, 0.2, 1.0], &[0.95, 0.8, 0.62])).collect::<Vec<_>>(),
            true,
        ),
        0.4,
    );
    let (e, d) = (tl[tl.len() - 1], (tl[tl.len() - 1] - tl[tl.len() - 4]).unit());
    let (eu, ev, _) = frame(d, UP);
    f.add(Ellipsoid(e + d * 1.9, v(0.95, 0.95, 2.2), M3([eu, ev, d])), 0.4);
    for j in 0..11 {
        let a = 2.0 * PI * j as f64 / 11.0;
        let o = eu * a.cos() + ev * a.sin();
        let wv = eu * (a + 1.2).cos() + ev * (a + 1.2).sin();
        let ll = 5.2 + 0.9 * (2.3 * j as f64).sin();
        f.add(
            tube(
                &[
                    e - d * 0.4 + o * 0.3,
                    e + d * 1.4 + o * 0.95,
                    e + d * ll * 0.6 + o * 1.0 + wv * 0.4,
                    e + d * ll + o * 0.45 + wv * 0.3 + v(0.5, 0.3, 0.4),
                ],
                r_s(0.45),
                r_s(0.28),
                5,
                0.12,
            ),
            0.15,
        );
    }
    // hooves: cloven, feathered; the raised one gets a flat sole
    let at = |x: f64, y: f64| ss(v(x, y, 0.0));
    let lifted = ss(v(2.3, -10.0, 5.2)); // fetlock of the raised foreleg
    let hooves = [(0.75, at(-2.3, -8.7)), (0.6, at(-2.5, 9.0)), (0.75, lifted + v(0.0, -0.9, -1.4) * s), (0.6, at(2.5, 9.0))];
    for (i, (back, hc)) in hooves.into_iter().enumerate() {
        let raised = i == 2;
        let fl = if raised { lifted } else { hc + v(0.0, back, 1.75) * s };
        let ax = if raised { (hc - fl).unit() } else { v(0.0, 0.0, -1.0) };
        let front = ax.cross(v(1.0, 0.0, 0.0)).unit();
        let front = if front[1] < 0.0 { front } else { -front };
        let mm = M3([front.cross(ax), front, ax]);
        if raised {
            f.add(Cone(hc - ax * 0.7 * s, hc + ax * 0.35 * s, 0.9 * s, 1.1 * s), 0.15);
            f.sub(Cuboid(hc + ax * (0.55 * s + 2.0), v(3.0, 3.0, 2.0), 0.0, mm), 0.12);
        }
        f.sub(Cuboid(hc + front * 1.15 * s - ax * 0.55 * s, v(cfg.pick(0.14, 0.2), 0.75 * s, 1.15 * s), 0.05, mm), 0.1);
        for j in 0..7 {
            // feathering behind and at the sides of the fetlock
            let a = (-105.0 + 35.0 * j as f64).to_radians();
            let o = -front * a.cos() + v(1.0, 0.0, 0.0) * a.sin();
            f.add(
                tube(
                    &[
                        fl + o * 0.6 * s - ax * 0.4,
                        fl + o * 1.0 * s + ax * 0.55,
                        fl + o * (1.2 + 0.1 * (j % 2) as f64) * s + ax * (1.45 + 0.25 * (j % 2) as f64),
                    ],
                    r_s(0.44),
                    r_s(0.27),
                    5,
                    0.0,
                ),
                0.16,
            );
        }
    }
    f.floor(hh - 0.6);
    f.within(rr - 0.2);
    let head_top = poll[2] + 1.6 * s - hh;
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&glade(cfg, hh, r_top, &mut rng, seed)?).union(&m_fig), &[("head_top", head_top)])
}
