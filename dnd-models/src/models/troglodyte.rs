//! Troglodyte, Medium, 25 mm base: a squat, stinking cave reptile lunging out of the dark on a rocky
//! cave floor, hunched low over bent legs, jaws gaping in a hiss, the left claw raised high to rake and
//! the right reaching forward with its talons splayed; a crest of tall spines stands up from its brow
//! and runs down the neck and back to the tail.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, interp, linspace, rot, smoothstep, v, Pair, M3, V3};
use crate::kits::biped::{rays_points, rope_ops};
use crate::kits::common::{arange, grain};
use crate::kits::monster::kobold::catmull;
use crate::kits::monster::lizardfolk::{self, scale_pass, Regions, Scute, Spine};
use crate::kits::monster::num::arclen;
use crate::kits::{claws, ghoul};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Field, Op, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

/// Frame of the head, turned by `r` about `c`, and its lower jaw, turned by `rj` about `hinge`.
struct Skull {
    c: V3,
    r: M3,
    hinge: V3,
    rj: M3,
}

impl Skull {
    fn p(&self, q: V3) -> V3 {
        self.c + self.r * q
    }
    fn j(&self, q: V3) -> V3 {
        jaw(q, self.hinge, self.rj)
    }
}

/// Local point q of the lower jaw, swung open by Rj about the hinge.
fn jaw(q: V3, hinge: V3, rj: M3) -> V3 {
    hinge + rj * (q - hinge)
}

/// Blunt, deep reptile head, local -Y forward: braincase, skull table, short deep snout and blunt
/// rostrum, jaw muscles, and a lower jaw swung open by `gape` degrees. Returns (body, cut, Skull { c, r: rrr, hinge, rj }).
fn head_ops(c: V3, rrr: M3, gape: f64) -> (Vec<Op>, Vec<Op>, Skull) {
    let cc = c;
    let pp = |q: V3| cc + rrr * q;
    let ee = |q: V3, rad: V3, rr: Option<M3>| Ellipsoid(pp(q), rad, rr.map_or(rrr, |rr| rrr * rr));
    let hinge = v(0.0, 0.75, -0.55);
    let rj = rot(gape, 0.0, 0.0);
    let jt = |q: V3| jaw(q, hinge, rj);
    // domed braincase flat skull table short deep snout blunt rostrum jaw muscles
    let mut body = vec![
        add(ee(v(0.0, 0.6, 0.3), v(1.75, 1.7, 1.4), None), 0.0),
        add(ee(v(0.0, 0.05, 0.9), v(1.45, 1.65, 0.6), None), 0.5),
        add(ee(v(0.0, -1.65, 0.05), v(1.18, 1.95, 0.78), Some(rot(-5.0, 0.0, 0.0))), 0.6),
        add(ee(v(0.0, -3.15, 0.05), v(0.92, 0.62, 0.64), None), 0.35),
        add(ee(v(0.0, 0.55, -0.6), v(1.62, 1.3, 1.0), None), 0.5),
    ];
    for sx in [-1.0, 1.0] {
        body.push(add(ee(v(sx * 1.3, 0.7, -0.45), v(0.55, 0.95, 0.75), None), 0.3));
        // angular bone at the hinge
    }
    body.push(add(ee(jt(v(0.0, -1.45, -0.95)), v(1.0, 2.0, 0.52), Some(rj)), 0.2)); // lower jaw, dropped open
    body.push(add(ee(jt(v(0.0, -3.0, -0.9)), v(0.74, 0.52, 0.5), Some(rj)), 0.2)); // chin
    body.push(add(ee(jt(v(0.0, 0.0, -1.35)), v(0.72, 1.1, 0.7), Some(rot(gape * 0.5, 0.0, 0.0))), 0.45)); // throat
                                                                                                          // mouth: a hollow
                                                                                                          // between the open
                                                                                                          // jaws, wedged like the
                                                                                                          // gape
    let rm = rot(gape * 0.5, 0.0, 0.0);
    let cut = vec![sub(ee(jaw(v(0.0, -1.75, -0.72), hinge, rm), v(0.74, 1.85, 0.24 + 0.009 * gape), Some(rm)), 0.12)];
    (body, cut, Skull { c, r: rrr, hinge, rj })
}

