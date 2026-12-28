//! Druid: a calm nature priest standing weight-on-one-leg, a gnarled staff in the right hand (the head splits
//! into four twisting roots clutching a crystal, leaves sprouting from twig stubs), a seedling growing from the
//! open left palm, a raven perched on the left shoulder (port of the Human Druid detail pass, #46, onto any
//! race; the race supplies the head, hair and feet).
//!
//! Robe: homespun, ending mid-shin with an uneven beaded hem and a slit up the left front; bare forearms with
//! rolled sleeve cuffs; bare shins and feet (or the race's own feet). A rope belt with a knotted bow and two
//! frayed hanging ends, a leather pouch with a flap and drawstring and a tied herb bundle on the left hip. A
//! short mantle over the shoulders, its hood down and rolled on the back, covered in three staggered rows of
//! overlapping leaves with feathers along the bottom row, fastened at the throat by a wooden toggle and cord
//! loop. Headgear: a circlet of woven twigs with leaves and two small antler tines. Forest-floor base.
use crate::bases::Style;
use crate::geom::{M3, Pair, UP, V3, basis, interp, linspace, v};
use crate::heroes::core::{Hero, Stance};
use crate::heroes::headgear::fitted;
use crate::heroes::{Class, ClassKit, Shape, opt_op, wear};
use crate::kits::garb::{Dress, Gown};
use crate::kits::place::Union;
use crate::kits::pose::{Joints, Sides};
use crate::kits::prims::{Blade, Diff, Inter, Plane};
use crate::kits::wizard::Crystal;
use crate::kits::{biped, garb, human, parts, pose, townsfolk};
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Local, Op, Prim, Ring, Sphere, add};
use crate::{Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

pub const CLASS: Class = Class {
    key: "druid",
    flags: &[],
    headgear: &["circlet", "none"],
    base: Style::Earth,
    stance: Stance {
        pelvis_rot: v(0.0, 4.0, 0.0),
        chest_rot: v(0.0, -3.0, 0.0),
        head_rot: v(4.0, 0.0, 12.0),
        toe: Sides(v(-0.17, -0.98, 0.0), v(0.259, -0.966, 0.0)),
        elbow_pole: Sides(v(-0.6, 1.0, -0.4), v(0.7, 0.9, -0.5)),
        feet: Pair([(-1.71, 0.3), (2.39, -1.08)]),
        crouch: 0.985,
        pelvis_xy: (-0.4, 0.5),
        hands: Sides(v(-0.32, -4.45, -7.47), v(-0.19, -4.85, -8.83)),
        ..Stance::PLAIN
    },
    kit: || Box::new(Kit::default()),
};

/// What later parts need to know of earlier ones.
#[derive(Default)]
struct Kit {
    b: V3,
    t: V3,
    mant: Option<Shape>,
    robe: Option<Gown>,
    sd: V3,
    waist: V3,
    zb: f64,
}

impl ClassKit for Kit {
    fn body_ops(&mut self, _cfg: &Cfg, hero: &Hero) -> (Vec<Op>, Vec<Op>) {
        let j = hero.j;
        let b = hero.body.bulk;
        let mut ops = pose::torso(&j, 0.1 + hero.body.belly, 0.95 * hero.body.chest_mul);
        for sx in [-1.0, 1.0] {
            ops.extend(pose::arm(&j, sx, 1.0 * b, true));
        }
        (ops, vec![])
    }

    fn dress(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (jj, s, gi) = (hero.j, hero.s, hero.girth);
        let (rp, rc) = (hero.rp, hero.rc);
        let mut rng = Rng::new(hero.seed);
        let (pel, waist, zb) = (jj.pelvis, self.waist, self.zb);
        let b = hero.body.bulk;
        f.add(self.robe.clone().expect("set by setup"), 0.8);
        let (kn, an) = (jj.knee[1.0], jj.ankle[1.0]);
        let zk = kn[2] - 0.2 * s;
        let slit = move |p: V3| {
            let t = ((kn[2] - p[2]) / (kn[2] - an[2])).clamp(0.0, 1.0);
            let cx = kn[0] + (an[0] - kn[0]) * t;
            let cy = kn[1] + (an[1] - kn[1]) * t;
            let w = 0.6 * s * ((zk - p[2]) / (zk - zb).max(0.001)).clamp(0.0, 1.0);
            ((p[0] - cx).abs() - w).max(p[2] - zk).max((zb - 0.6 - p[2]).max(p[1] - (cy + 0.3 * s)))
        };
        f.sub(Func(slit, v(kn[0] - 2.0, kn[1] - 6.0, zb - 1.5), v(kn[0] + 3.0, kn[1] + 3.0, zk + 0.5)), 0.1);
        for sx in [-1.0, 1.0] {
            f.apply_each(&pose::leg(&hero.j, sx, 1.0 * b));
            let (bo, de) = wear::footwear(cfg, hero, sx, "bare", 0.42, true);
            f.apply_each(&bo);
            f.apply_each(&de);
        }
        for sx in [-1.0, 1.0] {
            // rolled sleeve cuffs
            let (el, wr) = (jj.elbow[sx], jj.wrist[sx]);
            f.add(Ring(el.lerp(wr, 0.2), (wr - el).unit(), 0.88 * s * b, cfg.r_feature(0.3)), 0.2);
        }
        garb::cloth_noise(f, hero.seed, 0.05, 1.4, &[(jj.head, 3.0 * hero.hs)]);
        let mant = self.mant.clone();
        if let Some(mant) = mant {
            f.add(&mant, 0.35);
            let hood_c = f.surface_point(hero.pc(v(0.0, 0.4, 1.5)), rc * v(0.0, 1.0, 0.0), 8.0 * s);
            if let Some(hq) = hood_c {
                let bk = rc * v(0.0, 1.0, 0.0);
                f.add(Ellipsoid(hq + bk * 0.25 * s + UP * 0.35 * s, v(2.5, 1.4, 1.5) * s * gi, rc), 0.5);
                f.add(Ellipsoid(hq + bk * 0.45 * s - UP * 0.95 * s, v(2.3, 1.3, 1.1) * s * gi, rc * rotz(8.0)), 0.5);
                f.sub(
                    Cone(
                        hq + bk * 1.7 * s + rc * v(-2.4, 0.0, -0.35) * s,
                        hq + bk * 1.75 * s + rc * v(2.4, 0.0, -0.15) * s,
                        0.14,
                        0.14,
                    ),
                    0.1,
                );
            }
            let ravsite = f.surface_point(jj.sh[1.0] + v(0.3, 0.0, 0.0), UP, 8.0);
            let sc = cfg.pick(1.0, 1.3) * 0.75_f64.max(s);
            for row in 0..3 {
                let n_row = cfg.choose(16, 10);
                let step = (2.0 * PI - 2.0 * 26.0_f64.to_radians()) / n_row as f64;
                for j in 0..n_row {
                    let phi = 26.0_f64.to_radians() + step * (j as f64 + 0.5 * (row % 2) as f64) + rng.normal(0.0, 0.03);
                    let yl = 0.2 - 3.3 * phi.cos();
                    let Some(q) = f.surface_point(
                        hero.pc(v(0.0, 0.3, hem_z(&jj, yl) + 0.75 + 0.9 * row as f64)),
                        rc * v(phi.sin(), -phi.cos(), 0.0),
                        9.0 * s * gi,
                    ) else {
                        continue;
                    };
                    if mant.at(q).abs() > 0.3 {
                        continue;
                    }
                    let nrm = human::grad(f, q);
                    let dn = -UP + nrm * UP.dot(nrm);
                    if dn.len() < 0.35 {
                        continue;
                    }
                    let dn = dn.unit();
                    if hood_c.is_some_and(|c| (q - c).len() < 2.4 * s) || ravsite.is_some_and(|r| (q - r).len() < 2.0) {
                        continue;
                    }
                    let tl = (cfg.choose(11, 5) as f64).to_radians();
                    let dd = dn * tl.cos() + nrm * tl.sin();
                    let p0 = q - nrm * cfg.pick(0.05, 0.25);
                    if row == 0 && j % 3 == 2 {
                        // feather
                        let lnln = 2.0 * sc;
                        let pts = vec![p0, p0 + dd * lnln * 0.5, p0 + dd * lnln];
                        f.add(
                            Blade::new(
                                &pts,
                                &cfg.choose([0.2, 0.36, 0.14], [0.3, 0.45, 0.35]).map(|r: f64| r * sc),
                                cfg.pick(0.66, 1.35),
                                nrm,
                            ),
                            0.05,
                        );
                        f.add(Cone(p0 + nrm * 0.05, pts[2] + nrm * 0.05, cfg.r_feature(0.12), cfg.r_feature(0.12)), 0.04);
                    } else {
                        let lnln = 1.6 * sc;
                        f.add(
                            Blade::new(
                                &[p0, p0 + dd * lnln * 0.5, p0 + dd * lnln],
                                &cfg.choose([0.24, 0.52, 0.16], [0.35, 0.6, 0.4]).map(|r: f64| r * sc),
                                cfg.pick(0.64, 1.35),
                                nrm,
                            ),
                            0.05,
                        );
                    }
                }
            }
            if let Some(tq) = f.surface_point(hero.pc(v(0.0, 0.0, -0.2)), rc * v(0.0, -1.0, 0.0), 8.0 * s) {
                let sdv = hero.side_c;
                let tc = tq + hero.fwd_c * 0.25;
                let ts = 0.8_f64.max(s);
                f.add(Cone(tc - sdv * 0.7 * ts, tc + sdv * 0.7 * ts, 0.35 * ts, 0.35 * ts), 0.1);
                f.add(Sphere(tc + sdv * 0.72 * ts, 0.38 * ts), 0.06);
                f.add(Ring(tc - sdv * 0.45 * ts, sdv.unit(), 0.5 * ts, cfg.r_feature(0.15)), 0.06);
            }
        }
        let (axis_p, fwd_p) = (rp * UP, rp * v(0.0, -1.0, 0.0));
        let tm = 9.0 * s * gi;
        let belt = pose::surface_ring(f, waist, axis_p, fwd_p, 44, 0.15, tm, None);
        if !belt.is_empty() {
            f.apply_each(&parts::rope(
                &{
                    let mut all: Vec<V3> = belt.clone();
                    all.extend(vec![belt[0]]);
                    all
                },
                cfg.pick(0.4, 0.62),
            ));
        }
        let kd = rp * v(-0.55, -1.0, 0.0).unit();
        if let Some(kq) = f.surface_point(waist, kd, tm) {
            let kc = kq + kd * 0.2;
            let mk = basis(kd, UP);
            let ks = 0.8_f64.max(s);
            f.add(Ellipsoid(kc, v(0.75, 0.35, 0.4) * ks, mk * rotz(35.0)), 0.1);
            f.add(Ellipsoid(kc, v(0.75, 0.35, 0.4) * ks, mk * rotz(-35.0)), 0.1);
            for (ox, ln) in [(-0.3, 4.5), (0.35, 3.5)] {
                let mut pts = vec![kc];
                for dz in linspace(0.8, ln, 6) {
                    let o = waist - v(0.0, 0.0, dz * s) + rp * v(ox * s, 0.3 * s, 0.0);
                    let Some(q2) = f.surface_point(o, (kd + rp * v(ox * 0.4, 0.0, 0.0)).unit(), tm) else { continue };
                    pts.push(q2 + human::grad(f, q2) * 0.28);
                }
                if pts.len() > 2 {
                    f.apply_each(&parts::rope(&pts, cfg.pick(0.38, 0.6)));
                    let e = pts[pts.len() - 1];
                    for tt in [-0.3_f64, 0.0, 0.3] {
                        f.add(Cone(e, e + v(tt * 0.6, 0.1 * tt.abs(), -0.8), cfg.r_feature(0.18), cfg.r_feature(0.15)), 0.05);
                    }
                }
            }
        }
        if let Some(qp) = f.surface_point(v(pel[0], pel[1] - 0.05, waist[2] - 1.45 * s), rp * v(1.0, -0.2, 0.0).unit(), tm) {
            let nn = human::grad(f, qp);
            let mp = basis(nn, UP);
            let ps = 0.8_f64.max(s);
            let c = qp + nn * 0.4 * ps;
            f.add(Ellipsoid(c, v(0.7, 0.85, 0.5) * ps, mp), 0.2);
            f.add(Ellipsoid(c + UP * 0.45 * ps + nn * 0.1, v(0.72, 0.4, 0.5) * ps, mp * rotx(-18.0)), 0.12);
            f.add(Ring(c + UP * 0.55 * ps, (UP + nn * 0.2).unit(), 0.45 * ps, cfg.r_feature(0.15)), 0.06);
            f.add(Cone(c + UP * 1.35 * ps, c + UP * 0.6 * ps + nn * 0.1, cfg.r_feature(0.15), cfg.r_feature(0.15)), 0.08);
        }
        if let Some(qb) = f.surface_point(v(pel[0], pel[1] - 0.05, waist[2] - 0.7 * s), rp * v(0.72, -0.7, 0.0).unit(), tm) {
            let nb = human::grad(f, qb);
            let top = qb + nb * 0.35;
            let down = (v(0.0, 0.0, -1.0) + nb * 0.3).unit();
            f.apply_each(&townsfolk::herb_bundle_ops(
                cfg,
                top,
                down,
                0.8 * 0.8_f64.max(s),
                6,
                2.4 * 0.8_f64.max(s),
                hero.seed,
                0.45,
                true,
            ));
            f.add(Ring(top + down * 0.5, down.unit(), 0.34, cfg.r_feature(0.14)), 0.04);
            f.add(Cone(top + UP * 0.7, top + down * 0.2, cfg.r_feature(0.15), cfg.r_feature(0.15)), 0.06);
        }
        Ok(())
    }

    fn hands(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (jj, s) = (hero.j, hero.s);
        let (rh, lh) = (jj.hand[-1.0], jj.hand[1.0]);
        let hm = hero.body.hand_mul;
        f.apply_each(&pose::open_hand(cfg, lh, v(0.1, -1.0, 0.25), v(0.0, 0.0, 1.0), s * hm, 1.0));
        let sb = lh + UP * 0.35 * s; // seedling from the palm
        let stst = sb + UP * 2.4 * 0.8_f64.max(s) + v(0.0, -0.05, 0.0);
        f.add(Cone(sb - UP * 0.2, stst, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.1);
        for sx in [-1.0, 1.0] {
            let ld = v(sx * 0.9, -0.2, 0.4).unit();
            let nl = (UP - ld * UP.dot(ld)).unit();
            f.add(
                Blade::new(
                    &[stst - ld * 0.1, stst + ld * 0.8, stst + ld * 1.8],
                    &cfg.choose(vec![0.2, 0.45, 0.06], vec![0.55, 0.7, 0.5]),
                    cfg.pick(0.64, 1.25),
                    nl,
                ),
                0.1,
            );
        }
        let (b, tt, sd) = (self.b, self.t, self.sd);
        let (r_foot, r_top) = (cfg.r_haft(0.7), cfg.r_haft(0.55));
        let rs = r_top;
        let l = (tt - b).len();
        let uu = sd.cross(v(0.3, 0.6, 0.1)).unit();
        let vv = sd.cross(uu);
        let t_h = (rh - b).len() / l;
        let mut shaft: Vec<V3> = Vec::new();
        for t in linspace(0.0, 1.0, 26) {
            let env = 1.0_f64.min(t * l / 2.0) * ((t - t_h).abs() * l / 2.5).clamp(0.0, 1.0) * 1.0_f64.min((1.0 - t) * l / 1.5);
            shaft.push(b + sd * (t * l) + (uu * (t * 9.0 + 0.4).sin() + vv * (t * 7.0 + 1.1).cos()) * (0.25 * env));
        }
        let rr = (0..shaft.len()).map(|i| r_foot + (r_top - r_foot) * i as f64 / (shaft.len() as f64 - 1.0)).collect::<Vec<_>>();
        biped::tube(f, &shaft, &rr, 0.05, false);
        for tt2 in [0.14, 0.3, 0.7, 0.8, 0.9] {
            let i = (tt2 * (shaft.len() as f64 - 1.0)).round_ties_even() as usize;
            if (tt2 - t_h).abs() * l < 1.6 {
                continue;
            }
            let r0 = rr[i] * 1.15;
            f.add(Ellipsoid(shaft[i], v(r0, r0, r0 * 2.5), basis(sd, uu)), 0.3);
        }
        if !cfg.fdm {
            for i in 0..120 {
                let t = 0.5 + 0.42 * i as f64 / 119.0;
                let a = i as f64 * 0.42;
                let j = ((t * (shaft.len() as f64 - 1.0)) as usize).min(shaft.len() - 1);
                let q = shaft[j] + (uu * a.cos() + vv * a.sin()) * rr[j] * 0.98;
                if (q - rh).len() > 1.4 {
                    f.sub(Sphere(q, 0.12), 0.03);
                }
            }
        }
        let tttt = shaft[shaft.len() - 1];
        let cr = tttt + sd * 1.9;
        f.add(Ellipsoid(tttt, v(rs * 1.5, rs * 1.5, rs * 1.3), basis(sd, uu)), 0.2);
        f.add(Crystal::new(cr, sd, cfg.pick(0.7, 0.95), (1.2, 1.5), 58.0, 10.0), 0.03);
        let mut twig_sites: Vec<(V3, V3, f64)> = Vec::new();
        for kk in 0..4 {
            let a0 = kk as f64 * PI / 2.0 + 0.4;
            let (mut path, mut rrs) = (vec![], vec![]);
            for t in linspace(0.0, 1.0, 10) {
                let rho = interp(t, &[0.0, 0.3, 0.75, 1.0], &[0.4, 0.98, 0.98, 0.6]) + cfg.pick(0.0, 0.25);
                let a = a0 + 2.3 * t + 0.1 * (t * 9.0 + kk as f64).sin();
                let pt = tttt + sd * interp(t, &[0.0, 1.0], &[-0.3, 3.35]) + (uu * a.cos() + vv * a.sin()) * rho;
                path.push(pt);
                rrs.push((rs * 0.8).max(cfg.pick(0.0, 0.65)) * (1.0 - t) + cfg.pick(0.3, 0.65) * t);
                twig_sites.push((pt, uu * a.cos() + vv * a.sin(), t));
            }
            biped::tube(f, &path, &rrs, 0.1, false);
        }
        let leaf_t = cfg.pick(0.62, 1.2);
        for (kk, tt2) in [(0, 0.2), (1, 0.5), (2, 0.75), (3, 0.3), (0, 0.85), (2, 0.4)] {
            let (pt, rd, _) = twig_sites[kk * 10 + (tt2 * 9.0) as usize];
            let dd = (rd * 0.9 + sd * 0.7 + sd.cross(rd) * 0.2).unit();
            f.add(Cone(pt, pt + dd * 0.7, cfg.pick(0.3, 0.5), cfg.pick(0.3, 0.5)), 0.08);
            f.add(long_ell(pt + dd * 1.35, dd, rd, cfg.pick(0.8, 1.0), cfg.pick(0.4, 0.6), leaf_t), 0.08);
        }
        for (tt2, sg) in [(t_h + 0.045 + 1.2 / l, -1.0), (t_h - 0.06 - 1.0 / l, 1.0)] {
            let i = (tt2.max(0.05).min(0.95) * (shaft.len() as f64 - 1.0)).round_ties_even() as usize;
            let dd = v(-0.8 * sg, -0.3, 0.6).unit();
            f.add(Cone(shaft[i], shaft[i] + dd * 0.6, cfg.r_feature(0.15), cfg.r_feature(0.15)), 0.08);
            f.add(long_ell(shaft[i] + dd * 1.2, dd, UP, 0.8, 0.4, leaf_t), 0.08);
        }
        let back = v(-0.8, 0.45, 0.2);
        let (fb, fd) = hero.fist(cfg, rh, sd, back, (r_foot + r_top) / 2.0);
        f.apply_each(&fb);
        f.apply_each(&fd);
        (hero.race.hand_detail)(cfg, f, hero, rh, sd, back)?;
        if !hero.has("wings") && !hero.has("no_raven") {
            raven(cfg, f, &jj);
        }
        Ok(())
    }

    fn headgear(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, _p: Local) -> Result<()> {
        if hero.cover != "circlet" {
            return Ok(());
        }
        let (j2, p2) = fitted(hero, 1.0);
        circlet(cfg, f, hero, &j2, p2);
        Ok(())
    }

    fn prims(&mut self, _cfg: &Cfg, _hero: &Hero) -> Vec<Op> {
        {
            let mut all: Vec<Op> = vec![add(self.robe.clone().expect("set by setup"), 0.0)];
            all.extend(opt_op(self.mant.clone()));
            all
        }
    }

    fn setup(&mut self, cfg: &Cfg, hero: &mut Hero) -> Result<()> {
        let (j, s, gi) = (hero.j, hero.s, hero.girth);
        let (pel, rp) = (j.pelvis, hero.rp);
        self.waist = pel + rp * (v(0.0, 0.0, 1.3) * s);
        let (kn, an) = (j.knee[1.0], j.ankle[1.0]);
        self.zb = kn.lerp(an, 0.55)[2];
        self.robe = Some(Gown::new(
            Dress {
                c: v(pel[0], pel[1] - 0.05 * s, 0.0),
                rx: 3.2 * s * gi,
                ry: 2.6 * s * gi,
                z_top: self.waist[2] + 0.6 * s,
                z_bot: self.zb,
                flare: 0.25,
                folds: (0.26, 12.0),
                hem_amp: 0.25,
                bead: cfg.pick(0.45, 0.7),
                back_bulge: 0.4,
            },
            0.0,
            hero.seed,
            0.0,
            (0.0, 0.0),
        ));
        self.mant = (!hero.has("no_cloak")).then(|| Arc::new(mantle_prim(&j)) as Shape);
        let rh = j.hand[-1.0];
        self.b = v(rh[0] - 1.4 * s, rh[1] - 0.8 * s, hero.h - 0.2);
        self.sd = (rh - self.b).unit();
        self.t = self.b + self.sd * ((j.crown[2] + 1.0 * s - self.b[2]) / self.sd[2]);
        hero.extents.push(self.t + self.sd * 4.0);
        Ok(())
    }
}

pub fn rotz(deg: f64) -> M3 {
    let a = deg.to_radians();
    M3([v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0), v(0.0, 0.0, 1.0)])
}

pub fn rotx(deg: f64) -> M3 {
    let a = deg.to_radians();
    M3([v(1.0, 0.0, 0.0), v(0.0, a.cos(), a.sin()), v(0.0, -a.sin(), a.cos())])
}

/// Local-chest z of the mantle hem at local y.
pub fn hem_z(_j: &Joints, y_local: f64) -> f64 {
    -0.5 - 0.22 * y_local
}

pub fn fm(cfg: &Cfg, x: f64, m: f64) -> f64 {
    if cfg.fdm { x.max(m) } else { x }
}

/// Upright raven (about 6 mm) on the left shoulder, facing forward-left.
pub fn raven(cfg: &Cfg, f: &mut Field, j: &Joints) {
    let sh = j.sh[1.0];
    let Some(q) = f.surface_point(sh + v(0.3, 0.0, 0.0), UP, 8.0) else { return };
    let th = fm(cfg, 0.5, 1.25);
    let rv = v(0.45, -0.85, 0.0).unit();
    let side = rv.cross(UP);
    let side = if side[0] > 0.0 { side } else { -side };
    let bd = (rv * 55.0_f64.to_radians().cos() + UP * 55.0_f64.to_radians().sin()).unit();
    let bc = q + bd * 1.05;
    let mb = basis(bd, rv); // columns: side, forward-ish, along the body
    f.add(Ellipsoid(bc, v(0.95, 1.0, 1.5), mb), 0.2); // body
    let hc = bc + bd * 1.6 + rv * 0.15;
    f.add(Sphere(hc, 0.85), 0.25); // head
    let bdh = (rv * 0.97 + UP * -0.05).unit();
    f.add(Sphere(hc + bdh * 0.2 + UP * 0.5, 0.5), 0.3); // forehead bump
    let a0 = hc + bdh * 0.6;
    f.add(Cone(a0, a0 + bdh * 1.3 + UP * -0.4, 0.4, cfg.r_feature(0.15)), 0.1); // thick hooked beak
    f.add(Cone(a0 + UP * -0.15, a0 + bdh * 0.9 + UP * -0.38, 0.3, cfg.r_feature(0.12)), 0.08);
    for sx in [-1.0, 1.0] {
        let e = hc + (side * sx * 0.9 + bdh * 0.45 + UP * 0.2).unit() * 0.85;
        f.add(Sphere(e, 0.16), 0.03); // eyes
        f.sub(Sphere(e + (e - hc).unit() * 0.2, 0.2), 0.03);
    }
    for dx in [-0.25, 0.0, 0.25] {
        // throat feathers
        f.add(Sphere(hc - UP * 0.6 + bdh * 0.4 + side * dx, 0.24), 0.12);
    }
    // folded wings: three overlapping flat feather layers per side, pointing back and down
    for sx in [-1.0, 1.0] {
        let sdv = side * sx;
        for (i, ln) in [1.6, 2.0, 2.4].into_iter().enumerate() {
            let root = bc + bd * (0.7 - 0.35 * i as f64) + sdv * (0.78 + 0.1 * i as f64);
            let dw = (-bd * 1.0 + sdv * 0.12 - rv * 0.1 * i as f64).unit();
            let nw = (sdv - dw * sdv.dot(dw)).unit();
            let pts = vec![root, root + dw * ln * 0.5, root + dw * ln];
            f.add(Blade::new(&pts, &cfg.choose(vec![0.35, 0.38, 0.12], vec![0.55, 0.6, 0.45]), th, nw), 0.1);
        }
    }
    // tail: three overlapping flat feathers fanning slightly, resting on the mantle
    let tdir0 = (-rv * 1.0 + UP * -0.45).unit();
    for ang in [-10.0, 0.0, 10.0] {
        let dd = rotz(ang) * tdir0;
        let root = bc - bd * 1.25 + UP * 0.1;
        let nt = (UP - dd * UP.dot(dd)).unit();
        f.add(
            Blade::new(
                &[root, root + dd * 0.9, root + dd * 1.8],
                &cfg.choose(vec![0.28, 0.4, 0.2], vec![0.55, 0.6, 0.5]),
                th,
                nt,
            ),
            0.12,
        );
    }
    // feet gripping the mantle
    for sx in [-1.0, 1.0] {
        let top = bc - bd * 1.0 + side * sx * 0.45;
        let Some(p) = f.surface_point(top - UP * 3.0, UP, 6.0) else { continue };
        let nn = human::grad(f, p);
        f.add(Cone(top, p + nn * 0.05, cfg.r_feature(0.2), cfg.r_feature(0.2)), 0.1);
        for ang in [-35.0, 0.0, 35.0] {
            let d = rotz(ang) * rv;
            let d = (d - nn * d.dot(nn)).unit();
            f.add(Cone(p + nn * 0.08, p + d * 0.75 + nn * 0.02, cfg.r_feature(0.2), cfg.r_feature(0.17)), 0.1);
        }
        let d = (-rv - nn * (-rv).dot(nn)).unit();
        f.add(Cone(p + nn * 0.08, p + d * 0.5, cfg.r_feature(0.2), cfg.r_feature(0.17)), 0.1);
    }
}

/// Ellipsoid with its long radius rl along long_dir, thin radius rt along thin_hint, width rw.
pub fn long_ell(c: V3, long_dir: V3, thin_hint: V3, rl: f64, rw: f64, rt: f64) -> impl Prim + 'static {
    Ellipsoid(c, v(rw, rt, rl), basis(long_dir, thin_hint))
}

