//! Parts that the elephants share (`mammoth.rs`, `elephant.rs`): eye, tusk and trunk in the frame of the head, pillar leg.
use crate::geom::{M3, UP, V3, frame, interp, linspace, v};
use crate::kits::common;
use crate::sdf::{Cone, Ellipsoid, Local, Op, Prim, Tube, add, sub};
use crate::Cfg;
use std::f64::consts::PI;

/// Eyeball at e with a pupil and two lids, on side sg of the head.
pub fn eye(ll: &Local, sg: f64, e: V3) -> Vec<Op> {
    let mut dd = Vec::new();
    // out of the head, along the eye
    let (o, tg) = (v(sg * 0.75, -0.66, 0.0).unit(), v(sg * 0.66, 0.75, 0.0).unit());
    dd.push(add(ll.sphere(e, 1.0), 0.5));
    dd.push(add(ll.sphere(e + o * 0.42, 0.92), 0.0));
    dd.push(sub(ll.sphere(e + o * 1.4, 0.3), 0.04));
    for [zz, rr] in [[0.72, 0.3], [-0.72, 0.25]] {
        // upper and lower lid
        let qq = linspace(-1.5, 1.5, 11)
            .map(|b| ll.p(e + tg * 1.05 * b.sin() + o * (0.12 + 0.72 * b.cos()) + v(0.0, 0.0, zz * b.cos())))
            .collect::<Vec<_>>();
        dd.push(add(Tube::new(&qq, &vec![rr; qq.len()], false), 0.06));
    }
    dd
}

/// Tusk along the line ww, 1.22 mm in radius at the root, with growth rings.
pub fn tusk(cfg: &Cfg, ll: &Local, ww: &[V3]) -> Vec<Op> {
    let mut dd = Vec::new();
    let ridge = |t: f64| if t < 0.75 { 0.045 * (t * 95.0).sin() } else { 0.0 };
    let r = linspace(0.0, 1.0, ww.len()).map(|t| 1.22 * (1.0 - t.powf(2.2)) + cfg.pick(0.36, 0.54) * t.powf(2.2) + ridge(t));
    let r = r.collect::<Vec<_>>();
    for q in common::tube_chunks(&ww.iter().copied().map(|p| ll.p(p)).collect::<Vec<_>>(), &r, 12, true) {
        dd.push(add(q, 0.06));
    }
    dd
}

/// Trunk along the line tt with wrinkles all round, nostrils and a two-fingered tip. radii: (share of the points, radius).
pub fn trunk(cfg: &Cfg, ll: &Local, tt: &[V3], radii: (&[f64], &[f64])) -> Vec<Op> {
    let mut dd = Vec::new();
    let r = linspace(0.0, 1.0, tt.len()).zip(common::arclen(tt)).map(|(t, s)| {
        let r = interp(t, radii.0, radii.1);
        r + 0.05 - 0.24 * (s * 2.0 * PI / cfg.pick(1.15, 1.5)).sin().clamp(0.0, 1.0).powi(4) * ((t - 0.12) / 0.1).clamp(0.0, 1.0)
    });
    let r = r.collect::<Vec<_>>();
    let pp = tt.iter().copied().map(|p| ll.p(p)).collect::<Vec<_>>();
    for q in common::tube_chunks(&pp, &r, 20, true) {
        dd.push(add(q, 0.12));
    }
    // nostrils and the two fingers of the tip
    let (e, d) = (pp[pp.len() - 1], (pp[pp.len() - 1] - pp[pp.len() - 6]).unit());
    let (u, vv, w) = frame(d, UP);
    let up = if vv[2] > 0.0 { vv } else { -vv };
    dd.push(add(Cone(e + up * 0.6, e + up * 0.85 + d * 1.6, 0.62, cfg.pick(0.42, 0.55)), 0.25));
    dd.push(add(Cone(e - up * 0.6, e - up * 0.7 + d * 1.2, 0.6, cfg.pick(0.42, 0.55)), 0.25));
    for sg in [-1.0, 1.0] {
        dd.push(sub(Ellipsoid(e + d * 1.15 + u * sg * 0.4, v(0.27, 0.36, 0.75), M3([u, vv, w])), 0.05));
    }
    dd
}

/// Pillar leg through joints J with radii r; the last joint is the ankle over a broad nailed foot.
pub fn leg(jt: &[V3], r: &[f64], belly: impl Prim + 'static, yaw: f64) -> (Vec<Op>, Vec<Op>) {
    let mut mm = vec![add(belly, 1.6)];
    mm.extend((0..jt.len() - 1).map(|i| add(Cone(jt[i], jt[i + 1], r[i], r[i + 1]), 0.9)));
    let (f, q) = (jt[jt.len() - 1], r[r.len() - 1]);
    mm.push(add(Ellipsoid(f + v(0.0, 0.0, -0.55), v(q * 1.22, q * 1.25, 1.35), M3::ID), 0.6));
    let mut nn = Vec::new();
    for t in [-64.0, -32.0, 0.0, 32.0, 64.0] {
        let a = (t + yaw).to_radians();
        let d = v(a.sin(), -a.cos(), 0.0);
        let (u, side, w) = frame(d, UP);
        nn.push(add(Ellipsoid(f + d * q * 1.12 + v(0.0, 0.0, -0.85), v(0.62, 0.55, 0.78), M3([u, side, w])), 0.1));
    }
    (mm, nn)
}
