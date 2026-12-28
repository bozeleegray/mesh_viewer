//! Paladin: knight in full plate standing square in salute, a longsword held upright before the face, a heater
//! shield with a cross pattee on the left forearm (port of the Dragonborn Paladin detail pass, #27, onto any
//! race; the race supplies the head, and tails, scales and claws where it has them).
//!
//! Armour: a breastplate grown over the torso with a medial ridge, a rolled trim at the waist and an engraved
//! line above it; a two-lame gorget; pauldrons of a square-cut cap with a rolled rim and four flaring, riveted
//! lames over the top and outside of the arm; vambraces with rolled cuffs and rounded elbow cops; cuisses over
//! the front and outside of the thighs with rolled lower edges, winged poleyns, closed greaves with rolled
//! lower edges and four overlapping sabaton lames on each foot. A belt with a buckle; a tabard hanging front
//! and back from the belt to below the knees in deep folds, a raised diamond badge on the front panel; a cloak
//! with irregular folds deepening toward a rolled hem, a yoke sloping up to a rolled collar, a round clasp on
//! each shoulder. Longsword: bevelled blade with a fuller, ricasso, cross-guard with swept wing tips, a raised
//! langet, wrapped grip and wheel pommel. Shield: a flat-topped heater with a rolled rim and a raised cross
//! pattee with a sunken boss. The head is bare to show the race. Flagstone base.
use crate::bases::Style;
use crate::geom::{M3, Pair, V3, basis, linspace, v};
use crate::heroes::core::{Hero, Stance};
use crate::heroes::{Class, ClassKit, wear};
use crate::kits::garb::Drape;
use crate::kits::place::Union;
use crate::kits::pose::Sides;
use crate::kits::prims::{Cloak, Disc, Inter, Plane, Plate, Skirt};
use crate::kits::{arms, biped, common, garb, human, outfit, pose, townsfolk};
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Ring, Sphere, add};
use crate::{Cfg, Result};
use std::f64::consts::PI;

pub const CLASS: Class = Class {
    key: "paladin",
    flags: &[],
    headgear: &["none"],
    base: Style::Flagstone,
    stance: Stance {
        pelvis_rot: v(0.0, 0.0, -4.0),
        chest_rot: v(-2.0, 0.0, -4.0),
        head_rot: v(0.0, 0.0, 0.0),
        toe: Sides(v(-0.3, -0.95, 0.0), v(0.3, -0.95, 0.0)),
        knee_pole: Sides(v(-0.15, -1.0, 0.0), v(0.15, -1.0, 0.0)),
        elbow_pole: Sides(v(-1.0, 0.2, -0.8), v(1.0, 0.4, -0.5)),
        feet: Pair([(-2.17, 0.38), (2.17, -1.13)]),
        crouch: 0.971,
        pelvis_xy: (0.0, 0.71),
        hands: Sides(v(3.7, -5.6, -3.9), v(0.68, -2.03, -10.57)),
    },
    kit: || Box::new(Kit::default()),
};

/// What later parts need to know of earlier ones.
#[derive(Default)]
struct Kit {
    blade: f64,
    cloak: Option<Cloak>,
    sax: V3,
    tip: V3,
    z_sh: f64,
    zt: f64,
}

impl ClassKit for Kit {
    fn body_ops(&mut self, cfg: &Cfg, hero: &Hero) -> (Vec<Op>, Vec<Op>) {
        let j = hero.j;
        let b = hero.body.bulk;
        let mut ops = pose::torso(&j, hero.body.belly, 1.12 * hero.body.chest_mul);
        let mut det: Vec<Op> = Vec::new();
        for sx in [-1.0, 1.0] {
            ops.extend(pose::arm(&j, sx, 1.12 * b, false));
            ops.extend(pose::leg(&j, sx, 1.1 * b));
            let (bo, de) = wear::footwear(cfg, hero, sx, "boots", 0.45, false);
            ops.extend(bo);
            det.extend(de);
        }
        (ops, det)
    }

