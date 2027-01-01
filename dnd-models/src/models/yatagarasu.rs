//! Yatagarasu, Medium, 25 mm base: the three-legged crow of Japanese myth, the sun's messenger sent by the
//! gods to guide the first emperor through the mountains of Kumano. It perches on a crag, three legs gripping
//! the rock, wings half-raised, beak open in a cry, against a great sun disc with rays, a sacred rope with paper
//! streamers tied round the crag below.
use crate::bases::{base_dims, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::common::{flat_ellipse, on_base};
use crate::kits::undead::{even, spline};
use crate::noise::Noise3;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 1313;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 21.5), cfg.vox(0.075));
    let nz = Noise3::new(0.9, SEED);
    let g = h + 0.2;
    let rock = |p: V3| 0.3 * nz.at(v(p[0], p[1], p[2] * 0.7));

    // the crag
    f.add(Displace(Cone(v(0.0, 0.8, g - 0.5), v(0.3, 0.6, g + 6.0), 5.5, 2.6), &rock, 0.35), 0.8);
    f.add(Displace(Ellipsoid(v(-4.5, 2.5, g + 1.0), v(3.0, 2.5, 2.0), M3::ID), &rock, 0.35), 0.8);
    f.add(Displace(Ellipsoid(v(4.0, -2.0, g + 0.8), v(2.4, 2.0, 1.6), M3::ID), &rock, 0.35), 0.8);
    // crag top
    let ct = g + 7.4;
    // sacred shimenawa rope round the crag: two strands twisted together, with large zigzag shide streamers
    let n2 = 72;
    let ts = linspace(0.0, TAU, n2 + 1).collect::<Vec<_>>();
    let ctr = ts
        .iter()
        .copied()
        .map(|t: f64| v(4.35 * t.cos(), 0.8 + 3.85 * t.sin(), g + 3.2 + 0.25 * (2.0 * t).sin()))
        .collect::<Vec<_>>();
    // two twisted strands leave a crevice too fine for FDM: one thick rope with twist rings
    if cfg.fdm {
        f.add(even(&ctr, 0.62), 0.1);
        for i in (0..n2).step_by(3) {
            f.add(Ring(ctr[i], (ctr[i + 1] - ctr[i]).unit(), 0.6, 0.26), 0.05);
        }
    }
    if !cfg.fdm {
        for ph in [0.0, PI] {
            let mut strand = Vec::new();
            for (i, t) in ts.iter().copied().enumerate() {
                let out = v(t.cos(), t.sin(), 0.0).unit();
                let w = 7.0 * t + ph;
                strand.push(ctr[i] + out * 0.3 * w.cos() + v(0.0, 0.0, 0.3 * w.sin()));
            }
            f.add(even(&strand, 0.42), 0.08);
        }
    }
    let st_t = fp(0.28, 0.46);
    // zigzag paper streamers on the front
    for t in [-2.2_f64, -1.55, -0.9, -0.25] {
        let p = v(4.75 * t.cos(), 0.8 + 4.25 * t.sin(), g + 2.9);
        let out = v(t.cos(), t.sin(), 0.0).unit();
        let tan = v(-out[1], out[0], 0.0);
        let mut z = p;
        for k in 0..4 {
            let (a, b) = (z, z + v(0.0, 0.0, -0.62) + tan * (if k % 2 == 0 { 0.5 } else { -0.5 }));
            f.add(Cuboid((a + b) / 2.0 + out * 0.1, v(0.55, st_t, 0.36), 0.05, M3([tan, out, UP])), 0.05);
            z = b;
        }
    }

    // the sun disc behind: concentric rings and a ring of flat flames
    // set back clear of the wingtips
    let sc = v(0.0, 6.3, ct + 7.0);
    let yn = v(0.0, 1.0, 0.0);
    f.add(flat_ellipse(sc, v(1.0, 0.0, 0.0), UP, yn, 5.2, 5.2, 0.45), 0.2);
    // rim
    f.add(Ring(sc + v(0.0, -0.35, 0.0), yn.unit(), 5.0, 0.38), 0.08);
    // concentric rings on the face
    for (rr, tr) in [(3.7, fp(0.28, 0.42)), (2.4, fp(0.28, 0.42)), (1.2, fp(0.3, 0.42))] {
        f.add(Ring(sc + v(0.0, -0.45, 0.0), yn.unit(), rr, tr), 0.05);
    }
    // boss
    f.add(Sphere(sc + v(0.0, -0.2, 0.0), 0.75), 0.1);
    // small flame tongues between the rings
    for j in 0..24 {
        let a = j as f64 * 2.0 * PI / 24.0 + 0.13;
        let d = v(a.cos(), 0.0, a.sin());
        let tg = v(-a.sin(), 0.0, a.cos());
        let c = sc + d * 3.05 + v(0.0, -0.42, 0.0);
        f.add(
            flat_ellipse(
                c,
                (d + tg * 0.5).unit(),
                yn.cross((d + tg * 0.5).unit()).unit(),
                yn,
                0.5,
                if !cfg.fdm { 0.2 } else { 0.3 },
                if !cfg.fdm { 0.12 } else { 0.2 },
            ),
            0.04,
        );
    }
    let zcap = g + 21.0;
    let fl_t = fp(0.3, 0.46);
    // rays as flat, kinked flames
    for j in 0..16 {
        let a = j as f64 * 2.0 * PI / 16.0;
        let d = v(a.cos(), 0.0, a.sin());
        let tg = v(-a.sin(), 0.0, a.cos());
        let l = if j % 2 == 0 { 2.4 } else { 1.5 };
        let base = sc + d * 4.9;
        let mid = base + d * l * 0.55 + tg * 0.35;
        let tip = mid + d * l * 0.5 - tg * 0.25;
        if tip[2] > (zcap - 0.2) {
            continue;
        }
        for (p0, p1, w) in [(base, mid, 0.65), (mid, tip, 0.4)] {
            let u = (p1 - p0).unit();
            if cfg.fdm {
                f.add(
                    Ellipsoid((p0 + p1) / 2.0, v((p1 - p0).len() * 0.6 + 0.1, w + 0.1, 0.6), M3([u, yn.cross(u).unit(), yn])),
                    0.1,
                );
            } else {
                f.add(flat_ellipse((p0 + p1) / 2.0, u, yn.cross(u).unit(), yn, (p1 - p0).len() * 0.6 + 0.1, w, fl_t), 0.08);
            }
        }
    }
    // post from the crag
    f.add(Cone(v(0.0, 4.2, ct - 2.6), sc - v(0.0, 0.0, 4.8), 0.8, 0.8), 0.3);
    let head_top = zcap.min(sc[2] + 7.2) - h;

    // the crow
    let feather = |p: V3| 0.03 * nz.at(p * 4.0);
    let bc = v(0.0, 0.3, ct + 3.2);
    let rb = rot(-25.0, 0.0, 0.0);
    // body
    f.add(Displace(Ellipsoid(bc, v(1.9, 2.6, 2.0), rb), &feather, 0.04), 0.5);
    let bb = bc + v(0.0, -1.2, 0.9);
    let br = v(1.7, 1.4, 1.7);
    // deep breast
    f.add(Ellipsoid(bb, br, M3::ID), 0.6);
    // smooth overlapping breast feathers, each with a sheen ridge down its middle
    for row in 0..(if !cfg.fdm { 5 } else { 0 }) {
        let el = (38.0 - 17.0 * row as f64).to_radians();
        for i in -3..4 {
            let az = (i as f64 + 0.5 * (row % 2) as f64) * 0.36;
            let q = v(az.sin() * el.cos(), -az.cos() * el.cos(), el.sin());
            let p = bb + q.zip(br, |a, b| a * b);
            let n1 = q.zip(br, |a, b| a / b).unit();
            let tv = (v(0.0, 0.0, -1.0) - n1 * v(0.0, 0.0, -1.0).dot(n1)).unit();
            let tu = tv.cross(n1);
            let rfs = M3([tu, tv, n1]);
            f.add(Ellipsoid(p + tv * 0.15 + n1 * 0.02, v(0.5, 0.42, fp(0.15, 0.2)), rfs), fp(0.05, 0.12));
            if !cfg.fdm {
                f.add(Ellipsoid(p + tv * 0.18 + n1 * 0.12, v(0.11, 0.33, 0.08), rfs), 0.03);
            }
        }
    }
    let hc = bc + v(0.0, -1.6, 3.0);
    // neck
    f.add(Cone(bc + v(0.0, -0.9, 1.6), hc + v(0.0, 0.4, -0.5), 1.2, 0.95), 0.5);
    // head
    f.add(Ellipsoid(hc, v(1.1, 1.25, 1.05), M3::ID), 0.3);
    // upper beak
    f.add(Cone(hc + v(0.0, -0.9, 0.15), hc + v(0.0, -2.8, -0.15), 0.55, rf(0.24)), 0.15);
    // lower beak, open in a cry
    f.add(Cone(hc + v(0.0, -0.9, -0.35), hc + v(0.0, -2.3, -0.95), 0.4, rf(0.22)), 0.12);
    // nasal bristles
    f.add(Ellipsoid(hc + v(0.0, -0.9, 0.35), v(0.5, 0.3, 0.2), M3::ID), 0.1);
    for sx in [-1.0, 1.0] {
        let e = hc + v(sx * 0.85, -0.45, 0.3);
        f.add(Sphere(e, 0.3), 0.03);
        f.sub(Sphere(e + v(sx * 0.2, -0.05, 0.0), 0.17), 0.02);
    }
    let head_top = (head_top + h).max(hc[2] + 1.1) - h;
    let wt = fp(0.3, 0.6);
    // wings half-raised: a continuous leading edge, layered coverts, long separated primaries
    for sx in [-1.0, 1.0] {
        let sh = bc + v(sx * 1.6, -0.3, 1.2);
        let el = sh + v(sx * 1.8, 0.35, 1.7);
        let wr = sh + v(sx * 3.5, 0.9, 2.8);
        let lead = spline(&[sh, el, wr], 4);
        // leading edge
        f.add(
            Tube::new(
                &lead,
                &(0..lead.len())
                    .map(|i| (0.75 - 0.35 * i as f64 / (lead.len() as f64 - 1.0)).max(fp(0.3, 0.52)))
                    .collect::<Vec<_>>(),
                false,
            ),
            0.35,
        );
        let span = (wr - sh).unit();
        let cd = v(0.0, 0.45, -1.0);
        // chord: down and back from the leading edge
        let cd = (cd - span * cd.dot(span)).unit();
        let nw = span.cross(cd).unit() * sx;
        let lw = (wr - sh).len();
        // layered plates leave slits too thin for FDM: one solid web with a scalloped trailing edge
        if cfg.fdm {
            f.add(Ellipsoid((sh + wr) / 2.0 + cd * 1.7, v(lw / 2.0 + 0.4, 2.2, 0.62), M3([span, cd, nw])), 0.3);
            for i in 0..5 {
                f.add(
                    Ellipsoid(sh + (wr - sh) * ((i as f64 + 0.5) / 5.0) + cd * 3.4, v(0.75, 0.75, wt), M3([span, cd, nw])),
                    0.2,
                );
            }
        } else {
            // wing web under the coverts
            f.add(flat_ellipse((sh + wr) / 2.0 + cd * 1.1, span, cd, nw, lw / 2.0 + 0.3, 1.3, wt), 0.3);
        }
        // layered coverts
        if !cfg.fdm {
            for (row, (off, nfe, aa, bb)) in [(0.55, 6, 0.55, 0.42), (1.35, 5, 0.75, 0.5)].into_iter().enumerate() {
                for i in 0..nfe {
                    let t = (i as f64 + 0.5) / nfe as f64;
                    let p = sh + (wr - sh) * t + cd * off + nw * (0.12 + 0.12 * (1.0 - row as f64));
                    f.add(flat_ellipse(p, cd, span, nw, aa, bb, wt), 0.06);
                }
            }
        }
        let ns = cfg.choose(5, 0);
        // secondaries hanging from the forearm
        for i in 0..ns {
            let t = (i as f64 + 0.5) / ns as f64;
            let root = sh + (wr - sh) * (0.15 + 0.75 * t) + cd * 1.2;
            let d = (cd + span * 0.15 * t).unit();
            let l = 2.3 + 0.2 * i as f64;
            f.add(flat_ellipse(root + d * l * 0.5, d, nw.cross(d).unit(), nw, l * 0.5, 0.42, wt), 0.06);
        }
        // long primaries fanned from the wrist, separated like fingers
        for j in 0..cfg.choose(5, 4) {
            let ang = (10.0 + cfg.choose(17, 22) as f64 * j as f64).to_radians();
            let d = (span * ang.cos() + cd * ang.sin()).unit();
            let l = 4.6 - 0.25 * j as f64;
            let root = wr - span * 0.2;
            let side = nw.cross(d).unit();
            // rounded feather: a flat-cut rim is too thin at its edge for FDM
            if cfg.fdm {
                f.add(Cuboid(root + d * l * 0.5, v(l * 0.5, 0.62, 0.56), 0.52, M3([d, side, nw])), 0.1);
            } else {
                f.add(flat_ellipse(root + d * l * 0.5, d, side, nw, l * 0.5, 0.4, wt), 0.05);
            }
        }
    }
    // fanned tail
    for j in 0..7 {
        let a = (-36.0 + 12.0 * j as f64).to_radians();
        let d = v(a.sin(), a.cos(), -0.5);
        let root = bc + v(0.0, 2.2, -1.0);
        if cfg.fdm {
            let u1 = d.unit();
            let vs = v(a.cos(), -a.sin(), 0.0);
            f.add(Ellipsoid(root + u1 * 1.5, v(1.7, 0.55, 0.6), M3([u1, vs, u1.cross(vs).unit()])), 0.15);
        } else {
            f.add(
                flat_ellipse(root + d.unit() * 1.5, d.unit(), v(a.cos(), -a.sin(), 0.0), v(0.0, 0.45, 0.9), 1.7, 0.42, wt),
                0.1,
            );
        }
    }
    // three scaly legs, spread so all three read from the front: the third leg stands forward in the middle

    // highest solid point of the crag under (x, y), so every foot stands on the surface
    let rock_top = |f: &Field, x: f64, y: f64| {
        let node = |a: usize, x: f64| ((x - f.lo[a]) / f.h).round() as usize;
        let (i, j, height) = (node(0, x), node(1, y), |k: usize| f.lo[2] + f.h * k as f64);
        (0..f.n[2]).rev().find(|&k| height(k) < ct + 1.2 && f.d[(i * f.n[1] + j) * f.n[2] + k] < 0.0).map_or(ct, height)
    };
    for (_, (lx, ly, fx, fy)) in
        [(-1.0, -0.2, -1.55, 0.1), (1.0, -0.2, 1.55, 0.1), (0.0, -0.9, 0.0, -1.05)].into_iter().enumerate()
    {
        let hip = bc + v(lx * 0.8, ly, -1.5);
        let mut ft = v(fx, 0.3 + fy, 0.0);
        ft[2] = rock_top(&f, fx, 0.3 + fy - 0.6).max(rock_top(&f, fx, 0.3 + fy)) + 0.2;
        let knee = (hip + ft) / 2.0 + v(lx * 0.25, -0.35, 0.1);
        f.add(Tube::new(&[hip, knee, ft + v(0.0, 0.0, 0.3)], &[cfg.pick(0.48, 0.52), cfg.pick(0.36, 0.5), cfg.pick(0.3, 0.5)], false), 0.2);
        for z in linspace(0.45, 0.9, 3) {
            let p = knee + (ft - knee) * z;
            f.add(Ring(p, (ft - knee).unit(), cfg.pick(0.32, 0.5), if rf(0.1) == 0.1 { 0.1 } else { 0.15 }), 0.02);
        }
        // three toes forward, one back
        for a in [-35.0_f64, 0.0, 35.0, 180.0] {
            let r = a.to_radians();
            let d = v(r.sin(), -r.cos(), 0.0);
            let tip = ft + d * 1.1 + v(0.0, 0.0, -0.25);
            f.add(Tube::new(&[ft, ft + d * 0.7, tip], &[fp(0.26, 0.45), fp(0.24, 0.42), rf(0.18)], false), 0.05);
        }
    }
    figure(on_base(cfg, f, DIAM, Style::Rocky, SEED)?, &[("head_top", head_top)])
}
