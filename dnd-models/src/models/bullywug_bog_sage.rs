//! Bullywug Bog Sage, Medium, 25 mm base: a fat old toad-mystic holding court on a giant toadstool, calling a
//! spout of bog water up out of its open left palm.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, basis, linspace, rot, v};
use crate::kits::common::{arange, grain, mushroom_sized};
use crate::kits::monster::bullywug;
use crate::kits::monster::kobold::catmull;
use crate::kits::{biped, ghoul};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Func, Op, Prim, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

/// Round leaf at c facing n: a wedge notch toward `notch`, a turned-up wavy rim, sunken radial veins.
struct LilyPad {
    c: V3,
    n: V3,
    notch: V3,
    r: f64,
    th: f64,
    curl: f64,
    veins: f64,
    seed: u64,
    wave: f64,
}

impl LilyPad {
    fn prim(self, cfg: &Cfg) -> impl Prim {
        let LilyPad { c, r: rim, th, curl, veins, wave, .. } = self;
        let m = basis(self.n, self.notch); // columns: across, toward the notch, normal
        let ph = Rng::new(self.seed).uniform(0.0, 6.28);
        let vd = cfg.pick(0.1, 0.0);
        let leaf = move |p: V3| {
            let q = m.inv(p - c);
            let r = (q[0].powi(2) + q[1].powi(2)).sqrt() + 1e-9;
            let a = q[0].atan2(q[1]); // 0 at the notch
            let t = (r / rim).clamp(0.0, 1.2);
            let z0 = curl * t.powi(4) + wave * t * t * (5.0 * a + ph).sin();
            let s = (a + PI) / (2.0 * PI) * veins;
            let dv = (s - s.round_ties_even()).abs() * 2.0 * PI / veins * r;
            let groove = vd * (-(dv / 0.13).powi(2)).exp() * ((r - 0.5) / 0.5).clamp(0.0, 1.0);
            let slab = ((q[2] - z0) - th + groove).max(-(q[2] - z0) - th) * 0.9;
            let edge = r - rim * (1.0 + 0.02 * (7.0 * a + ph).sin());
            let cut = 0.3 * (q[1] - rim * 0.15) - q[0].abs();
            let round = 0.25;
            let (u, w) = (slab + round, edge.max(cut) + round);
            (u.max(0.0).powi(2) + w.max(0.0).powi(2)).sqrt() + u.max(w).min(0.0) - round
        };
        let e = V3::splat(rim * 1.05 + th + curl + 0.3);
        Func(leaf, c - e, c + e)
    }
}

/// Open lotus: two rings of cupped petals round a seed pod.
fn lotus_ops(cfg: &Cfg, c: V3, n: V3, s: f64) -> Vec<Op> {
    let mm = basis(n, v(0.0, -1.0, 0.0));
    let mut ops = vec![add(Ellipsoid(c + mm.0[2] * 0.35 * s, v(0.8, 0.8, 0.6) * s, mm), 0.1)];
    for (cnt, lean, ln, off) in [(8, 62.0_f64, 1.45_f64, 0.0_f64), (5, 28.0, 1.3, 0.35)] {
        for i in 0..cnt {
            let a = 2.0 * PI * (i as f64 + off) / cnt as f64;
            let o = mm.0[0] * a.cos() + mm.0[1] * a.sin();
            let d = (o * lean.to_radians().sin() + mm.0[2] * lean.to_radians().cos()).unit();
            let b0 = c + mm.0[2] * 0.15 * s + o * 0.35 * s;
            let t = cfg.pick(0.34, 0.52);
            ops.push(add(
                Ellipsoid(
                    b0 + d * ln * 0.55 * s,
                    v(0.56 * s, t, ln * 0.72 * s),
                    basis(d, d.cross(o).cross(d) + V3::splat(0.0001)),
                ),
                0.06,
            ));
        }
    }
    ops
}