    fn dress(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (j, s, gi) = (hero.j, hero.s, hero.girth);
        let (rp, up_c, fwd_c) = (hero.rp, hero.up_c, hero.fwd_c);
        let pel = j.pelvis;
        let zt = self.zt;
        let b = hero.body.bulk;
        let (rh, lh) = (j.hand[-1.0], j.hand[1.0]);
        let arms = [-1.0, 1.0].into_iter().map(|sx| (j.sh[sx], j.elbow[sx])).collect::<Vec<_>>();
        let neck_c = j.neck;
        let bp_region = move |w: V3| {
            let d = (zt + 0.9 * s - w[2]).max(1.5 * s - ((w[0] - neck_c[0]).powi(2) + (w[1] - neck_c[1]).powi(2)).sqrt());
            d.max(w[2] - (neck_c[2] - 0.4 * s))
        };
        let taper = move |w: V3| {
            let mut ww: f64 = 1.0;
            for (c, e) in arms.iter().copied() {
                let ab = e - c;
                let tt = (((w[0] - c[0]) * ab[0] + (w[1] - c[1]) * ab[1] + (w[2] - c[2]) * ab[2]) / ab.dot(ab)).clamp(-0.3, 1.0);
                let dd = ((w[0] - c[0] - ab[0] * tt).powi(2)
                    + (w[1] - c[1] - ab[1] * tt).powi(2)
                    + (w[2] - c[2] - ab[2] * tt).powi(2))
                .sqrt();
                ww = ww.min(((dd - 1.9 * s * b) / 0.8).clamp(0.0, 1.0));
            }
            ww
        };
        let rr = 7.0 * s * gi;
        townsfolk::shell_panel(
            f,
            cfg.pick(0.5, 0.65),
            bp_region,
            v(pel[0] - rr, pel[1] - rr, zt),
            v(pel[0] + rr, pel[1] + rr, neck_c[2] - 0.2 * s),
            0.06,
            taper,
        );
        let med =
            linspace(-2.6, 2.0, 8).map(|z| f.surface_point(hero.pc(v(0.0, 0.2, z)), fwd_c, 6.0 * s * gi)).collect::<Vec<_>>();
        outfit::ridge_line(f, &med.iter().copied().flatten().collect::<Vec<_>>(), cfg.r_feature(0.25), 0.1, 1.8);
        let wz = v(pel[0], pel[1], zt + 1.0 * s);
        let trim = pose::surface_ring(f, wz, rp * v(0.0, 0.0, 1.0), rp * v(0.0, -1.0, 0.0), 44, 0.05, 8.0 * s * gi, None);
        if !trim.is_empty() {
            biped::tube(
                f,
                &{
                    let mut all: Vec<V3> = trim.clone();
                    all.extend(trim[..1].to_vec());
                    all
                },
                &[cfg.r_feature(0.3)],
                0.08,
                false,
            );
        }
        if !cfg.fdm {
            let eng = pose::surface_ring(
                f,
                wz + v(0.0, 0.0, 0.75 * s),
                rp * v(0.0, 0.0, 1.0),
                rp * v(0.0, -1.0, 0.0),
                44,
                0.0,
                8.0 * s * gi,
                None,
            );
            if !eng.is_empty() {
                townsfolk::groove_line(
                    f,
                    &{
                        let mut all: Vec<V3> = eng.clone();
                        all.extend(eng[..1].to_vec());
                        all
                    },
                    0.07,
                    0.03,
                    0.02,
                    1.6,
                );
            }
        }
        for (dz, r) in [(0.55, 2.35), (1.25, 2.0)] {
            // gorget
            let c0 = j.neck - up_c * (1.6 - dz) * s;
            let hl = cfg.pick(0.35, 0.6) * 0.75_f64.max(s);
            f.add(Cone(c0 - up_c * hl, c0 + up_c * hl, r * s * gi, (r - 0.2) * s * gi), 0.08);
            f.add(Ring(c0 + up_c * hl, up_c.unit(), (r - 0.2) * s * gi, cfg.r_feature(0.18)), 0.04);
        }
        // belt and tabard
        let bc0 = v(pel[0], pel[1], zt + 0.35 * s);
        let belt = pose::surface_ring(f, bc0, rp * v(0.0, 0.0, 1.0), rp * v(0.0, -1.0, 0.0), 44, 0.1, 8.0 * s * gi, None);
        pose::add_strap(f, &belt, bc0, cfg.fdm_min(0.75 * s, 1.3), cfg.fdm_min(0.42, 1.0), true, 0.1, 2.5);
        if !belt.is_empty() {
            wear::buckle(
                cfg,
                f,
                belt.iter()
                    .copied()
                    .min_by(|&a, &b| a.dot(rp * v(0.0, 1.0, 0.0)).total_cmp(&b.dot(rp * v(0.0, 1.0, 0.0))))
                    .expect("a point"),
                s,
            );
        }
        let kz = j.knee[1.0][2] - 1.6 * s;
        let tttt = cfg.pick(0.8, 1.35);
        let yf = f.surface_point(v(pel[0], pel[1], zt), v(0.0, -1.0, 0.0), 8.0 * s * gi).map_or(pel[1] - 3.0 * s, |q| q[1]);
        let yb = f.surface_point(v(pel[0], pel[1], zt), v(0.0, 1.0, 0.0), 8.0 * s * gi).map_or(pel[1] + 3.0 * s, |q| q[1]);
        f.add(
            Drape::new(
                pel[0],
                (1.75 * s * gi, 2.0 * s * gi),
                (yf - 0.35, yf - 0.95 * s),
                (zt + 0.2 * s, kz),
                tttt,
                hero.seed + 40,
                (2.1 * s, 0.42 * s, 0.3),
            ),
            0.1,
        );
        if !hero.has("tail") {
            f.add(
                Drape::new(
                    pel[0],
                    (1.85 * s * gi, 2.1 * s * gi),
                    (yb + 0.35, yb + 1.2 * s),
                    (zt + 0.2 * s, kz + 0.6 * s),
                    tttt,
                    hero.seed + 41,
                    (2.1 * s, 0.42 * s, 1.4),
                ),
                0.1,
            );
        }
        if let Some(q) = f.surface_point(v(pel[0], yf - 0.6, zt - 3.0 * s) + v(0.0, 2.0, 0.0), v(0.0, -1.0, 0.0), 4.0) {
            let nq = human::grad(f, q);
            let md = M3([(v(1.0, 0.0, 0.0) - nq * nq[0]).unit(), v(0.0, 0.0, 1.0), nq])
                * M3([v((PI / 4.0).cos(), (PI / 4.0).sin(), 0.0), v(-(PI / 4.0).sin(), (PI / 4.0).cos(), 0.0), v(0.0, 0.0, 1.0)]);
            f.add(Cuboid(q + nq * 0.05, v(0.75 * s, 0.75 * s, cfg.fdm_min(0.2, 0.45)), 0.08, md), 0.04);
        }
        garb::cloth_noise(f, hero.seed, 0.03, 1.3, &[(j.head, 4.5 * hero.hs), (rh, 2.0), (lh, 2.0), (j.chest, 4.5 * s)]);
        let cloak = self.cloak.clone();
        if let Some(_cloak) = cloak {
            dress_cloak(cfg, self, f, hero)?;
        }
        plate_limbs(cfg, f, hero)?;
        Ok(())
    }

