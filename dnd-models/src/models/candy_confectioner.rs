//! Master Confectioner, Medium, 25 mm base: the stout, floury master of the realm's great kitchen, and the one who
//! knows which cupboard the trouble came out of. This time it is ants. They have gnawed into the sugar, leaned a stick of
//! peppermint against his smock and climbed to the tray on his hand, where the first one makes off with the cherry of the
//! cupcake. He shouts and draws back the ladle, which empties itself over his own sleeve; another ant watches from his hat.
use crate::bases::base_dims;
use crate::geom::{basis, interp, linspace, rot, v, M3, UP, V3};
use crate::kits::candy::{self, TwistTube};
use crate::kits::garb::{apron_ops, Dress};
use crate::kits::pose::{self, Pose, Sides};
use crate::kits::prims::{Disc, Inter, Plane};
use crate::kits::undead::{flat, spline, taper};
use crate::sdf::{add, rod, sub, Cone, Cuboid, Ellipsoid, Local, Op, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

/// An ant 4.6 mm long at size 1. It stands on `at`, its back toward `up`, and heads for `ahead`; `land` moves the ends of
/// its legs onto what it walks on, `gait` (-1 or 1) says which three legs are forward.
struct Ant {
    at: V3,
    ahead: V3,
    up: V3,
    size: f64,
    gait: f64,
}

impl Ant {
    fn frame(&self) -> Local {
        Local { c: self.at, r: basis(self.up, self.ahead), s: self.size }
    }
    fn parts(&self, cfg: &Cfg, land: impl Fn(V3) -> V3) -> Vec<Op> {
        let l = self.frame();
        let leg = cfg.r_feature(0.3 * self.size);
        let mut ops = vec![
            add(l.ball(v(0.0, -1.4, 1.0), v(0.86, 1.15, 0.78)), 0.0),
            add(l.sphere(v(0.0, -0.3, 0.8), 0.38), 0.15),
            add(l.ball(v(0.0, 0.45, 0.88), v(0.5, 0.8, 0.5)), 0.12),
            add(l.ball(v(0.0, 1.5, 1.0), v(0.68, 0.62, 0.52)), 0.1),
        ];
        // bands of the abdomen
        for (y, r) in [(-1.15, 0.86), (-1.75, 0.8)] {
            ops.push(sub(Ring(l.p(v(0.0, y, 1.0)), l.r.0[1], r * self.size, 0.1), 0.05));
        }
        for sx in [-1.0, 1.0] {
            // feet: front, middle, hind
            for (i, (root, knee, foot)) in [
                (v(0.3, 0.8, 0.85), v(1.05, 1.35, 1.2), v(1.6, 1.85, 0.0)),
                (v(0.35, 0.4, 0.85), v(1.25, 0.35, 1.3), v(1.95, 0.3, 0.0)),
                (v(0.3, 0.0, 0.85), v(1.15, -0.75, 1.3), v(1.75, -1.5, 0.0)),
            ].into_iter().enumerate() {
                let step = v(0.0, if (i % 2 == 0) == (sx * self.gait > 0.0) { 0.22 } else { -0.22 }, 0.0);
                let q = [root, knee + step * 0.5, foot + step].map(|q| l.p(v(sx * q[0], q[1], q[2])));
                ops.push(add(Tube::new(&[q[0], q[1], land(q[2])], &[leg; 3], false), 0.06));
            }
            // elbowed antennae, held out to the sides
            let feeler = [v(0.3, 1.8, 1.25), v(0.95, 2.25, 1.6), v(1.2, 2.85, 1.3)].map(|q| l.p(v(sx * q[0], q[1], q[2])));
            ops.push(add(Tube::new(&feeler, &[leg; 3], false), 0.06));
            ops.push(add(l.sphere(v(sx * 0.52, 1.7, 1.18), 0.24), 0.03)); // eye
            // jaws
            ops.push(add(Cone(l.p(v(sx * 0.35, 1.95, 0.85)), l.p(v(sx * 0.12, 2.35, 0.75)), leg, cfg.r_feature(0.24 * self.size)), 0.05));
        }
        candy::stout_ops(cfg, &mut ops);
        ops
    }
    /// A sugar cube carried over the head.
    fn cube(&self) -> Op {
        add(self.frame().cuboid(v(0.0, 1.6, 2.0), V3::splat(0.72), 0.12, rot(8.0, 0.0, 14.0)), 0.05)
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (diam, seed) = (25.0, 4823);
    let (_, h, r_top) = base_dims(diam);
    let s = 0.94;
    let g = h + 0.35;
    let za = g + 1.35 * s;
    let jt = Pose {
        scale: s,
        pelvis: v(0.0, 0.8, g + 15.0 * s),
        pelvis_rot: v(-4.0, 0.0, 0.0),
        chest_rot: v(-6.0, 0.0, 6.0),
        head_rot: v(16.0, 0.0, 30.0),
        head_scale: 1.18,
        ankle: Sides(v(-2.6, 0.0, za), v(2.6, 1.2, za)),
        toe: Sides(v(-0.35, -1.0, 0.0), v(0.45, -1.0, 0.0)),
        hand: Sides(v(-8.6, -0.6, h + 28.0), v(5.8, -4.3, h + 19.4)),
        elbow_pole: Sides(v(-1.0, -0.3, -0.6), v(0.7, 0.2, -1.0)),
        ..Pose::default()
    }.solve();
    let mut ops = pose::torso(&jt, 1.6, 1.08);
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.28, true));
        ops.extend(pose::leg(&jt, sx, 1.15));
        let (b, d) = pose::boot_ops(&jt, sx, false, 0.42, g);
        ops.extend(b);
        det.extend(d);
        let fore = jt.wrist[sx] - jt.elbow[sx];
        det.push(add(Ring(jt.elbow[sx] + fore * 0.35, fore.unit(), s, 0.42), 0.12));
        // rolled sleeve
    }
    let pel = jt.pelvis;
    let belly = pel + v(0.0, -1.4, 2.4);
    ops.push(add(Ellipsoid(belly, v(4.4, 3.9, 3.9), M3::ID), 1.2));
    let coat = Dress {
        c: v(0.0, 0.4, 0.0),
        rx: 4.2,
        ry: 3.7,
        z_top: pel[2] + 1.6,
        z_bot: h + 6.8,
        flare: 0.13,
        folds: (0.22, 12.0),
        hem_amp: 0.2,
        bead: cfg.pick(0.32, 0.56),
        back_bulge: 0.0,
    };
    ops.push(add(coat.clone(), 0.5));
    ops.push(apron_ops(&coat, 2.9, pel[2] + 1.4, h + 7.6, -0.8, 0.42, 0.06));
    ops.push(add(Ring(pel + v(0.0, -0.5, 1.2), v(0.0, 0.12, 1.0).unit(), 4.35, cfg.pick(0.42, 0.6)), 0.12)); // apron string
    ops.push(add(Cuboid(v(0.0, -4.9, h + 10.6), v(1.6, 0.55, 1.2), 0.25, M3::ID), 0.1)); // pocket
    ops.push(sub(rod(v(-1.3, -5.5, h + 11.5), v(1.3, -5.5, h + 11.5), 0.17), 0.05));
    // a wooden spoon in the pocket
    let spoon = [v(0.5, -4.8, h + 10.8), v(0.65, -4.55, h + 13.4), v(0.7, -4.5, h + 14.4)];
    det.push(add(Tube::new(&spoon, &[cfg.r_haft(0.45); 3], false), 0.12));
    det.push(add(Ellipsoid(v(0.7, -4.55, h + 14.9), v(0.72, 0.5, 0.95), rot(-8.0, 0.0, 0.0)), 0.15));
    // double row of buttons on the belly
    for z in [-0.2, 1.3, 2.8] {
        for sx in [-1.0, 1.0] {
            let y = 3.9 * (1.0 - (1.25f64 / 4.4).powi(2) - (z / 3.9f64).powi(2)).max(0.05).sqrt();
            det.push(add(Sphere(belly + v(sx * 1.25, 0.05 - y, z), 0.42), 0.05));
        }
    }
    let (hb, hd) = pose::head(cfg, &jt, true, true, 1.12, false);
    let p = |x: f64, y: f64, z: f64| jt.on_head(v(x, y, z));
    let (r, hs) = (jt.rh, jt.hs);
    ops.extend(hb);
    det.extend(hd);
    det.push(add(Ellipsoid(p(0.0, -1.1, -2.2), v(1.35, 1.2, 0.75) * hs, r), 0.5));
    det.push(add(Sphere(p(0.0, -2.65, -0.7), 0.44 * hs), 0.15));
    // shouting: the mouth under the moustache, its lower lip and the tongue
    det.push(sub(Ellipsoid(p(0.0, -2.45, -1.95), v(0.56, 0.62, 0.38) * hs, r), 0.08));
    det.push(add(Cone(p(-0.42, -2.3, -2.36), p(0.42, -2.3, -2.36), 0.19 * hs, 0.19 * hs), 0.12));
    det.push(add(Ellipsoid(p(0.0, -1.98, -2.12), v(0.34, 0.3, 0.16) * hs, r), 0.06));
    for sx in [-1.0, 1.0] {
        let curl = [(0.1, -2.6, -1.15), (0.8, -2.55, -1.45), (1.6, -2.2, -1.2), (2.0, -2.0, -0.6), (1.65, -2.2, -0.3)];
        det.push(add(taper(&spline(&curl.map(|(x, y, z)| p(sx * x, y, z)), 5), 0.5, 0.32), 0.08)); // moustache
        det.push(add(Sphere(p(sx * 1.05, -1.7, -0.8), 0.62 * hs), 0.35)); // round cheek
        // bushy brow, drawn down to the nose
        det.push(add(Cone(p(sx * 0.26, -2.34, 0.36), p(sx * 1.25, -1.98, 0.92), 0.36, 0.42), 0.08));
    }
    // toque: band and a puffed, pleated crown leaning back
    let up = (r * v(0.12, 0.2, 1.0)).unit();
    let b = basis(up, r * v(0.0, -1.0, 0.0));
    let b0 = p(0.0, 0.3, 1.0);
    ops.push(add(Cone(b0, b0 + up * 2.8, 2.5 * hs, 2.45 * hs), 0.05));
    det.push(add(Ring(b0 + up * 0.2, up, 2.42 * hs, 0.46), 0.08));
    let pleat: Vec<f64> = linspace(0.0, 1.0, 16).map(|t| interp(t, &[0.0, 0.4, 1.0], &[0.6, 1.15, 0.9])).collect();
    for j in 0..11 {
        let a = f64::from(j) * TAU / 11.0;
        let d = b.0[0] * a.cos() + b.0[1] * a.sin();
        let line = [(1.9, 2.6), (3.0, 4.5), (2.5, 6.3), (0.5, 6.9)].map(|(out, z)| b0 + d * out + up * z);
        det.push(add(Tube::new(&spline(&line, 5), &pleat, false), 0.18));
    }
    det.push(add(Ellipsoid(b0 + up * 4.6, v(2.7, 2.7, 2.1), b), 0.3));
    // ladle in the right hand
    let n0 = det.len();
    let hr = jt.hand[-1.0];
    let ax = v(0.12, 0.5, 0.86).unit();
    let (fb, fd) = pose::fist(cfg, hr, ax, v(-1.0, 0.3, 0.0), s);
    det.extend(fb);
    det.extend(fd);
    let e = hr + ax * 6.4;
    det.push(add(rod(hr - ax * 3.4, e, cfg.r_haft(0.5)), 0.05));
    det.push(add(Ring(hr - ax * 4.1, v(1.0, 0.0, -0.14).unit(), 0.75, 0.42), 0.08)); // eye to hang it by
    // the bowl is drawn back for the blow, its mouth to the front, and empties itself over his sleeve
    let bowl = e + v(1.3, -0.3, 0.5);
    let open = v(0.6, -0.65, 0.47).unit();
    let low = (open * open[2] - UP).unit();
    det.push(add(Inter(Sphere(bowl, 2.2), Plane(bowl + open * 0.5, open), 0.1), 0.15));
    det.push(sub(Sphere(bowl + open * 0.75, 1.55), 0.05));
    det.push(add(Ring(bowl + open * 0.45, open, 1.95, 0.36), 0.08));
    det.push(add(Ellipsoid(bowl + low * 0.55, V3::splat(1.6), M3::ID), 0.1));
    let lip = bowl + open * 0.5 + low * 2.1;
    let sleeve = jt.sh[-1.0].lerp(jt.elbow[-1.0], 0.42);
    let stream = [
        bowl + open * 0.75 + low * 1.0,
        lip + open * 0.2 + UP * 0.25,
        v(lip[0] + 0.23, lip[1] - 0.16, lip[2] - 1.4),
        v(sleeve[0], sleeve[1] - 0.2, sleeve[2] + 5.4),
        sleeve + v(0.0, -0.35, 0.9),
    ];
    det.push(add(taper(&spline(&stream, 6), 0.85, 0.55), 0.2));
    det.push(add(Ellipsoid(sleeve + v(0.0, -0.25, 1.15), v(1.5, 1.15, 0.5), rot(0.0, 12.0, 0.0)), 0.3));
    for (x, l) in [(-0.7, 2.2), (0.45, 1.5)] {
        let q = sleeve + v(x, -1.35, 0.1);
        det.push(add(Tube::new(&[q + v(0.0, 0.8, 1.15), q, q - UP * l], &[0.55, 0.5, 0.38], false), 0.15));
        det.push(add(Sphere(q - UP * l, 0.54), 0.12));
    }
    // tray on the left hand
    let hl = jt.hand[1.0];
    let mut palm = pose::open_hand(cfg, hl, v(0.25, -1.0, 0.1), UP, s, 1.0);
    palm.pop(); // the thumb of the other hand: with the palm up it points away from him
    palm.push(add(Cone(hl + v(0.7, 0.1, 0.0), hl + v(1.25, -0.5, 0.25), cfg.r_feature(0.26), cfg.r_feature(0.2)), 0.12));
    det.extend(palm);
    let tc = hl + v(-0.1, -0.3, 1.0);
    let level = v(0.03, 0.03, 1.0).unit();
    let on = |x: f64, y: f64, z: f64| tc + v(x, y, z + 0.4);
    det.extend([
        add(Disc(tc, level, 3.9, 0.5, 0.25), 0.2),
        add(Ring(on(0.0, 0.0, 0.0), level, 3.65, 0.42), 0.08),
        candy::gumdrop(on(1.7, 2.0, 0.0), 0.95, 1),
        // chocolate, stamped with a cross
        add(Cuboid(on(-2.35, -1.2, 0.5), v(0.78, 0.78, 0.75), 0.18, rot(0.0, 0.0, 28.0)), 0.05),
        // cupcake: paper case, two turns of frosting and the hollow the cherry sat in
        add(Cone(on(-1.1, 1.3, 0.0), on(-1.1, 1.3, 1.1), 1.0, 1.3), 0.05),
    ]);
    for j in 0..12 {
        let d = flat(f64::from(j) * TAU / 12.0);
        let foot = on(-1.1, 1.3, 0.1);
        det.push(sub(rod(foot + d * 1.05, foot + d * 1.36 + UP * 1.1, 0.11), 0.04));
    }
    det.extend([
        add(Ellipsoid(on(-1.1, 1.3, 1.5), v(1.55, 1.55, 0.55), M3::ID), 0.05),
        add(Ellipsoid(on(-1.1, 1.3, 2.15), v(1.15, 1.15, 0.5), M3::ID), 0.05),
        sub(Sphere(on(-1.1, 1.3, 2.95), 0.72), 0.08),
    ]);
    let stamp = on(-2.35, -1.2, 1.28);
    for a in [28.0f64, 118.0] {
        let d = flat(a.to_radians()) * 0.55;
        det.push(sub(rod(stamp - d, stamp + d, 0.13), 0.05));
    }
    candy::stout_ops(cfg, &mut det[n0..]);
    ops.extend(det);
    let mut body = candy::open_field(cfg, &ops, h, 0.106, 3.5);
    // what lies on the cloth is put where the finished cloth is
    let mut trim = Vec::new();
    let round = |th: f64| v(th.sin(), -th.cos(), 0.0);
    for th in linspace(-0.62, 0.62, 9) {
        // lace along the hem of the apron
        trim.extend(body.surface_point(v(0.0, 0.4, h + 7.9), round(th), 7.0).map(|q| add(Sphere(q, 0.42), 0.08)));
    }
    let knot = body.surface_point(v(0.0, 0.4, pel[2] + 1.2), v(0.0, 1.0, 0.0), 7.0).ok_or("no back")?;
    for sx in [-1.0, 1.0] {
        // bow of the apron string
        trim.push(add(Ring(knot + v(sx * 1.05, 0.05, 0.35), v(sx * 0.2, 1.0, 0.1).unit(), 0.72, cfg.pick(0.34, 0.52)), 0.08));
        let end = body.surface_point(v(sx * 1.1, 0.4, pel[2] - 1.8), v(0.0, 1.0, 0.0), 7.0).ok_or("no back")?;
        trim.push(add(Tube::new(&[knot, knot.lerp(end, 0.5) + v(0.0, 0.12, 0.0), end], &[cfg.pick(0.36, 0.52); 3], false), 0.08));
        // kerchief round the neck
        let tip = body.surface_point(v(0.0, 1.4, h + 20.4), v(sx * 0.26, -1.0, 0.0), 5.0).ok_or("no chest")?;
        let tie = body.surface_point(v(0.0, 1.8, h + 21.9), v(0.0, -1.0, 0.0), 5.0).ok_or("no neck")?;
        trim.push(add(Tube::new(&[tie, tip], &[0.42, 0.55], false), 0.1));
        if sx > 0.0 {
            trim.push(add(Sphere(tie, 0.62), 0.08));
        }
    }
    trim.push(add(Sphere(knot, 0.55), 0.08));
    trim.push(add(Ring(jt.neck + jt.rc * v(0.0, -0.1, -0.2), jt.rc * v(0.0, -0.25, 1.0).unit(), 1.55, 0.5), 0.12));
    body.apply_ops(&trim);
    for sx in [-1.0, 1.0] {
        let (el, sh) = (jt.elbow[sx], jt.sh[sx]);
        pose::sleeve_folds(&mut body, el, sh, 0.92 * s * 1.28, 3, s, (jt.wrist[sx] - el).perp((sh - el).unit()));
    }
    let mut ants = Vec::new();
    // the thief: off the tray with the cherry of the cupcake
    let thief = Ant { at: on(1.2, -1.1, 0.1), ahead: v(1.0, -0.2, 0.0), up: level, size: 0.9, gait: 1.0 };
    ants.extend(thief.parts(cfg, |q| q - UP * 0.2));
    let load = thief.frame().p(v(0.0, 1.5, 2.2));
    ants.push(add(Sphere(load, 0.92), 0.08));
    let stalk = [load + UP * 0.75, load + v(-0.25, 0.1, 1.5), load + v(-0.8, 0.25, 2.1)];
    ants.push(add(Tube::new(&stalk, &[cfg.r_haft(0.4); 3], false), 0.06));
    // the lookout on his hat, which he has not noticed
    let ahead = (r * v(0.25, -1.0, 0.0)).perp(up);
    let peak = body.surface_point(b0 + up * 4.5 + ahead * 0.5, up, 6.0).ok_or("no hat")?;
    let lookout = Ant { at: peak - up * 0.1, ahead, up, size: 1.0, gait: -1.0 };
    let drop = |q: V3, up: V3| body.surface_point(q - up * 3.0, up, 3.6).unwrap_or(q - up * 0.3) - up * 0.1;
    ants.extend(lookout.parts(cfg, |q| drop(q, up)));
    // on the smock: one going up for more, one coming down with a gumdrop
    for (turn, z, ahead, gait, size) in [(36.0f64, 15.4, 1.0, 1.0, 0.95), (88.0, 11.4, -1.0, -1.0, 0.95)] {
        let out = round(turn.to_radians());
        let at = body.surface_point(v(0.0, 0.4, h + z), out, 7.0).ok_or("no smock")? - out * 0.1;
        let ant = Ant { at, ahead: UP * ahead, up: out, size, gait };
        ants.extend(ant.parts(cfg, |q| drop(q, out)));
        if ahead < 0.0 {
            let l = ant.frame();
            let base = l.p(v(0.0, 1.5, 1.35));
            ants.push(add(candy::sugar(Cone(base, base + out * 0.9, 0.95, 0.6), 3, 0.09), 0.05));
        }
    }
    // their ladder: a stick of peppermint against his smock
    let foot = v(8.6, -5.2, h + 0.2);
    let head = body.surface_point(v(0.0, 0.4, h + 8.4), round(52f64.to_radians()), 7.0).ok_or("no smock")?;
    let along = (head - foot).unit();
    let stick = cfg.pick(0.85, 0.95);
    ants.push(add(TwistTube::new(&[foot, foot.lerp(head, 0.5), head], stick, 3, 0.2, 4.2), 0.1));
    let back = UP.perp(along);
    let climber = Ant { at: foot + along * 4.4 + back * (stick - 0.05), ahead: along, up: back, size: 0.95, gait: 1.0 };
    ants.extend(climber.parts(cfg, |q| {
        let mid = foot + along * (q - foot).dot(along);
        mid + (q - back * 0.5 - mid).unit() * (stick - 0.1)
    }));
    body.apply_ops(&ants);

    // sack of sugar cubes
    let z = h + 0.4;
    let mut ground = vec![
        candy::frosting(h, r_top, seed, 0.6, 1.0),
        add(Ellipsoid(v(7.0, 5.4, z + 1.7), v(2.5, 2.3, 2.7), M3::ID), 0.0),
        add(Cone(v(7.0, 5.4, z + 3.8), v(7.2, 5.5, z + 5.4), 1.0, 1.6), 0.3),
        add(Ring(v(7.0, 5.4, z + 4.1), v(0.1, 0.0, 1.0).unit(), 1.15, 0.36), 0.05),
        sub(Sphere(v(7.3, 5.5, z + cfg.pick(6.4, 7.5)), 1.3), 0.1),
    ];
    // a hole gnawed in the sack, with an ant halfway in, and the column on its way round his boots
    ground.push(add(Ring(v(7.3, 3.05, z + 1.35), v(0.0, 1.0, 0.0), 1.05, cfg.pick(0.34, 0.5)), 0.12));
    let flat_on = |q: V3| v(q[0], q[1], h + 0.55);
    for (x, y, ahead, gait, cube) in [
        (7.3, 1.75, v(0.0, 1.0, 0.0), 1.0, false),
        (4.4, -7.0, v(-1.0, 0.05, 0.0), -1.0, false),
        (-1.9, -7.7, v(-1.0, 0.25, 0.0), 1.0, true),
    ] {
        let ant = Ant { at: v(x, y, h + 0.7), ahead, up: UP, size: 0.95, gait };
        ground.extend(ant.parts(cfg, flat_on));
        if cube {
            ground.push(ant.cube());
        }
    }
    for (x, y, up, a) in [(9.9, -1.9, 0.0, 20.0), (8.3, -2.2, 0.0, 65.0), (9.1, -2.0, 1.36, 40.0)] {
        ground.push(add(Cuboid(v(x, y, z + 0.85 + up), V3::splat(0.72), 0.12, rot(0.0, 0.0, a)), 0.04));
    }
    // rolling pin
    let (pin, d) = (v(-7.7, 0.4, h + 1.45), v(0.2, 1.0, 0.0).unit());
    ground.push(add(Disc(pin, d, 1.05, 2.9, 0.2), 0.08));
    ground.push(add(rod(pin - d * 4.4, pin + d * 4.4, cfg.r_haft(0.45)), 0.05));
    for e in [-1.0, 1.0] {
        ground.push(add(Ellipsoid(pin + d * e * 4.1, v(0.66, 0.66, 0.95), basis(d, UP)), 0.08));
    }
    let clear = [
        (-2.8, -1.0, 2.8), (2.8, 0.4, 2.8), (7.0, 5.4, 3.3), (7.3, 1.6, 2.6), (9.1, -2.0, 2.3), (8.6, -5.2, 1.6), (4.4, -7.0, 3.0),
        (-1.9, -7.7, 3.2), (-8.3, -2.5, 1.9), (-7.7, 0.4, 2.0), (-7.1, 3.3, 1.9),
    ];
    ground.extend(candy::sprinkles(cfg, h, r_top, 24, seed, &clear, 0.6));
    figure(candy::assemble(cfg, diam, seed, vec![body], &ground, 0.109)?, &[("crown", jt.crown[2] - h)])
}
