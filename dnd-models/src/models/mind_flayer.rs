//! Mind Flayer, Medium, 25 mm base: a tall, gaunt aberration in layered robes stands over the remains of an
//! Underdark adventurer, its left hand thrust up and forward, long fingers splayed, loosing a coiling psionic
//! vortex from the palm, its right hand cradling the skull of its last meal, the crown sawn away; the four tentacles of its
//! face writhe over its chest.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::common::mushroom_sized;
use crate::kits::parts::{Panel, membrane, polyline};
use crate::kits::pose::{Pose, Sides};
use crate::kits::undead::spline;
use crate::kits::{bones, claws, parts, pose};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Ring, Sphere, Tube, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Long alien hand: a narrow palm, three long knuckled fingers and an opposed thumb with short nails.
fn hand(cfg: &Cfg, ops: &mut Vec<Op>, wrist: V3, fwd: V3, palm_n: V3, s: f64, spread: f64, curl: f64) {
    let f = fwd.unit();
    let pn = palm_n.perp(f);
    let sd = pn.cross(f).unit();
    let bk = -pn;
    let mm = M3([sd, pn, f]);
    let pc = wrist + f * 0.8 * s;
    ops.push(add(Ellipsoid(pc, v(0.62, cfg.pick(0.32, 0.5), 0.95) * s, mm), 0.22));
    let r = cfg.pick(0.31, 0.5) * s;
    let tr = cfg.pick(0.12, 0.42);
    for a in [-1.0, 0.0, 1.0] {
        let (ca, sa) = ((a * spread).to_radians().cos(), (a * spread).to_radians().sin());
        let d = (f * ca + sd * sa).unit();
        let knk = pc + f * 0.8 * s + sd * a * 0.38 * s;
        ops.push(add(Cone(wrist + f * 0.15 * s + sd * a * 0.14 * s + bk * 0.2 * s, knk + bk * 0.2 * s, tr, tr), 0.1)); // tendon
        ops.push(add(Ellipsoid(knk + bk * 0.1 * s, v(0.24, 0.22, 0.26) * s, mm), 0.08)); // knuckle
        let ln = (1.2 - (if a != 0.0 { 0.12 } else { 0.0 })) * s;
        claws::digit(cfg, ops, knk, d, -sd, &[ln, ln * 0.8, ln * 0.62], r, curl, 0.28 * s, 20.0, bk);
    }
    let tb = pc - sd * 0.55 * s - f * 0.3 * s + pn * 0.12 * s;
    let td = (f * 0.55 - sd * 0.7 + pn * 0.45).unit();
    claws::digit(cfg, ops, tb, td, -sd, &[0.75 * s, 0.6 * s], r * 1.05, curl * 0.8, 0.22 * s, 20.0, (bk - sd * 0.5).perp(td));
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 4096;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.1, 0.106));
    let at_z = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let rr = |r: f64| cfg.r_feature(r).max(cfg.pick(0.0, 0.56));
    let pose = Pose {
        scale: 0.95,
        pelvis: v(0.0, 0.9, at_z(15.2)),
        pelvis_rot: v(0.0, 0.0, 4.0),
        chest_rot: v(7.0, 0.0, 6.0),
        head_rot: v(4.0, 0.0, -6.0),
        span_mul: 0.9,
        head_scale: 1.0,
        torso_mul: 1.05,
        leg_mul: 1.04,
        arm_mul: 1.08,
        ankle: Sides(v(-1.9, 1.6, at_z(1.5)), v(1.9, -0.6, at_z(1.5))),
        hand: Sides(v(-3.9, -3.4, at_z(14.6)), v(4.9, -4.4, at_z(20.6))),
        elbow_pole: Sides(v(-1.0, 0.6, -0.4), v(1.0, 0.4, -0.6)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let pp = |q: V3| jt.pelvis + jt.rp * (q * s);
    let pcc = |q: V3| jt.chest + jt.rc * (q * s);
    let ecc = |q: V3, r: V3, k: f64| add(Ellipsoid(pcc(q), r * s, jt.rc), k);
    // gaunt torso under a fitted bodice, layered shoulder lames
    // the bodice the back waist into the skirt
    let mut ops = vec![
        ecc(v(0.0, 0.1, 0.0), v(2.7, 1.9, 3.0), 0.0),
        ecc(v(0.0, 0.3, 1.9), v(3.5, 1.8, 1.45), 1.0),
        ecc(v(0.0, 0.05, 0.4), v(2.95, 2.1, 3.2), 0.6),
        ecc(v(0.0, 0.55, 0.5), v(2.9, 2.0, 2.8), 0.8),
        add(Cone(pp(v(0.0, 0.0, 2.8)), pp(v(0.0, 0.0, 0.6)), 2.35 * s, 2.45 * s), 0.6),
        add(Ellipsoid(pp(v(0.0, 0.0, 1.4)), v(2.3, 1.8, 2.6) * s, jt.rp), 1.0),
        add(Cone(pcc(v(0.0, 0.3, 2.4)), jt.neck + jt.rh * v(0.0, 0.1, 1.0), 0.8 * s, 0.62 * s), 0.4),
    ];
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 0.82, true));
    }
    // long robe in pipe folds, pooling on the ground
    for j in 0..18 {
        let a = 2.0 * PI * j as f64 / 18.0;
        let top = pp(v(2.2 * a.cos(), 1.7 * a.sin(), 1.0));
        let bot = v(4.2 * a.cos(), 0.8 + 4.0 * a.sin(), at_z(1.0));
        ops.push(add(Cone(top, bot, 0.62 * s, 0.98), 0.3));
    }
    ops.push(add(Cone(pp(v(0.0, 0.0, 1.4)), v(0.0, 0.8, at_z(1.2)), 2.3 * s, 3.8), 0.5));
    ops.push(add(Ellipsoid(v(0.0, 0.9, at_z(0.6)), v(4.8, 4.6, 0.85), M3::ID), 0.6)); // pooled hem
    for j in 0..9 {
        // a cloak from under the collar falling down the back in deep pipe folds to a trailing hem
        let t = j as f64 / 8.0 - 0.5;
        let top = pcc(v(5.4 * t, 1.75 - 1.2 * t * t, 2.1));
        let bot = v(9.6 * t, 4.9 - 3.4 * t * t + (if j % 2 == 1 { 0.35 } else { 0.0 }), at_z(0.75));
        ops.push(add(Cone(top, bot, 0.55 * s, if j % 2 == 1 { 0.95 } else { 0.75 }), 0.35));
    }
    let mut hops = Vec::new();
    // left hand thrust up and forward, palm out, fingers splayed; right hand palm-up, cupped under the skull
    let (wl, wrr) = (jt.wrist[1.0], jt.wrist[-1.0]);
    let fl = (jt.hand[1.0] - wl + v(0.0, 0.0, 0.6)).unit();
    hand(cfg, &mut hops, wl, fl, v(0.25, -1.0, -0.1), 1.05, 20.0, 10.0);
    let fr = (jt.hand[-1.0] - wrr + v(0.0, -0.2, 0.1)).unit();
    hand(cfg, &mut hops, wrr, fr, v(0.0, 0.0, 1.0), 1.05, 16.0, 32.0);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, at_z(33.0)), h);
    f.apply_ops(&ops);
    f.apply_each(&hops);
    // shoulder lames: three overlapping chitin-like plates a side, the lowest the widest
    for sx in [-1.0, 1.0] {
        let sh = jt.sh[sx];
        let out = (jt.rc * v(sx * 1.0, 0.0, 0.0)).unit();
        for i in 0..3 {
            let c = sh + out * (0.25 + 0.35 * i as f64) + v(0.0, 0.1, 0.55 - 0.62 * i as f64);
            let rl = jt.rc * rot(0.0, -sx * (18.0 + 14.0 * i as f64), 0.0);
            f.add(Ellipsoid(c, v(1.45 + 0.12 * i as f64, 1.6 + 0.1 * i as f64, cfg.pick(0.42, 0.6)) * s, rl), 0.12);
            // rolled lame edge
            f.add(
                Ring(c - rl * v(0.0, 0.0, 0.12), (rl * v(0.0, 0.0, 1.0)).unit(), (1.45 + 0.12 * i as f64) * s * 0.92, rr(0.2)),
                0.05,
            );
        }
    }
    // bell sleeves with a cuff band, open over the bare forearms
    for sx in [-1.0, 1.0] {
        let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
        let cuff = wr - (wr - el) * 0.35;
        f.add(Cone(el, cuff + v(0.0, 0.0, -0.35), 1.0 * s, 1.55), 0.4);
        f.add(Ellipsoid(el + (cuff - el) * 0.6 + v(0.0, 0.0, -0.8), v(1.05, 1.05, 1.15), M3::ID), 0.6);
        let fa = (wr - el).unit();
        for oo in [0.0_f64, 2.1, 4.2] {
            // folds down the sleeve
            let rd = fa.cross(v(oo.cos(), oo.sin(), 0.4)).unit();
            f.add(Cone(el + rd * 0.9 * s, cuff + rd * 1.25 + v(0.0, 0.0, -0.3), cfg.r_feature(0.3), cfg.r_feature(0.34)), 0.25);
        }
        f.add(Ring(cuff + v(0.0, 0.0, -0.35) - fa * 0.05, fa.unit(), 1.42, rr(0.24)), 0.06); // the cuff band
        f.add(Cone(el + (wr - el) * 0.2, wr, cfg.r_feature(0.48), cfg.r_feature(0.4)), 0.2); // lean forearm in the cuff
    }
    // the head: a bulbous, veined cranium, a noseless face, wide pupil-less eyes, a lamprey mouth
    let (hc, rh, hs) = (jt.head, jt.rh, jt.hs);
    let phh = |q: V3| hc + rh * (q * hs);
    let eh =
        |f: &mut Field, q: V3, r: V3, k: f64, rx: Option<M3>| f.add(Ellipsoid(phh(q), r * hs, rx.map_or(rh, |rx| rh * rx)), k);
    eh(&mut f, v(0.0, 0.6, 0.7), v(2.05, 2.45, 2.15), 0.0, None); // cranium
    eh(&mut f, v(0.0, 1.95, 1.35), v(1.8, 1.95, 1.75), 0.8, None); // the bulge swelling up and back
    eh(&mut f, v(0.0, -1.1, -0.35), v(1.5, 1.3, 1.75), 0.8, None); // temples and face
    eh(&mut f, v(0.0, -1.55, -1.7), v(1.0, 0.95, 1.0), 0.6, None); // the jaw narrowing to the tentacle hub
    // median forehead ridge
    f.add(Cone(phh(v(0.0, -1.95, 1.7)), phh(v(0.0, -2.3, 0.45)), cfg.r_feature(0.38), cfg.r_feature(0.3)), 0.45);
    for sx in [-1.0, 1.0] {
        // eyes: deep sockets, large smooth almond globes, heavy brows, lower-lid folds
        let ec = v(sx * 1.0, -1.85, 0.0);
        let ry = rot(0.0, sx * 14.0, -sx * 28.0);
        f.sub(Ellipsoid(phh(ec), v(0.75, 0.55, 0.5) * hs, rh * ry), 0.12);
        f.add(Ellipsoid(phh(v(ec[0], ec[1] + 0.12, ec[2])), v(0.64, 0.42, 0.4) * hs, rh * ry), 0.04);
        eh(&mut f, v(sx * 0.95, -1.98, 0.56), v(0.88, 0.36, 0.3), 0.18, Some(rot(0.0, sx * 12.0, -sx * 24.0))); // brow ridge
        // lower lid fold
        f.add(
            Cone(phh(v(sx * 0.45, -2.12, -0.42)), phh(v(sx * 1.55, -1.6, -0.3)), cfg.r_feature(0.28), cfg.r_feature(0.3)),
            0.12,
        );
        // cheek ridge
        f.add(Cone(phh(v(sx * 1.6, -1.0, -0.9)), phh(v(sx * 0.95, -1.95, -1.4)), cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.35);
    }
    // throat tendons
    for sx in [-1.0, 1.0] {
        f.add(Cone(phh(v(sx * 0.9, -0.6, -1.9)), pcc(v(sx * 0.9, -1.3, 2.7)), cfg.r_feature(0.3), cfg.r_feature(0.34)), 0.25);
    }
    // veins over the cranium and brain-like furrows (surface points first, before the relief moves the surface)
    let cc = phh(v(0.0, 0.9, 0.9));
    let (mut vein_paths, mut groove_paths) = (Vec::new(), Vec::new());
    let trace = |f: &Field, dirs: &[V3]| {
        let mut pts = Vec::new();
        for d in dirs.iter().copied() {
            if let Some(tp) = f.surface_point(cc, rh * d.unit(), 6.0) {
                pts.push((tp, rh * d.unit()));
            }
        }
        pts
    };
    for j in 0..5 {
        // veins from the brow and temples sweeping up and back over the crown, branching
        let x0 = -0.7 + 0.35 * j as f64 + rng.uniform(-0.05, 0.05);
        let mut dirs = Vec::new();
        for t in linspace(0.0, 1.0, 9) {
            let ell = (5.0 + 150.0 * t).to_radians();
            let wig = 0.12 * (7.0 * t + j as f64 * 1.7).sin();
            dirs.push(v(1.0_f64.copysign(x0) * (x0.abs() + 0.35 * t) * 0.9 + wig, -ell.cos(), ell.sin() * 0.95));
        }
        vein_paths.push(trace(&f, &dirs));
    }
    for sx in [-1.0, 1.0] {
        // temple veins round the sides
        let dirs = linspace(0.0, 1.0, 7)
            .map(|t| v(sx * 1.0, -0.6 + 0.2 * t, 0.1 + 0.6 * t + 0.08 * (9.0 * t).sin()))
            .collect::<Vec<_>>();
        vein_paths.push(trace(&f, &dirs));
    }
    if !cfg.fdm {
        let dirs = linspace(0.0, 1.0, 10).map(|t| v(0.0, -0.5 + 1.4 * t, 1.0 - 0.7 * t * t)).collect::<Vec<_>>();
        groove_paths.push(trace(&f, &dirs)); // median sulcus
        for sx in [-1.0, 1.0] {
            for j in 0..5 {
                // meandering sulci over the crown and occiput
                let y0 = 0.1 + 0.45 * j as f64;
                let dirs = linspace(0.0, 1.0, 8)
                    .map(|t| v(sx * (0.15 + 0.85 * t), y0 + 0.18 * (8.0 * t + j as f64).sin(), 1.0 - 0.6 * t))
                    .collect::<Vec<_>>();
                groove_paths.push(trace(&f, &dirs));
            }
        }
    }
    for pts in vein_paths.iter() {
        if pts.len() >= 3 {
            let qq = pts.iter().copied().map(|(p, n)| p - n * 0.2).collect::<Vec<_>>();
            f.add(Tube::new(&spline(&qq, 4), &vec![cfg.r_feature(0.3); spline(&qq, 4).len()], false), 0.07);
            if pts.len() >= 6 {
                // a branch off the middle
                let (p, n) = pts[pts.len() / 2];
                let bd = n.cross(pts[pts.len() / 2 + 1].0 - p).unit();
                f.add(Cone(p - n * 0.16, p + bd * 0.9 - n * 0.2, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.06);
            }
        }
    }
    for pts in groove_paths.iter() {
        if pts.len() >= 3 {
            let qq = spline(&pts.iter().copied().map(|(p, n)| p + n * 0.02).collect::<Vec<_>>(), 4);
            f.sub(Tube::new(&qq, &vec![0.18; qq.len()], false), 0.06);
        }
    }
    // lamprey mouth at the tentacle hub: a lipped ring of inward-hooked teeth
    let mc = phh(v(0.0, -2.35, -2.05));
    let maxx = (rh * v(0.0, -1.0, -0.55)).unit();
    f.sub(Sphere(mc + maxx * 0.1, 0.5 * hs), 0.1);
    f.add(Ring(mc, maxx.unit(), 0.55 * hs, rr(0.22)), 0.08);
    let e1 = maxx.cross(v(1.0, 0.0, 0.0)).unit();
    let e2 = maxx.cross(e1);
    if !cfg.fdm {
        for j in 0..8 {
            let a = 2.0 * PI * j as f64 / 8.0;
            let dv = e1 * a.cos() + e2 * a.sin();
            let q0 = mc + dv * 0.5 * hs - maxx * 0.05;
            f.add(Cone(q0, q0 - dv * 0.32 - maxx * 0.22, cfg.r_feature(0.15), cfg.tip(0.05)), 0.02);
        }
    }
    // four tentacles: the inner pair hanging and curling, the outer pair flaring and coiling
    let tent = vec![
        vec![
            v(-0.35, -2.35, -1.75),
            v(-0.5, -2.95, -3.1),
            v(-0.35, -3.05, -4.6),
            v(-0.65, -3.3, -5.9),
            v(-1.2, -3.75, -6.35),
            v(-1.45, -4.0, -5.85),
        ],
        vec![
            v(0.38, -2.35, -1.75),
            v(0.5, -3.0, -3.2),
            v(0.3, -3.2, -4.8),
            v(0.55, -3.55, -6.1),
            v(1.05, -4.05, -6.55),
            v(1.25, -4.4, -6.15),
        ],
        vec![
            v(-0.8, -2.1, -2.15),
            v(-1.65, -2.85, -2.95),
            v(-2.25, -3.65, -3.85),
            v(-2.1, -4.45, -4.65),
            v(-1.55, -4.85, -4.2),
            v(-1.45, -4.6, -3.55),
        ],
        vec![
            v(0.8, -2.1, -2.15),
            v(1.7, -2.95, -2.75),
            v(2.55, -3.75, -3.35),
            v(2.95, -4.55, -4.2),
            v(2.6, -5.0, -4.95),
            v(2.05, -4.75, -5.3),
        ],
    ];
    let (rt0, rt1) = (rr(0.6 * hs), rr(0.3));
    for path in tent.iter() {
        let qq = spline(&path.iter().copied().map(|q| phh(q)).collect::<Vec<_>>(), 6);
        let m = qq.len() - 1;
        let rs = (0..m + 1).map(|i| rt0 + (rt1 - rt0) * (i as f64 / m as f64).powf(0.85)).collect::<Vec<_>>();
        f.add(Tube::new(&qq, &rs, false), 0.18);
        if !cfg.fdm {
            // a row of suckers on the concave face
            for i in (4..m - 2).step_by(3) {
                let tt = (qq[i + 1] - qq[i - 1]).unit();
                let ccc = qq[i + 1] - qq[i] * 2.0 + qq[i - 1];
                let ccc = ccc - tt * ccc.dot(tt);
                let nrm = if ccc.len() > 0.0001 { ccc.unit() } else { (rh * v(0.0, 1.0, 0.0)).perp(tt).unit() };
                f.sub(Sphere(qq[i] + nrm * (rs[i] + 0.03), 0.15), 0.03);
            }
        }
    }
    // the tall flared collar: curved ribs behind the head, webbed, with a rolled hem and spiked tips
    let mut ribs = Vec::new();
    for j in 0..11 {
        let t = j as f64 / 10.0;
        let a = (15.0 + 150.0 * t).to_radians();
        let (ca, sa) = (a.cos(), a.sin());
        let b0 = pcc(v(2.6 * ca, 0.9 + 1.5 * sa, 2.55));
        let ht = 2.5 + 1.3 * (PI * t).sin();
        let b1 = b0 + v(0.6 * ca, 0.35 * sa, ht * 0.55);
        let b2 = b0 + v(1.35 * ca, 1.0 * sa, ht);
        ribs.push([b0, b1, b2]);
        f.apply_ops(&bones::bezier_tube(b0, b1, b2, rr(0.45), rr(0.36), 8, 0.12));
        let tip_d = (b2 - b1).unit();
        f.add(Cone(b2, b2 + tip_d * 0.9, rr(0.32), if !cfg.fdm { cfg.tip(0.12) } else { rr(0.3) }), 0.04); // rib spike
    }
    let bow = |b: [V3; 3]| [b[0], b[0] * 0.25 + b[1] * 0.5 + b[2] * 0.25, b[2]];
    for (r00, r1) in ribs.windows(2).map(|w| (w[0], w[1])) {
        f.apply_ops(&membrane(
            polyline(&bow(r00)),
            polyline(&bow(r1)),
            Panel { t: cfg.pick(0.82, 1.1), nu: 5, nv: 3, sag: 0.2, hint: v(0.0, 1.0, 0.0), ..Panel::default() },
        ));
        f.add(Cone(r00[2], r1[2], rr(0.36), rr(0.36)), 0.08); // rolled hem along the top
    }
    // girdle with a brooch bearing an eye-and-tentacle sigil; bodice neckline and drape folds
    f.add(Ring(pp(v(0.0, 0.0, 2.6)), (jt.rp * v(0.0, 0.0, 1.0)).unit(), 2.3 * s, cfg.r_feature(0.4)), 0.15);
    let bc = pp(v(0.0, -2.25, 2.6));
    let bfw = (jt.rp * v(0.0, -1.0, 0.0)).unit();
    f.add(Ellipsoid(bc, v(0.85, cfg.pick(0.32, 0.5), 0.85), jt.rp), 0.08);
    f.add(Ring(bc + bfw * 0.18, bfw.unit(), 0.7, rr(0.18)), 0.04); // brooch rim
    f.add(Sphere(bc + bfw * 0.3 + jt.rp * v(0.0, 0.0, 0.18), cfg.r_feature(0.3)), 0.03); // the sigil's eye
    if !cfg.fdm {
        for dx in [-0.3, -0.1, 0.1, 0.3] {
            let q = bc + bfw * 0.3 + jt.rp * v(dx * 0.6, 0.0, -0.1);
            // sigil tentacles
            f.add(Cone(q, q + jt.rp * v(dx * 0.8, 0.0, -0.45), cfg.r_feature(0.12), cfg.r_feature(0.1)), 0.02);
        }
    }
    for sx in [-1.0, 1.0] {
        // the high neckline edge
        f.add(Cone(pcc(v(sx * 1.0, -1.7, 2.7)), pcc(v(0.0, -2.15, 1.6)), cfg.r_feature(0.32), cfg.r_feature(0.32)), 0.08);
    }
    for x in [-1.6, -0.75, 0.8, 1.65] {
        // drape folds down the bodice
        f.add(Cone(pcc(v(x, -1.95, 1.0)), pp(v(x * 0.85, -1.95, 2.7)), cfg.r_feature(0.3), cfg.r_feature(0.34)), 0.3);
    }
    // the front tabard panel over the skirt, bordered by a raised band
    let (mut lefts, mut rights, mut mids) = (Vec::new(), Vec::new(), Vec::new());
    for zz in linspace(at_z(12.3), at_z(1.4), 7) {
        for (xs, acc) in [(-1.05, &mut lefts), (1.05, &mut rights), (0.0, &mut mids)] {
            let o = v(xs * (1.0 + 0.04 * (at_z(12.3) - zz)), 0.9, zz);
            if let Some(tp) = f.surface_point(o, v(0.0, -1.0, 0.0), 8.0) {
                acc.push(tp + v(0.0, -0.05, 0.0));
            }
        }
    }
    if lefts.len() == rights.len() && rights.len() == 7 {
        f.apply_ops(&membrane(
            polyline(&lefts),
            polyline(&rights),
            Panel { t: cfg.pick(0.85, 1.1), nu: 6, nv: 3, hint: v(0.0, -1.0, 0.0), ..Panel::default() },
        ));
        for edge in [&lefts, &rights] {
            f.add(
                Tube::new(
                    &spline(&edge.iter().copied().map(|p| p + v(0.0, -0.1, 0.0)).collect::<Vec<_>>(), 4),
                    &vec![rr(0.26); spline(&edge, 4).len()],
                    false,
                ),
                0.05,
            );
        }
        let q = lefts[lefts.len() - 1] + v(0.0, -0.1, 0.0);
        // band along the foot of the panel
        f.add(Cone(q, rights[rights.len() - 1] + v(0.0, -0.1, 0.0), rr(0.26), rr(0.26)), 0.05);
        for p0 in mids[1..mids.len() - 1].iter().copied() {
            // a column of glyphs down the panel
            if !cfg.fdm {
                f.add(Cuboid(p0 + v(0.0, -0.3, 0.0), v(0.38, 0.1, 0.3), 0.05, rot(0.0, rng.uniform(-30.0, 30.0), 0.0)), 0.03);
                f.add(Sphere(p0 + v(0.0, -0.3, -0.5), cfg.r_feature(0.15)), 0.02);
            }
        }
    }
    // an embroidered band of glyphs round the skirt
    for j in 0..26 {
        let a = 2.0 * PI * j as f64 / 26.0;
        let dv = v(a.cos(), a.sin(), 0.0);
        if dv[1] < -0.9 {
            continue; // behind the tabard
        }
        if let Some(tp) = f.surface_point(v(0.0, 0.9, at_z(3.6)), dv, 7.0) {
            let rot_ = rot(0.0, 0.0, a.to_degrees() + 90.0);
            // glyph
            f.add(
                Cuboid(
                    tp - dv * 0.08,
                    cfg.choose(v(0.32, 0.34, 0.4), v(0.5, 0.52, 0.55)),
                    0.08,
                    rot_ * rot(0.0, if j % 3 == 0 { 30.0 } else { if j % 3 == 1 { -20.0 } else { 0.0 } }, 0.0),
                ),
                0.04,
            );
            for dz in [0.75, -0.75] {
                // band edges
                f.add(
                    Cuboid(tp - dv * 0.08 + v(0.0, 0.0, dz), cfg.choose(v(0.42, 0.34, 0.3), v(0.5, 0.52, 0.52)), 0.06, rot_),
                    0.04,
                );
            }
        }
    }
    // the forward foot's three long toes under the hem
    let an = jt.ankle[1.0];
    if let Some(hem) = f.surface_point(v(an[0], an[1], at_z(0.45)), v(0.0, -1.0, 0.0), 8.0) {
        for a in [-1.0, 0.0, 1.0] {
            let d = v(0.32 * a, -1.0, -0.05).unit();
            let q0 = hem + v(0.45 * a, 0.9, 0.0);
            f.add(Cone(q0, hem + d * 1.15 + v(0.3 * a, 0.0, -0.05), cfg.r_feature(0.4), cfg.r_feature(0.33)), 0.12);
            f.add(Sphere(hem + d * 1.15 + v(0.3 * a, 0.0, -0.05), cfg.r_feature(0.34)), 0.05);
        }
    }
    // the psionic blast: a widening double helix coiling out of the raised palm, sparks at its front
    let pc = jt.wrist[1.0] + fl * 0.85 * 1.05;
    let ax = v(0.08, -1.0, 0.1).unit();
    let u = ax.cross(v(0.0, 0.0, 1.0)).unit();
    let vv = ax.cross(u);
    let start = pc + ax * 0.45;
    for ph in [0.0, PI] {
        let mut pts = Vec::new();
        for t in linspace(0.0, 1.0, 40) {
            let a = ph + 2.0 * PI * 1.5 * t;
            let rad = 0.3 + 1.9 * t.powf(0.8); // flares out faster, so the vortex reads from across a table
            pts.push(start + ax * 3.3 * t + (u * a.cos() + vv * a.sin()) * rad);
        }
        f.add(Tube::new(&pts, &linspace(0.0, 1.0, 40).map(|t| rr(0.44) * (0.8 + 0.4 * t)).collect::<Vec<_>>(), false), 0.08);
    }
    f.add(Cone(pc, start + ax * 0.6, rr(0.42), rr(0.36)), 0.15); // the core from the palm
    let front = start + ax * 3.3;
    for j in 0..6 {
        // sparks crackling off the helix front
        let a = 2.0 * PI * j as f64 / 6.0 + 0.3;
        let q = front + (u * a.cos() + vv * a.sin()) * 2.0;
        f.add(Cone(q, q + (ax + (u * a.cos() + vv * a.sin()) * 0.9).unit() * 0.7, rr(0.3), rr(0.28)), 0.03);
    }
    // clip to the base top and the base disk
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let tp = f.surface_point(hc, rh * v(0.0, 0.0, 1.0), 6.0).ok_or("no skin where tp belongs")?;
    let head_top = tp[2] - hh;
    let m_fig = f.to_solid()?;
    // the cradled skull, its crown sawn away
    let sk_c = jt.hand[-1.0] + v(0.15, -0.2, 1.1);
    let mut skull = parts::small_skull(cfg, sk_c, -25.0, -10.0, 0.0, 0.62, false, None);
    skull.push(sub(Sphere(sk_c + v(0.0, 0.0, 1.95), 1.15), 0.05)); // the crown sawn away
    let m_sk = Field::from_ops(&skull, cfg.vox(0.08), 0.6).to_solid()?;
    // Underdark floor: stalagmites, cave mushrooms, crystals, a fallen adventurer's remains
    let mut gops = Vec::new();
    for (c, ht, r0) in [([-8.4, 5.6], 6.2, 1.6), ([8.2, 6.4], 4.4, 1.25), ([-6.2, 8.4], 2.4, 0.8)] {
        let b = v(c[0], c[1], at_z(-0.2));
        let tip = b + v(0.3, 0.2, ht);
        gops.push(add(Cone(b, tip, r0, cfg.r_feature(0.32)), 0.3));
        gops.push(add(Ellipsoid(b + v(0.0, 0.0, 0.2), v(r0 * 1.4, r0 * 1.4, 0.5), M3::ID), 0.4)); // flowstone skirt
        for i in 1..4 {
            // growth rings
            let q = b + (tip - b) * (0.2 * i as f64);
            gops.push(add(Ring(q, (tip - b).unit(), r0 * (1.0 - 0.2 * i as f64) * 0.9, rr(0.12)), 0.1));
        }
    }
    for (c, sz, lean) in [
        ([-8.0, -4.6], 1.0, v(0.3, -0.2, 1.0)),
        ([-6.9, -6.2], 0.75, v(-0.2, -0.4, 1.0)),
        ([-9.2, -2.6], 0.65, v(-0.4, 0.2, 1.0)),
        ([-6.4, -3.4], 0.55, v(0.2, 0.3, 1.0)),
    ] {
        gops.extend(mushroom_sized(cfg, v(c[0], c[1], at_z(-0.1)), lean, sz * 1.6, 0.95, 1.2));
    }
    for (j, [dx, dy, ht, tl]) in
        [[0.0, 0.0, 3.4, 0.0], [0.9, 0.5, 2.4, 22.0], [-0.8, 0.6, 2.0, -25.0], [0.4, -0.8, 1.6, 15.0], [-0.5, -0.6, 1.3, -12.0]]
            .into_iter()
            .enumerate()
    {
        let c = v(8.4 + dx, -3.2 + dy, at_z(-0.2));
        let rc = rot(tl * 0.6, tl, j as f64 * 37.0);
        let up = rc * v(0.0, 0.0, 1.0);
        let w = cfg.pick(0.42, 0.55);
        gops.push(add(Cuboid(c + up * ht * 0.5, v(w, w * 0.85, ht * 0.5), 0.05, rc), 0.05)); // crystal prism
        gops.push(add(Cone(c + up * ht, c + up * (ht + 0.8), w * 1.05, cfg.choose(0.08, cfg.r_feature(0.3))), 0.02)); // point
    }
    let vsk = v(4.8, -7.6, at_z(1.15));
    gops.extend(parts::small_skull(cfg, vsk, -40.0, -25.0, 0.0, 0.72, false, None));
    gops.push(sub(Sphere(vsk + v(0.2, 0.5, 2.15), 1.25), 0.04)); // the crown broken open
    gops.push(sub(Ellipsoid(vsk + v(0.15, 0.4, 1.0), v(0.5, 0.5, 0.18), M3::ID), 0.04)); // the emptied brain pan
    let cap = v(7.8, -6.2, at_z(0.25));
    gops.push(add(Ellipsoid(cap, v(1.0, 0.85, 0.55), rot(12.0, 0.0, 20.0)), 0.05)); // the broken skull cap
    gops.extend(bones::bone(cfg, v(2.0, -9.6, at_z(0.4)), v(6.5, -10.0, at_z(0.4)), 0.36, 0.62));
    gops.extend(bones::bone(cfg, v(8.6, -1.0, at_z(0.4)), v(6.0, 1.2, at_z(0.4)), 0.34, 0.6));
    for j in 0..4 {
        // ribs
        let q = v(-1.2 + 0.7 * j as f64, -9.4 + 0.15 * j as f64, at_z(0.25));
        gops.push(add(Cone(q, q + v(0.5, -1.1, 0.25), rr(0.26), rr(0.24)), 0.05));
    }
    // a dropped shortsword: blade, fuller, crossguard, wrapped grip, pommel
    let sa = v(-1.0, -0.55, 0.0).unit();
    let sp = sa.cross(v(0.0, 0.0, 1.0)).unit();
    let rss = M3([sp, sa, v(0.0, 0.0, 1.0)]);
    let g0 = v(-2.2, -6.9, at_z(0.35));
    let bt = cfg.pick(0.6, 1.0);
    gops.push(add(Cuboid(g0 + sa * 2.6, v(0.5, 2.4, bt / 2.0), 0.05, rss), 0.02));
    gops.push(add(Cone(g0 + sa * 4.9, g0 + sa * 5.9, 0.5, cfg.r_feature(0.3)), 0.02)); // the point
    if !cfg.fdm {
        gops.push(sub(Cuboid(g0 + sa * 2.4 + v(0.0, 0.0, bt / 2.0), v(0.12, 1.8, 0.08), 0.04, rss), 0.02)); // fuller
    }
    gops.push(add(Cuboid(g0, v(1.4, 0.28, 0.32), 0.1, rss), 0.03)); // crossguard
    gops.push(add(Cone(g0 - sa * 0.2, g0 - sa * 1.6, rr(0.33), rr(0.33)), 0.03)); // grip
    if !cfg.fdm {
        for i in 0..4 {
            gops.push(add(Ring(g0 - sa * (0.45 + 0.3 * i as f64), sa.unit(), 0.33, 0.08), 0.02)); // wrap
        }
    }
    gops.push(add(Sphere(g0 - sa * 1.85, rr(0.45)), 0.03)); // pommel
    for _ in 0..14 {
        // pebbles and loose scree
        let a = rng.uniform(0.0, 2.0 * PI);
        let rad = rng.uniform(6.0, 10.4);
        let c = v(rad * a.cos(), rad * a.sin(), at_z(0.05));
        let rrr = rng.uniform(0.35, 0.6);
        gops.push(add(Ellipsoid(c, v(rrr * 1.3, rrr, rrr * 0.7), rot(0.0, 0.0, rng.uniform(0.0, 180.0))), 0.1));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.088), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig).union(&m_sk), &[("head_top", head_top)])
}