    fn hands(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (j, s) = (hero.j, hero.s);
        let (rh, lh) = (j.hand[-1.0], j.hand[1.0]);
        let sax = self.sax;
        // small hero: thicker blade
        let thin = s < 0.9 && !cfg.fdm;
        let (g, ..) = arms::longsword(
            cfg,
            f,
            self.tip,
            -sax,
            v(0.0, -1.0, 0.0),
            self.blade,
            GRIP,
            thin.then_some(0.85),
            thin.then_some(0.45),
        );
        let nn = (v(0.0, -1.0, 0.0) - sax * v(0.0, -1.0, 0.0).dot(sax)).unit();
        let wd = nn.cross(-sax);
        for sg in [-1.0, 1.0] {
            let e = g - sax * (0.55 - 0.08 * 7.84) + wd * sg * 2.8;
            f.add(Cone(e, e + wd * sg * 0.35 - sax * 0.8, cfg.r_feature(0.34), cfg.r_feature(0.26)), 0.05);
        }
        f.add(
            Plate::new(g - sax * 0.75, -sax, wd, &[(0.0, -0.42), (1.25, 0.0), (0.0, 0.42)], cfg.pick(0.85, 1.25)).rounded(0.12),
            0.05,
        );
        let r_out = (v(-0.3, -1.0, 0.0) - sax * v(-0.3, -1.0, 0.0).dot(sax)).unit();
        let (fb, fd) = hero.fist(cfg, rh, sax, r_out, cfg.r_haft(0.45));
        f.apply_each(&fb);
        f.apply_each(&fd);
        (hero.race.hand_detail)(cfg, f, hero, rh, sax, r_out)?;
        let sh_n = v(0.75, -1.0, 0.0).unit();
        let (el, wr) = (j.elbow[1.0], j.wrist[1.0]);
        let fa = el.lerp(wr, 0.55);
        let t_s = cfg.pick(0.85, 1.2);
        let size = 1.0_f64.min(0.5 + 0.5 * s);
        let sc_c = fa + sh_n * (1.1 * s * hero.body.bulk + t_s / 2.0 + 0.25) + v(0.0, 0.0, -0.9 * s);
        let sc_c = wear::keep_on_base(hero, sc_c, 3.6 * size, 0.35);
        heater_cross(cfg, f, sc_c, sh_n, v(0.0, 0.0, 1.0), size);
        let axf = (wr - el).unit();
        for t in [0.3, 0.85] {
            f.add(Ring(el.lerp(wr, t), axf.unit(), 1.1 * s * hero.body.bulk, cfg.r_feature(0.3)), 0.06);
        }
        let l_ax = v(0.05, 0.1, 1.0).unit();
        let l_out = sh_n.cross(v(0.0, 0.0, 1.0)).unit() * -1.0;
        let (fb, fd) = hero.fist(cfg, lh, l_ax, l_out, 0.4);
        f.apply_each(&fb);
        f.apply_each(&fd);
        (hero.race.hand_detail)(cfg, f, hero, lh, l_ax, l_out)?;
        wear::gauntlet_lames(f, hero, &[(rh, r_out, -1.0), (lh, l_out, 1.0)]);
        Ok(())
    }

