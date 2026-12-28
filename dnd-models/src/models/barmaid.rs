//! Tavern Server (#35), Medium, 25 mm base: a tavern server walking through the taproom, a tray held up on
//! the spread fingers of her right hand at shoulder height, her left fist on her hip.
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
use crate::kits::garb;
use crate::kits::garb::Dress;
use crate::kits::garb::Gown;
use crate::kits::human;
use crate::kits::pose;
use crate::kits::pose::Pose;
use crate::kits::pose::Sides;
use crate::kits::prims::Disc;
use crate::kits::prims::Inter;
use crate::kits::prims::Plane;
use crate::kits::townsfolk;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::add;
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const CROWN: f64 = 30.2;
const TRAY_R: f64 = 3.0;
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    tray_top: f64,
    crown: f64,
}

fn pose(h: f64) -> (Pose, f64) {
    let s: f64 = 0.97;
    let g = h - 0.15;
    let za = g + 1.35 * s;
    let mut p = Pose {
        scale: s,
        head_scale: 1.12,
        pelvis: v(0.0, 0.3, 0.0),
        pelvis_rot: v(0.0, 0.0, 10.0),
        chest_rot: v(2.0, 0.0, -14.0),
        head_rot: v(-4.0, 0.0, 6.0),
        ankle: Sides(v(-1.4, 3.0, za + 1.2), v(1.3, -4.0, za)),
        toe: Sides(v(-0.1, -1.0, -0.6), v(0.15, -1.0, 0.0)),
        knee_pole: Sides(v(-0.1, -1.0, 0.0), v(0.1, -1.0, 0.0)),
        hand: Sides(v(-4.7, -1.4, h + 21.2), v(3.9, 0.3, h + 16.0)),
        elbow_pole: Sides(v(-0.8, 0.2, -1.0), v(1.0, 0.8, 0.3)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(0.0, 0.3, h + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p, g)
}

/// Tankard standing at c (bottom centre): staves, two iron bands, a handle, a foaming head.
fn tankard(cfg: &Cfg, f: &mut Field, c: V3, r: f64, hgt: f64, handle_dir: V3, seed: u64) {
    let mut rng = Rng::new(seed);
    let up = v(0.0, 0.0, 1.0);
    f.add(Cone(c + up * 0.1, c + up * hgt, r, r * 0.92), 0.05);
    for z in [0.3, hgt - 0.35] {
        // iron bands
        f.add(Ring(c + up * z, up.unit(), r * (1.0 - 0.08 * z / hgt) + 0.02, cfg.r_feature(0.13)), 0.03);
    }
    if !cfg.fdm {
        for a in (0..10).map(|i| (2.0 * PI) * i as f64 / 10.0) {
            // stave joints
            let d = v(a.cos(), a.sin(), 0.0);
            f.sub(Cone(c + up * 0.5 + d * r, c + up * (hgt - 0.5) + d * r * 0.92, 0.05, 0.05), 0.02);
        }
    }
    let hd = handle_dir.unit();
    let pts = vec![
        c + up * (hgt - 0.4) + hd * r * 0.85,
        c + up * (hgt - 0.2) + hd * (r + 0.75),
        c + up * (hgt * 0.5) + hd * (r + 0.95),
        c + up * 0.5 + hd * (r + 0.55),
        c + up * 0.4 + hd * r * 0.85,
    ];
    biped::tube(f, &pts, &[cfg.pick(0.3, 0.52)], 0.06, false);
    // foam: a dome over the rim with bubbles, a drip down the side
    let top = c + up * hgt;
    f.add(Ellipsoid(top + up * 0.15, v(r * 1.0, r * 1.0, 0.5), M3::ID), 0.1);
    for a in rng.uniforms(0.0, 2.0 * PI, 6).into_iter() {
        let d = v(a.cos(), a.sin(), 0.0);
        f.add(Sphere(top + d * r * rng.uniform(0.3, 0.9) + up * 0.35, cfg.r_feature(rng.uniform(0.25, 0.38))), 0.08);
    }
    let dd = v(2.0_f64.cos(), 2.0_f64.sin(), 0.0);
    f.add(Cone(top + dd * r * 0.95 + up * 0.1, top + dd * r * 0.98 - up * 0.9, cfg.r_feature(0.26), cfg.r_feature(0.3)), 0.08); // drip
}

/// Wooden tray centred at ctr (top surface), two tankards, a plate with a loaf and cheese.
fn tray_load(cfg: &Cfg, f: &mut Field, ctr: V3, n_up: V3, seed: u64) {
    let t = cfg.pick(0.55, 1.1);
    let up = n_up.unit();
    f.add(Disc(ctr - up * t / 2.0, up.unit(), TRAY_R, t / 2.0, 0.15), 0.0);
    f.add(Ring(ctr + up * 0.05, up.unit(), TRAY_R - 0.25, cfg.r_feature(0.3)), 0.06); // raised rim
    let u = up.cross(v(0.0, 1.0, 0.0)).unit();
    let vv = up.cross(u);
    if !cfg.fdm {
        for x in [-1.6, -0.8, 0.0, 0.8, 1.6] {
            // plank joints
            let half = (TRAY_R.powi(2) - x * x).max(0.0).sqrt() - 0.5;
            f.sub(Cone(ctr + u * x - vv * half + up * 0.02, ctr + u * x + vv * half + up * 0.02, 0.06, 0.06), 0.02);
        }
    }
    tankard(cfg, f, ctr + u * 1.1 + vv * 0.9, 0.82, 2.0, -u * 0.3 + vv, seed);
    tankard(cfg, f, ctr + u * 1.2 - vv * 1.0, 0.78, 1.85, -u * 0.2 - vv, seed + 1);
    let pc = ctr - u * 1.2 + vv * 0.1;
    f.add(Disc(pc + up * 0.15, up.unit(), 1.45, (cfg.pick(0.3, 1.0)) / 2.0, 0.1), 0.05); // plate
    f.add(Ring(pc + up * 0.32, up.unit(), 1.25, cfg.r_feature(0.14)), 0.04);
    f.add(Ellipsoid(pc + up * 0.75 + vv * 0.3, v(0.75, 1.0, 0.55), basis(up, vv)), 0.1); // loaf
    if !cfg.fdm {
        for k in [-0.4, 0.1, 0.6] {
            // scored crust
            let q = pc + up * 1.28 + vv * (0.3 + k);
            f.sub(Cone(q - u * 0.45, q + u * 0.45, 0.08, 0.08), 0.03);
        }
    }
    let w = pc - vv * 0.8 + up * 0.35; // cheese wedge
    f.add(Cuboid(w + up * 0.25, v(0.45, 0.35, 0.3), 0.08, basis(up, u + vv)), 0.05);
    f.sub(Sphere(w + up * 0.4 + u * 0.3 - vv * 0.2, 0.12), 0.02);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 35;
    let mut st = State::default();
    let dd = DIAM;
    let (_r_b, hh, r_top) = base_dims(dd);
    let h = cfg.vox(cfg.pick(0.1, 0.103));
    let (p, g) = pose(hh);
    let j = p.solve();
    let s = j.s;
    let (hs, rhrh, rc, rp) = (j.hs, j.rh, j.rc, j.rp);
    let pel = j.pelvis;
    let pc = |q: V3| j.chest + rc * (q * s);
    let pp = |q: V3| pel + rp * (q * s);
    let up_c = rc * v(0.0, 0.0, 1.0);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    let mut ops = pose::torso(&j, 0.0, 0.92);
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(pc(v(sx * 1.35, -1.55, 0.35)), v(1.3, 1.05, 1.1) * s, rc), 0.6)); // bust
        ops.extend(pose::arm(&j, sx, 0.9, true));
        ops.extend(pose::leg(&j, sx, 0.95));
    }
    let (hb, hd) = bandit::head_ops(cfg, &j, false, true, 0.8, 0.0, true);
    let pp2 = |q: V3| j.on_head(q);
    // skirt layers and apron
    let waist = pp(v(0.0, 0.0, 1.45));
    let under = Gown::new(
        Dress {
            c: v(pel[0], pel[1] + 0.15, 0.0),
            rx: 2.6 * s,
            ry: 2.25 * s,
            z_top: waist[2] + 0.3,
            z_bot: g - 0.15,
            flare: 0.21,
            folds: (0.28, 13.0),
            hem_amp: 0.25,
            bead: 0.22,
            back_bulge: 1.7,
        },
        0.0,
        seed,
        10.0,
        (0.0, 0.0),
    );
    let over = Gown::new(
        Dress {
            c: v(pel[0], pel[1] - 0.2, 0.0),
            rx: 2.85 * s,
            ry: 2.5 * s,
            z_top: waist[2] + 0.4,
            z_bot: hh + 4.2,
            flare: 0.25,
            folds: (0.4, 9.0),
            hem_amp: 0.85,
            bead: cfg.pick(0.26, 0.5),
            back_bulge: 1.2,
        },
        0.0,
        seed + 1,
        10.0,
        (0.0, 0.0),
    );
    let apron = vec![garb::apron_ops(&over, 2.1, waist[2] - 0.3, hh + 5.6, pel[1] - 0.6, cfg.fdm_min(0.35, 0.55), 0.06)];
    // hands
    let (rh, lh) = (j.hand[-1.0], j.hand[1.0]);
    let ctr = rh + v(-0.35, 0.0, 0.95); // tray top centre over the palm
    let (fb_l, fd_l) = pose::fist(cfg, lh, rp * v(0.0, 0.0, 1.0), v(0.6, 1.0, 0.0), s * 0.95);
    let (los, his) = townsfolk::bounds(&[&ops, &hb, &hd, &fb_l, &apron], &[&under, &over]);
    let (mut lo, mut hi) = ((los) - V3::splat(1.2), (his) + V3::splat(1.2));
    lo[0] = lo[0].min(-r_top);
    lo[1] = lo[1].min(-r_top);
    hi[0] = hi[0].max(r_top);
    hi[1] = hi[1].max(r_top);
    lo[2] = lo[2].max(hh - 1.0);
    hi[2] = hi[2].max(ctr[2] + 4.0).max(j.crown[2] + 2.0);
    let mut f = Field::new(lo, hi, h);
    townsfolk::apply_padded(&mut f, &ops, 2.5);
    f.add(&under, 0.5);
    // the leading knee pushes the underskirt forward
    f.add(Ellipsoid(j.knee[1.0] + v(0.0, -0.6, -1.4), v(1.6, 1.4, 3.6) * s, M3::ID), 1.0);
    f.add(&over, 0.4);
    f.apply_each(&apron);
    garb::cloth_noise(&mut f, seed, 0.04, 1.2, &[(j.head, 3.0 * hs), (rh, 1.5), (lh, 1.3)]);
    // bodice: a fitted layer from under the bust to the waist, pointed at the front, laced
    let bod = Ellipsoid(pc(v(0.0, -0.15, -1.4)), v(3.3, 2.25, 3.1) * s, rc); // flat-backed, not a barrel
    let bodice = Inter(
        Inter(bod, Plane(pc(v(0.0, 0.0, 0.3)), up_c.unit()), 0.1),
        Plane(waist - rp * v(0.0, 0.0, 0.6) * s, (-up_c).unit()),
        0.1,
    );
    f.add(bodice, 0.15);
    f.add(Cone(pc(v(0.0, -2.3, -3.2)), waist - rp * v(0.0, 2.0, 1.3) * s, 0.55 * s, 0.25 * s), 0.3); // pointed front
    if !cfg.fdm {
        // side seams and the upper edge groove
        for sx in [-1.0, 1.0] {
            let pts = {
                let mut list = Vec::new();
                for z in linspace(-3.5, 0.0, 5) {
                    list.push(f.surface_point(pc(v(0.0, 0.0, z)), rc * v(sx, 0.1, 0.0), 6.0).ok_or("no surface here")?);
                }
                list
            };
            let pts = pts.iter().copied().collect::<Vec<_>>();
            for (aa, b) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
                f.sub(Cone(aa, b, 0.07, 0.07), 0.03);
            }
        }
    }
    // lacing: eyelets on two edges, crossed laces between, a bow at the top
    let mut lace: Vec<Vec<V3>> = Vec::new();
    for (_i, z) in linspace(-3.2, -0.1, 6).enumerate() {
        let mut row: Vec<V3> = Vec::new();
        for sx in [-1.0, 1.0] {
            let q = f.surface_point(pc(v(sx * 0.45, 0.0, z)), fwd_c, 6.0).ok_or("no surface here")?;
            row.push(q);
            if !cfg.fdm {
                f.sub(Sphere(q + fwd_c * 0.05, 0.1), 0.02);
            }
        }
        if row.len() == 2 {
            lace.push(row);
        }
    }
    for w in lace.windows(2) {
        let (a0, a1, b0, b1) = (w[0][0], w[0][1], w[1][0], w[1][1]);
        f.add(Cone(a0 + fwd_c * 0.08, b1 + fwd_c * 0.08, cfg.r_feature(0.1), cfg.r_feature(0.1)), 0.03);
        f.add(Cone(a1 + fwd_c * 0.08, b0 + fwd_c * 0.08, cfg.r_feature(0.1), cfg.r_feature(0.1)), 0.03);
    }
    if !lace.is_empty() {
        let top = lace[lace.len() - 1][0].lerp(lace[lace.len() - 1][1], 0.5) + fwd_c * 0.15;
        for sx in [-1.0, 1.0] {
            f.add(Ring(top + rc * v(sx * 0.35, 0.0, 0.1), fwd_c.unit(), 0.25, cfg.r_feature(0.1)), 0.03);
            f.add(Cone(top, top + rc * v(sx * 0.25, -0.1, -1.3), cfg.r_feature(0.1), cfg.r_feature(0.1)), 0.03);
        }
    }
    // blouse: frilled neckline, puffed short sleeves with gathered bands
    let neck_c = j.neck - up_c * 1.05 * s;
    let collar = pose::surface_ring(&f, neck_c, (up_c - fwd_c * 0.35).unit(), fwd_c, 40, 0.0, 6.0, None);
    for (_i, (aa, b)) in
        collar.iter().copied().zip(collar.iter().copied().cycle().skip(1)).enumerate()
    {
        if (b - aa).len() < 1.5 {
            f.add(Cone(aa, b, cfg.r_feature(0.26), cfg.r_feature(0.26)), 0.1);
            f.add(Sphere(aa + up_c * 0.12 + human::grad(&f, aa) * 0.12, cfg.r_feature(0.24)), 0.12); // gathered frill, continuous
        }
    }
    for sx in [-1.0, 1.0] {
        let (sh, el, _wr) = (j.sh[sx], j.elbow[sx], j.wrist[sx]);
        let au = (el - sh).unit();
        f.add(Ellipsoid(sh + au * 1.5 * s, v(1.65, 1.65, 2.2) * s, basis(au, up_c)), 0.4); // puff
        let band = sh + au * 3.4 * s;
        f.add(Ring(band, au.unit(), 0.95 * s, cfg.r_feature(0.28)), 0.1);
        if !cfg.fdm {
            for a in (0..10).map(|i| (2.0 * PI) * i as f64 / 10.0) {
                // gathers
                let m = basis(au, up_c);
                let d = m.0[0] * a.cos() + m.0[1] * a.sin();
                let q0 = f.surface_point(sh + au * 1.0 * s, d, 4.0);
                let q1 = f.surface_point(band - au * 0.3, d, 4.0).ok_or("no surface here")?;
                if let Some(q0) = q0 {
                    f.sub(Cone(q0 + human::grad(&f, q0) * 0.02, q1 + human::grad(&f, q1) * 0.02, 0.06, 0.06), 0.03);
                }
            }
        }
    }
    // forearms: muscle toward the elbow, a wrist bone, tapering to the wrist
    for sx in [-1.0, 1.0] {
        let (el, wr) = (j.elbow[sx], j.wrist[sx]);
        let axf = (wr - el).unit();
        f.add(Ellipsoid(el.lerp(wr, 0.3), v(0.78, 0.74, 1.45) * s, basis(axf, v(0.0, 0.0, 1.0))), 0.35);
        f.add(Sphere(wr + axf.cross(up_c).unit() * sx * 0.38 * s, 0.2 * s), 0.1);
    }
    // apron details: waistband, pocket, bow at the back
    let ring = pose::surface_ring(&f, waist, rp * v(0.0, 0.0, 1.0), rp * v(0.0, -1.0, 0.0), 40, 0.05, 12.0, None);
    pose::add_strap(&mut f, &ring, waist, cfg.fdm_min(0.7, 1.15), cfg.fdm_min(0.45, 1.0), true, 0.1, 2.5);
    let bk = rp * v(0.0, 1.0, 0.0);
    let back = f.surface_point(waist, bk, 7.0).ok_or("no surface here")?;
    f.add(Sphere(back + bk * 0.25, 0.42), 0.1);
    for sx in [-1.0, 1.0] {
        let sd = rp * v(sx, 0.0, 0.0);
        f.add(Ring(back + bk * 0.25 + sd * 0.8 + v(0.0, 0.0, 0.12), bk.unit(), 0.5, cfg.r_feature(0.2)), 0.06);
        f.add(
            Cone(back + bk * 0.3, back + bk * 0.45 + sd * 0.6 - v(0.0, 0.0, 3.0), cfg.r_feature(0.32), cfg.r_feature(0.3)),
            0.12,
        );
    }
    let fp = rp * v(0.0, -1.0, 0.0);
    let q = f.surface_point(waist - v(0.0, 0.0, 3.6) + rp * v(0.9, 0.0, 0.0), fp, 7.0).ok_or("no surface here")?;
    let mut m = M3([0, 1, 2].map(|i| basis(fp, v(0.0, 0.0, 1.0)).0[[0, 2, 1][i]]));
    f.add(Cuboid(q + fp * 0.05, v(0.8, cfg.fdm_min(0.2, 0.5), 0.7), 0.15, m), 0.06);
    if !cfg.fdm {
        f.sub(Cone(q + fp * 0.25 + v(-0.65, 0.0, 0.6), q + fp * 0.25 + v(0.65, 0.0, 0.6), 0.07, 0.07), 0.03);
    }
    f.add(Ellipsoid(q + fp * 0.35 + v(0.2, 0.0, 0.75), v(0.5, 0.25, 0.35), M3::ID), 0.05); // rag in the pocket
    // head: face, hair drawn back into a bun, loose strands
    townsfolk::apply_padded(&mut f, &hb, 0.5);
    townsfolk::apply_padded(&mut f, &hd, 0.5);
    let e = |qq: V3, r: V3| Ellipsoid(pp2(qq), r * hs, rhrh);
    f.add(e(v(0.0, -1.2, 0.95), v(1.6, 1.0, 1.0)), 0.6); // smooth forehead: the brow ridge blends into it
    for sx in [-1.0, 1.0] {
        f.add(e(v(sx * 1.72, -0.15, 0.15), v(0.55, 1.15, 0.85)), 0.35); // hair swept back over the tops of the ears
    }
    let hair_cap = e(v(0.0, 0.3, 0.25), v(2.05, 2.35, 2.25));
    f.add(Inter(hair_cap, Plane(pp2(v(0.0, -0.95, 1.0)), (rhrh * v(0.0, -1.0, 0.7)).unit()), 0.35), 0.35); // hairline set high
    let hair_cap2 = e(v(0.0, 0.45, -0.6), v(2.0, 2.15, 1.8)); // sides and back down to the nape
    f.add(Inter(hair_cap2, Plane(pp2(v(0.0, -0.2, 0.0)), (rhrh * v(0.0, -1.0, 0.0)).unit()), 0.2), 0.3);
    let bun_c = pp2(v(0.0, 2.45, 0.95));
    let bun_ax = (rhrh * v(0.0, 1.0, 0.6)).unit();
    f.add(Ellipsoid(bun_c, v(1.3, 1.3, 1.0) * hs, basis(bun_ax, up_c)), 0.25);
    if !cfg.fdm {
        // strands combed back from the hairline to the bun
        for a in linspace(-1.25, 1.25, 15) {
            let mut pts: Vec<V3> = Vec::new();
            for t in linspace(0.2, 1.0, 6) {
                let loc =
                    v(a.sin() * 2.0 * (1.0 - 0.6 * t), -1.2 * (1.0 - t) + 1.6 * t, 1.2 + 1.1 * (PI * t * 0.8).sin() - 0.6 * t);
                let o = pp2(loc * 0.3);
                let d = (pp2(loc) - o).unit();
                let qq = f.surface_point(o, d, 4.0 * hs).ok_or("no surface here")?;
                pts.push(qq);
            }
            for (aa, b) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
                if (b - aa).len() < 1.6 {
                    f.sub(Cone(aa, b, 0.055, 0.055), 0.03);
                }
            }
        }
        let part = {
            let mut list = Vec::new();
            for y in linspace(-1.6, 0.4, 5) {
                list.push(
                    f.surface_point(pp2(v(0.0, y * 0.3, 1.0)), (rhrh * v(0.0, y * 0.25, 1.0)).unit(), 4.0 * hs)
                        .ok_or("no surface here")?,
                );
            }
            list
        };
        let part = part.iter().copied().collect::<Vec<_>>();
        for (aa, b) in part[..part.len() - 1].iter().copied().zip(part[1..].iter().copied()) {
            f.sub(Cone(aa, b, 0.11, 0.11), 0.05); // centre parting
        }
        // coil grooves on the bun
        m = basis(bun_ax, up_c);
        let mut pts: Vec<V3> = Vec::new();
        for t in linspace(0.0, 1.0, 50) {
            let a = t * 2.5 * 2.0 * PI;
            let rr = 0.25 + 0.85 * t;
            let o = bun_c + bun_ax * 0.2;
            let d = (m.0[0] * a.cos() * rr + m.0[1] * a.sin() * rr + bun_ax * (1.0 - t * 0.6)).unit();
            let qq = f.surface_point(o, d, 3.0).ok_or("no surface here")?;
            pts.push(qq);
        }
        for (aa, b) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
            if (b - aa).len() < 0.8 {
                f.sub(Cone(aa, b, 0.07, 0.07), 0.03);
            }
        }
    }
    // loose strands at the temples and the nape
    for sx in [-1.0, 1.0] {
        let r0 = pp2(v(sx * 1.62, -1.15, 0.55));
        let pts = vec![
            r0,
            pp2(v(sx * 1.8, -1.32, 0.0)),
            pp2(v(sx * 1.68, -1.3, -0.5)),
            pp2(v(sx * 1.82, -1.2, -1.0)),
            pp2(v(sx * 1.74, -1.1, -1.4)),
        ];
        let rt = cfg.r_feature(cfg.pick(0.17, 0.5));
        biped::tube(&mut f, &pts, &[rt * 1.15, rt, rt, rt * 0.95, rt * 0.9], 0.04, false);
    }
    let nape = pp2(v(0.5, 1.6, -1.2));
    biped::tube(
        &mut f,
        &[nape, nape + v(0.2, 0.35, -0.9), nape + v(0.05, 0.5, -1.8)],
        &[cfg.r_feature(0.24), cfg.r_feature(0.2), cfg.r_feature(0.17)],
        0.06,
        false,
    );
    // the tray hand: open, palm up, fingers spread under the tray
    let wr = j.wrist[-1.0];
    let tray_n = v(0.0, 0.0, 1.0);
    let ttop = ctr;
    let bot = ttop - tray_n * cfg.pick(0.55, 1.1);
    let palm = bot - tray_n * 0.42 + v(0.2, 0.0, 0.0);
    f.add(Cone(wr, palm, 0.6 * s, 0.55 * s), 0.25);
    f.add(Ellipsoid(palm, v(0.95, 0.95, 0.38) * s, M3::ID), 0.2);
    for (_i, a) in [-150.0_f64, -110.0, -70.0, -30.0].into_iter().map(|w| w.to_radians()).enumerate() {
        let d = v(a.cos(), a.sin(), 0.0);
        let a0 = palm + d * 0.7 * s;
        let a1 = palm + d * 1.6 * s + tray_n * 0.25;
        let a2 = palm + d * 2.25 * s + tray_n * 0.35;
        biped::tube(
            &mut f,
            &[a0, a1, a2],
            &[cfg.r_feature(0.24 * s), cfg.r_feature(0.22 * s), cfg.r_feature(0.2 * s)],
            0.08,
            false,
        );
    }
    let th0 = palm + v(0.6, 0.55, 0.0) * s;
    biped::tube(
        &mut f,
        &[th0, th0 + v(0.6, 0.6, 0.2), th0 + v(0.9, 0.7, 0.4)],
        &[cfg.r_feature(0.27), cfg.r_feature(0.25), cfg.r_feature(0.22)],
        0.08,
        false,
    );
    tray_load(cfg, &mut f, ttop, tray_n, seed);
    st.tray_top = ttop[2] - hh;
    // left fist on the hip
    f.apply_each(&fb_l);
    f.apply_each(&fd_l);
    // shoes: the leading shoe peeking out under the hem, the trailing heel raised behind
    for sx in [1.0, -1.0] {
        let an = j.ankle[sx];
        let fw = v(0.1 * sx, -1.0, 0.0);
        if sx == 1.0 {
            let c0 = v(an[0], an[1] - 1.3, hh + 0.55);
            f.add(Ellipsoid(c0, v(0.85, 1.7, 0.58), basis(v(0.0, 0.0, 1.0), fw)), 0.3);
            f.add(Ellipsoid(c0 + v(0.0, -1.2, 0.0), v(0.7, 0.8, 0.5), M3::ID), 0.2);
        } else {
            let c0 = v(an[0], an[1], hh + 1.2);
            f.add(
                Ellipsoid(
                    c0 + v(0.0, -0.8, -0.4),
                    v(0.8, 1.4, 0.6),
                    M3([0, 1, 2].map(|i| basis(v(0.0, -1.0, -0.6).unit(), v(1.0, 0.0, 0.0)).0[[1, 2, 0][i]])),
                ),
                0.3,
            );
        }
    }
    // floor dressing: a spilled puddle and a dropped coin
    f.add(Ellipsoid(v(5.2, -5.8, hh - 0.05), v(1.6, 1.0, 0.25), M3::ID), 0.2);
    let cl = v(-6.2, 3.6, hh + 0.15); // a dropped dishcloth, crumpled in two folds
    let tc = cfg.pick(0.45, 0.9);
    f.add(Cuboid(cl, v(1.4, 1.0, tc / 2.0), 0.2, basis(v(0.15, 0.0, 1.0), v(1.0, 0.4, 0.0))), 0.15);
    f.add(Ellipsoid(cl + v(0.6, 0.5, 0.4), v(1.1, 0.45, 0.4), basis(v(0.0, 0.0, 1.0), v(1.0, 0.4, 0.0))), 0.2);
    f.add(Ellipsoid(cl + v(-0.5, -0.4, 0.3), v(0.9, 0.38, 0.32), basis(v(0.0, 0.0, 1.0), v(0.8, -0.6, 0.0))), 0.2);
    f.add(Disc(v(-5.5, -6.2, hh + 0.2), v(0.1, 0.0, 1.0).unit(), 0.65, (cfg.pick(0.6, 1.0)) / 2.0, 0.1), 0.08);
    f.map(|w, dist| dist.max(hh - 0.6 - w[2]));
    let m_body = f.to_solid()?;
    st.crown = j.crown[2] - hh;
    let base = textured_base(dd, Style::Flagstone, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", st.crown), ("tray_top", st.tray_top)])
}
