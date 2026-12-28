//! Abominable Yeti, Huge, on the 50 mm Large base like the other Huge figures: the giant of the yetis, wading forward
//! over an ice shelf with a block torn from the glacier hoisted over one shoulder, its breath frozen in spikes before it.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, Pair, UP, V3, linspace, rot, smoothstep, v};
use crate::kits::monster::abominable_yeti::ice;
use crate::kits::loft::muscle;
use crate::kits::monster::loft::{self, Loft};
use crate::kits::monster::parts::dented_helmet;
use crate::mesh::largest;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Local, Prim, Sphere, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// A row of a loft: center and three sizes.
fn at6(c: V3, a: f64, b: f64, d: f64) -> [f64; 6] {
    [c[0], c[1], c[2], a, b, d]
}

/// Split ice: flat plates at slightly different heights with a deep crack between two of them and drifted snow.
fn shelf(f: &mut Field, hh: f64, r_top: f64, seed: u64, level: &[[f64; 4]]) {
    let mut rng = Rng::new(seed);
    let (n1, n2) = (Noise2::new(4.5, seed), Noise2::new(1.2, seed + 1));
    let pts = rng.uniforms(-24.0, 24.0, 52);
    let ht = rng.uniforms(0.5, 1.7, 26);
    let tilt = rng.uniforms(-0.05, 0.05, 52);
    let rr = r_top - 0.2;
    let fn_ = move |p: V3| {
        let (x, y) = (p[0], p[1]);
        let (wx, wy) = (x + 0.7 * n2.at(x, y), y + 0.7 * n2.at(y + 9.0, x));
        // the nearest plate and the distance to the next one
        let (mut i, mut a, mut b) = (0, f64::MAX, f64::MAX);
        for (j, q) in pts.chunks(2).enumerate() {
            let d = (wx - q[0]).hypot(wy - q[1]);
            if d < a {
                (i, a, b) = (j, d, a);
            } else if d < b {
                b = d;
            }
        }
        let h = ht[i] + tilt[2 * i] * (x - pts[2 * i]) + tilt[2 * i + 1] * (y - pts[2 * i + 1]);
        let h = h - 0.6 * (1.0 - (b - a) / 0.7).clamp(0.0, 1.0); // joints between the plates
        let snow = 0.9 + 0.75 * n1.at(x, y) + 0.05 * n2.at(x * 2.0, y * 2.0);
        let mut h = h.max(snow);
        for &[px, py, pr, pz] in level {
            let w = smoothstep(pr + 1.2, pr, (x - px).hypot(y - py));
            h = h * (1.0 - w) + pz * w;
        }
        let w = smoothstep(rr + 0.1, rr - 1.0, x.hypot(y)).powf(0.6);
        (p[2] - hh - (h * w - 0.15 * (1.0 - w))) * 0.75
    };
    f.add(Func(fn_, v(-r_top, -r_top, hh - 0.6), v(r_top, r_top, hh + 3.2)), 0.1);
}

