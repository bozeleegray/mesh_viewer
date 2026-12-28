//! Dragonborn Paladin (#27), Medium, 25 mm base: a dragonborn paladin standing square in salute, a longsword
//! held vertically before the face in the right fist, a heater shield with a dragon emblem on the left forearm
//! at the side, the thick tail curving out from under the cloak to rest on the base.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, basis, frame, linspace, v};
use crate::geom::{UP, modulo};
use crate::kits::arms;
use crate::kits::common::arange;
use crate::kits::common::{capsule_weight, reorder};
use crate::kits::lizard::{self, Granules};
use crate::kits::monster::arms::Plate;
use crate::kits::monster::kobold::catmull;
use crate::kits::place::Union;
use crate::kits::pose::{Pose, Sides};
use crate::kits::prims::{Cloak, Disc, Skirt};
use crate::kits::prims::{Inter, Plane};
use crate::kits::{biped, bones, garb, human, outfit, pose};
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Ring, Sphere, add, bounds, ops_bounds};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const CROWN: f64 = 33.0;
const SWORD_UP: V3 = v(0.0, 0.06, 1.0);
const BLADE: f64 = 11.0;
const GRIP: f64 = 2.0;
const NECK_LIFT: f64 = 1.9;
const HEATER: [[f64; 2]; 9] =
    [[-3.3, 3.5], [3.3, 3.5], [3.3, 1.0], [2.95, -1.5], [2.0, -3.5], [0.0, -5.1], [-2.0, -3.5], [-2.95, -1.5], [-3.3, 1.0]];
const DRAGON: [[f64; 2]; 14] = [
    [1.5, 2.3],
    [0.55, 1.15],
    [-0.45, 1.35],
    [-1.55, 0.95],
    [-2.35, 0.35],
    [-2.5, -0.05],
    [-1.35, -0.15],
    [-2.15, -0.6],
    [-0.8, -1.05],
    [0.35, -0.8],
    [0.95, -2.4],
    [2.05, -2.6],
    [1.75, 0.2],
    [2.15, 1.35],
];
/// Ends and radius.
type Capsule = (V3, V3, f64);

fn pose(hh: f64) -> (Pose, f64) {
    let s = 1.06;
    let g = hh - 0.15;
    let za = g + 1.35 * s;
    let mut p = Pose {
        scale: s,
        pelvis: v(0.0, 0.75, 0.0),
        pelvis_rot: v(0.0, 0.0, -4.0),
        chest_rot: v(-2.0, 0.0, -4.0),
        head_rot: v(0.0, 0.0, 0.0),
        ankle: Sides(v(-2.3, 0.4, za), v(2.3, -1.2, za)),
        toe: Sides(v(-0.3, -0.95, 0.0), v(0.3, -0.95, 0.0)),
        knee_pole: Sides(v(-0.15, -1.0, 0.0), v(0.15, -1.0, 0.0)),
        hand: Sides(v(-0.9, -6.6, hh + 18.6), v(4.7, -2.4, hh + 12.8)),
        elbow_pole: Sides(v(-1.0, 0.2, -0.8), v(1.0, 0.4, -0.5)),
        ..Pose::default()
    };
    let j0 = p.solve();
    // the pelvis is placed for the human crown at CROWN - 1.0 so the legs reach the ground (raising the
    // whole figure for the lower lizard skull left the ankles floating above the feet); the head rides
    // up on a longer neck instead (NECK_LIFT in build)
    p.pelvis = v(0.0, 0.75, hh + CROWN - 1.0 - (j0.crown[2] - j0.pelvis[2]));
    (p, g)
}

