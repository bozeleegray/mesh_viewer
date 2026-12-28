//! Tabaxi Rogue (#33), Medium, 25 mm base: a lithe cat-folk swashbuckler in a fencing lunge, the left foot
//! forward, the right leg stretched back, the right arm thrusting a curved scimitar and the left hand held
//! back at the hip with a reversed main-gauche parrying dagger.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, basis, linspace, rot, v};
use crate::kits::fur::{Cap, FurRegion, fur_pass};
use crate::kits::limbs::FlatCone;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::prims::{Blade, Diff};
use crate::kits::{bandit, biped, human, monster, pose};
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const CROWN: f64 = 32.0;
pub const CRANIUM: V3 = v(1.75, 1.85, 1.6);
pub const HEAD_SC: f64 = 1.05;
const S: f64 = 1.12;
const TAIL_YZ: [[f64; 2]; 10] =
    [[0.0, 0.0], [1.2, 0.2], [2.4, 0.9], [3.1, 2.0], [3.4, 3.3], [3.1, 4.6], [2.4, 5.7], [1.6, 6.4], [0.7, 6.6], [0.1, 6.2]];
/// The joints with the head held level and facing forward whatever the torso does, and the center and scale of the cat head.
fn joints(p: &Pose) -> (Joints, V3, f64) {
    let mut jt = p.solve();
    jt.rh = rot(2.0, 0.0, 0.0);
    jt.head = jt.neck + jt.rh * v(0.0, -0.15, 0.55 * jt.s + 2.05 * jt.hs);
    let sc = jt.hs * HEAD_SC;
    let c = jt.head + jt.rh * v(0.0, -0.1 * jt.hs, -0.45 * jt.hs);
    let high = jt.rh.inv(v(0.0, 0.0, 1.0)).zip(CRANIUM, |a, b| a * b).len();
    jt.crown = c + v(0.0, 0.0, high * sc);
    (jt, c, sc)
}

fn pose(hh: f64) -> (Pose, f64) {
    let g = hh - 0.15;
    let zh = g + 2.76; // hock centre: the heel is 2.2 mm above the ground
    let mut p = Pose {
        scale: S,
        pelvis: v(0.0, 2.0, 0.0),
        pelvis_rot: v(4.0, 0.0, 8.0),
        chest_rot: v(11.0, 0.0, 12.0),
        head_rot: v(0.0, 0.0, 0.0),
        ankle: Sides(v(-2.2, 7.8, zh), v(2.0, -3.2, zh)),
        toe: Sides(v(0.0, -1.0, 0.0), v(0.0, -1.0, 0.0)),
        knee_pole: Sides(v(-0.05, -0.5, -0.4), v(0.05, -1.0, 0.0)),
        hand: Sides(v(-2.8, -5.0, hh + 18.5), v(3.5, 2.6, hh + 13.0)),
        elbow_pole: Sides(v(-0.6, 0.2, -0.6), v(0.7, 1.0, -0.4)),
        ..Pose::default()
    };
    let j0 = joints(&p).0;
    p.pelvis = v(0.0, 2.0, hh + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p, g)
}

/// An ear: its direction, foot, tip, thickness and the direction across it.
pub struct Ear {
    ax: V3,
    foot: V3,
    tip: V3,
    t: f64,
    wd: V3,
}