    fn prims(&mut self, _cfg: &Cfg, _hero: &Hero) -> Vec<Op> {
        self.cloak.iter().map(|q| add(q.clone(), 0.0)).collect()
    }

    fn setup(&mut self, cfg: &Cfg, hero: &mut Hero) -> Result<()> {
        let (j, s, gi) = (hero.j, hero.s, hero.girth);
        let pel = j.pelvis;
        self.zt = pel[2] + 1.0 * s;
        self.z_sh = j.chest[2] + 2.6 * s;
        self.cloak = None;
        if !hero.has("no_cloak") {
            self.cloak = Some(Cloak(Skirt {
                c: v(pel[0] - 0.1 * s, pel[1] + 1.2 * s, 0.0),
                rx: 4.1 * s * gi,
                ry: 2.95 * s * gi,
                z_top: self.z_sh,
                z_bot: hero.g + 2.3 * s,
                t: cfg.pick(1.15, 1.5),
                flare: 0.13,
                open: (1.4, 1.6),
                folds: (0.5 * 1.0_f64.min(s), 12.0),
                hem_amp: 0.22,
                vent: 0.0,
                yaw: 4.0,
            }));
        }
        self.sax = SWORD_UP.unit();
        self.blade = BLADE * 1.0_f64.min(0.55 + 0.45 * s);
        let rh = j.hand[-1.0];
        self.tip = rh + self.sax * (self.blade + 0.9 + GRIP / 2.0);
        hero.extents.push(self.tip + self.sax);
        Ok(())
    }
}