/// Heater shield centred at c facing nrm: rolled rim and a raised dragon-head emblem.
fn heater_shield(cfg: &Cfg, f: &mut Field, c: V3, nrm: V3, up_hint: V3) -> (V3, V3) {
    let nrm = nrm.unit();
    let vv = (up_hint - nrm * up_hint.dot(nrm)).unit();
    let u = vv.cross(nrm);
    let t = cfg.pick(0.85, 1.2);
    f.add(Plate::new(c, u, vv, &HEATER, t, None, 0.0, None, 0.2), 0.0);
    let front = c + nrm * t / 2.0;
    let ww = |x: f64, y: f64, z: f64| front + u * x + vv * y + nrm * z;
    let mut rim = Vec::new();
    let pts = [&HEATER[..], &HEATER[..1]].concat();
    for ([x0, y0], [x1, y1]) in pts.windows(2).map(|w| (w[0], w[1])) {
        for tt in linspace(0.0, 1.0, 4 + 1).take(4) {
            let (x, y) = (x0 + (x1 - x0) * tt, y0 + (y1 - y0) * tt);
            rim.push(ww(x * 0.95, y * 0.95 - 0.08, 0.0));
        }
    }
    rim.push(rim[0]);
    biped::tube_even(f, &rim, (t * 0.5).max(cfg.r_feature(0.35)), 0.05, false);
    let et = cfg.pick(0.55, 0.9);
    f.add(Plate::new(ww(0.1, 0.0, et / 2.0 - 0.15), u, vv, &DRAGON, et, None, 0.0, None, 0.12), 0.04); // raised emblem
    f.sub(Sphere(ww(-1.1, 0.55, et - 0.1), cfg.pick(0.2, 0.3)), 0.03); // sunken eye
    if !cfg.fdm {
        f.sub(Cone(ww(-1.4, -0.35, et - 0.1), ww(0.1, -0.55, et - 0.1), 0.07, 0.07), 0.02); // mouth line
    }
    (u, vv)
}

/// Scales on the bare skin only: domed, overlapping-looking scales on the neck and the tail root
/// (each a dome raised toward its lower edge, so the rows read as shingled), fine granules on the head,
/// the hands and the tail tip. Weights in [0, 1]; zero leaves the surface untouched (armour, cloth).
pub fn scale_skin(cfg: &Cfg, f: &mut Field, big: &[Capsule], fine: &[Capsule], seed: u64) {
    let (sp_b, sp_f) = (cfg.pick(0.78, 1.1), cfg.pick(0.45, 0.85));
    let coarse = Granules::new(f, sp_b, 0.3, 0.6, 0.6, seed + 11);
    let small = Granules::new(f, sp_f, 0.38, 0.62, 0.5, seed + 12);
    f.ripple(0.4, |p| {
        let (wb, wf) = (capsule_weight(p, big), capsule_weight(p, fine));
        if wb <= 0.0 && wf <= 0.0 {
            return 0.0;
        }
        let (dome, off) = coarse.at(p, 0.22);
        let hb = 0.08 * dome * (1.0 + 0.5 * (-off[2] / (0.5 * sp_b)).clamp(-1.0, 1.0)) - 0.045;
        let hf = 0.06 * small.at(p, 0.25).0 - 0.03;
        -hb * (wb - wf).clamp(0.0, 1.0) - hf * wf
    });
}

