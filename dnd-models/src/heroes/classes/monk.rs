//! Monk: martial artist in a deep horse stance (feet wide, toes turned out, knees bent out over the toes, hips
//! low, back upright), the right fist driven straight forward at chest height (palm down), the left fist
//! chambered at the hip (palm up, elbow back) (port of the Human Monk detail pass, #30, onto any race; humans
//! shave their heads for it, other races keep their own heads).
//!
//! A wrapped gi jacket over a loose body: crossed lapel strips (left over right) from a collar band standing
//! round the back of the neck down across the chest to the opposite hip, an edge line along the outer lapel;
//! the jacket skirt below the sash; sleeves starting below the deltoid caps, ending just below the elbow in a
//! hemmed open cuff with long folds and a sagging belly. A wide sash tied in a knot at the left front with two
//! hanging, folded ends. Loose trousers with drape folds, bloused at mid-shin under a gathered hem; forearms
//! and shins wrapped in slanted bandage turns; bare feet. Clenched fists with knuckles, curled fingers and a
//! wrapped thumb. Flagstone base.
use crate::bases::Style;
use crate::geom::{Pair, V3, basis, linspace, v};
use crate::heroes::core::{Hero, Stance};
use crate::heroes::{Class, ClassKit, wear};
use crate::kits::pose::Sides;
use crate::kits::prims::Skirt;
use crate::kits::{bandit, garb, human, pose};
use crate::models::human_monk;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Ring, add};
use crate::{Cfg, Result};

pub const CLASS: Class = Class {
    key: "monk",
    flags: &["bald"],
    headgear: &["none"],
    base: Style::Flagstone,
    stance: Stance {
        pelvis_rot: v(4.0, 0.0, 6.0),
        chest_rot: v(-5.0, 0.0, -10.0),
        head_rot: v(5.0, 0.0, 4.0),
        toe: Sides(v(-0.5, -0.87, 0.0), v(0.5, -0.87, 0.0)),
        knee_pole: Sides(v(-1.0, -0.45, 0.0), v(1.0, -0.45, 0.0)),
        elbow_pole: Sides(v(-0.5, 0.2, -1.0), v(0.35, 1.0, -0.3)),
        feet: Pair([(-4.4, 0.15), (4.4, 0.65)]),
        crouch: 0.68,
        pelvis_xy: (0.0, 0.42),
        hands: Sides(v(3.69, -8.23, -0.5), v(-0.74, 0.22, -6.1)),
    },
    kit: || Box::new(Kit::default()),
};

/// What later parts need to know of earlier ones.
#[derive(Default)]
struct Kit {
    skirt: Option<Skirt>,
    waist: V3,
}

impl ClassKit for Kit {
    fn body_ops(&mut self, cfg: &Cfg, hero: &Hero) -> (Vec<Op>, Vec<Op>) {
        let (j, s) = (hero.j, hero.s);
        let b = hero.body.bulk;
        let mut ops = {
            let mut all: Vec<Op> = pose::torso(&j, hero.body.belly, 1.02 * hero.body.chest_mul);
            all.extend(bandit::torso_extra_ops(&j));
            all
        };
        ops.push(add(Ellipsoid(hero.pc(v(0.0, 0.0, -0.4)), v(3.45, 2.45, 3.0) * s * hero.girth, hero.rc), 0.8));
        let mut det: Vec<Op> = Vec::new();
        for sx in [-1.0, 1.0] {
            ops.extend(bandit::arm_ops(&j, sx, 1.0 * b, true));
            ops.extend(bandit::leg_ops(&j, sx, 1.1 * b));
            let (bo, de) = wear::footwear(cfg, hero, sx, "bare", 0.42, true);
            ops.extend(bo);
            det.extend(de);
        }
        (ops, det)
    }

