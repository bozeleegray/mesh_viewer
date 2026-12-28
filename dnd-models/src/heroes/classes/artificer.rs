//! Artificer: an inventor standing easy, a heavy adjustable wrench hanging in the right hand, the left hand
//! held out palm up beneath a hovering clockwork drone tethered to it by three arcing arcane threads, the head
//! turned to watch it (original design for #1320, built on the shared skeleton).
//!
//! Outfit: a tunic with a short skirt under a leather work apron (a bib over the chest on a neck strap, waist
//! ties, a stitched border, two front pockets holding a screwdriver, a pencil and a pair of tongs); sleeves
//! rolled to the elbow over bare forearms; a heavy work glove on the right hand; on the left forearm a
//! mechanical gauntlet (a riveted bracer with two toothed gears, a coiled feed pipe and a pressure dial). A
//! belt with a buckle and two pouches; a bandolier of five corked vials across the chest. On the back a
//! riveted pack carrying a small boiler tank with domed ends, a valve wheel and a pipe curving forward over the
//! left shoulder. Trousers and soft boots. Headgear: brass goggles pushed up on the brow (a strap round the
//! head, two lens cups with rims and glass). Drone: a sphere with an equatorial toothed ring, a lens eye, two
//! rotor blades on posts and three dangling claw legs. Base: a dropped cog and two bolts on the cobbles.
use crate::bases::Style;
use crate::geom::{M3, Pair, UP, V3, basis, linspace, v};
use crate::heroes::core::{Hero, Stance};
use crate::heroes::headgear::fitted;
use crate::heroes::{Class, ClassKit, wear};
use crate::kits::pose::Sides;
use crate::kits::prims::{Disc, Plate, Skirt};
use crate::kits::{bandit, biped, garb, human, pose, townsfolk};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Local, Op, Ring, Sphere, add};
use crate::{Cfg, Manifold, Result};
use std::f64::consts::PI;

pub const CLASS: Class = Class {
    key: "artificer",
    flags: &[],
    headgear: &["goggles", "none"],
    base: Style::Cobblestone,
    stance: Stance {
        pelvis_rot: v(0.0, 0.0, -6.0),
        chest_rot: v(-3.0, 0.0, 10.0),
        head_rot: v(6.0, 0.0, 14.0),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.35, -1.0, 0.0)),
        knee_pole: Sides(v(-0.2, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        elbow_pole: Sides(v(-0.8, 0.5, -0.6), v(1.0, 0.4, -1.0)),
        feet: Pair([(-1.9, 1.0), (1.9, -1.6)]),
        crouch: 0.985,
        pelvis_xy: (0.0, 0.3),
        hands: Sides(v(-0.7, -1.0, -9.6), v(-0.4, -7.6, -3.4)),
    },
    kit: || Box::new(Kit::default()),
};

/// What later parts need to know of earlier ones.
#[derive(Default)]
struct Kit {
    drone_c: V3,
    drone_r: f64,
    pack: bool,
    palm: V3,
    skirt: Option<Skirt>,
    waist: V3,
}

