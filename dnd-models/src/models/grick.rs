//! Grick, Medium, 25 mm base: a stone-skinned cave worm rearing out of its coil over the gear of its last victim, four
//! thorned tentacles spread like a grasping claw round a gaping, hooked beak.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, V3};
use crate::kits::bones::bone;
use crate::kits::common::{crust, gradient};
use crate::kits::grick::{Worm, helm_ops, sword_ops};
use crate::kits::parts::stalagmite;
use crate::kits::place::Local;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Field, Op, Ring, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 25.0;
const SEED: u64 = 2711;

const PATH: [(f64, f64, f64, f64); 13] = [
    (-3.6, -6.3, 0.45, 0.55),
    (-6.3, -4.0, 0.8, 0.95),
    (-7.3, 0.4, 1.05, 1.3),
    (-5.2, 5.2, 1.3, 1.6),
    (0.0, 7.4, 1.5, 1.85),
    (5.2, 5.6, 1.65, 2.0),
    (7.2, 1.0, 1.75, 2.1),
    (5.2, -3.1, 2.0, 2.15),
    (1.8, -2.9, 4.1, 2.15),
    (0.3, 0.2, 7.6, 2.05),
    (0.0, 1.9, 11.2, 1.95),
    (0.0, 0.6, 14.6, 1.9),
    (0.0, -2.2, 15.9, 1.95),
];

/// Dense centreline, radii, dorsal vectors and tangents.
fn worm_line(h: f64) -> (Vec<V3>, Vec<f64>, Vec<V3>, Vec<V3>) {
    let q = spline(&PATH.map(|p| v(p.0, p.1, p.2)), 160).into_iter().map(|p| p + v(0.0, 0.0, h)).collect::<Vec<_>>();
    let r = spline(&PATH.map(|p| v(p.3, 0.0, 0.0)), 160).into_iter().map(|p| p[0]).collect();
    let t = gradient(&q).into_iter().map(V3::unit).collect::<Vec<_>>();
    let dorsal = q.iter().zip(&t).map(|(q, &t)| {
        let up = ((q[2] - h - 2.2) / 3.5).clamp(0.0, 1.0); // on the floor the back is up, on the neck it is behind
        let hint = v(0.0, 0.8 * up, 1.0 - up + 0.6 * up);
        (hint - t * hint.dot(t)).unit()
    });
    let dorsal = dorsal.collect();
    (q, r, dorsal, t)
}

/// Flattened stony plates sunk in the skin: a double row on the back, one per annulus, and smaller flank ones.
fn plate_ops(worm: &Worm, t: &[V3], seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let rock = Arc::new(crust(seed, 0.14, 0.05, 0.6));
    let mut ops = Vec::new();
    for m in 4..(worm.phase[worm.phase.len() - 1] as usize - 1) {
        let i = worm.phase.partition_point(|&p| p < m as f64 + 0.5);
        let (r, d, tt) = (worm.r[i], worm.dorsal[i], t[i]);
        let s = tt.cross(d);
        let rows: &[(f64, f64)] =
            if m % 2 != 0 { &[(-21.0, 0.36), (21.0, 0.36), (-62.0, 0.22), (62.0, 0.22)] } else { &[(-21.0, 0.36), (21.0, 0.36)] };
        for &(a, q) in rows {
            let rock = rock.clone();
            let a = (a + rng.uniform(-4.0, 4.0)).to_radians();
            let n = d * a.cos() + s * a.sin();
            let w = (q * r * rng.uniform(0.85, 1.12)).max(0.3);
            let rr = M3([n.cross(tt), tt, n]);
            let c = worm.q[i] + n * (r - 0.02) + tt * rng.uniform(-0.1, 0.1);
            ops.push(add(Displace(Ellipsoid(c, v(w * 0.85, w * 1.0, 0.24 + 0.4 * w), rr), move |p| rock(p), 0.12), 0.05));
        }
    }
    ops
}

