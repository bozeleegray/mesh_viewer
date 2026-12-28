//! Wood Elf Ranger (#29), Medium, 25 mm base: a hooded wood-elf ranger at the low ready, left foot
//! leading, a recurve longbow held out in the left hand with an arrow nocked and drawn halfway by the
//! right hand at the chest, the arrow angled forward and down; the head turned sharply to its left,
//! listening.
use crate::bases::Style;
use crate::bases::base_dims;
use crate::bases::textured_base;
use crate::figure;
use crate::geom::modulo;
use crate::geom::{M3, V3, linspace, v};
use crate::kits::bow;
use crate::kits::garb;
use crate::kits::hood;
use crate::kits::human;
use crate::kits::hunter;
use crate::kits::monster::arms::Plate;
use crate::kits::outfit;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::prims::{Inter, Plane, Skirt};
use crate::kits::{bandit, biped, pose};
use crate::rng::Rng;
use crate::sdf::Prim;
use crate::sdf::bounds;
use crate::sdf::ops_bounds;
use crate::sdf::{Cone, Ellipsoid, Field, Ring, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::LazyLock;

const CROWN: f64 = 31.6;
static BOW_UP: LazyLock<V3> = LazyLock::new(|| v(0.12, -0.42, 0.9).unit());
static BOW_BACK: LazyLock<V3> = LazyLock::new(|| v(0.0, 0.9, 0.44).unit());
const GRIP: V3 = v(1.7, -5.0, 14.2);
const DRAW: f64 = 5.0;
fn pose(hh: f64) -> (Pose, f64, V3, V3, V3) {
    let s = 1.04;
    let g = hh - 0.15;
    let za = g + 1.35 * s;
    let bk = (*BOW_BACK - *BOW_UP * BOW_BACK.dot(*BOW_UP)).unit();
    let gg = v(GRIP[0], GRIP[1], hh + GRIP[2]);
    let nock = gg + bk * DRAW;
    let mut p = Pose {
        scale: s,
        head_scale: 1.1,
        pelvis: v(0.0, 1.0, 0.0),
        pelvis_rot: v(2.0, 0.0, -14.0),
        chest_rot: v(4.0, 0.0, -6.0),
        head_rot: v(-3.0, 0.0, 42.0),
        ankle: Sides(v(-2.3, 4.0, za + 0.1), v(2.7, -3.0, za)),
        toe: Sides(v(-0.5, -0.85, 0.0), v(0.25, -1.0, 0.0)),
        knee_pole: Sides(v(-0.2, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        hand: Sides(nock + bk * 1.05, gg),
        elbow_pole: Sides(v(-1.0, 0.5, -0.2), v(0.8, 0.3, -0.6)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(0.0, 1.0, hh + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p, g, gg, nock, bk)
}

/// Point on the hem of Skirt `cl` at angle th (0 = front, positive toward +X) and the outward normal.
pub fn cloak_hem(cl: &Skirt, th: f64) -> (V3, V3) {
    let depth = cl.z_top - cl.z_bot;
    let (amp, nf) = cl.folds;
    let r0 = 1.0 / ((th.sin() / cl.rx).powi(2) + (th.cos() / cl.ry).powi(2)).sqrt();
    let rc = r0 + cl.flare * depth + amp * (nf * th + 0.7).sin();
    let zb = cl.z_bot + cl.hem_amp * ((nf / 2.0).round_ties_even() * th + 1.3).sin();
    let a = th + cl.yaw.to_radians();
    let d = v(a.sin(), -a.cos(), 0.0);
    (v(cl.c[0], cl.c[1], 0.0) + d * rc + v(0.0, 0.0, zb), d)
}

/// Boiled-leather spaulders: two lames per shoulder covering only the top and outside of the upper arm,
/// the upper lapping over the lower, each with a proud, slightly flared lower edge (no ball shoulders).
pub fn spaulders(cfg: &Cfg, f: &mut Field, jt: &Joints, s: f64, rc: M3, _up_c: V3, _fwd_c: V3) {
    for sx in [-1.0, 1.0] {
        let (sh, el) = (jt.sh[sx], jt.elbow[sx]);
        let ax = (el - sh).unit();
        let out = (rc * v(sx * 1.0, 0.0, 0.35)).unit();
        let outp = (out - ax * out.dot(ax)).unit();
        for k in 0..2 {
            let t0 = (0.35 + 0.62 * k as f64) * s;
            let (c0, c1) = (sh + ax * t0 + outp * 0.1, sh + ax * (t0 + 0.85 * s) + outp * 0.1);
            let (r0, r1) = ((1.38 - 0.08 * k as f64) * s, (1.56 - 0.08 * k as f64) * s);
            f.add(Inter(Cone(c0, c1, r0, r1), Plane(sh - outp * 0.35 * s, (-outp).unit()), 0.04), cfg.pick(0.03, 0.06));
        }
    }
}

/// Drape folds down the sides of the hood and round the back and sides of the cowl (none on the chest
/// front, where the strap and jerkin are).
pub fn hood_folds(cfg: &Cfg, f: &mut Field, jt: &Joints) {
    let (hs, rr, s, rc) = (jt.hs, jt.rh, jt.s, jt.rc);
    let gw = cfg.pick(1.0, 1.35);
    let pp = |q: V3| jt.head + rr * (q * hs);
    for (sx, y0, w) in [(-1.0, -0.9, 1.0), (-1.0, 0.1, 0.8), (1.0, -0.8, 1.0), (1.0, 0.2, 0.8)] {
        let us = linspace(0.0, 1.0, 7).collect::<Vec<_>>();
        let cs = us.iter().copied().map(|u| pp(v(0.0, y0 + 1.9 * u, 1.1 - 2.5 * u))).collect::<Vec<_>>();
        let ds = us.iter().copied().map(|u| rr * v(sx, 0.1, 0.55 - 0.7 * u).unit()).collect::<Vec<_>>();
        let rays = cs.into_iter().zip(ds).collect::<Vec<_>>();
        outfit::fold_path(f, &rays, (0.07 * gw * w, 0.22 * gw * w), 0.25, true, 0.0, 6.0, 1.6);
    }
    let up_c = rc * v(0.0, 0.0, 1.0);
    let c0 = jt.neck + rc * (v(0.0, 0.3, 0.05) * s);
    for a in [-120.0_f64, -88.0, 92.0, 124.0, 158.0, -155.0, 180.0] {
        let ar = a.to_radians();
        let d = rc * v(ar.sin(), -ar.cos(), 0.0);
        let rays = linspace(0.75, -1.25, 5).map(|z| (c0 + up_c * z * s, (d - up_c * 0.35).unit())).collect::<Vec<_>>();
        outfit::fold_path(f, &rays, (0.1 * gw, 0.34 * gw), 0.2, true, 0.0, 7.0, 1.6);
    }
}

/// Leather quiver from b to the open mouth t with a stitched back seam, a stiffened rim, a bottom cap and
/// a carrying ring; seven arrows stand in it, their shafts fanning a little, each ending in a nock and three
/// parabolic vanes that read as fletching (not knobs).
pub fn quiver(cfg: &Cfg, f: &mut Field, b: V3, t: V3, r: f64, seed: u64) {
    let mut rng = Rng::new(seed + 9);
    let qa = (t - b).unit();
    let qu = qa.cross(v(0.2, 0.3, 1.0)).unit();
    let qv = qa.cross(qu);
    biped::tube(f, &[b, b + (t - b) * 0.5, t], &[r * 0.82, r * 0.92, r], 0.05, false);
    f.add(Sphere(b, r * 0.82), 0.1);
    f.add(Cone(t - qa * 0.5, t + qa * 0.08, r + 0.16, r + 0.2), 0.06); // stiffened rim
    f.add(Cone(b + qa * 0.15, b + qa * 0.7, r * 0.82 + 0.14, r * 0.82 + 0.14), 0.06); // bottom cap
    f.sub(Cone(t - qa * 1.4, t + qa * 0.6, r - 0.38, r - 0.38), 0.05); // open mouth
    if !cfg.fdm {
        for i in 0..9 {
            // stitched seam down the back
            let q = b + (t - b) * (0.12 + 0.09 * i as f64) + qv * (r * (0.86 + 0.14 * (0.12 + 0.09 * i as f64)) + 0.02);
            f.sub(Sphere(q, 0.09), 0.03);
        }
    }
    let shr = cfg.r_haft(0.3);
    let vt = cfg.pick(0.6, 0.55);
    for k in 0..7 {
        let ang = 2.0 * PI * k as f64 / 7.0 + rng.uniform(-0.25, 0.25);
        let off = (qu * ang.cos() + qv * ang.sin()) * (r - 0.55) * rng.uniform(0.35, 0.95);
        let d = (qa + off * 0.1 + rng.normal3(0.0, 0.04)).unit();
        let root = t - qa * 1.0 + off;
        let end = root + d * rng.uniform(3.4, 4.2);
        f.add(Cone(root, end, shr, shr), 0.04);
        f.add(Cone(end, end + d * 0.3, shr * 1.25, shr * 0.9), 0.03); // nock
        let sd = d.cross(qu).unit();
        let a0 = rng.uniform(0.0, 2.0 * PI / 3.0);
        let nv = cfg.choose(3, 2);
        for j in 0..nv {
            let a = a0 + 2.0 * PI * j as f64 / nv as f64;
            let rad = (qu * a.cos() + sd * a.sin()).unit();
            let mm = M3([d.cross(rad), d, rad]);
            let c = end - d * 0.95 + rad * (shr + 0.22);
            // a vane: long along the shaft, its outline cut to a soft parabola toward the nock
            f.add(Inter(Ellipsoid(c, v(vt / 2.0, 0.9, 0.42), mm), Plane(end - d * 0.98 + rad * 0.0, (-rad).unit()), 0.02), 0.03);
        }
    }
    // carrying ring and strap anchor near the mouth
    f.add(Ring(t - qa * 0.9 + qv * (r + 0.1), qu.unit(), 0.28, cfg.r_feature(0.09)), 0.02);
}

/// A leaf-shaped cloak brooch pinning the cowl at the left collarbone.
pub fn brooch(cfg: &Cfg, f: &mut Field, jt: &Joints, s: f64, rc: M3, up_c: V3, fwd_c: V3) {
    let Some(q) = f.surface_point(jt.neck + rc * (v(1.3, -0.4, -1.1) * s) - fwd_c * 3.0, fwd_c, 6.0) else { return };
    let nq = f.normal(q);
    let ax = nq.cross(up_c).unit();
    let up = ax.cross(nq);
    let leaf = vec![[-0.75, 0.0], [-0.25, 0.35], [0.35, 0.42], [0.8, 0.0], [0.35, -0.42], [-0.25, -0.35]];
    f.add(
        Plate::new(
            q + nq * 0.12,
            (up * 0.8 + ax * 0.6).unit(),
            nq.cross(up * 0.8 + ax * 0.6).unit(),
            &leaf,
            cfg.pick(0.35, 0.6),
            None,
            0.0,
            None,
            0.1,
        ),
        0.04,
    );
    if !cfg.fdm {
        f.sub(
            Cone(
                q + nq * 0.3 - (up * 0.8 + ax * 0.6).unit() * 0.55,
                q + nq * 0.3 + (up * 0.8 + ax * 0.6).unit() * 0.6,
                0.05,
                0.05,
            ),
            0.02,
        );
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 29;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.106, 0.11));
    let (p, g, gg, nock, bk) = pose(hh);
    let jt = p.solve();
    let (s, hs) = (jt.s, jt.hs);
    let (rp, rc, _) = (jt.rp, jt.rc, jt.rh);
    let pel = jt.pelvis;
    let _rng = Rng::new(seed);
    let pc = |q: V3| jt.chest + rc * (q * s);
    let up_c = rc * v(0.0, 0.0, 1.0);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    ops.extend(pose::torso(&jt, 0.0, 0.95));
    for sx in [-1.0, 1.0] {
        ops.extend(bandit::arm_ops(&jt, sx, 1.04, false));
        ops.extend(bandit::leg_ops(&jt, sx, 1.02));
        let (b, d) = bandit::boot_ops(cfg, &jt, sx, g, 0.66, false, 0.16);
        ops.extend(b);
        det.extend(d);
    }
    let (hb, hd) = bandit::head_ops(cfg, &jt, false, false, 0.84, 0.0, false);

    let (face, _) = hood::elf_face(cfg, &jt); // the long ears lie folded back under the hood
    let (hood, hood_det) = hood::hood_ops(cfg, &jt);
    let skirt = Skirt {
        flare: 0.17,
        open: (0.06, 0.22),
        folds: (0.14, 12.0),
        hem_amp: 0.12,
        vent: 0.14,
        yaw: -12.0,
        ..Skirt::new(v(pel[0], pel[1] - 0.15, 0.0), 3.05 * s, 2.3 * s, pel[2] + 0.9, pel[2] - 3.0 * s, cfg.pick(0.85, 1.1))
    };
    let z_sh = jt.chest[2] + 2.5 * s;
    // the cloak's top is narrow enough to tuck in under the hood's cowl, and flares out below it
    let cloak = Skirt {
        flare: 0.24,
        open: (1.35, 1.7),
        folds: (0.26, 13.0),
        hem_amp: 0.3,
        vent: 0.0,
        yaw: -20.0,
        ..Skirt::new(
            v(jt.chest[0], jt.chest[1] + 0.35, 0.0),
            3.65 * s,
            2.35 * s,
            z_sh - 0.7,
            jt.knee[1.0][2] - 1.2,
            cfg.pick(0.95, 1.45),
        )
    };
    // bow, arrow, hands
    let u = *BOW_UP;
    let bow = bow::bow_ops(cfg, gg, u, bk, 19.0, 1.05, nock);
    let rest = gg + u * 1.0 + u.cross(bk) * 0.55;
    let ad = (rest - nock).unit();
    let a_len = 9.4;
    let arrow = garb::arrow_ops(cfg, nock - ad * 0.1, ad, a_len, 0.95, false, seed, true, true);
    // bow hand: knuckled fingers wrapped round the grip, thumb on top; draw hand: a hooked three-finger
    // draw on the string (the kit fist, smaller and turned so the knuckles face out)
    let hand_l = human::grip_ops(cfg, gg, u, (-bk + v(0.6, 0.0, 0.0)).unit(), 0.62 * 1.05, s * 0.9, 1.0, 245.0, false);
    let (fb_r, fd_r) = pose::fist(cfg, nock + bk * 0.7 - u * 0.05, u, bk - v(0.45, 0.0, 0.0), s * 0.88);
    // quiver on the back, mouth over the right shoulder
    let (q_top, q_bot) = (pc(v(-2.1, 4.1, 3.4)), pc(v(1.7, 3.9, -3.3)));
    let quiver_box = Cone(q_bot, q_top + (q_top - q_bot).unit() * 4.5, 1.6, 1.6);
    let (mut lo, hi) = {
        let (lo, hi) = bounds([&ops, &det, &hb, &hood, &hand_l, &fb_r, &bow, &arrow].map(|q| ops_bounds(q)).into_iter().chain([
            skirt.bbox(),
            cloak.bbox(),
            quiver_box.bbox(),
        ]));
        {
            let (lo, hi) = (lo - V3::splat(1.4), hi + V3::splat(1.4));
            (lo.min(v(-r_top, -r_top, f64::MAX)), hi.max(v(r_top, r_top, f64::MIN)))
        }
    };
    lo[2] = lo[2].max(hh - 1.0);
    let mut f = Field::new(lo, hi, h);
    f.apply_each(&ops);
    f.apply_each(&det);
    f.add(skirt, 0.25);
    // layered leather: moulded chest piece, waist lames, shoulder lames
    f.add(Ellipsoid(pc(v(0.0, -0.55, 0.35)), v(3.15, 2.0, 2.35) * s, rc), 0.12);
    let mut border = Vec::new();
    for a in linspace(-80.0, 80.0, 15).map(f64::to_radians).collect::<Vec<_>>() {
        let o = pc(v(0.0, 0.3, 0.35));
        let dd = rc * v(a.sin() * 0.85, -1.0, a.cos() * 0.35 - 0.62);
        if let Some(q) = f.surface_point(o, dd.unit(), 6.0) {
            border.push(q);
        }
    }
    if !cfg.fdm {
        for q in border.iter().copied() {
            // stitches along the lower border of the chest piece
            f.sub(Sphere(q + f.normal(q) * 0.02, 0.1), 0.03);
        }
    }
    let up_p = rp * v(0.0, 0.0, 1.0);
    for (_, [zz, out]) in [[1.15, -0.06], [1.95, 0.04], [2.75, 0.14]].into_iter().enumerate() {
        // upper lames lap over the lower
        let wc = pel + rp * (v(0.0, 0.0, zz) * s);
        let ring = pose::surface_ring(&f, wc, up_p, rp * v(0.0, -1.0, 0.0), 40, out, 12.0, None);
        pose::add_strap(&mut f, &ring, wc, 0.95 * s, cfg.fdm_min(0.62, 0.9), true, 0.06, 2.5);
    }
    spaulders(cfg, &mut f, &jt, s, rc, up_c, fwd_c);
    garb::cloth_noise(&mut f, seed, 0.04, 1.3, &[(jt.head, 3.2 * hs), (gg, 2.4), (nock, 2.4)]);
    hunter::jerkin_details(cfg, &mut f, &jt);
    // cloak behind, leaf-edged hem
    f.add(&cloak, 0.3);
    let lt = cfg.pick(0.7, 1.3);
    let leaf =
        vec![[-0.7, 0.0], [-0.2, 0.42], [0.45, 0.52], [1.05, 0.3], [1.45, 0.0], [1.05, -0.3], [0.45, -0.52], [-0.2, -0.42]];
    for th in linspace(cloak.open.1 + 0.1, 2.0 * PI - cloak.open.1 - 0.1, 26) {
        let th = modulo(th + PI, 2.0 * PI) - PI;
        let (q, dn) = cloak_hem(&cloak, th);
        let tang = v(0.0, 0.0, 1.0).cross(dn);
        let down = (v(0.0, 0.0, -1.0) + dn * 0.12).unit();
        let c = q + dn * 0.12 + down * 0.15;
        let [la, lb] = cfg.choose([1.0, 1.0], [0.85, 1.4]); // FDM: blunter, broader leaves (no sub-mm tips)
        f.add(
            Plate::new(
                c,
                down,
                tang,
                &leaf.iter().copied().map(|[a, b]| [a * la, b * lb]).collect::<Vec<_>>(),
                lt,
                None,
                0.0,
                None,
                0.12,
            ),
            0.06,
        );
        if !cfg.fdm {
            let nrm = down.cross(tang);
            let nrm = if nrm.dot(dn) > 0.0 { nrm } else { -nrm };
            f.sub(Cone(c + down * 0.0 + nrm * lt * 0.5, c + down * 1.1 + nrm * lt * 0.5, 0.07, 0.07), 0.02); // midrib
        }
    }
    // quiver and its strap
    quiver(cfg, &mut f, q_bot, q_top, 1.05, seed);
    let ax = rc * v(-0.72, 0.0, 0.7).unit();
    let strap = pose::surface_ring(&f, jt.chest - up_c * 0.4 * s, ax, fwd_c, 48, 0.05, 10.0, None);
    let strap = strap.iter().copied().filter(|&q| (q - jt.chest).dot(fwd_c) > -0.5 * s).map(|q| q).collect::<Vec<_>>();
    pose::add_strap(&mut f, &strap, jt.chest, 0.85 * s, cfg.fdm_min(0.34, 1.0), false, 0.1, 2.5);
    // head and face, then the hood round it (deep brim, rolled hem, cowl over the shoulders, drape folds)
    f.apply_each(&hb);
    f.apply_each(&hd);
    f.apply_each(&face);
    f.apply_each(&hood);
    f.apply_each(&hood_det);
    hood::hood_hem(cfg, &mut f, &jt);
    hood_folds(cfg, &mut f, &jt);
    brooch(cfg, &mut f, &jt, s, rc, up_c, fwd_c);
    // hands, bow, arrow
    f.apply_each(&bow);
    f.apply_each(&arrow);
    f.apply_each(&hand_l);
    f.apply_each(&fb_r);
    f.apply_each(&fd_r);
    if !cfg.fdm {
        // a shooting glove's cuff on the draw hand
        let (wr, el) = (jt.wrist[-1.0], jt.elbow[-1.0]);
        let axf = (wr - el).unit();
        f.add(Cone(wr - axf * 0.55, wr + axf * 0.25, 0.68 * s, 0.6 * s), 0.1);
        f.sub(Ring(wr - axf * 0.4, axf.unit(), 0.7 * s, 0.06), 0.02);
    }
    f.floor(hh - 0.6);
    let m_body = f.to_solid()?;
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", jt.crown[2] - hh)])
}
