//! Bard: a cheerful minstrel playing a lute, the weight on the right leg, hips cocked, the shoulders leaning
//! back a little and the head tilted (port of the Gnome Bard detail pass, #28, onto any race; the lute is
//! sized to the player and the race supplies the face).
//!
//! A doublet with a row of buttons down the front and a short flared skirt below a buckled belt; puffed upper
//! sleeves gathered above the elbow by a band, slashed to show puffs of the shirt beneath; fitted forearms
//! with turned cuffs; a short cape over the shoulders with a rolled collar, buttoned at each shoulder; hose
//! and long pointed shoes with curled-up toes. Headgear: a soft floppy cap with a band round the brow, its
//! crown slumped to one side, and a long feather rising from the band, sweeping back and curling at the tip
//! (barbs grooved on both faces). Lute: a pear-shaped staved bowl pressed against the belly, a flat
//! soundboard, a sound hole with a rosette ring, a bridge on its plate, a neck with a raised fingerboard and
//! frets, a pegbox bent sharply back with three tuning pegs on each side, four strings from the bridge to the
//! nut. The left hand wraps the neck from behind, its fingers curling over the edge onto the strings; the
//! right hand strums over the sound hole. Cobblestone base.
use crate::bases::Style;
use crate::geom::{M3, Pair, V3, basis, linspace, v};
use crate::heroes::core::{Hero, Stance};
use crate::heroes::headgear::fitted;
use crate::heroes::{Class, ClassKit};
use crate::kits::place::Union;
use crate::kits::pose::{Joints, Sides};
use crate::kits::prims::{Inter, Plane, Skirt};
use crate::kits::{bandit, biped, garb, human, pose};
use crate::models::gnome_bard;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Local, Op, Prim, Ring, Sphere, add};
use crate::{Cfg, Result};
use std::f64::consts::PI;

