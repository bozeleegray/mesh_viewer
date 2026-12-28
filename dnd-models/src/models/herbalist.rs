//! Herbalist (#48), Medium, 25 mm base: a gnome herbalist standing with a woven basket of herbs and
//! mushrooms hanging from her left hand and a fresh-picked herb bundle held up in her right.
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
use crate::kits::common;
use crate::kits::garb;
use crate::kits::garb::Dress;
use crate::kits::garb::Gown;
use crate::kits::limbs::FlatCone;
use crate::kits::place::Union;
use crate::kits::pose;
use crate::kits::pose::Joints;
use crate::kits::pose::Pose;
use crate::kits::pose::Sides;
use crate::kits::prims::Inter;
use crate::kits::prims::Plane;
use crate::kits::townsfolk;
use crate::rng::Rng;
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
const CROWN: f64 = 18.9;
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    crown: f64,
    top: f64,
}

fn pose(h: f64) -> (Pose, f64) {
    let s: f64 = 0.6;
    let g = h - 0.15;
    let za = g + 1.35 * s;
    let mut p = Pose {
        scale: s,
        head_scale: 1.0 / s * 1.02,
        pelvis: v(0.0, 0.3, 0.0),
        pelvis_rot: v(0.0, 0.0, 6.0),
        chest_rot: v(-4.0, 0.0, -4.0),
        head_rot: v(-6.0, 8.0, 10.0),
        ankle: Sides(v(-1.2, 0.7, za), v(1.25, -0.2, za)),
        toe: Sides(v(-0.35, -1.0, 0.0), v(0.45, -1.0, 0.0)),
        knee_pole: Sides(v(-0.2, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        hand: Sides(v(-1.35, -3.3, h + 10.2), v(3.55, -0.7, h + 6.7)),
        elbow_pole: Sides(v(-1.0, 0.5, -0.8), v(1.0, 0.4, -0.5)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(0.0, 0.3, h + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p, g)
}

/// Gnome face additions: bulbous nose, full cheeks, crow's feet, a smile; spectacles.
fn face_ops(cfg: &Cfg, j: &Joints, p: &dyn Fn(V3) -> V3) -> (Vec<Op>, Vec<Op>, Vec<Op>) {
    let (s, rr) = (j.hs, j.rh);
    let e = |q: V3, r: V3| Ellipsoid(p(q), r * s, rr);
    // big nose bulb
    // nose bridge
    let mut ops =
        vec![add(Sphere(p(v(0.0, -2.72, -0.72)), 0.62 * s), 0.3), add(e(v(0.0, -2.5, -0.25), v(0.36, 0.4, 0.55)), 0.25)];
    let mut det: Vec<Op> = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.push(add(Sphere(p(v(sx * 1.05, -1.95, -0.95)), 0.62 * s), 0.45)); // full cheeks
        det.push(add(Sphere(p(v(sx * 0.42, -2.62, -0.95)), 0.28 * s), 0.12)); // nostril wings
        for a in [-25.0_f64, 0.0, 25.0] {
            // crow's feet
            let d = v(sx * a.to_radians().cos(), 0.25, a.to_radians().sin());
            let p0 = v(sx * 1.02, -2.0, -0.05);
            det.push(sub(Cone(p(p0), p(p0 + d * 0.45), 0.05 * s, 0.05 * s), 0.03));
        }
        det.push(sub(Cone(p(v(sx * 0.55, -2.45, -0.75)), p(v(sx * 0.82, -2.2, -1.45)), 0.065 * s, 0.065 * s), 0.03)); // laugh lines
    }
    // smile: a curved mouth line with upturned corners
    let pts = linspace(-0.62, 0.62, 7).map(|x| p(v(x, -2.3 + 0.12 * x * x, -1.62 + 0.18 * x * x))).collect::<Vec<_>>();
    for (a, b) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
        det.push(sub(Cone(a, b, 0.075 * s, 0.075 * s), 0.04));
    }
    // spectacles: two round rims with lenses, a bridge, and temple arms to the ears
    let fwd = rr * v(0.0, -1.0, 0.0);
    let mut spec: Vec<Op> = Vec::new();
    for sx in [-1.0, 1.0] {
        let c = p(v(sx * 0.68, -2.55, 0.0));
        spec.push(add(Ring(c, fwd.unit(), 0.42 * s, cfg.r_feature(0.11 * s)), 0.04));
        spec.push(add(
            Cone(
                c + rr * v(sx * 0.44, 0.0, 0.05) * s,
                p(v(sx * 1.95, -0.4, 0.05)),
                cfg.r_feature(0.1 * s),
                cfg.r_feature(0.1 * s),
            ),
            0.05,
        ));
    }
    spec.push(add(Cone(p(v(-0.2, -2.6, 0.1)), p(v(0.2, -2.6, 0.1)), cfg.r_feature(0.1 * s), cfg.r_feature(0.1 * s)), 0.04)); // bridge
    (ops, det, spec)
}

/// Headscarf over the cranium, edge across the forehead, knotted at the nape with two tails.
fn scarf_ops(cfg: &Cfg, jj: &Joints, p: &dyn Fn(V3) -> V3) -> (Vec<Op>, Vec<Op>) {
    let (s, rr) = (jj.hs, jj.rh);
    let e = |q: V3, r: V3| Ellipsoid(p(q), r * s, rr);
    let up = rr * v(0.0, 0.0, 1.0);
    let fwd = rr * v(0.0, -1.0, 0.0);
    let shell = Union(
        vec![Box::new(e(v(0.0, 0.3, 0.3), v(2.18, 2.48, 2.42))), Box::new(e(v(0.0, 1.4, -1.1), v(1.7, 1.3, 1.25)))],
        0.5 * s,
    );
    let front = Plane(p(v(0.0, -1.25, 0.6)), (fwd * 0.75 + up * 0.66).unit()); // hairline over the forehead
    let bottom = Plane(p(v(0.0, 0.0, -0.75)), (-up + fwd * 0.42).unit()); // lower edge: above the ears, down at the nape
    let sc = Inter(Inter(shell, front, 0.15 * s), bottom, 0.15 * s);
    let mut ops = vec![add(sc, 0.12)];
    let mut det: Vec<Op> = Vec::new();
    // rolled front edge
    let mut pts: Vec<V3> = Vec::new();
    for a in linspace(-1.25, 1.25, 11) {
        pts.push(p(v(a.sin() * 2.18, -1.35 * a.cos() + 0.55 * (1.0 - a.cos()) + 0.1, 0.55 + 1.05 * (1.0 - a.cos()) - 0.25)));
    }
    ops.extend(townsfolk::tube_ops(&pts, &[cfg.r_feature(0.24 * s)], 0.12));
    // folds gathered toward the knot
    let knot = p(v(0.0, 2.35, -1.25));
    for a in [-55.0_f64, -25.0, 0.0, 25.0, 55.0] {
        let r = a.to_radians();
        let p0 = p(v(r.sin() * 1.7, -0.6, 1.9 * r.cos()));
        det.push(sub(Cone(p0, knot + (p0 - knot) * 0.25, 0.12 * s, 0.07 * s), 0.08));
    }
    ops.push(add(Sphere(knot, 0.6 * s), 0.2)); // knot
    for sx in [-1.0, 1.0] {
        ops.push(add(Sphere(knot + rr * v(sx * 0.55, 0.05, 0.0) * s, 0.42 * s), 0.12)); // knot ears
        let base = knot + rr * v(sx * 0.3, 0.15, -0.3) * s;
        let tip = base + rr * v(sx * 0.9, 0.55, -2.6) * s;
        ops.push(add(
            FlatCone::new(base, tip, 0.6 * s, cfg.pick(0.32 * s, 0.5), cfg.pick(0.62, 1.05), rr * v(1.0, 0.0, 0.0)).rounded(0.25),
            0.15,
        ));
    }
    // wisps of hair at the temples, below the scarf
    for sx in [-1.0, 1.0] {
        for j in 0..3 {
            let a = p(v(sx * (1.85 - 0.12 * j as f64), -0.9 + 0.35 * j as f64, -0.2));
            let b = p(v(sx * (2.0 - 0.1 * j as f64), -1.15 + 0.3 * j as f64, -1.05));
            ops.push(add(Cone(a, b, cfg.r_feature(0.2 * s), cfg.r_feature(0.14 * s)), 0.06));
        }
    }
    (ops, det)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 48;
    let mut st = State::default();
    let dd = DIAM;
    let (_r_b, hh, _r_top_) = base_dims(dd);
    let h = cfg.vox(0.07);
    let (p, g) = pose(hh);
    let j = p.solve();
    let s = j.s;
    let hs = j.hs;
    let (mut ops, mut det) = (vec![], vec![]);
    ops.extend(pose::torso(&j, 0.0, 1.05));
    let rc = j.rc;
    let pc = |q: V3| j.chest + rc * (q * s);
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(pc(v(sx * 1.4, -1.45, 0.2)), v(1.35, 1.0, 1.15) * s, rc), 0.6)); // bust
        ops.extend(pose::arm(&j, sx, 1.25, false));
        ops.push(add(Ellipsoid(j.sh[sx] + rc * v(sx * 0.2, 0.0, 0.1), v(1.45, 1.35, 1.3) * s, rc), 0.5)); // puffed sleeve
        ops.extend(pose::leg(&j, sx, 1.08));
        let (b, d) = pose::boot_ops(&j, sx, false, 0.2, g);
        ops.extend(b);
        det.extend(d);
    }
    let (hb, hd) = pose::head(cfg, &j, true, true, 1.08, false);
    let pp = |q: V3| j.on_head(q);
    ops.extend(hb);
    det.extend(hd);
    let (fo, fd, spec) = face_ops(cfg, &j, &pp);
    let (so, sd) = scarf_ops(cfg, &j, &pp);
    // dress and apron
    let pel = j.pelvis;
    let rp = j.rp;
    let waist = pel + rp * (v(0.0, 0.0, 1.4) * s);
    let dress = Gown::new(
        Dress {
            c: v(pel[0], pel[1] - 0.1, 0.0),
            rx: 3.05 * s,
            ry: 2.45 * s,
            z_top: waist[2],
            z_bot: g - 0.25,
            flare: 0.24,
            folds: (0.16, 11.0),
            hem_amp: 0.12,
            bead: 0.2,
            back_bulge: 0.4,
        },
        0.0,
        seed,
        0.0,
        (0.0, 0.0),
    );
    let apron = vec![garb::apron_ops(&dress, 1.75, waist[2] - 0.2, g + 1.2, pel[1] - 1.0, cfg.fdm_min(0.4, 0.5), 0.06)];
    // hands, basket and herb bundle
    let lh = j.hand[1.0];
    let (fb_l, fd_l) = pose::fist(cfg, lh, v(0.0, -1.0, 0.0), v(1.0, 0.1, 0.25), s * 1.1);
    let b_top_h = lh - v(0.0, 0.0, 0.35);
    let bh: f64 = 3.3;
    let r_top: f64 = 2.15;
    let basket_bottom = v(lh[0] + 0.25, lh[1], g + 0.15);
    let _handle_h = (b_top_h[2] - (basket_bottom[2] + bh)) / (r_top * 1.1);
    let (mut basket, rim) =
        townsfolk::basket_ops(cfg, basket_bottom, v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0), r_top, 1.6, bh, 0.75, false);
    // handle arching from the rim up through the fist
    let hbhb = v(0.0, 1.0, 0.0);
    let mut pts: Vec<V3> = Vec::new();
    for a in linspace(0.0, PI, 15) {
        pts.push(rim + hbhb * a.cos() * (r_top - 0.35) + v(0.0, 0.0, 1.0) * a.sin() * (b_top_h[2] - rim[2]));
    }
    basket.extend(townsfolk::tube_ops(&pts, &[cfg.r_haft(0.42)], 0.08));
    for (i, a) in linspace(0.15, PI - 0.15, 13).enumerate() {
        let q = rim + hbhb * a.cos() * (r_top - 0.35) + v(0.0, 0.0, 1.0) * a.sin() * (b_top_h[2] - rim[2]);
        basket.push(add(Sphere(q + v(0.24 * (if i % 2 != 0 { 1.0 } else { -1.0 }), 0.0, 0.0), cfg.r_feature(0.3)), 0.05));
    }
    // contents: a mound of leaves, three mushrooms, herb sprigs
    let mut rng = Rng::new(seed);
    let mut contents = vec![add(Ellipsoid(rim - v(0.0, 0.0, 0.35), v(1.75, 1.75, 0.75), M3::ID), 0.2)];
    for _i in 0..9 {
        let a = rng.uniform(0.0, 2.0 * PI);
        let r = rng.uniform(0.3, 1.4);
        let c = rim + v(a.cos() * r, a.sin() * r, 0.25);
        let d = (v(a.cos(), a.sin(), 0.6) + rng.normal3(0.0, 0.2)).unit();
        contents.push(add(Ellipsoid(c + d * 0.4, v(0.55, 0.4, 0.95), basis(d, v(0.0, 0.0, 1.0))), 0.15));
    }
    for (dx, dy, cap, stst) in [(0.6, -0.5, 0.85, 1.0), (-0.5, 0.2, 0.7, 0.8), (0.2, 0.8, 0.6, 0.9)] {
        contents.extend(townsfolk::mushroom_ops(cfg, rim + v(dx, dy, -0.1), v(dx * 0.3, dy * 0.3, 1.0), 1.0, cap, stst));
    }
    contents.extend(townsfolk::herb_bundle_ops(
        cfg,
        rim + v(-0.6, -0.6, -0.2),
        v(-0.5, -0.6, 1.0).unit(),
        0.75,
        5,
        2.2,
        seed + 3,
        0.45,
        true,
    ));
    let rh = j.hand[-1.0];
    let r_ax = v(0.05, -0.25, 1.0).unit();
    let (fb_r, fd_r) = pose::fist(cfg, rh, r_ax, v(-0.7, 0.6, 0.0), s * 1.1);
    let mut bundle = townsfolk::herb_bundle_ops(cfg, rh + r_ax * 0.3, r_ax, 0.9, 8, 3.0, seed + 5, 1.1, true);
    bundle.push(add(Cone(rh - r_ax * 0.4, rh - r_ax * 1.3 + v(0.1, 0.0, 0.0), cfg.r_haft(0.3), cfg.r_haft(0.3)), 0.05)); // stems below the fist
    // base dressing: mushroom cluster and a fallen leaf
    let mut base_d: Vec<Op> = Vec::new();
    for (x, y, cap, stst) in [(-6.8, 2.8, 0.9, 1.2), (-7.6, 1.9, 0.65, 0.8), (-6.1, 3.7, 0.55, 0.7)] {
        base_d.extend(townsfolk::mushroom_ops(cfg, v(x, y, hh - 0.1), v(0.1 * (x + 6.8), 0.1, 1.0), 1.0, cap, stst));
    }
    let lf = v(4.8, -6.6, hh + 0.2);
    base_d.push(add(Ellipsoid(lf, v(1.6, 0.9, 0.35), basis(v(0.0, 0.0, 1.0), v(0.6, -0.8, 0.0))), 0.15));
    base_d.push(sub(Cone(lf + v(-1.0, 0.75, 0.4), lf + v(1.0, -0.75, 0.4), 0.1, 0.1), 0.05));
    let flower = flower_ops(&pp, &j);
    contents.extend(basket_extras(cfg, rim));
    base_d.extend(base_extras(cfg, hh));
    let (los, his) = townsfolk::bounds(
        &[&ops, &det, &fo, &fd, &spec, &so, &sd, &apron, &fb_l, &fb_r, &basket, &contents, &bundle, &base_d, &flower],
        &[&dress],
    );
    let (mut lo, hi) = ((los) - V3::splat(1.0), (his) + V3::splat(1.0));
    lo[2] = lo[2].max(hh - 1.0);
    let mut f = Field::new(lo, hi, h);
    townsfolk::apply_padded(&mut f, &ops, 2.0);
    f.add(&dress, 0.5);
    garb::cloth_noise(&mut f, seed, 0.04, 1.1, &[(j.head, 2.9 * hs), (lh, 1.0), (rh, 1.0)]);
    f.apply_each(&fo);
    f.apply_each(&det);
    f.apply_each(&fd);
    f.apply_each(&so);
    f.apply_each(&sd);
    f.apply_each(&spec);
    f.apply_each(&flower);
    scarf_embroidery(&mut f, &j, &pp)?;
    f.apply_each(&apron);
    dress_details(cfg, &mut f, &j, &dress, seed)?;
    herbalist_extras(cfg, &mut f, &j, &pp)?;
    f.apply_each(&fb_l);
    f.apply_each(&fd_l);
    f.apply_each(&fb_r);
    f.apply_each(&fd_r);
    f.apply_each(&basket);
    f.apply_each(&contents);
    f.apply_each(&bundle);
    f.apply_each(&base_d);
    f.map(|w, dist| dist.max(hh - 0.6 - w[2]));
    let m_body = f.to_solid()?;
    st.crown = j.crown[2] - hh;
    let top = f.surface_point(j.head, v(0.0, 0.0, 1.0), 40.0).ok_or("no surface here")?;
    st.top = top[2] - hh;
    let base = textured_base(dd, Style::Earth, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", st.crown), ("top", st.top)])
}