impl ClassKit for Kit {
    fn base_props(&mut self, cfg: &Cfg, hero: &Hero) -> Result<Option<Manifold>> {
        let h = hero.h;
        let r = hero.r_top;
        let mut f = Field::new(v(-r, -r, h - 1.0), v(r, r, h + 2.0), cfg.vox(0.1));
        let c = v(r * 0.55, -r * 0.45, h + 0.2);
        gear(cfg, &mut f, c, v(0.0, 0.0, 1.0), 1.3, cfg.pick(0.45, 0.7), 12, v(1.0, 0.0, 0.0), true);
        for (x, y, yaw) in [(-r * 0.5, -r * 0.55, 20.0_f64), (-r * 0.35, -r * 0.7, 75.0)] {
            let d = v(yaw.to_radians().cos(), yaw.to_radians().sin(), 0.0);
            let p = v(x, y, h + 0.3);
            f.add(Cone(p - d * 0.7, p + d * 0.5, cfg.r_haft(0.26), cfg.r_haft(0.26)), 0.03); // shank
            let hx = Cuboid(p - d * 0.85, v(0.3, 0.42, 0.36), 0.08, M3([d, UP.cross(d), UP]));
            f.add(hx, 0.03); // head
        }
        Ok(Some(f.to_solid()?))
    }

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
            ops.extend(bandit::arm_ops(&j, sx, 1.06 * b, true));
            ops.extend(bandit::leg_ops(&j, sx, 1.06 * b));
            let (bo, de) = wear::footwear(cfg, hero, sx, "softboots", 0.55, true);
            ops.extend(bo);
            det.extend(de);
        }
        (ops, det)
    }

    fn dress(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (jj, s, gi) = (hero.j, hero.s, hero.girth);
        let (up_c, fwd_c, side_c) = (hero.up_c, hero.fwd_c, hero.side_c);
        let b = hero.body.bulk;
        let (_pel, cc) = (jj.pelvis, jj.chest);
        f.add(self.skirt.clone().expect("set by setup"), 0.2);
        let (rh, lh) = (jj.hand[-1.0], jj.hand[1.0]);
        garb::cloth_noise(f, hero.seed, 0.03, 1.2, &[(jj.head, 3.2 * hero.hs), (lh, 2.0), (rh, 2.0)]);
        for sx in [-1.0, 1.0] {
            // rolled sleeves at the elbow, laid on the arm's surface
            let (el, wr) = (jj.elbow[sx], jj.wrist[sx]);
            let ax = (wr - el).unit();
            for j in 0..2 {
                let ring = pose::surface_ring(f, el + ax * (0.15 + 0.4 * j as f64) * s, ax, up_c, 24, 0.05, 3.0 * s * b, None);
                if ring.len() > 8 {
                    biped::tube(
                        f,
                        &{
                            let mut all: Vec<V3> = ring.clone();
                            all.extend(ring[..1].to_vec());
                            all
                        },
                        &[cfg.r_feature(0.26 * 0.8_f64.max(s))],
                        0.12,
                        false,
                    );
                }
            }
        }
        // leather work apron: bib from the chest to above the knee, in front only
        let z_top = cc[2] + 1.6 * s;
        let z_hem = jj.knee[1.0][2] + 1.2 * s;
        let hw = |z: f64| (1.6 * s + 0.9 * s * ((z_top - 2.5 * s - z) / (3.0 * s)).clamp(0.0, 1.0)) * gi;
        let t_ap = cfg.pick(0.68, 0.9);
        let apron = {
            let hw = hw.clone();
            move |p: V3| {
                let q = v(p[0] - cc[0], p[1] - cc[1], p[2] - cc[2]);
                let (fw, sd) = (q.dot(fwd_c.zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit()), q.dot(side_c));
                (z_hem - p[2]).max(p[2] - z_top).max(-(fw - 0.6 * s)).max(sd.abs() - hw(p[2]))
            }
        };
        let rr = 9.0 * s * gi;
        townsfolk::shell_panel(
            f,
            t_ap,
            apron,
            v(cc[0] - rr, cc[1] - rr, z_hem - 1.0),
            v(cc[0] + rr, cc[1] + rr, z_top + 1.0),
            0.05,
            |_| 1.0,
        );
        let dxy = fwd_c.zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
        if !cfg.fdm {
            // stitched border
            for sg in [-1.0, 1.0] {
                let mut pts: Vec<V3> = Vec::new();
                for z in linspace(z_top - 0.3 * s, z_hem + 0.3 * s, 14) {
                    let Some(q) = f.surface_point(v(cc[0], cc[1], z) + side_c * sg * (hw(z) - 0.3 * s), dxy, rr) else {
                        continue;
                    };
                    pts.push(q);
                }
                for q in pts.iter().copied().step_by(1) {
                    f.sub(Sphere(q, 0.09), 0.02);
                }
            }
        }
        let mut hem: Vec<V3> = Vec::new();
        for u in linspace(-1.0, 1.0, 11) {
            let q = f.surface_point(v(cc[0], cc[1], z_hem + 0.2) + side_c * u * (hw(z_hem) - 0.15), dxy, rr);
            if let Some(q) = q {
                hem.push(q);
            }
        }
        if hem.len() > 3 {
            biped::tube(f, &hem, &[cfg.r_feature(cfg.pick(0.22, 0.4))], 0.05, false);
        }
        for sx in [-1.0, 1.0] {
            // neck strap
            let Some(a0) = f.surface_point(v(cc[0], cc[1], z_top - 0.2 * s) + side_c * sx * (hw(z_top) - 0.4 * s), dxy, rr)
            else {
                continue;
            };
            let nk = jj.neck + side_c * sx * 1.0 * s * gi + up_c * 0.2 * s;
            let mut path = vec![a0];
            for t in linspace(0.25, 1.0, 4) {
                let o = a0.lerp(nk, t);
                let Some(q) = f.surface_point(o - dxy * 2.0 * s, dxy + up_c * 0.3, 4.0 * s) else { continue };
                path.push(q + human::grad(f, q) * 0.1);
            }
            pose::add_strap(f, &path, cc, cfg.fdm_min(0.5 * s, 1.0), cfg.fdm_min(0.3, 0.8), false, 0.08, 2.5);
        }
        let mut pk: Vec<(V3, V3, M3)> = Vec::new(); // two front pockets with tools
        for sx in [-1.0, 1.0] {
            let zc = self.waist[2] - 1.6 * s;
            let Some(q) = f.surface_point(v(cc[0], cc[1], zc) + side_c * sx * 1.25 * s * gi, dxy, rr) else { continue };
            let nq = human::grad(f, q);
            let m = basis(nq, UP);
            let pkt = cfg.pick(0.3, 0.6);
            let ps = 0.8_f64.max(s);
            f.add(
                Plate::new(
                    q + nq * pkt * 0.4,
                    m.0[0],
                    m.0[1],
                    &[(-0.9 * ps, -0.9 * ps), (0.9 * ps, -0.9 * ps), (0.9 * ps, 0.7 * ps), (-0.9 * ps, 0.7 * ps)],
                    pkt,
                )
                .rounded(0.1),
                0.04,
            );
            pk.push((q, nq, m));
        }
        let mut rng = Rng::new(hero.seed);
        let ps = 0.8_f64.max(s);
        for (i, (q, nq, m)) in pk.iter().copied().enumerate() {
            // tools standing in the pockets
            for (_j, (dx, ln, r)) in [(-0.45, 2.0, 0.28), (0.2, 1.6, 0.22), (0.55, 1.9, 0.2)].into_iter().take(2 + i).enumerate()
            {
                let base = q + nq * 0.55 * ps + m.0[0] * dx * ps + m.0[1] * 0.2 * ps;
                let top = base + (UP * 0.95 + m.0[0] * rng.uniform(-0.2, 0.2)) * ln * ps;
                f.add(Cone(base, top, cfg.r_haft(r * ps), cfg.r_haft(r * 0.85 * ps)), 0.04);
                f.add(Sphere(top, cfg.r_haft(r * 1.1 * ps)), 0.03);
            }
        }
        let belt_pts = wear::sword_belt(cfg, f, hero, false, true, 0.75).expect("a point of the surface");
        if !belt_pts.is_empty() {
            wear::pouch(cfg, f, wear::side_point(f, hero, &belt_pts, v(1.0, 0.6, 0.0)), s, 0.9);
        }
        // bandolier of five corked vials, right shoulder to left hip, over the apron bib
        let (a, bb) = (hero.pc(v(-2.4, 0.0, 2.0)), hero.pp(v(2.7, 0.0, 1.0)));
        let (c0, dv) = ((a + bb) * 0.5, (bb - a).unit());
        let fwq = (fwd_c - dv * fwd_c.dot(dv)).unit();
        let mut path: Vec<V3> = Vec::new();
        for phi in linspace(PI * 0.92, 0.0, 34) {
            let Some(q) = f.surface_point(c0, dv * phi.cos() + fwq * phi.sin(), 10.0 * s * gi) else { continue };
            path.push(q);
        }
        if path.len() > 8 {
            pose::add_strap(f, &path, c0, cfg.fdm_min(0.7 * s, 1.1), cfg.fdm_min(0.35, 0.8), false, 0.08, 2.5);
            let n_p = path.len();
            for i in linspace(0.3 * n_p as f64, 0.62 * n_p as f64, 5).map(|x| (x.round_ties_even() as usize) as f64) {
                let q = path[i as usize];
                let nq = human::grad(f, q);
                let vr = 0.38 * ps;
                let c = q + nq * (vr + 0.25);
                f.add(Cone(c - UP * 0.7 * ps, c + UP * 0.55 * ps, vr, vr * 0.95), 0.05); // vial
                f.add(Sphere(c - UP * 0.7 * ps, vr), 0.05);
                f.add(Cone(c + UP * 0.55 * ps, c + UP * 0.95 * ps, vr * 0.55, vr * 0.5), 0.04); // cork
                f.add(Ring(c + UP * 0.1 * ps, UP.unit(), vr + 0.05, cfg.r_feature(0.12)), 0.03); // loop
            }
        }
        if self.pack {
            backpack(cfg, f, hero)?;
        }
        gauntlet(cfg, f, hero)?;
        Ok(())
    }

    fn hands(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (jj, s) = (hero.j, hero.s);
        let hm = hero.body.hand_mul;
        let rh = jj.hand[-1.0];
        f.apply_each(&pose::open_hand(cfg, self.palm, v(0.1, -1.0, 0.15), v(0.0, 0.0, 1.0), s * hm, 1.5));
        let (dc, dr) = (self.drone_c, self.drone_r);
        f.add(Sphere(dc, dr), 0.0);
        gear(cfg, f, dc, UP, dr + 0.15, cfg.pick(0.35, 0.6), 14, v(0.0, -1.0, 0.0), false);
        let eye = dc + v(0.0, -1.0, 0.0) * dr;
        f.add(Disc(eye, v(0.0, -1.0, 0.0).unit(), dr * 0.42, (cfg.pick(0.65, 0.8)) / 2.0, 0.1), 0.04);
        f.add(Ring(eye + v(0.0, -0.2, 0.0), v(0.0, -1.0, 0.0).unit(), dr * 0.42, cfg.r_feature(0.12)), 0.02);
        if !cfg.fdm {
            f.sub(Sphere(eye + v(0.0, -0.45, 0.0), dr * 0.22), 0.03);
        }
        for sx in [-1.0, 1.0] {
            // rotor posts and blades
            let post = dc + v(sx * dr * 0.55, 0.0, dr * 0.85);
            let top = post + v(sx * 0.4, 0.0, 0.9) * 0.8_f64.max(s);
            f.add(Cone(post, top, cfg.r_haft(0.2), cfg.r_haft(0.2)), 0.04);
            f.add(Sphere(top, cfg.r_haft(0.28)), 0.03);
            for j in 0..2 {
                let th = (30.0 + 90.0 * j as f64 + sx * 20.0).to_radians();
                let d = v(th.cos(), th.sin(), 0.0);
                let l = 1.2 * 0.8_f64.max(s);
                f.add(
                    Cuboid(
                        top + d * l * 0.5,
                        v(l * 0.5, cfg.pick(0.3, 0.5), cfg.pick(0.33, 0.55)),
                        0.05,
                        M3([d, UP.cross(d), UP]),
                    ),
                    0.03,
                );
            }
        }
        for j in 0..3 {
            // dangling claw legs
            let th = 2.0 * PI * j as f64 / 3.0 + 0.5;
            let d = v(th.cos(), th.sin(), 0.0);
            let a0 = dc + d * dr * 0.6 - UP * dr * 0.7;
            let a1 = a0 + d * 0.4 - UP * 0.6 * 0.8_f64.max(s);
            let a2 = a1 - d * 0.15 - UP * 0.45 * 0.8_f64.max(s);
            biped::tube(f, &[a0, a1, a2], &[cfg.r_haft(0.2), cfg.r_haft(0.18), cfg.r_feature(0.15)], 0.04, false);
        }
        let (p0, p1) = (self.palm + UP * 0.25 * s, dc - UP * dr * 0.55);
        for j in 0..3 {
            // arcane threads tethering the drone to the palm
            let mut pts: Vec<V3> = Vec::new();
            for t in linspace(0.0, 1.0, 12) {
                let a = 2.0 * PI * (1.2 * t + j as f64 / 3.0);
                let rr = (0.6 * (PI * t).sin() + 0.12) * 0.8_f64.max(s);
                pts.push(p0.lerp(p1, t) + v(rr * a.cos(), rr * a.sin(), 0.0));
            }
            biped::tube(f, &pts, &vec![cfg.pick(0.3, 0.5); pts.len()], 0.08, false);
        }
        // wrench hanging in the gloved right hand
        let wd = v(0.05, -0.15, -1.0).unit();
        let ws = 1.0_f64.min(0.6 + 0.4 * s);
        let hr = cfg.r_haft(0.42);
        let (handle0, head) = (rh + wd * -1.6 * ws, rh + wd * 4.2 * ws);
        f.add(Cone(handle0, head, hr, hr * 0.92), 0.05);
        f.add(Sphere(handle0, hr * 1.1), 0.04);
        let side = wd.cross(v(0.0, -1.0, 0.0)).unit();
        let t = cfg.pick(0.55, 0.9);
        let mh = M3([side, wd.cross(side), wd]);
        f.add(Cuboid(head + wd * 0.6 * ws, v(1.15 * ws, t / 2.0, 0.75 * ws), 0.15, mh), 0.08); // head
        for sg in [-1.0, 1.0] {
            // open jaws
            f.add(Cuboid(head + wd * 1.65 * ws + side * sg * 0.75 * ws, v(0.32 * ws, t / 2.0, 0.55 * ws), 0.1, mh), 0.05);
        }
        f.add(
            Cone(
                head + wd * 0.2 * ws - side * 0.9 * ws,
                head + wd * 0.2 * ws + side * 0.9 * ws,
                cfg.r_haft(0.3),
                cfg.r_haft(0.3),
            ),
            0.04,
        ); // adjusting screw
        let back = v(-0.8, 0.3, 0.2);
        let (fb, fd) = hero.fist(cfg, rh, -wd, back, hr);
        f.apply_each(&fb);
        f.apply_each(&fd);
        (hero.race.hand_detail)(cfg, f, hero, rh, -wd, back)?;
        let (el, wr) = (jj.elbow[-1.0], jj.wrist[-1.0]);
        let axf = (wr - el).unit();
        f.add(Cone(wr - axf * 1.0 * s, wr + axf * 0.25 * s, 0.95 * s * hero.body.bulk, 0.78 * s * hero.body.bulk), 0.08); // glove cuff
        f.add(Ring(wr - axf * 0.95 * s, axf.unit(), 0.93 * s * hero.body.bulk, cfg.r_feature(0.16)), 0.03);
        Ok(())
    }

    fn headgear(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, _p: Local) -> Result<()> {
        if hero.cover != "goggles" {
            return Ok(());
        }
        let (j2, p2) = fitted(hero, 1.0);
        let hs = j2.hs;
        let rh = hero.rh;
        let band_c = p2.p(v(0.0, 0.25, 0.9));
        let band_n = (rh * v(0.0, -0.25, 1.0)).unit();
        let pts = pose::surface_ring(f, band_c, band_n, rh * v(0.0, -1.0, 0.0), 36, 0.0, 5.0 * hs, None);
        pose::add_strap(f, &pts, band_c, 0.7 * hs, cfg.fdm_min(0.35, 0.9), true, 0.1, 2.5);
        let mut cups: Vec<V3> = Vec::new();
        for sx in [-1.0, 1.0] {
            let o = p2.p(v(sx * 0.75, -0.5, 1.35));
            let d = (rh * v(sx * 0.25, -1.0, 0.55)).unit();
            let Some(q) = f.surface_point(o, d, 4.0 * hs) else { continue };
            let nq = (human::grad(f, q) * 0.5 + d * 0.5).unit();
            let cup = 0.62 * hs;
            f.add(Cone(q - nq * 0.1, q + nq * 0.55 * hs, cup, cup * 0.92), 0.06);
            f.add(Ring(q + nq * 0.55 * hs, nq.unit(), cup * 0.92, cfg.r_feature(0.14)), 0.03);
            f.add(Ellipsoid(q + nq * 0.5 * hs, v(cup * 0.78, cup * 0.78, 0.18), basis(nq, rh * v(0.0, 0.0, 1.0))), 0.02);
            cups.push(q + nq * 0.25 * hs);
        }
        if cups.len() == 2 {
            // bridge between the cups
            f.add(Cone(cups[0], cups[1], cfg.r_feature(0.16 * hs), cfg.r_feature(0.16 * hs)), 0.04);
        }
        Ok(())
    }

    fn prims(&mut self, _cfg: &Cfg, _hero: &Hero) -> Vec<Op> {
        vec![add(self.skirt.clone().expect("set by setup"), 0.0)]
    }

    fn setup(&mut self, cfg: &Cfg, hero: &mut Hero) -> Result<()> {
        let (j, s, gi) = (hero.j, hero.s, hero.girth);
        let pel = j.pelvis;
        self.waist = hero.pp(v(0.0, 0.0, 1.55));
        self.skirt = Some(Skirt {
            c: v(pel[0], pel[1] - 0.1 * s, 0.0),
            rx: 3.1 * s * gi,
            ry: 2.5 * s * gi,
            z_top: self.waist[2] + 0.4 * s,
            z_bot: 0.5 * (j.hip[1.0][2] + j.knee[1.0][2]),
            t: cfg.pick(0.7, 1.1),
            flare: 0.2,
            open: (0.08, 0.25),
            folds: (0.12, 10.0),
            hem_amp: 0.1,
            vent: 0.2,
            yaw: -6.0,
        });
        let lh = j.hand[1.0];
        self.palm = lh + v(0.0, 0.0, -0.15 * s);
        self.drone_r = 1.35 * 1.0_f64.min(0.55 + 0.45 * s);
        self.drone_c = self.palm + v(0.15, -0.2, 3.1 * 0.8_f64.max(s));
        hero.extents.push(self.drone_c + v(0.0, 0.0, self.drone_r + 2.5));
        self.pack = !(hero.has("shell") || hero.has("wings"));
        if self.pack {
            hero.extents.push(hero.pc(v(0.0, 5.5, 4.5)));
        }
        Ok(())
    }
}

