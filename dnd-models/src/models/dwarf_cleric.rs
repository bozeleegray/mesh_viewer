//! Dwarf Cleric (#22), Medium, 25 mm base: a stout battle-priest in a broad stance, a flanged mace raised upright
//! beside the right shoulder, a heater shield with a hammer-and-anvil emblem held forward on the left forearm.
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
use crate::kits::dwarf;
use crate::kits::garb;
use crate::kits::garb::Dress;
use crate::kits::garb::Gown;
use crate::kits::human;
use crate::kits::pose;
use crate::kits::pose::Joints;
use crate::kits::pose::Pose;
use crate::kits::pose::Sides;
use crate::kits::prims::Disc;
use crate::kits::prims::Inter;
use crate::kits::prims::Plane;
use crate::kits::prims::Plate;
use crate::kits::townsfolk;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Op;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::add;
use crate::sdf::sub;
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const LEG_LEN: f64 = (7.3 + 7.1) * 0.58;
const CROWN: f64 = 23.0;
const MACE_UP: V3 = v(-0.2930481571492777, 0.2747326473274478, 0.9157754910914927);
/// haft below and above the fist
const H_LO: f64 = 1.8;
/// haft below and above the fist
const H_HI: f64 = 5.2;
fn pose(h: f64) -> (Pose, f64) {
    let s: f64 = 1.0;
    let g = h - 0.15;
    let za = g + 1.35 * s;
    let mut p = Pose {
        pelvis: v(0.0, 0.0, 0.0),
        pelvis_rot: v(0.0, 0.0, -12.0),
        chest_rot: v(4.0, 0.0, -6.0),
        head_rot: v(-2.0, 0.0, 14.0),
        ankle: Sides(v(-2.7, 1.4, za), v(2.6, -1.6, za)),
        toe: Sides(v(-0.35, -1.0, 0.0), v(0.35, -1.0, 0.0)),
        knee_pole: Sides(v(-0.35, -1.0, 0.0), v(0.35, -1.0, 0.0)),
        hand: Sides(v(-4.2, 0.2, h + CROWN - 7.5), v(3.4, -3.6, h + CROWN - 11.5)),
        elbow_pole: Sides(v(-1.0, 0.5, -0.6), v(1.0, 0.1, -0.7)),
        ..dwarf::dwarf()
    };
    let j0 = p.solve();
    p.pelvis = v(0.0, 0.0, h + CROWN - (j0.crown[2] - j0.pelvis[2]));
    let j = p.solve();
    for sx in [-1.0, 1.0] {
        let d = (j.hip[sx] - p.ankle[sx]).len();
        debug_assert!(d < 0.98 * LEG_LEN, "leg overextended");
    }
    (p, g)
}

/// Curved tapering horn on the helm (a chain of cones along a quadratic bezier), ridge rings, root collar.
fn horn_ops(cfg: &Cfg, p: &dyn Fn(V3) -> V3, sx: f64) -> Vec<Op> {
    let (p0, p1, p2) = (p(v(sx * 2.3, 0.1, 1.0)), p(v(sx * 4.6, 0.3, 1.2)), p(v(sx * 4.3, -1.4, 3.6)));
    let bb = |t: f64| p0 * (1.0 - t).powi(2) + p1 * (2.0 * (1.0 - t) * t) + p2 * (t * t);
    let db = |t: f64| ((p1 - p0) * (2.0 * (1.0 - t)) + (p2 - p1) * (2.0 * t)).unit();
    // thick at the root, tapering to a point
    let rad = |t: f64| {
        0.92 * (1.0 - t).powf(0.85) + cfg.r_feature(0.16) * t // thick at the root, tapering to a point
    };
    let ts = linspace(0.0, 1.0, 17).collect::<Vec<_>>();
    let mut ops = ts[..ts.len() - 1]
        .iter()
        .copied()
        .zip(ts[1..].iter().copied())
        .map(|(a, b)| add(Cone(bb(a), bb(b), rad(a), rad(b)), 0.06))
        .collect::<Vec<_>>();
    ops.push(add(Ring(bb(0.1), db(0.1).unit(), rad(0.1) + 0.05, cfg.r_feature(0.22)), 0.05)); // metal collar
    for t in (if !cfg.fdm { vec![0.2, 0.35, 0.5, 0.65] } else { vec![] }).into_iter() {
        // faint incised growth rings
        ops.push(sub(Ring(bb(t), db(t).unit(), rad(t) - 0.02, 0.05), 0.03));
    }
    ops
}