fn dress_details(cfg: &Cfg, f: &mut Field, j: &Joints, _dress: &dyn Prim, seed: u64) -> Result<()> {
    let s = j.s;
    let (rc, rp) = (j.rc, j.rp);
    let up_c = rc * v(0.0, 0.0, 1.0);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    // apron string round the waist, bow at the back
    let wc = j.pelvis + rp * (v(0.0, 0.0, 1.45) * s);
    let ring = pose::surface_ring(f, wc, rp * v(0.0, 0.0, 1.0), rp * v(0.0, -1.0, 0.0), 36, 0.06, 12.0, None);
    pose::add_strap(f, &ring, wc, cfg.fdm_min(0.7, 1.15), cfg.fdm_min(0.55, 1.0), true, 0.1, 2.5);
    let back = f.surface_point(wc, rp * v(0.0, 1.0, 0.0), 6.0).ok_or("no surface here")?;
    let bk = rp * v(0.0, 1.0, 0.0);
    f.add(Sphere(back + bk * 0.25, 0.4), 0.1);
    for sx in [-1.0, 1.0] {
        let sd = rp * v(sx, 0.0, 0.0);
        f.add(Ring(back + bk * 0.25 + sd * 0.75 + v(0.0, 0.0, 0.12), bk.unit(), 0.45, cfg.r_feature(0.2)), 0.06); // bow loops
        f.add(
            Cone(back + bk * 0.3, back + bk * 0.3 + sd * 0.6 - v(0.0, 0.0, 2.2), cfg.r_feature(0.32), cfg.r_feature(0.3)),
            0.12,
        ); // tails
    }
    // apron pocket with a stitched edge, and the apron's top hem
    let mut q =
        f.surface_point(wc - v(0.0, 0.0, 2.1) + rp * v(-0.75, 0.0, 0.0), rp * v(0.0, -1.0, 0.0), 6.0).ok_or("no surface here")?;
    let fp = rp * v(0.0, -1.0, 0.0);
    let m = M3([0, 1, 2].map(|i| basis(fp, v(0.0, 0.0, 1.0)).0[[0, 2, 1][i]]));
    f.add(Cuboid(q + fp * 0.05, v(0.75, cfg.fdm_min(0.2, 0.5), 0.62), 0.15, m), 0.06);
    f.sub(Cone(q + fp * 0.25 + v(-0.6, 0.0, 0.55), q + fp * 0.25 + v(0.6, 0.0, 0.55), 0.07, 0.07), 0.03);
    // dried-herb bundles hanging from the apron string (front left, right hip, back right)
    for (i, ang) in [40.0_f64, -80.0, -140.0].into_iter().enumerate() {
        let a = ang.to_radians();
        let d = rp * v(a.sin(), -a.cos(), 0.0);
        q = f.surface_point(wc, d, 8.0).ok_or("no surface here")?;
        f.apply_each(&townsfolk::herb_bundle_ops(
            cfg,
            q + d * 0.35,
            (v(0.0, 0.0, -1.0) + d * 0.35).unit(),
            0.7,
            5,
            2.4,
            (seed as usize + 20 + i) as u64,
            0.45,
            true,
        ));
    }
    // laced bodice front
    let mut pts: Vec<V3> = Vec::new();
    for z in [-1.8, -1.0, -0.2, 0.6] {
        q = f.surface_point(j.chest + rc * (v(0.0, 0.0, z) * s), fwd_c, 6.0).ok_or("no surface here")?;
        pts.push(q);
    }
    for (aa, b) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
        let sd = rc * v(0.35, 0.0, 0.0);
        f.add(Cone(aa - sd, b + sd, cfg.r_feature(0.1), cfg.r_feature(0.1)), 0.03);
        f.add(Cone(aa + sd, b - sd, cfg.r_feature(0.1), cfg.r_feature(0.1)), 0.03);
    }
    // neckline: a rolled collar
    let collar = pose::surface_ring(f, j.neck - up_c * 0.35 * s, up_c, fwd_c, 28, 0.0, 4.0, None);
    for (aa, b) in collar.iter().copied().zip(collar.iter().copied().cycle().skip(1)) {
        f.add(Cone(aa, b, cfg.r_feature(0.24), cfg.r_feature(0.24)), 0.12);
    }
    // rolled cuffs at the wrists
    for sx in [-1.0, 1.0] {
        let (el, wr) = (j.elbow[sx], j.wrist[sx]);
        let ax = (wr - el).unit();
        f.add(Ring(wr - ax * 0.25, ax.unit(), 0.62, cfg.r_feature(0.3)), 0.1);
    }
    Ok(())
}