    fn dress(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (jj, s, gi) = (hero.j, hero.s, hero.girth);
        let (rp, up_c) = (hero.rp, hero.up_c);
        let b = hero.body.bulk;
        f.add(self.skirt.clone().expect("set by setup"), 0.3);
        for sx in [-1.0, 1.0] {
            let (sh, el, wr) = (jj.sh[sx], jj.elbow[sx], jj.wrist[sx]);
            let af = (wr - el).unit();
            let end = el + af * 1.5 * s;
            f.add(Cone(sh + (el - sh).unit() * 0.45 * s - up_c * 0.1 * s, el, 1.12 * s * b, 1.22 * s * b), 0.5);
            f.add(Cone(el, end, 1.22 * s * b, 1.55 * s * b), 0.3);
            f.add(Ellipsoid(el.lerp(end, 0.55) - up_c * 0.45 * s, v(1.2, 1.2, 1.05) * s * b, basis(af, up_c)), 0.35);
            for j in 0..3 {
                let th = (-60.0 + 60.0 * j as f64).to_radians();
                let m = basis(el - sh, up_c);
                let rad = m.0[1] * th.cos() + m.0[0] * th.sin();
                let Some(q0) = f.surface_point(sh.lerp(el, 0.3), rad, 3.0 * b) else { continue };
                let q1 = f.surface_point(el.lerp(end, 0.5), (rad - af * rad.dot(af)).unit(), 3.0 * b);
                if let Some(q1) = q1 {
                    f.sub(Cone(q0, q1, 0.09 * s, 0.09 * s), 0.06);
                }
            }
            f.add(Ring(end - af * 0.12 * s, af.unit(), 1.5 * s * b, cfg.r_feature(0.22 * s)), 0.08);
            f.sub(Cone(end - af * 0.7 * s, end + af * 0.4 * s, 0.7 * s * b, 1.55 * s * b - 0.78 * s), 0.1);
            f.add(Cone(el + af * 0.4 * s, wr, 0.8 * s * b, 0.6 * s * b), 0.2);
            f.add(Ellipsoid(el + (wr - el) * 0.32, v(0.84, 0.84, 1.4) * s * b, basis(af, v(0.0, 0.0, 1.0))), 0.3);
            human_monk::wraps(
                f,
                el + af * 1.7 * s,
                wr + af * 0.15 * s,
                0.82 * s * b,
                0.62 * s * b,
                cfg.r_feature(0.19 * s),
                v(0.0, 0.0, 1.0),
            );
            pose::sleeve_folds(f, el, sh, 1.3 * s * b, 3, s, wr - el);
        }
        for sx in [-1.0, 1.0] {
            let (kn, an, hp) = (jj.knee[sx], jj.ankle[sx], jj.hip[sx]);
            let sd = (an - kn).unit();
            let bl = kn.lerp(an, 0.42);
            f.add(Ellipsoid(bl, v(1.32, 1.32, 1.0) * s * b, basis(sd, v(0.0, -1.0, 0.0))), 0.35);
            f.add(Ring(bl + sd * 0.55 * s, sd.unit(), 1.0 * s * b, cfg.r_feature(0.2 * s)), 0.25);
            if hero.race.feet.is_empty() || hero.race.feet == "bare" {
                human_monk::wraps(
                    f,
                    bl + sd * 0.9 * s,
                    an + sd * 0.1 * s,
                    0.98 * s * b,
                    0.76 * s * b,
                    cfg.r_feature(0.2 * s),
                    v(0.0, -1.0, 0.0),
                );
            }
            pose::sleeve_folds(f, kn, hp, 1.6 * s * b, 3, s, an - kn);
            for k in 0..3 {
                let a0 = (-40.0 + 40.0 * k as f64).to_radians();
                let m = basis(sd, v(0.0, -1.0, 0.0));
                let dd = m.0[1] * a0.cos() + m.0[0] * a0.sin();
                let Some(q0) = f.surface_point(kn.lerp(an, 0.08), dd, 4.0 * b) else { continue };
                let Some(q1) = f.surface_point(kn.lerp(an, 0.36), dd, 4.0 * b) else { continue };
                f.sub(Cone(q0, q1, 0.09 * s, 0.09 * s), 0.06);
            }
        }
        let (lh, rh) = (jj.hand[1.0], jj.hand[-1.0]);
        garb::cloth_noise(f, hero.seed, 0.04, 1.3, &[(jj.head, 3.2 * hero.hs), (lh, 2.2), (rh, 2.2)]);
        let under = human_monk::lapel_path(
            f,
            &jj,
            &[v(0.55, 0.95, 3.0), v(1.3, -0.2, 2.85), v(1.15, -1.6, 1.6), v(0.55, -2.2, 0.4), v(-0.25, -2.3, -0.6)],
        );
        let outer = human_monk::lapel_path(
            f,
            &jj,
            &[
                v(-1.3, -0.2, 2.85),
                v(-1.1, -1.6, 1.7),
                v(-0.45, -2.2, 0.55),
                v(0.45, -2.3, -0.65),
                v(1.35, -2.0, -1.8),
                v(2.2, -1.4, -2.75),
            ],
        );
        let (lw, lt) = (1.15 * s, cfg.fdm_min(0.38, 0.6));
        garb::strip_along(f, &under, lw, lt, 0.1);
        let col = linspace(-1.75, 1.75, 15)
            .map(|a| hero.pc(v(a.sin() * 1.5 * gi, 0.3 + a.cos() * 1.4 * gi, 2.95 - 0.12 * a.abs())))
            .collect::<Vec<_>>();
        for (aa, bb) in col.windows(2).map(|q| (q[0], q[1])) {
            f.add(Cone(aa, bb, 0.5 * s, 0.5 * s), 0.15);
        }
        garb::strip_along(f, &outer, lw, lt + 0.06, 0.08);
        for (aa, bb) in outer.windows(2).map(|q| (q[0], q[1])) {
            f.sub(Cone(aa + human::grad(f, aa) * 0.05, bb + human::grad(f, bb) * 0.05, 0.06, 0.06), 0.02);
        }
        let waist = self.waist;
        let belt = pose::surface_ring(f, waist, rp * v(0.0, 0.0, 1.0), rp * v(0.0, -1.0, 0.0), 44, 0.06, 8.0 * s * gi, None);
        pose::add_strap(f, &belt, waist, 1.5 * s, cfg.fdm_min(0.5, 1.0), true, 0.12, 2.5);
        let kd = (rp * v(0.5, -1.0, 0.0)).unit();
        let Some(kq) = f.surface_point(waist, kd, 8.0 * s * gi) else { return Ok(()) };
        let kc = kq + kd * 0.35 * s;
        let mk = basis(kd, v(0.0, 0.0, 1.0));
        f.add(Ellipsoid(kc, v(0.55, 0.85, 0.7) * s, basis(v(0.0, 0.0, 1.0), kd)), 0.15);
        f.sub(Cone(kc + kd * 0.5 * s - mk.0[0] * 0.6 * s, kc + kd * 0.5 * s + mk.0[0] * 0.6 * s, 0.06 * s, 0.06 * s), 0.03);
        let et = cfg.fdm_min(0.78, 1.1);
        for (ang, mut l) in [(14.0_f64, 4.6), (-12.0, 3.6)] {
            let a = ang.to_radians();
            l *= s;
            let mut pts = vec![kc];
            for t in linspace(0.25, 1.0, 4) {
                let o = kc + v(a.sin() * l * t, 0.0, -l * t) + kd * 0.8 * s;
                let q = f.surface_point(o, -kd, 3.0 * s);
                pts.push(match q {
                    Some(q) => q + kd * (et * 0.5 + 0.05),
                    None => o - kd * 0.6 * s,
                });
            }
            for (aa, bb) in pts.windows(2).map(|q| (q[0], q[1])) {
                let m = basis(bb - aa, kd);
                f.add(
                    Cuboid(aa.lerp(bb, 0.5), v(0.62 * s, et / 2.0, (bb - aa).len() / 2.0 + 0.1), 0.12_f64.min(0.45 * et), m),
                    0.12,
                );
            }
            let tip = pts[pts.len() - 1];
            f.sub(
                Cone(
                    tip + kd * et * 0.6 - basis(tip - pts[pts.len() - 2], kd).0[0] * 0.4 * s,
                    pts[1] + kd * et * 0.6,
                    0.06,
                    0.06,
                ),
                0.02,
            );
        }
        Ok(())
    }

