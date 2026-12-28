//! Fighter: sword and board in an alert guard (port of the Human Fighter detail pass, #20, onto any race).
//!
//! Turned a little behind a round shield held forward on the left forearm, an arming sword raised upright
//! beside the right shoulder, weight sunk on the back foot. A mail hauberk (ring relief on the sleeves and the
//! skirt) over a padded gambeson, a sleeveless surcoat with a raised cross and a split skirt, plate pauldrons
//! (a cap cut square and four overlapping riveted lames over the top and outside of the arm), poleyns,
//! gauntlets with flared cuffs and lames over the backs of the hands, a sword belt with a buckle, a pouch and
//! the empty scabbard (locket and chape). A cloak hangs from a yoke over the shoulders with a rolled collar,
//! folds fanning from it and a heavy hem. Headgear: a mail coif under a riveted, gently peaked nasal helm,
//! fitted to the race's cranium. The planked round shield has a nailed iron rim, two notches, a riveted boss
//! and an arrow caught in it; a spent arrow lies snapped on the flagstones.
//! Races that cannot wear a cloak (wings, shell) or a helm (horns, crests) drop them.
use crate::bases::Style;
use crate::geom::{M3, Pair, V3, basis, linspace, modulo, v};
use crate::heroes::core::{Hero, Stance};
use crate::heroes::headgear::fitted;
use crate::heroes::{Class, ClassKit, wear};
use crate::kits::garb::{Dress, Gown};
use crate::kits::place::Union;
use crate::kits::pose::{Joints, Sides};
use crate::kits::prims::{Diff, Disc, Inter, Plane, Plate, Skirt};
use crate::kits::{arms, biped, common, garb, pose};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Local, Op, Prim, Ring, Sphere, add};
use crate::{Cfg, Manifold, Result};
use std::f64::consts::PI;

pub const CLASS: Class = Class {
    key: "fighter",
    flags: &[],
    headgear: &["helm", "none"],
    base: Style::Flagstone,
    stance: Stance {
        pelvis_rot: v(-2.0, -3.0, -16.0),
        chest_rot: v(6.0, 0.0, -6.0),
        head_rot: v(-2.0, 2.0, 20.0),
        toe: Sides(v(-0.75, -0.65, 0.0), v(0.15, -1.0, 0.0)),
        knee_pole: Sides(v(-0.6, -0.8, 0.0), v(0.25, -1.0, 0.0)),
        elbow_pole: Sides(v(-1.0, 0.5, -0.6), v(1.0, 0.1, -0.7)),
        feet: Pair([(-2.4, 2.6), (2.02, -2.21)]),
        crouch: 0.961,
        pelvis_xy: (-0.53, 0.72),
        hands: Sides(v(2.6, -5.17, -6.32), v(0.72, -4.85, -8.62)),
    },
    kit: || Box::new(Kit::default()),
};

/// What later parts need to know of earlier ones.
#[derive(Default)]
struct Kit {
    j2: Joints,
    p2: Local,
    amp: f64,
    blade: f64,
    cloak: Option<Skirt>,
    hauberk: Option<Gown>,
    pitch: f64,
    sax: V3,
    tip: V3,
    z_sh: f64,
    zt: f64,
}

impl ClassKit for Kit {
    fn base_props(&mut self, cfg: &Cfg, hero: &Hero) -> Result<Option<Manifold>> {
        Ok(Some(base_props(cfg, hero.h)?))
    }

    fn body_ops(&mut self, cfg: &Cfg, hero: &Hero) -> (Vec<Op>, Vec<Op>) {
        let (j, s) = (hero.j, hero.s);
        let b = hero.body.bulk;
        let mut ops = pose::torso(&j, hero.body.belly, 1.1 * hero.body.chest_mul);
        ops.push(add(Ellipsoid(hero.pc(v(0.0, -1.45, 0.45)), v(2.1, 1.12, 1.5) * s * b, hero.rc), 0.9));
        let mut det: Vec<Op> = Vec::new();
        for sx in [-1.0, 1.0] {
            ops.extend(pose::arm(&j, sx, 1.14 * b, false));
            ops.extend(pose::leg(&j, sx, 1.06 * b));
            let (bo, de) = wear::footwear(cfg, hero, sx, "boots", 0.5, true);
            ops.extend(bo);
            det.extend(de);
        }
        (ops, det)
    }

