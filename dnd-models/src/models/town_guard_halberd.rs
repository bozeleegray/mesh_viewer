//! Town Guard (halberd) (#41), Medium, 25 mm base: a gate guard standing his post, feet apart, the halberd
//! grounded beside his right foot and held upright in his right fist, the left hand resting on the hilt of
//! a sidesword at his hip.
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
use crate::kits::fur;
use crate::kits::garb;
use crate::kits::garb::Dress;
use crate::kits::garb::Gown;
use crate::kits::human;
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
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::add;
use crate::sdf::sub;
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const CROWN: f64 = 31.0;
const B_HALBERD: (f64, f64) = (-5.4, -1.9);
const AX_HALBERD: V3 = v(-0.04, -0.02, 1.0);
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    rivets: f64,
    halberd_top: f64,
    crown: f64,
}

fn halberd_point(h: f64, z: f64) -> V3 {
    let ax = AX_HALBERD.unit();
    let b = v(B_HALBERD.0, B_HALBERD.1, h - 0.2);
    b + ax * (z - b[2]) / ax[2]
}

fn pose(h: f64) -> (Pose, f64) {
    let s: f64 = 1.03;
    let g = h - 0.15;
    let za = g + 1.35 * s;
    let mut p = Pose {
        scale: s,
        pelvis: v(0.0, 0.4, 0.0),
        pelvis_rot: v(0.0, 0.0, -4.0),
        chest_rot: v(-3.0, 0.0, 6.0),
        head_rot: v(2.0, 0.0, -4.0),
        ankle: Sides(v(-2.0, 0.5, za), v(2.15, 0.3, za)),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.35, -1.0, 0.0)),
        knee_pole: Sides(v(-0.2, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        hand: Sides(halberd_point(h, h + 17.8), v(4.1, -1.6, h + 13.6)),
        elbow_pole: Sides(v(-1.0, 0.7, -0.7), v(1.0, 0.8, -0.4)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(0.0, 0.4, h + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p, g)
}

fn rot_x(deg: f64) -> M3 {
    let a = deg.to_radians();
    M3([v(1.0, 0.0, 0.0), v(0.0, a.cos(), a.sin()), v(0.0, -a.sin(), a.cos())])
}

/// Sallet with a visor and sight slit, over a bevor. Returns (body ops, detail ops).
fn sallet_ops(cfg: &Cfg, j: &Joints, p: &dyn Fn(V3) -> V3) -> (Vec<Op>, Vec<Op>) {
    let (s, rr) = (j.hs, j.rh);
    let e = |q: V3, r: V3| Ellipsoid(p(q), r * s, rr);
    let shell = Union(
        vec![Box::new(e(v(0.0, 0.2, 0.35), v(2.45, 2.75, 2.6))), Box::new(e(v(0.0, 2.15, -1.3), v(2.6, 2.35, 1.0)))],
        0.7 * s,
    ); // the tail flaring over the nape
    let keep_above = Plane(p(v(0.0, 0.0, -1.25)), (rr * -v(0.0, 0.25, 1.0).unit()).unit());
    let sallet = Inter(shell, keep_above, 0.08 * s);
    let bev = Union(
        vec![Box::new(e(v(0.0, -0.95, -1.75), v(2.2, 1.95, 1.45))), Box::new(e(v(0.0, -0.3, -3.05), v(2.35, 2.2, 1.15)))],
        0.6 * s,
    );
    let keep_below = Plane(p(v(0.0, 0.0, -1.15)), (rr * v(0.0, 0.25, 1.0).unit()).unit());
    let bevor = Inter(bev, keep_below, 0.06 * s);
    let body = vec![add(sallet, 0.1), add(bevor, 0.12)];
    let mut det: Vec<Op> = Vec::new();
    // face opening: cut back through the shell between the brow and the bevor (the head is re-applied
    // afterwards, so the face fills the opening with a shadowed gap round it)
    det.push(sub(Cuboid(p(v(0.0, -2.55, -0.38)), v(1.5, 1.3, 0.78) * s, 0.35 * s, rr), 0.15));
    // raised visor: a plate lying over the brow and forehead, pivoted at the temples
    let vis = Inter(
        Inter(e(v(0.0, 0.1, 0.4), v(2.56, 2.8, 2.72)), Plane(p(v(0.0, 0.0, 0.42)), (rr * v(0.0, 0.0, -1.0)).unit()), 0.05 * s),
        Inter(
            Plane(p(v(0.0, 0.0, 1.85)), (rr * v(0.0, 0.35, 1.0).unit()).unit()),
            Plane(p(v(0.0, -0.6, 0.0)), (rr * v(0.0, 1.0, 0.0)).unit()),
            0.05 * s,
        ),
        0.05 * s,
    );
    if !cfg.fdm {
        // FDM: the plate's edges print as slivers; the rolled edge and slit stay
        det.push(add(vis, 0.05));
    }
    let pts = linspace(-1.75, 1.75, 9).map(|x| p(v(x, -2.62 + 0.24 * x * x, 0.5))).collect::<Vec<_>>(); // its rolled lower edge
    det.extend(
        pts[..pts.len() - 1]
            .iter()
            .copied()
            .zip(pts[1..].iter().copied())
            .map(|(a, b)| add(Cone(a, b, cfg.r_feature(0.2 * s), cfg.r_feature(0.2 * s)), 0.06)),
    );
    det.push(sub(Cuboid(p(v(0.0, -2.72, 1.22)), v(1.35, 0.5, 0.13) * s, 0.05, rr * rot_x(-25.0)), 0.04)); // sight slit, now facing up
    // comb along the midline
    let comb =
        (0..9).map(|i| p(v(0.0, -1.7 + 0.5 * i as f64, 2.15 + 0.85 * (PI * (i as f64 + 1.0) / 10.0).sin()))).collect::<Vec<_>>();
    det.extend(
        comb[..comb.len() - 1]
            .iter()
            .copied()
            .zip(comb[1..].iter().copied())
            .map(|(a, b)| add(Cone(a, b, cfg.r_feature(0.26 * s), cfg.r_feature(0.24 * s)), 0.25)),
    );
    // visor pivot rivets, brim rivets along the lower edge of the skull
    for sx in [-1.0, 1.0] {
        det.push(add(Sphere(p(v(sx * 2.4, -0.55, 0.15)), cfg.r_feature(0.28 * s)), 0.05));
        det.push(add(Sphere(p(v(sx * 2.35, 0.9, -0.7)), cfg.r_feature(0.2 * s)), 0.04));
        det.push(add(Sphere(p(v(sx * 1.6, 2.7, -1.45)), cfg.r_feature(0.2 * s)), 0.04));
    }
    // bevor top edge rolled; a central ridge down its front
    let rim = linspace(-1.35, 1.35, 11)
        .map(|a| p(v(a.sin() * 2.1, -a.cos() * 1.95 - 0.55, -1.15 + 0.25 * (a.cos() * 1.95 + 0.55) * 1.0 - 0.15)))
        .collect::<Vec<_>>();
    det.extend(
        rim[..rim.len() - 1]
            .iter()
            .copied()
            .zip(rim[1..].iter().copied())
            .map(|(a, b)| add(Cone(a, b, cfg.r_feature(0.22 * s), cfg.r_feature(0.22 * s)), 0.06)),
    );
    det.push(add(Cone(p(v(0.0, -2.5, -1.2)), p(v(0.0, -2.3, -3.0)), cfg.r_feature(0.2 * s), cfg.r_feature(0.16 * s)), 0.15));
    (body, det)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 41;
    let mut st = State::default();
    let dd = DIAM;
    let (_r_b, hh, r_top) = base_dims(dd);
    let h = cfg.vox(0.11);
    let (p, g) = pose(hh);
    let j = p.solve();
    let s = j.s;
    let (hs, rhrh, rc, rp) = (j.hs, j.rh, j.rc, j.rp);
    let pel = j.pelvis;
    let (mut ops, mut det) = (vec![], vec![]);
    ops.extend(pose::torso(&j, 0.0, 1.06));
    let pc = |q: V3| j.chest + rc * (q * s);
    let pp = |q: V3| pel + rp * (q * s);
    // brigandine: a stiff coat over the chest and belly
    ops.push(add(Ellipsoid(pc(v(0.0, 0.1, -0.4)), v(3.55, 2.55, 3.2) * s, rc), 1.0));
    ops.push(add(Ellipsoid(pp(v(0.0, -0.05, 2.0)), v(3.2, 2.45, 2.2) * s, rp), 1.0));
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&j, sx, 1.12, false));
        ops.extend(pose::leg(&j, sx, 0.98));
        let (b, d) = pose::boot_ops(&j, sx, true, 0.4, g);
        ops.extend(b);
        det.extend(d);
    }
    let (hb, hd) = bandit::head_ops(cfg, &j, false, true, 1.0, 0.5, false);
    let pp2 = |q: V3| j.on_head(q);
    let hd = {
        let mut all: Vec<Op> = hd;
        all.extend(face_extras(cfg, &j, &pp2));
        all
    };
    let (helm, helm_det) = sallet_ops(cfg, &j, &pp2);
    let zt = pel[2] + 0.9 * s;
    let skirt = Gown::new(
        Dress {
            c: v(pel[0], pel[1] + 0.05, 0.0),
            rx: 3.2 * s,
            ry: 2.55 * s,
            z_top: zt,
            z_bot: j.knee[1.0][2] + 2.0,
            flare: 0.22,
            folds: (0.12, 14.0),
            hem_amp: 0.12,
            bead: cfg.pick(0.32, 0.55),
            back_bulge: 0.0,
        },
        0.0,
        seed,
        0.0,
        (0.0, 0.0),
    );
    // right fist on the halberd, left on the sword hilt
    let rh = j.hand[-1.0];
    let ax_h = AX_HALBERD.unit();
    let bb = halberd_point(hh, hh - 0.2);
    let rs = cfg.r_haft(0.5);
    let (fb_r, fd_r) = pose::fist(cfg, rh, ax_h, v(-1.0, -0.35, 0.0), s * 0.98);
    let lh = j.hand[1.0];
    let d_s = v(0.25, 0.75, -1.0).unit();
    let (fb_l, fd_l) = pose::fist(cfg, lh, -d_s, v(0.95, -0.2, 0.3), s * 0.98);
    let guard = lh + d_s * 1.35;
    let t_est = halberd_point(hh, hh + 31.5);
    let props = base_props(cfg, hh, seed);
    let (los, his) = townsfolk::bounds(&[&ops, &det, &hb, &hd, &helm, &fb_r, &fb_l, &props], &[&skirt]);
    let (mut lo, mut hi) = ((los) - V3::splat(1.2), (his) + V3::splat(1.2));
    lo[0] = lo[0].min(-r_top);
    lo[1] = lo[1].min(-r_top);
    hi[0] = hi[0].max(r_top);
    hi[1] = hi[1].max(r_top);
    lo[2] = lo[2].max(hh - 1.0);
    hi[2] = hi[2].max(t_est[2] + 9.5);
    let mut f = Field::new(lo, hi, h);
    townsfolk::apply_padded(&mut f, &ops, 2.5);
    f.apply_each(&det);
    f.add(&skirt, 0.3);
    let up_c = rc * v(0.0, 0.0, 1.0);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    // mail on the skirt below the brigandine hem
    let z_hem = pel[2] + 1.2 * s;
    townsfolk::mail_pass(
        &mut f,
        {
            let skirt = skirt.clone();
            move |x: V3| x[2] < z_hem - 0.3 && x[2] > skirt.z_bot + 0.8
        },
        cfg.pick(0.5, 0.75),
        cfg.pick(0.075, 0.1),
        0.35,
    );
    // hose: soft folds at the knees and ankles
    for sx in [-1.0, 1.0] {
        pose::sleeve_folds(&mut f, j.knee[sx], j.ankle[sx], 1.0 * s, 2, s, j.hip[sx] - j.knee[sx]);
    }
    garb::cloth_noise(&mut f, seed, 0.03, 1.4, &[(j.head, 3.2 * hs), (j.chest, 4.6 * s)]);
    // brigandine: hem, neck and arm borders; rivets in rows; front closure
    let hem = pose::surface_ring(
        &f,
        v(0.0, 0.0, 1.0) * z_hem + v(pel[0], pel[1], 0.0),
        v(0.0, 0.0, 1.0),
        v(0.0, -1.0, 0.0),
        44,
        0.0,
        12.0,
        None,
    );
    pose::add_strap(&mut f, &hem, v(pel[0], pel[1], z_hem), cfg.fdm_min(0.55 * s, 1.3), cfg.fdm_min(0.4, 1.0), true, 0.12, 2.5);
    let neck = pose::surface_ring(&f, j.neck - up_c * 0.6 * s, up_c, fwd_c, 30, 0.0, 5.0, None);
    for (aa, bb2) in neck.iter().copied().zip(neck.iter().copied().cycle().skip(1)) {
        if (bb2 - aa).len() < 2.0 {
            f.add(Cone(aa, bb2, cfg.r_feature(0.36), cfg.r_feature(0.36)), 0.15);
        }
    }
    for sx in [-1.0, 1.0] {
        let sh = j.sh[sx];
        let ring = pose::surface_ring(&f, sh - rc * v(sx * 0.5, 0.0, 0.0) * s, rc * v(1.0, 0.0, 0.0), up_c, 20, 0.0, 4.0, None);
        for (aa, bb2) in ring.iter().copied().zip(ring.iter().copied().cycle().skip(1)) {
            if (bb2 - aa).len() < 1.6 {
                f.add(Cone(aa, bb2, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.12);
            }
        }
    }
    let mut rays: Vec<(V3, V3)> = Vec::new();
    let zs = common::arange(-3.6, 2.3, 0.95).collect::<Vec<_>>();
    for (i, z) in zs.iter().copied().enumerate() {
        for a in common::arange(-160.0, 181.0, 13.0).map(|t| (t + (if i % 2 != 0 { 6.5 } else { 0.0 })).to_radians()) {
            if a.to_degrees().abs() < 6.0 {
                // front opening
                continue;
            }
            let d = rc * v(a.sin(), -a.cos(), 0.0);
            let o = j.chest + rc * (v(0.0, 0.1, z) * s);
            rays.push((o, d));
        }
    }
    for z in common::arange(-0.9, 2.6, 0.95) {
        for a in common::arange(-160.0, 181.0, 13.0).map(|t| t.to_radians()) {
            if a.to_degrees().abs() < 6.0 {
                continue;
            }
            rays.push((pp(v(0.0, 0.0, z + 0.9)), rp * v(a.sin(), -a.cos(), 0.0)));
        }
    }
    let mut sel: Vec<(V3, V3)> = Vec::new();
    for (o, d) in rays.iter().copied() {
        let q = fur::first_hit(&f, o, d, 5.5);
        let Some(q) = q else {
            continue;
        };
        if human::grad(&f, q).dot(v(0.0, 0.0, 1.0)).abs() > 0.7 {
            continue;
        }
        if q[2] > j.chest[2] + 2.6 * s || q[2] < z_hem + 0.45 {
            continue;
        }
        if [-1.0, 1.0].into_iter().any(|sx| (q - j.sh[sx]).len() < 1.75 * s) {
            continue;
        }
        sel.push((o, d));
    }
    st.rivets = arms::rivet_grid(&mut f, &sel, cfg.pick(0.2, 0.5), 5.5, 0.07) as f64;
    // quilting between the rivet rows (shallow horizontal channels)
    if !cfg.fdm {
        for z in zs[..zs.len() - 1].iter().copied().map(|t| t + 0.475) {
            let ring = pose::surface_ring(&f, j.chest + rc * (v(0.0, 0.1, z) * s), up_c, fwd_c, 36, 0.0, 5.0, None);
            for (aa, bb2) in
                ring.iter().copied().zip(ring.iter().copied().cycle().skip(1))
            {
                if (bb2 - aa).len() < 1.2
                    && [-1.0, 1.0].into_iter().map(|sx| (aa - j.sh[sx]).len()).fold(f64::INFINITY, f64::min) > 1.9 * s
                {
                    f.sub(Cone(aa, bb2, 0.07, 0.07), 0.04);
                }
            }
        }
    }
    // front closure: a placket with three strap-and-buckle pairs
    for z in [1.6, -0.6, -2.8] {
        let q = f.surface_point(j.chest + rc * (v(0.0, 0.1, z) * s), fwd_c, 6.0).ok_or("no surface here")?;
        let nq = human::grad(&f, q);
        let uu = up_c.cross(nq).unit();
        let m = M3([uu, nq.cross(uu), nq]);
        f.add(Cuboid(q + nq * 0.06 - uu * 0.55, v(0.62, 0.3, cfg.fdm_min(0.25, 0.5)), 0.1, m), 0.05);
        f.add(Cuboid(q + nq * 0.14 + uu * 0.25, v(0.36, 0.38, cfg.fdm_min(0.25, 0.5)), 0.1, m), 0.05);
        if !cfg.fdm {
            f.sub(Cuboid(q + nq * 0.3 + uu * 0.25, v(0.17, 0.2, 0.14), 0.04, m), 0.02);
        }
    }
    // belt over the brigandine hem with a buckle
    let wc = v(pel[0], pel[1], z_hem + 0.9 * s);
    let belt = pose::surface_ring(&f, wc, v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0), 44, 0.1, 12.0, None);
    pose::add_strap(&mut f, &belt, wc, cfg.fdm_min(0.7 * s, 1.3), cfg.fdm_min(0.36 * s, 1.0), true, 0.1, 2.5);
    if !belt.is_empty() {
        let front = belt.iter().copied().min_by(|&a, &b| a[1].total_cmp(&b[1])).expect("a point");
        let nq = human::grad(&f, front);
        let uu = v(0.0, 0.0, 1.0).cross(nq).unit();
        let mb = M3([uu, nq.cross(uu), nq]);
        f.add(Cuboid(front + nq * 0.22 + uu * 0.5, v(0.5, 0.48, cfg.fdm_min(0.18, 0.5)), 0.1, mb), 0.05);
        f.sub(Cuboid(front + nq * 0.42 + uu * 0.5, v(0.28, 0.26, 0.2), 0.05, mb), 0.03);
    }
    // spaulders (three lames), vambraces, knee cops
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (j.sh[sx], j.elbow[sx], j.wrist[sx]);
        let ax = (el - sh).unit();
        let out = (rc * v(sx * 1.0, 0.0, 0.4)).unit();
        f.add(Ellipsoid(sh + out * 0.35 * s + up_c * 0.2, v(1.75, 1.85, 1.15) * s, basis(out, fwd_c)), 0.3);
        for kk in 0..3 {
            let c0 = sh + ax * (0.9 + 0.75 * kk as f64) * s + out * 0.1;
            f.add(Cone(c0 - ax * 0.3, c0 + ax * 0.38, (1.42 - 0.1 * kk as f64) * s, (1.36 - 0.1 * kk as f64) * s), 0.06);
        }
        for kk in 0..3 {
            // lame edges
            let c0 = sh + ax * (0.9 + 0.75 * kk as f64 + 0.38) * s + out * 0.1;
            if !cfg.fdm {
                f.sub(Ring(c0, ax.unit(), (1.36 - 0.1 * kk as f64) * s + 0.02, 0.07), 0.03);
            }
        }
        f.add(Sphere(sh + out * 1.55 * s + up_c * 0.35, cfg.r_feature(0.3)), 0.06); // rivet at the point
        let axf = (wr - el).unit();
        f.add(Cone(el + axf * 0.7, wr - axf * 0.1, 0.88 * s, 0.82 * s), 0.2); // vambrace
        f.add(Cone(wr - axf * 0.35, wr + axf * 0.15, 0.85 * s, 0.98 * s), 0.06); // flared cuff
        f.add(Ring(el + axf * 0.7, axf.unit(), 0.86 * s, cfg.r_feature(0.14)), 0.04);
        pose::sleeve_folds(&mut f, el, sh, 1.05 * s, 1, s, wr - el);
        let kn = j.knee[sx];
        let kfw = (j.ankle[sx] - j.hip[sx]).cross(v(1.0, 0.0, 0.0)).unit() * -1.0;
        let kfw = if kfw[1] < 0.0 { kfw } else { -kfw };
        f.add(
            Ellipsoid(
                kn + kfw * 0.65 * s,
                v(1.05, 0.6, 1.1) * s,
                M3([0, 1, 2].map(|i| basis(kfw, v(0.0, 0.0, 1.0)).0[[0, 2, 1][i]])),
            ),
            0.15,
        );
        f.add(Ellipsoid(kn + kfw * 0.2 * s + v(0.85 * sx, 0.0, 0.0) * s, v(cfg.pick(0.45, 0.6), 0.75, 0.75) * s, M3::ID), 0.2); // side wing
    }
    // sidesword at the left hip
    let throat = guard + d_s * 0.25;
    let tip = throat + d_s * 10.0;
    biped::tube(&mut f, &[throat, tip - d_s * 0.6], &[0.58, 0.45], 0.05, false);
    f.add(Cone(tip - d_s * 0.9, tip, 0.55, cfg.pick(0.34, 0.5)), 0.06);
    f.add(Cone(throat - d_s * 0.05, throat + d_s * 0.7, 0.68, 0.68), 0.05);
    let gx = d_s.cross(v(0.0, -1.0, 0.25)).unit();
    f.add(Cone(guard - gx * 1.45, guard + gx * 1.45, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.06);
    for sg in [-1.0, 1.0] {
        f.add(Sphere(guard + gx * sg * 1.5, cfg.r_feature(0.38)), 0.05);
    }
    f.add(Cone(guard - d_s * 0.1, lh - d_s * 1.3, 0.4, 0.38), 0.04);
    if !cfg.fdm {
        pose::grip_wrap(&mut f, lh - d_s * 0.2, d_s, 2.0, 0.4, 5.0, 1.0);
    }
    f.add(Sphere(lh - d_s * 1.6, 0.58), 0.06);
    // head, helm
    townsfolk::apply_padded(&mut f, &hb, 0.5);
    townsfolk::apply_padded(&mut f, &hd, 0.5);
    f.apply_each(&helm);
    f.apply_each(&helm_det);
    // the face again, inside the opening; cuts (eye sockets, temples) are limited to the opening so
    // they do not bite into the helm
    let opening = Cuboid(pp2(v(0.0, -2.55, -0.38)), v(1.5, 1.3, 0.78) * hs, 0.35 * hs, rhrh);
    for o in hb {
        f.apply_op(&o);
    }
    for o in hd {
        if o.cut {
            f.sub(Inter(&o.prim, &opening, 0.0), o.k);
        } else {
            f.add(&o.prim, o.k);
        }
    }
    // halberd and hands
    st.halberd_top = arms::halberd(cfg, &mut f, bb, ax_h, v(-0.9, 0.45, 0.0), (t_est - bb).dot(ax_h), rs)[2] - hh;
    guard_extras(cfg, &mut f, &j, bb, ax_h, rs, &belt, seed)?;
    f.apply_each(&props);
    f.apply_each(&fb_r);
    f.apply_each(&fd_r);
    f.apply_each(&fb_l);
    f.apply_each(&fd_l);
    f.map(|w, dist| dist.max(hh - 0.6 - w[2]));
    let m_body = f.to_solid()?;
    st.crown = j.crown[2] - hh;
    let base = textured_base(dd, Style::Cobblestone, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", st.crown), ("halberd_top", st.halberd_top), ("rivets", st.rivets)])
}

/// Broken nose bump and stubble stipple over the cheeks and upper lip. Returns detail ops.
fn face_extras(cfg: &Cfg, j: &Joints, p: &dyn Fn(V3) -> V3) -> Vec<Op> {
    let s = j.hs;
    let mut ops = vec![add(Sphere(p(v(0.05, -2.45, -0.3)), 0.2 * s), 0.08)];
    if !cfg.fdm {
        let mut rng = Rng::new(7);
        for _ in 0..40 {
            let x = rng.uniform(-1.25, 1.25);
            let z = rng.uniform(-1.35, -0.75);
            if x.abs() < 0.55 && z > -1.0 {
                continue; // leave the nose clear
            }
            let y = -2.3 + 0.35 * x * x;
            ops.push(sub(Sphere(p(v(x, y, z)), 0.05 * s), 0.0));
        }
    }
    ops
}

fn guard_extras(cfg: &Cfg, f: &mut Field, j: &Joints, b: V3, ax_h: V3, rs: f64, belt: &[V3], _seed: u64) -> Result<()> {
    let (s, rcrc, rp) = (j.s, j.rc, j.rp);
    let up = v(0.0, 0.0, 1.0);
    let fwd_c = rcrc * v(0.0, -1.0, 0.0);
    // livery badge on the left breast: a heater shield with a tower, riveted at the top corners
    let mut q = f
        .surface_point(j.chest + rcrc * (v(1.35, 0.1, 0.9) * s), (fwd_c + rcrc * v(0.25, 0.0, 0.0)).unit(), 6.0)
        .ok_or("no surface here")?;
    let mut nq = human::grad(f, q);
    let uu = up.cross(nq).unit();
    let vv = nq.cross(uu);
    let m = M3([uu, vv, nq]);
    let t = cfg.pick(0.7, 1.0);
    let mut c = q + nq * cfg.pick(0.2, 0.3);
    f.add(Cuboid(c + vv * 0.35, v(0.95, 0.55, t / 2.0), 0.08, m), 0.06);
    f.add(Inter(Sphere(c - vv * 0.1, 1.0), Cuboid(c - vv * 0.3, v(1.0, 0.75, t / 2.0), 0.08, m), 0.05), 0.06);
    let e = c + nq * t * 0.5;
    f.add(Cuboid(e - vv * 0.1, v(0.3, 0.38, cfg.fdm_min(0.1, 0.4)), 0.04, m), 0.03); // keep
    for x in [-0.22, 0.0, 0.22] {
        f.add(Cuboid(e + vv * 0.36 + uu * x, v(0.07, 0.1, cfg.fdm_min(0.1, 0.4)), 0.02, m), 0.02);
    }
    for sg in [-1.0, 1.0] {
        f.add(Sphere(e + vv * 0.7 + uu * sg * 0.75, cfg.r_feature(0.16)), 0.03);
    }
    // centre-back seam of the brigandine cover
    let mut pts: Vec<V3> = Vec::new();
    for z in linspace(2.0, -3.6, 10) {
        let o = j.chest + rcrc * (v(0.0, 0.1, z) * s);
        q = f.surface_point(o, -fwd_c, 6.0).ok_or("no surface here")?;
        pts.push(q - human::grad(f, q) * 0.03);
    }
    for (aa, bb) in (if !cfg.fdm { pts[..pts.len() - 1].to_vec() } else { vec![] }).into_iter().zip(pts[1..].iter().copied()) {
        f.sub(Cone(aa, bb, 0.09, 0.09), 0.04);
    }
    // vambrace straps with buckles (two per forearm; resin only, thin bands on FDM)
    for sx in (if !cfg.fdm { vec![-1.0, 1.0] } else { vec![] }).into_iter() {
        let (el, wr) = (j.elbow[sx], j.wrist[sx]);
        let axf = (wr - el).unit();
        for t in [0.35, 0.72] {
            let c0 = (el + axf * 0.7).lerp(wr, t);
            let ring = pose::surface_ring(f, c0, axf, v(0.0, 0.0, 1.0), 18, 0.0, 3.0, None);
            pose::add_strap(f, &ring, c0, cfg.fdm_min(0.36, 0.8), cfg.fdm_min(0.16, 0.6), true, 0.04, 2.5);
            let o = (axf.cross(v(0.0, 0.0, 1.0)) * -sx).unit();
            q = f.surface_point(c0, o, 3.0).ok_or("no surface here")?;
            f.add(
                Cuboid(
                    q + o * 0.15,
                    v(0.32, 0.28, cfg.fdm_min(0.12, 0.45)),
                    0.06,
                    M3([0, 1, 2].map(|i| basis(o, axf).0[[1, 2, 0][i]])),
                ),
                0.03,
            );
        }
    }
    // belt: ring of gate keys at the right rear, a flap pouch at the left rear
    if !belt.is_empty() && !cfg.fdm {
        // keys: resin only (below the FDM minimum as separate shanks and bits)
        let side = belt
            .iter()
            .copied()
            .max_by(|&a, &b| a.dot(rp * v(-1.0, 0.7, 0.0).unit()).total_cmp(&b.dot(rp * v(-1.0, 0.7, 0.0).unit())))
            .expect("a point");
        nq = human::grad(f, side);
        let rc = side + nq * 0.6 - up * 1.0;
        f.add(Ring(rc, nq.cross(up).unit(), 0.75, cfg.pick(0.3, 0.7)), 0.08); // iron ring
        biped::tube(f, &[side + nq * 0.15, rc + up * 0.75], &[cfg.pick(0.32, 0.45)], 0.04, false);
        for (_i, (a, l)) in [(-0.45, 2.3), (0.05, 2.8), (0.5, 2.0)].into_iter().enumerate() {
            let d = (-up + nq.cross(up) * a * 0.6 + nq * 0.25).unit();
            let top = rc - up * 0.7 + nq.cross(up) * a * 0.5;
            f.add(Ring(top - d * 0.2, d.cross(nq).unit(), cfg.pick(0.36, 0.5), cfg.pick(0.3, 0.7)), 0.08); // bow
            f.add(
                Cone(top + d * 0.1, top + d * l, cfg.pick(cfg.r_haft(0.15), 0.6), cfg.pick(cfg.r_haft(0.15), 0.6)),
                cfg.pick(0.03, 0.1),
            ); // shank
            let bit = top + d * (l - 0.35);
            f.add(
                Cuboid(
                    bit + d.cross(nq) * 0.3,
                    v(cfg.pick(0.3, 0.5), 0.35, cfg.fdm_min(0.3, 0.65)),
                    0.08,
                    M3([d.cross(nq).unit(), d, nq]),
                ),
                0.03,
            ); // bit
        }
    }
    if !belt.is_empty() {
        let side = belt
            .iter()
            .copied()
            .max_by(|&a, &b| a.dot(rp * v(1.0, 0.9, 0.0).unit()).total_cmp(&b.dot(rp * v(1.0, 0.9, 0.0).unit())))
            .expect("a point");
        nq = human::grad(f, side);
        let tg = up.cross(nq).unit();
        let mq = M3([tg, nq, up]);
        c = side + nq * 0.55 - up * 0.95;
        f.add(Cuboid(c, v(0.95, 0.55, 0.95), 0.3, mq), 0.12);
        f.add(Cuboid(c + nq * 0.45 + up * 0.35, v(1.0, cfg.fdm_min(0.28, 0.55), 0.7), 0.2, mq), 0.08);
        f.add(Sphere(c + nq * 0.75 - up * 0.15, cfg.r_feature(0.2)), 0.04);
    }
    // tassel of cords below the halberd socket
    let top = b + ax_h * (j.crown[2] - b[2] - 3.4);
    f.add(Ring(top, ax_h.unit(), rs + 0.18, cfg.r_feature(0.2)), 0.04);
    for a in common::arange(0.0, 360.0, 72.0).map(|w| w.to_radians()) {
        let d = v(a.cos(), a.sin(), 0.0);
        biped::tube(
            f,
            &[top + d * (rs + 0.1), top + d * (rs + 0.45) - up * 1.1, top + d * (rs + 0.35) - up * 2.0],
            &[cfg.pick(0.34, 0.6), cfg.pick(0.32, 0.58), cfg.pick(0.3, 0.55)],
            0.08,
            false,
        );
    }
    Ok(())
}

/// A horseshoe lying on the cobbles and a loose cobble sunk at one corner.
fn base_props(cfg: &Cfg, h: f64, _seed: u64) -> Vec<Op> {
    let mut ops: Vec<Op> = Vec::new();
    let c = v(5.6, -6.4, h + 0.25);
    let rot_ = 35.0_f64.to_radians();
    let mut pts: Vec<V3> = Vec::new();
    for a in linspace(-1.15 * PI, 0.15 * PI, 14) {
        let a2 = a + rot_;
        pts.push(c + v(1.55 * a2.cos(), 1.75 * a2.sin() * 0.92, 0.0));
    }
    let w = cfg.pick(0.34, 0.7);
    for (aa, b) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
        ops.push(add(
            Cuboid(
                (aa + b) / 2.0,
                v(cfg.pick(0.42, 0.65), w, (b - aa).len() / 2.0 + 0.05),
                0.12,
                basis(b - aa, v(0.0, 0.0, 1.0)),
            ),
            0.08,
        ));
    }
    for i in [2, 4, 9, 11] {
        // nail holes along the web
        ops.push(sub(Sphere(pts[i] + v(0.0, 0.0, w), 0.13), 0.02));
    }
    for e in [pts[0], pts[pts.len() - 1]] {
        // calkins
        ops.push(add(Sphere(e, 0.42), 0.08));
    }
    let stst = v(-7.0, -5.0, h - 0.15);
    ops.push(add(Cuboid(stst, v(1.2, 0.95, 0.55), 0.35, basis(v(0.25, 0.1, 1.0), v(1.0, 0.4, 0.0))), 0.1));
    ops
}
