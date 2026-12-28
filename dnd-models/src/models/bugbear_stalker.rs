//! Bugbear Stalker (#1049), Medium, 25 mm base: a bugbear ambusher sneaking up on its victim, bent low, the long
//! left arm stretched out with the claws open to seize it, the morningstar held back out of sight in the right hand. Leaves break up its outline;
//! single boots of earlier victims hang on its belt. The latest one ran on without its left boot, and a mouse has moved in.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, frame, linspace, modulo, rot, v, Pair, M3, UP, V3};
use crate::kits::foliage::bowed_leaf;
use crate::kits::biped::{limb_ops, rays_points, strap};
use crate::kits::common::arange;
use crate::kits::fur::{fur_pass, Cap, LockFur};
use crate::kits::monster::bugbear;
use crate::kits::{claws, figure as body};
use crate::rng::Rng;
use crate::sdf::{add, ops_bounds, sub, Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

/// Mail over the whole surface of f: staggered rows of rings round the axis through o; `ref` is the radius (mm)
/// at which the rings are as wide as they are high. Below z_min (the hem) the surface stays plain and full thickness.
fn rings(f: &mut Field, o: V3, axis: V3, front: V3, ref_: f64, pitch: f64, amp: f64, z_min: f64) {
    let w = axis.unit();
    let u = (front - w * front.dot(w)).unit();
    let vv = w.cross(u);
    let n = (2.0 * PI * ref_ / pitch).round_ties_even().max(8.0); // whole number of rings, so there is no seam
    f.map(|p, d| {
        if d.abs() >= 0.35 {
            return d;
        }
        let x = p - o;
        let a = x.dot(vv).atan2(x.dot(u)) * n / (2.0 * PI);
        let z = x.dot(w) / (pitch * 0.72);
        let row = z.round_ties_even();
        let a = a - 0.5 * modulo(row, 2.0);
        let (du, dz) = ((a - a.round_ties_even()) * pitch, (z - row) * pitch * 0.72);
        let ring = (1.0 - (du.hypot(dz * 1.15) - pitch * 0.33).abs() / (pitch * 0.2)).clamp(0.0, 1.0);
        d - ((p[2] - z_min) / 0.3).clamp(0.0, 1.0) * amp * (ring - 0.4)
    });
}

/// Skirt of a mail shirt hanging under its own weight (`goblin_boss.MailSkirt`): an elliptic tube from `top` (center and
/// radii at z top.2) to `hem`, with nine soft folds deepening toward the hem, which dips front and back.
struct MailSkirt {
    top: ([f64; 2], [f64; 2], f64),
    hem: ([f64; 2], [f64; 2], f64),
    phase: f64,
}

impl Prim for MailSkirt {
    fn bbox(&self) -> (V3, V3) {
        let ((ct, rt, zt), (cb, rb, zb)) = (self.top, self.hem);
        let m = rt[0].max(rt[1]).max(rb[0]).max(rb[1]) + 0.32 + 0.6;
        (v(ct[0].min(cb[0]) - m, ct[1].min(cb[1]) - m, zb - 1.0), v(ct[0].max(cb[0]) + m, ct[1].max(cb[1]) + m, zt + 0.6))
    }
    fn at(&self, p: V3) -> f64 {
        let ((ct, rt, zt), (cb, rb, zb)) = (self.top, self.hem);
        let s = ((zt - p[2]) / (zt - zb)).clamp(0.0, 1.0);
        let mix = |a: f64, b: f64| a + (b - a) * s;
        let (dx, dy, rx, ry) = (p[0] - mix(ct[0], cb[0]), p[1] - mix(ct[1], cb[1]), mix(rt[0], rb[0]), mix(rt[1], rb[1]));
        let th = dx.atan2(-dy);
        let fold = 0.32 * s.powf(1.3) * (9.0 * th + 1.2 * (3.0 * th + self.phase).sin()).sin();
        let hem = zb - 0.3 * th.cos().powi(2) + 0.1 * (11.0 * th + self.phase).sin();
        ((((dx / rx).hypot(dy / ry) - 1.0) * rx.min(ry) - fold) * 0.8).max((p[2] - zt).max(hem - p[2]))
    }
}

/// Union of the smaller field s into f, resampled on f's grid.
fn union(f: &mut Field, s: &Field) {
    let two = V3::splat(2.0 * f.h);
    let hi = s.lo + v((s.n[0] - 1) as f64, (s.n[1] - 1) as f64, (s.n[2] - 1) as f64) * s.h;
    f.map_box(s.lo + two, hi - two, |p, d| d.min(s.sample(p)));
}

/// Leaf blade along the z axis of m from o: a diamond in section, widest at 30 % of its length ln, with a sharp point.
fn blade(o: V3, m: M3, ln: f64, half: f64, thick: f64) -> impl Prim + 'static {
    let slope = half.hypot(thick);
    let at = move |p: V3| {
        let q = m.inv(p - o);
        let t = q[2] / ln;
        let w = if t < 0.3 { 0.45 + 0.55 * (t / 0.3).max(0.0) } else { 1.0 - (t - 0.3) / 0.7 };
        let side = (q[0].abs() * thick + q[1].abs() * half - half * thick * w) / slope;
        side.max(-q[2]) * 0.9
    };
    let (e, tip) = (V3::splat(half + 0.1), o + m.0[2] * ln);
    Func(at, o.min(tip) - e, o.max(tip) + e)
}