/// Heater shield, slightly bowed, with a rolled rim and a raised anvil-and-hammer emblem. Returns (frame, t).
fn heater_shield(cfg: &Cfg, f: &mut Field, c: V3, nrm: V3, up_hint: V3) -> (M3, f64) {
    let (c, nrm) = (c, nrm.unit());
    let m = basis(nrm, up_hint);
    let (a, b) = (m.0[0], m.0[1]);
    let t = cfg.pick(0.9, 1.25);
    let mut poly = vec![(-3.6, 4.3), (3.6, 4.3)];
    poly.extend(linspace(0.0, PI / 2.0, 8).map(|th| (3.6 * th.cos(), 0.9 - 5.2 * th.sin())));
    poly.extend(
        linspace(PI / 2.0, 0.0, 9).collect::<Vec<_>>()[1..].iter().copied().map(|th| (-3.6 * th.cos(), 0.9 - 5.2 * th.sin())),
    );
    let plate = Plate::new(c, a, b, &poly, t).rounded(0.2);
    let bow = Sphere(c - nrm * (30.0 - t / 2.0 - 0.15), 30.0); // large sphere: bows the front
    f.add(Inter(&plate, bow, 0.05), 0.0);
    let w = |x: f64, y: f64, z: f64| c + a * x + b * y + nrm * z;
    let ring = {
        let mut all: Vec<V3> = poly.iter().copied().map(|(x, y)| w(x, y, 0.0)).collect::<Vec<_>>();
        all.extend(vec![w(poly[0].0, poly[0].1, 0.0)]);
        all
    };
    biped::tube(f, &ring, &[(t * 0.6).max(cfg.r_feature(0.4))], 0.05, false); // rolled rim
    let zf = t / 2.0 + 0.15 + 0.2; // emblem plane, in front of the bowed face
    let te = cfg.pick(0.5, 0.8);
    let anvil = vec![
        (-1.9, 0.9),
        (1.9, 0.9),
        (1.3, 0.35),
        (0.6, 0.25),
        (0.6, -0.6),
        (1.15, -1.15),
        (-1.15, -1.15),
        (-0.6, -0.6),
        (-0.6, 0.25),
        (-1.0, 0.35),
        (-1.9, 0.6),
    ];
    let anvil = anvil.iter().copied().map(|(x, y)| (x, y - 0.6)).collect::<Vec<_>>();
    f.add(Plate::new(w(0.0, 0.0, zf), a, b, &anvil, te).rounded(0.1), 0.04);
    let ang = 35.0_f64.to_radians();
    let (hu, hv) = (a * ang.cos() + b * ang.sin(), -a * ang.sin() + b * ang.cos()); // handle frame
    let hc = w(0.0, 2.0, zf);
    let (hw, hl) = (0.35_f64.max(cfg.r_feature(0.35) * 1.1), 2.6);
    f.add(
        Plate::new(hc, hu, hv, &[(-hw / 2.0, -hl / 2.0), (hw / 2.0, -hl / 2.0), (hw / 2.0, hl / 2.0), (-hw / 2.0, hl / 2.0)], te)
            .rounded(0.08),
        0.04,
    );
    let top = hc + hv * hl / 2.0;
    f.add(Plate::new(top, hu, hv, &[(-0.75, -0.35), (0.75, -0.35), (0.75, 0.35), (-0.75, 0.35)], te).rounded(0.1), 0.04);
    (m, t)
}

/// Spangenhelm detail on the skull cap: four riveted ridges from the brow band to a finial, a nasal bar.
fn helm_frame(cfg: &Cfg, f: &mut Field, j: &Joints, p: &dyn Fn(V3) -> V3) {
    let (hs, rh) = (j.hs, j.rh);
    let (c, r) = (v(0.0, 0.25, 0.6), v(2.55, 2.75, 2.5));
    for phi in [0.0_f64, 90.0, 180.0, 270.0].into_iter().map(|t| t.to_radians()) {
        let mut pts: Vec<V3> = Vec::new();
        for el in linspace(0.12, 1.45, 9) {
            let loc = c + r.zip(v(el.cos() * phi.sin(), -el.cos() * phi.cos(), el.sin()), |a, b| a * b) * 1.01;
            pts.push(p(loc));
        }
        biped::tube(f, &pts, &[cfg.r_feature(0.24 * hs)], 0.06, false);
        if !cfg.fdm {
            for q in pts[1..7].iter().copied().step_by(2) {
                let nq = (q - p(c)).unit();
                f.add(Sphere(q + nq * 0.2 * hs, cfg.r_feature(0.17 * hs)), 0.03);
            }
        }
    }
    let top = p(c + v(0.0, 0.0, r[2] * 1.02));
    f.add(Sphere(top, 0.42 * hs), 0.12); // finial boss
    // nasal bar hanging from the brow band, clear of the nose tip
    let (a, b) = (p(v(0.0, -2.62, 0.95)), p(v(0.0, -2.98, -0.42)));
    let vv = (b - a).unit();
    let side = rh * v(1.0, 0.0, 0.0);
    let mut nrm = vv.cross(side).unit();
    if nrm.dot(rh * v(0.0, -1.0, 0.0)) < 0.0 {
        nrm = -nrm;
    }
    let l = (b - a).len();
    let m = M3([side, nrm, vv]);
    f.add(Cuboid(a.lerp(b, 0.5), v(cfg.fdm_min(0.26 * hs, 0.55), cfg.pick(0.3, 0.5), l / 2.0), 0.1, m), 0.06);
    f.add(Cuboid(b - vv * 0.1, v(cfg.fdm_min(0.36 * hs, 0.6), cfg.pick(0.32, 0.5), 0.22), 0.12, m), 0.04); // flared tip
}