/// Daisy tucked into the headscarf above the left ear: a ring of round petals, a domed centre,
/// two leaves.
fn flower_ops(p: &dyn Fn(V3) -> V3, j: &Joints) -> Vec<Op> {
    let (r, _hs) = (j.rh, j.hs);
    let c = p(v(1.95, -0.55, 0.85));
    let n = (r * v(0.85, -0.35, 0.4)).unit();
    let u = n.cross(v(0.0, 0.0, 1.0)).unit();
    let vv = n.cross(u);
    let mut ops: Vec<Op> = Vec::new();
    for i in 0..7 {
        let a = 2.0 * PI * i as f64 / 7.0;
        ops.push(add(
            Ellipsoid(c + (u * a.cos() + vv * a.sin()) * 0.5, v(0.34, 0.3, 0.3), basis(n, u * a.cos() + vv * a.sin())),
            0.08,
        ));
    }
    ops.push(add(Sphere(c + n * 0.2, 0.34), 0.08)); // centre
    for sg in [-1.0, 1.0] {
        let lc = c + u * sg * 0.75 - vv * 0.55 - n * 0.15;
        ops.push(add(Ellipsoid(lc, v(0.32, 0.32, 0.62), basis((u * sg - vv * 0.8).unit(), n)), 0.1));
    }
    ops
}