/// A heavy hand: c the middle of the palm, fwd toward the fingers, palm the way it faces. curl: bend (degrees) of
/// each of the three finger joints. thumb: side (+1 or -1) of the thumb along palm x fwd.
fn hand(cfg: &Cfg, f: &mut Field, wr: V3, c: V3, fwd: V3, palm: V3, s: f64, curl: [f64; 3], spread: f64, thumb: f64) {
    let fwd = fwd.unit();
    let pn = (palm - fwd * palm.dot(fwd)).unit();
    let sd = pn.cross(fwd);
    let mm = M3([sd, pn, fwd]);
    let rt = cfg.pick(0.22, 0.46);
    f.add(Cone(wr, c, 1.5 * s, 1.5 * s), 0.6);
    f.add(Ellipsoid(c, v(2.1, 1.15, 1.9) * s, mm), 0.6);
    let mut finger = |o: V3, d: V3, seg: &[f64], r: f64, cu: &[f64], k0: f64| {
        let (mut pp, mut a) = (vec![o], 0.0);
        for (ll, b) in seg.iter().copied().zip(cu.iter().copied()) {
            a += b.to_radians();
            pp.push(pp[pp.len() - 1] + (d * a.cos() + pn * a.sin()) * ll * s);
        }
        for (i, (p, q)) in pp.windows(2).map(|w| (w[0], w[1])).enumerate() {
            f.add(Cone(p, q, r * s * (1.0 - 0.07 * i as f64), r * s * (0.93 - 0.07 * i as f64)), if i == 0 { k0 } else { 0.12 });
            f.add(Ellipsoid(q - pn * 0.12 * s, V3::splat(r * s * 1.05), M3::ID), 0.1);
        }
        let (e, t) = (pp[pp.len() - 1], d * a.cos() + pn * a.sin());
        f.add(
            loft::cord(
                &[e + t * 0.2 * s - pn * 0.1 * s, e + t * 1.2 * s, e + (t + pn * 0.7).unit() * 2.1 * s],
                &[0.56 * s, 0.46 * s, rt],
            ),
            0.08,
        );
    };
    for i in 0..4 {
        let u = i as f64 - 1.5;
        let d = (fwd + sd * spread * u).unit();
        finger(
            c + sd * u * 1.02 * s + fwd * 1.2 * s,
            d,
            if [1, 2].contains(&i) { &[1.7, 1.35, 1.0] } else { &[1.45, 1.15, 0.9] },
            0.78,
            &curl,
            0.3,
        );
    }
    finger(
        c + sd * thumb * 1.6 * s - fwd * 0.4 * s,
        (fwd * 0.6 + sd * thumb).unit(),
        &[1.5, 1.2],
        0.82,
        &[curl[0] * 0.6, curl[1] * 0.8],
        0.4,
    );
}

/// Broad bare foot, c the middle of the sole.
fn foot(cfg: &Cfg, f: &mut Field, an: V3, c: V3, yaw: f64, s: f64) {
    let a = yaw.to_radians();
    let (ff, ss) = (v(a.sin(), -a.cos(), 0.0), v(a.cos(), a.sin(), 0.0));
    let up = v(0.0, 0.0, 1.0);
    f.add(Cone(an, c + up * 1.4 * s - ff * 1.4 * s, 1.9 * s, 1.6 * s), 0.6);
    f.add(Cone(an - up * 0.6 * s, c + up * 1.0 * s + ff * 1.6 * s, 1.7 * s, 1.15 * s), 0.6);
    f.add(Ellipsoid(c + up * 0.7 * s + ff * 0.8 * s, v(2.3 * s, 3.0 * s, 0.95 * s), rot(0.0, 0.0, yaw)), 0.5);
    for i in 0..4 {
        let u = i as f64 - 1.5;
        let d = (ff + ss * 0.16 * u).unit();
        let q = c + ss * u * 1.08 * s + ff * (3.2 - 0.18 * u * u) * s + up * 0.8 * s;
        f.add(Ellipsoid(q, v(0.72 * s, 0.95 * s, 0.75 * s), rot(0.0, 0.0, yaw)), 0.2);
        f.add(
            loft::cord(
                &[q + d * 0.5 * s + up * 0.1, q + d * 1.3 * s + up * 0.05, q + d * 2.0 * s - up * 0.45 * s],
                &[0.5 * s, 0.42 * s, cfg.pick(0.22, 0.46)],
            ),
            0.08,
        );
    }
}