/// Three-strand plait along a polyline: strands weave side to side and over/under each other.
fn plait(cfg: &Cfg, f: &mut Field, pts: &[V3], r: f64, fwd: V3) {
    let l = common::arclen(pts);
    let total = l[l.len() - 1];
    let n = 8.max((total / 0.18) as usize);
    let period = cfg.pick(2.4, 3.8);
    let rs = cfg.pick(0.34, 0.5);
    for k3 in 0..3 {
        let mut strand = Vec::new();
        for u in linspace(0.0, total, n) {
            let i = (l.partition_point(|&a| a <= u) - 1).min(pts.len() - 2);
            let t = (u - l[i]) / (pts[i + 1] - pts[i]).len().max(1e-6);
            let c = pts[i].lerp(pts[i + 1], t);
            let d = (pts[i + 1] - pts[i]).unit();
            let side = d.cross(fwd).unit();
            let out = side.cross(d);
            let th = 2.0 * PI * u / period + 2.0 * PI * k3 as f64 / 3.0;
            let taper = 1.0 - 0.25 * u / total;
            let amp = cfg.pick(0.55, 0.62);
            strand.push(c + side * th.sin() * r * amp * taper + out * (2.0 * th).sin() * r * 0.22);
        }
        let radii: Vec<f64> = linspace(1.0, 0.85, strand.len()).map(|x| rs * x).collect();
        biped::tube(f, &strand, &radii, 0.06, false);
    }
}

/// Flowing beard over the cheeks and jaw (strand grooves, combed texture), a parted drooping moustache, and
/// two three-strand plaits from the beard's point down the chest to z_end, `spread` (mm) either side.
pub fn beard_and_plaits(cfg: &Cfg, f: &mut Field, j: &Joints, p: &dyn Fn(V3) -> V3, z_end: f64, spread: f64, seed: u64) -> Vec<V3> {
    let (hs, rh, rc) = (j.hs, j.rh, j.rc);
    let e = |q: V3, r: V3| Ellipsoid(p(q), r * hs, rh);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    f.add(e(v(0.0, -1.55, -1.95), v(1.75, 0.98, 1.05)), 0.4);
    f.add(e(v(0.0, -1.8, -2.9), v(1.5, 0.88, 1.2)), 0.45); // flowing down under the chin
    f.add(e(v(0.0, -1.8, -3.8), v(1.15, 0.7, 0.9)), 0.4);
    for sx in [-1.0, 1.0] {
        f.add(e(v(sx * 1.32, -1.05, -1.35), v(0.56, 0.82, 1.08)), 0.35); // over the cheeks, joining the sideburns
        f.add(e(v(sx * 1.62, -0.2, -0.6), v(0.36, 0.56, 0.86)), 0.3); // sideburn
    }
    for sx in [-1.0, 1.0] {
        // moustache drooping round the mouth into the beard
        let (a0, a1, a2) = (p(v(sx * 0.08, -2.64, -1.2)), p(v(sx * 0.78, -2.5, -1.45)), p(v(sx * 1.05, -2.32, -2.25)));
        f.add(Cone(a0, a1, 0.31 * hs, 0.27 * hs), 0.1);
        f.add(Cone(a1, a2, 0.27 * hs, cfg.r_feature(0.15 * hs)), 0.08);
        if !cfg.fdm {
            for off in [-0.08, 0.1] {
                f.sub(
                    Cone(
                        a0.lerp(a1, 0.2) + rh * v(0.0, -0.22, off) * hs,
                        a2 + rh * v(0.0, -0.15, off) * hs,
                        0.045 * hs,
                        0.045 * hs,
                    ),
                    0.02,
                );
            }
        }
    }
    if !cfg.fdm {
        f.sub(Cone(p(v(0.0, -2.9, -1.05)), p(v(0.0, -2.88, -1.35)), 0.05 * hs, 0.05 * hs), 0.02); // parting under the nose
        f.sub(Cone(p(v(0.0, -2.5, -3.5)), p(v(0.0, -2.35, -4.5)), 0.07 * hs, 0.07 * hs), 0.04); // fork of the beard point
        let mut rng = Rng::new(seed + 11);
        for x in linspace(-1.8, 1.8, 19) {
            // strand grooves combed down the beard
            let mut pts: Vec<V3> = Vec::new();
            let z0 = if x.abs() < 0.65 { -1.55 } else { -0.9 - 0.35 * (1.8 - x.abs()) };
            for z in linspace(z0, -4.5, 10) {
                let xx = x * (1.0 - 0.45 * (z0 - z) / 3.2) + rng.uniform(-0.04, 0.04);
                if let Some(q) = f.surface_point(p(v(xx, -0.6, z)), rh * v(xx * 0.35, -1.0, 0.0).unit(), 5.0) {
                    pts.push(q);
                }
            }
            for (a, b) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
                if (b - a).len() < 0.9 {
                    f.sub(Cone(a, b, 0.06, 0.06), 0.03);
                }
            }
        }
        let c = j.head;
        let where_ = |xx2: V3| {
            let ql = rh.inv(xx2 - c) / hs;
            ((ql[1] < -0.3 && ql[2] < -1.7) && ql[2] > -4.7) && ql[0].abs() < 1.8 + 0.2 * (ql[2] + 1.7)
        };
        townsfolk::texture(f, where_, 0.05, 0.12, seed + 6, v(1.4, 1.4, 0.4), 0.25);
    }
    let rb = cfg.pick(0.68, 0.8);
    let fwd_h = fwd_c.zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
    let side_h = v(0.0, 0.0, 1.0).cross(fwd_h).unit() * -1.0; // +x side of the figure
    let mut ends: Vec<V3> = Vec::new();
    for sx in [-1.0, 1.0] {
        let start = p(v(sx * 0.85, -1.85, -3.3));
        let mut pts = vec![start];
        for t in linspace(0.25, 1.0, 5) {
            let z = start[2] + (z_end - start[2]) * t;
            let o = v(j.chest[0], j.chest[1], z) + side_h * sx * (0.9 + (spread - 0.9) * 1.0_f64.min(t * 1.6));
            let q = f.surface_point(o, fwd_h, 8.0);
            if let Some(q) = q.filter(|q| q[2] < pts[pts.len() - 1][2] - 0.05) {
                pts.push(q + fwd_h * (rb * 0.6));
            }
        }
        plait(cfg, f, &pts, rb, fwd_h);
        for z_band in [0.3, 0.8] {
            // two-band metal rings
            let q = pts[0].lerp(pts[pts.len() - 1], z_band);
            let ax = (pts[pts.len() - 1] - pts[0]).unit();
            for oo in [-0.18, 0.18] {
                f.add(Ring(q + ax * oo, ax.unit(), rb * 0.62, cfg.pick(0.18, 0.42)), 0.04);
            }
        }
        f.add(
            Sphere(pts[pts.len() - 1] - (pts[pts.len() - 1] - pts[pts.len() - 2]).unit() * 0.0 + v(0.0, 0.0, -0.25), rb * 0.55),
            0.15,
        ); // tuft
        ends.push(pts[pts.len() - 1]);
    }
    ends
}

