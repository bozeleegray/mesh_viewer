//! Giant Spider (#71), Large: a crouched hunting spider (wolf-spider / tarantula build).
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, rot, smoothstep, v};
use crate::kits::bones;
use crate::kits::spider::{abdomen_hair, abdomen_relief, jointed_leg, leg_points, raised_leg, spines};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Prim, Sphere, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 11;
    let mut rng = Rng::new(seed);
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.12);
    let amp = cfg.pick(0.07, 0.06); // setae groove depth
    let hair = Arc::new(Noise3::new(0.7, seed + 3));
    let mut ops = Vec::new();
    let ceph_c = v(0.0, -2.6, hh + 7.6);
    let abd_c = v(0.0, 10.3, hh + 9.0);
    // prosoma: low domed carapace, raised head and eye tubercle, sternum below
    ops.push(add(Ellipsoid(ceph_c, v(4.9, 5.9, 2.5), M3::ID), 0.0));
    ops.push(add(Ellipsoid(ceph_c + v(0.0, -3.0, 0.9), v(3.0, 3.0, 2.2), M3::ID), 1.2)); // head region
    ops.push(add(Ellipsoid(ceph_c + v(0.0, -4.1, 2.0), v(1.9, 1.5, 1.1), M3::ID), 0.7)); // eye tubercle
    ops.push(add(Ellipsoid(ceph_c + v(0.0, 0.4, -1.5), v(3.7, 4.5, 1.5), M3::ID), 0.8)); // pleural flanks
    ops.push(add(Ellipsoid(ceph_c + v(0.0, 0.6, -2.4), v(2.7, 3.5, 0.9), M3::ID), 0.4)); // sternum
    ops.push(add(Ellipsoid(ceph_c + v(0.0, -3.3, -2.1), v(1.1, 0.8, 0.6), M3::ID), 0.25)); // labium
    // pedicel: a narrow waist from the back of the carapace into the front of the abdomen
    ops.push(add(Cone(ceph_c + v(0.0, 5.0, -0.6), abd_c + v(0.0, -7.4, -2.2), 1.15, 1.25), 0.25));
    // opisthosoma: hairy ovoid, broadest behind the middle, tilted tail-down
    let rel = abdomen_relief(abd_c);
    let ahair = abdomen_hair(abd_c, Noise3::new(0.9, seed + 7), amp * 1.2);
    let rab = rot(-8.0, 0.0, 0.0);
    ops.push(add(Displace(Ellipsoid(abd_c, v(5.9, 7.9, 5.3), rab), move |p| rel(p) + ahair(p), 0.45), 0.0));
    let ahair = abdomen_hair(abd_c, Noise3::new(0.9, seed + 7), amp * 1.2);
    ops.push(add(Displace(Ellipsoid(abd_c + v(0.0, 1.8, -0.4), v(6.0, 5.2, 5.1), M3::ID), ahair, amp), 1.0)); // rear swell
    ops.push(add(Ellipsoid(abd_c + v(0.0, -6.0, -1.4), v(3.4, 2.8, 3.0), M3::ID), 1.2)); // taper to the pedicel
    // spinnerets: a short anterior pair and a longer, two-segment posterior pair at the tip
    let sp = abd_c + v(0.0, 7.4, -2.8);
    for s in [-1.0, 1.0] {
        let a0 = sp + v(s * 0.55, -0.8, -0.2);
        ops.push(add(Cone(a0, a0 + v(s * 0.2, 0.9, -0.5), 0.55, cfg.r_haft(0.45)), 0.12));
        let b0 = sp + v(s * 0.85, -0.6, 0.5);
        let b1 = b0 + v(s * 0.45, 1.3, -0.2);
        ops.push(add(Cone(b0, b1, 0.62, 0.52), 0.15));
        ops.push(add(Cone(b1, b1 + v(s * 0.35, 1.0, -0.55), 0.5, cfg.r_haft(0.45)), 0.05));
    }
    // chelicerae: robust hairy basal segments below the eyes, curved fangs folded beneath
    for s in [-1.0, 1.0] {
        let cc = ceph_c + v(s * 1.2, -6.0, -1.7);
        let hair = hair.clone();
        ops.push(add(
            Displace(
                Ellipsoid(cc, v(1.3, 1.35, 1.95), rot(-22.0, 0.0, s * 5.0)),
                move |p: V3| 0.07 * hair.at(v(p[0] * 2.0, p[1] * 2.0, p[2])),
                0.08,
            ),
            0.35,
        ));
        ops.push(add(Ellipsoid(cc + v(s * 0.5, -0.2, 0.5), v(0.85, 0.9, 0.85), M3::ID), 0.4)); // lateral boss
        let f0 = cc + v(s * 0.35, -0.7, -1.6);
        ops.push(add(Sphere(f0, 0.55), 0.2)); // fang base
        ops.extend(bones::bezier_tube(
            f0,
            f0 + v(s * 0.15, -0.85, -1.05),
            f0 + v(-s * 0.95, -0.15, -1.15),
            0.47,
            cfg.r_haft(0.3),
            10,
            0.03,
        ));
    }
    // pedipalps: leg-like, held forward and down beside the chelicerae
    for s in [-1.0, 1.0] {
        let hip = ceph_c + v(s * 2.0, -5.1, -1.7);
        let pts = raised_leg(hip, s, -62.0, -8.0, &[0.9, 0.7, 3.0, 1.2, 2.2, 2.0], &[-20.0, 10.0, 42.0, 0.0, -48.0, -70.0]);
        let rj = vec![0.85, 0.76, 0.66, 0.74, 0.7, 0.64, cfg.r_haft(0.45)];
        let mids = [(0.9, 0.5), (0.78, 0.5), (0.8, 0.55), (0.8, 0.5), (0.74, 0.4), (0.68, 0.3)];
        jointed_leg(&mut ops, &pts, &rj, &mids, &hair, amp, 0.82, 0.3);
    }
    // legs
    let hips = [[-2.6, -50.0, -5.0, 1.0], [-1.0, -20.0, -3.0, 0.94], [0.6, 18.0, 3.0, 0.88], [2.2, 50.0, 4.0, 1.04]];
    let lens0 = vec![1.4, 0.9, 7.8, 2.5, 6.2, 6.8, 2.8];
    let elevs = vec![-12.0, 22.0, 50.0, 6.0, -30.0];

    for s in [-1.0, 1.0] {
        for (i, [hy, yaw, ystep, sc]) in hips.iter().copied().enumerate() {
            let hip = ceph_c + v(s * 3.5, hy, -1.7);
            let mut k = sc;
            let pts = loop {
                let lens: Vec<f64> = lens0.iter().enumerate().map(|(j, l)| if j < 2 { *l } else { l * k }).collect();
                let pts = leg_points(hip, s, yaw, ystep, &lens, &elevs, hh + 0.45);
                if pts.iter().all(|p| p[0].hypot(p[1]) <= r_top - 1.8) {
                    break pts;
                }
                k *= 0.97;
            };
            let fr = if i < 2 { 1.0 } else { 0.95 }; // front legs a little stouter
            // joint radii: hip, coxa|trochanter, trochanter|femur, femur|patella, patella|tibia,
            // tibia|metatarsus, metatarsus|tarsus, tip; then each podomere's belly (radius, position)
            let rj = vec![1.35 * fr, 1.18 * fr, 1.04 * fr, 1.06 * fr, 1.0 * fr, 0.8 * fr, 0.6, cfg.r_haft(0.45)];
            let mids = [
                (1.42 * fr, 0.5),
                (1.12 * fr, 0.5),
                (1.36 * fr, 0.38),
                (1.16 * fr, 0.5),
                (1.04 * fr, 0.35),
                (0.74 * fr, 0.3),
                (0.58, 0.25),
            ];
            jointed_leg(&mut ops, &pts, &rj, &mids, &hair, amp, 0.8, 0.3);
            ops.push(add(Ellipsoid(hip, v(1.3, 1.3, 1.0), M3::ID), 0.45)); // coxa socket into the sternum edge
            let r_of = |j: usize| {
                let (r0, r1, belly) = (rj[j], rj[j + 1], mids[j].0);
                move |t: f64| r0 + (r1 - r0) * t + (belly - r0) * (PI * t).sin() * 0.6
            };
            // macrosetae: a dorsal femoral pair, paired ventro-lateral rows on the tibia and metatarsus
            if !cfg.fdm {
                spines(cfg, &mut ops, pts[2], pts[3], r_of(2), &mut rng, &[0.0], 1, 0.8, (0.45, 0.6), 0.25);
                spines(cfg, &mut ops, pts[4], pts[5], r_of(4), &mut rng, &[-2.2, 2.2], 3, 0.9, (0.25, 0.85), 0.3);
                spines(cfg, &mut ops, pts[5], pts[6], r_of(5), &mut rng, &[-2.2, 2.2], 2, 0.75, (0.15, 0.6), 0.3);
            } else {
                spines(cfg, &mut ops, pts[4], pts[5], r_of(4), &mut rng, &[-1.8, 1.8], 2, 1.1, (0.25, 0.85), 0.3);
                spines(cfg, &mut ops, pts[5], pts[6], r_of(5), &mut rng, &[-2.0, 2.0], 1, 1.0, (0.4, 0.6), 0.3);
            }
            let foot = pts[pts.len() - 1];
            ops.push(add(Ellipsoid(foot + v(0.0, 0.0, -0.05), v(0.62, 0.62, 0.42), M3::ID), 0.1)); // claw tuft / scopula
        }
    }
    let mut body = Field::from_ops(&ops, h, 0.8);
    // carapace sculpture: fovea, radial striae toward the coxae, radiating hair, a marginal line
    if let Some(top) = body.surface_point(ceph_c + v(0.0, 0.8, 0.0), UP, 40.0) {
        body.sub(Ellipsoid(top + v(0.0, 0.0, 0.15), v(0.75, 0.32, 0.32), M3::ID), 0.08); // transverse fovea
        for s in [-1.0, 1.0] {
            for [_, yaw, _, _] in hips {
                let a = (yaw * 0.85).to_radians();
                let Some(p1) = body.surface_point(ceph_c + v(0.0, 0.4, -0.6), v(s * a.cos() * 4.6, a.sin() * 4.6, 1.15), 40.0)
                else {
                    continue;
                };
                let p0 = top + v(s * 0.7, a.sin() * 0.4, -0.08);
                for (t0, t1, r) in [(0.0, 0.55, 0.2), (0.55, 0.85, 0.17)] {
                    let (q0, q1) = (p0 + (p1 - p0) * t0, p0 + (p1 - p0) * t1);
                    let out0 = body.surface_point(ceph_c + v(0.0, 0.4, -0.6), q0 - (ceph_c + v(0.0, 0.4, -0.6)), 40.0);
                    let out1 = body.surface_point(ceph_c + v(0.0, 0.4, -0.6), q1 - (ceph_c + v(0.0, 0.4, -0.6)), 40.0);
                    if let (Some(out0), Some(out1)) = (out0, out1) {
                        body.sub(Cone(out0 + v(0.0, 0.0, 0.1), out1 + v(0.0, 0.0, 0.1), r, r), 0.06);
                    }
                }
            }
        }
        let fov = top;
        let tufts = Noise3::new(0.6, seed + 11);
        let chair = |p: V3| {
            let th = (p[1] - fov[1]).atan2(p[0] - fov[0]);
            let rr = (p[0] - fov[0]).hypot(p[1] - fov[1]);
            let g = 0.5 + 0.5 * (44.0 * th + 2.0 * tufts.at(p)).sin();
            -amp * 0.9 * g * smoothstep(1.0, 2.2, rr) * smoothstep(ceph_c[2] - 0.5, ceph_c[2] + 1.0, p[2])
        };
        let lo = ceph_c - v(5.6, 6.6, 0.0);
        let hi = ceph_c + v(5.6, 6.6, 4.0);
        // carapace only (inside the dome's footprint, not the legs crossing over it), faded smoothly with distance from
        // the surface so later blends see a continuous field
        let dome = Ellipsoid(ceph_c + v(0.0, -0.5, 0.4), v(5.0, 6.5, 3.2), M3::ID);
        body.map_box(lo, hi, |p, d| d - smoothstep(0.7, 0.3, d.abs()) * smoothstep(0.0, -0.6, dome.at(p)) * chair(p));
    }
    // venter of the abdomen: epigastric furrow with a pair of book-lung opercula and their slits in
    // front of it, and a tracheal spiracle just ahead of the spinnerets
    if let Some(vb) = body.surface_point(abd_c + v(0.0, -4.0, 0.0), v(0.0, 0.0, -1.0), 40.0) {
        body.sub(Cone(vb + v(-2.3, 0.6, 0.05), vb + v(2.3, 0.6, 0.05), 0.22, 0.22), 0.08);
        for s in [-1.0, 1.0] {
            let op = vb + v(s * 1.6, -0.5, 0.0);
            body.add(Ellipsoid(op + v(0.0, 0.0, 0.12), v(1.05, 0.8, 0.25), M3::ID), 0.15);
            body.sub(Ellipsoid(op + v(s * 0.15, 1.0, -0.05), v(0.75, 0.16, 0.2), M3::ID), 0.05);
        }
    }
    if let Some(vs) = body.surface_point(abd_c + v(0.0, 4.5, -1.0), v(0.0, 0.15, -1.0), 40.0) {
        body.sub(Ellipsoid(vs + v(0.0, 0.0, -0.05), v(0.6, 0.16, 0.2), M3::ID), 0.05);
    }
    // eyes on the tubercle: anterior row of four small eyes, two large posterior medians
    // facing forward above them, and two posterior laterals set back on the top corners
    let hc = ceph_c + v(0.0, -3.4, 1.4);
    let eyes = vec![[0.3, -1.0, -0.1, 0.36], [0.72, -1.0, 0.02, 0.33], [0.55, -1.0, 0.62, 0.76], [1.25, -0.25, 1.15, 0.58]];
    for [ex, ey, ez, er] in eyes.iter().copied() {
        for s in [-1.0, 1.0] {
            let Some(p) = body.surface_point(hc, v(s * ex, ey, ez), 40.0) else { continue };
            let n = (p - hc) / (p - hc).len();
            body.add(Sphere(p - n * er * 0.85, er * 1.2), 0.18); // low black rim of the eye
            body.sub(Sphere(p + n * er * 0.15, er * 1.05), 0.06);
            body.add(Sphere(p - n * er * 0.4, cfg.r_feature(er)), 0.02); // domed lens set in it
        }
    }
    let m_body = body.to_solid()?;
    let top = m_body.bounding_box().ok_or("empty figure")?.max()[2] - hh;
    // ground layer: rocks and web strands
    let mut gops = Vec::new();
    for [x, y, rx, ry, rz] in
        [[-14.0, 11.0, 3.2, 2.6, 2.2], [15.5, 9.0, 2.6, 2.2, 1.8], [-6.0, -17.5, 2.0, 1.7, 1.4], [9.0, 18.0, 1.8, 1.5, 1.2]]
    {
        gops.push(add(
            Displace(
                Ellipsoid(v(x, y, hh - 0.4), v(rx, ry, rz), M3::ID),
                {
                    let n = Noise3::new(1.4, ((x * 10.0 + y) as i64).unsigned_abs() + 5);
                    move |p| 0.35 * n.at(p)
                },
                0.4,
            ),
            0.3,
        ));
    }
    let wr = cfg.r_haft(0.45);
    let hub = v(-11.5, 5.0, hh + 0.3);
    let mut spokes = [-30.0_f64, 20.0, 75.0, 130.0, 185.0, 235.0]
        .into_iter()
        .map(f64::to_radians)
        .collect::<Vec<_>>()
        .into_iter()
        .map(|t| hub + v(8.5 * t.cos(), 8.5 * t.sin(), 0.0))
        .collect::<Vec<_>>();
    for spp in spokes.iter_mut() {
        let k = ((r_top - 2.0) / spp[0].hypot(spp[1])).min(1.0);
        *spp = v(spp[0] * k, spp[1] * k, spp[2]);
        let spp = *spp;
        gops.push(add(Cone(hub, spp, wr, wr), 0.0));
    }
    for frac in [0.38, 0.68, 0.95] {
        for k in 0..spokes.len() - 1 {
            let p = hub + (spokes[k] - hub) * frac;
            let q = hub + (spokes[k + 1] - hub) * frac;
            gops.extend(bones::bezier_tube(p, (p + q) / 2.0 + (hub - (p + q) / 2.0) * 0.12, q, wr, wr, 5, 0.0));
        }
    }
    gops.push(add(Sphere(hub, 0.8), 0.2));
    let mut ground = Field::from_ops(&gops, cfg.vox(0.1), 0.6);
    ground.floor(hh - 0.7);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_body), &[("body_top", top)])
}
