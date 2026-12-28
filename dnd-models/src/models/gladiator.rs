//! Gladiator, Medium, 25 mm base: an arena champion in a low fighting lunge, left foot forward, a round
//! shield braced high on the left arm and a spear drawn back overhand at head height in the right fist, the
//! point levelled forward over the shield rim for the thrust.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, basis, linspace, rot, v};
use crate::kits::common::flat_ellipse;
use crate::kits::pose::{self, Pose, Sides};
use crate::kits::prims::Blade;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Ring, Sphere, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

fn pose(hh: f64) -> Pose {
    let zz = |z: f64| hh + z;
    Pose {
        pelvis: v(0.2, 0.9, zz(12.6)),
        pelvis_rot: v(4.0, 0.0, -16.0),
        chest_rot: v(10.0, 0.0, -10.0),
        head_rot: v(-12.0, 0.0, 20.0),
        head_scale: 1.12,
        ankle: Sides(v(-2.6, 5.0, zz(1.35)), v(2.7, -3.6, zz(1.35))),
        toe: Sides(v(-0.55, -0.85, 0.0), v(0.15, -1.0, 0.0)),
        knee_pole: Sides(v(-0.3, -1.0, -0.2), v(0.25, -1.0, 0.0)),
        hand: Sides(v(-6.0, 2.4, zz(25.0)), v(3.9, -4.6, zz(18.6))),
        elbow_pole: Sides(v(-1.0, 0.5, -0.4), v(1.0, -0.1, -0.7)),
        ..Pose::default()
    }
}

/// Spear gripped at `hand`, shaft along ax (the point toward +ax).
fn spear_ops(cfg: &Cfg, hand: V3, ax: V3) -> Vec<Op> {
    let rh = cfg.r_haft(0.4);
    let (butt, sock) = (hand - ax * 8.2, hand + ax * 9.6);
    let mut ops = vec![add(Cone(butt, sock, rh * 1.05, rh), 0.0)];
    ops.push(add(Cone(butt - ax * 1.1, butt + ax * 0.3, cfg.r_feature(0.16), rh + 0.08), 0.06)); // butt spike
    ops.push(add(Cone(sock - ax * 0.2, sock + ax * 1.3, rh + 0.18, rh + 0.05), 0.05)); // socket
    for t in [0.0, 0.75] {
        ops.push(add(Ring(sock + ax * t, ax.unit(), rh + 0.16, cfg.r_feature(0.15)), 0.03)); // binding rings
    }
    let nrm = ax.cross(UP).unit(); // blade flat, facing sideways
    let pts = linspace(0.0, 1.0, 9).map(|u| sock + ax * (1.2 + 4.0 * u)).collect::<Vec<_>>();
    let hw = linspace(0.0, 1.0, 9)
        .map(|u| cfg.pick(0.3, 0.5).max(0.9 * (PI * (0.15 + u * 1.05).min(1.0)).sin().powf(0.7) * (1.0 - u.powi(3))))
        .collect::<Vec<_>>();
    let t = cfg.pick(0.62, 1.05);
    ops.push(add(Blade::new(&pts, &hw, t, nrm), 0.05));
    for sg in [-1.0, 1.0] {
        // midrib
        ops.push(add(
            Cone(pts[0] + nrm * sg * 0.25 * t, pts[pts.len() - 2] + nrm * sg * 0.25 * t, cfg.r_feature(0.2), cfg.r_feature(0.12)),
            0.05,
        ));
    }
    ops
}

