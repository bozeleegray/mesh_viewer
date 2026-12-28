//! Bullywug, Medium, 25 mm base: a squat frog-folk warrior standing guard in the shallows, a crude
//! hafted spear planted butt-down at its right side and a hide-and-wicker shield raised on its left arm.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::Style;
use crate::bases::base_dims;
use crate::bases::textured_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::Pair;
use crate::geom::V3;
use crate::geom::basis;
use crate::geom::frame;
use crate::geom::linspace;
use crate::geom::rot;
use crate::geom::smoothstep;
use crate::geom::v;
use crate::kits::biped;
use crate::kits::common::arange;
use crate::kits::common::grain;
use crate::kits::ghoul;
use crate::kits::kobold::forged_spear;
use crate::kits::monster::bullywug;
use crate::kits::monster::kobold::catmull;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Displace;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Prim;
use crate::sdf::Sphere;
use crate::sdf::add;
use crate::sdf::sub;
use std::f64::consts::PI;

const DIAM: f64 = 25.0;

// ------------------------------------------------------------------ shield
/// Round hide-and-wicker shield centred at c facing nrm: hide stretched over a wicker frame, domed
/// and sagging between six unevenly spaced spokes that ridge it, a slightly irregular outline bound to a
/// withy rim by thongs wrapped over it at uneven intervals, a stitched patch, a scallop-shell boss lashed
/// on off-centre; on the back the spokes and a handle bar on two posts. Returns the handle centre and axis.
fn hide_shield(cfg: &Cfg, f: &mut Field, c: V3, nrm: V3, up: V3, rr: f64, seed: u64) -> (V3, V3) {
    let mut rng = Rng::new(seed + 31);
    let n = nrm.unit();
    let u = (up - n * up.dot(n)).unit();
    let vv = n.cross(u);
    let th = cfg.pick(0.5, 0.6); // hide half thickness
    let dome: f64 = 0.6;
    let ph = V3(std::array::from_fn(|_| rng.uniform(0.0, 2.0 * PI)));
    let spokes = (0..6).map(|j| 2.0 * PI * j as f64 / 6.0 + 0.3 + rng.uniform(-0.18, 0.18)).collect::<Vec<_>>();
    let (rid, sag) = cfg.choose((0.2, 0.22), (0.25, 0.2));
    let rof = move |phi: f64| {
        rr * (1.0 + 0.035 * (3.0 * phi + ph[0]).sin() + 0.025 * (5.0 * phi + ph[1]).sin() + 0.012 * (8.0 * phi + ph[2]).sin())
    };
    let knots = spokes.clone();
    let zs_of = move |r: f64, phi: f64| {
        let q = (r / rof(phi)).clamp(0.0, 1.0);
        let mut dp: f64 = 1000.0;
        for s in knots.iter().copied() {
            let dph = phi - s;
            let al = r * dph.cos();
            dp = dp.min(if al > 0.0 { (r * dph.sin()).abs() } else { r });
        }
        let ridge = rid * (-(dp / 0.38).powi(2)).exp() * smoothstep(0.1, 0.3, q);
        let sg = sag * (PI * q).sin() * (1.0 - (-(dp / 1.0).powi(2)).exp());
        dome * (1.0 - q * q) + ridge - sg
    };
    let fnfn = {
        let zs_of = zs_of.clone();
        move |p: V3| {
            let (px, py, pz) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
            let x = px * u[0] + py * u[1] + pz * u[2];
            let y = px * vv[0] + py * vv[1] + pz * vv[2];
            let z = px * n[0] + py * n[1] + pz * n[2];
            let r = (x * x + y * y).sqrt() + 1e-09;
            let phi = y.atan2(x);
            let zs = zs_of(r, phi);
            let dslab = (z - zs).abs() / 1.15 - th;
            let dr = r - rof(phi);
            let rr2 = th * 0.8;
            let (q1, q2) = (dslab + rr2, dr + rr2);
            (q1.max(0.0).powi(2) + q2.max(0.0).powi(2)).sqrt() + q1.max(q2).min(0.0) - rr2
        }
    };
    let e = rr * 1.1 + dome + 1.5;
    let hide = Func(fnfn, c - V3::splat(e), c + V3::splat(e));
    if cfg.fdm {
        f.add(hide, 0.0);
    } else {
        let (nz, nw) = (Noise3::new(0.55, seed + 33), Noise3::new(1.4, seed + 35));
        f.add(Displace(hide, move |p: V3| 0.035 * nz.at(p) + 0.06 * nw.at(p), 0.1), 0.0);
    }
    let l = |r: f64, phi: f64, z: f64| c + (u * phi.cos() + vv * phi.sin()) * r + n * z;
    // withy rim: a bundle of withies round the edge, thickness varying a little
    let rm = cfg.pick(0.58, 0.72);
    let mut rim: Vec<V3> = Vec::new();
    for phi in linspace(0.0, 2.0 * PI, 61) {
        rim.push(l(rof(phi) - 0.12, phi, -0.05));
    }
    let nz_r = Noise3::new(1.2, seed + 34);
    let mut rrrr = rim.iter().copied().map(|p| rm * (1.0 + 0.12 * nz_r.at(v(p[0], p[1], p[2])))).collect::<Vec<_>>();
    let last = rrrr.len() - 1;
    rrrr[last] = rrrr[0];
    biped::tube(f, &rim, &rrrr, 0.12, false);
    // thongs wrapped over the rim at uneven intervals, hugging it and slanting as they wrap
    let rt = cfg.pick(cfg.r_feature(0.15), 0.5);
    let mut a = rng.uniform(0.0, 0.4);
    while a < 2.0 * PI - 0.25 {
        let mut pts: Vec<V3> = Vec::new();
        for (i, ga) in linspace(-1.75, 1.75, 9).enumerate() {
            // round the rim's cross-section, front to back
            let ai = a + 0.12 * i as f64 / 8.0;
            let ra = rof(ai) - 0.12;
            let rr2 = rm + rt * 0.35;
            pts.push(l(ra + rr2 * ga.sin(), ai, -0.05 + rr2 * ga.cos()));
        }
        let ra = rof(a) - 0.12;
        let r_in = ra - rm - 0.35;
        pts.insert(0, l(r_in, a - 0.02, zs_of(r_in, a - 0.02) + th * 0.55));
        biped::tube(f, &pts, &[rt], 0.05, false);
        a += cfg.pick(rng.uniform(0.34, 0.6), rng.uniform(0.6, 0.9));
    }
    // stitched hide patch on the lower part of the face
    let (pa_ph, pa_r) = (PI + 0.35, rr * 0.55);
    let pc = l(pa_r, pa_ph, zs_of(pa_r, pa_ph) + th);
    let mp =
        M3([u * (pa_ph + 1.2).cos() + vv * (pa_ph + 1.2).sin(), n.cross(u * (pa_ph + 1.2).cos() + vv * (pa_ph + 1.2).sin()), n]);
    let pt = cfg.pick(0.1, 0.3);
    f.add(Cuboid(pc - n * 0.12, v(0.85, 0.65, pt + 0.1), 0.2, mp * rot(0.0, 0.0, 8.0)), 0.15);
    if !cfg.fdm {
        for sgn in [-1.0, 1.0] {
            for t in linspace(-0.65, 0.65, 5) {
                let q = pc + mp * (rot(0.0, 0.0, 8.0) * v(t, sgn * 0.68, pt - 0.02));
                f.sub(Cone(q - mp.0[1] * 0.14, q + mp.0[1] * 0.14, 0.06, 0.06), 0.02);
            }
        }
    }
    // scallop-shell boss lashed on a little above and left of centre: a low fan-shaped valve, radial ribs
    // separated by grooves, a scalloped lower edge, two ears at the hinge
    let bc = c + u * 0.35 + vv * 0.3;
    let tilt: f64 = 0.25;
    let uu = u * tilt.cos() + vv * tilt.sin();
    let vv2 = n.cross(uu);
    let base_z = dome + th - 0.15;
    let hinge = bc - uu * 1.2 + n * base_z;
    let ms = M3([vv2, uu, n]);
    let sh_c = bc + uu * 0.15 + n * base_z;
    let ax_s = v(1.6, 1.42, 0.62);
    f.add(Ellipsoid(sh_c, ax_s, ms), 0.2);
    let nr = cfg.choose(11, 6);
    for j in 0..nr + 1 {
        let ang = (-66.0 + 132.0 * j as f64 / nr as f64).to_radians();
        let d = uu * ang.cos() + vv2 * ang.sin();
        let mut gp: Vec<V3> = Vec::new();
        for t in linspace(0.35, 2.75, 7) {
            let p = hinge + d * t;
            let loc = ms.inv(p - sh_c);
            let zz = ax_s[2] * (1.0 - (loc[0] / ax_s[0]).powi(2) - (loc[1] / ax_s[1]).powi(2)).max(0.0).sqrt();
            if zz <= 0.05 {
                break;
            }
            gp.push(sh_c + ms.0[0] * loc[0] + ms.0[1] * loc[1] + n * (zz + 0.02));
        }
        if gp.len() > 1 {
            if cfg.fdm {
                // FDM: low ribs, mostly sunk into the valve
                if 0 < j && j < nr {
                    biped::tube(f, &gp.iter().copied().map(|q| q - n * 0.38).collect::<Vec<_>>(), &[0.5], 0.15, false);
                }
            } else {
                biped::tube(f, &gp, &[0.1], 0.03, true); // groove between ribs
            }
        }
    }
    for sg in [-1.0, 1.0] {
        // hinge ears
        f.add(Cuboid(hinge + vv2 * sg * 0.55 + n * 0.12, v(0.45, 0.3, 0.24), 0.12, ms), 0.1);
    }
    // lashing: two thongs crossing the hinge to holes in the hide
    for sg in [-1.0, 1.0] {
        let a0 = hinge + vv2 * sg * 1.05 - uu * 0.25;
        let sk = cfg.pick(0.0, 0.3); // FDM: the thicker thong pressed down onto the hide and shell
        biped::tube(
            f,
            &[a0 - n * (0.1 + sk), hinge + uu * 0.25 + n * (0.42 - sk), hinge + vv2 * -sg * 0.95 + uu * 0.85 + n * (0.05 - sk)],
            &[rt],
            cfg.pick(0.05, 0.12),
            false,
        );
    }
    // back: the wicker spokes and a handle bar on two posts
    let rs = cfg.pick(0.34, 0.5);
    for s in spokes.iter().copied() {
        let pts = linspace(0.3, rof(s) - 0.3, 5).map(|rr2| l(rr2, s, zs_of(rr2, s) - th - rs * 0.5)).collect::<Vec<_>>();
        biped::tube(f, &pts, &[rs], 0.1, false);
    }
    let hc = c - n * (th + 1.0);
    for sg in [-1.0, 1.0] {
        f.add(Cone(c + n * (dome * 0.3) + u * sg * 1.3, hc + u * sg * 1.3, cfg.r_haft(0.45), cfg.r_haft(0.45)), 0.1);
    }
    f.add(Cone(hc - u * 1.5, hc + u * 1.5, cfg.r_haft(0.45), cfg.r_haft(0.45)), 0.1);
    (hc, u)
}

