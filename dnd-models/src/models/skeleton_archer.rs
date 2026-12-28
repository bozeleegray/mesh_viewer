//! Skeleton Archer (#64), Medium, 25 mm base: at full draw in a side-on archer's stance. The feet are planted
//! across the line of the shot a little wider than the hips, both knees flexed (IK), the pelvis shifted back over the
//! rear (right) foot and dropping a little on the forward side, the chest closed side-on and the skull turned to
//! look down the arrow. The bow arm reaches toward the target with the elbow slightly bent and rotated out; the draw
//! arm's elbow is drawn back behind the head a little above the arrow, the forearm folding forward to an anchor
//! under the jaw.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, UP, V3, basis, linspace, rot, v};
use crate::kits::anatomy::{Curtain, arm, carpal_ops, curtain_ops, field_round, foot_ops, grip, leg, level, pitted, trunk};
use crate::kits::limbs::FlatCone;
use crate::kits::monster::undead::{ik, rf};
use crate::kits::monster::undead::strap_ops;
use crate::kits::parts::{Panel, Slab, membrane, polyline};
use crate::kits::place::Union;
use crate::kits::skeleton::{shoulder, tube_op};
use crate::kits::undead::Garment;
use crate::kits::undead::{even, spline};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Local, Op, Prim, Sphere, Tube, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const Y0: f64 = 3.45;
const ARM: [f64; 2] = [4.75, 4.05];
const LEG: [f64; 2] = [7.05, 6.75];

/// Arrow from its nock along d: barrelled shaft, swelled nock, three swept shield-cut vanes with thread
/// bindings at both ends, and a flat broadhead.
fn arrow_ops(cfg: &Cfg, nock: V3, d: V3, length: f64, fletch: bool, head: bool) -> Vec<Op> {
    let d = d.unit();
    let r = cfg.r_haft(0.45);
    let tipb = nock + d * length;
    let mid = nock + d * length * 0.45;
    let mut ops = vec![add(Cone(nock, mid, r * 0.94, r), 0.05), add(Cone(mid, tipb, r, r * 0.92), 0.05)];
    let up = if d[2].abs() < 0.9 { UP } else { v(1.0, 0.0, 0.0) };
    ops.push(add(Ellipsoid(nock - d * 0.05, v(r * 1.12, r * 1.12, 0.32), basis(d, up)), 0.06)); // swelled nock
    let side = d.cross(up).unit();
    let th = cfg.pick(0.7, 1.05);
    if head {
        ops.push(add(Cone(tipb - d * 0.35, tipb + d * 0.15, r * 0.95, r * 1.15), 0.05)); // socket
        ops.push(add(FlatCone::new(tipb - d * 0.05, tipb + d * 1.45, 0.66, cfg.tip(0.1), th, side).rounded(0.2), 0.05));
    }
    if fletch {
        let u = side.cross(d).unit();
        let (f0, f1) = (0.45, 2.35); // vane span behind the nock
        for k in 0..3 {
            let a = (90.0 + 120.0 * k as f64).to_radians();
            let rad = u * a.cos() + side * a.sin();
            let (base0, base1) = (nock + d * f0 + rad * r * 0.6, nock + d * f1 + rad * r * 0.6);
            let back_hi = nock + d * (f0 + 0.2) + rad * (r + 0.95); // tall trailing edge
            let mid_hi = nock + d * (f0 + 1.0) + rad * (r + 0.78);
            ops.push(add(Slab([base0, mid_hi, back_hi], th), 0.04));
            ops.push(add(Slab([base0, base1, mid_hi], th), 0.04));
        }
        {
            for z in [f0 - 0.1, f1 + 0.15] {
                ops.push(add(Cone(nock + d * (z - 0.15), nock + d * (z + 0.15), r + 0.1, r + 0.1), 0.05));
            }
        }
    }
    ops
}

/// Skeletal hand wrapped round the bow grip (bone_grip_ops), with carpal rows in place of the single wrist
/// block.
fn bow_hand_ops(cfg: &Cfg, gg: V3, axis: V3, ww: V3, rh: f64) -> Vec<Op> {
    let ops = grip(cfg, gg, axis, ww, rh, 4);
    let w = axis.unit();
    let back = ww - gg;
    let back = (back - w * back.dot(w)).unit();
    carpal_ops(cfg, ww, w, -back).into_iter().chain(ops.into_iter().skip(1)).collect()
}

