//! Thunderbird, Large, 50 mm base: the colossal storm-eagle of North American and Pacific Northwest
//! legend, whose wingbeats are thunder and whose eyes flash lightning. It comes down on a mountain crag with
//! its wings thrown up, screaming, one foot on the summit and the other driving a bolt of lightning into the ground.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{interp, linspace, rot, v, Pair, M3, V3};
use crate::kits::limbs::limb;
use crate::kits::monster::num::interp3;
use crate::kits::monster::thunderbird::{feather, foot, grad, shard};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Ellipsoid, Field, Func, Prim, Sphere, Tube};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

const W_S: [f64; 4] = [0.0, 0.3, 0.64, 1.0];
const W_P: [V3; 4] = [v(3.0, 1.2, 25.2), v(7.6, 3.6, 28.6), v(12.4, 0.8, 35.0), v(15.4, 1.6, 41.0)];
const D_S: [f64; 8] = [0.0, 0.16, 0.3, 0.48, 0.64, 0.8, 0.92, 1.0];
const D_V: [V3; 8] = [
    v(0.12, 0.0, -1.0),
    v(0.22, 0.0, -0.97),
    v(0.4, 0.0, -0.9),
    v(0.68, 0.0, -0.68),
    v(0.9, 0.0, -0.3),
    v(0.9, 0.0, 0.4),
    v(0.66, 0.0, 0.75),
    v(0.42, 0.0, 0.92),
];
const D_L: [f64; 8] = [6.0, 7.2, 8.6, 9.6, 10.6, 11.6, 12.2, 11.6];

/// Lightning: straight, tapering segments of diamond section that overlap in sharp elbows. flare: width factors at
/// the start and end of every segment; (>1, <1) gives the stepped outline of a drawn thunderbolt.
fn bolt(cfg: &Cfg, pts: &[V3], ws: &[f64], flat: V3, thick: f64, flare: &[f64]) -> impl Prim + 'static {
    let cfg = *cfg;
    let mut segs = Vec::new();
    for i in 0..pts.len() - 1 {
        let (a, b, wa, wb) = (pts[i], pts[i + 1], ws[i], ws[i + 1]);
        let (wa, wb) = (wa * flare[0], wb * flare[1]);
        let d = (b - a).unit();
        let nrm = (flat - d * flat.dot(d)).unit();
        segs.push((a - d * wa * 0.45, d, d.cross(nrm), nrm, (b - a).len() + (wa + wb) * 0.45, wa, wb));
    }
    let fn_ = move |p: V3| {
        let mut out = f64::MAX;
        for (a, d, s, n, ll, wa, wb) in segs.iter().copied() {
            let (dx, dy, dz) = (p[0] - a[0], p[1] - a[1], p[2] - a[2]);
            let [vv, u, h] = [d, s, n].map(|e| dx * e[0] + dy * e[1] + dz * e[2]);
            let w = wa + (wb - wa) * (vv / ll).clamp(0.0, 1.0);
            let th = (w * thick).max(cfg.min_feature() * 0.5);
            let k = (u.abs() / w + h.abs() / (th * 1.5) - 1.0).max(h.abs() / th - 1.0) * th * 0.8;
            out = out.min(k.max((-vv).max(vv - ll)));
        }
        out
    };
    let (lo, hi) = pts.iter().fold((pts[0], pts[0]), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
    let m = ws.iter().copied().fold(f64::MIN, f64::max) * flare.iter().copied().fold(f64::MIN, f64::max) * 1.6 + 0.2;
    Func(fn_, lo - V3::splat(m), hi + V3::splat(m))
}

/// Points on the terrain under the polyline xy.
fn drape(f: &mut Field, xy: &[[f64; 2]], hh: f64, sink: f64) -> Vec<V3> {
    let mut out = Vec::new();
    for [x, y] in xy.iter().copied() {
        let tp = f.surface_point(v(x, y, hh - 0.3), v(0.0, 0.0, 1.0), 16.0);
        out.push(v(x, y, tp.map_or(hh, |tp| tp[2]).max(hh + 0.42) - sink));
    }
    out
}

