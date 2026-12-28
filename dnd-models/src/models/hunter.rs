//! Hunter (#49), Medium, 25 mm base: a village hunter stalking forward, left foot leading, a strung
//! shortbow held low in the left hand with an arrow nocked and the right hand at the string.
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
use crate::kits::garb;
use crate::kits::limbs::FlatCone;
use crate::kits::place::Union;
use crate::kits::pose;
use crate::kits::pose::Joints;
use crate::kits::pose::Pose;
use crate::kits::pose::Sides;
use crate::kits::prims::Diff;
use crate::kits::prims::Inter;
use crate::kits::prims::Plane;
use crate::kits::prims::Skirt;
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
const CROWN: f64 = 30.7;
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    crown: f64,
}

fn pose(h: f64) -> (Pose, f64) {
    let s: f64 = 1.16;
    let g = h - 0.15;
    let za = g + 1.35 * s;
    let mut p = Pose {
        scale: s,
        pelvis: v(0.0, 0.6, 0.0),
        pelvis_rot: v(6.0, 0.0, -12.0),
        chest_rot: v(8.0, 0.0, 20.0),
        head_rot: v(-6.0, 0.0, -12.0),
        ankle: Sides(v(-2.6, 4.4, za + 0.15), v(2.9, -4.6, za)),
        toe: Sides(v(-0.35, -0.95, 0.0), v(0.2, -1.0, 0.0)),
        knee_pole: Sides(v(-0.15, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        hand: Sides(v(1.0, -4.2, h + 14.0), v(5.0, -6.4, h + 13.6)),
        elbow_pole: Sides(v(-1.0, 0.6, -0.4), v(1.0, 0.2, -0.4)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(0.0, 0.6, h + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p, g)
}

/// Fur mantle over the shoulders: a thick, rounded cape-collar open in a V at the front.
fn mantle_ops(j: &Joints) -> Vec<Op> {
    let (s, rc) = (j.s, j.rc);
    let pc = |q: V3| j.chest + rc * (q * s);
    let e = |q: V3, r: V3| Ellipsoid(pc(q), r * s, rc);
    let up = rc * v(0.0, 0.0, 1.0);
    let fwd = rc * v(0.0, -1.0, 0.0);
    let outer =
        Union(vec![Box::new(e(v(0.0, 0.15, 1.6), v(5.6, 3.55, 2.55))), Box::new(e(v(0.0, 1.4, 0.2), v(4.6, 2.7, 2.7)))], 0.8 * s);
    // hem: lower at the back than the front
    let hem_n = -(up + fwd * 0.28).unit();
    let m = Inter(outer, Plane(pc(v(0.0, 0.0, 0.15)), hem_n.unit()), 0.15 * s);
    // V opening at the front
    let vv = Union(vec![Box::new(Cone(pc(v(0.0, -3.5, -1.5)), pc(v(0.0, -2.6, 2.1)), 0.4 * s, 1.0 * s))], 0.0);
    vec![add(Diff(m, vv, 0.25 * s), 0.35)]
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 49;
    let mut st = State::default();
    let dd = DIAM;
    let (_r_b, hh, _r_top) = base_dims(dd);
    let h = cfg.vox(cfg.pick(0.103, 0.106));
    let (p, g) = pose(hh);
    let mut jj = p.solve();
    let s = jj.s;
    let _rng = Rng::new(seed);
    let (mut ops, mut det) = (vec![], vec![]);
    ops.extend(pose::torso(&jj, 0.0, 1.0));
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jj, sx, 1.15, false));
        ops.extend(pose::leg(&jj, sx, 1.08));
        let (b, d) = pose::boot_ops(&jj, sx, true, 0.42, g);
        ops.extend(b);
        det.extend(d);
    }
    let (hb, hd) = bandit::head_ops(cfg, &jj, false, false, 1.0, 0.8, false);
    let pp = |q: V3| jj.on_head(q);
    ops.extend(hb);
    det.extend(hd);
    // short beard and moustache on the face inside the hood
    let (rhrh, hs) = (jj.rh, jj.hs);
    let e = |q: V3, r: V3| Ellipsoid(pp(q), r * hs, rhrh);
    let mut beard =
        vec![add(e(v(0.0, -1.55, -1.6), v(1.45, 0.75, 0.95)), 0.35), add(e(v(0.0, -1.95, -2.15), v(0.75, 0.45, 0.55)), 0.3)];
    for sx in [-1.0, 1.0] {
        beard.push(add(
            Cone(pp(v(sx * 0.1, -2.42, -1.18)), pp(v(sx * 0.72, -2.2, -1.55)), 0.2 * hs, cfg.r_feature(0.15 * hs)),
            0.08,
        ));
    }
    // weathering: a scar through the left eyebrow, combed grooves through the beard
    det.push(sub(Cone(pp(v(0.38, -2.2, 0.75)), pp(v(0.9, -2.05, -0.35)), 0.07 * hs, 0.07 * hs), 0.03));
    for (_i, x) in linspace(-1.0, 1.0, 9).enumerate() {
        beard.push(sub(
            Cone(
                pp(v(x, -2.0 - 0.25 * (1.0 - x.abs()), -1.35)),
                pp(v(x * 0.85, -2.05 - 0.2 * (1.0 - x.abs()), -1.95)),
                0.045 * hs,
                0.045 * hs,
            ),
            0.02,
        ));
    }
    let (hood, hood_det) = bandit::hood_ops(cfg, &jj);
    let feather = feather_ops(cfg, &jj, &pp);
    let mantle = mantle_ops(&jj);
    let pel = jj.pelvis;
    let skirt = Skirt {
        c: v(pel[0], pel[1] - 0.15, 0.0),
        rx: 3.15 * s,
        ry: 2.35 * s,
        z_top: pel[2] + 0.9,
        z_bot: pel[2] - 3.1 * s,
        t: cfg.pick(0.85, 1.1),
        flare: 0.17,
        open: (0.06, 0.2),
        folds: (0.14, 12.0),
        hem_amp: 0.12,
        vent: 0.14,
        yaw: -10.0,
    };
    // bow (left hand), arrow nocked, right hand on the string
    let lh = jj.hand[1.0];
    let b_up = v(0.22, 0.55, 1.0).unit(); // top limb canted back toward the shoulder: arrow points forward and down
    let b_back = v(-0.3, 1.0, -0.45).unit();
    let gg = lh;
    let _rh = jj.hand[-1.0];
    let (bow, (t_top, t_bot, _)) = garb::bow_ops(cfg, gg, b_up, b_back, 15.0, 1.2, 0.0, None);
    let smid = gg + b_back * 3.0 + b_up * 0.7;
    let n_bow = bow.len() - 2;
    let mut bow = bow.into_iter().take(n_bow).collect::<Vec<_>>();
    let rs = cfg.pick(0.34, 0.54);
    bow.push(add(Cone(t_top, smid, rs, rs), 0.04));
    bow.push(add(Cone(t_bot, smid, rs, rs), 0.04));
    let rest = gg + b_up * 1.35 - b_back * 0.1 + b_up.cross(b_back) * 0.0;
    let ad = (rest - smid).unit();
    let arrow = garb::arrow_ops(cfg, smid - ad * 0.1, ad, (rest - smid).len() + 3.4, 1.0, false, seed, true, true);
    let (fb_l, fd_l) = pose::fist(cfg, gg, b_up, -b_back + v(0.6, 0.0, 0.0), s * 0.95);
    // draw hand: fingers hooked on the string at the nock
    let rh = smid + b_back * 0.75 - b_up * 0.05;
    let (fb_r, fd_r) = pose::fist(cfg, rh, b_up, b_back - v(0.4, 0.0, 0.0), s * 0.9);
    let j2 = Pose { hand: Sides(rh + b_back * 0.3, jj.hand[1.0]), ..p }.solve();
    (jj.elbow[-1.0], jj.wrist[-1.0], jj.hand[-1.0]) = (j2.elbow[-1.0], j2.wrist[-1.0], j2.hand[-1.0]);
    // arms were built from J before: rebuild the right arm
    let mut ops = pose::torso(&jj, 0.0, 1.0);
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jj, sx, 1.15, false));
        ops.extend(pose::leg(&jj, sx, 1.08));
        let (b, _dd2) = pose::boot_ops(&jj, sx, true, 0.42, g);
        ops.extend(b);
    }
    ops.extend(bandit::head_ops(cfg, &jj, false, false, 1.0, 0.8, false).0);
    // quiver on the back, mouth over the right shoulder
    let rc = jj.rc;
    let pc = |q: V3| jj.chest + rc * (q * s);
    let (q_top, q_bot) = (pc(v(-2.0, 3.1, 3.2)), pc(v(1.6, 2.6, -3.4)));
    let quiver = garb::quiver_ops(cfg, q_bot, q_top, 1.05, 6, 1.0, seed);
    // rabbits on the right hip
    let rp = jj.rp;
    let out = (rp * v(-1.0, -0.1, 0.0)).unit();
    let tie = pel + rp * (v(0.0, 0.0, 1.25) * s) + out * 4.05 * s;
    let mut rabbits: Vec<Op> = Vec::new();
    for (_i, (dy, sd)) in [(-0.6, 0.1), (0.75, -0.1)].into_iter().enumerate() {
        let t = tie + rp * v(0.0, dy, 0.0) * s;
        let down = (v(0.0, 0.0, -1.0) + out * 0.34 + rp * v(0.0, sd, 0.0)).unit();
        rabbits.extend(garb::rabbit_ops(cfg, t, down, out, 0.8));
    }
    rabbits.push(add(Ring(tie + out * 0.1, (rp * v(0.0, 1.0, 0.0)).unit(), 0.5, cfg.r_feature(0.22)), 0.06)); // cord loop
    rabbits.push(add(Cone(tie - out * 1.4, tie + out * 0.3, cfg.r_haft(0.3), cfg.r_haft(0.3)), 0.08)); // cord to the belt
    // fern on the base
    let mut fern: Vec<Op> = Vec::new();
    let froot = v(-6.2, -3.8, hh - 0.1);
    for (i, ang) in [-30.0_f64, 10.0, 45.0, 80.0].into_iter().enumerate() {
        let a = (ang + 200.0).to_radians();
        let d0 = v(a.cos(), a.sin(), 0.0);
        let pts = linspace(0.0, 4.6 - 0.4 * i as f64, 8)
            .map(|l| froot + d0 * l + v(0.0, 0.0, 1.6 * (PI * l / 5.2).sin()))
            .collect::<Vec<_>>();
        fern.extend(townsfolk::tube_ops(&pts, &[cfg.r_haft(0.3)], 0.06));
        for (j, q) in pts[1..pts.len() - 1].iter().copied().enumerate() {
            let sd = d0.cross(v(0.0, 0.0, 1.0));
            for sg in [-1.0, 1.0] {
                let l = 0.9 * (1.0 - j as f64 / 7.0);
                fern.push(add(
                    FlatCone::new(
                        q,
                        q + sd * sg * l + d0 * 0.35 - v(0.0, 0.0, 0.2),
                        cfg.pick(0.36, 0.55),
                        cfg.pick(0.2, 0.46),
                        cfg.pick(0.78, 1.05),
                        d0,
                    )
                    .rounded(0.2),
                    0.06,
                ));
            }
        }
    }
    let props = base_props(cfg, hh, seed);
    let (los, his) = townsfolk::bounds(
        &[&ops, &det, &hood, &mantle, &beard, &feather, &props, &fb_l, &fb_r, &bow, &arrow, &quiver, &rabbits, &fern],
        &[&skirt],
    );
    let (mut lo, hi) = ((los) - V3::splat(1.2), (his) + V3::splat(1.2));
    lo[2] = lo[2].max(hh - 1.0);
    let mut f = Field::new(lo, hi, h);
    townsfolk::apply_padded(&mut f, &ops, 2.5);
    f.add(&skirt, 0.25);
    garb::cloth_noise(&mut f, seed, 0.05, 1.4, &[(jj.head, 2.9 * s)]);
    f.apply_each(&det);
    f.apply_each(&beard);
    f.apply_each(&hood);
    f.apply_each(&hood_det);
    jerkin_details(cfg, &mut f, &jj)?;
    hunter_extras(cfg, &mut f, &jj, seed)?;
    f.apply_each(&mantle);
    // fur on the mantle: clumps flowing down and outward from the neck
    let up_c = rc * v(0.0, 0.0, 1.0);
    let caps =
        vec![(pc(v(-3.6, 0.6, 1.0)), pc(v(3.6, 0.6, 1.0)), 2.4 * s), (pc(v(0.0, 1.6, 0.2)), pc(v(0.0, 1.6, 2.0)), 2.6 * s)];
    townsfolk::fur_region_pass(&mut f, &caps, -up_c, seed + 7, 0.4, 3.0, 0.2, 0.6, &[(jj.head, jj.head + up_c * 0.1, 2.4 * s)]);
    // toggle at the throat: an antler tine through a loop
    let tq = pc(v(0.0, -2.35, 2.2));
    f.add(
        Cone(
            tq - rc * v(0.85, 0.0, 0.15) * s,
            tq + rc * v(0.85, 0.0, -0.1) * s,
            cfg.r_feature(0.25 * s),
            cfg.r_feature(0.18 * s),
        ),
        0.06,
    );
    f.apply_each(&quiver);
    // quiver strap: right shoulder (over the quiver mouth) across the chest to the left hip
    let ax = rc * v(-0.72, 0.0, 0.7).unit();
    let strap = pose::surface_ring(&f, jj.chest - up_c * 0.4 * s, ax, rc * v(0.0, -1.0, 0.0), 48, 0.05, 10.0, None);
    let strap = strap.iter().copied().filter(|&q| (q - jj.chest).dot(rc * v(0.0, -1.0, 0.0)) > -0.5 * s).collect::<Vec<_>>();
    pose::add_strap(&mut f, &strap, jj.chest, 0.95 * s, cfg.fdm_min(0.34 * s, 1.0), false, 0.1, 2.5);
    f.apply_each(&rabbits);
    f.apply_each(&fb_l);
    f.apply_each(&fd_l);
    f.apply_each(&fb_r);
    f.apply_each(&fd_r);
    f.apply_each(&bow);
    f.apply_each(&arrow);
    f.apply_each(&fern);
    f.apply_each(&feather);
    f.apply_each(&props);
    f.map(|w, dist| dist.max(hh - 0.6 - w[2]));
    let m_body = f.to_solid()?;
    st.crown = jj.crown[2] - hh;
    let base = textured_base(dd, Style::Earth, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", st.crown)])
}