/// Features traced onto the finished head: tongue, teeth on both jaws, nostrils, brows, eyes with
/// lids and slit pupils, tympana.
fn head_details(cfg: &Cfg, f: &mut Field, rr: M3, skull: &Skull) {
    let (pp, jt, rj) = (|q: V3| skull.p(q), |q: V3| skull.j(q), skull.rj);
    let (up, fw) = (rr * v(0.0, 0.0, 1.0), rr * v(0.0, -1.0, 0.0));
    let upj = rr * rj * v(0.0, 0.0, 1.0);
    // thick tongue lying in the floor of the mouth
    f.add(Ellipsoid(pp(jt(v(0.0, -1.2, -0.62))), v(0.5, 1.3, 0.3), rr * rj), 0.1);
    for sx in [-1.0, 1.0] {
        let sd = rr * v(sx * 1.0, 0.0, 0.0);
        // upper teeth: hooked, hanging from the lip of the upper jaw
        let n_up = cfg.choose(5, 3);
        for (j, y) in linspace(-3.3, -0.6, n_up).enumerate() {
            let Some(q) = f.surface_point(pp(v(0.0, y, -0.45)), sd, 3.0) else { continue };
            let ln = (if [1, 3].contains(&j) { 0.72 } else { 0.5 }) * cfg.pick(1.0, 1.2);
            f.add(Cone(q + up * 0.1 - sd * 0.18, q - up * ln - sd * 0.08 + fw * 0.05, cfg.r_feature(0.36), cfg.tip(0.1)), 0.04);
        }
        // lower teeth: standing up from the rim of the dropped jaw
        let n_lo = cfg.choose(4, 2);
        for (j, y) in linspace(-3.0, -0.9, n_lo).enumerate() {
            let Some(q) = f.surface_point(pp(jt(v(0.0, y, -0.68))), sd, 3.0) else { continue };
            let ln = (if j == 0 { 0.6 } else { 0.42 }) * cfg.pick(1.0, 1.25);
            f.add(Cone(q - upj * 0.12 - sd * 0.18, q + upj * ln - sd * 0.08, cfg.r_feature(0.34), cfg.tip(0.1)), 0.04);
        }
        // nostrils on raised bosses at the tip of the snout
        let q = f.surface_point(pp(v(sx * 0.38, -3.3, 0.0)), up, 2.5);
        if let Some(q) = q {
            f.add(Ellipsoid(q - up * 0.05, v(0.3, 0.38, 0.22), rr), 0.12);
            f.sub(Sphere(q + up * 0.14 - fw * 0.05, cfg.pick(0.14, 0.22)), 0.05);
        }
        // eye, deep set under a heavy brow
        let ne = (rr * v(sx * 1.0, -0.35, 0.4)).unit();
        let q = f.surface_point(pp(v(sx * 0.3, -0.45, 0.5)), ne, 3.0);
        if let Some(q) = q {
            f.add(Ellipsoid(q + up * 0.5 - ne * 0.05 - fw * 0.05, v(0.55, 0.38, 1.05), basis(fw, up)), 0.18); // brow
            f.sub(Sphere(q + ne * 0.12, 0.5), 0.08); // socket
            let ec = q - ne * 0.2;
            f.add(Sphere(ec, cfg.pick(0.42, 0.46)), 0.03); // eyeball
            if !cfg.fdm {
                f.add(Ellipsoid(ec + up * 0.3 + ne * 0.12, v(0.26, 0.24, 0.48), basis(fw, up)), 0.08); // upper lid
                f.add(Ellipsoid(ec - up * 0.32 + ne * 0.1, v(0.22, 0.2, 0.42), basis(fw, up)), 0.08); // lower lid
                f.sub(Cone(ec + ne * 0.42 + up * 0.26, ec + ne * 0.42 - up * 0.26, 0.05, 0.05), 0.02);
                // slit pupil
            }
        }
        // tympanum behind the eye
        let nt = (rr * v(sx * 1.0, 0.25, 0.1)).unit();
        if let Some(q) = f.surface_point(pp(v(sx * 0.4, 1.25, 0.15)), nt, 3.0) {
            let mt = basis(nt, up);
            f.add(Ellipsoid(q - nt * 0.12, v(0.62, 0.56, 0.24), mt), 0.12);
            f.sub(Ellipsoid(q + nt * 0.22, v(0.44, 0.4, 0.3), mt), 0.05);
        }
    }
    // a low median ridge down the snout
    let (a, b) = (f.surface_point(pp(v(0.0, -0.6, 0.0)), up, 3.0), f.surface_point(pp(v(0.0, -2.9, 0.0)), up, 3.0));
    if let (Some(a), Some(b)) = (a, b) {
        f.add(Cone(a - up * 0.12, b - up * 0.12, cfg.r_feature(0.3), cfg.r_feature(0.25)), 0.25);
    }
}

