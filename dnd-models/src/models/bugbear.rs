//! Bugbear (#61), Medium, 25 mm base: a hulking, shaggy bugbear creeping forward in a hunched sneak,
//! knees bent and the left foot leading, a spiked morningstar resting on its right shoulder and a crude
//! plank shield held forward on its long left arm.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::UP;
use crate::geom::{M3, Pair, V3, basis, frame, linspace, rot, v};
use crate::kits::biped;
use crate::kits::common::arange;
use crate::kits::fur::{Cap, LockFur, first_hit, fur_pass};
use crate::kits::garb;
use crate::kits::limbs::FlatCone;
use crate::kits::monster::bugbear::{foot_ops, seg_ell};
use crate::kits::prims::round_edge;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::Prim;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Sphere, add, ops_bounds, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const CRANIUM: (V3, V3) = (v(0.0, 0.3, 0.3), v(2.4, 2.6, 2.35));
/// Unit component of d perpendicular to axis.
fn perp(d: V3, axis: V3) -> V3 {
    let a = axis.unit();
    (d - a * d.dot(a)).unit()
}

/// Coat of overlapping locks that carry fine streaks of hair on resin.
fn strand_fur(cfg: &Cfg, caps: Vec<Cap>, flow: V3, width: f64, length: f64, amp: f64, seed: u64) -> LockFur {
    LockFur::plain(&caps, flow, width, length, amp, seed).strands(cfg, seed, 0.8, 0.3)
}

/// A separate long lock of fur laid on the surface hit by the ray o + t d, lying along `flow`:
/// two blade segments, each end snapped back onto the surface (seen from o) so the lock follows the
/// body's curve, with its tip lifted a little off it.
fn add_lock(cfg: &Cfg, f: &mut Field, o: V3, d: V3, flow: V3, ln: f64, w: f64, lift: f64, split: bool) {
    let Some(p) = first_hit(f, o, d, 9.0) else { return };
    let th = cfg.pick(0.9, 1.1);
    let (mut pts, mut nrms) = (vec![p], vec![f.normal(p)]);
    for _ in 0..2 {
        let q = pts[pts.len() - 1] + perp(flow, nrms[nrms.len() - 1]) * ln * 0.5;
        let Some(s) = first_hit(f, o, q - o, (q - o).len() + 3.0) else { return };
        pts.push(s);
        nrms.push(f.normal(s));
    }
    let tg0 = (pts[1] - pts[0]).unit();
    pts[0] = pts[0] - nrms[0] * 0.45 - tg0 * 0.3;
    pts[1] = pts[1] + nrms[1] * lift * 0.4;
    pts[2] = pts[2] + nrms[2] * lift;
    let wm = w * cfg.pick(0.62, 0.72); // tapering to a fine point (FDM keeps the wider lock)
    for (a, b, na, wa, wb) in [(pts[0], pts[1], nrms[0], w, wm), (pts[1], pts[2], nrms[1], wm, cfg.r_feature(0.16))] {
        let side = na.cross((b - a).unit());
        f.add(FlatCone::new(a, b, wa, wb, th, side).rounded(0.3 * th), cfg.pick(0.1, 0.15));
    }
    if split && !cfg.fdm {
        // grooves splitting the lock into strands that part toward the tip
        let s0 = nrms[0].cross((pts[1] - pts[0]).unit());
        for &oo in if w < 0.7 { &[0.0][..] } else { &[-0.22, 0.22] } {
            f.sub(
                Cone(
                    pts[0] + (pts[1] - pts[0]) * 0.35 + nrms[0] * th * 0.62 + s0 * oo * w,
                    pts[1] + (pts[2] - pts[1]) * 0.75 + nrms[1] * th * 0.58 + s0 * oo * w * 0.5,
                    0.12,
                    0.12,
                ),
                0.04,
            );
        }
    }
}

/// Cupped ear from b0 to tip, its bowl opening toward n_hint: rounded blade with a hollowed bowl
/// (rolled rim left round it), inner fold and tragus, and a tuft of long hairs at the tip.
fn ear_ops(cfg: &Cfg, b0: V3, tip: V3, n_hint: V3) -> Vec<Op> {
    let e = (tip - b0).unit();
    let ll = (tip - b0).len();
    let n = perp(n_hint, e);
    let s = n.cross(e);
    let t = cfg.pick(1.15, 1.4);
    let mm = M3([s, n, e]);
    // rounded tip thick root
    let mut ops = vec![
        add(FlatCone::new(b0, b0 + (tip - b0) * 0.72, 1.4, 1.0, t, s).rounded(0.4 * t), 0.3),
        add(Ellipsoid(b0 + (tip - b0) * 0.66, v(1.05, t * 0.5, 0.62 * ll * 0.5), mm), 0.3),
        add(Ellipsoid(b0 + e * 0.1 * ll - n * 0.1, v(1.2, 0.8, 0.9), mm), 0.4),
    ];
    ops.push(sub(Ellipsoid(b0 + e * 0.46 * ll + n * (t * 0.5 + 0.25), v(0.62, 0.55, 0.36 * ll), mm), 0.15)); // the bowl
    // inner fold
    ops.push(add(
        Cone(
            b0 + e * 0.2 * ll + n * t * 0.15 - s * 0.2,
            b0 + e * 0.6 * ll + n * t * 0.2 + s * 0.1,
            cfg.r_feature(0.26),
            cfg.r_feature(0.18),
        ),
        0.12,
    ));
    ops.push(add(Sphere(b0 + e * 0.12 * ll + n * t * 0.4 + s * 0.35, 0.36), 0.1)); // tragus
    for j in 0..cfg.choose(3, 1) {
        // short tuft of hairs off the rounded tip
        let sp = if !cfg.fdm { (j as f64 - 1.0) * 0.3 } else { 0.0 };
        let o = b0 + e * 0.8 * ll;
        ops.push(add(
            Cone(o, tip + e * (0.25 + 0.15 * (j % 2) as f64) + s * sp - n * 0.1, cfg.r_feature(0.3), cfg.tip(0.16)),
            0.08,
        ));
    }
    ops
}

