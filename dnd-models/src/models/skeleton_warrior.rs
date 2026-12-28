//! Skeleton Warrior (#63), Medium, 25 mm base: on guard in a fencer's crouch, left foot forward and flat, right
//! foot back on the ball with the heel raised, knees flexed, pelvis turned a little to the left and the chest
//! counter-turned, a rusty notched arming sword raised in the right hand and a broken round shield held across the
//! body on the left forearm.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, UP, V3, basis, frame, linspace, modulo, rot, v};
use crate::kits::anatomy::{arm, field_round, foot_ops, grip, leg, pitted, trunk};
use crate::kits::common::{grain};
use crate::kits::monster::undead::{ik, rf};
use crate::kits::parts::{Panel, membrane, polyline};
use crate::kits::skeleton::shoulder;
use crate::kits::undead::{even, spline};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Local, Op, Prim, Sphere, Tube, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

const BLADE: f64 = 10.0;
/// Round shield board turned by `m`: radius r, thickness t, its front face domed.
struct Board {
    c: V3,
    m: M3,
    r: f64,
    t: f64,
    dome: f64,
}

impl Prim for Board {
    fn bbox(&self) -> (V3, V3) {
        let r = V3::splat(self.r + self.t + self.dome);
        (self.c - r, self.c + r)
    }
    fn at(&self, p: V3) -> f64 {
        let q = self.m.inv(p - self.c);
        let rad = (q[0] * q[0] + q[1] * q[1]).sqrt();
        let depth = q[2] - self.dome * (1.0 - (rad / self.r).powi(2)).clamp(0.0, 1.0);
        let round = (self.t * 0.4).min(0.3);
        let (a, b) = (rad - self.r + round, depth.abs() - self.t / 2.0 + round);
        a.max(0.0).hypot(b.max(0.0)) + a.max(b).min(0.0) - round
    }
}

/// Lenticular blade in the sword frame (x across, y through, z from the tip toward the guard): flat faces with beveled
/// edges, its half width tapering from the guard to an ogival point.
#[derive(Clone)]
struct Blade {
    l: Local,
    len: f64,
    t: f64,
    te: f64,
    bevel: f64,
    tip: f64,
}

impl Blade {
    /// Half width at height z over the tip.
    fn at_height(&self, z: f64) -> f64 {
        let body = 1.05 - 0.22 * ((self.len - z) / (self.len - 2.2)).clamp(0.0, 1.0);
        let tip = self.tip + (0.83 - self.tip) * (z / 2.2).clamp(0.0, 1.0).sqrt();
        if z < 2.2 { tip.min(body) } else { body }
    }
}

impl Prim for Blade {
    fn bbox(&self) -> (V3, V3) {
        let (a, b, e) = (self.l.c, self.l.p(v(0.0, 0.0, self.len)), V3::splat(1.4));
        (a.min(b) - e, a.max(b) + e)
    }
    fn at(&self, p: V3) -> f64 {
        let q = self.l.r.inv(p - self.l.c);
        let (x, y, z) = (q[0].abs(), q[1].abs(), q[2]);
        let hw = self.at_height(z);
        let t = (self.t - 0.1 * (1.0 - z / self.len).clamp(0.0, 1.0)).max(self.te + 0.05);
        let n = (t - self.te, self.bevel);
        let edge = ((x - hw) * n.0 + (y - self.te) * n.1) / (n.0 * n.0 + n.1 * n.1).sqrt();
        (y - t).max(edge).max(x - hw).max(-z).max(z - self.len)
    }
}