/// Toothed gear: a disc of radius r and thickness t facing n, `teeth` square teeth round the rim, a hub
/// boss and (resin) an axle hole and lightening holes.
pub fn gear(cfg: &Cfg, f: &mut Field, c: V3, n: V3, r: f64, t: f64, teeth: usize, up: V3, hole: bool) {
    let n = n.unit();
    let m = basis(n, up);
    let (a, b) = (m.0[0], m.0[1]);
    let t = t.max(cfg.min_feature() + 0.05);
    f.add(Disc(c, n.unit(), r, t / 2.0, 0.1_f64.min(t * 0.3)), 0.02);
    let tw = (0.55 * 2.0 * PI * r / teeth as f64 / 2.0).max(cfg.min_feature() * 0.55);
    for i in 0..teeth {
        let th = 2.0 * PI * i as f64 / teeth as f64;
        let d = a * th.cos() + b * th.sin();
        let mt = M3([n.cross(d), d, n]);
        f.add(Cuboid(c + d * (r + 0.12), v(tw, 0.3, t / 2.0), 0.04, mt), 0.02);
    }
    f.add(Disc(c + n * t * 0.3, n.unit(), r * 0.35, (t * 1.5) / 2.0, 0.08), 0.02);
    if hole && !cfg.fdm {
        f.sub(Cone(c - n * t, c + n * t, cfg.r_feature(0.12), cfg.r_feature(0.12)), 0.01);
        if r > 1.0 {
            for i in 0..4 {
                let th = 2.0 * PI * i as f64 / 4.0 + 0.4;
                let q = c + (a * th.cos() + b * th.sin()) * r * 0.62;
                f.sub(Cone(q - n * t, q + n * t, r * 0.16, r * 0.16), 0.02);
            }
        }
    }
}