/// Barrel-chested cuirass (front and back plates): a smooth shell over the chest, a sculpted plackart
/// over the belly, a raised medial ridge, a rolled neck edge. Returns the neck-edge Z.
fn cuirass(cfg: &Cfg, f: &mut Field, j: &Joints) -> f64 {
    let (s, rc) = (j.s, j.rc);
    let pc = |q: V3| j.chest + rc * (q * s);
    let up_c = rc * v(0.0, 0.0, 1.0);
    let shell = Ellipsoid(pc(v(0.0, 0.05, 0.05)), v(3.75, 3.0, 2.75) * s, rc);
    f.add(Ellipsoid(pc(v(0.0, 0.45, 2.0)), v(2.7, 1.7, 1.1) * s, rc), 0.8); // trapezius: shoulders slope from the neck
    f.add(shell, 0.5); // domed over the top so the shoulders round into the neck
    f.add(Ellipsoid(pc(v(0.0, -0.45, -1.9)), v(3.45, 2.55, 1.7) * s, rc), 0.6); // plackart over the belly
    let ring = pose::surface_ring(f, pc(v(0.0, 0.0, 2.05)), up_c, rc * v(0.0, -1.0, 0.0), 40, 0.05, 8.0, None);
    if ring.len() > 6 {
        biped::tube(
            f,
            &{
                let mut all: Vec<V3> = ring.clone();
                all.extend(vec![ring[0]]);
                all
            },
            &[cfg.r_feature(0.26)],
            0.06,
            false,
        ); // rolled neck edge
    }
    pc(v(0.0, 0.0, 2.35))[2]
}

/// Cleric's tabard: a front and a back panel grown off the armour and mail (stiff cloth edges), a hem
/// bead, slanting drape folds on the skirt, an anvil embroidered on the front.
fn tabard(cfg: &Cfg, f: &mut Field, j: &Joints, z_top: f64, z_hem: f64, emblem: bool) {
    let (s, rc, pel) = (j.s, j.rc, j.pelvis);
    let cc = j.chest;
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    let side_c = rc * v(1.0, 0.0, 0.0);
    let t = cfg.pick(0.55, 0.9);
    // narrow at the neck, widening to the hem
    let hw = |z: f64| {
        1.35 * s + 0.8 * s * ((z_top - 1.0 - z) / 7.0).clamp(0.0, 1.0) // narrow at the neck, widening to the hem
    };
    let mk = |front: bool| {
        move |p: V3| {
            let q = v(p[0] - cc[0], p[1] - cc[1], p[2] - cc[2]);
            let (fw, sd) = (q.dot(fwd_c), q.dot(side_c));
            let fwd_term = if front { -(fw - 0.3) } else { fw + 0.3 };
            (z_hem - p[2]).max(p[2] - z_top).max(fwd_term).max(sd.abs() - hw(p[2]))
        }
    };
    let (lo, hi) = (v(cc[0] - 9.0, cc[1] - 9.0, z_hem - 1.0), v(cc[0] + 9.0, cc[1] + 9.0, z_top + 1.0));
    for front in [true, false] {
        townsfolk::shell_panel(f, t, mk(front), lo, hi, 0.05, |_| 1.0);
    }
    // hem bead and drape folds
    for front in [true, false] {
        let d0 = if front { fwd_c } else { -fwd_c };
        let dxy = d0.zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
        let mut hem: Vec<V3> = Vec::new();
        for u in linspace(-1.0, 1.0, 11) {
            let o = v(pel[0], pel[1], z_hem + 0.2) + side_c * u * (hw(z_hem) - 0.15);
            if let Some(q) = f.surface_point(o, dxy, 8.0) {
                hem.push(q);
            }
        }
        if hem.len() > 3 {
            biped::tube(f, &hem, &[cfg.r_feature(cfg.pick(0.22, 0.45))], 0.05, false);
        }
        if !cfg.fdm {
            let z_b = dwarf::belt_top(j, cfg.fdm_min(1.15, 1.5)) - 1.6;
            for u in [-0.62, 0.62] {
                let rays = linspace(z_b, z_hem + 0.5, 7)
                    .map(|z| (v(pel[0], pel[1], z) + side_c * (u * 1.75 * s + 0.15 * (z_b - z)), dxy))
                    .collect::<Vec<_>>();
                let pts = townsfolk::surface_path(f, &rays, 8.0, 0.0);
                for (a, b) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
                    f.sub(Cone(a, b, 0.09, 0.09), 0.05);
                }
            }
        }
    }
    if emblem {
        // anvil embroidered on the front skirt
        let z_b = dwarf::belt_top(j, cfg.fdm_min(1.15, 1.5)) - 1.0;
        let zc = 0.5 * (z_b + z_hem) + 0.2;
        let Some(q) = f.surface_point(v(pel[0], pel[1], zc), fwd_c.zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit(), 8.0) else {
            return;
        };
        let nq = human::grad(f, q);
        let ma = basis(nq, v(0.0, 0.0, 1.0));
        let anvil = vec![
            (-1.25, 0.55),
            (1.25, 0.55),
            (0.85, 0.2),
            (0.38, 0.12),
            (0.38, -0.38),
            (0.75, -0.75),
            (-0.75, -0.75),
            (-0.38, -0.38),
            (-0.38, 0.12),
            (-0.65, 0.2),
            (-1.25, 0.35),
        ];
        f.add(Plate::new(q + nq * 0.05, ma.0[0], ma.0[1], &anvil, cfg.pick(0.3, 0.45)).rounded(0.06), 0.03);
    }
}