    fn dress(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (j, s, gi) = (hero.j, hero.s, hero.girth);
        let up_c = hero.up_c;
        let pel = j.pelvis;
        let zt = self.zt;
        let (pitch, amp) = (cfg.pick(0.82, 1.3), cfg.pick(0.075, 0.11));
        for sx in [-1.0, 1.0] {
            // mail sleeves: upper arm below the pauldron, forearm above the gauntlet
            let (sh, el, wr) = (j.sh[sx], j.elbow[sx], j.wrist[sx]);
            for (a, b, first) in [(sh, el, true), (el, wr, false)] {
                let ax = (b - a).unit();
                let where_ = |x: V3| {
                    let q = x - a;
                    let tt = q.dot(ax) / (b - a).len();
                    let perp = (q - ax * q.dot(ax)).len();
                    (tt > (if first { 0.5 } else { 0.05 }) && tt < 1.1) && perp < 1.6 * s * hero.body.bulk
                };
                garb::mail(f, where_, a, ax, if sx < 0.0 { -up_c } else { up_c }, pitch, amp);
            }
        }
        let hauberk = self.hauberk.clone().expect("set by setup");
        f.add(&hauberk, 0.3);
        garb::mail(
            f,
            |x: V3| (x[2] < zt - 0.2 && x[2] > hauberk.z_bot - 0.6) && (x[0] - pel[0]).hypot(x[1] - pel[1]) < 5.2 * s * gi,
            v(pel[0], pel[1], 0.0),
            v(0.0, 0.0, 1.0),
            v(0.0, 1.0, 0.0),
            pitch,
            amp,
        );
        let sc_skirt = Skirt {
            c: v(pel[0], pel[1] + 0.05, 0.0),
            rx: 3.35 * s * gi,
            ry: 2.7 * s * gi,
            z_top: zt + 1.2 * s,
            z_bot: j.knee[1.0][2] + 0.4 * s,
            t: cfg.pick(1.0, 1.2),
            flare: 0.3,
            open: (0.12, 0.42),
            folds: (0.18, 11.0),
            hem_amp: 0.2,
            vent: 0.25,
            yaw: -14.0,
        };
        f.add(sc_skirt, 0.2);
        wear::surcoat(cfg, f, hero, zt, "cross", None);
        garb::cloth_noise(f, hero.seed, 0.03, 1.3, &[(j.head, 3.4 * hero.hs), (j.hand[-1.0], 2.0), (j.hand[1.0], 2.0)]);
        wear::sword_belt(cfg, f, hero, true, true, 0.72);
        let cloak = self.cloak.clone();
        if let Some(cloak) = cloak {
            wear::cloak_yoke(cfg, f, hero, &cloak, self.z_sh, true, true, true)?;
        }
        wear::pauldrons(cfg, f, hero, 4, v(2.1, 2.15, 1.12))?;
        wear::poleyns(cfg, f, hero);
        for sx in [-1.0, 1.0] {
            // gauntlet cuffs
            let (el, wr) = (j.elbow[sx], j.wrist[sx]);
            let axf = (wr - el).unit();
            f.add(Cone(wr - axf * 1.15 * s, wr + axf * 0.2 * s, 1.22 * s * hero.body.bulk, 0.82 * s * hero.body.bulk), 0.08);
            f.add(Ring(wr - axf * 1.1 * s, axf.unit(), 1.18 * s * hero.body.bulk, cfg.r_feature(0.16)), 0.03);
        }
        Ok(())
    }