/// Cylinder a-b of radius r with its rims rounded by rr.
fn rcyl(a: V3, b: V3, r: f64, rr: f64) -> impl Prim + 'static {
    let len = (b - a).len();
    let w = (b - a) / len;
    let section = move |q: V3| {
        let p = q - a;
        let t = p.dot(w);
        let rad = (p.dot(p) - t * t).max(0.0).sqrt();
        let dx = rad - (r - rr);
        let dy = (t - 0.5 * len).abs() - (0.5 * len - rr);
        dx.max(dy).min(0.0) + (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt() - rr
    };
    let e = V3::splat(r + 0.1);
    Func(section, a.min(b) - e, a.max(b) + e)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 11;
    let mut rng = Rng::new(seed);
    let dd = DIAM;
    let (_, hh, r_top) = base_dims(dd);
    let h = cfg.vox(0.1);
    let g = hh + 0.05;
    let zz = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 28.5), h);
    let n1 = Noise3::new(0.9, seed + 1);
    let n1 = std::sync::Arc::new(n1);
    let skin = grain([(0.035, &n1)]);
    let amp: f64 = 0.04;
    // trunk
    let (pelvis, belly, chest) = (zz(0.0, 1.0, 7.8), zz(0.0, -0.4, 10.0), zz(0.0, 0.1, 13.0));
    let hc = zz(0.0, -0.6, 16.9);
    // pot belly
    // back hump
    // sacral bump
    let mut ops = vec![
        add(Displace(Ellipsoid(pelvis, v(2.6, 2.2, 1.9), M3::ID), skin.clone(), amp), 0.0),
        add(Displace(Ellipsoid(belly, v(3.0, 2.7, 2.6), rot(-8.0, 0.0, 0.0)), skin.clone(), amp), 1.0),
        add(Displace(Ellipsoid(chest, v(3.2, 2.3, 2.2), M3::ID), skin.clone(), amp), 1.0),
        add(Displace(Ellipsoid(zz(0.0, 1.4, 13.6), v(2.8, 1.4, 1.8), rot(-15.0, 0.0, 0.0)), skin.clone(), amp), 0.7),
        add(Ellipsoid(zz(0.0, 2.6, 8.6), v(1.3, 0.8, 1.0), M3::ID), 0.6),
    ];
    let sh = Pair([-1.0, 1.0].map(|sx: f64| zz(sx * 3.0, 0.3, 14.0)));
    for sx in [-1.0, 1.0] {
        ops.push(add(Displace(Sphere(sh[sx], 1.1), skin.clone(), amp), 0.6));
        ops.push(add(Ellipsoid(zz(sx * 1.5, 1.95, 13.4), v(1.1, 0.5, 1.2), rot(-15.0, 0.0, sx * 10.0)), 0.4)); // shoulder blades
        ops.push(add(Ellipsoid(zz(sx * 2.4, -0.4, 8.6), v(0.8, 1.4, 1.2), M3::ID), 0.6)); // flank
    }
    ops.extend(bullywug::head_ops(hc, skin.clone(), amp));
    // --------------------------------------------------------------- legs
    for sx in [-1.0, 1.0] {
        let (hip, knee, ankle) = (zz(sx * 2.0, 1.2, 7.3), zz(sx * 4.3, -1.6, 5.4), zz(sx * 4.0, 1.8, 1.4));
        ops.extend(bullywug::leg_ops(cfg, hip, knee, ankle, skin.clone(), amp));
        bullywug::webbed_foot(cfg, &mut ops, ankle, v(sx * 0.38, -1.0, 0.0), g, 1.0);
    }
    // arms
    // right: hand round the spear shaft at chest height
    let bb = zz(-7.4, -3.4, 0.25);
    let d_sp = v(0.13, 0.13, 1.0).unit();
    let rh = cfg.r_haft(0.42);
    let grip_c = bb + d_sp * 12.2;
    let o_r = (v(-1.0, 0.35, 0.0) - d_sp * v(-1.0, 0.35, 0.0).dot(d_sp)).unit();
    let elr = zz(-6.2, 1.3, 10.0);
    let wrr = grip_c + o_r * (rh + 0.55);
    let wrr = wrr - (wrr - elr).unit() * 0.9;
    ops.extend(bullywug::arm_ops(cfg, sh[-1.0], elr, wrr, skin.clone(), amp));
    // left: hand on the shield's handle bar behind the shield
    let s_c = zz(4.7, -4.6, 11.1);
    let s_n = v(0.3, -1.0, 0.05).unit();
    let th = cfg.pick(0.5, 0.6);
    let hb_c = s_c - s_n * (th + 1.0);
    let wrl = hb_c - s_n * (rh + 0.55);
    let ell = zz(5.7, 0.7, 10.0);
    ops.extend(bullywug::arm_ops(cfg, sh[1.0], ell, wrl, skin.clone(), amp));
    f.apply_ops(&ops);
    // --------------------------------------------------------------- head features
    let marks = bullywug::head_details(cfg, &mut f, hc);
    // parotoid glands behind the eyes
    let mut glands: Vec<(V3, V3, M3)> = Vec::new();
    for sx in [-1.0, 1.0] {
        let o = hc + v(sx * 0.8, 1.0, 0.5);
        let dd2 = v(sx * 0.8, 0.75, 0.62).unit();
        let Some(q) = f.surface_point(o, dd2, 6.0) else { continue };
        let nq = dd2;
        let lg = (v(sx * 0.3, 1.0, -0.55) - nq * v(sx * 0.3, 1.0, -0.55).dot(nq)).unit();
        let m = M3([lg, nq.cross(lg), nq]);
        let ax = v(1.85, 0.78, 0.55);
        let c = q - nq * 0.18;
        let gl = Ellipsoid(c, ax, m);
        if cfg.fdm {
            f.add(gl, 0.35);
        } else {
            let nz = Noise3::new(0.5, if sx < 0.0 { seed + 49 } else { seed + 51 });
            f.add(Displace(gl, move |p: V3| 0.04 * nz.at(p), 0.05), 0.35);
        }
        f.add(Ellipsoid(c + lg * 0.75 - nq.cross(lg) * 0.12, v(0.85, 0.55, 0.45), m), 0.3); // kidney lobe
        glands.push((c, ax, m));
    }
    // dorsolateral folds: tapering, broken
    for sx in [-1.0, 1.0] {
        let path = catmull(
            &[
                hc + v(sx * 2.0, 1.7, 0.6),
                zz(sx * 2.05, 2.1, 14.8),
                zz(sx * 1.85, 2.6, 12.5),
                zz(sx * 1.95, 2.4, 10.0),
                zz(sx * 1.9, 2.4, 8.2),
            ],
            5,
        );
        let mut pts: Vec<(V3, V3)> = Vec::new();
        for p in path.iter().copied() {
            let o = v(0.0, 0.3, p[2]);
            let dd2 = (p - o).unit();
            if let Some(q) = f.surface_point(o, dd2, 8.0) {
                pts.push((q - dd2 * 0.12, dd2));
            }
        }
        let r0 = cfg.pick(0.32, 0.5);
        let nseg = pts.len() - 1;
        let third = (nseg as f64 * 0.33) as i64 + if sx < 0.0 { -1 } else { 1 };
        let gaps = if cfg.fdm { vec![] } else { vec![third, (nseg as f64 * 0.68) as i64] };
        for (i, ((aa, _), (b, _))) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()).enumerate() {
            if gaps.contains(&(i as i64)) || (b - aa).len() > 2.0 {
                continue;
            }
            let (t0, t1) = (i as f64 / nseg as f64, (i as f64 + 1.0) / nseg as f64);
            let ra = if !cfg.fdm { r0 * (0.65 + 0.35 * (PI * t0).sin()) } else { r0 };
            let rb = if !cfg.fdm { r0 * (0.65 + 0.35 * (PI * t1).sin()) } else { r0 };
            f.add(Cone(aa, b, ra.max(cfg.r_feature(0.2)), rb.max(cfg.r_feature(0.2))), 0.25);
        }
    }
    // belt and baldric paths (before the skin pass,
    // which keeps its warts clear of them so no slivers open along the strap edges)
    let belt_c = zz(0.0, 0.4, 8.7);
    let belt = biped::rays_points(
        &f,
        &arange(0.0, 360.0, 12.0).map(|t| t.to_radians()).map(|a| (belt_c, v(a.cos(), a.sin(), 0.0))).collect::<Vec<_>>(),
        -0.05,
        6.0,
    );
    let mut rays: Vec<(V3, V3)> = Vec::new();
    for t in linspace(0.0, 1.0, 9) {
        let z = 14.6 - 6.0 * t;
        let x = -2.3 + 4.6 * t;
        rays.push((zz(x * 0.3, 0.3, z), v(x, -1.0, 0.0).unit()));
    }
    for t in linspace(1.0, 0.0, 9) {
        let z = 14.6 - 6.0 * t;
        let x = -2.3 + 4.6 * t;
        rays.push((zz(x * 0.3, 0.6, z), v(x, 1.0, 0.1).unit()));
    }
    let rp = biped::rays_points(&f, &rays, -0.05, 6.0);
    let gear = {
        let mut all: Vec<V3> = belt.iter().copied().map(|(p, _)| p).collect::<Vec<_>>();
        all.extend(rp.iter().copied().map(|(p, _)| p).collect::<Vec<_>>());
        all
    };
    // toad skin
    bullywug::toad_skin(cfg, &mut f, hh, hc, &marks, &glands, seed, &gear);
    if !cfg.fdm {
        // gland pores on the parotoids
        for (c, ax, m) in glands.iter().copied() {
            for _ in 0..7 {
                let lplp = m * v(rng.uniform(-0.7, 0.7) * ax[0], rng.uniform(-0.45, 0.45) * ax[1], 0.0);
                if let Some(q) = f.surface_point(c + lplp, m.0[2], 2.0) {
                    f.sub(Sphere(q, 0.13), 0.03);
                }
            }
        }
    }
    // spear and right hand
    let tt = bb + d_sp * 22.0;
    forged_spear(cfg, &mut f, bb, tt, seed);
    f.apply_each(&biped::grip_ops(cfg, grip_c, d_sp, o_r, rh, 1.15, 4, None));
    let (u, vv, w) = frame(d_sp, o_r);
    for kf in 0..4 {
        // flattened fingertip pads peeping round the shaft
        let z = -0.62 * 1.15 * 1.5 + 0.62 * 1.15 * kf as f64;
        let rad = vv * 240.0_f64.to_radians().cos() + u * 240.0_f64.to_radians().sin();
        let p0 = grip_c + w * z + rad * (rh + 0.4);
        let pr = cfg.pick(0.36, 0.5);
        f.add(Ellipsoid(p0, v(pr, pr * 1.1, pr * 0.7), basis(rad, w)), 0.06);
    }
    // shield and left hand
    let (hcen, hax) = hide_shield(cfg, &mut f, s_c, s_n, v(0.0, 0.1, 1.0), 4.1, seed);
    f.apply_each(&biped::grip_ops(cfg, hcen, hax, -s_n, cfg.r_haft(0.45), 1.15, 4, None));
    biped::tube(&mut f, &[ell.lerp(wrl, 0.35), s_c - s_n * th + v(0.9, 0.0, -1.4)], &[0.55], 0.25, false); // arm strap to the shield
    // belt, loincloth, baldric
    let loop_ = {
        let mut all: Vec<V3> = belt.iter().copied().map(|(p, _)| p).collect::<Vec<_>>();
        all.extend(vec![belt[0].0]);
        all
    };
    if cfg.fdm {
        biped::tube(&mut f, &loop_, &[0.55], 0.06, false);
    } else {
        f.apply_each(&biped::rope_ops(&loop_, cfg.r_feature(0.38), 3.2));
    }
    if let Some(kn) = f.surface_point(belt_c, v(0.7, -1.0, 0.0), 6.0) {
        // knot with two short hanging ends
        f.add(Sphere(kn + v(0.7, -1.0, 0.0).unit() * 0.3, 0.7), 0.15);
        for dx in [-0.3, 0.35] {
            biped::tube(
                &mut f,
                &[kn + v(dx, -0.35, -0.3), kn + v(dx * 1.4, -0.6, -1.2), kn + v(dx * 1.6 + 0.1, -0.55, -2.2)],
                &[cfg.r_feature(0.34), cfg.r_feature(0.32), cfg.r_feature(0.3)],
                0.05,
                false,
            );
        }
    }
    // hide loincloth: a front flap in soft pipe folds to a ragged hem, a shorter flap behind
    let tk = cfg.pick(0.95, 1.1);
    if let Some(ftop) = f.surface_point(belt_c + v(0.0, 0.0, -0.35), v(0.0, -1.0, 0.0), 6.0) {
        let hang = ghoul::Hang { cup: 0.1, lean: 0.16, jag: cfg.pick(0.45, 0.2) };
        let flap = ghoul::flap(
            ftop + v(0.0, -0.05, 0.0),
            v(1.0, 0.0, 0.0),
            v(0.0, -1.0, 0.0),
            (3.7, 1.25, 2.0),
            tk,
            (cfg.pick(0.36, 0.22), 2.6),
            seed + 7,
            hang,
        );
        f.add(flap, 0.12);
    }
    if let Some(rtop) = f.surface_point(belt_c + v(0.0, 0.0, -0.35), v(0.0, 1.0, 0.0), 6.0) {
        let hang = ghoul::Hang { cup: 0.1, lean: 0.2, jag: cfg.pick(0.4, 0.2) };
        let flap = ghoul::flap(
            rtop + v(0.0, 0.05, 0.0),
            v(1.0, 0.0, 0.0),
            v(0.0, 1.0, 0.0),
            (2.6, 1.5, 1.7),
            tk,
            (cfg.pick(0.22, 0.18), 2.0),
            seed + 9,
            hang,
        );
        f.add(flap, 0.12);
    }
    // woven baldric from the right shoulder over the chest and back to the left hip
    if rp.len() > 6 {
        biped::strap(cfg, &mut f, &rp, cfg.pick(0.95, 1.2), 0.38, 0.08, true, 0, 0.28);
        if !cfg.fdm {
            // weave: chevron nicks across the band
            for ((aa, na), (b, nb)) in rp[..rp.len() - 1].iter().copied().zip(rp[1..].iter().copied()) {
                let l = (b - aa).len();
                if l < 1e-06 || l > 3.0 {
                    continue;
                }
                let m = basis(b - aa, (na + nb).unit());
                for t in arange(0.2, 1.0, 0.45 / l) {
                    let q = aa.lerp(b, t) + (na + nb).unit() * 0.3;
                    f.sub(Cone(q - m.0[0] * 0.5, q + m.0[0] * 0.5, 0.06, 0.06), 0.02);
                }
            }
        }
        // bone charm hanging from the baldric at the chest
        let (p, nv) = rp[3];
        let a1 = p + nv * 0.25 + v(0.0, 0.0, -0.9);
        biped::tube(&mut f, &[p + nv * 0.2, a1], &[cfg.r_feature(0.14)], 0.03, false);
        let b1 = a1 + v(0.15, -0.05, -1.1);
        f.add(Cone(a1, b1, cfg.r_feature(0.22), cfg.r_feature(0.22)), 0.04);
        for q in [a1, b1] {
            f.add(Sphere(q, cfg.r_feature(0.3)), 0.04);
        }
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let top = marks[0].iter().map(|ec| ec[2]).fold(f64::NEG_INFINITY, f64::max) + 0.95;
    let crown = top - hh;
    let m_body = f.to_solid()?;
    // ground: reeds, lily pad, snail, pebbles
    let mut gops = bullywug::reed_clump_ops(cfg, [-6.9, 6.0], hh, seed);
    let lp = [4.6, -7.2];
    let pad_t = cfg.pick(0.6, 1.0);
    let lily = rcyl(v(lp[0], lp[1], hh - 0.3), v(lp[0], lp[1], hh + pad_t + 0.25), 2.7, 0.25);
    gops.push(add(lily, 0.0));
    let a_n = 205.0_f64.to_radians();
    let dn = v(a_n.cos(), a_n.sin(), 0.0);
    gops.push(sub(
        Cuboid(v(lp[0], lp[1], hh) + dn * 1.9, v(1.6, 0.18 + cfg.pick(0.0, 0.2), 1.2), 0.0, basis(v(0.0, 0.0, 1.0), dn)),
        0.0,
    )); // notch to the centre
    gops.push(sub(Cone(v(lp[0], lp[1], hh) + dn * 0.6, v(lp[0], lp[1], hh) + dn * 2.9, 0.2, cfg.pick(0.55, 0.75)), 0.05));
    if !cfg.fdm {
        for j in 0..11 {
            // radial veins
            let a = a_n + (20.0 + 320.0 * j as f64 / 10.0).to_radians();
            let dd2 = v(a.cos(), a.sin(), 0.0);
            let ztop = hh + pad_t + 0.25;
            gops.push(sub(Cone(v(lp[0], lp[1], ztop) + dd2 * 0.4, v(lp[0], lp[1], ztop) + dd2 * 2.4, 0.07, 0.07), 0.02));
        }
    }
    // snail shell: a coiled whorl on a short foot
    let sc = v(8.3, 2.6, hh + 0.55);
    gops.push(add(Ellipsoid(sc + v(0.0, -0.4, -0.25), v(0.6, 1.5, 0.4), M3::ID), 0.2)); // foot
    for i in 0..14 {
        let a = 0.55 * i as f64;
        let r = 0.95 * (-0.085 * i as f64).exp();
        gops.push(add(
            Sphere(
                sc + v(0.0, 0.35, 0.8) + v(0.0, a.cos() * r, a.sin() * r) * 0.75,
                cfg.r_feature(0.75 * (-0.09 * i as f64).exp()),
            ),
            0.12,
        ));
    }
    gops.push(add(Cone(sc + v(0.0, -1.6, 0.1), sc + v(0.15, -2.1, 0.7), cfg.r_feature(0.18), cfg.r_feature(0.18)), 0.05)); // eye stalks
    gops.push(add(Cone(sc + v(0.0, -1.6, 0.1), sc + v(-0.2, -2.1, 0.65), cfg.r_feature(0.18), cfg.r_feature(0.18)), 0.05));
    for (x, y, r) in
        [(-9.2, -4.6, 0.8), (-2.8, -9.4, 0.6), (9.6, -3.0, 0.65), (2.0, 9.6, 0.75), (7.6, 6.4, 0.55), (0.4, -8.8, 0.45)]
    {
        gops.push(add(Ellipsoid(v(x, y, hh - 0.1), v(r, r * 0.85, r * 0.6), rot(0.0, 0.0, x * 13.0)), 0.2));
    }
    let mut gf = Field::from_ops(&gops, cfg.vox(0.12), 0.8);
    gf.floor(hh - 0.6);
    let base = textured_base(dd, Style::Earth, seed, cfg)?;
    figure(base.union(&gf.to_solid()?).union(&m_body), &[("crown", crown)])
}
