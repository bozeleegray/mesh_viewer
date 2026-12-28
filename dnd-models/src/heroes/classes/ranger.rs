//! Ranger: hooded archer at the low ready, left foot leading, a recurve longbow held out in the left hand with
//! an arrow nocked and drawn halfway by the right hand at the chest, the head turned to its left, listening
//! (port of the Wood Elf Ranger detail pass, #29, onto any race; the race supplies the face).
//!
//! Layered leather armour: a moulded chest piece with a stitched lower border, three overlapping lames round
//! the waist, two boiled-leather spaulders over the top and outside of each upper arm; a split skirt; jerkin
//! details (lacing, seams) from the hunter kit; muscled limbs, trousers and tall soft boots with ankle creases.
//! A deep cloth hood with a rolled hem round the face opening, a soft point down the back on a centre seam and
//! a cowl over the shoulders with drape folds, pinned at the left collarbone by a leaf brooch. A cloak flares
//! from under the cowl to the knees, its hem edged with a row of overlapping leaves (each with a midrib). A
//! tapering leather back quiver (stiffened rim, bottom cap, stitched seam, carrying ring) holds seven fletched
//! arrows over the right shoulder, on a strap across the chest. Bow: recurve limbs, a leather grip wrap, horn
//! nocks and a string drawn to the nock; a knuckled bow hand and a shooting glove's cuff on the draw hand.
//! Forest-floor base.
use crate::bases::Style;
use crate::geom::{Pair, V3, linspace, modulo, v};
use crate::heroes::core::{Hero, Stance};
use crate::heroes::headgear::fitted;
use crate::heroes::{Class, ClassKit, wear};
use crate::kits::pose::Sides;
use crate::kits::prims::{Plate, Skirt};
use crate::kits::{bandit, garb, hood, human, hunter, pose};
use crate::models::elf_ranger;
use crate::sdf::{Cone, Ellipsoid, Field, Local, Op, Ring, Sphere, add};
use crate::{Cfg, Result};
use std::f64::consts::PI;

