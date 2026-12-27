//! Human Monk (#30), Medium, 25 mm base: a martial-arts monk in a deep horse stance (feet wide, toes turned out,
//! knees bent out over the toes, hips low, back upright), the right fist driven straight forward at chest height
//! (palm down) and the left fist chambered at the hip (palm up, elbow back).
use crate::bases::{base_dims, on_base, Style};
use crate::geom::{basis, linspace, v, Pair, M3, UP, V3};
use crate::kits::bandit;
use crate::kits::garb::{cloth_noise, strip_along};
use crate::kits::human::bare_foot_ops;
use crate::kits::pose::{self, Joints, Pose};
use crate::kits::prims::Skirt;
use crate::sdf::{add, ops_bounds, rod, sub, Cone, Cuboid, Ellipsoid, Field, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

/// Height of the crown above the base top.
const CROWN: f64 = 30.2;
const FRONT: V3 = v(0.0, -1.0, 0.0);

/// Horse stance over the ground g, one fist punching, the other drawn back to the hip.
fn stance(h: f64, g: f64) -> Joints {
    let s = 1.2;
    let za = g + 1.35 * s;
    let mut p = Pose {
        scale: s,
        pelvis: v(0.0, 0.5, 0.0),
        pelvis_rot: v(4.0, 0.0, 6.0),
        chest_rot: v(-5.0, 0.0, -10.0),
        head_rot: v(5.0, 0.0, 4.0),
        ankle: Pair([v(-6.1, 0.2, za), v(6.1, 0.9, za)]),
        toe: Pair([v(-0.5, -0.87, 0.0), v(0.5, -0.87, 0.0)]),
        knee_pole: Pair([v(-1.0, -0.45, 0.0), v(1.0, -0.45, 0.0)]),
        hand: Pair([v(-1.0, -9.3, 0.0), v(4.2, 0.6, 0.0)]),
        elbow_pole: Pair([v(-0.5, 0.2, -1.0), v(0.35, 1.0, -0.3)]),
        ..Pose::default()
    };
    // raise the pelvis until the crown is at its height, then place the hands
    let j = pose::solve_pose(&p);
    let z = h + CROWN - (j.crown[2] - j.pelvis[2]);
    p.pelvis = v(0.0, 0.5, z);
    let chest = pose::solve_pose(&p).chest[2];
    p.hand = Pair([v(-1.0, -9.3, chest + 2.0 * s), v(4.0, 0.4, z + 1.9 * s)]);
    pose::solve_pose(&p)
}

/// Closed fist at c: knuckles toward fw (the punching face), back of the hand toward bk, thumb on the `thumb` side:
/// (body ops, detail ops).
fn fist(cfg: &Cfg, c: V3, fw: V3, bk: V3, thumb: V3, s: f64) -> (Vec<Op>, Vec<Op>) {
    let fw = fw.unit();
    let bk = bk.perp(fw).unit();
    let ax = (thumb.perp(fw).perp(bk)).unit();
    let m = M3([fw, bk, ax]);
    let q = |f: f64, b: f64, a: f64| c + (fw * f + bk * b + ax * a) * s;
    let r = |r: f64| cfg.r_feature(r * s);
    let body = vec![
        add(Ellipsoid(q(0.0, 0.1, 0.0), v(1.0, 0.82, 0.98) * s, m), 0.25 * s),
        add(Ellipsoid(q(-0.55, 0.0, 0.0), v(0.7, 0.62, 0.85) * s, m), 0.3 * s),
    ];
    let mut det = Vec::new();
    for i in (0..4).map(f64::from) {
        let z = -0.66 + 0.44 * i;
        det.push(add(Sphere(q(0.78, 0.5, z), r(0.29 - 0.02 * i)), 0.1 * s)); // knuckle
        det.push(add(Cone(q(0.95, 0.25, z), q(0.7, -0.65, z), r(0.27), r(0.25)), 0.1 * s)); // first joint, curled under
        det.push(add(rod(q(0.7, -0.65, z), q(0.15, -0.72, z), r(0.24)), 0.1 * s));
        // finger tip tucked into the palm
    }
    for z in [-0.44, 0.0, 0.44] {
        det.push(sub(rod(q(1.12, 0.45, z), q(0.95, -0.75, z), 0.06 * s), 0.04 * s));
        // groove between the fingers
    }
    // thumb: from the base of the palm across the front of the first two fingers
    det.push(add(Cone(q(-0.5, -0.45, 0.9), q(0.4, -0.55, 0.75), r(0.33), r(0.27)), 0.12 * s));
    det.push(add(Cone(q(0.4, -0.55, 0.75), q(0.95, -0.62, 0.05), r(0.27), r(0.24)), 0.1 * s));
    (body, det)
}

/// Surface points of the chest along rays from the chest center toward targets in the frame of the chest.
fn lapel_path(f: &Field, jt: &Joints, targets: &[V3]) -> Vec<V3> {
    let o = jt.chest + jt.rc * (v(0.0, 0.25, 0.4) * jt.s);
    targets.iter().filter_map(|&q| f.surface_point(o, jt.rc * q, 8.0)).collect()
}

/// Bandage round a limb from a to b: six slanted turns of tube radius rr, their radius running from r0 to r1.
fn wraps(f: &mut Field, a: V3, b: V3, r0: f64, r1: f64, rr: f64, side: V3) {
    let m = basis(b - a, side);
    for i in 0..6 {
        let t = (f64::from(i) + 0.5) / 6.0;
        let tilt = if i % 2 == 0 { 0.22 } else { 0.132 };
        f.add(Ring(a.lerp(b, t), (m.0[2] + m.0[0] * tilt).unit(), r0 + (r1 - r0) * t + 0.02, rr), 0.06);
    }
}

/// Fold of the cloth between the surface points above p and q in the directions d and e.
fn crease(f: &mut Field, (p, d): (V3, V3), (q, e): (V3, V3), reach: f64, r: f64) {
    if let (Some(a), Some(b)) = (f.surface_point(p, d, reach), f.surface_point(q, e, reach)) {
        f.sub(rod(a, b, r), 0.06);
    }
}

/// Wide gi sleeves to just below the elbow, open at the cuff, over wrapped forearms.
fn sleeves(cfg: &Cfg, f: &mut Field, jt: &Joints) {
    let (s, up) = (jt.s, jt.rc * UP);
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (jt.sh[sx], jt.elbow[sx], jt.wrist[sx]);
        let af = (wr - el).unit();
        let end = el + af * 1.5 * s;
        // starts below the deltoid cap: no ball shoulder
        f.add(Cone(sh + (el - sh).unit() * 0.45 * s - up * 0.1 * s, el, 1.12 * s, 1.22 * s), 0.5);
        f.add(Cone(el, end, 1.22 * s, 1.55 * s), 0.3);
        f.add(Ellipsoid(el.lerp(end, 0.55) - up * 0.45 * s, v(1.2, 1.2, 1.05) * s, basis(af, up)), 0.35); // sagging
        let m = basis(el - sh, up);
        for th in [-60.0f64, 0.0, 60.0].map(f64::to_radians) {
            let out = m.0[1] * th.cos() + m.0[0] * th.sin();
            crease(f, (sh.lerp(el, 0.3), out), (el.lerp(end, 0.5), out.perp(af).unit()), 3.0, 0.09 * s);
        }
        f.add(Ring(end - af * 0.12, af, 1.5 * s, cfg.r_feature(0.22 * s)), 0.08); // hem
        f.sub(Cone(end - af * 0.7 * s, end + af * 0.4, 0.7 * s, 1.55 * s - 0.78), 0.1); // open cuff
        f.add(Cone(el + af * 0.4 * s, wr, 0.8 * s, 0.6 * s), 0.2);
        f.add(Ellipsoid(el.lerp(wr, 0.32), v(0.84, 0.84, 1.4) * s, basis(af, UP)), 0.3);
        wraps(f, el + af * 1.7 * s, wr + af * 0.15, 0.82 * s, 0.62 * s, cfg.r_feature(0.19 * s), UP);
        pose::sleeve_folds(f, el, sh, 1.3 * s, 3, s, wr - el);
    }
}

