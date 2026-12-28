//! Troll Limb (#1169), Small, 25 mm base: a troll's severed right arm that has come back to life, dragging
//! itself across the rock on its claws.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, rot, v};
use crate::kits::{bones, claws, fiend};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Sphere, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1169;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let ww = v(0.6, -1.0, zz(5.9)); // wrist
    let ee = v(-1.3, 2.4, zz(15.0)); // elbow
    let ss = v(1.3, 6.9, zz(9.0)); // the cut
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(20.0)), cfg.vox(0.105));
    let (fa, ua) = ((ww - ee).unit(), (ss - ee).unit());
    let side = ua.cross(fa).unit(); // square to the plane of the bent arm
    let (mut ext_f, mut ext_u) = (fa.cross(side).unit(), ua.cross(side).unit());
    if ext_f[2] < 0.0 {
        ext_f = -ext_f;
    }
    if ext_u[2] < 0.0 {
        ext_u = -ext_u;
    }
    let lerp = |a: V3, b: V3, t: f64| a + (b - a) * t;
    // olecranon
    let mut ops = vec![
        add(Cone(ee, ww, 1.45, 0.95), 0.0),
        add(Cone(ee, ss, 1.4, 1.75), 0.6),
        add(Sphere(ee, 1.55), 0.5),
        add(Ellipsoid(ee - (fa + ua).unit() * 0.85, v(1.0, 1.0, 1.1), fiend::frame_to(-(fa + ua), side)), 0.4),
    ];
    for sx in [-1.0, 1.0] {
        // epicondyles
        ops.push(add(Sphere(ee + side * sx * 1.15 + fa * 0.3, 0.75), 0.4));
    }
    for (vv, t, r) in [
        (side * 0.9 + ext_f * 0.3, 0.3, v(0.85, 0.8, 2.6)),
        (-side * 0.9 + ext_f * 0.2, 0.34, v(0.85, 0.8, 2.4)),
        (-ext_f, 0.33, v(0.95, 0.75, 2.7)),
        (ext_f, 0.42, v(0.6, 0.55, 2.4)),
    ] {
        // forearm bellies
        let vv = vv.unit();
        ops.push(add(Ellipsoid(lerp(ee, ww, t) + vv * 0.85, r, fiend::frame_to(fa, vv)), 0.35));
    }
    for (vv, t, r) in [
        (ext_u, 0.5, v(1.15, 0.85, 3.2)),
        (-ext_u, 0.55, v(1.1, 0.95, 2.8)),
        (side, 0.72, v(0.8, 0.8, 2.6)),
        (-side, 0.68, v(0.8, 0.8, 2.6)),
    ] {
        // triceps, biceps, the lower deltoid
        ops.push(add(Ellipsoid(lerp(ee, ss, t) + vv * 0.95, r, fiend::frame_to(ua, vv)), 0.35));
    }
    f.apply_ops(&ops);
    // tendons down to the wrist, and two veins over the forearm
    for vv in [ext_f, (ext_f + side).unit(), (ext_f - side).unit(), -ext_f] {
        // only where all three points lie on the skin
        let pts: Option<Vec<V3>> = [0.55, 0.75, 0.97].into_iter().map(|t| f.surface_point(lerp(ee, ww, t), vv, 4.0)).collect();
        if let Some(pts) = pts {
            for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
                f.add(Cone(a - vv * 0.12, b - vv * 0.12, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.2);
            }
        }
    }
    // the planted hand
    let mut hops = Vec::new();
    let fwd = v(0.05, -0.86, -0.42).unit();
    claws::hand(cfg, &mut hops, ww, fwd, v(0.0, 0.42, -0.86), 2.35, 17.0, 19.0, 1.25, 18.0);
    f.add(Sphere(ww, 1.0), 0.5);
    f.apply_ops(&hops);
    // warts in clusters, as on the troll
    for _ in 0..62 {
        let [a, b] = [[ee, ww], [ee, ss]][rng.integers(0, 2) as usize as usize];
        let ax = (b - a).unit();
        let o = lerp(a, b, rng.uniform(0.02, 0.86));
        let d = rng.normal3(0.0, 1.0);
        let d = (d - ax * d.dot(ax)).unit();
        let Some(p) = f.surface_point(o, d, 4.0) else { continue };
        if p[2] < zz(3.0) {
            continue;
        }
        let r = rng.normal(0.36_f64.ln(), 0.35).exp().clamp(0.28, 0.75);
        let flat = rng.uniform(0.5, 0.85);
        f.add(
            Ellipsoid(
                p - d * r * flat * 0.3,
                v(r, r * rng.uniform(0.8, 1.0), (r * flat).max(cfg.r_feature(0.25))),
                fiend::frame_to(d, rng.normal3(0.0, 1.0)),
            ),
            0.2 + 0.2 * r,
        );
        if rng.unit() < 0.4 {
            for _ in 0..2 {
                if let Some(q) = f.surface_point(o + ax * rng.uniform(-0.8, 0.8), (d + rng.normal3(0.0, 1.0) * 0.3).unit(), 4.0) {
                    if q[2] > zz(3.0) {
                        f.add(Sphere(q - d * 0.1, cfg.r_feature(0.3)), 0.12);
                    }
                }
            }
        }
    }
    // leathery skin
    let (n1, n2) = (Noise3::new(1.3, seed + 3), Noise3::new(0.5, seed + 4));
    f.ripple(0.6, |p| 0.08 * n1.at(p) + 0.05 * n2.at(p).abs());
    // the cut: ragged lip, raw hollow, snapped bone
    let e1 = side;
    let e2 = ua.cross(e1).unit();
    let rim = ss + ua * 1.25;
    for j in 0..11 {
        let a = 2.0 * PI * j as f64 / 11.0;
        let rr = e1 * a.cos() + e2 * a.sin();
        let ln = rng.uniform(0.2, 1.0);
        f.add(Cone(rim - ua * 0.6 + rr * 1.6, rim + ua * ln + rr * 1.85, 0.62, cfg.r_feature(0.36)), 0.25); // torn skin
    }
    f.sub(Ellipsoid(rim + ua * 0.9, v(1.35, 1.35, 1.5), fiend::frame_to(ua, e1)), 0.25);
    let b1 = rim + ua * 1.9 + e2 * 0.1;
    f.add(Cone(rim - ua * 1.6, b1, 0.72, 0.68), 0.2); // humerus
    f.add(Sphere(b1, 0.82), 0.15);
    f.add(Cone(b1 + e1 * 0.35, b1 + ua * 0.95 + e1 * 0.45, 0.42, cfg.r_feature(0.3)), 0.08); // splinter
    f.sub(Sphere(b1 + ua * 0.85 - e1 * 0.25, 0.48), 0.08); // marrow
    // regrowth: sinews that reach the ground and prop the stump, buds, a small new hand
    for [x, y] in [[-3.4, 7.2], [5.4, 6.2], [3.4, 9.6], [-1.2, 9.9]] {
        let g = v(x, y, zz(0.1));
        let flat = v(g[0] - rim[0], g[1] - rim[1], 0.0);
        let p0 = rim - ua * 0.2 + v(flat[0], 0.0, -1.4).unit() * 1.5;
        let mid = (p0 + g) / 2.0 + flat.unit() * 1.0 + v(0.0, 0.0, 1.6);
        f.apply_ops(&bones::bezier_tube(p0, mid, g, cfg.r_feature(0.6), cfg.r_feature(0.38), 14, 0.03));
        f.add(Ellipsoid(g, v(0.95, 0.8, 0.5), M3::ID), 0.35); // it spreads where it touches down
        for s in [-1.0, 1.0] {
            // rootlets
            let d = (flat + flat.cross(v(0.0, 0.0, 1.0)) * (s * 1.1)).unit();
            let q = g + d * 1.5;
            if q[0].hypot(q[1]) < r_top - 0.8 {
                f.add(Cone(g + v(0.0, 0.0, 0.15), q + v(0.0, 0.0, 0.1), cfg.r_feature(0.4), cfg.r_feature(0.32)), 0.2);
            }
        }
    }
    for V3([a, t, r]) in [v(0.4, -0.5, 0.75), v(1.7, -1.3, 0.6), v(2.6, -0.4, 0.7), v(-0.9, -1.0, 0.65), v(-2.0, -0.6, 0.6)] {
        let p = rim + ua * t + (e1 * a.cos() + e2 * a.sin()) * 1.9;
        f.add(Sphere(p, r), 0.3); // budding lumps
    }
    if let Some(p) = f.surface_point(lerp(ee, ss, 0.72), ext_u, 4.0) {
        let up = v(0.42, 0.0, 0.9).unit();
        let w2 = p + up * 1.9;
        f.add(Cone(p - up * 0.6, w2, 0.95, cfg.r_feature(0.6)), 0.5);
        let mut nh = Vec::new();
        claws::hand(cfg, &mut nh, w2, up, v(-0.2, -1.0, 0.3), cfg.pick(1.05, 1.3), 24.0, 16.0, 0.5, 18.0);
        f.apply_ops(&nh);
    }
    // ground: spatter pool, stones, claw furrows
    f.add(Ellipsoid(v(1.2, 9.0, zz(0.05)), v(3.3, 1.9, 0.5), M3::ID), 0.3);
    for V3([x, y, r]) in [v(-3.9, 9.0, 0.6), v(5.6, 8.2, 0.5), v(-1.2, 6.2, 0.5)] {
        f.add(Ellipsoid(v(x, y, zz(0.1)), v(r, r * 0.8, 0.45), M3::ID), 0.15);
    }
    for V3([x, y, r]) in [v(-7.2, 3.2, 2.1), v(-8.6, 0.4, 1.2), v(7.6, 1.4, 1.7), v(6.9, -5.4, 1.1), v(-6.4, -6.2, 0.9)] {
        for q in [0.0, 0.35] {
            // two overlapping tilted blocks: an angular, broken stone
            let mm = rot(rng.uniform(-25.0, 25.0), rng.uniform(-25.0, 25.0), rng.uniform(0.0, 180.0));
            f.add(Cuboid(v(x + q * r, y - q * r, zz(0.1 * r)), v(0.8, 0.62, 0.6) * r * (1.0 - q * 0.5), 0.14 * r, mm), 0.1);
        }
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    let mut furrows = Field::new(v(-6.0, -8.5, hh - 0.5), v(6.0, 0.0, hh + 1.2), cfg.vox(0.12));
    for x in [-2.6, -0.8, 1.0, 2.8] {
        furrows.add(Cone(v(x, -6.6, zz(0.4)), v(x * 0.8, -1.8, zz(0.75)), 0.45, 0.35), 0.0);
    }
    figure(base.difference(&furrows.to_solid()?).union(&f.to_solid()?), &[])
}
