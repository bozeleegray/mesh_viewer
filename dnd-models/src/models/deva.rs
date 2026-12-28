//! Deva, Medium, 25 mm base: an angelic celestial messenger alighting on a broken stone outcrop, great
//! feathered wings swept up and back, long robes streaming in the wind of its landing, a flanged
//! mace raised high in the right hand and the left hand held out, palm open, a calm, stern face framed by
//! long hair under a simple circlet.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, linspace, v};
use crate::kits::common::soft_rest;
use crate::kits::pose::{Pose, Sides};
use crate::kits::{bones, fiend, pose};
use crate::mesh::largest;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

fn rz(deg: f64) -> M3 {
    let a = deg.to_radians();
    M3([v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0), v(0.0, 0.0, 1.0)])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1136;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.12, 0.123));
    let at_z = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let rock = v(-2.0, 1.0, at_z(2.4)); // the outcrop top she alights on
    let pose = Pose {
        scale: 0.98,
        pelvis: v(-0.6, 0.6, at_z(17.4)),
        pelvis_rot: v(-4.0, 0.0, 8.0),
        chest_rot: v(-6.0, 0.0, 10.0),
        head_rot: v(-4.0, 0.0, -10.0),
        span_mul: 0.88,
        head_scale: 1.0,
        ankle: Sides(v(-2.0, 0.0, at_z(4.2)), v(2.6, 4.2, at_z(6.6))),
        toe: Sides(v(-0.2, -1.0, 0.0), v(0.2, -0.3, -1.0)),
        hand: Sides(v(-5.0, -2.0, at_z(29.4)), v(5.6, -4.8, at_z(19.4))),
        elbow_pole: Sides(v(-1.0, 0.3, -0.4), v(0.8, 0.4, -0.6)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let (rc, rp) = (jt.rc, jt.rp);
    let pcc = |q: V3| jt.chest + rc * (q * s);
    let mut ops = pose::torso(&jt, -0.5, 0.95);
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.05, false));
        let (an, tf) = (jt.ankle[sx], jt.toe[sx]);
        ops.push(add(
            Ellipsoid(
                an + tf * 1.0 + v(0.0, 0.0, -0.5),
                v(0.6, 1.4, 0.5),
                M3([
                    (tf.cross(v(0.0, 0.0, 1.0)) + v(0.001, 0.0, 0.0)).unit(),
                    tf,
                    (tf.cross(v(0.0, 0.0, 1.0)) + v(0.001, 0.0, 0.0)).unit().cross(tf).unit(),
                ]),
            ),
            0.4,
        ));
    }
    let (hb, hd) = pose::head(cfg, &jt, false, false, 0.82, false);
    let pp = |q: V3| jt.on_head(q);
    ops.extend(hb.into_iter().take(2)); // cranium and face only: the kit's brow ridge, cheekbones and jaw angles read old
    det.extend(hd);
    // mace raised high in the right fist
    let gh = jt.hand[-1.0];
    let maxx = v(0.3, -0.3, 1.0).unit();
    let (fb, fd) = pose::fist(cfg, gh, maxx, v(-1.0, 0.2, 0.1).unit(), 0.95);
    ops.extend(fb);
    det.extend(fd);
    let rhh = cfg.r_haft(0.45);
    let top = gh + maxx * 5.0;
    // pommel collar under the head
    ops.push(add(Cone(gh - maxx * 1.4, top, rhh, rhh), 0.0));
    ops.push(add(Ellipsoid(gh - maxx * 1.65, v(0.55, 0.55, 0.42), fiend::frame_z(maxx)), 0.08));
    ops.push(add(Ring(gh - maxx * 1.25, maxx.unit(), rhh + 0.05, cfg.r_feature(0.3)), 0.04));
    ops.push(add(Ring(top - maxx * 0.15, maxx.unit(), rhh + 0.1, cfg.r_feature(0.3)), 0.05));
    let ref_ = maxx.cross(v(0.0, 0.0, 1.0)).unit();
    for t in linspace(0.0, 1.0, 18) {
        // a spiral grip wrap below the fist
        let a = t * 2.0 * PI * 3.0;
        let q = gh - maxx * (0.7 + 0.5 * t) + (ref_ * a.cos() + maxx.cross(ref_) * a.sin()) * rhh;
        ops.push(add(Sphere(q, cfg.r_feature(0.3)), 0.03));
    }
    let mh = top + maxx * 0.95;
    ops.push(add(Ellipsoid(mh, v(0.85, 0.85, 1.15), fiend::frame_z(maxx)), 0.2));
    for j in 0..7 {
        // flanges: tall, pointed, with a bevelled edge
        let ang = 2.0 * PI * j as f64 / 7.0;
        let d = ref_ * ang.cos() + maxx.cross(ref_) * ang.sin();
        let mf = M3([maxx.cross(d), d, maxx]);
        ops.push(add(Cuboid(mh + d * 0.9, v(cfg.pick(0.33, 0.5), 0.6, 1.0), 0.12, mf), 0.06));
        ops.push(add(
            Cone(mh + d * 1.35 + maxx * 0.7, mh + d * 1.1 + maxx * 1.55, cfg.pick(0.32, 0.48), cfg.r_feature(0.3)),
            0.05,
        ));
    }
    ops.push(add(Cone(mh + maxx * 1.1, mh + maxx * 2.1, 0.45, cfg.r_feature(0.3)), 0.08)); // top spike
    // the open left hand, held out palm forward: palm, four spread fingers in two joints, thumb
    let lh = jt.hand[1.0];
    let fwd = v(0.3, -0.5, 1.0).unit();
    let pn = (v(0.0, -1.0, 0.25) - fwd * v(0.0, -1.0, 0.25).dot(fwd)).unit();
    let sdh = pn.cross(fwd);
    let fr = cfg.pick(0.2, 0.42);
    ops.push(add(Ellipsoid(lh, v(0.55, 0.25, 0.62), M3([sdh, pn, fwd])), 0.1));
    for (j, x) in [-0.36, -0.12, 0.12, 0.36].into_iter().enumerate() {
        let k0 = lh + fwd * 0.55 + sdh * x;
        let dv = (fwd + sdh * x * 0.5).unit();
        let k1 = k0 + dv * (0.55 + (if [1, 2].contains(&j) { 0.1 } else { 0.0 }));
        let k2 = k1 + (dv - pn * 0.25).unit() * 0.45;
        ops.push(add(Cone(k0, k1, fr, fr), 0.04));
        ops.push(add(Cone(k1, k2, fr, fr * 0.9), 0.03));
    }
    let t0 = lh - sdh * 0.5;
    ops.push(add(Cone(t0, t0 - sdh * 0.45 + fwd * 0.45 - pn * 0.1, fr * 1.1, fr), 0.05));
    // wings swept up and back
    let mut wings = Vec::new();
    let t_f = cfg.pick(0.36, 0.55);
    for sx in [-1.0, 1.0] {
        // raised high and wide on a jointed arm: separated primaries, secondaries, layered coverts
        let root = pcc(v(sx * 1.3, 1.6, 1.8));
        let elbow = root + v(sx * 2.8, 1.6, 3.0);
        let wrist = elbow + v(sx * 2.0, 0.6, 5.4);
        let wtip = wrist + v(sx * 0.4, 0.1, 4.2);
        for (aa, b, ra, rb) in [(root, elbow, 0.75, 0.55), (elbow, wrist, 0.55, 0.45), (wrist, wtip, 0.45, 0.3)] {
            let ops_b =
                bones::bezier_tube(aa, (aa + b) / 2.0 + v(sx * 0.4, 0.3, 0.0), b, cfg.r_feature(ra), cfg.r_feature(rb), 8, 0.2);
            wings.extend(soft_rest(ops_b, 0.03));
        }
        let mut nrm = ((elbow - root).cross(wrist - elbow) * sx).unit();
        if nrm[1] < 0.0 {
            nrm = -nrm;
        }
        let feather = |a: V3, d: V3, ll: f64, w: f64, kk: f64, nrm: V3| {
            let d = (d - nrm * d.dot(nrm)).unit();
            let x = nrm.cross(d).unit();
            add(Cuboid(a + d * ll * 0.5, v(w, t_f, ll * 0.5), t_f * 0.95, M3([x, nrm, d])), kk)
        };
        let out_dn = v(sx * 0.9, 0.25, -1.0).unit();
        let hdir = (wtip - wrist).unit();
        for j in 0..7 {
            // primaries fanning from the hand, separate at their tips
            let t = 0.1 + 0.9 * j as f64 / 6.0;
            let a = wrist + (wtip - wrist) * t;
            let d = (out_dn * (1.0 - j as f64 / 6.0) * 1.1 + hdir * (j as f64 / 6.0) + v(sx * 0.5, 0.0, 0.0)).unit();
            wings.push(feather(a, d, 5.0 + 0.45 * j as f64, 0.6, 0.12, nrm));
        }
        for j in 0..8 {
            // secondaries along the forearm
            let t = j as f64 / 7.0;
            let a = elbow + (wrist - elbow) * t;
            let d = (out_dn + v(0.0, 0.0, -0.25 * (1.0 - t)) - v(sx * 0.35 * (1.0 - t), 0.0, 0.0)).unit();
            wings.push(feather(a, d, 4.4 + 0.4 * t, 0.66, 0.12, nrm));
        }
        for j in 0..3 {
            // tertials
            let a = root + (elbow - root) * (0.35 + 0.3 * j as f64);
            wings.push(feather(a, v(sx * 0.3, 0.3, -1.0).unit(), 3.2 + 0.3 * j as f64, 0.64, 0.12, nrm));
        }
        for (_, [off, ll]) in [[0.2, 2.4], [0.9, 1.6]].into_iter().enumerate() {
            // two rows of coverts layered over the bones
            for seg in [[root, elbow], [elbow, wrist], [wrist, wtip]] {
                for t in linspace(0.15, 0.85, 3) {
                    let a = seg[0] + (seg[1] - seg[0]) * t;
                    wings.push(feather(a - out_dn * off, out_dn, ll, 0.6, 0.15, nrm));
                }
            }
        }
    }
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, at_z(40.0)), h);
    ops.extend(wings);
    f.apply_ops(&ops);
    f.apply_each(&det);
    // robe: bodice, belt, full wind-swept skirt with deep folds, wide sleeves
    f.add(Ellipsoid(pcc(v(0.0, -0.2, 0.2)), v(3.0, 2.1, 3.0) * s, rc), 0.4);
    let pel = jt.pelvis;
    let up = rp * v(0.0, 0.0, 1.0);
    f.add(Ring(pel + up * 1.0, up.unit(), 2.6 * s, cfg.r_feature(0.4)), 0.15); // belt
    let wind = v(0.4, 1.0, 0.0);
    for j in 0..18 {
        // a full skirt of deep folds, billowing back in the wind of the landing, lifted at the front
        let a = 2.0 * PI * j as f64 / 18.0;
        let d = rp * v(a.sin(), -a.cos(), 0.0);
        let downwind = d.dot(wind.unit()).max(0.0);
        let front = (-d[1]).max(0.0);
        let topp = pel + up * 0.8 + d * 2.5 * s;
        // the train sweeps the floor behind; the hem lifts at the front, showing the foot
        let hem = at_z(0.5 + 2.9 * front.powf(1.5));
        let bot = v(pel[0], pel[1], hem)
            + d * (3.6 + 1.6 * downwind)
            + wind * (0.8 + 2.2 * downwind)
            + v(0.0, 0.0, 0.5 * (3.0 * a).sin());
        let mid = (topp + bot) / 2.0 + d * 0.8 + wind * 0.6 * downwind;
        let ops_f = bones::bezier_tube(topp, mid, bot, 0.95, if j % 2 == 1 { 1.2 } else { 0.85 }, 8, 0.55);
        f.apply_ops(&soft_rest(ops_f, 0.06));
    }
    for zz in [0.6, -0.6] {
        // drapery folds swagged across the hips and chest
        let (q0, q1) = (pcc(v(-2.4, -1.9, zz * 2.4 - 1.0)), pcc(v(2.4, -2.0, zz * 2.4 - 1.6)));
        let rs = cfg.pick(0.45, 0.6);
        f.add(Cone(q0, (q0 + q1) / 2.0 + rc * v(0.0, -0.4, -0.6), rs, rs), 0.3);
        f.add(Cone((q0 + q1) / 2.0 + rc * v(0.0, -0.4, -0.6), q1, rs, rs), 0.3);
    }
    // a stole over the left shoulder, crossing the chest and streaming out behind in the wind
    let st = vec![
        pcc(v(1.8, -1.6, 2.6)),
        pcc(v(0.2, -2.1, 0.6)),
        pcc(v(-1.8, -1.7, -1.6)),
        pcc(v(-2.8, 0.4, -2.4)),
        pcc(v(-2.2, 3.4, -2.8)) + wind * 1.0,
        pcc(v(-1.0, 5.2, -4.6)) + wind * 2.4,
        pcc(v(0.5, 6.4, -7.0)) + wind * 3.6,
    ];
    let tst = cfg.pick(0.32, 0.5);
    for i in 0..st.len() - 1 {
        let (q0, q1) = (st[i], st[i + 1]);
        let zz = (q1 - q0).unit();
        let xx = zz.cross(v(0.3, 0.2, 1.0)).unit();
        let yy = zz.cross(xx);
        f.add(Cuboid((q0 + q1) / 2.0, v(0.8, tst, (q1 - q0).len() / 2.0 + 0.25), tst * 0.95, M3([xx, yy, zz])), 0.15);
    }
    // the bare foot stepping down on the stone from under the lifted hem
    let (an, tf) = (jt.ankle[-1.0], jt.toe[-1.0].unit());
    let sd_f = tf.cross(v(0.0, 0.0, 1.0)).unit();
    let fc = v(an[0], an[1], rock[2] + 0.25) + tf * 0.9; // planted on the stump
    f.add(Cone(an, fc, 0.55, 0.62), 0.3);
    f.add(Ellipsoid(fc + tf * 0.3, v(0.65, 1.3, 0.45), M3([sd_f, tf, v(0.0, 0.0, 1.0)])), 0.3);
    for x in [-0.42, -0.14, 0.14, 0.4] {
        f.add(Sphere(fc + tf * 1.45 + sd_f * x + v(0.0, 0.0, -0.08), cfg.r_feature(0.3)), 0.08); // toes
    }
    for sx in [-1.0, 1.0] {
        // wide sleeves
        let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
        f.add(Cone(el, wr - (wr - el).unit() * 0.3 + v(0.0, 0.6, -0.6), 0.9, 1.5), 0.3);
    }
    // face: calm, stern brow; long hair streaming back; a simple circlet
    // a serene, idealised face; hair framing it; a fine circlet; a radiant halo behind the head
    let (rh, hs) = (jt.rh, jt.hs);
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(pp(v(sx * 0.85, -1.45, -0.8)), v(0.6, 0.55, 0.6) * hs, rh), 0.45); // smooth, full cheeks
        f.sub(Ellipsoid(pp(v(sx * 0.6, -2.12, -0.05)), v(0.42, 0.22, 0.3) * hs, rh), 0.1); // calm almond eyes
        f.add(Ellipsoid(pp(v(sx * 0.6, -1.97, -0.08)), v(0.32, 0.18, 0.2) * hs, rh), 0.04);
        f.add(Ellipsoid(pp(v(sx * 0.6, -2.05, 0.1)), v(0.38, 0.12, 0.1) * hs, rh), 0.05); // lowered lids
        f.add(Cone(pp(v(sx * 0.25, -2.1, 0.42)), pp(v(sx * 1.0, -1.9, 0.5)), 0.08, 0.06), 0.05); // level brows
    }
    f.add(Ellipsoid(pp(v(0.0, -1.65, -1.8)), v(0.48, 0.45, 0.42) * hs, rh), 0.35); // small rounded chin
    f.add(Ellipsoid(pp(v(0.0, 0.3, 0.75)), v(2.06, 2.3, 2.0) * hs, rh), 0.3); // hair over the crown
    for sx in [-1.0, 1.0] {
        f.add(
            Ellipsoid(
                pp(v(sx * 0.95, -1.35, 1.15)),
                v(1.05, 0.7, 0.55) * hs,
                rh * M3([
                    v((sx * 28.0).to_radians().cos(), 0.0, -(sx * 28.0).to_radians().sin()),
                    v(0.0, 1.0, 0.0),
                    v((sx * 28.0).to_radians().sin(), 0.0, (sx * 28.0).to_radians().cos()),
                ]),
            ),
            0.3,
        );
    }
    f.sub(Cone(pp(v(0.0, -2.0, 1.9)), pp(v(0.0, 1.2, 2.3)), 0.12, 0.1), 0.04); // a centre parting
    let circ = linspace(0.0, 2.0 * PI, 21)
        .take(20)
        .map(|a| f.surface_point(pp(v(0.0, 0.15, 1.05 - 0.3 * a.cos())), rh * v(a.sin(), -a.cos(), 0.0), 4.0))
        .collect::<Vec<_>>();
    for (q0, q1) in circ.iter().copied().zip(circ.iter().copied().cycle().skip(1)) {
        // a fine circlet
        if let (Some(q0), Some(q1)) = (q0, q1) {
            f.add(Cone(q0, q1, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.05);
        }
    }
    if let Some(q) = circ[0] {
        f.add(Ellipsoid(q + rh * v(0.0, -0.1, 0.1), v(0.3, 0.14, 0.4), rh), 0.05); // its jewel
    }
    for j in 0..11 {
        // long hair: locks framing the face and falling down the back
        let a = -1.5 + 3.0 * j as f64 / 10.0;
        let root = pp(v(1.75 * a.sin(), 0.3 + 0.4 * a.cos(), 1.1 - 0.4 * a.abs()));
        let flow = v(0.7 * a.sin() + 0.5, 2.4 + 1.2 * a.cos() + rng.uniform(0.0, 0.8), -3.8 - rng.uniform(0.0, 1.0));
        let ops_l = bones::bezier_tube(
            root,
            root + flow * 0.5 + v(0.0, 0.4, 0.6),
            root + flow,
            cfg.r_feature(0.42),
            cfg.r_feature(0.3),
            9,
            0.18,
        );
        f.apply_ops(&soft_rest(ops_l, 0.04));
    }
    let hl_c = pp(v(0.0, 1.9, 1.0));
    let hn = (rh * v(0.0, 1.0, 0.25)).unit();
    f.add(Ring(hl_c + hn * 0.9, hn.unit(), 2.5 * hs, cfg.r_feature(0.32)), 0.08); // the halo, a ring behind the head
    for j in 0..12 {
        // rays of radiance standing off the ring
        let a = 2.0 * PI * j as f64 / 12.0;
        let e1 = hn.cross(v(0.0, 0.0, 1.0)).unit();
        let dv = e1 * a.cos() + hn.cross(e1) * a.sin();
        let q0 = hl_c + hn * 0.9 + dv * 2.5 * hs;
        if dv[2] > -0.3 {
            f.add(Cone(q0, q0 + dv * (if j % 2 == 1 { 0.9 } else { 0.55 }), cfg.r_feature(0.36), cfg.r_feature(0.3)), 0.05);
        }
    }
    // a stem holding it
    f.add(
        Cone(
            pp(v(0.0, 1.4, 0.8)),
            hl_c + hn * 0.9 - (rh * v(0.0, 0.0, 1.0)).unit() * 0.0 + v(0.0, 0.0, -2.5 * hs) * 0.0,
            cfg.r_feature(0.4),
            cfg.r_feature(0.4),
        ),
        0.1,
    );
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let tp = f.surface_point(jt.head, v(0.0, 0.0, 1.0), 4.0);
    let head_top = tp.map_or(jt.crown[2] - hh, |tp| tp[2] - hh);
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);
    // broken classical masonry: she alights on a fluted column stump on a moulded plinth; a fallen drum
    // and a broken capital lie beside it; grass tufts
    let pc = rock;
    let drum = |c: V3, z0: f64, z1: f64, r: f64| {
        let fn_ = move |p: V3| (((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2)).sqrt() - r).max((z0 - p[2]).max(p[2] - z1));
        Func(fn_, v(c[0] - r, c[1] - r, z0), v(c[0] + r, c[1] + r, z1))
    };
    // square plinth torus moulding at the column's foot the stump
    let mut gops = vec![
        add(Cuboid(v(pc[0], pc[1], at_z(0.0)), v(4.4, 4.4, 0.9), 0.25, M3::ID), 0.05),
        add(Cuboid(v(pc[0], pc[1], at_z(0.9)), v(3.9, 3.9, 0.3), 0.2, M3::ID), 0.05),
        add(Ring(v(pc[0], pc[1], at_z(1.35)), UP, 3.2, 0.42), 0.1),
        add(drum(pc, at_z(1.2), rock[2] - 0.1, 3.0), 0.1),
    ];
    for j in 0..16 {
        // flutes
        let a = 2.0 * PI * j as f64 / 16.0;
        let q = pc + v(3.0 * a.cos(), 3.0 * a.sin(), 0.0);
        gops.push(sub(Cone(v(q[0], q[1], at_z(1.9)), v(q[0], q[1], rock[2] + 0.6), 0.28, 0.28), cfg.pick(0.05, 0.15)));
    }
    for j in 0..5 {
        // the stump's broken top: chipped and uneven
        let a = 2.0 * PI * j as f64 / 5.0 + 0.4;
        let q = v(pc[0] + 2.6 * a.cos(), pc[1] + 2.6 * a.sin(), rock[2] + 0.2);
        gops.push(sub(Ellipsoid(q, v(1.0, 0.8, 0.5), M3::ID), 0.1));
    }
    let fd = v(5.5, -6.0, at_z(1.6)); // a fallen drum lying on its side
    let ax = v(1.0, 0.45, 0.0).unit();
    gops.push(add(Cone(fd - ax * 1.6, fd + ax * 1.6, 1.8, 1.8), 0.1));
    gops.push(sub(Sphere(fd + ax * 3.1 + v(0.0, 0.0, 1.0), 1.8), 0.1)); // a broken end
    for j in 0..10 {
        let a = 2.0 * PI * j as f64 / 10.0;
        let e1 = ax.cross(v(0.0, 0.0, 1.0)).unit();
        let dv = e1 * a.cos() + v(0.0, 0.0, 1.0) * a.sin();
        gops.push(sub(Cone(fd - ax * 1.3 + dv * 1.8, fd + ax * 1.3 + dv * 1.8, 0.24, 0.24), 0.05));
    }
    let cp = v(-6.0, -5.5, at_z(0.9)); // a broken capital with scrolled volutes
    gops.push(add(Cuboid(cp, v(1.9, 1.5, 0.9), 0.25, rz(25.0)), 0.1));
    gops.push(add(Cuboid(cp + v(0.0, 0.0, 1.05), v(2.1, 1.7, cfg.pick(0.25, 0.45)), 0.1, rz(25.0)), 0.05));
    for sg in [-1.0, 1.0] {
        let vq = cp + rz(25.0) * v(sg * 1.9, -1.3, 0.3);
        gops.push(add(Ring(vq, (rz(25.0) * v(0.0, 1.0, 0.0)).unit(), 0.55, cfg.pick(0.3, 0.5)), 0.05));
        gops.push(add(Sphere(vq, 0.32), 0.05));
    }
    for _ in 0..5 {
        // stone chips
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(6.5, 10.0));
        gops.push(add(
            Cuboid(
                v(r * a.cos(), r * a.sin(), at_z(0.25)),
                v(0.6, 0.45, 0.35) * rng.uniform(0.8, 1.3),
                0.12,
                rz(rng.uniform(0.0, 180.0)),
            ),
            0.05,
        ));
    }
    for _ in 0..5 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(7.0, 10.5));
        let c = v(r * a.cos(), r * a.sin(), at_z(-0.1));
        for _ in 0..4 {
            let d = v(rng.normal(0.0, 1.0) * 0.4, rng.normal(0.0, 1.0) * 0.4, 1.0).unit();
            gops.push(add(Cone(c, c + d * rng.uniform(1.0, 1.6), cfg.pick(0.32, 0.55), cfg.pick(cfg.r_feature(0.3), 0.5)), 0.05));
        }
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