/// Feline head (local -Y forward, +X the figure's left). Returns (body ops, detail ops, ear/fur ops), the eyes and the ears.
pub fn cat_head_ops(cfg: &Cfg, cc: V3, rrr: M3, s: f64) -> ([Vec<Op>; 3], Vec<V3>, Vec<Ear>) {
    let pp = |q: V3| cc + rrr * (q * s);
    let ee = |q: V3, r: V3, rr: Option<M3>| Ellipsoid(pp(q), r * s, rr.map_or(rrr, |rr| rrr * rr));
    // rounded cranium jaw mass brow ridge nose bridge chin
    let mut body = vec![
        add(ee(v(0.0, 0.0, 0.0), CRANIUM, None), 0.0),
        add(ee(v(0.0, -0.75, -0.95), v(1.2, 1.15, 0.7), None), 0.5 * s),
        add(ee(v(0.0, -1.5, 0.62), v(1.3, 0.45, 0.28), None), 0.3 * s),
        add(ee(v(0.0, -1.8, -0.3), v(0.5, 0.6, 0.5), None), 0.3 * s),
        add(ee(v(0.0, -1.8, -1.28), v(0.5, 0.45, 0.35), None), 0.25 * s),
    ];
    for sx in [-1.0, 1.0] {
        body.push(add(ee(v(sx * 0.98, -0.8, -0.78), v(0.85, 0.95, 0.75), None), 0.5 * s)); // cheeks
        body.push(add(ee(v(sx * 0.55, -1.95, -0.72), v(0.62, 0.55, 0.5), None), 0.2 * s)); // whisker pads
        body.push(add(ee(v(sx * 0.85, -1.45, 0.58), v(0.55, 0.38, 0.2), Some(rot(0.0, -sx * 14.0, 0.0))), 0.2 * s)); // brow arches
    }
    let mut det = Vec::new();
    // nose pad with nostril dimples; philtrum and the Y of the mouth
    det.push(add(ee(v(0.0, -2.5, -0.42), v(0.35, 0.25, 0.22), None), 0.1 * s));
    for sx in [-1.0, 1.0] {
        det.push(sub(Sphere(pp(v(sx * 0.14, -2.72, -0.46)), 0.1), 0.04));
    }
    det.push(sub(Cone(pp(v(0.0, -2.62, -0.58)), pp(v(0.0, -2.5, -1.0)), 0.08, 0.08), 0.05));
    for sx in [-1.0, 1.0] {
        det.push(sub(Cone(pp(v(0.0, -2.5, -1.0)), pp(v(sx * 0.55, -2.25, -1.12)), 0.06, 0.06), 0.04));
    }
    let mut eyes = Vec::new();
    for sx in [-1.0, 1.0] {
        let sl = rot(0.0, -sx * 15.0, 0.0); // almond slant: outer corner up
        let ec = pp(v(sx * 0.82, -1.5, 0.12));
        eyes.push(ec);
        det.push(sub(ee(v(sx * 0.82, -1.58, 0.12), v(0.62, 0.34, 0.36), Some(sl)), 0.1)); // almond socket
        det.push(add(Sphere(ec, 0.42 * s * 0.95), 0.03)); // eyeball
        det.push(add(ee(v(sx * 0.82, -1.7, 0.44), v(0.58, 0.28, 0.15), Some(sl)), 0.07)); // upper lid
        det.push(add(ee(v(sx * 0.82, -1.69, -0.2), v(0.5, 0.25, 0.1), Some(sl)), 0.06)); // lower lid
        if !cfg.fdm {
            // vertical slit pupil (too fine for FDM)
            det.push(sub(Cone(pp(v(sx * 0.82, -1.93, -0.12)), pp(v(sx * 0.82, -1.93, 0.38)), 0.07, 0.07), 0.03));
        }
        // whisker roots: three tiny dots on each pad
        for dv in [v(0.55, -0.8, 0.25), v(0.85, -0.5, -0.1), v(0.5, -0.8, -0.45)] {
            let dv = v(dv[0] * sx, dv[1], dv[2]).zip(v(0.62, 0.55, 0.5), |a, b| a / b).unit();
            let q = v(sx * 0.55, -1.95, -0.72) + dv.zip(v(0.62, 0.55, 0.5), |a, b| a * b);
            det.push(add(Sphere(pp(q), cfg.r_feature(0.1)), 0.02));
        }
    }
    let mut fx = Vec::new();
    // cheek ruffs: four tapered fur tufts per side flaring out and down below the ears
    for sx in [-1.0, 1.0] {
        for i in 0..4 {
            let b = v(sx * (1.3 + 0.02 * i as f64), -0.45 - 0.1 * i as f64, -0.2 - 0.28 * i as f64);
            let tp = v(sx * (2.3 + 0.18 * (i % 2) as f64 - 0.1 * i as f64), -0.15 + 0.3 * i as f64, -0.75 - 0.4 * i as f64);
            fx.push(add(Cone(pp(b), pp(tp), cfg.r_feature(0.35), cfg.r_feature(0.2)), 0.1));
        }
    }
    // ears: tall flat triangles, cupped, with inner tufts
    let ear_t = cfg.fdm_min(0.82, 1.2);
    let mut ears = Vec::new();
    let fwd = rrr * v(0.0, -1.0, 0.0);
    for sx in [-1.0, 1.0] {
        let a_l = v(sx * 20.0_f64.to_radians().sin(), -0.12, 20.0_f64.to_radians().cos()).unit();
        let b0 = pp(v(sx * 0.95, 0.25, 0.85));
        let ax = rrr * a_l;
        let tip = b0 + ax * 1.9 * s;
        let wd = rrr * v(1.0, 0.0, 0.0);
        let mut ne = basis(tip - b0, wd).0[0];
        if ne.dot(fwd) < 0.0 {
            ne = -ne;
        }
        fx.push(add(FlatCone::new(b0, tip, 0.75 * s, cfg.r_feature(0.2), ear_t, wd).rounded(0.3 * ear_t), 0.2));
        let cup_c = b0 + ax * 0.95 * s + ne * (ear_t / 2.0 + 0.14);
        fx.push(sub(Ellipsoid(cup_c, v(0.4 * s, 0.26, 0.8 * s), basis(ax, ne)), 0.1));
        for [hh, wx] in [[0.5, -0.1], [0.9, 0.08], [1.3, -0.05]] {
            // inner fur tufts
            let q0 = b0 + ax * hh * s + wd * wx * s + ne * (ear_t / 2.0 - 0.1);
            fx.push(add(Cone(q0, q0 + ax * 0.45 * s + ne * 0.15, cfg.r_feature(0.32), cfg.r_feature(0.15)), 0.08));
        }
        ears.push(Ear { ax, foot: b0, tip, t: ear_t, wd });
    }
    // small gold hoop hanging from the lower rim of the left ear
    let e = &ears[1];
    let rim = e.foot + e.ax * 0.2 * s + e.wd * 0.62 * s;
    fx.push(add(Ring(rim - e.ax * 0.22, e.wd.unit(), 0.4, cfg.r_feature(0.18).max(0.3)), 0.1));
    ([body, det, fx], eyes, ears)
}

/// The bandana: how far it stands off the skull, and the plane of its edge, from the forehead (above the brows) to the nape:
/// height at y = `FRONT`, slope.
const OFF: f64 = 0.3;
const EDGE: f64 = 0.98;
const FRONT: f64 = -1.7;
const SLOPE: f64 = -0.44;

