//! Hippogriff, Large, 50 mm base: an eagle-fronted, horse-bodied beast rearing up on a windy hilltop, great feathered
//! wings raised half open, the left foreleg lifted with its talons spread, the hooked beak open in a scream. Behind
//! the feathered shoulders it is a horse: a deep barrel, rounded hindquarters, hind legs ending in hooves and a long,
//! flowing horse tail.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::bones::bezier_tube;
use crate::kits::parts::Band;
use crate::kits::quadruped::{foreleg, front_of, hindleg, hoof, lion_stance, seg_ell};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Sphere, add, sub};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 50.0;
const SEED: u64 = 1557;

const SCALE: f64 = 1.9;

/// Eagle head in its frame (local -Y forward). Returns ops.
fn eagle_head_ops(cfg: &Cfg, c: V3, r: M3) -> Vec<Op> {
    let p = |q: V3| c + r * q;
    let e = |q: V3, rr: V3| Ellipsoid(p(q), rr, r);
    let mut ops = vec![
        add(e(v(0.0, 0.2, 0.35), v(1.35, 1.75, 1.35)), 0.0),
        add(e(v(0.0, -0.85, 0.0), v(1.1, 1.15, 1.0)), 0.5),
        add(e(v(0.0, -1.95, 0.0), v(0.62, 1.05, 0.62)), 0.35),
        add(Cone(p(v(0.0, -2.4, 0.0)), p(v(0.0, -3.0, -0.15)), 0.5, 0.42), 0.25),
        add(Cone(p(v(0.0, -3.0, -0.15)), p(v(0.0, -3.3, -0.8)), 0.42, cfg.r_feature(0.16)), 0.15),
        add(Cone(p(v(0.0, -1.55, -0.6)), p(v(0.0, -2.55, -0.95)), 0.48, 0.24), 0.2),
        sub(Cone(p(v(0.0, -1.6, -0.42)), p(v(0.0, -2.8, -0.55)), 0.2, 0.12), 0.08),
        add(e(v(0.0, -1.6, 0.42), v(0.62, 0.32, 0.3)), 0.15),
    ]; // cere
    for sx in [-1.0, 1.0] {
        ops.push(sub(Sphere(p(v(sx * 0.4, -2.05, 0.28)), cfg.r_feature(0.11)), 0.02)); // nostril
        ops.push(add(Sphere(p(v(sx * 0.78, -1.05, 0.42)), 0.3), 0.05)); // eye
        ops.push(add(e(v(sx * 0.72, -1.1, 0.8), v(0.48, 0.6, 0.2)), 0.12)); // heavy brow
        for j in 0..3 {
            // swept-back crest feathers
            let b = p(v(sx * (0.35 + 0.35 * j as f64), 1.1, 1.0 - 0.25 * j as f64));
            ops.push(add(
                Cone(
                    b,
                    p(v(sx * (0.6 + 0.5 * j as f64), 3.0 - 0.3 * j as f64, 1.5 - 0.4 * j as f64)),
                    cfg.r_feature(0.42),
                    cfg.r_feature(0.2),
                ),
                0.15,
            ));
        }
    }
    ops
}

/// Eagle foot at c: a scaly pad, three forward toes and a hind toe, each with a hooked talon.
fn talon_ops(cfg: &Cfg, c: V3, fwd: V3, raised: bool) -> Vec<Op> {
    let f = v(fwd[0], fwd[1], 0.0).unit();
    let sd = v(-f[1], f[0], 0.0);
    let up_ = v(0.0, 0.0, 1.0);
    let mut ops = vec![add(Sphere(c, 0.62), 0.3)];
    let toes = [(f - sd * 0.6, 1.0), (f, 1.0), (f + sd * 0.6, 1.0), (-f, 0.7)];
    for &(d, ln) in &toes {
        let d = d.unit();
        let (k1, k2, tp) = if raised {
            let k1 = c + d * 0.9 * ln + up_ * 0.15;
            let k2 = k1 + (d - up_ * 0.3).unit() * 0.8 * ln;
            (k1, k2, k2 + (d * 0.4 - up_).unit() * 0.85)
        } else {
            let k1 = c + d * 0.9 * ln - up_ * 0.2;
            let k2 = k1 + d * 0.8 * ln - up_ * 0.1;
            (k1, k2, k2 + (d * 0.6 - up_).unit() * 0.75)
        };
        ops.extend([
            add(Cone(c, k1, 0.34, 0.3), 0.15),
            add(Sphere(k1, 0.31), 0.08),
            add(Cone(k1, k2, 0.3, 0.26), 0.1),
            add(Cone(k2, tp, 0.26, cfg.r_feature(0.14)), 0.05),
        ]);
    }
    ops
}