/// Embroidered rosettes on the headscarf: five petal dents round a centre dot.
fn scarf_embroidery(f: &mut Field, j: &Joints, _p: &dyn Fn(V3) -> V3) -> Result<()> {
    let (r, hc) = (j.rh, j.head);
    for (el, az) in [
        (25.0_f64, 70.0_f64),
        (25.0, 115.0),
        (25.0, 160.0),
        (25.0, -70.0),
        (25.0, -115.0),
        (25.0, -160.0),
        (55.0, 90.0),
        (55.0, 140.0),
        (55.0, -90.0),
        (55.0, -140.0),
        (55.0, 180.0),
        (80.0, 0.0),
    ] {
        let (e, a) = (el.to_radians(), az.to_radians());
        let loc = v(a.sin() * e.cos(), -a.cos() * e.cos(), e.sin());
        let dr = r * loc;
        let q = f.surface_point(hc, dr, 5.0).ok_or("no surface here")?;
        let n = dr.unit();
        let u = (n.cross(r * v(0.0, 0.0, 1.0)) + V3::splat(1e-06)).unit();
        let vv = n.cross(u);
        f.sub(Sphere(q, 0.08), 0.02);
        for i in 0..5 {
            let b = 2.0 * PI * i as f64 / 5.0;
            f.sub(Sphere(q + (u * b.cos() + vv * b.sin()) * 0.24, 0.09), 0.02);
        }
    }
    Ok(())
}