/// The face, horns and tusks. K: head frame, -y forward.
fn head(cfg: &Cfg, f: &mut Field, kk: &Local) {
    f.add(kk.ball(v(0.0, 0.6, 0.6), v(2.9, 3.1, 2.8)), 1.2);
    f.add(kk.ball(v(0.0, -1.7, -0.9), v(2.3, 1.7, 1.7)), 0.7); // muzzle
    f.add(kk.ell(v(0.0, -1.2, -3.5), v(2.0, 2.0, 0.95), rot(14.0, 0.0, 0.0)), 0.6); // dropped jaw
    f.sub(kk.ell(v(0.0, -2.9, -2.35), v(1.65, 2.1, 0.95), rot(6.0, 0.0, 0.0)), 0.2); // gape
    f.add(kk.ell(v(0.0, -1.7, -2.95), v(0.85, 1.5, 0.42), rot(12.0, 0.0, 0.0)), 0.15); // tongue
    f.sub(kk.cone(v(0.0, -2.9, -2.72), v(0.0, -1.0, -2.45), 0.13, 0.13), 0.05);
    f.add(kk.ball(v(0.0, -3.15, -0.55), v(0.98, 0.6, 0.62)), 0.3); // flat nose
    f.add(kk.cone(v(0.0, -2.6, 0.6), v(0.0, -3.1, -0.3), 0.5, 0.6), 0.3);
    for sx in [-1.0, 1.0] {
        f.sub(kk.ball(v(sx * 0.45, -3.7, -0.62), v(0.26, 0.4, 0.22)), 0.06);
        f.sub(kk.ball(v(sx * 1.22, -2.75, 0.62), v(0.78, 0.7, 0.5)), 0.15); // eye sockets
        f.add(kk.sphere(v(sx * 1.18, -2.3, 0.6), 0.5), 0.03);
        f.sub(kk.sphere(v(sx * 1.2, -2.82, 0.58), 0.16), 0.02);
        f.add(
            loft::cord(
                &[v(sx * 0.25, -2.95, 0.85), v(sx * 1.2, -2.95, 1.35), v(sx * 2.2, -2.1, 1.45), v(sx * 2.7, -0.9, 1.0)]
                    .into_iter()
                    .map(|q| kk.p(q))
                    .collect::<Vec<_>>(),
                &[0.6 * kk.s, 0.72 * kk.s, 0.65 * kk.s, 0.4 * kk.s],
            ),
            0.3,
        );
        f.add(kk.ball(v(sx * 1.75, -2.0, -0.35), v(0.85, 0.85, 0.6)), 0.35); // cheekbone
        for j in 0..3 {
            // creases beside the nose
            f.sub(
                loft::cord(
                    &[
                        kk.p(v(sx * (0.95 + 0.3 * j as f64), -3.3 + 0.25 * j as f64, -0.2 - 0.1 * j as f64)),
                        kk.p(v(sx * (1.35 + 0.35 * j as f64), -3.0 + 0.4 * j as f64, -0.9 - 0.1 * j as f64)),
                    ],
                    &[0.1, 0.13],
                ),
                0.06,
            );
        }
        // tusks up from the jaw, fangs down from the lip, small teeth between
        f.add(
            loft::cord(
                &[v(sx * 1.4, -2.5, -3.3), v(sx * 1.62, -3.05, -2.4), v(sx * 1.6, -3.1, -1.3)]
                    .into_iter()
                    .map(|q| kk.p(q))
                    .collect::<Vec<_>>(),
                &[0.52 * kk.s, 0.42 * kk.s, cfg.pick(0.22, 0.46)],
            ),
            0.1,
        );
        f.add(kk.cone(v(sx * 1.0, -2.95, -1.55), v(sx * 0.98, -3.1, -2.6), 0.4, cfg.pick(0.2, 0.4)), 0.08);
        for x in [0.22, 0.62] {
            f.add(kk.cone(v(sx * x, -3.1, -1.5), v(sx * x, -3.15, -1.98), cfg.pick(0.24, 0.36), cfg.pick(0.2, 0.34)), 0.05);
            f.add(
                kk.cone(
                    v(sx * (x + 0.1), -2.85, -3.25),
                    v(sx * (x + 0.1), -2.95, -2.75),
                    cfg.pick(0.24, 0.36),
                    cfg.pick(0.2, 0.34),
                ),
                0.05,
            );
        }
        // horn: out of the temple, back, down and forward again, ringed
        let pts = [
            v(sx * 1.9, 0.1, 2.2),
            v(sx * 3.4, 0.9, 3.5),
            v(sx * 5.0, 1.7, 3.0),
            v(sx * 5.7, 1.2, 1.1),
            v(sx * 5.7, -0.4, -0.2),
            v(sx * 5.9, -2.0, -0.1),
        ]
        .into_iter()
        .map(|q| kk.p(q))
        .collect::<Vec<_>>();
        let hl = Loft::new(
            &pts.iter()
                .copied()
                .zip(vec![1.25, 1.15, 1.0, 0.82, 0.58, 0.26].into_iter().map(|q| q * kk.s).collect::<Vec<_>>().iter().copied())
                .map(|(p, r)| at6(p, r, r, r))
                .collect::<Vec<_>>(),
            None,
            30,
        )
        .cap(1.0);
        f.add(hl.clone(), 0.2);
        for t in linspace(0.06, 0.74, 12) {
            let (c, _, uu, vv, r) = hl.at_t(t);
            f.add(
                loft::cord(
                    &linspace(0.0, 2.0 * PI, 11).map(|a| c + (uu * a.cos() + vv * a.sin()) * r[0] * 0.98).collect::<Vec<_>>(),
                    &vec![cfg.pick(0.2, 0.26); 11],
                ),
                0.12,
            );
        }
    }
}