/// Circlet of woven twigs round the brow with leaves and two small branching antler tines.
pub fn circlet(cfg: &Cfg, f: &mut Field, hero: &Hero, j2: &Joints, p2: Local) {
    let hs = j2.hs;
    let ring =
        linspace(-PI, PI, 37).map(|a| p2.p(v(2.15 * a.sin(), 0.25 - 2.45 * a.cos(), 0.75 + 0.25 * a.cos()))).collect::<Vec<_>>();
    for j in 0..2 {
        // two twisted twigs
        let tw = ring
            .iter()
            .copied()
            .zip(linspace(-PI, PI, 37))
            .map(|(q, a)| q + hero.rh * v(0.0, 0.0, 0.12 * (6.0 * a + j as f64 * PI).sin()) * hs)
            .collect::<Vec<_>>();
        biped::tube(f, &tw, &[cfg.r_feature(cfg.pick(0.2, 0.32) * 1.0_f64.max(hs))], 0.06, false);
    }
    for i in (0..36).step_by(3) {
        // leaves pointing back along the band
        let a = -PI + 2.0 * PI * i as f64 / 36.0;
        if a.abs() > 2.5 {
            continue;
        }
        let q = ring[i];
        let out = (q - p2.p(v(0.0, 0.25, 0.75))).unit();
        let tg = (ring[i + 1] - ring[i]).unit();
        let c = q + out * 0.15 * hs + tg * 0.5 * hs;
        f.add(long_ell(c, (tg + hero.rh * v(0.0, 0.0, 0.3)).unit(), out, 0.7 * hs, 0.32 * hs, cfg.pick(0.5, 1.0)), 0.06);
    }
    if hero.has("horns") {
        return;
    }
    for sx in [-1.0, 1.0] {
        // antler tines rising from the band above the temples
        let root = p2.p(v(sx * 1.75, -0.6, 1.4));
        let tip = p2.p(v(sx * 2.45, 0.1, 3.0));
        let mid = root.lerp(tip, 0.5) + hero.rh * v(sx * 0.25, 0.0, 0.0) * hs;
        biped::tube(
            f,
            &[root, mid, tip],
            &[cfg.r_feature(0.32 * hs), cfg.r_feature(0.26 * hs), cfg.r_feature(0.18 * hs)],
            0.08,
            false,
        );
        let br = root.lerp(tip, 0.45);
        f.add(Cone(br, br + hero.rh * v(sx * 0.1, -0.7, 0.55) * hs, cfg.r_feature(0.22 * hs), cfg.r_feature(0.15 * hs)), 0.06);
    }
}

