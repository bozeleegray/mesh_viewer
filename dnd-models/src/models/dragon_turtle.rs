//! Dragon Turtle, Gargantuan, on the 50 mm Large base: it surfaces under a ship and breaks its back.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::Style;
use crate::bases::base_dims;
use crate::bases::textured_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::Pair;
use crate::geom::V3;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::modulo;
use crate::geom::rot;
use crate::geom::smoothstep;
use crate::geom::v;
use crate::kits::common;
use crate::kits::edt::edt;
use crate::kits::limbs::limb;
use crate::kits::undead::spline;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Local;
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::Tube;
use crate::sdf::add;
use crate::sdf::smax;
use crate::sdf::smin;
use crate::sdf::sub;
use std::f64::consts::PI;

const DIAM: f64 = 50.0;
/// radii of the shell dome
const SH: V3 = v(14.3, 15.3, 10.8);

/// Thick thorn from a along d, raked toward `back`.
fn spike(cfg: &Cfg, a: V3, d: V3, back: V3, ln: f64, r: f64) -> impl Prim + 'static {
    let q = vec![
        a - d * 0.5,
        a + d * ln * 0.45 + back * ln * 0.08,
        a + d * ln * 0.8 + back * ln * 0.35,
        a + d * ln + back * ln * 0.75,
    ];
    let qq = spline(&q, 5);
    let t = linspace(0.0, 1.0, qq.len()).collect::<Vec<_>>();
    Tube::new(&qq, &t.iter().copied().map(|w| r + (cfg.tip(0.24) - r) * w.powf(1.25)).collect::<Vec<_>>(), true)
}

/// Broad webbed forepaw: palm, four knuckled toes with webs between them and hooked claws. (body, claws)
fn paw(cfg: &Cfg, wr: V3, fwd: V3, up: V3, s: f64) -> (Vec<Op>, Vec<Op>) {
    let up = up.unit();
    let f = (fwd - up * fwd.dot(up)).unit();
    let sd = f.cross(up);
    let m = M3([sd, f, up]);
    let c = wr + f * 1.6 * s;
    let (mut body, mut claws, mut ends) = (vec![add(Ellipsoid(c, v(2.3, 2.2, 1.15) * s, m), 0.7)], vec![], vec![]);
    for a in [-0.72_f64, -0.25, 0.25, 0.72] {
        let d = (f * a.cos() + sd * a.sin()).unit();
        let p = c + d * 1.2 * s;
        let k = c + d * (3.0 - 0.5 * a.abs()) * s + up * 0.4 * s;
        let e = c + d * (4.4 - 0.8 * a.abs()) * s - up * 0.35 * s;
        ends.push((p, k, e));
        body.push(add(
            Tube::new(&spline(&[p, k, e], 5), &linspace(0.95, 0.66, 11).map(|t| t * s).collect::<Vec<_>>(), true),
            0.2,
        ));
        let q = vec![e - d * 0.2, e + d * 0.9 * s + up * 0.12, e + d * 1.6 * s - up * 0.35, e + d * 1.95 * s - up * 1.05 * s];
        claws.push(add(
            Tube::new(
                &spline(&q, 5),
                &linspace(1.0, 0.0, 16)
                    .map(|t| t.powf(0.8) * (cfg.pick(0.6, 0.68) - cfg.tip(0.2)) + cfg.tip(0.2))
                    .collect::<Vec<_>>(),
                false,
            ),
            0.08,
        ));
    }
    for (&(_, k0, e0), &(_, k1, e1)) in ends.iter().zip(&ends[1..]) {
        // webs
        for t in linspace(0.0, 0.72, 5) {
            let (a, b) = (k0 + (e0 - k0) * t, k1 + (e1 - k1) * t);
            let sag = f * -0.45 * (PI * 0.5).sin() * t;
            body.push(add(Tube::new(&[a, (a + b) / 2.0 + sag - up * 0.15, b], &vec![cfg.pick(0.42, 0.56); 3], false), 0.2));
        }
    }
    (body, claws)
}

/// Row of separate back-raked triangular fins; path points, unit directions, heights.
fn fins(cfg: &Cfg, path: &[V3], dirs: &[V3], hs: &[f64], t: f64) -> Vec<Op> {
    let mut ops: Vec<Op> = Vec::new();
    for i in 0..path.len() - 1 {
        let (tt, h) = ((path[i + 1] - path[i]).unit(), hs[i]);
        let d = dirs[i];
        for u in linspace(0.0, 1.0, 5) {
            // a fan of rods from the root to one raked tip: a solid thin triangle
            let a = path[i] + tt * (u - 0.35) * 1.5 * h * 0.8 - d * 0.35;
            ops.push(add(Cone(a, path[i] + d * h + tt * h * 0.95, t, (t * 0.75).max(cfg.tip(0.24))), 0.05));
        }
    }
    ops
}

