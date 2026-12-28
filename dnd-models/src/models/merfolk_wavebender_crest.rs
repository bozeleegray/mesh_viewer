//! Merfolk Wavebender (Crest), an alternate pose (#1143), Medium, 25 mm base: a merfolk mage conducting the sea with open hands.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{interp, linspace, modulo, v, M3, V3};
use crate::kits::elemental::{catmull, tube_ops};
use crate::kits::monster::imp::Panel;
use crate::kits::monster::num::arclen;
use crate::kits::parts::polyline;
use crate::kits::pose;
use crate::kits::pose::{Pose, Sides};
use crate::kits::sea::Swept;
use crate::mesh::largest;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{add, Cone, Ellipsoid, Field, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Height (0..1) of overlapping round-tipped scales, n round the body, `row` counting rows toward the tail.
fn scale_relief(row: f64, th: f64, n: f64) -> f64 {
    let scale = |back: f64| {
        let j = row.floor() - back;
        let y = row - j; // 0 at the root of this scale's row
        let c = th / (2.0 * PI) * n + 0.5 * modulo(j, 2.0);
        let x = (c - c.round_ties_even()) * 2.0 / 1.12;
        let tip = 0.9 + (1.0 - x * x).clamp(0.0, 1.0).sqrt();
        if y < tip && x.abs() < 1.0 {
            0.25 + 0.75 * y / 1.9 - 0.18 * x * x
        } else {
            0.0
        }
    };
    scale(0.0).max(scale(1.0)).max(scale(2.0)).max(0.0)
}

fn tail_sweep(pts: &[V3]) -> Swept<impl Fn(f64, f64, f64) -> f64 + Send + Sync> {
    let us = linspace(0.0, 1.0, 400).collect::<Vec<_>>();
    let r_of = |u: f64| interp(u, &[0.0, 0.1, 0.25, 0.5, 0.8, 0.95, 1.0], &[2.35, 2.55, 2.4, 2.0, 1.25, 0.85, 0.85]);
    let asp = |u: f64| interp(u, &[0.0, 0.3, 1.0], &[1.22, 1.08, 1.0]);
    let s = arclen(&catmull(pts, 40));
    let length = s[s.len() - 1];
    let mut rows = vec![0.0];
    for w in us.windows(2) {
        rows.push(rows[rows.len() - 1] + (w[1] - w[0]) * length / (0.5 * r_of(w[1])));
    }
    let section = move |u: f64, a: f64, b: f64| {
        let (r, k) = (r_of(u), asp(u));
        let rho = (a / k).hypot(b * k) + 1e-9;
        let rel = scale_relief(interp(u, &us, &rows), (b * k).atan2(a / k), 12.0);
        let fade = ((u - 0.03) / 0.05).clamp(0.0, 1.0) * ((0.97 - u) / 0.05).clamp(0.0, 1.0);
        (rho - r) * 0.85 - fade * (0.13 * r).clamp(0.16, 0.32) * (rel - 0.35)
    };
    Swept::new(pts, section, |u: f64| v(1.0 - u, 0.0, 0.65 * u), 4.2)
}

/// A sheet of running water: rounded edges, flow grooves along both faces that wander across it.
fn stream(
    cfg: &Cfg,
    pts: &[V3],
    half_w: &[f64],
    half_t: &[f64],
    hint: impl Fn(f64) -> V3,
    grooves: f64,
    reach: f64,
) -> Swept<impl Fn(f64, f64, f64) -> f64 + Send + Sync> {
    let (half_w, half_t, depth) = (half_w.to_vec(), half_t.to_vec(), cfg.pick(0.17, 0.12));
    let section = move |u: f64, a: f64, b: f64| {
        let w = interp(u, &linspace(0.0, 1.0, half_w.len()).collect::<Vec<_>>(), &half_w);
        let w = w + 0.22 * (u * 31.0 + 2.0 * a.signum()).sin(); // surging edges
        let t = interp(u, &linspace(0.0, 1.0, half_t.len()).collect::<Vec<_>>(), &half_t);
        let g = (PI * grooves * a / w + 1.6 * (5.0 * u).sin()).cos();
        let t = t + depth * g * ((w - a.abs()) / 0.8).clamp(0.0, 1.0);
        let rr = 0.95 * t.min(w);
        let (qa, qb) = (a.abs() - w + rr, b.abs() - t + rr);
        ((qa.max(0.0).powi(2) + qb.max(0.0).powi(2)).sqrt() + qa.max(qb).min(0.0) - rr) * 0.85
    };
    Swept::new(pts, section, hint, reach)
}

/// Webbed fin: rays from the edge root0-root1 to tips, membrane between them scalloped at the free edge.
fn fin_ops(cfg: &Cfg, root0: V3, root1: V3, tips: &[V3], t: f64, scallop: f64) -> Vec<Op> {
    let (root0, root1) = (root0, root1);
    let rt = (0..tips.len()).map(|i| root0 + (root1 - root0) * i as f64 / (tips.len() as f64 - 1.0)).collect::<Vec<_>>();
    let mut ops = Vec::new();
    for i in 0..tips.len() - 1 {
        let n = (tips[i] - rt[i]).cross(tips[i + 1] - rt[i]);
        let pan = Panel::new(polyline(&[rt[i], tips[i]]), polyline(&[rt[i + 1], tips[i + 1]]), t, scallop, 0.0, n, true);
        ops.extend(pan.ops(cfg, (7, 4)));
    }
    for (a, b) in rt.iter().copied().zip(tips.iter().copied()) {
        ops.push(add(Cone(a, b, cfg.r_feature(0.42), cfg.r_feature(0.3)), 0.12));
    }
    ops
}

/// Water over the whole base top: rings round the figure, cross chop, foam where the streams leave it.
fn sea_field(cfg: &Cfg, hh: f64, foam: &[[f64; 4]]) -> Result<Manifold> {
    let (_, _, r_top) = base_dims(25.0);
    let rp = r_top - 0.15;
    let mut f = Field::new(v(-rp - 0.3, -rp - 0.3, hh - 0.6), v(rp + 0.3, rp + 0.3, hh + 1.6), cfg.vox(0.13));
    let chop = Noise2::new(1.7, 5);
    f.map(|p, _| {
        let (r, a) = (p[0].hypot(p[1]), p[1].atan2(p[0]));
        let mut top =
            0.42 + 0.2 * (2.6 * r + 0.8 * (3.0 * a).sin() + 0.6 * (5.0 * a + 1.0).sin()).sin() + 0.12 * chop.at(p[0], p[1]);
        for [x, y, h, w] in foam {
            let q = (p[0] - x).hypot(p[1] - y);
            top += h * (-(q / w).powi(2)).exp() + 0.16 * (4.2 * (q - w)).cos() * (-((q - w) / 1.4).powi(2)).exp();
        }
        let fade = ((rp - r) / 1.3).clamp(0.0, 1.0);
        let top = hh - 0.15 + (top.max(0.05) + 0.15) * fade * (2.0 - fade);
        (p[2] - top).max(hh - 0.5 - p[2]).max(r - rp)
    });
    f.to_solid()
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1143;
    let diam = 25.0;
    let (r_b, hh, r_top) = base_dims(diam);
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let ft = cfg.pick(0.7, 1.05);
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-r_b, -r_b, hh - 0.7), v(r_b, r_b, hh + 42.0), cfg.vox(cfg.pick(0.131, 0.137)));
    let pose = Pose {
        scale: 0.98,
        pelvis: vv(0.2, -1.0, 13.4),
        pelvis_rot: v(6.0, 4.0, -8.0),
        chest_rot: v(-10.0, -9.0, 14.0),
        head_rot: v(4.0, 2.0, 4.0),
        span_mul: 0.9,
        head_scale: 1.08,
        arm_mul: 1.03,
        ankle: Sides(vv(-1.0, -1.0, 3.0), vv(1.0, -1.0, 3.0)),
        hand: Sides(vv(-7.2, -6.6, 15.8), vv(7.6, -3.0, 28.4)),
        elbow_pole: Sides(v(-1.0, 0.5, -0.3), v(0.9, 0.3, -0.7)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let (s, hs, rh, rc, rp) = (jt.s, jt.hs, jt.rh, jt.rc, jt.rp);
    let pp = |q: V3| jt.pelvis + rp * (q * s);
    let pc = |q: V3| jt.chest + rc * (q * s);
    // body
    let mut ops = pose::torso(&jt, -0.35, 0.88);
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 0.82, true));
    }
    f.apply_ops(&ops);
    // navel and the line down the belly
    for (z0, z1, r) in [(4.6, 2.2, 0.2), (1.75, 1.6, 0.3)] {
        let [a, b] = [z0, z1].map(|z| f.surface_point(pp(v(0.0, 0.0, z)), rp * v(0.0, -1.0, 0.0), 6.0));
        let (a, b) = (a.ok_or("no belly")?, b.ok_or("no belly")?);
        f.sub(Cone(a, b, r * 0.8, r * 0.8), 0.25);
    }
    // tail: down in front, once round on the sea, fluke lifted at the back left
    let tail_pts = vec![
        pp(v(0.0, 0.05, 1.0)),
        pp(v(0.0, -0.1, -1.6)),
        vv(-0.4, -2.4, 7.6),
        vv(-2.4, -3.6, 3.7),
        vv(-6.0, -1.6, 1.9),
        vv(-7.2, 3.0, 1.7),
        vv(-3.6, 7.0, 1.7),
        vv(2.2, 7.6, 2.6),
        vv(6.4, 5.6, 5.9),
        vv(8.2, 3.6, 9.2),
    ];
    let tail = tail_sweep(&tail_pts);
    let (end, d) = (tail.line[tail.line.len() - 1], tail.frames[tail.frames.len() - 1].0[0]);
    f.add(tail, 0.5);
    // fluke spreads across the radius, so it shows from the front
    let side = d.cross(v(end[0], end[1], 0.0).unit()).unit();
    for sg in [-1.0, 1.0] {
        let tips = [[6.0_f64, 3.4_f64], [24.0, 5.0], [43.0, 6.2], [62.0, 6.3]]
            .into_iter()
            .map(|[q, ln]| end + (d * q.to_radians().cos() + side * sg * q.to_radians().sin()).unit() * ln)
            .collect::<Vec<_>>();
        f.apply_ops(&fin_ops(cfg, end - d * 0.2, end - d * 1.0 + side * sg * 0.4, &tips, ft, 0.18));
    }
    // hip fins where skin meets scales, and a girdle of pearls
    for sx in [-1.0, 1.0] {
        let (r0, r1) = (pp(v(sx * 2.6, 0.3, 0.2)), pp(v(sx * 2.4, 0.3, -1.6)));
        f.apply_ops(&fin_ops(
            cfg,
            r0,
            r1,
            &[pp(v(sx * 4.4, 1.6, -0.3)), pp(v(sx * 4.7, 1.7, -2.0)), pp(v(sx * 3.8, 1.4, -3.6))],
            ft,
            0.18,
        ));
    }
    for i in 0..24 {
        let a = 2.0 * PI * i as f64 / 24.0;
        let dv = rp * v(a.cos(), a.sin(), 0.0);
        if let Some(q) = f.surface_point(pp(v(0.0, 0.05, 1.15 - 0.55 * (-a.sin()).max(0.0).powi(2))), dv, 4.5) {
            f.add(Sphere(q, 0.44), 0.06);
        }
    }
    // the great stream: out of the sea at the right, behind the back, breaking over the left palm
    let main = stream(
        cfg,
        &[
            vv(-7.4, -5.2, -0.6),
            vv(-9.6, -1.6, 4.8),
            vv(-8.4, 4.4, 10.8),
            vv(-2.8, 8.4, 16.8),
            vv(3.6, 8.0, 23.0),
            vv(7.4, 4.6, 29.2),
            vv(7.6, -0.2, 34.6),
            vv(5.4, -4.6, 36.4),
            vv(3.4, -7.0, 34.0),
        ],
        &[2.0, 2.0, 2.2, 2.5, 2.7, 2.7, 2.5, 2.2, 1.5],
        &[1.1, 0.95, 0.9, 0.9, 0.9, 0.9, 0.85, 0.7, 0.5],
        |u: f64| {
            V3([[0.0, 0.33, 0.6, 0.8], [0.0, 0.0, -0.2, -0.35], [1.0, 1.0, 0.8, 0.4]]
                .map(|q| interp(u, &[0.0, 0.6, 0.78, 1.0], &q)))
        },
        2.5,
        3.6,
    );
    let (line, frames, aim) = (main.line.clone(), main.frames.clone(), main.line[main.index(0.83)]);
    f.add(main, 0.5);
    for (j, u) in linspace(0.3, 0.95, 11).enumerate() {
        // foam hooks along the upper edge of the breaking part
        let i = (u * (line.len() as f64 - 1.0)) as usize;
        for sg in (if u < 0.62 { &[1.0][..] } else { &[1.0, -1.0][..] }).iter().copied() {
            let w = interp(u, &linspace(0.0, 1.0, 9).collect::<Vec<_>>(), &[2.0, 2.0, 2.2, 2.5, 2.7, 2.7, 2.5, 2.2, 1.5]);
            let (tt, ww) = (frames[i].0[0], frames[i].0[1] * sg);
            let a = line[i] + ww * (w - 0.5);
            let ln = 1.0 + 0.5 * (j % 2) as f64 + 0.4 * u;
            f.apply_ops(&tube_ops(
                &[a, a + ww * ln + tt * 0.4, a + ww * ln * 1.15 + tt * 1.3, a + ww * ln * 0.7 + tt * 1.8],
                0.72,
                cfg.r_feature(0.33),
                4,
                0.25,
                1.0,
            ));
        }
    }
    let (e, [tt, ww, _]) = (line[line.len() - 1], frames[frames.len() - 1].0);
    for (j, x) in [-1.3, -0.45, 0.45, 1.3].into_iter().enumerate() {
        // claws of the crest
        let a = e + ww * x - tt * 0.6;
        let ln = 1.9 + 0.7 * (j % 2) as f64;
        f.apply_ops(&tube_ops(
            &[a, a + tt * ln + ww * x * 0.3, a + tt * (ln + 0.7) + ww * x * 0.4 + v(0.3, 1.0, 0.1)],
            0.62,
            cfg.r_feature(0.33),
            4,
            0.25,
            1.0,
        ));
    }
    // the spout under the right palm: three twisted strands
    let (h_r, h_l) = (jt.hand[-1.0], jt.hand[1.0]);
    let foot = vv(-4.4, -7.4, 0.0);
    for j in 0..3 {
        let mut pts = Vec::new();
        for u in linspace(0.0, 1.0, 9) {
            let a = 2.0 * PI * (j as f64 / 3.0 + 1.1 * u);
            let r = 1.1 * (1.0 - u).powi(2) + 0.55 + 0.35 * u;
            pts.push(foot + (h_r + v(0.0, -0.3, -0.7) - foot) * u + v(r * a.cos(), r * a.sin(), 0.0));
        }
        f.apply_ops(&tube_ops(&pts, 0.95, 0.62, 9, 0.2, 1.0));
    }
    // hands: the right presses down on the spout, the left lifts the wave
    f.apply_ops(&pose::open_hand(cfg, h_r, v(-0.25, -1.0, 0.15).unit(), v(0.0, 0.0, -1.0), 1.0, 2.2));
    let up = v(0.15, -0.35, 1.0).unit();
    f.apply_ops(&pose::open_hand(cfg, h_l, up, v(-0.35, -1.0, 0.2), 1.0, 2.4));
    for (sx, h) in [(-1.0, h_r), (1.0, h_l)] {
        f.add(Cone(jt.wrist[sx], h, 0.58, 0.55), 0.25);
    }
    f.apply_ops(&tube_ops(
        &[
            h_l + up * 0.6 + v(-0.2, -0.35, 0.0),
            h_l + up * 2.2 + v(-0.7, -0.7, 0.0),
            h_l * 0.4 + aim * 0.6 + v(0.3, -0.3, 0.4),
            aim,
        ],
        0.55,
        0.8,
        10,
        0.3,
        1.0,
    ));
    // forearm fins and bracelets
    for sx in [-1.0, 1.0] {
        let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
        let dv = (wr - el).unit();
        let o = v(sx * 0.6, 0.8, -0.35);
        let o = (o - dv * o.dot(dv)).unit();
        let ll = (wr - el).len();
        let (r0, r1) = (el + o * 0.45 + dv * 0.2, el + dv * ll * 0.72 + o * 0.4);
        f.apply_ops(&fin_ops(
            cfg,
            r0,
            r1,
            &[
                r0 + (o - dv * 0.7).unit() * 2.7,
                el + dv * ll * 0.32 + (o - dv * 0.35).unit() * 2.5,
                r1 + (o - dv * 0.4).unit() * 1.3,
            ],
            ft,
            0.18,
        ));
        f.add(Ring(el + dv * ll * 0.9, dv.unit(), 0.68 * s, cfg.r_feature(0.32)), 0.06);
    }
    // breastplate: two scallop shells, a strap round the back, pearls at the neck
    for sx in [-1.0, 1.0] {
        let c0 = pc(v(sx * 1.4, 0.0, 0.35));
        let out = rc * v(sx * 0.28, -1.0, 0.0).unit();
        let q = f.surface_point(c0, out, 6.0).ok_or("no skin where q belongs")?;
        let ru = rc * v(-sx * 0.25, 0.0, 1.0);
        let ru = (ru - out * ru.dot(out)).unit();
        let rs = out.cross(ru);
        f.add(Ellipsoid(q - out * 0.25, v(1.42, 1.38, 0.75), M3([rs, ru, out])), 0.08);
        let hinge = q - ru * 1.2 + out * 0.05;
        for j in 0..7 {
            // ribs fan up from the hinge
            let a = (-63.0 + 21.0 * j as f64).to_radians();
            let mut pts = Vec::new();
            for t in linspace(0.25, 2.55 * (a * 0.55).cos(), 6) {
                let p = hinge + (rs * a.sin() + ru * a.cos()) * t;
                if let Some(z) = f.surface_point(p - out * 1.6, out, 3.6) {
                    pts.push(z);
                }
            }
            for (p0, p1) in pts.windows(2).map(|w| (w[0], w[1])) {
                f.add(Cone(p0, p1, cfg.pick(0.17, 0.24), cfg.pick(0.17, 0.24)), 0.05);
            }
        }
        f.add(Sphere(hinge + out * 0.35, 0.42), 0.12);
    }
    for i in 0..40 {
        // strap
        let a = 2.0 * PI * i as f64 / 40.0;
        let dv = rc * v(a.cos(), a.sin(), 0.0);
        let dn = rc * v((a + 0.157).cos(), (a + 0.157).sin(), 0.0);
        if a.sin() < -0.55 {
            continue;
        }
        let [p0, p1] = [dv, dn].map(|q| f.surface_point(pc(v(0.0, 0.1, -0.25)), q, 3.4));
        if let (Some(p0), Some(p1)) = (p0, p1) {
            if (p1 - p0).len() < 1.5 {
                f.add(Cone(p0, p1, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.06);
            }
        }
    }
    for i in 0..13 {
        let t = -1.0 + 2.0 * i as f64 / 12.0;
        if let Some(q) = f.surface_point(pc(v(t * 1.75, 0.0, 3.0 - 1.15 * (1.0 - t * t))), rc * v(0.0, -1.0, 0.1), 5.0) {
            f.add(Sphere(q, if i != 6 { 0.36 } else { 0.6 }), 0.05);
        }
    }
    // head
    let (hb, hd) = pose::head(cfg, &jt, false, false, 0.86, false);
    let ppp = |q: V3| jt.on_head(q);
    f.apply_ops(&hb);
    f.apply_each(&hd);
    for sx in [-1.0, 1.0] {
        // fin ears
        let (r0, r1) = (ppp(v(sx * 1.7, 0.0, 0.35)), ppp(v(sx * 1.6, 0.0, -0.75)));
        f.apply_ops(&fin_ops(
            cfg,
            r0,
            r1,
            &[ppp(v(sx * 3.3, 1.1, 1.9)), ppp(v(sx * 3.9, 1.3, 0.5)), ppp(v(sx * 3.0, 0.9, -1.0))],
            ft,
            0.18,
        ));
    }
    // hair: a cap of locks from the parting, long ends drifting to the figure's right with the current
    f.add(Ellipsoid(ppp(v(0.0, 0.55, 0.6)), v(2.1, 2.1, 2.05) * hs, rh), 0.15);
    let drift = v(-1.0, 0.45, 0.0);
    for i in 0..13 {
        let a = (-100.0 + 200.0 * i as f64 / 12.0).to_radians(); // round the back of the head
        let (dx, dy) = (a.sin(), a.cos());
        let back = 0.5 + 0.5 * dy;
        let ln = (3.2 + 4.2 * back) * rng.uniform(0.9, 1.1);
        let p0 = ppp(v(dx * 0.35, -0.75 + 0.5 * back, 2.72));
        let p1 = ppp(v(dx * 1.9, 0.5 + dy * 1.85, 1.6));
        let p2 = ppp(v(dx * 2.2, 0.5 + dy * 2.15, -0.3));
        let w = 0.35 + 0.65 * back;
        let p3 = p2 + rh * v(dx * 0.25, 0.5 * back, -0.42 * ln) + drift * 0.9 * w;
        let p4 = p3 + v(0.0, 0.3 * back, -0.3 * ln) + drift * (1.7 + 0.5 * (i % 3) as f64) * w;
        let p5 = p4 + v(0.0, 0.0, 0.1 * ln) + drift * 1.2 * w;
        f.apply_ops(&tube_ops(&[p0, p1, p2, p3, p4, p5], 0.5, cfg.r_feature(0.34), 12, 0.06, 0.6));
    }
    // coral circlet
    let cn = rh * v(0.0, -0.3, 1.0).unit();
    f.add(Ring(ppp(v(0.0, 0.25, 1.15)), cn.unit(), 2.12 * hs, cfg.r_feature(0.33)), 0.08);
    for (x, y, ln) in [(-1.5_f64, -1.3_f64, 1.5_f64), (-0.75, -1.8, 2.1), (0.0, -1.95, 2.8), (0.75, -1.8, 2.1), (1.5, -1.3, 1.5)]
    {
        let b = ppp(v(x, y, 1.75 - 0.12 * y.abs()));
        let m = b + rh * v(x * 0.25, -0.1, ln * 0.55);
        f.add(Cone(b, m, 0.42, cfg.r_feature(0.36)), 0.12);
        f.add(Cone(m, m + rh * v(x * 0.3 + 0.35, 0.0, ln * 0.45), cfg.r_feature(0.36), cfg.r_feature(0.3)), 0.08);
        f.add(Cone(m, m + rh * v(x * 0.3 - 0.4, 0.0, ln * 0.35), cfg.r_feature(0.36), cfg.r_feature(0.3)), 0.08);
    }
    // on the water: spray crown round the streams, a starfish, a scallop shell
    for (cx, cy, r, n) in [(-7.4, -4.8, 2.6, 7), (foot[0], foot[1], 2.2, 6)] {
        for i in 0..n {
            let a = 2.0 * PI * i as f64 / n as f64 + 0.3;
            let b = vv(cx + r * a.cos(), cy + r * a.sin(), 0.3);
            if b[0].hypot(b[1]) > r_top - 1.3 {
                continue;
            }
            f.add(Cone(b, b + v(0.7 * a.cos(), 0.7 * a.sin(), rng.uniform(1.2, 1.9)), 0.62, cfg.r_feature(0.32)), 0.3);
        }
    }
    let c = vv(5.2, -7.0, 0.85);
    f.add(Sphere(c, 0.75), 0.2);
    for j in 0..5 {
        let a = 0.4 + 2.0 * PI * j as f64 / 5.0;
        f.add(Cone(c, c + v(2.2 * a.cos(), 2.2 * a.sin(), -0.15), 0.68, cfg.r_feature(0.35)), 0.3);
    }
    let (hinge, nn) = (vv(8.6, -2.4, 0.5), v(0.3, -0.4, 0.9).unit());
    let uu = (v(0.2, 1.0, 0.4) - nn * v(0.2, 1.0, 0.4).dot(nn)).unit();
    let vvv = nn.cross(uu);
    f.add(Ellipsoid(hinge + uu * 1.3, v(1.55, 1.5, 0.75), M3([vvv, uu, nn])), 0.1);
    for j in 0..7 {
        let a = (-60.0 + 20.0 * j as f64).to_radians();
        let dv = uu * a.cos() + vvv * a.sin();
        f.add(Cone(hinge + nn * 0.35, hinge + dv * 1.3 + nn * 0.68, 0.24, 0.24), 0.08);
        f.add(Cone(hinge + dv * 1.3 + nn * 0.68, hinge + dv * 2.7 * (a * 0.4).cos() + nn * 0.15, 0.24, 0.3), 0.08);
    }
    if cfg.fdm {
        f.map(|_, d| d - 0.1);
    }
    f.floor(hh - 0.45);
    f.map(|p, d| {
        d.max(if p[2] < hh + 1.0 {
            (p[0].powi(2) + p[1].powi(2)).sqrt() - (r_top - 0.3)
        } else {
            (p[0].powi(2) + p[1].powi(2)).sqrt() - (r_b - 0.1)
        })
    });
    f.fill_voids();
    let head_top = ppp(v(0.0, 0.0, 2.65))[2] - hh;
    let m = bevel_base(diam, cfg)
        .union(&sea_field(cfg, hh, &[[-7.4, -4.8, 0.5, 2.6], [foot[0], foot[1], 0.4, 2.0], [-7.0, 2.5, 0.2, 3.0]])?)
        .union(&f.to_solid()?);
    figure(largest(m), &[("head_top", head_top)])
}