/// Short shoulder mantle: a rounded shell over the shoulders to mid-upper-arm and mid-back, open at
/// the throat. Returns the prim.
pub fn mantle_prim(j: &Joints) -> impl Prim + 'static {
    let (s, rc) = (j.s, j.rc);
    let pc = Local { c: j.chest, r: rc, s: s };
    let e = |q: V3, r: V3| Ellipsoid(pc.p(q), r * s, rc);
    let up = rc * UP;
    let fwd = rc * v(0.0, -1.0, 0.0);
    let mut parts: Vec<Box<dyn Prim>> = vec![
        Box::new(e(v(0.0, 0.3, 1.9), v(4.6, 2.5, 1.95))),
        Box::new(e(v(0.0, 0.2, -0.2), v(3.85, 2.7, 2.75))),
        Box::new(e(v(0.0, 0.8, 0.8), v(3.0, 2.2, 2.7))),
    ];
    for sx in [-1.0, 1.0] {
        let (sh, el) = (j.sh[sx], j.elbow[sx]);
        parts.push(Box::new(Cone(sh + v(0.0, 0.0, 0.2), sh.lerp(el, 0.55), 2.0 * s, 1.7 * s)));
    }
    let outer = Union(parts, 0.5 * s);
    let m = Inter(outer, Plane(pc.p(v(0.0, 0.0, -0.5)), (-up + fwd * 0.22).unit()), 0.5 * s);
    let vv = Cone(pc.p(v(0.0, -3.7, -1.2)), pc.p(v(0.0, -2.4, 3.0)), 0.6 * s, 1.2 * s);
    Diff(m, vv, 0.25 * s)
}