/// Overlapping hide scales: 3-D Voronoi cells with a raised rear lip. axis_pts/flow: samples of the body lines.
fn scales(f: &mut Field, seed: u64, axis_pts: &[V3], flow: &[V3], lo_z: f64) {
    let pts: Vec<V3> = f.near_surface(0.5).into_iter().filter(|x| x[2] > lo_z).collect();
    let (mut lo, mut hi) = (pts[0], pts[0]);
    for &x in &pts {
        (lo, hi) = (lo.min(x), hi.max(x));
    }
    let layers = [(1.25, 0.16, 1), (0.8, 0.09, 2)].map(|(sp, amp, salt)| {
        let g: [Vec<f64>; 3] = std::array::from_fn(|k| common::arange(lo[k] - sp, hi[k] + sp, sp).collect());
        let mut rng = Rng::new(seed + salt);
        let mut cells = Vec::new();
        for &x in &g[0] {
            for &y in &g[1] {
                for &z in &g[2] {
                    let p = v(x, y, z);
                    cells.push(p + V3(std::array::from_fn(|_| rng.uniform(-0.36, 0.36))) * sp);
                }
            }
        }
        (sp, amp, common::Sites::new(cells, sp))
    });
    let axis = common::Sites::new(axis_pts.to_vec(), 0.8);
    f.ripple(0.5, |x| {
        if x[2] <= lo_z {
            return 0.0;
        }
        let fl = flow[axis.nearest::<1>(x, 100.0)[0].0];
        let head = smoothstep(24.0, 26.0, x[2] - lo_z); // finer on the head
        let mut out = 0.0;
        for ((sp, amp, cells), w) in layers.iter().zip([1.0 - head, head]) {
            let [(i0, d0), (_, d1)] = cells.nearest::<2>(x, 4.0 * sp);
            let edge = 1.0 - smoothstep(0.0, 0.26 * sp, d1 - d0);
            let lip = (x - cells.pts[i0]).dot(fl) / sp;
            out += w * (amp * edge - 0.6 * amp * lip);
        }
        f64::from(out as f32)
    });
}

/// Carapace in the frame S. Returns (prim, spikes).
fn shell(cfg: &Cfg, s: Local) -> (impl Prim + 'static, Vec<Op>) {
    let mut seeds: Vec<(V3, char)> = Vec::new();
    let mut put = |x: f64, y: f64, kind: char| {
        let z = (1.0 - (x / SH[0]).powi(2) - (y / SH[1]).powi(2)).max(0.0).sqrt();
        seeds.push((v(x, y, z * SH[2]), kind));
    };
    for y in [-11.6, -6.0, 0.0, 6.0, 11.6] {
        put(0.0, y, 'v');
    }
    for (y, x) in [(-8.6, 7.4), (-2.9, 8.9), (3.1, 8.9), (8.8, 7.2)] {
        put(x, y, 'c');
        put(-x, y, 'c');
    }
    for i in 0..22 {
        let a = 2.0 * PI * (i as f64 + 0.5) / 22.0;
        put(0.985 * SH[0] * a.sin(), -0.985 * SH[1] * a.cos(), 'm');
    }
    let tree: Vec<V3> = seeds.iter().map(|s| s.0).collect();
    let size: Vec<f64> = seeds
        .iter()
        .map(|s| match s.1 {
            'v' => 3.9,
            'c' => 4.0,
            _ => 2.6,
        })
        .collect();
    let dome = Ellipsoid(v(0.0, 0.0, 0.0), SH, M3::ID);
    let rim = Ellipsoid(v(0.0, 0.0, -0.1), v(SH[0] + 2.0, SH[1] + 1.8, 1.75), M3::ID);
    let under = Ellipsoid(v(0.0, 0.0, -0.6), v(SH[0] - 1.4, SH[1] - 1.4, 4.2), M3::ID);
    let cfg_ = *cfg;
    let fnfn = move |p: V3| {
        let q = s.r.inv(p - s.c);
        let z = q[2];
        let mut d = smin(smin(smax(dome.at(q), -z - 0.8, 0.5), rim.at(q), 1.6), under.at(q), 0.5);
        if d.abs() < 1.6 && z > -0.9 {
            let q = v(q[0], q[1], z.max(0.0));
            let q = q * (1.0 / (v(q[0] / SH[0], q[1] / SH[1], q[2] / SH[2]).len() + 1e-9));
            let (mut d1, mut d2, mut i) = (f64::INFINITY, f64::INFINITY, 0);
            for (k, &c) in tree.iter().enumerate() {
                let e = (q - c).len();
                if e < d1 {
                    (d2, d1, i) = (d1, e, k);
                } else if e < d2 {
                    d2 = e;
                }
            }
            let gap = d2 - d1;
            let up = smoothstep(-0.8, 0.3, z);
            let pyr = (1.0 - d1 / size[i]).clamp(0.0, 1.0);
            let mut disp = -0.95 * pyr + 0.5 * (1.0 - smoothstep(0.0, cfg_.pick(0.75, 0.95), gap));
            let ring = 0.075 * (2.0 * PI * gap / 0.95).cos() * smoothstep(0.6, 1.1, gap) * smoothstep(0.75, 0.4, pyr);
            if !cfg_.fdm {
                disp += ring;
            }
            d += disp * up;
        }
        d * 0.9
    };
    let e = SH.0.into_iter().fold(f64::NEG_INFINITY, f64::max) + 3.4;
    let prim = Func(fnfn, s.c - v(e, e, e * 0.6), s.c + v(e, e, e * 0.95));
    let mut spikes: Vec<Op> = Vec::new();
    let rr = s.r;
    for &(p, k) in &seeds {
        let n = v(p[0] / (SH[0] * SH[0]), p[1] / (SH[1] * SH[1]), p[2] / (SH[2] * SH[2])).unit();
        if k == 'm' {
            let o = v(p[0] / SH[0], p[1] / SH[1], 0.12).unit();
            let back = v(0.0, 1.0, 0.0) * (if p[1] < 11.0 { 0.7 } else { 0.0 });
            spikes.push(add(spike(cfg, s.p(p + o * 1.5 + v(0.0, 0.0, 0.1)), rr * o, rr * back, 1.7, 0.95), 0.35));
        } else {
            let (ln, r) = if k == 'v' { (3.3, 1.35) } else { (2.4, 1.15) };
            spikes.push(add(spike(cfg, s.p(p + n * 0.6), rr * n, rr * v(0.0, 1.0, -0.1), ln, r), 0.45));
        }
    }
    (prim, spikes)
}

