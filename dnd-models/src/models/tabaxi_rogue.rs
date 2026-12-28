//! Tabaxi Rogue (#33), Medium, 25 mm base: a lithe cat-folk swashbuckler in a fencing lunge, the left foot
//! forward, the right leg stretched back, the right arm thrusting a curved scimitar and the left hand held
//! back at the hip with a reversed main-gauche parrying dagger.
use crate::kits::village::sphere;
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, linspace, rot, Pair, v, M3, V3};
use crate::kits::fur::{fur_pass, FurRegion};
use crate::kits::limbs::FlatCone;
use crate::kits::pose::{Pose, Sides, Joints};
use crate::kits::prims::{Diff, Blade};
use crate::kits::{bandit, biped, pose};
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Op, Ring, Sphere};
use std::f64::consts::PI;
use crate::{figure, Built, Cfg, Result};

const CROWN: f64 = 32.0;
const CRANIUM: V3 = v(1.75, 1.85, 1.6);
const HEAD_SC: f64 = 1.05;
const S: f64 = 1.12;
const TAIL_YZ: [[f64; 2]; 10] = [[0.0, 0.0], [1.2, 0.2], [2.4, 0.9], [3.1, 2.0], [3.4, 3.3], [3.1, 4.6], [2.4, 5.7], [1.6, 6.4], [0.7, 6.6], [0.1, 6.2]];
fn rf(cfg: &Cfg, r: f64) -> f64 {
    cfg.r_feature(r)
}

/// Head frame held level and facing forward whatever the torso does; cat head centre and crown.
fn level_head(jt: &Joints, pitch: f64, yaw: f64) -> TODO {
    let mut jt = TODO_dict(jt);
    let hs = jt["hs"];
    let rh = rot(pitch, 0.0, yaw);
    jt["Rh"] = rh;
    jt["head"] = jt["neck"] + rh * v(0.0, -0.15, 0.55 * jt["s"] + 2.05 * hs);
    let sc = hs * HEAD_SC;
    let cc = jt["head"] + rh * v(0.0, -0.1 * hs, -0.45 * hs);
    let ext = CRANIUM.0.into_iter().enumerate().map(|(i, r)| (rh[[2.0, i as f64]] * r).powi(2)).sum::<f64>().sqrt() * sc;
    /*TODO*/ J["cat_c"], J["cat_s"] = (C, sc);
    jt["crown"] = v(cc[0], cc[1], cc[2] + ext);
    jt
}

fn make_J(p: TODO) -> TODO {
    level_head(&p.solve(), 2.0, 0.0)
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
    let j0 = make_J(p);
    p.pelvis = v(0.0, 2.0, hh + CROWN - (j0["crown"][2] - j0["pelvis"][2]));
    (p, g)
}

/// Feline head (local -Y forward, +X the figure's left). Returns (body ops, detail ops, ear/fur ops, info).
fn cat_head_ops(cfg: &Cfg, c: TODO, rrr: TODO, s: TODO) -> (Vec<Op>, Vec<Op>, Vec<Op>, Pair<TODO>) {
    let cc = c;
    let pp = |q: V3| cc + rrr * (q * s);
    let ee = |q: V3, r: V3, rr: Option<M3>| Ellipsoid(pp(q), r * s, rr.map_or(rrr, |rr| rrr * rr));
    // rounded cranium jaw mass brow ridge nose bridge chin
    let mut body = vec![add(ee(v(0.0, 0.0, 0.0), CRANIUM, None), 0.0), add(ee(v(0.0, -0.75, -0.95), v(1.2, 1.15, 0.7), None), 0.5 * s), add(ee(v(0.0, -1.5, 0.62), v(1.3, 0.45, 0.28), None), 0.3 * s), add(ee(v(0.0, -1.8, -0.3), v(0.5, 0.6, 0.5), None), 0.3 * s), add(ee(v(0.0, -1.8, -1.28), v(0.5, 0.45, 0.35), None), 0.25 * s)];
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
        ears.push(Pair([ax, b0, ne, sx, ear_t, tip, wd]));
    }
    // small gold hoop hanging from the lower rim of the left ear
    let e = ears[1];
    let rim = e["b0"] + e["ax"] * 0.2 * s + e["wd"] * 0.62 * s;
    fx.push(add(Ring(rim - e["ax"] * 0.22, e["wd"].unit(), 0.4, cfg.r_feature(0.18).max(0.3)), 0.1));
    let info = Pair([cc, pp, rrr, ears, eyes, pp(v(0.0, -2.0, -0.7)), pp(v(0.0, -2.5, -0.42)), s, pp(v(0.0, 0.8, 0.1))]);
    (body, det, fx, info)
}

