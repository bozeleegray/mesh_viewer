//! Shadow (new monster), Medium, 25 mm base: an undead silhouette of living darkness peeling up off
//! a crypt floor, gaunt and stooped, reaching forward with long clawed hands to drain the strength of
//! the living. Printed solid, darkness is told as form: a featureless smoky body whose edges fray into
//! drifting wisps, and its own flat shadow still lying on the floor behind it, which it rises out of.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::fiend::ribbon;
use crate::kits::monster::imp::Cyl;
use crate::kits::{bones, gnoll};
use crate::noise::Noise3;
use crate::sdf::{Cone, Ellipsoid, Field, Op, Sphere, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

fn tube(ops: &mut Vec<Op>, pts: &[V3], r0: f64, r1: f64, k: f64) {
    let n = pts.len() - 1;
    for i in 0..n {
        ops.push(add(
            Cone(pts[i], pts[i + 1], r0 + (r1 - r0) * i as f64 / n as f64, r0 + (r1 - r0) * (i as f64 + 1.0) / n as f64),
            k,
        ));
    }
}

/// A flat, vertical-walled segment of the cast shadow from a to b (XY), half-width w.
fn flat(ops: &mut Vec<Op>, a: [f64; 2], b: [f64; 2], w: f64, zc: f64, hz: f64, k: f64) {
    let ll = (b[0] - a[0]).hypot(b[1] - a[1]);
    let yaw = (b[1] - a[1]).atan2(b[0] - a[0]).to_degrees();
    ops.push(add(
        Ellipsoid(v((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, zc), v(ll / 2.0 + w * 0.5, w, hz), rot(0.0, 0.0, yaw)),
        k,
    ));
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 16;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.1, 0.105));
    let zz = |z: f64| hh + z;
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    // gaunt hunched trunk, leaning forward, pinched in at a narrow waist
    // narrow waist chest hunched back long neck, thrust forward
    ops.push(add(Ellipsoid(v(0.0, 1.4, zz(12.8)), v(1.5, 1.3, 2.2), rot(20.0, 0.0, 0.0)), 0.0));
    ops.push(add(Ellipsoid(v(0.0, 0.0, zz(16.6)), v(2.8, 2.0, 2.8), rot(30.0, 0.0, 0.0)), 1.1));
    ops.push(add(Ellipsoid(v(0.0, 1.0, zz(18.2)), v(2.9, 1.9, 2.1), rot(35.0, 0.0, 0.0)), 1.1));
    ops.push(add(Cone(v(0.0, -0.8, zz(18.6)), v(0.0, -3.8, zz(20.8)), 1.3, 1.0), 0.8));
    for sx in [-1.0, 1.0] {
        ops.push(add(Sphere(v(sx * 3.1, -0.4, zz(18.6)), 1.1), 0.7)); // bony shoulders
        ops.push(add(Ellipsoid(v(sx * 1.6, -1.3, zz(15.0)), v(0.7, 0.6, 1.6), rot(25.0, 0.0, sx * 8.0)), 0.6)); // ribs
        // sharp shoulder blades jutting from the hunched back
        ops.push(add(Ellipsoid(v(sx * 1.55, 2.45, zz(17.9)), v(1.05, 0.42, 1.35), rot(40.0, 0.0, sx * -18.0)), 0.35));
    }
    // faceless head: a smooth skull-like ovoid, eye sockets and embers added after the noise
    let hc = v(0.0, -5.0, zz(21.6));
    let h_r = rot(-15.0, 0.0, 6.0);
    ops.push(add(Ellipsoid(hc, v(1.75, 2.1, 2.25), h_r), 0.6));
    ops.push(add(Ellipsoid(hc + h_r * v(0.0, -1.2, -1.3), v(1.2, 1.1, 1.1), h_r), 0.6)); // jaw mass
    // arms: too long, both reaching forward, the left higher
    let arms = [
        (-1.0, [v(-3.1, -0.4, zz(18.6)), v(-5.0, -2.8, zz(15.4)), v(-4.8, -6.2, zz(14.8))]),
        (1.0, [v(3.1, -0.4, zz(18.6)), v(5.0, -3.0, zz(17.6)), v(4.2, -6.4, zz(19.0))]),
    ];
    let mut claws = Vec::new();
    for (sx, jt) in arms {
        ops.extend(gnoll::lean_arm_ops(&jt, 0.66));
        let fa = (jt[2] - jt[1]).unit();
        let (hb, cl) = gnoll::raised_claw_hand(
            cfg,
            jt[2] + fa * 0.8,
            fa,
            v(-0.2 * sx, -0.2, -1.0),
            cfg.pick(1.15, 1.4),
            1.6,
            cfg.pick(1.3, 1.0),
        );
        det.extend(hb);
        claws.extend(cl);
    }
    // no legs: below the waist a twisting smoke column that thins and frays, at about mid-height,
    // into five tendrils pouring back along the floor into the cast shadow
    let ccol = |z: f64| v(0.0, 1.5 + 0.2 * (12.0 - z), zz(z));
    for z in linspace(11.6, 6.2, 10) {
        let t = (11.6 - z) / 5.4;
        ops.push(add(Ellipsoid(ccol(z), v(1.45 - 0.35 * t, 1.0 - 0.15 * t, 0.9), rot(0.0, 0.0, 25.0 + 95.0 * t)), 0.7));
    }
    let mut tendril_ends = Vec::new();
    for (j, [dx, dy, r0, r1, zs]) in [
        [-1.7, 4.2, 1.05, 0.75, 8.6],
        [0.3, 5.4, 1.1, 0.8, 9.2],
        [1.9, 4.1, 1.0, 0.75, 8.2],
        [-0.9, 2.8, 0.8, 0.6, 6.6],
        [1.0, 3.0, 0.8, 0.6, 7.0],
    ]
    .into_iter()
    .enumerate()
    {
        let mut pts = Vec::new();
        let a0 = 2.0 * PI * j as f64 / 5.0;
        let c0 = ccol(zs);
        for t in linspace(0.0, 1.0, 16) {
            let a = a0 + 2.0 * t;
            let rr = 0.8 * (1.0 - t) + 0.25;
            let z = c0[2] + (zz(0.6) - c0[2]) * (t * 1.3).min(1.0);
            pts.push(v(rr * a.cos() + dx * t * t, c0[1] + rr * a.sin() + (dy - c0[1] + 1.5) * t * t, z));
        }
        tube(&mut ops, &pts, r0, cfg.r_haft(r1 * cfg.pick(1.0, 1.15)), 0.35);
        tendril_ends.push(pts[pts.len() - 1]);
    }
    let mut f = Field::from_ops(&ops, h, 2.4);
    // smoke surface: soft fBm over the whole body
    let (n1, n2) = (Noise3::new(1.6, seed), Noise3::new(0.7, seed + 1));
    let amp = cfg.pick(0.2, 0.26);
    f.ripple(1.2, |p| amp * (n1.at(p) + 0.45 * n2.at(p)));
    f.apply_each(&det);
    f.apply_each(&claws);
    // spine ridge down the hunched back: a row of vertebra knobs set on the surface
    for z in linspace(19.4, 12.6, 16) {
        if let Some(sp) = f.surface_point(v(0.0, -0.5, zz(z)), v(0.0, 1.0, 0.15), 40.0) {
            f.add(Ellipsoid(sp - v(0.0, 0.14, 0.0), v(0.34, 0.36, 0.24), M3::ID), 0.3);
        }
    }
    // deep eye sockets with a larger ember set into the back wall of each
    for sx in [-1.0, 1.0] {
        let e = hc + h_r * v(sx * 0.75, -1.9, 0.35);
        f.sub(Ellipsoid(e, v(0.72, 0.78, 0.56), h_r * rot(0.0, sx * 18.0, 0.0)), 0.25);
        f.sub(Ellipsoid(e + h_r * v(0.0, 0.6, 0.0), v(0.5, 0.65, 0.42), h_r * rot(0.0, sx * 18.0, 0.0)), 0.15);
        f.add(Sphere(e + h_r * v(0.0, 0.95, 0.0), cfg.pick(0.31, 0.42)), 0.1);
    }
    // smoke ribbons spiralling down the column, flat on it, lifting free at their lower ends
    for j in 0..2 {
        let a0 = PI * j as f64;
        let mut pts = Vec::new();
        for t in linspace(0.0, 1.0, 40) {
            let z = 13.4 - 7.6 * t;
            let a = a0 + 3.4 * t;
            let c = ccol(z);
            let rr = (1.45 - 0.35 * ((11.6 - z) / 5.4).max(0.0).min(1.0)) * 0.85 + 0.15 + 0.9 * t.powi(3);
            pts.push(c + v(rr * a.cos(), rr * a.sin() * 0.8, 0.0));
        }
        let th = cfg.pick(0.32, 0.74);
        for (q0, q1) in pts.windows(2).map(|w| (w[0], w[1])) {
            let tg = (q1 - q0).unit();
            let mid = (q0 + q1) / 2.0;
            let mut rad = mid - ccol(mid[2] - hh);
            rad[2] = 0.0;
            let nr = rad.unit();
            let wd = tg.cross(nr).unit();
            f.add(Ellipsoid(mid, v(cfg.pick(0.62, 0.7), th, (q1 - q0).len() * 0.6 + th), M3([wd, nr, tg])), 0.15);
        }
    }
    // wisps: a few flat ribbons peeling off the trailing edges and rolling up as they drift back
    for (sx, [ss, ee, _]) in arms {
        ribbon(
            cfg,
            &mut f,
            ss + v(sx * 0.5, 1.2, -0.4),
            v(sx * 0.55, 1.0, 0.05),
            v(0.0, 0.0, 1.0),
            4.8,
            -1.0,
            1.2,
            26,
            0.4,
            sx * 0.9,
        );
        ribbon(
            cfg,
            &mut f,
            ee + v(sx * 0.2, 0.6, -0.5),
            v(sx * 0.3, 1.0, -0.05),
            v(0.0, 0.0, 1.0),
            4.0,
            -1.0,
            1.0,
            26,
            0.4,
            -sx * 0.7,
        );
    }
    ribbon(cfg, &mut f, v(0.0, 2.5, zz(14.6)), v(0.25, 1.0, 0.0), v(0.0, 0.0, 1.0), 5.0, -1.0, 1.25, 26, 0.38, 0.8);
    f.floor(hh - 0.6);
    let top = f.surface_point(hc, v(0.0, 0.0, 1.0), 40.0);
    let head_top = top.map(|top| top[2] - hh).ok_or("no surface at the head")?;
    let m_body = f.to_solid()?;
    // the cast shadow: a flat, sharp-edged plate in the outline of the creature lying behind it
    // on a smoothed patch of floor (stone joints filled), feet at the tendrils, arms reaching back
    let tt = hh + 0.1;
    let mut sops = Vec::new();
    flat(&mut sops, [0.0, 4.0], [0.0, 6.4], 1.25, hh, 3.0, 0.3); // legless lower body
    sops.push(add(Ellipsoid(v(0.0, 7.0, hh), v(2.2, 1.25, 3.0), M3::ID), 0.5)); // chest and shoulders
    flat(&mut sops, [0.0, 7.9], [0.0, 8.5], 0.55, hh, 3.0, 0.3); // neck
    sops.push(add(Ellipsoid(v(0.2, 9.4, hh), v(1.2, 1.35, 3.0), rot(0.0, 0.0, 8.0)), 0.35)); // head
    for (sx, [el, wr]) in [(-1.0, [[-3.2, 7.9], [-4.0, 8.6]]), (1.0, [[3.4, 8.1], [3.9, 9.0]])] {
        let sh = [sx * 1.7, 7.4];
        flat(&mut sops, sh, el, 0.55, hh, 3.0, 0.3); // upper arm
        flat(&mut sops, el, wr, 0.45, hh, 3.0, 0.3); // forearm
        let (wr, fwd) = (v(wr[0], wr[1], 0.0), v(wr[0] - el[0], wr[1] - el[1], 0.0).unit());
        sops.push(add(Ellipsoid(v(wr[0] + fwd[0] * 0.4, wr[1] + fwd[1] * 0.4, hh), v(0.65, 0.6, 3.0), M3::ID), 0.25));
        for kf in 0..4 {
            // long splayed claw fingers
            let a = fwd[1].atan2(fwd[0]) + ((-1.5 + kf as f64) * 22.0).to_radians();
            let q0 = wr + fwd * 0.6;
            let q1 = q0 + v(a.cos(), a.sin(), 0.0) * 1.1;
            flat(&mut sops, [q0[0], q0[1]], [q1[0], q1[1]], cfg.pick(0.3, 0.5), hh, 3.0, 0.12);
        }
    }
    sops.push(add(Ellipsoid(v(-2.6, 5.2, hh), v(1.2, 0.9, 3.0), M3::ID), 0.6)); // a pooled lobe the bone hand reaches out of
    for e in tendril_ends.iter().copied() {
        sops.push(add(Ellipsoid(v(e[0], e[1], hh), v(1.1, 1.1, 3.0), M3::ID), 0.5));
    }
    let mut sf = Field::from_ops(&sops, cfg.vox(0.08), 0.8);
    sf.map(|p, d| d.max(p[0].hypot(p[1]) - (r_top - 0.4))); // keep it off the bevel
    sf.map(|p, d| d.max(p[2] - (hh + cfg.pick(0.95, 1.1)))); // flat top, sheer edges
    sf.floor(hh - 0.6);
    let m_shadow = sf.to_solid()?;
    let mut gops = Vec::new();
    // guttered candle stub with a wax drip, just snuffed: a smoke trail bending from the wick toward the shadow
    let cc = v(-7.4, -5.2, tt);
    gops.push(add(Cyl::new(cc + v(0.0, 0.0, 1.3), v(0.0, 0.0, 1.0), 0.85, 1.3, 0.1), 0.0));
    gops.push(add(Ellipsoid(cc + v(0.0, 0.0, 0.15), v(1.7, 1.5, cfg.pick(0.3, 0.55)), M3::ID), 0.3)); // wax pool
    gops.push(add(Cone(cc + v(0.75, -0.2, 2.4), cc + v(1.0, -0.3, 0.8), 0.35, 0.45), 0.2)); // drip
    gops.push(add(Cone(cc + v(0.0, 0.0, 2.5), cc + v(0.1, 0.0, 3.0), cfg.r_haft(0.25), cfg.r_haft(0.22)), 0.05)); // charred wick
    // fallen holy symbol: a sun disc with rays on a short chain stub
    let hs = v(6.8, -6.0, tt + 0.25);
    gops.push(add(Cyl::new(hs, v(0.0, 0.0, 1.0), 1.1, cfg.pick(0.25, 0.5), 0.06), 0.0));
    for a in linspace(0.0, 2.0 * PI, 9).take(8) {
        gops.push(add(
            Cone(
                hs + v(a.cos(), a.sin(), 0.0) * 1.0,
                hs + v(a.cos(), a.sin(), 0.0) * 1.8,
                cfg.pick(0.3, 0.5),
                cfg.pick(0.2, 0.4),
            ),
            0.05,
        ));
    }
    for i in 0..3 {
        let q = hs + v(-2.2 - 0.8 * i as f64, 0.6 + 0.4 * i as f64, 0.0);
        gops.push(add(
            Ellipsoid(q, v(0.45, cfg.pick(0.3, 0.5), cfg.pick(0.22, 0.5)), rot(0.0, 0.0, 20.0 + 40.0 * i as f64)),
            0.02,
        ));
    }
    gops.extend(bones::bone(cfg, v(7.6, 5.6, tt + 0.35), v(9.4, 2.4, tt + 0.35), 0.45, 0.75));
    for V3([x, y, r]) in [v(-8.8, 3.0, 0.55), v(-6.2, 8.6, 0.45), v(3.6, -9.6, 0.5)] {
        gops.push(add(
            Ellipsoid(
                v(x, y, tt),
                v(r, (r * 0.6).max(cfg.pick(0.0, 0.5)), (r * 0.5).max(cfg.pick(0.0, 0.5))),
                rot(0.0, 0.0, x * 17.0),
            ),
            0.1,
        ));
    }
    // a skeletal hand reaching up out of the shadow pool: wrist bones, knuckles, four hooked finger bones
    let rb = cfg.pick(0.3, 0.62);
    let hb = v(-2.7, 5.2, hh + 0.9);
    let wrist = hb + v(0.1, 0.2, 1.0);
    gops.push(add(Cone(hb, wrist, rb * 1.4, rb * 1.2), 0.1)); // radius and ulna
    gops.push(add(Ellipsoid(wrist + v(0.0, -0.1, 0.35), v(0.75, 0.38, 0.45), rot(-20.0, 0.0, 0.0)), 0.15)); // carpals
    for kf in 0..4 {
        let x0 = -0.55 + 0.37 * kf as f64;
        let k0 = wrist + v(x0, -0.2, 0.7);
        gops.push(add(Cone(wrist + v(x0 * 0.5, 0.0, 0.3), k0, rb, rb), 0.06)); // metacarpal
        gops.push(add(Sphere(k0, rb * 1.25), 0.05)); // knuckle
        let k1 = k0 + v(x0 * 0.25, -0.35, 0.75 - 0.08 * (kf as f64 - 1.5).abs());
        let k2 = k1 + v(x0 * 0.1, -0.55, 0.35);
        gops.push(add(Cone(k0, k1, rb, rb * 0.95), 0.04));
        gops.push(add(Sphere(k1, rb * 1.12), 0.04));
        gops.push(add(Cone(k1, k2, rb * 0.95, rb * 0.9), 0.04));
    }
    gops.push(add(Cone(wrist + v(-0.65, -0.1, 0.25), wrist + v(-1.15, -0.5, 0.85), rb, rb * 0.9), 0.06)); // thumb
    let mut gf = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    gf.floor(hh - 0.6);
    // the snuffed candle's smoke, a thin ribbon rising from the wick and bending toward the shadow
    let wt = cc + v(0.1, 0.0, 2.95);
    let mut sm = Field::new(wt + v(-1.5, -1.5, -0.5), wt + v(5.0, 5.0, 5.5), cfg.vox(0.08));
    ribbon(cfg, &mut sm, wt, v(0.1, 0.05, 1.0), v(1.0, 0.8, 0.0), 5.2, 1.0, 0.6, 26, 0.33, 1.6);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&m_shadow).union(&gf.to_solid()?).union(&sm.to_solid()?).union(&m_body), &[("head_top", head_top)])
}