/// Feathered wing: arm bones, coverts, secondaries and a fan of primaries. Returns ops.
fn feather_wing_ops(sx: f64, sh: V3) -> Vec<Op> {
    let z = |x: f64, y: f64, zz: f64| sh + v(sx * x, y, zz);
    let (el, wr, hd) = (z(2.6, 1.4, 1.5), z(5.0, 0.8, 3.1), z(6.9, 0.2, 4.6));
    let span = (hd - wr).unit();
    let nrm = span.cross(v(0.0, 1.0, -0.6)).unit() * sx;
    let mut back = nrm.cross(span).unit() * sx;
    if back[1] < 0.0 {
        back = -back;
    }
    let mut ops = vec![add(Cone(sh, el, 0.62, 0.48), 0.3), add(Cone(el, wr, 0.48, 0.38), 0.2), add(Cone(wr, hd, 0.38, 0.28), 0.15)];
    let hh = 0.17;
    for i in 0..9 {
        // primaries
        let t = i as f64 / 8.0;
        let root = hd + (wr - hd) * t * 0.9;
        let ph = (8.0 + 70.0 * t).to_radians();
        let d = (span * ph.cos() + back * ph.sin()).unit();
        let l = 3.8 - 1.0 * t;
        ops.push(add(Band::new(root + d * l * 0.5 + nrm * 0.04 * i as f64, nrm, l * 0.5, 0.5, hh, Some(d)), 0.05));
    }
    for i in 0..7 {
        // secondaries along the forearm
        let t = i as f64 / 6.0;
        let root = wr + (el - wr) * t;
        let d = (back - span * 0.15).unit();
        let l = 3.1 - 0.4 * t;
        ops.push(add(Band::new(root + d * l * 0.5 - nrm * 0.04 * i as f64, nrm, l * 0.5, 0.55, hh, Some(d)), 0.05));
    }
    for i in 0..3 {
        // tertials by the body
        let root = el + (sh - el) * (i as f64 / 3.0);
        let d = (back + v(0.0, 0.0, -0.3)).unit();
        ops.push(add(Band::new(root + d * 1.2, nrm, 1.3, 0.55, hh, Some(d)), 0.05));
    }
    for (a, b) in [(sh, el), (el, wr), (wr, hd)] {
        // coverts over the arm
        let m = (a + b) / 2.0 + back * 0.8;
        ops.push(add(Band::new(m, nrm, (b - a).len() * 0.6, 1.1, hh + 0.12, Some((b - a).unit())), 0.3));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let d = 25.0;
    let (_, h, _) = base_dims(d);
    let hh = cfg.vox(cfg.pick(0.08, 0.09));
    let g = h + 0.15;
    let s = lion_stance(g);
    let mut ops = Vec::new();
    // torso: deep chest, heavy shoulders, straight back, slim loin, rounded haunches
    ops.extend([
        add(Ellipsoid(v(0.0, -1.0, g + 8.5), v(2.25, 3.6, 2.4), rot(-3.0, 0.0, 0.0)), 0.0),
        add(Ellipsoid(v(0.0, -3.6, g + 7.8), v(1.9, 1.7, 2.2), M3::ID), 0.9),
        add(Ellipsoid(v(0.0, -4.5, g + 8.4), v(1.4, 1.1, 1.5), M3::ID), 0.6),
        add(Ellipsoid(v(0.0, 2.2, g + 8.6), v(2.3, 3.0, 2.3), M3::ID), 0.9),
        add(Ellipsoid(v(0.0, 5.6, g + 9.2), v(2.35, 2.3, 2.2), rot(-8.0, 0.0, 0.0)), 0.9),
        add(Ellipsoid(v(0.0, 6.4, g + 10.6), v(1.6, 1.5, 1.0), M3::ID), 0.8),
    ]); // croup
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(v(sx * 1.4, -3.0, g + 9.4), v(0.8, 1.5, 1.8), rot(-30.0, sx * 10.0, 0.0)), 1.0)); // shoulder blade
        ops.push(add(Ellipsoid(v(sx * 1.15, -2.9, g + 10.3), v(0.55, 1.1, 0.4), rot(-20.0, 0.0, 0.0)), 0.9)); // blade tip, standing up in the stalk
        ops.push(add(Ellipsoid(v(sx * 1.75, -3.3, g + 7.2), v(0.9, 1.3, 1.7), rot(20.0, 0.0, 0.0)), 0.6)); // deltoid / triceps mass
        ops.push(add(Ellipsoid(v(sx * 1.45, 5.2, g + 7.2), v(1.15, 2.4, 2.4), rot(22.0, 0.0, 0.0)), 0.8)); // haunch
    }
    // neck, carried low and forward
    ops.push(add(Cone(v(0.0, -3.8, g + 9.2), v(0.25, -6.3, g + 8.4), 1.75, 1.35), 0.8));
    ops.push(add(Ellipsoid(v(0.1, -5.0, g + 8.7), v(1.6, 1.6, 1.5), M3::ID), 0.7));
    // legs
    for j in [s.rf, s.lf] {
        ops.extend(foreleg(cfg, &j));
        let [_, el, wr, _] = j;
        let fwd = front_of(el, wr);
        ops.push(add(seg_ell(el, wr, 0.3, v(1.0, 1.05, 1.5), fwd * 0.15, fwd), 0.4)); // big cat forearm
        ops.push(add(Cone(el, wr, 0.95, 0.72), 0.35)); // heavy wrist and lower forearm
    }
    for j in [s.lh, s.rh] {
        ops.extend(hindleg(cfg, &j));
        let [hp, st, ..] = j;
        ops.push(add(seg_ell(hp, st, 0.55, v(1.35, 1.5, 2.0), V3::default(), v(0.0, -1.0, 0.0)), 0.6)); // heavy horse thigh
    }
    for foot in [s.lh[3], s.rh[3]] {
        ops.extend(hoof(v(foot[0], foot[1] - 0.15, g - 0.15), v(0.0, -1.0, 0.0), 0.62));
    }
    let rfoot = s.rf[3];
    ops.extend(talon_ops(cfg, v(rfoot[0], rfoot[1] - 0.2, g + 0.45), v(0.0, -1.0, 0.0), false));
    ops.extend(talon_ops(cfg, s.lf[3] + v(0.0, -0.2, -0.1), v(0.1, -1.0, 0.0), true));
    // horse tail: a short dock, then a long flowing switch of strands
    let tr0 = v(0.0, 7.4, g + 10.0);
    ops.push(add(Cone(tr0, tr0 + v(0.0, 1.0, -0.5), 0.7, 0.55), 0.3));
    let mut trng = Rng::new(SEED + 9);
    for jj in 0..7 {
        let a = (jj as f64 - 3.0) * 0.22;
        let c4 = [
            tr0 + v(0.0, 1.0, -0.5),
            tr0 + v(a * 0.3, 2.4, -0.2),
            tr0 + v(a, 3.2, -3.2),
            tr0 + v(a * 1.5, 3.0 + trng.uniform(-0.3, 0.3), -6.8 + trng.uniform(-0.6, 0.6)),
        ];
        let lp = linspace(0.0, 1.0, 8)
            .map(|t| {
                c4[0] * (1.0 - t).powi(3) + c4[1] * (3.0 * (1.0 - t).powi(2) * t) + c4[2] * (3.0 * (1.0 - t) * t * t) + c4[3] * t.powi(3)
            })
            .collect::<Vec<_>>();
        for i in 0..7 {
            let r0 = 0.42 - 0.025 * i as f64;
            ops.push(add(Cone(lp[i], lp[i + 1], r0.max(cfg.r_feature(0.22)), (r0 - 0.025).max(cfg.r_feature(0.2))), 0.15));
        }
    }
    // head
    let (hc, h_r) = (s.head, s.head_r);
    ops.extend(eagle_head_ops(cfg, hc, h_r));
    // ruff of hackles round the neck and over the chest
    let pp = |q: V3| hc + h_r * q;
    ops.push(add(Ellipsoid(pp(v(0.0, 1.3, -0.2)), v(1.9, 1.9, 1.9), h_r), 0.8));
    ops.push(add(Ellipsoid(v(0.0, -4.6, g + 8.0), v(2.0, 2.0, 2.2), M3::ID), 0.8));
    ops.push(add(Ellipsoid(v(0.0, -3.6, g + 6.4), v(1.4, 2.2, 1.1), M3::ID), 0.7)); // chest feathers
    // feathered wings rooted over the shoulder blades, raised half open
    let mut wing_ops = Vec::new();
    for sx in [-1.0, 1.0] {
        wing_ops.extend(feather_wing_ops(sx, v(sx * 1.1, -2.6, g + 10.4)));
    }
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(v(sx * 1.2, -2.5, g + 10.2), v(0.8, 1.0, 0.7), M3::ID), 0.5));
    } // wing roots
    let feathered = ops.len();
    ops.extend(wing_ops);
    let mut f = Field::from_ops(&ops, hh, 1.4);
    // layered hackle scallops
    f.map(|p, d| {
        if d.abs() >= 0.6 || p[1] >= -1.0 || p[1] <= -7.0 || p[2] <= g + 5.0 {
            return d;
        }
        let (x, z) = (p[0] - hc[0], p[2] - hc[2] - 0.3);
        d + 0.09 * (9.0 * z.atan2(x) + 1.6 * p[1]).sin().abs() * (z.hypot(x) / 3.0).clamp(0.0, 1.0)
    });
    // coat: short and sleek, fine streaks (resin) over a faint ripple
    let (n1, n2) = (Noise3::new(1.6, SEED), Noise3::new(0.45, SEED + 1));
    f.map(|p, d| {
        if d.abs() >= 0.5 {
            return d;
        }
        let streak =
            if cfg.fdm { 0.0 } else { 0.008 * (26.0 * (p[0] * 0.55 + p[2] * 0.85) + 2.5 * n2.at(v(p[0], p[1] * 0.3, p[2]))).sin() };
        d + cfg.pick(0.035, 0.05) * n1.at(p) + streak
    });
    f.apply_ops(&ops[feathered..]); // the wings again over the coat, so that they stay smooth
    // keep everything above the ground plane
    f.map(|p, d| d.max(h - 0.6 - p[2]));
    let top = f.surface_point(v(-1.25, -2.85, g + 9.0), v(0.0, 0.0, 1.0), 4.0);
    let head_top = (top.expect("the withers")[2] - h) * SCALE;
    let m_body = f.to_solid()?;
    // rocky ledge: a slab, a gnawed bone, grass tufts, pebbles
    let mut gops = vec![
        add(Ellipsoid(v(-6.6, 6.2, h + 0.4), v(3.0, 2.2, 1.6), rot(0.0, 8.0, 30.0)), 0.2),
        add(Ellipsoid(v(-8.2, 3.6, h + 0.2), v(1.6, 1.3, 1.1), rot(0.0, -10.0, 60.0)), 0.4),
        add(Ellipsoid(v(-5.0, 8.8, h + 0.1), v(1.3, 1.1, 0.8), rot(0.0, 0.0, 10.0)), 0.35),
        sub(Ellipsoid(v(-4.6, 4.8, h + 2.4), v(2.0, 2.0, 0.9), rot(0.0, 30.0, 30.0)), 0.2),
        sub(Cone(v(-9.4, 5.0, h + 2.2), v(-5.0, 8.6, h + 1.6), 0.16, 0.16), 0.05),
    ]; // weathered boulder
    let fp = v(7.0, 6.4, h - 0.2); // broken fence post with a dangling rail
    gops.push(add(Cuboid(fp + v(0.0, 0.0, 2.2), v(0.6, 0.6, 2.4), 0.15, rot(4.0, -6.0, 20.0)), 0.1));
    gops.push(sub(Cuboid(fp + v(0.4, 0.0, 4.6), v(1.0, 1.0, 0.5), 0.0, rot(0.0, 35.0, 20.0)), 0.1)); // snapped top
    gops.push(add(Cuboid(fp + v(-1.6, -1.2, 1.0), v(2.2, 0.32, 0.45), 0.1, rot(0.0, 25.0, 38.0)), 0.1)); // fallen rail
    let mut rng = Rng::new(SEED);
    for (cx, cy) in [(7.5, -6.0), (-9.0, -1.5), (4.0, -9.4)] {
        for _ in 0..9 {
            let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 0.8));
            let p0 = v(cx + r * a.cos(), cy + r * a.sin(), h - 0.2);
            let lean = rng.uniform(20.0, 45.0);
            let ln = rng.uniform(1.1, 1.8);
            let dd = v(a.cos() * lean.to_radians().sin(), a.sin() * lean.to_radians().sin(), lean.to_radians().cos());
            gops.extend(bezier_tube(
                p0,
                p0 + v(0.0, 0.0, ln * 0.55) + dd * ln * 0.15,
                p0 + dd * ln,
                cfg.r_feature(0.3),
                cfg.r_feature(0.2),
                4,
                0.05,
            ));
        }
    }
    for (x, y, r) in [(9.4, 1.0, 0.7), (-2.0, -10.2, 0.6), (2.6, 10.4, 0.55)] {
        gops.push(add(Ellipsoid(v(x, y, h), v(r, r * 0.85, r * 0.6), rot(0.0, 0.0, x * 13.0)), 0.2));
    }
    for (x, y, a) in [(-8.8, 0.8, 30.0f64), (7.6, -4.8, -50.0)] {
        // dropped feathers
        let dd = v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
        gops.push(add(Band::new(v(x, y, h + 0.15), v(0.0, 0.0, 1.0), 1.4, 0.45, 0.14, Some(dd)), 0.05));
        gops.push(add(Cone(v(x, y, h + 0.25) - dd * 1.9, v(x, y, h + 0.25) + dd * 1.2, cfg.r_feature(0.22), cfg.r_feature(0.22)), 0.03));
    }
    let mut gf = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    gf.map(|p, d| d.max(h - 0.6 - p[2]));
    let fig = gf.to_solid()?.union(&m_body).scale(SCALE, SCALE, SCALE);
    let (_, h50, _) = base_dims(DIAM);
    let fig = fig.translate(0.0, 0.0, h50 - SCALE * h);
    let base = textured_base(DIAM, Style::Rocky, SEED, cfg)?;
    Ok(Built { info: vec![("head_top", head_top)], ..base.union(&fig).into() })
}