/// Points round the bandana edge (plane x offset skull ellipsoid) with their azimuth.
fn bandana_rim(cc: TODO, rr: TODO, s: TODO, off: f64, zf: f64, yf: f64, slope: f64, n: usize) -> Vec<Op> {
    let V3([a, b, c]) = CRANIUM * s + V3::splat(off);
    let mut pts = Vec::new();
    for ph in linspace(0.0, 2.0 * PI, n + 1).take(n) {
        let mut y = b * ph.sin();
        for _ in 0..8 {
            let z = (zf + slope * (y / s - yf)) * s;
            let r = (1.0 - (z / c).powi(2)).max(0.05).sqrt();
            y = b * r * ph.sin();
        }
        let x = a * r * ph.cos();
        pts.push((cc + rr * v(x, y, z), ph));
    }
    pts
}

fn tail_points(jt: TODO) -> Vec<Op> {
    let (pel, rp, s) = (jt["pelvis"], jt["Rp"], jt["s"]);
    let root = pel + rp * v(0.0, 2.0, 0.7) * s;
    let mut pts = Vec::new();
    for (i, [y, z]) in TAIL_YZ.iter().copied().enumerate() {
        pts.push(root + v(-0.3 * (i as f64 * 0.7).sin(), y, z));
    }
    pts
}