/// Shards, riven snag and burst ground. Returns nothing; everything is added to f.
fn crag(f: &mut Field, hh: f64, seed: u64) {
    let mut rng = Rng::new(seed);
    for (i, [x, y, r, h, lx, ly]) in [
        [3.6, 2.4, 5.2, 10.6, 0.0, 0.0],
        [-1.6, 5.4, 4.3, 8.2, -7.0, -6.0],
        [8.4, 5.6, 4.2, 6.4, -6.0, 10.0],
        [8.6, -1.4, 3.5, 5.0, 8.0, 9.0],
        [2.2, -3.6, 3.6, 6.6, 10.0, -3.0],
        [4.6, 10.4, 3.9, 5.2, -12.0, 2.0],
        [-5.6, 1.6, 3.2, 4.4, 3.0, -12.0],
        [-3.0, 11.0, 3.0, 3.0, -8.0, -5.0],
        [12.6, 1.8, 2.5, 2.7, 0.0, 10.0],
        [6.6, -7.0, 2.4, 2.3, 9.0, 5.0],
    ]
    .into_iter()
    .enumerate()
    {
        f.add(shard(&[x, y], hh, r, h, &[lx, ly], seed + 7 * i as u64, 5 + i % 3, if i == 0 { 0.06 } else { 0.3 }), 0.08);
    }
    for _ in 0..26 {
        // scree
        let (a, rr) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(12.5, 21.5));
        let (x, y) = (1.5 + rr * a.cos(), 1.5 + rr * a.sin());
        let s = rng.uniform(0.55, 1.35);
        if x.hypot(y) < 22.0 && (x + 14.0).hypot(y - 6.0) > 4.5 {
            f.add(
                shard(
                    &[x, y],
                    hh - 0.1,
                    s,
                    s * rng.uniform(0.8, 1.3),
                    &[rng.uniform(-14.0, 14.0), rng.uniform(-14.0, 14.0)],
                    rng.integers(0, 1000000) as u64,
                    5,
                    0.25,
                ),
                0.05,
            );
        }
    }
}

/// A dead pine split down the middle by lightning.
fn snag(cfg: &Cfg, f: &mut Field, hh: f64, seed: u64) {
    let mut rng = Rng::new(seed);
    let o = v(-14.4, 6.6, hh);
    let parts = vec![
        (
            vec![o + v(0.0, 0.0, -0.3), o + v(0.3, 0.0, 3.4), o + v(-0.9, 0.5, 8.0), o + v(-2.2, 1.0, 12.6)],
            vec![2.1, 1.65, 1.15, 0.45],
        ),
        (
            vec![o + v(0.4, 0.0, -0.3), o + v(0.6, -0.2, 3.4), o + v(1.8, -0.9, 6.6), o + v(3.0, -1.7, 9.4)],
            vec![1.9, 1.5, 1.0, 0.42],
        ),
    ];
    for (pts, rs) in &parts {
        let tt = limb(pts, rs, 6);
        let (lo, hi) = tt.bbox();
        let grain = Noise3::new(0.55, seed);
        let bark = move |p: V3| (tt.at(p) + 0.2 * grain.at(v(p[0], p[1], p[2] * 0.22)).abs() - 0.05) * 0.85;
        f.add(Func(bark, lo - V3::splat(0.2), hi + V3::splat(0.2)), 0.15);
        let (e, d) = (pts[pts.len() - 1], (pts[pts.len() - 1] - pts[pts.len() - 2]).unit());
        for j in 0..4 {
            // splinters at the break
            let q = e - d * (1.2 + 0.9 * j as f64) + V3(std::array::from_fn(|_| rng.uniform(-0.25, 0.25)));
            f.add(
                limb(
                    &[
                        q,
                        q + d * 1.5 + V3(std::array::from_fn(|_| rng.uniform(-0.35, 0.35))),
                        q + d * 2.9 + V3(std::array::from_fn(|_| rng.uniform(-0.6, 0.6))),
                    ],
                    &[0.6, 0.48, cfg.pick(0.32, 0.5)],
                    3,
                ),
                0.12,
            );
        }
    }
    for (z, a, ll) in [(3.2_f64, 170.0_f64, 3.6_f64), (5.4, 250.0, 3.0), (6.9, 130.0, 2.6), (4.2, 20.0, 2.4), (8.6, 200.0, 1.9)] {
        // broken boughs
        let d = v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
        let q = o + v(if a != 20.0 { 0.3 - 0.13 * (z - 3.4).max(0.0) * 1.3 } else { 0.9 }, 0.05 * z, z);
        f.add(
            limb(
                &[q, q + d * ll * 0.5 + v(0.0, 0.0, -0.15), q + d * ll + v(0.0, 0.0, 0.45)],
                &[0.62, 0.5, cfg.pick(0.34, 0.5)],
                4,
            ),
            0.25,
        );
    }
    for a in [20.0_f64, 95.0, 165.0, 235.0, 300.0] {
        // roots
        let d = v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
        let n = v(-d[1], d[0], 0.0);
        f.add(
            limb(
                &[
                    o + v(0.0, 0.0, 1.3),
                    o + d * 1.9 + v(0.0, 0.0, 0.6),
                    o + d * 3.2 + n * 0.5 + v(0.0, 0.0, 0.25),
                    o + d * 4.5 - n * 0.2 + v(0.0, 0.0, -0.1),
                ],
                &[1.0, 0.72, 0.52, 0.36],
                5,
            ),
            0.3,
        );
    }
}

