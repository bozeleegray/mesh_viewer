//! Warlock: pact-bound caster standing with the weight on the left leg, the right hand held out at chest
//! height palm up under a floating orb of eldritch energy whose tendrils swirl down round the fingers and
//! wrist, the left hand carrying a closed pact tome by its spine at the hip with its sigil cover turned forward
//! (port of the Tiefling Warlock detail pass, #26, onto any race; horns, tails and hair come from the race).
//!
//! A fitted coat with softly squared shoulder seams, a raised placket with a double row of buttons and piped
//! front edges, a high standing collar open at the throat with a rolled edge, long coattails split at the back
//! and cut away at the front with rolled hems, fitted sleeves with turned cuffs and elbow folds; a belt at the
//! waist; trousers and high cuffed boots. A short cloak hangs from a yoke over both shoulders to the small of
//! the back, pinned by a ring clasp at the front of each shoulder, folds fanning down the back. Orb: a sphere
//! with swirling pole-to-pole grooves; three tendrils stream from its underside and spiral round the hand to
//! the wrist. Tome: boards proud of a lined page block, a rounded spine with raised bands, a strap clasp with
//! a buckle, a raised sigil (ring, horned crescent, three-pointed star) on the front cover. Bare head.
//! Flagstone base.
use crate::bases::Style;
use crate::geom::{Pair, V3, basis, linspace, v};
use crate::heroes::core::{Hero, Stance};
use crate::heroes::{Class, ClassKit, wear, without_deltoids};
use crate::kits::place::Union;
use crate::kits::pose::Sides;
use crate::kits::prims::{Inter, Plane, Skirt};
use crate::kits::{bandit, biped, garb, human, pose, townsfolk};
use crate::models::tiefling_warlock;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Ring, Sphere, add};
use crate::{Cfg, Result};
use std::f64::consts::PI;

pub const CLASS: Class = Class {
    key: "warlock",
    flags: &[],
    headgear: &["none"],
    base: Style::Flagstone,
    stance: Stance {
        pelvis_rot: v(0.0, 4.0, 10.0),
        chest_rot: v(2.0, -3.0, -8.0),
        head_rot: v(4.0, 0.0, -12.0),
        toe: Sides(v(-0.45, -0.9, 0.0), v(0.35, -0.94, 0.0)),
        knee_pole: Sides(v(-0.25, -1.0, 0.0), v(0.15, -1.0, 0.0)),
        elbow_pole: Sides(v(-0.6, 0.5, -0.7), v(0.8, 0.5, -0.4)),
        feet: Pair([(-2.31, -2.12), (1.92, -0.96)]),
        crouch: 0.96,
        pelvis_xy: (0.24, 0.38),
        hands: Sides(v(-1.01, -5.8, -5.75), v(-0.76, -3.12, -10.1)),
    },
    kit: || Box::new(Kit::default()),
};

/// What later parts need to know of earlier ones.
#[derive(Default)]
struct Kit {
    r_o: f64,
    cape: Option<Skirt>,
    orb_c: V3,
    rax: V3,
    rpalm: V3,
    tails: Option<Skirt>,
    waist: V3,
    z_sh: f64,
}

impl ClassKit for Kit {
    fn body_ops(&mut self, cfg: &Cfg, hero: &Hero) -> (Vec<Op>, Vec<Op>) {
        let j = hero.j;
        let b = hero.body.bulk;
        let mut ops = without_deltoids(pose::torso(&j, hero.body.belly, 0.96 * hero.body.chest_mul), &j);
        ops.extend(bandit::torso_extra_ops(&j));
        let mut det: Vec<Op> = Vec::new();
        for sx in [-1.0, 1.0] {
            ops.extend(bandit::arm_ops(&j, sx, 1.12 * b, false));
            ops.extend(bandit::leg_ops(&j, sx, 1.04 * b));
            let (bo, de) = wear::footwear(cfg, hero, sx, "softboots", 0.62, true);
            ops.extend(bo);
            det.extend(de);
        }
        (ops, det)
    }

