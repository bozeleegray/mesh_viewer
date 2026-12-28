//! Water Elemental (new monster, #661), Large, 50 mm base. A great surge of living water rising out
//! of a pool: a column of water twists up from the pool, narrowing above the surface and swelling
//! into a broad chest and shoulders. At the top the water rolls up and forward into a breaking crest
//! that curls over the face like a hood, its lip throwing spray. Beneath the crest, a face: hollow
//! eyes and a wide mouth in the smooth water. Two arms of water reach forward, the right a heavy fist
//! of water, the left an open hand that breaks into spray. Swirl lines run up the body, with bubbles
//! rising inside the surface. Base: a pool with ripple rings, two wet stones and a fish leaping from
//! the water. Engraved HP 114 (SRD 5.1 Water Elemental).
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{interp, linspace, rot, v, M3, UP, V3};
use crate::kits::elemental::{catmull, rock, seg_frame, tube_ops, CurlSheet, Vortex};
use crate::kits::pose::Sides;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, cuts, rod, Cone, Ellipsoid, Field, Func, Sphere};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    const SEED: u64 = 64;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let hs = cfg.vox(0.14);
    let (_, h, _) = base_dims(DIAM);
    let g = h + 0.1;
    let pool_r = 20.5;
    // pool surface
    let pool_z = h + 0.9;
    let radius = move |z: f64| {
        let t = z - pool_z;
        // closes inside the chest, no ledge
        let close = ((g + 22.0 - z) / 5.0).clamp(0.0, 1.0).sqrt();
        (4.6 + 7.0 * (-t / 2.0).exp() + 2.4 * ((t - 6.0) / 12.0).clamp(0.0, 1.0).powf(1.3)) * close
    };
    let axis = move |z: f64| {
        let t = ((z - g) / 20.0).clamp(0.0, 1.0);
        (-0.8 * (t * 2.0).sin(), t)
    };
    let nz = Noise3::new(3.0, SEED);
    let column = Vortex {
        z: (g - 0.8, g + 22.0),
        radius,
        axis,
        lobes: 5.0,
        amp: move |_: f64, z: f64| 0.07 * ((g + 22.0 - z) / 6.0).clamp(0.0, 1.0),
        twist: 0.2,
        noise: move |p: V3| nz.at(p),
        namp: 0.2,
        rmax: 12.5,
        lip: 0.6,
    };
    let mut ops = vec![add(column, 0.0)];
    // the pool: a disc with ripple rings and a rounded edge
    let pool = move |p: V3| {
        let r = p[0].hypot(p[1]);
        let top = p[2] - (pool_z + 0.22 * (r * 1.25).sin() * (1.0 - r / pool_r).clamp(0.0, 1.0).sqrt());
        let (side, k) = (r - pool_r, 0.8);
        let e = if top + k > 0.0 && side + k > 0.0 { (top + k).hypot(side + k) - k } else { top.max(side) };
        e.max(h - 1.0 - p[2])
    };
    ops.push(add(Func(pool, v(-pool_r, -pool_r, h - 1.0), v(pool_r, pool_r, pool_z + 0.4)), 1.0));
    // chest, shoulders, the rising back of the wave
    ops.push(add(Ellipsoid(v(-0.6, 1.6, g + 21.5), v(7.0, 5.4, 6.0), rot(-10.0, 0.0, 0.0)), 2.2));
    ops.push(add(Ellipsoid(v(-0.6, 0.8, g + 26.5), v(8.6, 5.4, 3.8), rot(-12.0, 0.0, 0.0)), 1.8));
    let sh = Sides(v(-8.4, 0.2, g + 27.0), v(7.4, 1.2, g + 26.6));
    for (_, c) in sh.both() {
        ops.push(add(Ellipsoid(c, v(3.3, 3.2, 3.0), M3::ID), 1.4));
    }
    // head under the crest
    let hc = v(-0.4, -1.8, g + 30.2);
    ops.push(add(Ellipsoid(hc, v(3.6, 3.6, 4.0), rot(-8.0, 0.0, 0.0)), 1.6));
    // breaking crest: a sheet of water rising up the back and curling forward over the head into a barrel, its lip
    // tapering and dropping toward the sides; (y, z) and the half thickness
    let prof = [
        (4.6, g + 22.0),
        (5.6, g + 29.5),
        (4.2, g + 35.6),
        (0.8, g + 39.2),
        (-3.2, g + 39.8),
        (-6.6, g + 38.0),
        (-8.0, g + 35.0),
        (-7.2, g + 32.6),
        (-5.4, g + 32.0),
    ]
    .map(|(y, z)| v(0.0, y, z));
    let th = [2.8, 2.4, 2.0, 1.6, 1.25, 1.0, 0.8, fp(0.62, 0.66), fp(0.55, 0.6)];
    // a tongue: narrow root, wide curl
    let halfw = |u: f64| 2.8 + 3.8 * (PI * (u * 0.8).clamp(0.0, 1.0)).sin();
    // smooth the profile: no facets on the sheet
    let sm = catmull(&prof, 6);
    let at = linspace(0.0, 1.0, prof.len()).collect::<Vec<_>>();
    let line = sm.iter().zip(linspace(0.0, 1.0, sm.len())).map(|(q, u)| [q[1], q[2], interp(u, &at, &th)]).collect();
    ops.push(add(CurlSheet::new(line, halfw, fp(0.2, 0.1), -0.4, 1.0), 1.0));
    let lip = v(-0.4, -8.0, g + 35.0);
    let mut f = Field::from_ops(&ops, hs, 3.0);
    // flow grooves along the back of the crest, following the curl
    let ps = catmull(&prof[..7], 5);
    // three irregular flow lines following the curl (not an even tread), each starting at a different
    // height and drifting sideways as it rises
    for (xo, i0, drift) in [(-2.8, 1, 0.5), (0.2, 3, -0.4), (2.6, 2, 0.7)] {
        let mut gp = Vec::new();
        for i in (i0..(ps.len() - 2)).step_by(2) {
            let xo_i = xo + drift * (i as f64 - i0 as f64) / ps.len() as f64;
            let tg = (ps[i + 1] - ps[i - 1]).unit();
            // outward normal of the profile
            let nout = v(0.0, tg[2], -tg[1]);
            let q = f.surface_point(ps[i] + v(-0.4 + xo_i, 0.0, -0.1 * xo_i * xo_i) - nout * 0.2, nout, 6.0);
            if let Some(q) = q {
                gp.push(q);
            }
        }
        if gp.len() >= 3 {
            f.apply_each(&cuts(tube_ops(&gp, fp(0.2, 0.3), fp(0.42, 0.55), 12, 0.3, 0.6)));
        }
    }
    // streaming ripples over the crest: noise drawn out along the curl, fading toward the body
    let nc = Noise3::new(1.0, SEED + 17);
    let height = fp(0.12, 0.05);
    f.ripple(0.6, |p| {
        let near = ((p[2] - (g + 32.0)) / 3.0).clamp(0.0, 1.0) * ((p[1] + 9.5) / 2.0).clamp(0.0, 1.0);
        height * near * nc.at(v(p[0] / 0.45, p[1] / 2.2, p[2] / 2.2))
    });

    // arms of water reaching forward
    let ar = [sh[-1.0] + v(-0.6, -0.6, 0.0), v(-12.4, -4.0, g + 25.0), v(-13.8, -9.4, g + 22.0), v(-13.0, -13.0, g + 20.4)];
    let al = [sh[1.0] + v(0.6, -0.6, 0.0), v(11.6, -3.4, g + 26.4), v(13.0, -9.0, g + 27.4), v(12.6, -12.4, g + 28.0)];
    f.apply_each(&tube_ops(&ar, 2.9, 2.2, 6, 0.9, 1.0));
    f.apply_each(&tube_ops(&al, 2.7, 1.8, 6, 0.9, 1.0));
    // surges of water swelling along each arm
    for (arm, r0, ts) in [(ar, 2.9, [0.3, 0.68]), (al, 2.7, [0.35, 0.72])] {
        let cs = catmull(&arm, 6);
        for t in ts {
            let i = (t * (cs.len() as f64 - 1.0)) as usize;
            let tg = (cs[(i + 1).min(cs.len() - 1)] - cs[i.saturating_sub(1)]).unit();
            let M3([along, across, up]) = seg_frame(cs[i] - tg, cs[i] + tg, UP);
            f.add(Ellipsoid(cs[i], v(r0 * 0.95, r0 * 0.95, r0 * 1.5), M3([across, up, along])), 0.9);
        }
    }
    let fist = v(-12.8, -14.6, g + 20.0);
    f.add(Ellipsoid(fist, v(2.8, 2.7, 2.5), M3::ID), 0.9);
    let mut rng0 = Rng::new(SEED + 3);
    // surface currents spiralling down each arm into the body
    for arm in [ar, al] {
        let cs = catmull(&arm, 6);
        for ph in [0.0, PI] {
            let mut gp = Vec::new();
            for i in 1..(cs.len() - 1) {
                let M3([_, u, vs]) = seg_frame(cs[i - 1], cs[i + 1], UP);
                let a = ph + 0.22 * i as f64;
                let d = u * a.cos() + vs * a.sin();
                let q = f.surface_point(cs[i], d, 6.0);
                if let Some(q) = q {
                    gp.push(q);
                }
            }
            if gp.len() >= 3 {
                f.apply_each(&cuts(tube_ops(&gp, fp(0.35, 0.5), fp(0.2, 0.3), 8, 0.25, 1.0)));
            }
        }
    }
    // a splash crown thrown up round the fist of water
    let fd = (fist - ar[ar.len() - 2]).unit();
    let M3([_, fu, fv]) = seg_frame(fist - fd, fist, UP);
    // a coronet: a thin flaring wall of water round the knuckles, breaking into short points
    for j in 0..16 {
        let a = TAU * j as f64 / 16.0;
        let rd = fu * a.cos() + fv * a.sin();
        let b0 = fist + fd * 1.0 + rd * 2.3;
        let mid = b0 + (rd * 0.7 + fd * 1.0).unit() * 0.8;
        let tip = mid + (rd * 1.0 + fd * 0.5).unit() * (0.5 + 0.5 * (j % 2) as f64 + rng0.uniform(0.0, 0.3));
        f.add(Cone(b0, mid, 0.62, 0.52), 0.35);
        f.add(Cone(mid, tip, 0.52, cfg.r_haft(0.45)), 0.15);
    }
    let hand = v(12.4, -14.0, g + 28.4);
    f.add(Ellipsoid(hand, v(2.2, 1.6, 2.0), rot(20.0, 0.0, 0.0)), 0.8);
    let mut rng = Rng::new(SEED);
    // the open hand breaking into spray: short splayed jets
    for i in 0..5 {
        let a = (-60.0 + 30.0 * i as f64).to_radians();
        let d = v(0.5 * a.sin(), -0.6, 0.7 * a.cos()).unit();
        let b = hand + d * 1.4;
        f.add(Cone(b, b + d * (3.0 + rng.uniform(0.0, 1.0)), 0.75, cfg.r_haft(0.5)), 0.3);
    }

    // face
    let fc = hc + v(0.0, -3.5, 0.0);
    for sx in [-1.0, 1.0] {
        f.sub(Ellipsoid(fc + v(sx * 1.4, 0.2, 0.6), v(1.0, 1.2, 0.8), M3::ID), 0.4);
    }
    f.sub(Ellipsoid(fc + v(0.0, 0.1, -2.2), v(1.6, 1.3, 1.1), M3::ID), 0.5);
    // brow
    f.add(Ellipsoid(fc + v(0.0, 0.5, 1.7), v(3.0, 0.9, 0.8), M3::ID), 0.6);

    // foam fingers along the lip, and directional jets ending in droplets on short stalks
    for xo in linspace(-4.2, 4.2, 9) {
        let q = lip + v(xo, 0.4, -0.1 * xo * xo);
        let d = v(xo * 0.08 + rng0.uniform(-0.1, 0.1), -0.7, -0.6).unit();
        let ln = 1.3 + 0.9 * rng0.unit();
        let m = q + d * ln;
        // curling down and back under the lip
        let d2 = (d + v(0.0, 0.5, -0.8)).unit();
        f.add(Cone(q, m, 0.6, 0.5), 0.25);
        f.add(Cone(m, m + d2 * ln * 0.6, 0.5, cfg.r_haft(0.45)), 0.12);
    }
    for (j, xo) in [-3.6, -1.2, 1.4, 3.8].into_iter().enumerate() {
        let q = lip + v(xo, 0.2, 0.6 - 0.1 * xo * xo);
        let d = v(xo * 0.12, -1.0, 0.25 + 0.1 * (j % 2) as f64).unit();
        let jet = q + d * 2.4;
        f.add(Cone(q, jet, 0.7, cfg.r_haft(0.45)), 0.25);
        let stalk = jet + d * 1.5;
        f.add(rod(jet, stalk, cfg.r_haft(0.45)), 0.04);
        f.add(Sphere(stalk + d * 0.4, fp(0.5, 0.6)), 0.05);
    }

    // swirl lines and bubbles up the body
    for j in 0..4 {
        let a0 = j as f64 * PI / 2.0 + 0.4;
        let mut pts = Vec::new();
        for t in linspace(0.0, 1.0, 7) {
            let z = pool_z + 1.5 + 11.5 * t;
            let a = a0 + 2.4 * t;
            let (cx, cy) = axis(z);
            let rr = radius(z);
            pts.push(v(cx + (rr - 0.1) * a.cos(), cy + (rr - 0.1) * a.sin(), z));
        }
        f.apply_each(&cuts(tube_ops(&pts, fp(0.45, 0.6), 0.12, 5, 0.25, 0.6)));
    }
    let mut bub = Vec::new();
    // fewer, smaller bubbles, half sunk into the surface
    for _ in 0..6 {
        let z = pool_z + 2.0 + rng.uniform(0.0, 20.0);
        let a = rng.uniform(0.0, TAU);
        let o = v(0.0, 0.0, z);
        let q = f.surface_point(o, v(a.cos(), a.sin(), 0.0), 16.0);
        if let Some(q) = q {
            bub.push((q - v(a.cos(), a.sin(), 0.0) * 0.28, rng.uniform(0.32, 0.4)));
        }
    }
    for (q, r) in bub.iter().copied() {
        f.add(Sphere(q, fp(r, r + 0.2)), 0.12);
    }
    f.floor(h - 0.6);
    let m_body = f.to_solid()?;

    // in the pool: two wet stones and a fish leaping
    let mut gops = Vec::new();
    for (x, y, rx, ry, rz) in [(-15.5, 9.5, 2.6, 2.2, 1.8), (16.0, 8.0, 2.0, 1.7, 1.5)] {
        gops.push(add(rock(v(x, y, pool_z - 0.2), v(rx, ry, rz), M3::ID, (x * 7.0 + y).abs() as u64 + 9, 0.35, 2.2), 0.3));
    }
    // a fish leaping from a splash: laterally flattened body, forked tail, dorsal and pectoral fins
    let sp0 = v(14.0, -4.0, pool_z + 0.2);
    let spine = catmull(
        &[v(15.2, -6.0, pool_z + 2.6), v(16.4, -9.0, pool_z + 4.0), v(17.0, -12.2, pool_z + 3.4), v(17.0, -14.0, pool_z + 2.2)],
        8,
    );
    // the water it leaves by
    gops.extend(tube_ops(&[sp0, v(14.6, -5.0, pool_z + 1.4), spine[0]], 0.8, 0.6, 4, 0.3, 1.0));
    // splash crown where it broke the surface
    for j in 0..8 {
        let a = TAU * j as f64 / 8.0;
        let b0 = sp0 + v(1.4 * a.cos(), 1.4 * a.sin(), 0.0);
        gops.push(add(Cone(b0, b0 + v(0.5 * a.cos(), 0.5 * a.sin(), 1.2 + 0.3 * (j % 2) as f64), 0.55, cfg.r_haft(0.45)), 0.2));
    }
    let nseg = spine.len() - 1;
    for i in 0..nseg {
        let t = (i as f64 + 0.5) / nseg as f64;
        let (a1, bs) = (spine[i], spine[i + 1]);
        let tg = (bs - a1).unit();
        let lat = tg.cross(UP).unit();
        let hz = 1.35 * (PI * (0.12 + 0.8 * t)).sin() + 0.3;
        let hw = (0.55 * hz).max(fp(0.45, 0.55));
        gops.push(add(Ellipsoid((a1 + bs) / 2.0, v((bs - a1).len() * 0.9 + 0.3, hz, hw), seg_frame(a1, bs, lat)), 0.6));
    }
    let (tail, head) = (spine[0], spine[spine.len() - 1]);
    let tg0 = (spine[1] - spine[0]).unit();
    let lat0 = tg0.cross(UP).unit();
    let up0 = lat0.cross(tg0);
    // forked tail
    for sgn in [-1.0, 1.0] {
        let d = (-tg0 * 0.8 + up0 * sgn * 0.6).unit();
        gops.push(add(Ellipsoid(tail + d * 1.2, v(1.3, 0.55, fp(0.33, 0.5)), seg_frame(tail, tail + d, lat0)), 0.2));
    }
    let mid = spine[nseg / 2];
    let tgm = (spine[nseg / 2 + 1] - spine[nseg / 2 - 1]).unit();
    let latm = tgm.cross(UP).unit();
    let upm = latm.cross(tgm);
    // dorsal fin
    gops.push(add(
        Ellipsoid(mid + upm * 1.5 - tgm * 0.4, v(1.3, 0.8, fp(0.32, 0.5)), seg_frame(mid, mid + (tgm - upm * 0.4).unit(), latm)),
        0.2,
    ));
    let tgh = (spine[spine.len() - 1] - spine[spine.len() - 3]).unit();
    let lath = tgh.cross(UP).unit();
    let uph = lath.cross(tgh);
    // pectoral fins
    for sgn in [-1.0, 1.0] {
        let q = head - tgh * 1.8 + lath * sgn * 0.6 - uph * 0.4;
        let d = (-tgh + lath * sgn * 0.6 - uph * 0.5).unit();
        gops.push(add(Ellipsoid(q + d * 0.6, v(0.9, 0.45, fp(0.3, 0.5)), seg_frame(q, q + d, uph)), 0.15));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.12), 0.8);
    for sgn in [-1.0, 1.0] {
        // eyes
        ground.sub(Sphere(head - tgh * 0.7 + lath * sgn * 0.62 + uph * 0.25, 0.28), 0.05);
    }
    // mouth
    ground.sub(rod(head + tgh * 0.2 - uph * 0.15 - lath * 0.45, head + tgh * 0.2 - uph * 0.15 + lath * 0.45, 0.16), 0.05);
    ground.floor(h - 0.7);
    let base = textured_base(DIAM, Style::Rocky, SEED, cfg)?;
    figure(Manifold::batch_union(&[base, ground.to_solid()?, m_body]), &[])
}