/// Skull, jaws and ornaments in the frame K (front -Y). Returns (body, crisp details).
fn head(cfg: &Cfg, k: Local) -> (Vec<Op>, Vec<Op>) {
    let hinge = v(0.0, 0.9, -1.2);
    let rj = rot(27.0, 0.0, 0.0);
    let jj = Local { c: k.p(hinge - rj * hinge), r: k.r * rj, s: k.s };
    let mut body = vec![
        add(k.ball(v(0.0, 0.6, 0.3), v(2.45, 2.7, 1.95)), 0.8),
        add(k.ball(v(0.0, -2.2, 0.15), v(2.0, 2.7, 1.4)), 0.9),
        add(k.ball(v(0.0, 1.5, -1.3), v(2.0, 1.9, 1.5)), 0.8),
        add(jj.ball(v(0.0, -1.6, -2.0), v(1.85, 3.3, 0.8)), 0.5),
    ];
    for sx in [-1.0, 1.0] {
        body.push(add(k.ell(v(sx * 1.45, -1.0, 1.45), v(0.8, 1.7, 0.55), rot(12.0, sx * 12.0, sx * 14.0)), 0.35)); // brow
        body.push(add(k.ball(v(sx * 1.9, 0.4, -0.75), v(0.9, 1.7, 1.2)), 0.5)); // jaw muscle
        body.push(add(k.ball(v(sx * 0.75, -4.0, 0.75), v(0.42, 0.55, 0.36)), 0.3));
    }
    let mut det: Vec<Op> = Vec::new();
    // beak: a horny sheath over both jaws, the upper one hooked
    det.push(add(
        Tube::new(
            &spline(&[v(0.0, -2.2, 1.35), v(0.0, -3.9, 1.0), v(0.0, -5.0, 0.1), v(0.0, -5.25, -1.0), v(0.0, -5.0, -1.9)], 5)
                .into_iter()
                .map(|q| k.p(q))
                .collect::<Vec<_>>(),
            &linspace(0.0, 1.0, 21)
                .map(|t| interp(t, &[0.0, 0.5, 0.75, 1.0], &[0.6, 0.95, 0.75, cfg.tip(0.25)]) * k.s)
                .collect::<Vec<_>>(),
            true,
        ),
        0.3,
    ));
    det.push(add(
        Tube::new(
            &spline(&[v(0.0, -2.6, -2.1), v(0.0, -4.2, -1.9), v(0.0, -4.9, -1.2), v(0.0, -5.0, -0.5)], 5)
                .into_iter()
                .map(|q| jj.p(q))
                .collect::<Vec<_>>(),
            &linspace(0.0, 1.0, 16).map(|t| interp(t, &[0.0, 0.5, 1.0], &[0.7, 0.75, cfg.tip(0.25)]) * k.s).collect::<Vec<_>>(),
            true,
        ),
        0.3,
    ));
    det.push(sub(k.ball(v(0.0, -2.3, -1.15), v(1.35, 2.3, 0.45)), 0.15));
    let nt = cfg.choose(6, 4);
    for sx in [-1.0, 1.0] {
        let up = vec![v(sx * 0.75, -4.4, -0.75), v(sx * 1.45, -3.3, -0.85), v(sx * 1.85, -1.8, -0.85), v(sx * 2.0, -0.4, -0.95)];
        let lo = vec![v(sx * 0.7, -4.2, -1.55), v(sx * 1.35, -3.1, -1.5), v(sx * 1.7, -1.6, -1.5), v(sx * 1.8, -0.2, -1.4)];
        for (l, row, dz) in [(k, up, -1.0), (jj, lo, 1.0)] {
            let qq = spline(&row, 6);
            det.push(add(
                Tube::new(
                    &qq.iter().copied().map(|q| l.p(q)).collect::<Vec<_>>(),
                    &vec![cfg.pick(0.42, 0.5) * k.s; qq.len()],
                    false,
                ),
                0.12,
            )); // jaw edge
            for j in 0..nt {
                // serrations
                let q = qq[((j as f64 + 0.4) / nt as f64 * (qq.len() as f64 - 1.0)).round_ties_even() as usize];
                let ln = (if j % 2 != 0 { 0.95 } else { 0.65 }) * (1.0 - 0.35 * j as f64 / nt as f64);
                det.push(add(l.cone(q, q + v(0.0, 0.12, dz * (ln + 0.25)), cfg.pick(0.36, 0.42), cfg.tip(0.2) / k.s), 0.06));
            }
        }
        // eye: socket, ball, slit
        let (e, d) = (v(sx * 1.72, -1.35, 0.55), v(sx, -0.42, 0.15).unit());
        det.push(sub(k.ball(e + d * 0.35, v(0.7, 0.85, 0.62)), 0.12));
        det.push(add(k.ball(e + d * 0.02, v(0.56, 0.7, 0.54)), 0.03));
        det.push(sub(k.cone(e + d * 0.66 + v(0.0, 0.0, 0.36), e + d * 0.66 - v(0.0, 0.0, 0.36), 0.14, 0.14), 0.03));
        det.push(sub(k.ball(v(sx * 0.8, -4.45, 0.85), v(0.2, 0.3, 0.17)), 0.05));
        // horns: a long ringed pair and a short pair below it
        let qq = spline(&[v(sx * 1.3, 1.2, 1.4), v(sx * 2.3, 3.2, 2.7), v(sx * 3.0, 5.2, 3.0), v(sx * 3.3, 6.9, 4.2)], 7);
        let r = linspace(0.0, 1.0, qq.len())
            .map(|t| interp(t, &[0.0, 0.6, 1.0], &[0.95, 0.62, cfg.tip(0.25)]) * k.s)
            .collect::<Vec<_>>();
        det.push(add(Tube::new(&qq.iter().copied().map(|q| k.p(q)).collect::<Vec<_>>(), &r, true), 0.25));
        for j in (3..14).step_by(2) {
            det.push(add(Ring(k.p(qq[j]), (k.r * (qq[j + 1] - qq[j]).unit()).unit(), r[j], cfg.pick(0.17, 0.24)), 0.12));
        }
        let qq = spline(&[v(sx * 1.9, 1.3, 0.3), v(sx * 3.0, 2.7, 0.6), v(sx * 3.7, 4.3, 1.3)], 6);
        det.push(add(
            Tube::new(
                &qq.iter().copied().map(|q| k.p(q)).collect::<Vec<_>>(),
                &linspace(0.72, cfg.tip(0.25), qq.len()).map(|t| t * k.s).collect::<Vec<_>>(),
                true,
            ),
            0.25,
        ));
        for (y, z, ln) in [(0.7, -1.2, 1.7), (1.7, -1.7, 1.4)] {
            // cheek spikes
            det.push(add(k.cone(v(sx * 2.2, y, z), v(sx * (2.4 + 0.55 * ln), y + ln, z - 0.1), 0.52, cfg.tip(0.24)), 0.2));
        }
        // barbels hanging from the jaw
        for (y, ln) in [(-3.3, 1.9), (-1.6, 2.6)] {
            let q = vec![v(sx * 1.0, y, -2.3), v(sx * 1.25, y + 0.25, -2.3 - ln * 0.5), v(sx * 1.2, y + 1.1, -2.3 - ln)];
            det.push(add(
                Tube::new(
                    &spline(&q, 5).into_iter().map(|vv| jj.p(vv)).collect::<Vec<_>>(),
                    &linspace(cfg.pick(0.42, 0.52), cfg.pick(0.28, 0.44), 11).map(|t| t * k.s).collect::<Vec<_>>(),
                    false,
                ),
                0.15,
            ));
        }
    }
    det.push(add(
        Tube::new(
            &spline(&[v(0.0, 0.2, -1.4), v(0.0, -1.6, -0.95), v(0.0, -3.2, -0.85), v(0.0, -4.0, -0.35)], 5)
                .into_iter()
                .map(|q| jj.p(q))
                .collect::<Vec<_>>(),
            &linspace(0.75, 0.42, 16).map(|t| t * k.s).collect::<Vec<_>>(),
            false,
        ),
        0.12,
    )); // tongue
    (body, det)
}

