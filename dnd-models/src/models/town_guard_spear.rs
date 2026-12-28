//! Town Guard (spear) (#40), Medium, 25 mm base: a town watchman standing at attention, heels together and
//! toes turned out, the spear grounded beside his right foot and held upright in his right fist, a round
//! shield carried on his left forearm and turned a little outward.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::Style;
use crate::bases::base_dims;
use crate::bases::textured_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::V3;
use crate::geom::basis;
use crate::geom::linspace;
use crate::geom::v;
use crate::kits::bandit;
use crate::kits::biped;
use crate::kits::common;
use crate::kits::garb;
use crate::kits::garb::Dress;
use crate::kits::garb::Gown;
use crate::kits::human;
use crate::kits::place::Union;
use crate::kits::pose;
use crate::kits::pose::Joints;
use crate::kits::pose::Pose;
use crate::kits::pose::Sides;
use crate::kits::prims::Disc;
use crate::kits::prims::Inter;
use crate::kits::prims::Plate;
use crate::kits::townsfolk;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::add;
use crate::sdf::sub;
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const CROWN: f64 = 31.0;
const B_SPEAR: (f64, f64) = (-5.3, -1.0);
const AX_SPEAR: V3 = v(-0.02, -0.03, 1.0);
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    spear_tip: f64,
    crown: f64,
}

fn spear_point(h: f64, z: f64) -> V3 {
    let ax = AX_SPEAR.unit();
    let b = v(B_SPEAR.0, B_SPEAR.1, h - 0.2);
    b + ax * (z - b[2]) / ax[2]
}

