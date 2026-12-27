//! Drow, Medium, 25 mm base: a lithe dark-elf warrior creeping out of an Underdark cavern in a low, predatory crouch,
//! a curved scimitar held back in the right hand and a small hand crossbow levelled in the left, its long white hair
//! streaming back over a dark hooded cloak that flares behind it.
use crate::bases::{base_dims, on_base, Style};
use crate::geom::{v, Pair, M3, UP, V3};
use crate::kits::human::Pose;
use crate::kits::{bandit, elf, human};
use crate::mesh::largest;
use crate::sdf::{add, Cone, Cuboid, Ellipsoid, Field, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1663;
    let diam = 25.0;
    let (_, h0, r_top) = base_dims(diam);
    let h = cfg.vox(0.087);
    let g = h0 - 0.15;
    let za = g + 1.35;
    let pose = Pose {
        scale: 0.98,
        pelvis: v(0.0, 1.4, h0 + 10.2),
        pelvis_rot: v(14.0, 0.0, -10.0),
        chest_rot: v(12.0, 0.0, -14.0),
        head_rot: v(-22.0, 0.0, 16.0),
        span_mul: 0.92,
        head_scale: 1.0,
        leg_mul: 1.02,
        arm_mul: 1.04,
        ankle: Pair([v(-2.8, 4.0, za), v(2.4, -2.6, za)]),
        toe: Pair([v(-0.4, -1.0, 0.0), v(0.2, -1.0, 0.0)]),
        knee_pole: Pair([v(-0.4, -1.0, 0.0), v(0.3, -1.0, 0.0)]),
        hand: Pair([v(-5.8, 3.2, h0 + 11.6), v(2.6, -8.6, h0 + 16.4)]),
        elbow_pole: Pair([v(-1.0, 0.6, -0.4), v(0.6, 0.2, -1.0)]),
        ..Pose::default()
    };
    let jt = human::solve_pose(&pose);
    let (s, rc, rp) = (jt.s, jt.rc, jt.rp);
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    ops.extend(human::torso_ops(&jt, -0.4, 0.95));
    for sx in [-1.0, 1.0] {
        ops.extend(human::arm_ops(&jt, sx, 1.05, false));
        ops.extend(human::leg_ops(&jt, sx, 1.0));
        let (b, d) = human::boot_ops(&jt, sx, true, 0.62, g);
        ops.extend(b);
        det.extend(d);
    }
    let (hb, hd) = bandit::head_ops(cfg, &jt, false, false, 0.9, 0.2, false);
    let p = |q: V3| jt.on_head(q);
    ops.extend(hb);
    let (fo, eo) = elf::face_ops(cfg, &jt);
    det.extend(hd);
    det.extend(fo);
    det.extend(eo);
    // scimitar held back in the right hand, crossbow levelled in the left
    let (hr, hl) = (jt.hand[-1.0], jt.hand[1.0]);
    let sax = v(-0.3, 0.8, -0.5).unit();
    let (fb, fd) = human::fist_ops(cfg, hr, sax, v(-0.4, 0.0, 1.0), s);
    ops.extend(fb);
    det.extend(fd);
    ops.extend(bandit::scimitar_ops(cfg, hr, sax, v(1.0, 0.0, 0.2), 7.4, s));
    let aim = v(-0.1, -1.0, 0.05).unit();
    let (fb, fd) = human::fist_ops(cfg, hl, UP, v(1.0, 0.0, 0.0), s);
    ops.extend(fb);
    det.extend(fd);
    let side = aim.cross(UP).unit();
    let cb0 = hl + v(0.0, 0.0, 0.5);
    ops.push(add(Cuboid(cb0 + aim * 1.2, v(0.4, 2.4, 0.42), 0.1, M3([side, aim, UP])), 0.08)); // stock
    let bc = cb0 + aim * 3.6;
    for sg in [-1.0, 1.0] {
        let tip = bc + side * sg * 2.6 + aim * 0.6;
        ops.push(add(Cone(bc, bc + side * sg * 1.5 - aim * 0.2, 0.42, 0.36), 0.06)); // bow arms, recurved
        ops.push(add(Cone(bc + side * sg * 1.5 - aim * 0.2, tip, 0.36, cfg.r_feature(0.3)), 0.05));
        ops.push(add(Cone(tip, cb0 + aim * 2.0, cfg.r_feature(0.28), cfg.r_feature(0.28)), 0.03));
        // string
    }
    // bolt
    ops.push(add(Cone(cb0 + aim * 0.8 + v(0.0, 0.0, 0.35), bc + aim * 0.9 + v(0.0, 0.0, 0.35), cfg.r_feature(0.28), cfg.r_feature(0.28)), 0.03));
    let mut f = Field::new(v(-r_top, -r_top, h0 - 0.7), v(r_top, r_top, h0 + 25.0), h);
    f.apply_ops(&ops);
    f.apply_each(&det);
    // leather jerkin edge, belt
    let pel = jt.pelvis;
    let up = rp * UP;
    f.add(Ring(pel + up * 1.0, up.unit(), 2.75 * s, cfg.r_feature(0.36)), 0.12);
    // buckle
    f.add(Cuboid(pel + up * 1.0 + rp * v(0.0, -2.7, 0.0) * s, v(0.6, 0.25, 0.45), 0.08, rp), 0.05);
    // long white hair: a mass over the crown and locks down the back
    let rh = jt.rh;
    let hs = jt.hs;
    f.add(Ellipsoid(p(v(0.0, 0.55, 0.75)), v(2.25, 2.5, 2.25) * hs, rh), 0.3);
    // locks streaming down the back
    for j in 0..7 {
        let a = p(v((j as f64 - 3.0) * 0.55, 1.9, 0.6));
        let b = a + v(0.0, 2.6, -6.0) + rc * v((j as f64 - 3.0) * 0.4, 0.0, 0.0);
        f.add(Cone(a, b, 0.75, cfg.r_feature(0.4)), 0.35);
    }
    // side locks falling past the ears to the shoulders
    for sx in [-1.0, 1.0] {
        for j in 0..2 {
            let a = p(v(sx * (1.8 + 0.2 * (j as f64)), 0.2 + 0.6 * (j as f64), 0.8));
            let b = a + rh * v(sx * 0.4, 0.4, -3.4) + v(0.0, 0.6, 0.0);
            f.add(Cone(a, b, 0.6, cfg.r_feature(0.38)), 0.3);
        }
    }
    // fringe over the brow
    for j in 0..5 {
        let a = p(v((j as f64 - 2.0) * 0.55, -1.0, 2.0));
        f.add(Cone(a, a + rh * v((j as f64 - 2.0) * 0.15, -0.9, -0.7), 0.5, cfg.r_feature(0.36)), 0.2);
    }
    // hooded cloak: the hood thrown back over the shoulders, the sheet flaring behind
    let nk = jt.neck;
    // hood folds round the neck
    f.add(Ring(nk + rc * v(0.0, 0.6, -0.3), (rc * v(0.0, 0.4, 1.0)).unit(), 2.0 * s, 0.7), 0.3);
    for j in 0..7 {
        let x = (j as f64 - 3.0) * 0.95;
        let top = jt.chest + rc * v(x * 0.8, 1.9, 2.0) * s;
        let bot = v(x * 1.5, pel[1] + 6.0 + 0.4 * (j as f64 - 3.0).abs(), h0 + 3.2 + 0.5 * ((j % 2) as f64));
        f.add(Cone(top, bot, 0.62, 0.5), 0.6); // fold-ridged cloak sheet
    }
    f.floor(h0 - 0.6);
    f.within(r_top - 0.25);
    let head_top = jt.crown[2] - h0;
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);
    // cave floor: stalagmites, web strands, a small spider
    let mut gops = Vec::new();
    let sts = [((-8.2, -3.6), 5.4), ((-6.0, -7.6), 3.2), ((8.4, 4.4), 6.2), ((7.2, -6.4), 2.6)];
    for ((x, y), hh) in sts.iter().copied() {
        let q = v(x, y, h0 - 0.2);
        gops.push(add(Cone(q, q + v(0.2, 0.1, hh), 1.4, cfg.r_feature(0.36)), 0.3));
    }
    // web strands strung between the two left stalagmites
    for t in [0.35, 0.55, 0.75] {
        let a = v(-8.2, -3.6, h0 + 5.4 * t);
        let b = v(-6.0, -7.6, h0 + 3.2 * t + 0.4);
        gops.push(add(Cone(a, b, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.05));
    }
    gops.push(add(Cone(v(-8.2, -3.6, h0 + 2.4), v(-6.0, -7.6, h0 + 2.6) + v(0.6, 0.8, 0.0), cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.05));
    let sp = v(5.0, 8.4, h0 + 0.5); // small spider
    gops.push(add(Ellipsoid(sp, v(0.8, 1.0, 0.6), M3::ID), 0.2));
    gops.push(add(Sphere(sp + v(0.0, -1.0, 0.0), 0.5), 0.2));
    for sg in [-1.0, 1.0] {
        for k_ in 0..4 {
            let a = sp + v(sg * 0.5, -0.6 + 0.4 * (k_ as f64), 0.1);
            gops.push(add(Cone(a, a + v(sg * 1.0, -0.4 + 0.3 * (k_ as f64), 0.5), cfg.r_feature(0.3), cfg.r_feature(0.28)), 0.05));
            gops.push(add(
                Cone(
                    a + v(sg * 1.0, -0.4 + 0.3 * (k_ as f64), 0.5),
                    a + v(sg * 1.6, -0.6 + 0.4 * (k_ as f64), -0.5),
                    cfg.r_feature(0.28),
                    cfg.r_feature(0.26),
                ),
                0.05,
            ));
        }
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(h0 - 0.6);
    ground.within(r_top - 0.3);
    figure(on_base(cfg, diam, Style::Rocky, seed, &[ground.to_solid()?, m_fig])?, &[("head_top", head_top)])
}