/// Draw hand at the anchor: index finger above the nock, middle and ring fingers below, each hooking the
/// string (vertical through N) at its last joint; little finger curled in the palm, thumb relaxed down.
/// ad: arrow direction (toward the target), s: from the string toward the back of the hand. Returns ops.
fn draw_hand_ops(cfg: &Cfg, nn: V3, ww: V3, ad: V3, s: V3) -> Vec<Op> {
    let (ad, s) = (ad.unit(), s.unit());
    let mut up = s.cross(ad).unit();
    if up[2] < 0.0 {
        up = -up;
    }
    let mut ops = carpal_ops(cfg, ww, up, nn + s * 1.0 - ww);
    let rr = rf(cfg, 0.28);
    for [z, sc] in [[0.6, 0.95], [-0.6, 1.0], [-1.22, 0.93]] {
        let kk = nn + s * 1.05 - ad * 0.95 + up * z * 0.85;
        let j1 = nn + s * 0.62 + ad * 0.38 + up * z;
        let j2 = nn - s * 0.12 + ad * 0.52 * sc + up * z;
        let tt = nn - s * 0.55 + ad * 0.12 + up * z * 1.02;
        ops.push(add(Cone(ww + up * z * 0.35, kk, rf(cfg, 0.26), rf(cfg, 0.3)), 0.08)); // metacarpal
        ops.push(add(Sphere(kk, rf(cfg, 0.35)), 0.08)); // knuckle
        for (a, b, ra, rb) in [(kk, j1, rr * 1.04, rr), (j1, j2, rr, rr * 0.96), (j2, tt, rr * 0.96, rr * 0.86)] {
            ops.push(add(Cone(a, b, ra, rb), 0.05));
        }
        ops.push(add(Sphere(j1, rr * 1.12), 0.04));
        ops.push(add(Sphere(j2, rr * 1.06), 0.04));
    }
    // little finger curled into the palm
    let kk = nn + s * 1.05 - ad * 1.15 - up * 1.65;
    let p1 = kk + ad * 0.7 - s * 0.25 - up * 0.1;
    let p2 = p1 - ad * 0.25 - s * 0.45;
    ops.push(add(Cone(ww - up * 0.6, kk, rf(cfg, 0.24), rf(cfg, 0.27)), 0.08));
    ops.push(add(Sphere(kk, rf(cfg, 0.3)), 0.06));
    ops.push(add(Cone(kk, p1, rf(cfg, 0.26), rf(cfg, 0.25)), 0.05));
    ops.push(add(Sphere(p1, rf(cfg, 0.27)), 0.04));
    ops.push(add(Cone(p1, p2, rf(cfg, 0.25), rf(cfg, 0.22)), 0.04));
    // thumb relaxed down along the jaw
    let t0 = ww + up * 0.2 - s * 0.35 + ad * 0.2;
    let t1 = t0 + ad * 1.05 - up * 0.55 - s * 0.25;
    let t2 = t1 + ad * 0.8 - up * 0.55 - s * 0.05;
    let t3 = t2 + ad * 0.5 - up * 0.45 + s * 0.05;
    ops.push(add(Cone(t0, t1, rf(cfg, 0.32), rf(cfg, 0.3)), 0.08));
    ops.push(add(Sphere(t1, rf(cfg, 0.33)), 0.05));
    ops.push(add(Cone(t1, t2, rf(cfg, 0.3), rf(cfg, 0.28)), 0.05));
    ops.push(add(Sphere(t2, rf(cfg, 0.3)), 0.04));
    ops.push(add(Cone(t2, t3, rf(cfg, 0.28), rf(cfg, 0.24)), 0.04));
    ops
}