fn pose(h: f64) -> (Pose, f64) {
    let s: f64 = 1.03;
    let g = h - 0.15;
    let za = g + 1.35 * s;
    let mut p = Pose {
        scale: s,
        pelvis: v(0.0, 0.3, 0.0),
        pelvis_rot: v(0.0, 0.0, 0.0),
        chest_rot: v(-2.0, 0.0, 0.0),
        head_rot: v(-5.0, 0.0, 0.0),
        ankle: Sides(v(-1.25, 0.35, za), v(1.25, 0.35, za)),
        toe: Sides(v(-0.55, -0.85, 0.0), v(0.55, -0.85, 0.0)),
        knee_pole: Sides(v(-0.15, -1.0, 0.0), v(0.15, -1.0, 0.0)),
        hand: Sides(spear_point(h, h + 18.6), v(4.6, -4.6, h + 15.6)),
        elbow_pole: Sides(v(-1.0, 0.5, -0.8), v(0.6, 1.0, -0.6)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(0.0, 0.3, h + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p, g)
}

/// Brim of a kettle hat: a sheet of thickness t round the hat axis (frame R, centre c), from radius
/// rc out to R0, falling by `drop` over its width (a sloping cone), ending in a rolled bead.
struct KettleBrim {
    c: V3,
    rr: M3,
    rc: f64,
    r0: f64,
    t: f64,
    drop: f64,
    lo: V3,
    hi: V3,
}

impl KettleBrim {
    fn new(c: V3, r: M3, rc: f64, r0: f64, t: f64, drop: f64) -> KettleBrim {
        let e = r0 + t + 0.6;
        KettleBrim {
            c,
            rr: r,
            rc,
            r0,
            t,
            drop,
            lo: c - V3::splat(e) - V3::splat(drop.abs()),
            hi: c + V3::splat(e) + V3::splat(drop.abs()),
        }
    }
}

impl Prim for KettleBrim {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let (dx, dy, dz) = (p[0] - self.c[0], p[1] - self.c[1], p[2] - self.c[2]);
        let rr = self.rr;
        let lx = rr.0[0][0] * dx + rr.0[0][1] * dy + rr.0[0][2] * dz;
        let ly = rr.0[1][0] * dx + rr.0[1][1] * dy + rr.0[1][2] * dz;
        let lz = rr.0[2][0] * dx + rr.0[2][1] * dy + rr.0[2][2] * dz;
        let r = (lx * lx + ly * ly).sqrt();
        let sl = self.drop / (self.r0 - self.rc);
        let d_sheet = (lz + (r - self.rc) * sl).abs() / (1.0 + sl * sl).sqrt() - 0.5 * self.t;
        let d_r = (r - self.r0).max(self.rc - 0.3 - r);
        let rr2 = 0.3 * self.t;
        let (q0, q1) = (d_sheet + rr2, d_r + rr2);
        let d = (q0.max(0.0).powi(2) + q1.max(0.0).powi(2)).sqrt() + q0.max(q1).min(0.0) - rr2;
        let bead = ((r - self.r0).powi(2) + (lz + self.drop).powi(2)).sqrt() - 0.75 * self.t;
        d.min(bead)
    }
}

/// Weathered face: heavy brows, a broken nose, a thick drooping moustache, stubble-free jaw.
fn face_ops(cfg: &Cfg, j: &Joints, p: &dyn Fn(V3) -> V3) -> Vec<Op> {
    let (s, rr) = (j.hs, j.rh);
    let e = |q: V3, r: V3| Ellipsoid(p(q), r * s, rr);
    let mut ops = vec![add(e(v(0.0, -2.45, -0.45), v(0.38, 0.34, 0.42)), 0.15)]; // bump on the bridge (broken nose)
    for sx in [-1.0, 1.0] {
        ops.push(add(
            Cone(p(v(sx * 0.2, -2.15, 0.38)), p(v(sx * 1.15, -1.9, 0.32)), cfg.r_feature(0.2 * s), cfg.r_feature(0.14 * s)),
            0.1,
        )); // brows
        let pts = vec![
            p(v(sx * 0.05, -2.55, -1.15)),
            p(v(sx * 0.5, -2.45, -1.32)),
            p(v(sx * 0.85, -2.25, -1.6)),
            p(v(sx * 0.98, -2.05, -2.05)),
        ];
        ops.extend(
            pts[..pts.len() - 1]
                .iter()
                .copied()
                .zip(pts[1..].iter().copied())
                .zip([0.3 * s, 0.3 * s, 0.24 * s])
                .zip([0.3 * s, 0.24 * s, cfg.r_feature(0.16 * s)])
                .map(|(((a, b), c), d)| (a, b, c, d))
                .map(|(a, b, r0, r1)| add(Cone(a, b, r0, r1), 0.08)),
        );
        ops.push(add(e(v(sx * 1.85, -0.35, -0.35), v(0.3, 0.55, 0.75)), 0.25)); // sideburns
    }
    if !cfg.fdm {
        // stubble: shallow pits stippled over the jaw and chin below the moustache
        let mut rng = Rng::new(40);
        for _ in 0..70 {
            let a = rng.uniform(-1.25, 1.25);
            let z = rng.uniform(-2.35, -1.7);
            if a.abs() < 0.45 && z > -1.95 {
                continue; // under the moustache
            }
            ops.push(sub(
                Sphere(p(v(1.62 * a.sin() * (0.75 + 0.1 * (z + 2.0)), -2.02 * a.cos() + 0.05 * a.abs(), z)), 0.055 * s),
                0.02,
            ));
        }
    }
    ops
}

/// Kettle hat over an arming cap. Returns (body ops, detail ops).
fn kettle_ops(cfg: &Cfg, j: &Joints, p: &dyn Fn(V3) -> V3) -> (Vec<Op>, Vec<Op>) {
    let (s, rr) = (j.hs, j.rh);
    let e = |q: V3, r: V3| Ellipsoid(p(q), r * s, rr);
    // arming cap
    // skull of the hat
    let mut body = vec![add(e(v(0.0, 0.3, 0.15), v(2.12, 2.38, 2.3)), 0.2), add(e(v(0.0, 0.28, 0.75), v(2.3, 2.5, 2.05)), 0.15)];
    let c = p(v(0.0, 0.25, 0.45));
    let tb = cfg.pick(0.62, 1.05);
    body.push(add(KettleBrim::new(c, rr, 2.0 * s, 3.35 * s, tb, 0.7 * s), 0.12));
    let mut det: Vec<Op> = Vec::new();
    // rib from front to back over the skull
    let rib = linspace(0.15, PI - 0.15, 12).map(|a| p(v(0.0, 0.28 + 2.45 * a.cos(), 0.75 + 2.0 * a.sin()))).collect::<Vec<_>>();
    det.extend(
        rib[..rib.len() - 1]
            .iter()
            .copied()
            .zip(rib[1..].iter().copied())
            .map(|(a, b)| add(Cone(a, b, cfg.r_feature(0.24 * s), cfg.r_feature(0.24 * s)), 0.1)),
    );
    // rivets round the join of brim and skull
    for a in common::arange(0.0, 360.0, 30.0).map(|t| t.to_radians()) {
        det.push(add(Sphere(p(v(2.22 * a.sin(), 0.25 - 2.38 * a.cos(), 0.62)), cfg.r_feature(0.19 * s)), 0.04));
    }
    // arming cap rolled edge across the forehead and round the ears
    let edge = linspace(-1.7, 1.7, 13)
        .map(|a| p(v(2.05 * a.sin(), 0.3 - 2.25 * a.cos(), -0.3 - 0.55 * (1.0 - a.cos()))))
        .collect::<Vec<_>>();
    det.extend(
        edge[..edge.len() - 1]
            .iter()
            .copied()
            .zip(edge[1..].iter().copied())
            .map(|(a, b)| add(Cone(a, b, cfg.r_feature(0.2 * s), cfg.r_feature(0.2 * s)), 0.08)),
    );
    // quilting on the cap below the brim (vertical channels at the sides and back)
    if !cfg.fdm {
        for a in common::arange(60.0, 301.0, 20.0).map(|t| t.to_radians()) {
            let p0 = p(v(2.12 * a.sin() * 1.02, 0.3 - 2.38 * a.cos() * 1.02, -0.1));
            let p1 = p(v(2.0 * a.sin() * 1.02, 0.3 - 2.2 * a.cos() * 1.02, -1.0));
            det.push(sub(Cone(p0, p1, 0.07 * s, 0.07 * s), 0.04));
        }
    }
    // chin strap from under the brim down to the jaw, buckle on the left
    for sx in [-1.0, 1.0] {
        let pts = vec![
            p(v(sx * 2.05, -0.55, -0.1)),
            p(v(sx * 1.82, -0.85, -1.4)),
            p(v(sx * 1.1, -1.25, -2.3)),
            p(v(0.0, -1.45, -2.55)),
        ];
        det.extend(
            pts[..pts.len() - 1]
                .iter()
                .copied()
                .zip(pts[1..].iter().copied())
                .map(|(a, b)| add(Cone(a, b, cfg.r_feature(0.17 * s), cfg.r_feature(0.17 * s)), 0.08)),
        );
    }
    det.push(add(Cuboid(p(v(1.88, -0.82, -1.15)), v(0.14, 0.32, 0.3) * s, 0.05, rr), 0.04));
    (body, det)
}

/// Town crest: a tower with three merlons and an arched gate, raised along nrm at e (u right, v up).
/// It reaches `seat` further into the surface behind it, so that it does not stand clear of a curved one (resin only).
#[allow(clippy::too_many_arguments)]
fn tower(cfg: &Cfg, f: &mut Field, e: V3, u: V3, vv: V3, nrm: V3, sc: f64, t: f64, seat: f64) {
    let tt = cfg.fdm_min(t, 0.45);
    let seat = cfg.pick(seat / 2.0, 0.0);
    let (b, tb) = (e - nrm * seat, tt + seat);
    let m = M3([u, vv, nrm]);
    f.add(Cuboid(b - vv * 0.1 * sc, v(0.48, 0.62, tb).zip(v(sc, sc, 1.0), |a, b| a * b), 0.05, m), 0.03);
    for x in [-0.36, 0.0, 0.36] {
        f.add(Cuboid(b + vv * 0.62 * sc + u * x * sc, v(0.12 * sc, 0.16 * sc, tb), 0.03, m), 0.03);
    }
    if !cfg.fdm {
        f.sub(Cuboid(e - vv * 0.52 * sc + nrm * tt * 0.9, v(0.15 * sc, 0.26 * sc, 0.12), 0.07, m), 0.02); // gate
        f.sub(Cuboid(e + vv * 0.18 * sc + nrm * tt * 0.9, v(0.06 * sc, 0.12 * sc, 0.12), 0.03, m), 0.02); // window
    }
}

/// Spear standing on its butt at B, along ax; the blade's faces normal to `flat`. Returns the tip.
fn spear(cfg: &Cfg, f: &mut Field, b: V3, ax: V3, flat: V3, length: f64, rs: f64) -> V3 {
    let ax = ax.unit();
    let nn = (flat - ax * flat.dot(ax)).unit();
    let wd = nn.cross(ax);
    let tt = b + ax * length; // socket top
    biped::tube(f, &linspace(0.0, length, 8).map(|t| b + ax * t).collect::<Vec<_>>(), &[rs], 0.0, false);
    f.add(Cone(b - ax * 0.05, b + ax * 1.0, rs * 0.85, rs * 1.15), 0.06); // butt ferrule
    f.add(Ring(b + ax * 1.0, ax.unit(), rs * 1.1, cfg.r_feature(0.18)), 0.04);
    let s0 = tt - ax * 3.0;
    f.add(Cone(s0, tt + ax * 0.3, rs * 1.18, rs * 0.85), 0.06); // socket
    for z in [0.0, 1.0] {
        f.add(Ring(s0 + ax * z, ax.unit(), rs * 1.2, cfg.r_feature(0.18)), 0.04);
    }
    f.add(Sphere(s0 + ax * 1.7 + nn * rs * 1.0, cfg.r_feature(0.2)), 0.03); // socket rivet
    // leaf blade: widest a third of the way up, bevelled edges, midrib on both faces
    let l: f64 = 6.4;
    let hw = cfg.pick(1.0, 1.15);
    let leaf = vec![
        (0.0, -0.35),
        (1.0, -hw * 0.85),
        (2.2, -hw),
        (3.6, -hw * 0.75),
        (5.4, -hw * 0.3),
        (l, 0.0),
        (5.4, hw * 0.3),
        (3.6, hw * 0.75),
        (2.2, hw),
        (1.0, hw * 0.85),
        (0.0, 0.35),
    ];
    let t = cfg.pick(0.86, 1.15);
    f.add(
        Plate::new(tt, ax, wd, &leaf, t)
            .beveled(cfg.pick(0.24, 0.75), 0.75, &&{
                let mut all: Vec<bool> = vec![true; leaf.len() - 1];
                all.extend(vec![false]);
                all
            })
            .rounded(0.04),
        0.05,
    );
    for sg in [-1.0, 1.0] {
        f.add(Cone(tt + nn * sg * t * 0.32, tt + ax * (l - 0.6) + nn * sg * t * 0.2, cfg.r_feature(0.24), 0.09), 0.05);
    }
    tt + ax * l
}

/// Round town shield: planks, rolled rim, nails, a domed boss on a riveted flange, and the town tower
/// raised across the face. Returns (frame, radius, thickness).
fn shield(cfg: &Cfg, f: &mut Field, c: V3, nrm: V3, up_hint: V3) -> (M3, f64, f64) {
    let (c, nrm) = (c, nrm.unit());
    let m = basis(nrm, up_hint);
    let (aa, b) = (m.0[0], m.0[1]);
    let (rs, t) = (4.6, cfg.pick(0.7, 1.1));
    f.add(Disc(c, nrm.unit(), rs, t / 2.0, 0.2), 0.0);
    let front = c + nrm * t / 2.0;
    let w = |x: f64, y: f64, z: f64| front + aa * x + b * y + nrm * z;
    let ring =
        common::arange(0.0, 361.0, 8.0).map(|q| q.to_radians()).map(|a| w(rs * a.cos(), rs * a.sin(), 0.0)).collect::<Vec<_>>();
    biped::tube(f, &ring, &[cfg.r_feature(0.36)], 0.06, false);
    if !cfg.fdm {
        for x in [-2.7, -0.9, 0.9, 2.7] {
            // plank seams
            let hl = (rs * rs - x * x).max(0.0).sqrt() - 0.4;
            f.sub(Cone(w(x, -hl, 0.02), w(x, hl, 0.02), 0.07, 0.07), 0.03);
        }
    }
    for a in common::arange(10.0, 360.0, 30.0).map(|q| q.to_radians()) {
        f.add(Sphere(w((rs - 0.6) * a.cos(), (rs - 0.6) * a.sin(), 0.0), cfg.r_feature(0.17)), 0.03);
    }
    // the field parted per pale: the dexter half raised a little (the town colours)
    let rel = cfg.pick(0.12, 0.3);
    f.add(
        Inter(
            Disc(c + nrm * (t / 2.0 + rel / 2.0 - 0.02), nrm.unit(), rs - 0.5, rel / 2.0, 0.04),
            Cuboid(w(-rs / 2.0 - 0.1, 0.0, 0.0), v(rs / 2.0, rs, 1.5), 0.02, m),
            0.0,
        ),
        0.02,
    );
    // an inner border ring round the painted field, and the town tower large across the centre
    let ring2 = common::arange(0.0, 361.0, 8.0)
        .map(|q| q.to_radians())
        .map(|a| w((rs - 1.05) * a.cos(), (rs - 1.05) * a.sin(), rel))
        .collect::<Vec<_>>();
    biped::tube(f, &ring2, &[cfg.r_feature(0.2)], 0.04, false);
    tower(cfg, f, w(0.0, 0.1, rel), aa, b, nrm, 3.0, 0.22, 0.0);
    (m, rs, t)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 40;
    let mut st = State::default();
    let dd = DIAM;
    let (_r_b, hh, r_top) = base_dims(dd);
    let h = cfg.vox(0.11);
    let (p, g) = pose(hh);
    let j = p.solve();
    let s = j.s;
    let (hs, rc, rp) = (j.hs, j.rc, j.rp);
    let pel = j.pelvis;
    let pcpc = |q: V3| j.chest + rc * (q * s);
    let pp = |q: V3| pel + rp * (q * s);
    let (mut ops, mut det) = (vec![], vec![]);
    ops.extend(pose::torso(&j, 0.0, 1.05));
    if !cfg.fdm {
        // FDM: the neck cords and Adam's apple measure thin under the standing collar
        ops.extend(bandit::torso_extra_ops(&j));
    }
    // gambeson bulk over the chest and belly
    ops.push(add(Ellipsoid(pcpc(v(0.0, 0.1, -0.3)), v(3.45, 2.5, 3.1) * s, rc), 1.0));
    ops.push(add(Ellipsoid(pp(v(0.0, 0.0, 2.1)), v(3.1, 2.35, 2.2) * s, rp), 1.0));
    for sx in [-1.0, 1.0] {
        ops.extend(bandit::arm_ops(&j, sx, 1.2, false));
        ops.extend(bandit::leg_ops(&j, sx, 1.0));
        let (b, d) = pose::boot_ops(&j, sx, false, 0.3, g);
        ops.extend(b);
        det.extend(d);
    }
    // FDM: the simpler head; the naturalistic lids and ear folds fall below 1 mm
    let (hb, hd) = if cfg.fdm {
        pose::head(cfg, &j, true, true, 1.0, false)
    } else {
        bandit::head_ops(cfg, &j, false, false, 1.0, 0.6, true)
    };
    let pp2 = |q: V3| j.head + j.rh * (q * hs);
    let face = face_ops(cfg, &j, &pp2);
    let (helm, helm_det) = kettle_ops(cfg, &j, &pp2);
    let z_belt = pel[2] + 1.55 * s;
    let skirt = Gown::new(
        Dress {
            c: v(pel[0], pel[1] + 0.05, 0.0),
            rx: 3.15 * s,
            ry: 2.5 * s,
            z_top: z_belt + 0.4,
            z_bot: j.knee[1.0][2] + 1.4,
            flare: 0.2,
            folds: (0.1, 16.0),
            hem_amp: 0.08,
            bead: cfg.pick(0.34, 0.55),
            back_bulge: 0.0,
        },
        0.0,
        seed,
        0.0,
        (0.0, 0.0),
    );
    // hands: right fist round the spear, left fist inside the shield
    let rh = j.hand[-1.0];
    let ax_s = AX_SPEAR.unit();
    let bb = spear_point(hh, hh - 0.2);
    let rs = cfg.r_haft(0.5);
    let fb_r: Vec<Op>;
    let fd_r: Vec<Op>;
    if cfg.fdm {
        (fb_r, fd_r) = pose::fist(cfg, rh, ax_s, v(-1.0, -0.25, 0.0), s * 0.98);
    } else {
        (fb_r, fd_r) = (human::grip_ops(cfg, rh, ax_s, v(-1.0, -0.25, 0.0), rs, s * 0.98, 1.0, 245.0, true), vec![]);
    }
    let lh = j.hand[1.0];
    let sh_n = v(0.55, -1.0, 0.05).unit(); // shield face normal
    let (fb_l, fd_l) = pose::fist(cfg, lh, v(0.0, 0.0, 1.0), -sh_n + v(0.3, 0.0, 0.0), s * 0.98);
    let t_est = spear_point(hh, hh + 31.0);
    let props = base_props(cfg, hh);
    let (los, his) = townsfolk::bounds(&[&ops, &det, &hb, &hd, &face, &helm, &fb_r, &fb_l, &props], &[&skirt]);
    let (mut lo, mut hi) = ((los) - V3::splat(1.2), (his) + V3::splat(1.2));
    lo[0] = lo[0].min(-r_top);
    lo[1] = lo[1].min(-r_top);
    hi[0] = hi[0].max(r_top);
    hi[1] = hi[1].max(r_top);
    lo[2] = lo[2].max(hh - 1.0);
    hi[2] = hi[2].max(t_est[2] + 8.0);
    let mut f = Field::new(lo, hi, h);
    townsfolk::apply_padded(&mut f, &ops, 2.5);
    f.apply_each(&det);
    f.add(&skirt, 0.3);
    let up_c = rc * v(0.0, 0.0, 1.0);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    for sx in [-1.0, 1.0] {
        pose::sleeve_folds(&mut f, j.knee[sx], j.ankle[sx], 1.0 * s, 2, s, j.hip[sx] - j.knee[sx]);
    }
    garb::cloth_noise(&mut f, seed, 0.03, 1.4, &[(j.head, 3.2 * hs)]);
    // gambeson quilting: vertical channels on the skirt, rings of channels down the sleeves
    if !cfg.fdm {
        for a in common::arange(-180.0, 180.0, 15.0).map(|t| t.to_radians()) {
            let d = v(a.sin(), -a.cos(), 0.0);
            let q0 = f.surface_point(v(pel[0], pel[1], z_belt - 0.6), d, 8.0).ok_or("no surface here")?;
            let q1 = f.surface_point(v(pel[0], pel[1], skirt.z_bot + 0.9), d, 9.0).ok_or("no surface here")?;
            f.sub(Cone(q0 + d * 0.05, q1 + d * 0.05, 0.08, 0.08), 0.05);
        }
        for sx in [-1.0, 1.0] {
            let (sh, el, wr) = (j.sh[sx], j.elbow[sx], j.wrist[sx]);
            for (a0, a1, r0, r1) in [(sh, el, 1.13, 0.88), (el, wr, 0.86, 0.74)] {
                // no channels at the elbow: they would run under the bulge of the joint
                let t0 = if a0 == el { 1.5 } else { 0.9 };
                let ax = (a1 - a0).unit();
                let l = (a1 - a0).len();
                for t in common::arange(t0, if a1 == el { l - 0.9 } else { l - 0.3 }, 0.75) {
                    let rr = (r0 + (r1 - r0) * t / l) * s * 1.2 + 0.02;
                    f.sub(Ring(a0 + ax * t, ax.unit(), rr, 0.075), 0.04);
                }
            }
        }
    }
    // tabard: front and back panels over the chest and down to above the knee
    let tab_t = cfg.pick(0.32, 0.55);
    let tw = 2.35 * s;
    let chest_shell = Union(
        vec![
            Box::new(Ellipsoid(pcpc(v(0.0, 0.1, -0.3)), v(3.45, 2.5, 3.1) * s + V3::splat(tab_t), rc)),
            Box::new(Ellipsoid(pcpc(v(0.0, 0.3, 1.9)), v(4.0, 1.95, 1.45) * s + V3::splat(tab_t), rc)),
            Box::new(Ellipsoid(pp(v(0.0, 0.0, 2.1)), v(3.1, 2.35, 2.2) * s + V3::splat(tab_t), rp)),
        ],
        0.9,
    );
    let neck_c = j.neck;
    let band = Cuboid(pcpc(v(0.0, 0.2, -1.0)), v(tw, 6.0 * s, 5.6 * s), 0.3, rc);
    let tab_up = Inter(chest_shell, band, 0.15);
    f.add(tab_up, 0.12);
    f.sub(Cone(neck_c - up_c * 2.0, neck_c + up_c * 2.5, 1.35 * s, 1.35 * s), 0.2); // neck opening
    f.add(Cone(neck_c - up_c * 0.9, neck_c + up_c * 0.25, cfg.pick(1.38, 1.28) * s, cfg.pick(1.22, 1.18) * s), 0.15); // gambeson standing collar
    if !cfg.fdm {
        for a in common::arange(0.0, 360.0, 30.0).map(|w| w.to_radians()) {
            let d = rc * v(a.sin(), -a.cos(), 0.0);
            f.sub(Cone(neck_c - up_c * 0.75 + d * 1.3 * s, neck_c + up_c * 0.15 + d * 1.2 * s, 0.07, 0.07), 0.03);
        }
    }
    for sy in [-1.0, 1.0] {
        // lower panels, front and back
        let panel = Func(
            {
                let skirt = skirt.clone();
                move |q: V3| {
                    (skirt.at(q) - tab_t).max(
                        ((q[0] - pel[0]).abs() - 2.05 * s)
                            .max(sy * (pel[1] - q[1]) - 0.2)
                            .max((q[2] - z_belt - 0.6).max(skirt.z_bot + 1.2 - q[2])),
                    )
                }
            },
            skirt.bbox().0,
            skirt.bbox().1,
        );
        f.add(panel, 0.08);
    }
    let q = f.surface_point(pcpc(v(0.0, 0.0, -0.5)), fwd_c, 8.0).ok_or("no surface here")?;
    // piped border round the front of the tabard (both edges and the hem) and the crest on the chest
    for sx in [-1.0, 1.0] {
        let mut pts: Vec<V3> = Vec::new();
        for z in linspace(j.chest[2] + 2.4 * s, skirt.z_bot + 1.3, 16) {
            let mut o = v(pel[0] + sx * (tw - 0.35), pel[1] - 0.2, z);
            if z > z_belt {
                o = v(j.chest[0] + sx * (tw - 0.35), j.chest[1], z);
            }
            let qq = f.surface_point(o, v(0.0, -1.0, 0.0), 6.0).ok_or("no surface here")?;
            pts.push(qq - v(0.0, -1.0, 0.0) * 0.02);
        }
        for (aa, bb2) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
            if (bb2 - aa).len() < 2.6 {
                f.add(Cone(aa, bb2, cfg.r_feature(0.17), cfg.r_feature(0.17)), 0.05);
            }
        }
    }
    let mut hem: Vec<V3> = Vec::new();
    for x in linspace(-1.95 * s, 1.95 * s, 9) {
        let qq = f.surface_point(v(pel[0] + x, pel[1], skirt.z_bot + 1.55), v(0.0, -1.0, 0.0), 6.0).ok_or("no surface here")?;
        hem.push(qq);
    }
    for (aa, bb2) in hem[..hem.len() - 1].iter().copied().zip(hem[1..].iter().copied()) {
        f.add(Cone(aa, bb2, cfg.r_feature(0.17), cfg.r_feature(0.17)), 0.05);
    }
    let mut nq = human::grad(&f, q);
    let mut uu = up_c.cross(nq).unit();
    let vv = nq.cross(uu);
    // heater-shield escutcheon with the tower on it
    let esc = Func(
        {
            let cfg = *cfg;
            move |w: V3| heater(w, q + nq * 0.05, uu, vv, nq, 1.5, 1.9, cfg.pick(0.18, 0.45))
        },
        q - V3::splat(2.5),
        q + V3::splat(2.5),
    );
    f.add(esc, 0.05);
    tower(cfg, &mut f, q + vv * 0.35 + nq * cfg.pick(0.2, 0.42), uu, vv, nq, 1.2, 0.14, 0.7);
    // belt over the tabard, buckle, pouch on the right hip
    let wc = v(pel[0], pel[1], z_belt);
    let belt = pose::surface_ring(&f, wc, v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0), 44, 0.1, 12.0, None);
    pose::add_strap(&mut f, &belt, wc, cfg.fdm_min(0.75 * s, 1.3), cfg.fdm_min(0.36 * s, 1.0), true, 0.1, 2.5);
    if !belt.is_empty() {
        let front = belt.iter().copied().min_by(|&a, &b| a[1].total_cmp(&b[1])).expect("a point");
        nq = human::grad(&f, front);
        uu = v(0.0, 0.0, 1.0).cross(nq).unit();
        let mb = M3([uu, nq.cross(uu), nq]);
        f.add(Cuboid(front + nq * 0.22, v(0.55, 0.5, cfg.fdm_min(0.18, 0.5)), 0.1, mb), 0.05);
        f.sub(Cuboid(front + nq * 0.42, v(0.3, 0.27, 0.2), 0.05, mb), 0.03);
        let side = belt
            .iter()
            .copied()
            .max_by(|&a, &b| a.dot(v(-1.0, 0.2, 0.0).unit()).total_cmp(&b.dot(v(-1.0, 0.2, 0.0).unit())))
            .expect("a point");
        nq = human::grad(&f, side);
        let pc = side + nq * 0.6 - v(0.0, 0.0, 1.0);
        let m = basis(nq, v(0.0, 0.0, 1.0));
        f.add(Cuboid(pc, v(0.95, 0.6, 0.85), 0.35, M3([m.0[0], m.0[2], m.0[1]])), 0.15); // pouch
        f.add(
            Cuboid(pc + nq * 0.55 + v(0.0, 0.0, 0.45), v(0.98, cfg.fdm_min(0.15, 0.5), 0.5), 0.12, M3([m.0[0], m.0[2], m.0[1]])),
            0.05,
        ); // flap
        f.add(Sphere(pc + nq * 0.72 + v(0.0, 0.0, 0.05), cfg.r_feature(0.18)), 0.03);
    }
    // head, face, kettle hat
    townsfolk::apply_padded(&mut f, &hb, 0.5);
    townsfolk::apply_padded(&mut f, &hd, 0.5);
    f.apply_each(&face);
    f.apply_each(&helm);
    f.apply_each(&helm_det);
    // spear, fists, shield
    st.spear_tip = spear(cfg, &mut f, bb, ax_s, v(1.0, -0.3, 0.0), (t_est - bb).dot(ax_s), rs)[2] - hh;
    f.apply_each(&fb_r);
    f.apply_each(&fd_r);
    f.apply_each(&fb_l);
    f.apply_each(&fd_l);
    let el = j.elbow[1.0];
    let fa = (lh - el).unit();
    let sc = lh + sh_n * 1.25 - fa * 1.0;
    let (_m, _rsrs, t) = shield(cfg, &mut f, sc, sh_n, v(0.0, 0.0, 1.0));
    // arm straps (enarmes) behind the shield round the forearm
    for tt in [0.25, 0.7] {
        let cpt = el.lerp(lh, tt);
        f.add(Ring(cpt, fa.unit(), 0.95 * s, cfg.r_feature(0.22)), 0.05);
        let back = sc - sh_n * t / 2.0;
        biped::tube(
            &mut f,
            &[cpt + sh_n * 0.8, back + (cpt - back) - sh_n * (cpt - back).dot(sh_n) + sh_n * 0.05],
            &[cfg.r_feature(0.25)],
            0.06,
            false,
        );
    }
    guard_extras(cfg, &mut f, &j, &skirt, z_belt)?;
    f.apply_each(&props);
    f.map(|w, dist| dist.max(hh - 0.6 - w[2]));
    let m_body = f.to_solid()?;
    st.crown = j.crown[2] - hh;
    let base = textured_base(dd, Style::Cobblestone, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", st.crown), ("spear_tip", st.spear_tip)])
}