    fn dress(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (jj, s, gi) = (hero.j, hero.s, hero.girth);
        let (rp, rc, up_c, fwd_c) = (hero.rp, hero.rc, hero.up_c, hero.fwd_c);
        let b = hero.body.bulk;
        let (rh, lh) = (jj.hand[-1.0], jj.hand[1.0]);
        let waist = self.waist;
        for sx in [-1.0, 1.0] {
            // soft, squared coat shoulders with a seam
            let sh = jj.sh[sx];
            let out = (rc * v(sx * 1.0, 0.0, 0.3)).unit();
            f.add(Ellipsoid(sh + up_c * 0.35 * s - out * 0.25 * s, v(1.25, 1.2, 0.75) * s * b, basis(up_c, fwd_c)), 0.7);
            if !cfg.fdm {
                let mut seam: Vec<V3> = Vec::new();
                for a in linspace(-1.4, 1.4, 9) {
                    let Some(q) = f.surface_point(sh, (out * a.cos() + up_c * 0.6 + fwd_c * a.sin() * 1.2).unit(), 4.0 * b)
                    else {
                        continue;
                    };
                    seam.push(q);
                }
                townsfolk::groove_line(f, &seam, 0.07, 0.03, 0.02, 1.0);
            }
        }
        f.add(self.tails.clone().expect("set by setup"), 0.3);
        let mut lists: [Vec<V3>; 3] = Default::default();
        let tm = 6.0 * s * gi;
        for z in linspace(waist[2] - 0.3 * s, jj.neck[2] - 0.6 * s, 10) {
            for (xo, lst) in [0.75, -0.75, 0.0].into_iter().zip(&mut lists) {
                let Some(q) = f.surface_point(v(jj.chest[0], jj.chest[1] + 0.3 * s, z) + hero.side_c * xo * s, fwd_c, tm) else {
                    continue;
                };
                lst.push(q);
            }
        }
        let [pts_l, pts_r, plk] = lists;
        if plk.len() > 3 {
            for (aa, bb) in plk.windows(2).map(|q| (q[0], q[1])) {
                let m = basis(bb - aa, human::grad(f, bb));
                f.add(
                    Cuboid(
                        aa.lerp(bb, 0.5),
                        v(0.85 * s, cfg.fdm_min(0.25, 0.5) / 2.0 + 0.3, (bb - aa).len() / 2.0 + 0.1),
                        0.1,
                        m,
                    ),
                    0.08,
                );
            }
        }
        for lst in [pts_l, pts_r] {
            if lst.len() > 2 {
                biped::tube(
                    f,
                    &lst.iter().copied().map(|q| q + human::grad(f, q) * 0.1).collect::<Vec<_>>(),
                    &[cfg.r_feature(0.22)],
                    0.08,
                    false,
                );
            }
        }
        for i in (1..9).step_by(2) {
            for xo in [-0.55, 0.55] {
                if i < plk.len() {
                    if let Some(q) = f.surface_point(plk[i] + hero.side_c * xo * s - fwd_c * 1.5, fwd_c, 4.0) {
                        f.add(Sphere(q, cfg.r_feature(0.24)), 0.03);
                    }
                }
            }
        }
        for sx in [-1.0, 1.0] {
            let (el, wr) = (jj.elbow[sx], jj.wrist[sx]);
            let ax = (wr - el).unit();
            f.add(Cone(wr - ax * 1.1 * s, wr - ax * 0.1 * s, 0.82 * s * b, 0.9 * s * b), 0.06);
            f.add(Ring(wr - ax * 0.1 * s, ax.unit(), 0.84 * s * b, cfg.r_feature(0.2)), 0.04);
            if !cfg.fdm {
                pose::sleeve_folds(f, el, jj.sh[sx], 0.95 * s * b, 2, s, wr - el);
            }
        }
        let belt = pose::surface_ring(f, waist, rp * v(0.0, 0.0, 1.0), rp * v(0.0, -1.0, 0.0), 40, 0.05, 8.0 * s * gi, None);
        pose::add_strap(f, &belt, waist, 0.75 * 0.8_f64.max(s), cfg.fdm_min(0.35, 1.0), true, 0.1, 2.5);
        let nk = jj.neck;
        let cape_ = self.cape.clone();
        if let Some(cape_) = cape_ {
            let (cape, z_sh) = (cape_, self.z_sh);
            f.add(&cape, 0.3);
            let yc = v(cape.c[0], cape.c[1], z_sh - 0.8 * s);
            let yoke = Union(
                vec![
                    Box::new(Ellipsoid(
                        yc,
                        v(4.1 * s * gi + 0.75, 2.8 * s * gi + 0.75, 1.8 * s),
                        basis(v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)),
                    )),
                    Box::new(Ellipsoid(nk - up_c * 0.95 * s - fwd_c * 0.2 * s, v(3.2 * gi, 2.6 * gi, 2.1) * s, rc)),
                ],
                1.2 * s,
            );
            f.add(
                Inter(
                    Inter(yoke, Plane(nk + fwd_c * 0.4 * s, fwd_c.unit()), 0.4),
                    Plane(v(0.0, 0.0, z_sh - 1.1 * s), v(0.0, 0.0, -1.0).unit()),
                    0.3,
                ),
                1.0,
            );
            for sx in [-1.0, 1.0] {
                let o = jj.sh[sx] + up_c * 0.6 * s - hero.side_c * sx * 0.9 * s;
                let Some(q) = f.surface_point(o, fwd_c + up_c * 0.5, 5.0 * s) else { continue };
                let nq = human::grad(f, q);
                f.add(Ring(q + nq * 0.15, nq.unit(), 0.48 * 0.8_f64.max(s), cfg.r_feature(0.17)), 0.04);
                f.add(Sphere(q + nq * 0.28, 0.3 * 0.8_f64.max(s)), 0.04);
            }
            if !cfg.fdm {
                for a in [-1.3_f64, -0.95, -0.62, 0.0, 0.62, 0.95, 1.3] {
                    let d = (-fwd_c * a.cos() + hero.side_c * a.sin()).unit();
                    let pts = {
                        let mut list = Vec::new();
                        for j in 0..4 {
                            list.extend(f.surface_point(nk - up_c * (1.4 + 0.9 * j as f64) * s, d - up_c * 0.15, 8.0 * s));
                        }
                        list
                    };
                    if pts.len() > 2 {
                        biped::tube(f, &pts, &vec![0.1, 0.18, 0.22, 0.22][..pts.len()], 0.15, true);
                    }
                }
            }
        }
        garb::cloth_noise(f, hero.seed, 0.04, 1.3, &[(jj.head, 3.2 * hero.hs), (rh, 2.2), (lh, 2.4), (self.orb_c, 2.5)]);
        let cb = nk + v(0.0, 0.3 * s, 0.0) - up_c * 0.95 * s;
        let col_t = cfg.fdm_min(0.6, 1.0);
        let (r0, r1, ch) = (2.25 * s * gi, 2.75 * s * gi, 2.2 * s);
        let (collar, fw_c, sd_c) = garb::collar_shell(cb, up_c, (hero.rh * v(0.0, -1.0, 0.0)).unit(), ch, r0, r1, col_t, 40.0);
        f.add(collar, 0.2);
        let top_c = cb + up_c * ch;
        biped::tube(
            f,
            &linspace(42.0, 318.0, 17)
                .map(|t| t.to_radians())
                .map(|a| top_c + (fw_c * a.cos() + sd_c * a.sin()) * r1)
                .collect::<Vec<_>>(),
            &[cfg.r_feature(0.26)],
            0.1,
            false,
        );
        Ok(())
    }

    fn hands(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (jj, s) = (hero.j, hero.s);
        let (rh, lh) = (jj.hand[-1.0], jj.hand[1.0]);
        let (rax, rpalm, orb_c, r_o) = (self.rax, self.rpalm, self.orb_c, self.r_o);
        let hm = hero.body.hand_mul;
        f.apply_each(&pose::open_hand(cfg, rh, rax, rpalm, s * hm, 1.2));
        f.add(Sphere(orb_c, r_o), 0.0);
        if !cfg.fdm {
            for j in 0..4 {
                let mut pts: Vec<V3> = Vec::new();
                for t in linspace(0.04, 0.96, 20) {
                    let (lat, lon) = (PI * (t - 0.5), 2.0 * PI * j as f64 / 4.0 + 2.4 * t);
                    pts.push(orb_c + v(lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin()) * r_o);
                }
                townsfolk::groove_line(f, &pts, 0.075, 0.03, 0.025, 1.0);
            }
        }
        let wr_r = jj.wrist[-1.0];
        let u = rax.cross(v(0.2, 0.3, 1.0)).unit();
        let vv2 = rax.cross(u);
        let (r_hi, r_lo) = (cfg.pick(0.46, 0.56), cfg.pick(0.34, 0.5));
        for j in 0..3 {
            let a0 = 2.0 * PI * j as f64 / 3.0;
            let mut pts = vec![orb_c + v(a0.cos() * 0.7, a0.sin() * 0.7, -1.0).unit() * (r_o - 0.15)];
            for t in linspace(0.0, 1.0, 13) {
                let a = a0 + 2.0 * PI * 1.35 * t;
                let c0 = (rh + rpalm * 0.75 * s).lerp(wr_r - rax * 0.45 * s, t);
                let rr2 = (1.2 - 0.3 * t + 0.12 * (5.0 * t + j as f64).sin()) * s * hero.body.bulk;
                pts.push(c0 + (u * a.cos() + vv2 * a.sin()) * rr2);
            }
            let n = pts.len();
            biped::tube(
                f,
                &pts,
                &(0..n).map(|i| r_hi + (r_lo - r_hi) * (i as f64 / (n as f64 - 1.0)).powf(0.7)).collect::<Vec<_>>(),
                0.1,
                false,
            );
            f.add(Cone(pts[pts.len() - 1], pts[pts.len() - 1] - rax * 0.8 + u * 0.1, r_lo, cfg.r_feature(0.14)), 0.06);
        }
        let bfwd = v(-0.55, 0.83, 0.0).unit();
        let bup = v(-bfwd[1], bfwd[0], 0.0) * -1.0;
        let t_t: f64 = 0.75;
        let spine_c = lh + v(0.0, 0.0, -0.35 * s);
        let bc = spine_c + v(0.0, 0.0, -1.75);
        tiefling_warlock::tome(cfg, f, bc, bfwd, bup, hero.seed, (bup, v(0.0, 0.0, 1.0)));
        let back = (-bfwd + v(0.0, 0.0, 0.9)).unit();
        f.apply_each(&human::grip_ops(cfg, spine_c, bup, back, t_t + 0.08, s * hm, 1.0, 245.0, true));
        (hero.race.hand_detail)(cfg, f, hero, spine_c, bup, back)?;
        Ok(())
    }

    fn prims(&mut self, _cfg: &Cfg, _hero: &Hero) -> Vec<Op> {
        {
            let mut all: Vec<Op> = vec![add(self.tails.clone().expect("set by setup"), 0.0)];
            all.extend(self.cape.iter().map(|q| add(q.clone(), 0.0)));
            all
        }
    }

    fn setup(&mut self, cfg: &Cfg, hero: &mut Hero) -> Result<()> {
        let (j, s, gi) = (hero.j, hero.s, hero.girth);
        let (pel, rp) = (j.pelvis, hero.rp);
        self.waist = pel + rp * (v(0.0, 0.0, 1.4) * s);
        self.tails = Some(Skirt {
            c: v(pel[0], pel[1] + 0.1 * s, 0.0),
            rx: 3.15 * s * gi,
            ry: 2.55 * s * gi,
            z_top: self.waist[2] + 0.2 * s,
            z_bot: j.knee[1.0][2] - 2.6 * s,
            t: cfg.pick(0.8, 1.15),
            flare: 0.16,
            open: (0.35, 1.25),
            folds: (0.16, 11.0),
            hem_amp: 0.25,
            vent: 0.32,
            yaw: 6.0,
        });
        self.z_sh = j.chest[2] + 2.6 * s;
        self.cape = None;
        if !hero.has("no_cloak") {
            self.cape = Some(Skirt {
                c: v(j.chest[0], j.chest[1] + 0.6 * s, 0.0),
                rx: 4.1 * s * gi,
                ry: 2.8 * s * gi,
                z_top: self.z_sh - 0.8 * s,
                z_bot: self.waist[2] + 1.3 * s,
                t: cfg.pick(1.1, 1.35),
                flare: 0.28,
                open: (1.3, 1.55),
                folds: (0.25, 13.0),
                hem_amp: 0.3,
                vent: 0.0,
                yaw: -8.0,
            });
        }
        let rh = j.hand[-1.0];
        self.rax = (rh - j.wrist[-1.0]).unit();
        self.rpalm = (v(0.0, 0.0, 1.0) - self.rax * self.rax[2]).unit();
        self.r_o = 1.4 * 1.0_f64.min(0.55 + 0.45 * s);
        self.orb_c = rh + self.rpalm * (self.r_o + 0.8 * s) + self.rax * 0.4 * s;
        hero.extents.push(self.orb_c + v(0.0, 0.0, self.r_o + 1.0));
        Ok(())
    }
}