/// Long bone with knobbed ends lying on the ground.
fn bone(cfg: &Cfg, ops: &mut Vec<Op>, a: V3, b: V3, r: f64) {
    let (a, b) = (a, b);
    let d = (b - a).unit();
    let sd = d.cross(v(0.0, 0.0, 1.0).perp(d));
    ops.push(add(Cone(a, b, cfg.r_feature(r), cfg.r_feature(r * 0.85)), 0.05));
    for p in [a, b] {
        for sg in [-1.0, 1.0] {
            ops.push(add(Sphere(p + sd * sg * r * 0.7, cfg.r_feature(r * 1.15)), 0.06));
        }
    }
}

/// Cave mushroom: a tapering stem leaning a little, a domed cap with a rolled rim.
fn mushroom(cfg: &Cfg, ops: &mut Vec<Op>, c: &[f64], h: f64, rc: f64, lean: &[f64], hh: f64) {
    let top = v(c[0] + lean[0], c[1] + lean[1], hh + h);
    let rs = cfg.pick(0.34, 0.55) * (0.6 + 0.4 * rc);
    ops.push(add(Cone(v(c[0], c[1], hh - 0.2), top, rs * 1.25, rs), 0.15));
    let ax = (top - v(c[0], c[1], hh)).unit();
    ops.push(add(
        Ellipsoid(top + ax * 0.15, v(rc, rc, (0.45 * rc).max(cfg.pick(0.35, 0.55))), basis(ax, v(1.0, 0.0, 0.0))),
        0.15,
    ));
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1313;
    let diam = 25.0;
    let (_, hhh, _) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.11, 0.115));
    let zz = |x: f64, y: f64, z: f64| v(x, y, hhh + z);
    let g = hhh + 0.05;
    let mut ops = Vec::new();
    let lean = rot(30.0, 0.0, 0.0);
    let pc = zz(0.0, 1.6, 10.4);
    let tor = |q: V3| pc + lean * q;
    // torso: stocky and pot-bellied, leaning well forward, a hump of muscle over the shoulders
    // pelvis pot belly chest shoulder hump
    ops.push(add(Ellipsoid(tor(v(0.0, 0.0, 0.0)), v(3.0, 2.4, 2.2), lean), 0.0));
    ops.push(add(Ellipsoid(tor(v(0.0, -0.6, 2.9)), v(3.0, 2.6, 2.5), lean), 1.3));
    ops.push(add(Ellipsoid(tor(v(0.0, -0.25, 6.2)), v(3.7, 2.65, 2.75), lean), 1.4));
    ops.push(add(Ellipsoid(tor(v(0.0, 1.15, 7.0)), v(3.4, 2.1, 2.5), lean), 1.2));
    let sh = Pair([-1.0, 1.0].map(|sx: f64| tor(v(sx * 3.85, 0.15, 7.7))));
    for sx in [-1.0, 1.0] {
        ops.push(add(Sphere(sh[sx], 1.6), 1.0));
        ops.push(add(Ellipsoid(tor(v(sx * 1.7, -2.05, 6.7)), v(1.65, 0.8, 1.35), lean * rot(10.0, 0.0, sx * 14.0)), 0.8));
    }
    let neck0 = tor(v(0.0, -0.1, 8.7));
    let hc = zz(0.0, -5.9, 19.6);
    let h_r = rot(-12.0, 0.0, -8.0);
    let neck1 = hc + h_r * v(0.0, 1.4, -0.55);
    ops.push(add(Cone(neck0, neck1, 2.15, 1.75), 0.9));
    let (hb, hcut, skull) = head_ops(hc, h_r, 30.0);
    ops.extend(hb);
    // legs: a deep, bow-legged crouch, left foot forward
    let legs = Pair([
        [tor(v(-2.3, 0.1, -0.4)), zz(-4.5, -0.7, 6.3), zz(-4.1, 2.0, 1.95)],
        [tor(v(2.3, 0.1, -0.4)), zz(4.3, -3.5, 6.5), zz(3.9, -1.6, 1.95)],
    ]);
    let fwd = Pair([v(-0.35, -1.0, 0.0), v(0.3, -1.0, 0.0)]);
    let mut post = Vec::new();
    for sx in [1.0, -1.0] {
        let jt = legs[sx];
        ops.extend(lizardfolk::leg(cfg, jt, sx));
        let (b, cc) = lizardfolk::foot(cfg, jt[2], fwd[sx], g, 1.0);
        ops.extend(b);
        post.extend(cc);
    }
    // tail: thick and heavy, sweeping back and curling round the right side on the ground
    let tail_ctrl = vec![
        tor(v(0.0, 2.0, -0.6)),
        zz(-0.4, 5.5, 5.6),
        zz(-1.3, 7.8, 2.5),
        zz(-3.6, 8.7, 1.45),
        zz(-6.5, 7.3, 1.0),
        zz(-8.5, 4.6, 0.95),
        zz(-9.0, 1.6, 0.9),
    ];
    let tail_pts = catmull(&tail_ctrl, 6);
    let n = tail_pts.len();
    let tr =
        (0..n).map(|i| (1.95 * (1.0 - i as f64 / (n as f64 - 1.0)).powf(0.95)).max(cfg.r_haft(0.0) + 0.12)).collect::<Vec<_>>();
    for i in 0..n - 1 {
        ops.push(add(Cone(tail_pts[i], tail_pts[i + 1], tr[i], tr[i + 1]), if i < 4 { 0.6 } else { 0.15 }));
    }
    // arms: the left raised high to rake, the right reaching forward, talons splayed
    let arms =
        Pair([[sh[-1.0], zz(-6.6, -3.0, 14.2), zz(-5.6, -6.5, 15.4)], [sh[1.0], zz(7.0, -2.2, 18.2), zz(6.4, -4.4, 21.6)]]);
    for sx in [-1.0, 1.0] {
        ops.extend(lizardfolk::arm(cfg, arms[sx], v(0.0, -1.0, 0.3)));
    }
    let mut f = Field::from_ops(&ops, h, 2.5);
    f.apply_each(&hcut);
    // regional scales along the body axis
    let l_tail = arclen(&tail_pts);
    let mid = tor(v(0.0, 0.3, 6.3));
    let spine_ctrl = [neck1, neck0 + (neck1 - neck0) * 0.5, neck0, mid, tor(v(0.0, 0.15, 3.1)), tor(v(0.0, 0.6, 0.4))];
    let s_neck_est = arclen(&spine_ctrl[..3])[2] + 0.6;
    let r_fn = |s: f64, s_root: f64| {
        if s < s_root {
            return 2.7;
        }
        interp(s - s_root, &l_tail, &tr)
    };
    let pitch_fn = |s: f64, s_root: f64, rrr: f64| {
        if s < s_root {
            return 0.72 + (1.0 - 0.72) * smoothstep(-0.5, 1.0, s - s_neck_est);
        }
        (0.5 * rrr).clamp(0.42, 1.0) * cfg.pick(1.0, 1.25)
    };
    let sp = Spine::new(&spine_ctrl, &tail_ctrl, r_fn, lean * v(0.0, 1.0, 0.0), pitch_fn, neck0 + (mid - neck0) * 0.4);
    let head = (skull.p(v(0.0, 0.6, 0.2)), skull.p(v(0.0, -3.2, -0.3)), 1.9);
    let mut parts = Regions { limbs: Vec::new(), head: vec![head], fine: vec![head] };
    parts.fine.push((tail_pts[(n as f64 * 0.8) as usize], tail_pts[n - 1], 1.2));
    for sx in [-1.0, 1.0] {
        let ([hip, knee, ank], [sh, el, wr], toes) = (legs[sx], arms[sx], fwd[sx].unit());
        parts.limbs.extend([
            (hip + v(sx * 0.6, 0.0, -0.6), knee, 2.0),
            (knee, ank, 1.6),
            (ank, ank + toes * 3.5 - v(0.0, 0.0, 1.2), 1.6),
            (sh + (el - sh).unit() * 0.8, el, 1.5),
            (el, wr, 1.2),
        ]);
        parts.fine.push((ank + v(0.0, 0.0, 1.0), ank + toes * 4.0 - v(0.0, 0.0, 1.5), 1.5));
        parts.fine.push((el + (wr - el) * 0.75, wr + (wr - el).unit() * 2.0, 1.0));
    }
    scale_pass(cfg, &mut f, &sp, &parts, seed);
    head_details(cfg, &mut f, h_r, &skull);
    let top = f.surface_point(skull.p(v(0.0, 0.8, 1.6)) - v(0.0, 0.0, 1.0), v(0.0, 0.0, 1.0), 40.0); // before the crest goes on
    let head_top = top.map(|top| top[2] - hhh).ok_or("no surface at the head")?;
    f.apply_each(&post);
    // hands: long, bony and taloned, fingers splayed
    let mut hl = Vec::new();
    claws::hand(
        cfg,
        &mut hl,
        arms[-1.0][2],
        (arms[-1.0][2] - arms[-1.0][1]).unit() + v(0.0, -0.2, 0.25),
        v(0.5, 0.1, -1.0),
        1.3,
        17.0,
        34.0,
        0.95,
        26.0,
    );
    claws::hand(cfg, &mut hl, arms[1.0][2], v(0.05, -0.55, 1.0), v(-0.2, -1.0, 0.1), 1.3, 19.0, 30.0, 0.95, 22.0);
    f.apply_each(&hl);
    // crest: a fan of tall spines on the head, then down the neck and back and along the tail
    let mut rng = Rng::new(seed + 11);
    let t_bl = cfg.pick(0.82, 1.08);
    let mut crest = Vec::new();
    let add_scute = |f: &mut Field, q: V3, outw: V3, tg: V3, hh: f64, step: f64, lat: V3, lean_b: f64, wf: f64, rng: &mut Rng| {
        let tip = q + (outw + tg * lean_b).unit() * hh + lat * rng.uniform(-0.06, 0.06);
        let r0 = step * 0.5 + wf * hh;
        let t0 = cfg.pick(0.95, 1.2) + 0.06 * hh.min(1.6);
        f.add(
            Scute::new(
                q - outw * 0.45 - tg * step * 0.1,
                tip,
                (r0, cfg.pick(0.36, 0.5)),
                (t0, t_bl, t_bl),
                tg + lat * rng.uniform(-0.1, 0.1),
                0.1,
            ),
            0.18,
        );
        if !cfg.fdm && (0.9 < hh && hh < 1.4) {
            // growth striations down each face of the mid-height spines
            for sg in [-1.0, 1.0] {
                for o in [-0.22, 0.2] {
                    let a0 = q + outw * 0.15 + tg * (o * step) + lat * sg * (t0 * 0.42);
                    f.sub(Cone(a0, a0 + (tip - a0) * 0.7 + lat * sg * -0.12, 0.06, 0.06), 0.02);
                }
            }
        }
    };
    // head fan: from the brow back over the crown, tallest above the back of the skull
    let pp = |q: V3| skull.p(q);
    let (hup, hfw) = (h_r * v(0.0, 0.0, 1.0), h_r * v(0.0, -1.0, 0.0));
    let hlat = h_r * v(1.0, 0.0, 0.0);
    // (narrow bases, so the spines stand apart as separate quills joined only low down by skin; each
    // splayed a little to alternate sides like a real reptile's crest)
    for (j, [y, hh]) in [[-0.75, 0.9], [-0.05, 1.5], [0.65, 2.1], [1.35, 2.5], [2.05, 2.2]].into_iter().enumerate() {
        if let Some(q) = f.surface_point(pp(v(0.0, y, 0.0)), hup, 4.0) {
            let outw = (hup - hfw * 0.1 + hlat * (if j % 2 == 1 { 0.07 } else { -0.07 })).unit();
            crest.push((q, outw, -hfw, hh * (1.0 + rng.uniform(-0.05, 0.05)), 0.5, hlat, 0.6 + 0.12 * y, 0.13));
        }
    }
    // cheek spikes: two backswept rows behind the jaw hinge on each side
    for sx in [-1.0, 1.0] {
        let sd = h_r * v(sx * 1.0, 0.0, 0.0);
        for (_, V3([y, z, hh])) in
            [v(1.1, 0.35, 0.9), v(1.75, 0.2, 1.1), v(2.3, 0.0, 0.8), v(1.2, -0.55, 0.7), v(1.85, -0.75, 0.75)]
                .into_iter()
                .enumerate()
        {
            let Some(q) = f.surface_point(pp(v(sx * 0.5, y, z)), (sd + hup * 0.15).unit(), 3.5) else { continue };
            let outw = (sd * 0.85 + hup * 0.25).unit();
            crest.push((q, outw, (-hfw - hup * 0.1).unit(), hh, 0.6, hup, 1.1, 0.28));
        }
    }
    let mut sig_s = 0.5;
    loop {
        // neck and back: one per osteoderm row, on the midline
        let s = interp(sig_s, &sp.row, &sp.s);
        if s > sp.root - 0.3 {
            break;
        }
        let i = sp.s.partition_point(|q| *q < s);
        let (p, tg, outw, lat) = (sp.p[i], sp.t[i], sp.d[i], sp.l[i]);
        let u = s / sp.root;
        if let Some(q) = f.surface_point(p, outw, 5.0) {
            if s > 0.6 {
                let hh = interp(u, &[0.0, 0.15, 0.35, 0.6, 1.0], &[1.8, 1.7, 1.3, 1.0, 0.85]) * (1.0 + rng.uniform(-0.1, 0.1));
                crest.push((q, outw, tg, hh, sp.pitch[i], lat, 0.5 + 0.35 * u, 0.28));
            }
        }
        sig_s += 1.0;
    }
    let n_col = cfg.choose(14, 10);
    let s_end = sp.s[sp.s.len() - 1];
    loop {
        // tail: paired on the two dorsal-most columns, merging into one row
        let s = interp(sig_s, &sp.row, &sp.s);
        if s > s_end - 1.5 {
            break;
        }
        let i = sp.s.partition_point(|q| *q < s);
        let (p, tg, diamm, ll) = (sp.p[i], sp.t[i], sp.d[i], sp.l[i]);
        let u = (s - sp.root) / (s_end - sp.root);
        if sp.r[i] < cfg.pick(0.7, 0.85) {
            break;
        }
        let hh = interp(u, &[0.0, 0.15, 0.5, 1.0], &[0.95, 1.15, 0.8, 0.55]) * (1.0 + rng.uniform(-0.08, 0.08));
        for sg in (if u > 0.45 { &[0.0][..] } else { &[-1.0, 1.0][..] }).iter().copied() {
            let ang = sg * PI / n_col as f64;
            let d = (diamm * ang.cos() + ll * ang.sin()).unit();
            let Some(q) = f.surface_point(p, d, 5.0) else { continue };
            let outw = (diamm + d * 0.6).unit();
            crest.push((
                q,
                outw,
                tg,
                hh * (if sg != 0.0 { 0.85 } else { 1.0 }),
                sp.pitch[i],
                tg.cross(outw).unit(),
                0.6 + 0.3 * u,
                0.28,
            ));
        }
        sig_s += 1.0;
    }
    for cc in crest.iter().copied() {
        // placed first, added after: a spine leaning over the next station would catch its ray
        add_scute(&mut f, cc.0, cc.1, cc.2, cc.3, cc.4, cc.5, cc.6, cc.7, &mut rng);
    }
    // hide loincloth on a rope belt
    let belt_c = tor(v(0.0, 0.0, 1.1));
    let belt = rays_points(
        &f,
        &arange(0.0, 360.0, 12.0)
            .collect::<Vec<_>>()
            .into_iter()
            .map(f64::to_radians)
            .collect::<Vec<_>>()
            .into_iter()
            .map(|a| (belt_c, lean * v(a.cos(), a.sin(), 0.0)))
            .collect::<Vec<_>>(),
        -0.05,
        7.0,
    );
    let th = cfg.pick(0.9, 1.3);
    let ftop = f.surface_point(belt_c + v(0.0, 0.0, -0.4), v(0.0, -1.0, 0.0), 7.0);
    let mut hide = Vec::new();
    if let Some(ftop) = ftop {
        hide.push(ghoul::flap(
            ftop + v(0.0, -0.05, 0.0),
            v(1.0, 0.0, 0.0),
            v(0.0, -1.0, 0.0),
            (3.6, 1.6, 2.1),
            th,
            (cfg.pick(0.32, 0.25), 2.2),
            seed + 7,
            ghoul::Hang { cup: 0.07, lean: 0.25, jag: cfg.pick(0.45, 0.3) },
        ));
    }
    if let Some(rtop) = f.surface_point(belt_c + v(1.5, 0.0, -0.4), v(0.45, 1.0, 0.0).unit(), 7.0) {
        hide.push(ghoul::flap(
            rtop,
            v(1.0, -0.45, 0.0).unit(),
            v(0.45, 1.0, 0.0).unit(),
            (3.4, 1.0, 1.35),
            th,
            (cfg.pick(0.28, 0.22), 1.6),
            seed + 9,
            ghoul::Hang { cup: 0.12, lean: 0.18, jag: cfg.pick(0.4, 0.3) },
        ));
    }
    for hd in hide {
        f.add(hd, 0.12);
    }
    let loop_ = [belt.iter().copied().map(|(p, _)| p).collect::<Vec<_>>(), vec![belt[0].0]].concat();
    f.apply_each(&rope_ops(&loop_, cfg.pick(0.42, 0.6), 3.2));
    if let Some(kn) = f.surface_point(belt_c, v(0.6, -1.0, 0.0), 40.0) {
        f.add(Sphere(kn + v(0.6, -1.0, 0.0).unit() * 0.3, 0.75), 0.15);
        for dx in [-0.35, 0.35] {
            f.apply_each(&rope_ops(&[kn + v(dx, -0.35, -0.3), kn + v(dx * 1.5, -0.9, -2.4)], cfg.r_feature(0.36), 3.2));
        }
    }
    // necklace of stone beads with three fangs, hanging forward off the leaning chest
    let neck_c = neck0 + (neck1 - neck0) * 0.1;
    let nl = rays_points(
        &f,
        &arange(195.0, 346.0, 10.0)
            .collect::<Vec<_>>()
            .into_iter()
            .map(f64::to_radians)
            .collect::<Vec<_>>()
            .into_iter()
            .map(|a| (neck_c, v(a.cos() * 1.0, -0.35 + a.sin() * 0.95, -0.7 + 0.2 * a.sin()).unit()))
            .collect::<Vec<_>>(),
        0.1,
        6.0,
    );
    if nl.len() > 2 {
        f.apply_each(&rope_ops(&nl.iter().copied().map(|(p, _)| p).collect::<Vec<_>>(), cfg.pick(0.32, 0.55), 3.0));
        let mid = nl.len() / 2;
        for (i, (p, nv)) in nl[1..nl.len() - 1].iter().copied().enumerate().map(|(i, q)| (i + 1, q)) {
            let down = (v(0.0, 0.0, -1.0) + nv * 0.6).unit();
            if [mid - 3, mid, mid + 3].contains(&i) {
                let ln = 1.0 + (if i == mid { 0.35 } else { 0.0 });
                let m1 = p + down * ln * 0.55 + nv * 0.12;
                let t1 = m1 + (down + nv * 0.7).unit() * ln * 0.5;
                f.add(Cone(p + down * 0.1, m1, cfg.r_feature(0.42), cfg.r_feature(0.33)), 0.04);
                f.add(Cone(m1, t1, cfg.r_feature(0.33), cfg.tip(0.18)), 0.02);
            } else if i % 2 == 0 {
                // knobbly stone beads
                f.add(
                    Ellipsoid(
                        p + nv * 0.14 + down * 0.12,
                        v(cfg.r_feature(0.4), cfg.r_feature(0.34), cfg.r_feature(0.36)),
                        rot(i as f64 * 37.0, i as f64 * 19.0, 0.0),
                    ),
                    0.04,
                );
            }
        }
    }
    f.floor(hhh - 0.6);
    let m_body = f.to_solid()?;
    // ground: stalagmite, bones, cave mushrooms, pebbles
    let stone = Arc::new(Noise3::new(0.6, seed + 5));
    let mut gops = Vec::new();
    let (sxx, sy) = (7.2, 4.6);
    let tip = v(sxx - 0.3, sy + 0.2, hhh + 7.5);
    gops.push(add(Displace(Cone(v(sxx, sy, hhh - 0.2), tip, 1.7, cfg.r_feature(0.45)), grain([(0.08, &stone)]), 0.08), 0.0));
    gops.push(add(Ellipsoid(v(sxx, sy, hhh + 0.15), v(2.3, 2.0, 0.6), M3::ID), 0.4));
    for t in [0.22, 0.47] {
        let c = v(sxx - 0.3 * t, sy + 0.2 * t, hhh + 7.5 * t);
        let rr = 1.7 * (1.0 - t) + 0.1;
        let ring = linspace(0.0, 2.0 * PI, 15).map(|q| c + v(rr * q.cos(), rr * q.sin(), 0.0)).collect::<Vec<_>>();
        for (aa, b) in ring.windows(2).map(|w| (w[0], w[1])) {
            gops.push(add(Cone(aa, b, cfg.pick(0.28, 0.5), cfg.pick(0.28, 0.5)), 0.08));
        }
    }
    bone(cfg, &mut gops, v(-1.8, -7.6, hhh + 0.32), v(2.0, -9.2, hhh + 0.32), 0.34); // gnawed femur
    bone(cfg, &mut gops, v(-3.6, -5.2, hhh + 0.25), v(-5.6, -7.6, hhh + 0.25), 0.24); // rib
    for (x, y, hh, rc, ln) in [
        (-1.6, 6.0, 1.6, 0.85, [0.2, -0.1]),
        (-0.6, 6.9, 1.1, 0.65, [0.25, 0.2]),
        (0.4, 5.9, 0.8, 0.5, [0.2, -0.2]),
        (-2.3, 7.2, 0.7, 0.5, [-0.2, 0.15]),
    ] {
        mushroom(cfg, &mut gops, &[x, y], hh, rc, &ln, hhh);
    }
    for (x, y, r) in
        [(-9.6, -4.6, 0.9), (-8.4, -6.6, 0.6), (9.6, -3.4, 0.7), (4.6, 9.2, 0.75), (2.6, -6.2, 0.5), (8.6, 0.4, 0.55)]
    {
        gops.push(add(Ellipsoid(v(x, y, hhh - 0.1), v(r, r * 0.85, r * 0.6), rot(0.0, 0.0, x * 13.0)), 0.2));
    }
    let mut gf = Field::from_ops(&gops, cfg.vox(0.12), 0.8);
    gf.floor(hhh - 0.6);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&gf.to_solid()?).union(&m_body), &[("head_top", head_top)])
}