/// Six-sided spike of ice from a to b.
fn spike(a: V3, b: V3, r: f64, tip: f64, spin: f64) -> impl Prim {
    let ax = (b - a).unit();
    let e1 = ax.cross(v(0.3, 1.0, 0.1)).unit();
    let e2 = ax.cross(e1);
    let ll = (b - a).len();
    let fn_ = move |p: V3| {
        let d = vec![p[0] - a[0], p[1] - a[1], p[2] - a[2]];
        let [t, x, y] = [ax, e1, e2].map(|e| (0..3).map(|i| e[i] * d[i]).sum::<f64>());
        let g = (0..6)
            .map(|k| x * (spin + k as f64 * PI / 3.0).cos() + y * (spin + k as f64 * PI / 3.0).sin())
            .fold(f64::MIN, f64::max);
        let w = r + (tip - r) * (t / ll).clamp(0.0, 1.0).powf(1.2);
        smax(g - w, (-t).max(t - ll), 0.12) * 0.85
    };
    Func(fn_, a.min(b) - V3::splat(r) - V3::splat(0.2), a.max(b) + V3::splat(r) + V3::splat(0.2))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 6096;
    let diam = 50.0;
    let (r_b, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.17, 0.175));
    let mut rng = Rng::new(seed);
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-r_b, -r_b, hh - 0.6), v(r_b, r_b, hh + 56.0), h);
    // trunk of the body, stooped forward
    let up = v(0.0, 0.75, 0.65).unit();
    let body = Loft::new(
        &[
            at6(vv(0.0, 9.6, 13.4), 3.6, 3.0, 3.0),
            at6(vv(0.0, 8.0, 17.0), 5.8, 4.4, 4.6),
            at6(vv(0.0, 5.2, 22.0), 6.4, 4.8, 5.4),
            at6(vv(0.0, 1.6, 27.4), 8.4, 6.0, 6.6),
            at6(vv(0.0, -2.0, 32.0), 8.6, 5.6, 6.2),
            at6(vv(0.0, -4.6, 34.6), 5.6, 4.0, 4.6),
        ],
        Some(up),
        30,
    );
    f.add(body.clone(), 0.0);
    let kk = Local { c: vv(0.7, -11.4, 34.0), r: rot(0.0, 0.0, 10.0) * rot(4.0, 0.0, 0.0) * rot(0.0, 6.0, 0.0), s: 1.3 };
    f.add(Cone(vv(0.0, -4.0, 33.4), kk.p(v(0.0, 1.2, 0.4)), 5.0, 3.8), 1.6);
    // limbs. sh, el, wr per side; hp, kn, an, sole per side
    let arm = Pair([
        [vv(-8.4, -1.0, 33.0), vv(-17.2, 1.8, 32.4), vv(-15.6, -2.4, 42.4)],
        [vv(8.4, -3.0, 31.2), vv(14.2, -3.4, 20.2), vv(13.0, -10.6, 8.6)],
    ]);
    let leg = Pair([
        (vv(-4.0, 8.4, 15.4), vv(-8.0, 5.8, 9.4), vv(-7.4, 12.0, 4.6), vv(-7.8, 10.6, 1.0), -16.0),
        (vv(4.0, 7.6, 15.4), vv(7.2, 1.6, 10.2), vv(6.8, 6.4, 4.4), vv(7.0, 4.4, 1.0), 14.0),
    ]);
    for sx in [-1.0, 1.0] {
        let [sh, el, wr] = arm[sx];
        f.add(Ellipsoid(sh, v(4.3, 4.2, 4.3), M3::ID), 1.4);
        f.add(Cone(sh, el, 3.5, 2.7), 1.0);
        f.add(
            muscle(sh + (el - sh) * 0.15 + v(0.0, -1.0, 0.0), sh + (el - sh) * 0.95 + v(0.0, -0.8, 0.0), 2.5, 2.7, 0.6),
            0.8,
        );
        f.add(Sphere(el, 2.8), 0.7);
        f.add(Cone(el, wr, 3.0, 2.0), 0.7);
        f.add(muscle(el, el + (wr - el) * 0.8, 3.1, 3.3, 0.55), 0.7);
        let (hp, kn, an, so, yaw) = leg[sx];
        f.add(Ellipsoid(hp + v(sx * 0.6, 0.6, 0.4), v(4.0, 4.2, 4.2), M3::ID), 1.2);
        f.add(Cone(hp, kn, 4.0, 3.0), 1.0);
        f.add(Cone(kn, an, 3.0, 2.0), 0.8);
        f.add(Ellipsoid(kn + (an - kn) * 0.35 + v(0.0, 0.8, 0.0), v(2.7, 2.7, 3.2), M3::ID), 0.8);
        foot(cfg, &mut f, an, so, yaw, 1.25);
        f.add(Ellipsoid(vv(sx * 3.3, -5.4, 27.6), v(3.6, 2.4, 3.0), rot(-30.0, 0.0, sx * 14.0)), 0.9); // pectorals
    }
    for i in 0..3 {
        // creases under the chest
        let z = 23.6 - 2.0 * i as f64;
        let pts = [-2.6, -1.3, 0.0, 1.3, 2.6]
            .into_iter()
            .map(|x| f.surface_point(vv(x, 3.0 + 1.0 * i as f64, z), v(0.0, -1.0, -0.35), 14.0))
            .collect::<Vec<_>>();
        if let Some(pts) = pts.into_iter().collect::<Option<Vec<_>>>() {
            f.sub(loft::cord(&pts, &[0.16, 0.3, 0.34, 0.3, 0.16]), 0.3);
        }
    }
    // short coat between the locks
    let (n1, n2) = (Noise3::new(0.7, seed), Noise3::new(2.0, seed + 5));
    f.ripple(0.5, |p| {
        let streaks = cfg.pick(0.16, 0.08) * n1.at(v(p[0], p[1], 0.24 * p[2])) + 0.08 * n2.at(p);
        if p[2] > hh + 3.0 { streaks } else { 0.0 }
    });
    // the coat, on a copy of the bare surface so that locks are never rooted on other locks
    let mut bare = Field { d: f.d.clone(), ..f };
    let down = -UP;
    // a lock l long and w wide, rooted where the ray o + t d leaves the body, lying along `flow`
    let tuft = |bare: &Field, f: &mut Field, rng: &mut Rng, [o, d, flow]: [V3; 3], [l, w, lift, droop]: [f64; 4], reach: f64| {
        let Some(q) = bare.surface_point(o, d, reach).filter(|q| q[2] >= hh + 3.4) else { return };
        let nr = M3::ID.0.map(|e| bare.sample(q + e * 0.35) - bare.sample(q - e * 0.35));
        let nr = V3(nr).unit();
        let fl = flow - nr * flow.dot(nr);
        if fl.len() < 0.15 {
            return;
        }
        let fl = fl.unit();
        let mut about = |r: f64| V3(std::array::from_fn(|_| rng.uniform(-r, r)));
        let d0 = (fl + nr * lift + about(0.1)).unit();
        let b = (fl - nr * 0.1 + down * droop + about(0.12)).unit();
        let (l, w) = (l * rng.uniform(0.85, 1.15), w * rng.uniform(0.85, 1.15));
        let sway = rng.uniform(0.04, 0.1) * rng.choice(&[-1.0, 1.0]);
        f.add(loft::lock(cfg, q - nr * 0.3, d0, l, w, d0.cross(nr), b, 0.44, 9, sway), 0.18);
    };
    // rings of n locks round the limb a-b at `rows`, along the limb or `flow`; none on the inner side if `side` is given
    type Lie = (Option<V3>, Option<f64>);
    let limb =
        |f: &mut Field, rng: &mut Rng, [a, b]: [V3; 2], rows: &[f64], n: usize, [l, w, droop]: [f64; 3], (flow, side): Lie| {
            let ax = (b - a).unit();
            let e1 = ax.cross(v(0.3, 1.0, 0.2)).unit();
            let e2 = ax.cross(e1);
            for (i, &u) in rows.iter().enumerate() {
                for j in 0..n {
                    let g = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64) / n as f64 + rng.uniform(-0.15, 0.15);
                    let d = e1 * g.cos() + e2 * g.sin();
                    if side.is_none_or(|sx| d[0] * sx >= -0.6) {
                        tuft(&bare, f, rng, [a + (b - a) * u, d, flow.unwrap_or(ax) + down * 0.35], [l, w, 0.35, droop], 5.5);
                    }
                }
            }
        };
    for (i, t) in linspace(0.05, 0.95, 13).enumerate() {
        // back, flanks and shoulders; the chest stays bare
        let (c, tt, uu, ss, _r) = body.at_t(t);
        for a in (0..17).map(|j| -128.0 + 16.0 * j as f64 + 8.0 * (i % 2) as f64) {
            let g = a.to_radians();
            if a.abs() > 132.0 {
                continue;
            }
            let ll = 4.4 + 2.2 * smoothstep(0.45, 0.8, t);
            tuft(&bare, &mut f, &mut rng, [c, uu * g.cos() + ss * g.sin(), -tt + down * 0.45], [ll, 1.25, 0.4, 0.4], 13.0);
        }
    }
    for sx in [-1.0, 1.0] {
        let [sh, el, wr] = arm[sx];
        limb(&mut f, &mut rng, [sh, el], &[0.0, 0.18, 0.36, 0.54, 0.72, 0.9], 11, [4.4, 1.2, 0.6], (None, None));
        let flow = if sx > 0.0 { None } else { Some(down + v(0.0, 0.3, 0.0)) };
        let long = if sx > 0.0 { 4.2 } else { 3.6 };
        limb(&mut f, &mut rng, [el, wr], &[0.05, 0.22, 0.39, 0.56, 0.73, 0.88], 10, [long, 1.1, 0.6], (flow, None));
        let (hp, kn, an, _, _) = leg[sx];
        let rows = [0.1, 0.3, 0.5, 0.7, 0.9];
        limb(&mut f, &mut rng, [hp, kn], &rows, 11, [4.0, 1.15, 0.4], (Some(down + (kn - hp) * 0.05), Some(sx)));
        limb(&mut f, &mut rng, [kn, an], &rows, 11, [3.5, 1.05, 0.4], (Some(down), None));
    }
    // head
    head(cfg, &mut f, &kk);
    let head_top = kk.p(v(0.0, 0.6, 3.4))[2] - hh;
    bare.d.clone_from(&f.d);
    for sx in [-1.0, 1.0] {
        // ruff from the temples to the jaw
        for i in 0..7 {
            let u = i as f64 / 6.0;
            let o = kk.p(v(sx * (1.6 - 0.5 * u), 0.8, 1.2 - 4.4 * u));
            tuft(
                &bare,
                &mut f,
                &mut rng,
                [o, kk.r * v(sx, -0.15, -0.35 * u).unit(), kk.r * v(sx * 0.3, 0.7, -0.9)],
                [4.2, 1.05, 0.45, 0.4],
                5.0,
            );
        }
    }
    for (i, x) in [-1.5_f64, -0.75, 0.0, 0.75, 1.5].into_iter().enumerate() {
        // beard
        f.add(
            loft::lock(
                cfg,
                kk.p(v(x, -1.8 - 0.35 * (2.0 - (i as f64 - 2.0).abs()), -3.9)),
                kk.r * v(0.12 * x, -0.25, -1.0),
                4.8 - 0.9 * x.abs(),
                0.95,
                kk.r * v(1.0, 0.0, 0.0),
                down,
                0.44,
                9,
                0.1,
            ),
            0.18,
        );
    }
    for [x, y] in [[0.0, -1.6], [-0.9, -1.0], [0.9, -1.0], [-0.45, 0.2], [0.45, 0.2], [0.0, 1.4], [-1.3, 0.6], [1.3, 0.6]] {
        // crown
        tuft(
            &bare,
            &mut f,
            &mut rng,
            [kk.p(v(x * 0.6, y * 0.5 + 0.3, 0.6)), kk.r * v(x, y, 3.0).unit(), kk.r * v(0.25 * x, 1.0, -0.1)],
            [4.2, 1.0, 0.6, 0.1],
            6.0,
        );
    }
    // the block, and the hands: one round it from below, one knuckled on the ice
    let ic = vv(-14.6, -4.0, 49.0);
    f.add(ice(ic, 5.4, seed + 3, v(1.05, 0.95, 0.9), 15), 0.1);
    let [_, _, wr] = arm[-1.0];
    let pc = wr + v(0.15, 0.2, 1.0).unit() * 1.6;
    f.add(Cone(wr, pc, 2.0, 2.0), 0.5);
    for dd in [v(-1.0, -0.25, 0.0), v(-0.45, -0.9, 0.0), v(0.35, -1.0, 0.0), v(0.95, -0.55, 0.0), v(0.35, 1.0, 0.0)] {
        // fingers up over its faces
        let dd = dd.unit();
        let mut pp = vec![pc + dd * 1.2];
        for z in [45.0, 47.4, 49.6] {
            let o = vv(ic[0], ic[1], z);
            let q = f.surface_point(o, dd, 9.0);
            pp.push(q.unwrap_or(o + dd * 4.8) + dd * 0.25);
        }
        for (i, (a, b)) in pp.windows(2).map(|w| (w[0], w[1])).enumerate() {
            f.add(Cone(a, b, 1.05 - 0.08 * i as f64, 0.98 - 0.08 * i as f64), if i == 0 { 0.25 } else { 0.1 });
            f.add(Sphere(b + dd * 0.1, 1.02 - 0.08 * i as f64), 0.1);
        }
        let e = pp[pp.len() - 1];
        f.add(
            loft::cord(
                &[e + dd * 0.2, e + dd * 0.25 + v(0.0, 0.0, 1.4), e - dd * 0.55 + v(0.0, 0.0, 2.6)],
                &[0.7, 0.55, cfg.pick(0.25, 0.46)],
            ),
            0.08,
        );
    }
    let [_, _, wr] = arm[1.0];
    let kc = vv(12.8, -12.4, 4.6);
    f.add(Cone(wr, kc, 2.0, 1.9), 0.6);
    hand(cfg, &mut f, wr, kc, v(-0.1, -0.75, -0.75), v(0.0, 0.75, -0.75), 1.3, [18.0, 78.0, 62.0], 0.12, 1.0);
    // the ice shelf, its spikes and what they caught
    dented_helmet(cfg, &mut f, vv(-4.2, -18.2, 3.0), rot(0.0, 0.0, -20.0) * rot(-16.0, 22.0, 0.0));
    shelf(
        &mut f,
        hh,
        r_top,
        seed + 1,
        &[
            [leg[1.0].3[0], leg[1.0].3[1] - 0.8, 3.6, 1.0],
            [leg[-1.0].3[0], leg[-1.0].3[1] - 0.8, 3.6, 1.0],
            [12.8, -13.6, 3.0, 1.3],
        ],
    );
    let sw = vv(4.4, -17.2, 0.6); // sword, point down in the ice
    let ax = v(0.16, -0.05, 1.0).unit();
    let ms = M3([v(0.0, 1.0, 0.05).cross(ax).unit(), ax.cross(v(0.0, 1.0, 0.05).cross(ax).unit()), ax]);
    let ss = Local { c: sw, r: ms, s: 1.0 };
    f.add(ss.cuboid(v(0.0, 0.0, 3.6), v(0.85, cfg.pick(0.34, 0.5), 3.8), 0.12, M3::ID), 0.04);
    f.sub(ss.cuboid(v(0.0, -cfg.pick(0.42, 0.62), 3.6), v(0.2, 0.16, 3.4), 0.05, M3::ID), 0.04);
    f.add(ss.cone(v(-1.9, 0.0, 7.5), v(1.9, 0.0, 7.5), 0.48, 0.48), 0.06);
    f.add(ss.cone(v(0.0, 0.0, 7.5), v(0.0, 0.0, 10.0), 0.52, 0.48), 0.05);
    for z in [8.2, 8.8, 9.4] {
        f.add(ss.ell(v(0.0, 0.0, z), v(0.62, 0.62, 0.22), M3::ID), 0.05);
    }
    f.add(ss.sphere(v(0.0, 0.0, 10.4), 0.75), 0.06);
    let src = [0.0, -8.0]; // the spikes lean away from under the mouth
    for i in 0..34 {
        let a = if i > 10 { rng.uniform(-158.0, -22.0).to_radians() } else { (-155.0 + 13.0 * i as f64).to_radians() };
        let r = rng.uniform(4.5, 14.5);
        let (x, y) = (src[0] + r * a.cos(), src[1] + r * a.sin());
        if x.hypot(y) > r_top - 1.6 || (x - 12.8).hypot(y + 13.6) < 4.2 || (x + 4.2).hypot(y + 18.2) < 1.6 {
            continue;
        }
        let d = (v(a.cos() * 0.62, a.sin() * 0.62, 1.0) + rng.normal3(0.0, 1.0) * 0.1).unit();
        let ll = rng.uniform(2.4, 5.0) * (0.75 + 0.03 * r);
        let w = 0.55 + 0.13 * ll;
        let mut e = vv(x, y, 0.4) + d * ll;
        let inside = ((r_b - 0.6) / e[0].hypot(e[1])).min(1.0);
        e = v(e[0] * inside, e[1] * inside, e[2]);
        f.add(spike(vv(x, y, 0.3), e, w, cfg.pick(0.2, 0.46), rng.uniform(0.0, 1.0)), 0.08);
    }
    for (k, [x, y, r]) in (1..).zip([
        [17.6, 7.6, 3.2],
        [20.0, 3.0, 1.9],
        [15.0, 13.0, 2.0],
        [-18.6, 3.4, 2.4],
        [-19.4, -3.4, 1.7],
        [1.0, 19.4, 2.2],
        [-2.6, 21.0, 1.4],
    ]) {
        f.add(ice(vv(x, y, 0.9 + 0.3 * r), r, seed + 20 + k, v(1.0, 0.9, 1.15), 11), 0.1);
    }
    // icicles from the left forearm, the right elbow, the beard
    for (a, b, n) in [(arm[1.0][1], arm[1.0][2], 5), (arm[-1.0][0], arm[-1.0][1], 6)] {
        for u in linspace(0.12, 0.8, n) {
            let o = a + (b - a) * u;
            if let Some(q) = f.surface_point(o + v(rng.uniform(-0.5, 0.5), 0.6, 0.0), down, 6.0) {
                f.add(Cone(q + v(0.0, 0.0, 0.5), q + down * rng.uniform(1.8, 3.6), 0.62, cfg.pick(0.24, 0.46)), 0.15);
            }
        }
    }
    // keep to the base
    f.floor(hh - 0.55);
    f.map(|p, d| {
        d.max(if p[2] < hh + 0.4 {
            (p[0].powi(2) + p[1].powi(2)).sqrt() - (r_top - 0.2)
        } else {
            (p[0].powi(2) + p[1].powi(2)).sqrt() - (r_b - 0.15)
        })
    });
    f.map(|_, d| d - cfg.pick(0.02, 0.05));
    f.fill_voids();
    figure(largest(bevel_base(diam, cfg).union(&f.to_solid()?)), &[("head_top", head_top)])
}