pub const HEATER: [(f64, f64); 9] =
    [(-3.3, 3.5), (3.3, 3.5), (3.3, 1.0), (2.95, -1.5), (2.0, -3.5), (0.0, -5.1), (-2.0, -3.5), (-2.95, -1.5), (-3.3, 1.0)];

pub const GRIP: f64 = 2.0;

pub const SWORD_UP: V3 = v(0.0, 0.06, 1.0);

pub const BLADE: f64 = 11.0;

pub fn plate_limbs(cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
    let (jj, s, g) = (hero.j, hero.s, hero.g);
    let b = hero.body.bulk;
    let pt = cfg.pick(0.02, 0.06);
    wear::pauldrons(cfg, f, hero, 4, v(2.15, 2.2, 1.15))?;
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (jj.sh[sx], jj.elbow[sx], jj.wrist[sx]);
        let axf = (wr - el).unit();
        f.add(Cone(el + axf * 0.6 * s, wr + axf * 0.1 * s, 1.15 * s * b, 0.95 * s * b), 0.08); // vambrace
        f.add(Ring(wr + axf * 0.05 * s, axf.unit(), 0.93 * s * b, cfg.r_feature(0.18)), 0.03);
        if !cfg.fdm {
            let eo = (el - sh.lerp(wr, 0.5)).unit();
            f.add(Ellipsoid(el + eo * 0.55 * s * b, v(0.8, 0.8, 0.42) * s * b, basis(eo, axf)), 0.1);
        }
        if hero.has("taur") {
            continue;
        }
        let (hp, kn, an) = (jj.hip[sx], jj.knee[sx], jj.ankle[sx]);
        let kfw = v(jj.toe[sx][0], jj.toe[sx][1], 0.0).unit();
        let side_k = kfw.cross(v(0.0, 0.0, 1.0));
        let th_ax = (kn - hp).unit();
        let cf = (kfw * 0.85 - side_k * sx * 0.55).unit();
        let (ca, cb) = (hp.lerp(kn, 0.18), kn - th_ax * 0.55 * s);
        f.add(Inter(Cone(ca, cb, 1.72 * s * b, 1.42 * s * b), Plane(ca.lerp(cb, 0.5) - cf * 0.15 * s, (-cf).unit()), 0.15), pt);
        f.add(
            Inter(Ring(cb, th_ax.unit(), 1.42 * s * b, cfg.r_feature(0.16)), Plane(cb - cf * 0.25 * s, (-cf).unit()), 0.05),
            0.03,
        );
        f.add(
            Ellipsoid(
                kn + kfw * 0.62 * s * b,
                v(1.15, 0.65, 1.15) * s * b,
                M3([0, 1, 2].map(|i| basis(kfw, v(0.0, 0.0, 1.0)).0[[0, 2, 1][i]])),
            ),
            0.15,
        );
        f.add(Ring(kn + kfw * 0.75 * s * b, kfw.unit(), 0.95 * s * b, cfg.r_feature(0.16)), 0.04);
        f.add(Ellipsoid(kn + kfw * 0.2 * s - side_k * sx * 0.85 * s * b, v(0.45, 0.8, 0.8) * s * b, M3::ID), 0.2);
        let sh_ax = (an - kn).unit();
        let (g0, g1) = (kn + sh_ax * 0.95 * s, an - sh_ax * 0.1 * s);
        f.add(Cone(g0, g1, 1.28 * s * b, 1.0 * s * b), 0.12);
        f.add(Ring(g1, sh_ax.unit(), 0.98 * s * b, cfg.r_feature(0.14)), 0.03);
        if !hero.race.feet.is_empty() {
            continue;
        }
        for j in 0..4 {
            // sabatons
            let x = (0.3 + 0.58 * j as f64) * s;
            let top = f.surface_point(v(an[0], an[1], g + 0.55 * s) + kfw * x, v(0.0, 0.0, 1.0), 1.9 * s);
            let Some(top) = top else {
                continue;
            };
            let nrm = (kfw * (0.35 + 0.2 * j as f64) + v(0.0, 0.0, 1.0)).unit();
            let c0 = top + nrm * cfg.pick(0.0, 0.08) + kfw * 0.15 * s;
            f.add(
                Ellipsoid(
                    c0,
                    v(1.08 - 0.07 * j as f64, 0.62, cfg.pick(0.26, 0.5)).zip(v(s, s, 1.0), |a, b| a * b),
                    M3([0, 1, 2].map(|i| basis(nrm, side_k).0[[1, 0, 2][i]])),
                ),
                pt,
            );
        }
    }
    Ok(())
}