/// Scimitar gripped at c with the blade along d; returns the tip. Applied to field f.
/// The blade plane is tilted 45 degrees so its width shows from the front and the side and its curve
/// deflects the tip toward the spine.
fn scimitar(cfg: &Cfg, f: &mut Field, c: TODO, d: V3, blade_len: f64) -> V3 {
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
fn main_gauche(cfg: &Cfg, c: TODO, ax: V3, flat: V3) -> TODO {
    let ax = ax.unit();
    let mut ops = TODO_dagger_ops(c, ax, flat, /*blade*/ 3.5, /*s*/ 1.0, /*guard*/ false);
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

/// Drop the shared kit's deltoid spheres and trapezius ellipsoid; add a sloping shoulder: an ellipsoid at
/// each shoulder joint and a trapezius cone from the neck base.
fn shoulder_fix(jt: TODO, ops: &mut Vec<Op>, s_used: TODO, r_arm: TODO) -> Vec<Op> {
    let s = jt["s"];
    let mut keep = Vec::new();
    for (i, (op, q, k)) in ops.iter().copied().enumerate() {
        if i == 3 {
            continue;
        }
        if TODO_isinstance(q, sphere) && [-1.0, 1.0].into_iter().any(|sx| (q.c - jt[("sh", sx)]).len() < 0.6) {
            continue;
        }
        if [5, 8].contains(&i) && TODO_isinstance(q, ellipsoid) {
            // flatter pectorals
            let q = Ellipsoid(q.c + jt["Rc"] * v(0.0, 0.3, 0.0) * s, v(1.0, 0.55, 0.75) * q.rad, q.R);
        }
        keep.push((op, q, k));
    }
    let nb = jt["neck"] - jt["Rc"] * v(0.0, 0.0, 0.4);
    for sx in [-1.0, 1.0] {
        let sh = jt[("sh", sx)];
        let inward = (jt["neck"] - sh).unit();
        let c = sh + v(0.0, 0.0, -0.25) + inward * 0.2;
        keep.push(add(Ellipsoid(c, v(0.95, 0.85, 0.75) * 1.3 * r_arm, jt["Rc"]), 0.6));
        keep.push(add(Cone(nb, sh, 0.9 * s_used, 0.8 * s_used), 0.8));
    }
    keep
}

fn vest_gap(lz: f64, s: TODO) -> f64 {
    2.0 + 1.0 * ((2.4 * s - lz) / (8.7 * s)).clamp(0.0, 1.0)
}

/// Leather vest: the shirt surface pushed out 0.3 mm over the torso from the shoulders to the hips, open at
/// the front (2.0 mm gap widening to 3.0 at the hem), with armholes and a neck opening.
fn vest_pass(f: &mut Field, jt: TODO) {
    let (s, rc, c) = (jt["s"], jt["Rc"], jt["chest"]);
    let lo = jt["pelvis"].min(c) - 7.0;
    let hi = jt["pelvis"].max(c) + 7.0;
    let (i0, i1) = TODO_f._window(lo, hi);
    let sl = i0.iter().copied().zip(i1.iter().copied()).map(|(a, b)| TODO_slice(a, b)).collect::<Vec<_>>();
    let (xx, yy, zz) = TODO_f.grid(i0, i1);
    let (dx, dy, dz) = (xx - c[0], yy - c[1], zz - c[2]);
    let lx = dx * rc.0[0][0] + dy * rc.0[0][1] + dz * rc.0[0][2];
    let ly = dx * rc.0[1][0] + dy * rc.0[1][1] + dz * rc.0[1][2];
    let lz = dx * rc.0[2][0] + dy * rc.0[2][1] + dz * rc.0[2][2];
    let mask = (lz - 2.65 * s).max((-6.3 * s - 0.3 * s * (-ly / (2.0 * s)).clamp(0.0, 1.0) - lz).max(lx.abs() - 3.5 * s));
    let hole_neck = ((lx.powi(2) + (ly - 0.2 * s).powi(2)).sqrt() - 1.6 * s).max(0.6 * s - lz);
    let mask = mask.max(-hole_neck);
    let gapw = vest_gap(lz, s);
    let mut mask = mask.max(-(lx.abs() - gapw / 2.0).max(ly - 0.3 * s));
    for sx in [-1.0, 1.0] {
        let d_arm = ((lx - sx * 4.05 * s).powi(2) + (ly - 0.15 * s).powi(2) + (lz - 2.35 * s).powi(2)).sqrt() - 1.9 * s;
        mask = mask.max(-d_arm);
    }
    let sd = f.d[sl];
    let new = (sd - 0.3).max(mask);
    f.d[sl] = sd.min(new);
}

/// Raised stitched edge along the front edges and hem of the vest; three unbuckled strap tabs.
fn vest_trim(cfg: &Cfg, f: &mut Field, jt: TODO, up_c: f64, fwd_c: f64) {
    let (s, rc, c) = (jt["s"], jt["Rc"], jt["chest"]);
    let ll = |q: &[TODO]| c + rc * q;
    let r_t = cfg.r_feature(0.22);
    for sx in [-1.0, 1.0] {
        let mut pts = Vec::new();
        for lz in linspace(2.0 * s, -6.0 * s, 20) {
            let lx = sx * (vest_gap(lz, s) / 2.0 + 0.12);
            if let Some(q) = f.surface_point(ll(v(lx, 0.5 * s, lz)), fwd_c, 7.0) {
                pts.push(q);
            }
        }
        biped::tube_even(f, &pts, r_t, 0.08, false);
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
                biped::tube_even(f, &seg, r_t, 0.08, false);
            }
            seg = Vec::new();
        } else {
            seg.push(q);
        }
    }
    if seg.len() > 1 {
        biped::tube_even(f, &seg, r_t, 0.08, false);
    }
    // three strap tabs hanging unbuckled at the front edges
    let wd = cfg.fdm_min(0.7, 1.0);
    let th = cfg.fdm_min(0.62, 1.0);
    for lz in [1.0 * s, -1.6 * s, -4.0 * s] {
        for sx in [-1.0, 1.0] {
            let gw = vest_gap(lz, s) / 2.0 + 0.1;
            let Some(q) = f.surface_point(ll(v(sx * gw, 0.5 * s, lz)), fwd_c, 7.0) else { continue };
            let n = f.normal(q);
            let ln = if sx == 1.0 { 1.2 } else { 1.0 };
            let ctr = q - V3::splat(up_c * (ln / 2.0 - 0.1)) - rc[(TODO!(:), 0.0)] * sx * 0.35 + n * 0.1;
            f.add(Cuboid(ctr, v(wd / 2.0, th / 2.0, ln / 2.0), 0.1, basis(up_c, n)), 0.06);
            if sx == 1.0 {
                // little square buckle on the left tab
                let mb = basis(n, up_c);
                let cb = ctr - V3::splat(up_c * (ln / 2.0 - 0.2)) + n * 0.1;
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
    let pts = linspace(0.0, 1.0, 7).map(|u| top + ds * ll * u + side * (0.7 * (PI * u).sin()) + v(0.5 * u, 0.0, 0.0)).collect::<Vec<_>>();
    let nrm = ds.cross(side).unit();
    let t = cfg.fdm_min(1.1, 1.1);
    let hw = vec![0.75, 0.74, 0.72, 0.68, 0.62, 0.55, 0.42];
    let hwm = cfg.pick(0.0, 0.5);
    f.add(Blade::rounded(&pts, &hw.iter().copied().map(|x| x.max(hwm)).collect::<Vec<_>>(), t, nrm, 0.3), 0.08);
    let a0 = (pts[1] - pts[0]).unit();
    f.add(Cuboid(pts[0] + a0 * 0.35, v(hw[0] + 0.12, t / 2.0 + 0.12, 0.3), 0.1, basis(a0, nrm)), 0.06); // throat ring
    f.sub(Cuboid(pts[0] - a0 * 0.05, v(hw[0] - 0.35, t / 2.0 - 0.28, 0.4), 0.05, basis(a0, nrm)), 0.04); // open mouth
    let a1 = (pts[pts.len() - 1] - pts[pts.len() - 2]).unit();
    f.add(Cone(pts[pts.len() - 1] - a1 * 1.1, pts[pts.len() - 1] + a1 * 0.2, 0.62, cfg.r_feature(0.28)), 0.06); // chape
    f.add(Cuboid(top + v(0.0, 0.1, 0.3), v(0.4, 0.25, 0.7), 0.1, basis(v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0))), 0.1); // frog strap
}

/// Cloth cap offset 0.3 mm from the skull with holes round the ears, a rolled edge and a knot.
fn bandana(cfg: &Cfg, f: &mut Field, hc: TODO, rh: TODO, hsc: TODO, hinfo: Pair<TODO>) {
    let mut cut = Vec::new();
    for e in hinfo["ears"].iter().copied() {
        cut.push(FlatCone::new(e["b0"] - e["ax"] * 0.3 * hsc, e["tip"] + e["ax"] * 0.6 * hsc, 0.75 * hsc + 0.4, 0.5, e["t"] + 0.9, e["wd"]).rounded(0.2));
    }
    let cap = TODO_Bandana(hc, rh, hsc, 0.3, cut);
    f.add(cap, 0.0);
    let rim = bandana_rim(hc, rh, hsc, 0.3, 0.98, -1.7, -0.44, 48.0);
    let pts = rim.iter().copied().map(|(q, _)| q).collect::<Vec<_>>();
    biped::tube_even(f, &[&pts[..], &pts[..1]].concat(), cfg.r_feature(0.24), 0.1, false);
    let back = rh * v(0.0, 1.0, 0.0);
    let up = rh * v(0.0, 0.0, 1.0);
    let kk = rim[rim.len() / 4][0];
    hinfo["knot"] = kk;
    f.add(Ellipsoid(kk + back * 0.15, v(0.65, 0.5, 0.45), basis(back, up)), 0.15);
    f.add(Ellipsoid(kk + back * 0.5 + up * 0.1, v(0.45, 0.4, 0.35), basis(back, up)), 0.12);
}

/// Two tails hanging from the knot about 3 mm down the back of the neck, lying on the surface.
fn bandana_tails(cfg: &Cfg, f: &mut Field, hinfo: Pair<TODO>, jt: TODO) {
    let rh = hinfo["R"];
    let kk = hinfo["knot"];
    let back = rh.dot(v(0.0, 1.0, 0.0));
    let (ch, nk) = (jt["chest"], jt["neck"]);
    let wd = cfg.fdm_min(0.7, 1.0);
    let th = cfg.fdm_min(0.62, 1.0);
    for sg in [-1.0, 1.0] {
        let mut pts = vec![kk + back * 0.3];
        for (i, dz) in linspace(0.5, 3.3, 6).enumerate() {
            let z = kk[2] - dz;
            let u = (nk[2] - z) / (nk[2] - ch[2]).max(1e-06);
            let ax = nk + (ch - nk) * u;
            let x = ax[0] + sg * (0.35 + 0.1 * i as f64);
            let mut q = f.surface_point(v(x, ax[1], z), v(0.0, 1.0, 0.0), 6.0);
            if q.is_none() {
                q = Some(v(x, kk[1] + 0.3, z));
            }
            pts.push(q.map_or(q, |q| q + f.normal(q) * 0.1));
        }
        for (i, (a, b)) in pts.windows(2).map(|w| (w[0], w[1])).enumerate() {
            let lb = (b - a).len();
            if lb < 1e-06 {
                continue;
            }
            let nn = f.normal(b);
            let fl = 1.0 + 0.1 * i as f64;
            f.add(Cuboid((a + b) / 2.0, v(wd * fl / 2.0, th / 2.0, lb / 2.0 + 0.1), 0.1, basis(b - a, nn)), 0.15);
        }
        let e = pts[pts.len() - 1];
        let nn = f.normal(e);
        for t in [-1.0, 1.0] {
            // notched, flared end
            f.add(Cone(e - v(0.0, 0.0, 0.1), e + v(t * 0.3, 0.0, -0.45), cfg.r_feature(0.2), cfg.r_feature(0.18)), 0.05);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 33;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.1, 0.103));
    let (p, g) = pose(hh);
    let jt = make_J(p);
    let s = jt["s"];
    let (rp, rc, rh) = (jt["Rp"], jt["Rc"], jt["Rh"]);
    let (pel, chest) = (jt["pelvis"], jt["chest"]);
    let pc = |q: V3| chest + rc * (q * s);
    let pp = |q: V3| pel + rp * (q * s);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    let up_c = rc * v(0.0, 0.0, 1.0);
    let lo = v(-r_top - 1.0, -r_top - 1.0, hh - 1.0);
    let hi = v(r_top + 1.0, r_top + 1.0, hh + 36.5);
    let mut f_a = Field::new(lo, hi, h); // skin, fur
    let mut f_b = Field::new(lo, hi, h); // clothing, gear
    let run = |f: &mut Field, ops: &mut Vec<Op>, pad: f64| {
        f.apply_each(&ops);
    };
    // =============================================================== skin layer (A)
    let mut skin = Vec::new();
    skin.extend(shoulder_fix(jt, &mut pose::torso(&jt, 0.0, 0.85)[..pose::torso(&jt, 0.0, 0.85).len() - 1], s, 0.75 * s));
    let neck_a = jt["neck"] + rh * v(0.0, 0.05, 1.1) * s;
    skin.push(add(Cone(pc(v(0.0, 0.35, 2.4)), neck_a, 1.02 * s, 0.92 * s), 0.5)); // slim cat neck
    let mut legs = Pair([V3::default(); 2]);
    for sx in [-1.0, 1.0] {
        let (hp, kn, hk) = (jt[("hip", sx)], jt[("knee", sx)], jt[("ankle", sx)]);
        let fw = v(0.1 * sx, -1.0, 0.0).unit();
        let ball = v(hk[0] + fw[0] * 1.9, hk[1] + fw[1] * 1.9, g + 0.5);
        legs[sx] = (hp, kn, hk, ball, fw);
        // realism pass: the bandit kit's muscled leg (quadriceps, hamstrings, kneecap, calf, Achilles)
        // from the hip to the raised hock, slimmed for a lithe cat; the long foot stays a tapered limb
        skin.extend(bandit::leg_ops(&jt, sx, 0.82));
        skin.extend(biped::limb_ops(&[hk, ball], &[0.5 * s, 0.45 * s], 0.4, 1.04));
    }
    // arms
    let (rh_c, lh_c) = (jt[("hand", -1.0)], jt[("hand", 1.0)]);
    for sx in [-1.0, 1.0] {
        let (sh, el, wr, hd) = (jt[("sh", sx)], jt[("elbow", sx)], jt[("wrist", sx)], jt[("hand", sx)]);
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
    let (hc, hsc) = (jt["cat_c"], jt["cat_s"]);
    let (hb, hdet, hfx, hinfo) = cat_head_ops(cfg, hc, rh, hsc);
    skin.extend(hb);
    // tail
    let tpts = tail_points(jt);
    let n_t = tpts.len();
    let trad = (0..n_t).map(|i| (0.75 - 0.25 * (i as f64 / (n_t as f64 - 1.0))).max(cfg.r_haft(0.5))).collect::<Vec<_>>();
    skin.extend(biped::limb_ops(&tpts, &trad, 0.15, 1.0));
    skin.push(add(Sphere(tpts[tpts.len() - 1], cfg.r_haft(0.5)), 0.1));
    run(&mut f_a, &mut skin, 2.5);
    // fur
    let ppp = hinfo["P"];
    let regions = vec![FurRegion::new(&[[ppp(v(0.0, 1.0, 0.2)), ppp(v(0.0, -1.8, -0.5)), 2.9 * hsc], [ppp(v(0.0, -1.9, -0.7)), ppp(v(0.0, -2.3, -0.8)), 1.4 * hsc]], rh * v(0.0, 1.0, 0.3), 0.36, 2.4, 0.1, seed), FurRegion::new(&[-1.0, 1.0].into_iter().map(|sx| [jt[("sh", sx)], jt[("hand", sx)], 1.4 * s]).collect::<Vec<_>>(), v(0.0, 0.2, -1.0), 0.4, 2.6, 0.14, seed + 1), FurRegion::new(&[[pc(v(0.0, -1.9, 2.4)), pc(v(0.0, -2.2, 0.2)), 1.1 * s]], v(0.0, 0.2, -1.0), 0.36, 2.4, 0.08, seed + 5), FurRegion::new(&(0..n_t - 1).map(|i| v(tpts[i], tpts[i + 1], trad[i] + 0.6)).collect::<Vec<_>>(), tpts[tpts.len() - 1] - tpts[0], 0.4, 2.6, 0.14, seed + 2), FurRegion::new(&[-1.0, 1.0].into_iter().map(|sx| [legs[sx][2], legs[sx][3], 1.3 * s]).collect::<Vec<_>>(), v(0.0, -0.4, -1.0), 0.4, 2.4, 0.14, seed + 3)];
    let body_fur = FurRegion::new(&[], v(0.0, 0.3, -1.0), 0.45, 2.4, 0.0, seed + 4);
    let quiet = [hinfo["eyes"].iter().copied().map(|e| [e, e, 0.8 * hsc]).collect::<Vec<_>>(), vec![(hinfo["nose"], hinfo["nose"], 0.7 * hsc)]].concat();
    fur_pass(&mut f_a, &regions, &body_fur, &quiet, 0.9);
    run(&mut f_a, &mut [hdet, hfx, fd_r, fd_l].into_iter().flatten().collect::<Vec<_>>(), 1.0);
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
    for sx in [-1.0, 1.0] {
        let (hp, kn, hk, ball, fw) = legs[sx];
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
    let shirt = shoulder_fix(jt, &mut pose::torso(&jt, 0.0, 0.85)[..pose::torso(&jt, 0.0, 0.85).len() - 1], s, 0.75 * s);
    run(&mut f_b, &shirt, 2.5);
    // open V neck over the chest fur
    f_b.sub(Cone(pc(v(0.0, -2.1, 2.9)), pc(v(0.0, -2.45, 0.3)), 0.95 * s, 0.1 * s), 0.25);
    f_b.add(Ring(jt["neck"] - up_c * 0.7 * s, (up_c + fwd_c * 0.15).unit(), 1.3 * s, cfg.r_feature(0.28)), 0.2); // collar
    // leather vest
    vest_pass(&mut f_b, jt);
    // sleeves to a rolled cuff on the forearm, folds at the elbow
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (jt[("sh", sx)], jt[("elbow", sx)], jt[("wrist", sx)]);
        let cuff = el + (wr - el) * 0.62;
        let axs = (cuff - el).unit();
        f_b.add(Cone(sh + v(0.0, 0.0, -0.3), el, 0.92 * s, 0.92 * s), 0.5);
        f_b.add(Sphere(el, 0.92 * s), 0.4);
        f_b.add(Cone(el, cuff, 0.95 * s, 0.9 * s), 0.35);
        f_b.add(Ring(cuff, axs.unit(), 0.9 * s, cfg.r_feature(0.28)), 0.12); // rolled cuff
        pose::sleeve_folds(&mut f_b, el - axs * 0.9 * s, cuff, 0.97 * s, 3, s * 0.95, v(0.0, 1.0, 0.0));
    }
    // trousers, wraps at the hock, foot wraps
    for sx in [-1.0, 1.0] {
        let (hp, kn, hk, ball, fw) = legs[sx];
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
            f_b.add(Ring(q, (axl + v(0.0, 0.12 * (if i % 2 == 0 { 1.0 } else { -1.0 }), 0.0)).unit(), 0.78 * s - 0.03 * i as f64, cfg.r_feature(0.2)), 0.12);
        }
        // foot wraps from the hock to the ball
        let axf = (ball - hk).unit();
        f_b.add(Cone(hk + (ball - hk) * 0.05, ball + fw * 0.2, 0.66 * s, 0.7 * s), 0.25);
        f_b.add(Ellipsoid(ball + fw * 0.45 * s + v(0.0, 0.0, 0.1), v(0.74, 0.95, 0.55) * s, basis(v(0.0, 0.0, 1.0), fw)), 0.25);
        for i in 0..3 {
            let q = hk + (ball - hk) * (0.22 + 0.24 * i as f64);
            f_b.add(Ring(q, (axf + v(0.18 * (if i % 2 == 0 { 1.0 } else { -1.0 }), 0.0, 0.0)).unit(), 0.68 * s, cfg.r_feature(0.2)), 0.1);
        }
    }
    // belt, buckle, pouch, scabbard
    let waist = pp(v(0.0, 0.0, 1.3));
    let belt = pose::surface_ring(&f_b, waist, rp * v(0.0, 0.0, 1.0), rp * v(0.0, -1.0, 0.0), 44, 0.1, 12.0, None);
    pose::add_strap(&mut f_b, &belt, waist, 1.1, cfg.fdm_min(0.5, 1.0), true, 0.14, 2.5);
    let fdir = rp * v(0.0, -1.0, 0.0);
    if let Some(bq) = f_b.surface_point(waist, fdir, 8.0) {
        let nb = f_b.normal(bq);
        let mb = basis(nb, v(0.0, 0.0, 1.0));
        let frame_b = Diff(Cuboid(bq + nb * 0.2, v(0.62, 0.62, 0.28), 0.1, mb), Cuboid(bq + nb * 0.2, v(0.36, 0.36, 0.5), 0.05, mb), 0.03);
        f_b.add(frame_b, 0.05);
        // prong
        f_b.add(Cone(bq + nb * 0.38 - mb.0[0] * 0.35, bq + nb * 0.38 + mb.0[0] * 0.1, cfg.r_feature(0.1), cfg.r_feature(0.1)), 0.03);
    }
    if let Some(pq) = f_b.surface_point(waist, rp * v(-1.0, 0.45, 0.0).unit(), 8.0) {
        let npq = f_b.normal(pq);
        let mp = basis(npq, v(0.0, 0.0, 1.0));
        let c_p = pq + npq * 0.15 - v(0.0, 0.0, 0.9);
        f_b.add(Cuboid(c_p, v(0.78, 0.82, 0.5), 0.2, mp), 0.1); // pouch
        f_b.add(Cuboid(c_p + v(0.0, 0.0, 0.35) + npq * 0.14, v(0.84, 0.46, 0.5), 0.15, mp), 0.06); // flap
        f_b.sub(Cone(c_p - mp.0[0] * 0.7 + npq * 0.55 + mp.0[1] * -0.1, c_p + mp.0[0] * 0.7 + npq * 0.55 + mp.0[1] * -0.1, 0.07, 0.07), 0.03);
        f_b.add(Sphere(c_p + npq * 0.6 - v(0.0, 0.0, 0.1), cfg.r_feature(0.16)), 0.04); // button
    }
    if let Some(lq) = f_b.surface_point(waist, rp * v(1.0, 0.15, 0.0).unit(), 8.0) {
        scabbard(cfg, &mut f_b, lq);
    }
    // vest edge, hanging strap tabs
    vest_trim(cfg, &mut f_b, jt, up_c, fwd_c);
    // bandana
    bandana(cfg, &mut f_b, hc, rh, hsc, hinfo);
    // weapons
    let tip = scimitar(cfg, &mut f_b, rh_c, d_b, blen);
    run(&mut f_b, main_gauche(cfg, lh_c, d_l, v(0.0, 0.0, 1.0)), 1.0);
    // =============================================================== combine
    f_a.merge(&f_b);
    let mut f = f_a;
    // tail support: a web from the lower tail curve down into the back of the rear thigh / hem
    let th = legs[legs.len() - 1][0];
    if let Some(q) = f.surface_point(th + (legs[legs.len() - 1][1] - th) * 0.2, v(0.0, 1.0, 0.0), 6.0) {
        f.add(Cone(tpts[2] + v(0.0, 0.2, -0.2), q, 0.5, 0.6), 0.3);
    }
    f.add(Cone(tpts[1], tpts[3] + v(0.0, 0.0, -1.0), 0.55, 0.45), 0.3);
    bandana_tails(cfg, &mut f, hinfo, jt);
    f.floor(hh - 0.6);
    let m_body = f.to_solid()?;
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", jt["crown"][2] - hh)])
}
