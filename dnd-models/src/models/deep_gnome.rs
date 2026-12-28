//! Deep Gnome (Svirfneblin), Small, 25 mm base: a wiry, bald gnome of the deep earth creeping across a
//! crystal-studded cavern floor, a war pick held low and ready in the right hand and a glittering raw
//! crystal balanced on the left palm, its big ears pricked and its great nose lifted as it sniffs the air.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, linspace, rot, v, Pair, M3, V3};
use crate::kits::common::mushroom_sized;
use crate::kits::dwarf::{dwarf, dwarf_face_ops, wide_belt};
use crate::kits::elemental::{crystal, crystal_cluster_spread};
use crate::kits::figure::{grip_ops, open_hand_least};
use crate::kits::limbs::chain;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::{bandit, pose};
use crate::mesh::largest;
use crate::noise::crust;
use crate::rng::Rng;
use crate::sdf::{add, smin, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Op, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

const CROWN: f64 = 15.6;
/// Long pointed ear swept out, up and back, hollowed on its front face.
fn ear_ops(cfg: &Cfg, jt: &Joints, sx: f64) -> Vec<Op> {
    let (rr, hs) = (jt.rh, jt.hs);
    let root = v(sx * 1.65, 0.2, -0.35);
    let d = v(sx * 0.86, 0.3, 0.55).unit(); // root to tip
    let n = v(sx * 0.25, -1.0, 0.1); // the hollow faces forward
    let n = (n - d * n.dot(d)).unit();
    let mm = rr * M3([n.cross(d), n, d]); // columns: width, thickness, length
    let t = cfg.pick(0.36, 0.68);
    let q = |a: f64, off: f64, w: f64| jt.on_head(root + d * a + n * off + n.cross(d) * w);
    // tip lobe
    let mut ops = vec![
        add(Ellipsoid(q(1.35, 0.0, 0.0), v(0.85 * hs, t, 1.6 * hs), mm), 0.2),
        add(Cone(q(2.0, 0.0, 0.0), q(3.55, 0.0, 0.0), 0.42 * hs, cfg.pick(0.3, 0.58)), 0.25),
        add(Sphere(q(0.35, 0.0, -0.35 * sx), 0.42 * hs), 0.2),
    ];
    if !cfg.fdm {
        ops.push(sub(Ellipsoid(q(1.4, 0.42 / hs, 0.0), v(0.48 * hs, 0.3, 1.2 * hs), mm), 0.1));
        ops.push(add(Cone(q(0.5, 0.2, 0.0), q(1.15, 0.22, 0.0), 0.2, 0.14), 0.1));
        // inner fold
    }
    ops
}

/// Jerkin, laces, belt and pouch in a field of their own.
fn garment_field(cfg: &Cfg, jt: &Joints, lo: V3, hi: V3, h: f64) -> Field {
    let (s, rc, rp) = (jt.s, jt.rc, jt.rp);
    let pc = |q: V3| jt.chest + rc * (q * s);
    let mut gg = Field::new(lo, hi, h);
    gg.apply_ops(&pose::torso(jt, 0.1, 1.0));
    gg.add(Ellipsoid(pc(v(0.0, -0.3, -0.4)), v(3.0, 2.35, 2.9) * s, rc), 0.8); // cloth over the hollows
    for sx in [-1.0, 1.0] {
        // the skirt follows the thighs
        let (hp, kn) = (jt.hip[sx], jt.knee[sx]);
        gg.add(Cone(hp, hp + (kn - hp) * 0.75, 2.0 * s, 1.75 * s), 0.9);
    }
    gg.map(|p, d| {
        let V3([x, y, z]) = rp.inv(p - jt.pelvis);
        // leather thickness, standing further off the thighs toward the hem
        let d = d - 0.34 - cfg.pick(0.3, 0.0) * (-z / (1.2 * s)).clamp(0.0, 1.0);
        // scalloped flaps, cut up between the legs
        let flap = cfg.pick(0.22, 0.0) * (8.0 * x.atan2(-y)).cos();
        let hem = cfg.pick(-1.75, -1.2) * s + flap + cfg.pick(0.9, 0.5) * s * (-(x / (1.1 * s)).powi(2)).exp();
        let V3([cx, cy, cz]) = rc.inv(p - jt.chest);
        // collar line with a V at the front
        let cleft = 1.1 * (-cy / (2.0 * s)).clamp(0.0, 1.0) * (1.0 - cx.abs() / (1.6 * s)).clamp(0.0, 1.0) * s;
        d.max(hem - z).max(cx.abs() - 3.55 * s).max(cz - (2.75 * s - cleft)) // the second: armholes
    });
    let fwd = rc * v(0.0, -1.0, 0.0);
    // front opening and criss-cross laces
    let front = linspace(1.2, -2.3, 9).map(|z| gg.surface_point(pc(v(0.0, 0.0, z)), fwd, 6.0)).collect::<Vec<_>>();
    let front = front.into_iter().flatten().collect::<Vec<_>>();
    for (a, b) in front.windows(2).map(|w| (w[0], w[1])) {
        gg.sub(Cone(a, b, 0.16, 0.16), 0.05);
    }
    let zs = linspace(0.8, -1.2, 3).collect::<Vec<_>>();
    let eye = Pair([-1.0, 1.0].map(|sx| [0, 1, 2].map(|i| gg.surface_point(pc(v(sx * 0.85, 0.0, zs[i])), fwd, 6.0))));
    for i in 0..zs.len() - 1 {
        for sx in [-1.0, 1.0] {
            if let (Some(a), Some(b)) = (eye[sx][i], eye[-sx][i + 1]) {
                gg.add(Cone(a, b, cfg.r_feature(0.2), cfg.r_feature(0.2)), 0.03);
            }
        }
    }
    for q in eye.0.iter().flatten().flatten() {
        gg.add(Sphere(*q, cfg.r_feature(0.3)), 0.03);
    }
    wide_belt(cfg, &mut gg, jt);
    let wc = v(jt.pelvis[0], jt.pelvis[1], jt.pelvis[2] + 1.45 * s);
    // pouch on the left hip, hanging from the belt
    if let Some(q) = gg.surface_point(wc, rp * v(0.93, -0.35, 0.0), 7.0) {
        let n = (q - wc).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
        let mm = M3([v(0.0, 0.0, 1.0).cross(n), n, v(0.0, 0.0, 1.0)]);
        let c = q + n * 0.3 - v(0.0, 0.0, 1.0);
        gg.add(Ellipsoid(c, v(0.95, 0.75, 1.05), mm), 0.1);
        gg.add(Cuboid(c + n * 0.25 + v(0.0, 0.0, 0.5), v(0.9, 0.62, 0.45), 0.25, mm), 0.04); // flap
        gg.add(Sphere(c + n * 0.9 + v(0.0, 0.0, 0.2), cfg.r_feature(0.22)), 0.03);
        // toggle
    }
    gg
}

/// Prospector's pack on the back, straps over the shoulders, with a blanket roll and crystals on top.
fn pack_ops(cfg: &Cfg, gg: &Field, jt: &Joints, seed: u64) -> Result<Vec<Op>> {
    let (s, rr) = (jt.s, jt.rc);
    let mut rng = Rng::new(seed);
    let pc = |q: V3| jt.chest + rr * (q * s);
    let back = gg.surface_point(pc(v(0.0, 0.0, -0.4)), rr * v(0.0, 1.0, 0.0), 7.0).ok_or("no skin where back belongs")?;
    let ll = |q: V3| back + rr * q;
    // sagging load
    let mut ops = vec![
        add(Cuboid(ll(v(0.0, 0.75, -0.2)), v(2.0, 1.3, 1.9), 0.6, rr), 0.1),
        add(Ellipsoid(ll(v(0.0, 1.3, -0.7)), v(1.8, 1.15, 1.45), rr), 0.3),
    ];
    for (i, [x, y]) in [[-0.9, 0.9], [0.15, 1.2], [1.0, 0.7]].into_iter().enumerate() {
        // crystals out of the top
        let d = rr * v(x * 0.35, 0.35, 1.0).unit();
        ops.push(add(
            crystal(
                ll(v(x, y, 1.0)),
                d,
                2.2 + (if i == 1 { 0.5 } else { 0.0 }),
                cfg.pick(0.52, 0.7),
                0.35,
                rng.uniform(0.0, 60.0),
            ),
            0.05,
        ));
    }
    ops.push(add(Cuboid(ll(v(0.0, 1.15, 0.95)), v(2.1, 1.15, 0.5), 0.35, rr), 0.08)); // flap, top
    ops.push(add(Cuboid(ll(v(0.0, 2.1, 0.35)), v(1.75, 0.32, 0.95), 0.25, rr), 0.08)); // flap, front
    ops.push(add(Cuboid(ll(v(0.0, 2.45, -0.1)), v(cfg.pick(0.35, 0.55), 0.3, 1.2), 0.12, rr), 0.04)); // closing strap
    ops.push(add(Cuboid(ll(v(0.0, 2.68, -0.45)), v(0.62, 0.22, 0.45), 0.1, rr), 0.03)); // buckle
    if !cfg.fdm {
        ops.push(sub(Cuboid(ll(v(0.0, 2.95, -0.45)), v(0.36, 0.18, 0.22), 0.05, rr), 0.02));
    }
    // blanket roll slung under the pack, spiral ends, two ties
    let rc = ll(v(0.0, 1.2, -2.45));
    let ax = rr * v(1.0, 0.0, 0.0);
    ops.push(add(Cone(rc - ax * 1.75, rc + ax * 1.75, 0.95, 0.95), 0.05));
    for sx in [-1.0, 1.0] {
        let e = rc + ax * sx * 2.7;
        ops.push(sub(Cuboid(e + ax * sx * 0.25, v(0.6, 1.4, 1.4), 0.0, rr), 0.05)); // flat rolled ends
        let c0 = rc + ax * sx * 1.1;
        let ring = linspace(0.0, 2.0 * PI, 15)
            .map(|a| c0 + (rr * v(0.0, 1.0, 0.0) * a.cos() + rr * v(0.0, 0.0, 1.0) * a.sin()) * 1.0)
            .collect::<Vec<_>>();
        ops.extend(chain(&ring, &[cfg.r_feature(0.2); 15], 0.05));
    }
    Ok(ops)
}

/// Pack straps from the shoulder blades over the collar bones to under the arms.
fn shoulder_straps(cfg: &Cfg, f: &mut Field, gg: &Field, jt: &Joints) {
    let (s, rr) = (jt.s, jt.rc);
    let rad = cfg.r_feature(0.3);
    for sx in [-1.0, 1.0] {
        let c = jt.chest + rr * (v(sx * 2.05, 0.1, -0.3) * s);
        let mut pts = Vec::new();
        for a in linspace(5.0, 200.0, 36).map(f64::to_radians) {
            // from low on the chest, over the shoulder, to the pack
            if let Some(p) = gg.surface_point(c, rr * v(0.0, -a.cos(), a.sin()), 6.0) {
                pts.push(p);
            }
        }
        for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
            let ll = (b - a).len();
            if 1e-06 < ll && ll < 2.0 {
                let m = (a + b) / 2.0;
                f.add(Cuboid(m, v(0.5, rad, ll / 2.0 + 0.2), 0.15, basis(b - a, m - c)), 0.12);
            }
        }
    }
}