/// Broken round shield: planked board, iron rim, boss with rivets, a jagged missing chunk and a crack;
/// handle bar and arm strap behind. Returns the parts, the center and axis of the handle, and the middle of the back.
fn shield_ops(cfg: &Cfg, cs: V3, n: V3, fdir: V3, seed: u64, rrr: f64) -> (Vec<Op>, V3, V3, V3) {
    let t = cfg.pick(0.9, 1.15);
    let dome = 0.45;
    let mm = basis(n, fdir); // columns: a (along the handle), b (along the forearm), n
    let (aa, b) = (mm.0[0], mm.0[1]);
    let pp = |qa: f64, qb: f64, qn: f64| cs + aa * qa + b * qb + n * qn;
    let front = |qa: f64, qb: f64| pp(qa, qb, t / 2.0 + dome * (1.0 - (qa * qa + qb * qb) / rrr.powi(2)).max(0.0));
    let mut ops = vec![add(Board { c: cs, m: mm, r: rrr, t, dome }, 0.0)];
    // the missing chunk spans these rim angles
    let (brk0, brk1) = ((-92.0_f64).to_radians(), (-28.0_f64).to_radians());
    let broken = |ang: f64| {
        let a = modulo(ang + PI, 2.0 * PI) - PI;
        brk0 - 0.4 <= a && a <= brk1 + 0.4 // the rim stops short of the bites
    };
    // planks: grooves across the face
    for qa in [-3.0, -1.5, 1.5, 3.0] {
        let span = (rrr * rrr - qa * qa).max(0.0).sqrt() - 0.4;
        let pts = linspace(-span, span, 7).map(|qb| front(qa, qb)).collect::<Vec<_>>();
        for (p0, p1) in pts.windows(2).map(|w| (w[0], w[1])) {
            ops.push(sub(Cone(p0 + n * 0.06, p1 + n * 0.06, 0.17, 0.17), 0.05));
        }
    }
    // boss, flange and rivets
    ops.push(add(Ellipsoid(front(0.0, 0.0) - n * 0.1, v(1.45, 1.45, 0.85), mm), 0.2));
    ops.push(add(Ellipsoid(front(0.0, 0.0) - n * 0.2, v(2.0, 2.0, 0.42), mm), 0.15));
    for k in 0..6 {
        let ang = 2.0 * PI * k as f64 / 6.0 + 0.3;
        ops.push(add(Sphere(front(1.75 * ang.cos(), 1.75 * ang.sin()) + n * 0.12, rf(cfg, 0.26)), 0.05));
    }
    // the jagged missing chunk: rotated blocks bitten out of the rim, splintering the plank ends
    let mut rng = Rng::new(seed);
    let nb = Arc::new(Noise3::new(0.9, seed + 7));
    let jag = grain([(0.35, &nb)]);
    for k in 0..3 {
        let ang = brk0 + (brk1 - brk0) * (k as f64 + 0.5) / 3.0;
        let rr = rrr + 0.6 - rng.uniform(0.0, 0.5);
        let c = pp(rr * ang.cos(), rr * ang.sin(), 0.0);
        let rb = mm * rot(0.0, 0.0, ang.to_degrees() + rng.uniform(-20.0, 20.0));
        ops.push(sub(Displace(Ellipsoid(c, v(2.2, 1.7, t + dome + 1.0), rb), jag.clone(), 0.35), 0.0));
    }
    // iron rim, interrupted where the shield is broken
    let rim = (0..48).map(|k| (7.5 * k as f64).to_radians()).filter(|&ang| !broken(ang)).collect::<Vec<_>>();
    let rim_r = (t / 2.0 + 0.12).max(0.55);
    let around = (0..=48).map(|k| (7.5 * k as f64).to_radians()).collect::<Vec<_>>();
    for run in around.split(|&ang| broken(ang)) {
        let pts = run.iter().copied().map(|a| pp(rrr * a.cos(), rrr * a.sin(), dome * 0.1)).collect::<Vec<_>>();
        if pts.len() > 1 {
            ops.push(add(Tube::new(&pts, &vec![rim_r; pts.len()], false), 0.1));
        }
    }
    for ang in rim.iter().step_by(5).copied() {
        ops.push(add(Sphere(pp(rrr * ang.cos(), rrr * ang.sin(), dome * 0.1) + n * rim_r * 0.85, rf(cfg, 0.24)), 0.04));
    }
    // crack running in from the break
    let pts = vec![front(rrr * 0.55 * (-1.0_f64).cos(), rrr * 0.55 * (-1.0_f64).sin()), front(2.0, -1.5), front(1.7, -0.5)];
    for (p0, p1) in pts.windows(2).map(|w| (w[0], w[1])) {
        ops.push(sub(Cone(p0 + n * 0.05, p1 + n * 0.05, 0.14, 0.11), 0.03));
    }
    // handle bar behind the boss
    let back = cs - n * (t / 2.0);
    let hb = back - n * 0.85;
    for s in [-1.0, 1.0] {
        ops.push(add(Cone(back + aa * s * 1.3, hb + aa * s * 1.3, 0.42, 0.42), 0.15));
    }
    ops.push(add(Cone(hb - aa * 1.4, hb + aa * 1.4, cfg.r_haft(0.42), cfg.r_haft(0.42)), 0.1));
    (ops, hb, aa, back)
}