/// Points down the middle of the back from the scarf knot to above the apron bow.
fn plait_path(f: &Field, j: &Joints, p: &dyn Fn(V3) -> V3) -> Result<Vec<V3>> {
    let rc = j.rc;
    let bk = rc * v(0.0, 1.0, 0.0);
    let mut pts = vec![p(v(0.0, 2.1, -1.7)), p(v(0.0, 1.95, -2.4))];
    for z in linspace(j.neck[2] - 0.6, j.pelvis[2] + 2.7, 6) {
        let c0 = v(j.chest[0], j.chest[1], z);
        let q = f.surface_point(c0, bk, 6.0).ok_or("no surface here")?;
        pts.push(q + bk * 0.42);
    }
    Ok(pts)
}

fn herbalist_extras(cfg: &Cfg, f: &mut Field, jj: &Joints, p: &dyn Fn(V3) -> V3) -> Result<()> {
    let (s, rp) = (jj.s, jj.rp);
    let up = v(0.0, 0.0, 1.0);
    // plait from under the scarf knot down the back: interlocking lobes alternating side to side,
    // a ribbon tie and a tuft
    let pts = plait_path(f, jj, p)?;
    if pts.len() > 3 {
        let l = common::arclen(&pts);
        let n = (l[l.len() - 1] / 0.42) as usize;
        let side = jj.rc * v(1.0, 0.0, 0.0);
        for i in 0..n {
            let t = l[l.len() - 1] * i as f64 / n as f64;
            let j = (l.partition_point(|&a| a <= t) - 1).min(pts.len() - 2);
            let q = pts[j] + (pts[j + 1] - pts[j]) * ((t - l[j]) / (l[j + 1] - l[j]).max(1e-09));
            let ax = (pts[j + 1] - pts[j]).unit();
            let sg = if i % 2 != 0 { 1.0 } else { -1.0 };
            let w = 1.0 - 0.15 * t / l[l.len() - 1]; // tapering toward the end
            let lobe = (ax + side * sg * 0.75).unit();
            f.add(
                Ellipsoid(
                    q + side * sg * 0.17 * w,
                    v(0.42, 0.4, 0.56) * w * cfg.pick(1.0, 1.2),
                    M3([0, 1, 2].map(|i| basis(lobe, side.cross(ax)).0[[0, 1, 2][i]])),
                ),
                0.06,
            );
        }
        let (end, ax) = (pts[pts.len() - 1], (pts[pts.len() - 1] - pts[pts.len() - 2]).unit());
        f.add(Ring(end, ax.unit(), 0.36, cfg.r_feature(0.24)), 0.06); // ribbon
        f.add(Cone(end + ax * 0.15, end + ax * 1.0, 0.42, 0.33), 0.08); // tuft below the tie
        for sg in [-1.0, 1.0] {
            f.sub(
                Cone(
                    end + ax * 0.35 + side * sg * 0.14 - side.cross(ax) * 0.38,
                    end + ax * 1.1 + side * sg * 0.2 - side.cross(ax) * 0.3,
                    0.06,
                    0.06,
                ),
                0.02,
            );
        }
    }
    // apron gathered at the top: short vertical grooves below the string
    let wc = jj.pelvis + rp * (v(0.0, 0.0, 1.45) * s);
    let fp = rp * v(0.0, -1.0, 0.0);
    for x in linspace(-1.35, 1.35, 9) {
        let q = f.surface_point(wc - up * 0.75 + rp * v(x, 0.0, 0.0), fp, 6.0).ok_or("no surface here")?;
        f.sub(Cone(q + up * 0.35, q - up * 0.55, 0.07, 0.03), 0.03);
    }
    // embroidered sprig on the apron pocket
    let mut q = f.surface_point(wc - up * 2.15 + rp * v(-0.75, 0.0, 0.0), fp, 6.0).ok_or("no surface here")?;
    let p0 = q + fp * 0.22 - up * 0.35;
    f.sub(Cone(p0, p0 + up * 0.75, 0.05, 0.05), 0.02);
    for (i, z) in [0.2, 0.42, 0.62].into_iter().enumerate() {
        let sg = if i % 2 != 0 { 1.0 } else { -1.0 };
        f.sub(Ellipsoid(p0 + up * z + rp * v(sg * 0.17, 0.0, 0.0), v(0.14, 0.08, 0.07), basis(fp, v(sg * 1.0, 0.0, 0.6))), 0.02);
    }
    // zigzag embroidery round the dress hem
    let pel = jj.pelvis;
    let mut prev: Option<V3> = None;
    for (i, th) in linspace(0.0, 2.0 * PI, 73).enumerate() {
        let z = 3.7 + (if i % 2 != 0 { 0.35 } else { 0.0 });
        q = f.surface_point(v(pel[0], pel[1] - 0.1, z), v(th.sin(), -th.cos(), 0.0), 7.0).ok_or("no surface here")?;
        if let Some(prev) = prev.filter(|w| (q - *w).len() < 1.0) {
            f.sub(Cone(prev, q, 0.055, 0.055), 0.02);
        }
        prev = Some(q);
    }
    // bronze sickle tucked behind the apron string at the back left
    let mut a = 138.0_f64.to_radians();
    let mut d = rp * v(a.sin(), -a.cos(), 0.0);
    let mut q = f.surface_point(wc, d, 8.0).ok_or("no surface here")?;
    let tg = up.cross(d).unit();
    let mut top = q + d * 0.32 + up * 0.55;
    f.add(Cone(q + d * 0.3 - up * 1.9, top, cfg.r_haft(0.3), cfg.r_haft(0.34)), 0.05); // handle
    for z in [-1.5, -0.9] {
        f.add(Ring(q + d * 0.3 + up * z, up.unit(), cfg.r_haft(0.3) - 0.02, cfg.r_feature(0.13)), 0.03); // grip bindings
    }
    f.add(Sphere(q + d * 0.3 - up * 1.95, cfg.r_haft(0.36)), 0.04); // butt knob
    f.add(Ring(top - up * 0.05, up.unit(), cfg.r_haft(0.34), cfg.r_feature(0.16)), 0.04); // ferrule
    let r0: f64 = 1.15;
    let cen = top + tg * r0;
    let mut prev: Option<V3> = None;
    for (i, b) in linspace(PI, 15.0_f64.to_radians(), 9).enumerate() {
        let pp = cen + tg * r0 * b.cos() + up * r0 * 1.05 * b.sin() + d * 0.05;
        if let Some(prev) = prev {
            let w = 0.42 * (1.0 - i as f64 / 10.0) + 0.12;
            f.add(FlatCone::new(prev, pp, w, (w - 0.05).max(0.1), cfg.pick(0.7, 1.05), (cen - pp).unit()).rounded(0.15), 0.05);
        }
        prev = Some(pp);
    }
    // three corked vials hanging from the apron string at the front right
    for (i, ang) in [-28.0_f64, -48.0, -66.0].into_iter().enumerate() {
        a = ang.to_radians();
        d = rp * v(a.sin(), -a.cos(), 0.0);
        q = f.surface_point(wc, d, 8.0).ok_or("no surface here")?;
        top = q + d * 0.45 - up * (0.45 + 0.15 * i as f64);
        f.add(Ring(q + d * 0.2 - up * 0.05, up.cross(d).unit(), 0.3, cfg.r_feature(0.12)), 0.03); // loop over the string
        f.add(Cone(top + up * 0.35, top - up * 0.15, cfg.r_feature(0.32), cfg.r_feature(0.32)), 0.05); // cork
        f.add(Cone(top - up * 0.2, top - up * 0.5, cfg.r_feature(0.31), cfg.r_feature(0.31)), 0.04); // neck
        f.add(Ring(top - up * 0.22, up.unit(), 0.33, cfg.r_feature(0.1)), 0.03); // lip
        f.add(Cone(top - up * 0.7, top - up * 1.65, 0.52, 0.55), 0.12); // body
        f.add(Sphere(top - up * 1.65, 0.55), 0.06);
    }
    Ok(())
}