fn wing(cfg: &Cfg, f: &mut Field, sx: f64, hh: f64, rng: &mut Rng) {
    let mm = v(sx, 1.0, 1.0);
    let leading = |s: f64| interp(s, &[0.0, 0.12, 0.3, 0.42, 0.64, 0.8, 1.0], &[2.1, 1.75, 1.25, 1.4, 1.15, 0.9, 0.55]);
    let fine = linspace(0.0, 1.0, 60).collect::<Vec<_>>();
    let line = spline(&W_P, 12);
    let ls = linspace(0.0, 1.0, line.len()).map(|t| interp(t, &[0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0], &W_S)).collect::<Vec<_>>();
    let frame_at = |s: f64| {
        let p = interp3(s, &ls, &line);
        let nn = (v(-0.05, -0.95, -0.28) * (1.0 - s) + v(-0.5, -0.86, 0.1) * s).unit(); // ventral face, cupped forward
        let d = interp3(s, &D_S, &D_V);
        let d = (d - nn * d.dot(nn)).unit();
        ((p + v(0.0, 0.0, hh)).zip(mm, |a, b| a * b), d.zip(mm, |a, b| a * b), nn.zip(mm, |a, b| a * b), interp(s, &D_S, &D_L))
    };
    let t = cfg.pick(0.42, 0.7);
    let mut ops = Vec::new();
    // bones and muscle along the leading edge
    let pp = fine.iter().copied().map(|s| frame_at(s).0).collect::<Vec<_>>();
    ops.push(add(Tube::new(&pp, &fine.iter().map(|&s| leading(s)).collect::<Vec<_>>(), true), 0.6));
    // flight feathers: tertials and secondaries, then slotted primaries
    let ss = [linspace(0.06, 0.62, 15).collect::<Vec<_>>(), linspace(0.66, 1.0, 10).collect::<Vec<_>>()].concat();
    for (i, s) in ss.iter().copied().enumerate() {
        let (p, d, nn, mut ll) = frame_at(s);
        let prim = i >= 15;
        ll *= 1.0 + rng.uniform(-0.03, 0.03);
        let side = d.cross(nn) * sx;
        let w = if prim { 1.02 } else { 1.12 };
        ops.push(add(
            feather(
                cfg,
                p,
                d,
                nn + side * 0.16,
                ll,
                w,
                t,
                if prim { 0.9 } else { 0.5 },
                (if prim { -0.5 } else { 0.25 }) * sx,
                0.13,
                if prim { 3.2 } else { 6.0 },
            ),
            0.03,
        ));
    }
    // coverts, three rows on each face
    for face in [1.0, -1.0] {
        for (frac, off, n, w) in [(0.52, 0.42, 22, 0.98), (0.35, 0.72, 24, 0.86), (0.2, 0.98, 26, 0.76)] {
            for j in 0..n {
                let s = 0.03 + 0.95 * (j as f64 + (if n == 24 { 0.5 } else { 0.0 })) / n as f64;
                let (p, d, nn, ll) = frame_at(s);
                let k = interp(s, &[0.0, 0.8, 1.0], &[1.0, 1.0, 0.72]);
                let q = p + nn * face * off * k - d * 0.15;
                let side = d.cross(nn) * sx;
                ops.push(add(
                    feather(
                        cfg,
                        q,
                        d - nn * face * 0.05,
                        nn * face + side * 0.14 * face,
                        ll * frac * k * rng.uniform(0.94, 1.06),
                        w * (0.8 + 0.2 * k),
                        cfg.pick(0.36, 0.45),
                        0.12,
                        0.0,
                        0.09,
                        5.0,
                    ),
                    0.04,
                ));
            }
        }
        for j in 0..26 {
            // marginal coverts rolling over the leading edge
            let s = 0.05 + 0.93 * j as f64 / 26.0;
            let (p, d, nn, _) = frame_at(s);
            let r = leading(s);
            for [u, l] in [[0.62_f64, 1.5], [-0.25, 1.7]] {
                let o = (nn * face * (1.0 - u * u).sqrt() - d * u).unit();
                ops.push(add(feather(cfg, p + o * (r - 0.16), d + o * 0.05, o, l, 0.66, 0.3, 0.05, 0.0, 0.0, 4.0), 0.05));
            }
        }
    }
    f.apply_ops(&ops);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1907;
    let diam = 50.0;
    let (rr, hh, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-24.6, -24.2, hh - 0.6), v(24.6, 24.2, hh + 54.0), cfg.vox(0.155));
    // terrain
    crag(&mut f, hh, seed);
    snag(cfg, &mut f, hh, seed + 5);
    // lightning crawling from the summit over the rock and the ground
    let mut crawl = vec![
        (vec![[4.6, -1.4], [5.6, -3.0], [4.4, -4.2], [6.6, -6.2], [5.6, -8.0], [8.4, -10.8], [7.4, -12.6], [10.2, -16.0]], 0.95),
        (vec![[6.6, -6.2], [9.0, -6.6], [9.6, -8.4], [13.0, -9.0], [14.0, -11.0]], 0.7),
        (vec![[6.8, 2.0], [8.8, 1.0], [9.6, 2.8], [12.4, 1.6], [13.6, 4.0], [16.8, 3.0], [18.4, 5.2], [20.6, 5.0]], 0.9),
        (vec![[12.4, 1.6], [14.2, -1.0], [16.4, -1.2], [18.0, -4.0]], 0.66),
    ];
    let strike = [-8.6, -13.6];
    for [a, ll] in [[200.0_f64, 7.0_f64], [262.0, 6.4], [320.0, 7.6], [25.0, 5.6], [120.0, 7.5]] {
        let (dx, dy) = (a.to_radians().cos(), a.to_radians().sin());
        let zigzag = [[0.0, 0.0], [0.28, 0.75], [0.4, -0.55], [0.7, 0.5], [0.8, -0.45], [1.0, 0.1]];
        crawl.push((zigzag.map(|[t, o]| [strike[0] + dx * ll * t - dy * o, strike[1] + dy * ll * t + dx * o]).to_vec(), 0.82));
    }
    let mut bolts = Vec::new();
    for (xy, w) in crawl {
        let mut dense = Vec::new();
        for (a, b) in xy.windows(2).map(|w| (w[0], w[1])) {
            let m = (((b[0] - a[0]).hypot(b[1] - a[1]) / 0.9) as usize).max(1);
            dense.extend((0..m).map(|i| [0, 1].map(|k| a[k] + (b[k] - a[k]) * i as f64 / m as f64)));
        }
        dense.push(xy[xy.len() - 1]);
        dense.retain(|q| q[0].hypot(q[1]) < 22.8);
        let pts = drape(&mut f, &dense, hh, -0.12);
        bolts.push(bolt(
            cfg,
            &pts,
            &linspace(w, cfg.pick(0.42, 0.55).max(0.42), pts.len()).collect::<Vec<_>>(),
            v(0.0, 0.0, 1.0),
            0.75,
            &[1.0, 1.0],
        ));
    }
    for i in 0..9 {
        // slabs thrown up round the strike
        let a = 2.0 * PI * (i as f64 + rng.uniform(-0.2, 0.2)) / 9.0;
        let out = rng.uniform(1.9, 2.6);
        let q = [strike[0] + a.cos() * out, strike[1] + a.sin() * out];
        f.add(
            shard(
                &q,
                hh - 0.2,
                rng.uniform(0.8, 1.2),
                rng.uniform(1.0, 2.2),
                &[-24.0 * a.sin(), 24.0 * a.cos()],
                seed + 200 + i as u64,
                5,
                0.25,
            ),
            0.05,
        );
    }
    for b in bolts {
        f.add(b, 0.02);
    }
    // body
    let (tail, chest) = (pp(0.2, 6.6, 15.6), pp(-0.2, -1.2, 24.4));
    let ax = (chest - tail).unit();
    let bm = M3([v(1.0, 0.0, 0.0), ax.cross(v(1.0, 0.0, 0.0)), ax]);
    let bc = (tail + chest) / 2.0;
    let hc = pp(-1.3, -5.6, 32.2);
    let neck = vec![pp(-0.1, 0.0, 25.4), pp(-0.3, -1.6, 28.6), pp(-0.8, -3.2, 31.0), hc + v(0.2, 1.0, 0.0)];
    let mut b = Field::new(v(-17.5, -11.0, hh + 9.0), v(17.5, 12.0, hh + 43.0), cfg.vox(0.3));
    let mut ops = vec![
        add(Ellipsoid(bc, v(4.0, 4.0, 6.9), bm), 0.0),
        add(Ellipsoid(chest + v(0.0, -0.5, -0.6), v(4.1, 3.7, 4.3), bm), 1.6),
        add(Ellipsoid(tail + v(0.0, 0.4, 0.0), v(2.4, 1.7, 3.2), bm), 1.2),
        add(limb(&neck, &[3.3, 2.8, 2.3, 2.0], 6), 1.4),
    ];
    for sx in [-1.0, 1.0] {
        // pectorals running out to the shoulders
        ops.push(add(
            limb(&[pp(sx * 1.4, -2.6, 23.2), pp(sx * 2.8, -1.2, 25.2), pp(sx * 4.2, 1.4, 26.0)], &[2.2, 2.0, 1.7], 6),
            1.0,
        ));
    }
    let (hip_l, knee_l, ank_l, ft_l) = (pp(2.6, 2.6, 18.6), pp(3.8, -0.8, 16.0), pp(3.7, 1.7, 13.2), pp(3.6, 0.6, 11.5));
    let (hip_r, knee_r, ank_r, ft_r) = (pp(-2.6, 1.8, 19.0), pp(-4.8, -3.4, 18.6), pp(-5.4, -5.0, 15.6), pp(-6.4, -7.4, 14.2));
    for [hp, kn, an] in [[hip_l, knee_l, ank_l], [hip_r, knee_r, ank_r]] {
        ops.push(add(limb(&[hp, (hp + kn) / 2.0, kn], &[2.7, 2.45, 1.75], 6), 0.9));
        ops.push(add(limb(&[kn, (kn + an) / 2.0, an], &[1.75, 1.3, 0.95], 6), 0.5));
    }
    let mut arm = Pair([Vec::new(), Vec::new()]);
    for sx in [-1.0, 1.0] {
        // the wing's arm, so the plumage runs from the breast on to the leading edge
        arm[sx] =
            spline(&W_P, 12).into_iter().map(|q| q.zip(v(sx, 1.0, 1.0), |a, b| a * b) + v(0.0, 0.0, hh)).collect::<Vec<_>>();
        ops.push(add(
            Tube::new(
                &arm[sx],
                &(0..37)
                    .map(|i| {
                        interp(i as f64, &[0.0, 5.0, 11.0, 16.0, 24.0, 30.0, 36.0], &[2.1, 1.75, 1.25, 1.4, 1.15, 0.9, 0.55])
                    })
                    .collect::<Vec<_>>(),
                true,
            ),
            0.6,
        ));
    }
    b.apply_ops(&ops);
    f.apply_ops(&ops);
    // wings
    for sx in [-1.0, 1.0] {
        wing(cfg, &mut f, sx, hh, &mut rng);
    }
    // tail fan
    let root = tail + v(0.0, 0.9, -0.6);
    let down = v(0.0, 0.86, -0.5).unit();
    let tn = down.cross(v(1.0, 0.0, 0.0)).unit();
    let tn = if tn[2] > 0.0 { tn } else { -tn };
    let lat = v(1.0, 0.0, 0.0);
    for j in [-5.0_f64, 5.0, -4.0, 4.0, -3.0, 3.0, -2.0, 2.0, -1.0, 1.0, 0.0] {
        let a = (9.5 * j).to_radians();
        let d = down * a.cos() + lat * a.sin();
        f.add(
            feather(
                cfg,
                root + lat * 0.28 * j - tn * 0.09 * j.abs(),
                d,
                tn + lat * 0.12 * (if j == 0.0 { 0.0 } else { j.signum() }),
                11.4 - 0.12 * j.abs(),
                1.15,
                cfg.pick(0.42, 0.7),
                0.7,
                0.0,
                0.13,
                7.0,
            ),
            0.03,
        );
    }
    for face in [1.0, -1.0] {
        for [rrr, ll] in [[0.5, 5.6], [0.85, 3.7]] {
            for j in linspace(-4.0, 4.0, 8) {
                let a = (9.0 * j).to_radians();
                let d = down * a.cos() + lat * a.sin();
                f.add(
                    feather(
                        cfg,
                        root + lat * 0.3 * j + tn * face * (rrr - 0.05 * j.abs()),
                        d,
                        tn * face,
                        ll,
                        0.92,
                        cfg.pick(0.36, 0.45),
                        0.0,
                        0.0,
                        0.09,
                        4.0,
                    ),
                    0.05,
                );
            }
        }
    }
    // contour feathers over body, neck and thighs, laid along the form
    let shingle = |b: &mut Field,
                   f: &mut Field,
                   a0: V3,
                   a1: V3,
                   rad: f64,
                   flow: V3,
                   pitch: f64,
                   ll: f64,
                   w: f64,
                   lift: f64,
                   k: f64,
                   skip: &dyn Fn(V3) -> bool,
                   t_max: f64,
                   rng: &mut Rng| {
        let (a0, a1) = (a0, a1);
        let aa = (a1 - a0).unit();
        let u = aa.cross(if aa[2].abs() < 0.9 { v(0.31, 0.2, 0.93) } else { v(1.0, 0.0, 0.0) }).unit();
        let vv = aa.cross(u);
        let n = (((a1 - a0).len() / pitch) as usize).max(2);
        for i in 0..n + 1 {
            let o = a0 + (a1 - a0) * i as f64 / n as f64;
            let m = ((2.0 * PI * rad / (w * 1.55)) as usize).max(6);
            for j in 0..m {
                let t = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64 + rng.uniform(-0.12, 0.12)) / m as f64;
                let dr = u * t.cos() + vv * t.sin();
                let Some(tp) = b.surface_point(o, dr, t_max) else { continue };
                if skip(tp) {
                    continue;
                }
                let g = grad(b, tp, 0.35);
                let fl = flow - g * flow.dot(g);
                if fl.len() < 0.2 {
                    continue;
                }
                let s = rng.uniform(0.9, 1.12);
                f.add(feather(cfg, tp - g * 0.18, fl.unit() + g * 0.07, g, ll * s, w, 0.3, lift, 0.0, 0.0, 2.8), k);
            }
        }
    };
    shingle(
        &mut b,
        &mut f,
        tail,
        chest + ax * 1.0,
        4.0,
        -ax,
        1.15,
        2.3,
        0.82,
        0.16,
        0.05,
        &|q: V3| q[0].abs() > 4.6,
        6.5,
        &mut rng,
    );
    let nk = spline(&neck, 3);
    for i in 1..nk.len() - 2 {
        let aa = (nk[i + 1] - nk[i]).unit();
        shingle(
            &mut b,
            &mut f,
            nk[i],
            nk[i] + aa * 0.5,
            2.7,
            -aa + v(0.0, 0.0, -0.25),
            0.8,
            2.9,
            0.62,
            0.3,
            0.05,
            &|q: V3| q[0].abs() > 4.6,
            6.5,
            &mut rng,
        );
    }
    for [hp, kn, an] in [[hip_l, knee_l, ank_l], [hip_r, knee_r, ank_r]] {
        let sx = hp[0].signum();
        shingle(
            &mut b,
            &mut f,
            hp,
            kn,
            2.4,
            (kn - hp).unit() + (an - kn).unit() * 0.7,
            1.15,
            2.2,
            0.72,
            0.16,
            0.05,
            &|q: V3| q[0] * sx < 1.2,
            6.5,
            &mut rng,
        );
        shingle(
            &mut b,
            &mut f,
            kn,
            kn + (an - kn) * 0.75,
            1.5,
            (an - kn).unit(),
            0.85,
            2.1,
            0.6,
            0.3,
            0.05,
            &|_| false,
            6.5,
            &mut rng,
        );
    }
    for sx in [-1.0, 1.0] {
        // shoulder and leading edge, out to the hand
        for i in (1..34).step_by(2) {
            let q = arm[sx][i];
            shingle(
                &mut b,
                &mut f,
                q,
                q + (arm[sx][i + 1] - q) * 0.3,
                if i < 15 { 2.1 } else { 1.5 },
                v(sx * (0.35 + 0.02 * i as f64), 0.12, -1.0 + 0.03 * i as f64),
                3.0,
                2.1 - 0.02 * i as f64,
                0.68 - 0.004 * i as f64,
                0.16,
                0.05,
                &|_| false,
                3.4,
                &mut rng,
            );
        }
    }
    // feet
    for [an, ft] in [[ank_l, ft_l], [ank_r, ft_r]] {
        f.add(limb(&[an, (an + ft) / 2.0, ft], &[1.0, 0.86, 0.95], 6), 0.25);
    }
    f.apply_ops(&foot(
        cfg,
        ft_l,
        v(0.12, -1.0, -0.12),
        v(0.0, -0.12, 1.0),
        1.12,
        &[[-42.0, 3.3], [0.0, 3.7], [40.0, 3.3], [180.0, 2.4]],
        1.1,
    ));
    // the right foot closes round the bolt
    let grip = ft_r + v(-0.35, -1.35, -0.55);
    let gx = v(-0.25, -0.3, 1.0).unit(); // bolt axis at the grip
    f.add(Sphere(ft_r, 1.15), 0.3);
    for [zo, sg] in [[0.95, 1.0], [-0.1, 1.0], [-1.15, 1.0], [0.1, -1.0]] {
        let c0 = grip + gx * zo;
        let u = (ft_r - grip - gx * (ft_r - grip).dot(gx)).unit();
        let vv = gx.cross(u) * sg;
        let ring = [10.0_f64, 65.0, 120.0, 170.0]
            .into_iter()
            .map(f64::to_radians)
            .collect::<Vec<_>>()
            .into_iter()
            .map(|t| c0 + (u * t.cos() + vv * t.sin()) * 1.55)
            .collect::<Vec<_>>();
        f.add(limb(&[vec![ft_r], ring.clone()].concat(), &[0.95, 0.8, 0.76, 0.7, 0.62], 5), 0.15);
        for q in ring[1..3].iter().copied() {
            f.add(Sphere(q, 0.86), 0.15);
        }
        let tip = [[170.0_f64.to_radians(), 1.6_f64], [205.0_f64.to_radians(), 1.95], [238.0_f64.to_radians(), 1.85]]
            .into_iter()
            .map(|[t, r]| c0 + (u * t.cos() + vv * t.sin()) * r)
            .collect::<Vec<_>>();
        f.add(limb(&[tip[0], tip[1], tip[2] - gx * 0.35], &[0.62, cfg.r_feature(0.5), cfg.pick(0.31, 0.5)], 5), 0.06);
    }
    let s3 = v(strike[0], strike[1], hh - 0.2);
    let g = grip;
    let zig = vec![
        g + v(-1.9, -1.0, 7.6),
        g + v(-0.2, -0.3, 4.6),
        g + v(-1.3, -0.7, 3.7),
        g + v(0.35, 0.1, -2.4),
        g + v(-1.5, -1.2, -3.2),
        g + v(-0.4, -2.3, -7.4),
        g + v(-2.2, -3.1, -8.2),
        s3,
    ];
    f.add(bolt(cfg, &zig, &[0.6, 1.1, 1.3, 1.4, 1.5, 1.4, 1.4, 0.8], v(0.35, -1.0, 0.1), 0.5, &[1.25, 0.72]), 0.03);
    for (q, off, w) in [
        (zig[2], vec![v(-1.9, -0.2, 1.4), v(-2.0, -0.4, 2.7), v(-4.1, -0.7, 4.6)], 0.8),
        (zig[4], vec![v(-1.9, -0.6, -1.4), v(-1.7, -0.8, -2.8), v(-4.2, -1.6, -5.2)], 0.8),
    ] {
        let pts = [vec![q], off.iter().copied().map(|o| q + o).collect::<Vec<_>>()].concat();
        f.add(bolt(cfg, &pts, &[w, w * 0.9, w * 0.75, cfg.pick(0.5, 0.65)], v(0.35, -1.0, 0.1), 0.62, &[1.2, 0.8]), 0.03);
    }
    // head
    let hm = rot(9.0, 0.0, -24.0);
    let ll = |x: f64, y: f64, z: f64| hc + hm * v(x, y, z);
    // cere
    let mut h = vec![
        add(Ellipsoid(hc, v(2.05, 2.7, 1.95), hm), 0.6),
        add(Ellipsoid(ll(0.0, -1.5, -0.15), v(1.5, 1.7, 1.45), hm), 0.5),
        add(
            limb(
                &[ll(0.0, -1.6, 0.15), ll(0.0, -3.3, 0.45), ll(0.0, -4.9, 0.0), ll(0.0, -5.75, -1.1), ll(0.0, -5.75, -2.35)],
                &[1.35, 1.25, 0.95, 0.62, cfg.pick(0.32, 0.5)],
                6,
            ),
            0.25,
        ),
        add(limb(&[ll(0.0, -2.5, 0.75), ll(0.0, -3.0, 0.85)], &[1.0, 0.95], 2), 0.12),
        add(limb(&[ll(0.0, -0.8, -1.2), ll(0.0, -2.4, -2.5), ll(0.0, -4.0, -3.25)], &[1.2, 0.92, cfg.pick(0.4, 0.5)], 6), 0.2),
    ];
    // gape, tongue
    h.push(sub(limb(&[ll(0.0, -2.0, -1.0), ll(0.0, -3.4, -1.45), ll(0.0, -5.0, -2.0)], &[0.5, 0.62, 0.7], 3), 0.12));
    h.push(add(
        limb(&[ll(0.0, -1.6, -1.5), ll(0.0, -2.9, -1.95), ll(0.0, -3.7, -1.7)], &[0.5, 0.42, cfg.pick(0.32, 0.5)], 4),
        0.06,
    ));
    for sx in [-1.0, 1.0] {
        h.push(sub(limb(&[ll(sx * 1.15, -1.1, -0.95), ll(sx * 0.9, -2.8, -1.25)], &[0.3, 0.5], 2), 0.15));
        h.push(sub(Ellipsoid(ll(sx * 1.62, -1.55, 0.35), v(0.6, 0.85, 0.6), hm), 0.2));
        h.push(add(Sphere(ll(sx * 1.2, -1.5, 0.35), 0.6), 0.03));
        h.push(add(
            limb(&[ll(sx * 0.75, -2.7, 0.75), ll(sx * 1.4, -1.7, 1.05), ll(sx * 1.75, -0.3, 1.0)], &[0.36, 0.46, 0.4], 6),
            0.1,
        ));
        h.push(sub(Ellipsoid(ll(sx * 0.98, -3.1, 0.75), v(0.2, 0.36, 0.17), hm), 0.04));
    }
    f.apply_ops(&h);
    // small feathers on crown and cheeks, then the crest
    for (y, zs) in [(0.0, 6), (0.9, 7), (1.8, 7)] {
        for j in 0..zs + 1 {
            let a = (-115.0 + 230.0 * j as f64 / zs as f64).to_radians();
            let d = hm * v(a.sin(), 0.0, a.cos());
            if let Some(tp) = f.surface_point(ll(0.0, y, 0.0), d, 2.8) {
                f.add(
                    feather(cfg, tp - d * 0.16, hm * v(0.0, 1.0, -0.15) + d * 0.1, d, 1.9, 0.55, 0.3, 0.2, 0.0, 0.0, 2.5),
                    0.05,
                );
            }
        }
    }
    for (x, l, up) in [
        (0.0_f64, 5.6, 0.62),
        (-0.7, 5.2, 0.5),
        (0.7, 5.2, 0.5),
        (-1.3, 4.5, 0.3),
        (1.3, 4.5, 0.3),
        (-1.75, 3.8, 0.02),
        (1.75, 3.8, 0.02),
    ] {
        let z = 1.75 * (1.0 - (x / 2.15).powi(2)).max(0.05).sqrt();
        f.add(
            feather(
                cfg,
                ll(x * 0.9, 0.2, z - 0.25),
                hm * v(x * 0.2, 1.0, up),
                hm * v(x * 0.35, -0.5, 1.0),
                l,
                0.72,
                cfg.pick(0.42, 0.64),
                0.75,
                0.0,
                0.07,
                2.4,
            ),
            0.12,
        );
    }
    if cfg.fdm {
        // round the knife edges of bolts, talons and rock, which a 0.4 mm nozzle cannot draw, and thicken everything
        f.map(|_, d| d.clamp(-1.0, 1.0));
        f.blur(0.9);
        f.map(|_, d| d - 0.13);
    }
    f.floor(hh - 0.5);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - if p[2] < hh + 6.0 { r_top - 0.3 } else { rr - 0.45 }));
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let head_top = hc[2] + 2.0 - hh;
    let parts = f.to_solid()?.decompose();
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    let mut out = base;
    for q in &parts {
        // scree and the snag stand on the plate by themselves; anything else loose is a sliver
        if q.bounding_box().is_some_and(|b| b.min()[2] < hh - 0.05) {
            out = out.union(q);
        } else if q.volume() > 0.5 {
            println!("loose piece {:.2} {:?}", q.volume(), q.bounding_box());
        }
    }
    // the union can leave an empty sliver where a bolt lies on the ground
    let out = Manifold::batch_union(&out.decompose().into_iter().filter(|q| q.volume() > 0.001).collect::<Vec<_>>());
    figure(out, &[("head_top", head_top)])
}