/// Back crest and centre seam on the tabard, a sheathed knife on the belt, hose wrinkles at the ankles.
fn guard_extras(cfg: &Cfg, f: &mut Field, j: &Joints, skirt: &garb::Gown, z_belt: f64) -> Result<()> {
    let (s, rc) = (j.s, j.rc);
    let pel = j.pelvis;
    let up = v(0.0, 0.0, 1.0);
    let bkd = v(0.0, 1.0, 0.0);
    // crest on the back panel, below the shoulder blades
    let mut q = f.surface_point(j.chest + rc * (v(0.0, 0.5, -0.9) * s), bkd, 8.0).ok_or("no surface here")?;
    let mut nq = human::grad(f, q);
    let uu = nq.cross(up).unit();
    let mut vv = nq.cross(uu);
    if vv[2] < 0.0 {
        vv = -vv;
    }
    let esc = Func(
        {
            let cfg = *cfg;
            move |p: V3| heater(p, q + nq * 0.05, uu, vv, nq, 1.5, 1.9, cfg.pick(0.18, 0.45))
        },
        q - V3::splat(2.5),
        q + V3::splat(2.5),
    );
    f.add(esc, 0.05);
    tower(cfg, f, q + vv * 0.35 + nq * cfg.pick(0.2, 0.42), uu, vv, nq, 1.2, 0.14, 0.7);
    if !cfg.fdm {
        // centre seam down the lower back panel
        let mut seam: Vec<V3> = Vec::new();
        for z in linspace(z_belt - 0.9, skirt.z_bot + 1.6, 8) {
            let qq = f.surface_point(v(pel[0], pel[1], z), bkd, 8.0).ok_or("no surface here")?;
            seam.push(qq);
        }
        for (a, b) in seam[..seam.len() - 1].iter().copied().zip(seam[1..].iter().copied()) {
            f.sub(Cone(a, b, 0.12, 0.12), 0.06);
        }
    }
    // sheathed knife on his left hip, hilt forward, behind the shield
    if !cfg.fdm {
        let d = v(1.0, 0.35, 0.0).unit();
        q = f.surface_point(v(pel[0], pel[1], z_belt), d, 8.0).ok_or("no surface here")?;
        nq = human::grad(f, q);
        let ax = v(0.15, -0.35, -1.0).unit();
        let top = q + nq * 0.45;
        f.add(Cone(top, top + ax * 3.4, 0.48, 0.36), 0.06); // scabbard
        f.add(Sphere(top + ax * 3.45, 0.38), 0.04); // chape
        f.add(Cone(top - ax * 0.15 + nq * 0.02, top - ax * 1.45, 0.3, 0.32), 0.04); // grip
        f.add(Sphere(top - ax * 1.6, 0.32), 0.04); // pommel
        f.add(Ellipsoid(top - ax * 0.05, v(0.62, 0.3, 0.2), basis(ax, nq)), 0.04); // guard
    }
    // hose wrinkles bunched over the ankles above the boot tops
    for sx in [-1.0, 1.0] {
        let (kn, an) = (j.knee[sx], j.ankle[sx]);
        let ax = (kn - an).unit();
        for t in (if !cfg.fdm { vec![0.17, 0.25] } else { vec![] }).into_iter() {
            let c0 = an + (kn - an) * t;
            let ring = pose::surface_ring(f, c0, ax, v(0.0, -1.0, 0.0), 18, 0.0, 3.0, None);
            for (a, b) in ring.iter().copied().zip(ring.iter().copied().cycle().skip(1)) {
                if (b - a).len() < 1.0 {
                    f.add(Cone(a, b, 0.13, 0.13), 0.06);
                }
            }
        }
    }
    Ok(())
}