pub const CLASS: Class = Class {
    key: "bard",
    flags: &[],
    headgear: &["cap", "none"],
    base: Style::Cobblestone,
    stance: Stance {
        pelvis_rot: v(0.0, -5.0, 8.0),
        chest_rot: v(-6.0, 4.0, -12.0),
        head_rot: v(-8.0, 9.0, 10.0),
        toe: Sides(v(-0.35, -0.94, 0.0), v(0.45, -0.9, 0.0)),
        knee_pole: Sides(v(-0.15, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        elbow_pole: Sides(v(-0.8, 0.5, -0.5), v(0.6, 0.4, -0.7)),
        feet: Pair([(-2.0, 0.7), (2.6, -1.8)]),
        crouch: 0.92,
        pelvis_xy: (0.0, 0.44),
        hands: Sides(v(2.97, -4.15, -9.51), v(0.72, -4.76, -8.18)),
    },
    kit: || Box::new(Kit::default()),
};

/// What later parts need to know of earlier ones.
#[derive(Default)]
struct Kit {
    l: Lute,
    cape: Option<Skirt>,
    k: f64,
    r_c: V3,
    skirt: Option<Skirt>,
    t_fret: f64,
    waist: V3,
}

impl ClassKit for Kit {
    fn body_ops(&mut self, cfg: &Cfg, hero: &Hero) -> (Vec<Op>, Vec<Op>) {
        let (j, s) = (hero.j, hero.s);
        let b = hero.body.bulk;
        let mut ops = {
            let mut all: Vec<Op> = pose::torso(&j, 0.4 + hero.body.belly, 1.02 * hero.body.chest_mul);
            all.extend(bandit::torso_extra_ops(&j));
            all
        };
        let mut det: Vec<Op> = Vec::new();
        let sf = s * 1.15 * hero.body.foot_mul;
        for sx in [-1.0, 1.0] {
            ops.extend(bandit::arm_ops(&j, sx, 0.95 * b, false));
            ops.extend(bandit::leg_ops(&j, sx, 0.92 * b));
            if hero.race.feet.is_empty() {
                let (bo, de, _) = gnome_bard::shoe_ops(cfg, j.ankle[sx], j.toe[sx], hero.g, sf, 0.0);
                ops.extend(bo);
                det.extend(de);
            }
        }
        (ops, det)
    }

    fn dress(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (jj, s, gi) = (hero.j, hero.s, hero.girth);
        let (rp, up_c, fwd_c) = (hero.rp, hero.up_c, hero.fwd_c);
        let b = hero.body.bulk;
        f.add(self.skirt.clone().expect("set by setup"), 0.2);
        for sx in [-1.0, 1.0] {
            // puffed, slashed upper sleeves; turned cuffs
            let (sh, el, wr) = (jj.sh[sx], jj.elbow[sx], jj.wrist[sx]);
            let ua = (el - sh).unit();
            let mu = basis(ua, up_c);
            let c = sh.lerp(el, 0.45);
            f.add(Ellipsoid(c, v(1.32, 1.32, 1.65) * s * b, M3([mu.0[0], mu.0[1], ua])), 0.25);
            f.add(Ring(sh.lerp(el, 0.86), ua.unit(), 0.95 * s * b, cfg.r_feature(0.16)), 0.08);
            for j in 0..6 {
                let th = 2.0 * PI * j as f64 / 6.0 + 0.3;
                let rad = mu.0[0] * th.cos() + mu.0[1] * th.sin();
                let q0 = f.surface_point(c - ua * 0.9 * s, rad, 3.0 * b);
                let q1 = f.surface_point(c + ua * 0.9 * s, rad, 3.0 * b);
                let (Some(q0), Some(q1)) = (q0, q1) else {
                    continue;
                };
                if !cfg.fdm {
                    f.sub(Cone(q0, q1, 0.12, 0.12), 0.05);
                }
                f.add(Ellipsoid(q0.lerp(q1, 0.5) - rad * 0.05, v(0.28, 0.28, 0.75 * s / 0.68), basis(q1 - q0, rad)), 0.06);
            }
            let af = (wr - el).unit();
            f.add(Cone(wr - af * 0.75 * s, wr - af * 0.05 * s, 0.72 * s * b, 0.86 * s * b), 0.05);
            f.add(Ring(wr - af * 0.05 * s, af.unit(), 0.84 * s * b, cfg.r_feature(0.14)), 0.04);
        }
        garb::cloth_noise(f, hero.seed, 0.03, 1.0, &[(jj.head, 3.2 * hero.hs), (self.l.c, 4.0 * self.k)]);
        for zz in linspace(-1.4, 1.6, 5) {
            // doublet buttons
            let Some(q) = f.surface_point(hero.pc(v(0.0, 0.0, zz)), fwd_c, 6.0 * s * gi) else { continue };
            f.add(Sphere(q + human::grad(f, q) * 0.06, cfg.r_feature(0.28)), 0.03);
        }
        let waist = self.waist;
        let belt = pose::surface_ring(f, waist, rp * v(0.0, 0.0, 1.0), rp * v(0.0, -1.0, 0.0), 40, 0.05, 8.0 * s * gi, None);
        pose::add_strap(
            f,
            &belt,
            waist,
            cfg.pick(0.62, 1.05) * 1.0_f64.max(s / 0.68 * 0.8),
            cfg.fdm_min(0.3, 1.0),
            true,
            0.08,
            2.5,
        );
        if !belt.is_empty() {
            let fp = rp * v(0.0, -1.0, 0.0);
            let front = belt.iter().copied().min_by(|&a, &b| a.dot(-fp).total_cmp(&b.dot(-fp))).expect("a point");
            let mb = M3([0, 1, 2].map(|i| basis(fp, rp * v(0.0, 0.0, 1.0)).0[[0, 2, 1][i]]));
            f.add(
                Cuboid(
                    front + fp * 0.2,
                    v(0.42, cfg.fdm_min(0.18, 0.5), 0.42).zip(v(s / 0.68, 1.0, s / 0.68), |a, b| a * b),
                    0.1,
                    mb,
                ),
                0.05,
            );
        }
        let cape = self.cape.clone();
        if let Some(cape) = cape {
            f.add(&cape, 0.25);
            let col = linspace(-1.9, 1.9, 17)
                .map(|a| hero.pc(v(a.sin() * 4.1 * gi, 0.45 + a.cos() * 2.3 * gi, 2.35 - 0.12 * a.abs())))
                .collect::<Vec<_>>();
            for (aa, bb) in col.windows(2).map(|q| (q[0], q[1])) {
                f.add(Cone(aa, bb, 0.72 * s, 0.72 * s), 0.3);
            }
            for e in [col[0], col[col.len() - 1]] {
                let Some(q) = f.surface_point(e - fwd_c * 1.2 * s, fwd_c + up_c * 0.6, 3.0 * s) else { continue };
                f.add(Sphere(q + human::grad(f, q) * 0.15, cfg.r_feature(0.32 * 1.0_f64.max(s / 0.68 * 0.8))), 0.04);
            }
        }
        Ok(())
    }

    fn hands(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (j, s, l) = (hero.j, hero.s, self.l);
        let k = self.k;
        f.add(Ellipsoid(l.c - l.nl * 1.25 * k - l.a * 0.2 * k, v(1.9, 1.05, 2.3) * k, l.m), 0.45);
        build_lute(cfg, f, l);
        fret_hand(cfg, f, l, self.t_fret, s);
        let rax = (-l.a * 0.55 - (if l.w[2] > 0.0 { l.w } else { -l.w }) * 0.8).unit();
        let hm = hero.body.hand_mul;
        f.apply_each(&pose::open_hand(cfg, self.r_c, rax, -l.nl, cfg.pick(0.82, 1.1) * k * hm, 0.7));
        f.add(Cone(j.wrist[-1.0], self.r_c, 0.55 * s * hero.body.bulk, 0.5 * s * hero.body.bulk), 0.15);
        f.add(
            Cone(j.wrist[1.0], l.neck_pt(self.t_fret, -0.55 * k, 0.0) - l.nl * 0.35 * k, 0.55 * s * hero.body.bulk, 0.5 * s),
            0.15,
        );
        (hero.race.hand_detail)(cfg, f, hero, self.r_c, rax, -l.nl)?;
        Ok(())
    }

    fn headgear(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, _p: Local) -> Result<()> {
        if hero.cover == "cap" {
            let (j2, p2) = fitted(hero, 1.0);
            feather_cap(cfg, f, hero, &j2, p2);
        }
        Ok(())
    }

    fn prims(&mut self, _cfg: &Cfg, _hero: &Hero) -> Vec<Op> {
        let mut out = vec![add(self.skirt.clone().expect("set by setup"), 0.0), add(self.l.body_prim(), 0.0)];
        let cape = self.cape.clone();
        if let Some(cape) = cape {
            out.push(add(cape, 0.0));
        }
        out
    }

    fn setup(&mut self, cfg: &Cfg, hero: &mut Hero) -> Result<()> {
        let (_j, s, gi) = (hero.j, hero.s, hero.girth);
        let rc = hero.rc;
        let k = (s / 0.68 * 0.92).clamp(0.9, 1.45);
        let a_l = (rc * v(0.92, -0.12, 0.62)).unit();
        let n_l = (rc * v(0.12, -1.0, 0.1)).unit();
        // the lute sits against the belly: centre from the pelvis frame, pushed out for bulky races
        let l = Lute::new(hero.pp(v(-1.8 * gi, -4.5 * gi * (0.68 / s).powf(0.3), 1.9)), a_l, n_l, k);
        (self.l, self.k) = (l, k);
        self.t_fret = 2.45 * k;
        let dn = if l.w[2] > 0.0 { -l.w } else { l.w };
        let lhand = l.neck_pt(self.t_fret, -0.55 * k, 0.0) + dn * 0.55 * k;
        let hole = l.p(0.0, 0.0, 0.9);
        self.r_c = hole + l.nl * 0.6 * k - l.a * 0.15 * k;
        hero.move_hands(Sides(self.r_c, lhand - l.nl * 0.35 * k));

        let j = hero.j;
        let pel = j.pelvis;
        self.waist = hero.pp(v(0.0, 0.0, 1.6));
        self.skirt = Some(Skirt {
            c: v(pel[0], pel[1] - 0.1 * s, 0.0),
            rx: 3.2 * s * gi,
            ry: 2.7 * s * gi,
            z_top: self.waist[2] + 0.15 * s,
            z_bot: pel[2] - 1.6 * s,
            t: cfg.pick(1.0, 1.3),
            flare: 0.45,
            open: (0.12, 0.3),
            folds: (0.12, 10.0),
            hem_amp: 0.1,
            vent: cfg.pick(0.12, 0.0),
            yaw: -8.0,
        });
        self.cape = None;
        if !hero.has("no_cloak") {
            let z_sh = j.chest[2] + 2.05 * s;
            self.cape = Some(Skirt {
                c: v(j.chest[0], j.chest[1] + 0.4 * s, 0.0),
                rx: 4.3 * s * gi,
                ry: 2.9 * s * gi,
                z_top: z_sh,
                z_bot: j.chest[2] - 1.6 * s,
                t: cfg.pick(0.95, 1.3),
                flare: 0.35,
                open: (1.25, 1.5),
                folds: (0.16, 11.0),
                hem_amp: 0.15,
                vent: 0.0,
                yaw: -12.0,
            });
        }
        hero.extents.push(l.neck_pt(l.neck_len + 3.0 * k, 0.0, 0.0));
        Ok(())
    }
}

pub fn build_lute(cfg: &Cfg, f: &mut Field, l: Lute) -> (V3, V3) {
    let k = l.k;
    let (w, nl, a) = (l.w, l.nl, l.a);
    f.add(l.body_prim(), 0.0);
    if !cfg.fdm {
        // stave seams round the bowl
        for xx in [-1.5, -0.75, 0.0, 0.75, 1.5] {
            let pts =
                linspace(-2.7, 2.7, 9).filter_map(|zz| f.surface_point(l.p(xx * 0.9, 0.2, zz), -nl, 3.0 * k)).collect::<Vec<_>>();
            for (p0, p1) in pts.windows(2).map(|q| (q[0], q[1])) {
                f.sub(Cone(p0, p1, 0.05, 0.05), 0.02);
            }
        }
    }
    let nt = cfg.fdm_min(0.7 * k, 1.0);
    f.add(
        Cuboid(l.neck_pt(l.neck_len / 2.0, -nt / 2.0 + 0.05, 0.0), v(0.5 * k, nt / 2.0, l.neck_len / 2.0 + 0.3 * k), 0.15, l.m),
        0.15,
    );
    f.add(
        Cuboid(
            l.neck_pt(l.neck_len / 2.0 - 0.6 * k, l.fb / 2.0, 0.0),
            v(0.52 * k, l.fb / 2.0 + 0.06, l.neck_len / 2.0 + 0.6 * k),
            0.06,
            l.m,
        ),
        0.04,
    );
    if !cfg.fdm {
        for t in [0.9, 1.6, 2.2, 2.7, 3.15] {
            f.sub(Cone(l.neck_pt(t * k, l.fb + 0.06, -0.55 * k), l.neck_pt(t * k, l.fb + 0.06, 0.55 * k), 0.05, 0.05), 0.02);
        }
    }
    let top = l.neck_pt(l.neck_len, 0.0, 0.0);
    let ang = 68.0_f64.to_radians();
    let pb = (a * ang.cos() - nl * ang.sin()).unit();
    let pn = pb.cross(w);
    let mp = M3([w, pn, pb]);
    let pt = cfg.fdm_min(0.62 * k, 1.0);
    f.add(Cuboid(top + pb * 1.0 * k - nl * 0.2 * k, v(0.45 * k, pt / 2.0, 1.1 * k), 0.15, mp), 0.12);
    f.add(Cone(top - a * 0.1 * k + nl * 0.1 * k, top + a * 0.05 * k + nl * 0.1 * k, 0.22 * k, 0.22 * k), 0.05);
    for j in 0..3 {
        let q = top + pb * (0.45 + 0.55 * j as f64) * k - nl * 0.2 * k;
        for sg in [-1.0, 1.0] {
            let e = q + w * sg * 0.95 * k;
            f.add(Cone(q, e, cfg.r_feature(0.17), cfg.r_feature(0.15)), 0.04);
            f.add(
                Ellipsoid(e + w * sg * 0.12 * k, v(0.3_f64.max(0.18 * k), cfg.pick(0.34, 0.5), 0.34_f64.max(0.34 * k)), mp),
                0.04,
            );
        }
    }
    let hole = l.p(0.0, 0.0, 0.9);
    f.sub(Cone(hole + nl * 0.5 * k, hole - nl * cfg.pick(0.45, 0.25) * k, 0.72 * k, 0.72 * k), 0.05);
    f.add(Ring(hole + nl * 0.02, nl.unit(), 0.98 * k, cfg.pick(0.09, 0.14)), 0.03);
    if !cfg.fdm {
        for kk in 0..10 {
            let th = 2.0 * PI * kk as f64 / 10.0;
            f.add(Sphere(hole + (w * th.cos() + a * th.sin()) * 1.16 * k, 0.08), 0.02);
        }
    }
    let br = l.p(0.0, 0.15, -1.8);
    f.add(Cuboid(br, v(0.85 * k, 0.3_f64.max(0.16 * k), 0.3_f64.max(0.18 * k)), 0.08, l.m), 0.04);
    f.add(Cuboid(l.p(0.0, 0.06, -1.9), v(0.95 * k, 0.07 * k, 0.4 * k), 0.05, l.m), 0.03);
    let rs = cfg.pick(0.2, 0.3); // strings read as ridges, half sunk into the fingerboard
    let sink = cfg.pick(0.1, 0.18);
    for x in [-0.33, -0.11, 0.11, 0.33] {
        let p0 = br + w * x * k + nl * (0.2 * k - sink);
        let p1 = l.neck_pt(-0.2 * k, l.fb + 0.12 - sink, x * 0.75 * k);
        let p2 = l.neck_pt(l.neck_len - 0.05, l.fb + 0.12 - sink, x * 0.65 * k);
        f.add(Cone(p0, p1, rs, rs), 0.02);
        f.add(Cone(p1, p2, rs, rs), 0.02);
        f.add(Cone(p2, top + pb * 0.4 * k - nl * 0.05 + w * x * 0.6 * k, rs, rs), 0.02);
    }
    (hole, br)
}

/// Left hand round the neck at t: palm behind the neck, thumb up its back, fingers over the strings.
pub fn fret_hand(cfg: &Cfg, f: &mut Field, l: Lute, t: f64, _s: f64) -> V3 {
    let k = l.k;
    let (w, nl, a) = (l.w, l.nl, l.a);
    let dn = if (-w)[2] < 0.0 { -w } else { w };
    let c = l.neck_pt(t, -0.55 * k, 0.0) + dn * 0.55 * k;
    let m = M3([a, nl, dn]);
    f.add(Ellipsoid(c - nl * 0.15 * k + dn * 0.25 * k, v(0.75, 0.42, 0.62) * k, m), 0.15);
    for i in 0..4 {
        let along = (-0.62 + 0.42 * i as f64) * k;
        let b0 = c + a * along * 0.9 + dn * 0.35 * k;
        let b1 = l.neck_pt(t + along, l.fb * 0.5, 0.0) + dn * 0.78 * k;
        let b2 = l.neck_pt(t + along + 0.05 * k, l.fb + 0.28 * k, 0.0) + dn * (0.32 - 0.04 * i as f64) * k;
        biped::tube(f, &[b0, b1, b2], &[cfg.r_feature(0.24 * k), cfg.r_feature(0.22 * k), cfg.r_feature(0.2 * k)], 0.08, false);
        f.add(Sphere(b2, cfg.r_feature(0.2 * k)), 0.04);
    }
    let th = vec![
        c - a * 0.55 * k - dn * 0.2 * k,
        l.neck_pt(t - 0.35 * k, -0.75 * k, 0.0) - dn * 0.35 * k,
        l.neck_pt(t + 0.2 * k, -0.65 * k, 0.0) - dn * 0.55 * k,
    ];
    biped::tube(f, &th, &[cfg.r_feature(0.3 * k), cfg.r_feature(0.26 * k), cfg.r_feature(0.23 * k)], 0.1, false);
    c
}

/// Soft floppy cap: a band round the brow, the crown slumped to the right, a long curling feather.
pub fn feather_cap(cfg: &Cfg, f: &mut Field, hero: &Hero, j2: &Joints, p2: Local) {
    let (hs, rh) = (j2.hs, hero.rh);
    let band_c = p2.p(v(0.0, 0.15, 0.95));
    let band_n = (rh * v(0.05, 0.12, 1.0)).unit();
    let band_pts = pose::surface_ring(f, band_c, band_n, rh * v(0.0, -1.0, 0.0), 36, 0.0, 5.0 * hs, None);
    pose::add_strap(f, &band_pts, band_c, 0.85 * hs, cfg.fdm_min(0.45, 1.0), true, 0.12, 2.5);
    let tilt = M3([v(0.25_f64.cos(), 0.0, -0.25_f64.sin()), v(0.0, 1.0, 0.0), v(0.25_f64.sin(), 0.0, 0.25_f64.cos())]);
    f.add(Ellipsoid(p2.p(v(-0.35, 0.35, 1.75)), v(2.3, 2.35, 1.2) * hs, rh * tilt), 0.25);
    f.add(Ellipsoid(p2.p(v(-1.7, 0.6, 1.55)), v(1.1, 1.3, 0.75) * hs, rh), 0.35);
    let fq = p2.p(v(1.95, 0.4, 1.15));
    let (mut fpts, mut fw) = (vec![], vec![]);
    for t in linspace(0.0, 1.0, 12) {
        let ang = (25.0 + 150.0 * t.powf(1.4)).to_radians();
        let r = 2.6 + 1.2 * t;
        fpts.push(fq + rh * (v(0.35 * t, -0.5 + r * (1.0 - ang.cos()) * 0.75, r * ang.sin() * 0.9) * hs * 0.8));
        fw.push(0.2_f64.max(0.92 * (PI * 1.0_f64.min(0.12 + t * 0.95)).sin()));
    }
    let side_h = rh * v(1.0, 0.0, 0.0);
    let ft = cfg.pick(0.74, 1.3);
    for j in 0..fpts.len() - 1 {
        let (a, b) = (fpts[j], fpts[j + 1]);
        let tg = (b - a).unit();
        let nrm = (side_h - tg * side_h.dot(tg)).unit();
        let mm = basis(tg, nrm);
        let lg = (b - a).len();
        if cfg.fdm {
            f.add(Cuboid(a.lerp(b, 0.5), v((fw[j] * hs * 0.75).max(0.62), ft / 2.0, lg / 2.0 + 0.15), 0.45 * ft, mm), 0.15);
        } else {
            f.add(Ellipsoid(a.lerp(b, 0.5), v(fw[j] * hs * 0.85, ft / 2.0, lg * 0.75 + 0.15), mm), 0.15);
        }
        if !cfg.fdm && (1 <= j && j <= fpts.len() - 3) {
            for sg in [-1.0, 1.0] {
                for k in 0..2 {
                    let m = a.lerp(b, 0.25 + 0.5 * k as f64);
                    let e = m + mm.0[0] * sg * fw[j] * hs * 0.75 - tg * 0.3;
                    for fs in [-1.0, 1.0] {
                        f.sub(Cone(m + nrm * fs * ft * 0.5, e + nrm * fs * ft * 0.45, 0.05, 0.05), 0.02);
                    }
                }
            }
        }
    }
    biped::tube(
        f,
        &{
            let mut all: Vec<V3> = vec![fq - (fpts[1] - fq) * 0.3];
            all.extend(fpts[..fpts.len() - 3].to_vec());
            all
        },
        &vec![cfg.r_feature(0.2); fpts.len() - 2],
        0.06,
        false,
    );
}

/// Lute geometry scaled by k: soundboard centre c, long axis a (toward the neck), soundboard normal nl.
#[derive(Clone, Copy, Default)]
pub struct Lute {
    k: f64,
    c: V3,
    a: V3,
    nl: V3,
    w: V3,
    m: M3,
    neck0: V3,
    neck_len: f64,
    /// Height of the fingerboard above the soundboard.
    fb: f64,
}

impl Lute {
    pub fn new(c: V3, a: V3, nl: V3, k: f64) -> Lute {
        let a = a.unit();
        let nl = (nl - a * nl.dot(a)).unit();
        let w = nl.cross(a);
        Lute { k, c, a, nl, w, m: M3([w, nl, a]), neck0: c + a * 3.0 * k, neck_len: 4.5 * k, fb: 0.22 * k }
    }
    pub fn p(&self, x: f64, y: f64, z: f64) -> V3 {
        self.c + self.m * v(x, y, z) * self.k
    }
    /// Point t along the neck, y off the soundboard, x across.
    pub fn neck_pt(&self, t: f64, y: f64, x: f64) -> V3 {
        self.neck0 + self.a * t + self.nl * y + self.w * x
    }
    pub fn body_prim(&self) -> impl Prim + 'static {
        let k = self.k;
        let low = Ellipsoid(self.p(0.0, 0.0, -0.4), v(2.55, 1.7, 2.7) * k, self.m);
        let high = Ellipsoid(self.p(0.0, 0.0, 1.5), v(1.6, 1.2, 1.75) * k, self.m);
        Inter(Union(vec![Box::new(low), Box::new(high)], 0.7 * k), Plane(self.c, self.nl), 0.05)
    }
}
