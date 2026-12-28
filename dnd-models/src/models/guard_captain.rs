//! Guard Captain (#42), Medium, 25 mm base: a veteran captain of the watch standing square, chest out and
//! chin up, his right hand resting on the pommel of a longsword whose point is planted on the flagstones in
//! front of him, his left fist on his belt.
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
use crate::kits::arms;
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
use crate::kits::prims::Plane;
use crate::kits::prims::Plate;
use crate::kits::prims::Skirt;
use crate::kits::townsfolk;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::add;
use crate::sdf::sub;
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const CROWN: f64 = 31.0;
const SWORD_TIP: (f64, f64) = (-1.7, -5.7);
const SWORD_AX: V3 = v(-0.06, 0.12, 1.0);
const BLADE: f64 = 12.6;
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    pommel: f64,
    crown: f64,
}

fn sword_frame(h: f64) -> (V3, V3, V3) {
    let ax = SWORD_AX.unit();
    let tip = v(SWORD_TIP.0, SWORD_TIP.1, h + 0.05);
    (tip, ax, tip + ax * (BLADE + 0.9 + 1.9)) // grip just under the pommel
}

fn pose(h: f64) -> (Pose, f64) {
    let s: f64 = 1.04;
    let g = h - 0.15;
    let za = g + 1.35 * s;
    let (_t, _a, grip) = sword_frame(h);
    let mut p = Pose {
        scale: s,
        pelvis: v(0.0, 0.7, 0.0),
        pelvis_rot: v(-3.0, 0.0, 3.0),
        chest_rot: v(-7.0, 0.0, -3.0),
        head_rot: v(-8.0, 0.0, -6.0),
        ankle: Sides(v(-2.4, 0.4, za), v(2.5, 0.8, za)),
        toe: Sides(v(-0.4, -1.0, 0.0), v(0.45, -1.0, 0.0)),
        knee_pole: Sides(v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        hand: Sides(grip, v(4.6, 0.3, h + 15.2)),
        elbow_pole: Sides(v(-1.0, 0.6, -0.5), v(1.0, 0.7, 0.0)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(0.0, 0.7, h + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p, g)
}

/// Weathered face, heavy brow, broken nose, scar, cropped beard and moustache. Returns ops.
fn face_ops(cfg: &Cfg, j: &Joints, p: &dyn Fn(V3) -> V3, _seed: u64) -> Vec<Op> {
    let (s, rr) = (j.hs, j.rh);
    let e = |q: V3, r: V3| Ellipsoid(p(q), r * s, rr);
    // heavy brow
    // the break
    // square jaw
    // cropped beard: a mass over the jaw and chin
    let mut ops = vec![
        add(e(v(0.0, -1.98, 0.48), v(1.35, 0.38, 0.3)), 0.3),
        add(Sphere(p(v(-0.05, -2.45, -0.3)), 0.2 * s), 0.1),
        add(e(v(0.0, -1.25, -1.65), v(1.62, 1.2, 1.0)), 0.4),
        add(e(v(0.0, -1.55, -2.0), v(1.55, 0.95, 0.85)), 0.35),
        add(e(v(0.0, -0.9, -2.2), v(1.75, 1.2, 0.8)), 0.4),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(e(v(sx * 1.3, -1.05, -1.25), v(0.5, 0.75, 0.85)), 0.3)); // beard over the cheeks
        ops.push(sub(Cone(p(v(sx * 0.55, -2.25, -0.85)), p(v(sx * 1.05, -2.0, -1.45)), 0.06 * s, 0.06 * s), 0.04)); // nasolabial lines
        ops.push(add(
            Cone(p(v(sx * 0.08, -2.62, -1.15)), p(v(sx * 0.7, -2.42, -1.42)), cfg.r_feature(0.2 * s), cfg.r_feature(0.16 * s)),
            0.08,
        )); // moustache
        ops.push(add(
            Cone(p(v(sx * 0.7, -2.42, -1.42)), p(v(sx * 0.85, -2.3, -1.85)), cfg.r_feature(0.16 * s), cfg.r_feature(0.16 * s)),
            0.08,
        ));
    }
    let mut pts = linspace(-0.45, 0.45, 5).map(|x| p(v(x, -2.32 + 0.1 * x * x, -1.62))).collect::<Vec<_>>();
    ops.extend(
        pts[..pts.len() - 1]
            .iter()
            .copied()
            .zip(pts[1..].iter().copied())
            .map(|(a, b)| sub(Cone(a, b, 0.07 * s, 0.07 * s), 0.04)),
    ); // mouth line in the beard
    for z in [0.95, 1.2] {
        pts = linspace(-0.8, 0.8, 6).map(|x| p(v(x, -2.0 + 0.18 * x * x, z))).collect::<Vec<_>>();
        ops.extend(
            pts[..pts.len() - 1]
                .iter()
                .copied()
                .zip(pts[1..].iter().copied())
                .map(|(a, b)| sub(Cone(a, b, 0.05 * s, 0.05 * s), 0.03)),
        );
    }
    // scar: from the brow across the left eye to the cheek, a groove with a raised edge
    let sc = vec![p(v(0.25, -2.12, 0.85)), p(v(0.55, -2.2, 0.35)), p(v(0.75, -2.15, -0.45)), p(v(1.0, -1.95, -0.95))];
    ops.extend(
        sc[..sc.len() - 1]
            .iter()
            .copied()
            .zip(sc[1..].iter().copied())
            .map(|(a, b)| add(Cone(a, b, cfg.r_feature(0.13 * s), cfg.r_feature(0.13 * s)), 0.05)),
    );
    ops.extend(
        sc[..sc.len() - 1]
            .iter()
            .copied()
            .zip(sc[1..].iter().copied())
            .map(|(a, b)| sub(Cone(a + rr * v(0.0, -0.12, 0.0) * s, b + rr * v(0.0, -0.12, 0.0) * s, 0.07 * s, 0.07 * s), 0.03)),
    );
    ops
}

/// Open-faced helm with cheek plates, neck guard and an arched comb crest. Returns ops.
fn helm_ops(cfg: &Cfg, j: &Joints, p: &dyn Fn(V3) -> V3) -> Vec<Op> {
    let (s, rr) = (j.hs, j.rh);
    let e = |q: V3, r: V3| Ellipsoid(p(q), r * s, rr);
    let skull = Union(
        vec![Box::new(e(v(0.0, 0.25, 0.45), v(2.35, 2.6, 2.45))), Box::new(e(v(0.0, 1.6, -0.85), v(2.4, 1.6, 1.25)))],
        0.6 * s,
    ); // neck guard
    let keep = Plane(p(v(0.0, 0.0, 0.62)), (rr * -v(0.0, 0.42, 1.0).unit()).unit()); // brow edge high at the front
    let cap = Inter(skull, keep, cfg.pick(0.06, 0.25) * s);
    let mut ops = vec![add(cap, 0.08)];
    let up = rr * v(0.0, 0.0, 1.0);
    // brow band and rivets
    let band = linspace(-1.7, 1.7, 15)
        .map(|a| p(v(a.sin() * 2.38, -a.cos() * 2.62 + 0.25, 0.62 + 0.42 * (a.cos() * 2.62 - 0.25) * 1.0)))
        .collect::<Vec<_>>();
    ops.extend(
        band[..band.len() - 1]
            .iter()
            .copied()
            .zip(band[1..].iter().copied())
            .map(|(a, b)| add(Cone(a, b, cfg.r_feature(0.3 * s), cfg.r_feature(0.3 * s)), 0.08)),
    );
    for i in [1, 4, 7, 10, 13] {
        ops.push(add(Sphere(band[i] + (band[i] - p(v(0.0, 0.25, 0.62))) * 0.08, cfg.r_feature(0.24 * s)), 0.04));
    }
    // cheek plates hinged at the band in front of the ears, ending at the jaw
    for sx in [-1.0, 1.0] {
        let _u = rr * v(0.0, -1.0, -0.35);
        let _vv = rr * v(0.0, 0.35, -1.0);
        let c = p(v(sx * 1.82, -0.75, 0.05));
        let nrm_side = rr * v(sx * 1.0, -0.45, 0.0).unit();
        let uu = nrm_side.cross(rr * v(0.0, 0.0, 1.0)).unit();
        let vv2 = nrm_side.cross(uu);
        let poly = vec![(-0.75, 0.4), (0.8, 0.4), (0.95, -0.9), (0.45, -2.1), (-0.3, -2.2), (-0.8, -1.0)];
        let poly = poly.iter().copied().map(|(a, b)| (a * s, b * s)).collect::<Vec<_>>();
        ops.push(add(Plate::new(c, uu, vv2, &poly, cfg.pick(0.62, 1.1)).rounded(0.18), 0.12));
        ops.push(add(Sphere(c + vv2 * 0.0 + nrm_side * 0.3, cfg.r_feature(0.26 * s)), 0.04)); // hinge rivet
    }
    // comb crest: an arched plate along the midline with a roped top edge
    let side = rr * v(1.0, 0.0, 0.0);
    let fwd = rr * v(0.0, -1.0, 0.0);
    let c0 = p(v(0.0, 0.2, 1.6));
    let mut pts: Vec<V3> = Vec::new();
    for a in linspace(-1.25, 1.35, 15) {
        pts.push(c0 + (fwd * -a.sin() * 2.75 + up * a.cos() * 2.0) * s * 1.0 + up * 0.75 * s * (a * 0.9).cos());
    }
    let lower = linspace(-1.25, 1.35, 15).map(|a| c0 + (fwd * -a.sin() * 2.3 + up * a.cos() * 1.15) * s).collect::<Vec<_>>();
    let poly = {
        let mut all: Vec<(f64, f64)> = pts.iter().copied().map(|q| ((q - c0).dot(-fwd), (q - c0).dot(up))).collect::<Vec<_>>();
        all.extend(lower.iter().rev().copied().map(|q| ((q - c0).dot(-fwd), (q - c0).dot(up))).collect::<Vec<_>>());
        all
    };
    ops.push(add(Plate::new(c0, -fwd, up, &poly, cfg.pick(0.62, 1.1)).rounded(0.2), 0.15));
    ops.extend(
        pts[..pts.len() - 1]
            .iter()
            .copied()
            .zip(pts[1..].iter().copied())
            .map(|(a, b)| add(Cone(a, b, cfg.r_feature(0.42 * s), cfg.r_feature(0.42 * s)), 0.1)),
    );
    if !cfg.fdm {
        // roping: slanted grooves along the top roll
        for (aa, bb) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
            for t in [0.25, 0.75] {
                let q = aa.lerp(bb, t);
                let d = (bb - aa).unit();
                ops.push(sub(Cone(q - side * 0.6 + d * 0.25, q + side * 0.6 - d * 0.25, 0.06, 0.06), 0.03));
            }
        }
    }
    ops
}

/// Engraved line through surface points (sunk slightly).
fn groove_path(f: &mut Field, pts: &[V3], r: f64, k: f64) {
    let q = pts.iter().copied().map(|p| p - human::grad(f, p) * 0.03).collect::<Vec<_>>();
    for (a, b) in q[..q.len() - 1].iter().copied().zip(q[1..].iter().copied()) {
        if (b - a).len() < 1.5 {
            f.sub(Cone(a, b, r, r), k);
        }
    }
}

fn project(f: &Field, o: V3, d: V3, t_max: f64) -> Option<V3> {
    let q = f.surface_point(o, d, t_max);
    q
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 42;
    let mut st = State::default();
    let dd = DIAM;
    let (_r_b, hh, r_top) = base_dims(dd);
    let h = cfg.vox(0.125);
    let (p, g) = pose(hh);
    let jj = p.solve();
    let s = jj.s;
    let (hs, rhrh, rc, rp) = (jj.hs, jj.rh, jj.rc, jj.rp);
    let pel = jj.pelvis;
    let pcpc = |q: V3| jj.chest + rc * (q * s);
    let pp = |q: V3| pel + rp * (q * s);
    let (mut ops, mut det) = (vec![], vec![]);
    ops.extend(pose::torso(&jj, 0.0, 1.08));
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jj, sx, 1.12, false));
        ops.extend(pose::leg(&jj, sx, 1.0));
        let (b, d) = pose::boot_ops(&jj, sx, true, 0.45, g);
        ops.extend(b);
        det.extend(d);
    }
    let (hb, hd) = bandit::head_ops(cfg, &jj, false, true, 1.05, 1.0, false);
    let pp2 = |q: V3| jj.on_head(q);
    let face = face_ops(cfg, &jj, &pp2, seed);
    let helm = helm_ops(cfg, &jj, &pp2);
    let zt = pel[2] + 1.0 * s;
    let skirt = Gown::new(
        Dress {
            c: v(pel[0], pel[1] + 0.05, 0.0),
            rx: 3.15 * s,
            ry: 2.5 * s,
            z_top: zt,
            z_bot: jj.knee[1.0][2] + 0.6,
            flare: 0.24,
            folds: (0.2, 12.0),
            hem_amp: 0.15,
            bead: cfg.pick(0.3, 0.55),
            back_bulge: 0.0,
        },
        0.0,
        seed,
        0.0,
        (0.0, 0.0),
    );
    let z_sh = jj.chest[2] + 2.6 * s;
    let cloak = Skirt {
        c: v(pel[0], pel[1] + 0.9, 0.0),
        rx: 4.1 * s,
        ry: 2.9 * s,
        z_top: z_sh,
        z_bot: g + 1.6,
        t: cfg.pick(0.95, 1.5),
        flare: 0.17,
        open: (1.2, 1.35),
        folds: (cfg.pick(0.32, 0.3), 13.0),
        hem_amp: 0.3,
        vent: 0.0,
        yaw: 0.0,
    };
    // hands: right on the sword grip under the pommel, left fist on the belt
    let (tip, sax, _grip) = sword_frame(hh);
    let rh = jj.hand[-1.0];
    let (fb_r, fd_r) = pose::fist(cfg, rh, sax, v(-0.7, -0.7, 0.1), s);
    let lh = jj.hand[1.0];
    let (fb_l, fd_l) = pose::fist(cfg, lh, v(0.0, 0.0, 1.0), v(0.7, 0.7, 0.0), s);
    let props = base_props(cfg, hh, seed);
    let (los, his) = townsfolk::bounds(&[&ops, &det, &hb, &hd, &face, &helm, &fb_r, &fb_l, &props], &[&skirt, &cloak]);
    let (mut lo, mut hi) = ((los) - V3::splat(1.2), (his) + V3::splat(1.2));
    lo[0] = lo[0].min(-r_top);
    lo[1] = lo[1].min(-r_top);
    hi[0] = hi[0].max(r_top);
    hi[1] = hi[1].max(r_top);
    lo[2] = lo[2].max(hh - 1.0);
    let mut f = Field::new(lo, hi, h);
    townsfolk::apply_padded(&mut f, &ops, 2.5);
    f.apply_each(&det);
    f.add(&skirt, 0.3);
    garb::cloth_noise(&mut f, seed, 0.035, 1.3, &[(jj.head, 3.2 * hs)]);
    let up_c = rc * v(0.0, 0.0, 1.0);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    // breastplate: a smooth shell with a medial ridge and a flared lower edge
    f.add(Ellipsoid(pcpc(v(0.0, -0.05, -0.35)), v(3.55, 2.62, 3.25) * s, rc), 0.5);
    f.add(Ellipsoid(pp(v(0.0, -0.25, 2.45)), v(3.2, 2.5, 1.9) * s, rp), 0.6);
    let mut ridge: Vec<V3> = Vec::new();
    for z in linspace(2.0, -4.6, 10) {
        let q = f.surface_point(pcpc(v(0.0, 0.2, z)), fwd_c, 7.0).ok_or("no surface here")?;
        ridge.push(q);
    }
    biped::tube(&mut f, &ridge, &[cfg.r_feature(0.32)], 0.35, false);
    // backplate seam at the sides
    if !cfg.fdm {
        for sx in [-1.0, 1.0] {
            let pts = linspace(1.2, -4.5, 9)
                .map(|z| project(&f, pcpc(v(0.0, 0.3, z)), rc * v(sx * 1.0, 0.1, 0.0), 6.0))
                .collect::<Vec<_>>();
            groove_path(&mut f, &pts.iter().copied().flatten().collect::<Vec<_>>(), 0.08, 0.03);
        }
    }
    // neck and arm openings: rolled edges
    let neck = pose::surface_ring(&f, jj.neck - up_c * 0.75 * s, (up_c + fwd_c * 0.2).unit(), fwd_c, 30, 0.0, 5.0, None);
    for (aa, bb) in neck.iter().copied().zip(neck.iter().copied().cycle().skip(1)) {
        if (bb - aa).len() < 2.0 {
            f.add(Cone(aa, bb, cfg.r_feature(0.36), cfg.r_feature(0.36)), 0.15);
        }
    }
    // engraving (resin only, FDM keeps the borders as broader grooves)
    let eng_r = cfg.pick(0.065, 0.0);
    if eng_r != 0.0 {
        for off in [0.55, 0.85] {
            // double border lines under the neck roll
            let ring = pose::surface_ring(
                &f,
                jj.neck - up_c * (0.75 + off) * s,
                (up_c + fwd_c * 0.2).unit(),
                fwd_c,
                26,
                0.0,
                6.0,
                Some((-1.35, 1.35)),
            );
            groove_path(&mut f, &ring, eng_r, 0.03);
        }
        for sx in [-1.0, 1.0] {
            for off in [0.4, 0.7] {
                // down the front edges toward the arm openings
                let pts = linspace(1.6, -4.0, 10)
                    .map(|z| {
                        project(
                            &f,
                            pcpc(v(sx * (2.5 - off - 0.1 * (z + 4.0)), 0.1, z)),
                            (fwd_c + rc * v(sx * 0.4, 0.0, 0.0)).unit(),
                            6.0,
                        )
                        .expect("a point of the surface")
                    })
                    .collect::<Vec<_>>();
                groove_path(&mut f, &pts.iter().copied().collect::<Vec<_>>(), eng_r, 0.03);
            }
            // vine scroll: a wavy stem with curls on each side of the chest
            let mut stem: Vec<V3> = Vec::new();
            for t in linspace(0.0, 1.0, 16) {
                let z = 1.2 - 4.6 * t;
                let x = sx * (1.25 + 0.3 * (t * 2.0 * PI * 1.5).sin());
                let q = project(&f, pcpc(v(x, 0.1, z)), fwd_c, 6.0).expect("a point of the surface");
                stem.push(q);
            }
            groove_path(&mut f, &stem, eng_r, 0.03);
            for (j, t) in [0.15, 0.45, 0.75].into_iter().enumerate() {
                let z0 = 1.2 - 4.6 * t;
                let x0 = sx * (1.25 + 0.3 * (t * 3.0 * PI).sin());
                let mut curl: Vec<V3> = Vec::new();
                for a in linspace(0.0, 1.6 * PI, 9) {
                    let rr = 0.5 * (1.0 - a / (2.2 * PI));
                    let xx = x0 + sx * (0.25 + rr * a.cos()) * (if j % 2 != 0 { 1.0 } else { -1.0 });
                    let q = project(&f, pcpc(v(xx, 0.1, z0 + rr * a.sin())), fwd_c, 6.0).expect("a point of the surface");
                    curl.push(q);
                }
                groove_path(&mut f, &curl, eng_r * 0.9, 0.03);
            }
        }
        // sunburst over the sternum
        let c = project(&f, pcpc(v(0.0, 0.1, 0.4)), fwd_c, 6.0).expect("a point of the surface");
        let nq = human::grad(&f, c);
        let uu = up_c.cross(nq).unit();
        let vv = nq.cross(uu);
        let ring = linspace(0.0, 2.0 * PI, 13)
            .map(|a| {
                project(&f, pcpc(v(0.0, 0.1, 0.4)) + (uu * a.cos() + vv * a.sin()) * 0.75, fwd_c, 6.0)
                    .expect("a point of the surface")
            })
            .collect::<Vec<_>>();
        groove_path(&mut f, &ring.iter().copied().collect::<Vec<_>>(), eng_r, 0.03);
        for a in (0..12).map(|i| (2.0 * PI) * i as f64 / 12.0) {
            let d = uu * a.cos() + vv * a.sin();
            let ray = [1.0, 1.4, 1.75 + 0.25 * ((a * 1.9) as usize % 2) as f64]
                .into_iter()
                .map(|r| project(&f, pcpc(v(0.0, 0.1, 0.4)) + d * r, fwd_c, 6.0).expect("a point of the surface"))
                .collect::<Vec<_>>();
            groove_path(&mut f, &ray.iter().copied().collect::<Vec<_>>(), eng_r, 0.03);
        }
    }
    // faulds and tassets
    for kk in 0..3 {
        let z = pel[2] + (1.15 - 0.62 * kk as f64) * s;
        let rg = pose::surface_ring(
            &f,
            v(pel[0], pel[1], z),
            v(0.0, 0.0, 1.0),
            v(0.0, -1.0, 0.0),
            40,
            0.12 + 0.05 * kk as f64,
            12.0,
            None,
        );
        pose::add_strap(&mut f, &rg, v(pel[0], pel[1], z), cfg.fdm_min(0.6 * s, 1.2), cfg.fdm_min(0.36, 1.0), true, 0.1, 2.5);
    }
    for sx in [-1.0, 1.0] {
        let (hp, kn) = (jj.hip[sx], jj.knee[sx]);
        let ax = (kn - hp).unit();
        let q = f
            .surface_point(hp.lerp(kn, 0.18) + v(0.0, 0.0, 0.6), v(sx * 0.35, -1.0, 0.0).unit(), 7.0)
            .ok_or("no surface here")?;
        let nq = human::grad(&f, q);
        let uu = ax.cross(nq).unit();
        for kk in 0..3 {
            let c = q + nq * 0.25 - ax * (0.0 - 0.95 * kk as f64) * s - v(0.0, 0.0, 0.0);
            f.add(Cuboid(c, v(1.25 * s - 0.08 * kk as f64, 0.5, cfg.fdm_min(0.3, 0.9)), 0.15, M3([uu, ax, nq])), 0.08);
            f.add(Sphere(c + nq * 0.18 + ax * 0.15, cfg.r_feature(0.2)), 0.04);
        }
    }
    // belt and buckle, dagger on the right hip
    let wc = v(pel[0], pel[1], pel[2] + 1.75 * s);
    let belt = pose::surface_ring(&f, wc, v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0), 44, 0.1, 12.0, None);
    pose::add_strap(&mut f, &belt, wc, cfg.fdm_min(0.72 * s, 1.3), cfg.fdm_min(0.38 * s, 1.0), true, 0.1, 2.5);
    if !belt.is_empty() {
        let front = belt.iter().copied().min_by(|&a, &b| a[1].total_cmp(&b[1])).expect("a point");
        let nq = human::grad(&f, front);
        let uu = v(0.0, 0.0, 1.0).cross(nq).unit();
        let mb = M3([uu, nq.cross(uu), nq]);
        f.add(Cuboid(front + nq * 0.22, v(0.62, 0.55, cfg.fdm_min(0.2, 0.5)), 0.12, mb), 0.05);
        f.sub(Cuboid(front + nq * 0.44, v(0.38, 0.3, 0.2), 0.06, mb), 0.03);
        let side = belt
            .iter()
            .copied()
            .max_by(|&a, &b| a.dot(v(-1.0, 0.35, 0.0).unit()).total_cmp(&b.dot(v(-1.0, 0.35, 0.0).unit())))
            .expect("a point");
        let nq = human::grad(&f, side);
        let dd2 = v(-0.25, 0.3, -1.0).unit();
        let top = side + nq * 0.55;
        biped::tube(&mut f, &[top, top + dd2 * 4.2], &[0.5, 0.36], 0.05, false); // sheath
        f.add(Cone(top - dd2 * 0.2, top - dd2 * 1.8, 0.33, 0.33), 0.04); // grip
        f.add(Sphere(top - dd2 * 2.05, 0.45), 0.05);
        f.add(
            Cone(top - dd2.cross(nq).unit() * 0.9, top + dd2.cross(nq).unit() * 0.9, cfg.r_feature(0.28), cfg.r_feature(0.28)),
            0.05,
        );
    }
    // pauldrons, vambraces, couters, knee cops
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (jj.sh[sx], jj.elbow[sx], jj.wrist[sx]);
        let ax = (el - sh).unit();
        let out = (rc * v(sx * 1.0, 0.0, 0.5)).unit();
        f.add(Ellipsoid(sh + out * 0.3 * s + up_c * 0.25, v(1.95, 2.0, 1.25) * s, basis(out, fwd_c)), 0.3);
        for kk in 0..3 {
            let c0 = sh + ax * (0.95 + 0.7 * kk as f64) * s + out * 0.15;
            f.add(Cone(c0 - ax * 0.3, c0 + ax * 0.36, (1.55 - 0.1 * kk as f64) * s, (1.48 - 0.1 * kk as f64) * s), 0.06);
            if !cfg.fdm {
                f.sub(Ring(c0 + ax * 0.36, ax.unit(), (1.48 - 0.1 * kk as f64) * s + 0.02, 0.07), 0.03);
            }
        }
        f.add(Ring(sh + out * 0.3 * s + up_c * 0.25 + out * 1.0 * s, out.unit(), 1.2 * s, cfg.r_feature(0.22)), 0.08);
        let axf = (wr - el).unit();
        f.add(Cone(el + axf * 0.6, wr - axf * 0.1, 0.88 * s, 0.8 * s), 0.2);
        f.add(Cone(wr - axf * 0.35, wr + axf * 0.15, 0.84 * s, 0.98 * s), 0.06);
        f.add(Sphere(el + (if axf.cross(ax).len() > 0.1 { axf.cross(ax) } else { out }).unit() * 0.0, 1.05 * s), 0.2); // couter
        let kn = jj.knee[sx];
        let kfw = v(jj.toe[sx][0], jj.toe[sx][1], 0.0).unit();
        f.add(
            Ellipsoid(
                kn + kfw * 0.6 * s,
                v(1.1, 0.62, 1.1) * s,
                M3([0, 1, 2].map(|i| basis(kfw, v(0.0, 0.0, 1.0)).0[[0, 2, 1][i]])),
            ),
            0.15,
        );
        f.add(Ellipsoid(kn + kfw * 0.2 * s + v(0.85 * sx, 0.0, 0.0) * s, v(0.45, 0.78, 0.78) * s, M3::ID), 0.2);
    }
    // cloak: behind, from the shoulders; a rolled collar; the clasp on the right collarbone
    f.add(&cloak, 0.3);
    let mut col: Vec<V3> = Vec::new();
    for a in linspace(-1.95, 1.95, 17) {
        col.push(pcpc(v(a.sin() * 4.0, 0.45 + a.cos() * 2.1, 2.55 - 0.15 * a.abs())));
    }
    for (aa, bb) in col[..col.len() - 1].iter().copied().zip(col[1..].iter().copied()) {
        f.add(Cone(aa, bb, 0.72 * s, 0.72 * s), 0.35);
    }
    // the cloak's right front corner drawn up to the clasp, a fold running down from it
    let clasp = project(&f, pcpc(v(-1.9, 0.0, 2.05)), (fwd_c + up_c * 0.35).unit(), 7.0).expect("a point of the surface");
    let nq = human::grad(&f, clasp);
    biped::tube(&mut f, &[col[0], col[0].lerp(clasp, 0.5) + nq * 0.3, clasp], &[0.62 * s, 0.55 * s, 0.5 * s], 0.25, false);
    biped::tube(&mut f, &[col[col.len() - 1], col[col.len() - 1] + fwd_c * 0.8 - up_c * 0.5], &[0.62 * s, 0.5 * s], 0.25, false);
    f.add(Disc(clasp + nq * 0.25, nq.unit(), 0.95, (cfg.pick(0.45, 0.8)) / 2.0, 0.15), 0.06);
    f.add(Ring(clasp + nq * 0.45, nq.unit(), 0.82, cfg.r_feature(0.14)), 0.04);
    f.add(Sphere(clasp + nq * 0.45, 0.48), 0.05);
    let uu = up_c.cross(nq).unit();
    let vv = nq.cross(uu);
    if !cfg.fdm {
        for a in common::arange(0.0, 360.0, 36.0).map(|w| w.to_radians()) {
            f.add(Sphere(clasp + nq * 0.48 + (uu * a.cos() + vv * a.sin()) * 0.82, 0.15), 0.03);
        }
    }
    // heavy hem: a bead along the bottom of the cloak
    let mut hem: Vec<V3> = Vec::new();
    for a in common::arange(-180.0, 181.0, 10.0).map(|w| w.to_radians()) {
        if a.abs() < cloak.open.1 + 0.03 {
            continue;
        }
        let d = v(a.sin(), -a.cos(), 0.0);
        let q = f
            .surface_point(
                v(pel[0], pel[1] + 0.9, cloak.z_bot + 0.35 + 0.3 * ((13.0_f64 / 2.0).round_ties_even() * a + 1.3).sin()),
                d,
                10.0,
            )
            .ok_or("no surface here")?;
        hem.push(q);
    }
    for (aa, bb) in hem[..hem.len() - 1].iter().copied().zip(hem[1..].iter().copied()) {
        if (bb - aa).len() < 2.5 {
            f.add(Cone(aa, bb, cfg.pick(0.55, 0.8), cfg.pick(0.55, 0.8)), 0.25);
        }
    }
    townsfolk::texture(
        &mut f,
        move |xx2: V3| xx2[1] > pel[1] + 1.2 && xx2[2] < z_sh,
        cfg.pick(0.03, 0.0),
        0.3,
        seed + 3,
        v(1.0, 1.0, 0.35),
        0.35,
    );
    captain_extras(cfg, &mut f, &jj, &cloak, z_sh, seed)?;
    f.apply_each(&props);
    // head, face, helm
    townsfolk::apply_padded(&mut f, &hb, 0.5);
    townsfolk::apply_padded(&mut f, &hd, 0.5);
    f.apply_each(&face);
    if !cfg.fdm {
        // cropped beard texture
        let cc = jj.head;
        let beard = |q: V3| {
            let ql = rhrh.inv(q - cc) / hs;
            ql[1] < -0.4 && ql[2] < -1.0 && ql[2] > -3.0
        };
        townsfolk::texture(&mut f, beard, 0.06, 0.13, seed + 6, v(1.0, 1.0, 0.45), 0.25);
    }
    f.apply_each(&helm);
    // sword and hands
    let (_gg, _gc, pc) = arms::longsword(cfg, &mut f, tip, sax, v(0.25, -1.0, 0.0), BLADE, 2.6, None, None);
    st.pommel = pc[2] - hh;
    f.apply_each(&fb_r);
    f.apply_each(&fd_r);
    f.apply_each(&fb_l);
    f.apply_each(&fd_l);
    f.map(|w, dist| dist.max(hh - 0.6 - w[2]));
    let m_body = f.to_solid()?;
    st.crown = jj.crown[2] - hh;
    let base = textured_base(dd, Style::Flagstone, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", st.crown), ("pommel", st.pommel)])
}