pub const CLASS: Class = Class {
    key: "ranger",
    flags: &[],
    headgear: &["hood", "none"],
    base: Style::Earth,
    stance: Stance {
        pelvis_rot: v(2.0, 0.0, -14.0),
        chest_rot: v(4.0, 0.0, -6.0),
        head_rot: v(-3.0, 0.0, 42.0),
        toe: Sides(v(-0.5, -0.85, 0.0), v(0.25, -1.0, 0.0)),
        knee_pole: Sides(v(-0.2, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        elbow_pole: Sides(v(-1.0, 0.5, -0.2), v(0.8, 0.3, -0.6)),
        feet: Pair([(-2.21, 3.85), (2.58, -2.81)]),
        crouch: 0.985,
        pelvis_xy: (0.0, 0.96),
        hands: Sides(v(5.74, -0.26, -7.96), v(-0.51, -5.2, -9.44)),
    },
    kit: || Box::new(Kit::default()),
};

/// What later parts need to know of earlier ones.
#[derive(Default)]
struct Kit {
    g: V3,
    arrow: Vec<Op>,
    bk: V3,
    bow: Vec<Op>,
    cloak: Option<Skirt>,
    nock: V3,
    q_bot: V3,
    q_top: V3,
    skirt: Option<Skirt>,
}

impl ClassKit for Kit {
    fn body_ops(&mut self, cfg: &Cfg, hero: &Hero) -> (Vec<Op>, Vec<Op>) {
        let j = hero.j;
        let b = hero.body.bulk;
        let mut ops = pose::torso(&j, hero.body.belly, 0.95 * hero.body.chest_mul);
        let mut det: Vec<Op> = Vec::new();
        for sx in [-1.0, 1.0] {
            ops.extend(bandit::arm_ops(&j, sx, 1.04 * b, false));
            ops.extend(bandit::leg_ops(&j, sx, 1.02 * b));
            let (bo, de) = wear::footwear(cfg, hero, sx, "softboots", 0.66, false);
            ops.extend(bo);
            det.extend(de);
        }
        (ops, det)
    }

    fn dress(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (j, s, gi) = (hero.j, hero.s, hero.girth);
        let (rp, rc, up_c, fwd_c) = (hero.rp, hero.rc, hero.up_c, hero.fwd_c);
        let pel = j.pelvis;
        f.add(self.skirt.clone().expect("set by setup"), 0.25);
        f.add(Ellipsoid(hero.pc(v(0.0, -0.55, 0.35)), v(3.15, 2.0, 2.35) * s * gi, rc), 0.12); // chest piece
        if !cfg.fdm {
            for a in linspace(-80.0, 80.0, 15).map(|t| t.to_radians()) {
                let dd = rc * v(a.sin() * 0.85, -1.0, a.cos() * 0.35 - 0.62);
                let Some(q) = f.surface_point(hero.pc(v(0.0, 0.3, 0.35)), dd.unit(), 6.0 * s * gi) else { continue };
                f.sub(Sphere(q + human::grad(f, q) * 0.02, 0.1), 0.03);
            }
        }
        let up_p = rp * v(0.0, 0.0, 1.0);
        for (zz, out) in [(1.15, -0.06), (1.95, 0.04), (2.75, 0.14)] {
            let wc = pel + rp * (v(0.0, 0.0, zz) * s);
            let ring = pose::surface_ring(f, wc, up_p, rp * v(0.0, -1.0, 0.0), 40, out, 8.0 * s * gi, None);
            pose::add_strap(f, &ring, wc, 0.95 * s, cfg.fdm_min(0.62, 0.9), true, 0.06, 2.5);
        }
        elf_ranger::spaulders(cfg, f, &j, s, rc, up_c, fwd_c);
        garb::cloth_noise(f, hero.seed, 0.04, 1.3, &[(j.head, 3.2 * hero.hs), (self.g, 2.4), (self.nock, 2.4)]);
        hunter::jerkin_details(cfg, f, &j);
        let cloak_ = self.cloak.clone();
        if let Some(cloak_) = cloak_ {
            let cloak = cloak_.clone();
            f.add(&cloak, 0.3);
            let lt = cfg.pick(0.7, 1.3);
            let leaf = vec![
                (-0.7, 0.0),
                (-0.2, 0.42),
                (0.45, 0.52),
                (1.05, 0.3),
                (1.45, 0.0),
                (1.05, -0.3),
                (0.45, -0.52),
                (-0.2, -0.42),
            ];
            let ls = 0.7_f64.max(s);
            for mut th in linspace(cloak.open.1 + 0.1, 2.0 * PI - cloak.open.1 - 0.1, 26) {
                th = modulo(th + PI, 2.0 * PI) - PI;
                let (q, dn) = elf_ranger::cloak_hem(&cloak, th);
                let tang = v(0.0, 0.0, 1.0).cross(dn);
                let down = (v(0.0, 0.0, -1.0) + dn * 0.12).unit();
                let c = q + dn * 0.12 + down * 0.15;
                let (la, lb) = cfg.choose((1.0, 1.0), (0.85, 1.4));
                f.add(
                    Plate::new(
                        c,
                        down,
                        tang,
                        &leaf.iter().copied().map(|(a, b)| (a * la * ls, b * lb * ls)).collect::<Vec<_>>(),
                        lt,
                    )
                    .rounded(0.12),
                    0.06,
                );
                if !cfg.fdm {
                    let nrm = down.cross(tang);
                    let nrm = if nrm.dot(dn) > 0.0 { nrm } else { -nrm };
                    f.sub(Cone(c + nrm * lt * 0.5, c + down * 1.1 * ls + nrm * lt * 0.5, 0.07, 0.07), 0.02);
                }
            }
        }
        elf_ranger::quiver(cfg, f, self.q_bot, self.q_top, 1.05 * 0.75_f64.max(s), hero.seed);
        if !(hero.has("shell") || hero.has("wings")) {
            let ax = rc * v(-0.72, 0.0, 0.7).unit();
            let strap = pose::surface_ring(f, j.chest - up_c * 0.4 * s, ax, fwd_c, 48, 0.05, 10.0 * s * gi, None);
            let strap = strap.iter().copied().filter(|&q| (q - j.chest).dot(fwd_c) > -0.5 * s).collect::<Vec<_>>();
            pose::add_strap(f, &strap, j.chest, 0.85 * s, cfg.fdm_min(0.34, 1.0), false, 0.1, 2.5);
        } else {
            wear::sword_belt(cfg, f, hero, false, false, 0.72);
        }
        Ok(())
    }

    fn hands(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (j, s) = (hero.j, hero.s);
        let (g, nock, bk, u) = (self.g, self.nock, self.bk, BOW_UP);
        let hm = hero.body.hand_mul;
        let hand_l = human::grip_ops(
            cfg,
            g,
            u,
            (-bk + v(0.6, 0.0, 0.0)).unit(),
            0.62 * 1.05 * 0.8_f64.max(s),
            s * 0.9 * hm,
            1.0,
            245.0,
            false,
        );
        let (fb_r, fd_r) = pose::fist(cfg, nock + bk * 0.7 * s - u * 0.05, u, bk - v(0.45, 0.0, 0.0), s * 0.88 * hm);
        f.apply_each(&self.bow);
        f.apply_each(&self.arrow);
        f.apply_each(&hand_l);
        f.apply_each(&fb_r);
        f.apply_each(&fd_r);
        (hero.race.hand_detail)(cfg, f, hero, g, u, -bk)?;
        (hero.race.hand_detail)(cfg, f, hero, nock + bk * 0.7 * s, u, bk)?;
        if !cfg.fdm {
            // shooting glove's cuff
            let (wr, el) = (j.wrist[-1.0], j.elbow[-1.0]);
            let axf = (wr - el).unit();
            f.add(Cone(wr - axf * 0.55 * s, wr + axf * 0.25 * s, 0.68 * s * hero.body.bulk, 0.6 * s * hero.body.bulk), 0.1);
            f.sub(Ring(wr - axf * 0.4 * s, axf.unit(), 0.7 * s * hero.body.bulk, 0.06), 0.02);
        }
        let (el, wr) = (j.elbow[1.0], j.wrist[1.0]); // laced archer's bracer on the bow forearm
        let axf = (wr - el).unit();
        f.add(Cone(el.lerp(wr, 0.3), el.lerp(wr, 0.92), 0.82 * s * hero.body.bulk, 0.72 * s * hero.body.bulk), 0.08);
        if !cfg.fdm {
            let out = axf.cross(v(0.0, 0.0, 1.0)).unit();
            for t in linspace(0.38, 0.85, 5) {
                let Some(q) = f.surface_point(el.lerp(wr, t), -out, 3.0) else { continue };
                f.add(Cone(q - axf * 0.25 + out * 0.0, q + axf * 0.25, cfg.r_feature(0.09), cfg.r_feature(0.09)), 0.02);
            }
        }
        Ok(())
    }

    fn headgear(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, _p: Local) -> Result<()> {
        if hero.cover != "hood" {
            return Ok(());
        }
        let (j2, _) = fitted(hero, 1.03);
        let (hood, hood_det) = hood::hood_ops(cfg, &j2);
        f.apply_each(&hood);
        f.apply_each(&hood_det);
        hood::hood_hem(cfg, f, &j2);
        elf_ranger::hood_folds(cfg, f, &j2);
        elf_ranger::brooch(cfg, f, &hero.j, hero.s, hero.rc, hero.up_c, hero.fwd_c);
        Ok(())
    }

    fn prims(&mut self, _cfg: &Cfg, _hero: &Hero) -> Vec<Op> {
        let mut out = { vec![add(self.skirt.clone().expect("set by setup"), 0.0)] };
        let cloak = self.cloak.clone();
        if let Some(cloak) = cloak {
            out.push(add(cloak, 0.0));
        }
        out
    }

    fn setup(&mut self, cfg: &Cfg, hero: &mut Hero) -> Result<()> {
        let (j, s, gi) = (hero.j, hero.s, hero.girth);
        let pel = j.pelvis;
        self.bk = (BOW_BACK - BOW_UP * BOW_BACK.dot(BOW_UP)).unit();
        self.g = j.hand[1.0];
        self.nock = j.hand[-1.0] - self.bk * 1.05 * s;
        self.skirt = Some(Skirt {
            c: v(pel[0], pel[1] - 0.15 * s, 0.0),
            rx: 3.05 * s * gi,
            ry: 2.3 * s * gi,
            z_top: pel[2] + 0.9 * s,
            z_bot: pel[2] - 3.0 * s,
            t: cfg.pick(0.95, 1.1),
            flare: 0.17,
            open: (0.06, 0.22),
            folds: (0.14, 12.0),
            hem_amp: 0.12,
            vent: 0.14,
            yaw: -12.0,
        });
        self.cloak = None;
        if !hero.has("no_cloak") {
            let z_sh = j.chest[2] + 2.5 * s;
            self.cloak = Some(Skirt {
                c: v(j.chest[0], j.chest[1] + 0.35 * s, 0.0),
                rx: 3.65 * s * gi,
                ry: 2.35 * s * gi,
                z_top: z_sh - 0.7 * s,
                z_bot: j.knee[1.0][2] - 1.2 * s,
                t: cfg.pick(1.1, 1.45),
                flare: 0.24,
                open: (1.35, 1.7),
                folds: (0.26, 13.0),
                hem_amp: 0.3,
                vent: 0.0,
                yaw: -20.0,
            });
        }
        let l = 19.0 * 1.0_f64.min(0.45 + 0.55 * s);
        let (bow, (t_top, t_bot, _)) =
            garb::bow_ops(cfg, self.g, BOW_UP, self.bk, l, 1.05 * 0.8_f64.max(s), 0.0, Some(self.nock));
        let rest = self.g + BOW_UP * 1.0 * s + BOW_UP.cross(self.bk) * 0.55 * s;
        let ad = (rest - self.nock).unit();
        self.arrow =
            garb::arrow_ops(cfg, self.nock - ad * 0.1, ad, 9.4 * 1.0_f64.min(0.5 + 0.5 * s), 0.95, false, hero.seed, true, true);
        self.bow = bow;
        for o in self.bow.iter().chain(&self.arrow) {
            let (lo, hi) = o.prim.bbox();
            hero.extents.extend([lo, hi]);
        }
        hero.extents.extend([t_top, t_bot]);
        (self.q_top, self.q_bot) = (hero.pc(v(-2.1, 4.1, 3.4)), hero.pc(v(1.7, 3.9, -3.3)));
        if hero.has("shell") || hero.has("wings") {
            // quiver on the right hip instead of the back
            self.q_top = hero.pp(v(-3.4 * gi, -0.6, 2.2));
            self.q_bot = hero.pp(v(-3.0 * gi, 1.4, -3.4));
        }
        hero.extents.push(self.q_top + (self.q_top - self.q_bot).unit() * 4.5);
        Ok(())
    }
}

pub const BOW_UP: V3 = v(0.11995202878081343, -0.419832100732847, 0.8996402158561008);

pub const BOW_BACK: V3 = v(0.0, 0.8983843609192009, 0.43921013200494263);
