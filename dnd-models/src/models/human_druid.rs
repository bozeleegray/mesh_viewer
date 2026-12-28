//! Human Druid (#46), Medium, 25 mm base: a calm, weathered druid standing weight-on-one-leg, a gnarled
//! staff in his right hand (the head splits into four roots clutching a crystal), a seedling growing from
//! his open left palm, and a raven perched on his left shoulder.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::Style;
use crate::bases::base_dims;
use crate::bases::textured_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::UP;
use crate::geom::V3;
use crate::geom::basis;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::v;
use crate::kits::bandit;
use crate::kits::biped;
use crate::kits::garb;
use crate::kits::garb::Dress;
use crate::kits::human;
use crate::kits::parts;
use crate::kits::place::Union;
use crate::kits::pose;
use crate::kits::pose::Joints;
use crate::kits::pose::Pose;
use crate::kits::pose::Sides;
use crate::kits::prims::Blade;
use crate::kits::prims::Diff;
use crate::kits::prims::Inter;
use crate::kits::prims::Plane;
use crate::kits::townsfolk;
use crate::kits::wizard::Crystal;
use crate::rng::Rng;
use crate::sdf::Cone;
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
const CROWN: f64 = 30.9;
fn rotz(deg: f64) -> M3 {
    let a = deg.to_radians();
    M3([v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0), v(0.0, 0.0, 1.0)])
}

fn rotx(deg: f64) -> M3 {
    let a = deg.to_radians();
    M3([v(1.0, 0.0, 0.0), v(0.0, a.cos(), a.sin()), v(0.0, -a.sin(), a.cos())])
}

fn fm(cfg: &Cfg, x: f64, m: f64) -> f64 {
    if cfg.fdm { x.max(m) } else { x }
}

/// Ellipsoid with its long radius rl along long_dir, thin radius rt along thin_hint, width rw.
fn long_ell(c: V3, long_dir: V3, thin_hint: V3, rl: f64, rw: f64, rt: f64) -> impl Prim + 'static {
    Ellipsoid(c, v(rw, rt, rl), basis(long_dir, thin_hint))
}