/// Hammer-and-anvil medallion on the breastplate: a domed disc with a rolled rim, a hammer above an anvil
/// in high relief, a bail and a chain of alternating links (a cord on FDM) running up round the neck.
fn holy_symbol(cfg: &Cfg, f: &mut Field, jj: &Joints, c_hint: V3) {
    let (s, rc) = (jj.s, jj.rc);
    let up_c = rc * v(0.0, 0.0, 1.0);
    let side_c = rc * v(1.0, 0.0, 0.0);
    let fwd_xy = (rc * v(0.0, -1.0, 0.0)).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
    let Some(q0) = f.surface_point(c_hint - fwd_xy * 3.0, fwd_xy, 10.0) else {
        return;
    };
    let nq = (fwd_xy * 0.85 + human::grad(f, q0) * 0.15).unit();
    let mh = basis(nq, up_c);
    let (ah, bh) = (mh.0[0], mh.0[1]);
    let r0: f64 = 1.15;
    let td = cfg.pick(0.5, 0.7);
    let dc = q0 + nq * (td / 2.0 + 0.05);
    f.add(Disc(dc, nq.unit(), r0, td / 2.0, 0.15), 0.06);
    f.add(Ring(dc + nq * td * 0.35, nq.unit(), r0 - 0.08, cfg.r_feature(0.15)), 0.03); // rolled rim
    let zf = dc + nq * (td / 2.0);
    let m3 = M3([ah, bh, nq]);
    let te = cfg.pick(0.28, 0.4);
    // hammer: head across the top, handle down to the anvil
    f.add(Cuboid(zf + bh * 0.55 + nq * te / 2.0, v(0.62, 0.22, te / 2.0), 0.06, m3), 0.02);
    f.add(Cuboid(zf + bh * 0.05 + nq * te / 2.0, v(cfg.fdm_min(cfg.r_feature(0.15), 0.25), 0.42, te / 2.0), 0.04, m3), 0.02);
    let anvil = vec![
        (-0.85, -0.28),
        (0.85, -0.28),
        (0.55, -0.48),
        (0.28, -0.52),
        (0.28, -0.78),
        (0.55, -0.98),
        (-0.55, -0.98),
        (-0.28, -0.78),
        (-0.28, -0.52),
        (-0.45, -0.48),
        (-0.85, -0.38),
    ];
    f.add(Plate::new(zf + nq * te / 2.0, ah, bh, &anvil, te).rounded(0.04), 0.02);
    let bail = dc + bh * (r0 + 0.2);
    f.add(Ring(bail, ah.unit(), 0.32, cfg.r_feature(0.13)), 0.03);
    // chain up to the neck on either side
    for sx in [-1.0, 1.0] {
        let a0 = bail + bh * 0.2;
        let a1 = jj.neck + side_c * sx * 1.35 * s - up_c * 0.3;
        let mid = a0.lerp(a1, 0.5) + side_c * sx * 0.6;
        let mut path: Vec<V3> = Vec::new();
        for i in 0..13 {
            let t = i as f64 / 12.0;
            let pp = a0 * (1.0 - t).powi(2) + mid * (2.0 * (1.0 - t) * t) + a1 * (t * t);
            if let Some(qq) = f.surface_point(pp - fwd_xy * 2.5, fwd_xy, 6.0) {
                path.push(qq + human::grad(f, qq) * 0.12);
            }
        }
        if path.len() < 3 {
            continue;
        }
        if cfg.fdm {
            biped::tube(f, &path, &[0.5], 0.04, false);
            continue;
        }
        let l = common::arclen(&path);
        let pitch: f64 = 0.62;
        for (j, u) in common::arange(0.1, l[l.len() - 1], pitch).enumerate() {
            let i = (l.partition_point(|&a| a <= u) as f64 - 1.0).min(path.len() as f64 - 2.0) as usize;
            let tt = (u - l[i]) / (l[i + 1] - l[i]).max(1e-06);
            let c = path[i].lerp(path[i + 1], tt);
            let ax = (path[i + 1] - path[i]).unit();
            let ng = human::grad(f, c);
            let ring_ax = if j % 2 == 0 { ng } else { ax.cross(ng).unit() };
            let ring_ax = (ring_ax - ax * ring_ax.dot(ax)).unit();
            f.add(Ring(c, ring_ax.unit(), 0.36, cfg.r_feature(0.1)), 0.0);
        }
    }
}