/// Recurve bow at full draw in the plane of up (along the riser) and bk (toward the archer): a squared riser
/// with an arrow shelf, flat limbs tapering in width (along side) and thickness, bending back toward the archer
/// and recurving at the tips, chipped edges and a split. Returns the limbs, the riser, and the tip of the lower and upper limb with its direction.
fn bow_ops(cfg: &Cfg, gg: V3, up: V3, bk: V3, side: V3, seed: u64, shelf_side: f64) -> (Vec<Op>, Vec<Op>, Pair<(V3, V3)>) {
    let (up, bk, side) = (up.unit(), bk.unit(), side.unit());
    let (mut limbs, mut riser) = (Vec::new(), Vec::new());
    let rr = M3([side, bk, up]);
    // riser: grip (round, wrapped later), a deeper section above with the shelf, a short one below
    riser.push(add(Cuboid(gg + up * 2.05 - bk * 0.05, v(0.62, 0.86, 0.95), 0.35, rr), 0.15));
    riser.push(add(Cuboid(gg - up * 1.75 - bk * 0.05, v(0.62, 0.8, 0.6), 0.3, rr), 0.15));
    riser.push(add(Cone(gg - up * 1.5, gg + up * 1.4, 0.78, 0.74), 0.15));
    riser.push(add(Cuboid(gg + up * 1.55 + side * shelf_side * 0.55, v(0.42, 0.62, 0.16), 0.12, rr), 0.12)); // shelf
    let mut tips = Pair([(V3::default(), V3::default()); 2]);
    let mut upper = Vec::new();
    let mut rng = Rng::new(seed + 5);
    for s in [1.0, -1.0] {
        let [z0, lz] = if s > 0.0 { [2.85, 6.4] } else { [2.25, 6.15] };
        let n = 30;
        let (mut pts, mut ws, mut ts) = (Vec::new(), Vec::new(), Vec::new());
        for i in 0..n + 1 {
            let t = i as f64 / n as f64;
            // full-draw bend, recurve at the tip
            let bend = 2.35 * t.powf(1.6) - 1.05 * ((t - 0.78) / 0.22).max(0.0).powi(2);
            pts.push(gg + up * s * (z0 + lz * t - 0.35 * ((t - 0.82) / 0.18).max(0.0).powi(2)) + bk * bend);
            ws.push(cfg.fdm_min(1.55 - 0.85 * t, 1.1)); // width
            ts.push(cfg.fdm_min(0.98 - 0.3 * t, 1.1)); // thickness
        }
        let mut segs: Vec<Box<dyn Prim>> = Vec::new();
        for i in 0..n {
            let (a, b) = (pts[i], pts[i + 1]);
            let t = (ts[i] + ts[i + 1]) / 2.0;
            // flat round cone: the width tapers continuously (constant-width boxes made a staircase of ridges)
            segs.push(Box::new(FlatCone::new(a, b, ws[i] / 2.0, ws[i + 1] / 2.0, t, side).rounded((t * 0.45).min(0.3))));
        }
        limbs.push(add(Union(segs, 0.0), 0.12)); // one primitive: no blend ridge at each segment joint
        // fade where the limb meets the riser
        limbs.push(add(Cuboid(pts[0] - up * s * 0.25, v(0.7, 0.7, 0.55), 0.3, rr), 0.2));
        let tip = pts[pts.len() - 1];
        let dt = (pts[pts.len() - 1] - pts[pts.len() - 2]).unit();
        tips[s] = (tip, dt);
        // string groove notched into both edges of the tip, and a weathered chip or two on the limb edges
        for e in [-1.0, 1.0] {
            limbs.push(sub(Sphere(tip - dt * 0.35 + side * e * (ws[ws.len() - 1] / 2.0 + 0.12), 0.22), 0.04));
        }
        for _ in 0..cfg.choose(2, 0) {
            let i = rng.integers(6, (n - 6) as i64) as usize;
            let e = rng.choice(&[-1.0, 1.0]);
            limbs.push(sub(Sphere(pts[i] + side * e * (ws[i] / 2.0 + 0.1), rng.uniform(0.22, 0.3)), 0.04));
        }
        if s > 0.0 {
            upper = pts;
        }
    }
    // split running down the back of the upper limb
    for i in 10..cfg.choose(17, 10) {
        let (a, b) = (upper[i], upper[i + 1]);
        let mut nrm = side.cross((b - a).unit()).unit();
        if nrm.dot(bk) < 0.0 {
            nrm = -nrm;
        }
        limbs.push(sub(Cone(a + nrm * 0.45 + side * 0.15, b + nrm * 0.45 + side * 0.1, 0.11, 0.11), 0.02));
    }
    (limbs, riser, tips)
}