/// Bearish goblinoid head (local -Y forward). Returns (body ops, detail ops, ear ops, info).
fn head_ops(cfg: &Cfg, c: V3, rr: M3) -> (Vec<Op>, Vec<Op>, Vec<Op>, [Cap; 4]) {
    let cc = c;
    let pp = |q: V3| cc + rr * q;
    let ee = |q: V3, rad: V3| Ellipsoid(pp(q), rad, rr);
    // heavy brow ridge short broad muzzle broad nose bridge lower jaw, dropped open chin jowls and cheek ruff
    let mut body = vec![
        add(ee(CRANIUM.0, CRANIUM.1), 0.0),
        add(ee(v(0.0, -1.95, 0.95), v(2.3, 0.95, 0.75)), 0.5),
        add(ee(v(0.0, -2.75, -0.6), v(1.6, 1.45, 1.05)), 0.7),
        add(Cone(pp(v(0.0, -2.4, 0.55)), pp(v(0.0, -3.6, -0.15)), 0.6, 0.72), 0.4),
        add(ee(v(0.0, -2.4, -1.95), v(1.2, 1.3, 0.55)), 0.4),
        add(ee(v(0.0, -3.15, -2.1), v(0.8, 0.55, 0.45)), 0.3),
        add(ee(v(0.0, 0.3, -1.4), v(2.3, 2.0, 1.6)), 0.8),
    ];
    for sx in [-1.0, 1.0] {
        body.push(add(ee(v(sx * 1.6, -1.1, -0.7), v(1.0, 1.1, 1.0)), 0.6)); // cheeks
        body.push(add(ee(v(sx * 0.95, -2.2, 1.0), v(0.85, 0.65, 0.55)), 0.3)); // brow bosses
        body.push(add(ee(v(sx * 0.72, -3.4, -1.15), v(0.75, 0.8, 0.55)), 0.3)); // upper lip, heavy flews
    }
    let mut det = Vec::new();
    det.push(add(ee(v(0.0, -4.0, -0.3), v(0.98, 0.42, 0.55)), 0.15)); // wide, flat nose pad
    det.push(sub(Cone(pp(v(0.0, -4.45, -0.05)), pp(v(0.0, -4.4, -0.75)), 0.08, 0.08), 0.05)); // septum groove
    for sx in [-1.0, 1.0] {
        det.push(add(ee(v(sx * 0.7, -3.92, -0.45), v(0.38, 0.36, 0.36)), 0.15)); // flared nostril wings
        det.push(sub(ee(v(sx * 0.43, -4.38, -0.48), v(0.26, 0.2, 0.16)), 0.06)); // nostrils
        det.push(sub(Sphere(pp(v(sx * 0.95, -2.55, 0.35)), 0.45), 0.12)); // deep eye sockets
        det.push(add(Sphere(pp(v(sx * 0.95, -2.38, 0.33)), 0.3), 0.04)); // small eyes
        det.push(add(Ellipsoid(pp(v(sx * 0.95, -2.5, 0.6)), v(0.45, 0.22, cfg.pick(0.14, 0.28)), rr), 0.06)); // heavy lids
        det.push(sub(Cone(pp(v(sx * 0.25, -3.05, 1.0)), pp(v(sx * 0.18, -3.15, 0.45)), 0.08, 0.08), 0.05)); // frown furrows
        det.push(sub(Cone(pp(v(sx * 1.15, -2.55, -1.35)), pp(v(sx * 0.85, -3.35, -1.55)), 0.11, 0.11), 0.06)); // mouth corners
        // upper fangs
        det.push(add(
            Cone(pp(v(sx * 0.6, -3.6, -1.2)), pp(v(sx * 0.63, -3.66, -1.85)), cfg.r_feature(0.28), cfg.tip(0.17)),
            0.05,
        ));
        // lower fangs
        det.push(add(
            Cone(pp(v(sx * 0.62, -3.3, -2.05)), pp(v(sx * 0.68, -3.5, -1.3)), cfg.r_feature(0.29), cfg.tip(0.17)),
            0.05,
        ));
    }
    det.push(sub(Ellipsoid(pp(v(0.0, -3.0, -1.6)), cfg.choose(v(0.8, 1.05, 0.26), v(0.7, 0.8, 0.22)), rr), 0.12)); // open mouth
    let mut ears = Vec::new();
    for sx in [-1.0, 1.0] {
        // cupped ears, up and back, the bowls opening forward and out
        ears.extend(ear_ops(cfg, pp(v(sx * 2.0, 0.6, 1.3)), pp(v(sx * 3.4, 1.6, 3.05)), rr * v(sx * 0.45, -1.0, 0.2)));
    }
    let info = [
        (pp(v(-0.9, -3.4, -1.5)), pp(v(0.9, -3.4, -1.5)), 0.6),
        (pp(v(0.0, -2.6, -0.8)), pp(v(0.0, -4.3, -0.6)), 1.3),
        (pp(v(0.0, -4.0, -0.3)), pp(v(0.0, -4.4, -0.5)), 0.85),
        (pp(v(0.0, 1.5, 0.3)), pp(v(0.0, -2.0, 0.6)), 2.8),
    ];
    (body, det, ears, info)
}

