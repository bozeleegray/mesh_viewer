//! Sorcerer: innate caster in a casting stance, a jagged lightning bolt striking the floor from the thrown-out
//! right palm, a short carved wand in the left hand (port of the Half-Elf Sorcerer detail pass onto any race;
//! the race supplies the head and hair).
//!
//! Left foot forward and turned out, right foot back, weight forward, chest and head turned toward the casting
//! side. The right arm is thrown out forward with an open, spread hand; from its palm a zig-zag lightning bolt
//! strikes the floor (three forks, crackle sparks at the palm, a scorch burst at the strike point); the left
//! hand holds a wand pointing forward-down (ringed handle, spiral groove, pommel, rounded tip). A folded
//! under-robe and an open outer coat with rolled front edges whose hem is swept back and sideways by the magic
//! (flattened folds, billowing lobes, tubular fold ridges), a stiff standing collar open in front with rolled
//! edges, billowing sleeves with hollow turned cuffs and long wind-pushed drapes, a sash with a knot and two
//! wind-blown, fringed tails. An arcane ring with twelve raised runes is fused to the hem and held on the floor
//! by three flame-like wisps. Soft shoes. Bare head. Flagstone base.
use crate::bases::Style;
use crate::geom::{M3, Pair, V3, basis, linspace, v};
use crate::heroes::core::{Hero, Stance};
use crate::heroes::{Class, ClassKit, Shape};
use crate::kits::garb::{Dress, Gown};
use crate::kits::pose::Sides;
use crate::kits::{bandit, biped, garb, human, pose};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, add};
use crate::{Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

pub const CLASS: Class = Class {
    key: "sorcerer",
    flags: &[],
    headgear: &["none"],
    base: Style::Flagstone,
    stance: Stance {
        pelvis_rot: v(1.0, 0.0, -8.0),
        chest_rot: v(3.0, 0.0, -7.0),
        head_rot: v(3.0, 0.0, -10.0),
        toe: Sides(v(-0.3, -0.95, 0.0), v(0.34, -0.94, 0.0)),
        knee_pole: Sides(v(-0.1, -1.0, 0.0), v(0.1, -1.0, 0.0)),
        elbow_pole: Sides(v(-0.3, 0.5, -0.9), v(0.6, 0.8, -0.5)),
        feet: Pair([(-2.13, 1.67), (2.31, -3.15)]),
        crouch: 0.913,
        pelvis_xy: (0.28, -0.28),
        hands: Sides(v(0.55, -7.35, -3.21), v(-0.08, -1.97, -10.61)),
    },
    kit: || Box::new(Kit::default()),
};

/// What later parts need to know of earlier ones.
#[derive(Default)]
struct Kit {
    cx: f64,
    cy: f64,
    k: f64,
    over: Option<Shape>,
    over_raw: Option<Gown>,
    under: Option<Gown>,
    waist: V3,
    wedge_args: (f64, f64, f64),
    z_top: f64,
}

impl ClassKit for Kit {
    fn body_ops(&mut self, _cfg: &Cfg, hero: &Hero) -> (Vec<Op>, Vec<Op>) {
        let j = hero.j;
        let b = hero.body.bulk;
        let mut ops = {
            let mut all: Vec<Op> = pose::torso(&j, hero.body.belly, 0.9 * hero.body.chest_mul);
            all.extend(bandit::torso_extra_ops(&j));
            all
        };
        for sx in [-1.0, 1.0] {
            ops.extend(bandit::arm_ops(&j, sx, 0.95 * b, false));
        }
        (ops, vec![])
    }

    fn dress(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (jj, s, k) = (hero.j, hero.s, self.k);
        let (rp, rh) = (hero.rp, hero.rh);
        let (h, g, cx, cy) = (hero.h, hero.g, self.cx, self.cy);
        let mut rng = Rng::new(hero.seed);
        let (waist, z_top) = (self.waist, self.z_top);
        f.add(self.under.clone().expect("set by setup"), 0.6);
        f.add(self.over.clone().expect("set by setup"), 0.5);
        let over_raw = self.over_raw.clone().expect("set by setup");
        let d_full = z_top - (g - 0.2);
        for (th_d, ext) in [(40.0, 0.8), (70.0, 1.1), (100.0, 1.3), (130.0, 1.5), (160.0, 1.4), (190.0, 1.2), (220.0, 0.9)] {
            let th = f64::to_radians(th_d + 8.0);
            let r_h = over_raw.rc(th, d_full - 1.4 * k);
            let rad = v(th.sin(), -th.cos(), 0.0);
            let c0 = v(cx, cy, 0.0) + rad * (r_h + (ext - 1.0) * k) + v(0.0, 0.0, h + 0.5 * k);
            f.add(Ellipsoid(c0, v(2.0, 1.0, 1.0) * k, basis(v(0.0, 0.0, 1.0), rad)), 0.6);
        }
        for (th_d, ext) in [(85.0, 1.4), (125.0, 1.5), (165.0, 1.3)] {
            let th = f64::to_radians(th_d + 8.0);
            let r_h = over_raw.rc(th, d_full - 1.4 * k);
            let rad = v(th.sin(), -th.cos(), 0.0);
            let c0 = v(cx, cy, 0.0) + rad * (r_h + (ext - 0.4) * k) + v(0.0, 0.0, h + 0.8 * k);
            f.add(Ellipsoid(c0, v(1.6, 1.0, 0.8) * k, basis(v(0.0, 0.0, 1.0), rad)), 0.6);
        }
        let tm = 10.0 * s * hero.girth;
        let mut turns = rng.uniforms(55.0, 305.0, 7);
        turns.sort_by(f64::total_cmp);
        for th in turns.into_iter().map(f64::to_radians) {
            let dd = v(th.sin(), -th.cos(), 0.0);
            let down = linspace(waist[2] - 0.5 * k, h + 0.8 * k, 6);
            let fpts: Vec<V3> = down.filter_map(|z| Some(f.surface_point(v(cx, cy, z), dd, tm)? + dd * 0.05)).collect();
            if fpts.len() > 2 {
                let last = (fpts.len() - 1) as f64;
                let rs: Vec<f64> = (0..fpts.len()).map(|j| cfg.r_feature(0.25) + 0.3 * k * j as f64 / last).collect();
                biped::tube(f, &fpts, &rs, 0.4, false);
            }
        }
        if hero.race.feet.is_empty() {
            // soft shoes under the hem
            for sx in [-1.0, 1.0] {
                let an = jj.ankle[sx];
                let fw = v(jj.toe[sx][0], jj.toe[sx][1], 0.0).unit();
                let c0 = f.surface_point(v(an[0], cy, h + 0.6 * k), fw, tm).map_or(an, |q| q - fw * 0.5 * k);
                let c0 = v(c0[0], c0[1], h + 0.55 * k);
                f.add(Ellipsoid(c0, v(0.85, 1.3, 0.6) * k, basis(v(0.0, 0.0, 1.0), fw)), 0.3);
                biped::tube(
                    f,
                    &[c0 + fw * 0.8 * k, c0 + fw * 1.7 * k, c0 + fw * 2.2 * k + v(0.0, 0.0, -0.1 * k)],
                    &[0.6 * k, 0.45 * k, cfg.r_feature(0.3)],
                    0.2,
                    false,
                );
            }
        }
        let b = hero.body.bulk;
        for sx in [-1.0, 1.0] {
            // billowing sleeves
            let (sh, el, wr) = (jj.sh[sx], jj.elbow[sx], jj.wrist[sx]);
            let ax = (wr - el).unit();
            let cuff = wr + ax * 0.35 * s;
            let drop = (if sx == -1.0 { 3.0 } else { 2.3 }) * k;
            f.add(Cone(sh + v(0.0, 0.0, 0.2 * s), el, 1.3 * s * b, 1.1 * s * b), 0.5);
            f.add(Cone(el - ax * 0.4 * s, cuff, 1.12 * s * b, 1.9 * s * 0.92 * b), 0.4);
            let d0 = el.lerp(cuff, 0.25) + v(0.0, 0.2, -0.4) * k;
            let d1 = cuff + v(0.0, 0.6, 0.0) * k + v(0.0, 0.0, -drop) - ax * 0.4 * s;
            f.add(Cone(d0, d1, 0.8 * s * b, 1.05 * s * b), 0.7);
            f.add(Cone(d0.lerp(d1, 0.5) + v(0.0, 0.2, 0.0) * k, d1 + v(0.0, 0.25, -0.2) * k, 0.8 * s * b, 0.95 * s * b), 0.4);
            f.sub(Cone(cuff - ax * 0.7 * s, cuff + ax * 2.0 * s, cfg.pick(0.9, 0.75) * s * b, cfg.pick(1.2, 0.95) * s * b), 0.35);
            f.add(Ring(cuff - ax * 0.15 * s, ax.unit(), 1.9 * s * 0.88 * b, cfg.r_feature(0.32 * s)), 0.12);
            f.add(Cone(wr - ax * 1.2 * s, wr + ax * 0.6 * s, 0.62 * s * b, 0.56 * s * b), 0.15);
        }
        garb::cloth_noise(f, hero.seed, 0.05, 1.4, &[(jj.head, 3.0 * hero.hs)]);
        let (wz, zt, zh) = self.wedge_args;
        for sg in [-1.0, 1.0] {
            // rolled front edges of the coat
            let mut pts: Vec<V3> = Vec::new();
            for z in linspace(z_top - 0.8 * k, h + 0.1, 16) {
                let w = wedge_w(z, wz, zt, zh) * k;
                let Some(q) =
                    f.surface_point(v(cx + 0.05 * (z_top - z) + sg * (w / 2.0 + 0.1), cy + 0.3 * k, z), v(0.0, -1.0, 0.0), tm)
                else {
                    continue;
                };
                pts.push(q + v(0.0, 0.05, 0.0));
            }
            if pts.len() > 1 {
                biped::tube(f, &pts, &[cfg.r_feature(0.28)], 0.12, false);
            }
        }
        let up_c = hero.up_c;
        let cb = jj.neck + v(0.0, 0.35 * k, 0.0) - up_c * 0.9 * k;
        let col_t = cfg.fdm_min(0.6, 1.0);
        let (cr0, cr1, ch) = (2.4 * s * hero.girth, 2.9 * s * hero.girth, 2.4 * k);
        let (collar, fw_c, sd_c) = garb::collar_shell(cb, up_c, (rh * v(0.0, -1.0, 0.0)).unit(), ch, cr0, cr1, col_t, 50.0);
        f.add(collar, 0.2);
        let top_c = cb + up_c * ch;
        biped::tube(
            f,
            &linspace(52.0, 308.0, 17)
                .map(|t| t.to_radians())
                .map(|a| top_c + (fw_c * a.cos() + sd_c * a.sin()) * cr1)
                .collect::<Vec<_>>(),
            &[cfg.r_feature(0.3)],
            0.1,
            false,
        );
        for sg in [-1.0, 1.0] {
            let a = f64::to_radians(50.0 * sg);
            let dr = fw_c * a.cos() + sd_c * a.sin();
            biped::tube(f, &[cb + dr * cr0, top_c + dr * cr1], &[cfg.r_feature(0.25)], 0.1, false);
        }
        let belt = pose::surface_ring(f, waist, rp * v(0.0, 0.0, 1.0), rp * v(0.0, -1.0, 0.0), 44, 0.1, tm, None);
        pose::add_strap(f, &belt, waist, 1.0 * k, cfg.fdm_min(0.4, 1.0), true, 0.14, 2.5);
        let kd = rp * v(0.75, -1.0, 0.0).unit();
        if let Some(kq) = f.surface_point(waist, kd, tm) {
            f.add(Ellipsoid(kq + kd * 0.3 * k, v(0.7, 0.55, 0.6) * k, basis(kd, v(0.0, 0.0, 1.0))), 0.12);
            for (ox, ln, lift) in [(-0.25, 5.2, 0.9), (0.3, 4.2, 1.3)] {
                let mut pts = vec![kq + kd * 0.3 * k];
                for dz in linspace(0.8, ln, 5) {
                    let t = dz / ln;
                    let o = waist - v(0.0, 0.0, dz * k) + rp * v((0.7 + ox) * k, 0.0, 0.0);
                    let Some(q2) = f.surface_point(o, (kd + v(0.9 * t, 0.0, 0.0)).unit(), tm) else { continue };
                    pts.push(q2 + human::grad(f, q2) * 0.3 + v(lift * t.powf(1.5), 0.5 * t, 0.0) * k);
                }
                for (aa, bb) in pts.windows(2).map(|q| (q[0], q[1])) {
                    let m = basis(bb - aa, if f.sample(bb) < 0.7 { human::grad(f, bb) } else { v(0.0, -1.0, 0.0) });
                    f.add(
                        Cuboid(aa.lerp(bb, 0.5), v(0.5 * k, cfg.fdm_min(0.38, 0.55), (bb - aa).len() / 2.0 + 0.15), 0.12, m),
                        0.1,
                    );
                }
                let e = pts[pts.len() - 1];
                for tt in [-0.3, 0.0, 0.3] {
                    f.add(Cone(e, e + v(tt * 0.6 + 0.2, 0.1, -0.8) * k, cfg.r_feature(0.2), cfg.r_feature(0.18)), 0.06);
                }
            }
        }
        // arcane ring on the hem
        let (zr, r_ring) = (h + 2.2 * k, (5.7 * k * hero.girth).min(hero.r_top - 1.6));
        let ctr = v(cx, cy, zr);
        let rt = cfg.r_haft(0.6);
        f.add(Ring(ctr, v(0.0, 0.0, 1.0).unit(), r_ring, rt), 0.3);
        for a in [40.0_f64, 165.0, 285.0].into_iter().map(|a| a.to_radians()) {
            let rad = v(a.sin(), -a.cos(), 0.0);
            let tang = v(a.cos(), a.sin(), 0.0);
            let w0 = ctr + rad * r_ring;
            let drop = zr - h + 0.1;
            let pts = vec![
                w0,
                w0 + rad * 0.15 + tang * 0.35 - v(0.0, 0.0, drop * 0.3),
                w0 + rad * 0.45 - tang * 0.15 - v(0.0, 0.0, drop * 0.62),
                w0 + rad * 0.6 + tang * 0.2 - v(0.0, 0.0, drop),
            ];
            biped::tube(f, &pts, &[cfg.r_haft(0.5), cfg.r_haft(0.45), cfg.r_haft(0.4), cfg.r_feature(0.35)], 0.15, false);
        }
        let upz = v(0.0, 0.0, 1.0);
        for i in 0..12 {
            let a = (i as f64 * 30.0 + 15.0).to_radians();
            let rad = v(a.sin(), -a.cos(), 0.0);
            let tang = v(a.cos(), a.sin(), 0.0);
            let (nn, vv2) = ((rad + upz).unit(), (upz - rad).unit());
            let c0 = ctr + rad * r_ring + nn * rt;
            let nb = rng.integers(2, 4) as usize;
            let wd = cfg.pick(0.5, 1.0);
            for b_i in 0..nb {
                let ang_b = rng.choice(&[0.0_f64, 45.0, 90.0, 135.0]).to_radians();
                let dirb = tang * ang_b.cos() + vv2 * ang_b.sin();
                let off = (b_i as f64 - (nb as f64 - 1.0) / 2.0) * (if nb == 3 { 0.5 } else { 0.7 });
                let cbcb = c0 + vv2 * off * 0.7 + tang * rng.uniform(-0.1, 0.1) - nn * 0.05;
                let m = M3([dirb.cross(nn).unit(), nn, dirb]);
                f.add(Cuboid(cbcb, v(wd / 2.0, 0.25, rng.uniform(0.6, 1.0) / 2.0), 0.05, m), 0.03);
            }
        }
        Ok(())
    }

    fn hands(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (jj, s) = (hero.j, hero.s);
        let h = hero.h;
        let hm = hero.body.hand_mul;
        let (rh, lh) = (jj.hand[-1.0], jj.hand[1.0]);
        let rax = (rh - jj.wrist[-1.0]).unit();
        let rpalm = (v(0.1, -0.35, -1.0) - rax * v(0.1, -0.35, -1.0).dot(rax)).unit();
        f.apply_each(&pose::open_hand(cfg, rh, rax, rpalm, s * hm, 1.3));
        let (fb, fd) = hero.fist(cfg, lh, WAND_DIR, v(0.8, 0.25, 0.6), cfg.r_haft(0.5));
        f.apply_each(&fb);
        f.apply_each(&fd);
        (hero.race.hand_detail)(cfg, f, hero, lh, WAND_DIR, v(0.8, 0.25, 0.6))?;
        let wd = WAND_DIR;
        let ws = 0.8_f64.max(1.0_f64.min(s));
        let hr = cfg.r_haft(0.5) * 1.1;
        f.add(Cone(lh - wd * 1.3 * ws, lh + wd * 1.3 * ws, hr, hr), 0.05);
        for z in [-1.3, -0.85, 0.85, 1.3] {
            f.add(Ring(lh + wd * z * ws, wd.unit(), hr + 0.15, cfg.r_feature(0.2).max(0.3)), 0.05);
        }
        f.add(Ellipsoid(lh - wd * 1.9 * ws, v(0.7, 0.7, 0.85) * ws, basis(wd, v(1.0, 0.0, 0.0))), 0.12);
        let tipc = lh + wd * 5.2 * ws;
        biped::tube(
            f,
            &[lh + wd * 1.2 * ws, lh + wd * 3.3 * ws, tipc],
            &[cfg.r_haft(0.5), cfg.r_haft(0.5) * 0.97, cfg.r_haft(0.45)],
            0.05,
            false,
        );
        f.add(Sphere(tipc, cfg.r_haft(0.45)), 0.05);
        if !cfg.fdm {
            let u = wd.cross(v(0.0, 0.0, 1.0)).unit();
            let vv2 = wd.cross(u);
            for t in linspace(0.0, 1.0, 28) {
                let a = t * 2.0 * PI * 2.5;
                f.sub(Sphere(lh + wd * (-0.8 + 1.6 * t) * ws + (u * a.cos() + vv2 * a.sin()) * hr, 0.12), 0.03);
            }
        }
        // lightning: forward almost horizontally, then zig-zags down to the strike point
        let p0 = rh + rpalm * 0.3 * s;
        let d0 = v(-0.1, -1.0, -0.15).unit();
        let pa = p0 + d0 * 3.2 * 1.0_f64.min(s);
        let mut ss = v(pa[0] - 2.5, pa[1] - 4.5, h - 0.15);
        let r = ss[0].hypot(ss[1]);
        let lim = hero.r_top - 1.6;
        if r > lim {
            ss = v(ss[0] * lim / r, ss[1] * lim / r, ss[2]);
        }
        let mut pts = vec![p0, p0 + d0 * 1.6 * 1.0_f64.min(s), pa];
        let n_z = 8.max((14.0 * (pa[2] - h) / 13.0).round_ties_even() as usize);
        let axis = (ss - pa).unit();
        let la = axis.cross(v(0.0, 1.0, 0.0)).unit();
        for i in 1..n_z + 1 {
            let bp = pa + (ss - pa) * (i as f64 / n_z as f64);
            pts.push(if i == n_z { ss } else { bp + la * (if i % 2 != 0 { 0.62 } else { -0.62 }) });
        }
        let nm = pts.len();
        biped::tube(
            f,
            &pts,
            &(0..nm).map(|i| cfg.r_haft(0.55 - 0.1 * i as f64 / (nm as f64 - 1.0))).collect::<Vec<_>>(),
            0.02,
            false,
        );
        for i0 in [((nm as f64 * 0.35) as usize) as f64, ((nm as f64 * 0.6) as usize) as f64, ((nm as f64 * 0.8) as usize) as f64]
        {
            let md = (pts[(i0 + 1.0) as usize] - pts[i0 as usize]).unit();
            let lat = md.cross(v(0.0, 1.0, 0.0)).unit();
            let out = (md * 50.0_f64.to_radians().cos() + lat * 50.0_f64.to_radians().sin()).unit();
            let zz = out.cross(v(0.0, 1.0, 0.0)).unit();
            let mut fp = vec![pts[i0 as usize]];
            for j in 0..3 {
                fp.push(fp[fp.len() - 1] + (out + zz * (if j % 2 != 0 { 0.7 } else { -0.7 })).unit() * 1.0);
            }
            biped::tube(f, &fp, &[cfg.r_feature(0.4), cfg.r_feature(0.37), cfg.r_feature(0.34), cfg.r_feature(0.3)], 0.02, false);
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
            let ph = kk as f64 * 2.0 * PI / 6.0 + 0.4;
            let dr = (la2 * ph.cos() + lb2 * ph.sin() + d0 * 0.25).unit();
            let a0 = p0 + d0 * 0.4 + dr * 0.25;
            f.add(Cone(a0, a0 + dr * 1.2, cfg.r_feature(0.35), cfg.r_feature(0.15)), 0.03);
        }
        f.add(Ring(ss + v(0.0, 0.0, 0.2), v(0.0, 0.0, 1.0).unit(), cfg.pick(0.9, 0.55), cfg.r_feature(0.15)), 0.05);
        for kk in 0..5 {
            let ph = kk as f64 * 2.0 * PI / 5.0 + 0.3;
            let dr = v(ph.cos(), ph.sin(), 0.0);
            let mut ln: f64 = 1.2;
            while (ss[0] + dr[0] * ln).hypot(ss[1] + dr[1] * ln) > hero.r_top - cfg.pick(0.2, 0.75) && ln > 0.3 {
                ln -= 0.1;
            }
            f.add(Cone(ss + v(0.0, 0.0, 0.25), ss + dr * ln + v(0.0, 0.0, 0.15), cfg.r_feature(0.3), cfg.r_feature(0.2)), 0.05);
        }
        Ok(())
    }

    fn prims(&mut self, _cfg: &Cfg, _hero: &Hero) -> Vec<Op> {
        vec![add(self.under.clone().expect("set by setup"), 0.0), add(self.over.clone().expect("set by setup"), 0.0)]
    }

    fn setup(&mut self, _cfg: &Cfg, hero: &mut Hero) -> Result<()> {
        let (j, s, gi) = (hero.j, hero.s, hero.girth);
        let (pel, rp) = (j.pelvis, hero.rp);
        let k = s / 1.08;
        self.k = k;
        self.waist = pel + rp * (v(0.0, 0.0, 1.3) * s);
        (self.cx, self.cy) = (pel[0], pel[1] - 0.05 * s);
        self.z_top = j.chest[2] + 2.6 * k;
        let (g, cx, cy) = (hero.g, self.cx, self.cy);
        self.under = Some(Gown::new(
            Dress {
                c: v(cx, cy, 0.0),
                rx: 3.0 * s * gi,
                ry: 2.5 * s * gi,
                z_top: self.waist[2] + 0.5 * k,
                z_bot: g - 0.15,
                flare: 0.115,
                folds: (0.22, 14.0),
                hem_amp: 0.15,
                bead: 0.24,
                back_bulge: 0.3,
            },
            0.0,
            hero.seed,
            0.0,
            (0.0, 0.0),
        ));
        self.over_raw = Some(Gown::new(
            Dress {
                c: v(cx, cy, 0.0),
                rx: 2.75 * k * gi,
                ry: 2.2 * k * gi,
                z_top: self.z_top,
                z_bot: g - 0.2,
                flare: 0.115,
                folds: (0.3, 13.0),
                hem_amp: 0.22,
                bead: 0.3,
                back_bulge: 0.4,
            },
            0.0,
            hero.seed + 1,
            8.0,
            (0.0, 0.0),
        ));
        let (olo, ohi) = self.over_raw.clone().expect("set by setup").bbox();
        let (wz, zt, zh) = (self.waist[2], self.z_top, hero.h);
        let wedge = move |pt: V3| {
            let w = wedge_w(pt[2], wz, zt, zh) * k;
            ((pt[0] - cx - 0.05 * (zt - pt[2])).abs() - w / 2.0).max(pt[1] - (cy + 0.4 * k))
        };
        let over_raw = self.over_raw.clone().expect("set by setup");
        self.over = Some(Arc::new(Func(move |w: V3| over_raw.at(w).max(-wedge(w)), olo, ohi)));
        self.wedge_args = (wz, zt, zh);
        Ok(())
    }
}

pub const WAND_DIR: V3 = v(0.14910065339031492, -0.8548437461044722, -0.4970021779677164);

/// Width of the open front of the outer coat: narrow at the chest, 2 mm at the waist, 3 mm at the hem.
pub fn wedge_w(z: f64, z_waist: f64, z_top: f64, z_hem: f64) -> f64 {
    let up = 0.5 + 2.1 * ((z_top - z) / (z_top - z_waist)).clamp(0.0, 1.0);
    let dn = 2.6 + 0.8 * ((z_waist - z) / (z_waist - z_hem)).clamp(0.0, 1.2);
    if z > z_waist { up } else { dn }
}
