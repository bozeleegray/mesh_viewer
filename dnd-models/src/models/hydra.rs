//! Hydra, Large (on a 50 mm base), a squat, heavy reptile wading out of a marsh on four sprawling legs,
//! five serpentine necks rising from its shoulders and fanning out, each ending in a snapping dragon head:
//! the centre head high and roaring, two lunging low to either side, two craning back; the thick tail
//! drags behind through the reeds.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{interp, linspace, modulo, rot, v, M3, V3};
use crate::kits::fur::catmull;
use crate::kits::monster::num::{gradient, largest};
use crate::kits::monster::sheet::Band;
use crate::kits::monster::{giant_lizard, otyugh, spinefur, young_dragon};
use crate::kits::parts;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Cone, Ellipsoid, Field, Ring, Sphere};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;
const CTRL: &[V3] = &[
    v(0.0, -6.5, 8.0),
    v(0.0, -3.0, 8.6),
    v(0.0, 1.0, 8.4),
    v(0.0, 5.0, 7.0),
    v(0.6, 9.0, 4.4),
    v(2.6, 13.0, 2.2),
    v(6.0, 16.0, 1.2),
    v(10.0, 16.6, 0.9),
];
/// How far each neck's head opens its jaws (degrees); the last neck ends in a cauterised stump regrowing two heads.
const JAWS: [Option<f64>; 5] = [Some(44.0), Some(30.0), Some(30.0), Some(14.0), None];
const NECKS: &[(V3, f64, f64)] = &[
    (v(0.0, -9.0, 22.0), 0.0, -14.0),
    (v(-9.0, -10.0, 8.0), -38.0, 18.0),
    (v(9.0, -10.0, 8.6), 36.0, 14.0),
    (v(-10.5, -2.0, 17.0), -70.0, -4.0),
    (v(10.5, -1.0, 16.0), 72.0, -2.0),
];
const NECK_R: &[f64] = &[1.18, 1.0, 0.94, 0.86, 1.06];
const SCARRED: usize = 1;