/// Javelin from the butt a along d: shaft, socket and a leaf-shaped head with a midrib.
fn javelin_ops(cfg: &Cfg, a: V3, d: V3, ln: f64, ref_: V3) -> Vec<Op> {
    let d = d.unit();
    let (u, vv, _) = frame(d, ref_);
    let b = a + d * ln;
    let mm = M3([u, vv, d]);
    // a ground blade on resin; FDM prints a rounded leaf, whose edges are not too thin for it
    let head = if cfg.fdm { add(Ellipsoid(b + d * 1.5, v(1.0, 0.68, 1.7), mm), 0.1) } else { add(blade(b - d * 0.1, mm, 3.5, 0.95, 0.5), 0.06) };
    vec![
        add(Cone(a, b, cfg.r_haft(0.46), cfg.r_haft(0.46)), 0.0),
        add(Cone(b - d * 0.9, b + d * 0.3, cfg.r_feature(0.62), cfg.r_feature(0.5)), 0.08),
        head,
        add(Cone(b + d * 0.2, b + d * 3.0, cfg.r_feature(0.36), cfg.tip(0.2)), 0.08),
    ]
}

/// Sprig of leaves, tucked in at p and fanned out round d.
fn sprig(cfg: &Cfg, f: &mut Field, p: V3, d: V3, out: V3, ln: f64) {
    let d = d.unit();
    let side = d.cross(out).unit();
    for (a, l) in [(-0.75, 0.8), (0.7, 0.85), (0.0, 1.0)] {
        let e = (d + side * a + out * 0.12 * a.abs()).unit();
        f.add(Cone(p - d * 0.7, p + e * 0.45 * l * ln, cfg.r_feature(0.42), cfg.r_feature(0.32)), 0.1);
        f.add(bowed_leaf(cfg, p + e * 0.25, e, out, l * ln), 0.05);
    }
}

/// Boot of an earlier victim on a cord from the belt at b: its ankle at (x, y), its sole at height z.
fn trophy(cfg: &Cfg, f: &mut Field, b: V3, [x, y, z]: [f64; 3], fwd: [f64; 2], s: f64) {
    let ankle = v(x, y, z + 0.65 * s);
    let (mut ops, det) = body::boot_ops(ankle, fwd, s, z);
    ops.extend(det);
    let top = ankle + UP * 2.85 * s;
    if !cfg.fdm {
        ops.push(sub(Cone(top - UP * 0.5, top + UP * 1.6, 0.66 * s, 0.7 * s), 0.05));
    }
    f.apply_ops(&ops);
    let r = cfg.r_feature(0.3);
    let side = v(fwd[0], fwd[1], 0.0).unit().cross(UP);
    for sx in [-1.0, 1.0] {
        f.add(Cone(b, top + side * sx * 1.0 * s, r, r), 0.05); // the cord, through both sides of the shaft
    }
    f.add(Sphere(b, cfg.pick(0.5, 0.6)), 0.08); // its knot
}