fn jerkin_details(cfg: &Cfg, f: &mut Field, j: &Joints) -> Result<()> {
    let s = j.s;
    let (rc, rp) = (j.rc, j.rp);
    let _up_c = rc * v(0.0, 0.0, 1.0);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    let wc = j.pelvis + rp * (v(0.0, 0.0, 1.35) * s);
    let belt = pose::surface_ring(f, wc, rp * v(0.0, 0.0, 1.0), rp * v(0.0, -1.0, 0.0), 40, 0.12, 12.0, None);
    pose::add_strap(f, &belt, wc, 0.8 * s, cfg.fdm_min(0.4 * s, 1.0), true, 0.1, 2.5);
    let fp = rp * v(0.0, -1.0, 0.0);
    let upp = rp * v(0.0, 0.0, 1.0);
    if !belt.is_empty() {
        let front = belt
            .iter()
            .copied()
            .min_by(|&a, &b| a.dot(rp * v(0.0, 1.0, 0.0)).total_cmp(&b.dot(rp * v(0.0, 1.0, 0.0))))
            .expect("a point");
        let mb = M3([0, 1, 2].map(|i| basis(fp, upp).0[[0, 2, 1][i]]));
        f.add(Cuboid(front + fp * 0.25 * s, v(0.55 * s, cfg.fdm_min(0.22 * s, 0.5), 0.5 * s), 0.12 * s, mb), 0.08);
        f.sub(Cuboid(front + fp * 0.45 * s, v(0.32, 0.2, 0.28) * s, 0.06 * s, mb), 0.04);
    }
    // knife in a sheath on the left hip, angled forward
    let a = 70.0_f64.to_radians();
    let d = rp * v(a.sin(), -a.cos(), 0.0);
    let mut q = f.surface_point(wc - upp * 0.3 * s, d, 8.0).ok_or("no surface here")?;
    let ax = (-upp + fp * 0.35).unit();
    let c = q + d * 0.45 * s;
    f.add(
        Cuboid(
            c + ax * 1.2 * s,
            v(0.42 * s, cfg.fdm_min(0.3 * s, 0.55), 1.45 * s),
            0.2 * s,
            M3([basis(ax, d).0[0], basis(ax, d).0[1], basis(ax, d).0[2]]),
        ),
        0.08,
    );
    f.add(Cone(c - ax * 0.3 * s, c - ax * 1.6 * s, cfg.r_haft(0.3 * s), cfg.r_haft(0.3 * s)), 0.05); // handle
    f.add(Sphere(c - ax * 1.7 * s, cfg.r_feature(0.36 * s)), 0.04);
    f.add(Cone(c - ax * 0.2 * s - fp * 0.0, c - ax * 0.35 * s, 0.52 * s, 0.52 * s), 0.04); // guard collar
    // laced front
    let mut pts: Vec<V3> = Vec::new();
    for z in [-2.2, -1.4, -0.6, 0.2] {
        q = f.surface_point(j.chest + rc * (v(0.0, 0.0, z) * s), fwd_c, 6.0).ok_or("no surface here")?;
        pts.push(q);
    }
    for (aa, b) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
        let sd = rc * v(0.36, 0.0, 0.0) * s;
        f.add(Cone(aa - sd, b + sd, cfg.r_feature(0.13 * s), cfg.r_feature(0.13 * s)), 0.04);
        f.add(Cone(aa + sd, b - sd, cfg.r_feature(0.13 * s), cfg.r_feature(0.13 * s)), 0.04);
    }
    for sx in [-1.0, 1.0] {
        // front edges of the jerkin
        pts = vec![];
        for z in linspace(-3.4, 1.2, 8) {
            q = f
                .surface_point(j.chest + rc * (v(sx * 0.7 * (1.0 - 0.1 * z), 0.0, z) * s), fwd_c, 6.0)
                .ok_or("no surface here")?;
            pts.push(q);
        }
        for (aa, b) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
            f.add(Cone(aa, b, cfg.r_feature(0.16 * s), cfg.r_feature(0.16 * s)), 0.1);
        }
    }
    for sx in [-1.0, 1.0] {
        // stitched side seams
        for z in linspace(-2.4, 1.0, 8) {
            q = f.surface_point(j.chest + rc * (v(0.0, 0.2, z) * s), rc * v(sx, 0.15, 0.0), 6.0).ok_or("no surface here")?;
            f.sub(Sphere(q, 0.1 * s), 0.03);
        }
    }
    for sx in [-1.0, 1.0] {
        pose::sleeve_folds(f, j.elbow[sx], j.sh[sx], 0.98 * s, 2, s, j.wrist[sx] - j.elbow[sx]);
        pose::sleeve_folds(f, j.knee[sx], j.hip[sx], 1.2 * s, 2, s, j.ankle[sx] - j.knee[sx]);
    }
    // archer's bracer on the bow (left) forearm, laced on the inside; a plain cuff on the right
    for sx in [-1.0, 1.0] {
        let (el, wr) = (j.elbow[sx], j.wrist[sx]);
        let (aa, b) = (wr + (el - wr) * 0.06, wr + (el - wr) * (if sx == 1.0 { 0.7 } else { 0.3 }));
        f.add(Cone(aa, b, 0.88 * s, 1.0 * s), 0.06);
        let [u, vv, _w] = basis(b - aa, v(0.0, 0.0, 1.0)).0;
        if sx == 1.0 {
            for t in linspace(0.15, 0.85, 5) {
                let c0 = aa + (b - aa) * t;
                f.add(
                    Cone(
                        c0 - vv * 0.95 * s - u * 0.3 * s,
                        c0 - vv * 0.95 * s + u * 0.3 * s,
                        cfg.r_feature(0.1 * s),
                        cfg.r_feature(0.1 * s),
                    ),
                    0.03,
                );
            }
        }
        for t in [0.02, 0.98] {
            f.add(
                Cone(aa + (b - aa) * (t - 0.02), aa + (b - aa) * (t + 0.02), (0.94 + 0.12 * t) * s, (0.94 + 0.12 * t) * s),
                0.04,
            );
        }
    }
    Ok(())
}