/// Points round the edge of the bandana.
fn bandana_rim(cc: V3, rr: M3, s: f64, n: usize) -> Vec<V3> {
    let V3([a, b, c]) = CRANIUM * s + V3::splat(OFF);
    let point = |ph: f64| {
        let (mut y, mut z, mut r) = (b * ph.sin(), 0.0, 1.0);
        for _ in 0..8 {
            z = (EDGE + SLOPE * (y / s - FRONT)) * s;
            r = (1.0 - (z / c).powi(2)).max(0.05).sqrt();
            y = b * r * ph.sin();
        }
        cc + rr * v(a * r * ph.cos(), y, z)
    };
    linspace(0.0, 2.0 * PI, n + 1).take(n).map(point).collect()
}

fn tail_points(jt: &Joints) -> Vec<V3> {
    let root = jt.pelvis + jt.rp * v(0.0, 2.0, 0.7) * jt.s;
    TAIL_YZ.iter().enumerate().map(|(i, [y, z])| root + v(-0.3 * (i as f64 * 0.7).sin(), *y, *z)).collect()
}

/// Scimitar gripped at c with the blade along d; returns the tip. Applied to field f.
/// The blade plane is tilted 45 degrees so its width shows from the front and the side and its curve
/// deflects the tip toward the spine.
fn scimitar(cfg: &Cfg, f: &mut Field, c: V3, d: V3, blade_len: f64) -> V3 {
    let d = d.unit();
    let up = v(0.0, 0.0, 1.0);
    let w = up.cross(d).unit(); // toward +x: the spine side
    let e = (w + up).unit(); // in-plane curve direction
    let nrm = d.cross(e).unit();
    let vw = nrm.cross(d).unit(); // blade width direction
    let g0 = c + d * 1.05;
    let rh = cfg.r_haft(0.45);
    f.add(Cone(c - d * 1.2, g0, rh * 0.95, rh), 0.05); // grip
    pose::grip_wrap(f, c - d * 0.1, d, 2.1, rh, 4.0, 1.0);
    f.add(Sphere(c - d * 1.4, 0.55), 0.08); // round pommel
    // crossguard: a 2.2 mm bar with quillons curving toward the blade
    f.add(Cone(g0 - vw * 1.1, g0 + vw * 1.1, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.08);
    for sg in [-1.0, 1.0] {
        let e0 = g0 + vw * sg * 1.1;
        f.add(Cone(e0, e0 + vw * sg * 0.15 + d * 0.5, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.06);
    }
    let t = cfg.fdm_min(0.62, 1.1);
    let ts = linspace(0.0, 1.0, 7).collect::<Vec<_>>();
    let pts = ts.iter().copied().map(|u| g0 + d * 0.12 + d * blade_len * u + e * (2.12 * u.powi(2))).collect::<Vec<_>>();
    let hwm = cfg.pick(0.0, 0.55);
    let hw = [0.45_f64, 0.62, 0.8, 0.92, 1.0, 0.62, 0.0].into_iter().map(|x| x.max(hwm)).collect::<Vec<_>>();
    f.add(Blade::new(&pts, &hw, t, nrm), 0.04);
    if !cfg.fdm {
        // fuller grooves on both faces over the first 60 %
        for sg in [-1.0, 1.0] {
            let a = pts[0] + d * 0.3 + nrm * sg * (t / 2.0 + 0.05);
            let b = pts[3] + nrm * sg * (t / 2.0 + 0.05);
            f.sub(Cone(a, b, 0.12, 0.12), 0.03);
        }
    }
    pts[pts.len() - 1]
}

/// Reversed parrying dagger with a wide guard and a side ring; returns ops.
fn main_gauche(cfg: &Cfg, c: V3, ax: V3, flat: V3) -> Vec<Op> {
    let ax = ax.unit();
    let mut ops = monster::human::dagger_ops(cfg, c, ax, flat, 3.5, 1.0, false);
    let nn = (flat - ax * flat.dot(ax)).unit();
    let wd = nn.cross(ax);
    let g0 = c + ax * 1.0;
    ops.push(add(Cone(g0 - wd * 1.4, g0 + wd * 1.4, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.08));
    for sg in [-1.0, 1.0] {
        ops.push(add(Sphere(g0 + wd * sg * 1.42, cfg.r_feature(0.36)), 0.06));
    }
    ops.push(add(Ring(g0 + wd * 1.55 + ax * 0.15, ax.unit(), 0.5, cfg.r_feature(0.17)), 0.06)); // side ring
    ops
}

/// The torso of the shared kit without its neck, deltoids and trapezius, the pectorals flatter; instead a sloping shoulder: an
/// ellipsoid at each shoulder joint and a trapezius cone from the neck base.
fn torso(jt: &Joints) -> Vec<Op> {
    let (s, r_arm) = (jt.s, 0.75 * jt.s);
    let kit = pose::torso(jt, 0.0, 0.85).into_iter().enumerate();
    let mut ops: Vec<Op> = kit.filter(|(i, _)| ![3, 7, 10, 11].contains(i)).map(|(_, op)| op).collect();
    let nb = jt.neck - jt.rc * v(0.0, 0.0, 0.4);
    for (i, sx) in [(4, -1.0), (6, 1.0)] {
        ops[i].prim = Box::new(Ellipsoid(jt.chest + jt.rc * v(sx * 1.45, -0.95, 0.6) * s, v(1.275, 0.5775, 0.9375) * s, jt.rc));
    }
    for sx in [-1.0, 1.0] {
        let sh = jt.sh[sx];
        let c = sh + v(0.0, 0.0, -0.25) + (jt.neck - sh).unit() * 0.2;
        ops.push(add(Ellipsoid(c, v(0.95, 0.85, 0.75) * 1.3 * r_arm, jt.rc), 0.6));
        ops.push(add(Cone(nb, sh, 0.9 * s, 0.8 * s), 0.8));
    }
    ops
}

/// Width of the opening of the vest at the height lz.
fn vest_gap(lz: f64, s: f64) -> f64 {
    2.0 + 1.0 * ((2.4 * s - lz) / (8.7 * s)).clamp(0.0, 1.0)
}

/// Leather vest: the shirt surface pushed out 0.3 mm over the torso from the shoulders to the hips, open at
/// the front (2.0 mm gap widening to 3.0 at the hem), with armholes and a neck opening.
fn vest_pass(f: &mut Field, jt: &Joints) {
    let (s, rc, c) = (jt.s, jt.rc, jt.chest);
    let reach = V3::splat(7.0);
    f.map_box(jt.pelvis.min(c) - reach, jt.pelvis.max(c) + reach, |p, d| {
        let V3([lx, ly, lz]) = rc.inv(p - c);
        let hem = -6.3 * s - 0.3 * s * (-ly / (2.0 * s)).clamp(0.0, 1.0);
        let mut mask = (lz - 2.65 * s).max(hem - lz).max(lx.abs() - 3.5 * s);
        mask = mask.max(-(lx.hypot(ly - 0.2 * s) - 1.6 * s).max(0.6 * s - lz)); // neck
        mask = mask.max(-(lx.abs() - vest_gap(lz, s) / 2.0).max(ly - 0.3 * s));
        for sx in [-1.0, 1.0] {
            mask = mask.max(1.9 * s - (v(lx, ly, lz) - v(sx * 4.05, 0.15, 2.35) * s).len());
        }
        d.min((d - 0.3).max(mask))
    });
}

/// Raised stitched edge along the front edges and hem of the vest; three unbuckled strap tabs.
fn vest_trim(cfg: &Cfg, f: &mut Field, jt: &Joints, up_c: V3, fwd_c: V3) {
    let (s, rc, c) = (jt.s, jt.rc, jt.chest);
    let ll = |q: V3| c + rc * q;
    let r_t = cfg.r_feature(0.22);
    for sx in [-1.0, 1.0] {
        let mut pts = Vec::new();
        for lz in linspace(2.0 * s, -6.0 * s, 20) {
            let lx = sx * (vest_gap(lz, s) / 2.0 + 0.12);
            if let Some(q) = f.surface_point(ll(v(lx, 0.5 * s, lz)), fwd_c, 7.0) {
                pts.push(q);
            }
        }
        biped::tube(f, &pts, &[r_t], 0.08, false);
        if !cfg.fdm {
            // stitches
            for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
                f.sub(Sphere((a + b) / 2.0 + fwd_c * r_t * 0.8, 0.08), 0.03);
            }
        }
    }
    let hem_pts = pose::surface_ring(f, c + rc * v(0.0, 0.3 * s, -6.0 * s), up_c, fwd_c, 64, 0.0, 8.0, None);
    let mut seg = Vec::new();
    for q in hem_pts.iter().copied() {
        let l = rc.inv(q - c);
        let front = l[1] < 0.0 && l[0].abs() < vest_gap(l[2], s) / 2.0 + 0.25;
        if front {
            if seg.len() > 1 {
                biped::tube(f, &seg, &[r_t], 0.08, false);
            }
            seg = Vec::new();
        } else {
            seg.push(q);
        }
    }
    if seg.len() > 1 {
        biped::tube(f, &seg, &[r_t], 0.08, false);
    }
    // three strap tabs hanging unbuckled at the front edges
    let wd = cfg.fdm_min(0.7, 1.0);
    let th = cfg.fdm_min(0.62, 1.0);
    for lz in [1.0 * s, -1.6 * s, -4.0 * s] {
        for sx in [-1.0, 1.0] {
            let gw = vest_gap(lz, s) / 2.0 + 0.1;
            let Some(q) = f.surface_point(ll(v(sx * gw, 0.5 * s, lz)), fwd_c, 7.0) else { continue };
            let n = human::grad(f, q);
            let ln = if sx == 1.0 { 1.2 } else { 1.0 };
            let ctr = q - up_c * (ln / 2.0 - 0.1) - rc.0[0] * sx * 0.35 + n * 0.1;
            f.add(Cuboid(ctr, v(wd / 2.0, th / 2.0, ln / 2.0), 0.1, basis(up_c, n)), 0.06);
            if sx == 1.0 {
                // little square buckle on the left tab
                let mb = basis(n, up_c);
                let cb = ctr - up_c * (ln / 2.0 - 0.2) + n * 0.1;
                f.add(Diff(Cuboid(cb, v(0.45, 0.45, 0.17), 0.06, mb), Cuboid(cb, v(0.22, 0.22, 0.4), 0.03, mb), 0.02), 0.04);
            }
        }
    }
}

/// Empty curved scabbard hanging diagonally from the left hip, tip back and down.
fn scabbard(cfg: &Cfg, f: &mut Field, top: V3) {
    let ds = v(0.12, 0.6, -0.8).unit();
    let side = ds.cross(v(0.0, 0.0, 1.0)).unit();
    let ll = 9.0;
    let pts = linspace(0.0, 1.0, 7)
        .map(|u| top + ds * ll * u + side * (0.7 * (PI * u).sin()) + v(0.5 * u, 0.0, 0.0))
        .collect::<Vec<_>>();
    let nrm = ds.cross(side).unit();
    let t = cfg.fdm_min(1.1, 1.1);
    let hw = [0.75_f64, 0.74, 0.72, 0.68, 0.62, 0.55, 0.42];
    let hwm = cfg.pick(0.0, 0.5);
    f.add(Blade::rounded(&pts, &hw.iter().copied().map(|x| x.max(hwm)).collect::<Vec<_>>(), t, nrm, 0.3), 0.08);
    let a0 = (pts[1] - pts[0]).unit();
    f.add(Cuboid(pts[0] + a0 * 0.35, v(hw[0] + 0.12, t / 2.0 + 0.12, 0.3), 0.1, basis(a0, nrm)), 0.06); // throat ring
    f.sub(Cuboid(pts[0] - a0 * 0.05, v(hw[0] - 0.35, t / 2.0 - 0.28, 0.4), 0.05, basis(a0, nrm)), 0.04); // open mouth
    let a1 = (pts[pts.len() - 1] - pts[pts.len() - 2]).unit();
    f.add(Cone(pts[pts.len() - 1] - a1 * 1.1, pts[pts.len() - 1] + a1 * 0.2, 0.62, cfg.r_feature(0.28)), 0.06); // chape
    f.add(Cuboid(top + v(0.0, 0.1, 0.3), v(0.4, 0.25, 0.7), 0.1, basis(v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0))), 0.1); // frog strap
}

/// Cloth cap offset 0.3 mm from the skull with holes round the ears, a rolled edge and a knot. Returns the place of the knot.
fn bandana(cfg: &Cfg, f: &mut Field, hc: V3, rh: M3, hsc: f64, ears: &[Ear]) -> V3 {
    let holes: Vec<FlatCone> = ears
        .iter()
        .map(|e| {
            FlatCone::new(e.foot - e.ax * 0.3 * hsc, e.tip + e.ax * 0.6 * hsc, 0.75 * hsc + 0.4, 0.5, e.t + 0.9, e.wd)
                .rounded(0.2)
        })
        .collect();
    let rad = CRANIUM * hsc + V3::splat(OFF);
    let reach = V3::splat(rad[0].max(rad[1]).max(rad[2]) + 0.3);
    let cap = move |p: V3| {
        let q = rh.inv(p - hc);
        let (k0, k1) = (q.zip(rad, |a, r| a / r).len(), q.zip(rad, |a, r| a / (r * r)).len() + 1e-9);
        let edge = (EDGE + SLOPE * (q[1] / hsc - FRONT)) * hsc;
        let d = (k0 * (k0 - 1.0) / k1).max((edge - q[2]) / SLOPE.hypot(1.0));
        holes.iter().fold(d, |d, hole| d.max(-hole.at(p)))
    };
    f.add(Func(cap, hc - reach, hc + reach), 0.0);
    let rim = bandana_rim(hc, rh, hsc, 48);
    biped::tube(f, &[&rim[..], &rim[..1]].concat(), &[cfg.r_feature(0.24)], 0.1, false);
    let (back, up) = (rh.0[1], rh.0[2]);
    let kk = rim[rim.len() / 4];
    f.add(Ellipsoid(kk + back * 0.15, v(0.65, 0.5, 0.45), basis(back, up)), 0.15);
    f.add(Ellipsoid(kk + back * 0.5 + up * 0.1, v(0.45, 0.4, 0.35), basis(back, up)), 0.12);
    kk
}

/// Two tails hanging from the knot about 3 mm down the back of the neck, lying on the surface.
fn bandana_tails(cfg: &Cfg, f: &mut Field, kk: V3, jt: &Joints) {
    let back = jt.rh.0[1];
    let (ch, nk) = (jt.chest, jt.neck);
    let wd = cfg.fdm_min(0.7, 1.0);
    let th = cfg.fdm_min(0.62, 1.0);
    for sg in [-1.0, 1.0] {
        let mut pts = vec![kk + back * 0.3];
        for (i, dz) in linspace(0.5, 3.3, 6).enumerate() {
            let z = kk[2] - dz;
            let u = (nk[2] - z) / (nk[2] - ch[2]).max(1e-06);
            let ax = nk + (ch - nk) * u;
            let x = ax[0] + sg * (0.35 + 0.1 * i as f64);
            let q = f.surface_point(v(x, ax[1], z), v(0.0, 1.0, 0.0), 6.0).unwrap_or(v(x, kk[1] + 0.3, z));
            pts.push(q + human::grad(f, q) * 0.1);
        }
        for (i, (a, b)) in pts.windows(2).map(|w| (w[0], w[1])).enumerate() {
            let lb = (b - a).len();
            if lb < 1e-06 {
                continue;
            }
            let nn = human::grad(f, b);
            let fl = 1.0 + 0.1 * i as f64;
            f.add(Cuboid((a + b) / 2.0, v(wd * fl / 2.0, th / 2.0, lb / 2.0 + 0.1), 0.1, basis(b - a, nn)), 0.15);
        }
        let e = pts[pts.len() - 1];
        let _nn = human::grad(f, e);
        for t in [-1.0, 1.0] {
            // notched, flared end
            f.add(Cone(e - v(0.0, 0.0, 0.1), e + v(t * 0.3, 0.0, -0.45), cfg.r_feature(0.2), cfg.r_feature(0.18)), 0.05);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 33;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(25.0);
    let h = cfg.vox(cfg.pick(0.1, 0.103));
    let (p, g) = pose(hh);
    let (jt, hc, hsc) = joints(&p);
    let s = jt.s;
    let (rp, rc, rh) = (jt.rp, jt.rc, jt.rh);
    let (pel, chest) = (jt.pelvis, jt.chest);
    let pc = |q: V3| chest + rc * (q * s);
    let pp = |q: V3| pel + rp * (q * s);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    let up_c = rc * v(0.0, 0.0, 1.0);
    let lo = v(-r_top - 1.0, -r_top - 1.0, hh - 1.0);
    let hi = v(r_top + 1.0, r_top + 1.0, hh + 36.5);
    let mut f_a = Field::new(lo, hi, h); // skin, fur
    let mut f_b = Field::new(lo, hi, h); // clothing, gear
    // =============================================================== skin layer (A)
    let mut skin = Vec::new();
    skin.extend(torso(&jt));
    let neck_a = jt.neck + rh * v(0.0, 0.05, 1.1) * s;
    skin.push(add(Cone(pc(v(0.0, 0.35, 2.4)), neck_a, 1.02 * s, 0.92 * s), 0.5)); // slim cat neck
    let mut legs = Vec::new();
    for sx in [-1.0, 1.0] {
        let (hp, kn, hk) = (jt.hip[sx], jt.knee[sx], jt.ankle[sx]);
        let fw = v(0.1 * sx, -1.0, 0.0).unit();
        let ball = v(hk[0] + fw[0] * 1.9, hk[1] + fw[1] * 1.9, g + 0.5);
        legs.push((hp, kn, hk, ball, fw));
        // realism pass: the bandit kit's muscled leg (quadriceps, hamstrings, kneecap, calf, Achilles)
        // from the hip to the raised hock, slimmed for a lithe cat; the long foot stays a tapered limb
        skin.extend(bandit::leg_ops(&jt, sx, 0.82));
        skin.extend(biped::limb_ops(&[hk, ball], &[0.5 * s, 0.45 * s], 0.4, 1.04));
    }
    // arms
    let (rh_c, lh_c) = (jt.hand[-1.0], jt.hand[1.0]);
    for sx in [-1.0, 1.0] {
        let (wr, hd) = (jt.wrist[sx], jt.hand[sx]);
        // realism pass: the bandit kit's arm (deltoid heads, biceps, triceps, olecranon, forearm groups,
        // flattened wrist) in place of plain cones, slimmed (sleeve < 1) for a lithe build
        skin.extend(bandit::arm_ops(&jt, sx, 0.84, false));
        skin.push(add(Cone(wr, hd, 0.45 * s, 0.42 * s), 0.2));
    }
    // sword hand direction and the length that keeps the tip inside the base
    let (yaw, elev) = (30.0_f64.to_radians(), 22.0_f64.to_radians());
    let d_b = v(yaw.sin() * elev.cos(), -yaw.cos() * elev.cos(), elev.sin());
    let mut blen = 8.0;
    let w_b = v(0.0, 0.0, 1.0).cross(d_b).unit();
    while blen > 7.5 {
        let tip = rh_c + d_b * (1.2 + blen) + w_b * 1.5;
        if tip[0].hypot(tip[1]) < r_top - 1.0 {
            break;
        }
        blen -= 0.25;
    }
    let blen = blen.max(7.5);
    let bk_r = v(-0.7, 0.0, 0.7).unit();
    let (fb_r, fd_r) = pose::fist(cfg, rh_c, d_b, bk_r, 0.9);
    let d_l = v(0.55, 0.75, 0.45).unit();
    let bk_l = v(1.0, 0.0, 0.4).unit();
    let (fb_l, fd_l) = pose::fist(cfg, lh_c, d_l, bk_l, 0.9);
    skin.extend(fb_r);
    skin.extend(fb_l);
    // head and ears
    let ([hb, hdet, hfx], eyes, ears) = cat_head_ops(cfg, hc, rh, hsc);
    skin.extend(hb);
    // tail
    let tpts = tail_points(&jt);
    let n_t = tpts.len();
    let trad = (0..n_t).map(|i| (0.75 - 0.25 * (i as f64 / (n_t as f64 - 1.0))).max(cfg.r_haft(0.5))).collect::<Vec<_>>();
    skin.extend(biped::limb_ops(&tpts, &trad, 0.15, 1.0));
    skin.push(add(Sphere(tpts[tpts.len() - 1], cfg.r_haft(0.5)), 0.1));
    f_a.apply_each(&skin);
    // fur
    let on_head = |q: V3| hc + rh * (q * hsc);
    let last = tpts[n_t - 1];
    let sides = |f: &dyn Fn(usize) -> Cap| vec![f(0), f(1)];
    let arm = |i: usize| (jt.sh[[-1.0, 1.0][i]], jt.hand[[-1.0, 1.0][i]], 1.4 * s);
    let head = [
        (on_head(v(0.0, 1.0, 0.2)), on_head(v(0.0, -1.8, -0.5)), 2.9 * hsc),
        (on_head(v(0.0, -1.9, -0.7)), on_head(v(0.0, -2.3, -0.8)), 1.4 * hsc),
    ];
    let breast = [(pc(v(0.0, -1.9, 2.4)), pc(v(0.0, -2.2, 0.2)), 1.1 * s)];
    let tail: Vec<Cap> = (0..n_t - 1).map(|i| (tpts[i], tpts[i + 1], trad[i] + 0.6)).collect();
    let regions = [
        FurRegion::new(&head, rh * v(0.0, 1.0, 0.3), 0.36, 2.4, 0.1, seed),
        FurRegion::new(&sides(&arm), v(0.0, 0.2, -1.0), 0.4, 2.6, 0.14, seed + 1),
        FurRegion::new(&breast, v(0.0, 0.2, -1.0), 0.36, 2.4, 0.08, seed + 5),
        FurRegion::new(&tail, last - tpts[0], 0.4, 2.6, 0.14, seed + 2),
        FurRegion::new(&sides(&|i| (legs[i].2, legs[i].3, 1.3 * s)), v(0.0, -0.4, -1.0), 0.4, 2.4, 0.14, seed + 3),
    ];
    let body_fur = FurRegion::new(&[], v(0.0, 0.3, -1.0), 0.45, 2.4, 0.0, seed + 4);
    let nose = on_head(v(0.0, -2.5, -0.42));
    let mut quiet: Vec<Cap> = eyes.iter().map(|e| (*e, *e, 0.8 * hsc)).collect();
    quiet.push((nose, nose, 0.7 * hsc));
    fur_pass(&mut f_a, &regions, &body_fur, &quiet, 0.9);
    for ops in [hdet, hfx, fd_r, fd_l] {
        f_a.apply_each(&ops);
    }
    // claws on the fingertips
    for (c, ax, bk) in [(rh_c, d_b, bk_r), (lh_c, d_l, bk_l)] {
        let bk2 = (bk - ax * bk.dot(ax)).unit();
        let fw2 = ax.cross(bk2);
        for i in 0..4 {
            let z = (-0.68 + 0.45 * i as f64) * 0.9;
            let t0 = c + ax * z + fw2 * 0.55 * 0.9 - bk2 * 0.6 * 0.9;
            let dv = (-fw2 * 0.3 - bk2 * 0.8).unit();
            f_a.add(Cone(t0, t0 + dv * 0.5, cfg.r_feature(0.34), cfg.r_feature(0.12)), 0.04);
        }
    }
    // feet: toe pads and claws on the skin layer (pads sunk 40 %)
    for &(_, _, _, ball, fw) in &legs {
        let side = fw.cross(v(0.0, 0.0, 1.0));
        for (j, x) in [-0.62, -0.21, 0.21, 0.62].into_iter().enumerate() {
            let mut c0 = ball + fw * (1.35 * s) + side * x * s;
            c0[2] = g + 0.34;
            f_a.add(Sphere(c0, cfg.r_feature(0.32)), 0.1);
            if [1, 2].contains(&j) {
                let q0 = c0 + fw * 0.3;
                f_a.add(Cone(q0, q0 + fw * 0.45 + v(0.0, 0.0, -0.12), cfg.r_feature(0.34), cfg.r_feature(0.12)), 0.04);
            }
        }
    }
    // =============================================================== clothing layer (B)
    f_b.apply_each(&torso(&jt));
    // open V neck over the chest fur
    f_b.sub(Cone(pc(v(0.0, -2.1, 2.9)), pc(v(0.0, -2.45, 0.3)), 0.95 * s, 0.1 * s), 0.25);
    f_b.add(Ring(jt.neck - up_c * 0.7 * s, (up_c + fwd_c * 0.15).unit(), 1.3 * s, cfg.r_feature(0.28)), 0.2); // collar
    // leather vest
    vest_pass(&mut f_b, &jt);
    // sleeves to a rolled cuff on the forearm, folds at the elbow
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (jt.sh[sx], jt.elbow[sx], jt.wrist[sx]);
        let cuff = el + (wr - el) * 0.62;
        let axs = (cuff - el).unit();
        f_b.add(Cone(sh + v(0.0, 0.0, -0.3), el, 0.92 * s, 0.92 * s), 0.5);
        f_b.add(Sphere(el, 0.92 * s), 0.4);
        f_b.add(Cone(el, cuff, 0.95 * s, 0.9 * s), 0.35);
        f_b.add(Ring(cuff, axs.unit(), 0.9 * s, cfg.r_feature(0.28)), 0.12); // rolled cuff
        pose::sleeve_folds(&mut f_b, el - axs * 0.9 * s, cuff, 0.97 * s, 3, s * 0.95, v(0.0, 1.0, 0.0));
    }
    // trousers, wraps at the hock, foot wraps
    for &(hp, kn, hk, ball, fw) in &legs {
        let axl = (hk - kn).unit();
        f_b.add(Cone(hp, kn, 1.55 * s, 1.1 * s), 0.6);
        f_b.add(Ellipsoid(hp + (kn - hp) * 0.38, v(1.5, 1.55, 2.5) * s, basis(kn - hp, v(0.0, -1.0, 0.0))), 0.6);
        f_b.add(Sphere(kn, 1.08 * s), 0.5);
        let top = kn + (hk - kn) * 0.92;
        f_b.add(Cone(kn, top, 1.08 * s, 0.82 * s), 0.4);
        pose::sleeve_folds(&mut f_b, kn + axl * 0.1, hk, 1.06 * s, 3, s, v(0.0, 1.0, 0.0));
        for i in 0..3 {
            // leather wraps tucking the trouser leg in at the hock
            let q = hk + (kn - hk) * (0.05 + 0.1 * i as f64);
            f_b.add(
                Ring(
                    q,
                    (axl + v(0.0, 0.12 * (if i % 2 == 0 { 1.0 } else { -1.0 }), 0.0)).unit(),
                    0.78 * s - 0.03 * i as f64,
                    cfg.r_feature(0.2),
                ),
                0.12,
            );
        }
        // foot wraps from the hock to the ball
        let axf = (ball - hk).unit();
        f_b.add(Cone(hk + (ball - hk) * 0.05, ball + fw * 0.2, 0.66 * s, 0.7 * s), 0.25);
        f_b.add(Ellipsoid(ball + fw * 0.45 * s + v(0.0, 0.0, 0.1), v(0.74, 0.95, 0.55) * s, basis(v(0.0, 0.0, 1.0), fw)), 0.25);
        for i in 0..3 {
            let q = hk + (ball - hk) * (0.22 + 0.24 * i as f64);
            f_b.add(
                Ring(q, (axf + v(0.18 * (if i % 2 == 0 { 1.0 } else { -1.0 }), 0.0, 0.0)).unit(), 0.68 * s, cfg.r_feature(0.2)),
                0.1,
            );
        }
    }
    // belt, buckle, pouch, scabbard
    let waist = pp(v(0.0, 0.0, 1.3));
    let belt = pose::surface_ring(&f_b, waist, rp * v(0.0, 0.0, 1.0), rp * v(0.0, -1.0, 0.0), 44, 0.1, 12.0, None);
    pose::add_strap(&mut f_b, &belt, waist, 1.1, cfg.fdm_min(0.5, 1.0), true, 0.14, 2.5);
    let fdir = rp * v(0.0, -1.0, 0.0);
    if let Some(bq) = f_b.surface_point(waist, fdir, 8.0) {
        let nb = human::grad(&f_b, bq);
        let mb = basis(nb, v(0.0, 0.0, 1.0));
        let frame_b =
            Diff(Cuboid(bq + nb * 0.2, v(0.62, 0.62, 0.28), 0.1, mb), Cuboid(bq + nb * 0.2, v(0.36, 0.36, 0.5), 0.05, mb), 0.03);
        f_b.add(frame_b, 0.05);
        // prong
        f_b.add(
            Cone(bq + nb * 0.38 - mb.0[0] * 0.35, bq + nb * 0.38 + mb.0[0] * 0.1, cfg.r_feature(0.1), cfg.r_feature(0.1)),
            0.03,
        );
    }
    if let Some(pq) = f_b.surface_point(waist, rp * v(-1.0, 0.45, 0.0).unit(), 8.0) {
        let npq = human::grad(&f_b, pq);
        let mp = basis(npq, v(0.0, 0.0, 1.0));
        let c_p = pq + npq * 0.15 - v(0.0, 0.0, 0.9);
        f_b.add(Cuboid(c_p, v(0.78, 0.82, 0.5), 0.2, mp), 0.1); // pouch
        f_b.add(Cuboid(c_p + v(0.0, 0.0, 0.35) + npq * 0.14, v(0.84, 0.46, 0.5), 0.15, mp), 0.06); // flap
        f_b.sub(
            Cone(
                c_p - mp.0[0] * 0.7 + npq * 0.55 + mp.0[1] * -0.1,
                c_p + mp.0[0] * 0.7 + npq * 0.55 + mp.0[1] * -0.1,
                0.07,
                0.07,
            ),
            0.03,
        );
        f_b.add(Sphere(c_p + npq * 0.6 - v(0.0, 0.0, 0.1), cfg.r_feature(0.16)), 0.04); // button
    }
    if let Some(lq) = f_b.surface_point(waist, rp * v(1.0, 0.15, 0.0).unit(), 8.0) {
        scabbard(cfg, &mut f_b, lq);
    }
    // vest edge, hanging strap tabs
    vest_trim(cfg, &mut f_b, &jt, up_c, fwd_c);
    // bandana
    let knot = bandana(cfg, &mut f_b, hc, rh, hsc, &ears);
    // weapons
    scimitar(cfg, &mut f_b, rh_c, d_b, blen);
    f_b.apply_each(&main_gauche(cfg, lh_c, d_l, v(0.0, 0.0, 1.0)));
    // =============================================================== combine
    f_a.merge(&f_b);
    let mut f = f_a;
    // tail support: a web from the lower tail curve down into the back of the rear thigh / hem
    let (th, kn, ..) = legs[0];
    if let Some(q) = f.surface_point(th + (kn - th) * 0.2, v(0.0, 1.0, 0.0), 6.0) {
        f.add(Cone(tpts[2] + v(0.0, 0.2, -0.2), q, 0.5, 0.6), 0.3);
    }
    f.add(Cone(tpts[1], tpts[3] + v(0.0, 0.0, -1.0), 0.55, 0.45), 0.3);
    bandana_tails(cfg, &mut f, knot, &jt);
    f.floor(hh - 0.6);
    let m_body = f.to_solid()?;
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", jt.crown[2] - hh)])
}
