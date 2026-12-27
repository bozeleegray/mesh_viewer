//! Ningyo, Medium, 25 mm base: the human fish of Japanese folklore, not a beautiful mermaid but a great
//! carp-like fish with a human face (sometimes a monkey's mouth and a few teeth), whose flesh grants long life
//! and whose capture brings storms and misfortune. It lies half-beached on the rocks of a cove, caught in a
//! fisherman's line, its body arched, tail fin raised, its pale, unsettlingly human face turned toward the
//! viewer with a wide, toothy mouth; a fishing basket and the net's cork floats lie on the stones.
//!
//! Built directly as one signed-distance field in the 25 mm frame: a carp-like body (deep belly, tapering tail
//! stock, overlapping scale rows, lateral line, dorsal, pectoral, pelvic and anal fins with rays, a forked tail
//! fin), a human face on the front of the head (brow, closed-lipped wide mouth with teeth, nose, eyes with lids,
//! ears like gill flaps, a few strands of hair), barbels; a coiled net rope and cork floats;
//! wet cove rocks and a basket.
//!
//! Base (rocky): a cove.
//!
//! Folklore creature (no SRD statistics).
//!
//! Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
use crate::bases::{base_dims, Style};
use crate::geom::{linspace, v, M3, UP, V3};
use crate::kits::figure::{flat_ellipse, on_base};
use crate::kits::undead::{even, spline};
use crate::noise::Noise3;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 3636;
    let (_, hh, r_top) = base_dims(DIAM);
    let rf = |r| cfg.r_feature(r);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 14.0), cfg.vox(0.07));
    let nz = Noise3::new(0.8, SEED);
    let g = hh + 0.2;
    // cove rocks
    for (x, y, a, b, c) in
        [(-3.5, 2.0, 5.0, 3.5, 1.6), (4.0, 1.0, 4.0, 3.2, 1.3), (0.0, 5.0, 6.0, 3.0, 1.2), (-6.0, -4.5, 2.2, 1.8, 0.9)]
    {
        f.add(Displace(Ellipsoid(v(x, y, g), v(a, b, c), M3::ID), |p: V3| 0.25 * nz.at(p), 0.28), 0.8);
    }
    // the carp-like body along a curved spine, arched, tail raised
    let sp = spline(
        &[v(-1.5, -3.6, g + 2.6), v(-1.0, -0.5, g + 3.3), v(0.5, 2.5, g + 3.4), v(2.2, 4.8, g + 4.6), v(3.6, 6.2, g + 6.6)],
        5,
    );
    let n = sp.len();
    let prof = (0..n)
        .map(|i| i as f64)
        .map(|i| 2.1 * (PI * (0.12 + i / (n as f64 - 1.0) * 0.86).min(0.98)).sin().powf(0.8) + 0.45)
        .collect::<Vec<_>>();
    // deep, laterally flattened body as ellipsoid slices
    for i in 0..(n - 1) {
        let c = (sp[i] + sp[i + 1]) / 2.0;
        let d = (sp[i + 1] - sp[i]).unit();
        let side = d.cross(UP).unit();
        let up = side.cross(d).unit();
        let r = 0.5 * (prof[i] + prof[i + 1]);
        f.add(Ellipsoid(c, v(r * 0.72, (sp[i + 1] - sp[i]).len() * 0.7 + 0.3, r), M3([side, d, up])), 0.6);
    }
    let fp = |a, b| cfg.pick(a, b);
    let mut fr = Vec::new(); // a frame at each spine point: along, side, up
    for i in 0..n {
        let d = (sp[(i + 1).min(n - 1)] - sp[i.saturating_sub(1)]).unit();
        let side = d.cross(UP).unit();
        fr.push((d, side, side.cross(d).unit()));
    }
    // a point on the body's skin at spine point i, angle ang up from the side
    let surf = |i: usize, ang: f64, sx: f64, lift: f64| {
        let (_, side, up) = fr[i];
        let r = prof[i];
        let q = side * sx * r * 0.72 * ang.cos() + up * r * ang.sin();
        let nrm = (side * sx * ang.cos() / 0.72 + up * ang.sin()).unit();
        (sp[i] + q + nrm * lift, nrm)
    };
    // overlapping rounded carp scales in offset rows, shrinking toward the tail, each lifting at its trailing edge
    for i in 2..(n - 3) {
        let sc = 0.45 + 0.55 * prof[i] / prof.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let step = 0.42 / sc;
        for k in (-4..5).map(f64::from) {
            let ang = (k + 0.5 * (i % 2) as f64) * step * 0.55;
            if ang.abs() > 1.25 {
                continue;
            }
            for sx in [-1.0, 1.0] {
                let (p, nrm) = surf(i, ang, sx, -0.02);
                let d = fr[i].0;
                let tng = nrm.cross(d).unit();
                let tilt = (nrm + d * 0.28).unit(); // trailing edge lifted, so each scale overlaps the next
                f.add(
                    Ellipsoid(p - d * 0.12 * sc, v(0.72 * sc, 0.6 * sc, fp(0.3, 0.34)), M3([tng.cross(tilt).unit(), tng, tilt])),
                    0.08,
                );
            }
        }
    }
    // lateral line
    for sx in [-1.0, 1.0] {
        f.add(even(&(2..n - 3).map(|i| surf(i, 0.0, sx, 0.12).0).collect::<Vec<_>>(), fp(0.13, 0.2)), 0.04);
    }
    // fins with raised rays and scalloped trailing edges
    let ft = fp(0.36, 0.48);
    let fin = |f: &mut Field, root: V3, d: V3, up: V3, l: f64, w: f64, rays: i32| {
        let nn = d.cross(up).unit();
        f.add(flat_ellipse(root + d * l * 0.5, d, up, nn, l * 0.5, w * 0.6, ft), 0.15);
        for j in (0..rays).map(f64::from) {
            let a_ = (j - (f64::from(rays - 1)) / 2.0) / (f64::from(rays - 1)).max(1.0);
            let tip = root + d * l * (0.92 - 0.25 * a_ * a_) + up * a_ * w * 1.0;
            for sg in [-1.0, 1.0].into_iter().filter(|_| !cfg.fdm) {
                // ray
                f.add(even(&[root + nn * sg * ft * 0.8, tip + nn * sg * ft * 0.8 - d * 0.2], fp(0.14, 0.22)), 0.04);
            }
            // scallop between this ray and the next
            if j < f64::from(rays - 1) && !cfg.fdm {
                let a2 = (j + 0.5 - (f64::from(rays - 1)) / 2.0) / (f64::from(rays - 1)).max(1.0);
                let q = root + d * l * (1.0 - 0.25 * a2 * a2) + up * a2 * w * 1.0 + d * 0.15;
                f.sub(Sphere(q, 0.22 * w), 0.05);
            }
        }
    };
    // a carp's long dorsal fin, running down the back, tallest at the front
    let (i0, i1) = ((n as f64 * 0.3) as usize, (n as f64 * 0.78) as usize);
    for i in i0..i1 {
        let t = (i as f64 - i0 as f64) / (i1 as f64 - i0 as f64);
        let h = 2.2 * (1.0 - 0.65 * t) + 0.3;
        let (d, side, up) = fr[i];
        let base = sp[i] + up * prof[i] * 0.9;
        let seg = (sp[(i + 1).min(n - 1)] - sp[i]).len();
        f.add(
            flat_ellipse(base + up * h * 0.45 - d * 0.25 * h, (up - d * 0.5).unit(), d, side, h * 0.55, seg * 0.75 + 0.25, ft),
            0.12,
        );
        if i % 2 == 0 {
            for sg in [-1.0, 1.0] {
                // ray
                f.add(
                    even(
                        &[base + side * sg * ft * 0.8, base + (up - d * 0.5).unit() * h * 0.95 + side * sg * ft * 0.8],
                        fp(0.14, 0.22),
                    ),
                    0.04,
                );
            }
        }
    }
    for sx in [-1.0, 1.0] {
        // pectoral
        fin(&mut f, sp[4] + v(sx * 1.2, 0.0, -0.9), v(sx * 1.0, 0.5, -0.6).unit(), v(0.0, 1.0, 0.0), 2.2, 0.9, 5);
    }
    fin(&mut f, sp[n - 6] + v(0.0, 0.0, -prof[n - 6] * 0.9), v(0.0, 0.6, -1.0).unit(), v(0.0, 1.0, 0.0), 1.6, 0.7, 4); // anal
    let tail_root = sp[sp.len() - 1];
    let td = (sp[sp.len() - 1] - sp[sp.len() - 3]).unit();
    // forked tail fin raised
    for s in [-1.0, 1.0] {
        fin(&mut f, tail_root, (td + v(0.0, 0.0, 0.8 * s) + v(0.0, 0.0, 0.3)).unit(), v(1.0, 0.0, 0.0), 3.4, 1.3, 6);
    }
    // the human face, enlarged and eerie: sunken cheeks, deep eyes, a wide lipless mouth of monkey-like teeth
    let hc = sp[0] + v(0.0, -0.4, 0.15);
    let sf = 1.3;
    let fp_ = |v_: V3| hc + v_ * sf;
    f.add(Ellipsoid(hc, v(1.6, 1.4, 1.75) * sf, M3::ID), 0.5);
    let fy = -1.35;
    f.add(Ellipsoid(fp_(v(0.0, fy + 0.3, 0.75)), v(1.1, 0.32, 0.32) * sf, M3::ID), 0.15); // brow
    for sx in [-1.0, 1.0] {
        let e = fp_(v(sx * 0.55, fy + 0.3, 0.32));
        f.sub(Ellipsoid(e, v(0.4, 0.32, 0.3) * sf, M3::ID), 0.06); // deep socket
        f.add(Sphere(e + v(0.0, 0.15, 0.0) * sf, 0.24 * sf), 0.02); // small, too-human eye
        f.add(Ellipsoid(e + v(0.0, -0.02, 0.26) * sf, v(0.42, 0.2, 0.15) * sf, M3::ID), 0.04); // heavy lid

        // sunken cheek
        f.sub(Ellipsoid(fp_(v(sx * 0.85, fy + fp(0.45, 0.3), -0.5)), v(0.42, fp(0.3, 0.2), 0.45) * sf, M3::ID), 0.15);
        f.add(Ellipsoid(fp_(v(sx * 0.95, fy + 0.4, -0.05)), v(0.35, 0.22, 0.22) * sf, M3::ID), 0.1); // sharp cheekbone

        // gill-flap ear
        f.add(
            flat_ellipse(fp_(v(sx * 1.45, 0.4, -0.1)), v(0.0, 1.0, 0.0), UP, v(sx * 1.0, 0.0, 0.0), 0.6 * sf, 0.9 * sf, ft),
            0.1,
        );
        // barbel
        f.add(
            Tube::new(
                &spline(&[fp_(v(sx * 0.75, -1.2, -0.85)), fp_(v(sx * 1.3, -1.4, -1.35)), fp_(v(sx * 1.45, -1.0, -1.9))], 2),
                &[&vec![fp(0.3, 0.5); 4][..], &vec![rf(0.28).max(0.28)][..]].concat(),
                false,
            ),
            0.06,
        );
    }
    f.add(Cone(fp_(v(0.0, fy + 0.2, 0.2)), fp_(v(0.0, fy - 0.1, -0.2)), 0.16 * sf, 0.22 * sf), 0.08); // small flat nose
    let mc = fp_(v(0.0, fy + 0.3, -0.72));
    let mouth = linspace(-1.1, 1.1, 7).map(|x| mc + v(x, 0.06 * x.abs(), 0.12 * (x / 1.1).powi(2)) * sf).collect::<Vec<_>>();
    // wide lipless mouth
    f.sub(
        Tube::new(
            &mouth,
            &[0.2, 0.28, 0.32, 0.33, 0.32, 0.28, 0.2].into_iter().map(|r_| r_ * sf * fp(1.0, 0.85)).collect::<Vec<_>>(),
            false,
        ),
        0.03,
    );
    // rows of small, square, monkey-like teeth, upper and lower
    for (row, dz) in [(0, 0.16), (1, -0.16)] {
        // each row as one solid bar: single teeth are too small to print
        if cfg.fdm {
            f.add(Cuboid(mc + v(0.0, 0.18, dz * 1.2) * sf, v(0.75, 0.26, 0.2) * sf, 0.06, M3::ID), 0.03);
            continue;
        }
        f.add(Cuboid(mc + v(0.0, 0.24, dz * 1.3) * sf, v(0.8, 0.24, 0.24) * sf, 0.06, M3::ID), 0.03); // gum behind them
        for x in linspace(-0.7, 0.7, 6 - row) {
            f.add(Cuboid(mc + v(x, 0.18, dz) * sf, v(0.12, 0.24, 0.16) * sf, 0.04, M3::ID), 0.03);
        }
    }
    // lank strands of hair on the crown
    for j in (0..6).map(f64::from) {
        let p0 = fp_(v(-0.75 + 0.3 * j, 0.3, 1.6));
        f.add(even(&spline(&[p0, p0 + v(0.1, 1.0, 0.2), p0 + v(0.2, 2.0, -0.5)], 2), rf(0.2)), 0.05);
    }
    let head_top = sp.iter().copied().map(|p| p[2]).fold(f64::NEG_INFINITY, f64::max) + 3.4 - hh;
    // a fine fishing net draped over the back half of the body, knotted at every crossing, its edge falling to the rocks
    let nr = fp(0.16, 0.24);
    let (ia, ib) = ((n as f64 * 0.5) as usize, (n as f64 * 0.85) as usize);
    for fam in [-1.0, 1.0] {
        for k in (-6..7).map(f64::from) {
            let mut line = Vec::new();
            for i in ia..ib {
                let ang = 0.35 * k + fam * 0.33 * (i - ia) as f64;
                if -0.45 < ang && ang < PI + 0.45 {
                    let (q, _) =
                        surf(i, if ang < PI / 2.0 { ang } else { PI - ang }, if ang < PI / 2.0 { 1.0 } else { -1.0 }, 0.22);
                    line.push(q);
                } else if line.len() > 1 {
                    f.add(even(&line, nr), 0.03);
                    line = Vec::new();
                }
            }
            if line.len() > 1 {
                f.add(even(&line, nr), 0.03);
            }
        }
    }
    for i in ia..ib {
        for k in -12i32..13 {
            let ang = 0.175 * k as f64;
            if (k + (i - ia) as i32) % 2 == 0 && -0.4 < ang && ang < PI + 0.4 && (i - ia) % 2 == 0 {
                let (q, _) = surf(i, if ang < PI / 2.0 { ang } else { PI - ang }, if ang < PI / 2.0 { 1.0 } else { -1.0 }, 0.24);
                // knot
                f.add(Sphere(q, fp(0.2, 0.28)), 0.03);
            }
        }
    }
    // coiled net rope, cork floats, a tide pool with seaweed, and a fisherman's gaff
    let rope = linspace(0.0, 4.0 * PI, 40)
        .map(|t| v(-6.0 + 1.0 * t.cos(), -1.0 + 1.0 * t.sin(), g + 0.35 + 0.12 * t))
        .collect::<Vec<_>>();
    f.add(even(&rope, fp(0.36, 0.5)), 0.08);
    for (x, y) in [(-6.8, -2.5), (6.2, 3.4), (-5.4, -6.0), (3.6, 7.6)] {
        // cork floats
        f.add(Ellipsoid(v(x, y, g + 0.5), v(0.7, 0.5, 0.45), M3::ID), 0.15);
    }
    let pc = [5.4, -4.6];
    // rock rim of the pool
    f.add(Displace(Ellipsoid(v(pc[0], pc[1], g + 0.1), v(3.4, 2.6, 0.9), M3::ID), |p: V3| 0.15 * nz.at(p), 0.18), 0.4);
    f.sub(Ellipsoid(v(pc[0], pc[1], g + 0.75), v(2.6, 1.9, 0.55), M3::ID), 0.2); // the hollow
    f.add(Ellipsoid(v(pc[0], pc[1], g + 0.25), v(2.6, 1.9, 0.38), M3::ID), 0.1); // still water, below the rim
    for rr in [0.6, 1.2] {
        // ripples
        f.add(Ring(v(pc[0] - 0.4, pc[1] + 0.2, g + 0.63), UP, rr, fp(0.14, 0.22)), 0.04);
    }
    let sw_t = fp(0.3, 0.46);
    // seaweed draped over the rocks
    for (sx_, sy, a_) in [(-2.0, 3.5, 20f64), (2.5, -1.8, -40.0), (-4.6, -3.5, 70.0), (4.0, 2.0, 120.0)] {
        let b0 = v(sx_, sy, g + 0.6);
        let d = v(a_.to_radians().cos(), a_.to_radians().sin(), 0.0);
        let sd = v(-d[1], d[0], 0.0);
        let pts = (0..6)
            .map(f64::from)
            .map(|k| b0 + d * (0.7 * k) + sd * 0.35 * (1.7 * k).sin() + v(0.0, 0.0, 0.2 * k.sin()))
            .collect::<Vec<_>>();
        for k in 0..5 {
            let u = (pts[k + 1] - pts[k]).unit();
            if cfg.fdm {
                f.add(Ellipsoid((pts[k] + pts[k + 1]) / 2.0, v(0.6, 0.5, 0.5), M3([u, UP.cross(u).unit(), UP])), 0.15);
            } else {
                // frond
                f.add(
                    flat_ellipse((pts[k] + pts[k + 1]) / 2.0, u, UP.cross(u).unit(), UP, 0.55, 0.42 - 0.04 * k as f64, sw_t),
                    0.1,
                );
            }
        }
    }
    let g0 = v(-7.4, 3.6, g + 0.5);
    let g1 = v(-1.2, 8.6, g + 0.9);
    f.add(Cone(g0, g1, fp(0.3, 0.5), fp(0.3, 0.5)), 0.06); // the gaff's pole
    let gh = spline(&[g1, g1 + v(0.7, 0.6, 0.2), g1 + v(1.4, 0.3, 0.6), g1 + v(1.2, -0.4, 0.8)], 3);
    f.add(even(&gh, fp(0.28, 0.5)), 0.05); // iron hook
    f.add(Cone(gh[gh.len() - 1], gh[gh.len() - 1] + v(-0.3, -0.4, 0.1), fp(0.26, 0.4), rf(0.15)), 0.03); // its point
    Ok(Built { info: vec![("head_top", head_top)], ..on_base(cfg, f, DIAM, Style::Rocky, SEED)?.into() })
}
