//! Half-Elf Sorcerer, Medium, 25 mm base: a young half-elf sorcerer in a casting stance on a flagstone floor.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, basis, linspace, v};

use crate::kits::garb::{Dress, Gown};
use crate::kits::pose::{Pose, Sides};
use crate::kits::{bandit, biped, garb, pose};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

const CROWN: f64 = 31.5;
static WAND_DIR: LazyLock<V3> = LazyLock::new(|| v(0.15, -0.86, -0.5).unit());
fn pose(hh: f64) -> (Pose, f64) {
    let s = 1.08;
    let g = hh - 0.15;
    let za = g + 1.35 * s;
    let mut p = Pose {
        scale: s,
        pelvis: v(0.3, -0.3, 0.0),
        pelvis_rot: v(1.0, 0.0, -8.0),
        chest_rot: v(3.0, 0.0, -7.0),
        head_rot: v(3.0, 0.0, -10.0),
        ankle: Sides(v(-2.3, 1.8, za), v(2.5, -3.4, za)),
        toe: Sides(v(-0.3, -0.95, 0.0), v(0.34, -0.94, 0.0)),
        knee_pole: Sides(v(-0.1, -1.0, 0.0), v(0.1, -1.0, 0.0)),
        hand: Sides(v(-5.4, -7.0, hh + 20.5), v(4.0, -3.0, hh + 12.5)),
        elbow_pole: Sides(v(-0.3, 0.5, -0.9), v(0.6, 0.8, -0.5)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(0.3, -0.3, hh + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p, g)
}

/// Width of the open front of the outer coat: narrow at the chest, 2 mm at the waist, 3 mm at the hem.
fn wedge_w(z: f64, z_waist: f64, z_top: f64, z_hem: f64) -> f64 {
    let up = 0.5 + 2.1 * ((z_top - z) / (z_top - z_waist)).clamp(0.0, 1.0);
    let dn = 2.6 + 0.8 * ((z_waist - z) / (z_waist - z_hem)).clamp(0.0, 1.2);
    if z > z_waist { up } else { dn }
}

/// Hair blown by the spell (detail pass): a scalp cap, then n tapered, flattened locks rooted over
/// the crown and sides, all streaming the same way (up, back and toward +x, away from the casting hand)
/// and lifting toward their tips, each lock a chain of flat ellipsoids lying on the one beneath, so the
/// hair reads as a wind-swept mass of pointed locks instead of round clumps. Local head frame:
/// P maps local -> world, hs is the head scale.
fn swept_hair(cfg: &Cfg, pp: impl Fn(V3) -> V3, rh: M3, hs: f64, rng: &mut Rng, n: usize) -> Vec<Op> {
    let (cc, cr) = (v(0.0, 0.2, 0.1), v(1.95, 2.25, 2.25));
    let mut ops = vec![add(Ellipsoid(pp(cc + v(0.0, 0.2, 0.2)), cr * 1.03 * hs, rh), 0.25 * hs)]; // scalp cap
    let wind = v(0.45, 0.8, 0.6).unit();
    let (th0, th1) = (cfg.pick(0.42, 0.6), cfg.pick(0.31, 0.52));
    let (mut k, mut tries) = (0, 0);
    while k < n && tries < 40 * n {
        tries += 1;
        let u = rng.normal3(0.0, 1.0).unit();
        if u[2] < -0.05 || (u[1] < -0.35 && u[2] < 0.6) || (u[0].abs() > 0.8 && u[2] < 0.25) {
            continue; // keep the face and ears clear
        }
        let root = cc + u.zip(cr, |a, b| a * b) * 0.98;
        let nrm = u.zip(cr, |a, b| a / b).unit();
        let ll = rng.uniform(1.4, 2.2) * (if u[1] > 0.2 { 1.15 } else { 1.0 });
        let dv = wind + rng.normal3(0.0, 0.08);
        let dv = (dv - nrm * dv.dot(nrm) * 0.7).unit();
        let (mut pts, mut nrms) = (Vec::new(), Vec::new());
        for t in linspace(0.0, 1.0, 6) {
            let q = root + dv * ll * t;
            let vv = (q - cc).zip(cr, |a, b| a / b);
            let r = vv.len();
            let q = cc + (q - cc) / r * (1.04 + 0.28 * t.powi(3)); // hugging the scalp, only the tip lifting off
            pts.push(q);
            nrms.push((q - cc).zip(cr, |a, b| a / b).unit());
        }
        for j in 0..pts.len() {
            let (a, b) = (pts[j.saturating_sub(1)], pts[(j + 1).min(pts.len() - 1)]);
            let tg = rh * (b - a).unit();
            let tt = j as f64 / (pts.len() as f64 - 1.0);
            let w = (0.62 * (1.0 - tt) + 0.2 * tt).max(cfg.r_feature(0.3) / hs);
            let th = th0 + (th1 - th0) * tt;
            let seg = (b - a).len() / 2.0 * hs;
            ops.push(add(Ellipsoid(pp(pts[j]), v(w * hs, th, seg * 0.8 + 0.2), basis(tg, rh * nrms[j])), 0.12));
        }
        k += 1;
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 31;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.106, 0.108));
    let (p, g) = pose(hh);
    let jt = p.solve();
    let s = jt.s;
    let (hs, rhh, rc, rp) = (jt.hs, jt.rh, jt.rc, jt.rp);
    let mut rng = Rng::new(seed);
    let pel = jt.pelvis;
    let mut ops = pose::torso(&jt, 0.0, 0.9);
    ops.extend(bandit::torso_extra_ops(&jt));
    for sx in [-1.0, 1.0] {
        ops.extend(bandit::arm_ops(&jt, sx, 0.95, false));
    }
    let pp = |q: V3| jt.on_head(q);
    let (hb, hd) = bandit::head_ops(cfg, &jt, false, false, 0.88, 0.0, true);
    let up_h = rhh * v(0.0, 0.0, 1.0);
    // face: straight brows, defined cheekbones, narrow chin, closed lips (lips and mouth line from head_ops)
    let mut face = Vec::new();
    for sx in [-1.0, 1.0] {
        // straight brows
        face.push(add(
            Cone(pp(v(sx * 0.22, -2.1, 0.44)), pp(v(sx * 1.02, -2.02, 0.5)), cfg.r_feature(0.15 * hs), cfg.r_feature(0.13 * hs)),
            0.06,
        ));
        // short pointed half-elf ear: top extended 0.6 mm up and back
        let top = pp(v(sx * 1.99, 0.2, 0.28));
        let tip = top + rhh * v(sx * 0.15, 0.3, 0.0) + up_h * 0.6;
        face.push(add(Cone(top - up_h * 0.25, tip, cfg.r_feature(0.3), cfg.r_feature(0.2)), 0.1));
    }
    let mut hair = swept_hair(cfg, pp, rhh, hs, &mut rng, 34);
    hair.push(add(Ellipsoid(pp(v(0.0, 0.9, -1.2)), v(1.8, 1.3, 1.9) * hs, rhh), 0.5)); // nape
    let waist = pel + rp * (v(0.0, 0.0, 1.3) * s);
    let (cx, cy) = (pel[0], pel[1] - 0.05);
    let z_top = jt.chest[2] + 2.6;
    let z_hem = hh;
    let under = Dress {
        c: v(cx, cy, 0.0),
        rx: 3.0 * s,
        ry: 2.5 * s,
        z_top: waist[2] + 0.5,
        z_bot: g - 0.15,
        flare: 0.115,
        folds: (0.22, 14.0),
        hem_amp: 0.15,
        bead: 0.24,
        back_bulge: 0.3,
    };
    let over_raw = Gown::new(
        Dress {
            c: v(cx, cy, 0.0),
            rx: 2.75,
            ry: 2.2,
            z_top: z_top,
            z_bot: g - 0.2,
            flare: 0.115,
            folds: (0.3, 13.0),
            hem_amp: 0.22,
            bead: 0.3,
            back_bulge: 0.4,
        },
        0.0,
        seed + 1,
        8.0,
        (0.0, 0.0),
    );
    let (olo, ohi) = over_raw.bbox();
    let wedge = |p: V3| {
        let w = wedge_w(p[2], waist[2], z_top, z_hem);
        ((p[0] - cx - 0.05 * (z_top - p[2])).abs() - w / 2.0).max(p[1] - (cy + 0.4))
    };
    let over = Func(|p: V3| over_raw.at(p).max(-wedge(p)), olo, ohi);
    // right hand and bolt geometry
    let rh = jt.hand[-1.0];
    let rax = (rh - jt.wrist[-1.0]).unit();
    let rpalm = (v(0.1, -0.35, -1.0) - rax * v(0.1, -0.35, -1.0).dot(rax)).unit();
    let hand_r = pose::open_hand(cfg, rh, rax, rpalm, s, 1.3);
    let lh = jt.hand[1.0];
    let (fb_l, fd_l) = pose::fist(cfg, lh, *WAND_DIR, v(0.8, 0.25, 0.6), s * 0.95);
    let lo = v(-r_top - 0.3, -r_top - 0.3, hh - 1.0);
    let hi = v(r_top + 0.3, r_top + 0.3, jt.crown[2] + 6.0);
    let mut f = Field::new(lo, hi, h);
    f.apply_each(&ops);
    f.add(under, 0.6);
    f.add(over, 0.5);
    // wind-swept hem of the outer coat: flattened folds pulled out toward +x and back
    let d_full = z_top - (g - 0.2);
    for [th_d, ext] in [[40.0_f64, 0.8], [70.0, 1.1], [100.0, 1.3], [130.0, 1.5], [160.0, 1.4], [190.0, 1.2], [220.0, 0.9]] {
        let th = (th_d + 8.0).to_radians();
        let r_h = over_raw.dress.rc(th, d_full - 1.4);
        let rad = v(th.sin(), -th.cos(), 0.0);
        let c0 = v(cx, cy, 0.0) + rad * (r_h + ext - 1.0) + v(0.0, 0.0, hh + 0.5);
        f.add(Ellipsoid(c0, v(2.0, 1.0, 1.0), basis(v(0.0, 0.0, 1.0), rad)), 0.6);
    }
    for [th_d, ext] in [[85.0_f64, 1.4], [125.0, 1.5], [165.0, 1.3]] {
        // billowing lobes on the +x / back side
        let th = (th_d + 8.0).to_radians();
        let r_h = over_raw.dress.rc(th, d_full - 1.4);
        let rad = v(th.sin(), -th.cos(), 0.0);
        let c0 = v(cx, cy, 0.0) + rad * (r_h + ext - 0.4) + v(0.0, 0.0, hh + 0.8);
        f.add(Ellipsoid(c0, v(1.6, 1.0, 0.8), basis(v(0.0, 0.0, 1.0), rad)), 0.6);
    }
    for th_d in {
        let mut u = rng.uniforms(55.0, 305.0, 7);
        u.sort_by(f64::total_cmp);
        u
    } {
        // tubular fold ridges on the sides and back
        let th = th_d.to_radians();
        let dd = v(th.sin(), -th.cos(), 0.0);
        let fz = linspace(waist[2] - 0.5, hh + 0.8, 6).collect::<Vec<_>>();
        let mut fpts = Vec::new();
        for z in fz.iter().copied() {
            if let Some(q) = f.surface_point(v(cx, cy, z), dd, 10.0) {
                fpts.push(q + dd * 0.05);
            }
        }
        if fpts.len() > 2 {
            let rrr =
                (0..fpts.len()).map(|j| cfg.r_feature(0.25) + 0.3 * j as f64 / (fpts.len() as f64 - 1.0)).collect::<Vec<_>>();
            biped::tube(&mut f, &fpts, &rrr, 0.4, false);
        }
    }
    // soft shoes under the hem (no upturn)
    for (_, V3([x, y, yaw])) in [(1.0_f64, v(2.5_f64, -4.2_f64, 20.0_f64)), (-1.0, v(-2.4, -1.5, -20.0))] {
        let fw = v(yaw.to_radians().sin(), -yaw.to_radians().cos(), 0.0);
        let c0 = v(x, y, hh + 0.55);
        f.add(Ellipsoid(c0, v(0.85, 1.3, 0.6), basis(v(0.0, 0.0, 1.0), fw)), 0.3);
        biped::tube(
            &mut f,
            &[c0 + fw * 0.8, c0 + fw * 1.7 + v(0.0, 0.0, 0.0), c0 + fw * 2.2 + v(0.0, 0.0, -0.1)],
            &[0.6, 0.45, cfg.r_feature(0.3)],
            0.2,
            false,
        );
    }
    // billowing sleeves
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (jt.sh[sx], jt.elbow[sx], jt.wrist[sx]);
        let ax = (wr - el).unit();
        let cuff = wr + ax * 0.35;
        let drop = if sx == -1.0 { 3.0 } else { 2.3 };
        f.add(Cone(sh + v(0.0, 0.0, 0.2), el, 1.3 * s, 1.1 * s), 0.5);
        f.add(Cone(el - ax * 0.4, cuff, 1.12 * s, 1.9 * s * 0.92), 0.4);
        let d0 = el + (cuff - el) * 0.25 + v(0.0, 0.2, -0.4);
        let d1 = cuff + v(0.0, 0.6, -drop) * 1.0 - ax * 0.4;
        f.add(Cone(d0, d1, 0.8 * s, 1.05 * s), 0.7); // long drape, pushed back by the wind
        f.add(Cone(d0 + (d1 - d0) * 0.5 + v(0.0, 0.2, 0.0), d1 + v(0.0, 0.25, -0.2), 0.8 * s, 0.95 * s), 0.4);
        f.sub(Cone(cuff - ax * 0.7, cuff + ax * 2.0, cfg.pick(0.9, 0.75) * s, cfg.pick(1.2, 0.95) * s), 0.35);
        f.add(Ring(cuff - ax * 0.15, ax.unit(), 1.9 * s * 0.88, cfg.r_feature(0.32 * s)), 0.12); // turned cuff
        f.add(Cone(wr - ax * 1.2, wr + ax * 0.6, 0.62 * s, 0.56 * s), 0.15);
    }
    garb::cloth_noise(&mut f, seed, 0.05, 1.4, &[(jt.head, 3.0 * hs)]);
    // rolled edge along both front edges of the outer coat
    for sg in [-1.0_f64, 1.0] {
        let mut pts = Vec::new();
        for z in linspace(z_top - 0.8, hh + 0.1, 16) {
            let w = wedge_w(z, waist[2], z_top, z_hem);
            let x = cx + 0.05 * (z_top - z) + sg * (w / 2.0 + 0.1);
            if let Some(q) = f.surface_point(v(x, cy + 0.3, z), v(0.0, -1.0, 0.0), 9.0) {
                pts.push(q + v(0.0, 0.05, 0.0));
            }
        }
        biped::tube_even(&mut f, &pts, cfg.r_feature(0.28), 0.12, false);
    }
    // standing collar, open in front, with rolled top edge
    let up_c = rc * v(0.0, 0.0, 1.0);
    let cb = jt.neck + up_c * 0.0 + v(0.0, 0.35, 0.0) - up_c * 0.9;
    let col_t = cfg.fdm_min(0.6, 1.0);
    let (collar, fw_c, sd_c) = garb::collar_shell(cb, up_c, (rhh * v(0.0, -1.0, 0.0)).unit(), 2.4, 2.4, 2.9, col_t, 50.0);
    f.add(collar, 0.2);
    let top_c = cb + up_c * 2.4;
    let arc = linspace(52.0, 308.0, 17)
        .map(f64::to_radians)
        .collect::<Vec<_>>()
        .into_iter()
        .map(|a| top_c + (fw_c * a.cos() + sd_c * a.sin()) * 2.9)
        .collect::<Vec<_>>();
    biped::tube_even(&mut f, &arc, cfg.r_feature(0.3), 0.1, false);
    for sg in [-1.0_f64, 1.0] {
        // rolled front edges of the collar
        let a = (50.0 * sg).to_radians();
        let e0 = cb + (fw_c * a.cos() + sd_c * a.sin()) * 2.4;
        biped::tube_even(&mut f, &[e0, top_c + (fw_c * a.cos() + sd_c * a.sin()) * 2.9], cfg.r_feature(0.25), 0.1, false);
    }
    // sash with knot and wind-blown tails
    let belt = pose::surface_ring(&f, waist, rp * v(0.0, 0.0, 1.0), rp * v(0.0, -1.0, 0.0), 44, 0.1, 12.0, None);
    pose::add_strap(&mut f, &belt, waist, 1.0, cfg.fdm_min(0.4, 1.0), true, 0.14, 2.5);
    let kd = rp * v(0.75, -1.0, 0.0).unit();
    if let Some(kq) = f.surface_point(waist, kd, 9.0) {
        f.add(Ellipsoid(kq + kd * 0.3, v(0.7, 0.55, 0.6), basis(kd, v(0.0, 0.0, 1.0))), 0.12);
        for (ox, ln, lift) in [(-0.25, 5.2, 0.9), (0.3, 4.2, 1.3)] {
            let mut pts = vec![kq + kd * 0.3];
            for dz in linspace(0.8, ln, 5) {
                let t = dz / ln;
                let o = waist - v(0.0, 0.0, dz) + rp * v(0.7 + ox, 0.0, 0.0);
                let dd = (kd + v(0.9 * t, 0.0, 0.0)).unit();
                if let Some(q2) = f.surface_point(o, dd, 9.0) {
                    pts.push(q2 + f.normal(q2) * 0.3 + v(lift * t.powf(1.5), 0.5 * t, 0.0));
                }
            }
            for (aa, bb) in pts.windows(2).map(|w| (w[0], w[1])) {
                let mm = basis(bb - aa, if f.sample(bb) < 0.7 { f.normal(bb) } else { v(0.0, -1.0, 0.0) });
                f.add(Cuboid(aa + (bb - aa) * 0.5, v(0.5, cfg.fdm_min(0.38, 0.55), (bb - aa).len() / 2.0 + 0.15), 0.12, mm), 0.1);
            }
            let e = pts[pts.len() - 1];
            for ttt in [-0.3, 0.0, 0.3] {
                f.add(Cone(e, e + v(ttt * 0.6 + 0.2, 0.1, -0.8), cfg.r_feature(0.2), cfg.r_feature(0.18)), 0.06);
            }
        }
    }
    // head, face
    f.apply_each(&hb);
    f.apply_each(&hd);
    f.apply_each(&face);
    f.apply_each(&hair);
    // hair: 11 broad flattened locks from the hairline over the crown, down the back and toward +x
    let chest_z = jt.chest[2];
    let head_c = pp(v(0.0, 0.2, 0.1));
    let thin_h = cfg.fdm_min(0.3, 0.6).max(0.5);
    for (i, phi0) in linspace(-1.05, 1.05, 11).enumerate() {
        let uf = v(phi0.sin() * 0.9, -0.55, 0.85).unit();
        let ub = v((phi0 * 0.6).sin() * 0.95, 0.9, -0.2).unit();
        let (mut pts, mut nrm) = (Vec::new(), Vec::new());
        for tt in [0.0, 0.25, 0.5, 0.75] {
            let u = (uf * (1.0 - tt) + ub * tt).unit();
            let u = (u + v(0.12 * (2.0 * PI * tt).sin() * (if i % 2 == 1 { 1.0 } else { -1.0 }), 0.0, 0.0)).unit();
            let Some(q) = f.surface_point(head_c, rhh * u, 6.0) else { continue };
            let n = (q - head_c).unit();
            pts.push(q + n * 0.12);
            nrm.push(n);
        }
        if pts.len() < 3 {
            continue;
        }
        let drift = rng.uniform(1.5, 2.5);
        let z0 = pts[pts.len() - 1][2];
        let z_end = chest_z + 0.8 + rng.uniform(0.0, 1.2);
        for j in [1.0_f64, 2.0, 3.0] {
            let z = z0 + (z_end - z0) * j / 3.0;
            let ox = pts[(pts.len() - 1).min(3)][0]
                + drift * j / 3.0
                + 0.3 * (PI * j / 1.5).sin() * (if i % 2 == 1 { 1.0 } else { -1.0 });
            let yy = jt.head[1] + (jt.chest[1] - jt.head[1]) * ((31.5 - z) / 6.0).clamp(0.0, 1.0);
            let Some(q) = f.surface_point(v(ox, yy, z), v(0.25, 1.0, 0.0).unit(), 8.0) else { continue };
            let n = f.normal(q);
            pts.push(q + n * 0.12);
            nrm.push(n);
        }
        let (w0, w1) = (0.75, 0.5);
        let npt = pts.len();
        for j in 0..npt {
            let tg = (pts[(j + 1).min(npt - 1)] - pts[j.saturating_sub(1)]).unit();
            let uu = j as f64 / (npt as f64 - 1.0).max(1.0);
            let wj = (w0 + (w1 - w0) * uu).max(cfg.r_feature(0.3));
            let seg = (pts[(j + 1).min(npt - 1)] - pts[j.saturating_sub(1)]).len() / 2.0;
            let mm = basis(tg, nrm[j]);
            f.add(Ellipsoid(pts[j], v(wj, thin_h, seg * 0.85 + 0.3), mm), 0.35);
        }
    }
    // arcane ring on the hem with twelve raised runes and three wisps
    let (zr, rrrr) = (hh + 2.2, 5.7);
    let ctr = v(cx, cy, zr);
    let rt = cfg.r_haft(0.6);
    f.add(Ring(ctr, UP, rrrr, rt), 0.3);
    let ang = [40.0_f64, 165.0, 285.0].into_iter().map(|a| a.to_radians()).collect::<Vec<_>>();
    for a in ang.iter().copied() {
        // flame-like wisps from the ring down to the floor
        let rad = v(a.sin(), -a.cos(), 0.0);
        let tang = v(a.cos(), a.sin(), 0.0);
        let w0 = ctr + rad * rrrr;
        let pts = vec![
            w0,
            w0 + rad * 0.15 + tang * 0.35 + v(0.0, 0.0, -0.7),
            w0 + rad * 0.55 - tang * 0.15 + v(0.0, 0.0, -1.5),
            w0 + rad * 0.9 + tang * 0.2 + v(0.0, 0.0, -2.45),
        ];
        biped::tube(&mut f, &pts, &[cfg.r_haft(0.5), cfg.r_haft(0.45), cfg.r_haft(0.4), cfg.r_feature(0.35)], 0.15, false);
    }
    let upz = v(0.0, 0.0, 1.0);
    for i in 0..12 {
        let a = (i as f64 * 30.0 + 15.0).to_radians();
        let rad = v(a.sin(), -a.cos(), 0.0);
        let tang = v(a.cos(), a.sin(), 0.0);
        let nn = (rad + upz).unit(); // top-outer face, 45 degrees
        let vv = (upz - rad).unit(); // up the slope of the face
        let c0 = ctr + rad * rrrr + nn * rt;
        let nb = rng.integers(2, 4) as usize;
        let wdd = cfg.pick(0.5, 1.0);
        for b in 0..nb {
            let ang_b = rng.choice(&[0.0_f64, 45.0, 90.0, 135.0]).to_radians();
            let dirb = tang * ang_b.cos() + vv * ang_b.sin();
            let off = (b as f64 - (nb as f64 - 1.0) / 2.0) * (if nb == 3 { 0.5 } else { 0.7 });
            let cbb = c0 + vv * off * 0.7 + tang * rng.uniform(-0.1, 0.1) + nn * -0.05;
            let ll = rng.uniform(0.6, 1.0);
            let mm = M3([dirb.cross(nn).unit(), nn, dirb]);
            f.add(Cuboid(cbb, v(wdd / 2.0, 0.25, ll / 2.0), 0.05, mm), 0.03);
        }
    }
    // sleeves done; hands, bolt, wand
    f.apply_each(&hand_r);
    f.apply_each(&fb_l);
    f.apply_each(&fd_l);
    // wand: handle with rings, groove, pommel; shaft with a rounded tip
    let wd = *WAND_DIR;
    let hr = cfg.r_haft(0.5) * 1.1;
    f.add(Cone(lh - wd * 1.3, lh + wd * 1.3, hr, hr), 0.05);
    for z in [-1.3, -0.85, 0.85, 1.3] {
        f.add(Ring(lh + wd * z, wd.unit(), hr + 0.15, cfg.r_feature(0.2).max(0.3)), 0.05);
    }
    let pom = lh - wd * (1.3 + 0.6);
    f.add(Ellipsoid(pom, v(0.7, 0.7, 0.85), basis(wd, v(1.0, 0.0, 0.0))), 0.12);
    let tipc = lh + wd * (1.3 + 3.9);
    biped::tube(
        &mut f,
        &[lh + wd * 1.2, lh + wd * 1.3 + wd * 2.0, tipc],
        &[cfg.r_haft(0.5), cfg.r_haft(0.5) * 0.97, cfg.r_haft(0.45)],
        0.05,
        false,
    );
    f.add(Sphere(tipc, cfg.r_haft(0.45)), 0.05);
    if !cfg.fdm {
        let uu = wd.cross(v(0.0, 0.0, 1.0)).unit();
        let vvv = wd.cross(uu);
        for t in linspace(0.0, 1.0, 28) {
            let a = t * 2.0 * PI * 2.5;
            f.sub(Sphere(lh + wd * (-0.8 + 1.6 * t) + (uu * a.cos() + vvv * a.sin()) * hr, 0.12), 0.03);
        }
    }
    // lightning: forward almost horizontally, then sharp zig-zags down to the strike point
    let ss = v(-6.2, -9.0, hh - 0.15);
    let p0 = rh + rpalm * 0.3;
    let d0 = v(-0.1, -1.0, -0.15).unit();
    let pa = p0 + d0 * 3.2;
    let mut pts = vec![p0, p0 + d0 * 1.6, pa];
    let n_z = 14;
    let axis = (ss - pa).unit();
    let la = axis.cross(v(0.0, 1.0, 0.0)).unit();
    for i in 1..n_z + 1 {
        let tq = i as f64 / n_z as f64;
        let bp = pa + (ss - pa) * tq;
        if i == n_z {
            pts.push(ss);
        } else {
            pts.push(bp + la * (if i % 2 == 1 { 0.62 } else { -0.62 }));
        }
    }
    let nm = pts.len();
    let rr = (0..nm).map(|i| cfg.r_haft(0.55 - 0.1 * i as f64 / (nm as f64 - 1.0))).collect::<Vec<_>>();
    biped::tube(&mut f, &pts, &rr, 0.02, false);
    for (i0, side) in [(5, 1.0), (9, 1.0), (12, 1.0)] {
        // three forks at about 50 degrees
        let md = (pts[i0 + 1] - pts[i0]).unit();
        let lat = md.cross(v(0.0, 1.0, 0.0)).unit();
        let out = (md * 50.0_f64.to_radians().cos() + lat * side * 50.0_f64.to_radians().sin()).unit();
        let zz = out.cross(v(0.0, 1.0, 0.0)).unit();
        let mut fp = vec![pts[i0]];
        for j in 0..3 {
            let dj = (out + zz * (if j % 2 == 1 { 0.7 } else { -0.7 })).unit();
            fp.push(fp[fp.len() - 1] + dj * 1.0);
        }
        biped::tube(
            &mut f,
            &fp,
            &[cfg.r_feature(0.4), cfg.r_feature(0.37), cfg.r_feature(0.34), cfg.r_feature(0.3)],
            0.02,
            false,
        );
        f.add(
            Cone(
                fp[fp.len() - 1],
                fp[fp.len() - 1] + (fp[fp.len() - 1] - fp[fp.len() - 2]).unit() * 0.6,
                cfg.r_feature(0.3),
                cfg.r_feature(0.15),
            ),
            0.02,
        );
    }
    let la2 = d0.cross(v(0.0, 0.0, 1.0)).unit();
    let lb2 = d0.cross(la2);
    for kk in 0..6 {
        // crackle sparks at the palm
        let ph = kk as f64 * 2.0 * PI / 6.0 + 0.4;
        let dr = (la2 * ph.cos() + lb2 * ph.sin() + d0 * 0.25).unit();
        let a0 = p0 + d0 * 0.4 + dr * 0.25;
        f.add(Cone(a0, a0 + dr * 1.2, cfg.r_feature(0.35), cfg.r_feature(0.15)), 0.03);
    }
    // scorch burst at the strike point
    f.add(Ring(ss + v(0.0, 0.0, 0.2), UP, cfg.pick(0.9, 0.55), cfg.r_feature(0.15)), 0.05);
    for kk in 0..5 {
        let ph = kk as f64 * 2.0 * PI / 5.0 + 0.3;
        let dr = v(ph.cos(), ph.sin(), 0.0);
        let mut ln = 1.2;
        while {
            let q = ss + dr * ln;
            q[0].hypot(q[1])
        } > r_top - cfg.pick(0.2, 0.75)
            && ln > 0.3
        {
            ln -= 0.1;
        }
        f.add(Cone(ss + v(0.0, 0.0, 0.25), ss + dr * ln + v(0.0, 0.0, 0.15), cfg.r_feature(0.3), cfg.r_feature(0.2)), 0.05);
    }
    f.floor(hh - 0.6);
    let m_body = f.to_solid()?;
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", jt.crown[2] - hh)])
}