fn pose(h: f64) -> (Pose, f64) {
    let s: f64 = 1.0;
    let g = h - 0.15;
    let za = g + 1.35 * s;
    let mut p = Pose {
        scale: s,
        pelvis: v(-0.4, 0.5, 0.0),
        pelvis_rot: v(0.0, 4.0, 0.0),
        chest_rot: v(0.0, -3.0, 0.0),
        head_rot: v(4.0, 0.0, 12.0),
        head_scale: 1.14,
        ankle: Sides(v(-1.7, 0.3, za), v(2.4, -1.1, za)),
        toe: Sides(v(-0.17, -0.98, 0.0), v(15.0_f64.to_radians().sin(), -15.0_f64.to_radians().cos(), 0.0)),
        hand: Sides(v(-4.6, -3.8, h + 17.0), v(3.6, -4.2, h + 15.5)),
        elbow_pole: Sides(v(-0.6, 1.0, -0.4), v(0.7, 0.9, -0.5)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(-0.4, 0.5, h + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p, g)
}

/// Short shoulder mantle: a rounded shell over the shoulders to mid-upper-arm and mid-back, open at
/// the throat. Returns the prim.
fn mantle_prim(j: &Joints) -> impl Prim + 'static {
    let (s, rc) = (j.s, j.rc);
    let pc = |q: V3| j.chest + rc * (q * s);
    let e = |q: V3, r: V3| Ellipsoid(pc(q), r * s, rc);
    let up = rc * UP;
    let fwd = rc * v(0.0, -1.0, 0.0);
    let mut parts: Vec<Box<dyn Prim>> = vec![
        Box::new(e(v(0.0, 0.3, 1.9), v(4.6, 2.5, 1.95))),
        Box::new(e(v(0.0, 0.2, -0.2), v(3.85, 2.7, 2.75))),
        Box::new(e(v(0.0, 0.8, 0.8), v(3.0, 2.2, 2.7))),
    ];
    for sx in [-1.0, 1.0] {
        let (sh, el) = (j.sh[sx], j.elbow[sx]);
        parts.push(Box::new(Cone(sh + v(0.0, 0.0, 0.2), sh.lerp(el, 0.55), 2.0 * s, 1.7 * s)));
    }
    let outer = Union(parts, 0.5 * s);
    let m = Inter(outer, Plane(pc(v(0.0, 0.0, -0.5)), (-up + fwd * 0.22).unit()), 0.5 * s);
    let vv = Cone(pc(v(0.0, -3.7, -1.2)), pc(v(0.0, -2.4, 3.0)), 0.6 * s, 1.2 * s);
    Diff(m, vv, 0.25 * s)
}

/// Local-chest z of the mantle hem at local y.
fn hem_z(y_local: f64) -> f64 {
    -0.5 - 0.22 * y_local
}

/// Braid lying on the surface: anchors = [(origin, target)] ray pairs, interpolated to n lobes.
fn braid(cfg: &Cfg, f: &mut Field, anchors: &[(V3, V3)], n: usize, beads: bool, tassel: bool) {
    let oo = anchors.iter().copied().map(|(a, _)| a).collect::<Vec<_>>();
    let tt = anchors.iter().copied().map(|(_, b)| b).collect::<Vec<_>>();
    let ts = linspace(0.0, 1.0, n).collect::<Vec<_>>();
    let ia = linspace(0.0, 1.0, anchors.len()).collect::<Vec<_>>();
    let mut pts: Vec<V3> = Vec::new();
    for t in ts.iter().copied() {
        let o = V3(std::array::from_fn(|k| interp(t, &ia, &oo.iter().map(|r| r[k]).collect::<Vec<_>>())));
        let tg = V3(std::array::from_fn(|k| interp(t, &ia, &tt.iter().map(|r| r[k]).collect::<Vec<_>>())));
        if let Some(q) = f.surface_point(o, tg - o, (tg - o).len() + 2.5) {
            pts.push(q);
        }
    }
    if pts.len() < 5 {
        return;
    }
    let nrm = pts.iter().copied().map(|q| human::grad(f, q)).collect::<Vec<_>>();
    let centers = pts.iter().copied().zip(nrm.iter().copied()).map(|(q, nn)| q + nn * 0.22).collect::<Vec<_>>();
    for (i, (c, nn)) in centers.iter().copied().zip(nrm.iter().copied()).enumerate() {
        let a = centers[(i + 1).min(centers.len() - 1)] - centers[i.saturating_sub(1)];
        let tg = a.unit();
        let m = basis(tg, nn) * rotz(if i % 2 != 0 { 25.0 } else { -25.0 });
        f.add(Ellipsoid(c, v(0.62, 0.52, 0.75), m), 0.12);
    }
    if beads && centers.len() >= 9 {
        for (i, kind) in [(4, "wood"), (6, "bone"), (8, "wood")] {
            let (c, nn) = (centers[i], nrm[i]);
            let tg = (centers[i + 1] - centers[i - 1]).unit();
            if kind == "wood" {
                f.add(Sphere(c + nn * 0.12, 0.45), 0.06);
            } else {
                f.add(Cone(c + nn * 0.1 - tg * 0.4, c + nn * 0.1 + tg * 0.4, 0.4, 0.4), 0.05);
                if !cfg.fdm {
                    f.sub(Cone(c + nn * 0.5 - tg * 0.1, c + nn * 0.5 + tg * 0.1, 0.07, 0.07), 0.03);
                }
            }
        }
    }
    if tassel {
        let e = centers[centers.len() - 1];
        f.add(Cone(e, e + v(0.0, 0.0, -1.0), cfg.pick(0.35, 0.6), cfg.pick(cfg.r_feature(0.25), 0.55)), 0.1);
    }
}

/// Upright raven (about 6 mm) on the left shoulder, facing forward-left.
fn raven(cfg: &Cfg, f: &mut Field, j: &Joints) {
    let sh = j.sh[1.0];
    let Some(q) = f.surface_point(sh + v(0.3, 0.0, 0.0), UP, 8.0) else { return };
    let th = fm(cfg, 0.5, 1.25);
    let rv = v(0.45, -0.85, 0.0).unit();
    let side = rv.cross(UP);
    let side = if side[0] > 0.0 { side } else { -side };
    let bd = (rv * 55.0_f64.to_radians().cos() + UP * 55.0_f64.to_radians().sin()).unit();
    let bc = q + bd * 1.05;
    let mb = basis(bd, rv); // columns: side, forward-ish, along the body
    f.add(Ellipsoid(bc, v(0.95, 1.0, 1.5), mb), 0.2); // body
    let hc = bc + bd * 1.6 + rv * 0.15;
    f.add(Sphere(hc, 0.85), 0.25); // head
    let bdh = (rv * 0.97 + UP * -0.05).unit();
    f.add(Sphere(hc + bdh * 0.2 + UP * 0.5, 0.5), 0.3); // forehead bump
    let a0 = hc + bdh * 0.6;
    f.add(Cone(a0, a0 + bdh * 1.3 + UP * -0.4, 0.4, cfg.r_feature(0.15)), 0.1); // thick hooked beak
    f.add(Cone(a0 + UP * -0.15, a0 + bdh * 0.9 + UP * -0.38, 0.3, cfg.r_feature(0.12)), 0.08);
    for sx in [-1.0, 1.0] {
        let e = hc + (side * sx * 0.9 + bdh * 0.45 + UP * 0.2).unit() * 0.85;
        f.add(Sphere(e, 0.16), 0.03); // eyes
        f.sub(Sphere(e + (e - hc).unit() * 0.2, 0.2), 0.03);
    }
    for dx in [-0.25, 0.0, 0.25] {
        // throat feathers
        f.add(Sphere(hc - UP * 0.6 + bdh * 0.4 + side * dx, 0.24), 0.12);
    }
    // folded wings: three overlapping flat feather layers per side, pointing back and down
    for sx in [-1.0, 1.0] {
        let sdv = side * sx;
        for (i, ln) in [1.6, 2.0, 2.4].into_iter().enumerate() {
            let root = bc + bd * (0.7 - 0.35 * i as f64) + sdv * (0.78 + 0.1 * i as f64);
            let dw = (-bd * 1.0 + sdv * 0.12 - rv * 0.1 * i as f64).unit();
            let nw = (sdv - dw * sdv.dot(dw)).unit();
            let pts = [root, root + dw * ln * 0.5, root + dw * ln];
            f.add(Blade::new(&pts, &(if cfg.fdm { [0.55, 0.6, 0.45] } else { [0.35, 0.38, 0.12] }), th, nw), 0.1);
        }
    }
    // tail: three overlapping flat feathers fanning slightly, resting on the mantle
    let tdir0 = (-rv * 1.0 + UP * -0.45).unit();
    for ang in [-10.0, 0.0, 10.0] {
        let dd = rotz(ang) * tdir0;
        let root = bc - bd * 1.25 + UP * 0.1;
        let nt = (UP - dd * UP.dot(dd)).unit();
        f.add(
            Blade::new(
                &[root, root + dd * 0.9, root + dd * 1.8],
                &(if cfg.fdm { [0.55, 0.6, 0.5] } else { [0.28, 0.4, 0.2] }),
                th,
                nt,
            ),
            0.12,
        );
    }
    // feet gripping the mantle
    for sx in [-1.0, 1.0] {
        let top = bc - bd * 1.0 + side * sx * 0.45;
        let Some(p) = f.surface_point(top - UP * 3.0, UP, 6.0) else { continue };
        let nn = human::grad(f, p);
        f.add(Cone(top, p + nn * 0.05, cfg.r_feature(0.2), cfg.r_feature(0.2)), 0.1);
        for ang in [-35.0, 0.0, 35.0] {
            let d = rotz(ang) * rv;
            let d = (d - nn * d.dot(nn)).unit();
            f.add(Cone(p + nn * 0.08, p + d * 0.75 + nn * 0.02, cfg.r_feature(0.2), cfg.r_feature(0.17)), 0.1);
        }
        let d = (-rv - nn * (-rv).dot(nn)).unit();
        f.add(Cone(p + nn * 0.08, p + d * 0.5, cfg.r_feature(0.2), cfg.r_feature(0.17)), 0.1);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 32;
    let dd = DIAM;
    let (_, hh, r_top_) = base_dims(dd);
    let h = cfg.vox(cfg.pick(0.1, 0.103));
    let (p, g) = pose(hh);
    let jj = p.solve();
    let s = jj.s;
    let (hs, rhrh, rc, rp) = (jj.hs, jj.rh, jj.rc, jj.rp);
    let mut rng = Rng::new(seed);
    let pc = |q: V3| jj.chest + rc * (q * s);
    // body, head
    // realism pass: the bandit kit's torso extras (trapezius, neck), muscled arms and naturalistic head
    // with ears, as on the monk; the kit head has its own nose, cheekbones, sockets, lids and lips, so
    // the druid's old nose, cheekbone and eye edits are dropped and only the weathering stays
    let mut ops = pose::torso(&jj, 0.1, 0.95);
    ops.extend(bandit::torso_extra_ops(&jj));
    for sx in [-1.0, 1.0] {
        ops.extend(bandit::arm_ops(&jj, sx, 1.0, true));
    }
    let (hb, hd) = bandit::head_ops(cfg, &jj, false, false, 1.0, 0.0, true);
    let pp = |q: V3| jj.on_head(q);
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r * hs, rhrh);
    let mut face: Vec<Op> = Vec::new();
    for sx in [-1.0, 1.0] {
        face.push(sub(ee(v(sx * 0.85, -1.75, -1.05), v(0.5, 0.4, 0.35)), 0.3)); // hollow under the cheekbones
        for a in [-25.0_f64, 5.0, 32.0] {
            // crow's feet
            let d = v(sx * a.to_radians().cos(), 0.3, a.to_radians().sin());
            let p0 = v(sx * 1.02, -1.92, -0.02);
            face.push(sub(Cone(pp(p0), pp(p0 + d * 0.5), 0.05 * hs, 0.05 * hs), 0.03));
        }
        for j in 0..4 {
            // brow tufts
            let x0 = 0.15 + 0.3 * j as f64;
            face.push(add(
                Cone(
                    pp(v(sx * x0, -2.1, 0.45 + 0.04 * j as f64)),
                    pp(v(sx * (x0 + 0.4), -2.1, 0.55 + 0.1 * j as f64)),
                    cfg.r_feature(0.15 * hs),
                    cfg.r_feature(0.1 * hs),
                ),
                0.05,
            ));
        }
        face.push(sub(Cone(pp(v(sx * 0.45, -2.1, -0.95)), pp(v(sx * 0.75, -2.0, -1.55)), 0.045 * hs, 0.045 * hs), 0.03)); // smile line
    }
    for z in [0.95, 1.2] {
        // faint forehead lines
        let pts_ = linspace(-0.8, 0.8, 7).map(|x| pp(v(x, -2.02 + 0.18 * x * x, z + 0.05 * (x * 3.0).cos()))).collect::<Vec<_>>();
        for (aa, b) in pts_[..pts_.len() - 1].iter().copied().zip(pts_[1..].iter().copied()) {
            face.push(sub(Cone(aa, b, 0.045 * hs, 0.045 * hs), 0.03));
        }
    }
    let uph = rhrh * UP;
    let fwdh = rhrh * v(0.0, -1.0, 0.0);
    let cap = Union(
        vec![Box::new(ee(v(0.0, 0.28, 0.2), v(2.28, 2.55, 2.45))), Box::new(ee(v(0.0, 0.9, -0.9), v(2.0, 1.55, 1.9)))],
        0.5 * hs,
    );
    let cap = Inter(cap, Plane(pp(v(0.0, -1.45, 0.85)), (fwdh * 0.8 - uph * 0.6).unit()), 0.2 * hs); // hairline
    let cap = Inter(cap, Plane(pp(v(0.0, 0.6, -0.35)), (-uph + fwdh * 0.3).unit()), 0.15 * hs); // lower edge: above the ears, down at the nape
    let hair = vec![add(cap, 0.3)];
    // robe
    let pel = jj.pelvis;
    let waist = pel + rp * (v(0.0, 0.0, 1.3) * s);
    let zb = hh + 5.0;
    let robe = Dress {
        c: v(pel[0], pel[1] - 0.05, 0.0),
        rx: 3.2 * s,
        ry: 2.6 * s,
        z_top: waist[2] + 0.6,
        z_bot: zb,
        flare: 0.25,
        folds: (0.26, 12.0),
        hem_amp: 0.25,
        bead: cfg.pick(0.45, 0.7),
        back_bulge: 0.4,
    };
    let mant = mantle_prim(&jj);
    // right hand and staff
    let rh = jj.hand[-1.0];
    let bb = v(-6.0, -4.6, hh - 0.2);
    let sd = (rh - bb).unit();
    let (r_foot, r_top) = (cfg.r_haft(0.7), cfg.r_haft(0.55));
    let rs = r_top;
    let tt = bb + sd * ((jj.crown[2] + 1.0 - bb[2]) / sd[2]);
    let (fb_r, fd_r) = pose::fist(cfg, rh, sd, v(-0.8, 0.45, 0.2), s * 0.95);
    let lh = jj.hand[1.0];
    let hand_l = pose::open_hand(cfg, lh, v(0.1, -1.0, 0.25), v(0.0, 0.0, 1.0), s * 1.0, 1.0);
    let (los, his) = townsfolk::bounds(&[&ops, &hb, &hd, &face, &hair, &fb_r, &hand_l], &[&robe, &mant]);
    let (mut lo, mut hi) = ((los) - V3::splat(1.2), (his) + V3::splat(1.2));
    lo[0] = lo[0].min(-r_top_);
    lo[1] = lo[1].min(-r_top_);
    hi[0] = hi[0].max(r_top_);
    hi[1] = hi[1].max(r_top_);
    lo[2] = hh - 1.0;
    hi[2] = hi[2].max(tt[2] + 6.0);
    let mut f = Field::new(lo, hi, h);
    townsfolk::apply_padded(&mut f, &ops, 2.5);
    f.add(&robe, 0.8);
    // split up the left front: a narrow wedge from the hem to the knee over the forward-left shin
    let (kn, an) = (jj.knee[1.0], jj.ankle[1.0]);
    let zk = kn[2] - 0.2;
    let slit = move |q: V3| {
        let t = ((kn[2] - q[2]) / (kn[2] - an[2])).clamp(0.0, 1.0);
        let cx = kn[0] + (an[0] - kn[0]) * t;
        let cy = kn[1] + (an[1] - kn[1]) * t;
        let w = 0.6 * ((zk - q[2]) / (zk - zb)).clamp(0.0, 1.0); // half width: 0.6 at the hem, 0 at the knee
        ((q[0] - cx).abs() - w).max(q[2] - zk).max((zb - 0.6 - q[2]).max(q[1] - (cy + 0.3)))
    };
    f.sub(Func(slit, v(kn[0] - 2.0, kn[1] - 6.0, zb - 1.5), v(kn[0] + 3.0, kn[1] + 3.0, zk + 0.5)), 0.1);
    // legs below the robe, bare skin
    for sx in [-1.0, 1.0] {
        f.apply_each(&bandit::leg_ops(&jj, sx, 1.0));
        let (body, det) = human::bare_foot_ops(cfg, jj.ankle[sx], jj.toe[sx], g, s, 1.0);
        f.apply_each(&body);
        f.apply_each(&det);
    }
    // sleeves rolled up: a roll near the forearm
    for sx in [-1.0, 1.0] {
        let (el, wr) = (jj.elbow[sx], jj.wrist[sx]);
        let ax = (wr - el).unit();
        f.add(Ring(el.lerp(wr, 0.2), ax.unit(), 0.88 * s, cfg.r_feature(0.3)), 0.2);
    }
    garb::cloth_noise(&mut f, seed, 0.05, 1.4, &[(jj.head, 3.0 * hs)]);
    // mantle
    f.add(&mant, 0.35);
    // head details
    townsfolk::apply_padded(&mut f, &hb, 0.5);
    townsfolk::apply_padded(&mut f, &hd, 0.5);
    f.apply_each(&face);
    f.apply_each(&hair);
    if !cfg.fdm {
        // shallow strand grooves running front to back
        for xs in linspace(-1.9, 1.9, 12) {
            let mut pts_: Vec<V3> = Vec::new();
            for y in linspace(-1.3, 2.0, 7) {
                let dl = v(xs, 0.0, 2.2);
                if let Some(q) = f.surface_point(pp(v(0.0, y, 0.0)), rhrh * dl.unit(), 5.0) {
                    pts_.push(q + (rhrh * dl.unit()).unit() * 0.04);
                }
            }
            for (aa, b) in pts_[..pts_.len() - 1].iter().copied().zip(pts_[1..].iter().copied()) {
                if (b - aa).len() < 1.2 {
                    f.sub(Cone(aa, b, 0.1, 0.1), 0.05);
                }
            }
        }
    }
    // short trimmed beard
    for (qq, rr) in [
        (v(0.0, -1.5, -2.25), v(0.95, 0.8, 0.65)),
        (v(0.0, -0.7, -2.3), v(1.3, 1.2, 0.85)),
        (v(1.0, -1.0, -1.55), v(0.55, 0.9, 0.75)),
        (v(-1.0, -1.0, -1.55), v(0.55, 0.9, 0.75)),
        (v(1.35, -0.2, -0.95), v(0.4, 0.8, 0.8)),
        (v(-1.35, -0.2, -0.95), v(0.4, 0.8, 0.8)),
        (v(0.0, -1.55, -1.1), v(0.7, 0.4, 0.25)),
    ] {
        f.add(ee(qq, rr), 0.4);
    }
    let ctr = pp(v(0.0, -0.7, -1.5));
    for a in linspace(-1.25, 1.25, 11) {
        let mut pts: Vec<V3> = Vec::new();
        for e in [-0.25, -0.75, -1.25] {
            let dl = v(a.sin() * 1.1, -a.cos(), e);
            let q = f.surface_point(ctr, rhrh * dl.unit(), 4.5);
            if let Some(q) = q {
                pts.push(q - (rhrh * dl.unit()).unit() * 0.06);
            }
        }
        if pts.len() == 3 {
            biped::tube(
                &mut f,
                &pts,
                &[cfg.pick(0.26, 0.5), cfg.pick(0.25, 0.5), cfg.pick(0.22, 0.5)],
                cfg.pick(0.12, 0.25),
                false,
            );
        }
    }
    // hood folded on the upper back, two blended ellipsoids with a fold groove
    let hood_c = f.surface_point(pc(v(0.0, 0.4, 1.5)), rc * v(0.0, 1.0, 0.0), 8.0);
    if let Some(hq) = hood_c {
        let bk = rc * v(0.0, 1.0, 0.0);
        let mh = rc;
        f.add(Ellipsoid(hq + bk * 0.25 + UP * 0.35, v(2.5, 1.4, 1.5), mh), 0.5);
        f.add(Ellipsoid(hq + bk * 0.45 - UP * 0.95, v(2.3, 1.3, 1.1), mh * rotz(8.0)), 0.5);
        f.sub(Cone(hq + bk * 1.7 + rc * v(-2.4, 0.0, -0.35), hq + bk * 1.75 + rc * v(2.4, 0.0, -0.15), 0.14, 0.14), 0.1);
    }
    // leaves on the mantle: four staggered rows, feathers in the bottom row
    let ravsite = f.surface_point(jj.sh[1.0] + v(0.3, 0.0, 0.0), UP, 8.0);
    let mut leaves: f64 = 0.0;
    for row in 0..3 {
        let n_row = if cfg.fdm { 10 } else { 16 };
        let sc = cfg.pick(1.0, 1.3);
        let step = (2.0 * PI - 2.0 * 26.0_f64.to_radians()) / n_row as f64;
        for j in 0..n_row {
            let phi = 26.0_f64.to_radians() + step * (j as f64 + 0.5 * (row % 2) as f64) + rng.normal(0.0, 0.03);
            let dloc = v(phi.sin(), -phi.cos(), 0.0);
            let yl = 0.2 - 3.3 * phi.cos();
            let zl = hem_z(yl) + 0.75 + 0.9 * row as f64;
            let o = pc(v(0.0, 0.3, zl));
            let Some(q) = f.surface_point(o, rc * dloc, 9.0) else { continue };
            if mant.at(q).abs() > 0.3 {
                continue;
            }
            let nrm = human::grad(&f, q);
            let dn = -UP + nrm * UP.dot(nrm);
            if dn.len() < 0.35 {
                continue;
            }
            let dn = dn.unit();
            if hood_c.is_some_and(|c| (q - c).len() < 2.4) {
                continue;
            }
            if ravsite.is_some_and(|c| (q - c).len() < 2.0) {
                continue;
            }
            let tl = cfg.pick(11.0_f64, 5.0).to_radians();
            let dd2 = dn * tl.cos() + nrm * tl.sin();
            let p0 = q - nrm * cfg.pick(0.05, 0.25);
            if row == 0 && j % 3 == 2 {
                // feather
                let lnln = 2.0 * sc;
                let pts_ = [p0, p0 + dd2 * lnln * 0.5, p0 + dd2 * lnln];
                let hw = (if cfg.fdm { [0.3, 0.45, 0.35] } else { [0.16, 0.36, 0.1] }).map(|w| w * sc);
                f.add(Blade::new(&pts_, &hw, fm(cfg, 0.6, 1.35), nrm), 0.05);
                f.add(Cone(p0 + nrm * 0.05, pts_[2] + nrm * 0.05, cfg.r_feature(0.12), cfg.r_feature(0.12)), 0.04); // raised shaft
            } else {
                let lnln = 1.6 * sc;
                let pts_ = [p0, p0 + dd2 * lnln * 0.5, p0 + dd2 * lnln];
                let hw = (if cfg.fdm { [0.35, 0.6, 0.4] } else { [0.2, 0.52, 0.12] }).map(|w| w * sc);
                f.add(Blade::new(&pts_, &hw, fm(cfg, 0.5, 1.35), nrm), 0.05);
            }
            leaves += 1.0;
        }
    }
    // toggle and cord loop at the throat
    if let Some(tq) = f.surface_point(pc(v(0.0, 0.0, -0.2)), rc * v(0.0, -1.0, 0.0), 8.0) {
        let sdv = rc * v(1.0, 0.0, 0.0);
        let tc = tq + rc * v(0.0, -1.0, 0.0) * 0.25;
        f.add(Cone(tc - sdv * 0.7, tc + sdv * 0.7, 0.35, 0.35), 0.1); // wooden toggle
        f.add(Sphere(tc + sdv * 0.72, 0.38), 0.06);
        f.add(Ring(tc - sdv * 0.45, sdv.unit(), 0.5, cfg.r_feature(0.15)), 0.06); // cord loop
    }
    // rope belt, knot, ends
    let (axis_p, fwd_p) = (rp * UP, rp * v(0.0, -1.0, 0.0));
    let belt = pose::surface_ring(&f, waist, axis_p, fwd_p, 44, 0.15, 12.0, None);
    if !belt.is_empty() {
        f.apply_each(&parts::rope(
            &{
                let mut all: Vec<V3> = belt.clone();
                all.push(belt[0]);
                all
            },
            cfg.pick(0.4, 0.62),
        ));
    }
    let kd = rp * v(-0.55, -1.0, 0.0).unit();
    if let Some(kq) = f.surface_point(waist, kd, 9.0) {
        let kc = kq + kd * 0.2;
        let mk = basis(kd, UP);
        f.add(Ellipsoid(kc, v(0.75, 0.35, 0.4), mk * rotz(35.0)), 0.1);
        f.add(Ellipsoid(kc, v(0.75, 0.35, 0.4), mk * rotz(-35.0)), 0.1);
        for (ox, ln) in [(-0.3, 4.5), (0.35, 3.5)] {
            let mut pts_ = vec![kc];
            for dz in linspace(0.8, ln, 6) {
                let o = waist - v(0.0, 0.0, dz) + rp * v(ox, 0.0, 0.0);
                if let Some(q2) = f.surface_point(o + rp * v(0.0, 0.3, 0.0), (kd + rp * v(ox * 0.4, 0.0, 0.0)).unit(), 10.0) {
                    pts_.push(q2 + human::grad(&f, q2) * 0.28);
                }
            }
            if pts_.len() > 2 {
                f.apply_each(&parts::rope(&pts_, cfg.pick(0.38, 0.6)));
                let e = pts_[pts_.len() - 1];
                for tt2 in [-0.3_f64, 0.0, 0.3] {
                    // frayed tip
                    f.add(Cone(e, e + v(tt2 * 0.6, 0.1 * tt2.abs(), -0.8), cfg.r_feature(0.18), cfg.r_feature(0.15)), 0.05);
                }
            }
        }
    }
    // pouch and herb bundle on the left hip
    let dh = rp * v(1.0, -0.2, 0.0).unit();
    let pz = waist[2] - 1.45;
    if let Some(qp) = f.surface_point(v(pel[0], pel[1] - 0.05, pz), dh, 10.0) {
        let nn = human::grad(&f, qp);
        let mp = basis(nn, UP); // a=side, b=up, c=normal
        let c = qp + nn * 0.4;
        f.add(Ellipsoid(c, v(0.7, 0.85, 0.5), mp), 0.2); // leather pouch
        f.add(Ellipsoid(c + UP * 0.45 + nn * 0.1, v(0.72, 0.4, 0.5), mp * rotx(-18.0)), 0.12); // flap
        f.add(Ring(c + UP * 0.55 - nn * 0.0, (UP + nn * 0.2).unit(), 0.45, cfg.r_feature(0.15)), 0.06); // drawstring
        f.add(Cone(c + UP * 1.35, c + UP * 0.6 + nn * 0.1, cfg.r_feature(0.15), cfg.r_feature(0.15)), 0.08); // cord to the rope
    }
    let dh2 = rp * v(0.72, -0.7, 0.0).unit();
    if let Some(qb) = f.surface_point(v(pel[0], pel[1] - 0.05, waist[2] - 0.7), dh2, 10.0) {
        let nb = human::grad(&f, qb);
        let top = qb + nb * 0.35;
        let down = (v(0.0, 0.0, -1.0) + nb * 0.3).unit();
        f.apply_each(&townsfolk::herb_bundle_ops(cfg, top, down, 0.8, 6, 2.4, seed, 0.45, true));
        f.add(Ring(top + down * 0.5, down.unit(), 0.34, cfg.r_feature(0.14)), 0.04); // tie band
        f.add(Cone(top + UP * 0.7, top + down * 0.2, cfg.r_feature(0.15), cfg.r_feature(0.15)), 0.06);
    }
    // braids: two from behind the ears over the collarbones, one down the back
    for sx in [-1.0, 1.0] {
        let anchors = vec![
            (pp(v(0.0, 0.6, -1.0)), pp(v(sx * 2.3, 0.8, -1.2))),
            (pc(v(sx * 1.0, 0.3, 0.5)), pc(v(sx * 2.4, 0.2, 3.6))),
            (pc(v(sx * 0.8, 0.0, 0.8)), pc(v(sx * 2.6, -2.3, 3.2))),
            (pc(v(sx * 0.8, 0.0, 0.3)), pc(v(sx * 2.3, -3.4, 1.4))),
            (pc(v(sx * 0.8, 0.0, -0.3)), pc(v(sx * 1.9, -3.6, 0.0))),
            (pc(v(sx * 0.6, 0.0, -0.7)), pc(v(sx * 1.55, -3.6, -1.1))),
        ];
        braid(cfg, &mut f, &anchors, 10, true, true);
    }
    let back = vec![
        (pc(v(0.0, 0.3, 3.2)), pc(v(0.0, 5.0, 3.2))),
        (pc(v(0.3, 0.3, 2.0)), pc(v(0.3, 5.0, 2.0))),
        (pc(v(0.0, 0.3, 0.5)), pc(v(0.0, 5.0, 0.5))),
        (pc(v(0.2, 0.3, -1.0)), pc(v(0.2, 5.0, -1.0))),
    ];
    braid(cfg, &mut f, &back, 10, true, true);
    // seedling in the left palm
    let pn = v(0.0, 0.0, 1.0).unit();
    let sb = lh + pn * 0.35;
    let stst = sb + pn * 2.4 + v(0.0, -0.05, 0.0);
    f.add(Cone(sb - pn * 0.2, stst, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.1);
    for sx in [-1.0, 1.0] {
        let ld = v(sx * 0.9, -0.2, 0.4).unit();
        let nl = (UP - ld * UP.dot(ld)).unit();
        let pts = [stst - ld * 0.1, stst + ld * 0.8, stst + ld * 1.8];
        f.add(Blade::new(&pts, &(if cfg.fdm { [0.55, 0.7, 0.5] } else { [0.2, 0.45, 0.06] }), cfg.pick(0.64, 1.25), nl), 0.1);
    }
    // staff
    let l = (tt - bb).len();
    let uu = sd.cross(v(0.3, 0.6, 0.1)).unit();
    let vv = sd.cross(uu);
    let t_h = (rh - bb).len() / l;
    let mut shaft: Vec<V3> = Vec::new();
    for t in linspace(0.0, 1.0, 26) {
        let env = 1.0_f64.min(t * l / 2.0) * ((t - t_h).abs() * l / 2.5).clamp(0.0, 1.0) * 1.0_f64.min((1.0 - t) * l / 1.5);
        let wob = (uu * (t * 9.0 + 0.4).sin() + vv * (t * 7.0 + 1.1).cos()) * (0.25 * env);
        shaft.push(bb + sd * (t * l) + wob);
    }
    let rrrr = (0..shaft.len()).map(|i| r_foot + (r_top - r_foot) * i as f64 / (shaft.len() as f64 - 1.0)).collect::<Vec<_>>();
    biped::tube(&mut f, &shaft, &rrrr, 0.05, false);
    for tt2 in [0.14, 0.3, 0.7, 0.8, 0.9] {
        // subtle swellings
        let i = (tt2 * (shaft.len() as f64 - 1.0)).round_ties_even() as usize;
        let r0 = rrrr[i] * 1.15;
        f.add(Ellipsoid(shaft[i], v(r0, r0, r0 * 2.5), basis(sd, uu)), 0.3);
    }
    if !cfg.fdm {
        // spiral bark groove on the upper half
        for i in 0..120 {
            let t = 0.5 + 0.42 * i as f64 / 119.0;
            let a = i as f64 * 0.42;
            let j = ((t * (shaft.len() as f64 - 1.0)) as usize).min(shaft.len() - 1);
            f.sub(Sphere(shaft[j] + (uu * a.cos() + vv * a.sin()) * rrrr[j] * 0.98, 0.12), 0.03);
        }
    }
    let tttt = shaft[shaft.len() - 1];
    let cr = tttt + sd * 1.9;
    f.add(Ellipsoid(tttt, v(rs * 1.5, rs * 1.5, rs * 1.3), basis(sd, uu)), 0.2);
    f.add(Crystal::new(cr, sd, cfg.pick(0.7, 0.95), (1.2, 1.5), 58.0, 10.0), 0.03);
    let mut twig_sites: Vec<(V3, V3, f64)> = Vec::new();
    for kk in 0..4 {
        // four roots twisting round the crystal
        let a0 = kk as f64 * PI / 2.0 + 0.4;
        let (mut path, mut rrs) = (vec![], vec![]);
        for t in linspace(0.0, 1.0, 10) {
            let rho = interp(t, &[0.0, 0.3, 0.75, 1.0], &[0.4, 0.98, 0.98, 0.6]) + cfg.pick(0.0, 0.25);
            let a = a0 + 2.3 * t + 0.1 * (t * 9.0 + kk as f64).sin();
            let z = interp(t, &[0.0, 1.0], &[-0.3, 3.35]);
            let pt = tttt + sd * z + (uu * a.cos() + vv * a.sin()) * rho;
            path.push(pt);
            rrs.push((rs * 0.8).max(cfg.pick(0.0, 0.65)) * (1.0 - t) + cfg.pick(0.3, 0.65) * t);
            twig_sites.push((pt, uu * a.cos() + vv * a.sin(), t));
        }
        biped::tube(&mut f, &path, &rrs, 0.1, false);
    }
    let leaf_t = cfg.pick(0.62, 1.2);
    for (kk, tt2) in [(0, 0.2_f64), (1, 0.5), (2, 0.75), (3, 0.3), (0, 0.85), (2, 0.4)] {
        let (pt, rd, _) = twig_sites[kk * 10 + (tt2 * 9.0) as usize];
        let dd2 = (rd * 0.9 + sd * 0.7 + sd.cross(rd) * 0.2).unit();
        f.add(Cone(pt, pt + dd2 * 0.7, cfg.pick(0.3, 0.5), cfg.pick(0.3, 0.5)), 0.08); // twig stub
        f.add(long_ell(pt + dd2 * 1.35, dd2, rd, cfg.pick(0.8, 1.0), cfg.pick(0.4, 0.6), leaf_t), 0.08);
    }
    for (tt2, sg) in [(t_h + 0.045, -1.0), (t_h - 0.06, 1.0)] {
        // leaves near the hand
        let i = (tt2 * (shaft.len() as f64 - 1.0)).round_ties_even() as usize;
        let dd2 = v(-0.8 * sg, -0.3, 0.6).unit();
        f.add(Cone(shaft[i], shaft[i] + dd2 * 0.6, cfg.r_feature(0.15), cfg.r_feature(0.15)), 0.08);
        f.add(long_ell(shaft[i] + dd2 * 1.2, dd2, UP, 0.8, 0.4, leaf_t), 0.08);
    }
    // hands
    f.apply_each(&fb_r);
    f.apply_each(&fd_r);
    f.apply_each(&hand_l);
    // raven (after everything on the shoulder)
    raven(cfg, &mut f, &jj);
    f.map(|w, dist| dist.max(hh - 0.6 - w[2]));
    let m_body = f.to_solid()?;
    let base = textured_base(dd, Style::Earth, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", jj.crown[2] - hh), ("leaves", leaves)])
}
