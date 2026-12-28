//! Merrow, Large, 50 mm base: a brutish sea-ogre heaved up out of the surf on a twisting surge of water, its
//! heavy scaled fish tail arching behind through a swell, a barbed harpoon raised behind the right shoulder to
//! throw, the left hand clawing forward, its fanged, finned head roaring.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, interp, linspace, rot, v};
use crate::kits::common::arclen;
use crate::kits::limbs::FlatCone;
use crate::kits::parts::{Panel, membrane, polyline};
use crate::kits::pose::{Pose, Sides};
use crate::kits::{claws, fiend, pose};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

fn ss(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Overlapping fish scales as a displacement of the surface band round the tail polyline: rows of
/// `ncol` scales round the tail, alternate rows offset by half a scale, each scale rising from its
/// overlapped root to a curved free edge facing the tip, then dropping to the next row.
fn scales(f: &mut Field, pts: &[V3], rads: &[f64], amp: f64, l0: f64, ncol: f64, sl: f64) {
    let cum = arclen(pts);
    let total = cum[cum.len() - 1];
    f.ripple(0.7, |p| {
        let mut best = (f64::INFINITY, 0.0, 0, V3::default()); // distance, way along the tail, segment, offset from it
        for (i, w) in pts.windows(2).enumerate() {
            let (seg, ln) = (w[1] - w[0], cum[i + 1] - cum[i]);
            let t = ((p - w[0]).dot(seg) / (ln * ln)).clamp(0.0, 1.0);
            let off = p - (w[0] + seg * t);
            if off.len() < best.0 {
                best = (off.len(), cum[i] + t * ln, i, off);
            }
        }
        let (d, l, i, off) = best;
        let r = interp(l, &cum, rads);
        let w = ss((r + 0.45 - d) / 0.35) * ss((l - l0) / 1.5) * ss(total - 1.0 - l);
        let along = (pts[i + 1] - pts[i]).unit();
        let side = along.cross(UP).unit();
        let up = side.cross(along);
        let a = l / sl;
        let b = off.dot(up).atan2(off.dot(side)) / (2.0 * PI) * ncol + 0.5 * a.floor();
        let fb = b - b.floor() - 0.5;
        let saw = a + 1.1 * fb * fb;
        w * amp * (0.45 - (saw - saw.floor()).powf(1.3))
    });
}

/// Fin rays: ribs from root points to tip points, standing proud of a fin membrane.
fn rays(f: &mut Field, root_pts: &[V3], tip_pts: &[V3], r0: f64, r1: f64, k: f64) {
    for (a, b) in root_pts.iter().copied().zip(tip_pts.iter().copied()) {
        f.add(Cone(a, b, r0, r1), k);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 4545;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.15);
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let tt = cfg.pick(0.9, 1.0);
    let rray = cfg.pick(0.6, 0.7);
    let pose = Pose {
        scale: 1.7,
        pelvis: v(0.0, 1.0, zz(9.5)),
        pelvis_rot: v(12.0, 0.0, 10.0),
        chest_rot: v(14.0, 0.0, 12.0),
        head_rot: v(-14.0, 0.0, -12.0),
        span_mul: 1.15,
        head_scale: 1.0,
        ankle: Sides(v(-2.0, 3.0, zz(2.0)), v(2.0, 3.0, zz(2.0))),
        hand: Sides(v(-9.0, 5.5, zz(28.0)), v(8.0, -11.0, zz(17.5))),
        elbow_pole: Sides(v(-0.9, 0.5, -0.5), v(0.8, 0.2, -0.8)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let rp = jt.rp;
    let mut ops = pose::torso(&jt, 0.4, 1.2);
    let pp = |q: V3| jt.pelvis + rp * (q * s);
    // an ogre's gut: one heavy belly sagging over a lower roll, love handles, a smooth hip-to-tail taper
    ops.push(add(Ellipsoid(pp(v(0.0, -1.25, 2.35)), v(3.15, 2.55, 2.55) * s, rp), 2.0));
    ops.push(add(Ellipsoid(pp(v(0.0, -1.75, 1.05)), v(2.75, 2.0, 1.35) * s, rp * rot(-10.0, 0.0, 0.0)), 0.7));
    ops.push(add(Ellipsoid(pp(v(0.0, 0.3, -1.4)), v(2.55, 2.2, 2.3) * s, rp), 2.2));
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(pp(v(sx * 2.55, 0.35, 1.5)), v(1.1, 1.7, 1.05) * s, rp * rot(0.0, sx * 12.0, 0.0)), 1.0));
    }
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.15, false));
    }
    // the fish tail: from the hips down into the water and curling round behind to a raised fluke
    let tc = vec![pp(v(0.0, 0.2, -0.6)), v(1.0, 4.0, zz(2.6)), v(10.0, 12.0, zz(1.6)), v(14.0, 4.0, zz(9.0))];
    let tpts = linspace(0.0, 1.0, 34).map(|t| fiend::cubic(&tc, t)).collect::<Vec<_>>();
    let trad = linspace(0.0, 1.0, 34).map(|t| 3.4 * s * 0.55 * (1.0 - t) + 0.9 * t).collect::<Vec<_>>();
    for i in 0..33 {
        ops.push(add(Cone(tpts[i], tpts[i + 1], trad[i], trad[i + 1]), if i > 0 { 0.4 } else { 1.4 }));
    }
    // harpoon raised to throw: the right fist high behind the shoulder, the point aimed forward and up
    let h_r = jt.hand[-1.0];
    let hax = v(0.1, -0.85, 0.45).unit();
    let (hbb, ht) = (h_r - hax * 8.0, h_r + hax * 12.0);
    let rh = cfg.r_haft(0.6);
    ops.push(add(Cone(hbb, ht, rh, rh * 0.95), 0.0));
    let (fb, fd) = pose::fist(cfg, h_r, hax, v(-0.8, 0.3, 0.5).unit(), 1.7);
    ops.extend(fb);
    let (hb, hd) = pose::head(cfg, &jt, false, false, 1.25, false);
    let ppp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    let det = [hd, fd].into_iter().flatten().collect::<Vec<_>>();
    let mut hops = Vec::new();
    let wl = jt.wrist[1.0];
    claws::hand(cfg, &mut hops, wl, (jt.hand[1.0] - jt.elbow[1.0]).unit(), v(0.0, -0.2, -1.0), s * 1.2, 26.0, 34.0, 1.0, 18.0);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(46.0)), h);
    f.apply_ops(&ops);
    // skin: a mottled, pitted hide; scales down the tail (resin), replacing the rings
    let (nk, nk2) = (Noise3::new(1.4, seed), Noise3::new(0.45, seed + 1));
    f.ripple(0.6, |p| 0.07 * nk.at(p) + cfg.pick(0.035, 0.0) * nk2.at(p));
    scales(&mut f, &tpts, &trad, cfg.pick(0.16, 0.22), 3.5, 16.0, cfg.pick(1.15, 1.6));
    f.apply_each(&det);
    f.apply_each(&hops);
    let (hs, rhh) = (jt.hs, jt.rh);
    let ee = |q: V3, r: V3| Ellipsoid(ppp(q), r * hs, rhh);
    // head: heavy brow, a wide fanged maw, lidless bulging fish eyes, fin ears, crest fin, gills
    f.add(ee(v(0.0, -1.95, 0.5), v(1.5, 0.45, 0.4)), 0.3);
    f.add(ee(v(0.0, -1.55, -1.65), v(1.45, 1.0, 0.75)), 0.5); // jowls widening the jaw
    f.sub(ee(v(0.0, -2.15, -1.4), v(1.3, 0.55, 0.42)), 0.12); // the gaping maw
    f.sub(ee(v(0.0, -1.65, -1.4), v(0.95, 0.6, 0.34)), 0.15); // its throat
    for sx in [-1.0, 1.0] {
        let ec = ppp(v(sx * 0.78, -1.72, 0.0));
        let out = (rhh * v(sx * 0.75, -0.65, 0.05)).unit();
        f.sub(Sphere(ec, 0.48 * hs), 0.12); // socket
        f.add(Sphere(ec + out * 0.12 * hs, 0.4 * hs), 0.06); // bulging eyeball, set to the side
        if !cfg.fdm {
            f.add(Ring(ec + out * 0.42 * hs, out.unit(), 0.2 * hs, 0.06 * hs), 0.03); // iris rim
            f.sub(Sphere(ec + out * 0.56 * hs, 0.11 * hs), 0.03); // pupil
        }
        // tusks
        f.add(Cone(ppp(v(sx * 0.8, -2.05, -1.8)), ppp(v(sx * 1.0, -2.35, -0.75)), cfg.r_feature(0.28 * hs), cfg.tip(0.14)), 0.05);
    }
    for j in 0..7 {
        // rows of fangs round the maw
        let x = -1.0 + j as f64 / 3.0;
        let y = -2.4 + 0.25 * x * x;
        f.add(Cone(ppp(v(x, y, -1.02)), ppp(v(x * 0.96, y - 0.03, -1.38)), cfg.r_feature(0.12 * hs), cfg.tip(0.06)), 0.03);
        if x.abs() < 0.95 {
            f.add(
                Cone(ppp(v(x * 0.92, y + 0.1, -1.8)), ppp(v(x * 0.9, y + 0.07, -1.5)), cfg.r_feature(0.11 * hs), cfg.tip(0.06)),
                0.03,
            );
        }
    }
    for sx in [-1.0, 1.0] {
        let (a0, a1, b0) = (ppp(v(sx * 1.8, 0.0, 0.3)), ppp(v(sx * 3.2, 1.2, 1.2)), ppp(v(sx * 1.8, 0.6, -0.8)));
        let aa = polyline(&[a0, ppp(v(sx * 2.4, 0.4, 1.0)), a1]);
        let bb = polyline(&[b0, ppp(v(sx * 2.6, 1.2, -0.6)), a1]);
        // fin ears
        f.apply_ops(&membrane(&aa, &bb, Panel { t: tt, nu: 5, nv: 2, hint: v(sx, 0.0, 0.0), closed: true, ..Panel::default() }));
        rays(
            &mut f,
            &[0.15, 0.5, 0.85].into_iter().map(|t| a0 + (b0 - a0) * t).collect::<Vec<_>>(),
            &[aa(0.85), aa(0.97) * 0.5 + bb(0.97) * 0.5, bb(0.8)],
            cfg.r_feature(rray),
            cfg.r_feature(0.45),
            0.1,
        );
        for j in 0..3 {
            // gill slits
            f.sub(
                Cone(
                    jt.neck + rhh * (v(sx * 1.15, -0.6 + 0.35 * j as f64, 0.4) * s),
                    jt.neck + rhh * (v(sx * 1.2, -0.3 + 0.35 * j as f64, -0.4) * s),
                    0.12,
                    0.12,
                ),
                0.04,
            );
        }
    }
    let aa = polyline(&[ppp(v(0.0, -1.4, 1.9)), ppp(v(0.0, 0.0, 2.6)), ppp(v(0.0, 1.6, 2.2))]);
    let bb = polyline(&[ppp(v(0.0, -1.2, 3.0)), ppp(v(0.0, 0.3, 3.8)), ppp(v(0.0, 1.6, 2.2))]);
    // crest fin
    f.apply_ops(&membrane(&aa, &bb, Panel { t: tt, nu: 6, nv: 2, hint: v(1.0, 0.0, 0.0), closed: true, ..Panel::default() }));
    rays(
        &mut f,
        &[0.1, 0.3, 0.5, 0.7].into_iter().map(|u| aa(u)).collect::<Vec<_>>(),
        &[0.15, 0.35, 0.55, 0.75].into_iter().map(|u| bb(u)).collect::<Vec<_>>(),
        cfg.r_feature(rray),
        cfg.r_feature(0.45),
        0.1,
    );
    // barnacles on the shoulders
    for sx in [-1.0, 1.0] {
        for _ in 0..6 {
            let d = (v(sx * 0.6, rng.uniform(-0.3, 0.6), 1.0) + rng.normal3(0.0, 1.0) * 0.2).unit();
            if let Some(tp) = f.surface_point(jt.sh[sx], d, 6.0) {
                f.add(Cone(tp - d * 0.2, tp + d * 0.5, cfg.r_feature(0.45), cfg.r_feature(0.32)), 0.1);
                f.sub(Sphere(tp + d * 0.6, cfg.r_feature(0.2)), 0.03);
            }
        }
    }
    // one long rayed dorsal fin down the tail, scalloped between the rays
    let (ia, ib) = (8, 25);
    let (mut ups, mut tops) = (Vec::new(), Vec::new());
    for i in ia..ib + 1 {
        let tg = (tpts[(i + 1).min(33)] - tpts[i - 1]).unit();
        let sd = tg.cross(UP).unit();
        let up = sd.cross(tg).unit();
        let hfin = 2.4 * (PI * (i as f64 - ia as f64) / (ib as f64 - ia as f64)).sin().powf(0.7) + 0.2;
        ups.push(tpts[i] + up * trad[i] * 0.8);
        tops.push(tpts[i] + up * (trad[i] + hfin) + tg * 0.6);
    }
    let (aa, bb) = (polyline(&ups), polyline(&tops));
    f.apply_ops(&membrane(&aa, &bb, Panel { t: tt, nu: 18, nv: 2, scallop: 0.0, hint: UP, ..Panel::default() }));
    for j in (1..ups.len() - 1).step_by(2) {
        f.add(Cone(ups[j], tops[j] + (tops[j] - ups[j]) * 0.08, cfg.r_feature(rray), cfg.r_feature(0.45)), 0.1);
        if (j + 1) < ups.len() - 1 {
            // scallop between the rays
            f.sub(Sphere(tops[j + 1] + (tops[j + 1] - ups[j + 1]) * 0.22, 0.6), 0.1);
        }
    }
    // the fluke: two broad rayed lobes forked round a notch
    let end = tpts[tpts.len() - 1];
    let te = (tpts[tpts.len() - 1] - tpts[tpts.len() - 3]).unit();
    let sd = te.cross(UP).unit();
    let notch = end + te * 1.5 + v(0.0, 0.0, 0.2);
    for sg in [-1.0, 1.0] {
        let tip = end + te * 3.0 + sd * sg * 3.9 + v(0.0, 0.0, 1.8);
        let aa = polyline(&[end, end + te * 0.9 + sd * sg * 2.0 + v(0.0, 0.0, 0.7), tip]);
        let bb = polyline(&[notch, notch + (tip - notch) * 0.5 + te * 0.35, tip]);
        f.apply_ops(&membrane(&aa, &bb, Panel { t: tt, nu: 5, nv: 3, hint: UP, ..Panel::default() }));
        rays(
            &mut f,
            &vec![end; 4],
            &[bb(0.05), bb(0.35), bb(0.65), aa(0.9)].into_iter().map(|q| end + (q - end) * 0.9).collect::<Vec<_>>(),
            cfg.r_feature(rray),
            cfg.r_feature(0.45),
            0.1,
        );
    }
    // harpoon head: binding, barbed iron point; rope coil trailing from the butt
    for j in 0..5 {
        f.add(Ring(ht - hax * (0.4 + 0.35 * j as f64), hax.unit(), rh + 0.08, cfg.r_feature(0.2)), 0.03);
    }
    f.add(Cone(ht, ht + hax * 3.4, rh * 1.6, cfg.tip(0.18)), 0.1);
    let hsd = hax.cross(UP).unit();
    for sg in [-1.0, 1.0] {
        f.add(Cone(ht + hax * 1.6, ht + hax * 0.2 + hsd * sg * 1.3, cfg.r_feature(0.4), cfg.tip(0.16)), 0.06);
    }
    let mut prev = hbb;
    for j in 0..14 {
        // rope hanging from the butt in a loose coil
        let a = 2.0 * PI * j as f64 / 10.0;
        let q = hbb + v(1.0 * a.cos() - 1.0, 1.0 * a.sin(), -0.45 * j as f64);
        f.add(Cone(prev, q, cfg.r_feature(0.42), cfg.r_feature(0.42)), 0.15);
        prev = q;
    }
    // kelp hanging from the haft and the reaching forearm, swaying, with flat blades
    let mut hangs = vec![h_r + hax * 4.0, h_r - hax * 3.0];
    let (el, wr) = (jt.elbow[1.0], jt.wrist[1.0]);
    for t in [0.45] {
        let q0 = el + (wr - el) * t;
        let sp = f.surface_point(q0, v(0.0, 0.2, -1.0), 4.0);
        hangs.push(sp.map_or(q0, |sp| sp));
    }
    for (n, q) in hangs.iter().copied().enumerate() {
        // each a flat ribbon twisting as it hangs, the tip fraying to a point
        let ph = rng.uniform(0.0, 2.0 * PI);
        let mut prev = q;
        let nseg = if n < 2 { 6 } else { 4 };
        for j in 0..nseg {
            let nxt = prev + v(0.45 * (ph + j as f64 * 1.1).sin(), 0.35 * (ph + j as f64 * 0.9).cos(), -0.9);
            let side = v((ph + 0.7 * j as f64).cos(), (ph + 0.7 * j as f64).sin(), 0.0);
            let w1 = if j == nseg - 1 { 0.45 } else { 0.85 };
            f.add(FlatCone::new(prev, nxt, 0.85, w1, tt, side).rounded(0.3), 0.15);
            prev = nxt;
        }
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    let head_top = jt.crown[2] - hh; // under the crest fin
    let m_fig = f.to_solid()?;
    // the reef: a water sheet, breaking surf rolling out from the merrow with curling, foaming crests
    // and flung spray, foam collars where the body and tail cut the water, rocks with barnacles, a starfish
    let mut gops = vec![add(Ellipsoid(v(0.6, 2.5, zz(0.0)), v(11.0, 10.0, 0.7), M3::ID), 0.0)];
    let c0 = [0.6, 2.0];
    for (j, [r, t0, span, hc0]) in [[8.5, 0.5, 4.2, 2.5], [13.0, 1.4, 3.8, 2.1], [17.5, 2.3, 3.3, 1.7]].into_iter().enumerate() {
        let nn = (r * span / 0.75) as usize;
        let (mut l1s, mut l2s) = (Vec::new(), Vec::new());
        for kk in 0..nn {
            let t = t0 + span * kk as f64 / (nn as f64 - 1.0);
            let p = v(c0[0] + r * t.cos(), c0[1] + 0.85 * r * t.sin(), zz(0.0));
            let nrm = v(t.cos(), 0.85 * t.sin(), 0.0).unit();
            let tg = UP.cross(nrm);
            let fade = (PI * kk as f64 / (nn as f64 - 1.0)).sin().powf(0.6);
            let hc = (hc0 + 0.3 * (3.0 * t + j as f64).sin()) * fade + 0.25;
            let rw = M3([tg, nrm, UP]);
            gops.push(add(Ellipsoid(p - nrm * 0.8 + v(0.0, 0.0, 0.1), v(1.0, 2.3, hc), rw), 0.8)); // wave body: a broad swell
            let l1 = p + nrm * 0.45 + v(0.0, 0.0, hc * 0.92);
            let l2 = p + nrm * (0.7 + 1.0 * fade) + v(0.0, 0.0, hc * (0.92 - 0.5 * fade));
            l1s.push(l1);
            l2s.push(l2);
            gops.push(add(Cone(l1, l2, cfg.r_feature(0.5), cfg.r_feature(0.42)), 0.2)); // the curl
            let fr = rng.uniform(0.85, 1.15) * (0.55 + 0.45 * fade); // a continuous lumpy band of foam along the crest
            gops.push(add(
                Ellipsoid(
                    l1 + rng.normal3(0.0, 1.0).zip(v(0.15, 0.15, 0.08), |a, b| a * b),
                    v(0.95 * fr, 0.6 * fr, 0.45 * fr),
                    rw,
                ),
                0.3,
            ));
            if kk % 3 == 0 {
                // foam lace on the water behind the crest
                let fl = p - nrm * rng.uniform(1.6, 2.8) + tg * rng.uniform(-0.6, 0.6);
                gops.push(add(Ellipsoid(fl + v(0.0, 0.0, 0.55), v(rng.uniform(0.9, 1.6), 0.35, 0.25), rw), 0.2)); // streak
            }
        }
        for (aaa, b) in l1s.windows(2).map(|w| (w[0], w[1])) {
            gops.push(add(Cone(aaa, b, cfg.r_feature(0.5), cfg.r_feature(0.5)), 0.25));
        }
        for (aaa, b) in l2s.windows(2).map(|w| (w[0], w[1])) {
            gops.push(add(Cone(aaa, b, cfg.r_feature(0.42), cfg.r_feature(0.42)), 0.2));
        }
    }
    // the surge: a twisting column of water heaving the merrow up, foam and spray where it meets the body
    let top = tpts[2];
    let cb = v(0.6, 2.5, zz(0.0));
    let ct = v(top[0], top[1], top[2] - 0.6);
    let nfl = Noise3::new(1.0, seed + 5);
    gops.push(add(
        Displace(Cone(cb, ct, 5.6, trad[2] * 1.05), move |p: V3| 0.35 * nfl.at(v(p[0] * 0.9, p[1] * 0.9, p[2] * 0.22)), 0.4),
        1.2,
    ));
    let mut rings = vec![(ct + v(0.0, 0.0, -0.2), trad[2] + 0.2, 1.0), (cb + v(0.0, 0.0, 0.7), 5.8, 0.6)];
    let ilo = (0..34).min_by(|&i, &j| (tpts[i][2] - trad[i]).total_cmp(&(tpts[j][2] - trad[j]))).unwrap(); // where the tail dips back into the sea
    let bot = tpts[ilo][2] - trad[ilo];
    if bot > zz(0.3) {
        let sw = v(tpts[ilo][0], tpts[ilo][1], zz(0.0));
        gops.push(add(Ellipsoid(sw, v(3.4, 3.4, bot - zz(0.0) + 0.7), M3::ID), 0.8)); // the swell lifting under it
        rings.push((v(sw[0], sw[1], bot + 0.2), trad[ilo] * 0.8 + 0.3, 0.8));
    }
    for (cc, rr, sp) in rings.iter().copied() {
        for kk in 0..14 {
            // foam collar and spray
            let a = 2.0 * PI * kk as f64 / 14.0 + rng.uniform(-0.1, 0.1);
            let dv = v(a.cos(), a.sin(), 0.0);
            let q = cc + dv * rr;
            gops.push(add(Sphere(q, rng.uniform(0.5, 0.8)), 0.3));
            if kk % 2 == 0 {
                let tq = q + dv * 0.6 * sp + v(0.0, 0.0, rng.uniform(0.9, 1.7) * sp);
                gops.push(add(Cone(q, tq, cfg.r_feature(0.42), cfg.r_feature(0.33)), 0.1));
                gops.push(add(Sphere(tq, cfg.r_feature(0.4)), 0.05));
            }
        }
    }
    for (c, r) in [([-14.0, -10.0], 2.6), ([-17.0, -4.0], 1.8), ([13.0, -13.0], 2.0)] {
        let rc = v(c[0], c[1], zz(0.6));
        gops.push(add(Ellipsoid(rc, v(r * 1.2, r, r * 0.8), M3::ID), 0.4));
        for _ in 0..4 {
            // barnacles
            let d = v(rng.uniform(-1.0, 1.0), rng.uniform(-1.0, 1.0), 0.9).unit();
            let bp = rc + d.zip(v(r * 1.2, r, r * 0.8), |a, b| a * b) * 0.95;
            gops.push(add(Cone(bp - d * 0.2, bp + d * 0.45, cfg.r_feature(0.45), cfg.r_feature(0.33)), 0.08));
            gops.push(sub(Sphere(bp + d * 0.55, cfg.r_feature(0.2)), 0.03));
        }
    }
    let sc = v(-14.0, -10.2, zz(2.55));
    for j in 0..5 {
        // a starfish on a rock
        let a = 2.0 * PI * j as f64 / 5.0;
        gops.push(add(Cone(sc, sc + v(1.4 * a.cos(), 1.4 * a.sin(), 0.1), 0.45, 0.22), 0.1));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.12), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
