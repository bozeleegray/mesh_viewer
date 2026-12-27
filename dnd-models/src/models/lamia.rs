//! Lamia, Large, 50 mm base: a seductive desert fiend with the body of a great lion and the upper body of a
//! woman rising from its shoulders, prowling over a ruined desert shrine. She holds a curved dagger raised
//! in her right hand and beckons with a crooked finger of her left. Long hair falls down her back, and jewellery and a
//! draped sash adorn her.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, V3};
use crate::kits::fur::catmull;
use crate::kits::monster::num::FieldExt;
use crate::kits::monster::{bugbear, canine, human, lion, parts, wolf};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Ring, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;
const SCALE: f64 = 1.9;
const TAIL: &[V3] = &[
    v(0.0, 7.2, 9.0),
    v(-0.6, 9.6, 8.4),
    v(-1.6, 11.4, 6.6),
    v(-1.8, 12.0, 4.6),
    v(-1.0, 10.9, 3.4),
    v(-0.2, 10.0, 4.2),
    v(0.2, 10.4, 5.6),
];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1097;
    let dd = 25.0;
    let (_, top_, _) = base_dims(dd);
    let h = cfg.vox(cfg.pick(0.075, 0.085));
    let g = top_ + 0.15;
    let ss = lion::skeleton(g);
    let mut rng = Rng::new(seed);
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    // ---- lion torso
    ops.push(add(Ellipsoid(v(0.0, -1.0, g + 8.5), v(2.25, 3.6, 2.4), rot(-3.0, 0.0, 0.0)), 0.0));
    ops.push(add(Ellipsoid(v(0.0, -3.6, g + 7.8), v(1.9, 1.7, 2.2), M3::ID), 0.9));
    ops.push(add(Ellipsoid(v(0.0, 2.6, g + 8.9), v(1.75, 2.6, 1.75), M3::ID), 0.9));
    ops.push(add(Ellipsoid(v(0.0, 5.6, g + 9.0), v(2.0, 2.0, 1.9), rot(-8.0, 0.0, 0.0)), 0.9));
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(v(sx * 1.4, -3.0, g + 9.2), v(0.8, 1.5, 1.8), rot(-30.0, sx * 10.0, 0.0)), 1.0));
        ops.push(add(Ellipsoid(v(sx * 1.75, -3.3, g + 7.2), v(0.9, 1.3, 1.7), rot(20.0, 0.0, 0.0)), 0.6));
        ops.push(add(Ellipsoid(v(sx * 1.45, 5.2, g + 7.2), v(1.15, 2.4, 2.4), rot(22.0, 0.0, 0.0)), 0.8));
    }
    for key in ["rf", "lf"] {
        let jl = ss.leg(key);
        ops.extend(wolf::foreleg_ops(cfg, jl));
        let [_, el, wr, _] = *jl;
        let mut fwd = v(1.0, 0.0, 0.0).cross((wr - el).unit()).unit();
        if fwd[1] > 0.0 {
            fwd = -fwd;
        }
        ops.push(add(bugbear::seg_ell(el, wr, 0.3, v(1.0, 1.05, 1.5), fwd * 0.15, fwd), 0.4));
        ops.push(add(Cone(el, wr, 0.95, 0.72), 0.35));
    }
    for key in ["lh", "rh"] {
        ops.extend(wolf::hindleg_ops(cfg, ss.leg(key)));
        let (hp, st) = (ss.leg(key)[0], ss.leg(key)[1]);
        ops.push(add(bugbear::seg_ell(hp, st, 0.55, v(1.15, 1.3, 1.8), v(0.0, 0.0, 0.0), v(0.0, -1.0, 0.0)), 0.6));
    }
    for (sx, kf, kh) in [(-1.0, "rf", "rh"), (1.0, "lf", "lh")] {
        // muscle definition
        let (sh, el) = (ss.leg(kf)[0], ss.leg(kf)[1]);
        let (hp, st) = (ss.leg(kh)[0], ss.leg(kh)[1]);
        ops.push(add(Ellipsoid(sh + v(sx * 0.35, 0.6, 0.6), v(0.55, 1.4, 0.9), rot(-35.0, 0.0, 0.0)), 0.5)); // scapula ridge
        ops.push(add(Ellipsoid((sh + (el - sh) * 0.45) + v(sx * 0.25, 0.55, 0.0), v(0.75, 0.75, 1.3), M3::ID), 0.45)); // triceps
        ops.push(add(Ellipsoid((sh + (el - sh) * 0.35) + v(sx * 0.2, -0.6, 0.2), v(0.6, 0.6, 1.1), M3::ID), 0.45)); // biceps / chest
        ops.push(add(Ellipsoid((hp + (st - hp) * 0.4) + v(sx * 0.45, 0.6, 0.0), v(0.8, 1.0, 1.6), rot(25.0, 0.0, 0.0)), 0.5)); // biceps femoris
        ops.push(add(Ellipsoid((hp + (st - hp) * 0.35) + v(sx * 0.4, -0.8, 0.2), v(0.7, 0.8, 1.4), rot(-20.0, 0.0, 0.0)), 0.5));
        // quadriceps
    }
    let paws = vec![
        ("rf", v(0.0, -1.0, 0.0), v(0.0, 0.0, 1.0), true, -1.0, false, 1.2),
        ("lh", v(0.0, -1.0, 0.0), v(0.0, 0.0, 1.0), false, 1.0, false, 1.1),
        ("rh", v(0.0, -1.0, 0.0), v(0.0, 0.0, 1.0), false, -1.0, false, 1.1),
        ("lf", v(0.0, 0.34, -0.94), v(0.0, -0.94, -0.34), true, 1.0, true, 1.15),
    ];
    for (key, f_, u_, front, side, pads, sc) in paws.iter().copied() {
        let foot = ss.leg(key)[3];
        let c = if key == "lf" { foot + v(0.0, 0.45, -0.35) } else { v(foot[0], foot[1] - 0.2, g - 0.1) };
        let [b, d] = wolf::paw_ops(cfg, c, f_, u_, sc, front, side, pads);
        ops.extend(b);
        det.extend(d);
    }
    let (tpts, tu) = catmull(&TAIL.iter().copied().map(|V3([x, y, z])| v(x, y, g + z)).collect::<Vec<_>>(), 200);
    let tr = |q: f64| 0.8 - 0.42 * q;
    for i in 0..tpts.len() - 1 {
        ops.push(add(Cone(tpts[i], tpts[i + 1], cfg.r_haft(tr(tu[i])), cfg.r_haft(tr(tu[i + 1]))), if i != 0 { 0.15 } else { 0.6 }));
    }
    // ---- the woman's upper body rising from the lion's shoulders
    let pose = human::Pose {
        scale: 0.62,
        pelvis: v(0.0, -3.6, g + 10.9),
        pelvis_rot: [-6.0, 0.0, 0.0],
        chest_rot: [-4.0, 0.0, 12.0],
        head_rot: [4.0, 0.0, -14.0],
        span_mul: 0.88,
        head_scale: 1.05,
        torso_mul: 1.18,
        ankle: [v(-1.0, -3.6, g + 5.0), v(1.0, -3.6, g + 5.0)],
        hand: [v(-3.0, -5.4, g + 18.4), v(2.4, -8.0, g + 14.4)],
        elbow_pole: [v(-1.0, 0.3, -0.5), v(0.8, 0.0, -1.0)],
        ..Default::default()
    };
    let jj = human::solve_pose(&pose);
    let s = jj.s;
    let (rc, rp) = (jj.rc, jj.rp);
    ops.extend(human::torso_ops(&jj, -0.6, 0.9));
    ops.push(add(Ellipsoid(jj.pelvis + v(0.0, 0.3, -0.9), v(2.4, 2.4, 2.2) * s, rp), 0.9)); // hips into the shoulders
    ops.push(add(Ellipsoid(jj.pelvis + v(0.0, 0.6, -2.0), v(2.0, 2.2, 1.6), M3::ID), 1.0)); // a broad blend down into the lion's chest
    for sx in [-1.0, 1.0] {
        ops.extend(human::arm_ops(&jj, sx, 0.82, true));
    }
    let (hb, hd) = human::head_ops(cfg, &jj, false, false, 0.86, false);
    let pt = |q: V3| jj.head + jj.rh * (q * jj.hs);
    ops.extend(hb);
    det.extend(hd);
    let hc = jj.hand[0];
    let dax = v(0.2, -0.5, 1.0).unit();
    let [fb, fd] = human::fist_ops(cfg, hc, dax, v(-1.0, 0.2, 0.0).unit(), s, 0.45 * s);
    ops.extend(fb);
    det.extend(fd);
    // a curved dagger: wrapped grip, swept guard, a curving blade and a disc pommel
    let flat = v(1.0, 0.0, 0.2).unit();
    let flat = (flat - dax * flat.dot(dax)).unit();
    let wd = flat.cross(dax);
    let g0 = hc + dax * 0.62;
    let bl = 3.4;
    let bpts = vec![g0 + dax * 0.05, g0 + dax * bl * 0.4 + wd * 0.18, g0 + dax * bl * 0.78 + wd * 0.5, g0 + dax * bl + wd * 0.95];
    ops.push(add(Cone(hc - dax * 0.6, g0, cfg.r_haft(0.28), cfg.r_haft(0.3)), 0.0));
    ops.push(add(human::Blade::new(&bpts, &[0.42, 0.4, 0.3, 0.0], cfg.pick(0.5, 0.8), flat, None), 0.05));
    ops.push(add(Cone(g0 - wd * 0.75 + dax * 0.15, g0 + wd * 0.75 - dax * 0.1, cfg.r_feature(0.24), cfg.r_feature(0.24)), 0.06)); // swept guard
    ops.push(add(Ellipsoid(hc - dax * 0.75, v(0.45, 0.45, 0.22), frame_z_(dax)), 0.06)); // disc pommel

    // the beckoning left hand: palm up, index finger crooked toward her, the rest curled
    let lh = jj.hand[1];
    let fwd = v(0.1, -0.7, 0.5).unit();
    let up = (v(0.0, 0.3, 1.0) - fwd * v(0.0, 0.3, 1.0).dot(fwd)).unit();
    let sd = up.cross(fwd);
    let fr_ = cfg.pick(0.19, 0.27);
    ops.push(add(Ellipsoid(lh, v(0.55, 0.62, 0.24), M3([sd, fwd, up])), 0.12)); // palm
    for (j, x) in [-0.33, -0.11, 0.11, 0.33].into_iter().enumerate() {
        let k0 = lh + fwd * 0.55 + sd * x;
        if j == 3 {
            // the index (outer) finger: extended, crooked up at the tip
            let k1 = k0 + fwd * 0.55 + up * 0.1;
            let k2 = k1 + fwd * 0.3 + up * 0.38;
            let k3 = k2 - fwd * 0.15 + up * 0.28;
            for (q0, q1) in [(k0, k1), (k1, k2), (k2, k3)] {
                ops.push(add(Cone(q0, q1, fr_, fr_ * 0.95), 0.05));
            }
        } else {
            let k1 = k0 + fwd * 0.35 + up * 0.25;
            let k2 = k1 - fwd * 0.18 + up * 0.22;
            ops.push(add(Cone(k0, k1, fr_, fr_), 0.05));
            ops.push(add(Cone(k1, k2, fr_, fr_ * 0.95), 0.05));
        }
    }
    let t0 = lh - sd * 0.5 + fwd * 0.1;
    ops.push(add(Cone(t0, t0 + fwd * 0.45 - sd * 0.15 + up * 0.25, fr_ * 1.1, fr_), 0.06)); // thumb

    // long hair down her back, in heavy locks
    let (rh, hs) = (jj.rh, jj.hs);
    let mut hair = Vec::new();
    hair.push(add(Ellipsoid(pt(v(0.0, 0.4, 0.55)), v(1.98, 2.2, 1.95) * hs, rh), 0.25)); // close hair cap
    for j in 0..12 {
        // separate locks falling down her back, each wavy
        let a = -1.25 + 2.5 * j as f64 / 11.0;
        let root = pt(v(1.75 * a.sin(), 1.0 + 0.2 * a.cos(), 0.7 - 0.35 * a.abs()));
        let ln = 4.6 + rng.uniform(0.0, 1.4);
        let end = root + v(0.7 * a.sin(), 1.5 + rng.uniform(0.0, 0.6), -ln);
        let mid = root + v(0.4 * a.sin() + rng.uniform(-0.25, 0.25), 1.5, -ln * 0.4);
        hair.extend(parts::bezier_tube_ops(root, mid, end, cfg.pick(0.3, 0.38), cfg.pick(0.17, 0.3), 10, cfg.pick(0.1, 0.18)));
    }
    ops.extend(hair);
    let mut f = Field::from_ops(&ops, h, 1.4);
    // ---- coat: short and sleek, fine noise
    let n1 = Arc::new(Noise3::new(1.6, seed));
    f.map(|p, d| {
        let band = d.abs() < 0.5;
        let [xb, yb, zb] = p.0;
        let lionish = zb < g + 10.6 || yb > -2.0;
        if band {
            d + (if lionish { cfg.pick(0.035, 0.05) * n1.at(v(xb, yb, zb)) } else { 0.0 })
        } else {
            d
        }
    });
    f.apply_each(&det);
    // ---- claws unsheathed on the raised forepaw
    let foot = ss.lf[3];
    let cpaw = foot + v(0.0, 0.45, -0.35);
    let mp = canine::paw_frame(v(0.0, 0.34, -0.94), v(0.0, -0.94, -0.34));
    let pp_ = |q: V3| cpaw + mp * q * 1.15;
    for (x, y) in [-0.47, -0.16, 0.16, 0.47].into_iter().zip([0.6, 0.9, 0.9, 0.6]) {
        let (a0, a1, a2) = (pp_(v(x, y + 0.25, 0.4)), pp_(v(x * 1.05, y + 0.65, 0.3)), pp_(v(x * 1.08, y + 0.9, -0.05)));
        f.add(Cone(a0, a1, 0.17, 0.13), 0.04);
        f.add(Cone(a1, a2, 0.13, 0.08), 0.03); // hooked
    }
    // ---- tail tuft
    let tip = tpts[tpts.len() - 1];
    let td = (tpts[tpts.len() - 1] - tpts[tpts.len() - 6]).unit();
    f.add(Ellipsoid(tip + td * 0.7, v(0.8, 0.8, 1.15), frame_z_(td)), 0.3); // a flame-shaped tuft
    for _ in 0..cfg.pick(16.0, 0.0) as usize {
        // its hair locks (FDM: the solid tuft only), short and dense, twisting to a point
        let d = (td * 1.4 + V3(std::array::from_fn(|_| rng.normal(0.0, 1.0))) * 0.35).unit();
        let l = rng.uniform(0.9, 1.5);
        let q0 = tip + td * 0.5 + V3(std::array::from_fn(|_| rng.normal(0.0, 1.0))) * 0.2;
        f.apply_ops(&parts::bezier_tube_ops(
            q0,
            q0 + d * l * 0.6,
            q0 + (d + td).unit() * l + td.cross(d) * 0.25,
            cfg.pick(0.32, 0.4),
            cfg.pick(0.17, 0.3),
            5,
            0.15,
        ));
    }
    // ---- adornments: coin belt at the join, sash, arm rings, circlet; face
    let pc = jj.pelvis + rp * v(0.0, 0.0, 0.4) * s;
    for (row, (dz, n_r)) in [(-0.25, 20), (-0.9, 24)].into_iter().enumerate() {
        // a fur ruff in two overlapping rows where she grows out of the lion
        for j in 0..n_r {
            let a = 2.0 * PI * (j as f64 + 0.5 * row as f64) / n_r as f64;
            let rad_ = rp * v(a.sin(), -a.cos(), 0.0);
            let q = jj.pelvis + rp * v(0.0, 0.0, dz) * s + rad_ * (2.0 * s + 0.15 * row as f64);
            f.add(Cone(q, q + rad_ * 0.45 + v(0.0, 0.0, -0.55 - 0.15 * ((j + row) % 3) as f64), 0.34, 0.17), 0.25);
        }
    }
    f.add(Ring(pc, (rp * v(0.0, 0.0, 1.0)).unit(), 2.0 * s + 0.2, cfg.r_feature(0.3)), 0.1);
    for j in 0..10 {
        let a = -PI * 0.9 + j as f64 * PI * 1.8 / 9.0;
        let q = pc + rp * v(a.sin() * (2.0 * s + 0.35), -a.cos() * (2.0 * s + 0.35), -0.35);
        f.add(Sphere(q, cfg.r_feature(0.3)), 0.05); // hanging coins
    }
    let pc = |q: V3| jj.chest + rc * (q * s);
    f.add(Cone(pc(v(-2.6, -1.8, 2.0)), pc(v(2.4, -2.1, -1.8)), 0.5, 0.45), 0.25); // draped sash
    f.add(Ellipsoid(pc(v(0.0, -0.5, 0.3)), v(2.6, 1.95, 1.6) * s, rc), 0.4); // bust wrap
    for sx in [-1.0, 1.0] {
        let (el, sh) = (jj.elbow[usize::from(sx > 0.0)], jj.sh[usize::from(sx > 0.0)]);
        f.add(Ring(sh + (el - sh) * 0.6, (el - sh).unit(), 0.55 * s + 0.15, cfg.r_feature(0.27)), 0.05);
    }
    let circ = (0..20)
        .map(|i| 2.0 * PI * i as f64 / 20.0)
        .map(|a| f.surface_point(pt(v(0.0, 0.15, 1.05 - 0.3 * a.cos())), rh * v(a.sin(), -a.cos(), 0.0), 4.0))
        .collect::<Vec<_>>();
    for i in 0..circ.len() {
        // a fine circlet hugging the brow
        if let (Some(q0), Some(q1)) = (circ[i], circ[(i + 1) % circ.len()]) {
            f.add(Cone(q0, q1, 0.16, 0.16), 0.04);
        }
    }
    if let Some(q) = circ[0] {
        f.add(Ellipsoid(q + rh * v(0.0, -0.08, 0.05), v(0.24, 0.12, 0.3), rh), 0.04);
        // its jewel
    }
    f.sub(Cone(pt(v(0.0, -1.5, 2.2)), pt(v(0.0, 1.2, 2.15)), 0.12, 0.1), 0.04); // centre parting
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(pt(v(sx * 0.85, -1.7, -0.3)), v(0.4, 0.3, 0.24) * hs, rh), 0.12); // cheekbones
        f.add(Cone(pt(v(sx * 0.25, -2.0, 0.42)), pt(v(sx * 1.0, -1.88, 0.55)), 0.08, 0.06), 0.05);
        // arched brows
    }
    f.add(Ellipsoid(pt(v(0.0, -1.85, -1.95)), v(0.42, 0.36, 0.34) * hs, rh), 0.15); // neat chin
    f.map(|p, d| d.max(top_ - 0.6 - p[2]));
    let top = f.surface_point(jj.head, v(0.0, 0.0, 1.0), 4.0);
    let top = top.map_or((jj.crown[2] - top_) * SCALE, |top| (top[2] - top_) * SCALE); // -> info
    let m_body = f.to_solid()?;
    // ---- desert shrine: a toppled idol head, a broken pillar, coins, sand drifts
    let ic = v(-6.6, 5.6, top_ + 1.15); // a toppled idol head lying on its side, face toward -Y
    let mut gops = vec![
        add(Ellipsoid(ic, v(1.8, 2.0, 1.9), M3::ID), 0.0),
        add(Ellipsoid(ic + v(0.0, -1.55, 0.55), v(1.25, 0.55, 0.32), M3::ID), 0.3),
        add(Cone(ic + v(0.0, -1.75, 0.4), ic + v(0.0, -2.15, -0.4), 0.25, 0.4), 0.2),
        add(Ellipsoid(ic + v(0.0, -1.75, -0.85), v(0.6, 0.3, 0.2), M3::ID), 0.12),
        sub(Cone(ic + v(-0.45, -2.05, -0.85), ic + v(0.45, -2.05, -0.85), 0.07, 0.07), 0.03),
        add(Ellipsoid(ic + v(0.0, -1.2, -1.55), v(0.5, 0.5, 0.45), M3::ID), 0.25),
    ]; // brow; nose; lips; chin
    for sx in [-1.0, 1.0] {
        gops.push(sub(Ellipsoid(ic + v(sx * 0.6, -1.95, 0.05), v(0.38, 0.3, 0.24), M3::ID), 0.06)); // carved eyes
        gops.push(add(Ellipsoid(ic + v(sx * 0.6, -1.78, 0.05), v(0.24, 0.12, 0.13), M3::ID), 0.04));
    }
    gops.push(add(Ellipsoid(ic + v(0.0, -0.9, 1.25), v(1.6, 0.9, 0.35), rot(-35.0, 0.0, 0.0)), 0.2)); // headband over the brow
    for j in 0..7 {
        // pleats of a headcloth carved round the back of the head
        let a = -1.2 + 0.4 * j as f64;
        let d0 = v(a.sin(), 0.2, a.cos());
        let d1 = v(a.sin() * 1.05, 1.0, a.cos() * 0.7);
        gops.push(sub(Cone(ic + d0 * 1.95, ic + d1.unit() * 2.0, 0.13, 0.13), 0.04));
    }
    gops.push(add(Cone(v(7.0, 6.0, top_ - 0.3), v(7.0, 6.0, top_ + 4.2), 1.2, 1.15), 0.0)); // pillar stump
    gops.push(sub(Cuboid(v(7.0, 6.9, top_ + 4.9), v(2.0, 2.0, 1.0), 0.0, rot(28.0, 0.0, 0.0)), 0.1)); // broken off at a slant
    gops.push(add(Ellipsoid(v(5.0, -8.0, top_), v(2.6, 1.6, 0.5), M3::ID), 0.4));
    gops.push(add(Ellipsoid(v(-8.4, -4.0, top_), v(2.0, 1.4, 0.45), M3::ID), 0.4));
    for j in 0..cfg.pick(7.0, 0.0) as usize {
        // flutes on the pillar (FDM: plain shaft)
        let a = 2.0 * PI * j as f64 / 7.0;
        gops.push(sub(
            Cone(v(7.0 + 1.2 * a.cos(), 6.0 + 1.2 * a.sin(), top_), v(7.0 + 1.15 * a.cos(), 6.0 + 1.15 * a.sin(), top_ + 3.6), 0.2, 0.2),
            0.05,
        ));
    }
    let rr_ = cfg.pick(0.17, 0.27);
    for (cx, cy, yaw) in [(2.5, 9.0, 0.3), (-9.5, 1.0, 1.3), (9.0, -3.0, -0.5), (-2.5, -10.0, 0.1)] {
        // wind ripples in the sand
        for k in 0..4 {
            let mut pts_r = Vec::new();
            for t in linspace(-1.6, 1.6, 9) {
                let u = [t, 0.75 * k as f64 + 0.15 * (2.2 * t + k as f64).sin()];
                let (c_, s_) = (f64::cos(yaw), f64::sin(yaw));
                pts_r.push(v(cx + c_ * u[0] - s_ * u[1], cy + s_ * u[0] + c_ * u[1], top_ + 0.02));
            }
            for (q0, q1) in pts_r.windows(2).map(|w| (w[0], w[1])) {
                if q1[0].hypot(q1[1]) < 11.2 {
                    gops.push(add(Cone(q0, q1, rr_, rr_), 0.08));
                }
            }
        }
    }
    for (cx, cy, n_) in [(-3.0, 8.4, 9), (7.4, -5.8, 7), (-8.4, -5.0, 6)] {
        // coin piles: a stack and a spill
        gops.push(add(Ellipsoid(v(cx, cy, top_ + 0.15), v(1.1, 1.1, 0.45), M3::ID), 0.3));
        for k in 0..4 {
            gops.push(add(
                Cone(
                    v(cx + 0.05 * k as f64, cy, top_ + 0.35 + 0.22 * k as f64),
                    v(cx + 0.05 * k as f64, cy, top_ + 0.45 + 0.22 * k as f64),
                    0.42,
                    0.42,
                ),
                0.02,
            ));
        }
        for _ in 0..n_ {
            let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.9, 1.7));
            let q = [cx + r * a.cos(), cy + r * a.sin()];
            gops.push(add(Cone(v(q[0], q[1], top_ + 0.05), v(q[0], q[1], top_ + 0.2), 0.36, 0.36), 0.04));
        }
    }
    for _ in 0..9 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(6.0, 10.5));
        gops.push(add(Cone(v(r * a.cos(), r * a.sin(), top_ - 0.1), v(r * a.cos(), r * a.sin(), top_ + 0.25), 0.42, 0.42), 0.05));
    }
    let mut gf = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    gf.map(|p, d| d.max(top_ - 0.6 - p[2]));
    let h50 = base_dims(DIAM).1;
    let fig = gf.to_solid()?.union(&m_body).scale(SCALE, SCALE, SCALE).translate(0.0, 0.0, h50 - SCALE * top_);
    let base = textured_base(DIAM, Style::Rocky, seed, cfg)?;
    let solid = base.union(&fig);
    Ok(Built { pieces: vec![("", solid)], info: vec![("top", top)] })
}

fn frame_z_(z: V3) -> M3 {
    let z = z.unit();
    let x = (if z[2].abs() < 0.9 { v(0.3, 0.1, 1.0) } else { v(1.0, 0.0, 0.0) }).cross(z).unit();
    M3([x, z.cross(x), z])
}