/// Mouse looking out of the boot whose mouth is at c, stock-still, its paws on the rim: -y is the way it looks.
fn lodger(cfg: &Cfg, f: &mut Field, c: V3) {
    f.add(Cone(c - UP * 0.9, c + UP * 0.5, 0.85, 0.72), 0.05); // fills the shaft
    let m = rot(-20.0, 0.0, -12.0);
    let at = |x: f64, y: f64, z: f64| c + UP * 1.05 + m * v(x, y, z);
    let mut ops = vec![
        add(Ellipsoid(at(0.0, 0.0, 0.0), v(0.78, 0.88, 0.74), m), 0.2),
        add(Cone(at(0.0, -0.5, -0.12), at(0.0, -1.3, -0.16), 0.5, cfg.r_feature(0.3)), 0.15),
        add(Sphere(at(0.0, -1.5, -0.1), cfg.r_feature(0.24)), 0.04),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(at(sx * 0.74, 0.3, 0.78), v(0.66, cfg.pick(0.33, 0.52), 0.68), m), 0.08));
        if !cfg.fdm {
            ops.push(sub(Ellipsoid(at(sx * 0.76, -0.06, 0.82), v(0.4, 0.2, 0.42), m), 0.05));
        }
        ops.push(add(Sphere(at(sx * 0.46, -0.66, 0.24), cfg.pick(0.22, 0.32)), 0.02)); // wide eyes
        ops.push(add(Ellipsoid(c + v(sx * 0.62, -0.95, 0.12), v(0.3, 0.42, 0.32), M3::ID), 0.06)); // paws
    }
    f.apply_ops(&ops);
}