pub fn gauntlet(cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
    let (j, s) = (hero.j, hero.s);
    let b = hero.body.bulk;
    let (el, wr) = (j.elbow[1.0], j.wrist[1.0]);
    let ax = (wr - el).unit();
    let (a, bb) = (el.lerp(wr, 0.3), el.lerp(wr, 1.02));
    let (r0, r1) = (0.95 * s * b, 0.85 * s * b);
    f.add(Cone(a, bb, r0, r1), 0.06); // bracer
    for t in [0.0, 1.0] {
        f.add(Ring(a.lerp(bb, t), ax.unit(), (if t == 0.0 { r0 } else { r1 }) - 0.02, cfg.r_feature(0.16)), 0.03);
    }
    let mut out = ax.cross(v(0.0, 0.0, 1.0)).unit();
    if out.dot(hero.side_c) < 0.0 {
        out = -out;
    }
    let upv = out.cross(ax).unit();
    if !cfg.fdm {
        for t in linspace(0.1, 0.9, 5) {
            for d in [out, -out, upv] {
                let Some(q) = f.surface_point(a.lerp(bb, t), d, 2.5 * b) else { continue };
                f.add(Sphere(q, cfg.r_feature(0.12)), 0.02);
            }
        }
    }
    let gs = 0.8_f64.max(s);
    for (t, r_g, n_t) in [(0.35, 0.75, 10), (0.7, 0.55, 8)] {
        // two gears on the outer face
        let Some(q) = f.surface_point(a.lerp(bb, t), out, 2.5 * b) else { continue };
        gear(cfg, f, q + out * 0.2, out, r_g * gs, cfg.pick(0.3, 0.55), n_t, ax, true);
    }
    if let Some(q) = f.surface_point(a.lerp(bb, 0.55), upv, 2.5 * b) {
        f.add(Disc(q + upv * 0.2, upv.unit(), 0.5 * gs, (cfg.pick(0.65, 0.8)) / 2.0, 0.1), 0.04);
        f.add(Ring(q + upv * 0.42, upv.unit(), 0.48 * gs, cfg.r_feature(0.1)), 0.02);
        if !cfg.fdm {
            f.add(Cone(q + upv * 0.48, q + upv * 0.48 + (ax + out).unit() * 0.35 * gs, 0.06, 0.06), 0.01);
        }
    }
    let mut coil: Vec<V3> = Vec::new();
    for t in linspace(0.0, 1.0, 40) {
        // coiled feed pipe from the elbow round the bracer
        let th = 2.0 * PI * 2.2 * t;
        coil.push(a.lerp(bb, 0.05 + 0.85 * t) + (out * th.cos() - upv * th.sin()) * (r0 + 0.25));
    }
    biped::tube(f, &coil, &[cfg.r_haft(0.2)], 0.05, false);
    Ok(())
}