    fn hands(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (j, s) = (hero.j, hero.s);
        let hm = hero.body.hand_mul;
        let (lh, rh) = (j.hand[1.0], j.hand[-1.0]);
        let rfw = (rh - j.wrist[-1.0]).unit();
        let (rb, rd) = human_monk::fist(cfg, rh + rfw * 0.15 * s, rfw, v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0), s * 0.95 * hm);
        let lfw = (lh - j.wrist[1.0]).unit();
        let (lb, ld) = human_monk::fist(cfg, lh + lfw * 0.1 * s, lfw, v(0.0, 0.0, -1.0), v(1.0, 0.0, 0.0), s * 0.95 * hm);
        f.apply_each(&rb);
        f.apply_each(&rd);
        f.apply_each(&lb);
        f.apply_each(&ld);
        (hero.race.hand_detail)(cfg, f, hero, rh, v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0))?;
        (hero.race.hand_detail)(cfg, f, hero, lh, v(1.0, 0.0, 0.0), v(0.0, 0.0, -1.0))?;
        Ok(())
    }

    fn prims(&mut self, _cfg: &Cfg, _hero: &Hero) -> Vec<Op> {
        vec![add(self.skirt.clone().expect("set by setup"), 0.0)]
    }

    fn setup(&mut self, cfg: &Cfg, hero: &mut Hero) -> Result<()> {
        let (j, s, gi) = (hero.j, hero.s, hero.girth);
        let (pel, rp) = (j.pelvis, hero.rp);
        self.waist = pel + rp * (v(0.0, 0.0, 1.45) * s);
        self.skirt = Some(Skirt {
            c: v(pel[0], pel[1] - 0.05 * s, 0.0),
            rx: 3.35 * s * gi,
            ry: 2.55 * s * gi,
            z_top: self.waist[2] + 0.2 * s,
            z_bot: pel[2] - 2.6 * s,
            t: cfg.pick(0.8, 1.15),
            flare: 0.32,
            open: (0.0, 0.0),
            folds: (0.16, 11.0),
            hem_amp: 0.18,
            vent: 0.0,
            yaw: 14.0,
        });
        Ok(())
    }
}