/// Snapped-off bow of a ship in the frame B: u = +X toward the stem, v = Y across, w = Z up; broken off at u = -5.
fn bow(cfg: &Cfg, b: Local, seed: u64) -> Vec<Op> {
    let n = Noise2::new(1.1, seed);
    let cfg_ = *cfg;
    let fnfn = move |p: V3| {
        let V3([u, vv, w]) = b.r.inv(p - b.c);
        let t = ((u + 5.0) / 11.5).clamp(0.0, 1.0);
        let half = 3.1 * (1.0 - t.powf(2.6)).clamp(0.0, 1.0).sqrt();
        let (keel, top) = (-3.0 + 2.6 * t.powi(3), 1.3 + 1.3 * t.powi(2));
        let q = ((w - keel) / (top - keel)).clamp(0.0, 1.0);
        let lap = 0.17 * (1.0 - modulo(q * 5.0, 1.0)); // overlapping strakes
        let hb = half * (0.3 + 0.7 * q.powf(0.55));
        let side = vv.abs() - hb;
        let out = smax(smax(side - lap, keel - w, 0.2), w - top, 0.08);
        let wall = cfg_.pick(0.75, 1.15);
        // deck below the rail
        let seam = 0.12 * f64::from((modulo(vv + 0.5, 1.0) - 0.5).abs() < 0.12) * f64::from((side + wall).abs() > 0.1);
        let well = (side + wall).max(top - 0.95 - seam - w);
        let snap = -5.0 + 1.0 * n.at(vv * 1.3, w * 1.3) + 0.9 * (modulo(vv * 0.9 + w * 0.5, 1.0) - 0.5).abs();
        let hold = smax(smax(side + 1.15, keel + 1.3 - w, 0.1), (w - (top - 2.0)).max(u + 2.6), 0.1);
        let d = out.max(snap - u).max(u - 6.3); // the strakes end at the stem
        smax(smax(d, -well, 0.05), -hold, 0.05) * 0.72
    };
    let stem: Vec<V3> = spline(&[v(4.0, 0.0, -2.1), v(6.0, 0.0, -0.4), v(6.6, 0.0, 1.5), v(6.7, 0.0, 3.4)], 4)
        .into_iter()
        .map(|q| b.p(q))
        .collect();
    let mut ops = vec![
        add(Func(fnfn, b.c - V3::splat(7.6), b.c + V3::splat(7.6)), 0.0),
        add(Tube::new(&stem, &[cfg.pick(0.5, 0.62); 13], false), 0.12),
        add(b.cone(v(3.6, 0.0, 1.9), v(9.0, 0.0, 4.1), 0.52, cfg.pick(0.4, 0.52)), 0.12),
    ]; // stem and bowsprit
    for sx in [-1.0, 1.0] {
        ops.push(add(b.cone(v(3.3, sx * 1.6, 2.0), v(3.3, sx * 1.6, 2.9), cfg.r_feature(0.42), cfg.r_feature(0.42)), 0.08)); // bitts
    }
    ops
}