/// Muscled long arm through shoulder, elbow and wrist.
fn arm_ops([ss, ee, ww]: [V3; 3]) -> Vec<Op> {
    let (ua, fa) = (ee - ss, ww - ee);
    let fl_u = perp(fa, ua); // flexion side of the upper arm (toward the forearm)
    let fl_f = perp(-ua, fa); // flexion side of the forearm
    let out_f = fa.cross(fl_f).unit();
    // deltoid cap biceps triceps olecranon forearm mass flexors flattened wrist
    vec![
        add(Cone(ss, ee, 1.65, 1.3), 0.7),
        add(Sphere(ee, 1.35), 0.5),
        add(Cone(ee, ww, 1.45, 0.9), 0.6),
        add(seg_ell(ss, ee, 0.1, v(2.0, 2.0, 2.2), v(0.0, 0.0, 0.0), v(0.0, -1.0, 0.0)), 0.9),
        add(seg_ell(ss, ee, 0.55, v(1.3, 1.3, 2.2), fl_u * 0.65, v(0.0, -1.0, 0.0)), 0.6),
        add(seg_ell(ss, ee, 0.45, v(1.4, 1.4, 2.6), -fl_u * 0.6, v(0.0, -1.0, 0.0)), 0.6),
        add(Sphere(ee - fl_u * 0.95, 0.75), 0.4),
        add(seg_ell(ee, ww, 0.27, v(1.55, 1.45, 2.1), out_f * 0.4 + fl_f * 0.3, v(0.0, -1.0, 0.0)), 0.6),
        add(seg_ell(ee, ww, 0.35, v(1.3, 1.25, 1.9), -out_f * 0.35 + fl_f * 0.1, v(0.0, -1.0, 0.0)), 0.5),
        add(seg_ell(ee, ww, 0.93, v(1.05, 0.8, 0.9), v(0.0, 0.0, 0.0), fl_f), 0.4),
    ]
}

/// Big clawed hand gripping a bar of radius rh at c: back of the hand toward `out`, four
/// three-segment fingers with knuckles wrapped round the bar to angle a1, a claw at each fingertip,
/// thumb over the index finger at the `thumb_end` (+1 / -1 along axis) end. Returns (ops, claw ops).
fn grip_hand_ops(cfg: &Cfg, c: V3, axis: V3, out: V3, rh: f64, a1: f64, thumb_end: f64) -> [Vec<Op>; 2] {
    let (u, vv, w) = frame(axis, out);
    let rf = cfg.pick(0.42, 0.52);
    let sp = 0.86;
    let mut ops = vec![add(Ellipsoid(c + vv * (rh + 0.75), v(1.15, 0.8, 1.75), M3([u, vv, w])), 0.35)];
    let mut claws = Vec::new();
    let rr = rh + rf * 0.95;
    let ring = |z: f64, a: f64, r: f64| c + w * z + (vv * a.cos() + u * a.sin()) * r;
    for kf in 0..4 {
        let z = (kf as f64 - 1.5) * sp;
        let (a0, j1, j2) = ((-35.0_f64).to_radians(), 60.0_f64.to_radians(), 145.0_f64.to_radians());
        let ae = a1.to_radians();
        ops.push(add(Sphere(ring(z, a0, rr + 0.22), rf * 1.18), 0.15)); // knuckle
        for (p, q) in [(a0, j1), (j1, j2), (j2, ae)] {
            ops.push(add(Cone(ring(z, p, rr), ring(z, q, rr), rf, rf), 0.1));
        }
        for q in [j1, j2] {
            ops.push(add(Sphere(ring(z, q, rr + 0.05), rf * 1.08), 0.08)); // finger joints
        }
        let tp = ring(z, ae, rr);
        let tg = vv * -ae.sin() + u * ae.cos(); // direction of increasing angle
        let inward = -(vv * ae.cos() + u * ae.sin());
        let p1 = tp + tg * 0.55 + inward * 0.05;
        claws.push(add(Cone(tp - tg * 0.1, p1, cfg.r_feature(0.3), cfg.r_feature(0.22)), 0.05));
        claws.push(add(Cone(p1, p1 + tg * 0.35 + inward * 0.35, cfg.r_feature(0.22), cfg.tip(0.14)), 0.04));
    }
    let zt = thumb_end * (1.5 * sp + 0.2);
    let t0 = c + vv * (rh + 0.5) + u * (rh + 0.5) + w * (zt - thumb_end * 0.4);
    let t1 = c + vv * 0.1 - u * (rh + 0.55) + w * (zt + thumb_end * 0.15);
    ops.push(add(Cone(t0, t1, 0.5, 0.42), 0.2)); // thumb over the index finger
    // thumb pad
    ops.push(add(
        Ellipsoid(c + vv * (rh + 0.4) + u * (rh + 0.4) + w * (zt - thumb_end * 0.9), v(0.75, 0.6, 0.9), M3([u, vv, w])),
        0.3,
    ));
    let tgt = (t1 - t0).unit();
    claws.push(add(Cone(t1, t1 + tgt * 0.55 - vv * 0.3, cfg.r_feature(0.28), cfg.tip(0.1)), 0.05));
    [ops, claws]
}

