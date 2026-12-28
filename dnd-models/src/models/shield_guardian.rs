//! Shield Guardian, Large, 50 mm base: a hulking bodyguard construct of seasoned timber bound in bronze,
//! planted in a wide guarding stance on a temple dais, a great tower shield braced forward on its right arm
//! and its left arm drawn back over its shoulder with a heavy bronze maul-fist, the socket of its master's amulet glowing in
//! its chest. Gears turn at its shoulders, elbows and knees, and a domed helm with three eye-slits sits low
//! between its shoulders.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, linspace, v};
use crate::kits::common::soft_rest;
use crate::kits::pose::{Pose, Sides};
use crate::kits::{bones, fiend};
use crate::mesh::largest;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Timber limb segment with plank grooves and bronze bands.
fn limb(cfg: &Cfg, f: &mut Field, a: V3, b: V3, ra: f64, rb: f64, bands: usize) {
    f.add(Cone(a, b, ra, rb), 0.2);
    let ax = (b - a).unit();
    let ref_ = ax.cross(v(0.3, 0.2, 1.0)).unit();
    for j in 0..cfg.choose(6, 0) {
        // plank grooves (FDM: left off)
        let ang = 2.0 * PI * j as f64 / 6.0;
        let d = ref_ * ang.cos() + ax.cross(ref_) * ang.sin();
        f.sub(Cone(a + ax * 0.6 + d * ra * 1.02, b - ax * 0.6 + d * rb * 1.02, 0.18, 0.18), 0.04);
    }
    for t in linspace(0.18, 0.82, bands) {
        let c = a + (b - a) * t;
        let r = ra + (rb - ra) * t;
        f.add(Ring(c, ax.unit(), r + 0.05, 0.42), 0.08);
        for j in 0..5 {
            let ang = 2.0 * PI * j as f64 / 5.0;
            let d = ref_ * ang.cos() + ax.cross(ref_) * ang.sin();
            f.add(Sphere(c + d * (r + 0.42), cfg.r_feature(0.3)), 0.03);
        }
    }
}

fn gear(cfg: &Cfg, f: &mut Field, c: V3, axis: V3, rr: f64) {
    let ax = axis.unit();
    f.add(Cone(c - ax * 0.55, c + ax * 0.55, rr, rr), 0.1);
    let ref_ = ax.cross(v(0.3, 0.2, 1.0)).unit();
    for j in 0..12 {
        let ang = 2.0 * PI * j as f64 / 12.0;
        let d = ref_ * ang.cos() + ax.cross(ref_) * ang.sin();
        f.add(
            Cuboid(c + d * (rr + 0.3), v(cfg.pick(0.42, 0.52), 0.45, cfg.pick(0.55, 0.62)), 0.1, M3([ax.cross(d), d, ax])),
            0.04,
        );
    }
    f.add(Sphere(c + ax * 0.6, rr * 0.35), 0.1); // hub
}

fn ry_(deg: f64) -> M3 {
    let a = deg.to_radians();
    M3([v(a.cos(), 0.0, -a.sin()), v(0.0, 1.0, 0.0), v(a.sin(), 0.0, a.cos())])
}