/// Mast, yard, torn sail, barrel and planks adrift on the left of the head.
fn wreck(cfg: &Cfg, w: f64) -> Vec<Op> {
    let pp = |x: f64, y: f64, z: f64| v(x, y, w + z);
    let (a, b) = (pp(3.2, -19.6, -0.4), pp(10.4, -15.0, 7.4));
    let mut ops = vec![add(Cone(a, b, 0.68, 0.6), 0.0)];
    for (dx, dy, dz) in [(0.55, 0.1, 1.3), (0.1, 0.5, 1.0), (0.35, -0.3, 0.8)] {
        // splinters
        ops.push(add(Cone(b - v(0.0, 0.0, 0.1), b + v(dx, dy, dz), cfg.pick(0.36, 0.5), cfg.tip(0.2)), 0.05));
    }
    let m = a + (b - a) * 0.62;
    let yd = v(0.55, -0.62, -0.5).unit();
    let (y0, y1) = (m - yd * 2.6, m + yd * 4.2);
    ops.push(add(Cone(y0, y1, cfg.pick(0.46, 0.56), cfg.pick(0.42, 0.54)), 0.08));
    let dn = v(0.18, 0.1, -1.0);
    let th = cfg.pick(0.38, 0.55);
    for t in linspace(0.08, 0.95, 19) {
        // torn sail hanging off the yard into the water
        let p = y0 + (y1 - y0) * t;
        let bulge = 0.5 * (3.0 * PI * t).sin();
        let s = v(0.7, 0.55, 0.0);
        let qq = vec![p, p + dn * 1.8 + s * bulge, p + dn * 3.8 + s * bulge * 1.5, p + dn * 6.0 + s * bulge];
        ops.push(add(Tube::new(&spline(&qq, 3), &vec![th; 10], false), 0.25));
    }
    for q in [m, m + yd * 0.0 + (b - a) * 0.05] {
        ops.push(add(Ring(q, (b - a).unit(), 0.68, cfg.pick(0.24, 0.32)), 0.05));
    }
    let (bc, bd) = (pp(19.4, -9.6, 0.6), v(0.75, 0.6, 0.35).unit()); // barrel
    let mm = Local { c: bc, r: M3([v(0.0, 0.0, 1.0).cross(bd).unit(), bd.cross(v(0.0, 0.0, 1.0).cross(bd).unit()), bd]), s: 1.0 };
    ops.push(add(mm.ball(v(0.0, 0.0, 0.0), v(1.35, 1.35, 3.4)), 0.0));
    for sg in [-1.0, 1.0] {
        ops.push(sub(mm.cuboid(v(0.0, 0.0, sg * 2.8), v(2.0, 2.0, 1.1), 0.0, M3::ID), 0.05));
        for z in [0.55, 1.35] {
            ops.push(add(Ring(mm.p(v(0.0, 0.0, sg * z)), bd.unit(), 1.36 - 0.13 * z, cfg.pick(0.22, 0.3)), 0.05));
        }
    }
    for (x, y, ang, ln, tilt) in [(-19.4, -11.6, 60.0, 2.2, 6.0), (-20.6, -3.6, 78.0, 2.7, -8.0), (-19.6, 6.6, 112.0, 1.9, 10.0)]
    {
        ops.push(add(Cuboid(pp(x, y, 0.45), v(ln, 0.75, cfg.pick(0.36, 0.55)), 0.1, rot(6.0, tilt, ang)), 0.1));
    }
    ops
}

