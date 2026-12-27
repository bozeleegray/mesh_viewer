//! Horned Devil (Malebranche), Large, 50 mm base: a hulking, thick-hided devil lunging forward to drive a
//! great barbed fork into its foe, both fists on the haft, huge ram-swept horns jutting from its brow, bat
//! wings flared wide behind and a heavy barbed tail lashing for balance, on a cracked hellstone floor.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::pose::{Pose, Sides};
use crate::kits::{bones, fiend, pose};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Ring, Sphere, add};
use crate::{Built, Cfg, Result, figure};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1178;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.15);
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    // the fork haft: back-low to front-high, the tines toward the foe
    let butt = v(7.5, 10.0, zz(15.0));
    let head = v(-6.5, -17.5, zz(30.0));
    let ax = (head - butt).unit();
    let (g0, g1) = (butt + (head - butt) * 0.3, butt + (head - butt) * 0.52);
    let pose = Pose {
        scale: 1.6,
        pelvis: v(0.0, 3.0, zz(17.5)),
        pelvis_rot: v(12.0, 0.0, 14.0),
        chest_rot: v(20.0, 0.0, 14.0),
        head_rot: v(-22.0, 0.0, -16.0),
        span_mul: 1.12,
        head_scale: 1.15,
        leg_mul: 0.95,
        ankle: Sides(v(-4.5, -6.0, zz(3.0)), v(5.5, 10.0, zz(3.0))),
        toe: Sides(v(-0.2, -1.0, 0.0), v(0.4, -1.0, 0.0)),
        knee_pole: Sides(v(-0.3, -1.0, 0.0), v(0.4, -1.0, 0.0)),
        hand: Sides(g1, g0),
        elbow_pole: Sides(v(-1.0, 0.2, -0.7), v(1.0, 0.5, -0.6)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let rc = jt.rc;
    let pc = |q: V3| jt.chest + rc * (q * s);
    let mut ops = pose::torso(&jt, 0.3, 1.28);
    ops.push(add(Ellipsoid(pc(v(0.0, 0.9, 1.8)), v(3.8, 2.0, 2.1) * s, rc), 0.9)); // hunched shoulders
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.12, true));
        ops.extend(pose::leg(&jt, sx, 1.15));
        let (an, tf) = (jt.ankle[sx], jt.toe[sx]);
        let sd = tf.cross(v(0.0, 0.0, 1.0));
        let ball = v(an[0], an[1], zz(1.0)) + tf * 2.4;
        ops.push(add(Cone(an, ball, 1.5, 1.2), 0.4));
        ops.push(add(Sphere(an + v(0.0, 0.0, -1.0) - tf * 0.6, 1.2), 0.4));
        for a in [-1.0, 0.0, 1.0] {
            // three clawed toes
            let d = (tf + sd * a * 0.4).unit();
            ops.push(add(Cone(ball, ball + d * 2.0 + v(0.0, 0.0, -0.2), 0.85, 0.7), 0.2));
            ops.push(add(
                Cone(ball + d * 2.0 + v(0.0, 0.0, -0.2), ball + d * 3.2 + v(0.0, 0.0, -0.8), 0.6, cfg.r_feature(0.32)),
                0.06,
            ));
        }
        // fists on the haft
        let (fb, fd) = pose::fist(cfg, jt.hand[sx], ax, v(sx * 0.6, 0.3, 1.0).unit(), s * 0.95);
        ops.extend(fb);
        det.extend(fd);
    }
    let (hb, hd) = pose::head(cfg, &jt, false, false, 1.15, false);
    let pp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    det.extend(hd);
    // the fork: haft, crossbar, two barbed tines
    let rhf = cfg.r_haft(0.8);
    ops.push(add(Cone(butt, head, rhf, rhf), 0.0));
    ops.push(add(Sphere(butt, rhf * 1.4), 0.2));
    let side = ax.cross(v(0.0, 0.0, 1.0)).unit();
    let mut fork = vec![add(Cone(head - side * 2.5, head + side * 2.5, 0.95, 0.95), 0.3), add(Sphere(head, 1.35), 0.3)];
    for sg in [-1.0, 1.0] {
        let a = head + side * sg * 2.3;
        let b = a + ax * 5.2 + side * sg * 0.2;
        fork.push(add(Cone(a - ax * 0.4, b - ax * 0.6, 1.0, 0.62), 0.15));
        fork.push(add(Cone(b - ax * 0.6, b, 0.62, cfg.tip(0.16)), 0.05));
        for t in [0.3, 0.62] {
            // big barbs, swept back
            let q = a + (b - a) * t;
            fork.push(add(Cone(q, q - ax * 1.8 + side * sg * 1.3, 0.6, cfg.tip(0.15)), 0.08));
        }
    }
    fork.push(add(Cone(head - ax * 0.2, head + ax * 1.2, 0.55, cfg.tip(0.15)), 0.1)); // a short central spike
    for j in 0..7 {
        // a binding wrap where the head meets the haft
        fork.push(add(Ring(head - ax * (1.3 + 0.36 * j as f64), ax.unit(), rhf + 0.1, cfg.r_feature(0.22)), 0.03));
    }
    fork.push(add(Cone(head - ax * 3.9, head - ax * 1.05, rhf + 0.18, rhf + 0.18), 0.05));
    // tail
    let tc = vec![jt.pelvis + jt.rp * v(0.0, 2.6, -1.0), v(-4.0, 14.0, zz(8.0)), v(-14.0, 14.0, zz(2.0)), v(-17.0, 4.0, zz(5.0))];
    let tpts = linspace(0.0, 1.0, 30).map(|t| fiend::cubic(&tc, t)).collect::<Vec<_>>();
    fiend::tube(&mut ops, &tpts, 2.0, 0.75, 0.3, 0.3);
    for i in (3..28).step_by(3) {
        let tg = (tpts[i + 1] - tpts[i - 1]).unit();
        let r = 2.0 - 1.25 * i as f64 / 29.0;
        for d in [v(0.0, 0.0, 1.0), tg.cross(v(0.0, 0.0, 1.0)).unit(), -tg.cross(v(0.0, 0.0, 1.0)).unit()] {
            let q = tpts[i] + d * r * 0.9;
            ops.push(add(Cone(q, q + (d - tg * 0.8).unit() * 1.2, 0.45, cfg.r_feature(0.3)), 0.06));
        }
    }
    let (end, td) = (tpts[tpts.len() - 1], (tpts[tpts.len() - 1] - tpts[tpts.len() - 3]).unit());
    let sdd = td.cross(v(0.0, 0.0, 1.0)).unit();
    let nf = sdd.cross(td);
    let ms = M3([sdd, nf, td]);
    // the spade, flat and pointing along the tail
    ops.push(add(Ellipsoid(end + td * 1.6, v(1.55, cfg.pick(0.5, 0.68), 2.0), ms), 0.3));
    ops.push(add(Cone(end + td * 3.0, end + td * 4.2, 0.55, cfg.tip(0.15)), 0.1)); // its point
    for sg in [-1.0, 1.0] {
        // the barbs at its shoulders, swept back
        ops.push(add(
            Cone(end + td * 1.2 + sdd * sg * 1.3, end + td * 0.1 + sdd * sg * 2.4, cfg.pick(0.45, 0.6), cfg.r_feature(0.15)),
            0.08,
        ));
    }
    // wings
    let t_mem = cfg.pick(0.85, 1.1);
    let mut wing_ops = Vec::new();
    for sx in [-1.0, 1.0] {
        let root = pc(v(sx * 2.4, 1.8, 2.0));
        let (w, _) = fiend::bone_wing(cfg, sx, root, &mut rng, t_mem, true); // varied scalloped edges; no rents are cut
        wing_ops.extend(w);
        // (`_wing` gives the knuckled finger joints and tip claws); a heavier, hooked thumb claw on its wrist
        let wr = root + v(sx * 9.0, 4.4, 10.0);
        // thumb claw
        wing_ops.extend(bones::bezier_tube(
            wr,
            wr + v(sx * 0.4, -1.4, 1.6),
            wr + v(sx * 0.2, -2.4, 1.0),
            0.62,
            cfg.tip(0.15),
            7,
            0.08,
        ));
        wing_ops.push(add(Sphere(wr, 1.0), 0.15));
    }
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(56.0)), h);
    f.apply_ops(&ops);
    // thick, leathery, pebbled hide over body, head and tail (not the wings or the fork)
    let (n1, n2) = (Noise3::new(0.55, seed), Noise3::new(1.6, seed + 3));
    f.ripple(0.7, |p| 0.09 * n1.at(p).abs() + 0.06 * n2.at(p));
    // muscle: pectorals, abdominals, biceps, calves
    let fwd = (rc * v(0.0, -1.0, 0.0)).unit();
    for sx in [-1.0, 1.0] {
        if let Some(q) = f.surface_point(jt.chest, (fwd + rc * v(sx * 0.5, 0.0, 0.3)).unit(), 12.0) {
            f.add(Ellipsoid(q - fwd * 1.0, v(2.7, 1.4, 2.0), M3([rc.0[0], fwd, rc.0[2]]) * rot(0.0, sx * 14.0, 0.0)), 0.8);
        }
        let (kn, an) = (jt.knee[sx], jt.ankle[sx]);
        let la = (an - kn).unit();
        let back = (-fwd - la * la.dot(-fwd)).unit();
        f.add(Ellipsoid(kn + (an - kn) * 0.3 + back * 0.9, v(1.6, 1.6, 2.8), M3([la.cross(back), back, la])), 0.7); // calf
        let (shh, ell) = (jt.sh[sx], jt.elbow[sx]);
        let aa = (ell - shh).unit();
        // biceps
        f.add(
            Ellipsoid(
                shh + (ell - shh) * 0.5 + fwd * 0.5,
                v(1.5, 1.5, 2.6),
                M3([aa.cross(if aa.dot(fwd).abs() < 0.9 { fwd } else { rc.0[0] }), fwd, aa]),
            ),
            0.7,
        );
    }
    for rr in 0..3 {
        for sx in [-1.0, 1.0] {
            let o = jt.chest + (jt.pelvis - jt.chest) * (0.45 + 0.16 * rr as f64) + rc.0[0] * sx * 1.15;
            if let Some(q) = f.surface_point(o, fwd, 10.0) {
                f.add(Ellipsoid(q - fwd * 0.35, v(1.05, 0.55, 0.85), M3([rc.0[0], fwd, rc.0[2]])), 0.35);
            }
        }
    }
    wing_ops.extend(fork);
    f.apply_ops(&wing_ops);
    f.apply_each(&det);
    let (hs, rh) = (jt.hs, jt.rh);
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r * hs, rh);
    // the face: jutting brow, burning eyes, heavy tusked jaw, great horns and a frill of small horns
    f.add(ee(v(0.0, -1.95, 0.45), v(1.45, 0.5, 0.4)), 0.3);
    f.add(ee(v(0.0, -1.65, -1.65), v(1.8, 1.0, 0.85)), 0.45); // a broad, heavy, brutish jaw
    for sx in [-1.0, 1.0] {
        f.add(ee(v(sx * 1.3, -1.55, -0.4), v(0.6, 0.5, 0.45)), 0.3); // wide cheekbones
        f.add(ee(v(sx * 0.35, -2.55, -0.55), v(0.32, 0.22, 0.2)), 0.1); // flared nostrils on a flat, wide nose
    }
    f.add(Cone(pp(v(0.0, -2.3, 0.1)), pp(v(0.0, -2.65, -0.7)), cfg.r_feature(0.4), cfg.r_feature(0.3)), 0.2);
    f.sub(ee(v(0.0, -2.4, -1.4), v(0.9, 0.35, 0.25)), 0.08);
    for sx in [-1.0, 1.0] {
        f.sub(ee(v(sx * 0.62, -2.05, 0.1), v(0.35, 0.3, 0.22)), 0.08);
        f.add(Sphere(pp(v(sx * 0.62, -1.92, 0.1)), cfg.r_feature(0.27)), 0.04);
        // great tusks curving up from the lower jaw
        f.apply_ops(&bones::bezier_tube(
            pp(v(sx * 0.9, -2.2, -1.75)),
            pp(v(sx * 1.3, -2.65, -1.0)),
            pp(v(sx * 1.35, -2.45, -0.05)),
            cfg.r_feature(0.6),
            cfg.tip(0.16),
            8,
            0.06,
        ));
        // great horns sweeping out and forward
        f.apply_ops(&bones::bezier_tube(
            pp(v(sx * 1.1, -0.8, 1.3)),
            pp(v(sx * 4.2, 0.6, 2.6)),
            pp(v(sx * 4.4, -3.4, 4.6)),
            cfg.r_feature(1.0),
            cfg.r_feature(0.36),
            14,
            0.2,
        ));
        for j in 0..3 {
            // frill of small horns
            let q = pp(v(sx * (0.8 + 0.5 * j as f64), 1.6 - 0.2 * j as f64, 1.2 - 0.5 * j as f64));
            f.add(Cone(q, q + rh * v(sx * 0.5, 1.2, 0.5), cfg.r_feature(0.4), cfg.r_feature(0.28)), 0.1);
        }
    }
    // bony plates: spine, shoulders, forearms
    for j in 0..9 {
        let q = jt.chest + rc * (v(0.0, 0.4, 3.0 - 1.1 * j as f64) * s);
        if let Some(tp) = f.surface_point(q, (rc * v(0.0, 1.0, 0.25)).unit(), 10.0) {
            f.add(Ellipsoid(tp, if j % 2 == 1 { v(0.6, 0.9, 0.6) } else { v(0.5, 0.7, 0.5) }, M3::ID), 0.15);
            f.add(Cone(tp, tp + (rc * v(0.0, 1.0, 0.6)).unit() * 1.2, 0.5, cfg.r_feature(0.3)), 0.1);
        }
    }
    for sx in [-1.0, 1.0] {
        let sh = jt.sh[sx];
        for j in 0..3 {
            let q = sh + rc * v(sx * (0.6 + 0.4 * j as f64), 0.2 * j as f64, 1.4 - 0.5 * j as f64) * s;
            f.add(Ellipsoid(q, v(1.0, 1.0, 0.45) * s * 0.9, rc), 0.25);
        }
        let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
        let out = ((wr - el).cross(v(0.0, 0.0, 1.0)) * -sx + v(0.0, 0.0, 0.6)).unit();
        for t in [0.3, 0.6] {
            if let Some(tp) = f.surface_point(el + (wr - el) * t, out, 5.0) {
                f.add(Cone(tp - out * 0.2, tp + (out - (wr - el).unit() * 0.7).unit() * 1.1, 0.5, cfg.r_feature(0.3)), 0.1);
            }
        }
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    let tp = f.surface_point(jt.head, v(0.0, 0.0, 1.0), 5.0);
    let head_top = tp.map_or(jt.crown[2] - hh, |tp| tp[2] - hh);
    let m_fig = f.to_solid()?;
    // hellstone: brimstone lumps and a glowing crack
    let mut gops = Vec::new();
    for (c, r) in [([-15.0, -9.0], 2.6), ([14.0, -10.0], 2.2), ([16.0, 6.0], 2.4), ([-9.0, -17.0], 1.8), ([8.0, 17.0], 2.0)] {
        gops.push(add(Ellipsoid(v(c[0], c[1], zz(0.0)), v(r * 1.3, r * 1.1, r * 0.45), M3::ID), 0.4)); // a crusted mound
        for kk in 0..cfg.choose(4, 2) {
            // clusters of jagged brimstone crystals on it (fewer, blunter for FDM)
            let o = v(c[0], c[1], zz(-0.2))
                + (if kk > 0 { v(rng.uniform(-1.0, 1.0), rng.uniform(-1.0, 1.0), 0.0) * r * 0.6 } else { V3::splat(0.0) });
            let size = r * (if kk == 0 { 0.55 } else { rng.uniform(0.3, 0.42) });
            let lean = [rng.uniform(-20.0, 20.0), rng.uniform(-20.0, 20.0)];
            gops.push(add(fiend::shard(cfg, o, size, &mut rng, lean), cfg.pick(0.12, 0.3)));
        }
    }
    // fissures: jagged cracks running out from under the feet, each a channel between raised, broken lips
    for (start, ang) in [([-3.0, -4.0], -2.2), ([2.0, 3.0], 0.5), ([-1.0, 6.0], 2.0)] {
        let mut q = v(start[0], start[1], 0.0);
        let mut pts = vec![q];
        let mut a = ang;
        while q.len() < 21.0 {
            a += rng.uniform(-0.5, 0.5);
            q = q + v(a.cos(), a.sin(), 0.0) * rng.uniform(1.4, 2.2);
            pts.push(q);
        }
        for i in 0..pts.len() - 1 {
            let (p0, p1) = (pts[i], pts[i + 1]);
            let d = p1 - p0;
            let nrm = v(-d[1], d[0], 0.0) / d.len().max(1e-06);
            let (w0, w1) = (0.8 + 0.3 * (i % 3) as f64, 0.8 + 0.3 * ((i + 1) % 3) as f64);
            for sg in [-1.0, 1.0] {
                // the broken, upturned lips of the crack
                let a0 = p0 + nrm * sg * w0 + v(0.0, 0.0, zz(0.25));
                let a1 = p1 + nrm * sg * w1 + v(0.0, 0.0, zz(0.25));
                gops.push(add(Cone(a0, a1, cfg.pick(0.62, 0.78), cfg.pick(0.62, 0.78)), 0.2));
                // the crust sloping away
                gops.push(add(
                    Cone(
                        a0 + nrm * sg * 0.7 + v(0.0, 0.0, -0.2),
                        a1 + nrm * sg * 0.7 + v(0.0, 0.0, -0.2),
                        cfg.pick(0.55, 0.75),
                        cfg.pick(0.55, 0.75),
                    ),
                    0.35,
                ));
            }
        }
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.12), 0.8);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.4);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