    fn hands(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (j, s) = (hero.j, hero.s);
        let (rh, lh) = (j.hand[-1.0], j.hand[1.0]);
        let sax = self.sax;
        let back_r = v(-0.75, 0.0, -0.3);
        let (fb_r, fd_r) = hero.fist(cfg, rh, sax, back_r, cfg.r_haft(0.45));
        let sh_n = v(0.35, -1.0, 0.08).unit();
        let back_l = sh_n.cross(v(0.0, 0.0, 1.0)).unit() * -1.0;
        let (fb_l, fd_l) = hero.fist(cfg, lh, v(0.05, 0.1, 1.0), back_l, 0.4);
        arms::longsword(cfg, f, self.tip, -sax, v(0.3, -1.0, 0.0), self.blade, GRIP, None, None);
        f.apply_each(&fb_r);
        f.apply_each(&fd_r);
        (hero.race.hand_detail)(cfg, f, hero, rh, sax, back_r)?;
        let (el, wr) = (j.elbow[1.0], j.wrist[1.0]);
        let fa = el.lerp(wr, 0.6);
        let sc_c = fa + sh_n * (1.05 * s * hero.body.bulk + cfg.pick(1.0, 1.2) / 2.0 + 0.25);
        let sc_c = wear::keep_on_base(hero, sc_c, 4.75, 0.35);
        let (ms, _, ts) = shield(cfg, f, sc_c, sh_n, v(0.0, 0.0, 1.0), hero.seed + 5);
        let (a_s, b_s) = (ms.0[0], ms.0[1]); // an arrow caught in the shield
        let entry = sc_c + sh_n * ts / 2.0 + a_s * 2.3 - b_s * 1.6;
        let adir = (sh_n * 1.0 - a_s * 0.25 + b_s * 0.35).unit();
        let tail = entry + adir * 4.0;
        let shr = cfg.pick(0.34, 0.55);
        f.add(Cone(entry - adir * 0.3, tail, shr, shr), 0.1);
        f.add(Cone(entry - adir * 0.05, entry + adir * 0.35, shr * 1.7, shr), 0.12);
        f.add(Sphere(tail + adir * 0.1, shr * 1.15), 0.05);
        let vt: f64 = 0.6; // fletching vanes: printable thickness
        for ang in [0.0_f64, 2.09, 4.19].into_iter().take(cfg.choose(3, 2)) {
            let side = adir.cross(a_s).unit() * ang.cos() + a_s * ang.sin();
            let side = (side - adir * side.dot(adir)).unit();
            let vb = M3([adir.cross(side), adir, side]);
            f.add(Cuboid(tail - adir * 1.0 + side * (shr + 0.3), v(vt / 2.0, 0.85, 0.42), 0.12, vb), 0.06);
        }
        let axf = (wr - el).unit();
        for t in [0.3, 0.85] {
            // enarmes round the forearm
            f.add(Ring(el.lerp(wr, t), axf.unit(), 1.05 * s * hero.body.bulk, cfg.r_feature(0.3)), 0.06);
        }
        f.apply_each(&fb_l);
        f.apply_each(&fd_l);
        (hero.race.hand_detail)(cfg, f, hero, lh, v(0.05, 0.1, 1.0), back_l)?;
        wear::gauntlet_lames(f, hero, &[(rh, back_r, -1.0), (lh, back_l, 1.0)]);
        Ok(())
    }

    fn headgear(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, _p: Local) -> Result<()> {
        if hero.cover != "helm" {
            return Ok(());
        }
        f.apply_each(&helm_ops(cfg, &self.j2.clone(), self.p2));
        Ok(())
    }