/// Round parma centred on c facing nrm. Returns (ops, det).
fn shield_ops(cfg: &Cfg, c: V3, nrm: V3, up: V3, rr: f64) -> [Vec<Op>; 2] {
    let u = up.cross(nrm).unit();
    let vv = nrm.cross(u);
    let t = cfg.pick(0.42, 0.55);
    // dished face
    let ops = vec![
        add(flat_ellipse(c, u, vv, nrm, rr, rr, t), 0.0),
        add(Ellipsoid(c + nrm * 0.1, v(rr * 0.98, rr * 0.98, 0.55), M3([u, vv, nrm])), 0.2),
    ];
    // rolled rim raised inner ring boss boss flange
    let mut det = vec![
        add(Ring(c + nrm * 0.25, nrm.unit(), rr - 0.15, cfg.r_feature(0.42)), 0.06),
        add(Ring(c + nrm * 0.62, nrm.unit(), rr * 0.52, cfg.r_feature(0.22)), 0.05),
        add(Ellipsoid(c + nrm * 0.55, v(1.25, 1.25, 0.95), M3([u, vv, nrm])), 0.12),
        add(Ring(c + nrm * 0.6, nrm.unit(), 1.35, cfg.r_feature(0.2)), 0.05),
    ];
    for a in linspace(0.0, 2.0 * PI, 16 + 1).take(16) {
        // rivets
        let p = c + nrm * 0.62 + (u * a.cos() + vv * a.sin()) * (rr - 0.85);
        det.push(add(Sphere(p, cfg.pick(0.22, 0.5)), 0.03));
    }
    for a in linspace(0.0, 2.0 * PI, 4 + 1).take(4) {
        // four bolts on the boss flange
        let p = c + nrm * 0.75 + (u * (a + 0.4).cos() + vv * (a + 0.4).sin()) * 1.35;
        det.push(add(Sphere(p, cfg.pick(0.2, 0.5)), 0.03));
    }
    [ops, det]
}