/// A narrow torn strip hanging plumb from p0, swaying by `sway` at its end.
fn strip_ops(p0: V3, length: f64, w: f64, th: f64, sway: V3, twist_side: V3) -> Vec<Op> {
    let s = level(twist_side);
    let aa =
        polyline(&[p0 - s * w / 2.0, p0 - s * w / 2.0 - UP * length * 0.5 + sway * 0.4, p0 - s * w * 0.3 - UP * length + sway]);
    let bb = polyline(&[
        p0 + s * w / 2.0,
        p0 + s * w / 2.0 - UP * length * 0.5 + sway * 0.4,
        p0 + s * w * 0.15 - UP * length * 0.92 + sway,
    ]);
    membrane(
        |u: f64| aa(u),
        |u: f64| bb(u),
        Panel { t: th, nu: 6, nv: 2, scallop: 0.0, sag: 0.0, hint: v(1.0, 0.0, 0.0), ..Panel::default() },
    )
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 64;
    let diam = 25.0;
    let (_, hh, _) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.088, 0.093));
    let at_z = |z: f64| hh + z;
    let ground = hh - 0.05;
    // trunk: pelvis side-on, shifted back over the rear (right) foot, dropping toward the front hip
    let (pel_c, pel_r, pel_s) = (v(-0.35, Y0 + 0.55, at_z(15.3)), rot(-3.0, 4.0, -52.0), 1.05);
    let (chest_c, chest_r, chest_s) = (v(-0.1, Y0 - 0.05, at_z(21.55)), rot(3.0, -2.0, -62.0), 1.1);
    let (skull_c, skull_r, skull_s) = (v(0.4, Y0 - 0.85, at_z(28.3)), rot(-3.0, 7.0, -8.0), 0.95);
    let chest = (chest_c, chest_r, chest_s);
    let (mut ops, hip) = trunk(cfg, (pel_c, pel_r, pel_s), chest, (skull_c, skull_r, skull_s), 8.0);
    let joint = |sx: f64| shoulder(chest_c, chest_r, chest_s, sx);
    let (s_l, s_r) = (joint(1.0), joint(-1.0));
    // legs: feet across the line of the shot, toes turned a little toward the target; knees by IK
    let face = level(pel_r * v(0.0, -1.0, 0.0)); // where the pelvis faces
    let feet =
        Pair([(v(-0.1, 1.05, 0.0), level(face + v(0.0, -0.1, 0.0))), (v(0.15, -1.15, 0.0), level(face + v(0.0, -0.55, 0.0)))]);
    for sx in [1.0, -1.0] {
        let (off, fw) = feet[sx];
        let hp = hip.hips[sx];
        let a_want = v(hp[0], hp[1], ground) + off;
        let lat_h = level(fw.cross(UP)) * -1.0; // left of the foot
        let md = lat_h * -sx;
        let bb = a_want + fw * 3.35 * 0.92;
        let (fo, aa) = foot_ops(cfg, bb, fw, ground, md, 0.0);
        let kk = ik(hp, aa, LEG[0], LEG[1], fw + UP * 0.1 + lat_h * sx * 0.15);
        let lat = lat_h * sx;
        ops.extend(leg(cfg, hp, kk, aa, lat, fw));
        ops.extend(fo);
    }
    // bow arm: reaching to the target, elbow slightly bent and rotated out
    let aim0 = v(-0.04, -1.0, 0.03).unit();
    let w_l = s_l + aim0 * (ARM[0] + ARM[1]) * 0.965;
    let e_l = ik(s_l, w_l, ARM[0], ARM[1], v(1.0, 0.0, -0.35));
    let gg = w_l + level(aim0) * 1.1 - UP * 0.15; // grip centre
    let zz = UP;
    // anchor under the jaw, arrow over the shelf
    let nn = skull_c + v(0.55, -0.72, -3.25);
    let mut across = level(UP.cross(aim0)); // archer's left of the shot (+x)
    if across[0] < 0.0 {
        across = -across;
    }
    let rest = gg + zz * 1.82 + across * 0.75;
    let ad = (rest - nn).unit();
    let bk = -level(ad);
    let side = zz.cross(bk).unit();
    let s_hand = -across; // the draw hand lies on the right of the string
    let w_r = nn + s_hand * 0.9 - ad * 2.8 - zz * 0.15;
    let e_r = ik(s_r, w_r, ARM[0], ARM[1], v(0.3, 1.0, 0.2)); // elbow back behind the head, a little above the arrow
    for (sx, ee, ww) in [(1.0, e_l, w_l), (-1.0, e_r, w_r)] {
        ops.extend(arm(cfg, joint(sx), ee, ww, v(sx, 0.0, 0.0)));
    }
    // bow, string, arrow
    let (mut limbs, riser, tips) = bow_ops(cfg, gg, zz, bk, side, seed, side.dot(across).signum());
    let rr_grip = 0.78;
    let mut wrap = Vec::new();
    for i in 0..70 {
        // leather grip wrap: a tight helix of raised turns
        let t = i as f64 / 69.0;
        let a = t * 2.0 * PI * 7.0;
        let c = gg + zz * (-1.45 + 2.85 * t);
        wrap.push(add(Sphere(c + (side * a.cos() + bk * a.sin()) * rr_grip, 0.17), 0.05));
    }
    let mut string = Vec::new();
    let rs = rf(cfg, 0.3);
    for s in [1.0, -1.0] {
        let (tip, dt) = tips[s];
        let loop_c = tip - dt * 0.35;
        let nrm = side.cross(dt).unit();
        for e in [-1.0, 1.0] {
            // string loop round the tip, seated in the nocks
            let q0 = loop_c + side * e * 0.62;
            string.push(add(Cone(q0, q0 + nrm * 0.25 - dt * 0.6, rf(cfg, 0.26), rf(cfg, 0.26)), 0.05));
        }
        string.push(add(Cone(loop_c - side * 0.62, loop_c + side * 0.62, rf(cfg, 0.26), rf(cfg, 0.26)), 0.05));
        string.push(add(Cone(loop_c + bk * 0.2, nn, rs, rs), 0.05));
        let d = (loop_c - nn).unit();
        string.push(add(Cone(nn + d * 0.3, nn + d * 2.2, rs + 0.07, rs + 0.05), 0.05)); // centre serving
    }
    let arrow_len = (rest - nn).len() + 1.1;
    let arrow = arrow_ops(cfg, nn + ad * 0.05, ad, arrow_len, true, true);
    let hand_l = bow_hand_ops(cfg, gg, -zz, w_l, rr_grip + 0.05);
    let hand_r = draw_hand_ops(cfg, nn, w_r, ad, s_hand);
    let lc = Local { c: chest_c, r: chest_r, s: chest_s };
    // rope belt round the pelvis
    let (al, ar, cl, cr) = (hip.asis[1.0], hip.asis[-1.0], hip.crest[1.0], hip.crest[-1.0]);
    let tv = |vv: V3| pel_r * vv;
    let pl = Local { c: pel_c, r: pel_r, s: pel_s };
    let cord = vec![
        al + tv(v(0.15, -0.3, 0.1)),
        pl.p(v(0.0, -1.75, 0.3)),
        ar + tv(v(-0.15, -0.3, 0.1)),
        cr + tv(v(-0.35, 0.1, 0.05)),
        pl.p(v(0.0, 1.55, 1.0)),
        cl + tv(v(0.35, 0.1, 0.05)),
        al + tv(v(0.15, -0.3, 0.1)),
    ];
    let rcc = cfg.r_haft(0.42);
    // leather quiver hanging behind the right hip from two straps looped over the belt, mouth tipped forward
    let q_mid = pl.p(v(-3.0, 2.0, -2.4));
    let qa = tv(v(-0.2, -0.28, 1.0)).unit();
    let ql = 6.6;
    let (q_top, q_bot) = (q_mid + qa * ql * 0.5, q_mid - qa * ql * 0.5);
    let rq = 0.95;
    let qu = qa.cross(zz).unit();
    let qv = qa.cross(qu);
    let out_q = tv(v(-0.6, 0.8, 0.0)).unit(); // away from the hip
    let out_q = (out_q - qa * out_q.dot(qa)).unit();
    // rolled rim bottom cap open mouth
    let mut quiver = vec![
        add(Cone(q_bot, q_top, rq * 0.84, rq), 0.0),
        add(Cone(q_top - qa * 0.3, q_top + qa * 0.05, rq + 0.2, rq + 0.2), 0.12),
        add(Cone(q_bot - qa * 0.25, q_bot + qa * 0.3, rq * 0.84 + 0.16, rq * 0.84 + 0.1), 0.12),
        sub(Cone(q_top - qa * 1.0, q_top + qa * 0.5, rq - 0.42, rq - 0.42), 0.05),
    ];
    for t in [0.3, 0.72] {
        let c = q_bot + (q_top - q_bot) * t;
        // bands
        quiver.push(add(Cone(c - qa * 0.2, c + qa * 0.2, rq * (0.84 + 0.16 * t) + 0.13, rq * (0.84 + 0.16 * t) + 0.13), 0.08));
    }
    let seam_dir = out_q;
    let sp_pts =
        linspace(0.06, 0.9, 10).map(|t| q_bot + (q_top - q_bot) * t + seam_dir * rq * (0.84 + 0.16 * t)).collect::<Vec<_>>();
    quiver.push(add(Tube::new(&sp_pts, &vec![0.17; sp_pts.len()], false), 0.08)); // stitched seam
    for p in sp_pts[1..sp_pts.len() - 1].iter().copied() {
        quiver.push(sub(Sphere(p + seam_dir * 0.12 + qa * 0.15, 0.11), 0.02)); // stitch holes
    }
    let mut rng = Rng::new(seed);
    for k in 0..6 {
        let ang = 2.0 * PI * k as f64 / 6.0 + 0.3;
        let rad = if k % 2 == 1 { 0.36 } else { 0.22 };
        let off = (qu * ang.cos() + qv * ang.sin()) * rad;
        let d = (qa + off * 0.9 + rng.normal3(0.0, 0.05)).unit();
        let p0 = q_top - qa * 0.7 + off;
        let end = p0 + d * (3.1 + 0.25 * k as f64 + rng.uniform(0.0, 0.5));
        quiver.push(add(Cone(p0, end, cfg.r_haft(0.45), cfg.r_haft(0.45)), 0.05));
        // nock, vanes and bindings at the protruding end
        quiver.extend(arrow_ops(cfg, end, -d, 2.6, true, false).into_iter().skip(2));
    }
    // hangers: a strap from the belt over the right crest to a loop under the rim, and one from the back of the
    // belt to the lower band; each passes round the belt and through a ring on the quiver
    let mut strap = Vec::new();
    let (sw, st) = (0.9, cfg.pick(0.6, 1.0));
    let belt = polyline(&cord);
    for [u, t_q] in [[0.47, 0.8], [0.62, 0.42]] {
        let bp = belt(u);
        let qp = q_bot + (q_top - q_bot) * t_q;
        let rad = rq * (0.84 + 0.16 * t_q) + 0.12;
        let side_pt = qp + (bp - qp - qa * (bp - qp).dot(qa)).unit() * rad;
        let mid = (bp + side_pt) / 2.0 - UP * 0.25 + out_q * 0.1;
        strap.extend(strap_ops(&[bp + UP * 0.35, bp - UP * 0.1, mid, side_pt], q_mid, sw, st, 0.08, 4));
        strap.push(add(Cone(qp - qa * 0.3, qp + qa * 0.3, rad, rad), 0.08)); // loop round the quiver
        strap.push(add(Cuboid(bp, v(0.5, 0.5, 0.6), 0.25, basis(UP, out_q)), 0.1)); // fold over the belt
        let dr = (side_pt - qp).unit();
        let a1 = dr.cross(qa).unit();
        let ring_c = side_pt + dr * 0.25;
        let ring = (0..=8)
            .map(|k| (45.0 * k as f64).to_radians())
            .map(|a| ring_c + (a1 * a.cos() + qa * a.sin()) * 0.4)
            .collect::<Vec<_>>();
        strap.push(add(even(&spline(&ring, 2), rf(cfg, 0.2)), 0.04));
    }
    // field: bones (pitted), then the bow (grained) in its own field
    let gear = [&ops, &limbs, &riser, &wrap, &string, &arrow, &hand_l, &hand_r, &quiver, &strap].map(|ops| &ops[..]);
    let mut f = field_round(&gear, 1.5, hh - 1.0, h);
    f.apply_ops(&ops);
    let n_a = Noise3::new(0.4, seed);
    pitted(&mut f, &n_a, 0.03);
    let mut g = f.like();
    limbs.extend(riser);
    g.apply_ops(&limbs);
    let n_g = Noise3::new(1.0, seed + 3);
    // streaks vary only across the limb width (side): the limbs curve in the up / back plane, and a grain stretched
    // along `up` alone cut across the recurves as ridges
    g.map(|p, d| {
        if d.abs() >= 0.25 {
            return d;
        }
        let q = p - gg;
        let (qs, qb, qz) = (q.dot(side), q.dot(bk), q[2]);
        d + 0.035 * (n_g.at(v(qs * 6.0, qb * 0.4, qz * 0.35)) + 0.5 * n_g.at(v(qs * 12.0 + 5.0, qb * 0.8, qz * 0.7)))
    });
    f.merge(&g);
    f.apply_each(&wrap);
    f.apply_each(&string);
    f.apply_each(&arrow);
    f.apply_each(&hand_l);
    f.apply_each(&hand_r);
    f.apply_each(&quiver);
    f.apply_each(&strap);
    // torn hood remnant on the back of the skull, draping onto the shoulder blades
    let ls = Local { c: skull_c, r: skull_r, s: skull_s };
    let nz = Noise3::new(0.6, seed + 2);
    let keep = move |p: V3| {
        let q = skull_r.inv(p - skull_c) / skull_s;
        let n = nz.at(p);
        (-0.85 + 0.55 * n - q[1]).max(-1.5 + 0.5 * n - q[2])
    };
    let hood = Garment::new(
        cfg,
        vec![
            Box::new(ls.ell(v(0.0, 0.45, 0.1), v(2.0, 2.5, 2.12), M3::ID)),
            Box::new(ls.ell(v(0.0, 1.8, -0.9), v(1.65, 1.15, 1.15), M3::ID)),
        ],
        0.6,
    )
    .blend(0.5)
    .keep(keep);
    f.add(hood, 0.08);
    f.add(Cone(ls.p(v(0.0, 2.2, 1.3)), ls.p(v(0.15, 3.3, -0.55)), 0.85, rf(cfg, 0.38)), 0.5); // slumped point of the hood
    for [[a0, e0], [a1, e1]] in [
        [[0.75, 1.15], [1.35, 0.1]],
        [[-0.8, 1.1], [-1.4, 0.05]],
        [[0.25, 1.25], [0.45, 0.2]],
        [[-0.3, 1.2], [-0.6, 0.15]],
        [[1.7, 0.6], [2.0, -0.3]],
        [[-1.75, 0.55], [-2.05, -0.35]],
    ] {
        let mut pts = Vec::new();
        for t in linspace(0.0, 1.0, 5) {
            let (a, e) = (a0 + (a1 - a0) * t, e0 + (e1 - e0) * t);
            let dw = skull_r * v(a.sin() * e.cos(), a.cos() * e.cos(), e.sin());
            if let Some(qq) = f.surface_point(skull_c, dw, 5.0) {
                pts.push(qq + dw * 0.12);
            }
        }
        for (q0, q1) in pts.windows(2).map(|w| (w[0], w[1])) {
            f.sub(Cone(q0, q1, 0.22, 0.2), 0.15); // folds
        }
    }
    let th = cfg.pick(0.85, 1.1);
    let cowl = membrane(
        polyline(&[ls.p(v(1.45, 1.35, -1.35)), ls.p(v(1.6, 1.9, -2.6)), lc.p(v(1.35, 2.65, 2.55))]),
        polyline(&[ls.p(v(-1.45, 1.35, -1.35)), ls.p(v(-1.6, 1.9, -2.6)), lc.p(v(-1.45, 2.6, 2.6))]),
        Panel { t: th, nu: 8, nv: 6, scallop: 0.0, sag: 0.35, hint: chest_r * v(0.0, 1.0, 0.0), ..Panel::default() },
    );
    f.apply_ops(&cowl);
    for (qq, r) in [(v(0.4, 2.85, 2.4), 0.45), (v(-1.0, 2.8, 2.5), 0.4), (v(1.0, 2.75, 2.35), 0.35)] {
        f.sub(Sphere(lc.p(qq), r), cfg.pick(0.0, 0.15)); // ragged hem of the cowl
    }
    // ragged sleeve on the bow arm, sagging under the humerus, two strips hanging from it
    let ha = (e_l - s_l).unit();
    let (sl0, sl1) = (s_l + ha * 0.6, s_l + ha * 3.4);
    let nsl = Noise3::new(0.5, seed + 9);
    let keep_sleeve = move |p: V3| {
        let t = (p[0] - s_l[0]) * ha[0] + (p[1] - s_l[1]) * ha[1] + (p[2] - s_l[2]) * ha[2];
        t - (3.0 + 0.55 * nsl.at(p))
    };
    let sleeve = Garment::new(
        cfg,
        vec![
            Box::new(Cone(sl0, sl1, 0.82, 0.68)),
            Box::new(Ellipsoid((sl0 + sl1) / 2.0 - UP * 0.42, v(0.7, 0.7, 1.4), basis(ha, UP))),
        ],
        cfg.pick(0.42, 0.7),
    )
    .blend(0.45)
    .keep(keep_sleeve);
    f.add(sleeve, 0.1);
    let th_s = cfg.pick(0.75, 1.05);
    for (t, ll, sww) in [(2.0, 2.2, 0.62), (2.9, 1.6, 0.55)] {
        let p0 = s_l + ha * t - UP * 1.05;
        f.apply_ops(&strip_ops(p0, ll, sww, th_s, -ha * 0.35, ha));
    }
    // rope belt round the pelvis, front and back skirt tatters hanging plumb in gathered folds
    f.add(even(&spline(&cord, 6), rcc), 0.1);
    for i in 0..16 {
        // rope twist
        let t = i as f64 / 16.0;
        f.sub(Sphere(belt(t) + UP * (rcc + 0.05), 0.13), 0.02);
    }
    let knot = cord[0] + tv(v(0.1, -0.25, -0.05));
    f.add(Sphere(knot, rcc + 0.25), 0.1);
    for sway in [v(0.0, -0.2, 0.0), v(0.25, -0.1, 0.0)] {
        f.apply_ops(&[tube_op(&[knot, knot - UP * 1.2 + sway * 0.5, knot - UP * 2.4 + sway], rcc, rf(cfg, 0.36), 0.08)]);
    }
    let th = cfg.pick(0.8, 1.1);
    let front = vec![pl.p(v(-1.45, -1.75, 0.1)), pl.p(v(-0.5, -2.0, 0.2)), pl.p(v(0.5, -2.0, 0.2)), pl.p(v(1.4, -1.75, 0.1))];
    let rear = vec![pl.p(v(1.35, 1.25, 0.75)), pl.p(v(0.45, 1.55, 0.9)), pl.p(v(-0.45, 1.55, 0.9)), pl.p(v(-1.35, 1.25, 0.75))];
    f.apply_ops(&curtain_ops(
        &front,
        pel_c,
        4.4,
        th,
        seed + 11,
        Curtain { folds: 2.5, amp: 0.3, flare: 0.45, ..Default::default() },
    ));
    f.apply_ops(&curtain_ops(&rear, pel_c, 5.0, th, seed + 12, Curtain { amp: 0.32, flare: 0.3, ..Default::default() }));
    f.floor(hh - 0.6);
    let m_body = f.to_solid()?;
    let top = f.surface_point(skull_c, v(0.0, 0.0, 1.0), 40.0).ok_or("no skin where top belongs")?;
    let head_top = top[2] - hh;
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&m_body), &[("head_top", head_top)])
}