    fn headgear_under(&mut self, _cfg: &Cfg, f: &mut Field, hero: &Hero, _p: Local) -> Result<()> {
        if hero.cover != "helm" {
            return Ok(());
        }
        let (j2, p2) = fitted(hero, 1.0);
        (self.j2, self.p2) = (j2, p2);
        let (coif, _) = coif_prims(&j2, p2);
        f.add(&coif, 0.2);
        let (ch, rh, hs) = (j2.head, hero.rh, j2.hs);
        let coif_zone = |x: V3| {
            let ql = rh.inv(x - ch) / hs;
            let near = (x - j2.neck).len() < 6.5 * hero.s;
            let face_hole = (ql[0] / 1.45).powi(2) + ((ql[1] + 2.15) / 1.6).powi(2) + ((ql[2] + 0.75) / 1.85).powi(2) < 1.0;
            let on = coif.at(v(x[0], x[1], x[2])) < 0.15;
            ((near && on) && !face_hole) && ql[2] < 0.6
        };
        sphere_mail(f, coif_zone, ch + rh * v(0.0, 0.2, -0.3) * hs, rh, self.pitch * 1.08, self.amp * 1.15, 0.3);
        Ok(())
    }

    fn prims(&mut self, _cfg: &Cfg, _hero: &Hero) -> Vec<Op> {
        let mut out = vec![add(self.hauberk.clone().expect("set by setup"), 0.0)];
        let cloak = self.cloak.clone();
        if let Some(cloak) = cloak {
            out.push(add(cloak, 0.0));
        }
        out
    }

    fn setup(&mut self, cfg: &Cfg, hero: &mut Hero) -> Result<()> {
        let (j, s, gi) = (hero.j, hero.s, hero.girth);
        let pel = j.pelvis;
        self.zt = pel[2] + 1.0 * s;
        self.hauberk = Some(Gown::new(
            Dress {
                c: v(pel[0], pel[1] + 0.05, 0.0),
                rx: 3.2 * s * gi,
                ry: 2.55 * s * gi,
                z_top: self.zt,
                z_bot: j.knee[1.0][2] + 2.0 * s,
                flare: 0.26,
                folds: (0.12, 12.0),
                hem_amp: 0.12,
                bead: cfg.pick(0.3, 0.55),
                back_bulge: 0.0,
            },
            0.0,
            hero.seed,
            0.0,
            (0.0, 0.0),
        ));
        self.cloak = None;
        if !hero.has("no_cloak") {
            self.z_sh = j.chest[2] + 2.6 * s;
            self.cloak = Some(Skirt {
                c: v(pel[0] - 0.2 * s, pel[1] + 1.2 * s, 0.0),
                rx: 4.0 * s * gi,
                ry: 2.9 * s * gi,
                z_top: self.z_sh - 1.0 * s,
                z_bot: hero.g + 1.9 * s,
                t: cfg.pick(1.15, 1.5),
                flare: 0.1,
                open: (1.35, 1.5),
                folds: (0.3 * 1.0_f64.min(s), 15.0),
                hem_amp: 0.35,
                vent: 0.0,
                yaw: -12.0,
            });
        }
        self.sax = SWORD_UP.unit();
        let rh = j.hand[-1.0];
        self.blade = BLADE * 1.0_f64.min(0.55 + 0.45 * s);
        self.tip = rh + self.sax * (self.blade + 0.9 + GRIP / 2.0);
        hero.extents.push(self.tip + self.sax * 1.0);
        Ok(())
    }
}

pub const GRIP: f64 = 2.0;

pub const SWORD_UP: V3 = v(0.1, 0.32, 1.0);

pub const BLADE: f64 = 10.6;