/// Wooden rudis lying flat on the sand: blade along d, grip and round pommel.
fn practice_sword_ops(cfg: &Cfg, c: V3, d: V3, hh: f64) -> Vec<Op> {
    let d = v(d[0], d[1], 0.0).unit();
    let side = UP.cross(d);
    let z = hh + 0.25;
    let t = cfg.pick(0.7, 1.05);
    let pts = linspace(0.0, 1.0, 5).map(|u| c + d * (1.5 + 4.6 * u) + v(0.0, 0.0, z - c[2])).collect::<Vec<_>>();
    let hw = vec![0.55, 0.52, 0.5, 0.45, 0.32];
    let mut ops = vec![add(Blade::new(&pts, &hw, t, UP), 0.05)];
    let g0 = c + v(0.0, 0.0, z - c[2]);
    ops.push(add(Cuboid(g0 + d * 1.35, v(0.95, 0.28, 0.38), 0.1, M3([side, d, UP])), 0.05)); // guard
    ops.push(add(Cone(g0 + d * 1.2, g0 - d * 0.9, 0.36, 0.33), 0.05)); // grip
    ops.push(add(Sphere(g0 - d * 1.15, 0.5), 0.05)); // pommel
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1112;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.092);
    let mut rng = Rng::new(seed);
    let p = pose(hh);
    let jt = p.solve();
    let (s, rc, rp, rh, hs) = (jt.s, jt.rc, jt.rp, jt.rh, jt.hs);
    let (upc, fwdc, sidec) = (rc * UP, rc * v(0.0, -1.0, 0.0), rc * v(1.0, 0.0, 0.0));
    let (upp, fwdp) = (rp * UP, rp * v(0.0, -1.0, 0.0));
    let pc = |q: V3| jt.chest + rc * (q * s);
    let mut ops = pose::torso(&jt, -0.2, 1.08);
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.0, true));
        ops.extend(pose::leg(&jt, sx, 0.97));
        let (bb, bd) = pose::boot_ops(&jt, sx, false, 0.22, hh);
        ops.extend(bb);
        det.extend(bd);
    }
    let (hb, hd) = pose::head(cfg, &jt, false, false, 1.08, false);
    let pp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    det.extend(hd);
    // cuirass: moulded leather over the ribcage, rolled lower edge
    ops.push(add(Ellipsoid(pc(v(0.0, 0.05, 0.1)), v(3.55, 2.5, 3.05) * s, rc), 0.5));
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(pc(v(sx * 1.5, -1.45, 0.65)), v(1.6, 1.05, 1.3) * s, rc), 0.6)); // moulded pectorals
    }
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 34.0), h);
    f.apply_ops(&ops);
    let n_a = Noise3::new(1.3, seed);
    f.ripple(0.5, |p| 0.035 * n_a.at(p)); // faint skin texture
    f.apply_each(&det);
    // cuirass details: lower edge roll, sternal groove, studs
    let edge = pose::surface_ring(&f, pc(v(0.0, 0.05, -2.55)), upc, fwdc, 36, 0.05, 8.0, None);
    for (a, b) in edge.iter().copied().zip([&edge[1..], &edge[..1]].concat().iter().copied()) {
        if (b - a).len() < 2.0 {
            f.add(Cone(a, b, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.1);
        }
    }
    f.sub(Cone(pc(v(0.0, -2.62, 1.4)), pc(v(0.0, -2.55, -1.6)), 0.1 * s, 0.1 * s), 0.06); // sternal groove
    for zz in [-1.8, -0.9, 0.0] {
        for a in linspace(-2.6, 2.6, 10) {
            if a.abs() < 0.25 {
                continue;
            }
            let d = fwdc * a.cos() + sidec * a.sin();
            if let Some(q) = f.surface_point(pc(v(0.0, 0.05, zz)), d, 8.0) {
                f.add(Sphere(q, cfg.pick(0.23, 0.5)), 0.03);
            }
        }
    }
    // belt with a square plate
    let wc = jt.pelvis + rp * (v(0.0, 0.0, 1.55) * s);
    let belt = pose::surface_ring(&f, wc, upp, fwdp, 40, 0.08, 12.0, None);
    pose::add_strap(&mut f, &belt, wc, 1.3 * s, cfg.fdm_min(0.5 * s, 1.0), true, 0.1, 2.5);
    let q = f.surface_point(wc, fwdp, 6.0);
    if let Some(q) = q {
        let mm = M3([rp * v(1.0, 0.0, 0.0), fwdp, upp]);
        f.add(Cuboid(q + fwdp * 0.35, v(0.9, cfg.fdm_min(0.25, 0.5), 0.75), 0.12, mm), 0.05);
        f.sub(Cuboid(q + fwdp * 0.68, v(0.55, 0.12, 0.42), 0.06, mm), 0.03);
    }
    // pteruges: leather strips hanging from the belt, studded near the tips
    let tst = cfg.pick(0.6, 1.0);
    for j in 0..16 {
        let a = 2.0 * PI * (j as f64 + 0.5) / 16.0;
        let dirp = rp * v(a.sin(), -a.cos(), 0.0);
        let Some(top) = f.surface_point(wc - upp * 0.7 * s, dirp, 7.0) else { continue };
        let ll = if a.sin().abs() < 0.6 { 4.2 * s } else { 3.0 * s }; // shorter over the hips so the legs can stride
        let bot = top - upp * ll + dirp * 0.75 * s;
        let side = upp.cross(dirp);
        let mid = (top + bot) / 2.0 + dirp * 0.1;
        let ax = (bot - top).unit();
        let mm = M3([side, ax.cross(side).unit(), ax]);
        f.add(Cuboid(mid, v(0.62 * s, 0.5 * tst, 0.5 * ll), 0.2, mm), 0.08);
        f.add(Sphere(bot - ax * 0.55 + mm.0[1] * 0.5 * tst, cfg.pick(0.2, 0.5)), 0.03);
    }
    // manica on the spear arm: overlapping bands, wider at their lower edge
    let (sh, el, wr) = (jt.sh[-1.0], jt.elbow[-1.0], jt.wrist[-1.0]);
    let segs = vec![(sh, el, 1.18, 0.98, 5), (el, wr, 0.98, 0.78, 5)];
    for (a, b, r0, r1, n) in segs.iter().copied() {
        for i in 0..n {
            let (t0, t1) = (i as f64 / n as f64, (i as f64 + 1.0) / n as f64);
            let (p0, p1) = (a + (b - a) * (t0 - 0.02), a + (b - a) * t1);
            let r = r0 + (r1 - r0) * t0;
            f.add(Cone(p0, p1, r * s * 0.96, r * s * 1.07), 0.04);
        }
    }
    f.add(Sphere(el, 1.08 * s), 0.25); // elbow cop
    // tall curved shoulder guard (galerus) rising beside the head on the spear side
    let so = sh + sidec * -0.9 * s + upc * 1.0 * s;
    let gn = (-sidec * 1.0 + upc * 0.25).unit();
    let gu = gn.cross(fwdc).unit();
    let gv = gn.cross(gu);
    let tg = cfg.pick(0.38, 0.55);
    f.add(flat_ellipse(so + gu * 1.3 * s, gu, gv, gn, 2.6 * s, 2.0 * s, tg), 0.25);
    f.add(Ellipsoid(sh - sidec * 0.4 * s + upc * 0.2 * s, v(1.55, 1.6, 1.25) * s, rc), 0.3); // shoulder cap
    for i in 0..3 {
        // stepped ridges on the guard
        f.add(Ring(so + gu * 1.3 * s + gn * tg, gn.unit(), (0.8 + 0.55 * i as f64) * s, cfg.r_feature(0.16)), 0.03);
    }
    // forward-leg greave with a knee disc; cloth wraps on the rear shin
    let (kn, an) = (jt.knee[1.0], jt.ankle[1.0]);
    f.add(Cone(kn + (an - kn) * 0.12, an + (kn - an) * 0.2, 1.22 * s, 0.98 * s), 0.12);
    f.add(Ring(kn + (an - kn) * 0.12, (an - kn).unit(), 1.18 * s, cfg.r_feature(0.26)), 0.06); // rolled top
    f.add(Ellipsoid(kn + fwdp * 0.75 * s, v(0.95, 0.4, 0.95) * s, basis(fwdp, UP)), 0.15); // knee disc
    if let Some(shin_f) = f.surface_point(kn + (an - kn) * 0.5, -(an - kn).cross(v(1.0, 0.0, 0.0)).unit(), 4.0) {
        // a raised spine down the front of the greave
        f.add(
            Cone(
                kn + (an - kn) * 0.18 + (shin_f - (kn + (an - kn) * 0.5)),
                shin_f + (an - kn) * 0.35,
                cfg.r_feature(0.2),
                cfg.r_feature(0.2),
            ),
            0.08,
        );
    }
    let (kr, ar) = (jt.knee[-1.0], jt.ankle[-1.0]);
    for t in linspace(0.18, 0.72, 5) {
        let q = kr + (ar - kr) * t;
        f.add(Ring(q, (ar - kr).unit(), (1.02 - 0.22 * t) * s, cfg.r_feature(0.22)), 0.06);
    }
    for sx in [-1.0, 1.0] {
        // sandal lacing over the low boots
        let a2 = jt.ankle[sx];
        for zz in [0.25, 0.85] {
            f.add(Ring(a2 + v(0.0, 0.0, zz), UP, 0.98 * s, cfg.r_feature(0.18)), 0.04);
        }
    }
    // helmet: skull, broad brim, cheek guards, crest
    let (up_h, fwd_h) = (rh * UP, rh * v(0.0, -1.0, 0.0));
    f.add(Ellipsoid(pp(v(0.0, 0.25, 0.55)), v(2.2, 2.45, 2.15) * hs, rh), 0.12);
    // brim
    f.add(
        flat_ellipse(
            pp(v(0.0, 0.25, -0.05)),
            rh * v(1.0, 0.0, 0.0),
            rh * v(0.0, 1.0, 0.0),
            up_h,
            3.1 * hs,
            3.35 * hs,
            cfg.pick(0.32, 0.5),
        ),
        0.15,
    );
    f.add(Ring(pp(v(0.0, 0.25, -0.05)), up_h.unit(), 3.0 * hs, cfg.r_feature(0.24)), 0.05); // brim edge roll
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(pp(v(sx * 1.85, -0.6, -1.0)), v(0.5, 1.05, 1.15) * hs, rh), 0.2); // cheek guards
    }
    let cr0 = pp(v(0.0, -2.3, 2.0));
    let crest = vec![
        pp(v(0.0, -2.75, 1.45)),
        pp(v(0.0, -2.55, 2.65)),
        pp(v(0.0, -1.4, 3.55)),
        pp(v(0.0, 0.4, 3.95)),
        pp(v(0.0, 2.0, 3.45)),
        pp(v(0.0, 2.85, 2.1)),
    ];
    let hw_c = vec![0.45, 0.85, 1.05, 1.1, 0.95, 0.5];
    // centreline pushed down into the dome
    let crest_in = crest.iter().copied().map(|q| q - up_h * 0.55 * hs).collect::<Vec<_>>();
    f.add(
        Blade::new(
            &crest_in,
            &hw_c.iter().copied().map(|w| w * hs).collect::<Vec<_>>(),
            cfg.pick(0.85, 1.1),
            rh * v(1.0, 0.0, 0.0),
        ),
        0.15,
    );
    if !cfg.fdm {
        for i in 1..crest.len() - 1 {
            // grooves down the crest sides
            for sx in [-1.0, 1.0] {
                let o = rh * v(sx * 0.5 * cfg.pick(0.85, 1.1) + sx * 0.03, 0.0, 0.0);
                f.sub(Cone(crest[i] + o, crest[i] - up_h * 0.9 * hs + o, 0.07, 0.07), 0.02);
            }
        }
    }
    f.add(Sphere(cr0 + fwd_h * 0.4 * hs, 0.45 * hs), 0.1); // curled front of the crest
    // face: short beard, scowl
    f.add(Ellipsoid(pp(v(0.0, -1.35, -1.7)), v(1.35, 1.0, 0.85) * hs, rh), 0.25);
    for x in linspace(-1.0, 1.0, 7) {
        f.sub(
            Cone(
                pp(v(x * 1.1, -1.95 + 0.45 * x.abs(), -1.25)),
                pp(v(x * 0.9, -2.15 + 0.35 * x.abs(), -2.15)),
                0.06 * hs,
                0.06 * hs,
            ),
            0.03,
        );
    }
    for sx in [-1.0, 1.0] {
        // knitted brows
        f.add(
            Cone(pp(v(sx * 0.15, -2.25, 0.42)), pp(v(sx * 0.95, -2.1, 0.32)), cfg.r_feature(0.16 * hs), cfg.r_feature(0.16 * hs)),
            0.08,
        );
    }
    // spear (right fist, overhand)
    let hr = jt.hand[-1.0];
    let tgt = v(-2.6, -10.0, hh + 22.6);
    let ax = (tgt - hr).unit();
    f.apply_each(&{
        let (a, b) = pose::fist(cfg, hr, -ax, v(-0.6, 0.3, 1.0), s);
        a.into_iter().chain(b).collect::<Vec<_>>()
    });
    f.apply_each(&spear_ops(cfg, hr, ax));
    // shield on the left forearm, fist on the grip behind the boss
    let (hl, ell) = (jt.hand[1.0], jt.elbow[1.0]);
    f.apply_each(&{
        let (a, b) = pose::fist(cfg, hl, UP, (ell - hl).unit() * -1.0 + v(0.0, -0.3, 0.0), s);
        a.into_iter().chain(b).collect::<Vec<_>>()
    });
    let sn = v(0.3, -1.0, 0.05).unit();
    let sc = hl + sn * 1.2 + v(0.0, 0.0, 0.6);
    let [soo, sd] = shield_ops(cfg, sc, sn, UP, 4.6);
    f.apply_each(&soo);
    f.apply_each(&sd);
    f.add(Cone(hl, (ell + hl) / 2.0 + sn * 0.6, 0.7 * s, 0.7 * s), 0.3); // forearm strap to the shield back
    // trim to the base footprint, flatten the soles
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);
    let crown = jt.crown[2] - hh;
    let top = f.surface_point(pp(v(0.0, 0.25, 0.5)), up_h, 6.0).ok_or("no helmet")?;
    // arena sand: dropped practice sword, drag scuffs, stones
    let mut gops = practice_sword_ops(cfg, v(4.4, 4.6, hh), v(0.35, 1.0, 0.0), hh);
    for _ in 0..5 {
        let c = v(rng.uniform(-8.0, 8.0), rng.uniform(-8.0, 8.0), hh + 0.05);
        let ankle = |sx: f64| (c[0] - jt.ankle[sx][0]).hypot(c[1] - jt.ankle[sx][1]);
        if c[0].hypot(c[1]) > 9.5 || (c[0] - 4.4).hypot(c[1] - 6.5) < 3.0 || ankle(-1.0).min(ankle(1.0)) < 3.0 {
            continue;
        }
        gops.push(add(
            Ellipsoid(c, v(rng.uniform(0.5, 0.9), rng.uniform(0.4, 0.7), 0.4), rot(0.0, 0.0, rng.uniform(0.0, 180.0))),
            0.1,
        ));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let mut base = textured_base(diam, Style::Earth, seed, cfg)?;
    for [a, b] in [[[-2.6_f64, 7.6], [-2.4, 5.8]], [[-1.6, 7.9], [-1.7, 6.0]]] {
        // drag marks behind the rear foot
        let mut g = Field::new(
            v(a[0].min(b[0]) - 1.0, a[1].min(b[1]) - 1.0, hh - 1.0),
            v(a[0].max(b[0]) + 1.0, a[1].max(b[1]) + 1.0, hh + 0.6),
            cfg.vox(0.08),
        );
        g.add(Cone(v(a[0], a[1], hh + 0.1), v(b[0], b[1], hh + 0.1), 0.25, 0.25), 0.05);
        base = base.difference(&g.to_solid()?);
    }
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("crown", crown), ("helmet_top", top[2] - hh)])
}
