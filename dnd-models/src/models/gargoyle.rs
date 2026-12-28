//! Gargoyle, Medium, 25 mm base: a winged stone fiend crouched on a broken chunk of parapet, ready to pounce.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, V3, linspace, rot, v};
use crate::kits::common::grain;
use crate::kits::monster::imp::{Panel, bump, limb, perp, rot_axis, rtube};
use crate::kits::monster::num::arclen;
use crate::kits::parts;
use crate::kits::parts::{Slab, polyline};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Op, Prim, Sphere, Tube, add, cuts};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

fn rf(cfg: &Cfg, r: f64) -> f64 {
    cfg.r_feature(r)
}

/// Columns (x, y, z) of an orthonormal frame with z along z and y as close as possible to y_hint.
fn frame_part(z: V3, y_hint: V3) -> M3 {
    let z = z.unit();
    let y = perp(y_hint, z);
    M3([y.cross(z), y, z])
}

/// Unit vector from the middle of a-b toward the joint j: the outside of the bend at j.
fn bend_out(a: V3, j: V3, b: V3) -> V3 {
    (j - (a + b) * 0.5).unit()
}

/// Radius at a claw, horn or spine point: sharp on resin, the minimum feature in FDM mode.
fn tipr(cfg: &Cfg, resin: f64) -> f64 {
    cfg.pick(resin, 0.5)
}

/// Relief of the stone.
type Skin = Arc<dyn Fn(V3) -> f64 + Send + Sync>;