/// A spent arrow snapped in two on the flagstones in front of the right foot (resting in the
/// joints, sunk 0.25 mm into the base so it fuses with it).
pub fn base_props(cfg: &Cfg, h: f64) -> Result<Manifold> {
    let mut f = Field::new(v(-11.0, -11.0, h - 1.0), v(0.0, 0.0, h + 2.0), cfg.vox(0.1));
    let r = cfg.pick(0.36, 0.55);
    let z = h + r - 0.25;
    let (a0, a1) = (v(-8.6, -3.0, z), v(-5.6, -5.8, z)); // front half with the head
    f.add(Cone(a0, a1, r, r), 0.0);
    let d = (a1 - a0).unit();
    let sd = v(-d[1], d[0], 0.0);
    let head = vec![a1 + sd * 0.55 - d * 0.1, a1 + d * 1.4, a1 - sd * 0.55 - d * 0.1];
    for (p, q) in [(head[0], head[1]), (head[2], head[1]), (head[0], head[2])] {
        f.add(Cone(p, q, cfg.pick(0.22, 0.4), cfg.pick(0.22, 0.4)), 0.15); // leaf-shaped iron head
    }
    if !cfg.fdm {
        f.sub(Cone(a0 - d * 0.4, a0 + d * 0.25 + sd * 0.15, 0.2, 0.2), 0.05); // splintered break
    }
    let (b0, b1) = (v(-4.3, -7.6, z), v(-7.0, -8.6, z)); // rear half with the fletching
    f.add(Cone(b0, b1, r, r), 0.0);
    let e = (b1 - b0).unit();
    let se = v(-e[1], e[0], 0.0);
    let vt = cfg.pick(0.35, 0.6);
    f.add(
        Cuboid((b1 + b0) / 2.0 + e * 0.6 + v(0.0, 0.0, r + 0.1), v(0.42, 0.9, vt / 2.0), 0.12, M3([se, e, v(0.0, 0.0, 1.0)])),
        0.08,
    ); // vane lying flat on top
    for sv in [-1.0, 1.0] {
        f.add(
            Cuboid((b1 + b0) / 2.0 + e * 0.6 + se * sv * (r + 0.2), v(vt / 2.0, 0.9, 0.42), 0.12, M3([se, e, v(0.0, 0.0, 1.0)])),
            0.08,
        );
    }
    Ok(f.to_solid()?)
}

/// Planked round shield: iron rim with nails, two notches, domed boss on a riveted flange.
/// Returns (frame, radius, thickness).
pub fn shield(cfg: &Cfg, f: &mut Field, c: V3, nrm: V3, up_hint: V3, seed: u64) -> (M3, f64, f64) {
    let (c, nrm) = (c, nrm.unit());
    let m = basis(nrm, up_hint);
    let (aa, b) = (m.0[0], m.0[1]);
    let (rs, t) = (4.7, cfg.pick(0.85, 1.2));
    f.add(Disc(c, nrm.unit(), rs, t / 2.0, 0.2), 0.0);
    let front = c + nrm * t / 2.0;
    let w = |x: f64, y: f64, z: f64| front + aa * x + b * y + nrm * z;
    let mut rng = Rng::new(seed);
    if !cfg.fdm {
        for x in common::arange(-3.6, 3.7, 0.9) {
            // plank seams, with a little grain between them
            let hl = (rs * rs - x * x).max(0.0).sqrt() - 0.35;
            f.sub(Cone(w(x, -hl, 0.03), w(x, hl, 0.03), 0.07, 0.07), 0.03);
            for j in 0..2 {
                let xx = x + 0.3 + 0.3 * j as f64;
                let hg = (rs * rs - xx * xx).max(0.0).sqrt() - 0.6;
                let y0 = rng.uniform(-hg, 0.0);
                f.sub(Cone(w(xx, y0, 0.02), w(xx, y0 + rng.uniform(1.0, 2.2), 0.02), 0.04, 0.04), 0.02);
            }
        }
    }
    let ring = common::arange(0.0, 361.0, 8.0)
        .map(|q| q.to_radians())
        .map(|a| c + aa * rs * a.cos() + b * rs * a.sin())
        .collect::<Vec<_>>();
    biped::tube(f, &ring, &[(t * 0.62).max(cfg.r_feature(0.4))], 0.05, false); // iron rim, clenched round the edge
    for a in common::arange(5.0, 360.0, 24.0).map(|q| q.to_radians()) {
        f.add(Sphere(w((rs - 0.45) * a.cos(), (rs - 0.45) * a.sin(), 0.05), cfg.r_feature(0.19)), 0.03);
    }
    // boss: a flange ring with rivets and a dome
    f.add(Disc(w(0.0, 0.0, 0.05), nrm.unit(), 1.75, (cfg.pick(0.3, 0.6)) / 2.0, 0.1), 0.04);
    for a in [45.0_f64, 135.0, 225.0, 315.0].map(f64::to_radians) {
        f.add(Sphere(w(1.4 * a.cos(), 1.4 * a.sin(), 0.2), cfg.r_feature(0.2)), 0.03);
    }
    f.add(Inter(Sphere(w(0.0, 0.0, -0.55), 1.55), Plane(w(0.0, 0.0, 0.1), (-nrm).unit()), 0.05), 0.08);
    f.add(Ring(w(0.0, 0.0, 0.12), nrm.unit(), 1.38, cfg.r_feature(0.14)), 0.04);
    // notches hacked into the rim
    for a in [62.0_f64.to_radians(), 200.0_f64.to_radians()] {
        let p0 = c + (aa * a.cos() + b * a.sin()) * (rs + 0.15);
        f.sub(
            Cuboid(
                p0,
                v(0.3, 0.42, t),
                0.05,
                M3([nrm.cross(aa * a.cos() + b * a.sin()).unit(), aa * a.cos() + b * a.sin(), nrm]),
            ),
            0.03,
        );
    }
    (m, rs, t)
}