fn captain_extras(cfg: &Cfg, f: &mut Field, jj: &Joints, cloak: &Skirt, z_sh: f64, _seed: u64) -> Result<()> {
    let (s, rc, rp) = (jj.s, jj.rc, jj.rp);
    let up = v(0.0, 0.0, 1.0);
    let pel = jj.pelvis;
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    // rank sash: from the right shoulder across the breastplate to the left hip
    let a0 = jj.sh[-1.0] + rc * (v(0.9, 0.0, 0.6) * s);
    let a1 = pel + rp * (v(2.1, -0.2, 1.3) * s);
    let mut pts: Vec<V3> = Vec::new();
    for t in linspace(0.0, 1.0, 16) {
        let o = a0.lerp(a1, t);
        let o = o + rc * v(0.0, 2.5, 0.0) * s; // cast from behind the surface outward
        let q = f.surface_point(o, fwd_c, 9.0).ok_or("no surface here")?;
        pts.push(q + human::grad(f, q) * 0.12);
    }
    let ctr = jj.chest + rc * (v(0.0, 1.5, -1.0) * s);
    pose::add_strap(f, &pts, ctr, 1.5 * s, cfg.fdm_min(0.62, 0.9), false, 0.12, 2.5);
    if !cfg.fdm {
        for (aa, b) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
            // a crease along the sash
            f.sub(Cone(aa + human::grad(f, aa) * 0.15, b + human::grad(f, b) * 0.15, 0.06, 0.06), 0.03);
        }
    }
    if !pts.is_empty() {
        let kn = pts[pts.len() - 1];
        let nq = human::grad(f, kn);
        f.add(Ellipsoid(kn + nq * 0.35, v(0.8, 0.7, 0.65), basis(nq, up)), 0.2); // knot
        for (sg, l) in [(-1.0, 3.2), (1.0, 2.6)] {
            // two tails hanging from the knot, fringed at the ends
            let side = up.cross(nq).unit();
            let e = kn + nq * 0.45 + side * sg * 0.35 - up * l;
            f.add(
                Cuboid((kn + nq * 0.4 + e) / 2.0 - up * 0.2, v(0.6, cfg.fdm_min(0.42, 0.55), l / 2.0), 0.2, M3([side, nq, up])),
                0.1,
            );
            for x in linspace(-0.3, 0.3, 3) {
                f.add(Cone(e - up * 0.15 + side * x, e - up * 0.85 + side * x, cfg.pick(0.38, 0.45), cfg.pick(0.36, 0.45)), 0.06);
            }
        }
    }
    // cloak: deeper tubular folds down the back, an embroidered band above the hem
    for (i, a) in linspace(-60.0, 60.0, 9).map(|w| PI + w.to_radians()).enumerate() {
        // every other line is a ridge
        let d = v(a.sin(), -a.cos(), 0.0);
        let mut line: Vec<V3> = Vec::new();
        for z in linspace(z_sh - 3.0, cloak.z_bot + 1.4, 16) {
            let q = f.surface_point(v(pel[0], pel[1] + 0.9, z), d, 10.0).ok_or("no surface here")?;
            line.push(q);
        }
        if line.len() < 3 {
            continue;
        }
        if i % 2 != 0 {
            // ridge: a tube swelling toward the hem
            let rr = (0..line.len()).map(|j| 0.3 + 0.12 * j as f64 / (line.len() as f64 - 1.0)).collect::<Vec<_>>();
            // one hard union of the segments, blended into the cloak as a whole (blending each
            // segment separately swells every joint into a bead)
            f.add(
                Union(
                    (0..line.len() - 1)
                        .map(|j| Box::new(Cone(line[j], line[j + 1], rr[j], rr[j + 1])) as Box<dyn Prim>)
                        .collect::<Vec<_>>(),
                    0.0,
                ),
                0.45,
            );
        }
    }
    if !cfg.fdm {
        for (dz, kind) in [(1.3, "run"), (1.75, "lozenge"), (2.2, "run")] {
            let mut band: Vec<(V3, V3)> = Vec::new();
            for a in common::arange(-180.0, 181.0, 4.0).map(|w| w.to_radians()) {
                if a.abs() < cloak.open.1 + 0.08 {
                    continue;
                }
                let d = v(a.sin(), -a.cos(), 0.0);
                let q = f.surface_point(v(pel[0], pel[1] + 0.9, cloak.z_bot + dz), d, 10.0).ok_or("no surface here")?;
                band.push((q, d));
            }
            for (i, (q, d)) in band.iter().copied().enumerate() {
                if kind == "run" {
                    if i % 2 == 0 && i + 1 < band.len() && (band[i + 1].0 - q).len() < 1.0 {
                        f.sub(Cone(q - d * 0.03, band[i + 1].0 - d * 0.03, 0.06, 0.06), 0.02);
                    }
                } else if i % 3 == 0 {
                    let tg = up.cross(d).unit();
                    for (e0, e1) in
                        [(up * 0.22, tg * 0.22), (tg * 0.22, -up * 0.22), (-up * 0.22, -tg * 0.22), (-tg * 0.22, up * 0.22)]
                    {
                        f.sub(Cone(q + e0 - d * 0.03, q + e1 - d * 0.03, 0.055, 0.055), 0.02);
                    }
                }
            }
        }
    }
    // prick spurs: a strap round the heel, a neck and a spike behind it
    for sx in [-1.0, 1.0] {
        let an = jj.ankle[sx];
        let tdir = v(jj.toe[sx][0], jj.toe[sx][1], 0.0).unit();
        let c0 = an - up * 0.35 * s;
        let ring = pose::surface_ring(f, c0, up, tdir, 18, 0.0, 3.5, None);
        if !cfg.fdm {
            // FDM: the spur is moulded onto the heel without the thin strap
            pose::add_strap(f, &ring, c0, 0.4, 0.45, true, 0.05, 2.5);
        }
        let q = f.surface_point(c0, -tdir, 3.5).ok_or("no surface here")?;
        f.add(Sphere(q, cfg.pick(0.36, 0.6)), cfg.pick(0.05, 0.15));
        f.add(Cone(q, q - tdir * 1.1 - up * 0.1, cfg.r_haft(0.3), cfg.r_haft(0.22)), 0.04);
        f.add(Cone(q - tdir * 1.0, q - tdir * 1.45, cfg.r_haft(0.3), cfg.r_feature(0.2)), 0.03);
    }
    Ok(())
}