/// Palm-up frog hand: a cupped palm, four splayed fingers bending up at the middle joint to round pads.
/// Returns the palm centre.
fn open_hand(cfg: &Cfg, ops: &mut Vec<Op>, wrist: V3, fwd: V3, s: f64) -> V3 {
    let up = v(0.0, 0.0, 1.0);
    let fw = v(fwd[0], fwd[1], 0.0).unit();
    let sd = fw.cross(up);
    let pc = wrist + fw * 0.95 * s;
    ops.push(add(Ellipsoid(pc, v(1.1, 1.2, 0.55) * s, basis(up, fw)), 0.3));
    let r = cfg.pick(0.36, 0.52);
    for [ang, ln] in [[-82.0_f64, 1.5_f64], [-30.0, 1.9], [12.0, 2.0], [58.0, 1.7]] {
        let t = ang.to_radians();
        let d = fw * t.cos() + sd * t.sin();
        let k0 = pc + d * 0.65 * s;
        let k1 = k0 + (d * 0.95 + up * 0.12) * ln * 0.55 * s;
        let k2 = k1 + (d * 0.65 + up * 0.75) * ln * 0.5 * s;
        ops.push(add(Cone(k0, k1, r * 1.15, r), 0.15));
        ops.push(add(Cone(k1, k2, r, r * 0.92), 0.06));
        ops.push(add(Sphere(k2, r * 1.35), 0.08));
    }
    pc
}

/// Water spout standing on the palm at c: a twisting funnel with three strands wound round it, opening
/// upward into a splash crown of curling tips and drops.
fn spout_ops(cfg: &Cfg, c: V3, height: f64) -> Vec<Op> {
    let mut ops = Vec::new();
    let up = v(0.0, 0.0, 1.0);
    let r_s = cfg.pick(0.4, 0.52);
    let prof = |t: f64| 0.5 + 1.15 * t.powf(1.4);
    let pp = |t: f64| c + up * height * t + v(0.6 * (3.4 * t).sin(), 0.35 * (2.4 * t).sin(), 0.0);
    let ring = |a: f64| v(a.cos(), a.sin(), 0.0);
    let ts = linspace(0.0, 1.0, 30).collect::<Vec<_>>();
    for (a, b) in ts.windows(2).map(|w| (w[0], w[1])) {
        ops.push(add(Cone(pp(a), pp(b), prof(a), prof(b)), 0.05));
    }
    ops.push(sub(Ellipsoid(pp(1.0) + up * 1.75, v(1.35, 1.35, 1.0), M3::ID), 0.2)); // hollow of the funnel
    for j in 0..3 {
        let pts = ts
            .iter()
            .copied()
            .map(|t| pp(t) + ring(2.0 * PI * (j as f64 / 3.0 + 1.1 * t)) * (prof(t) + 0.05))
            .collect::<Vec<_>>();
        ops.extend(pts.windows(2).map(|w| (w[0], w[1])).map(|(a, b)| add(Cone(a, b, r_s, r_s), 0.22)).collect::<Vec<_>>());
    }
    let tip = cfg.pick(0.3, 0.5);
    for j in 0..7 {
        // splash crown: tapering wavelets curling outward
        let a = 2.0 * PI * j as f64 / 7.0 + 0.3;
        let h = [1.0, 1.7, 1.25][j % 3];
        let w = catmull(
            &[
                pp(1.0) + ring(a) * 1.2 + up * 0.2,
                pp(1.0) + ring(a + 0.12) * 1.6 + up * (0.4 + 0.5 * h),
                pp(1.0) + ring(a + 0.28) * 1.85 + up * (0.6 + 0.85 * h),
                pp(1.0) + ring(a + 0.4) * 2.35 + up * (0.6 + h),
            ],
            3,
        );
        let rs = linspace(0.75, tip, w.len()).collect::<Vec<_>>();
        ops.extend(
            (0..w.len() - 1)
                .map(|i| add(Cone(w[i], w[i + 1], rs[i], rs[i + 1]), if i < 3 { 0.25 } else { 0.1 }))
                .collect::<Vec<_>>(),
        );
    }
    ops
}