/// Arming sword from its tip toward the pommel: lenticular blade with a fuller, edge notches and rust pits,
/// a curved cross-guard with knobbed quillons, a wrapped grip and a peened wheel pommel. Returns (ops, grip_c).
fn arming_sword_ops(cfg: &Cfg, tip: V3, direction: V3, seed: u64, lb: f64, spin: f64) -> (Vec<Op>, V3) {
    let (u, vv, w) = frame(direction, UP);
    let rm = M3([u, vv, w]) * rot(0.0, 0.0, spin);
    let ll = Local { c: tip, r: rm, s: 1.0 };
    let tt = cfg.pick(0.5, 0.62);
    let te = cfg.pick(0.24, 0.5);
    let bl = Blade { l: Local { c: tip, r: rm, s: 1.0 }, len: lb, t: tt, te, bevel: 0.5, tip: cfg.pick(0.32, 0.5) };
    let half_width = bl.clone();
    let mut ops = vec![add(bl, 0.0)];
    for s in [-1.0, 1.0] {
        // fuller on both faces
        ops.push(sub(ll.cone(v(0.0, s * (tt + 0.12), 2.4), v(0.0, s * (tt + 0.12), lb - 0.5), 0.24, 0.27), 0.06));
    }
    let mut rng = Rng::new(seed);
    for z in rng.uniforms(2.2, lb - 1.2, 5) {
        // edge notches
        let s = rng.choice(&[-1.0, 1.0]);
        let hw = half_width.at_height(z);
        ops.push(sub(ll.sphere(v(s * (hw + 0.12), 0.0, z), rng.uniform(0.28, 0.38)), 0.03));
    }
    for _ in 0..12 {
        // rust pits on the faces
        let z = rng.uniform(0.9, lb - 0.4);
        let hw = half_width.at_height(z);
        let x = rng.uniform(-0.65, 0.65) * hw;
        let s = rng.choice(&[-1.0, 1.0]);
        ops.push(sub(ll.sphere(v(x, s * (tt + 0.13), z), rng.uniform(0.15, 0.22)), 0.04));
    }
    // cross-guard: a block over the blade root and quillons curving toward the blade, ending in knobs
    let rq = cfg.pick(0.36, 0.52);
    ops.push(add(ll.cuboid(v(0.0, 0.0, lb + 0.3), v(0.75, cfg.pick(0.5, 0.6), 0.38), 0.15, M3::ID), 0.08));
    for s in [-1.0, 1.0] {
        let q = vec![v(s * 0.6, 0.0, lb + 0.35), v(s * 1.5, 0.0, lb + 0.3), v(s * 2.3, 0.0, lb + 0.05)];
        ops.push(add(ll.cone(q[0], q[1], rq + 0.04, rq), 0.08));
        ops.push(add(ll.cone(q[1], q[2], rq, rq * 0.95), 0.06));
        ops.push(add(ll.sphere(v(s * 2.45, 0.0, lb - 0.02), (rq + 0.06).max(0.44)), 0.1));
    }
    let (g0, g1) = (lb + 0.65, lb + 3.7);
    let rg = cfg.r_haft(0.45);
    ops.push(add(ll.cone(v(0.0, 0.0, g0), v(0.0, 0.0, g1), rg, rg * 0.94), 0.0));
    let n = 80;
    for i in 0..n {
        let t = i as f64 / (n as f64 - 1.0);
        let a = t * 2.0 * PI * 6.0;
        ops.push(add(ll.sphere(v(rg * a.cos(), rg * a.sin(), g0 + 0.15 + t * 2.75), 0.18), 0.06));
    }
    ops.push(add(ll.cone(v(0.0, 0.0, g1 - 0.1), v(0.0, 0.0, g1 + 0.3), rg * 0.9, 0.55), 0.08)); // pommel neck
    ops.push(add(ll.ell(v(0.0, 0.0, g1 + 0.95), v(0.9, cfg.pick(0.45, 0.55), 0.85), M3::ID), 0.12)); // wheel pommel
    for s in [-1.0, 1.0] {
        ops.push(add(ll.ell(v(0.0, s * 0.35, g1 + 0.95), v(0.5, 0.18, 0.5), M3::ID), 0.06)); // raised centre boss
    }
    ops.push(add(ll.sphere(v(0.0, 0.0, g1 + 1.85), rf(cfg, 0.34).max(0.36)), 0.08)); // peened tang
    (ops, ll.p(v(0.0, 0.0, lb + 2.2)))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 63;
    let diam = 25.0;
    let (_, hh, _) = base_dims(diam);
    let h = cfg.vox(0.09);
    let zz = |z: f64| hh + z;
    let ground = hh - 0.05;
    // trunk: pelvis turned left-forward, the chest leaning in and counter-turned toward the sword arm
    let (pel_c, pel_r, pel_s) = (v(0.0, 0.55, zz(14.85)), rot(-4.0, 0.0, -9.0), 1.05);
    let (chest_c, chest_r, chest_s) = (v(0.0, -0.55, zz(21.2)), rot(9.0, -2.0, 7.0), 1.1);
    let skull_c = v(0.0, -1.35, zz(27.85));
    let skull = (skull_c, rot(-9.0, 4.0, 10.0), 0.95);
    let chest = (chest_c, chest_r, chest_s);
    let (mut ops, hip) = trunk(cfg, (pel_c, pel_r, pel_s), chest, skull, 14.0);
    // legs: left foot forward flat, right foot back on the ball
    let feet = Pair([(v(-2.8, 4.0, 0.0), v(-0.3, -1.0, 0.0), 26.0), (v(2.9, -4.3, 0.0), v(0.12, -1.0, 0.0), 0.0)]);
    for sx in [1.0, -1.0] {
        let (ball, fw, lift) = feet[sx];
        let (fo, aa) = foot_ops(cfg, ball, fw, ground, v(-sx, 0.0, 0.0), lift);
        let hp = hip.hips[sx];
        let pole = v(sx * 0.25, -1.0, 0.15);
        let kk = ik(hp, aa, 7.05, 6.75, pole);
        let lat = v(sx, 0.0, 0.0);
        ops.extend(leg(cfg, hp, kk, aa, lat, v(0.0, -1.0, 0.0)));
        ops.extend(fo);
    }
    // arms: humerus from the shoulder, elbow by IK toward the wrist target
    let targets = Pair([(v(-4.55, -4.35, zz(20.1)), v(-0.55, 0.35, -1.0)), (v(1.05, -4.25, zz(19.35)), v(1.0, 0.35, -0.7))]);
    let mut arms = Pair([(V3::default(), V3::default()); 2]);
    for sx in [-1.0, 1.0] {
        let (ww, pole) = targets[sx];
        let ss = shoulder(chest_c, chest_r, chest_s, sx);
        let ee = ik(ss, ww, 4.9, 4.2, pole);
        arms[sx] = (ee, ww);
        ops.extend(arm(cfg, ss, ee, ww, v(sx, 0.0, 0.0)));
    }
    // sword in the right hand: blade raised up and forward
    let (ee, ww) = arms[-1.0];
    let fdir = (ww - ee).unit();
    let grip_c = ww + fdir * 1.15;
    let wv = v(0.12, -0.45, 0.9).unit();
    let tip = grip_c + wv * (BLADE + 2.2);
    let (sword, _) = arming_sword_ops(cfg, tip, -wv, seed, BLADE, 20.0);
    let hand_r = grip(cfg, grip_c, wv, ww, cfg.r_haft(0.45) + 0.12, 4);
    // shield on the left forearm, held across the body
    let (ee, ww) = arms[1.0];
    let fdir = (ww - ee).unit();
    let want = v(0.2, -1.0, 0.1);
    let n = (want - fdir * want.dot(fdir)).unit();
    let t_sh = cfg.pick(0.9, 1.15);
    let hc = ww + fdir * 1.0 + n * 0.45; // handle centre, in the fist
    let cs = hc + n * (t_sh / 2.0 + 0.85);
    let (sh, handle, axis, back) = shield_ops(cfg, cs, n, fdir, seed, 5.0);
    let hand_l = grip(cfg, handle, axis, ww, cfg.r_haft(0.42), 4);
    let ps = ee + fdir * 1.0;
    let u1 = fdir.cross(n).unit();
    let loop_ =
        (0..=12).map(|k| (30.0 * k as f64).to_radians()).map(|a| ps + (n * a.cos() + u1 * a.sin()) * 0.82).collect::<Vec<_>>();
    let mut strap = loop_
        .windows(2)
        .map(|w| (w[0], w[1]))
        .map(|(a, b)| add(Cone(a, b, rf(cfg, 0.34), rf(cfg, 0.34)), 0.08))
        .collect::<Vec<_>>();
    let pb = ps + n * (back - ps).dot(n);
    strap.push(add(Cone(ps + n * 0.78, pb, 0.45, 0.45), 0.15));
    // fields: bones in one, the shield and sword in another (their cuts and grain stay off the bones)
    let mut f = field_round(&[&ops, &sword, &hand_r, &sh, &hand_l, &strap], 1.0, hh - 1.0, h);
    f.apply_ops(&ops);
    // bone surface: faint pitting
    let n_a = Noise3::new(0.45, seed);
    pitted(&mut f, &n_a, 0.025);
    let mut g = f.like();
    g.apply_each(&sh);
    // wood grain on the shield board: streaks along the planks, kept off the boss and the iron rim
    let mm = basis(n, fdir);
    let n_g = Noise3::new(1.0, seed + 3);
    g.map(|p, d| {
        if d.abs() >= 0.25 {
            return d;
        }
        let q = mm.inv(p - cs);
        let rad = q[0].hypot(q[1]);
        let wgt = ((rad - 2.2) / 0.4).clamp(0.0, 1.0) * ((5.0 - 0.75 - rad) / 0.4).clamp(0.0, 1.0);
        let grain = n_g.at(v(q[0] * 5.0, q[1] * 0.45, q[2] * 2.0)) + 0.5 * n_g.at(v(q[0] * 11.0 + 7.0, q[1] * 0.9, q[2] * 3.0));
        d + 0.045 * wgt * grain
    });
    g.apply_each(&sword);
    f.merge(&g);
    f.apply_each(&hand_r);
    f.apply_each(&hand_l);
    f.apply_each(&strap);
    // loincloth scrap on a cord round the pelvis (laid out in the pelvis frame of the original pose)
    let c0 = v(0.0, 0.4, zz(15.7));
    let tt = |p: V3| pel_c + pel_r * (p - c0);
    let tv = |vv: V3| pel_r * vv;
    let (al, ar, cl, cr) = (hip.asis[1.0], hip.asis[-1.0], hip.crest[1.0], hip.crest[-1.0]);
    let cord_pts = vec![
        al + tv(v(0.15, -0.3, 0.1)),
        tt(v(0.0, -1.85, zz(15.95))),
        ar + tv(v(-0.15, -0.3, 0.1)),
        cr + tv(v(-0.35, 0.1, 0.05)),
        tt(v(0.0, 2.15, zz(16.7))),
        cl + tv(v(0.35, 0.1, 0.05)),
        al + tv(v(0.15, -0.3, 0.1)),
    ];
    f.add(even(&spline(&cord_pts, 6), cfg.r_haft(0.42)), 0.1);
    let th = cfg.pick(0.85, 1.1);
    let tp = |pts: &[V3]| polyline(&pts.iter().copied().map(|p| tt(p)).collect::<Vec<_>>());
    let flap = membrane(
        tp(&[v(-1.25, -1.9, zz(15.9)), v(-1.15, -2.15, zz(14.2)), v(-0.95, -2.05, zz(12.5))]),
        tp(&[v(1.2, -1.95, zz(15.9)), v(1.35, -2.25, zz(14.0)), v(1.55, -2.0, zz(12.9))]),
        Panel { t: th, nu: 10, nv: 6, scallop: 0.12, sag: 0.3, hint: tv(v(0.0, -1.0, 0.0)), ..Panel::default() },
    );
    let bk = membrane(
        tp(&[v(-0.9, 2.2, zz(16.6)), v(-1.0, 2.55, zz(15.0)), v(-0.8, 2.6, zz(13.9))]),
        tp(&[v(0.9, 2.2, zz(16.6)), v(1.05, 2.5, zz(15.1)), v(0.85, 2.45, zz(14.4))]),
        Panel { t: th, nu: 8, nv: 5, scallop: 0.15, sag: 0.25, hint: tv(v(0.0, 1.0, 0.0)), ..Panel::default() },
    );
    f.apply_each(&flap);
    f.apply_each(&bk);
    for (c, r, ny) in [
        (v(-0.5, -2.1, zz(12.45)), 0.65, -1.0),
        (v(0.75, -2.2, zz(12.85)), 0.6, -1.0),
        (v(0.3, 2.6, zz(13.9)), 0.6, 1.0),
        (v(-1.2, -2.0, zz(12.45)), 0.62, -1.0),
    ] {
        let c = c; // ragged hem: bites cut square through the cloth
        f.sub(Cone(tt(c - v(0.0, ny * 1.2, 0.0)), tt(c + v(0.0, ny * 1.2, 0.0)), r, r), 0.0);
    }
    f.floor(hh - 0.6);
    let m_body = f.to_solid()?;
    let top = f.surface_point(skull_c, v(0.0, 0.0, 1.0), 40.0).ok_or("no skin where top belongs")?;
    let head_top = top[2] - hh;
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&m_body), &[("head_top", head_top)])
}
