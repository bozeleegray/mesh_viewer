//! Flesh Golem, Medium, 25 mm base: a hulking patchwork brute stitched together from corpses, lurching
//! forward out of a laboratory, the right fist swinging low, the bigger borrowed left arm reaching
//! out, a broken manacle and chain swinging from its wrist.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::kits::monster::num::Cells;
use crate::kits::orc::scar;
use crate::kits::pose;
use crate::kits::pose::{Pose, Sides};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Stitched seam ringing a limb: rays out from c (inside the limb) round the axis.
fn ring(cfg: &Cfg, f: &mut Field, c: V3, axis: V3, n: usize) {
    let a = axis.unit();
    let u = a.cross(v(0.3, 0.2, 1.0)).unit();
    let vv = a.cross(u);
    let rays = linspace(0.0, 2.0 * PI, n).map(|t| (c, u * t.cos() + vv * t.sin())).collect::<Vec<_>>();
    scar(cfg, f, &rays, 0.12);
}

/// Flat-ended cylinder from a to b of radius r (a Func-free capped cylinder via Cone-like bbox).
fn cyl(a: V3, b: V3, r: f64) -> impl Prim {
    let (a, b) = (a, b);
    let ax = b - a;
    let ll = ax.len();
    let n = ax / ll;
    let fn_ = move |p: V3| {
        let (px, py, pz) = (p[0] - a[0], p[1] - a[1], p[2] - a[2]);
        let t = px * n[0] + py * n[1] + pz * n[2];
        let rad = (px * px + py * py + pz * pz - t * t).max(0.0).sqrt();
        let (dr, dz) = (rad - r, (t - 0.5 * ll).abs() - 0.5 * ll);
        dr.max(dz).min(0.0) + (dr.max(0.0).powi(2) + dz.max(0.0).powi(2)).sqrt()
    };
    let e = r + 0.1;
    Func(fn_, a.min(b) - V3::splat(e), a.max(b) + V3::splat(e))
}