/// Driftwood staff: a crooked, knotted shaft, a vine with leaves winding up it, three root claws round an orb.
fn staff(cfg: &Cfg, f: &mut Field, bb: V3, tt: V3, seed: u64) {
    let d = (tt - bb).unit();
    let mm = basis(d, v(0.0, -1.0, 0.0));
    let ll = (tt - bb).len();
    let ts = linspace(0.0, 1.0, 26).collect::<Vec<_>>();
    let nz = Noise3::new(3.0, seed + 60);
    let off = |t: f64| {
        if (t - 0.56).abs() > 0.1 {
            mm.0[0] * 0.22 * (9.0 * t).sin() + mm.0[1] * 0.18 * (13.0 * t + 1.0).sin()
        } else {
            V3::default()
        }
    };
    let pts = ts.iter().copied().map(|t| bb + d * ll * t + off(t)).collect::<Vec<_>>();
    let rs = ts
        .iter()
        .copied()
        .zip(pts.iter().copied())
        .map(|(t, p)| cfg.r_haft(0.5 + 0.12 * t + 0.07 * nz.at(p)))
        .collect::<Vec<_>>();
    biped::tube(f, &pts, &rs, 0.2, false);
    for [t, a] in [[0.2_f64, 1.0_f64], [0.4, 3.6], [0.76, 5.2]] {
        // knots and a snapped twig
        let o = mm.0[0] * a.cos() + mm.0[1] * a.sin();
        let p = bb + d * ll * t;
        f.add(Ellipsoid(p + o * 0.35, v(0.5, 0.45, 0.65), basis(d, o)), 0.2);
        f.add(Cone(p + o * 0.4, p + o * 1.15 + d * 0.5, cfg.pick(0.4, 0.55), cfg.pick(0.34, 0.5)), 0.15);
    }
    let rv = cfg.pick(0.32, 0.5);
    for (t0, t1, turns) in [(0.02, 0.47, 2.6), (0.65, 0.92, 1.6)] {
        // vine, broken off where the hand grips
        let mut vv = Vec::new();
        for t in linspace(t0, t1, 44) {
            let a = 2.0 * PI * turns * (t - t0) / (t1 - t0);
            vv.push(bb + d * ll * t + off(t) + (mm.0[0] * a.cos() + mm.0[1] * a.sin()) * 0.62);
        }
        biped::tube(f, &vv, &[rv], 0.08, false);
        for i in (8..44).step_by(11) {
            let o = (vv[i] - (bb + d * (vv[i] - bb).dot(d))).unit();
            f.add(Ellipsoid(vv[i] + o * 0.5 + d * 0.2, v(0.5, cfg.pick(0.34, 0.52), 0.8), basis((o + d * 0.6).unit(), d)), 0.1);
        }
    }
    let oc = tt + d * 1.75;
    f.add(Sphere(oc, 1.6), 0.1);
    let rc = cfg.pick(0.42, 0.55);
    for j in 0..3 {
        let a = 2.0 * PI * j as f64 / 3.0 + 0.5;
        let o = mm.0[0] * a.cos() + mm.0[1] * a.sin();
        let s = d.cross(o);
        let claw = catmull(
            &[
                tt - d * 0.8 + o * 0.2,
                tt + d * 0.35 + o * 1.25,
                oc + o * 1.75 + s * 0.2,
                oc + d * 1.35 + o * 1.35 + s * 0.45,
                oc + d * 2.5 + o * 0.75 + s * 0.3,
                oc + d * 3.3 + o * 0.95 + s * -0.2,
            ],
            5,
        );
        biped::tube(f, &claw, &linspace(rc * 1.35, rc * 0.85, claw.len()).collect::<Vec<_>>(), 0.12, false);
    }
}

/// Giant toadstool seat at c (x, y): a swelling, skirted stem and a broad cap with gills and flat warts.
fn toadstool_ops(cfg: &Cfg, [x, y]: [f64; 2], hh: f64) -> Vec<Op> {
    let z0 = hh + 3.7;
    let cc = v(x, y, z0);
    let (rr, top) = (5.0, 2.7);
    let ng = cfg.pick(30.0, 16.0);
    let gd = cfg.pick(0.35, 0.3);
    let cap = move |p: V3| {
        let (dx, dy, dz) = (p[0] - x, p[1] - y, p[2] - z0);
        let r = (dx * dx + dy * dy).sqrt() + 1e-09;
        let a = dy.atan2(dx);
        let q = ((r / rr).powi(2) + (dz / top).powi(2)).sqrt();
        let up = (q - 1.0) * top * 0.85;
        let gill = gd * (0.5 + 0.5 * (ng * a).cos()) * ((r - 1.9) / 0.8).clamp(0.0, 1.0) * ((rr - 0.4 - r) / 0.4).clamp(0.0, 1.0);
        let lo = -(dz - gill + 0.12 * (rr - r)) * 0.8;
        smax(up, lo, 0.4)
    };
    let e = v(rr + 0.4, rr + 0.4, top + 0.8);
    // skirt ring
    let mut ops = vec![
        add(Cone(v(x, y, hh - 0.2), v(x, y, z0 + 0.6), 2.3, 1.75), 0.0),
        add(Ellipsoid(v(x, y, hh + 0.1), v(2.9, 2.9, 1.0), M3::ID), 0.6),
        add(Ellipsoid(v(x, y, hh + 2.2), v(2.35, 2.35, 0.55), M3::ID), 0.15),
        add(Func(cap, cc - e, cc + e), 0.15),
    ];
    let mut rng = Rng::new(4);
    for i in 0..26 {
        let (a, t) = (i as f64 * 2.399, ((i as f64 + 3.0) / 29.0).sqrt() * 0.97);
        let n = v(a.cos() * t, a.sin() * t, (1.0 - t * t).sqrt());
        let r = rng.uniform(0.4, 0.75);
        ops.push(add(
            Ellipsoid(
                cc + v(n[0] * rr, n[1] * rr, n[2] * top),
                v(r, r, 0.35),
                basis(v(n[0] / rr, n[1] / rr, n[2] / top).unit(), v(0.3, 0.2, 1.0)),
            ),
            0.08,
        ));
    }
    ops
}