/// One tentacle in the head frame L (x side, y forward, z up); a: its angle round the mouth (deg).
fn tentacle_ops(cfg: &Cfg, l: &Local, a: f64, seed: u64, k_reach: f64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let a = a.to_radians();
    let (out, tan) = (v(a.cos(), 0.0, a.sin()), v(-a.sin(), 0.0, a.cos()));
    let at = |q: V3| l.p(q[0], q[1], q[2]);
    let fw = v(0.0, 1.0, 0.0);
    let tw = rng.uniform(-0.7, 0.7);
    let c = [v(1.3, 0.7, 0.0), v(3.1, 0.9, 0.0), v(5.1, 1.7, 0.4), v(6.5, 3.4, 0.9), v(6.5, 5.3, 1.2), v(5.2, 6.5, 1.0), v(3.9, 6.1, 0.6)];
    let q = c.map(|c| at(out * (c[0] * k_reach) + fw * c[1] + tan * (tw * c[2])));
    let q = spline(&q, 80);
    let u: Vec<f64> = linspace(0.0, 1.0, q.len()).collect();
    let r: Vec<f64> = u
        .iter()
        .map(|u| 0.95 * (1.0 - u).powf(0.9) + 0.32 * u + 0.12 * (-((u - 0.34) / 0.12).powi(2)).exp())
        .map(|r| r.max(cfg.r_feature(0.34)))
        .collect();
    let t: Vec<V3> = gradient(&q).into_iter().map(V3::unit).collect();
    let side = l.r * tan;
    let grasp = side.cross(t[q.len() / 3]).dot(l.r * (fw * 0.8 - out)).signum();
    let inner: Vec<V3> = t.iter().map(|t| side.cross(*t) * grasp).collect();
    let dorsal: Vec<V3> = inner.iter().map(|n| -*n).collect();
    let spacing: Vec<f64> = r.iter().map(|r| 0.3 + 0.35 * r).collect();
    let mut ops = vec![add(Worm::new(&q, &r, &dorsal, &spacing, seed, 0.9), 0.4)]; // wrinkled, smooth on the grasping face
    for i in (100..(q.len() - 60)).step_by(if cfg.fdm { 75 } else { 52 }) {
        // thorns, hooked back towards the mouth
        let (n, tt) = (inner[i], t[i]);
        let ln = 1.45 * (1.0 - 0.35 * u[i]);
        let p = q[i] + n * r[i] * 0.55;
        ops.push(add(
            Tube::new(
                &[p, p + n * (0.4 + ln * 0.45), p + n * (0.35 + ln * 0.95) - tt * ln * 0.55],
                &[cfg.r_feature(0.5), cfg.r_feature(0.34), cfg.r_feature(0.2)],
                false,
            ),
            0.06,
        ));
    }
    let qq = cfg.pick(1.0, 0.75); // stubbier spines, not long pegs, at the FDM minimum
    for i in [150, 235, 320] {
        // spines on the back
        let (n, tt) = (-inner[i], t[i]);
        let p = q[i] + n * r[i] * 0.55;
        ops.push(add(
            Tube::new(
                &[p, p + (n * 0.8 - tt * 0.15) * qq, p + (n * 1.35 - tt * 0.75) * qq],
                &[cfg.r_feature(0.55), cfg.r_feature(0.4), cfg.r_feature(0.2)],
                false,
            ),
            0.08,
        ));
    }
    let (n, tt) = (-inner[inner.len() - 1], t[t.len() - 1]); // barb behind the hook tip
    ops.push(add(Cone(q[q.len() - 25], q[q.len() - 25] + n * 1.0 - tt * 0.7, cfg.r_feature(0.36), cfg.r_feature(0.2)), 0.08));
    ops
}