/// Nasal helm: peaked skull in riveted strips, brow band, nasal. Returns ops.
pub fn helm_ops(cfg: &Cfg, j: &Joints, pp: Local) -> Vec<Op> {
    let (s, rr) = (j.hs, j.rh);
    let e = |q: V3, r: V3| Ellipsoid(pp.p(q), r * s, rr);
    let skull = Union(
        vec![
            Box::new(e(v(0.0, 0.25, 0.55), v(2.5, 2.7, 2.45))),
            Box::new(Cone(pp.p(v(0.0, 0.25, 1.6)), pp.p(v(0.0, 0.35, 3.35)), 1.85 * s, 0.35 * s)),
        ],
        1.0 * s,
    ); // gentle peak
    let cut = Plane(pp.p(v(0.0, 0.0, 0.5)), (rr * -v(0.0, 0.15, 1.0).unit()).unit());
    let mut ops = vec![add(Inter(skull, cut, cfg.pick(0.06, 0.25) * s), 0.08)];
    let band = linspace(-PI, PI, 33)
        .map(|a| pp.p(v(2.55 * a.sin(), 0.25 - 2.75 * a.cos(), 0.5 + 0.15 * (2.75 * a.cos() - 0.25) / 2.75 * 0.0)))
        .collect::<Vec<_>>();
    let band = band.iter().copied().map(|p| p + rr * v(0.0, 0.0, 0.12) * s).collect::<Vec<_>>();
    ops.extend(
        band.windows(2)
            .map(|q| (q[0], q[1]))
            .map(|(a, b)| add(Cone(a, b, cfg.r_feature(0.32 * s), cfg.r_feature(0.32 * s)), 0.08)),
    );
    for i in (0..32).step_by(4) {
        let q = band[i];
        ops.push(add(Sphere(q + (q - pp.p(v(0.0, 0.25, 0.62))).unit() * 0.3 * s, cfg.r_feature(0.22 * s)), 0.04));
    }
    // four raised strips from the band to the peak, riveted
    for a in [0.0_f64, PI / 2.0, PI, -PI / 2.0] {
        let mut pts: Vec<V3> = Vec::new();
        for t in linspace(0.0, 1.0, 8) {
            let el = t * 1.45;
            let r = el.cos();
            pts.push(pp.p(v(2.62 * r * a.sin(), 0.25 - 2.82 * r * a.cos(), 0.62 + 2.6 * el.sin() + 0.25 * t * t)));
        }
        ops.extend(
            pts.windows(2)
                .map(|q| (q[0], q[1]))
                .map(|(aa, b)| add(Cone(aa, b, cfg.r_feature(0.3 * s), cfg.r_feature(0.26 * s)), 0.1)),
        );
        for i in [1, 3, 5] {
            ops.push(add(Sphere(pts[i] + (pts[i] - pp.p(v(0.0, 0.25, 0.6))).unit() * 0.22 * s, cfg.r_feature(0.2 * s)), 0.04));
        }
    }
    // nasal: a bar from the band down over the nose bridge, flaring a little at the end
    let side = rr * v(1.0, 0.0, 0.0);
    let n0 = pp.p(v(0.0, -2.6, 0.62));
    let n1 = pp.p(v(0.0, -2.95, -0.55));
    let vv = (n0 - n1).unit();
    let nn = side.cross(vv).unit();
    let poly = vec![(-0.32 * s, 0.0), (0.32 * s, 0.0), (0.38 * s, -(n0 - n1).len()), (-0.38 * s, -(n0 - n1).len())];
    ops.push(add(Plate::new(n0, side, vv, &poly, cfg.pick(0.6, 1.05)).rounded(0.15), 0.1));
    ops.push(add(Sphere(n0 - vv * 0.35 * s + nn * 0.1, cfg.r_feature(0.2 * s)), 0.04));
    ops
}