fn rz_(deg: f64) -> M3 {
    let a = deg.to_radians();
    M3([v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0), v(0.0, 0.0, 1.0)])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1142;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.15);
    let at_z = move |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let pose = Pose {
        scale: 1.6,
        pelvis: v(0.0, 1.5, at_z(15.6)),
        pelvis_rot: v(6.0, 0.0, 8.0),
        chest_rot: v(14.0, 0.0, 10.0),
        head_rot: v(-10.0, 0.0, -12.0),
        span_mul: 1.38,
        head_scale: 0.9,
        leg_mul: 0.92,
        ankle: Sides(v(-8.2, -1.5, at_z(3.0)), v(7.2, 4.6, at_z(3.0))),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        knee_pole: Sides(v(-0.6, -1.0, 0.0), v(0.6, -1.0, 0.0)),
        hand: Sides(v(-8.5, -7.0, at_z(24.0)), v(8.6, 7.6, at_z(33.0))),
        elbow_pole: Sides(v(-1.0, 0.3, -0.5), v(1.0, 0.8, -0.9)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let (rc, rp) = (jt.rc, jt.rp);
    let pc = |q: V3| jt.chest + rc * (q * s);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, at_z(52.0)), h);
    // barrel chest of staves bound in hoops, waist, pelvis block
    f.add(Ellipsoid(pc(v(0.0, 0.0, 0.4)), v(4.0, 3.0, 3.6) * s, rc), 0.0);
    let (wt, wb) = (pc(v(0.0, 0.0, -2.6)), jt.pelvis + rp * v(0.0, 0.0, 0.6));
    f.add(Cone(wt, wb, 1.5 * s, 1.4 * s), 0.5); // the waist core
    for j in 0..5 {
        // a segmented spine column up the back of the waist
        let q = wt + (wb - wt) * (0.1 + 0.2 * j as f64) + rc * v(0.0, 1.3, 0.0) * s;
        f.add(Cone(q - (wb - wt) * 0.06, q + (wb - wt) * 0.06, 1.0 * s, 1.0 * s), 0.1);
        // spinous process
        f.add(Cuboid(q + rc * v(0.0, 0.6, 0.0) * s, v(cfg.pick(0.35, 0.45), 0.6, cfg.pick(0.35, 0.45)) * s, 0.1, rc), 0.08);
    }
    for sx in [-1.0, 1.0] {
        // pistons either side, cylinders on the chest, rods into the pelvis
        let p0 = pc(v(sx * 2.3, -0.6, -2.4));
        let p1 = jt.pelvis + rp * v(sx * 2.2, -0.4, 0.9) * s;
        let mid = p0 + (p1 - p0) * 0.55;
        f.add(Cone(p0, mid, 0.85, 0.85), 0.15); // cylinder
        f.add(Ring(mid, (p1 - p0).unit(), 0.85, cfg.pick(0.25, 0.4)), 0.05);
        f.add(Cone(mid, p1, cfg.pick(0.42, 0.55), cfg.pick(0.42, 0.55)), 0.05); // rod
        f.add(Sphere(p1, 0.7), 0.1);
        f.add(Sphere(p0, 0.8), 0.1);
    }
    // a gear turning in the belly
    gear(cfg, &mut f, wt + (wb - wt) * 0.5 + rc * v(0.0, -1.6, 0.0) * s, rc * v(0.0, -1.0, 0.0), 1.3);
    f.add(Cuboid(jt.pelvis, v(3.0, 2.0, 1.3) * s, 0.6, rp), 0.6);
    for j in 0..cfg.choose(14, 0) {
        // staves (FDM: their grooves leave knife-edge lips)
        let a = 2.0 * PI * j as f64 / 14.0;
        let d = rc * v(a.cos() * 4.0, a.sin() * 3.0, 0.0) * s;
        f.sub(Cone(pc(v(0.0, 0.0, -2.4)) + d * 1.0, pc(v(0.0, 0.0, 3.0)) + d * 0.85, 0.2, 0.2), 0.04);
    }
    for [zz, rr] in [[2.4, 0.82], [-1.6, 0.9]] {
        // bronze hoops
        let c = pc(v(0.0, 0.0, zz));
        f.add(Ellipsoid(c, v(4.0 * rr + 0.25, 3.0 * rr + 0.25, cfg.pick(0.5, 0.65)) * s, rc), 0.1);
    }
    // amulet socket with a rune plate
    let fr = pc(v(0.0, -2.95, 0.6));
    let nf = (rc * v(0.0, -1.0, 0.1)).unit();
    f.add(Ellipsoid(fr, v(3.0, 3.0, 0.5), fiend::frame_z(nf)), 0.3);
    f.add(Ring(fr + nf * 0.4, nf.unit(), 1.5, 0.4), 0.1);
    f.add(Sphere(fr + nf * 0.2, 1.05), 0.1); // the amulet gem
    let fz = fiend::frame_z(nf);
    for j in 0..8 {
        let a = 2.0 * PI * j as f64 / 8.0;
        let q = fr + nf * 0.45 + (fz.0[0] * a.cos() + fz.0[1] * a.sin()) * 2.4;
        f.sub(
            Cuboid(
                q,
                v(0.18, 0.45, 0.2),
                0.05,
                M3([fz.0[0] * -a.sin() + fz.0[1] * a.cos(), fz.0[0] * a.cos() + fz.0[1] * a.sin(), nf]),
            ),
            0.03,
        );
    }
    // the back of the chest: a riveted boiler hatch with vents and an exposed drive gear
    let bk = pc(v(0.0, 3.0, 0.4));
    let nb = (rc * v(0.0, 1.0, 0.05)).unit();
    let fb = fiend::frame_z(nb);
    f.add(Cuboid(bk, v(2.4, 2.8, 0.45), 0.3, fb), 0.3);
    for x in [-2.0, 2.0] {
        for y in [-2.4, -0.8, 0.8, 2.4] {
            f.add(Sphere(bk + fb * v(x, y, 0.45), cfg.r_feature(0.35)), 0.03);
        }
    }
    for y in [-1.6, -0.6, 0.4].into_iter().filter(|_| !cfg.fdm) {
        // vents
        f.sub(Cuboid(bk + fb * v(0.0, y, 0.55), v(1.3, 0.18, 0.4), 0.05, fb), 0.03);
    }
    gear(cfg, &mut f, bk + fb * v(0.0, 1.6, 0.4), nb, 1.0);
    // fauld of bronze lames
    for j in 0..3 {
        let c = jt.pelvis + rp * v(0.0, -0.6, -0.4 - 1.0 * j as f64) * s;
        f.add(Ellipsoid(c, v(3.4 + 0.2 * j as f64, 2.4, cfg.pick(0.45, 0.6)) * s, rp), 0.15);
    }
    // limbs: timber segments, bronze bands, gears at the joints
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (jt.sh[sx], jt.elbow[sx], jt.wrist[sx]);
        let (hp, kn, an) = (jt.hip[sx], jt.knee[sx], jt.ankle[sx]);
        f.add(Sphere(sh, 3.1), 0.8); // heavy shoulder block
        for j in 0..3 {
            // layered bronze pauldron lames
            let q = sh + v(sx * (0.5 + 0.5 * j as f64), 0.0, 1.6 - 1.0 * j as f64);
            let rl = rc
                * M3([
                    v(
                        (sx * (20.0 + 14.0 * j as f64)).to_radians().cos(),
                        0.0,
                        -(sx * (20.0 + 14.0 * j as f64)).to_radians().sin(),
                    ),
                    v(0.0, 1.0, 0.0),
                    v(
                        (sx * (20.0 + 14.0 * j as f64)).to_radians().sin(),
                        0.0,
                        (sx * (20.0 + 14.0 * j as f64)).to_radians().cos(),
                    ),
                ]);
            f.add(Ellipsoid(q, v(3.2 - 0.3 * j as f64, 3.0, cfg.pick(0.6, 0.85)), rl), 0.25);
            f.add(Sphere(q + rl * v(0.0, -2.4, 0.5), cfg.r_feature(0.4)), 0.03);
        }
        limb(cfg, &mut f, sh, el, 2.0, 1.7, 2);
        limb(cfg, &mut f, el, wr, 1.75, 1.5, 2);
        limb(cfg, &mut f, hp, kn, 2.4, 2.0, 2);
        limb(cfg, &mut f, kn, an, 2.0, 1.75, 2);
        gear(cfg, &mut f, sh + v(sx * 2.2, 0.0, 0.3), v(sx * 1.0, 0.0, 0.0), 1.7);
        gear(
            cfg,
            &mut f,
            el,
            if (el - sh).cross(wr - el).len() > 0.001 { (el - sh).cross(wr - el).unit() } else { v(1.0, 0.0, 0.0) },
            1.3,
        );
        gear(cfg, &mut f, kn + v(sx * 1.6, 0.0, 0.0), v(sx * 1.0, 0.0, 0.0), 1.5);
        f.add(Sphere(kn, 2.1), 0.4);
        // block feet with bronze toe caps
        let tf = jt.toe[sx];
        let fc = v(an[0], an[1], at_z(1.2)) + tf * 1.4;
        let rff = M3([tf.cross(v(0.0, 0.0, 1.0)), tf, v(0.0, 0.0, 1.0)]);
        f.add(Cuboid(fc, v(2.0, 3.0, 1.2), 0.5, rff), 0.5);
        f.add(Ellipsoid(fc + tf * 2.6 + v(0.0, 0.0, -0.1), v(2.1, 1.1, 1.1), rff), 0.3);
        f.add(Cone(an + v(0.0, 0.0, 0.6), fc + v(0.0, 0.0, 0.6), 1.9, 1.9), 0.5);
    }
    // head: squat domed helm with three eye slits
    let rh = jt.rh;
    let hc = jt.head + rh * v(0.0, 0.0, -1.0);
    f.add(Cone(jt.neck - v(0.0, 0.0, 1.5), hc, 2.0, 2.0), 0.5);
    f.add(Ellipsoid(hc, v(2.6, 2.6, 2.6), rh), 0.5);
    f.add(Ring(hc + rh * v(0.0, 0.0, -0.4), (rh * v(0.0, 0.0, 1.0)).unit(), 2.65, cfg.pick(0.5, 0.65)), 0.15); // brim band
    f.add(Cone(hc + rh * v(0.0, -0.3, 2.3), hc + rh * v(0.0, 2.4, 1.2), 0.6, 0.4), 0.2); // crest ridge
    for x in [-1.0, 0.0, 1.0] {
        // three deep eye slits, a glowing lens recessed in each
        let q = hc + rh * v(x, -2.4, 0.25 + (if x == 0.0 { 0.25 } else { 0.0 }));
        f.sub(Cuboid(q, v(cfg.pick(0.26, 0.35), 1.3, 0.6), 0.08, rh), cfg.pick(0.04, 0.12));
        if !cfg.fdm {
            f.add(Ellipsoid(q + rh * v(0.0, 0.55, 0.0), v(0.2, 0.25, 0.42), rh), 0.03);
        }
    }
    // a heavy brow guard over the slits
    f.add(Ellipsoid(hc + rh * v(0.0, -2.0, 1.05), v(2.0, 0.6, cfg.pick(0.45, 0.6)), rh), 0.2);
    for sx in [-1.0, 1.0] {
        // curved horns sweeping out and forward from the helm's sides
        let h0 = hc + rh * v(sx * 2.3, 0.2, 0.6);
        let ho = bones::bezier_tube(
            h0,
            h0 + rh * v(sx * 2.0, 0.2, 1.0),
            h0 + rh * v(sx * 2.6, -1.6, 2.6),
            cfg.pick(0.75, 0.9),
            cfg.pick(cfg.r_feature(0.3), 0.55),
            10,
            0.25,
        );
        f.apply_ops(&soft_rest(ho, 0.03));
        if !cfg.fdm {
            // horn collar
            f.add(Ring(h0 + rh * v(sx * 0.25, 0.0, 0.05), (rh * v(sx * 1.0, 0.0, 0.4)).unit(), 0.75, 0.25), 0.05);
        }
    }
    // left hand: a flanged bronze maul-fist
    let wr = jt.wrist[1.0];
    let ax = (jt.hand[1.0] - jt.elbow[1.0]).unit();
    let mc = wr + ax * 1.8;
    f.add(Cone(wr, mc + ax * 1.2, 1.9, 2.1), 0.4);
    for j in 0..6 {
        let ang = 2.0 * PI * j as f64 / 6.0;
        let ref_ = ax.cross(v(0.0, 0.0, 1.0)).unit();
        let d = ref_ * ang.cos() + ax.cross(ref_) * ang.sin();
        f.add(Cuboid(mc + d * 2.0, v(0.4, 0.9, 1.4), 0.15, M3([ax.cross(d), d, ax])), 0.1);
    }
    // the tower shield on the right arm, braced forward
    let (wl, el) = (jt.wrist[-1.0], jt.elbow[-1.0]);
    let sn = v(-0.3, -1.0, 0.05).unit();
    let sc = wl + sn * 1.8 + v(0.6, 0.0, -2.0);
    let sd = sn.cross(v(0.0, 0.0, 1.0)).unit();
    let mut rs = M3([sd, sn.cross(sd), sn]);
    if rs.0[1][2] < 0.0 {
        rs.0[1] = -rs.0[1];
        rs.0[0] = -rs.0[0];
    }
    let t_sh = 0.62;
    for i in 0..9 {
        // a curved face: vertical strips laid round an arc, the edges swept back
        let x = -4.8 + 1.2 * i as f64;
        let bend = 0.07 * x * x;
        f.add(Cuboid(sc + rs * v(x, 0.0, -bend), v(0.7, 9.0, t_sh), 0.3, rs * ry_(-(0.14 * x).atan().to_degrees())), 0.25);
    }
    for sgn in [-1.0, 1.0] {
        // bronze rim down the edges and across top and bottom
        f.add(Cone(sc + rs * v(sgn * 5.2, -9.0, -1.8), sc + rs * v(sgn * 5.2, 9.0, -1.8), 0.7, 0.7), 0.2);
        for i in 0..5 {
            let (x0, x1) = (-5.2 + 2.6 * i as f64, -5.2 + 2.6 * (i as f64 + 1.0));
            f.add(
                Cone(
                    sc + rs * v(x0, sgn * 9.0, 0.6 - 0.07 * x0 * x0),
                    sc + rs * v(x1, sgn * 9.0, 0.6 - 0.07 * x1 * x1),
                    0.65,
                    0.65,
                ),
                0.15,
            );
        }
    }
    let emb = sc + rs * v(0.0, 1.0, 0.6);
    f.add(Sphere(emb, 1.5), 0.3); // boss
    f.add(Ring(emb + rs * v(0.0, 0.0, -0.1), (rs * v(0.0, 0.0, 1.0)).unit(), 2.6, 0.38), 0.1); // emblem ring
    for j in 0..8 {
        // a sunburst of rays round the boss
        let a = 2.0 * PI * j as f64 / 8.0;
        let dv = rs * v(a.cos(), a.sin(), 0.0);
        f.add(
            Cone(
                emb + dv * 3.1 + rs * v(0.0, 0.0, -0.15),
                emb + dv * (if j % 2 == 0 { 4.4 } else { 3.8 }) + rs * v(0.0, 0.0, -0.35),
                0.42,
                cfg.r_feature(0.3),
            ),
            0.08,
        );
    }
    for x in [-3.9, 3.9] {
        for y in [-7.0, -3.5, 4.5, 7.5] {
            f.add(Sphere(sc + rs * v(x, y, 0.62 - 0.07 * x * x), cfg.r_feature(0.42)), 0.04);
        }
    }
    // battle damage: a notch hacked from the top edge, gouges across the face, a split strip
    f.sub(Cuboid(sc + rs * v(2.6, 9.4, 0.0), v(0.9, 1.4, 2.0), 0.05, rs * rz_(35.0)), 0.05);
    for [x0, y0, x1, y1] in [[-3.5, -4.0, -0.8, -6.5], [1.4, -2.0, 3.6, -4.4], [-2.5, 5.5, -0.5, 3.6]] {
        f.sub(
            Cone(sc + rs * v(x0, y0, 0.62 - 0.07 * x0 * x0 + 0.1), sc + rs * v(x1, y1, 0.62 - 0.07 * x1 * x1 + 0.1), 0.28, 0.18),
            0.04,
        );
    }
    f.sub(Cuboid(sc + rs * v(-1.2, -7.8, 0.3), v(0.14, 1.2, 1.2), 0.02, rs), 0.02);
    // the arm strap: two bronze-buckled straps from the forearm to the shield's back, and a grip
    for t in [0.25, 0.7] {
        let q = el + (wl - el) * t;
        let back = sc + rs * v(1.0 + (t - 0.5) * 2.0, -2.0 + 4.0 * t, -0.9);
        f.add(Cone(q, back, 0.55, 0.55), 0.2);
        f.add(Ring(q, (wl - el).unit(), 1.55, 0.35), 0.05);
    }
    f.add(Cone(wl, sc - sn * 0.4, 1.5, 1.5), 0.5); // the arm strap and grip into the shield
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    let tp = f.surface_point(hc, v(0.0, 0.0, 1.0), 6.0);
    let head_top = tp.map_or(hc[2] + 2.6 - hh, |tp| tp[2] - hh);
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);
    // temple dais: a carved step curving round the back of the base, an offering bowl, petals
    let (ri, ro, zt) = (16.5, r_top - 0.8, at_z(1.2));
    let step = move |p: V3| {
        let ang = p[1].atan2(p[0]);
        // only behind
        let cut = (25.0_f64.to_radians().sin() * p[0].abs() - 25.0_f64.to_radians().cos() * p[1]).max(-p[1] + 3.0);
        ((p[0].powi(2) + p[1].powi(2)).sqrt() - ro)
            .max(ri - (p[0].powi(2) + p[1].powi(2)).sqrt())
            .max((p[2] - zt).max(at_z(-0.5) - p[2]))
            .max(cut * 0.7 - 0.0 * ang)
    };
    let mut gops = vec![add(Func(step, v(-ro, 0.0, at_z(-0.5)), v(ro, ro, zt)), 0.25)];
    for a in linspace(30.0_f64.to_radians(), 150.0_f64.to_radians(), 25) {
        // a bead moulding along the step's carved front edge
        let q = v(ri * a.cos(), ri * a.sin(), zt - 0.35);
        gops.push(add(Sphere(q, 0.42), 0.15));
    }
    for a in linspace(40.0_f64.to_radians(), 140.0_f64.to_radians(), 9) {
        // incised runes on the tread
        let q = v((ri + 2.6) * a.cos(), (ri + 2.6) * a.sin(), zt + 0.05);
        gops.push(sub(Cuboid(q, v(0.18, 0.7, 0.3), 0.04, rz_(a.to_degrees() + 25.0)), 0.03));
        gops.push(sub(Cuboid(q + v(0.3 * a.cos(), 0.3 * a.sin(), 0.0), v(0.5, 0.15, 0.3), 0.04, rz_(a.to_degrees())), 0.03));
    }
    let bc = [14.0, -11.5];
    let frustum = |z0: f64, z1: f64, r0: f64, r1: f64| {
        let fn_ = move |p: V3| {
            let t = ((p[2] - z0) / (z1 - z0)).clamp(0.0, 1.0);
            ((((p[0] - bc[0]).powi(2) + (p[1] - bc[1]).powi(2)).sqrt() - (r0 + (r1 - r0) * t)) * 0.85)
                .max((z0 - p[2]).max(p[2] - z1))
        };
        let e = r0.max(r1);
        Func(fn_, v(bc[0] - e, bc[1] - e, z0), v(bc[0] + e, bc[1] + e, z1))
    };
    // pedestal foot the offering bowl rolled lip
    gops.push(add(frustum(at_z(-0.3), at_z(1.4), 1.7, 1.1), 0.3));
    gops.push(add(frustum(at_z(1.4), at_z(3.5), 1.9, 3.2), 0.4));
    gops.push(sub(frustum(at_z(2.3), at_z(4.5), 1.3, cfg.pick(2.9, 2.6)), 0.15));
    gops.push(add(Ring(v(bc[0], bc[1], at_z(3.55)), UP, 3.0, cfg.pick(0.45, 0.6)), 0.12));
    for j in 0..3 {
        // petals heaped in the bowl
        let a = 2.0 * PI * j as f64 / 3.0;
        gops.push(add(
            Ellipsoid(v(bc[0] + a.cos(), bc[1] + a.sin(), at_z(2.9)), v(1.2, 0.75, 0.35), rz_(a.to_degrees() + 40.0)),
            0.1,
        ));
    }
    for _ in 0..9 {
        // petals strewn across the floor
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(9.0, 15.5));
        gops.push(add(Ellipsoid(v(r * a.cos(), r * a.sin(), at_z(0.2)), v(1.25, 0.8, 0.32), rz_(rng.uniform(0.0, 180.0))), 0.05));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.12), 0.8);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.4);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    let out = base.union(&ground.to_solid()?).union(&m_fig);
    // drop sealed voids inside the gears
    figure(largest(out), &[("head_top", head_top)])
}