pub fn backpack(cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
    let (jj, s, gi) = (hero.j, hero.s, hero.girth);
    let (_rc, up_c, side_c) = (hero.rc, hero.up_c, hero.side_c);
    let back = -hero.fwd_c;
    let Some(q) = f.surface_point(hero.pc(v(0.0, 0.0, 0.4)), back, 8.0 * s * gi) else { return Ok(()) };
    let m = M3([side_c, back, up_c]);
    let pc = q + back * 1.0 * s;
    f.add(Cuboid(pc, v(2.0, 1.0, 2.3) * s * gi, 0.35 * s, m), 0.15);
    if !cfg.fdm {
        for x in [-1.6, 1.6] {
            for z in [-1.9, 1.9] {
                f.add(Sphere(pc + back * 1.0 * s * gi + side_c * x * s * gi + up_c * z * s, cfg.r_feature(0.16)), 0.02);
            }
        }
    }
    for sx in [-1.0, 1.0] {
        // shoulder straps
        let mut pts = vec![pc + side_c * sx * 1.3 * s + up_c * 2.0 * s];
        for t in linspace(0.2, 1.0, 5) {
            let o = pts[0].lerp(jj.sh[sx] - side_c * sx * 0.9 * s + hero.fwd_c * 0.8 * s, t);
            let qq = f.surface_point(o + up_c * 2.0 * s, -up_c + hero.fwd_c * 0.3, 5.0 * s);
            if let Some(qq) = qq {
                pts.push(qq + human::grad(f, qq) * 0.08);
            }
        }
        pose::add_strap(f, &pts, jj.chest, cfg.fdm_min(0.6 * s, 1.0), cfg.fdm_min(0.3, 0.8), false, 0.08, 2.5);
    }
    let tc = pc + up_c * 3.2 * s + back * 0.3 * s; // boiler tank across the top
    let tr = 0.95 * s;
    f.add(Cone(tc - side_c * 1.8 * s, tc + side_c * 1.8 * s, tr, tr), 0.1);
    for sg in [-1.0, 1.0] {
        f.add(Ellipsoid(tc + side_c * sg * 1.8 * s, v(0.45, 1.0, 1.0) * tr, m), 0.1); // domed ends
        f.add(Ring(tc + side_c * sg * 1.3 * s, side_c.unit(), tr + 0.05, cfg.r_feature(0.14)), 0.03); // bands
    }
    for j in 0..2 {
        // straps holding the tank
        f.add(Ring(tc + side_c * (j as f64 - 0.5) * 1.6 * s, side_c.unit(), tr + 0.08, cfg.r_feature(0.16)), 0.03);
    }
    let vw = tc + up_c * (tr + 0.5 * s) - side_c * 0.9 * s; // valve wheel
    f.add(Cone(tc + up_c * tr * 0.8 - side_c * 0.9 * s, vw, cfg.r_feature(0.2), cfg.r_feature(0.2)), 0.04);
    f.add(Ring(vw, up_c.unit(), 0.5 * 0.8_f64.max(s), cfg.r_feature(0.13)), 0.03);
    for i in 0..4 {
        let th = PI * i as f64 / 2.0;
        let d = side_c * th.cos() + back * th.sin();
        f.add(Cone(vw, vw + d * 0.5 * 0.8_f64.max(s), cfg.r_feature(0.1), cfg.r_feature(0.1)), 0.02);
    }
    let p0 = tc + side_c * 1.5 * s + up_c * tr * 0.6;
    let sh = jj.sh[1.0];
    let p1 = sh + up_c * 1.6 * s + back * 0.6 * s;
    let p2 = sh + up_c * 1.4 * s + hero.fwd_c * 1.2 * s;
    biped::tube(f, &[p0, p0.lerp(p1, 0.5) + up_c * 0.6 * s, p1, p2], &[cfg.r_haft(0.32 * 0.8_f64.max(s))], 0.06, false); // pipe over the shoulder
    f.add(Sphere(p2, cfg.r_haft(0.45 * 0.8_f64.max(s))), 0.05);
    Ok(())
}
