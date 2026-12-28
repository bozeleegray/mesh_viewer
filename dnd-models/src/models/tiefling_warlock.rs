//! Tiefling Warlock (#26), Medium, 25 mm base: a tiefling warlock standing with the weight on the left leg,
//! the right hand held out at chest height palm up under a floating orb of eldritch energy whose tendrils
//! swirl down round the fingers and wrist, the left hand carrying a closed pact tome by its spine at the hip
//! with its sigil cover turned forward.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, basis, interp, linspace, modulo, v};
use crate::kits::common::arclen;
use crate::kits::monster::arms::Plate;
use crate::kits::place::Union;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::prims::{Diff, Inter, Plane, Skirt};
use crate::kits::{bandit, biped, garb, human, outfit, pose};
use crate::rng::Rng;
use crate::sdf::bounds;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, add, ops_bounds, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const CROWN: f64 = 31.0;
fn pose(hh: f64) -> (Pose, f64) {
    let s = 1.04;
    let g = hh - 0.15;
    let za = g + 1.35 * s;
    let mut p = Pose {
        scale: s,
        pelvis: v(0.25, 0.4, 0.0),
        pelvis_rot: v(0.0, 4.0, 10.0),
        chest_rot: v(2.0, -3.0, -8.0),
        head_rot: v(4.0, 0.0, -12.0),
        ankle: Sides(v(-2.4, -2.2, za), v(2.0, -1.0, za)),
        toe: Sides(v(-0.45, -0.9, 0.0), v(0.35, -0.94, 0.0)),
        knee_pole: Sides(v(-0.25, -1.0, 0.0), v(0.15, -1.0, 0.0)),
        hand: Sides(v(-4.6, -5.6, hh + 18.2), v(3.9, -2.4, hh + 13.6)),
        elbow_pole: Sides(v(-0.6, 0.5, -0.7), v(0.8, 0.5, -0.4)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(0.25, 0.4, hh + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p, g)
}

/// Ram horn centreline (head frame): rooted at the top of the brow, sweeping up and back over the skull,
/// curling down behind the ear and forward again to a point beside the temple, the coil widening outward
/// as it turns. Returns (points, radii, plane normal).
pub fn horn_spine(cfg: &Cfg, pp: impl Fn(V3) -> V3, sx: f64, hs: f64) -> (Vec<V3>, Vec<f64>) {
    let (mut pts, mut rr) = (vec![pp(v(sx * 0.75, -0.8, 1.2))], vec![0.62 * hs]);
    let n = 44;
    for i in 0..n {
        let u = i as f64 / (n as f64 - 1.0);
        let a = (150.0 - 330.0 * u).to_radians();
        let r = 1.6 * (1.0 - 0.48 * u);
        let x =
            sx * (1.0 + 1.25 * (u / 0.42).min(1.0).powf(0.8) + 0.3 * (u - 0.42).max(0.0) + 2.2 * (u - 0.85).max(0.0).powf(1.5));
        pts.push(pp(v(x, 0.5 + r * a.cos(), 1.0 + r * a.sin())));
        rr.push(cfg.r_feature((0.7 - 0.46 * u.powf(0.8)) * hs).max(cfg.pick(0.38, 0.62))); // blunt tip, printable
    }
    (pts, rr)
}

/// Horn body as one distance function: an elliptic section (broad across the coil's side face, flatter
/// in the plane of the coil) swept along pts, with shallow growth grooves ringing it at a steady pitch
/// that fade out toward the smooth tip.
pub fn horn_field(cfg: &Cfg, pts: &[V3], rr: &[f64], side: V3, seed: u64, ridges: bool) -> impl Prim + 'static {
    let side = side.unit();
    let cum = arclen(pts);
    let total = cum[cum.len() - 1];
    // start, length, axes (along, across the coil, in its plane), length up to here, radii
    let seg = move |i: usize, w: &[V3], r: &[f64]| {
        let t = (w[1] - w[0]).unit();
        let b = (side - t * t.dot(side)).unit();
        (w[0], (w[1] - w[0]).len(), t, b, t.cross(b), r[0], r[1], i)
    };
    let segs: Vec<_> = pts.windows(2).zip(rr.windows(2)).enumerate().map(|(i, (w, r))| seg(i, w, r)).collect();
    let (pitch, amp) = (0.3, if ridges && !cfg.fdm { 0.035 } else { 0.0 });
    let jit = Rng::new(seed).uniforms(-0.25, 0.25, 64);
    let (lo, hi) = pts.iter().fold((pts[0], pts[0]), |b, &p| (b.0.min(p), b.1.max(p)));
    let e = V3::splat(rr.iter().copied().fold(0.0, f64::max) * 1.3 + 0.3);
    let body = move |p: V3| {
        let (mut best, mut arc) = (1000.0, 0.0);
        for &(a, l, t, b, n, r0, r1, i) in &segs {
            let tt = ((p - a).dot(t) / l).clamp(0.0, 1.0);
            let q = p - a - t * (l * tt);
            let r = r0 + tt * (r1 - r0);
            let (wide, flat) = (r * 1.12, r * 0.84); // across, in-plane
            let d = (v(q.dot(b) / wide, q.dot(n) / flat, q.dot(t) / flat).len() - 1.0) * flat;
            if d < best {
                (best, arc) = (d, cum[i] + tt * l);
            }
        }
        if amp > 0.0 {
            let u = arc / total;
            let fr = modulo(arc / pitch + 0.25 * jit[(arc / pitch) as usize % 64], 1.0) - 0.5;
            let fade = ((0.88 - u) / 0.2).clamp(0.0, 1.0) * ((u - 0.03) / 0.06).clamp(0.0, 1.0);
            best += amp * fade * (-(fr / 0.16_f64).powi(2)).exp();
        }
        best
    };
    Func(body, lo - e, hi + e)
}

/// Closed book centred at c: covers face fwd, spine along -side; the sigil is on the -fwd cover, drawn in
/// the axes `sr` (right) and `su` (up).
pub fn tome(cfg: &Cfg, f: &mut Field, c: V3, fwd: V3, up: V3, _seed: u64, (sr, su): (V3, V3)) {
    let (fwd, up) = (fwd.unit(), up.unit());
    let sd = up.cross(fwd); // toward the fore-edge
    let mm = M3([sd, fwd, up]); // local x: width, y: thickness, z: height
    let (ww, tt, hh) = (1.75, 0.75, 2.25); // half sizes
    let bt = cfg.pick(0.5, 0.6);
    for sg in [-1.0, 1.0] {
        // boards
        f.add(Cuboid(c + fwd * sg * (tt - bt / 2.0), v(ww, bt / 2.0, hh), 0.12, mm), 0.03);
    }
    f.add(Cuboid(c + sd * -0.12, v(ww - 0.12, tt - bt + 0.02, hh - 0.15), 0.06, mm), 0.02); // page block
    f.add(Cone(c - sd * ww - up * hh, c - sd * ww + up * hh, tt + 0.05, tt + 0.05), 0.08); // rounded spine
    for zz in [-1.2, 0.0, 1.2] {
        // raised bands on the spine
        let q = c - sd * (ww + 0.05) + up * zz;
        f.add(Cuboid(q, v(0.18, tt + 0.1, 0.15), 0.08, mm), 0.03);
    }
    if !cfg.fdm {
        // lined page edges on the fore-edge, top and bottom
        for j in 0..3 {
            let yy = -tt + bt + 0.25 + j as f64 * (2.0 * (tt - bt) - 0.5) / 2.0;
            f.sub(
                Cone(
                    c + sd * (ww - 0.12) + fwd * yy - up * (hh - 0.3),
                    c + sd * (ww - 0.12) + fwd * yy + up * (hh - 0.3),
                    0.05,
                    0.05,
                ),
                0.02,
            );
            for zs in [-1.0, 1.0] {
                f.sub(
                    Cone(
                        c + up * zs * (hh - 0.15) + fwd * yy - sd * (ww - 0.4),
                        c + up * zs * (hh - 0.15) + fwd * yy + sd * (ww - 0.3),
                        0.05,
                        0.05,
                    ),
                    0.02,
                );
            }
        }
    }
    // strap clasp across the fore-edge, buckle on the front cover
    let sw = cfg.fdm_min(0.75, 1.0);
    let st = cfg.fdm_min(0.4, 0.6);
    f.add(Cuboid(c + sd * (ww + 0.05), v(st / 2.0 + 0.05, tt + st / 2.0, sw / 2.0), 0.08, mm), 0.03);
    f.add(Cuboid(c + fwd * (tt + st / 2.0) + sd * (ww - 0.55), v(0.6, st / 2.0, sw / 2.0), 0.08, mm), 0.03);
    f.add(Cuboid(c - fwd * (tt + st / 2.0) + sd * (ww - 0.55), v(0.6, st / 2.0, sw / 2.0), 0.08, mm), 0.03);
    let bc = c - fwd * (tt + st + 0.05) + sd * (ww - 1.05);
    f.add(Ring(bc, fwd.unit(), 0.38, cfg.r_feature(0.12)), 0.02);
    f.add(Sphere(bc, cfg.r_feature(0.15)), 0.02);
    // sigil on the front cover (-fwd): ring, horned crescent, three-pointed star
    let ss = 0.78; // hung from the spine the cover is landscape: a smaller sigil above the buckle
    let sc = c - fwd * tt + sr * -0.2 + su * 0.6;
    let rs = cfg.r_feature(0.11);
    f.add(Ring(sc - fwd * 0.04, fwd.unit(), 1.05 * ss, rs), 0.02);
    let cres = linspace(200.0, 340.0, 9)
        .map(f64::to_radians)
        .collect::<Vec<_>>()
        .into_iter()
        .map(|a| sc + (sr * 0.8 * a.cos() + su * (0.8 * a.sin() + 0.05)) * ss - fwd * 0.08)
        .collect::<Vec<_>>();
    biped::tube_even(f, &cres, rs, 0.02, false);
    for a in [90.0, 210.0, 330.0].map(f64::to_radians) {
        let e = sc + (sr * a.cos() + su * a.sin()) * 0.62 * ss - fwd * 0.08;
        f.add(Cone(sc - fwd * 0.08, e, rs * 1.2, rs * 0.8), 0.02);
    }
}

/// Tiefling features over the naturalistic head: sharp brows sweeping up at the outer ends, high, hard
/// cheekbones over hollow cheeks, a narrow pointed chin, a faint smirk; long ears swept back and out under
/// the horn coils. Returns (face ops, ear ops).
pub fn face_ops(cfg: &Cfg, jt: &Joints, pp: impl Fn(V3) -> V3) -> (Vec<Op>, Vec<Op>) {
    let (hs, rh) = (jt.hs, jt.rh);
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r * hs, rh);
    // narrow pointed chin straight, narrow bridge
    let mut ops = vec![
        add(Sphere(pp(v(0.0, -1.97, -2.1)), 0.34 * hs), 0.3),
        add(Cone(pp(v(0.0, -2.2, 0.25)), pp(v(0.0, -2.5, -0.55)), 0.17 * hs, 0.21 * hs), 0.1),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(ee(v(sx * 1.05, -1.6, -0.32), v(0.52, 0.42, 0.27)), 0.2)); // high, hard cheekbones
        ops.push(sub(ee(v(sx * 1.02, -2.0, -1.02), v(0.32, 0.18, 0.34)), 0.25)); // hollow under them
        if !cfg.fdm {
            // brows: low at the nose, sweeping up to a sharp outer point
            let br = linspace(0.2, 1.2, 6)
                .map(|x| pp(v(sx * x, -2.17 + 0.13 * x * x, 0.4 + 0.32 * (x - 0.2).powf(1.4))))
                .collect::<Vec<_>>();
            for (a, b) in br.windows(2).map(|w| (w[0], w[1])) {
                ops.push(add(Cone(a, b, 0.075 * hs, 0.065 * hs), 0.03));
            }
        }
    }
    if !cfg.fdm {
        // smirk: the left mouth corner drawn up and in
        ops.push(sub(Cone(pp(v(0.38, -2.3, -1.46)), pp(v(0.62, -2.2, -1.34)), 0.06 * hs, 0.06 * hs), 0.03));
        ops.push(add(ee(v(0.62, -2.08, -1.32), v(0.16, 0.12, 0.12)), 0.06));
    }
    let mut ears = Vec::new();
    for sx in [-1.0, 1.0] {
        let base = pp(v(sx * 1.75, 0.35, -0.75));
        let tip = pp(v(sx * 2.8, 1.45, -0.8));
        let mid = base + (tip - base) * 0.45 + rh * v(sx * 0.12, 0.0, 0.05) * hs;
        let nrm = (rh * v(sx * 1.0, -0.35, 0.25)).unit();
        let mm = basis(nrm, tip - base);

        // flat leaf blade
        ears.push(add(Ellipsoid(base + (tip - base) * 0.42, v(0.62 * hs, 1.1 * hs, cfg.pick(0.32, 0.5)), mm), 0.12));
        ears.push(add(Cone(base, mid, 0.34 * hs, 0.26 * hs), 0.1));
        ears.push(add(Cone(mid, tip, 0.26 * hs, cfg.r_feature(0.13)), 0.12));
        if !cfg.fdm {
            ears.push(sub(Ellipsoid(base + (mid - base) * 0.6 + nrm * 0.32, v(0.24, 0.42, 0.09) * hs, mm), 0.08)); // inner fold
        }
    }
    (ops, ears)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 26;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.11, 0.118));
    let (p, g) = pose(hh);
    let jt = p.solve();
    let s = jt.s;
    let (hs, rhh, rc, rp) = (jt.hs, jt.rh, jt.rc, jt.rp);
    let pel = jt.pelvis;
    let pc = |q: V3| jt.chest + rc * (q * s);
    let up_c = rc * v(0.0, 0.0, 1.0);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    // torso without the ball deltoids: the muscled arms' deltoid heads and the coat's shoulder seams shape it
    let mut ops = pose::torso(&jt, 0.0, 0.96);
    ops.retain(|o| {
        let (lo, hi) = o.prim.bbox();
        [-1.0, 1.0].into_iter().all(|sx| ((lo + hi) / 2.0 - jt.sh[sx]).len() > 1e-6)
    });
    ops.extend(bandit::torso_extra_ops(&jt));
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(bandit::arm_ops(&jt, sx, 1.12, false));
        ops.extend(bandit::leg_ops(&jt, sx, 1.04));
        let (b, dd) = bandit::boot_ops(cfg, &jt, sx, g, 0.62, true, 0.16);
        ops.extend(b);
        det.extend(dd);
    }
    let (hb, hd) = bandit::head_ops(cfg, &jt, false, false, 0.84, 0.0, false);
    let pp = |q: V3| jt.on_head(q);
    let (face, ears) = face_ops(cfg, &jt, pp);
    // slicked-back hair: a cap a hair's thickness over the skull, its hairline cut back from the brow and the
    // temples, combed back over the crown into the curtain at the nape (no strand clumps dripping over the face)
    // down the nape
    let cap = Union(
        vec![
            Box::new(Ellipsoid(pp(v(0.0, 0.42, 0.42)), v(1.97, 2.32, 2.02) * hs, rhh)),
            Box::new(Ellipsoid(pp(v(0.0, 1.05, -1.2)), v(1.9, 1.35, 2.0) * hs, rhh)),
        ],
        0.5 * hs,
    );
    // face, jaw
    let brow_cut = Union(
        vec![
            Box::new(Ellipsoid(pp(v(0.0, -2.25, -0.55)), v(1.8, 1.55, 2.05) * hs, rhh)),
            Box::new(Ellipsoid(pp(v(0.0, -0.6, -2.0)), v(2.6, 1.6, 1.25) * hs, rhh)),
        ],
        0.4 * hs,
    );
    let hair = vec![add(Diff(cap, brow_cut, 0.25 * hs), 0.15)];
    // coattails and short cloak
    let waist = pel + rp * (v(0.0, 0.0, 1.4) * s);
    let tails = Skirt {
        flare: 0.16,
        open: (0.35, 1.25),
        folds: (0.16, 11.0),
        hem_amp: 0.25,
        vent: 0.32,
        yaw: 6.0,
        ..Skirt::new(v(pel[0], pel[1] + 0.1, 0.0), 3.15 * s, 2.55 * s, waist[2] + 0.2, jt.knee[1.0][2] - 2.6, cfg.pick(0.8, 1.15))
    };
    let z_sh = jt.chest[2] + 2.6 * s;
    let cape = Skirt {
        flare: 0.28,
        open: (1.3, 1.55),
        folds: (0.25, 13.0),
        hem_amp: 0.3,
        vent: 0.0,
        yaw: -8.0,
        ..Skirt::new(v(jt.chest[0], jt.chest[1] + 0.6, 0.0), 4.1 * s, 2.8 * s, z_sh - 0.8, waist[2] + 1.3, cfg.pick(1.0, 1.35))
    };
    // hands
    let (rh, lh) = (jt.hand[-1.0], jt.hand[1.0]);
    let rax = (rh - jt.wrist[-1.0]).unit();
    let rpalm = (v(0.0, 0.0, 1.0) - rax * rax[2]).unit();
    let hand_r = pose::open_hand(cfg, rh, rax, rpalm, s, 1.2);
    let r_o = 1.4;
    let orb_c = rh + rpalm * (r_o + 0.8) + rax * 0.4;
    // tome hung from its spine in the left hand, the sigil cover turned forward and out
    let bfwd = v(-0.55, 0.83, 0.0).unit(); // into the book; the sigil cover faces -bfwd
    let bup = v(-bfwd[1], bfwd[0], 0.0) * -1.0; // along the spine (horizontal); the fore-edge hangs down
    let (w_t, t_t) = (1.75, 0.75);
    let spine_c = lh + v(0.0, 0.0, -0.35);
    let bc = spine_c + v(0.0, 0.0, -w_t); // sd = down
    let hand_l = human::grip_ops(cfg, spine_c, bup, (-bfwd + v(0.0, 0.0, 0.9)).unit(), t_t + 0.08, s * 1.0, 1.0, 245.0, true);

    let (mut lo, mut hi) = {
        let (lo, hi) =
            bounds([&ops, &det, &hb, &hd, &hair].map(|q| ops_bounds(q)).into_iter().chain([tails.bbox(), cape.bbox()]));
        {
            let (lo, hi) = (lo - V3::splat(1.6), hi + V3::splat(1.6));
            (lo.min(v(-r_top, -r_top, f64::MAX)), hi.max(v(r_top, r_top, f64::MIN)))
        }
    };
    lo[2] = lo[2].max(hh - 1.0);
    hi[2] = hi[2].max(jt.crown[2] + 3.5);
    let mut f = Field::new(lo, hi, h);
    f.apply_each(&ops);
    f.apply_each(&det);
    // coat shoulder seams: a soft, squared shoulder line instead of a ball joint
    for sx in [-1.0, 1.0] {
        let sh = jt.sh[sx];
        let out = (rc * v(sx * 1.0, 0.0, 0.3)).unit();
        f.add(Ellipsoid(sh + up_c * 0.35 * s - out * 0.25 * s, v(1.25, 1.2, 0.75) * s, basis(up_c, fwd_c)), 0.7);
        if !cfg.fdm {
            let mut seam = Vec::new();
            for a in linspace(-1.4, 1.4, 9) {
                let d = (out * a.cos() + up_c * 0.6 + fwd_c * a.sin() * 1.2).unit();
                if let Some(q) = f.surface_point(sh, d, 4.0) {
                    seam.push(q);
                }
            }
            outfit::groove_line(&mut f, &seam, 0.07, 0.03, 0.02, 1.0);
        }
    }
    f.add(tails, 0.3);
    // fitted coat: piped front edges, placket with a double row of buttons, turned cuffs
    let (mut pts_l, mut pts_r, mut plk) = (Vec::new(), Vec::new(), Vec::new());
    for z in linspace(waist[2] - 0.3, jt.neck[2] - 0.6, 10) {
        for (xo, lst) in [(0.75, &mut pts_l), (-0.75, &mut pts_r), (0.0, &mut plk)] {
            let o = v(jt.chest[0] + xo, jt.chest[1] + 0.3, z);
            if let Some(q) = f.surface_point(o, fwd_c, 6.0) {
                lst.push(q);
            }
        }
    }
    if plk.len() > 3 {
        for (aa, bb) in plk.windows(2).map(|w| (w[0], w[1])) {
            let mm = basis(bb - aa, f.normal(bb));
            f.add(
                Cuboid(aa + (bb - aa) * 0.5, v(0.85, cfg.fdm_min(0.25, 0.5) / 2.0 + 0.3, (bb - aa).len() / 2.0 + 0.1), 0.1, mm),
                0.08,
            );
        }
    }
    for lst in [pts_l, pts_r] {
        if lst.len() > 2 {
            let pts = lst.iter().copied().map(|q| q + f.normal(q) * 0.1).collect::<Vec<_>>();
            biped::tube_even(&mut f, &pts, cfg.r_feature(0.22), 0.08, false);
        }
    }
    for i in (1..9).step_by(2) {
        // buttons, two rows
        for xo in [-0.55, 0.55] {
            if i < plk.len() {
                let o = plk[i] + rc * v(xo, 0.0, 0.0);
                if let Some(q) = f.surface_point(o - fwd_c * 1.5, fwd_c, 4.0) {
                    f.add(Sphere(q, cfg.r_feature(0.24)), 0.03);
                }
            }
        }
    }
    for sx in [-1.0, 1.0] {
        let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
        let ax = (wr - el).unit();
        f.add(Cone(wr - ax * 1.1, wr - ax * 0.1, 0.82 * s, 0.9 * s), 0.06);
        f.add(Ring(wr - ax * 0.1, ax.unit(), 0.84 * s, cfg.r_feature(0.2)), 0.04);
        if !cfg.fdm {
            pose::sleeve_folds(&mut f, el, jt.sh[sx], 0.95 * s, 2, s, wr - el);
        }
    }
    // belt under the coat at the waist
    let belt = pose::surface_ring(&f, waist, rp * v(0.0, 0.0, 1.0), rp * v(0.0, -1.0, 0.0), 40, 0.05, 12.0, None);
    pose::add_strap(&mut f, &belt, waist, 0.75, cfg.fdm_min(0.35, 1.0), true, 0.1, 2.5);
    // tail: from the lower back out through the vent, round to the right, spade tip on the base;
    // thick at the root and tapering, with a soft S
    let t0 = pel + rp * (v(0.0, 1.9, -0.2) * s);
    let tail_pts = vec![
        t0,
        t0 + v(0.1, 1.4, -1.6),
        t0 + v(-0.6, 2.7, -4.2),
        t0 + v(-2.5, 3.1, -6.9),
        v(-5.2, 4.2, hh + 2.0),
        v(-7.0, 2.6, hh + 0.75),
    ];
    let tr = vec![cfg.r_haft(0.78), cfg.r_haft(0.66), cfg.r_haft(0.56), cfg.r_haft(0.5), cfg.r_haft(0.46), cfg.r_haft(0.42)];
    biped::tube(&mut f, &tail_pts, &tr, 0.12, false);
    let td = v(
        tail_pts[tail_pts.len() - 1][0] - tail_pts[tail_pts.len() - 2][0],
        tail_pts[tail_pts.len() - 1][1] - tail_pts[tail_pts.len() - 2][1],
        0.0,
    )
    .unit();
    let sp_c = tail_pts[tail_pts.len() - 1] + td * 1.0 + v(0.0, 0.0, -0.1);
    let sdv = v(0.0, 0.0, 1.0).cross(td);
    let spade = vec![[-0.3, 0.0], [0.35, 0.8], [0.9, 1.0], [1.55, 0.55], [2.15, 0.0], [1.55, -0.55], [0.9, -1.0], [0.35, -0.8]];
    f.add(Plate::new(sp_c, td, sdv, &spade, cfg.pick(0.7, 1.1), None, 0.0, None, 0.15), 0.1);
    if !cfg.fdm {
        f.sub(Cone(sp_c + td * 0.1 + v(0.0, 0.0, 0.38), sp_c + td * 1.8 + v(0.0, 0.0, 0.38), 0.07, 0.07), 0.02); // midrib
    }
    // short cloak: hung from the shoulders, a yoke sloping up to the collar (no flat rim round the neck)
    f.add(&cape, 0.3);
    let nk = jt.neck;
    let yc = v(cape.c[0], cape.c[1], z_sh - 0.8);
    let yoke = Union(
        vec![
            Box::new(Ellipsoid(yc, v(4.1 * s + 0.75, 2.8 * s + 0.75, 1.8 * s), basis(v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)))),
            Box::new(Ellipsoid(nk - up_c * 0.95 * s - fwd_c * 0.2 * s, v(3.2, 2.6, 2.1) * s, rc)),
        ],
        1.2 * s,
    );
    f.add(
        Inter(
            Inter(yoke, Plane(nk + fwd_c * 0.4 * s, fwd_c.unit()), 0.4),
            Plane(v(0.0, 0.0, z_sh - 1.1), v(0.0, 0.0, -1.0).unit()),
            0.3,
        ),
        1.0,
    );
    for sx in [-1.0, 1.0] {
        // clasps where the cloak is pinned at the front of each shoulder
        let o = jt.sh[sx] + up_c * 0.6 * s - rc * v(sx * 0.9, 0.0, 0.0) * s;
        if let Some(q) = f.surface_point(o, fwd_c + up_c * 0.5, 5.0) {
            let nq = f.normal(q);
            f.add(Ring(q + nq * 0.15, nq.unit(), 0.48, cfg.r_feature(0.17)), 0.04);
            f.add(Sphere(q + nq * 0.28, 0.3), 0.04);
        }
    }
    if !cfg.fdm {
        // folds fanning down the back from the yoke
        for a in [-1.3_f64, -0.95, -0.62, 0.62, 0.95, 1.3] {
            // none down the middle, under the hair
            let d = (-fwd_c * a.cos() + rc * v(1.0, 0.0, 0.0) * a.sin()).unit();
            let pts =
                (0..4).map(|j| f.surface_point(nk - up_c * (1.4 + 0.9 * j as f64) * s, d - up_c * 0.15, 8.0)).collect::<Vec<_>>();
            let pts = pts.into_iter().flatten().collect::<Vec<_>>();
            if pts.len() > 2 {
                biped::tube(&mut f, &pts, &vec![0.1, 0.18, 0.22, 0.22][..pts.len()], 0.15, true);
            }
        }
    }
    garb::cloth_noise(&mut f, seed, 0.04, 1.3, &[(jt.head, 3.2 * hs), (rh, 2.2), (lh, 2.4), (orb_c, 2.5)]);
    // standing collar, open at the throat, a rolled edge
    let cb = nk + v(0.0, 0.3, 0.0) - up_c * 0.95;
    let col_t = cfg.fdm_min(0.6, 1.0);
    let (collar, fw_c, sd_c) = garb::collar_shell(cb, up_c, (rhh * v(0.0, -1.0, 0.0)).unit(), 2.2, 2.25, 2.75, col_t, 40.0);
    f.add(collar, 0.2);
    let top_c = cb + up_c * 2.2;
    biped::tube_even(
        &mut f,
        &linspace(42.0, 318.0, 17)
            .map(f64::to_radians)
            .collect::<Vec<_>>()
            .into_iter()
            .map(|a| top_c + (fw_c * a.cos() + sd_c * a.sin()) * 2.75)
            .collect::<Vec<_>>(),
        cfg.r_feature(0.26),
        0.1,
        false,
    );
    // head, face, hair
    f.apply_each(&hb);
    f.apply_each(&hd);
    f.apply_each(&face);
    f.apply_each(&hair);
    // the gap between the collar and the nape is filled with hair (no pocket roofed over by the curtain)
    f.add(Ellipsoid(pc(v(0.0, 2.05, 3.85)), v(1.9, 1.5, 1.7) * s, rc), 0.6);
    if !cfg.fdm {
        // strands combed back from the hairline over the crown and down to the nape
        let ch = pp(v(0.0, 0.3, 0.1));
        for a in linspace(-1.25, 1.25, 15) {
            let mut pts = Vec::new();
            for t in linspace(0.55, 2.75, 12) {
                let d = rhh * v(a.sin() * 1.25, -t.cos(), t.sin()).unit();
                if let Some(q) = f.surface_point(ch, d, 5.0) {
                    pts.push(q);
                }
            }
            outfit::groove_line(&mut f, &pts, 0.075, 0.04, 0.035, 1.0);
        }
    }
    // back: one curtain of hair from the nape over the collar and the cloak to between the shoulder blades,
    // parted at the bottom into five locks ending in points at different heights
    let lt = cfg.pick(0.6, 0.85);
    let c00 = jt.chest;
    let nl = 5;
    let hw = 1.95;
    let zend = vec![1.1, 0.4, -0.1, 0.5, 1.2];
    let cxs = linspace(-hw, hw, nl + 1).collect::<Vec<_>>();
    let cxs = cxs.windows(2).map(|w| (w[0] + w[1]) / 2.0).collect::<Vec<_>>();
    let lw = hw / nl as f64;
    let curtain = |p: V3| {
        let V3([lx, ly, lz]) = rc.inv(p - c00) / s;
        let wid = interp(lz, &[-6.0, 1.5, 3.0, 4.2, 5.3, 6.4, 7.4], &[hw, hw, 2.0, 1.85, 1.85, 1.7, 1.2]);
        let j = ((lx + hw) / (2.0 * lw)).floor().clamp(0.0, nl as f64 - 1.0) as usize;
        let fr = (lx - cxs[j]) / lw;
        let hem = zend[j] + cfg.pick(1.0, 0.35) * fr * fr; // FDM: blunt lock ends
        let yreq = interp(lz, &[1.0, 3.0], &[2.4, 1.4]); // behind the cloak and the collar
        let d = (lx.abs() - wid).max(hem - lz).max(lz - 7.4).max(yreq - ly);
        d * s
    };
    let corners = [-3.0, 3.0].map(|x| [-1.0, 5.0].map(|y| [-1.0, 8.0].map(|z| pc(v(x, y, z))))).concat().concat();
    let (blo, bhi) = bounds(corners.iter().map(|&q| (q, q)));
    let feather = |p: V3| {
        let lz = (p - c00).dot(up_c) / s;
        // thins into the cap over the crown
        ((7.3 - lz) / 1.6).clamp(0.0, 1.0) * (-curtain(p) / 0.7).clamp(0.5, 1.0)
    };
    outfit::feathered_panel(&mut f, |p: V3| lt * feather(p), curtain, blo, bhi, 0.18);
    if !cfg.fdm {
        // strand grooves converging on each lock tip, the partings deeper
        for j in 0..nl {
            for o in [-1.0, 0.0] {
                if (o < -0.9_f64 && j == 0) || (o > -0.9 && j % 2 == 1) {
                    continue;
                }
                let mut pts = Vec::new();
                for lz in linspace(if o < -0.9 { 6.6 } else { 4.6 }, zend[j] + 0.6, 14) {
                    let taper = ((lz - zend[j]) / 2.6).clamp(0.15, 1.0);
                    let x = cxs[j] + o * lw * (if o > -0.9 { taper } else { 1.0 }) + 0.1 * (lz * 1.1 + j as f64 * 1.7).sin();
                    if let Some(q) = f.surface_point(pc(v(x, 0.0, lz)), rc * v(0.0, 1.0, 0.0), 6.0) {
                        pts.push(q);
                    }
                }
                outfit::groove_line(
                    &mut f,
                    &pts,
                    if o > -0.9 { 0.08 } else { 0.095 },
                    0.07,
                    if o > -0.9 { 0.025 } else { 0.035 },
                    1.3,
                );
            }
        }
    }
    f.apply_each(&ears);
    // ram horns: elliptic section, growth grooves
    for sx in [-1.0, 1.0] {
        let (hp, hr) = horn_spine(cfg, pp, sx, hs);
        f.add(horn_field(cfg, &hp, &hr, rhh * v(sx * 1.0, 0.0, 0.0), (seed as f64 + sx) as u64, true), 0.12);
    }
    // right hand, orb and tendrils
    f.apply_each(&hand_r);
    f.add(Sphere(orb_c, r_o), 0.0);
    if !cfg.fdm {
        // swirling grooves running from pole to pole
        for j in 0..4 {
            let mut pts = Vec::new();
            for t in linspace(0.04, 0.96, 20) {
                let lat = PI * (t - 0.5);
                let lon = 2.0 * PI * j as f64 / 4.0 + 2.4 * t;
                pts.push(orb_c + v(lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin()) * r_o);
            }
            outfit::groove_line(&mut f, &pts, 0.075, 0.03, 0.025, 1.0);
        }
    }
    let wr_r = jt.wrist[-1.0];
    let u = rax.cross(v(0.2, 0.3, 1.0)).unit();
    let vv = rax.cross(u);
    let (r_hi, r_lo) = (cfg.pick(0.46, 0.56), cfg.pick(0.34, 0.5));
    for j in 0..3 {
        // tendrils: streaming from the underside of the orb, spiralling round the hand to the wrist
        let a0 = 2.0 * PI * j as f64 / 3.0;
        let mut pts = vec![orb_c + v(a0.cos() * 0.7, a0.sin() * 0.7, -1.0).unit() * (r_o - 0.15)];
        for t in linspace(0.0, 1.0, 13) {
            let a = a0 + 2.0 * PI * 1.35 * t;
            let c0 = rh + rpalm * 0.75 + (wr_r - rax * 0.45 - (rh + rpalm * 0.75)) * t;
            let rr = 1.2 - 0.3 * t + 0.12 * (5.0 * t + j as f64).sin();
            pts.push(c0 + (u * a.cos() + vv * a.sin()) * rr);
        }
        let n = pts.len();
        biped::tube(
            &mut f,
            &pts,
            &(0..n).map(|i| r_hi + (r_lo - r_hi) * (i as f64 / (n as f64 - 1.0)).powf(0.7)).collect::<Vec<_>>(),
            0.1,
            false,
        );
        // fading wisp end
        f.add(Cone(pts[pts.len() - 1], pts[pts.len() - 1] - rax * 0.8 + u * 0.1, r_lo, cfg.r_feature(0.14)), 0.06);
    }
    // left hand and the pact tome
    tome(cfg, &mut f, bc, bfwd, bup, seed, (bup, v(0.0, 0.0, 1.0)));
    f.apply_each(&hand_l);
    f.floor(hh - 0.6);
    let m_body = f.to_solid()?;
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", jt.crown[2] - hh)])
}