/// A part with the relief, of at most amp, on it.
fn stoned(p: impl Prim + 'static, skin: &Skin, amp: f64) -> impl Prim + 'static {
    let skin = skin.clone();
    Displace(p, move |q: V3| skin(q), amp)
}

fn union(prims: &[&dyn Prim], p: V3) -> f64 {
    prims.iter().map(|q| q.at(p)).fold(f64::MAX, f64::min)
}

fn slope(prims: &[&dyn Prim], p: V3) -> V3 {
    V3(M3::ID.0.map(|e| (union(prims, p + e * 0.001) - union(prims, p - e * 0.001)) / 0.002))
}

/// Point p moved along the field gradient onto the level set min(prims) = off.
fn onto(prims: &[&dyn Prim], p: V3, off: f64) -> V3 {
    (0..8).fold(p, |p, _| {
        let g = slope(prims, p);
        p - g * ((union(prims, p) - off) / g.dot(g).max(1e-9))
    })
}

fn grad(prims: &[&dyn Prim], p: V3) -> V3 {
    slope(prims, p).unit()
}

/// Tapering hooked claw from p along dd, curving about ax by `curl` degrees over its length.
fn claw(cfg: &Cfg, ops: &mut Vec<Op>, p: V3, dd: V3, ax: V3, r0: f64, length: f64, curl: f64, tip: f64) -> V3 {
    let (mut pts, mut d) = (vec![p], dd.unit());
    for i in 0..5 {
        d = rot_axis(d, ax, curl / 5.0 * (0.6 + 0.2 * i as f64)).unit();
        pts.push(pts[pts.len() - 1] + d * length / 5.0);
    }
    let tr = tipr(cfg, tip);
    let r0 = r0.max(cfg.pick(r0, 0.72)); // FDM: a broad enough root that the claw still tapers
    let rs = (0..6).map(|i| (r0 + (tr - r0) * (i as f64 / 5.0).powf(2.6)).max(tr)).collect::<Vec<_>>();
    ops.push(add(Tube::new(&pts, &rs, false), 0.04));
    pts[pts.len() - 1]
}

/// Finger or toe: waisted phalanges with knuckle swellings, curling about curl_ax by `curl` degrees per
/// joint, ending in a tapering hooked claw.
fn digit(
    cfg: &Cfg,
    ops: &mut Vec<Op>,
    base: V3,
    d: V3,
    curl_ax: V3,
    lens: &[f64],
    r: f64,
    curl: f64,
    nail: f64,
    claw_curl: f64,
    dorsal: Option<V3>,
) -> V3 {
    let (mut p, mut dd) = (base, d.unit());
    let ax = curl_ax.unit();
    let rmin = cfg.pick(0.29, 0.5);
    let mut rr = r;
    for (i, ll) in lens.iter().copied().enumerate() {
        let q = p + dd * ll;
        let dv = perp(dorsal.unwrap_or(ax.cross(dd)), dd);
        rr = r * (1.0 - 0.1 * i as f64);
        let prof = [[0.0, rr * 1.16, rr * 1.12, 0.02], [0.5, rr * 0.86, rr * 0.82, 0.0], [1.0, rr * 1.05, rr, 0.01]];
        ops.push(add(limb(p, q, dv, &prof, rmin), 0.07));
        p = q;
        dd = rot_axis(dd, ax, curl).unit();
    }
    claw(cfg, ops, p, dd, ax, (rr * 0.9).max(rmin + 0.02), nail, claw_curl, 0.13)
}

/// Clawed stone hand: a heavy palm with knuckle heads, n knuckled fingers and a thumb; palm facing
/// palm_n, fingers toward fwd.
fn hand(cfg: &Cfg, ops: &mut Vec<Op>, wrist: V3, fwd: V3, palm_n: V3, s: f64, spread: f64, curl: f64, n: usize) {
    let f = fwd.unit();
    let pn = perp(palm_n, f);
    let sd = pn.cross(f).unit();
    let mm = M3([sd, pn, f]);
    let pc = wrist + f * 0.7 * s;
    ops.push(add(Ellipsoid(pc, v(0.95, cfg.pick(0.5, 0.62), 0.85) * s, mm), 0.3));
    let rr = cfg.pick(0.36, 0.52) * s;
    let offs = linspace(-1.0, 1.0, n).collect::<Vec<_>>();
    for (i, a) in offs.iter().copied().enumerate() {
        let d = rot_axis(f, pn, a * spread);
        let knk = pc + f * 0.66 * s + sd * a * 0.6 * s;
        ops.push(add(Ellipsoid(knk - pn * 0.1 * s, v(0.32, 0.3, 0.3) * s, mm), 0.1)); // knuckle head
        let ln = (0.85 - 0.08 * a.abs() + 0.04 * ((i * 7 % 3) as f64 - 1.0)) * s;
        digit(cfg, ops, knk, d, -sd, &[ln, ln * 0.72], rr, curl, 0.85 * s, 55.0, Some(-pn));
    }
    let tb = pc - sd * 0.8 * s - f * 0.1 * s + pn * 0.15 * s;
    let td = (f * 0.55 - sd * 0.65 + pn * 0.45).unit();
    digit(cfg, ops, tb, td, -sd, &[0.55 * s, 0.42 * s], rr * 1.05, 18.0, 0.7 * s, 50.0, Some(perp(-pn - sd * 0.5, td)));
}

/// Digitigrade foot: a swept metatarsus from the hock to the ball, a ball pad, three knuckled
/// toes with hooked claws curling over the block edge and a dewclaw.
fn foot(cfg: &Cfg, ops: &mut Vec<Op>, hock: V3, ball: V3, fwd: V3, tt: f64, disp: &Skin, amp: f64, toe_curl: f64) {
    let f = v(fwd[0], fwd[1], 0.0).unit();
    let sd = v(-f[1], f[0], 0.0);
    let up = v(0.0, 0.0, 1.0);
    let ax = (ball - hock).unit();
    let top = perp(-f + up * 0.4, ax);
    ops.push(add(
        stoned(
            limb(
                hock,
                ball,
                top,
                &[[0.0, 0.7, 0.68, -0.05], [0.4, 0.62, 0.56, 0.0], [0.85, 0.8, 0.6, 0.0], [1.0, 0.86, 0.62, 0.0]],
                cfg.pick(0.28, 0.5),
            ),
            disp,
            amp,
        ),
        0.2,
    ));
    ops.push(add(Ellipsoid(ball + v(0.0, 0.0, 0.08), v(1.05, 1.1, 0.62), M3([sd, f, up])), 0.25));
    let rr = cfg.pick(0.46, 0.58);
    for a in [-1.0_f64, 0.0, 1.0] {
        let d = (rot_axis(f, up, a * 20.0) + v(0.0, 0.0, -0.05)).unit();
        let mut st = ball + d * 0.55 + sd * a * 0.1;
        st[2] = st[2].max(tt + rr * 0.95);
        let n0 = 0.9 - 0.1 * a.abs();
        digit(cfg, ops, st, d, up.cross(d), &[n0, n0 * 0.75], rr, toe_curl, 0.85, 60.0, Some(up));
    }
    let dc = ball + (hock - ball) * 0.3 - top * 0.3;
    digit(cfg, ops, dc, (-f * 0.6 + v(0.0, 0.0, -0.5)).unit(), sd, &[0.42], rf(cfg, 0.36), 0.0, 0.55, 50.0, None);
}

/// One stone bat wing (sx = +1 left, -1 right) from shoulder sh, half raised and swept back, built as
/// a hand. Returns (bone ops, membrane ops, digit curves).
fn wing(cfg: &Cfg, sx: f64, sh: V3, hip_anchor: V3, disp: &Skin, amp: f64) -> (Vec<Op>, Vec<Op>, [V3; 2]) {
    let z = |x: f64, y: f64, zz: f64| sh + v(sx * x, y, zz);
    let (el, wr) = (z(2.4, 2.6, 3.0), z(4.0, 3.2, 6.6));
    let tips = vec![z(3.2, 1.4, 11.6), z(6.0, 3.8, 10.2), z(6.6, 5.6, 5.8), z(5.2, 6.6, 0.8)];
    let bends = vec![v(sx * 0.2, 0.55, 0.2), v(sx * 0.3, 0.7, 0.1), v(sx * 0.2, 0.7, -0.15), v(sx * 0.0, 0.5, -0.4)];
    let t_mem = cfg.pick(0.85, 1.15);
    let hem = cfg.pick(0.5, 0.65);
    let hint = v(0.0, 1.0, 0.15);
    let mut bones = Vec::new();
    // humerus: a muscled upper arm wasting to the elbow
    let hum_front = ((el - sh).cross(v(0.0, 1.0, 0.0)) * sx + v(0.0, -0.3, 0.5)).unit();
    bones.push(add(
        stoned(
            limb(
                sh,
                el,
                hum_front,
                &[[0.0, 1.05, 1.0, 0.0], [0.3, 0.92, 0.95, 0.08], [0.75, 0.66, 0.68, 0.03], [1.0, 0.7, 0.66, -0.02]],
                cfg.pick(0.5, 0.6),
            ),
            disp,
            amp,
        ),
        0.4,
    ));
    // forearm: bowed toward the leading edge, swelling at the elbow, slimming to the wrist
    let lead = v(0.0, -1.0, 0.35).unit();
    let (fa, _) = rtube(
        &[el, (el + wr) / 2.0 + lead * 0.3, wr],
        |u: f64| cfg.pick(0.68, 0.74) * (1.0 - 0.2 * u) + 0.14 * bump(u, 0.0, 0.18),
        6,
    );
    bones.push(add(stoned(fa, disp, amp * 0.6), 0.15));
    let bo = bend_out(sh, el, wr);
    bones.push(add(Ellipsoid(el + bo * 0.3, v(0.5, 0.5, 0.58), frame_part((wr - sh).unit(), bo)), 0.12)); // olecranon
    bones.push(add(Ellipsoid(wr, v(0.78, 0.68, 0.7), frame_part((wr - el).unit(), v(0.0, -1.0, 0.3))), 0.12)); // wrist knob
    // thumb on the leading edge: metacarpal and phalanx, ending in a big hooked claw
    let th1 = wr + v(sx * 0.2, -0.75, 0.55);
    let th2 = th1 + v(sx * 0.05, -0.5, 0.1);
    let rt = cfg.pick(0.46, 0.55);
    bones.push(add(Tube::new(&[wr, th1, th2], &[rt * 1.2, rt * 1.08, rt], false), 0.08));
    let mut co = Vec::new();
    let tcl = v(0.0, -0.5, -0.85).unit();
    claw(cfg, &mut co, th2, (th2 - th1).unit(), (th2 - th1).unit().cross(tcl).unit(), rt * 0.95, 1.0, 85.0, 0.13);
    bones.extend(co);
    // digits 2-5: seamless tapering bones with knuckle swellings, a hooked talon at each end
    let mut digits = Vec::new();
    let r1 = cfg.pick(0.4, 0.56);
    for (i, (tp, bd)) in tips.iter().copied().zip(bends.iter().copied()).enumerate() {
        let k1 = wr + (tp - wr) * 0.42 + bd * 0.95;
        let k2 = wr + (tp - wr) * 0.74 + bd * 0.62;
        let rr0 = cfg.pick(0.66 - 0.04 * i as f64, 0.78 - 0.03 * i as f64);
        let rfun = |u: f64| {
            let base = rr0 + (r1 - rr0) * u;
            base * (1.0 + 0.17 * bump(u, 0.42, 0.045) + 0.13 * bump(u, 0.74, 0.04)
                - 0.05 * bump(u, 0.6, 0.08)
                - 0.05 * bump(u, 0.88, 0.05))
        };
        let (tb, qq) = rtube(&[wr, k1, k2, tp], rfun, 5);
        bones.push(add(tb, 0.06));
        let dend = (qq[qq.len() - 1] - qq[qq.len() - 3]).unit();
        let hook = perp(v(0.0, 1.0, -0.3), dend);
        let mut co = Vec::new();
        claw(cfg, &mut co, qq[qq.len() - 1], dend, dend.cross(hook).unit(), r1 * 0.95, 0.75, 60.0, 0.13);
        bones.extend(co);
        digits.push(polyline(&qq));
    }
    let mut mem = Vec::new();
    let pro = Panel::new(polyline(&[sh, wr]), polyline(&[sh, el + (wr - el) * 0.2, wr]), t_mem, 0.0, 0.3, hint, true);
    mem.extend(pro.ops_hem((6, 3), 0.0));
    let mut hand = Vec::new();
    for (i, (a, b)) in digits.windows(2).map(|w| (&w[0], &w[1])).enumerate() {
        let p = Panel::new(a, b, t_mem, 0.3 + 0.05 * i as f64, 0.95 + 0.1 * i as f64, hint, false);
        mem.extend(p.ops_hem((14, 7), hem));
        hand.push(p);
    }
    let flank = z(0.7, 1.4, -3.4);
    let arm = [vec![sh, el, wr], linspace(0.1, 1.0, 6).map(|u| digits[3](u)).collect::<Vec<_>>()].concat();
    let plag = Panel::new(polyline(&arm), polyline(&[sh, flank, hip_anchor]), t_mem, 0.24, 0.95, hint, false);
    mem.extend(plag.ops_hem((16, 7), hem));
    if !cfg.fdm {
        // tension ridges radiating from the wrist, on alternating faces
        for p in &hand {
            for (kk, vv) in [0.33, 0.66].into_iter().enumerate() {
                mem.push(p.ridge(|x| (0.08 + 0.62 * x, vv + 0.04 * x), if kk == 0 { 1.0 } else { -1.0 }, 0.13, 0.2));
            }
        }
        for vv in [0.3, 0.62] {
            mem.push(plag.ridge(|x| (0.25 + 0.5 * x, vv), 1.0, 0.13, 0.2));
        }
    }
    let across = [digits[1](0.45), digits[2](0.45)];
    (bones, mem, across)
}

/// Gargoyle head at hc looking along hf, scale s. Returns ops; mouth/eye/wrinkle cuts go to cut, eyes,
/// lips, horns and teeth (added after the cuts) to post.
fn head_ops(cfg: &Cfg, hc: V3, hf: V3, hu: V3, s: f64, cut: &mut Vec<Op>, post: &mut Vec<Op>, disp: &Skin, amp: f64) -> Vec<Op> {
    let hs = hf.cross(hu).unit();
    let hs = if hs[0] > 0.0 { hs } else { -hs };
    let pp = |q: V3| hc + (hs * q[0] + hf * q[1] + hu * q[2]) * s;
    let mm = M3([hs, hf, hu]);
    let ee = |q: V3, r: V3, rr: Option<M3>| Ellipsoid(pp(q), r * s, rr.map_or(mm, |rr| mm * rr));
    let mut ops = Vec::new();
    ops.push(add(stoned(ee(v(0.0, -0.3, 0.25), v(1.55, 1.5, 1.2), Some(M3::ID)), disp, amp), 0.0)); // broad low cranium
    ops.push(add(stoned(ee(v(0.0, 0.85, -0.3), v(1.15, 0.95, 0.9), Some(M3::ID)), disp, amp), 0.5 * s)); // muzzle
    ops.push(add(stoned(ee(v(0.0, 0.72, -1.12), v(1.08, 0.95, 0.5), Some(rot(12.0, 0.0, 0.0))), disp, amp), 0.3 * s)); // underslung jaw, dropped
    ops.push(add(stoned(ee(v(0.0, 1.22, -1.32), v(0.72, 0.42, 0.36), Some(M3::ID)), disp, amp), 0.22 * s)); // heavy chin
    for sx in [-1.0, 1.0] {
        // sharp cheekbones
        ops.push(add(ee(v(sx * 1.0, 0.85, -0.02), v(0.42, 0.45, 0.24), Some(rot(0.0, sx * -22.0, 0.0))), 0.18 * s));
        ops.push(add(ee(v(sx * 0.95, 0.2, -0.95), v(0.36, 0.55, 0.45), Some(M3::ID)), 0.4 * s)); // jaw muscles
        ops.push(add(ee(v(sx * 1.2, -0.05, 0.45), v(0.32, 0.55, 0.5), Some(M3::ID)), 0.35 * s)); // temples
        // heavy overhanging brow: a shelf jutting over the eyes, rising outward from a deep V over the nose
        ops.push(add(
            stoned(ee(v(sx * 0.62, 1.22, 0.58), v(0.72, 0.5, 0.26), Some(rot(0.0, sx * -24.0, sx * -14.0))), disp, amp),
            0.32 * s,
        ));
    }
    ops.push(add(ee(v(0.0, 1.36, 0.36), v(0.3, 0.32, 0.36), Some(M3::ID)), 0.25 * s)); // glabella
    // flat, broad, flared nose rising into the brow
    ops.push(add(Cone(pp(v(0.0, 1.48, 0.2)), pp(v(0.0, 1.84, -0.3)), 0.24 * s, 0.36 * s), 0.18 * s));
    for sx in [-1.0, 1.0] {
        ops.push(add(ee(v(sx * 0.34, 1.72, -0.34), v(0.26, 0.24, 0.2), Some(M3::ID)), 0.12 * s)); // nostril wings
        // nasolabial folds: from the nostril wing round the mouth corner
        ops.push(add(
            Tube::new(
                &[pp(v(sx * 0.42, 1.74, -0.38)), pp(v(sx * 0.75, 1.5, -0.55)), pp(v(sx * 0.98, 1.22, -0.85))],
                &[0.16 * s, 0.17 * s, 0.12 * s],
                false,
            ),
            0.12 * s,
        ));
    }
    // pointed ears swept out and back
    for sx in [-1.0, 1.0] {
        let b0 = pp(v(sx * 1.35, -0.25, 0.25));
        let tip = pp(v(sx * 2.9, -1.35, 1.05));
        let e = (tip - b0).unit();
        let nrm = perp(hf * 0.8 + hu * 0.2, e);
        let side = nrm.cross(e).unit();
        let me = M3([side, nrm, e]);
        let ll = (tip - b0).len();
        let t = cfg.pick(0.55, 0.7);
        ops.push(add(Ellipsoid(b0 + e * ll * 0.38, v(0.75 * s, t, ll * 0.45), me), 0.25));
        ops.push(add(Cone(b0 + e * ll * 0.6, tip, 0.5 * s, tipr(cfg, 0.15)), 0.2));
        cut.push(add(Ellipsoid(b0 + e * ll * 0.42 + nrm * (t * 0.5 + 0.3), v(0.42 * s, 0.3, ll * 0.27), me), 0.1));
    }
    // horns: sweep back from the brow, curl down behind the ears and hook forward; growth ridges
    for sx in [-1.0, 1.0] {
        let ctrl = [
            v(sx * 0.78, 0.25, 1.0),
            v(sx * 1.08, -0.45, 1.95),
            v(sx * 1.5, -1.45, 2.4),
            v(sx * 2.05, -2.35, 1.75),
            v(sx * 2.25, -2.4, 0.75),
            v(sx * 2.2, -1.75, 0.15),
        ]
        .into_iter()
        .map(|q| pp(q))
        .collect::<Vec<_>>();
        let rb = 0.62 * s;
        let tr = tipr(cfg, 0.12);
        let nr = cfg.pick(11.0, 6.0);
        let ra = cfg.pick(0.07, 0.06);
        let ph = 0.3 * sx;
        let hr = |u: f64| {
            let base = tr + (rb - tr) * (1.0 - u.powf(1.6)).powf(0.8);
            let w = nr * u + 0.12 * (9.0 * u + ph).sin() + 0.06 * (23.0 * u).sin();
            let ring = ra * (0.5 + 0.5 * (2.0 * PI * w).cos()).powi(2) * (1.0 - u / 0.82).max(0.0);
            if u < 0.97 { base * (1.0 + ring) } else { base }
        };
        let (tb, _) = rtube(&ctrl, hr, 16);
        post.push(add(tb, 0.14));
    }
    // mouth: a wide snarl opened under a lifted upper lip; deep eye sockets under the brow
    let mouth = linspace(-1.0, 1.0, 13)
        .map(|x| pp(v(x, 1.36 + 0.36 * (1.0 - (x / 1.0).powi(2)), -0.66 + 0.12 * (x / 1.0).powi(2))))
        .collect::<Vec<_>>();
    cut.push(add(
        Tube::new(
            &mouth,
            &linspace(-1.0, 1.0, 13).map(|x| (0.14 + 0.3 * (1.0 - x.abs()).powf(0.7)) * s).collect::<Vec<_>>(),
            false,
        ),
        0.06 * s,
    ));
    for sx in [-1.0, 1.0] {
        // deep-set sockets
        cut.push(add(Ellipsoid(pp(v(sx * 0.56, 1.34, 0.17)), v(0.34, 0.36, 0.22) * s, mm * rot(0.0, sx * -18.0, 0.0)), 0.08 * s));
        cut.push(add(Ellipsoid(pp(v(sx * 1.02, 1.05, -0.45)), v(0.24, 0.38, 0.22) * s, mm), 0.2 * s)); // hollow cheeks
    }
    if !cfg.fdm {
        for sx in [-1.0, 1.0] {
            cut.push(add(Sphere(pp(v(sx * 0.32, 1.98, -0.4)), 0.11 * s), 0.03)); // nostrils
            for (j, (z0, w0)) in [(0.02, 0.32), (-0.12, 0.38)].into_iter().enumerate() {
                // snarl wrinkles on the bridge
                let q0 = pp(v(sx * 0.06, 1.66 + 0.05 * j as f64, z0));
                let q1 = pp(v(sx * w0, 1.55 - 0.05 * j as f64, z0 + 0.1));
                cut.push(add(Cone(q0, q1, 0.06 * s, 0.045 * s), 0.02));
            }
        }
        cut.push(add(Cone(pp(v(0.0, 1.42, 0.78)), pp(v(0.0, 1.62, 0.36)), 0.06 * s, 0.05 * s), 0.02)); // frown furrow
    }
    // upper lip lifted in a snarl over the fangs
    let lip = linspace(-0.95, 0.95, 11)
        .map(|x| pp(v(x, 1.44 + 0.34 * (1.0 - x * x), -0.43 + 0.1 * x * x + 0.05 * (1.0 - x * x))))
        .collect::<Vec<_>>();
    post.push(add(Tube::new(&lip, &vec![cfg.pick(0.13, 0.17) * s; lip.len()], false), 0.08 * s));
    for sx in [-1.0, 1.0] {
        let ey = pp(v(sx * 0.56, 1.2, 0.1));
        // small sunken eyes
        post.push(add(Ellipsoid(ey, v(0.21, 0.15, 0.11) * s * cfg.pick(1.0, 1.25), mm * rot(0.0, sx * -18.0, 0.0)), 0.06));
        // long upper fangs hanging from the lifted lip, smaller teeth between, lower fangs rising
        let a = pp(v(sx * 0.58, 1.62, -0.44));
        post.push(add(Cone(a, a - hu * 0.72 * s + hf * 0.08 * s, rf(cfg, 0.18 * s), tipr(cfg, 0.06)), 0.03));
        if !cfg.fdm {
            for (x0, ll) in [(0.18, 0.22), (0.36, 0.26)] {
                let a = pp(v(sx * x0, 1.78 - 0.22 * x0, -0.5));
                post.push(add(Cone(a, a - hu * ll * s, 0.09 * s, 0.05), 0.02));
            }
        }
        let a = pp(v(sx * 0.34, 1.62, -0.98));
        post.push(add(Cone(a, a + hu * 0.38 * s + hf * 0.03 * s, rf(cfg, 0.15 * s), tipr(cfg, 0.06)), 0.02));
        // tusks jutting up out of the jaw at the mouth corners, curving out
        let tk = vec![pp(v(sx * 0.74, 1.4, -1.08)), pp(v(sx * 0.86, 1.56, -0.62)), pp(v(sx * 0.98, 1.58, -0.18))];
        post.push(add(Tube::new(&tk, &[0.25 * s, 0.18 * s, tipr(cfg, 0.08)], false), 0.03));
    }
    ops
}

/// Barbed spade at the end of the tail: a flat arrowhead plate with back-swept barbs lying in the plane
/// normal to nrm, and a central rib.
fn spade_ops(cfg: &Cfg, base: V3, d: V3, nrm: V3, s: f64) -> Vec<Op> {
    let a = d.unit();
    let b = nrm.cross(a).unit();
    let t = cfg.pick(0.7, 1.05);
    let out = vec![[2.1, 0.0], [1.35, 0.45], [0.75, 0.88], [0.25, 1.12], [-0.5, 1.05], [0.12, 0.58], [0.02, 0.3]];
    let pts = [out.clone(), out[1..].iter().copied().rev().map(|[x, y]| [x, -y]).collect::<Vec<_>>()].concat();
    let pp = pts.iter().map(|[x, y]| base + a * *x * s + b * *y * s).collect::<Vec<_>>();
    let cen = base + a * 0.75 * s;
    let mut ops = Vec::new();
    for (p, q) in pp.iter().copied().zip(pp.iter().copied().cycle().skip(1)) {
        ops.push(add(Slab([cen, p, q], t), 0.0));
    }
    let rib = vec![base - a * 0.4 * s, base + a * 0.9 * s, base + a * 1.95 * s];
    ops.push(add(Tube::new(&rib, &[cfg.pick(0.5, 0.62), cfg.pick(0.42, 0.58), tipr(cfg, 0.2)], false), 0.14));
    ops
}

/// Dressed stone block centred at c, chamfered top edges, optional vertical mortar joint at local x,
/// chipped corners (list of local corner points).
fn block(
    cfg: &Cfg,
    ops: &mut Vec<Op>,
    cut: &mut Vec<Op>,
    c: V3,
    half: V3,
    yaw: f64,
    chips: &[(V3, f64)],
    joint_x: Option<f64>,
) -> impl Fn(V3) -> V3 {
    let rr = rot(0.0, 0.0, yaw);
    let pp = move |q: V3| c + rr * q;
    let V3([ex, ey, ez]) = half;
    ops.push(add(Cuboid(c, v(ex, ey, ez), 0.45, rr), 0.0));
    if let Some(joint_x) = joint_x {
        let gw = cfg.pick(0.22, 0.4);
        cut.push(add(Cuboid(pp(v(joint_x, 0.0, 0.2)), v(gw, ey + 0.2, ez + 0.2), 0.05, rr), 0.08));
    }
    for (q, r) in chips.iter().copied() {
        cut.push(add(Sphere(pp(q), r), 0.2));
    }
    pp
}

fn rubble(ops: &mut Vec<Op>, c: V3, half: V3, rr: M3, disp: &Skin, amp: f64) {
    ops.push(add(stoned(Cuboid(c, half, 0.35, rr), disp, amp), 0.0));
}

/// Jagged crack: walk from start along direction with random kinks, projecting each point onto the
/// surface by a ray along `inward`.
fn surface_crack(f: &mut Field, start: V3, direction: V3, inward: V3, n: usize, step: f64, rng: &mut Rng, r: f64) {
    let inward = inward.unit();
    let direction = (direction - inward * direction.dot(inward)).unit();
    let side = inward.cross(direction).unit();
    let mut p = start;
    let mut path = Vec::new();
    for _ in 0..n {
        let o = p - inward * 4.0;
        let step = f.h * 0.5;
        let vals: Vec<f64> = (0..(8.0 / step).ceil() as usize).map(|i| f.sample(o + inward * (i as f64 * step))).collect();
        // first entry from outside
        if let Some(j) = vals.windows(2).position(|w| w[0] >= 0.0 && w[1] < 0.0) {
            path.push(o + inward * ((j as f64 + vals[j] / (vals[j] - vals[j + 1])) * step));
        }
        p = p + direction * step + side * rng.uniform(-0.45, 0.45) * step;
    }
    for (a, b) in path.windows(2).map(|w| (w[0], w[1])) {
        if (b - a).len() < step * 2.2 {
            f.sub(Cone(a, b, r, r * 0.85), 0.02);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 52;
    let mut rng = Rng::new(seed);
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.104);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 31.0), h);
    let n1 = Noise3::new(1.5, seed + 1); // broad facets
    let n2 = Arc::new(Noise3::new(1.8, seed + 2)); // tooling
    let n3 = Arc::new(Noise3::new(0.2, seed + 3)); // pits, fine grain
    let n4 = Noise3::new(1.3, seed + 4); // crease lines
    let n5 = Noise3::new(0.6, seed + 5); // hairline crack network
    let n6 = Noise3::new(2.6, seed + 6); // where the crack networks lie
    let n7 = Noise3::new(0.34, seed + 7); // lichen flecks
    let fine = !cfg.fdm;
    let grit = n3.clone();
    let stone: Skin = Arc::new(move |p: V3| {
        let a = n1.at(p) * 2.0;
        let fl = a.floor();
        let fr = a - fl;
        let x = ((fr - 0.4) / 0.2).clamp(0.0, 1.0);
        let vv = 0.05 * (fl + x * x * x * (x * (x * 6.0 - 15.0) + 10.0)); // flat planes joined by short, steep risers
        let mut vv = vv + 0.045 * (1.0 - n4.at(p).abs() / 0.1).max(0.0).powi(2);
        if fine {
            let gate = (n6.at(p) * 2.5 - 0.4).clamp(0.0, 1.0);
            vv = vv + 0.08 * gate * (1.0 - n5.at(p).abs() / 0.06).max(0.0).powi(2);
            let g = grit.at(p);
            vv = vv + 0.06 * ((g - 0.55) / 0.3).clamp(0.0, 1.0).powf(1.5);
            vv = vv - 0.03 * ((n7.at(p) - 0.55) / 0.25).clamp(0.0, 1.0);
        }
        vv
    });
    let amp = 0.2;
    let bumps = n2.clone();
    let tooled: Skin = Arc::new(move |p: V3| 0.06 * bumps.at(p) + (if fine { 0.03 * n3.at(p) } else { 0.0 }));
    // merlon block
    let (mut ops, mut cut) = (Vec::new(), Vec::new());
    let bc = v(0.0, 1.6, hh + 2.3);
    let bh = v(6.7, 4.4, 2.3);
    let chips = vec![(v(6.7, -4.4, 2.3), 1.5), (v(-6.7, 4.4, 2.3), 1.2), (v(6.7, 4.4, -1.4), 1.0), (v(-2.0, -4.4, 2.3), 0.7)];
    let pb = block(cfg, &mut ops, &mut cut, bc, bh, 7.0, &chips, Some(2.6));
    ops.iter_mut().for_each(|o| {
        let (skin, part) = (tooled.clone(), std::mem::replace(&mut o.prim, Box::new(Sphere(bc, 0.0))));
        o.prim = Box::new(Displace(part, move |q: V3| skin(q), 0.1));
    });
    f.apply_ops(&ops);
    f.apply_ops(&cuts(cut));
    let tt = bc[2] + bh[2]; // top of the block
    // rubble on the floor
    let mut ops = Vec::new();
    rubble(&mut ops, v(-7.2, -5.2, hh + 1.0), v(2.0, 1.5, 1.1), rot(6.0, -9.0, 28.0), &tooled, 0.1);
    rubble(&mut ops, v(-8.4, -1.6, hh + 0.6), v(1.2, 1.0, 0.7), rot(-12.0, 14.0, -20.0), &tooled, 0.1);
    rubble(&mut ops, v(7.6, -5.4, hh + 0.7), v(1.5, 1.1, 0.8), rot(10.0, 6.0, 62.0), &tooled, 0.1);
    for (c, rr) in [
        ([-4.8, -8.2], 0.55),
        ([-9.6, 2.2], 0.6),
        ([3.6, -9.2], 0.5),
        ([9.6, -1.4], 0.65),
        ([-2.8, 9.6], 0.5),
        ([8.2, 6.4], 0.45),
    ] {
        ops.push(add(
            Displace(
                Ellipsoid(v(c[0], c[1], hh + 0.15), v(rr * 1.25, rr, rr * 0.7), rot(0.0, 0.0, rng.uniform(0.0, 180.0))),
                grain([(0.05, &n2)]),
                0.05,
            ),
            0.15,
        ));
    }
    ops.extend(parts::small_skull(cfg, v(4.4, -8.0, hh + 1.05), -30.0, 10.0, -8.0, 0.7, false, None));
    f.apply_ops(&ops);
    // torso (hunched, leaning forward)
    let pelvis = v(0.0, 1.9, tt + 5.0);
    let belly = v(0.0, 0.5, tt + 7.5);
    let chest = v(0.0, -0.7, tt + 10.3);
    let neck = v(0.0, -2.0, tt + 12.7);
    let hc = v(0.0, -3.0, tt + 14.3);
    let lean = rot(-30.0, 0.0, 0.0);
    let pel_e = Ellipsoid(pelvis, v(2.3, 1.9, 1.7), rot(-20.0, 0.0, 0.0));
    let bel_e = Ellipsoid(belly, v(2.2, 1.9, 2.0), lean);
    let che_e = Ellipsoid(chest, v(2.9, 2.1, 2.3), lean);
    let neck_c = Cone(chest + v(0.0, -0.1, 1.6), neck, 1.45, 1.05);
    let body: [&dyn Prim; 4] = [&pel_e, &bel_e, &che_e, &neck_c];
    let mut ops = Vec::new();
    ops.push(add(stoned(pel_e, &stone, amp), 0.0));
    ops.push(add(stoned(bel_e, &stone, amp), 1.0));
    ops.push(add(stoned(che_e, &stone, amp), 1.0)); // barrel chest
    for sx in [-1.0, 1.0] {
        ops.push(add(stoned(Ellipsoid(chest + v(sx * 2.5, 0.15, 1.15), v(1.2, 1.15, 1.1), M3::ID), &stone, amp), 0.5)); // deltoids
        // trapezius
        ops.push(add(
            stoned(Ellipsoid(chest + v(sx * 1.15, 0.9, 1.9), v(1.25, 0.9, 0.85), rot(-35.0, 0.0, sx * 15.0)), &stone, amp),
            0.5,
        ));
        // shoulder blades
        ops.push(add(
            stoned(Ellipsoid(chest + v(sx * 1.3, 1.45, 0.4), v(1.15, 0.55, 1.25), rot(-30.0, 0.0, -sx * 10.0)), &stone, amp),
            0.4,
        ));
        // latissimus flare
        ops.push(add(
            stoned(Ellipsoid(chest + v(sx * 2.05, 0.75, -0.9), v(0.7, 1.0, 1.55), rot(-25.0, sx * 12.0, 0.0)), &stone, amp),
            0.6,
        ));
        // obliques
        ops.push(add(
            stoned(Ellipsoid(belly + v(sx * 1.75, -0.45, -0.35), v(0.75, 1.05, 1.45), rot(-25.0, sx * -10.0, 0.0)), &stone, amp),
            0.6,
        ));
    }
    ops.push(add(stoned(neck_c, &stone, amp), 0.6)); // bull neck
    ops.push(add(stoned(Cone(neck, hc + v(0.0, 0.9, -1.0), 1.05, 1.0), &stone, amp), 0.4));
    f.apply_ops(&ops);
    // sculpted muscle masses laid on the body surface: pectorals, rectus columns, serratus slips
    let mut ops = Vec::new();
    for sx in [-1.0, 1.0] {
        let pc = onto(&body, chest + v(sx * 1.25, -2.4, 0.5), -0.45);
        let nn = grad(&body, pc);
        let ua = perp(v(0.0, 0.45, 0.9), nn);
        let mp = M3([ua.cross(nn).unit(), nn, ua]) * rot(0.0, sx * 14.0, 0.0);
        ops.push(add(stoned(Ellipsoid(pc, v(1.4, 0.62, 1.05), mp), &stone, amp), 0.3)); // pectoral slabs
    }
    // rectus abdominis: two continuous columns from under the pectorals to the pubis
    let mut rect = Pair([[V3::default(); 3]; 2]);
    for sx in [-1.0, 1.0] {
        let pts = [chest + v(sx * 0.62, -2.5, -1.15), belly + v(sx * 0.66, -2.2, 0.2), pelvis + v(sx * 0.55, -2.2, -0.35)]
            .map(|q| onto(&body, q, -0.22));
        rect[sx] = pts;
        for (a, b, w0, w1) in [(pts[0], pts[1], 0.62, 0.68), (pts[1], pts[2], 0.68, 0.5)] {
            let fr = grad(&body, (a + b) * 0.5);
            ops.push(add(
                stoned(
                    limb(
                        a,
                        b,
                        fr,
                        &[[0.0, w0, 0.5, 0.0], [0.5, (w0 + w1) * 0.55, 0.56, 0.06], [1.0, w1, 0.46, 0.0]],
                        cfg.pick(0.28, 0.5),
                    ),
                    &stone,
                    amp,
                ),
                0.25,
            ));
        }
        // serratus slips: staggered, angled fingers under the armpit
        for (j, V3([dz, dy, ln])) in
            [v(-0.35, -0.6, 0.55), v(-0.85, -0.45, 0.62), v(-1.35, -0.25, 0.58), v(-1.8, -0.05, 0.45)].into_iter().enumerate()
        {
            let q = onto(&body, chest + v(sx * 2.5, dy - 0.6, dz), -0.12);
            let nn = grad(&body, q);
            let ax = perp(v(-sx * 0.35, -0.6, -0.7), nn);
            ops.push(add(Ellipsoid(q, v(0.2 + 0.02 * (j % 2) as f64, ln, 0.24), M3([ax.cross(nn).unit(), ax, nn])), 0.22));
        }
    }
    f.apply_ops(&ops);
    // grooves: linea alba, irregular tendinous inscriptions across the rectus, sternal furrow
    let mut cutg = Vec::new();
    let gr = cfg.pick(0.24, 0.26);
    let mid = [0, 1, 2].map(|i| (rect[-1.0][i] + rect[1.0][i]) * 0.5);
    let mid = [mid[0], mid[1], mid[1] + (mid[2] - mid[1]) * 0.45];
    let mid = mid.map(|m| onto(&body, m, -0.3) + grad(&body, m) * (gr + 0.2));
    cutg.push(add(Tube::new(&mid, &[gr * 0.8, gr, gr * 0.6], false), 0.3));
    for sx in [-1.0, 1.0] {
        let [a0, a1, a2] = rect[sx];
        for (t, dz) in [(0.3, 0.06 * sx), (0.7, -0.05 * sx), (1.12, 0.04 * sx)] {
            let p = if t <= 1.0 { a0 + (a1 - a0) * t } else { a1 + (a2 - a1) * (t - 1.0) };
            let p = p + v(0.0, 0.0, dz);
            let nn = grad(&body, p);
            let q0 = p + nn * (0.36 + gr) - v(sx * 0.05, 0.0, 0.0);
            let q1 = p + nn * (0.3 + gr) + v(sx * 0.62, 0.0, 0.08);
            cutg.push(add(Cone(q0, q1, gr * 0.85, gr * 0.65), 0.22));
        }
    }
    let st0 = onto(&body, chest + v(0.0, -2.6, 0.9), 0.0);
    let st1 = onto(&body, chest + v(0.0, -2.6, -0.6), 0.0);
    cutg.push(add(
        Tube::new(&[st0 + grad(&body, st0) * (gr + 0.25), st1 + grad(&body, st1) * (gr + 0.25)], &[gr, gr * 0.8], false),
        0.3,
    ));
    f.apply_ops(&cuts(cutg));
    // spine: a vertebral ridge between paraspinal muscles, set with low back-raked dorsal spines
    let mut ops = Vec::new();
    let sp_ctrl = vec![neck + v(0.0, 0.95, 0.3), chest + v(0.0, 2.0, 1.2), belly + v(0.0, 2.05, 0.4), pelvis + v(0.0, 1.75, 0.0)];
    let traps = [-1.0, 1.0].map(|sx| Ellipsoid(chest + v(sx * 1.15, 0.9, 1.9), v(1.25, 0.9, 0.85), rot(-35.0, 0.0, sx * 15.0)));
    let back: [&dyn Prim; 6] = [&pel_e, &bel_e, &che_e, &neck_c, &traps[0], &traps[1]];
    let sp: Vec<V3> = spline(&sp_ctrl, 4).into_iter().map(|p| onto(&back, p, -0.2)).collect();
    let rs = cfg.pick(0.36, 0.5);
    ops.push(add(stoned(Tube::new(&sp, &vec![rs; sp.len()], false), &stone, amp), 0.3));
    for sx in [-1.0, 1.0] {
        let pm =
            sp[2..sp.len() - 2].iter().copied().map(|p| p + v(sx * 0.62, 0.0, 0.0) - grad(&body, p) * 0.15).collect::<Vec<_>>();
        ops.push(add(stoned(Tube::new(&pm, &vec![0.5; pm.len()], false), &stone, amp), 0.45)); // paraspinals
    }
    let n_sp = sp.len();
    for i in (2..if fine { n_sp - 1 } else { 0 }).step_by(2) {
        // FDM: the ridge alone
        let p = sp[i];
        let dv = (sp[(i + 1).min(n_sp - 1)] - sp[i - 1]).unit();
        let nn = perp(grad(&body, p), dv);
        let u = i as f64 / (n_sp as f64 - 1.0);
        let hgt = (0.85 - 0.45 * u) * (0.8 + 0.4 * rng.unit());
        let tipd = (nn + dv * 0.9).unit();
        let r0 = cfg.pick(0.38, 0.52);
        ops.push(add(Tube::new(&[p + nn * rs * 0.4, p + tipd * (rs + hgt)], &[r0, tipr(cfg, 0.1)], false), 0.12));
    }
    f.apply_ops(&ops);
    // legs (crouched, digitigrade)
    let mut ops = Vec::new();
    for sx in [-1.0, 1.0] {
        let hip = pelvis + v(sx * 1.7, -0.4, -0.3);
        let knee = v(sx * 4.1, -2.5, tt + 7.0);
        let hock = v(sx * 3.6, 2.3, tt + 2.2);
        let ball = v(sx * 3.8, -2.0, tt + 0.72);
        let ok = bend_out(hip, knee, hock);
        let (th, sh_d) = ((knee - hip).unit(), (hock - knee).unit());
        // thigh
        ops.push(add(
            stoned(
                limb(
                    hip,
                    knee,
                    ok,
                    &[
                        [0.0, 1.55, 1.5, -0.05],
                        [0.32, 1.55, 1.75, 0.22],
                        [0.7, 1.2, 1.28, 0.12],
                        [0.92, 0.92, 0.9, 0.0],
                        [1.0, 0.95, 0.9, -0.05],
                    ],
                    cfg.pick(0.28, 0.5),
                ),
                &stone,
                amp,
            ),
            0.5,
        ));
        // kneecap
        ops.push(add(
            stoned(Ellipsoid(knee + ok * 0.6 - th * 0.1, v(0.55, 0.42, 0.6), frame_part((th - sh_d).unit(), ok)), &stone, amp),
            0.18,
        ));
        let spur = vec![
            knee + ok * 0.5 + v(0.0, 0.0, 0.2),
            knee + ok * 0.75 + v(sx * 0.1, -0.35, 0.75),
            knee + ok * 0.7 + v(sx * 0.25, -0.55, 1.45),
        ];
        ops.push(add(Tube::new(&spur, &[cfg.pick(0.5, 0.6), cfg.pick(0.34, 0.5), tipr(cfg, 0.12)], false), 0.12)); // knee spur
        let fs = perp(ok, sh_d);
        // shin, calf
        ops.push(add(
            stoned(
                limb(
                    knee,
                    hock,
                    fs,
                    &[
                        [0.0, 0.92, 0.92, 0.0],
                        [0.22, 0.88, 1.15, -0.3],
                        [0.5, 0.74, 0.86, -0.14],
                        [0.85, 0.6, 0.6, 0.0],
                        [1.0, 0.66, 0.62, 0.0],
                    ],
                    cfg.pick(0.28, 0.5),
                ),
                &stone,
                amp,
            ),
            0.3,
        ));
        let heel = hock + bend_out(knee, hock, ball) * 0.4;
        ops.push(add(Ellipsoid(heel, v(0.42, 0.42, 0.5), frame_part(bend_out(knee, hock, ball), sh_d)), 0.15)); // heel point
        foot(cfg, &mut ops, hock, ball, v(sx * 0.12, -1.0, 0.0), tt, &stone, amp, 42.0);
    }
    f.apply_ops(&ops);
    // arms
    let mut ops = Vec::new();
    let s_r = chest + v(-2.65, 0.1, 1.15);
    let s_l = chest + v(2.65, 0.1, 1.15);
    let arms = [
        (-1.0, s_r, v(-5.6, 0.2, tt + 6.6), v(-5.9, -1.9, tt + 1.6)),
        (1.0, s_l, v(5.9, 0.6, tt + 11.4), v(6.3, -2.6, tt + 14.6)),
    ];
    let up = v(0.0, 0.0, 1.0);
    for (_, s0, e, w) in arms.iter().copied() {
        let out = bend_out(s0, e, w);
        let fd = (w - e).unit();
        ops.push(add(
            stoned(
                limb(
                    s0,
                    e,
                    -out,
                    &[
                        [0.0, 1.1, 1.1, 0.0],
                        [0.3, 1.0, 1.15, 0.12],
                        [0.6, 0.92, 1.08, 0.12],
                        [0.9, 0.76, 0.72, 0.0],
                        [1.0, 0.8, 0.74, -0.03],
                    ],
                    cfg.pick(0.28, 0.5),
                ),
                &stone,
                amp,
            ),
            0.4,
        ));
        ops.push(add(
            stoned(
                limb(
                    e,
                    w,
                    -out,
                    &[
                        [0.0, 0.8, 0.76, 0.0],
                        [0.25, 0.95, 0.9, 0.1],
                        [0.6, 0.74, 0.68, 0.03],
                        [0.9, 0.56, 0.5, 0.0],
                        [1.0, 0.6, 0.52, 0.0],
                    ],
                    cfg.pick(0.28, 0.5),
                ),
                &stone,
                amp,
            ),
            0.3,
        ));
        let oc = perp(out, fd);
        // olecranon
        ops.push(add(Ellipsoid(e + oc * 0.45, v(0.42, 0.4, 0.5), frame_part((fd + (s0 - e).unit()).unit(), oc)), 0.12));
        let spur = vec![e + oc * 0.5, e + oc * 0.95 - fd * 0.3 + up * 0.1, e + oc * 1.15 - fd * 0.85 + up * 0.25];
        // elbow spur
        ops.push(add(Tube::new(&spur, &[cfg.pick(0.48, 0.58), cfg.pick(0.34, 0.5), tipr(cfg, 0.12)], false), 0.08));
    }
    hand(cfg, &mut ops, arms[0].3, v(0.0, -0.75, -0.65), v(0.0, 0.1, -1.0), 1.0, 15.0, 30.0, 4);
    hand(cfg, &mut ops, arms[1].3, v(0.05, -0.55, 0.85), v(-0.2, -1.0, -0.1), 1.0, 24.0, 32.0, 4);
    f.apply_ops(&ops);
    // head
    let hf = v(0.08, -1.0, 0.05).unit();
    let hu = (v(0.0, 0.2, 1.0) - hf * v(0.0, 0.2, 1.0).dot(hf)).unit();
    let (mut hcut, mut hpost) = (Vec::new(), Vec::new());
    f.apply_ops(&head_ops(cfg, hc, hf, hu, 1.45, &mut hcut, &mut hpost, &stone, amp));
    f.apply_ops(&cuts(hcut));
    f.apply_ops(&hpost);
    // wings
    let mut left_wing = [V3::default(); 2];
    for sx in [-1.0, 1.0] {
        let sh = chest + v(sx * 1.5, 1.6, 1.7);
        let (bones, mut mem, across) = wing(cfg, sx, sh, pelvis + v(sx * 1.9, 1.2, 0.3), &stone, amp);
        mem.extend(bones);
        f.apply_ops(&mem);
        left_wing = across; // the last one built
    }
    // tail: over the back of the block, curling left
    let root = pelvis + v(0.0, 1.7, -0.6);
    let yb = bc[1] + bh[1] + 0.2;
    let tail_pts = vec![
        root,
        v(0.3, 4.6, tt + 1.2),
        v(0.9, yb + 0.4, tt - 0.3),
        v(1.6, yb + 1.2, hh + 2.0),
        v(3.4, yb + 1.0, hh + 0.85),
        v(6.4, 6.3, hh + 0.85),
        v(8.4, 3.6, hh + 0.95),
        v(8.9, 0.8, hh + 1.2),
    ];
    let r_end = cfg.r_haft(0.5);
    let r_root = 1.2;
    let trad = |u: f64| r_end + (r_root - r_end) * (1.0 - u).powf(1.25) + 0.12 * bump(u, 0.0, 0.07);
    let (tl, qq) = rtube(&tail_pts, trad, 8);
    let uu = arclen(&qq);
    let uu: Vec<f64> = uu.iter().map(|l| l / uu[uu.len() - 1]).collect();
    let mut ops = vec![add(stoned(tl, &stone, amp), 0.15)];
    // low dorsal keel along the top, fading out toward the tip, with a few spines near the root
    let (mut keel, mut kr) = (Vec::new(), Vec::new());
    for (w, &u) in qq.windows(2).zip(&uu) {
        let (q, qn) = (w[0], w[1]);
        if u > 0.78 {
            break;
        }
        let dv = (qn - q).unit();
        let upv = perp(if u > 0.3 { v(0.0, 0.0, 1.0) } else { v(0.0, 1.0, 0.6) }, dv);
        keel.push(q + upv * trad(u) * 0.62);
        kr.push(cfg.pick(0.34, 0.5).max(trad(u) * 0.42 * (1.0 - u / 0.9)));
    }
    ops.push(add(stoned(Tube::new(&keel, &kr, false), &stone, amp), 0.25));
    for [u0, hgt] in [[0.04, 0.7], [0.11, 0.6], [0.19, 0.5], [0.28, 0.38]].into_iter().take(if fine { 4 } else { 0 }) {
        let i = uu.partition_point(|u| *u < u0);
        let dv = (qq[i + 1] - qq[i - 1]).unit();
        let upv = perp(if u0 < 0.3 { v(0.0, 1.0, 0.6) } else { v(0.0, 0.0, 1.0) }, dv);
        let p = qq[i] + upv * trad(u0) * 0.9;
        ops.push(add(Tube::new(&[p, p + (upv + dv * 0.9).unit() * hgt], &[cfg.pick(0.36, 0.5), tipr(cfg, 0.1)], false), 0.1));
    }
    let dend = (qq[qq.len() - 1] - qq[qq.len() - 4]).unit();
    ops.extend(spade_ops(cfg, qq[qq.len() - 1] - dend * 0.2, dend, perp(v(0.0, 0.0, 1.0), dend), 1.0));
    f.apply_ops(&ops);
    // surface cracks (resin only)
    if fine {
        let rc = 0.14;
        surface_crack(&mut f, chest + v(-1.6, -2.6, 1.2), v(0.5, 0.0, -1.0), v(0.0, 1.0, 0.25), 9, 0.45, &mut rng, rc);
        surface_crack(&mut f, chest + v(0.6, 2.8, 1.5), v(-0.3, 0.2, -1.0), v(0.0, -1.0, 0.1), 10, 0.5, &mut rng, rc);
        surface_crack(&mut f, pelvis + v(-2.4, -1.0, 1.5), v(0.0, -0.5, -1.0), v(1.0, 0.2, 0.0), 6, 0.45, &mut rng, rc);
        surface_crack(&mut f, v(-4.6, -2.0, tt + 9.0), v(0.2, 0.1, -1.0), v(0.6, 0.4, 0.0), 7, 0.45, &mut rng, rc);
        let [a, b] = left_wing;
        surface_crack(&mut f, a + (b - a) * 0.15, b - a, v(0.0, -1.0, 0.1), 7, 0.45, &mut rng, rc);
        surface_crack(&mut f, pb(v(-3.6, -4.4, 2.0)), v(0.3, 0.0, -1.0), v(0.0, 1.0, 0.0), 9, 0.5, &mut rng, 0.17);
        surface_crack(&mut f, pb(v(5.2, 4.4, 2.1)), v(0.2, 0.0, -1.0), v(0.0, -1.0, 0.0), 8, 0.5, &mut rng, 0.17);
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let fig = f.to_solid()?;
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    let out = base.union(&fig);
    figure(out, &[("crown", hc[2] + 1.45 * 1.5 - hh)])
}