fn dress_cloak(cfg: &Cfg, st: &mut Kit, f: &mut Field, hero: &Hero) -> Result<()> {
    let (j, s, gi) = (hero.j, hero.s, hero.girth);
    let (up_c, fwd_c, rc) = (hero.up_c, hero.fwd_c, hero.rc);
    let (pel, z_sh) = (j.pelvis, st.z_sh);
    let Some(cloak) = &st.cloak else { return Ok(()) };
    f.add(cloak, 0.3);
    let yc = v(pel[0] - 0.1 * s, pel[1] + 1.2 * s, z_sh);
    let nk = j.neck;
    let yoke = Union(
        vec![
            Box::new(Ellipsoid(
                yc,
                v(4.1 * s * gi + 0.8, 2.95 * s * gi + 0.8, 1.9 * s),
                basis(v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)),
            )),
            Box::new(Ellipsoid(nk - up_c * 0.3 * s + fwd_c * 0.05 * s, v(2.4 * gi, 2.2 * gi, 2.45) * s, rc)),
        ],
        1.5 * s,
    );
    let behind = Plane(nk + fwd_c * 0.1 * s, fwd_c.unit());
    f.add(Inter(Inter(yoke, behind, 0.4), Plane(v(0.0, 0.0, z_sh - 0.3 * s), v(0.0, 0.0, -1.0).unit()), 0.3), 1.1);
    let mut col: Vec<V3> = Vec::new();
    for a in linspace(-1.5, 1.5, 13) {
        let d = (-fwd_c * a.cos() + hero.side_c * a.sin()).unit();
        let Some(q) = f.surface_point(nk + up_c * (1.0 * s - 0.45 * a.abs() * s), d, 6.0 * s) else { continue };
        col.push(q);
    }
    let cr = cfg.pick(0.5, 0.62) * s;
    for (i, (aa, b)) in col.windows(2).map(|q| (q[0], q[1])).enumerate() {
        if (b - aa).len() < 2.0 {
            let ra = cr * 1.0_f64.min(0.45 + 0.55 * (i as f64).min(col.len() as f64 - 1.0 - i as f64) / 2.0);
            let rb = cr * 1.0_f64.min(0.45 + 0.55 * (i as f64 + 1.0).min(col.len() as f64 - 2.0 - i as f64) / 2.0);
            f.add(Cone(aa, b, ra, rb), 0.3);
        }
    }
    let mut hem: Vec<V3> = Vec::new();
    for a in common::arange(-180.0, 181.0, 10.0).map(|t| t.to_radians()) {
        let th = (a + PI).rem_euclid(2.0 * PI) - PI;
        if th.abs() < cloak.0.open.1 + 0.03 {
            continue;
        }
        let d = v(a.sin(), -a.cos(), 0.0);
        let zh = cloak.hem(th) + 0.35;
        let q = f.surface_point(v(pel[0] - 0.1 * s, pel[1] + 1.1 * s, zh), d, 10.0 * s * gi);
        if let Some(q) = q {
            hem.push(q);
        }
    }
    for (aa, b) in hem.windows(2).map(|q| (q[0], q[1])) {
        if (b - aa).len() < 2.5 {
            f.add(Cone(aa, b, cfg.pick(0.55, 0.8), cfg.pick(0.55, 0.8)), 0.25);
        }
    }
    for e in (if col.len() > 1 { vec![col[0], col[col.len() - 1]] } else { vec![] }).into_iter() {
        let q = f.surface_point(e - fwd_c * 1.5 * s + up_c * 0.3 * s, fwd_c + up_c * 0.6, 4.0);
        if let Some(q) = q {
            let nq = human::grad(f, q);
            f.add(Disc(q + nq * 0.2, nq.unit(), 0.75 * 0.75_f64.max(s), (cfg.pick(0.45, 0.8)) / 2.0, 0.15), 0.05);
            f.add(Sphere(q + nq * 0.4, 0.42 * 0.75_f64.max(s)), 0.05);
        }
    }
    Ok(())
}