fn morningstar(cfg: &Cfg, f: &mut Field, grip: V3, head_c: V3) {
    let (g, hc) = (grip, head_c);
    let d = (hc - g).unit();
    let rh = cfg.r_haft(0.6);
    biped::tube(f, &[g - d * 2.6, hc - d * 1.0], &[rh * 1.1, rh], 0.05, false); // haft
    f.add(Sphere(g - d * 2.7, rh * 1.4), 0.1); // knob
    for t in arange(-2.2, 1.8, 0.24).collect::<Vec<_>>() {
        // grip wrap
        f.add(Cone(g + d * t, g + d * (t + 0.16), rh + 0.13, rh + 0.13), 0.04);
    }
    f.add(Cone(hc - d * 2.3, hc - d * 1.2, rh + 0.3, rh + 0.38), 0.05); // iron collar
    let rhh = 1.55;
    f.add(Sphere(hc, rhh), 0.3);
    let u = (if d[2].abs() < 0.95 { d.cross(v(0.0, 0.0, 1.0)) } else { d.cross(v(1.0, 0.0, 0.0)) }).unit();
    let vv = d.cross(u);
    for ax in [u, vv] {
        // iron bands round the ball
        let ring = linspace(0.0, 360.0, 19)
            .map(f64::to_radians)
            .map(|a| hc + (d * a.cos() + ax * a.sin()) * (rhh * 1.02))
            .collect::<Vec<_>>();
        biped::tube_even(f, &ring, cfg.r_feature(0.24), 0.04, false);
    }
    let n_sp = 14;
    let ga = PI * (3.0 - 5.0_f64.sqrt());
    for i in 0..n_sp {
        // spikes on a Fibonacci sphere, none pointing back down the haft
        let z = 1.0 - 2.0 * (i as f64 + 0.5) / n_sp as f64;
        if z < -0.75 {
            continue;
        }
        let r = (1.0 - z * z).sqrt();
        let dv = (d * z + (u * (ga * i as f64).cos() + vv * (ga * i as f64).sin()) * r).unit();
        f.add(Cone(hc + dv * (rhh - 0.2), hc + dv * (rhh + 1.1), cfg.r_feature(0.5), cfg.tip(0.22)), 0.08);
    }
}

/// Round shield of planks with a worn, chipped edge; columns of m: plank direction, across the planks, normal.
struct PlankDisc {
    c: V3,
    m: M3,
    r: f64,
    t: f64,
    edge: Noise2,
}

impl Prim for PlankDisc {
    fn bbox(&self) -> (V3, V3) {
        let e = V3::splat(self.r + 0.4 + self.t);
        (self.c - e, self.c + e)
    }
    fn at(&self, p: V3) -> f64 {
        let V3([a, b, n]) = self.m.inv(p - self.c);
        let ang = b.atan2(a);
        let chip = if (ang * 2.0 + 0.4).sin().abs() > 0.97 { 0.12 } else { 0.0 };
        let r = self.r + 0.22 * self.edge.at(ang.cos() * 2.0 + 3.0, ang.sin() * 2.0 + 3.0) - chip;
        round_edge(a.hypot(b) - r + 0.2, n.abs() - self.t / 2.0 + 0.2, 0.2)
    }
}