/// Small frog sitting up and looking at the sage. Local frame: faces -Y.
fn small_frog_ops(cfg: &Cfg, c: V3, yaw: f64, s: f64) -> Vec<Op> {
    let rr = rot(0.0, 0.0, yaw);
    let pp = |q: V3| c + rr * q * s;
    let ee = |q: V3, rad: V3, rx: f64, rz: f64| Ellipsoid(pp(q), rad * s, rr * rot(rx, 0.0, rz));
    let mut ops = vec![
        add(ee(v(0.0, 0.3, 0.95), v(0.95, 1.4, 0.9), -38.0, 0.0), 0.0),
        add(ee(v(0.0, -0.75, 1.75), v(0.95, 0.95, 0.6), -15.0, 0.0), 0.25),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(Sphere(pp(v(sx * 0.6, -0.6, 2.2)), 0.4 * s), 0.1));
        ops.push(add(ee(v(sx * 1.05, 0.7, 0.6), v(0.5, 1.05, 0.6), 0.0, sx * 25.0), 0.15));
        ops.push(add(ee(v(sx * 1.3, -0.1, 0.2), v(0.45, 0.95, 0.35), 0.0, sx * -20.0), 0.12));
        ops.push(add(
            Cone(pp(v(sx * 0.6, -0.6, 1.0)), pp(v(sx * 0.8, -1.2, 0.2)), cfg.pick(0.34, 0.5), cfg.pick(0.34, 0.5)),
            0.12,
        ));
    }
    ops
}