/// Wide belt with a large buckle (tongue across the hole), laid on the current surface.
fn wide_belt(cfg: &Cfg, f: &mut Field, j: &Joints) {
    let (s, pel, rp) = (j.s, j.pelvis, j.rp);
    let width = cfg.fdm_min(1.15, 1.5);
    let wc = v(pel[0], pel[1], pel[2] + 1.45 * s);
    let belt = pose::surface_ring(f, wc, rp * v(0.0, 0.12, 1.0), rp * v(0.0, -1.0, 0.0), 48, 0.1, 7.0, None);
    pose::add_strap(f, &belt, wc, width, cfg.fdm_min(0.45, 1.0), true, 0.1, 2.5);
    let ahead = rp * v(0.0, 1.0, 0.0);
    if let Some(front) = belt.iter().copied().min_by(|a, b| a.dot(ahead).total_cmp(&b.dot(ahead))) {
        let nq = human::grad(f, front);
        let uu = v(0.0, 0.0, 1.0).cross(nq).unit();
        let mb = M3([uu, nq.cross(uu), nq]);
        f.add(Cuboid(front + nq * 0.3, v(1.0, 0.85, cfg.fdm_min(0.25, 0.5)), 0.12, mb), 0.05);
        f.sub(Cuboid(front + nq * 0.5, v(0.6, 0.45, 0.25), 0.06, mb), 0.03);
        let (a, b) = (front + nq * 0.35 - uu * 0.7, front + nq * 0.35 + uu * 0.7);
        f.add(Cone(a, b, cfg.r_feature(0.14), cfg.r_feature(0.14)), 0.03);
    }
}

