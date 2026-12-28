//! Rogue: a thief creeping forward in a deep crouch, hips pitched forward, back hunched, head lifted to
//! watch the way ahead, left foot placed in front of the right, a dagger held reversed (blade back along the
//! forearm) in each knuckled fist (port of the Halfling Rogue detail pass, #24, onto any race).
//!
//! A pulled-up hood whose front edge sits at the hairline (the whole face clear), with a rolled hem round the
//! opening, a short shoulder cape and a soft point drooping down the back. A fitted leather jerkin (a closure
//! ridge down the front, rows of stitching along the closure and the shoulder and side seams, a stand collar,
//! a short skirt split front and back with a beaded hem) over shirt sleeves with folds, shirt cuffs and laced
//! leather bracers; a belt with a buckle and three flap pouches; a bandolier of four leaf-bladed throwing
//! knives from the left shoulder to the right hip; trousers rolled at mid-shin over soft boots. A cloak of one
//! draped shell hangs from a yoke under the cape, open at the front and trailing behind, its folds deepening
//! toward a rolled hem; a round clasp and a cord at the throat. Forest-path base.
use crate::bases::Style;
use crate::geom::{M3, Pair, V3, basis, linspace, v};
use crate::heroes::core::{Hero, Stance};
use crate::heroes::headgear::fitted;
use crate::heroes::{Class, ClassKit, wear};
use crate::kits::monster::human as folk;
use crate::kits::place::Union;
use crate::kits::pose::{Joints, Sides};
use crate::kits::prims::{Blade, Diff, Disc, Plane, Plate, Skirt};
use crate::kits::{bandit, common, garb, human, pose, townsfolk};
use crate::models::halfling_rogue;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Local, Op, Ring, Sphere, add};
use crate::{Cfg, Result};
use std::f64::consts::PI;

pub const CLASS: Class = Class {
    key: "rogue",
    flags: &[],
    headgear: &["hood", "none"],
    base: Style::Earth,
    stance: Stance {
        pelvis_rot: v(18.0, 0.0, -10.0),
        chest_rot: v(16.0, 0.0, 8.0),
        head_rot: v(-26.0, 0.0, -6.0),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.15, -1.0, 0.0)),
        knee_pole: Sides(v(-0.2, -1.0, 0.3), v(0.2, -1.0, 0.3)),
        elbow_pole: Sides(v(-1.0, 0.6, -0.2), v(1.0, 0.6, -0.2)),
        feet: Pair([(-2.7, 3.3), (2.5, -3.5)]),
        crouch: 0.8,
        pelvis_xy: (0.0, 0.62),
        hands: Sides(v(-0.57, -4.89, -6.56), v(0.41, -5.01, -4.57)),
    },
    kit: || Box::new(Kit::default()),
};

/// What later parts need to know of earlier ones.
#[derive(Default)]
struct Kit {
    j2: Joints,
    daggers: Vec<Op>,
    dhands: Pair<(V3, V3)>,
    plane: (V3, V3),
    skirt: Option<Skirt>,
    wc: V3,
}

impl ClassKit for Kit {
    fn body_ops(&mut self, cfg: &Cfg, hero: &Hero) -> (Vec<Op>, Vec<Op>) {
        let j = hero.j;
        let b = hero.body.bulk;
        let mut ops = {
            let mut all: Vec<Op> = pose::torso(&j, 0.2 + hero.body.belly, 1.0 * hero.body.chest_mul);
            all.extend(bandit::torso_extra_ops(&j));
            all
        };
        let mut det: Vec<Op> = Vec::new();
        for sx in [-1.0, 1.0] {
            ops.extend(bandit::arm_ops(&j, sx, 1.1 * b, false));
            ops.extend(bandit::leg_ops(&j, sx, 1.06 * b));
            let (bo, de) = wear::footwear(cfg, hero, sx, "softboots", 0.5, false);
            ops.extend(bo);
            det.extend(de);
        }
        (ops, det)
    }