/// Trousers bloused at mid-shin; shins wrapped down to the ankle.
fn trousers(cfg: &Cfg, f: &mut Field, jt: &Joints) {
    let s = jt.s;
    for sx in [-1.0, 1.0] {
        let (kn, an) = (jt.knee[sx], jt.ankle[sx]);
        let sd = (an - kn).unit();
        let m = basis(sd, FRONT);
        let hem = kn.lerp(an, 0.42);
        f.add(Ellipsoid(hem, v(1.32, 1.32, 1.0) * s, m), 0.35);
        f.add(Ring(hem + sd * 0.55 * s, sd, s, cfg.r_feature(0.2 * s)), 0.25);
        wraps(f, hem + sd * 0.9 * s, an + sd * 0.1, 0.98 * s, 0.76 * s, cfg.r_feature(0.2 * s), FRONT);
        pose::sleeve_folds(f, kn, jt.hip[sx], 1.6 * s, 3, s, an - kn);
        for a in [-40.0f64, 0.0, 40.0].map(f64::to_radians) {
            let out = m.0[1] * a.cos() + m.0[0] * a.sin();
            crease(f, (kn.lerp(an, 0.08), out), (kn.lerp(an, 0.36), out), 4.0, 0.09 * s);
        }
    }
}

/// Collar and crossed lapels: the under lapel (right panel) first, then the outer one over it.
fn lapels(cfg: &Cfg, f: &mut Field, jt: &Joints) {
    let s = jt.s;
    let under = [v(0.55, 0.95, 3.0), v(1.3, -0.2, 2.85), v(1.15, -1.6, 1.6), v(0.55, -2.2, 0.4), v(-0.25, -2.3, -0.6)];
    let outer = [v(-1.3, -0.2, 2.85), v(-1.1, -1.6, 1.7), v(-0.45, -2.2, 0.55), v(0.45, -2.3, -0.65), v(1.35, -2.0, -1.8), v(2.2, -1.4, -2.75)];
    let (under, outer) = (lapel_path(f, jt, &under), lapel_path(f, jt, &outer));
    let t = cfg.fdm_min(0.38, 0.6);
    strip_along(f, &under, 1.15 * s, t, 0.1);
    let collar = linspace(-1.75, 1.75, 15).map(|a| jt.chest + jt.rc * (v(a.sin() * 1.5, 0.3 + a.cos() * 1.4, 2.95 - 0.12 * a.abs()) * s));
    for q in collar.collect::<Vec<_>>().windows(2) {
        f.add(rod(q[0], q[1], 0.5 * s), 0.15);
    }
    strip_along(f, &outer, 1.15 * s, t + 0.06, 0.08);
    for q in outer.windows(2) {
        let [a, b] = [q[0], q[1]].map(|q| q + f.normal(q) * 0.05);
        f.sub(rod(a, b, 0.06), 0.02); // edge line along the inner side
    }
}