/// Mail coif: a hood round the head and neck with an oval face opening, flaring into a short cape
/// over the shoulders. Returns (coif prim, face-opening prim).
pub fn coif_prims(j: &Joints, p: Local) -> (Diff<Union, Ellipsoid>, Ellipsoid) {
    let (s, rr) = (j.hs, j.rh);
    let e = |q: V3, r: V3| Ellipsoid(p.p(q), r * s, rr);
    let sj = j.s;
    let rc = j.rc;
    // round the jaw and throat
    // cape
    let hood = Union(
        vec![
            Box::new(e(v(0.0, 0.3, 0.05), v(2.32, 2.5, 2.55))),
            Box::new(e(v(0.0, 0.25, -1.9), v(2.05, 2.15, 1.8))),
            Box::new(Cone(j.neck + rc * v(0.0, 0.1, 0.9) * sj, j.neck - rc * v(0.0, -0.25, 1.15) * sj, 1.9 * sj, 3.0 * sj)),
            Box::new(Ellipsoid(j.neck - rc * v(0.0, -0.3, 1.25) * sj, v(3.55, 2.45, 0.75) * sj, rc)),
        ],
        0.7 * s,
    );
    let opening = e(v(0.0, -2.15, -0.75), v(1.2, 1.3, 1.6));
    (Diff(hood, opening, 0.12 * s), opening)
}

/// Mail rings laid out in rows of latitude round the centre c (frame R, column 2 = up): rows follow the
/// meridian arc, so the coif keeps an even ring pitch over the crown, round the face and out across the
/// mail cape, where rings laid round a vertical axis smeared into noise on the near-flat cape.
pub fn sphere_mail(f: &mut Field, zone: impl Fn(V3) -> bool + Sync, c: V3, r: M3, pitch: f64, amp: f64, band: f64) {
    let row_h = 0.82 * pitch;
    f.ripple(band, |p| {
        if !zone(p) {
            return 0.0;
        }
        let q = r.inv(p - c);
        let across = q[0].hypot(q[1]);
        let th = q[0].atan2(q[1]); // seam at the front (face opening), where there is no mail
        let down = (PI / 2.0 - q[2].atan2(across)) * q.len().max(1.0); // arc length down from the crown
        let row = (down / row_h).floor();
        let du = modulo(th * across.max(0.6) / pitch + 0.5 * modulo(row, 2.0), 1.0) - 0.5;
        let dv = modulo(down / row_h, 1.0) - 0.5;
        let rho = (du * pitch).hypot(dv * row_h);
        0.5 * amp - amp * (-((rho - 0.3 * pitch) / (0.13 * pitch)).powi(2)).exp()
    });
}