/// Head in the frame L: local +Y forward, +Z up, origin at the skull centre.
fn head_ops(cfg: &Cfg, l: &Local, seed: u64) -> Vec<Op> {
    let fdm = cfg.fdm;
    let rock = Arc::new(crust(seed, 0.12, 0.07, 0.8));
    let stone = |k: f64| {
        let rock = rock.clone();
        move |p| k * rock(p)
    };
    let lipn = Noise3::new(0.9, seed + 3);
    let e = |q: V3, e: V3, r: Option<M3>| l.ell_r(q.0, e.0, r.unwrap_or(M3::ID));
    let fwd = l.r.0[1];
    let mut ops = vec![
        add(Displace(Ring(l.p(0.0, -1.75, 0.0), fwd.unit(), 2.02, 0.62), move |p: V3| 0.16 * lipn.at(p), 0.17), 0.3),
        add(Displace(e(v(0.0, -0.1, 0.0), v(2.4, 2.5, 2.25), None), stone(0.6), 0.12), 0.25),
    ];
    // lapped stony plates over the crown, front plate on top
    for (y, z, w, ll, tilt) in [(-1.0, 2.1, 1.35, 1.0, 12.0), (0.15, 2.15, 1.5, 1.0, 4.0), (1.2, 1.88, 1.25, 0.95, -14.0)] {
        ops.push(add(Displace(e(v(0.0, y, z), v(w, ll, 0.55), Some(rot(tilt, 0.0, 0.0))), stone(1.0), 0.12), 0.05));
        for sx in [-1.0, 1.0] {
            ops.push(add(
                Displace(e(v(sx * 1.55, y - 0.1, z - 0.75), v(0.75, ll * 0.85, 0.5), Some(rot(tilt, sx * 48.0, 0.0))), stone(1.0), 0.12),
                0.05,
            ));
        }
    }
    if !fdm {
        for sx in [-0.45, 0.45] {
            // scute grooves
            ops.push(sub(Tube::new(&[l.p(sx, -1.5, 2.62), l.p(sx * 1.2, 0.2, 2.68), l.p(sx, 1.7, 2.18)], &[0.13; 3], false), 0.05));
        }
    }
    ops
}