/// Tracks of the victim: two prints of its boots, then one of the bare left foot, which left its boot behind. Returns the
/// mud pushed up round them and the prints to cut out.
fn tracks(cfg: &Cfg, hh: f64) -> (Vec<Op>, Vec<Op>) {
    let d = v(-0.8, -0.6, 0.0);
    let left = v(0.6, -0.8, 0.0);
    let m = basis(d, UP); // columns: across, up, along
    let (mut mud, mut pits) = (Vec::new(), Vec::new());
    for (x, y, shod) in [(0.2, -2.5, true), (-4.1, -2.7, true), (-5.6, -6.8, false)] {
        let c = v(x, y, hh);
        mud.push(add(Ellipsoid(c + d * 0.6, v(1.25, 0.42, 1.55), m), 0.0));
        mud.push(add(Ellipsoid(c - d * 1.2, v(0.98, 0.42, 1.0), m), 0.3));
        let mut pit = |along: f64, across: f64, half: [f64; 2]| {
            pits.push(add(Ellipsoid(c + d * along + left * across + UP * 0.25, v(half[0], 0.55, half[1]), m), 0.04));
        };
        if shod {
            pit(0.6, 0.0, [0.82, 1.15]); // sole and heel
            pit(-1.3, 0.0, [0.6, 0.52]);
        } else {
            pit(0.45, 0.0, [0.76, 0.62]); // ball, outer edge, heel, toes
            pit(-0.35, 0.28, [0.4, 0.9]);
            pit(-1.2, 0.05, [0.52, 0.58]);
            for (i, r) in [0.28_f64, 0.17, 0.16, 0.15, 0.15].into_iter().enumerate() {
                let i = i as f64;
                pit(1.45 - 0.09 * i * i.sqrt(), -0.74 + 0.42 * i, [r.max(cfg.pick(0.0, 0.3)), r + 0.1]);
            }
        }
    }
    (mud, pits)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1049;
    let diam = 25.0;
    let (r_b, hh, _) = base_dims(diam);
    let zz = |z: f64| hh + z;
    let g = hh + 0.05;
    let lean = rot(40.0, 0.0, 0.0);
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    // trunk bent forward from the hips
    let trunk = [
        (v(0.0, 4.6, zz(14.6)), v(3.3, 2.6, 2.5), M3::ID, 0.0),
        (v(0.0, 3.0, zz(18.6)), v(3.4, 2.9, 3.0), M3::ID, 1.5),
        (v(0.0, 0.9, zz(23.2)), v(4.3, 3.0, 3.5), lean, 1.5),
        (v(0.0, 2.8, zz(25.6)), v(4.1, 2.8, 2.8), lean, 1.6),
    ];
    for (c, r, mm, k) in trunk.iter().copied() {
        ops.push(add(Ellipsoid(c, r, mm), k));
    }
    ops.push(add(Cone(v(0.0, 0.4, zz(26.2)), v(0.0, -3.0, zz(28.8)), 2.6, 2.0), 1.0)); // neck thrust forward
    let sh = Pair([-1.0, 1.0].map(|sx: f64| v(sx * 4.7, 0.4, zz(25.8))));
    for sx in [-1.0, 1.0] {
        ops.push(add(Sphere(sh[sx], 1.95), 1.2));
        ops.push(add(Ellipsoid(v(sx * 2.2, -0.9, zz(23.0)), v(2.1, 1.4, 1.9), lean), 1.0));
        // pectorals
    }
    let head_c = v(-0.2, -3.9, zz(30.2));
    let head_r = rot(6.0, 0.0, 10.0);
    let head = bugbear::head_ops(cfg, head_c, head_r);
    ops.extend(head.body);
    det.extend(head.det);
    // legs in a long, crouched stride, left foot leading
    let legs = Pair([
        [v(-2.5, 4.6, zz(14.2)), v(-4.4, 2.0, zz(8.0)), v(-4.3, 6.9, zz(3.3))],
        [v(2.5, 4.4, zz(14.2)), v(4.2, -2.0, zz(9.4)), v(4.0, -1.3, zz(3.1))],
    ]);
    for sx in [1.0, -1.0] {
        let jt = legs[sx];
        ops.extend(limb_ops(&jt, &[2.3, 1.7, 1.15], 0.8, 1.04));
        ops.push(add(Ellipsoid(jt[0] + (jt[1] - jt[0]) * 0.45, v(2.2, 2.3, 3.1), basis(jt[1] - jt[0], v(0.0, 1.0, 0.0))), 0.9));
        ops.push(add(
            Ellipsoid(
                jt[1] + (jt[2] - jt[1]) * 0.35 + v(0.0, 0.5, 0.0),
                v(1.5, 1.6, 2.2),
                basis(jt[2] - jt[1], v(0.0, 1.0, 0.0)),
            ),
            0.6,
        ));
        let (fo, fd) = bugbear::foot_ops(cfg, jt[2], v(0.12 * sx, -1.0, 0.0), 1.05, g);
        ops.extend(fo);
        det.extend(fd);
    }
    // arms: the left reaching, the right holding the morningstar low and back
    let rh = cfg.r_haft(0.6);
    let grip = v(-8.3, -1.6, zz(17.6));
    let ms_head = v(-7.0, 5.6, zz(12.6));
    let dms = (ms_head - grip).unit();
    let o_r = v(-0.7, 0.1, 0.9);
    let o_r = (o_r - dms * o_r.dot(dms)).unit();
    let el_r = v(-8.2, 2.6, zz(21.4));
    let arms = Pair([
        [sh[-1.0], el_r, grip + o_r * (rh + 0.85) + (el_r - grip).unit() * 1.1],
        [sh[1.0], v(7.4, -3.6, zz(21.7)), v(4.7, -7.0, zz(24.0))],
    ]);
    for sx in [-1.0, 1.0] {
        ops.extend(bugbear::arm_ops(arms[sx]));
    }
    let (lo, hi) = ops_bounds(&ops);
    let lo = v((lo[0] - 2.0).min(-r_b), (lo[1] - 2.0).min(-14.8), lo[2] - 2.0); // room for the claws of the reaching hand
    let hi = v((hi[0] + 2.0).max(r_b), (hi[1] + 2.0).max(r_b), zz(39.0));
    let mut f = Field::new(lo, hi, cfg.vox(cfg.pick(0.118, 0.125)));
    f.apply_ops(&ops);
    // fur
    let fur = |caps: Vec<Cap>, flow: V3, width: f64, length: f64, amp: f64, n: f64| {
        let seed = seed + n as u64;
        LockFur::plain(&caps, flow, width, length, amp, seed).strands(cfg, seed, 0.8, 0.3)
    };
    let up = v(0.0, 0.0, 1.0);
    let mut regions = vec![
        fur(vec![head.muzzle], head_r * v(0.0, 1.0, 0.35), 0.28, 0.55, 0.08, 0.0),
        fur(vec![head.skull], head_r * v(0.0, 1.0, 0.1), 0.35, 0.8, 0.12, 1.0),
    ];
    for sx in [-1.0, 1.0] {
        let [_, ee, ww] = arms[sx];
        let hp = |q: V3| head_c + head_r * q;
        regions.push(fur(
            vec![(hp(v(sx * 1.8, -0.3, -1.2)), hp(v(sx * 1.8, 1.5, -1.6)), 1.4)],
            head_r * v(sx * 0.5, 0.8, -0.6),
            0.45,
            1.2,
            0.2,
            2.0 + sx,
        ));
        regions.push(fur(vec![(ee, ee + (ww - ee) * 0.85, 1.9)], (ee - ww).unit() - up * 0.9, 0.6, 1.8, 0.24, 11.0 + sx));
        let [hpp, kk, aa] = legs[sx];
        regions.push(fur(vec![(hpp, hpp + (kk - hpp) * 0.85, 2.4)], v(0.0, 0.2, -1.0), 0.5, 1.3, 0.19, 14.0 + sx));
        regions.push(fur(vec![(kk, aa, 1.9)], v(0.0, 0.3, -1.0), 0.6, 1.8, 0.24, 17.0 + sx));
        regions.push(fur(vec![(aa, aa + v(0.15 * sx, -4.0, -2.0), 1.6)], v(0.0, -1.0, -0.4), 0.35, 0.7, 0.1, 20.0 + sx));
    }
    fur_pass(&mut f, &regions, &fur(Vec::new(), v(0.0, 0.6, -1.0), 0.55, 1.4, 0.2, 24.0), &[head.nose, head.lips], 0.9);
    f.apply_each(&det);
    f.apply_each(&head.ears);
    f.sub(Sphere(head_c + head_r * v(3.7, 1.42, 1.53), 0.34), 0.06); // an old bite out of the left ear
    // chain shirt: trunk shell with its skirt, and a sleeve on each upper arm, each with its own rings
    let (pitch, amp, t) = (cfg.pick(0.72, 1.2), cfg.pick(0.11, 0.12), 0.5);
    let mut mail = trunk.iter().copied().map(|(c, r, mm, k)| add(Ellipsoid(c, r + V3::splat(t), mm), k)).collect::<Vec<_>>();
    for sx in [-1.0, 1.0] {
        mail.push(add(Ellipsoid(v(sx * 2.2, -0.9, zz(23.0)), v(2.1 + t, 1.4 + t, 1.9 + t), lean), 1.0));
        mail.push(add(Sphere(sh[sx], 1.95 + t * 0.6), 1.2));
    }
    let z_hem = zz(10.9);
    let skirt = MailSkirt {
        top: ([0.0, 4.4], [3.6, 3.0], zz(16.6)),
        hem: ([0.0, 3.6], [4.9, 4.3], z_hem),
        phase: Rng::new(seed).uniform(0.0, 6.28),
    };
    mail.push(add(skirt, 0.5));
    let mut m = Field::new(lo, hi, f.h);
    m.apply_ops(&mail);
    for sx in [-1.0, 1.0] {
        let [ss, ee, _] = arms[sx];
        let a = (ee - ss).unit();
        let wrist = ss + (ee - ss) * 0.6;
        let (fu, fv, fw) = frame(a, UP);
        let ops =
            [add(Cone(ss, wrist, 2.15, 2.2), 0.0), sub(Cuboid(wrist + a * 2.0, v(3.0, 3.0, 1.6), 0.0, M3([fu, fv, fw])), 0.1)];
        let mut s = Field::from_ops(&ops, f.h, 0.8);
        rings(&mut s, ss, a, v(0.0, -1.0, 0.0), 2.2, pitch, amp, f64::MIN);
        union(&mut f, &s);
    }
    rings(&mut m, v(0.0, 3.6, zz(17.0)), v(0.0, -0.22, 1.0), v(0.0, -1.0, 0.0), 4.3, pitch, amp, z_hem + cfg.pick(0.35, 0.9));
    f.merge(&m);
    // shaggy ruff over the collar
    let nk = v(0.0, -3.4, 2.6).unit();
    let (fu, fv, fw) = frame(nk, UP);
    let mn = M3([fu, fv, fw]);
    let mut rr = Field::from_ops(
        &vec![
            add(Ellipsoid(v(0.0, 0.2, zz(26.7)), v(3.5, 3.2, 1.9), mn), 0.0),
            add(Ellipsoid(v(0.0, 2.6, zz(27.9)), v(2.7, 2.4, 1.2), lean), 1.0),
        ],
        f.h,
        1.0,
    );
    fur_pass(&mut rr, &[] as &[LockFur], &fur(Vec::new(), v(0.0, 0.75, -0.6), 0.6, 1.9, 0.34, 30.0), &[], 0.9);
    union(&mut f, &rr);
    // belt and buckle over the mail
    let zb = 16.4;
    let belt = rays_points(
        &f,
        &arange(0.0, 360.0, 12.0)
            .map(f64::to_radians)
            .map(|a| (v(0.0, 3.9, zz(zb)), v(a.sin(), -a.cos(), 0.0)))
            .collect::<Vec<_>>(),
        0.0,
        6.0,
    );
    strap(cfg, &mut f, &belt, 1.4, 0.55, 0.08, true, 0, 0.0);
    if let Some(bp) = f.surface_point(v(-0.2, 3.9, zz(zb)), v(0.0, -1.0, 0.0), 8.0) {
        let bn = v(0.0, -1.0, 0.0);
        let bt = v(1.0, 0.0, 0.0);
        let rb = M3([bt, bn, bt.cross(bn)]);
        let bc = bp + bn * 0.1;
        f.add(Cuboid(bc, v(1.05, 0.5, 1.05), 0.18, rb), 0.08);
        f.sub(Cuboid(bc + bn * 0.45, v(0.6, 0.32, 0.6), 0.1, rb), 0.04);
        f.add(Cone(bc + bt * 0.8 + bn * 0.2, bc - bt * 0.5 + bn * 0.25, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.04);
        f.add(Cuboid(bp - bt * 1.9 + v(0.0, 0.1, -1.0), v(0.6, cfg.pick(0.5, 0.65), 1.5), 0.2, rb), 0.12);
        // strap end
    }
    // six javelins in a hide quiver across the back, on a baldric
    let (qa, qb) = (v(2.5, 7.5, zz(17.0)), v(-1.5, 6.9, zz(27.4)));
    let qd = (qb - qa).unit();
    let (qu, qv, _) = frame(qd, v(0.0, 1.0, 0.0));
    let mq = M3([qu, qv, qd]);
    // the hide still has its hair on, except along the seam
    let seam = if qv[1] > 0.0 { qv } else { -qv };
    let mut hide = Field::from_ops(&[add(Cone(qa, qb, 1.6, 1.85), 0.0)], f.h, 1.0);
    let bare = [(qa + (qb - qa) * 0.22 + seam * 1.7, qa + (qb - qa) * 0.86 + seam * 1.8, 0.5)];
    fur_pass(&mut hide, &[] as &[LockFur], &fur(Vec::new(), -qd, 0.6, 1.7, 0.24, 40.0), &bare, 0.9);
    union(&mut f, &hide);
    let mut q_ops = Vec::new();
    for tt in [0.08, 0.97] {
        // bound at the mouth and the foot
        q_ops.push(add(Ellipsoid(qa + (qb - qa) * tt, v(2.12, 2.12, 0.55), mq), 0.08));
    }
    f.apply_ops(&q_ops);
    f.sub(Cuboid(qb + qd * 2.4, v(2.6, 2.6, 1.6), 0.0, mq), 0.05); // open mouth
    f.sub(Cone(qb - qd * 0.2, qb + qd * 2.0, 1.2, 1.2), 0.1);
    for j in 0..6 {
        let a = 2.0 * PI * j as f64 / 5.0;
        let off = if j < 5 { qu * a.cos() + qv * a.sin() } else { V3::default() };
        let o = qb - qd * 3.0 + off * 0.95;
        f.apply_ops(&javelin_ops(cfg, o, qd + off * 0.11, 8.6 + [0.0, 0.9, 0.3, 1.1, 0.5, 1.9][j], qv));
    }
    for tt in [0.3, 0.42, 0.54, 0.66, 0.78] {
        // laced seam down the outer side
        let c = qa + (qb - qa) * tt + seam * 1.72;
        f.add(Cone(c - qu * 0.55 - qd * 0.25, c + qu * 0.55 + qd * 0.25, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.05);
    }
    f.add(Ellipsoid(qa + (qb - qa) * 0.45 - v(0.0, 1.8, 0.0), v(1.4, 1.6, 3.6), mq), 0.3); // bedded on the back
    let (a0, a1) = (v(-3.4, 0.6, zz(26.4)), v(3.6, 3.4, zz(17.6)));
    let rays = linspace(0.0, 1.0, 13).map(|q| (a0 + (a1 - a0) * q, v(0.12 * (q - 0.3), -1.0, 0.25).unit())).collect::<Vec<_>>();
    let line = rays_points(&f, &rays, 0.0, 6.0);
    strap(cfg, &mut f, &line, 1.25, 0.5, 0.08, false, 0, 0.0);
    // a gash in the mail over the right side of the belly, closed with three thongs
    if let Some(p) = f.surface_point(v(0.0, 3.5, zz(19.8)), v(-0.55, -0.85, 0.0), 8.0) {
        let n = v(-0.55, -0.85, 0.0).unit();
        let along = (UP + n.cross(UP) * 0.5).unit();
        let side = along.cross(n);
        f.sub(Ellipsoid(p + n * 0.1, v(0.45, 0.42, 1.7), M3([side, n, along])), 0.05);
        let r = cfg.r_feature(0.3);
        for t in [-0.95, 0.0, 0.95] {
            let c = p + along * t - n * 0.02;
            f.add(Cone(c - side * 0.75 - along * 0.12, c + side * 0.75 + along * 0.12, r, r), 0.05);
        }
    }
    // a ringed tail hangs from the foot of the quiver
    let tail = [v(2.2, 7.8, zz(15.8)), v(1.9, 7.95, zz(14.4)), v(1.7, 8.0, zz(13.0)), v(1.55, 8.05, zz(11.6)), v(1.5, 8.1, zz(10.3))];
    for (w, r) in tail.windows(2).zip([0.8, 0.92, 0.95, 0.85]) {
        f.add(Cone(w[0], w[1], 0.62, r), 0.05); // each ring of hair flares over the next
    }
    f.add(Cone(tail[4], tail[4] - UP * 1.2, 0.68, cfg.r_feature(0.32)), 0.05);
    // single boots of earlier victims on the left hip
    for (dir, at, fwd, s) in [
        (v(1.0, 0.08, 0.0), [5.5, 4.4, zz(11.4)], [0.12, -1.0], 0.62),
        (v(0.8, 0.6, 0.0), [4.3, 6.5, zz(10.6)], [0.5, 0.85], 0.52),
    ] {
        if let Some(b) = f.surface_point(v(0.0, 3.9, zz(zb)), dir, 8.0) {
            trophy(cfg, &mut f, b, at, fwd, s);
        }
    }
    // leaves tucked into the ruff and under the baldric break up its outline
    for (from, dir, d, ln) in [
        (v(1.2, 1.6, zz(26.5)), v(0.6, 0.15, 0.8), v(0.5, 0.25, 0.85), 3.0),
        (a0, v(-0.1, -0.8, 0.55), v(-0.55, -0.35, 0.75), 2.7),
    ] {
        if let Some(p) = f.surface_point(from, dir, 6.0) {
            sprig(cfg, &mut f, p, d, v(0.0, -1.0, 0.3), ln);
        }
    }
    // morningstar in the right hand
    bugbear::morningstar(cfg, &mut f, grip, ms_head);
    let (hops, hclaws) = bugbear::grip_hand_ops(cfg, grip, dms, o_r, rh, 235.0, 1.0);
    f.apply_each(&hops);
    f.apply_each(&hclaws);
    // the open left hand
    let [_, ee, ww] = arms[1.0];
    let mut lh = Vec::new();
    claws::hand(
        cfg,
        &mut lh,
        ww + (ww - ee).unit() * 0.3,
        v(-0.32, -0.75, 0.45).unit(),
        v(-0.45, -0.35, -0.85),
        cfg.pick(1.5, 1.42),
        20.0,
        20.0,
        0.75,
        24.0,
    );
    f.apply_ops(&lh);
    // ground: the lost boot, stones
    let (mut bo, bd) = body::boot_ops(v(0.2, -7.6, zz(0.7)), [-1.0, -0.35], 1.0, g);
    bo.extend(bd);
    bo.extend(vec![
        sub(Cuboid(v(0.2, -7.6, zz(5.0)), v(1.8, 1.8, 1.3), 0.0, rot(12.0, 14.0, 0.0)), 0.1),
        sub(Cone(v(0.2, -7.6, zz(cfg.pick(2.4, 3.9))), v(0.2, -7.6, zz(5.0)), cfg.pick(0.66, 0.6), 0.72), 0.1),
    ]);
    // its laces, one end trailing on the ground
    let (fw, across) = (v(-1.0, -0.35, 0.0).unit(), v(0.35, -1.0, 0.0).unit());
    let boot = v(0.2, -7.6, 0.0);
    let lace = cfg.r_feature(0.3);
    for (z, half) in [(1.85, 0.6), (2.6, 0.55)] {
        let c = boot + fw * 1.12 + UP * zz(z);
        bo.push(add(Cone(c - across * half, c + across * half, lace, lace), 0.05));
    }
    let end = [(1.15, 0.5, 2.6), (1.35, 1.0, 1.4), (1.7, 1.7, 0.35), (2.9, 1.9, 0.3), (3.6, 1.3, 0.3)];
    let end = end.map(|(a, b, z)| boot + fw * a + across * b + UP * zz(z));
    bo.push(add(Tube::new(&end, &[lace; 5], true), 0.05));
    f.apply_ops(&bo);
    lodger(cfg, &mut f, v(0.2, -7.6, zz(3.6)));
    for (x, y, r) in [(8.6, 4.6, 1.3), (7.2, 6.8, 0.9), (0.6, 9.4, 1.0)] {
        f.add(Ellipsoid(v(x, y, zz(0.2)), v(r, r * 0.8, r * 0.7), rot(10.0, 15.0, 40.0 * x)), 0.15);
    }
    f.floor(hh - 0.6);
    let cz = head_c + head_r * bugbear::CRANIUM.0;
    let head_top = cz[2] + (0..3).map(|i| (head_r.0[i][2] * bugbear::CRANIUM.1[i]).powi(2)).sum::<f64>().sqrt() - hh;
    let (mud, pits) = tracks(cfg, hh);
    let [mud, pits] = [mud, pits].map(|ops| Field::from_ops(&ops, cfg.vox(0.12), 0.5));
    let base = textured_base(diam, Style::Earth, seed, cfg)?.union(&mud.to_solid()?).difference(&pits.to_solid()?);
    figure(base.union(&f.to_solid()?), &[("head_top", head_top)])
}