/// Water with crossing wavelets, heaped and foaming along the outline of what already breaks its surface. Returns the
/// distance to that outline and the height of the water, both per column of the grid.
fn sea(f: &mut Field, ww: f64, seed: u64) -> (Vec<f64>, Vec<f64>) {
    let [nx, ny, nz] = f.n;
    let (lo, h) = (f.lo, f.h);
    let iz = ((ww - lo[2]) / h).round_ties_even() as usize;
    let outside: Vec<bool> = (0..nx * ny).map(|i| f.d[i * nz + iz] > 0.0).collect();
    let out: Vec<f64> = edt(&outside, [nx, ny, 1]).into_iter().map(|d| d * h).collect();
    let (n1, n2, n3) = (Noise2::new(7.5, seed), Noise2::new(2.3, seed + 1), Noise2::new(0.8, seed + 2));
    let z: Vec<f64> = (0..nx * ny)
        .map(|i| {
            let (x, y) = (lo[0] + h * (i / ny) as f64, lo[1] + h * (i % ny) as f64);
            let w = 2.4 * n1.at(x, y);
            let c1 = 1.0 - (0.31 * x - 0.2 * y + w).sin().abs();
            let c2 = 1.0 - (0.2 * x + 0.42 * y + 0.8 * w + 1.0).sin().abs();
            let rim = (((x * x + y * y).sqrt() - 19.5) / 4.0).clamp(0.0, 1.0);
            let foam = (-((out[i] - 0.85 - 0.45 * n2.at(x, y)) / 0.5).powi(2)).exp();
            ww - 0.55
                + (0.95 * c1.powi(2) + 0.6 * c2.powi(2) + 0.15 * n2.at(x, y)) * (1.0 - 0.5 * rim)
                + 0.35 * (-out[i] / 1.4).exp()
                + foam * (0.3 + 0.5 * n3.at(x, y).abs())
                - 0.45 * rim
        })
        .collect();
    f.map(|p, d| {
        let (i, j) = (((p[0] - lo[0]) / h).round() as usize, ((p[1] - lo[1]) / h).round() as usize);
        smin(d, f64::from(((p[2] - z[i * ny + j]) * 0.8) as f32), 0.35)
    });
    (out, z)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1124;
    let (r_b, h, r_top) = base_dims(DIAM);
    let ww = h + 2.3;
    let pp = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let mut f = Field::new(v(-r_b, -r_b, h - 0.7), v(r_b, r_b, h + 38.0), cfg.vox(cfg.pick(0.143, 0.143)));
    let ss = Local { c: pp(0.0, 5.6, 7.0), r: rot(-15.0, 0.0, 0.0), s: 1.0 };
    let kk = Local { c: pp(-1.6, -13.4, 25.6), r: rot(7.0, 0.0, -13.0), s: 1.28 };
    // neck, tail and limbs
    let neck = vec![
        pp(0.0, 0.0, 9.0),
        pp(0.0, -8.0, 11.2),
        pp(0.5, -12.6, 14.6),
        pp(0.4, -12.8, 19.6),
        pp(-0.7, -11.2, 23.6),
        kk.p(v(0.0, 0.8, -0.2)),
    ];
    let tail = vec![
        pp(0.0, 17.0, 4.0),
        pp(3.5, 21.0, 2.6),
        pp(11.0, 19.6, 2.2),
        pp(17.6, 13.8, 2.4),
        pp(20.8, 6.6, 3.2),
        pp(21.6, 1.6, 6.0),
        pp(20.9, -0.6, 9.4),
    ];
    let (nq, tq) = (spline(&neck, 8), spline(&tail, 8));
    let mut ops = vec![
        add(limb(&neck, &[5.6, 5.0, 4.1, 3.3, 2.85, 2.7], 8), 0.0),
        add(limb(&tail, &[3.4, 2.9, 2.4, 2.0, 1.6, 1.15, 0.7], 8), 0.5),
    ];
    let wr = Pair([pp(-10.6, -12.2, 9.4), pp(14.4, -11.2, 5.0)]);
    let limbs = Pair([
        vec![pp(-7.5, -4.0, 8.5), pp(-13.6, -6.4, 11.8), wr[-1.0]],
        vec![pp(7.5, -4.0, 8.5), pp(14.4, -5.4, 9.2), wr[1.0]],
    ]);
    let mut claws: Vec<Op> = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.push(add(limb(&limbs[sx], &[3.5, 2.7, 1.75], 8), 1.2));
        ops.push(add(Sphere(limbs[sx][1] + v(sx * 0.5, 0.6, 0.2), 2.6), 0.8));
        let (b, c) =
            paw(cfg, wr[sx], if sx < 0.0 { v(0.12, -1.0, -0.5) } else { v(0.42, -1.0, -0.42) }, v(0.0, -0.35, 1.0), 1.08);
        ops.extend(b);
        claws.extend(c);
        let (hip, knee, foot) =
            (pp(sx * 9.0, 13.0, 4.5), pp(sx * 15.0, 14.6, 3.0), pp(sx * 16.6, if sx > 0.0 { 11.6 } else { 16.4 }, 1.6));
        ops.push(add(limb(&[hip, knee], &[3.2, 2.5], 6), 1.0));
        if sx < 0.0 {
            ops.push(add(limb(&[knee, foot], &[2.4, 1.6], 6), 0.8));
        }
    }
    let (hb, hd) = head(cfg, kk);
    ops.extend(hb);
    f.apply_ops(&ops);
    let lines = [nq.clone(), tq.clone(), spline(&limbs[-1.0], 6), spline(&limbs[1.0], 6)];
    let flow: Vec<V3> = lines
        .iter()
        .enumerate()
        .flat_map(|(i, q)| common::gradient(q).into_iter().map(move |g| (g * if i == 0 { -1.0 } else { 1.0 }).unit()))
        .collect();
    scales(&mut f, seed, &lines.concat(), &flow, h);
    // throat scutes: broad plates across the front of the neck
    for i in (9..37).step_by(3) {
        let t2 = (nq[i + 1] - nq[i - 1]).unit();
        let fr = (v(-0.1, -1.0, -0.15) - t2 * v(-0.1, -1.0, -0.15).dot(t2)).unit();
        let rr = interp(i as f64 / 40.0, &[0.0, 0.2, 0.4, 0.6, 0.8, 1.0], &[5.6, 5.0, 4.1, 3.3, 2.85, 2.7]);
        let sd = t2.cross(fr);
        f.add(Ellipsoid(nq[i] + fr * (rr - 0.55), v(rr * 0.78, 0.85, 1.3), M3([sd, fr, t2]) * rot(14.0, 0.0, 0.0)), 0.12);
    }
    f.apply_each(&claws);
    f.apply_each(&hd);
    // nape and tail fins
    let ft = cfg.pick(0.4, 0.56);
    let across = |q: &[V3], i: usize, up: V3| {
        let t = (q[i + 1] - q[i - 1]).unit();
        (up - t * up.dot(t)).unit()
    };
    let ii: Vec<usize> = (17..39).step_by(4).collect();
    let nd: Vec<V3> = ii.iter().map(|&i| across(&nq, i, v(0.0, 1.0, 0.35))).collect();
    let path: Vec<V3> = ii
        .iter()
        .zip(&nd)
        .map(|(&i, &d)| {
            let r = interp(i as f64 / 40.0, &[0.0, 0.2, 0.4, 0.6, 0.8, 1.0], &[5.6, 5.0, 4.1, 3.3, 2.85, 2.7]);
            nq[i] + d * r
        })
        .collect();
    let mut rays = fins(
        cfg,
        &path.iter().rev().copied().collect::<Vec<_>>(),
        &nd.iter().rev().copied().collect::<Vec<_>>(),
        &[1.7, 2.0, 2.3, 2.3, 2.0, 1.6],
        ft,
    );
    let ii: Vec<usize> = (10..44).step_by(4).collect();
    let td: Vec<V3> = ii.iter().map(|&i| across(&tq, i, v(0.1, 0.1, 1.0))).collect();
    let knots: Vec<f64> = linspace(0.0, 1.0, 7).collect();
    let path: Vec<V3> = ii
        .iter()
        .zip(&td)
        .map(|(&i, &d)| tq[i] + d * interp(i as f64 / 48.0, &knots, &[3.4, 2.9, 2.4, 2.0, 1.6, 1.15, 0.7]))
        .collect();
    rays.extend(fins(cfg, &path, &td, &[1.6, 1.6, 1.6, 1.6, 1.6, 1.6, 1.4, 1.2, 1.0], ft));
    let (te, tt) = (tq[tq.len() - 1], (tq[tq.len() - 1] - tq[tq.len() - 4]).unit()); // fluke: a fan of rays with a web between them
    let fan = linspace(-1.0, 1.0, 15)
        .zip(
            linspace(0.0, 6.0, 15).map(|w| interp(w, &[0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0], &[4.4, 3.5, 4.9, 4.2, 5.3, 3.7, 4.6])),
        )
        .map(|(a, ln)| te - tt * 1.2 + (tt * a.cos() + v(0.0, 1.0, 0.15) * a.sin()).unit() * ln)
        .collect::<Vec<_>>();
    rays.extend(
        fan.iter()
            .copied()
            .map(|e| add(Tube::new(&[te - tt * 1.2, e], &[cfg.pick(0.45, 0.6), cfg.pick(0.36, 0.54)], false), 0.12)),
    );
    rays.extend(
        [fan[0], fan[5], fan[10], fan[14]]
            .into_iter()
            .map(|e| add(Tube::new(&[te - tt * 1.2, e], &[0.62, cfg.pick(0.42, 0.56)], false), 0.1)),
    );
    f.apply_ops(&rays);
    // shell
    let (prim, spikes) = shell(cfg, ss);
    f.add(prim, 0.15);
    f.apply_ops(&spikes);
    let mut rng = Rng::new(seed);
    for (cx, cy, n) in [(-11.5, -5.5, 6), (10.5, 7.0, 7), (-9.5, 9.0, 5), (5.0, -12.0, 4)] {
        // barnacle clusters
        for _ in 0..cfg.choose(n, n / 2) {
            let (x, y) = (cx + rng.normal(0.0, 1.0) * 1.1, cy + rng.normal(0.0, 1.0) * 1.1);
            let nn = v(
                x / SH[0].powi(2),
                y / SH[1].powi(2),
                (1.0 - (x / SH[0]).powi(2) - (y / SH[1]).powi(2)).max(0.02).sqrt() / SH[2],
            )
            .unit();
            let Some(s) = f.surface_point(ss.p(v(x * 0.6, y * 0.6, 1.0)), ss.r * nn, 12.0) else { continue };
            let (w, r) = (ss.r * nn, rng.uniform(0.5, 0.75));
            f.add(Cone(s - w * 0.2, s + w * r * 0.8, r, r * 0.7), 0.1);
            f.sub(Sphere(s + w * r * 1.55, r * 0.55), 0.05);
        }
    }
    // the ship, driven under by the right paw
    let u = v(-0.9, -0.12, 0.4).unit();
    let vv = v(0.0, -0.3, 1.0).cross(u).unit(); // heeled to show the deck
    f.apply_ops(&bow(cfg, Local { c: pp(-7.6, -18.0, 4.0), r: M3([u, vv, u.cross(vv)]), s: 0.92 }, seed + 3));
    f.apply_ops(&wreck(cfg, ww));
    let (out, z) = sea(&mut f, ww, seed + 9);
    for _ in 0..cfg.choose(34, 20) {
        // spray thrown up along the waterline
        let (i, j) = (rng.integers(0, f.n[0] as i64) as usize, rng.integers(0, f.n[1] as i64) as usize);
        let (x, y) = (f.lo[0] + i as f64 * f.h, f.lo[1] + j as f64 * f.h);
        let k = i * f.n[1] + j;
        if !(0.5 < out[k] && out[k] < 1.6) || x.hypot(y) > r_top - 2.0 {
            continue;
        }
        let (dx, dy) = (rng.normal(0.0, 1.0) * 0.3, rng.normal(0.0, 1.0) * 0.3);
        let d = v(dx, dy, 1.0) * rng.uniform(0.8, 1.7);
        let b = v(x, y, z[k] - 0.3);
        f.add(Tube::new(&[b, b + d * 0.6, b + d], &[0.8, cfg.pick(0.5, 0.65), cfg.pick(0.36, 0.56)], false), 0.35);
    }
    f.floor(h - 0.6);
    f.map(|p, d| {
        let rad = (p[0] * p[0] + p[1] * p[1]).sqrt();
        let d = if p[2] < ww + 0.6 { d.max(rad - (r_top - 0.2)) } else { d };
        d.max(rad - (r_b - 0.1))
    });
    let head_top = kk.p(v(0.0, 0.6, 2.25))[2] - h;
    let base = textured_base(DIAM, Style::Rocky, seed, cfg)?;
    figure(common::largest(base.union(&f.to_solid()?)), &[("head_top", head_top)])
}