/// Pheasant tail feather tucked into the left side of the hood, sweeping back and up: a quill and
/// a tapering vane with barbs cut on the slant, bands across it.
fn feather_ops(cfg: &Cfg, j: &Joints, p: &dyn Fn(V3) -> V3) -> Vec<Op> {
    let (rh, _hs) = (j.rh, j.hs);
    let b = p(v(2.2, -0.35, 0.55));
    let d = (rh * v(0.1, 1.0, 0.3)).unit();
    let side = d.cross(rh * v(1.0, 0.0, 0.0)).unit(); // vane lies flat against the hood's side
    let l: f64 = 5.4;
    let mut ops = vec![add(Cone(b - d * 0.6, b + d * l, cfg.r_feature(0.22), cfg.r_feature(0.16)), 0.05)]; // quill
    let t = cfg.pick(0.7, 1.05);
    ops.push(add(FlatCone::new(b + d * 0.9, b + d * l, 0.72, 0.22, t, side).rounded(0.2), 0.14)); // vane
    let nrm = d.cross(side);
    for i in 0..8 {
        // barbs: slanted grooves on both halves of the vane
        let c = b + d * (1.4 + 0.52 * i as f64);
        for sg in [-1.0, 1.0] {
            let f0 = c + side * sg * 0.08 + nrm * (t * 0.5);
            let f1 = c + side * sg * 0.6 + d * 0.35 + nrm * (t * 0.5);
            ops.push(sub(Cone(f0, f1, 0.05, 0.05), 0.02));
        }
    }
    for i in 0..4 {
        // dark bars across the feather read as low ridges
        let c = b + d * (1.9 + 1.05 * i as f64);
        ops.push(add(Cone(c - side * 0.45 + nrm * t * 0.45, c + side * 0.45 + nrm * t * 0.45, 0.08, 0.08), 0.03));
    }
    ops
}