fn profile(u: f64) -> [f64; 2] {
    let k = vec![
        v(0.0, 4.4, 3.6),
        v(0.12, 6.4, 4.8),
        v(0.3, 7.0, 5.2),
        v(0.45, 6.2, 4.6),
        v(0.6, 3.6, 2.8),
        v(0.8, 1.9, 1.6),
        v(1.0, 0.6, 0.6),
    ];
    [
        interp(u, &k.iter().map(|q| q[0]).collect::<Vec<_>>(), &k.iter().map(|q| q[1]).collect::<Vec<_>>()),
        interp(u, &k.iter().map(|q| q[0]).collect::<Vec<_>>(), &k.iter().map(|q| q[2]).collect::<Vec<_>>()),
    ]
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 172;
    let dd = DIAM;
    let (_, top, r_top) = base_dims(dd);
    let h = cfg.vox(cfg.pick(0.15, 0.17));
    let zz = |z: f64| top + z;
    let mut rng = Rng::new(seed);
    let (pts, u) = catmull(&CTRL.iter().copied().map(|V3([x, y, z])| v(x, y, top + z)).collect::<Vec<_>>(), 300);
    let tang = gradient(&pts);
    let mut ops = Vec::new();
    for i in (0..pts.len()).step_by(2) {
        let [w, hh] = profile(u[i]);
        let rm = giant_lizard::frame_at(tang[i]);
        ops.push(add(Ellipsoid(pts[i] - rm.0[2] * 0.2 * hh, v(w, tang[i].len() * 1.8 + 0.3, hh), rm), 0.8));
    }
    let collar = v(0.0, -6.6, zz(10.5));
    ops.push(add(Ellipsoid(collar, v(6.0, 4.0, 4.2), M3::ID), 1.5)); // heavy shoulder collar the necks rise from

    // ---- four short sprawling legs
    let mut legs = Vec::new();
    for (ui, sp, fw) in [(0.12, 4.2, -1.4), (0.45, 4.6, 1.0)] {
        let i = (ui * (pts.len() as f64 - 1.0)) as usize;
        let rm = giant_lizard::frame_at(tang[i]);
        let (sx_ax, fwd) = (rm.0[0], rm.0[1]);
        for sx in [-1.0, 1.0] {
            let hip = pts[i] + sx_ax * sx * profile(ui)[0] * 0.7 - rm.0[2] * 1.0;
            let mut foot = hip + sx_ax * sx * sp + fwd * fw;
            foot.0[2] = top;
            let knee = hip + sx_ax * sx * sp * 0.75 + fwd * fw * 0.5 + v(0.0, 0.0, 1.2);
            let ankle = v(foot[0], foot[1], top + 1.1);
            let r0 = 2.3;
            ops.push(add(Cone(hip, knee, r0, r0 * 0.7), 1.0));
            ops.push(add(Sphere(knee, r0 * 0.68), 0.6));
            ops.push(add(Cone(knee, ankle, r0 * 0.68, r0 * 0.48), 0.6));
            legs.push((ankle, sx, sx_ax, fwd));
        }
    }
    // ---- necks: thick Bezier tubes from the collar
    let mut neck_ends = Vec::new();
    for (k_, (off, yaw, pitch)) in NECKS.iter().copied().enumerate() {
        let root = collar + v(off[0] * 0.25, -1.5, 1.5);
        let end = collar + off;
        let mid1 = root + v(off[0] * 0.25, off[1] * 0.2, off[2] * 0.55 + 2.0);
        let mid2 = end + v(-off[0] * 0.15, 3.0, if off[2] > 12.0 { -2.0 } else { 3.0 });
        let mut c = linspace(0.0, 1.0, 30).map(|t| otyugh::bezier(&[root, mid1, mid2, end], t)).collect::<Vec<_>>();
        let rs = linspace(0.0, 1.0, 30).map(|t| NECK_R[k_] * (2.0 - 0.85 * t)).collect::<Vec<_>>();
        if JAWS[k_].is_none() {
            // the stump neck is cut short
            c = linspace(0.0, 0.8, 30).map(|t| otyugh::bezier(&[root, mid1, mid2, end], t)).collect::<Vec<_>>();
        }
        for i in 0..29 {
            ops.push(add(Cone(c[i], c[i + 1], rs[i], rs[i + 1]), if i == 0 { 0.5 } else { 0.15 }));
        }
        neck_ends.push((c, rs, yaw, pitch));
    }
    // break up the barrel: a sagging belly
    for (ui, dz, w) in [(0.18, -2.6, v(4.6, 4.2, 2.6)), (0.36, -2.4, v(4.4, 3.8, 2.4))] {
        let i = (ui * (pts.len() as f64 - 1.0)) as usize;
        ops.push(add(Ellipsoid(pts[i] + v(0.0, 0.0, dz), w, M3::ID), 1.2));
    }
    let mut f = Field::from_ops(&ops, h, 2.0);
    // ---- skin: beaded scales along the body
    let n1 = Arc::new(Noise3::new(0.4, seed));
    if cfg.fdm {
        // a gentle, broad grain: stronger noise raised flakes over the soft smooth-union flanks
        let nf = Arc::new(Noise3::new(0.7, seed + 3));
        f.map(|p, d| {
            let band = d.abs() < 0.6;
            if band {
                d + 0.04 * nf.at(p)
            } else {
                d
            }
        });
    } else {
        let coords = spinefur::spine_coords(&pts, &tang);
        f.map(|p, d| {
            if d.abs() >= 0.6 {
                return d;
            }
            let c = coords(p);
            let q = 0.6;
            let row = (c.along / q).floor();
            let fa = c.along / q - row - 0.5;
            let fc = c.arc / q + 0.5 * modulo(row, 2.0);
            let fc = fc - fc.round_ties_even();
            let bead = f64::clamp(1.0 - (fa * fa + fc * fc) * 3.2, 0.0, 1.0);
            d - 0.05 * bead + 0.025 + 0.03 * n1.at(p)
        });
    }
    // scale bands round the necks
    for (c, rs, ..) in &neck_ends {
        let mut i = 3;
        while i < 27 {
            let tg = (c[i + 1] - c[i - 1]).unit();
            f.sub(Ring(c[i], tg.unit(), rs[i] + 0.06, 0.15), 0.05);
            i += rng.integers(2, 4) as usize;
        }
        for i in (2..28).step_by(2) {
            // belly plates down the front of each neck
            let tg = (c[i + 1] - c[i - 1]).unit();
            let fr = v(0.0, -1.0, -0.5);
            let fr = (fr - tg * fr.dot(tg)).unit();
            let mm = M3([tg.cross(fr).unit(), tg, fr]);
            f.add(Ellipsoid(c[i] + fr * rs[i] * 0.78, v(rs[i] * 0.72, 0.62, rs[i] * 0.32), mm), 0.1);
        }
    }
    // spine ridge of knobbed scutes (roots first)
    let mut knobs = Vec::new();
    for i in ((0.08 * pts.len() as f64) as usize..(0.85 * pts.len() as f64) as usize).step_by(6) {
        let rm = giant_lizard::frame_at(tang[i]);
        let q = f.surface_point(pts[i], rm.0[2], 8.0);
        if let Some(q) = q {
            knobs.push((q, rm, 0.9 * (1.0 - u[i]) + 0.4));
        }
    }
    for (q, rm, s) in knobs {
        f.add(Cone(q - rm.0[2] * 0.2, q + rm.0[2] * s + rm.0[1] * 0.2, cfg.r_feature(0.55 * s + 0.15), cfg.r_feature(0.2)), 0.12);
    }
    // feet with five clawed toes
    for (ankle, sx, sx_ax, fwd) in legs {
        let sole = v(ankle[0], ankle[1], top + 0.45);
        f.add(Ellipsoid(sole, v(1.6, 1.6, 0.6), M3::ID), 0.3);
        let bd = (sx_ax * sx * 0.5 - fwd * 0.8).unit();
        for k_ in 0..5 {
            let a = (-60.0 + 30.0 * k_ as f64).to_radians();
            let d = v(bd[0] * a.cos() - bd[1] * a.sin(), bd[0] * a.sin() + bd[1] * a.cos(), 0.0).unit();
            let mut p1 = sole + d * 1.8;
            p1.0[2] = top + 0.35;
            f.add(Cone(sole, p1, cfg.r_haft(0.5), cfg.r_haft(0.42)), 0.15);
            let mut p2 = p1 + d * 0.8;
            p2.0[2] = top + 0.05;
            f.add(Cone(p1, p2, cfg.r_haft(0.4), cfg.r_feature(0.14)), 0.05);
        }
    }
    f.map(|p, d| d.max(top - 0.6 - p[2]));
    f.map(|p, d| d.max((p[0] * p[0] + p[1] * p[1]).sqrt() - (r_top - 0.3)));
    let tp = f.surface_point(pts[(0.25 * pts.len() as f64) as usize], v(0.0, 0.0, 1.0), 10.0);
    let head_top = tp.map(|tp| tp[2] - top); // -> info
    f.fill_voids();
    let mut m_body = f.to_solid()?;
    // ---- the heads: one Young Dragon head, built once in the kit's orientation, posed as meshes
    let hs = 0.6;
    let make_head = |jaw: f64, scale: f64, grow: f64, scars: bool| -> Result<Manifold> {
        let (hb, hd, info) = young_dragon::head_ops(cfg, V3::splat(0.0), rot(10.0, 0.0, 0.0), jaw);
        let parts = || hb.iter().chain(&hd).filter(|o| !o.cut).map(|o| o.prim.bbox());
        let lo = parts().map(|b| b.0).reduce(V3::min).expect("no parts") - V3::splat(0.8);
        let hi = parts().map(|b| b.1).reduce(V3::max).expect("no parts") + V3::splat(0.8);
        let mut hf = Field::new(lo, hi, cfg.vox(0.17)); // coarse: it is scaled down
        hf.apply_ops(&hb);
        hf.apply_each(&hd);
        young_dragon::eye_details(&mut hf, &info.eyes);
        hf.map(|_, d| d - grow / scale); // grow so teeth and frills stay printable when scaled down
        if scars {
            // three healed claw rakes across the left cheek and brow, cut after the growth so they stay crisp
            let rk = rot(10.0, 0.0, 0.0);
            for j in 0..3 {
                let a = rk * v(2.4, 0.2 - 0.8 * j as f64, 1.6 - 0.15 * j as f64);
                let b = rk * v(2.4, -2.6 - 0.8 * j as f64, -1.2 - 0.15 * j as f64);
                let pa = hf.surface_point(a.zip(v(0.0, 1.0, 1.0), |a, b| a * b), v(1.0, 0.0, 0.0), 4.0);
                let pb = hf.surface_point(b.zip(v(0.0, 1.0, 1.0), |a, b| a * b), v(1.0, 0.0, 0.0), 4.0);
                if let (Some(pa), Some(pb)) = (pa, pb) {
                    hf.sub(Cone(pa, pb, 0.34, 0.26), 0.12);
                    hf.add(Cone(pa + v(0.12, 0.25, 0.1), pb + v(0.12, 0.25, 0.1), 0.2, 0.16), 0.15);
                    // welted edge
                }
            }
        }
        hf.fill_voids();
        Ok(largest(hf.to_solid()?)) // safeguard (one component)
    };
    for (k_, (c, rs, yaw, pitch)) in neck_ends.iter().enumerate() {
        let kind = JAWS[k_];
        let (end, d) = (c[c.len() - 1], (c[c.len() - 1] - c[c.len() - 4]).unit());
        let Some(jaw) = kind else {
            // cauterised stump: a charred, puckered cap where a head was burned off, two new heads budding from it
            let cap = end + d * 0.3;
            let mut sops = vec![add(Sphere(cap, rs[rs.len() - 1] * 1.08), 0.0)];
            for j in 0..7 {
                let a = 2.0 * PI * j as f64 / 7.0;
                let e1 = d.cross(v(0.0, 0.0, 1.0)).unit();
                let e2 = d.cross(e1);
                let q = cap + d * rs[rs.len() - 1] * 0.75 + (e1 * a.cos() + e2 * a.sin()) * rs[rs.len() - 1] * 0.55;
                sops.push(add(Sphere(q, 0.45), 0.25)); // puckered scar lobes
            }
            let mut sf = Field::from_ops(&sops, cfg.vox(0.1), 0.6);
            let scorch = Noise3::new(0.18, seed + 9);
            sf.map(|p, d| d + 0.06 * scorch.at(p));
            sf.fill_voids();
            m_body = m_body.union(&sf.to_solid()?);
            let bud = make_head(22.0, 0.34, 0.26, false)?;
            let e1 = d.cross(v(0.0, 0.0, 1.0)).unit();
            for (sgn, yw, pt) in [(1.0, yaw - 30.0, -20.0), (-1.0, yaw + 35.0, 4.0)] {
                let b0 = cap + e1 * sgn * rs[rs.len() - 1] * 0.45;
                let b1 = b0 + (d + e1 * sgn * 0.9 + v(0.0, 0.0, 0.5 + 0.3 * sgn)).unit() * 3.4;
                let bops = parts::bezier_tube_ops(b0, (b0 + b1) / 2.0 + v(0.0, 0.0, 0.8), b1, 0.72, 0.5, 10, 0.15);
                let mut bf = Field::from_ops(&bops, cfg.vox(0.1), 0.6);
                bf.fill_voids();
                m_body = m_body.union(&bf.to_solid()?);
                let hm = bud.rotate(pt, 0.0, 0.0).rotate(0.0, 0.0, yw).scale(0.34, 0.34, 0.34);
                let bd = (b1 - (b0 + b1) / 2.0).unit();
                m_body = m_body.union(&moved(&hm, b1 + bd * 0.25));
            }
            continue;
        };
        let hm = make_head(jaw, hs, 0.35, k_ == SCARRED)?.rotate(*pitch, 0.0, 0.0).rotate(0.0, 0.0, *yaw).scale(hs, hs, hs);
        m_body = m_body.union(&moved(&hm, end + d * 0.6 + v(0.0, 0.0, 0.3)));
    }
    // ---- marsh
    let rp = rot(0.0, 0.0, -25.0);
    let pc = v(13.0, -11.5, zz(0.1));
    let mut gops = vec![add(Ellipsoid(pc, v(7.2, 5.0, 0.5), rp), 0.0)]; // still pool, its surface flat and glassy
    for j in 0..22 {
        // a slumped mud bank round it
        let a = 2.0 * PI * j as f64 / 22.0 + rng.uniform(-0.08, 0.08);
        let q = pc + rp * v(7.4 * a.cos(), 5.2 * a.sin(), 0.1);
        if q[0].hypot(q[1]) < r_top - 1.5 {
            gops.push(add(Ellipsoid(q, v(1.3, 1.0, rng.uniform(0.55, 0.85)), rot(0.0, 0.0, a.to_degrees())), 0.5));
        }
    }
    for (q, r_) in [([11.5, -9.5], 1.3), ([15.5, -13.0], 1.0), ([13.6, -15.0], 0.8)] {
        // lily pads, each notched
        gops.push(add(Ellipsoid(v(q[0], q[1], zz(0.62)), v(r_, r_, 0.18), M3::ID), 0.15));
    }
    for (cx, cy, n) in [(-16.0, 8.0, 8), (15.0, 8.0, 7), (-4.0, 19.0, 7), (-18.0, -7.0, 6)] {
        for j in 0..n {
            let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 1.4));
            let p0 = v(cx + r * a.cos(), cy + r * a.sin(), zz(-0.2));
            let lean = v(rng.uniform(-0.25, 0.25), rng.uniform(-0.25, 0.25), 1.0).unit();
            let p2 = p0 + lean * rng.uniform(4.0, 8.0);
            gops.extend(parts::bezier_tube_ops(
                p0,
                (p0 + p2) / 2.0 + v(0.2, 0.0, 0.0),
                p2,
                cfg.r_feature(0.42),
                cfg.r_feature(0.3),
                6,
                0.1,
            ));
            if j % 3 == 0 {
                gops.push(add(Cone(p2 - lean * 0.4, p2 + lean * 1.6, 0.6, 0.55), 0.2));
            }
        }
    }
    gops.push(add(Band::new(v(-9.0, -16.0, zz(0.5)), v(0.3, -0.2, 1.0).unit(), 2.6, 2.6, 0.45, None, 0.15), 0.0)); // sunken shield
    gops.push(add(Sphere(v(-9.0, -16.0, zz(0.8)), 0.8), 0.2)); // its boss
    gops.extend(parts::small_skull(cfg, v(5.0, -19.0, zz(1.0)), -20.0, -15.0, 0.0, 1.0, false, None));
    let mut ground = Field::from_ops(&gops, cfg.vox(0.1), 0.6);
    for (q, r_) in [([11.5, -9.5], 1.3), ([15.5, -13.0], 1.0), ([13.6, -15.0], 0.8)] {
        ground.sub(Cone(v(q[0], q[1], zz(0.9)), v(q[0] + r_ * 1.1, q[1] - r_ * 0.2, zz(0.9)), 0.12, 0.3), 0.0);
    }
    ground.map(|p, d| d.max(top - 0.6 - p[2]));
    ground.map(|p, d| d.max((p[0] * p[0] + p[1] * p[1]).sqrt() - (r_top - 0.4)));
    ground.fill_voids();
    let base = textured_base(dd, Style::Earth, seed, cfg)?;
    let solid = base.union(&ground.to_solid()?).union(&m_body);
    Ok(Built { pieces: vec![("", solid)], info: head_top.map(|t| ("head_top", t)).into_iter().collect() })
}

fn moved(m: &Manifold, by: V3) -> Manifold {
    m.translate(by[0], by[1], by[2])
}