/// A wooden tankard lying on its side and a loose, sunken cobble.
fn base_props(cfg: &Cfg, h: f64) -> Vec<Op> {
    let mut ops: Vec<Op> = Vec::new();
    let c = v(5.6, -5.4, h + cfg.pick(0.85, 0.7));
    let ax = v(0.85, -0.5, 0.0).unit();
    ops.push(add(Cone(c - ax * 1.2, c + ax * 1.2, 1.1, 1.05), 0.45)); // staved body
    ops.push(sub(Cuboid(c + ax * 2.6, v(1.4, 1.4, 1.0), 0.05, basis(ax, v(0.0, 0.0, 1.0))), 0.05)); // flat rim
    ops.push(sub(Cone(c + ax * cfg.pick(0.9, 1.45), c + ax * 2.6, 0.36, 0.36), 0.08)); // mouth, open at the rim (0.6 mm wall)
    for t in [-0.75, 0.75] {
        ops.push(add(Ring(c + ax * t, ax.unit(), 1.05 + 0.04 * -t, cfg.r_feature(0.18)), 0.04)); // hoops
    }
    if !cfg.fdm {
        for a in common::arange(0.0, 360.0, 36.0).map(|w| w.to_radians()) {
            // staves
            let (u, vv) = (basis(ax, v(0.0, 0.0, 1.0)).0[0], basis(ax, v(0.0, 0.0, 1.0)).0[1]);
            let d = u * a.cos() + vv * a.sin();
            ops.push(sub(Cone(c - ax * 0.55 + d * 1.05, c + ax * 0.55 + d * 0.95, 0.05, 0.05), 0.02));
        }
    }
    let hn = ax.cross(v(0.0, 0.0, 1.0)).unit();
    ops.push(add(Ring(c + v(0.0, 0.0, 1.3), hn.unit(), 0.62, cfg.pick(0.34, 0.55)), 0.06)); // handle, upward
    let cc = v(-6.6, -4.8, h - 0.1);
    ops.push(add(Ellipsoid(cc, v(1.35, 1.0, 0.45), basis(v(0.0, 0.0, 1.0), v(0.6, -0.8, 0.0))), 0.2)); // loose cobble
    ops
}

/// Heater-shield outline (flat top, curved sides to a point) raised t along n from c.
fn heater(p: V3, c: V3, u: V3, vv: V3, n: V3, w: f64, hgt: f64, t: f64) -> f64 {
    let (dx, dy, dz) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
    let pu = dx * u[0] + dy * u[1] + dz * u[2];
    let pv = dx * vv[0] + dy * vv[1] + dz * vv[2];
    let pw = dx * n[0] + dy * n[1] + dz * n[2];
    let top = hgt * 0.45;
    // width shrinks toward the point below
    let frac = ((top - pv) / hgt).clamp(0.0, 1.0);
    let half = w * 0.5 * (1.0 - frac.powf(2.2)).clamp(0.0, 1.0).sqrt();
    let d2 = (pu.abs() - half).max(pv - top).max(top - hgt - pv);
    let dw = pw.abs() - t / 2.0;
    d2.max(dw)
}