/// Curved talons continuing the curl of each finger of a `grip_ops` hand round its grip (same frame
/// and finger spacing), hooking in over the haft. Returns ops.
fn talon_ops(cfg: &Cfg, c: V3, axis: V3, out: V3, rh: f64, s: f64, a1: f64) -> Vec<Op> {
    let (u, vv, w) = frame(axis, out);
    let nf = cfg.choose(4, 3);
    let rfg = cfg.pick(0.27, 0.5) * s.max(0.9);
    let sp = cfg.pick(0.52, 0.92) * s;
    let rr = rh + rfg * 0.92;
    let mut ops = Vec::new();
    for kf in 0..nf {
        let z = (kf as f64 - (nf as f64 - 1.0) / 2.0) * sp;
        let ln = 1.0 - 0.08 * (kf as f64 - (nf as f64 - 1.0) / 2.0 + 0.5).abs();
        let mut pts = Vec::new();
        for da in [0.0, 22.0, 40.0] {
            let a = (a1 * ln + da).to_radians();
            let r = rr + rfg * 0.25 - 0.004 * da;
            pts.push(c + w * z + (vv * a.cos() + u * a.sin()) * r);
        }
        let r0 = cfg.r_feature(rfg * 0.85);
        ops.push(add(Cone(pts[0], pts[1], r0, cfg.r_feature(rfg * 0.6)), 0.05));
        ops.push(add(Cone(pts[1], pts[2], cfg.r_feature(rfg * 0.6), cfg.tip(0.07)), 0.03));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 27;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.127, 0.129));
    let (p, g) = pose(hh);
    let jt = p.solve();
    let s = jt.s;
    let (rhh, rc, rp) = (jt.rh, jt.rc, jt.rp);
    let pel = jt.pelvis;
    let pcc = |q: V3| jt.chest + rc * (q * s);
    let up_c = rc * v(0.0, 0.0, 1.0);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    ops.extend(pose::torso(&jt, 0.0, 1.12));
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.12, false));
        ops.extend(pose::leg(&jt, sx, 1.1));
        let (b, ddd) = pose::boot_ops(&jt, sx, false, 0.45, g);
        ops.extend(b);
        det.extend(ddd);
    }
    // dragon head on a thick neck
    let hc = jt.head + rhh * v(0.0, 0.4, 0.3) + v(0.0, -0.15, NECK_LIFT);
    let h_r = rhh * M3([v(1.0, 0.0, 0.0), v(0.0, 0.08_f64.cos(), 0.08_f64.sin()), v(0.0, -0.08_f64.sin(), 0.08_f64.cos())]);
    let (hb, head_cap) = lizard::head_ops(hc, h_r);
    let ph = |q: V3| hc + h_r * q;
    let neck1 = hc + h_r * v(0.0, 1.2, -0.7);
    ops.push(add(Cone(jt.neck - up_c * 0.6, neck1, 1.75, 1.5), 0.8));
    ops.extend(hb);
    if cfg.fdm {
        // a deeper lower jaw: the kit's 0.8 mm jaw is under the FDM minimum
        ops.push(add(Ellipsoid(ph(v(0.0, -1.6, -0.95)), v(0.9, 2.4, 0.62), h_r), 0.2));
    }
    let zt = pel[2] + 1.0 * s;
    let z_sh = jt.chest[2] + 2.6 * s;
    let cloak = Cloak(Skirt {
        flare: 0.13,
        open: (1.4, 1.6),
        folds: (0.5, 12.0),
        hem_amp: 0.22,
        vent: 0.0,
        yaw: 4.0,
        ..Skirt::new(v(pel[0] - 0.1, pel[1] + 1.2, 0.0), 4.1 * s, 2.95 * s, z_sh, g + 2.3, cfg.pick(0.95, 1.5))
    });
    let (rh, lh) = (jt.hand[-1.0], jt.hand[1.0]);
    let sax_up = SWORD_UP.unit();
    let r_out = (v(-0.3, -1.0, 0.0) - sax_up * v(-0.3, -1.0, 0.0).dot(sax_up)).unit();
    let fb_r = human::grip_ops(cfg, rh, sax_up, r_out, cfg.r_haft(0.45), s * 1.12, 1.0, 245.0, false);
    let fd_r = talon_ops(cfg, rh, sax_up, r_out, cfg.r_haft(0.45), s * 1.12, 245.0);
    let sh_n = v(0.75, -1.0, 0.0).unit();
    let l_ax = v(0.05, 0.1, 1.0).unit();
    let l_out = sh_n.cross(v(0.0, 0.0, 1.0)).unit() * -1.0;
    let l_out = (l_out - l_ax * l_out.dot(l_ax)).unit();
    let fb_l = human::grip_ops(cfg, lh, l_ax, l_out, 0.4, s * 1.12, 1.0, 245.0, false);
    let fd_l = talon_ops(cfg, lh, l_ax, l_out, 0.4, s * 1.12, 245.0);
    // tail control points (from the small of the back, round to the figure's left on the base)
    let t0 = pel + rp * (v(0.0, 2.0, -0.2) * s);
    let tail = catmull(
        &[
            t0,
            v(0.3, 4.6, hh + 7.6),
            v(1.2, 6.9, hh + 3.0),
            v(3.4, 8.1, hh + 1.35),
            v(6.0, 7.2, hh + 1.0),
            v(7.9, 4.8, hh + 0.85),
        ],
        5,
    );
    let n_t = tail.len();
    let tr = (0..n_t).map(|i| (1.75 * (1.0 - i as f64 / (n_t as f64 - 1.0)).powf(0.8)).max(cfg.r_haft(0.5))).collect::<Vec<_>>();
    for i in 0..n_t - 1 {
        ops.push(add(Cone(tail[i], tail[i + 1], tr[i], tr[i + 1]), if i < 3 { 0.6 } else { 0.15 }));
    }
    let (mut lo, mut hi) = {
        let (lo, hi) = bounds([ops_bounds(&ops), cloak.bbox(), ops_bounds(&fb_r), ops_bounds(&fb_l)]);
        {
            let (lo, hi) = (lo - V3::splat(1.4), hi + V3::splat(1.4));
            (lo.min(v(-r_top, -r_top, f64::MAX)), hi.max(v(r_top, r_top, f64::MIN)))
        }
    };
    lo[2] = lo[2].max(hh - 1.0);
    hi[2] = hi[2].max(rh[2] + BLADE + 4.5).max(hc[2] + 4.5);
    let mut f = Field::new(lo, hi, h);
    f.apply_each(&ops);
    f.apply_each(&det);
    f.apply_each(&fb_r);
    f.apply_each(&fd_r);
    f.apply_each(&fb_l);
    f.apply_each(&fd_l);
    // graded scales on the head, neck, hands and tail only
    let big = [(jt.neck - up_c * 1.2, neck1, 2.3), (tail[0], tail[n_t / 2], 2.0)];
    let fine = [head_cap, (tail[n_t / 2], tail[tail.len() - 1], 1.4)];
    scale_skin(cfg, &mut f, &big, &fine, seed);
    lizard::head_details(cfg, &mut f, hc, h_r);
    // horns swept back from the skull table and a frill of spines behind the jaw
    for sx in [-1.0, 1.0] {
        f.apply_each(&bones::bezier_tube(
            ph(v(sx * 0.85, 1.2, 0.95)),
            ph(v(sx * 1.25, 2.6, 1.55)),
            ph(v(sx * 1.45, 3.9, 2.45)),
            cfg.r_feature(0.5),
            cfg.r_feature(0.3),
            10,
            0.12,
        ));
        for (a, b, r0) in [
            (v(1.45, 1.0, -0.35), v(2.0, 2.7, -0.15), 0.36),
            (v(1.3, 1.2, -0.95), v(1.75, 2.75, -1.25), 0.32),
            (v(1.05, 1.3, -1.45), v(1.35, 2.6, -2.0), 0.3),
        ] {
            f.add(
                Cone(ph(v(sx * a[0], a[1], a[2])), ph(v(sx * b[0], b[1], b[2])), cfg.r_feature(r0 + 0.04), cfg.r_feature(0.28)),
                0.1,
            );
        }
    }
    // tail ridge scales
    for i in 1..n_t - 2 {
        let q = tail[i];
        let tg = (tail[i + 1] - tail[i - 1]).unit();
        let upv = (v(0.0, 0.0, 1.0) - tg * tg[2]).unit();
        let r = tr[i];
        let hgt = 0.3 + 0.4 * r;
        let base_p = q + upv * (r * 0.8);
        f.add(
            Cone(base_p - tg * 0.1, base_p + upv * hgt + tg * 0.35 * hgt, cfg.r_feature(0.38 + 0.12 * r), cfg.r_feature(0.26)),
            0.1,
        );
    }
    // breastplate grown over the torso, sleeveless at the shoulders
    let arms = [-1.0, 1.0].into_iter().map(|sx| (jt.sh[sx], jt.elbow[sx])).collect::<Vec<_>>();
    let neck_c = jt.neck;
    let bp_region = |p: V3| {
        let d = (zt + 0.9 - p[2]).max(1.5 * s - ((p[0] - neck_c[0]).powi(2) + (p[1] - neck_c[1]).powi(2)).sqrt());
        d.max(p[2] - (neck_c[2] - 0.4)) // stop below the neck: the jaw overhangs the chest
    };
    let taper = |p: V3| {
        let mut w = 1.0_f64;
        for (c, e) in arms.iter().copied() {
            let ab = e - c;
            let tt = (((p[0] - c[0]) * ab[0] + (p[1] - c[1]) * ab[1] + (p[2] - c[2]) * ab[2]) / ab.dot(ab)).clamp(-0.3, 1.0);
            let dd =
                ((p[0] - c[0] - ab[0] * tt).powi(2) + (p[1] - c[1] - ab[1] * tt).powi(2) + (p[2] - c[2] - ab[2] * tt).powi(2))
                    .sqrt();
            w = w.min(((dd - 1.9 * s) / 0.8).clamp(0.0, 1.0));
        }
        w
    };
    let slo = v(pel[0] - 7.0, pel[1] - 7.0, zt);
    let shi = v(pel[0] + 7.0, pel[1] + 7.0, jt.neck[2] - 0.2);
    outfit::feathered_panel(&mut f, |p: V3| cfg.pick(0.5, 0.65) * taper(p), bp_region, slo, shi, 0.06);
    let med = linspace(-2.6, 2.0, 8).map(|z| f.surface_point(pcc(v(0.0, 0.2, z)), fwd_c, 6.0)).collect::<Vec<_>>();
    let med = med.into_iter().flatten().collect::<Vec<_>>();
    outfit::ridge_line(&mut f, &med, cfg.r_feature(0.25), 0.1, 1.8); // medial ridge
    let wz = v(pel[0], pel[1], zt + 1.0);
    let trim = pose::surface_ring(&f, wz, rp * v(0.0, 0.0, 1.0), rp * v(0.0, -1.0, 0.0), 44, 0.05, 12.0, None);
    biped::tube_even(&mut f, &[&trim[..], &trim[..1]].concat(), cfg.r_feature(0.3), 0.08, false); // rolled trim at the waist
    if !cfg.fdm {
        // engraved line above it
        let eng =
            pose::surface_ring(&f, wz + v(0.0, 0.0, 0.75), rp * v(0.0, 0.0, 1.0), rp * v(0.0, -1.0, 0.0), 44, 0.0, 12.0, None);
        outfit::groove_line(&mut f, &[&eng[..], &eng[..1]].concat(), 0.07, 0.03, 0.02, 1.6);
    }
    // gorget: two lames round the base of the neck, the upper one engraved
    for (dz, r) in [(0.55, 2.35), (1.25, 2.0)] {
        let c0 = jt.neck - up_c * (1.6 - dz);
        let hl = cfg.pick(0.35, 0.6); // FDM: taller lames, so the flange over the neck is >= 1.0 mm
        f.add(Cone(c0 - up_c * hl, c0 + up_c * hl, r * s, (r - 0.2) * s), 0.08);
        f.add(Ring(c0 + up_c * hl, up_c.unit(), (r - 0.2) * s, cfg.r_feature(0.18)), 0.04);
    }
    // belt and tabard
    let belt =
        pose::surface_ring(&f, v(pel[0], pel[1], zt + 0.35), rp * v(0.0, 0.0, 1.0), rp * v(0.0, -1.0, 0.0), 44, 0.1, 7.0, None);
    pose::add_strap(
        &mut f,
        &belt,
        v(pel[0], pel[1], zt + 0.35),
        cfg.fdm_min(0.75 * s, 1.3),
        cfg.fdm_min(0.42, 1.0),
        true,
        0.1,
        2.5,
    );
    if let Some(front) = belt.iter().copied().min_by(|a, b| a.dot(rp.0[1]).total_cmp(&b.dot(rp.0[1]))) {
        let nq = f.normal(front);
        let uu = v(0.0, 0.0, 1.0).cross(nq).unit();
        let mb = M3([uu, nq.cross(uu), nq]);
        f.add(Cuboid(front + nq * 0.22, v(0.62, 0.55, cfg.fdm_min(0.2, 0.5)), 0.12, mb), 0.05);
        f.sub(Cuboid(front + nq * 0.44, v(0.38, 0.3, 0.2), 0.06, mb), 0.03);
    }
    let kz = jt.knee[1.0][2] - 1.6;
    let ttt = cfg.pick(0.8, 1.35);
    let qf = f.surface_point(v(pel[0], pel[1], zt), v(0.0, -1.0, 0.0), 7.0);
    let qb = f.surface_point(v(pel[0], pel[1], zt), v(0.0, 1.0, 0.0), 7.0);
    let yf = qf.map_or(pel[1] - 3.0, |qf| qf[1]);
    let yb = qb.map_or(pel[1] + 3.0, |qb| qb[1]);
    let tab_f = garb::Drape::new(pel[0], (1.75, 2.0), (yf - 0.35, yf - 0.95), (zt + 0.2, kz), ttt, seed + 40, (2.1, 0.42, 0.3));
    let tab_b =
        garb::Drape::new(pel[0], (1.85, 2.1), (yb + 0.35, yb + 1.2), (zt + 0.2, kz + 0.6), ttt, seed + 41, (2.1, 0.42, 1.4));
    f.add(tab_f, 0.1);
    f.add(tab_b, 0.1);
    let bc = v(pel[0], yf - 0.6, zt - 3.0);
    let q = f.surface_point(bc + v(0.0, 2.0, 0.0), v(0.0, -1.0, 0.0), 4.0);
    if let Some(q) = q {
        // raised diamond badge on the front panel
        let nq = f.normal(q);
        let md = M3([(v(1.0, 0.0, 0.0) - nq * nq[0]).unit(), v(0.0, 0.0, 1.0), nq])
            * M3([v((PI / 4.0).cos(), (PI / 4.0).sin(), 0.0), v(-(PI / 4.0).sin(), (PI / 4.0).cos(), 0.0), v(0.0, 0.0, 1.0)]);
        f.add(Cuboid(q + nq * 0.05, v(0.75, 0.75, cfg.fdm_min(0.2, 0.45)), 0.08, md), 0.04);
    }
    garb::cloth_noise(&mut f, seed, 0.03, 1.3, &[(hc, 4.5), (rh, 2.0), (lh, 2.0), (jt.chest, 4.5)]);
    // cloak behind, from the shoulders; clasps
    f.add(&cloak, 0.3);
    // the cloak's top drapes over the shoulders and closes round the back of the neck: a sloping yoke from
    // the skirt's top edge up behind the gorget, a soft rolled collar, folds fanning from the collar
    let yc = v(pel[0] - 0.1, pel[1] + 1.2, z_sh);
    let nk = jt.neck;
    let yoke = Union(
        vec![
            Box::new(Ellipsoid(yc, v(4.1 * s + 0.8, 2.95 * s + 0.8, 1.9 * s), basis(v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)))),
            Box::new(Ellipsoid(nk - up_c * 0.3 * s + fwd_c * 0.05 * s, v(2.4, 2.2, 2.45) * s, rc)),
        ],
        1.5 * s,
    );
    let behind = Plane(nk + fwd_c * 0.1 * s, fwd_c.unit());
    f.add(Inter(Inter(yoke, behind, 0.4), Plane(v(0.0, 0.0, z_sh - 0.3), v(0.0, 0.0, -1.0).unit()), 0.3), 1.1);
    let mut col = Vec::new();
    for a in linspace(-1.5, 1.5, 13) {
        let d = (-fwd_c * a.cos() + rc * v(1.0, 0.0, 0.0) * a.sin()).unit();
        if let Some(q) = f.surface_point(nk + up_c * (1.0 * s - 0.45 * a.abs()), d, 6.0) {
            col.push(q);
        }
    }
    let cr = cfg.pick(0.5, 0.62) * s;
    for (i, (aa, bb)) in col.windows(2).map(|w| (w[0], w[1])).enumerate() {
        if (bb - aa).len() < 2.0 {
            // the collar thins out where it tucks under the pauldrons
            let ra = cr * (0.45 + 0.55 * (i as f64).min(col.len() as f64 - 1.0 - i as f64) / 2.0).min(1.0);
            let rb = cr * (0.45 + 0.55 * (i as f64 + 1.0).min(col.len() as f64 - 2.0 - i as f64) / 2.0).min(1.0);
            f.add(Cone(aa, bb, ra, rb), 0.3);
        }
    }
    let mut hem = Vec::new(); // rolled hem following the folds
    for a in arange(-180.0, 181.0, 10.0).map(f64::to_radians).collect::<Vec<_>>() {
        let th = modulo(a - cloak.0.yaw.to_radians() + PI, 2.0 * PI) - PI;
        if th.abs() < cloak.0.open.1 + 0.03 {
            continue;
        }
        let d = v(a.sin(), -a.cos(), 0.0);
        let zh = cloak.hem(th) + 0.35;
        if let Some(q) = f.surface_point(v(pel[0] - 0.1, pel[1] + 1.1, zh), d, 10.0) {
            hem.push(q);
        }
    }
    for (aa, bb) in hem.windows(2).map(|w| (w[0], w[1])) {
        if (bb - aa).len() < 2.5 {
            f.add(Cone(aa, bb, cfg.pick(0.55, 0.8), cfg.pick(0.55, 0.8)), 0.25);
        }
    }
    let ends = if col.len() > 1 { vec![col[0], col[col.len() - 1]] } else { vec![] };
    for e in ends {
        // clasps where it fastens at each shoulder
        if let Some(q) = f.surface_point(e - fwd_c * 1.5 + up_c * 0.3, fwd_c + up_c * 0.6, 4.0) {
            let nq = f.normal(q);
            f.add(Disc(q + nq * 0.2, nq, 0.75, cfg.pick(0.225, 0.4), 0.15), 0.05);
            f.add(Sphere(q + nq * 0.4, 0.42), 0.05);
        }
    }
    // pauldrons, vambrace cuffs, cuisses, poleyns, greaves, sabatons
    let pt = cfg.pick(0.02, 0.06); // near-hard unions keep the plate steps crisp
    for sx in [-1.0, 1.0] {
        let (sh, el) = (jt.sh[sx], jt.elbow[sx]);
        let ax = (el - sh).unit();
        let out = (rc * v(sx * 1.0, 0.0, 0.45)).unit();
        let outp = (out - ax * out.dot(ax)).unit();
        let dc = sh + out * 0.3 * s + up_c * 0.25;
        // pauldron: a flatter cap cut square at its lower edge and four lames over the top and outside of
        // the arm, each flaring to a proud lower edge that overlaps the next (no dome and stacked rings)
        let cap = Ellipsoid(dc, v(2.15, 2.2, 1.15) * s, basis(out, fwd_c));
        f.add(Inter(cap, Plane(sh + ax * 1.05 * s, ax.unit()), 0.05), 0.12);
        if !cfg.fdm {
            let mut rim = Vec::new();
            for aa in linspace(-1.35, 1.35, 11) {
                let d = (outp * aa.cos() + ax.cross(outp) * aa.sin()).unit();
                if let Some(q) = f.surface_point(sh + ax * 0.92 * s, d, 4.0) {
                    rim.push(q);
                }
            }
            let rim = rim.iter().copied().filter(|&q| ((q - sh).dot(ax) - 0.92 * s).abs() < 0.5).map(|q| q).collect::<Vec<_>>();
            for (q0, q1) in rim.windows(2).map(|w| (w[0], w[1])) {
                if (q1 - q0).len() < 1.2 {
                    f.add(Cone(q0, q1, 0.13, 0.13), 0.04);
                }
            }
        }
        for kk in 0..4 {
            let t0 = (0.95 + 0.56 * kk as f64) * s;
            let (c0, c1) = (sh + ax * t0 + outp * 0.12, sh + ax * (t0 + 0.72 * s) + outp * 0.12);
            let (r0, r1) = ((1.52 - 0.09 * kk as f64) * s, (1.72 - 0.09 * kk as f64) * s);
            f.add(Inter(Cone(c0, c1, r0, r1), Plane(sh - outp * 0.55 * s, (-outp).unit()), 0.04), pt);
            for aa in [-1.15_f64, 1.15] {
                // rivets near the front and back ends of each lame
                let d = (outp * aa.cos() + ax.cross(outp) * aa.sin()).unit();
                if let Some(q) = f.surface_point(c0 + (c1 - c0) * 0.5, d, 3.0) {
                    if !cfg.fdm {
                        f.add(Sphere(q, 0.09), 0.02);
                    }
                }
            }
        }
        let wr = jt.wrist[sx];
        let axf = (wr - el).unit();
        f.add(Cone(el + axf * 0.6, wr + axf * 0.1, 1.15 * s, 0.95 * s), 0.08); // vambrace
        f.add(Ring(wr + axf * 0.05, axf.unit(), 0.93 * s, cfg.r_feature(0.18)), 0.03);
        if !cfg.fdm {
            // elbow cop: a small rounded plate over the point of the elbow
            let eo = (el - (sh + (wr - sh) * 0.5)).unit();
            f.add(Ellipsoid(el + eo * 0.55 * s, v(0.8, 0.8, 0.42) * s, basis(eo, axf)), 0.1);
        }
        let (hp, kn, an) = (jt.hip[sx], jt.knee[sx], jt.ankle[sx]);
        let kfw = v(jt.toe[sx][0], jt.toe[sx][1], 0.0).unit();
        let side_k = kfw.cross(v(0.0, 0.0, 1.0));
        let th_ax = (kn - hp).unit();
        // cuisse: a plate shell over the front and outside of the thigh, its lower edge rolled above the knee
        let cf = (kfw * 0.85 - side_k * sx * 0.55).unit();
        let (ca, cb) = (hp + (kn - hp) * 0.18, kn - th_ax * 0.55 * s);
        let cuisse = Inter(Cone(ca, cb, 1.72 * s, 1.42 * s), Plane(ca + (cb - ca) * 0.5 - cf * 0.15 * s, (-cf).unit()), 0.15);
        f.add(cuisse, pt);
        f.add(Inter(Ring(cb, th_ax.unit(), 1.42 * s, cfg.r_feature(0.16)), Plane(cb - cf * 0.25 * s, (-cf).unit()), 0.05), 0.03);
        // poleyn
        f.add(Ellipsoid(kn + kfw * 0.62 * s, v(1.15, 0.65, 1.15) * s, reorder(basis(kfw, UP), [0, 2, 1])), 0.15);
        f.add(Ring(kn + kfw * 0.75 * s, kfw.unit(), 0.95 * s, cfg.r_feature(0.16)), 0.04);
        f.add(Ellipsoid(kn + kfw * 0.2 * s - side_k * sx * 0.85 * s, v(0.45, 0.8, 0.8) * s, M3::ID), 0.2); // side wing
        let sh_ax = (an - kn).unit();
        let (g0, g1) = (kn + sh_ax * 0.95, an - sh_ax * 0.1);
        f.add(Cone(g0, g1, 1.28 * s, 1.0 * s), 0.12); // greave, a smooth closed tube
        f.add(Ring(g1, sh_ax.unit(), 0.98 * s, cfg.r_feature(0.14)), 0.03); // rolled lower edge over the instep
        // sabatons: four overlapping lames stepping down from the ankle to the toe cap
        for j in 0..4 {
            let x = (0.3 + 0.58 * j as f64) * s;
            let Some(top) = f.surface_point(v(an[0], an[1], g + 0.55) + kfw * x, v(0.0, 0.0, 1.0), 1.9 * s) else { continue };
            let nrm = (kfw * (0.35 + 0.2 * j as f64) + v(0.0, 0.0, 1.0)).unit();
            let c0 = top + nrm * cfg.pick(0.0, 0.08) + kfw * 0.15 * s;
            f.add(
                Ellipsoid(
                    c0,
                    v(1.08 - 0.07 * j as f64, 0.62, cfg.pick(0.26, 0.5)).zip(v(s, s, 1.0), |a, b| a * b),
                    reorder(basis(nrm, side_k), [1, 0, 2]),
                ),
                pt,
            );
        }
    }
    // longsword in salute, ornate guard
    let tip = rh + sax_up * (BLADE + 0.9 + GRIP / 2.0);
    let (gg, _, _) = arms::longsword(cfg, &mut f, tip, -sax_up, v(0.0, -1.0, 0.0), BLADE, GRIP, None, None);
    let nn = (v(0.0, -1.0, 0.0) - sax_up * v(0.0, -1.0, 0.0).dot(sax_up)).unit();
    let wd = nn.cross(-sax_up);
    for sg in [-1.0, 1.0] {
        // swept wing tips on the quillons
        let e = gg - sax_up * (0.55 - 0.08 * 7.84) + wd * sg * 2.8;
        f.add(Cone(e, e + wd * sg * 0.35 - sax_up * 0.8, cfg.r_feature(0.34), cfg.r_feature(0.26)), 0.05);
    }
    // langet
    f.add(
        Plate::new(
            gg - sax_up * 0.75,
            -sax_up,
            wd,
            &[[0.0, -0.42], [1.25, 0.0], [0.0, 0.42]],
            cfg.pick(0.85, 1.25),
            None,
            0.0,
            None,
            0.12,
        ),
        0.05,
    );
    // heater shield on the left forearm
    let (el, wr) = (jt.elbow[1.0], jt.wrist[1.0]);
    let fa = el + (wr - el) * 0.55;
    let t_s = cfg.pick(0.85, 1.2);
    let sc_c = fa + sh_n * (1.1 * s + t_s / 2.0 + 0.25) + v(0.0, 0.0, -0.9);
    heater_shield(cfg, &mut f, sc_c, sh_n, v(0.0, 0.0, 1.0));
    let axf = (wr - el).unit();
    for t in [0.3, 0.85] {
        f.add(Ring(el + (wr - el) * t, axf.unit(), 1.1 * s, cfg.r_feature(0.3)), 0.06);
    }
    f.floor(hh - 0.6);
    let m_body = f.to_solid()?;
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", (hc + h_r * v(0.0, 0.2, 0.8 + 0.62))[2] - hh)])
}