/// Surface point on the belt line at angle `ang` (degrees, 0 = front, 90 = the hunter's left).
fn belt_point(f: &Field, j: &Joints, ang: f64, dz: f64) -> Result<(V3, V3)> {
    let (s, rp) = (j.s, j.rp);
    let wc = j.pelvis + rp * (v(0.0, 0.0, 1.35) * s) + v(0.0, 0.0, dz);
    let a = ang.to_radians();
    let d = rp * v(a.sin(), -a.cos(), 0.0);
    Ok((f.surface_point(wc, d, 8.0).ok_or("no surface here")?, d))
}

fn hunter_extras(cfg: &Cfg, f: &mut Field, jj: &Joints, seed: u64) -> Result<()> {
    let (s, rp, rc) = (jj.s, jj.rp, jj.rc);
    let up = v(0.0, 0.0, 1.0);
    // cross-gartering: two leather thongs spiralling opposite ways up each shin
    for sx in [-1.0, 1.0] {
        let (kn, an) = (jj.knee[sx], jj.ankle[sx]);
        let ax = (kn - an).unit();
        let [u, vv, _w] = basis(ax, v(0.0, -1.0, 0.0)).0;
        for sg in [-1.0, 1.0] {
            let mut pts: Vec<V3> = Vec::new();
            for t in linspace(0.5, 0.9, 13) {
                let c0 = an + (kn - an) * t;
                let ph = sg * 2.0 * PI * 1.6 * (t - 0.5) / 0.4 + (if sg > 0.0 { 0.0 } else { PI });
                let dr = u * ph.cos() + vv * ph.sin();
                let q = f.surface_point(c0, dr, 3.5).ok_or("no surface here")?;
                pts.push(q + dr * 0.05);
            }
            for (aa, b) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
                f.add(Cone(aa, b, cfg.pick(0.34, 0.5), cfg.pick(0.34, 0.5)), 0.06);
            }
        }
        let c0 = an + (kn - an) * 0.92; // tie below the knee, on the outside
        let mut q = f.surface_point(c0, rp * v(sx, 0.0, 0.0), 3.5).ok_or("no surface here")?;
        f.add(Sphere(q, 0.4), 0.06);
        for j in [-1.0, 1.0] {
            f.add(
                Cone(q, q - ax * (1.0 + 0.3 * j) + rp * v(sx * 0.3, j * 0.25, 0.0), cfg.pick(0.36, 0.5), cfg.pick(0.36, 0.5)),
                0.05,
            );
        }
        // horn toggles down the outside of the boot shaft
        let bt = an + (kn - an) * 0.42;
        for t in [0.15, 0.5, 0.85] {
            let c1 = an + (bt - an) * t;
            let dt = (rp * v(sx * 0.8, -0.6, 0.0)).unit();
            q = f.surface_point(c1, dt, 3.5).ok_or("no surface here")?;
            f.add(
                Cone(q - dt * 0.1 - ax * 0.38, q - dt * 0.1 + ax * 0.38, cfg.r_feature(0.24 * s), cfg.r_feature(0.24 * s)),
                0.14,
            );
        }
    }
    // leather patch sewn on the forward (left) knee
    let kn = jj.knee[1.0];
    let out = (kn - (jj.hip[1.0] + jj.ankle[1.0]) / 2.0).unit();
    let mut q = f.surface_point(kn, out, 3.5).ok_or("no surface here")?;
    let m = basis(out, jj.hip[1.0] - kn);
    f.add(Cuboid(q - out * 0.2, v(0.95, 1.05, 0.3), 0.25, m), 0.16);
    for i in 0..14 {
        let a = 2.0 * PI * i as f64 / 14.0;
        f.sub(Sphere(q + out * 0.06 + m.0[0] * 0.78 * a.cos() + m.0[1] * 0.88 * a.sin(), 0.09), 0.03);
    }
    // cut-leather fringe round the hem of the split skirt
    let pel = jj.pelvis;
    let zh = pel[2] - 3.1 * s;
    for th in (0..15).map(|i| (-PI) + (PI - (-PI)) * i as f64 / 15.0) {
        let d = rp * v(th.sin(), -th.cos(), 0.0);
        let Some(q) = f.surface_point(v(pel[0], pel[1] - 0.15, zh + 0.9), d - up * 0.15, 6.0) else { continue };
        if q[2] > zh + 1.6 {
            continue;
        }
        if (th.abs() - PI).abs() < 0.75 || th.abs() < 0.75 {
            continue; // the fox tail hangs over the back of the hem
        }
        let tg = up.cross(d);
        for o in [-0.45, 0.45] {
            // scalloped (cut) leather edge: pairs of round notches
            f.sub(Sphere(q - up * 0.95 + tg * o, 0.33), 0.04);
        }
    }
    // jerkin back: centre seam and yoke stitching
    let fwd = rc * v(0.0, -1.0, 0.0);
    let _upc = rc * v(0.0, 0.0, 1.0);
    for z in linspace(-3.2, 1.6, 14) {
        q = f.surface_point(jj.chest + rc * (v(0.0, 0.0, z) * s), -fwd, 8.0).ok_or("no surface here")?;
        f.sub(Sphere(q, 0.11), 0.03);
    }
    // drape folds in the hood: grooves and ridges running from the face opening back over the
    // skull to the nape, traced on the built surface so they follow the cloth
    let (rh, hs, hc) = (jj.rh, jj.hs, jj.head);
    for (_i, (a, kind)) in [(-25.0_f64, "sub"), (25.0, "sub")].into_iter().enumerate() {
        let ar = a.to_radians();
        let mut pts: Vec<V3> = Vec::new();
        for mut t in linspace(0.0, 1.0, 9) {
            t = 0.18 + 0.82 * t;
            let loc = v(ar.sin() * (1.0 - 0.15 * t), -0.85 + 3.2 * t, ar.cos() * (1.0 - 0.55 * t) - 0.1 - 0.9 * t * t);
            let dr = rh * loc;
            q = f.surface_point(hc, dr, 6.0).ok_or("no surface here")?;
            pts.push(q - dr.unit() * (if kind == "sub" { 0.04 } else { 0.0 }));
        }
        let r0 = if kind == "sub" { 0.11 * hs } else { 0.09 * hs };
        for (j, (aa, b)) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()).enumerate() {
            let taper = (PI * (j as f64 + 0.5) / (pts.len() as f64 - 1.0).max(1.0)).sin();
            if kind == "add" {
                f.add(Cone(aa, b, r0 * (0.4 + 0.6 * taper), r0 * (0.4 + 0.6 * taper)), 0.08)
            } else {
                f.sub(Cone(aa, b, r0 * (0.4 + 0.6 * taper), r0 * (0.4 + 0.6 * taper)), 0.08)
            };
        }
    }
    // belt gear: hunting horn (left rear), fox tail (back), flap pouch (right rear)
    let (q, d) = belt_point(f, jj, 128.0, 0.0)?;
    let tg = up.cross(d).unit(); // along the waist toward the back
    let m0 = q + d * 0.85 - up * 0.9 - tg * 1.6;
    let cc = q + d * 1.5 - up * 3.1 - tg * 0.7;
    let m2 = q + d * 1.45 - up * 3.2 + tg * 1.5;
    let pts =
        linspace(0.0, 1.0, 12).map(|t| m0 * (1.0 - t).powi(2) + cc * (2.0 * (1.0 - t) * t) + m2 * (t * t)).collect::<Vec<_>>();
    let rs = (0..12).map(|i| cfg.r_haft(0.3) + (1.05 - cfg.r_haft(0.3)) * (i as f64 / 11.0).powf(1.6)).collect::<Vec<_>>();
    for i in 0..10 {
        f.add(Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), 0.05);
    }
    let bd = (pts[pts.len() - 1] - pts[pts.len() - 2]).unit();
    let (e0, e1) = (pts[pts.len() - 2], pts[pts.len() - 1]);
    // flared bell, cut flat at the mouth, with a shallow open mouth and a rolled brass rim
    f.add(Inter(Cone(e0, e1 + bd * 0.4, rs[rs.len() - 2], rs[rs.len() - 1] + 0.15), Plane(e1, bd.unit()), 0.08), 0.05);
    f.add(Ring(e1 - bd * 0.3, bd.unit(), rs[rs.len() - 1] - 0.05, cfg.r_feature(0.3)), 0.12);
    f.sub(Sphere(e1 + bd * 0.4, 0.62), 0.06);
    for i in [3, 8] {
        // brass bands with the cord rings
        let bdbd = (pts[i + 1] - pts[i - 1]).unit();
        f.add(Ring(pts[i], bdbd.unit(), rs[i] - 0.05, cfg.r_feature(0.3)), 0.08);
        f.add(
            Cone(
                pts[i] + up * rs[i],
                q + d * 0.3 + tg * (if i == 8 { 0.5 } else { -0.5 }),
                cfg.pick(0.37, 0.5),
                cfg.pick(0.37, 0.5),
            ),
            0.06,
        ); // carrying cord
    }
    f.add(Cone(m0, m0 - (pts[1] - m0).unit() * 0.5, cfg.r_haft(0.32), cfg.r_haft(0.38)), 0.04); // mouthpiece
    f.add(Sphere(q + d * 0.3, 0.42), 0.06); // cord knot on the belt
    let (q, d) = belt_point(f, jj, 194.0, 0.0)?;
    let tg = up.cross(d).unit();
    let (mut pts, mut caps) = (vec![], vec![]);
    for t in linspace(0.0, 1.0, 9) {
        let p = q + d * (0.5 + 0.9 * (PI * t * 0.8).sin()) - up * 4.3 * t + tg * 0.7 * t * t;
        pts.push(p);
    }
    let rr = vec![0.6, 0.9, 1.05, 1.1, 1.05, 0.95, 0.82, 0.68, 0.55];
    for i in 0..8 {
        f.add(Cone(pts[i], pts[i + 1], rr[i], rr[i + 1]), 0.25);
        if i < 7 {
            caps.push((pts[i], pts[i + 1], rr[i] + 0.6));
        }
    }
    townsfolk::fur_region_pass(f, &caps, -up, seed + 31, 0.34, 3.4, 0.12, 0.6, &[]);
    f.add(Ring(pts[0] - up * 0.15, (pts[1] - pts[0]).unit(), 0.5, cfg.r_feature(0.18)), 0.04); // binding
    let (q, d) = belt_point(f, jj, 222.0, -0.2)?;
    let tg = up.cross(d).unit();
    let m = M3([tg, d, up]);
    let c = q + d * 0.55 - up * 0.95;
    f.add(Cuboid(c, v(1.05, 0.6, 1.05), 0.32, m), 0.12);
    f.add(Cuboid(c + d * 0.5 + up * 0.35, v(1.1, 0.3, 0.75), 0.22, m), 0.1); // flap
    f.add(
        Cone(
            c + d * 0.8 - up * 0.25 - tg * 0.45,
            c + d * 0.8 - up * 0.25 + tg * 0.45,
            cfg.r_feature(0.19 * s),
            cfg.r_feature(0.19 * s),
        ),
        0.08,
    ); // toggle
    for x in linspace(-0.85, 0.85, 7) {
        f.sub(Sphere(c + d * 0.8 + tg * x + up * 0.95, 0.08), 0.02); // stitches along the flap fold
    }
    Ok(())
}

