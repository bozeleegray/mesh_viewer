//! Vampire Spawn, Medium, 25 mm base: a feral, half-starved thrall of a vampire crouched like a beast on
//! the broken lid of its coffin in a crypt, one clawed hand braced on the lid and the other reaching up,
//! lips peeled back over long fangs, hissing, its fine clothes now rags hanging off an emaciated frame.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, linspace, modulo, rot, v};
use crate::kits::pose::{Pose, Sides};
use crate::kits::{bones, claws, parts, pose};
use crate::mesh::largest;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Frame whose z axis is z and whose y axis is as close to y as possible.
fn fr(z: V3, y: V3) -> M3 {
    let z = z.unit();
    let y = y;
    let y = if (y - z * y.dot(z)).len() > 1e-06 { (y - z * y.dot(z)).unit() } else { z.cross(v(1.0, 0.0, 0.0)).unit() };
    M3([y.cross(z), y, z])
}

/// Points where rays from each origin along d meet the surface.
fn surface_line(f: &Field, pts_o: &[V3], d: V3, push: f64) -> Vec<V3> {
    let mut out = Vec::new();
    for &o in pts_o {
        if let Some(tp) = f.surface_point(o, d, 6.0) {
            out.push(tp + d * push);
        }
    }
    out
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1082;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.08, 0.084));
    let at_z = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    // the coffin: a stone box, lid slid half off at an angle
    let cc = v(0.5, 1.5, at_z(2.0));
    let rco = rot(0.0, 0.0, 20.0);
    let lid_c = cc + rco * v(-0.8, -1.4, 2.6);
    let rl = rco * rot(-6.0, 4.0, 0.0);
    let top = lid_c[2] + 0.55;
    let pose = Pose {
        scale: 0.92,
        pelvis: v(0.6, 2.2, top + 6.2),
        pelvis_rot: v(34.0, 0.0, -8.0),
        chest_rot: v(40.0, 0.0, -8.0),
        head_rot: v(-62.0, 0.0, 10.0),
        span_mul: 0.9,
        head_scale: 1.0,
        ankle: Sides(v(-2.0, 2.6, top + 1.1), v(2.6, 3.4, top + 1.1)),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        knee_pole: Sides(v(-0.6, -1.0, 0.4), v(0.6, -1.0, 0.4)),
        hand: Sides(v(-2.6, -4.2, top + 1.0), v(4.4, -5.4, top + 9.6)),
        elbow_pole: Sides(v(-1.0, 0.3, 0.2), v(1.0, 0.0, -0.6)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let (rc, rp) = (jt.rc, jt.rp);
    let pc = |q: V3| jt.chest + rc * (q * s);
    let mut ops = pose::torso(&jt, -0.8, 0.88);
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 0.92, true));
        ops.extend(pose::leg(&jt, sx, 1.0));
        let (an, tf) = (jt.ankle[sx], jt.toe[sx]);
        let sd = tf.cross(v(0.0, 0.0, 1.0));
        let fc = v(an[0], an[1], top + 0.45) + tf * 0.9;
        ops.push(add(Ellipsoid(fc, v(0.65, 1.3, 0.45), M3([sd, tf, v(0.0, 0.0, 1.0)])), 0.35));
        ops.push(add(Cone(an, fc, 0.6, 0.55), 0.3));
        for a in [-1.0, 0.0, 1.0] {
            let d = (tf + sd * a * 0.4).unit();
            ops.push(add(Cone(fc + d * 1.0, fc + d * 1.8 + v(0.0, 0.0, -0.3), 0.3, cfg.r_feature(0.27)), 0.05));
        }
    }
    let (hb, hd) = pose::head(cfg, &jt, true, true, 0.92, false);
    let pp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    det.extend(hd);
    let mut hops = Vec::new();
    claws::hand(
        cfg,
        &mut hops,
        jt.wrist[-1.0],
        (jt.hand[-1.0] - jt.elbow[-1.0]).unit(),
        v(0.0, 0.0, -1.0),
        1.08,
        44.0,
        48.0,
        1.25,
        18.0,
    );
    claws::hand(
        cfg,
        &mut hops,
        jt.wrist[1.0],
        (jt.hand[1.0] - jt.elbow[1.0]).unit(),
        v(0.0, -1.0, 0.2),
        1.12,
        52.0,
        62.0,
        1.3,
        18.0,
    );
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, at_z(26.0)), h);
    f.apply_ops(&ops);
    f.apply_each(&det);
    f.apply_each(&hops);
    let (hs, rh) = (jt.hs, jt.rh);
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r * hs, rh);
    // face: sunken cheeks, heavy brow, deep eyes, pointed ears, hissing mouth with fangs
    f.add(ee(v(0.0, -1.95, 0.45), v(1.3, 0.38, 0.3)), 0.25);
    for sx in [-1.0, 1.0] {
        f.sub(ee(v(sx * 1.0, -1.5, -1.0), v(0.4, 0.6, 0.5)), 0.25); // sunken cheeks
        f.sub(Sphere(pp(v(sx * 0.6, -2.15, 0.0)), 0.38 * hs), 0.1);
        // large, bat-like ears: a broad plate swept up and back to a point, with a ridge and a notched rear edge
        let (ea, eb) = (pp(v(sx * 1.85, 0.3, -0.1)), pp(v(sx * 3.1, 1.0, 1.15)));
        let ez = (eb - ea).unit();
        let ey = (rh * v(sx * 0.45, -1.0, 0.0)).unit(); // the broad face of the ear turned forward, cupping sound
        let te = cfg.pick(0.3, 0.5);
        f.add(Cuboid((ea + eb) / 2.0, v(0.95 * hs, te, (eb - ea).len() / 2.0 + 0.2), te * 0.95, fr(ez, ey)), 0.18);
        f.add(Cone(ea, eb + ez * 0.55, cfg.r_feature(0.3), cfg.r_feature(0.27)), 0.1); // ear ridge and tip
        f.sub(Ellipsoid((ea + eb) / 2.0 + ey * 0.42 + ez * 0.1, v(0.5, 0.25, 0.75), fr(ez, ey)), 0.1); // hollow of the ear
        f.sub(Sphere((ea + eb) / 2.0 + fr(ez, ey).0[0] * sx * 1.0 * hs + ez * 0.2, 0.3), 0.04); // notch
    }
    f.sub(ee(v(0.0, -2.25, -1.75), v(0.95, 0.55, 0.62)), 0.1); // wide, gaping hiss
    for sx in [-1.0, 1.0] {
        // long upper fangs
        f.add(
            Cone(pp(v(sx * 0.42, -2.25, -1.05)), pp(v(sx * 0.38, -2.4, -2.05)), cfg.r_feature(0.36), cfg.r_feature(0.27)),
            0.04,
        );
        // lower fangs
        f.add(Cone(pp(v(sx * 0.6, -2.2, -2.45)), pp(v(sx * 0.56, -2.32, -1.85)), cfg.r_feature(0.33), cfg.r_feature(0.27)), 0.04);
        f.add(ee(v(sx * 0.75, -2.15, -1.2), v(0.42, 0.28, 0.16)), 0.1); // snarling upper lip peeled back
        // snarl creases by the nose
        f.add(Cone(pp(v(sx * 0.35, -1.95, -0.25)), pp(v(sx * 0.85, -1.9, -0.7)), cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.15);
    }
    for j in 0..6 {
        // slicked-back hair
        let x = -1.2 + 0.48 * j as f64;
        let q = pp(v(x, -0.6, 1.9));
        f.apply_ops(&bones::bezier_tube(
            q,
            pp(v(x * 1.05, 1.0, 2.2)),
            pp(v(x * 0.9, 2.4, 0.6)),
            cfg.r_feature(0.42),
            cfg.r_feature(0.3),
            8,
            0.15,
        ));
    }
    // torn open shirt with a ragged frilled collar, tattered breeches
    // emaciated: ribs and sternum standing out on the bare chest in the open shirt, a hollow belly
    let fwd = rc * v(0.0, -1.0, 0.0);
    for i in 0..5 {
        let zz = 1.3 - 0.75 * i as f64;
        for sx in [-1.0, 1.0] {
            let o = linspace(0.0, 1.0, 5).map(|u| pc(v(sx * (0.3 + 0.4 * u), -3.0, zz - 0.45 * u * u))).collect::<Vec<_>>();
            let line = surface_line(&f, &o, fwd, 0.0);
            for (aa, bb) in line.windows(2).map(|w| (w[0], w[1])) {
                f.add(Cone(aa, bb, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.08); // rib
            }
        }
    }
    let sl = surface_line(&f, &linspace(1.6, -1.2, 5).map(|z| pc(v(0.0, -3.0, z))).collect::<Vec<_>>(), fwd, 0.0);
    for (aa, bb) in sl.windows(2).map(|w| (w[0], w[1])) {
        f.add(Cone(aa, bb, cfg.r_feature(0.34), cfg.r_feature(0.3)), 0.1); // sternum
    }
    f.sub(Ellipsoid(pc(v(0.0, -2.1, -2.6)), v(1.4, 0.6, 1.0) * s, rc), 0.4); // hollow belly
    // torn shirt: a loose shell over the back and sides, hanging open down the front with ragged edges
    f.add(Ellipsoid(pc(v(0.0, 0.45, 0.3)), v(2.95, 2.1, 2.95) * s, rc), 0.3);
    f.sub(Ellipsoid(pc(v(0.0, -2.3, 0.2)), v(1.35, 1.4, 3.0) * s, rc), 0.15); // shirt hangs open down the front
    for sx in [-1.0, 1.0] {
        // the open front edges, each a ragged hem
        let o = linspace(2.0, -2.3, 8).map(|z| pc(v(sx * 1.5, -3.0, z))).collect::<Vec<_>>();
        let line = surface_line(&f, &o, (fwd + rc * v(-sx * 0.35, 0.0, 0.0)).unit(), 0.0);
        for (aa, bb) in line.windows(2).map(|w| (w[0], w[1])) {
            f.add(Cone(aa, bb, cfg.pick(0.3, 0.45), cfg.pick(0.3, 0.45)), 0.08);
        }
        for &q in line.iter().skip(2).step_by(2) {
            // torn tags along the edge
            f.add(Cone(q, q + rc * v(sx * 0.2, -0.15, -0.75) * s, cfg.pick(0.3, 0.45), cfg.r_feature(0.28)), 0.06);
        }
    }
    let back = rc * v(0.0, 1.0, 0.0);
    let upc = rc * v(0.0, 0.0, 1.0);
    let hem = pose::surface_ring(&f, pc(v(0.0, 0.3, -2.4)), upc, back, 16, 0.03, 12.0, Some((-2.2, 2.2)));
    // the shirt's ragged lower hem
    pose::add_strap(&mut f, &hem, pc(v(0.0, 0.3, -2.4)), 0.55, cfg.pick(0.34, 0.5), false, 0.08, 2.5);
    for (j, q) in hem.iter().copied().enumerate() {
        if j % 2 == 0 {
            // torn tails
            f.add(
                Cone(
                    q,
                    q - upc * (0.6 + 0.4 * (j * 7 % 3) as f64 / 2.0) * s + (q - pc(v(0.0, 0.3, -2.4))).unit() * 0.12,
                    cfg.pick(0.34, 0.5),
                    cfg.r_feature(0.28),
                ),
                0.06,
            );
        }
    }
    for sx in [-1.0, 1.0] {
        // shoulder seams and a crease down each side of the back
        let (aa, bb) = (jt.neck + rc * v(sx * 0.9, 0.2, -0.2) * s, jt.sh[sx] + rc * v(0.0, 0.1, 0.4) * s);
        let sl2 = surface_line(&f, &linspace(0.0, 1.0, 4).map(|u| aa + (bb - aa) * u + upc * 2.0).collect::<Vec<_>>(), -upc, 0.0);
        for (p0, p1) in sl2.windows(2).map(|w| (w[0], w[1])) {
            f.add(Cone(p0, p1, cfg.r_feature(0.28), cfg.r_feature(0.28)), 0.06);
        }
    }
    for [z, x] in [[0.9, -0.6], [-0.5, 0.9]] {
        // tears in the back showing the spine and ribs beneath
        if let Some(tp) = f.surface_point(pc(v(x, 3.0, z)), -back, 6.0) {
            f.sub(Ellipsoid(tp, v(0.55, 0.35, 0.85) * s, rc * rot(0.0, 25.0 * x.signum(), 0.0)), 0.08);
        }
    }
    let sp_pts = surface_line(&f, &linspace(2.4, -2.6, 9).map(|z| pc(v(0.0, 3.0, z))).collect::<Vec<_>>(), -back, 0.0);
    for q in sp_pts.iter().copied() {
        f.add(Ellipsoid(q + back * 0.05, v(0.52, 0.42, 0.4) * s, rc), 0.06); // vertebrae knobbing through the back
    }
    for sx in [-1.0, 1.0] {
        // ripped sleeves: jagged flaps hanging off the upper arm
        let (ss, el) = (jt.sh[sx], jt.elbow[sx]);
        let ax = (el - ss).unit();
        let c0 = ss + (el - ss) * 0.55;
        let ring = pose::surface_ring(&f, c0, ax, v(0.0, 0.0, 1.0), 9, 0.0, 12.0, None);
        for (j, q) in ring.iter().copied().enumerate() {
            let ln = (0.5 + 0.5 * (j * 5 % 3) as f64 / 2.0) * s;
            f.add(Cone(q, q + ax * ln + (q - c0).unit() * 0.1, cfg.pick(0.3, 0.45), cfg.r_feature(0.28)), 0.08);
        }
        // sinews: tendons along the bare forearm
        let ww = jt.wrist[sx];
        let fa = (ww - el).unit();
        for a in [0.8_f64, 2.6] {
            let dv = fa.cross(v(0.0, 0.0, 1.0)).unit() * a.cos() + fa.cross(fa.cross(v(0.0, 0.0, 1.0)).unit()) * a.sin();
            let tl = surface_line(&f, &linspace(0.2, 0.9, 5).map(|u| el + (ww - el) * u - dv * 2.0).collect::<Vec<_>>(), dv, 0.0);
            for (aa, bb) in tl.windows(2).map(|w| (w[0], w[1])) {
                f.add(Cone(aa, bb, cfg.r_feature(0.26), cfg.r_feature(0.26)), 0.08);
            }
        }
    }
    for j in 0..10 {
        // frilled collar standing up round the neck
        let a = -PI * 0.75 + j as f64 * PI * 1.5 / 9.0;
        let q = jt.neck + rc * v(1.5 * a.sin(), -1.2 * a.cos() + 0.2, -0.3) * s;
        let d = (rc * v(a.sin(), -a.cos(), 0.6)).unit();
        f.add(Ellipsoid(q + d * 0.5, v(0.62, 0.7, cfg.pick(0.3, 0.45)), fr(d, rc * v(0.0, 0.0, 1.0))), 0.08); // a ruffle
        f.add(
            Ellipsoid(
                q + d * 0.95 + rc * v(0.0, 0.0, 0.25),
                v(0.45, 0.55, cfg.pick(0.3, 0.45)),
                fr(d, rc * v(0.0, 0.0, 1.0)) * rot(0.0, 0.0, 30.0 * (-1.0_f64).powf(j as f64)),
            ),
            0.06,
        );
    }
    for j in 0..9 {
        // ragged shirt tails
        let a = 2.0 * PI * j as f64 / 9.0;
        let d = rp * v(a.sin(), -a.cos(), 0.0);
        if d[1] < -0.6 {
            continue;
        }
        let q = jt.pelvis + rp * v(0.0, 0.0, 1.2) * s + d * 2.3 * s;
        let ln = rng.uniform(1.6, 2.6);
        f.add(Cone(q, q + d * 0.5 + rp * v(0.0, 0.0, -ln), 0.55, 0.42), 0.2);
    }
    // breeches: a waistband with a lacing and tears on the thighs
    let up = rp * v(0.0, 0.0, 1.0);
    let wb = pose::surface_ring(&f, jt.pelvis + up * 0.9, up, rp * v(0.0, -1.0, 0.0), 18, 0.02, 12.0, None);
    pose::add_strap(&mut f, &wb, jt.pelvis + up * 0.9, 0.7, cfg.pick(0.32, 0.5), true, 0.1, 2.5);
    for sx in [-1.0, 1.0] {
        let (hp, kn) = (jt.hip[sx], jt.knee[sx]);
        for [u, a] in [[0.45_f64, 0.4_f64], [0.7, -0.6]] {
            let c = hp + (kn - hp) * u;
            let ax = (kn - hp).unit();
            let ref_ = ax.cross(v(0.0, 0.0, 1.0)).unit();
            let dv = ax.cross(ref_) * a.cos() + ref_ * a.sin();
            if let Some(tp) = f.surface_point(c, dv, 4.0) {
                f.sub(Ellipsoid(tp, v(0.45, 0.3, 0.7) * s, fr(ax, dv)), 0.06); // a tear
                for e in [-1.0, 1.0] {
                    // frayed threads
                    f.add(
                        Cone(
                            tp + ax * e * 0.6 * s,
                            tp + ax * e * 0.6 * s + dv * 0.15 + ref_ * 0.3,
                            cfg.r_feature(0.28),
                            cfg.r_feature(0.27),
                        ),
                        0.05,
                    );
                }
            }
        }
    }
    for sx in [-1.0, 1.0] {
        // frayed breeches hems below the knee
        let (kn, an) = (jt.knee[sx], jt.ankle[sx]);
        let c = kn + (an - kn) * 0.3;
        let ax = (an - kn).unit();
        for j in 0..6 {
            let ang = 2.0 * PI * j as f64 / 6.0;
            let ref_ = ax.cross(v(0.0, 0.0, 1.0)).unit();
            let d = ref_ * ang.cos() + ax.cross(ref_) * ang.sin();
            f.add(Cone(c + d * 0.75, c + d * 0.8 + ax * rng.uniform(0.6, 1.1), 0.42, 0.33), 0.1);
        }
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let tp = f.surface_point(jt.head, v(0.0, 0.0, 1.0), 4.0);
    let head_top = tp.map_or(jt.crown[2] - hh, |tp| tp[2] - hh);
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);
    // crypt: stone coffin with its lid slid half off, a guttered candle, earth
    // walls 1.25 thick for FDM
    let mut gops = vec![
        add(Cuboid(cc, v(3.6, 7.4, 2.0), 0.3, rco), 0.0),
        sub(Cuboid(cc + v(0.0, 0.0, 0.8), v(cfg.pick(2.9, 2.35), cfg.pick(6.7, 6.15), 1.6), 0.2, rco), 0.1),
        add(Cuboid(lid_c, v(3.9, 7.6, 0.55), 0.3, rl), 0.05),
    ];
    gops.push(sub(Cone(lid_c + rl * v(-2.0, 2.0, 0.6), lid_c + rl * v(1.6, -1.0, 0.6), 0.16, 0.16), 0.02)); // crack
    for j in 0..3 {
        // carved band on the coffin side
        gops.push(sub(Cuboid(cc + rco * v(3.62, -4.0 + 4.0 * j as f64, 0.2), v(0.15, 1.2, 0.7), 0.1, rco), 0.03));
    }
    let ll = |q: V3| lid_c + rl * q;
    for sx in [-1.0, 1.0] {
        // moulded border round the lid top
        gops.push(add(Cuboid(ll(v(sx * 3.4, 0.0, 0.58)), v(cfg.pick(0.3, 0.45), 7.1, cfg.pick(0.18, 0.3)), 0.12, rl), 0.04));
        gops.push(add(Cuboid(ll(v(0.0, sx * 7.1, 0.58)), v(3.4, cfg.pick(0.3, 0.45), cfg.pick(0.18, 0.3)), 0.12, rl), 0.04));
    }
    // a skull in relief at the head of the lid, with bat wings spread behind it (no cross)
    let sk = ll(v(0.2, 4.4, 0.55));
    // jaw
    gops.push(add(Ellipsoid(sk, v(1.1, 1.25, 0.45), rl), 0.2));
    gops.push(add(Ellipsoid(ll(v(0.2, 3.25, 0.5)), v(0.7, 0.55, 0.35), rl), 0.15));
    for sx in [-1.0, 1.0] {
        gops.push(sub(Ellipsoid(ll(v(0.2 + sx * 0.45, 4.25, 1.0)), v(0.32, 0.36, 0.3), rl), 0.06)); // sockets
        for kk in 0..3 {
            // wing fingers fanning out
            let a = (20.0 + 28.0 * kk as f64).to_radians();
            gops.push(add(
                Cone(
                    ll(v(0.2 + sx * 0.9, 4.6, 0.62)),
                    ll(v(0.2 + sx * (0.9 + 2.0 * a.cos()), 4.6 + 2.0 * a.sin() - 0.6, 0.62)),
                    0.28,
                    0.22,
                ),
                0.06,
            ));
        }
        // wing membrane
        gops.push(add(Ellipsoid(ll(v(0.2 + sx * 1.8, 4.9, 0.55)), v(1.0, 0.8, 0.22), rl * rot(0.0, 0.0, sx * 25.0)), 0.15));
    }
    gops.push(sub(Cone(ll(v(0.2, 3.6, 0.95)), ll(v(0.2, 3.85, 0.95)), 0.16, 0.16), 0.03)); // nasal cavity
    // burial cloth spilling over the open end of the coffin and pooling on the floor
    let ccc = |q: V3| cc + rco * q;
    let cp = vec![ccc(v(0.4, 6.3, 1.2)), ccc(v(0.7, 7.6, 2.4)), ccc(v(1.0, 8.3, 0.2)), ccc(v(1.3, 9.0, -1.75))];
    let ts = linspace(0.0, 1.0, 18).collect::<Vec<_>>();
    let bez = ts
        .iter()
        .copied()
        .map(|u| {
            cp[0] * (1.0 - u).powi(3)
                + cp[1] * (3.0 * (1.0 - u).powi(2) * u)
                + cp[2] * (3.0 * (1.0 - u) * u * u)
                + cp[3] * u.powi(3)
        })
        .collect::<Vec<_>>();
    let side = rco * v(1.0, 0.0, 0.0);
    let rcl = cfg.pick(0.42, 0.55);
    for e in [-1.0, -0.5, 0.0, 0.5, 1.0] {
        // the sheet as parallel, merging folds that widen as it falls
        let path = bez
            .iter()
            .copied()
            .zip(ts.iter().copied())
            .map(|(q, u)| q + side * e * (1.1 + 0.7 * u) + v(0.0, 0.0, 0.12 * (3.0 * e + 6.0 * u).sin()))
            .collect::<Vec<_>>();
        for (i, (aa, bb)) in path.windows(2).map(|w| (w[0], w[1])).enumerate() {
            gops.push(add(Cone(aa, bb, rcl, rcl), if i == 0 { 0.25 } else { 0.05 }));
        }
    }
    gops.push(add(Ellipsoid(ccc(v(1.3, 9.3, -1.85)), v(2.0, 1.1, 0.3), rco), 0.3)); // the cloth pooled on the floor
    // cobweb across the foot corner of the coffin
    let wc = ccc(v(4.6, -8.2, -0.8));
    let anchors = vec![
        ccc(v(3.6, -6.0, 1.8)),
        ccc(v(3.6, -8.0, 1.6)),
        ccc(v(2.6, -7.4, 1.8)),
        ccc(v(5.2, -7.0, -2.0)),
        ccc(v(4.0, -9.0, -2.0)),
        ccc(v(5.6, -8.8, -2.0)),
    ];
    let wr = cfg.pick(0.3, 0.5);
    for a in anchors.iter().copied() {
        gops.push(add(Cone(wc, a, wr, wr), 0.02));
    }
    for u in [0.45, 0.8] {
        let ring = anchors.iter().copied().map(|a| wc + (a - wc) * u).collect::<Vec<_>>();
        for (a, b) in ring.iter().copied().zip([&ring[1..], &ring[..1]].concat().iter().copied()) {
            gops.push(add(Cone(a, b, wr, wr), 0.02));
        }
    }
    for (kc, hgt) in [(v(-8.0, -5.0, at_z(0.0)), 1.6), (v(-6.6, -6.6, at_z(0.0)), 0.9)] {
        // two guttered candles
        // wax pool melted rim
        gops.push(add(Cone(kc, kc + v(0.0, 0.0, hgt), 0.6, 0.55), 0.1));
        gops.push(add(Ellipsoid(kc + v(0.0, 0.0, 0.1), v(1.2, 1.1, 0.35), M3::ID), 0.3));
        gops.push(add(Ring(kc + v(0.0, 0.0, hgt + 0.05), UP, 0.48, cfg.pick(0.2, 0.32)), 0.06));
        gops.push(add(Cone(kc + v(0.0, 0.0, hgt), kc + v(0.0, 0.0, hgt + 0.6), cfg.r_feature(0.28), cfg.r_feature(0.27)), 0.05));
        for a in [0.4_f64, 2.2, 4.0] {
            // wax drips running down its side
            let dv = v(a.cos(), a.sin(), 0.0);
            let ln = 0.5 + 0.3 * modulo(a, 1.0);
            gops.push(add(Cone(kc + dv * 0.58 + v(0.0, 0.0, hgt), kc + dv * 0.62 + v(0.0, 0.0, hgt - ln), 0.26, 0.3), 0.05));
            gops.push(add(Sphere(kc + dv * 0.64 + v(0.0, 0.0, hgt - ln - 0.05), 0.33), 0.04));
        }
    }
    // scattered bones and a skull
    gops.extend(bones::bone(cfg, v(6.6, -6.4, at_z(0.4)), v(8.8, -3.8, at_z(0.4)), 0.42, 0.75));
    gops.extend(bones::bone(cfg, v(4.2, -8.6, at_z(0.35)), v(6.3, -9.2, at_z(0.35)), 0.36, 0.62));
    gops.extend(parts::small_skull(cfg, v(-8.4, 3.6, at_z(0.55)), 40.0, -10.0, 0.0, 0.55, false, None));
    for _ in 0..5 {
        let (a, r) = (rng.uniform(3.8, 6.0), rng.uniform(8.0, 10.0));
        gops.push(add(Ellipsoid(v(r * a.cos(), r * a.sin(), at_z(0.0)), v(0.8, 0.6, 0.35), M3::ID), 0.2));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