/// Sash: wide band round the waist, knot at the left front, two hanging ends.
fn sash(cfg: &Cfg, f: &mut Field, jt: &Joints, waist: V3) {
    let (s, rp) = (jt.s, jt.rp);
    let belt = pose::surface_ring(f, waist, rp * UP, rp * FRONT, 44, 0.06, 12.0, None);
    pose::add_strap(f, &belt, waist, 1.5 * s, cfg.fdm_min(0.5, 1.0), true, 0.12, 2.5);
    let out = (rp * v(0.5, -1.0, 0.0)).unit();
    let Some(q) = f.surface_point(waist, out, 8.0) else { return };
    let knot = q + out * 0.35 * s;
    let side = basis(out, UP).0[0] * 0.6 * s;
    f.add(Ellipsoid(knot, v(0.55, 0.85, 0.7) * s, basis(UP, out)), 0.15);
    f.sub(rod(knot + out * 0.5 * s - side, knot + out * 0.5 * s + side, 0.06 * s), 0.03);
    let t = cfg.fdm_min(0.78, 1.1);
    for (a, l) in [(14.0f64, 4.6), (-12.0, 3.6)] {
        let down = v(a.to_radians().sin(), 0.0, -1.0) * l;
        let mut pts = vec![knot];
        for u in linspace(0.25, 1.0, 4) {
            let o = knot + down * u + out * 0.8;
            pts.push(f.surface_point(o, -out, 3.0).map_or(o - out * 0.6, |q| q + out * (t * 0.5 + 0.05)));
        }
        for q in pts.windows(2) {
            let half = v(0.62 * s, t / 2.0, (q[1] - q[0]).len() / 2.0 + 0.1);
            f.add(Cuboid(q[0].lerp(q[1], 0.5), half, (0.45 * t).min(0.12), basis(q[1] - q[0], out)), 0.12);
        }
        let edge = basis(pts[4] - pts[3], out).0[0] * 0.4 * s;
        f.sub(rod(pts[4] + out * t * 0.6 - edge, pts[1] + out * t * 0.6, 0.06), 0.02);
        // fold line
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (diam, seed) = (25.0, 30);
    let (_, h, r_top) = base_dims(diam);
    let g = h - 0.15;
    let jt = stance(h, g);
    let (s, hs, pel) = (jt.s, jt.hs, jt.pelvis);
    let mut ops = pose::torso_ops(&jt, 0.0, 1.02);
    ops.extend(bandit::torso_extra_ops(&jt));
    ops.push(add(Ellipsoid(jt.chest + jt.rc * v(0.0, 0.0, -0.4) * s, v(3.45, 2.45, 3.0) * s, jt.rc), 0.8)); // loose jacket body
    let mut feet = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(bandit::arm_ops(&jt, sx, 1.0, true));
        ops.extend(bandit::leg_ops(&jt, sx, 1.1));
        let (b, d) = bare_foot_ops(cfg, jt.ankle[sx], jt.toe[sx], g, s * 0.95, 1.0);
        ops.extend(b);
        feet.extend(d);
    }
    // head: brows drawn down toward the nose, nasolabial lines, a crease between the brows
    let (hb, hd) = bandit::head_ops(cfg, &jt, false, false, 1.0, 0.0, true);
    let mut head: Vec<Op> = hb.into_iter().chain(hd).collect();
    let p = |x: f64, y: f64, z: f64| jt.on_head(v(x, y, z));
    for sx in [-1.0, 1.0] {
        head.push(add(Cone(p(sx * 0.22, -2.2, 0.22), p(sx * 1.05, -2.0, 0.5), cfg.r_feature(0.17 * hs), cfg.r_feature(0.13 * hs)), 0.07));
        head.push(sub(rod(p(sx * 0.35, -2.4, -1.15), p(sx * 0.62, -2.28, -1.62), 0.06 * hs), 0.04));
    }
    head.push(sub(rod(p(0.0, -2.36, 0.18), p(0.0, -2.3, 0.62), 0.06 * hs), 0.03));
    // skirt of the jacket below the sash
    let waist = pel + jt.rp * UP * 1.45 * s;
    let skirt = Skirt {
        flare: 0.32,
        open: (0.0, 0.0),
        folds: (0.16, 11.0),
        hem_amp: 0.18,
        vent: 0.0,
        yaw: 14.0,
        ..Skirt::new(v(pel[0], pel[1] - 0.05, 0.0), 3.35 * s, 2.55 * s, waist[2] + 0.2, pel[2] - 2.6 * s, cfg.pick(0.8, 1.15))
    };
    // right fist: palm down, thumb toward the midline; left: palm up, thumb outward
    let (lh, rh) = (jt.hand[1.0], jt.hand[-1.0]);
    let mut fists = Vec::new();
    for (sx, out, back) in [(-1.0, 0.15, UP), (1.0, 0.1, -UP)] {
        let fw = (jt.hand[sx] - jt.wrist[sx]).unit();
        let (b, d) = fist(cfg, jt.hand[sx] + fw * out, fw, back, v(1.0, 0.0, 0.0), s * 0.95);
        fists.push((b, d));
    }
    let skirt = [add(skirt, 0.3)];
    let boxes = [&ops[..], &head, &fists[0].0, &fists[1].0, &skirt].map(ops_bounds);
    let (lo, hi) = boxes.into_iter().reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).expect("five groups of parts");
    let (lo, hi) = (lo - V3::splat(1.6), hi + V3::splat(1.6));
    let lo = v(lo[0].min(-r_top), lo[1].min(-r_top), lo[2].max(h - 1.0));
    let mut f = Field::new(lo, v(hi[0].max(r_top), hi[1].max(r_top), hi[2]), cfg.vox(cfg.pick(0.1, 0.105)));
    f.apply_each(&ops);
    f.apply_each(&feet);
    f.apply_each(&skirt);
    sleeves(cfg, &mut f, &jt);
    trousers(cfg, &mut f, &jt);
    cloth_noise(&mut f, seed, 0.04, 1.3, &[(jt.head, 3.2 * hs), (lh, 2.2), (rh, 2.2)]);
    lapels(cfg, &mut f, &jt);
    sash(cfg, &mut f, &jt, waist);
    f.apply_each(&head);
    for (b, d) in fists {
        f.apply_each(&b);
        f.apply_each(&d);
    }
    f.floor(h - 0.6);
    let body = f.to_solid()?;
    figure(on_base(cfg, diam, Style::Flagstone, seed, &[body])?, &[("crown", jt.crown[2] - h)])
}