/// Cloven deer slots in a line across the earth, a forked twig, a mossy stone.
fn base_props(cfg: &Cfg, h: f64, seed: u64) -> Vec<Op> {
    let mut ops: Vec<Op> = Vec::new();
    for (_i, (x, y, a)) in [(5.6, 6.6, 200.0_f64), (7.6, 4.0, 205.0), (2.9, 8.6, 195.0)].into_iter().enumerate() {
        let r = a.to_radians();
        let fw = v(r.cos(), r.sin(), 0.0);
        let sd = v(-fw[1], fw[0], 0.0);
        let c = v(x, y, h + 0.05);
        for sg in [-1.0, 1.0] {
            // two half-hearts, points forward
            ops.push(sub(Ellipsoid(c + sd * sg * 0.32, v(0.3, 0.75, 0.32), basis(v(0.0, 0.0, 1.0), fw)), 0.05));
            ops.push(sub(Sphere(c + sd * sg * 0.3 - fw * 1.1, 0.2), 0.04)); // dew claws
        }
    }
    let tw = vec![v(-2.4, 7.9, h + 0.25), v(-4.6, 6.6, h + 0.4), v(-7.2, 5.4, h + 0.3)];
    ops.extend(townsfolk::tube_ops(&tw, &[cfg.r_haft(0.5), cfg.r_haft(0.45), cfg.r_haft(0.4)], 0.08));
    ops.extend(townsfolk::tube_ops(&[tw[1], v(-5.6, 8.3, h + 0.45)], &[cfg.r_haft(0.36)], 0.06)); // fork
    for p in tw[..2].iter().copied() {
        ops.push(add(Sphere(p, cfg.r_haft(0.55)), 0.06)); // nodes
    }
    let stst = v(8.3, -4.3, h + 0.1);
    ops.push(add(Ellipsoid(stst, v(1.5, 1.15, 0.95), basis(v(0.1, 0.2, 1.0), v(1.0, 0.3, 0.0))), 0.3));
    let mut rng = Rng::new(seed + 9);
    for _ in 0..14 {
        // moss: small bumps over the stone's top
        let a = rng.uniform(0.0, 2.0 * PI);
        let rr = rng.uniform(0.0, 0.95);
        ops.push(add(Sphere(stst + v(a.cos() * rr * 1.2, a.sin() * rr, 0.8 - 0.35 * rr * rr), 0.22), 0.1));
    }
    ops
}