/// A watch lantern on the flagstones: base, four posts with horn panes, a pierced conical cap,
/// a ring handle.
fn base_props(cfg: &Cfg, h: f64, _seed: u64) -> Vec<Op> {
    let mut ops: Vec<Op> = Vec::new();
    let c = v(6.6, -4.8, h);
    let w: f64 = 1.05;
    ops.push(add(Cuboid(c + v(0.0, 0.0, 0.22), v(w + 0.15, w + 0.15, 0.22), 0.1, M3::ID), 0.05));
    ops.push(add(Cuboid(c + v(0.0, 0.0, 1.6), v(w - 0.12, w - 0.12, 1.2), 0.1, M3::ID), 0.05)); // panes
    for x in [-w, w] {
        for y in [-w, w] {
            ops.push(add(Cone(c + v(x, y, 0.3), c + v(x, y, 2.9), cfg.r_haft(0.22), cfg.r_haft(0.22)), 0.04)); // posts
        }
    }
    ops.push(add(Cuboid(c + v(0.0, 0.0, 2.95), v(w + 0.12, w + 0.12, 0.18), 0.08, M3::ID), 0.05));
    ops.push(add(Cone(c + v(0.0, 0.0, 3.0), c + v(0.0, 0.0, 4.2), w + 0.05, 0.3), 0.08)); // cap
    if !cfg.fdm {
        for a in common::arange(0.0, 360.0, 45.0).map(|t| t.to_radians()) {
            // vent holes in the cap
            let d = v(a.cos(), a.sin(), 0.0);
            ops.push(sub(Sphere(c + v(0.0, 0.0, 3.45) + d * 0.78, 0.13), 0.02));
        }
        for i in 0..4 {
            // window bars across the panes
            let a = i as f64 * PI / 2.0;
            let n = v(a.cos(), a.sin(), 0.0);
            let t = v(-n[1], n[0], 0.0);
            ops.push(add(
                Cone(
                    c + n * (w - 0.08) + t * (w - 0.1) + v(0.0, 0.0, 1.6),
                    c + n * (w - 0.08) - t * (w - 0.1) + v(0.0, 0.0, 1.6),
                    0.3,
                    0.3,
                ),
                0.03,
            ));
        }
    }
    ops.push(add(
        Ring(c + v(0.0, 0.0, 4.65), v(1.0, 0.0, 0.0).unit(), cfg.pick(0.5, 0.6), cfg.pick(0.32, 0.6)),
        cfg.pick(0.04, 0.12),
    )); // ring handle
    ops
}