fn shield(cfg: &Cfg, f: &mut Field, c: V3, nrm: V3, up_hint: V3, seed: u64, t: f64) {
    let (c, nrm) = (c, nrm.unit());
    let mm = basis(nrm, up_hint); // columns: plank direction (a), across the planks (b), normal (c)
    let (a, b) = (mm.0[0], mm.0[1]);
    let rs = 3.35;
    f.add(PlankDisc { c, m: mm, r: rs, t, edge: Noise2::new(0.9, seed) }, 0.0);
    let front = c + nrm * t / 2.0;
    for y in [-1.5, 0.0, 1.5] {
        // plank seams across the front
        f.sub(Cone(front + b * (y + 0.75) - a * 3.4, front + b * (y + 0.75) + a * 3.4, 0.13, 0.13), 0.05);
    }
    f.add(Cone(c - nrm * t * 0.6 + b * 1.6 - a * 2.4, c - nrm * t * 0.6 - b * 1.6 - a * 2.4, 0.5, 0.5), 0.15); // back battens
    f.add(Cone(c - nrm * t * 0.6 + b * 1.6 + a * 2.4, c - nrm * t * 0.6 - b * 1.6 + a * 2.4, 0.5, 0.5), 0.15);
    f.add(Ellipsoid(front, v(1.0, 1.0, 0.65), mm), 0.1); // iron boss
    f.add(Cone(front + nrm * 0.45, front + nrm * 0.95, cfg.r_feature(0.38), cfg.tip(0.22)), 0.05); // boss spike
    for y in [-2.25, -0.75, 0.75, 2.25] {
        // nails into the battens
        for x in [-2.4, 2.4] {
            if (x * x + y * y) < (rs - 0.35).powi(2) {
                f.add(Sphere(front + a * x + b * y, cfg.r_feature(0.24)), 0.03);
            }
        }
    }
    for j in 0..3 {
        // three claw gouges
        let o = front + a * (-1.6 + 0.45 * j as f64) + b * 0.9;
        f.sub(Cone(o, o + a * 1.1 - b * 1.9, 0.14, 0.08), 0.04);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 61;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.118);
    let z_at = |z: f64| hh + z;
    let g = hh + 0.05;
    let mut rng = Rng::new(seed);
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    let lean = rot(28.0, 0.0, 0.0);
    // hunched torso
    // pelvis belly chest hunched upper back short thick neck
    ops.push(add(Ellipsoid(v(0.0, 1.5, z_at(15.5)), v(3.4, 2.6, 2.6), M3::ID), 0.0));
    ops.push(add(Ellipsoid(v(0.0, -0.4, z_at(20.2)), v(3.6, 3.0, 3.2), M3::ID), 1.5));
    ops.push(add(Ellipsoid(v(0.0, -2.0, z_at(25.6)), v(4.5, 3.0, 3.5), lean), 1.5));
    ops.push(add(Ellipsoid(v(0.0, 0.5, z_at(28.5)), v(4.2, 2.9, 2.8), lean), 1.6));
    ops.push(add(Cone(v(0.0, -2.2, z_at(28.8)), v(0.0, -4.0, z_at(31.4)), 2.4, 1.9), 1.0));
    for sx in [-1.0, 1.0] {
        ops.push(add(Sphere(v(sx * 4.8, -2.0, z_at(28.6)), 1.95), 1.2)); // shoulders
        ops.push(add(Ellipsoid(v(sx * 2.3, -3.6, z_at(25.4)), v(2.2, 1.4, 1.9), lean), 1.0)); // pectorals
    }
    let head_c = v(0.0, -4.9, z_at(33.3));
    let head_r = rot(-6.0, 0.0, 0.0);
    let (hb, hd, ears, [lips, muzzle, nose, skull]) = head_ops(cfg, head_c, head_r);
    ops.extend(hb);
    det.extend(hd);
    // crouched legs, left foot leading
    let mut legs = Pair([
        [v(-2.5, 1.7, z_at(15.0)), v(-4.0, -0.9, z_at(8.6)), v(-4.4, 3.6, z_at(3.1))],
        [v(2.5, 1.6, z_at(15.0)), v(3.9, -3.4, z_at(9.2)), v(4.3, -1.6, z_at(3.1))],
    ]);
    for sx in [1.0, -1.0] {
        let jt = legs[sx];
        ops.extend(biped::limb_ops(&jt, &[2.3, 1.7, 1.15], 0.8, 1.04));
        // thigh
        ops.push(add(Ellipsoid(jt[0] + (jt[1] - jt[0]) * 0.45, v(2.2, 2.3, 3.0), basis(jt[1] - jt[0], v(0.0, 1.0, 0.0))), 0.9));
        // calf
        ops.push(add(
            Ellipsoid(
                jt[1] + (jt[2] - jt[1]) * 0.35 + v(0.0, 0.5, 0.0),
                v(1.5, 1.6, 2.2),
                basis(jt[2] - jt[1], v(0.0, 1.0, 0.0)),
            ),
            0.6,
        ));
        let (fo, fd) = foot_ops(cfg, jt[2], v(0.15 * sx, -1.0, 0.0), 1.05, g);
        ops.extend(fo);
        det.extend(fd);
        legs[sx] = jt;
    }
    // long muscled arms
    let rh = cfg.r_haft(0.6);
    let r_grip = v(-6.3, -5.6, z_at(23.6));
    let ms_head = v(-7.1, 1.5, z_at(32.4));
    let dms = (ms_head - r_grip).unit();
    let o_r = (v(-1.0, -0.4, -0.2) - dms * v(-1.0, -0.4, -0.2).dot(dms)).unit();
    let mut arms = Pair([
        [v(-4.8, -2.0, z_at(28.6)), v(-7.5, -3.2, z_at(22.0)), V3::default()],
        [v(4.8, -2.0, z_at(28.6)), v(7.0, -3.8, z_at(21.8)), v(2.7, -6.6, z_at(21.2))],
    ]);
    arms[-1.0][2] = r_grip + o_r * (rh + 0.85) + (arms[-1.0][1] - r_grip).unit() * 1.1;
    for sx in [-1.0, 1.0] {
        let jt = arms[sx];
        ops.extend(arm_ops(jt));
    }
    // field
    let (lo, mut hi) = {
        let (lo, hi) = ops_bounds(&ops);
        {
            let (lo, hi) = (lo - V3::splat(2.0), hi + V3::splat(2.0));
            (lo.min(v(-r_top, -r_top, f64::MAX)), hi.max(v(r_top, r_top, f64::MIN)))
        }
    };
    hi[2] = hi[2].max(z_at(37.5));
    let mut f = Field::new(lo, hi, h);
    f.apply_ops(&ops);
    // fur: directional locks, short on the face, shaggy on the shoulders, forearms and calves
    let mut regions = vec![
        strand_fur(cfg, vec![muzzle], head_r * v(0.0, 1.0, 0.35), 0.28, 0.55, 0.08, seed),
        strand_fur(cfg, vec![skull], head_r * v(0.0, 1.0, 0.1), 0.35, 0.8, 0.12, seed + 1),
    ];
    for sx in [-1.0, 1.0] {
        let [ss, ee, ww] = arms[sx];
        // cheek ruff
        regions.push(strand_fur(
            cfg,
            vec![(head_c + head_r * v(sx * 1.8, -0.3, -1.2), head_c + head_r * v(sx * 1.8, 1.5, -1.6), 1.4)],
            head_r * v(sx * 0.5, 0.8, -0.6),
            0.45,
            1.2,
            0.2,
            (seed + 2).wrapping_add_signed(sx as i64),
        ));
        // shoulder mantle
        regions.push(strand_fur(
            cfg,
            vec![(ss + v(0.0, 0.3, 0.6), ss - v(sx * 1.5, -0.8, 0.4), 2.6)],
            v(sx * 0.45, 0.25, -1.0),
            0.6,
            1.8,
            0.24,
            (seed + 5).wrapping_add_signed(sx as i64),
        ));
        // upper arm
        regions.push(strand_fur(
            cfg,
            vec![(ss + (ee - ss) * 0.35, ee, 1.7)],
            ee - ss,
            0.5,
            1.4,
            0.2,
            (seed + 8).wrapping_add_signed(sx as i64),
        ));
        // forearm
        regions.push(strand_fur(
            cfg,
            vec![(ee, ee + (ww - ee) * 0.85, 1.9)],
            (ee - ww).unit() + v(0.0, 0.0, -0.9),
            0.6,
            1.8,
            0.24,
            (seed + 11).wrapping_add_signed(sx as i64),
        ));
        let [hp, kk, aa] = legs[sx];
        // thigh
        regions.push(strand_fur(
            cfg,
            vec![(hp, hp + (kk - hp) * 0.85, 2.4)],
            v(0.0, 0.2, -1.0),
            0.5,
            1.3,
            0.19,
            (seed + 14).wrapping_add_signed(sx as i64),
        ));
        regions.push(strand_fur(
            cfg,
            vec![(kk, aa, 1.9)],
            v(0.0, 0.3, -1.0),
            0.6,
            1.8,
            0.24,
            (seed + 17).wrapping_add_signed(sx as i64),
        )); // calf
        // foot
        regions.push(strand_fur(
            cfg,
            vec![(aa, aa + v(0.15 * sx, -4.0, -2.0), 1.6)],
            v(0.0, -1.0, -0.4),
            0.35,
            0.7,
            0.1,
            (seed + 20).wrapping_add_signed(sx as i64),
        ));
    }
    // chest
    regions.push(strand_fur(
        cfg,
        vec![(v(0.0, -2.6, z_at(26.5)), v(0.0, -2.0, z_at(21.0)), 2.6)],
        v(0.0, -0.15, -1.0),
        0.45,
        1.1,
        0.16,
        seed + 23,
    ));
    let body_fur = strand_fur(cfg, Vec::new(), v(0.0, 0.4, -1.0), 0.55, 1.4, 0.2, seed + 24);
    fur_pass(&mut f, &regions, &body_fur, &[nose, lips], 0.9);
    f.apply_each(&det);
    f.apply_each(&ears);
    // long locks standing off the shoulder mantle (on resin the fringes elsewhere are left to the strand fur)
    for sx in [-1.0, 1.0] {
        let [ss, _ee, _ww] = arms[sx];
        for (zo, el) in [(0.3, 0.45)] {
            // shoulder mantle: one row of short locks
            for az in linspace(-60.0, 60.0, 4)
                .map({
                    let k = rng.uniform(-8.0, 8.0);
                    move |tt| tt + k
                })
                .map(f64::to_radians)
                .collect::<Vec<_>>()
            {
                let d = v(sx * az.cos(), az.sin(), el).unit();
                add_lock(
                    cfg,
                    &mut f,
                    ss + v(0.0, 0.0, zo),
                    d,
                    v(sx * 0.4, 0.15, -1.0),
                    rng.uniform(1.4, 1.8),
                    cfg.pick(0.7, 0.8),
                    0.05,
                    false,
                );
            }
        }
    }
    if cfg.fdm {
        // FDM cannot show the strand fur, so it keeps the original fringes of long locks
        for sx in [-1.0, 1.0] {
            let [ss, ee, ww] = arms[sx];
            let ax = (ww - ee).unit();
            let (u, vv, _) = frame(ax, v(0.0, 0.0, 1.0));
            let flow = ((ee - ww).unit() + v(0.0, 0.0, -1.2)).unit();
            for t in [0.2, 0.42, 0.64] {
                // fringe under the forearm
                for a in linspace(200.0, 340.0, 4)
                    .map({
                        let k = rng.uniform(-12.0, 12.0);
                        move |tt| tt + k
                    })
                    .map(f64::to_radians)
                    .collect::<Vec<_>>()
                {
                    add_lock(
                        cfg,
                        &mut f,
                        ee + (ww - ee) * t,
                        u * a.cos() + vv * a.sin(),
                        flow,
                        rng.uniform(1.6, 2.1),
                        0.6,
                        0.05,
                        false,
                    );
                }
            }
            for a in [150.0_f64, 210.0, 270.0].map(f64::to_radians) {
                // tuft off the elbow
                let (ue, ve, _) = frame(ee - ss, v(0.0, 0.0, 1.0));
                add_lock(
                    cfg,
                    &mut f,
                    ee,
                    ue * a.cos() + ve * a.sin() - (ww - ee).unit() * 0.6,
                    v(0.0, 0.2, -1.0),
                    1.7,
                    0.65,
                    0.05,
                    false,
                );
            }
            let [_hp, kk, aa] = legs[sx];
            for t in [0.25, 0.5, 0.72] {
                // calf locks hanging over the ankles
                for a in linspace(10.0, 170.0, 5)
                    .map({
                        let k = rng.uniform(-10.0, 10.0);
                        move |tt| tt + k
                    })
                    .map(f64::to_radians)
                    .collect::<Vec<_>>()
                {
                    add_lock(
                        cfg,
                        &mut f,
                        kk + (aa - kk) * t,
                        v(a.cos(), a.sin(), 0.0),
                        v(0.0, 0.3, -1.0),
                        rng.uniform(1.6, 2.1),
                        0.65,
                        0.05,
                        false,
                    );
                }
            }
        }
        for x in [-1.6, 0.0, 1.6] {
            // hackles down the upper back
            for t in [0.0, 0.5, 1.0] {
                let o = v(x, -1.0, z_at(29.5)) + (v(x * 1.2, 1.0, z_at(25.0)) - v(x, -1.0, z_at(29.5))) * t;
                add_lock(
                    cfg,
                    &mut f,
                    o,
                    v(x * 0.25, 1.0, 0.7 - 0.6 * t),
                    v(x * 0.15, 0.6, -1.0),
                    rng.uniform(1.8, 2.3),
                    0.75,
                    0.05,
                    false,
                );
            }
        }
    }
    // hide straps crossing on the chest and back
    for s in [-1.0, 1.0] {
        let (a0, a1) = (v(s * 4.2, -1.8, z_at(29.2)), v(-s * 3.2, -0.6, z_at(18.0)));
        let rays = linspace(0.0, 1.0, 10).map(|t| (a0 + (a1 - a0) * t, v(0.0, -1.0, 0.45).unit())).collect::<Vec<_>>();
        let (b0, b1) = (v(s * 3.8, 0.4, z_at(29.8)), v(-s * 3.0, 2.0, z_at(17.0)));
        let rays_b = linspace(0.0, 1.0, 10).map(|t| (b0 + (b1 - b0) * t, v(0.0, 1.0, 0.3).unit())).collect::<Vec<_>>();
        let band = biped::rays_points(&f, &rays, 0.0, 6.0);
        biped::strap(cfg, &mut f, &band, 1.1, 0.4, 0.08, false, 0, 0.28);
        let band = biped::rays_points(&f, &rays_b, 0.0, 6.0);
        biped::strap(cfg, &mut f, &band, 1.1, 0.4, 0.08, false, 0, 0.28);
    }
    if let Some(rp) = f.surface_point(v(0.0, -1.0, z_at(23.9)), v(0.0, -1.0, 0.3), 40.0) {
        // ring where the straps cross
        f.add(Ellipsoid(rp, v(0.75, 0.45, 0.75), basis(v(0.0, -1.0, 0.3), v(0.0, 0.0, 1.0))), 0.1);
    }
    // hide loincloth, front and back, folded with a ragged hem (tucked under the belt)
    let th = cfg.pick(1.0, 1.2);
    f.add(garb::Drape::new(-0.1, (2.2, 2.7), (-3.0, -4.7), (z_at(17.2), z_at(10.0)), th, seed + 40, (2.8, 0.4, 0.6)), 0.1);
    f.add(garb::Drape::new(0.2, (2.6, 3.0), (3.5, 5.2), (z_at(17.2), z_at(10.6)), th, seed + 41, (3.0, 0.42, 2.0)), 0.1);
    // belt with an iron buckle
    let belt = biped::rays_points(
        &f,
        &arange(0.0, 360.0, 12.0)
            .map(f64::to_radians)
            .map(|a| (v(0.0, 0.4, z_at(16.8)), v(a.cos(), a.sin(), 0.0)))
            .collect::<Vec<_>>(),
        0.0,
        7.0,
    );
    biped::strap(cfg, &mut f, &belt, 1.4, 0.5, 0.08, true, 0, 0.28);
    if let Some(bp) = f.surface_point(v(-0.7, 0.4, z_at(16.8)), v(0.0, -1.0, 0.0), 40.0) {
        let bn = f.normal(bp);
        let bt = v(0.0, 0.0, 1.0).cross(bn).unit();
        let rbb = M3([bt, bn, bt.cross(bn)]);
        let bc = bp + bn * 0.45;
        f.add(Cuboid(bc, v(0.95, cfg.pick(0.3, 0.5), 1.0), 0.18, rbb), 0.08); // frame
        f.sub(Cuboid(bc + bn * cfg.pick(0.25, 0.45), v(0.55, 0.35, 0.55), 0.1, rbb), 0.04);
        f.add(Cone(bc + bt * 0.75 + bn * 0.05, bc - bt * 0.25 + bn * 0.12, cfg.r_haft(0.3), cfg.r_haft(0.3)), 0.04); // prong
        // strap end
        f.add(Cuboid(bp + bn * 0.35 - bt * 1.9 - v(0.0, 0.0, 1.1), v(0.6, cfg.pick(0.3, 0.55), 1.3), 0.2, rbb), 0.15);
    }
    // morningstar in the clawed right hand
    morningstar(cfg, &mut f, r_grip, ms_head);
    let [hops, hclaws] = grip_hand_ops(cfg, r_grip, dms, o_r, rh, 235.0, 1.0);
    f.apply_each(&hops);
    f.apply_each(&hclaws);
    // shield strapped to the left forearm, the hand on its grip bar
    let (el, wr) = (arms[1.0][1], arms[1.0][2]);
    let fa = (wr - el).unit();
    let nrm = v(-fa[1], fa[0], 0.0); // horizontal, square to the forearm, facing forward
    let nrm = (if nrm[1] < 0.0 { nrm } else { -nrm }).unit();
    let t_sh = cfg.pick(1.0, 1.25);
    let so = 2.0;
    let sc = wr + fa * 0.9 + nrm * so; // centre grip behind the boss
    let bar_ax = nrm.cross(fa).unit();
    let rb = cfg.r_haft(0.45);
    let bar_c = wr + fa * 0.9 + nrm * (so - t_sh / 2.0 - rb - 0.05);
    f.add(Cone(bar_c - bar_ax * 2.0, bar_c + bar_ax * 2.0, rb, rb), 0.05); // grip bar
    for s in [-1.0, 1.0] {
        f.add(Cone(bar_c + bar_ax * s * 1.8, bar_c + bar_ax * s * 1.8 + nrm * (rb + 0.4), 0.5, 0.5), 0.1);
    }
    let [hops, hclaws] = grip_hand_ops(cfg, bar_c, bar_ax, -nrm, rb, 165.0, 1.0);
    f.apply_each(&hops);
    f.apply_each(&hclaws);
    for t in [0.62, 0.9] {
        // arm straps holding the shield to the forearm
        let a = el + (wr - el) * t;
        f.add(Cone(a, a + nrm * (so - t_sh / 2.0 + 0.1), 0.55, 0.55), 0.15);
        let ring = biped::rays_points(
            &f,
            &arange(0.0, 360.0, 30.0)
                .map(f64::to_radians)
                .map(|q| (a, fa.cross(nrm).unit() * q.cos() + nrm * q.sin()))
                .collect::<Vec<_>>(),
            0.0,
            3.5,
        );
        biped::strap(cfg, &mut f, &ring, 0.85, 0.4, 0.08, true, 0, 0.28);
    }
    shield(cfg, &mut f, sc, nrm, v(0.0, 0.0, 1.0), seed + 9, t_sh);
    f.floor(hh - 0.6);
    let m_body = f.to_solid()?;
    let cz = head_c + head_r * CRANIUM.0;
    let ext = head_r.inv(UP).zip(CRANIUM.1, |a, b| a * b).len();
    let head_top = cz[2] + ext - hh;
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&m_body), &[("head_top", head_top)])
}