    fn dress(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (j, s, gi) = (hero.j, hero.s, hero.girth);
        let (rp, up_c, fwd_c) = (hero.rp, hero.up_c, hero.fwd_c);
        let pel = j.pelvis;
        let neck = j.neck;
        let up_p = rp * v(0.0, 0.0, 1.0);
        let (wc, skirt) = (self.wc, self.skirt.clone().expect("set by setup"));
        let b = hero.body.bulk;
        f.add(&skirt, 0.25);
        let b_pt = wc - up_p * cfg.pick(1.2, 0.3) * s;
        let arms = [-1.0, 1.0].into_iter().map(|sx| (j.sh[sx], j.elbow[sx])).collect::<Vec<_>>();
        let region = move |p: V3| {
            let d_top = (p - neck).dot(up_c) + 0.25 * s;
            let d_bot = -(p - b_pt).dot(up_p);
            let q = p - neck;
            d_top.max(d_bot).max(1.25 * s - (q - up_c * q.dot(up_c)).len())
        };
        let taper = move |pt: V3| {
            let mut w: f64 = 1.0;
            for (c, e) in arms.iter().copied() {
                let ab = e - c;
                let tt =
                    (((pt[0] - c[0]) * ab[0] + (pt[1] - c[1]) * ab[1] + (pt[2] - c[2]) * ab[2]) / ab.dot(ab)).clamp(-0.3, 1.0);
                let dd = ((pt[0] - c[0] - ab[0] * tt).powi(2)
                    + (pt[1] - c[1] - ab[1] * tt).powi(2)
                    + (pt[2] - c[2] - ab[2] * tt).powi(2))
                .sqrt();
                w = w.min(((dd - 1.6 * s * b) / 0.7).clamp(0.0, 1.0));
            }
            w
        };
        let rr = 7.0 * s * gi;
        townsfolk::shell_panel(
            f,
            cfg.pick(0.65, 0.75),
            region,
            pel.min(neck) - V3::splat(rr),
            pel.max(neck) + V3::splat(rr),
            0.06,
            taper,
        );
        garb::cloth_noise(f, hero.seed, 0.03, 1.1, &[(j.head, 3.4 * hero.hs), (j.hand[-1.0], 2.0), (j.hand[1.0], 2.0)]);
        pose::add_ring(
            f,
            &pose::surface_ring(f, neck - up_c * 0.25 * s, up_c, fwd_c, 32, 0.0, 4.0 * s, None),
            0.35 * 0.8_f64.max(s),
            true,
            0.12,
        );
        let mut hemb: Vec<Option<V3>> = Vec::new();
        for aa in common::arange(-180.0, 180.0, 6.0).map(|t| t.to_radians()) {
            hemb.push(f.surface_point(v(skirt.c[0], skirt.c[1], skirt.z_bot + 0.35), v(aa.sin(), -aa.cos(), 0.0), 6.0 * s * gi));
        }
        for (aa, bb) in hemb.iter().copied().zip(hemb.iter().copied().cycle().skip(1)) {
            if let (Some(aa), Some(bb)) = (aa, bb) {
                if (bb - aa).len() < 1.0 {
                    f.add(Cone(aa, bb, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.1);
                }
            }
        }
        for sx in [-1.0, 1.0] {
            // sleeves: folds, shirt cuffs, laced bracers
            let (el, wr, sh) = (j.elbow[sx], j.wrist[sx], j.sh[sx]);
            pose::sleeve_folds(f, el, sh, 1.05 * s * b, 3, s, wr - el);
            let axw = (wr - el).unit();
            f.add(Ring(wr - axw * 0.05, axw.unit(), 0.66 * s * b + 0.05, cfg.r_feature(0.2)), 0.06);
            let (a, bb2) = (el.lerp(wr, 0.45), el.lerp(wr, 0.9));
            f.add(Cone(a, bb2, 0.98 * s * b, 0.85 * s * b), 0.06);
            let ax = (bb2 - a).unit();
            for t in [0.0, 1.0] {
                f.add(Ring(a.lerp(bb2, t), ax.unit(), (0.98 - 0.13 * t) * s * b - 0.03, cfg.r_feature(0.12)), 0.04);
            }
            let m = basis(ax, v(sx * 0.7, 0.0, 1.0).unit());
            let (wd, out) = (m.0[0], m.0[1]);
            if !cfg.fdm {
                for sg in [-1.0, 1.0] {
                    let mut pts: Vec<V3> = Vec::new();
                    for t in linspace(0.12, 0.88, 9) {
                        let Some(q) =
                            f.surface_point(a.lerp(bb2, t) + wd * sg * (-0.4 + 0.8 * (t - 0.12) / 0.76) * s, out, 2.0 * b)
                        else {
                            continue;
                        };
                        pts.push(q);
                    }
                    townsfolk::groove_line(f, &pts, 0.05, 0.03, 0.03, 1.0);
                }
            }
        }
        if hero.race.feet.is_empty() {
            // trouser cuffs rolled over the boot tops, laid on the leg's surface
            for sx in [-1.0, 1.0] {
                let (kn, an) = (j.knee[sx], j.ankle[sx]);
                let ring = pose::surface_ring(f, kn.lerp(an, 0.5), (kn - an).unit(), hero.fwd_p, 24, 0.05, 3.0 * s * b, None);
                if ring.len() > 8 {
                    pose::add_ring(f, &ring, cfg.r_feature(0.25), true, 0.1);
                }
            }
        }
        bandolier(cfg, f, hero);
        let belt = pose::surface_ring(f, wc, rp * v(0.0, 0.12, 1.0), rp * v(0.0, -1.0, 0.0), 44, 0.1, 8.0 * s * gi, None);
        pose::add_strap(f, &belt, wc, cfg.fdm_min(0.7 * 0.8_f64.max(s), 1.2), cfg.fdm_min(0.6, 1.0), true, 0.1, 2.5);
        if !belt.is_empty() {
            let front = belt
                .iter()
                .copied()
                .min_by(|&a, &b| a.dot(rp * v(0.0, 1.0, 0.0)).total_cmp(&b.dot(rp * v(0.0, 1.0, 0.0))))
                .expect("a point");
            wear::buckle(cfg, f, front, 0.8_f64.max(s));
        }
        for ang in [62.0_f64, -62.0, -150.0] {
            let a = ang.to_radians();
            let d = rp * v(a.sin(), -a.cos(), 0.0);
            let q = f.surface_point(wc - up_p * 0.9 * s, d, 8.0 * s * gi);
            let Some(q) = q else {
                continue;
            };
            let m = basis(d, up_p);
            let ps = 0.8_f64.max(s) / 0.8;
            let c = q + d * cfg.pick(0.4, 0.5) * ps - up_p * 0.1;
            let pz = cfg.pick(0.45, 0.62) * ps;
            f.add(Cuboid(c, v(cfg.pick(0.65, 0.78) * ps, cfg.pick(0.75, 0.9) * ps, pz), cfg.pick(0.3, 0.25), m), 0.12);
            f.add(
                Cuboid(c + m.0[1] * 0.55 * ps + d * 0.1, v(cfg.pick(0.7, 0.83) * ps, cfg.pick(0.4, 0.55) * ps, pz), 0.2, m),
                0.05,
            );
            f.add(Sphere(c + m.0[1] * 0.18 * ps + d * (pz + 0.05), cfg.r_feature(0.18)), 0.03);
        }
        if !hero.has("no_cloak") {
            f.apply_each(&halfling_rogue::cape_ops(&j));
        }
        halfling_rogue::stitch_lines(cfg, f, &j);
        if let Some(q) = f.surface_point(neck - up_c * 0.3 * s, fwd_c + up_c * 0.2, 5.0 * s) {
            let nq = human::grad(f, q);
            f.add(Disc(q + nq * 0.15, nq.unit(), 0.62 * 0.8_f64.max(s), (cfg.pick(0.4, 0.8)) / 2.0, 0.12), 0.05);
            f.add(Sphere(q + nq * 0.4, cfg.r_feature(0.26)), 0.05);
            let mut cord: Vec<V3> = Vec::new();
            for x in linspace(-3.0, 3.0, 13) {
                let Some(qq) = f.surface_point(hero.pc(v(x, 0.0, 2.2 - 0.12 * x.abs())), fwd_c + up_c * 0.4, 5.0 * s) else {
                    continue;
                };
                cord.push(qq + human::grad(f, qq) * 0.05);
            }
            for (aa, bb) in cord.windows(2).map(|q| (q[0], q[1])) {
                if (bb - aa).len() < 1.2 {
                    f.add(Cone(aa, bb, cfg.r_feature(0.16), cfg.r_feature(0.16)), 0.05);
                }
            }
        }
        if !hero.has("no_cloak") {
            let k = s / 0.8;
            let top_c = hero.pc(v(0.0, 0.6, 2.4));
            let rh = [5.2 * k, 4.8 * k].map(|r| r.min(hero.r_top - 4.5));
            let cloak = halfling_rogue::CloakShell::new(
                v(top_c[0], top_c[1] - 0.3 * k, top_c[2] + 0.6 * k),
                v(pel[0], pel[1] + 2.2 * k.min(1.2), hero.g + 0.6),
                [3.3 * s * gi, 1.3 * s * gi],
                rh,
                cfg.pick(0.95, 1.2),
                hero.seed + 31,
                8.0,
                0.8 * k.min(1.0),
            );
            f.add(&cloak, 0.3);
            let hem = cloak.hem_points(44).into_iter().filter(|&q| q[0].hypot(q[1]) < hero.r_top - 0.6).collect::<Vec<_>>();
            for (aa, bb) in hem.windows(2).map(|q| (q[0], q[1])) {
                if (bb - aa).len() < 1.5 {
                    f.add(Cone(aa, bb, cfg.pick(0.42, 0.62), cfg.pick(0.42, 0.62)), 0.2);
                }
            }
        }
        Ok(())
    }

    fn hands(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (_j, s) = (hero.j, hero.s);
        for sx in [-1.0, 1.0] {
            let (hd, ax) = self.dhands[sx];
            let back = v(sx * 1.0, 0.0, 0.0);
            let fb = human::grip_ops(cfg, hd, -ax, back, cfg.r_haft(0.45), s * 1.05 * hero.body.hand_mul, 1.0, 245.0, true);
            f.apply_each(&fb);
            (hero.race.hand_detail)(cfg, f, hero, hd, -ax, back)?;
            pose::grip_wrap(f, hd, ax, 1.7 * 0.8_f64.max(s), cfg.r_haft(0.45), 4.0, 0.8_f64.max(s));
        }
        f.apply_each(&self.daggers);
        Ok(())
    }

    fn headgear(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, _p: Local) -> Result<()> {
        if hero.cover == "hood" {
            halfling_rogue::hood_hem(cfg, f, &self.j2.clone(), self.plane);
        }
        Ok(())
    }

    fn headgear_under(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, _p: Local) -> Result<()> {
        if hero.cover != "hood" {
            return Ok(());
        }
        let (j2, p2) = fitted(hero, 1.02);
        self.j2 = j2;
        let (hood, plane) = hood_parts(cfg, &j2, p2, hero.has("ears_through_hood"));
        self.plane = plane;
        f.apply_each(&hood);
        Ok(())
    }

    fn prims(&mut self, _cfg: &Cfg, _hero: &Hero) -> Vec<Op> {
        { vec![add(self.skirt.clone().expect("set by setup"), 0.0)] }
    }

    fn setup(&mut self, cfg: &Cfg, hero: &mut Hero) -> Result<()> {
        let (j, s, gi) = (hero.j, hero.s, hero.girth);
        let (pel, rp) = (j.pelvis, hero.rp);
        self.wc = pel + rp * (v(0.0, 0.0, 1.55) * s);
        let z_mid = [-1.0, 1.0].into_iter().map(|sx| 0.5 * (j.hip[sx][2] + j.knee[sx][2])).sum::<f64>()
            / [-1.0, 1.0].into_iter().map(|sx| 0.5 * (j.hip[sx][2] + j.knee[sx][2])).collect::<Vec<_>>().len() as f64;
        self.skirt = Some(Skirt {
            c: v(pel[0], pel[1] - 0.3 * s, 0.0),
            rx: 3.7 * s * gi,
            ry: 2.8 * s * gi,
            z_top: self.wc[2] + 0.6 * s,
            z_bot: z_mid,
            t: cfg.pick(0.85, 1.1),
            flare: 0.22,
            open: (0.1, 0.3),
            folds: (0.12, 9.0),
            hem_amp: 0.12,
            vent: 0.25,
            yaw: -10.0,
        });

        for sx in [-1.0, 1.0] {
            let hd = j.hand[sx];
            let ax = v(sx * DAG_X, 0.35, -1.0).unit();
            // a dagger with a blade no thinner than what a small figure prints
            let (blade, ds) = (3.4 * 1.0_f64.max(s / 0.8).sqrt(), 0.8_f64.max(s));
            let mut dg = folk::dagger_ops(cfg, hd, ax, v(0.0, -1.0, 0.0), blade, ds, true);
            dg[1] = add(stout_blade(cfg, hd, ax, blade, ds), dg[1].k);
            for o in &dg {
                let (lo, hi) = o.prim.bbox();
                hero.extents.extend([lo, hi]);
            }
            self.daggers.extend(dg);
            self.dhands[sx] = (hd, ax);
        }
        Ok(())
    }
}

pub const DAG_X: f64 = 0.5;

/// Left shoulder to right hip, ending under the belt, four leaf-bladed throwing knives.
pub fn bandolier(cfg: &Cfg, f: &mut Field, hero: &Hero) {
    let (_j, s) = (hero.j, hero.s);
    let (a, b) = (hero.pc(v(2.3, 0.0, 1.9)), hero.pp(v(-2.7, 0.0, 0.2)));
    let (c0, dvdv) = ((a + b) * 0.5, (b - a).unit());
    let fwq = (hero.fwd_c - dvdv * hero.fwd_c.dot(dvdv)).unit();
    let mut path: Vec<V3> = Vec::new();
    for phi in linspace(PI * 0.9, 0.0, 36) {
        let r = townsfolk::surface_path(f, &[(c0, dvdv * phi.cos() + fwq * phi.sin())], 10.0 * s * hero.girth, 0.0);
        if !r.is_empty() {
            path.push(r[0]);
        }
    }
    let sw = cfg.fdm_min(0.4, 0.8);
    let ks = 0.8_f64.max(s) / 0.8;
    if path.len() <= 8 {
        return;
    }
    townsfolk::band_panel(f, &path, 0.8 * ks, sw, 0.08);
    let n_p = path.len();
    let tp = cfg.pick(0.62, 1.0); // knife blades: above the 0.54 mm wall limit
    let hh = cfg.choose(v(0.18, 0.5, 0.15), v(0.5, 0.5, 0.28)).zip(v(ks, ks, 1.0), |a, b| a * b);
    for i in linspace(0.2 * n_p as f64, 0.8 * n_p as f64 - 1.0, 4).map(|x| (x.round_ties_even() as usize) as f64) {
        let q = path[i as usize];
        let t0 = path[(i + 1.0).min(n_p as f64 - 1.0) as usize] - path[(i - 1.0).max(0.0) as usize];
        let nrm = human::grad(f, q);
        let t = (t0 - nrm * t0.dot(nrm)).unit();
        let u = t.cross(nrm);
        let mk = M3([u, t, nrm]);
        let base_c = q + nrm * (sw + 0.02);
        let ch = base_c - t * 0.5 * ks + nrm * hh[2] * 0.8;
        f.add(Cuboid(ch, hh, 0.08, mk), 0.03);
        if !cfg.fdm {
            f.add(Cuboid(ch, v(hh[0] + 0.22, 0.17, hh[2] + 0.12), 0.08, mk), 0.03);
        }
        let wb = cfg.pick(0.5, 0.95) * ks;
        let leaf = vec![
            (0.0, 0.0),
            (0.45 * wb, 0.25 * ks),
            (0.5 * wb, 0.7 * ks),
            (0.28 * wb, 1.1 * ks),
            (0.0, 1.4 * ks),
            (-0.28 * wb, 1.1 * ks),
            (-0.5 * wb, 0.7 * ks),
            (-0.45 * wb, 0.25 * ks),
        ];
        f.add(Plate::new(base_c + nrm * tp * 0.45, u, t, &leaf, tp), 0.03);
    }
}

/// Pulled-up hood, its front edge at the hairline, falling onto the shoulders, a point drooping down
/// the back; side openings for the ears only when the race's ears poke through. Returns (ops, plane).
pub fn hood_parts(cfg: &Cfg, j: &Joints, p: Local, ear_holes: bool) -> (Vec<Op>, (V3, V3)) {
    let (s, rr) = (j.hs, j.rh);
    let e = |q: V3, r: V3| Ellipsoid(p.p(q), r * s, rr);
    let shell = Union(
        vec![
            Box::new(e(v(0.0, 0.3, 0.25), v(2.9, 3.0, 2.85) * cfg.pick(1.0, 1.03))),
            Box::new(e(v(0.0, 0.7, -2.5), v(3.3, 2.7, 1.7))),
            Box::new(Cone(p.p(v(0.0, 1.9, 0.9)), p.p(v(0.0, 3.7, -1.9)), 1.25 * s, cfg.r_feature(0.4 * s))),
        ],
        0.85 * s,
    );
    let o_cut = p.p(v(0.0, -1.2, 0.0));
    let n_cut = (rr * v(0.0, 1.0, 0.2)).unit();
    let cavity = Union(
        vec![
            Box::new(e(v(0.0, 0.2, 0.1), v(2.2, 2.5, 2.2) * cfg.pick(1.0, 0.82))),
            Box::new(e(v(0.0, -0.8, -0.5), v(1.95, 1.9, 2.4))),
        ],
        0.4 * s,
    );
    let hood = Diff(Diff(shell, Plane(o_cut, n_cut.unit()), 0.12 * s), cavity, 0.22 * s);
    if ear_holes {
        let ear = |sx: f64| e(v(sx * 2.45, 0.4, 0.15), v(0.95, 0.8, 1.05));
        return (vec![add(Diff(Diff(hood, ear(-1.0), 0.12 * s), ear(1.0), 0.12 * s), 0.25)], (o_cut, n_cut));
    }
    (vec![add(hood, 0.25)], (o_cut, n_cut))
}

/// The blade of `kits::monster::human::dagger_ops`, wider and thicker.
fn stout_blade(cfg: &Cfg, c: V3, ax: V3, blade: f64, s: f64) -> Blade {
    let flat = v(0.0, -1.0, 0.0);
    let g0 = c + ax * s;
    let pts = [0.1 / (blade * s), 0.35, 0.75, 1.0].map(|t| g0 + ax * blade * s * t);
    let least = cfg.pick(0.0, 0.55);
    let hw = [(0.42, 0.5), (0.4, 0.5), (0.3, 0.42)].map(|(w, m): (f64, f64)| (w * s).max(least).max(m));
    Blade::new(&pts, &[hw[0], hw[1], hw[2], 0.0], cfg.pick(0.92, 1.15), (flat - ax * flat.dot(ax)).unit())
}