/// Points down the outside of f from the first ray: (x, y) = axis + dir * radius, the radius never shrinking,
/// so the strand hangs off the widest point above it.
fn drape(f: &Field, axis: [f64; 2], (ang, z0): (f64, f64), z1: f64, r_out: f64, grow: f64) -> Vec<V3> {
    let d = v(ang.cos(), ang.sin(), 0.0);
    let mut rad: Option<f64> = None;
    let down = (0..).map(|i| z0 - 0.55 * i as f64).take_while(|&z| z > z1 - 1e-6);
    let hang = down.map(|z| {
        let c = v(axis[0], axis[1], z);
        let r = f.surface_point(c, d, 6.5).map_or(0.0, |p| (p - c).dot(d)) + r_out;
        let r = rad.map_or(r, |rad| (rad + grow * 0.3).max(r));
        rad = Some(r);
        c + d * r
    });
    hang.collect()
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 23;
    let mut rng = Rng::new(seed);
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let g = hh + 0.05;
    let zz = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 30.5), cfg.vox(cfg.pick(0.112, 0.116)));
    let n1 = Arc::new(Noise3::new(0.9, seed + 1));
    let skin = grain([(0.035, &n1)]);
    let aa = 0.04;
    // trunk: a great belly slumped on the thighs
    let hc = zz(0.0, -1.0, 16.6);
    let mut ops = vec![
        add(Displace(Ellipsoid(zz(0.0, 1.6, 7.9), v(3.3, 2.8, 2.1), M3::ID), skin.clone(), aa), 0.0),
        add(Displace(Ellipsoid(zz(0.0, -0.6, 9.7), v(3.75, 3.5, 3.1), rot(-8.0, 0.0, 0.0)), skin.clone(), aa), 1.0),
        add(Displace(Ellipsoid(zz(0.0, 0.1, 12.8), v(3.5, 2.6, 2.4), M3::ID), skin.clone(), aa), 1.0),
        add(Displace(Ellipsoid(zz(0.0, 1.4, 13.5), v(3.0, 1.6, 2.0), rot(-18.0, 0.0, 0.0)), skin.clone(), aa), 0.7),
    ];
    // without limbs: the mantle hangs on this
    let mut trunk = Field::new(v(-7.0, -7.0, hh + 4.0), v(7.0, 7.0, hh + 17.0), 0.2);
    trunk.apply_ops(&ops);
    let sh = |sx: f64| zz(sx * 3.3, 0.2, 13.7);
    for sx in [-1.0, 1.0] {
        ops.push(add(Displace(Sphere(sh(sx), 1.15), skin.clone(), aa), 0.6));
        ops.extend(bullywug::leg_ops(
            cfg,
            zz(sx * 2.7, 0.9, 7.6),
            zz(sx * 5.1, -3.5, 7.7),
            zz(sx * 4.6, -2.7, 1.4),
            skin.clone(),
            aa,
        ));
        bullywug::webbed_foot(cfg, &mut ops, zz(sx * 4.6, -2.7, 1.4), v(sx * 0.3, -1.0, 0.0), g, 1.05);
    }
    ops.extend(bullywug::head_ops(hc, skin.clone(), aa));
    // arms: right on the staff, left held out palm up
    let bb = zz(-8.3, -2.9, -0.2);
    let tt = bb + v(0.05, -0.04, 1.0).unit() * 22.6;
    let d_sp = (tt - bb).unit();
    let grip_c = bb + d_sp * 22.6 * 0.56;
    let o_r = (v(0.35, 1.0, 0.0) - d_sp * v(0.35, 1.0, 0.0).dot(d_sp)).unit();
    let rh = 0.58;
    let el_r = zz(-6.3, 1.6, 10.6);
    let wr_r = grip_c + o_r * (rh + 0.9) - d_sp * 0.3;
    ops.extend(bullywug::arm_ops(cfg, sh(-1.0), el_r, wr_r, skin.clone(), aa));
    let (el_l, wr_l) = (zz(6.3, 0.6, 10.7), zz(7.1, -3.0, 12.4));
    ops.extend(bullywug::arm_ops(cfg, sh(1.0), el_l, wr_l, skin.clone(), aa));
    let palm = open_hand(cfg, &mut ops, wr_l, v(0.12, -1.0, 0.0), 1.15);
    f.apply_ops(&ops);
    // head, glands, skin
    let marks = bullywug::head_details(cfg, &mut f, hc);
    let mut glands = Vec::new();
    for sx in [-1.0, 1.0] {
        let nq = v(sx * 0.95, 0.75, 0.3).unit();
        if let Some(q) = f.surface_point(hc + v(sx * 0.8, 1.0, 0.3), nq, 6.0) {
            let lg = v(sx * 0.3, 1.0, -0.55);
            let lg = (lg - nq * lg.dot(nq)).unit();
            let mm = M3([lg, nq.cross(lg), nq]);
            f.add(Ellipsoid(q - nq * 0.18, v(1.7, 0.8, 0.55), mm), 0.35);
            glands.push((q - nq * 0.18, v(1.7, 0.8, 0.55), mm));
        }
    }
    let belt_c = zz(0.0, 0.2, 7.75);
    let belt = biped::rays_points(
        &f,
        &arange(180.0, 361.0, 9.0)
            .map(f64::to_radians)
            .map(|a| (belt_c + v(0.0, 0.0, 0.35 * a.sin()), v(a.cos(), a.sin(), 0.0)))
            .collect::<Vec<_>>(),
        -0.05,
        4.6,
    );
    let belt = belt.into_iter().map(|(p, _)| p).collect::<Vec<_>>();
    bullywug::toad_skin(cfg, &mut f, hh, hc, &marks, &glands, seed, &belt);
    // moss beard from the chin down the belly
    let rb = cfg.pick(0.4, 0.55);
    let bd = v(0.0, -1.0, 0.0);
    let mut beard = Vec::new(); // applied together, so that no strand is laid on top of the one before it
    for (i, x) in linspace(-1.9, 1.9, cfg.choose(6, 4)).enumerate() {
        let (zt, zb) = (14.75 + 0.12 * x * x, 8.7 + 0.85 * x.abs() + rng.uniform(-0.3, 0.3));
        let (mut pts, mut y): (Vec<V3>, _) = (Vec::new(), None);
        for z in arange(zt, zb, -0.5).collect::<Vec<_>>() {
            let t = (zt - z) / (zt - zb);
            let xx = x * (1.0 - 0.3 * t) + 0.2 * (4.5 * t + i as f64 * 1.7).sin();
            let Some(p) = f.surface_point(zz(xx, 0.0, z), bd, 8.0) else { continue };
            let lift = 0.2 + 0.35 * (i % 2) as f64; // every other strand stands proud
            let at = y.map_or(p[1] - lift, |y: f64| (p[1] - lift).min(y + 0.35));
            y = Some(at);
            pts.push(v(xx, at, hh + z));
        }
        let last = pts.len() - 1;
        pts[last] = pts[last] + v(0.25 * (-1.0_f64).powf(i as f64), -0.1, 0.0); // wispy tip
        let n = pts.len();
        let rs = (0..n).map(|j| (rb * (1.0 - 0.35 * j as f64 / n as f64)).max(cfg.r_feature(0.3))).collect::<Vec<_>>();
        beard.extend((0..n - 1).map(|j| add(Cone(pts[j], pts[j + 1], rs[j], rs[j + 1]), 0.08)).collect::<Vec<_>>());
        beard.extend(
            (0..n - 1)
                .map(|j| add(Cone(pts[j] + v(0.0, 0.8, 0.0), pts[j + 1] + v(0.0, 0.8, 0.0), 0.5, 0.5), 0.05))
                .collect::<Vec<_>>(),
        );
    }
    f.apply_ops(&beard);
    // belt, loincloth
    if cfg.fdm {
        biped::tube(&mut f, &belt, &[0.55], 0.06, false);
    } else {
        f.apply_ops(&biped::rope_ops(&belt, 0.4, 3.2));
    }
    let ft = f.surface_point(belt_c + v(0.0, 0.0, -0.2), bd, 5.0).ok_or("no skin where ft belongs")?;
    f.add(
        ghoul::flap(
            ft + v(0.0, 0.1, 0.0),
            v(1.0, 0.0, 0.0),
            bd,
            (5.3, 1.5, 1.9),
            cfg.pick(1.0, 1.2),
            (cfg.pick(0.34, 0.22), 2.6),
            seed + 7,
            ghoul::Hang { cup: 0.1, lean: -0.12, jag: cfg.pick(0.5, 0.2) },
        ),
        0.15,
    );
    // reed mantle: two tiers of ragged strips over the back, each strip a little proud of or under its neighbour
    let ax = [0.0, 0.2];
    let mut mantle = Vec::new();
    for (tier, (z0, z1, n, off)) in [(11.8, 5.9, 13, 0.3), (14.6, 9.2, 12, 0.5)].into_iter().enumerate() {
        let a0 = 24 - 6 * tier;
        for i in 0..n {
            let ang = (a0 as f64 + (180.0 - 2.0 * a0 as f64) * i as f64 / (n as f64 - 1.0) + rng.uniform(-2.5, 2.5)).to_radians();
            let pts = drape(
                &trunk,
                ax,
                (ang, hh + z0),
                hh + z1 + rng.uniform(-0.9, 0.9),
                off + (if i % 2 == 1 { 0.32 } else { 0.0 }),
                0.3 + 0.25 * tier as f64,
            );
            let sd = v(-ang.sin(), ang.cos(), 0.0) * rng.uniform(-0.5, 0.5); // tips splay sideways
            let m = pts.len();
            let pts = pts.iter().copied().enumerate().map(|(k, p)| p + sd * (k as f64 / m as f64).powi(2)).collect::<Vec<_>>();
            for k in 0..m - 1 {
                let w = [0.0, 1.0]
                    .into_iter()
                    .map(|e| (0.72 * (1.0 - 0.55 * ((k as f64 + e) / m as f64).powi(3))).max(cfg.r_feature(0.4)))
                    .collect::<Vec<_>>();
                mantle.push(add(Cone(pts[k], pts[k + 1], w[0], w[1]), 0.04));
                let ins = v(ax[0] - pts[k][0], ax[1] - pts[k][1], 0.0);
                let ins = ins.unit() * 0.95;
                if k < m - 3 {
                    mantle.push(add(Cone(pts[k] + ins, pts[k + 1] + ins, 0.85, 0.85), 0.1)); // solid backing
                }
            }
        }
    }
    f.apply_ops(&mantle);
    let collar = biped::rays_points(
        &f,
        &arange(-4.0, 185.0, 9.0)
            .map(f64::to_radians)
            .map(|a| (zz(0.0, 0.2, 14.35), v(a.cos(), a.sin(), 0.0)))
            .collect::<Vec<_>>(),
        0.05,
        6.5,
    )
    .into_iter()
    .map(|(p, _)| p)
    .collect::<Vec<_>>();
    if cfg.fdm {
        biped::tube(&mut f, &collar, &[0.6], 0.1, false);
    } else {
        f.apply_ops(&biped::rope_ops(&collar, 0.5, 3.0));
    }
    // staff and hands
    staff(cfg, &mut f, bb, tt, seed);
    f.apply_ops(&biped::grip_ops(cfg, grip_c, d_sp, o_r, rh, 1.2, 4, None));
    f.apply_ops(&spout_ops(cfg, palm + v(0.3, -0.1, 0.35), 4.9));
    // lily-pad hat tipped back on the crown, lotus on it
    let nh = v(0.14, 0.4, 0.9).unit();
    let hat = hc + v(0.1, 1.5, 2.55);
    let th = cfg.pick(0.42, 0.58);
    f.add(Ellipsoid(hat - nh * 0.7, v(2.3, 2.3, 0.9), basis(nh, v(0.0, -1.0, 0.0))), 0.3);
    f.add(
        LilyPad { c: hat, n: nh, notch: v(0.75, -1.0, 0.0), r: 4.7, th, curl: 0.75, veins: 13.0, seed, wave: 0.12 }.prim(cfg),
        0.15,
    );
    f.apply_ops(&lotus_ops(cfg, hat + nh * th + v(-1.0, 0.1, 0.0), nh, 1.15));
    let crown = marks[0].iter().map(|e| e[2]).fold(f64::MIN, f64::max) + 0.95 - hh;
    // ground
    let mut gops = toadstool_ops(cfg, [0.0, 2.7], hh);
    gops.extend(bullywug::reed_clump_ops(cfg, [-7.0, 6.2], hh, seed));
    let pad = zz(0.2, -8.3, 0.25);
    gops.push(add(
        LilyPad {
            c: pad,
            n: UP,
            notch: v(0.8, -0.6, 0.0),
            r: 2.6,
            th: cfg.pick(0.5, 0.6),
            curl: 0.15,
            veins: 11.0,
            seed: seed + 3,
            wave: 0.05,
        }
        .prim(cfg),
        0.0,
    ));
    gops.extend(small_frog_ops(cfg, pad + v(0.0, 0.1, cfg.pick(0.4, 0.5)), 158.0, 1.0));
    for [x, y, s, tl] in [[7.6, 4.6, 1.5, 0.1], [8.6, 2.2, 1.05, 0.2]] {
        gops.extend(mushroom_sized(cfg, zz(x, y, -0.1), v(tl, -0.05, 1.0), s, 1.0, 1.5));
    }
    for (x, y, r) in
        [(-9.4, -5.0, 0.8), (9.6, -4.6, 0.7), (1.6, 10.0, 0.75), (6.0, 7.9, 0.6), (-3.4, -9.6, 0.55), (4.0, 9.2, 0.45)]
    {
        gops.push(add(Ellipsoid(zz(x, y, -0.1), v(r, r * 0.85, r * 0.65), rot(0.0, 0.0, x * 13.0)), 0.2));
    }
    let mut gf = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 12.0), cfg.vox(cfg.pick(0.112, 0.116)));
    gf.apply_ops(&gops);
    let ([_, _, tall], [_, _, low]) = (f.n, gf.n); // same lattice as the figure: join them as fields
    for (up, ground) in f.d.chunks_mut(tall).zip(gf.d.chunks(low)) {
        up.iter_mut().zip(ground).for_each(|(a, b)| *a = a.min(*b));
    }
    f.map(|_, d| d - cfg.pick(0.0, 0.06)); // FDM: grow the skin a little for the thinnest edges
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    f.fill_voids();
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&f.to_solid()?), &[("crown", crown)])
}