/// Closed prayer book lying on the flagstones: boards, a page block, a strap and a clasp.
fn prayer_book(cfg: &Cfg, f: &mut Field, c: (f64, f64), ang: f64, h: f64) {
    let m = basis(v(0.0, 0.0, 1.0), v(ang.cos(), ang.sin(), 0.0)); // columns: side, fwd, up
    let (a, b, u) = (m.0[0], m.0[1], m.0[2]);
    let c = v(c.0, c.1, h);
    let tb = cfg.pick(0.28, 0.45);
    let hp = cfg.pick(0.42, 0.5);
    f.add(Cuboid(c + u * (tb / 2.0), v(1.55, 1.12, tb / 2.0), 0.08, m), 0.08); // lower board
    f.add(Cuboid(c + u * (tb + hp / 2.0) + a * 0.02, v(1.45, 1.02, hp / 2.0), 0.04, m), 0.02); // page block
    f.add(Cuboid(c + u * (1.5 * tb + hp), v(1.55, 1.12, tb / 2.0), 0.08, m), 0.04); // upper board
    f.add(
        Cone(
            c - a * 1.55 - b * 1.12 + u * (tb + hp / 2.0),
            c - a * 1.55 + b * 1.12 + u * (tb + hp / 2.0),
            tb + hp / 2.0,
            tb + hp / 2.0,
        ),
        0.06,
    ); // rounded spine
    if !cfg.fdm {
        for z in linspace(tb + 0.1, tb + hp - 0.1, 3) {
            // page lines on the fore-edge
            f.sub(Cuboid(c + a * 1.47 + u * z, v(0.06, 0.95, 0.025), 0.01, m), 0.0);
        }
    }
    f.add(Cuboid(c + a * 1.35 + u * (tb + hp / 2.0), v(0.32, 0.3, tb + hp / 2.0 + 0.06), 0.06, m), 0.03); // clasp
    if !cfg.fdm {
        f.add(Cuboid(c + u * (2.0 * tb + hp) - a * 0.2, v(0.5, 0.5, 0.06), 0.03, m), 0.03); // cross on the cover
        f.add(Cuboid(c + u * (2.0 * tb + hp) - a * 0.2, v(0.16, 0.85, 0.06), 0.03, m), 0.03);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 22;
    let dd = DIAM;
    let (_, hh, r_top) = base_dims(dd);
    let h = cfg.vox(0.125);
    let (p, g) = pose(hh);
    let jj = p.solve();
    let s = jj.s;
    let (hs, rc) = (jj.hs, jj.rc);
    let pel = jj.pelvis;
    let up_c = rc * v(0.0, 0.0, 1.0);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    let (mut ops, mut det) = (vec![], vec![]);
    ops.extend(pose::torso(&jj, 0.6, 1.3));
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jj, sx, 1.2, false));
        ops.extend(pose::leg(&jj, sx, 1.1));
        let (b, d) = pose::boot_ops(&jj, sx, true, 0.55, g);
        ops.extend(b);
        det.extend(d);
    }
    let (hb, hd) = bandit::head_ops(cfg, &jj, false, false, 1.15, 0.8, true);
    let pp = |q: V3| jj.on_head(q);
    let cap = dwarf::skull_cap(cfg, &jj);
    let guards = [-1.0, 1.0].map(|sx| dwarf::cheek_guard(cfg, &jj, sx, -1.9));
    let horns = {
        let mut all: Vec<Op> = horn_ops(cfg, &pp, -1.0);
        all.extend(horn_ops(cfg, &pp, 1.0));
        all
    };
    let zt = pel[2] + 1.0 * s;
    let hauberk = Gown::new(
        Dress {
            c: v(pel[0], pel[1] + 0.05, 0.0),
            rx: 3.5 * s,
            ry: 2.7 * s,
            z_top: zt,
            z_bot: jj.knee[1.0][2] + 0.6,
            flare: 0.2,
            folds: (0.12, 12.0),
            hem_amp: 0.12,
            bead: cfg.pick(0.3, 0.55),
            back_bulge: 0.0,
        },
        0.0,
        seed,
        0.0,
        (0.0, 0.0),
    );
    let (rh, lh) = (jj.hand[-1.0], jj.hand[1.0]);
    let (fb_r, fd_r) = pose::fist(cfg, rh, MACE_UP, v(-0.75, 0.0, -0.3), s * 1.05);
    let sh_n = v(0.3, -1.0, 0.05).unit();
    let (fb_l, fd_l) = pose::fist(cfg, lh, v(0.05, 0.1, 1.0), sh_n.cross(v(0.0, 0.0, 1.0)).unit() * -1.0, s * 1.05);
    let (los, his) = townsfolk::bounds(&[&ops, &det, &hb, &hd, &cap, &horns, &guards, &fb_r, &fb_l], &[&hauberk]);
    let (mut lo, mut hi) = ((los) - V3::splat(1.4), (his) + V3::splat(1.4));
    lo[0] = lo[0].min(-r_top);
    lo[1] = lo[1].min(-r_top);
    hi[0] = hi[0].max(r_top);
    hi[1] = hi[1].max(r_top);
    lo[2] = lo[2].max(hh - 1.0);
    hi[2] = hi[2].max(rh[2] + H_HI + 4.5).max(hh + CROWN + 6.0);
    let mut f = Field::new(lo, hi, h);
    townsfolk::apply_padded(&mut f, &ops, 2.5);
    f.apply_each(&det);
    for sx in [-1.0, 1.0] {
        dwarf::heavy_boot(cfg, &mut f, &jj, sx, g);
        dwarf::greaves(cfg, &mut f, &jj, sx);
    }
    let (pitch, amp) = (cfg.pick(0.82, 1.3), cfg.pick(0.075, 0.11));
    // mail sleeves (upper arm below the pauldron)
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (jj.sh[sx], jj.elbow[sx], jj.wrist[sx]);
        for (a, b) in [(sh, el), (el, wr)] {
            let ax = (b - a).unit();
            let part = move |x: V3| {
                let q = x - a;
                let tt = q.dot(ax) / (b - a).len();
                let perp = (q - ax * q.dot(ax)).len();
                (tt > (if a == sh { 0.5 } else { 0.05 }) && tt < 1.1) && perp < 1.8 * s
            };
            garb::mail(&mut f, part, a, ax, if sx < 0.0 { -up_c } else { up_c }, pitch, amp);
        }
    }
    // hauberk skirt with mail
    f.add(&hauberk, 0.3);
    let zb = hauberk.z_bot;
    let skirt_mail = move |x: V3| x[2] < zt - 0.2 && x[2] > zb - 0.6 && (x[0] - pel[0]).hypot(x[1] - pel[1]) < 6.5;
    garb::mail(&mut f, skirt_mail, v(pel[0], pel[1], 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0), pitch, amp);
    // mail over the shoulders and round the neck (the cuirass covers the rest)
    let cc = jj.chest;
    let neck_z = jj.neck[2];
    let over = move |x: V3| x[2] > cc[2] + 1.0 * s && x[2] < neck_z + 0.6 && (x - cc).len() < 6.5 * s;
    garb::mail(&mut f, over, cc, up_c, fwd_c, pitch, amp);
    garb::cloth_noise(&mut f, seed, 0.03, 1.3, &[(jj.head, 3.8 * hs), (rh, 2.0), (lh, 2.0)]);
    // cuirass, then the tabard over it, then the belt
    let z_neck_edge = cuirass(cfg, &mut f, &jj);
    tabard(cfg, &mut f, &jj, z_neck_edge - 0.35, hauberk.z_bot + 1.0, true);
    let bw = cfg.fdm_min(1.15, 1.5);
    let z_belt = dwarf::belt_top(&jj, bw);
    wide_belt(cfg, &mut f, &jj);
    // pauldrons and gauntlets
    for sx in [-1.0, 1.0] {
        let (sh, el) = (jj.sh[sx], jj.elbow[sx]);
        let ax = (el - sh).unit();
        let out = (rc * v(sx * 1.0, 0.0, 0.45)).unit();
        let dc = sh + out * 0.35 * s + up_c * 0.3;
        f.add(Ellipsoid(dc, v(2.0, 2.05, 1.3) * s, basis(out, fwd_c)), 0.12);
        f.add(Ring(dc + out * 0.55 * s, out.unit(), 1.92 * s, cfg.r_feature(0.24)), 0.06);
        for kk in 0..3 {
            let c0 = sh + ax * (1.05 + 0.68 * kk as f64) * s + out * 0.15;
            let rr = (1.62 - 0.1 * kk as f64) * s * 1.1;
            let half = Plane(c0, (-(out - ax * out.dot(ax)).unit()).unit()); // keep only the outer half of the arm
            f.add(Inter(Cone(c0 - ax * 0.32, c0 + ax * 0.36, rr + 0.08, rr + 0.02), &half, 0.0), 0.12);
            f.add(Inter(Ring(c0 + ax * 0.33, ax.unit(), rr - 0.03, cfg.r_feature(0.12)), &half, 0.0), 0.12);
            if kk == 0 {
                if let Some(q) = f.surface_point(c0, out, 3.0) {
                    f.add(Sphere(q, cfg.r_feature(0.2)), 0.03);
                }
            }
        }
    }
    for sx in [-1.0, 1.0] {
        let (el, wr) = (jj.elbow[sx], jj.wrist[sx]);
        let axf = (wr - el).unit();
        f.add(Cone(wr - axf * 1.15, wr + axf * 0.2, 1.3 * s, 0.9 * s), 0.08);
        f.add(Ring(wr - axf * 1.1, axf.unit(), 1.26 * s, cfg.r_feature(0.16)), 0.03);
    }
    // head: naturalistic dwarven face, helm, beard with plaits
    townsfolk::apply_padded(&mut f, &hb, 0.5);
    townsfolk::apply_padded(&mut f, &hd, 0.5);
    dwarf::face_features(cfg, &mut f, &jj);
    f.apply_each(&cap);
    helm_frame(cfg, &mut f, &jj, &pp);
    f.apply_each(&guards);
    f.apply_each(&horns);
    beard_and_plaits(cfg, &mut f, &jj, &pp, z_belt + 0.15, 2.25 * s, seed);
    // holy symbol below the beard's point, between the plaits
    let z_bt = pp(v(0.0, -1.8, -4.7))[2]; // lowest point of the beard
    let zc = (z_bt - 1.6).min(cc[2] + 0.5).max(z_belt + 1.4);
    let symbol_z = ((zc - hh) * 100.0).round_ties_even() / 100.0;
    holy_symbol(cfg, &mut f, &jj, v(cc[0], cc[1], zc));
    // mace, raised upright beside the right shoulder
    let up = MACE_UP;
    let rhh = cfg.r_haft(0.45);
    f.add(Cone(rh - up * H_LO, rh + up * H_HI, rhh, rhh), 0.05);
    pose::grip_wrap(&mut f, rh + up * 0.2, up, 2.6, rhh, 5.0, s);
    f.add(Sphere(rh - up * H_LO, 0.6), 0.05); // pommel
    f.add(Ring(rh - up * (H_LO - 0.45), up.unit(), rhh + 0.1, cfg.r_feature(0.16)), 0.04); // pommel collar
    let top = rh + up * H_HI;
    f.add(Cone(top - up * 0.3, top + up * 2.4, 0.62, 0.55), 0.06); // core
    f.add(Ring(top - up * 0.15, up.unit(), 0.68, cfg.r_feature(0.22)), 0.05); // lower collar
    f.add(Ring(top + up * 2.35, up.unit(), 0.6, cfg.r_feature(0.18)), 0.05); // upper collar
    let ub = up.cross(v(0.0, -1.0, 0.0)).unit();
    let vb = up.cross(ub);
    let ft = cfg.pick(0.62, 1.0);
    for a in common::arange(0.0, 360.0, 60.0).map(|t| (t + 15.0).to_radians()) {
        let d = ub * a.cos() + vb * a.sin();
        f.add(
            Plate::new(top, d, up, &[(0.2, 0.15), (1.15, 0.55), (1.25, 1.45), (1.05, 2.0), (0.2, 2.25)], ft).rounded(0.1),
            0.05,
        );
    }
    f.add(Cone(top + up * 2.4, top + up * 3.1, 0.42, cfg.r_feature(0.18)), 0.06); // top spike
    let mace_top = (top + up * 3.1)[2] - hh;
    f.apply_each(&fb_r);
    f.apply_each(&fd_r);
    // shield on the left forearm
    let (el, wr) = (jj.elbow[1.0], jj.wrist[1.0]);
    let fa = el.lerp(wr, 0.6);
    let sc_c = fa + sh_n * (0.95 * s + cfg.pick(0.9, 1.25) / 2.0 - 0.1) + v(1.8, 0.0, -0.3);
    heater_shield(cfg, &mut f, sc_c, sh_n, v(0.0, 0.0, 1.0));
    f.apply_each(&fb_l);
    f.apply_each(&fd_l);
    // gauntlet lames over the backs of the hands
    for (hand, bk) in [(rh, v(-0.75, 0.0, -0.3)), (lh, sh_n.cross(v(0.0, 0.0, 1.0)).unit() * -1.0)] {
        let bkn = bk.unit();
        for j in 0..3 {
            let Some(q) = f.surface_point(hand - bkn * 0.3, bkn, 3.0) else { continue };
            let ax2 = (jj.wrist[if hand == lh { 1.0 } else { -1.0 }] - hand).unit();
            let m = basis(bkn, ax2);
            f.add(
                Ellipsoid(
                    q + ax2 * (0.35 + 0.42 * j as f64) * s + bkn * 0.05,
                    v(0.75, 0.24, 0.3) * s,
                    M3([m.0[0], m.0[2], m.0[1]]),
                ),
                0.06,
            );
        }
    }
    // base: a prayer book on the flagstones behind his right heel
    prayer_book(cfg, &mut f, (-6.6, 4.6), (-35.0_f64).to_radians(), hh);
    f.map(|w, dist| dist.max(hh - 0.6 - w[2]));
    let m_body = f.to_solid()?;
    let crown = jj.crown[2] - hh;
    let base = textured_base(dd, Style::Flagstone, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", crown), ("mace_top", mace_top), ("symbol_z", symbol_z)])
}