/// Lips, throat and beak; after the tentacles, so their roots do not fill the mouth.
fn mouth_ops(cfg: &Cfg, l: &Local, seed: u64) -> Vec<Op> {
    let fdm = cfg.fdm;
    let lipn = Noise3::new(0.6, seed + 5);
    let at = |q: V3| l.p(q[0], q[1], q[2]);
    let fwd = l.r.0[1];
    let mut ops = vec![
        add(Displace(Ring(l.p(0.0, 2.0, 0.0), fwd.unit(), 1.62, 0.52), move |p: V3| 0.12 * lipn.at(p), 0.13), 0.15),
        sub(l.ell([0.0, 2.3, 0.0], [1.35, 1.5, 1.35]), 0.08),
    ];
    if !fdm {
        // creases across the lips
        for j in 0..14 {
            let a = 2.0 * PI * (j as f64 + 0.5) / 14.0;
            let e = v(a.cos(), 0.0, a.sin());
            ops.push(sub(Cone(at(e * 1.3 + v(0.0, 2.6, 0.0)), at(e * 2.1 + v(0.0, 2.35, 0.0)), 0.1, 0.1), 0.06));
        }
    }
    let up_ = [v(0.0, 0.6, 0.62), v(0.0, 2.2, 0.86), v(0.0, 3.4, 0.66), v(0.0, 4.1, 0.0), v(0.0, 4.15, -0.5)];
    let lo = [v(0.0, 0.6, -0.66), v(0.0, 2.0, -0.98), v(0.0, 2.9, -0.95), v(0.0, 3.45, -0.6)];
    ops.push(add(Tube::new(&up_.map(at), &[0.7, 0.68, 0.52, cfg.r_feature(0.34), cfg.r_feature(0.2)], true), 0.05));
    for sx in [-1.0, 1.0] {
        // cutting edges: the beak is broad at the root and closes to the hook
        ops.push(add(
            Tube::new(&[l.p(sx * 0.75, 0.6, 0.45), l.p(sx * 0.62, 2.3, 0.45), l.p(sx * 0.2, 3.75, 0.2)], &[cfg.r_feature(0.34); 3], false),
            0.1,
        ));
        ops.push(add(
            Tube::new(&[l.p(sx * 0.7, 0.6, -0.75), l.p(sx * 0.5, 2.1, -0.72), l.p(sx * 0.1, 3.2, -0.6)], &[cfg.r_feature(0.3); 3], false),
            0.1,
        ));
    }
    ops.push(add(Tube::new(&lo.map(at), &[0.62, 0.6, 0.48, cfg.r_feature(0.28)], true), 0.05));
    ops.push(add(Tube::new(&[l.p(0.0, 1.5, 1.3), l.p(0.0, 2.9, 1.2), l.p(0.0, 3.95, 0.4)], &[cfg.r_feature(0.26); 3], false), 0.12)); // keel
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let d = DIAM;
    let (_, h, r_top) = base_dims(d);
    let mut f = Field::new(v(-r_top - 0.2, -r_top - 0.2, h - 0.7), v(r_top + 0.2, r_top + 0.2, h + 24.0), cfg.vox(0.08));
    let rock = Arc::new(crust(SEED, 0.2, 0.06, 1.0));
    let mut rng = Rng::new(SEED);
    // cave floor and the last victim's gear
    let mut ops =
        vec![add(stalagmite(-2.6, 2.4, h, 7.2, 0.62, SEED), 0.0), add(stalagmite(-7.1, 6.5, h, 3.4, cfg.pick(0.42, 0.55), SEED + 2), 0.0)];
    for _ in 0..16 {
        let (a, dd, q) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(8.6, 10.6), rng.uniform(0.35, 0.7));
        ops.push(add(
            Displace(
                Ellipsoid(v(dd * a.cos(), dd * a.sin(), h + 0.15), v(q * 1.25, q, q * 0.8), M3::ID),
                {
                    let rock = rock.clone();
                    move |p| rock(p)
                },
                0.1,
            ),
            0.12,
        ));
    }
    ops.extend(sword_ops(cfg, v(0.6, -9.6, h + 0.55), v(9.3, -5.0, h + 0.5)));
    ops.extend(helm_ops(cfg, v(-3.4, -8.6, h + 1.3), -25.0, -38.0, 14.0));
    ops.extend(bone(cfg, v(-9.2, -4.3, h + 0.4), v(-6.9, -7.2, h + 0.4), 0.42, 0.75));
    ops.extend(bone(cfg, v(2.4, 9.8, h + 0.4), v(6.4, 7.9, h + 0.4), 0.42, 0.75));
    f.apply_ops(&ops);
    // the worm
    let (qq, rr, dor, t) = worm_line(h);
    let spacing: Vec<f64> = rr.iter().map(|r| 0.32 + 0.42 * r).collect();
    let worm = Worm::new(&qq, &rr, &dor, &spacing, SEED, 1.0);
    let plates = plate_ops(&worm, &t, SEED + 7);
    f.add(worm, 0.0);
    f.apply_ops(&plates);
    let fw = v(0.05, -1.0, -0.1).unit();
    let s = fw.cross(v(0.0, 0.0, 1.0)).unit();
    let l = Local::new(qq[qq.len() - 1] + fw * 1.0, M3([s, fw, s.cross(fw)]), 1.0);
    let mut ops = head_ops(cfg, &l, SEED + 11);
    for (j, (a, k)) in [(38.0, 1.0), (142.0, 1.04), (218.0, 0.96), (322.0, 1.0)].into_iter().enumerate() {
        ops.extend(tentacle_ops(cfg, &l, a, SEED + 20 + j as u64, k));
    }
    ops.extend(mouth_ops(cfg, &l, SEED + 11));
    f.apply_ops(&ops);
    let head_top = l.p(0.0, 0.0, 2.5)[2] - h;
    f.map(|p, d| {
        let d = d.max(h - 0.6 - p[2]);
        if p[2] < h + 3.0 { d.max(p[0].hypot(p[1]) - (r_top - 0.25)) } else { d }
    });
    let mut m = f.to_solid()?;
    if !cfg.draft {
        m = m.simplify(0.008); // merges the flat faces, under 0.01 mm off
    }
    let m = textured_base(d, Style::Rocky, SEED, cfg)?.union(&m);
    Ok(Built { info: vec![("head_top", head_top)], ..m.into() })
}