/// Cross pattee outline: four arms flaring from half-width w0 at the centre to w1 at radius r.
pub fn pattee(r: f64, w0: f64, w1: f64) -> Vec<(f64, f64)> {
    let mut ring: Vec<(f64, f64)> = Vec::new();
    for k in 0..4 {
        let (ca, sa) = ((k as f64 * PI / 2.0).cos(), (k as f64 * PI / 2.0).sin());
        ring.extend([(w0, -w0), (r, -w1), (r, w1)].into_iter().map(|(x, y)| (x * ca - y * sa, x * sa + y * ca)));
    }
    ring
}

/// Heater shield at c facing nrm: rolled rim and a raised cross pattee with a sunken boss.
pub fn heater_cross(cfg: &Cfg, f: &mut Field, c: V3, nrm: V3, up_hint: V3, size: f64) -> (V3, V3) {
    let nrm = nrm.unit();
    let vv = (up_hint - nrm * up_hint.dot(nrm)).unit();
    let u = vv.cross(nrm);
    let t = cfg.pick(0.85, 1.2);
    let poly = HEATER.iter().copied().map(|(x, y)| (x * size, y * size)).collect::<Vec<_>>();
    f.add(Plate::new(c, u, vv, &poly, t).rounded(0.2), 0.0);
    let front = c + nrm * t / 2.0;
    let w = |x: f64, y: f64, z: f64| front + u * x + vv * y + nrm * z;
    let mut rim: Vec<V3> = Vec::new();
    let pts = {
        let mut all: Vec<(f64, f64)> = poly.clone();
        all.extend(poly[..1].to_vec());
        all
    };
    for ((x0, y0), (x1, y1)) in pts.windows(2).map(|q| (q[0], q[1])) {
        for tt in (0..4).map(|i| 1.0 * i as f64 / 4.0) {
            rim.push(w((x0 + (x1 - x0) * tt) * 0.95, (y0 + (y1 - y0) * tt) * 0.95 - 0.08, 0.0));
        }
    }
    rim.push(rim[0]);
    biped::tube(f, &rim, &[(t * 0.5).max(cfg.r_feature(0.35))], 0.05, false);
    let et = cfg.pick(0.55, 0.9);
    f.add(
        Plate::new(w(0.0, 0.2 * size, et / 2.0 - 0.15), u, vv, &pattee(2.35 * size, 0.42 * size, 1.0 * size), et).rounded(0.1),
        0.04,
    );
    f.add(Disc(w(0.0, 0.2 * size, et - 0.1), nrm.unit(), 0.62 * size, (cfg.pick(0.35, 0.6)) / 2.0, 0.1), 0.03);
    if !cfg.fdm {
        f.sub(Sphere(w(0.0, 0.2 * size, et + 0.18), 0.32 * size), 0.04);
    }
    (u, vv)
}