/// Leather bracer with rolled ends and lacing on the forearm, and a rolled shirt cuff at the elbow.
fn bracer(cfg: &Cfg, f: &mut Field, jt: &Joints, sx: f64) {
    let s = jt.s;
    let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
    let at = |t: f64| el + (wr - el) * t;
    f.add(Cone(at(0.45), at(0.93), 0.98 * s, 0.82 * s), 0.05);
    for [t, r] in [[0.42, 1.0], [0.95, 0.84]] {
        f.add(Cone(at(t), at(t + 0.04), r * s + 0.1, r * s + 0.1), 0.05);
    }
    let d = (wr - el).unit();
    let mut out = d.cross(v(0.0, 0.0, 1.0)).unit() * sx;
    if out.dot(v(sx, -0.6, 0.0)) < 0.0 {
        out = -out;
    }
    let mm = basis(d, out);
    if !cfg.fdm {
        for t in [0.55, 0.67, 0.79] {
            let r = (0.98 - 0.2 * (t - 0.45) / 0.5) * s;
            let c = at(t) + mm.0[1] * r;
            f.add(Cone(c - mm.0[0] * 0.35 - d * 0.15, c + mm.0[0] * 0.35 + d * 0.15, 0.15, 0.15), 0.03);
        }
    }
    let up = (jt.sh[sx] - el).unit();
    for i in 0..2 {
        // sleeve rolled above the elbow
        let c = el + up * (0.75 + 0.55 * i as f64);
        f.add(Ellipsoid(c, v(1.24, 1.24, 0.42) * s, basis(up, v(0.0, 0.3, 1.0))), 0.08);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1709;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.07);
    let mut rng = Rng::new(seed);
    let g = hh - 0.1;
    let za = g + 1.2;
    let mut p = Pose {
        scale: 0.82,
        pelvis: v(0.0, 0.0, 0.0),
        pelvis_rot: v(12.0, 0.0, 10.0),
        chest_rot: v(16.0, 0.0, 6.0),
        head_rot: v(-30.0, 0.0, -14.0),
        ankle: Sides(v(-2.2, -2.2, za), v(2.4, 2.6, za)),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        knee_pole: Sides(v(-0.5, -1.0, 0.0), v(0.5, -1.0, 0.0)),
        hand: Sides(v(-5.0, -3.4, hh + CROWN - 8.8), v(4.3, -5.0, hh + CROWN - 8.0)),
        elbow_pole: Sides(v(-1.0, 0.6, -0.2), v(1.0, 0.5, -0.6)),
        ..dwarf()
    };
    let j0 = p.solve();
    p.pelvis = v(0.0, 0.0, hh + CROWN - (j0.crown[2] - j0.pelvis[2]));
    let jt = p.solve();
    let (s, hs) = (jt.s, jt.hs);
    let (lo, hi) = (v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + CROWN + 6.5));
    let (mut ops, mut det) = (pose::torso(&jt, -0.3, 1.0), Vec::new());
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.0, true));
        ops.extend(pose::leg(&jt, sx, 1.0));
        let (bb, bd) = pose::boot_ops(&jt, sx, true, 0.5, g);
        ops.extend(bb);
        det.extend(bd);
    }
    let (hb, hd) = bandit::head_ops(cfg, &jt, false, false, 1.15, 0.6, false);
    ops.extend(hb);
    det.extend(hd);
    det.extend(dwarf_face_ops(cfg, &jt));
    let pp = |q: V3| jt.on_head(q);
    let rhh = jt.rh;
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r * hs, rhh);
    // great hooked nose with flared nostrils
    det.extend([
        add(Cone(pp(v(0.0, -2.3, 0.1)), pp(v(0.0, -3.1, -0.45)), 0.36 * hs, 0.5 * hs), 0.2),
        add(Cone(pp(v(0.0, -3.1, -0.45)), pp(v(0.0, -3.25, -1.0)), 0.52 * hs, 0.5 * hs), 0.15),
    ]);
    for sx in [-1.0, 1.0] {
        det.push(add(Sphere(pp(v(sx * 0.45, -2.85, -0.98)), 0.33 * hs), 0.12));
        det.push(sub(Sphere(pp(v(sx * 0.26, -3.05, -1.45)), 0.14 * hs), 0.05));
        det.extend(ear_ops(cfg, &jt, sx));
    }
    // furrows across the bald brow, a wart, and a tufted chin beard
    for [z, y] in [[1.2, -2.16], [1.62, -1.95]] {
        let arc = linspace(-0.95, 0.95, 7).map(|x| pp(v(x, y + 0.28 * x * x - 0.06, z - 0.12 * x * x))).collect::<Vec<_>>();
        det.extend(arc.windows(2).map(|w| (w[0], w[1])).map(|(a, b)| sub(Cone(a, b, 0.08, 0.08), 0.18)));
    }
    det.push(add(Sphere(pp(v(0.75, -1.72, 1.35)), cfg.r_feature(0.16)), 0.06));
    det.push(add(ee(v(0.0, -1.75, -2.25), v(0.75, 0.55, 0.55)), 0.2));
    for (j, x) in linspace(-0.55, 0.55, 5).enumerate() {
        det.push(add(
            Cone(
                pp(v(x, -2.05, -2.15)),
                pp(v(x * 1.15, -2.35 + 0.15 * (j % 2) as f64, -3.05 - 0.35 * (1.0 - x.abs()))),
                0.24 * hs,
                cfg.r_feature(0.2),
            ),
            0.06,
        ));
    }
    let mut f = Field::new(lo, hi, h);
    f.apply_ops(&ops);
    f.apply_each(&det);
    let gg = garment_field(cfg, &jt, lo, hi, h);
    for (a, b) in f.d.iter_mut().zip(&gg.d) {
        *a = smin(f64::from(*a), f64::from(*b), cfg.pick(0.04, 0.4)) as f32;
    }
    f.apply_ops(&pack_ops(cfg, &gg, &jt, seed)?);
    shoulder_straps(cfg, &mut f, &gg, &jt);
    for sx in [-1.0, 1.0] {
        bracer(cfg, &mut f, &jt, sx);
        // turned-down boot cuff and an instep strap
        let (an, kn) = (jt.ankle[sx], jt.knee[sx]);
        let shin = (kn - an).unit();
        let c = an + (kn - an) * 0.52;
        f.add(Cone(c, c + shin * 0.35, 1.32 * s + 0.12, 1.36 * s + 0.2), 0.04);
        let toe = jt.toe[sx];
        for dz in [0.1, 0.75] {
            let ring = linspace(0.0, 2.0 * PI, 19)
                .map(|a| f.surface_point(an + shin * dz, toe * a.cos() + toe.cross(shin) * a.sin(), 2.5))
                .collect::<Vec<_>>();
            let ring = ring.into_iter().flatten().collect::<Vec<_>>();
            for (a, b) in ring.windows(2).map(|w| (w[0], w[1])) {
                if (b - a).len() < 1.0 {
                    f.add(Cone(a, b, cfg.r_feature(0.2), cfg.r_feature(0.2)), 0.05);
                }
            }
        }
        // knee patch
        let out = (kn - (jt.hip[sx] + jt.ankle[sx]) / 2.0).unit();
        if let Some(q) = f.surface_point(kn, out, 4.0) {
            let mm = basis((jt.ankle[sx] - jt.hip[sx]).unit(), out);
            f.add(Ellipsoid(q - out * 0.3, v(1.05, 0.6, 1.2), mm), 0.03);
        }
    }
    // war pick in the right hand
    let (hand_r, hand_l) = (jt.hand[-1.0], jt.hand[1.0]);
    let hax = v(-0.12, -0.42, 0.88).unit(); // haft held low, angled forward
    let rh = cfg.pick(0.46, 0.6);
    let (butt, top) = (hand_r - hax * 2.6, hand_r + hax * 6.2);
    f.add(Cone(butt, top, rh, rh), 0.0);
    f.add(Ellipsoid(butt, v(rh + 0.28, rh + 0.28, 0.5), basis(hax, v(0.0, 1.0, 0.0))), 0.05); // pommel
    pose::grip_wrap(&mut f, hand_r, hax, 4.2, rh, 9.0, 1.0);
    let st = v(-0.35, -1.0, 0.0);
    let st = (st - hax * st.dot(hax)).unit(); // striking direction: forward
    let rhm = M3([st.cross(hax), st, hax]);
    let hc = top - hax * 0.5;
    f.add(Cuboid(hc, v(0.72, 0.85, 0.8), 0.12, rhm), 0.05); // socket
    for dz in [-0.72, 0.72] {
        f.add(Cuboid(hc + hax * dz, v(0.85, 0.98, cfg.pick(0.2, 0.5)), 0.1, rhm), 0.03);
        // socket bands
    }
    let (p0, p1, p2) = (hc + st * 0.5, hc + st * 2.9 + hax * 0.35, hc + st * 4.6 - hax * 1.7);
    let bow = |t: f64| p0 * (1.0 - t).powi(2) + p1 * (2.0 * (1.0 - t) * t) + p2 * (t * t);
    let spike = linspace(0.0, 1.0, 16).map(bow).collect::<Vec<_>>();
    let (w0, w1) = (cfg.pick(0.64, 0.8), cfg.pick(0.36, 0.66));
    let taper = linspace(w0, w1, 16).collect::<Vec<_>>();
    f.apply_ops(&chain(&spike, &taper, 0.05));
    let ridge = spike.iter().copied().zip(&taper).map(|(q, r)| q + rhm.0[2] * (r - 0.05)).collect::<Vec<_>>();
    // forged ridge along the back
    f.apply_ops(&chain(&ridge[..14], &linspace(0.3, 0.2, 14).collect::<Vec<_>>(), 0.08));
    f.add(Cone(spike[spike.len() - 2], spike[spike.len() - 1], w1 + 0.03, w1), 0.05);
    f.add(Cuboid(hc - st * 1.15, v(0.5, 0.6, 0.5), 0.1, rhm), 0.05); // hammer neck
    f.add(Cuboid(hc - st * 1.85, v(0.75, cfg.pick(0.36, 0.55), 0.75), 0.12, rhm), 0.03); // hammer face
    f.apply_ops(&grip_ops(cfg, hand_r, hax, v(-0.9, 0.1, 0.3), rh, s * 1.12));
    // raw crystal standing on the open left palm
    let fw = v(-0.15, -1.0, 0.12).unit();
    // fingers no thinner than the print minimum
    let hand = open_hand_least(cfg, hand_l, fw, v(0.0, 0.0, 1.0), s * 1.35, 0.55, 0.2, cfg.r_feature(0.3));
    f.apply_ops(&hand);
    let cc = hand_l + fw * 0.35 + v(0.0, 0.0, 0.1);
    for (d, ln, r) in [
        (v(0.05_f64, -0.05_f64, 1.0_f64), 3.5_f64, 0.68_f64),
        (v(0.62, -0.15, 0.8), 2.3, 0.5),
        (v(-0.6, 0.0, 0.8), 2.5, 0.52),
        (v(0.05, -0.7, 0.75), 2.0, 0.48),
    ] {
        f.add(crystal(cc, d.unit(), ln, r.max(cfg.pick(0.4, 0.68)), 0.3, 20.0 * ln), 0.04);
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    f.fill_voids();
    let head_top = jt.crown[2] - hh;
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);
    // cavern floor
    let rock = crust(seed + 2, 0.35, 0.0, 1.5);
    let mut gops = Vec::new();
    // split geode at the rear left: a rock shell opened toward the front, lined with crystals
    let gc = v(7.0, 4.6, hh + 1.1);
    let gd = v(0.25, -0.75, 0.6).unit();
    gops.push(add(Displace(Ellipsoid(gc, v(3.0, 2.75, 2.6), M3::ID), rock.clone(), 0.4), 0.2));
    gops.push(sub(Ellipsoid(gc + gd * cfg.pick(1.85, 2.3), v(cfg.pick(1.6, 1.5), cfg.pick(1.6, 1.5), 1.7), M3::ID), 0.5));
    let (gu, gv) = (basis(gd, v(0.0, 0.0, 1.0)).0[0], basis(gd, v(0.0, 0.0, 1.0)).0[1]);
    let ng = cfg.choose(6, 4);
    for i in 0..ng + 1 {
        let a = 2.0 * PI * i as f64 / ng as f64;
        let rad = if i == ng { 0.0 } else { 1.0 }; // the last one stands in the middle
        let b = gc + gd * (cfg.pick(-0.25, 0.3) + 0.55 * rad) + (gu * a.cos() + gv * a.sin()) * rad * cfg.pick(1.05, 0.85);
        let d = (gd * 1.0 - (gu * a.cos() + gv * a.sin()) * rad * 0.35).unit();
        gops.push(add(
            crystal(
                b - d * 0.4,
                d,
                rng.uniform(1.5, 1.9) * cfg.pick(1.0, 0.8) + (if i == ng { 0.4 } else { 0.0 }),
                if i == ng { cfg.pick(0.8, 1.0) } else { cfg.pick(0.6, 0.95) },
                cfg.pick(0.45, 0.3),
                rng.uniform(0.0, 60.0),
            ),
            0.04,
        ));
    }
    // clusters of crystal prisms on rock footings
    for (c, n, sz) in [([-7.0, 5.6], 6, 1.0), ([7.0, -6.2], 4, 0.72), ([-9.0, -3.2], 3, 0.62)] {
        let q = v(c[0], c[1], hh - 0.1);
        gops.push(add(Displace(Ellipsoid(q, v(2.0 * sz, 1.8 * sz, 0.8), M3::ID), rock.clone(), 0.4), 0.2));
        gops.extend(crystal_cluster_spread(
            cfg,
            q,
            v(0.12 * f64::signum(c[0]), 0.0, 1.0),
            &mut rng,
            n,
            (2.6 * sz, 4.2 * sz),
            (0.62 * sz + 0.1, 0.85 * sz + 0.1),
            34.0,
        ));
    }
    // stalagmite with a stepped, dripped profile behind the figure
    let q = v(-1.6, 8.6, hh - 0.2);
    for [z, r] in [[0.0, 1.55], [1.0, 1.15], [2.0, 0.85], [3.0, 0.6]] {
        gops.push(add(Cone(q + v(0.0, 0.0, z), q + v(0.1, 0.0, z + 1.2), r, r * 0.62), 0.12));
    }
    gops.push(add(Cone(q + v(0.1, 0.0, 3.8), q + v(0.15, 0.0, 5.0), 0.45, cfg.r_feature(0.28)), 0.1));
    // cave mushrooms by the stalagmite, and chips of ore broken out by the pick
    for (x, y, sz) in [(1.0_f64, 9.0_f64, 1.0_f64), (2.2, 8.4, 0.75), (-3.9, 8.6, 0.8)] {
        gops.extend(mushroom_sized(cfg, v(x, y, hh - 0.1), v(0.08 * x, 0.0, 1.0), cfg.pick(sz, sz.max(1.0) * 1.35), 0.95, 1.3));
    }
    for _ in 0..11 {
        let (a, r) = (rng.uniform(PI, 2.0 * PI), rng.uniform(5.5, 10.2));
        let e = rng.uniform(0.42, 0.65) * cfg.pick(1.0, 1.4);
        gops.push(add(
            Cuboid(v(r * a.cos(), r * a.sin(), hh + 0.12), v(e, e * 0.8, e * 0.75), 0.08, {
                let r = V3(std::array::from_fn(|_| rng.uniform(0.0, 90.0)));
                rot(r[0], r[1], r[2])
            }),
            0.05,
        ));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    ground.fill_voids();
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    let mut m = base.union(&ground.to_solid()?).union(&m_fig);
    if !cfg.draft {
        // merge flat runs of voxel facets, far below print resolution
        m = m.simplify(0.004);
    }
    figure(m, &[("head_top", head_top)])
}
