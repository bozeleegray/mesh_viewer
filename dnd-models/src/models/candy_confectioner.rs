//! Master Confectioner, Medium, 25 mm base: the stout, floury master of the realm's great kitchen, and the one who
//! knows which cupboard the trouble came out of. He holds up a dripping ladle like a scepter and balances a tray of
//! the morning's sweets on his other hand.
use crate::bases::base_dims;
use crate::geom::{basis, interp, linspace, rot, v, Pair, M3, UP, V3};
use crate::kits::candy::{self, TwistTube};
use crate::kits::garb::{apron_ops, Dress};
use crate::kits::pose::{self, Pose};
use crate::kits::prims::Disc;
use crate::kits::undead::{spline, taper};
use crate::sdf::{add, rod, sub, Cone, Cuboid, Ellipsoid, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (diam, seed) = (25.0, 4823);
    let (_, h, r_top) = base_dims(diam);
    let s = 0.94;
    let g = h + 0.35;
    let za = g + 1.35 * s;
    let jt = pose::solve_pose(&Pose {
        scale: s,
        pelvis: v(0.0, 0.8, g + 15.0 * s),
        pelvis_rot: v(-4.0, 0.0, 0.0),
        chest_rot: v(-6.0, 0.0, 6.0),
        head_rot: v(2.0, 0.0, 6.0),
        head_scale: 1.18,
        ankle: Pair([v(-2.6, 0.0, za), v(2.6, 1.2, za)]),
        toe: Pair([v(-0.35, -1.0, 0.0), v(0.45, -1.0, 0.0)]),
        hand: Pair([v(-7.0, -3.4, h + 23.6), v(5.8, -4.3, h + 19.4)]),
        elbow_pole: Pair([v(-1.0, 0.2, -0.7), v(0.7, 0.2, -1.0)]),
        ..Pose::default()
    });
    let mut ops = pose::torso_ops(&jt, 1.6, 1.08);
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm_ops(&jt, sx, 1.28, true));
        ops.extend(pose::leg_ops(&jt, sx, 1.15));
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
    // double row of buttons on the belly
    for z in [-0.2, 1.6, 3.4] {
        for sx in [-1.0, 1.0] {
            let y = 3.9 * (1.0 - (1.25f64 / 4.4).powi(2) - (z / 3.9f64).powi(2)).max(0.05).sqrt();
            det.push(add(Sphere(belly + v(sx * 1.25, 0.05 - y, z), 0.42), 0.05));
        }
    }
    let (hb, hd) = pose::head_ops(cfg, &jt, true, true, 1.12, false);
    let p = |x: f64, y: f64, z: f64| jt.on_head(v(x, y, z));
    let (r, hs) = (jt.rh, jt.hs);
    ops.extend(hb);
    det.extend(hd);
    det.push(add(Ellipsoid(p(0.0, -1.1, -2.2), v(1.35, 1.2, 0.75) * hs, r), 0.5));
    det.push(add(Sphere(p(0.0, -2.65, -0.7), 0.44 * hs), 0.15));
    for sx in [-1.0, 1.0] {
        let curl = [(0.1, -2.6, -1.15), (0.8, -2.55, -1.45), (1.6, -2.2, -1.2), (2.0, -2.0, -0.6), (1.65, -2.2, -0.3)];
        det.push(add(taper(&spline(&curl.map(|(x, y, z)| p(sx * x, y, z)), 5), 0.5, 0.32), 0.08)); // moustache
        det.push(add(Sphere(p(sx * 1.05, -1.7, -0.8), 0.62 * hs), 0.35)); // round cheek
        det.push(add(Cone(p(sx * 0.3, -2.2, 0.55), p(sx * 1.15, -1.95, 0.75), 0.33, 0.3), 0.08));
        // brow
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
    let ax = v(-0.1, -0.16, 1.0).unit();
    let (fb, fd) = pose::fist_ops(cfg, hr, ax, v(-1.0, 0.3, 0.0), s);
    det.extend(fb);
    det.extend(fd);
    let e = hr + ax * 6.4;
    det.push(add(rod(hr - ax * 4.4, e, cfg.r_haft(0.5)), 0.05));
    det.push(add(Sphere(hr - ax * 4.6, 0.75), 0.08));
    let bowl = e + v(1.0, -1.3, 0.0);
    let mouth = cfg.pick(1.75, 1.3);
    det.push(add(Sphere(bowl, 2.0), 0.2));
    det.push(sub(Ellipsoid(bowl + UP * 1.9, v(mouth, mouth, 1.5), M3::ID), 0.08));
    det.push(add(Ellipsoid(bowl + UP * 0.55, v(1.55, 1.55, 0.6), M3::ID), 0.1));
    // caramel running over the lip
    for (a, l) in [(-2.2f64, 3.0), (-1.1, 1.8), (2.6, 1.5)] {
        let out = v(a.cos(), a.sin(), 0.0);
        let q = bowl + out * 1.85 + UP * 0.5;
        det.push(add(Tube::new(&[q - out * 0.5 + UP * 0.1, q, q - UP * l], &[0.55, 0.52, 0.38], false), 0.15));
        det.push(add(Sphere(q - UP * l, 0.56), 0.12));
    }
    // tray on the left hand
    let hl = jt.hand[1.0];
    det.extend(pose::open_hand_ops(cfg, hl, v(0.25, -1.0, 0.1), UP, s, 1.0));
    let tc = hl + v(-0.1, -0.3, 1.0);
    let level = v(0.03, 0.03, 1.0).unit();
    let on = |x: f64, y: f64, z: f64| tc + v(x, y, z + 0.4);
    det.extend([
        add(Disc(tc, level, 3.9, 0.5, 0.25), 0.2),
        add(Ring(on(0.0, 0.0, 0.0), level, 3.65, 0.42), 0.08),
        candy::gumdrop(on(-1.7, -1.0, 0.0), 0.95, 1),
        candy::gumdrop(on(1.9, 0.8, 0.0), 0.95, 2),
        add(Cuboid(on(-1.4, 1.6, 0.6), v(0.85, 0.85, 0.8), 0.2, M3::ID), 0.05),
        // wrapped bonbon
        add(Sphere(on(1.4, -1.6, 0.7), 1.0), 0.05),
        add(TwistTube::new(&[on(1.2, -1.4, 1.3), on(1.3, -1.3, 2.1), on(1.0, -1.0, 2.7)], cfg.pick(0.4, 0.62), 3, 0.1, 2.0), 0.05),
        // cupcake
        add(Cone(on(0.1, 0.2, 0.0), on(0.1, 0.2, 1.1), 1.0, 1.25), 0.05),
        add(Ellipsoid(on(0.1, 0.2, 1.5), v(1.4, 1.4, 0.8), M3::ID), 0.05),
        add(Sphere(on(0.1, 0.2, 2.5), 0.55), 0.08),
    ]);
    candy::stout_ops(cfg, &mut det[n0..]);
    ops.extend(det);
    let body = candy::figure_field(cfg, &ops, h, 0.106);
    // sack of sugar cubes
    let z = h + 0.4;
    let mut ground = vec![
        candy::frosting(h, r_top, seed, 0.6, 1.0),
        add(Ellipsoid(v(7.0, 5.4, z + 1.7), v(2.5, 2.3, 2.7), M3::ID), 0.0),
        add(Cone(v(7.0, 5.4, z + 3.8), v(7.2, 5.5, z + 5.4), 1.0, 1.6), 0.3),
        add(Ring(v(7.0, 5.4, z + 4.1), v(0.1, 0.0, 1.0).unit(), 1.15, 0.36), 0.05),
        sub(Sphere(v(7.3, 5.5, z + cfg.pick(6.4, 7.5)), 1.3), 0.1),
    ];
    for (x, y, a) in [(8.6, 1.6, 20.0), (7.0, 0.2, 55.0), (9.4, -0.6, 70.0)] {
        ground.push(add(Cuboid(v(x, y, z + 0.85), V3::splat(0.72), 0.12, rot(0.0, 0.0, a)), 0.04));
    }
    let clear = [(-2.8, -1.0, 2.8), (2.8, 0.4, 2.8), (7.0, 5.4, 3.3), (8.2, 0.4, 2.4)];
    ground.extend(candy::sprinkles(cfg, h, r_top, 24, seed, &clear, 0.6));
    figure(candy::assemble(cfg, diam, seed, vec![body], &ground, 0.109)?, &[("crown", jt.crown[2] - h)])
}