/// A cluster of berries and a trowel handle in the basket.
fn basket_extras(cfg: &Cfg, rim: V3) -> Vec<Op> {
    let mut ops: Vec<Op> = Vec::new();
    let bc = rim + v(0.85, -0.55, 0.1);
    for i in 0..7 {
        let a = 2.0 * PI * i as f64 / 7.0;
        ops.push(add(Sphere(bc + v(a.cos() * 0.38, a.sin() * 0.38, 0.12 * (i % 2) as f64), 0.3), 0.04));
    }
    ops.push(add(Sphere(bc + v(0.0, 0.0, 0.35), 0.32), 0.04));
    let h0 = rim + v(-0.3, 0.7, -0.4);
    let h1 = h0 + v(-0.15, 0.75, 1.0).unit() * 2.4;
    ops.push(add(Cone(h0, h1, cfg.r_haft(0.32), cfg.r_haft(0.36)), 0.05)); // trowel handle
    ops.push(add(Sphere(h1, cfg.r_haft(0.4)), 0.04));
    ops.push(add(Ring(h0 + (h1 - h0) * 0.25, (h1 - h0).unit(), cfg.r_haft(0.32), cfg.r_feature(0.14)), 0.03)); // ferrule
    ops
}

/// Stone mortar with a pestle; a snail.
fn base_extras(cfg: &Cfg, h: f64) -> Vec<Op> {
    let mut ops: Vec<Op> = Vec::new();
    let mc = v(-5.6, -5.3, h - 0.05);
    ops.push(add(
        Inter(Cone(mc, mc + v(0.0, 0.0, 1.3), 1.05, 1.25), Plane(mc + v(0.0, 0.0, 1.3), v(0.0, 0.0, 1.0).unit()), 0.05),
        0.15,
    )); // bowl
    ops.push(add(Ring(mc + v(0.0, 0.0, 1.3), v(0.0, 0.0, 1.0).unit(), 1.05, cfg.pick(0.28, 0.45)), 0.08)); // rim
    ops.push(sub(Sphere(mc + v(0.0, 0.0, cfg.pick(1.55, 1.7)), cfg.pick(0.72, 0.6)), 0.06)); // hollow
    ops.push(add(Cone(mc + v(0.2, 0.1, 0.95), mc + v(1.2, 0.85, 2.7), cfg.pick(0.42, 0.55), cfg.pick(0.33, 0.5)), 0.06)); // pestle
    ops.push(add(Sphere(mc + v(0.2, 0.1, 0.9), 0.46), 0.05));
    let sc = v(6.6, -4.0, h + 0.2);
    let fw = v(-0.6, -0.8, 0.0).unit();
    let sd = v(-fw[1], fw[0], 0.0);
    ops.push(add(Ellipsoid(sc + fw * 0.3, v(0.38, 1.25, 0.32), basis(v(0.0, 0.0, 1.0), fw)), 0.1)); // foot
    ops.push(add(
        Cone(sc + fw * 1.25 + v(0.0, 0.0, 0.15), sc + fw * 1.45 + v(0.0, 0.0, 0.6), cfg.r_feature(0.3), cfg.r_feature(0.3)),
        0.06,
    )); // head
    for sg in [-1.0, 1.0] {
        ops.push(add(
            Cone(
                sc + fw * 1.45 + v(0.0, 0.0, 0.6),
                sc + fw * 1.75 + sd * sg * 0.3 + v(0.0, 0.0, 1.05),
                cfg.r_feature(0.15),
                cfg.r_feature(0.15),
            ),
            0.04,
        )); // eye stalks
    }
    for i in 0..10 {
        // shell: spheres winding inward along a spiral standing on the foot
        let t = i as f64 / 9.0;
        let ang = 2.0 * PI * 1.4 * t;
        let rr = (0.62 * (1.0 - 0.65 * t)).max(cfg.pick(0.0, 0.5));
        let rad = 0.55 * (1.0 - 0.8 * t);
        ops.push(add(
            Sphere(sc - fw * 0.15 + fw * rad * ang.cos() + v(0.0, 0.0, 0.75 + rad * ang.sin()) + sd * 0.12 * t, rr),
            0.12,
        ));
    }
    ops
}
