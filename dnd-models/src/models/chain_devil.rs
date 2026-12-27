//! Chain Devil (Kyton), Medium, 25 mm base: a gaunt devil swathed head to foot in barbed chains,
//! striding forward through a dungeon with two long hooked chains lashing out from its fists, more chains
//! writhing round it as if alive.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, V3, linspace, rot, v};
use crate::kits::monster::chain_devil::{Link, chain};
use crate::kits::pose::{Pose, Sides};
use crate::kits::{bones, fiend, pose};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

fn spiral(a: V3, b: V3, rad: f64, turns: f64, n: usize, phase: f64) -> Vec<V3> {
    let (a, b) = (a, b);
    let ax = (b - a).unit();
    let u = ax.cross(v(0.3, 0.2, 1.0)).unit();
    let vv = ax.cross(u);
    linspace(0.0, 1.0, n)
        .map(|t| a + (b - a) * t + (u * (phase + 2.0 * PI * turns * t).cos() + vv * (phase + 2.0 * PI * turns * t).sin()) * rad)
        .collect::<Vec<_>>()
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 8585;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.105, 0.115));
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let pose = Pose {
        scale: 0.98,
        pelvis: v(0.0, 1.0, zz(13.4)),
        pelvis_rot: v(6.0, 0.0, -8.0),
        chest_rot: v(10.0, 0.0, -10.0),
        head_rot: v(-8.0, 0.0, 10.0),
        span_mul: 0.95,
        head_scale: 1.0,
        ankle: Sides(v(-2.4, 4.0, zz(1.5)), v(2.2, -2.6, zz(1.5))),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        hand: Sides(v(-6.4, -3.0, zz(19.0)), v(5.6, -4.6, zz(15.0))),
        elbow_pole: Sides(v(-0.9, 0.5, -0.6), v(0.8, 0.5, -0.6)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let mut ops = pose::torso(&jt, -0.6, 0.92);
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 0.82, true));
        ops.extend(pose::leg(&jt, sx, 0.85));
        let (an, tf) = (jt.ankle[sx], jt.toe[sx]);
        let fc = v(an[0], an[1], zz(0.55)) + tf * 1.1;
        ops.push(add(Ellipsoid(fc, v(0.8, 1.8, 0.55), M3([tf.cross(v(0.0, 0.0, 1.0)), tf, v(0.0, 0.0, 1.0)])), 0.4));
    }
    let (hb, hd) = pose::head(cfg, &jt, false, false, 0.9, false);
    let pp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    let mut det = hd;
    let mut fists = Pair([V3::default(); 2]);
    for sx in [-1.0, 1.0] {
        let c = jt.hand[sx];
        let ax = v(sx * 0.3, -0.4, 1.0).unit();
        let (fb, fd) = pose::fist(cfg, c, ax, (c - jt.elbow[sx]).unit(), 1.0);
        ops.extend(fb);
        det.extend(fd);
        fists[sx] = c;
    }
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(31.0)), h);
    f.apply_ops(&ops);
    f.apply_each(&det);
    let (hs, rh) = (jt.hs, jt.rh);
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r * hs, rh);
    // gaunt grimace through a gap in the chains
    f.sub(ee(v(0.0, -2.25, -1.45), v(0.95, 0.38, 0.36)), 0.08); // a wide grimace, lips drawn back
    for j in 0..8 {
        let x = -0.63 + 0.18 * j as f64;
        // upper teeth
        f.add(Cone(pp(v(x, -2.0, -1.18)), pp(v(x, -2.12, -1.5)), cfg.r_feature(0.16), cfg.r_feature(0.14)), 0.02);
        // lower teeth
        f.add(Cone(pp(v(x * 0.95, -2.0, -1.78)), pp(v(x * 0.95, -2.12, -1.47)), cfg.r_feature(0.16), cfg.r_feature(0.14)), 0.02);
    }
    for sx in [-1.0, 1.0] {
        f.sub(Sphere(pp(v(sx * 0.62, -2.2, 0.05)), 0.45 * hs), 0.12); // deep sockets
        f.add(Sphere(pp(v(sx * 0.62, -1.95, 0.02)), cfg.r_feature(0.32)), 0.04); // the eyes, bright in them
        // a heavy, gaunt brow
        f.add(Cone(pp(v(sx * 1.05, -2.0, 0.6)), pp(v(sx * 0.15, -2.25, 0.4)), cfg.r_feature(0.24), cfg.r_feature(0.22)), 0.1);
        f.sub(ee(v(sx * 0.95, -1.75, -0.8), v(0.35, 0.35, 0.45)), 0.12); // hollow cheeks
        // the grimace's tendons
        f.add(Cone(pp(v(sx * 0.98, -1.95, -1.1)), pp(v(sx * 0.75, -2.15, -1.7)), cfg.r_feature(0.2), cfg.r_feature(0.2)), 0.08);
    }
    // gaunt anatomy between the wraps: ribs, sternum, collarbones, vertebrae, sinew on the limbs
    let rc = jt.rc;
    for j in 0..6 {
        for sx in [-1.0, 1.0] {
            let mut arc = Vec::new();
            for a in linspace(-45.0, 55.0, 8) {
                // round the flank, dropping toward the front
                let ar = a.to_radians();
                if let Some(q) = f.surface_point(
                    jt.chest + rc * v(0.0, 0.0, (1.3 - 0.55 * j as f64 - 0.011 * (a + 45.0)) * s),
                    (rc * v(sx * ar.cos(), -ar.sin(), -0.18)).unit(),
                    8.0,
                ) {
                    arc.push(q);
                }
            }
            for (q0, q1) in arc.windows(2).map(|w| (w[0], w[1])) {
                f.add(Cone(q0, q1, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.2);
            }
        }
    }
    let st = linspace(-1.6, 1.8, 6)
        .map(|z| f.surface_point(jt.chest + rc * v(0.0, 0.0, z * s), (rc * v(0.0, -1.0, 0.0)).unit(), 8.0))
        .collect::<Vec<_>>();
    let st = st.into_iter().flatten().collect::<Vec<_>>();
    for (q0, q1) in st.windows(2).map(|w| (w[0], w[1])) {
        f.add(Cone(q0, q1, cfg.r_feature(0.32), cfg.r_feature(0.32)), 0.15); // the sternum
    }
    for sx in [-1.0, 1.0] {
        // collarbone
        f.add(
            Cone(
                jt.chest + rc * v(0.2 * sx, -1.6, 2.4) * s,
                jt.sh[sx] + v(0.0, -0.6, 0.2),
                cfg.r_feature(0.36),
                cfg.r_feature(0.36),
            ),
            0.25,
        );
    }
    for j in 0..9 {
        if let Some(q) = f.surface_point(
            jt.pelvis + (jt.chest + rc * v(0.0, 0.0, 2.6) - jt.pelvis) * (j as f64 / 8.0),
            (rc * v(0.0, 1.0, 0.0)).unit(),
            8.0,
        ) {
            f.add(Ellipsoid(q - (rc * v(0.0, 1.0, 0.0)).unit() * 0.1, v(0.42, 0.28, 0.3), rc), 0.25); // vertebrae down the back
        }
    }
    for sx in [-1.0, 1.0] {
        // sinews along the limbs
        for [aa, b] in
            [[jt.sh[sx], jt.elbow[sx]], [jt.elbow[sx], jt.wrist[sx]], [jt.hip[sx], jt.knee[sx]], [jt.knee[sx], jt.ankle[sx]]]
        {
            let axx = (b - aa).unit();
            let u = axx.cross(v(0.2, 0.3, 1.0)).unit();
            let vv = axx.cross(u);
            for kk in 0..3 {
                let ang = 2.0 * PI * kk as f64 / 3.0 + 0.4 * sx;
                let d = u * ang.cos() + vv * ang.sin();
                let q0 = f.surface_point(aa + (b - aa) * 0.18, d, 4.0);
                let q1 = f.surface_point(aa + (b - aa) * 0.82, d, 4.0);
                if let (Some(q0), Some(q1)) = (q0, q1) {
                    f.add(Cone(q0 - d * 0.08, q1 - d * 0.08, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.2);
                }
            }
        }
    }
    // chains wound round the body: arms, legs, torso, head
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (jt.sh[sx], jt.elbow[sx], jt.wrist[sx]);
        chain(cfg, &mut f, &spiral(sh, el, 1.0 * s, 1.8, 40, sx), 0.9, 0.03);
        chain(cfg, &mut f, &spiral(el, wr, 0.8 * s, 2.0, 40, sx + 1.0), 0.85, 0.03);
        let (hp, kn, an) = (jt.hip[sx], jt.knee[sx], jt.ankle[sx]);
        chain(cfg, &mut f, &spiral(hp, kn, 1.55 * s, 1.7, 40, sx), 0.95, 0.03);
        chain(cfg, &mut f, &spiral(kn, an, 1.05 * s, 2.0, 40, sx + 2.0), 0.9, 0.03);
    }
    let pc = |q: V3| jt.chest + jt.rc * (q * s);
    chain(
        cfg,
        &mut f,
        &spiral(jt.pelvis + v(0.0, 0.0, 0.6), jt.chest + jt.rc * v(0.0, 0.0, 2.2), 2.95 * s, 2.6, 40, 0.0),
        1.0,
        0.03,
    );
    // crossing the chest
    chain(
        cfg,
        &mut f,
        &[pc(v(-3.4, -0.6, 2.2)), pc(v(0.0, -2.6, 0.4)), pc(v(3.0, -2.2, -2.0)), pc(v(2.8, 0.0, -2.6))],
        1.0,
        0.03,
    );
    chain(
        cfg,
        &mut f,
        &[pc(v(3.4, -0.6, 2.2)), pc(v(0.0, -2.6, 0.2)), pc(v(-3.0, -2.2, -2.2)), pc(v(-2.8, 0.0, -2.8))],
        1.0,
        0.03,
    );
    // and crossing the back
    chain(cfg, &mut f, &[pc(v(-3.3, 0.5, 2.3)), pc(v(0.0, 2.3, 0.4)), pc(v(2.9, 1.9, -2.1)), pc(v(2.8, 0.2, -2.7))], 1.0, 0.03);
    chain(cfg, &mut f, &[pc(v(3.3, 0.5, 2.3)), pc(v(0.0, 2.3, 0.2)), pc(v(-2.9, 1.9, -2.3)), pc(v(-2.8, 0.2, -2.9))], 1.0, 0.03);
    let hc = jt.head;
    // round the head: a band over the crown and one round the back of the skull, the face left open
    for [z, a0, a1, rr] in [[1.3, -40.0, 220.0, 1.85], [-0.35, -15.0, 195.0, 2.05]] {
        let pts = linspace(a0, a1, 22)
            .map(|a| hc + rh * (v(rr * a.to_radians().cos(), (rr + 0.12) * a.to_radians().sin(), z) * hs))
            .collect::<Vec<_>>();
        chain(cfg, &mut f, &pts, 0.8, 0.03);
    }
    // over the top
    chain(
        cfg,
        &mut f,
        &linspace(0.0, 1.0, 10)
            .map(|t| hc + rh * (v(0.0, -1.2 + 3.2 * t, 2.05 - 1.6 * (t - 0.45).powi(2)) * hs))
            .collect::<Vec<_>>(),
        0.8,
        0.03,
    );
    // the two lashes swinging from the fists, ending in barbed hooks
    for ctrl in [
        [fists[-1.0], fists[-1.0] + v(-2.0, 0.5, 4.0), v(-9.6, -3.0, zz(14.0)), v(-7.6, -7.6, zz(1.4))],
        [fists[1.0], fists[1.0] + v(2.6, -1.0, -1.0), v(9.0, -6.0, zz(6.0)), v(6.0, -9.0, zz(1.2))],
    ] {
        let pts = linspace(0.0, 1.0, 40).map(|t| fiend::cubic(&ctrl, t)).collect::<Vec<_>>();
        let end = chain(cfg, &mut f, &pts, 1.1, 0.03).ok_or("no links")?;
        let td = (pts[pts.len() - 1] - pts[pts.len() - 3]).unit();
        let hu = (td.cross(v(0.0, 0.0, 1.0)) + v(0.0, 0.0, 0.01)).unit();
        f.add(Ring(end + td * 0.6, hu.unit(), 0.42, cfg.r_feature(0.22)), 0.03); // the eye of the hook
        let sh0 = end + td * 0.95;
        f.add(Cone(sh0, sh0 + td * 1.5, cfg.r_feature(0.42), cfg.r_feature(0.38)), 0.05); // shank
        let b0 = sh0 + td * 1.5;
        let bend = b0 + td * 0.7 + hu * 0.75;
        let pt = b0 + hu * 1.35 - td * 0.55;
        // the curve, tapering to a point
        f.apply_ops(&bones::bezier_tube(b0, bend, pt, cfg.r_feature(0.38), cfg.tip(0.12), 9, 0.04));
        // the barb
        f.add(
            Cone(
                pt - (pt - bend).unit() * 0.5 + hu * 0.05,
                pt - (pt - bend).unit() * 0.5 + td * 0.55 - hu * 0.15,
                cfg.r_feature(0.24),
                cfg.tip(0.1),
            ),
            0.03,
        );
        // a spur on the shank
        f.add(Cone(sh0 + td * 0.3, sh0 + td * 0.3 - hu * 0.9 + td * 0.35, cfg.r_feature(0.3), cfg.tip(0.1)), 0.03);
    }
    // a chain coiling on the floor from the left ankle, carrying part of the weight
    let an = jt.ankle[1.0];
    let pts = [
        vec![an + v(0.6, -0.2, -0.4)],
        linspace(2.0, 2.0 + 2.0 * PI * 1.2, 30)
            .map(|a| v(3.6 + 2.2 * a.cos(), -4.6 + 2.2 * a.sin(), zz(0.45)))
            .collect::<Vec<_>>(),
    ]
    .concat();
    chain(cfg, &mut f, &pts, 1.0, 0.03);
    // hooks and blades set into the bindings
    for _ in 0..14 {
        // small curved barbs set in the bindings
        let o = vec![jt.chest, jt.pelvis][rng.integers(0, 2) as usize];
        let d = rng.normal3(0.0, 1.0).zip(v(1.0, 0.6, 0.6), |a, b| a * b).unit();
        if let Some(tp) = f.surface_point(o, d, 8.0) {
            if tp[2] > zz(6.0) {
                let dn = (d - v(0.0, 0.0, 1.0) * 0.8).unit();
                f.apply_ops(&bones::bezier_tube(
                    tp - d * 0.15,
                    tp + d * 0.5,
                    tp + d * 0.45 + dn * 0.45,
                    cfg.r_feature(0.33),
                    cfg.tip(0.1),
                    5,
                    0.04,
                ));
            }
        }
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let tp = f.surface_point(hc, v(0.0, 0.0, 1.0), 6.0);
    let head_top = tp.map_or(jt.crown[2] - hh, |tp| tp[2] - hh);
    let m_fig = f.to_solid()?;
    // dungeon floor: an iron ring set in it, loose links
    // a big iron ring on a staple leaded into a floor stone, a length of loose chain, an open manacle
    let sb = v(-6.2, 6.2, zz(0.2));
    // the lead plug staple the ring, lying over
    let mut gops = vec![
        add(Cuboid(sb, v(1.6, 1.4, 0.45), 0.2, rot(0.0, 0.0, 15.0)), 0.05),
        add(Ellipsoid(sb + v(0.0, 0.0, 0.5), v(0.75, 0.6, 0.35), M3::ID), 0.1),
        add(Ring(sb + v(0.0, 0.0, 0.75), v(1.0, 0.25, 0.0).unit(), 0.6, cfg.pick(0.34, 0.5)), 0.05),
        add(Ring(sb + v(0.2, -2.0, 0.45), v(0.1, 0.25, 1.0).unit(), 2.0, cfg.pick(0.45, 0.55)), 0.05),
    ];
    for j in 0..7 {
        let c = v(-9.2 + 0.95 * j as f64, -1.0 - 0.5 * j as f64 + 0.08 * j as f64 * j as f64, zz(0.45));
        let tg = v(0.95, -0.5 + 0.16 * j as f64, 0.0).unit();
        let nrm = if j % 2 == 1 { v(0.0, 0.0, 1.0) } else { tg.cross(v(0.0, 0.0, 1.0)).unit() };
        gops.push(add(Link::new(c, tg, nrm, 0.62, 0.55, cfg.pick(0.34, 0.5)), 0.03));
    }
    let mc = v(1.5, 8.4, zz(0.55));
    // an open manacle its hinge
    gops.push(add(Ring(mc, v(0.2, 0.1, 1.0).unit(), 1.05, cfg.pick(0.4, 0.52)), 0.05));
    gops.push(sub(Cuboid(mc + v(0.9, -0.6, 0.0), v(0.5, 0.5, 0.9), 0.0, rot(0.0, 0.0, 30.0)), 0.02));
    gops.push(add(Sphere(mc + v(-1.05, 0.2, 0.0), 0.5), 0.1));
    let mut ground = Field::from_ops(&gops, cfg.vox(0.1), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