/// A big reaching, grasping hand: a broad palm, four separated three-jointed fingers fanned apart and
/// curled toward the palm, an opposed thumb, knuckles and nails.
fn grasping_hand(cfg: &Cfg, c: V3, fwd: V3, palm: V3, s: f64, spread_deg: f64, curl: V3) -> Vec<Op> {
    let f = fwd.unit();
    let pn = (palm - f * palm.dot(f)).unit();
    let sd = pn.cross(f);
    let c = c;
    let rr = cfg.pick(0.31, 0.58);
    let mut ops = vec![add(Ellipsoid(c, v(0.95, 0.45, 0.85) * s, M3([sd, pn, f])), 0.2 * s)];
    let rot_ = |vv: V3, axis: V3, deg: f64| {
        let axis = axis.unit();
        let a = deg.to_radians();
        vv * a.cos() + axis.cross(vv) * a.sin() + axis * axis.dot(vv) * (1.0 - a.cos())
    };
    for i in 0..4 {
        let x = (-0.66 + 0.44 * i as f64) * s;
        let mut d = rot_(f, pn, (i as f64 - 1.5) * spread_deg); // fanned apart
        let mut p = c + sd * x + f * 0.75 * s;
        ops.push(add(Sphere(p - pn * 0.1 * s, rr * 1.25), 0.08)); // knuckle
        let lens = v(0.55, 0.42, 0.32);
        for (j, (ln, cu)) in lens.0.into_iter().zip(curl.0.into_iter()).enumerate() {
            d = rot_(d, d.cross(pn), -cu); // curl toward the palm
            let q = p + d * ln * s * (1.0 - 0.06 * (i as f64 - 1.5).abs());
            ops.push(add(Cone(p, q, rr * (1.12 - 0.04 * j as f64), rr * (1.08 - 0.04 * j as f64)), 0.05));
            p = q;
        }
        if !cfg.fdm {
            ops.push(add(Ellipsoid(p - pn * 0.1, v(rr * 0.85, rr * 0.7, rr * 0.95), M3([sd, pn, d])), 0.03)); // nail
        }
    }
    let t0 = c - sd * 0.75 * s + pn * 0.15 * s;
    let t1 = t0 - sd * 0.45 * s + f * 0.45 * s + pn * 0.35 * s;
    let t2 = t1 + sd * 0.15 * s + f * 0.35 * s + pn * 0.3 * s; // opposed, curling in under the fingers
    ops.push(add(Cone(t0, t1, rr * 1.15, rr * 1.05), 0.1));
    ops.push(add(Cone(t1, t2, rr * 1.05, rr * 0.95), 0.05));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 9393;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.09);
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let pose = Pose {
        scale: 1.08,
        pelvis: v(0.0, 1.6, zz(12.6)),
        pelvis_rot: v(8.0, 0.0, -6.0),
        chest_rot: v(18.0, 0.0, -10.0),
        head_rot: v(-16.0, 0.0, 8.0),
        span_mul: 1.06,
        head_scale: 0.98,
        torso_mul: 0.95,
        leg_mul: 0.88,
        ankle: Sides(v(-2.9, 4.6, zz(1.4)), v(2.5, -1.6, zz(1.4))),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        hand: Sides(v(-7.2, -1.6, zz(12.4)), v(4.6, -9.0, zz(19.0))),
        elbow_pole: Sides(v(-0.6, 0.8, 0.0), v(0.6, 0.2, -1.0)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let mut ops = pose::torso(&jt, 0.4, 1.22);
    let pcc = |q: V3| jt.chest + jt.rc * (q * s);
    ops.push(add(Ellipsoid(pcc(v(0.4, 1.2, 1.8)), v(3.6, 1.8, 2.2) * s, jt.rc), 1.0)); // hunch
    ops.push(add(Cone(pcc(v(0.0, 0.3, 2.2)), jt.neck + v(0.0, 0.0, 1.2), 1.55 * s, 1.35 * s), 0.6)); // thick neck
    ops.extend(pose::arm(&jt, -1.0, 0.98, true));
    ops.extend(pose::arm(&jt, 1.0, 1.25, false));
    ops.push(add(Sphere(jt.sh[1.0], 1.75 * s), 0.8)); // the bigger borrowed shoulder
    let (sh_l, el_l, wr_l) = (jt.sh[1.0], jt.elbow[1.0], jt.wrist[1.0]);
    let (ua, faa) = ((el_l - sh_l).unit(), (wr_l - el_l).unit());
    let out = if ua.cross(faa).len() > 0.001 { ua.cross(faa).unit() } else { v(1.0, 0.0, 0.0) };
    let fr = out.cross(ua).unit();
    let mu = M3([out, fr, ua]);
    // deltoid biceps triceps
    ops.push(add(Ellipsoid(sh_l + ua * 0.9 * s + out * 0.4 * s, v(1.05, 1.0, 1.4) * s, mu), 0.5));
    ops.push(add(Ellipsoid(sh_l + (el_l - sh_l) * 0.55 - fr * 0.55 * s, v(0.8, 0.75, 1.4) * s, mu), 0.45));
    ops.push(add(Ellipsoid(sh_l + (el_l - sh_l) * 0.5 + fr * 0.6 * s, v(0.85, 0.75, 1.5) * s, mu), 0.45));
    let mf = M3([out, out.cross(faa).unit(), faa]);
    // forearm extensors flexors
    ops.push(add(Ellipsoid(el_l + (wr_l - el_l) * 0.28 + out * 0.35 * s, v(0.85, 0.75, 1.3) * s, mf), 0.4));
    ops.push(add(Ellipsoid(el_l + (wr_l - el_l) * 0.3 - out * 0.3 * s, v(0.7, 0.7, 1.1) * s, mf), 0.4));
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(pose::leg(&jt, sx, 1.15));
        let (b, d) = pose::boot_ops(&jt, sx, false, 0.38, zz(0.0));
        ops.extend(b);
        det.extend(d);
    }
    // right fist clenched, left hand open and reaching
    let (fb, fd) = pose::fist(
        cfg,
        jt.hand[-1.0],
        (jt.hand[-1.0] - jt.elbow[-1.0]).cross(UP).unit(),
        (jt.hand[-1.0] - jt.elbow[-1.0] + v(0.0, 0.0, 0.5)).unit(),
        1.45,
    );
    ops.extend(fb);
    det.extend(fd);
    let hl = jt.hand[1.0];
    ops.extend(grasping_hand(cfg, hl, (hl - jt.elbow[1.0]).unit(), v(0.0, -0.6, -0.8), 1.55, 15.0, v(20.0, 26.0, 22.0)));
    let (hb, hd) = pose::head(cfg, &jt, false, false, 1.15, false);
    let pp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    det.extend(hd);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(27.0)), h);
    f.apply_ops(&ops);
    f.apply_each(&det);
    let hs = jt.hs;
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r * hs, jt.rh);
    // the head: lumpy mismatched cranium, heavy brow, sunken eyes, slack jaw, ragged ear
    f.add(ee(v(0.6, 0.5, 0.9), v(1.7, 1.9, 1.5)), 0.8); // a lopsided bulge where the skull was patched
    f.add(ee(v(0.0, -1.95, 0.45), v(1.55, 0.5, 0.42)), 0.3); // heavy brow
    f.sub(ee(v(0.0, -2.3, -1.55), v(0.6, 0.3, 0.22)), 0.12); // slack mouth hanging open
    f.add(ee(v(0.05, -2.15, -1.92), v(0.55, 0.32, 0.3)), 0.1); // the heavy lower lip, drooping
    for sx in [-1.0, 1.0] {
        // sunken eyes: deep sockets, small eyes set far back, bags beneath
        f.sub(ee(v(sx * 0.64, -1.82, 0.02), v(0.44, 0.42, 0.38)), 0.12);
        f.add(Sphere(pp(v(sx * 0.64, -1.55, 0.0)), cfg.r_feature(0.25)), 0.04);
        f.add(ee(v(sx * 0.66, -1.85, -0.42), v(0.42, 0.3, 0.3)), 0.1);
    }
    f.add(ee(v(1.95, 0.25, -0.35), v(0.42, 0.62, 0.85)), 0.15); // one ragged ear (the other cut off)
    f.add(ee(v(-1.85, 0.2, -0.35), v(0.35, 0.4, 0.4)), 0.15); // stump of the other
    // patchwork skin above the waist: mismatched patches parted by seams, each a different hide
    let zw = jt.pelvis[2] + 0.6;
    let other = jt.hand[-1.0];
    let skin = move |p: V3| p[2] > zw && (p - hl).len() > 2.8 && (p - other).len() > 2.2; // not on the hands
    let on: Vec<V3> = f.near_surface(0.35).into_iter().filter(|p| skin(*p)).collect();
    let lo = on.iter().copied().fold(V3::splat(1e9), V3::min) - V3::splat(1.0);
    let hi = on.iter().copied().fold(V3::splat(-1e9), V3::max) + V3::splat(1.0);
    let n_seeds = ((hi - lo) / 2.6).0.iter().product::<f64>() as usize + 1;
    let seeds: Vec<V3> = (0..n_seeds).map(|_| lo + v(rng.unit(), rng.unit(), rng.unit()).zip(hi - lo, |a, b| a * b)).collect();
    let cells = Cells::new(&seeds, 2.6);
    let (sw, depth) = (cfg.pick(0.2, 0.28), cfg.pick(0.1, 0.13));
    let (nf, nm) = (Noise3::new(0.25, seed + 5), Noise3::new(0.6, seed + 6));
    f.ripple(0.35, |p| {
        if !skin(p) {
            return 0.0;
        }
        let [(i, d0), (_, d1)] = cells.nearest::<2>(p);
        let seam = ((sw - (d1 - d0)) / sw).clamp(0.0, 1.0);
        let hide = match i % 3 {
            1 => 0.05 * (nf.at(p) * 1.6).clamp(0.0, 1.0), // pocked
            2 => 0.05 * (nm.at(p).abs() - 0.25) - 0.05,   // wrinkled, standing a little proud of its neighbors
            _ => -0.02 * nm.at(p),                        // smooth and swollen
        };
        depth * seam * seam * (3.0 - 2.0 * seam) + (1.0 - seam) * hide
    }); // a riveted iron plate patched onto the skull, iron staples across the chest
    let pc = pp(v(-1.25, -0.2, 1.25));
    let pn = (jt.rh * v(-0.75, -0.1, 0.65)).unit();
    f.add(Ellipsoid(pc, v(1.1, 1.0, 0.36) * hs, M3([pn.cross(UP).unit(), pn.cross(pn.cross(UP)).unit(), pn])), 0.1);
    let pu = pn.cross(UP).unit();
    let pv = pn.cross(pu);
    for a in linspace(0.0, 2.0 * PI, 7).take(6) {
        // rivets, large enough to print
        f.add(Sphere(pc + (pu * a.cos() + pv * a.sin()) * 0.8 * hs + pn * 0.28, cfg.r_feature(0.3)), 0.02);
    }
    for z in [0.9, 0.1] {
        for sx in [-1.0, 1.0] {
            if let Some(q) = f.surface_point(pcc(v(sx * 1.4, 0.0, z)), jt.rc * v(0.0, -1.0, 0.0), 5.0) {
                let t = jt.rc * v(sx * 0.45, 0.0, -0.2);
                f.add(Cone(q - t, q + t, cfg.r_feature(0.24), cfg.r_feature(0.24)), 0.03); // iron staple bridging the seam
            }
        }
    }
    // stitched seams
    ring(cfg, &mut f, jt.sh[1.0] + (jt.elbow[1.0] - jt.sh[1.0]) * 0.12, jt.elbow[1.0] - jt.sh[1.0], 10);
    ring(cfg, &mut f, jt.elbow[-1.0] + (jt.wrist[-1.0] - jt.elbow[-1.0]) * 0.12, jt.wrist[-1.0] - jt.elbow[-1.0], 10);
    for sx in [-1.0, 1.0] {
        ring(cfg, &mut f, jt.wrist[sx] - (jt.wrist[sx] - jt.elbow[sx]) * 0.08, jt.wrist[sx] - jt.elbow[sx], 8);
    }
    ring(cfg, &mut f, jt.neck + v(0.0, 0.0, 0.3), jt.rc * UP, 12);
    ring(cfg, &mut f, jt.hip[-1.0] + (jt.knee[-1.0] - jt.hip[-1.0]) * 0.45, jt.knee[-1.0] - jt.hip[-1.0], 10);
    let c0 = pcc(v(0.0, 0.0, 0.6)); // Y seam across the chest
    scar(
        cfg,
        &mut f,
        &[-0.9, -0.55, -0.25, 0.0]
            .into_iter()
            .enumerate()
            .map(|(i, x)| (c0, (jt.rc * v(x, -1.0, 0.7 - 0.25 * i as f64)).unit()))
            .collect::<Vec<_>>(),
        0.13,
    );
    scar(
        cfg,
        &mut f,
        &[0.9, 0.55, 0.25, 0.0]
            .into_iter()
            .enumerate()
            .map(|(i, x)| (c0, (jt.rc * v(x, -1.0, 0.7 - 0.25 * i as f64)).unit()))
            .collect::<Vec<_>>(),
        0.13,
    );
    scar(
        cfg,
        &mut f,
        &[-0.05, -0.4, -0.75, -1.1, -1.45].into_iter().map(|z| (c0, (jt.rc * v(0.0, -1.0, z)).unit())).collect::<Vec<_>>(),
        0.13,
    );
    let hc = jt.head;
    scar(
        cfg,
        &mut f,
        &linspace(-1.2, 1.2, 7).map(|a| (hc, (jt.rh * v(a.sin(), -0.3 + 0.8 * a.cos() * 0.4, 1.0)).unit())).collect::<Vec<_>>(),
        0.13,
    );
    // manacle with a broken chain swinging from the left wrist
    let wl = jt.wrist[1.0];
    let fa = (wl - jt.elbow[1.0]).unit();
    f.add(Ring(wl - fa * 0.3, fa.unit(), 0.95 * s * 0.75 + 0.35, cfg.r_feature(0.32)), 0.05);
    let mut q = wl - fa * 0.3 + v(0.0, 0.0, -1.0);
    for j in 0..4 {
        let ax = if j % 2 == 1 { v(1.0, 0.0, 0.0) } else { v(0.0, 1.0, 0.0) };
        f.add(Ring(q, ax.unit(), 0.5, cfg.r_feature(0.22)), 0.02);
        q = q + v(0.15, -0.25, -1.0).unit() * 0.78;
    }
    // a knotted rope belt with hanging ends
    let bc = jt.pelvis + jt.rp * v(0.0, 0.0, 1.25) * s;
    let bn = jt.rp * UP;
    let br = 2.75 * s;
    let rr = cfg.pick(0.31, 0.56);
    let u = jt.rp * v(1.0, 0.0, 0.0);
    let vv = jt.rp * v(0.0, 1.0, 0.0);
    let mut rad = Vec::new();
    for kk in 0..41 {
        // the rope lies on the waist: find the surface round it
        let a = 2.0 * PI * kk as f64 / 40.0;
        let tp = f.surface_point(bc, u * a.cos() + vv * a.sin(), 6.0);
        rad.push(tp.map_or(br, |tp| (tp - bc).len()));
    }
    for ph in [0.0, PI] {
        // two twisted strands, continuous
        let mut prev = None;
        for kk in 0..41 {
            let a = 2.0 * PI * kk as f64 / 40.0;
            let q = bc + (u * a.cos() + vv * a.sin()) * (rad[kk] + rr * 0.6) + bn * 0.24 * (6.0 * a + ph).sin();
            if let Some(prev) = prev {
                f.add(Cone(prev, q, rr, rr), 0.06);
            }
            prev = Some(q);
        }
    }
    let kq = bc
        + (u * (-1.9_f64).cos() + vv * (-1.9_f64).sin())
            * (rad[((2.0 * PI - 1.9) / (2.0 * PI) * 40.0).round() as usize % 41] + 0.3);
    f.add(Sphere(kq, rr * 1.9), 0.1); // the knot
    for dx in [-0.25, 0.3] {
        f.add(Cone(kq, kq + u * dx - bn * 2.2 + vv * -0.3, rr * 1.1, rr * 0.95), 0.08); // hanging ends
    }
    // torn trouser hems: ragged hanging strips
    for sx in [-1.0, 1.0] {
        let (kn, an) = (jt.knee[sx], jt.ankle[sx]);
        let hm = an + (kn - an) * 0.45;
        for j in 0..9 {
            let a = 2.0 * PI * j as f64 / 9.0 + rng.uniform(-0.2, 0.2);
            let d = v(a.cos(), a.sin(), 0.0);
            let p0 = hm + d * 1.08 * s;
            let ln = rng.uniform(0.6, 1.4);
            f.add(
                Ellipsoid(
                    p0 + v(0.0, 0.0, -ln * 0.5) + d * 0.08,
                    v(cfg.pick(0.42, 0.55), cfg.pick(0.3, 0.5), ln * 0.55),
                    rot(0.0, 0.0, a.to_degrees() + 90.0),
                ),
                0.12,
            );
        }
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let tp = f.surface_point(jt.head, UP, 5.0).ok_or("no skin where tp belongs")?;
    let head_top = tp[2] - hh;
    let m_fig = f.to_solid()?;
    // broken chain on the floor, a toppled specimen jar
    let mut gops = Vec::new();
    let mut q = v(-8.6, -3.0, zz(0.25));
    for j in 0..6 {
        let ax = if j % 2 == 1 { UP } else { v(0.5, -0.85, 0.0) };
        gops.push(add(Ring(q, ax.unit(), 0.6, cfg.pick(0.31, 0.56)), 0.02));
        q = q + v(0.55, -0.62, 0.0) * 1.0;
    }
    let jc = v(6.6, -5.2, zz(1.35));
    let ja = v(1.0, -0.6, 0.0).unit();
    let wall = cfg.pick(0.65, 1.0);
    // glass jar on its side, flat-bottomed shoulder and neck the rolled glass rim hollow: the open mouth
    gops.push(add(cyl(jc - ja * 1.6, jc + ja * 1.4, 1.3), 0.0));
    gops.push(add(cyl(jc + ja * 1.4, jc + ja * 1.75, 1.0), 0.15));
    gops.push(add(Ring(jc + ja * 1.8, ja.unit(), 1.0, cfg.pick(0.34, 0.5)), 0.05));
    gops.push(sub(cyl(jc - ja * 0.6, jc + ja * 2.3, 1.0 - wall), 0.05));
    for tt in [-1.0, 0.4] {
        gops.push(add(Ring(jc + ja * tt, ja.unit(), 1.25, cfg.pick(0.31, 0.56)), 0.04)); // moulded bands
    }
    let oc = jc + ja * 2.9 + v(0.0, -0.3, -0.8);
    gops.push(add(Ellipsoid(oc, v(0.85, 0.7, 0.55), M3::ID), 0.15)); // a pickled brain sliding out
    for kk in 0..5 {
        let a = PI * kk as f64 / 4.0;
        // its folds
        gops.push(sub(
            Cone(
                oc + v(a.cos() * 0.9, a.sin() * 0.9, 0.35),
                oc + v(-a.cos() * 0.9, -a.sin() * 0.9, 0.35),
                cfg.pick(0.1, 0.18),
                cfg.pick(0.1, 0.18),
            ),
            0.03,
        ));
    }
    // the spill the lid, rolled away
    gops.push(add(Ellipsoid(jc + ja * 3.4 + v(0.2, -0.6, -1.15), v(1.6, 1.1, 0.25), M3::ID), 0.2));
    gops.push(add(cyl(v(9.4, -1.6, zz(0.0)), v(9.4, -1.6, zz(cfg.pick(0.7, 1.05))), 1.15), 0.0));
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
