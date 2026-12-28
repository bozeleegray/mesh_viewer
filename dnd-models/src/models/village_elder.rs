//! Village Elder (#37), Medium, 25 mm base: a stooped old man, hunched over a shepherd's crook planted in
//! front of him, both hands stacked on the staff below the hook.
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
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::add;
use crate::sdf::sub;
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const CROWN: f64 = 30.2;
const B_STAFF: (f64, f64) = (-3.4, -8.4);
const AX_STAFF: V3 = v(0.02, 0.06, 1.0);
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    hook_top: f64,
    crown: f64,
}

fn staff_point(h: f64, z: f64) -> V3 {
    let ax = AX_STAFF.unit();
    let b = v(B_STAFF.0, B_STAFF.1, h - 0.2);
    b + ax * (z - b[2]) / ax[2]
}

fn pose(h: f64) -> (Pose, f64) {
    let s: f64 = 1.04;
    let g = h - 0.15;
    let za = g + 1.35 * s;
    let mut p = Pose {
        scale: s,
        pelvis: v(0.0, 1.3, 0.0),
        pelvis_rot: v(8.0, 0.0, -4.0),
        chest_rot: v(19.0, 0.0, -8.0),
        head_rot: v(-22.0, 0.0, 10.0),
        ankle: Sides(v(-1.7, 0.9, za), v(1.7, 0.3, za)),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        knee_pole: Sides(v(-0.2, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        hand: Sides(staff_point(h, h + 20.1) + v(-0.3, 0.5, 0.0), staff_point(h, h + 17.8) + v(0.3, 0.55, 0.0)),
        elbow_pole: Sides(v(-1.0, 0.3, -0.7), v(1.0, 0.3, -0.7)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(0.0, 1.3, h + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p, g)
}

/// Knotty staff from B along ax, curling at the top into a hook out to the figure's right (-X).
/// Returns (top of the shaft, hook tip, hook direction at the tip).
fn crook(cfg: &Cfg, f: &mut Field, b: V3, ax: V3, length: f64, rs: f64, seed: u64) -> (V3, V3, V3, V3) {
    let mut rng = Rng::new(seed);
    let ax = ax.unit();
    let tt = b + ax * length;
    let pts = linspace(0.0, length, 14)
        .map(|t| b + ax * t + v(0.12 * (t * 0.45 + 1.0).sin(), 0.1 * (t * 0.31).cos(), 0.0))
        .collect::<Vec<_>>();
    biped::tube(
        f,
        &pts,
        &{
            let mut all: Vec<f64> = vec![rs * 1.12];
            all.extend(vec![rs; 13]);
            all
        },
        0.05,
        false,
    );
    f.add(Sphere(b + ax * 0.25, rs * 1.15), 0.1);
    let side = ax.cross(v(0.0, -1.0, 0.0)).unit();
    for tt2 in [0.17, 0.39, 0.61, 0.86] {
        // knots
        let q = b + ax * length * tt2;
        let d = rng.normal3(0.0, 1.0).zip(v(1.0, 1.0, 0.2), |a, b| a * b).unit();
        f.add(Ellipsoid(q + d * rs * 0.45, v(rs * 0.75, rs * 0.75, rs * 1.0), basis(ax, d)), 0.12);
    }
    if !cfg.fdm {
        // grain grooves
        for a in (0..6).map(|i| (2.0 * PI) * i as f64 / 6.0) {
            let d = side * a.cos() + ax.cross(side) * a.sin();
            let z0 = rng.uniform(1.0, 5.0);
            let z1 = (length - 0.8).min(z0 + rng.uniform(5.0, 12.0));
            f.sub(Cone(b + ax * z0 + d * rs, b + ax * z1 + d * rs, 0.05, 0.05), 0.03);
        }
    }
    // the hook: a circle in the plane of ax and the forward direction, starting at the shaft top
    let hd = v(-1.0, -0.25, 0.0);
    let fw = (hd - ax * hd.dot(ax)).unit();
    let rk: f64 = 1.75;
    let c = tt + fw * rk;
    let mut hook: Vec<V3> = Vec::new();
    for a in linspace(PI, -1.15, 15) {
        hook.push(c + (fw * a.cos() + ax * a.sin()) * rk);
    }
    let rr = linspace(0.0, 1.0, 15).map(|t| rs * (1.0 - 0.15 * t)).collect::<Vec<_>>();
    biped::tube(
        f,
        &{
            let mut all: Vec<V3> = vec![pts[pts.len() - 2]];
            all.extend(&hook);
            all
        },
        &{
            let mut all: Vec<f64> = vec![rs];
            all.extend(&rr);
            all
        },
        0.08,
        false,
    );
    let tip = hook[hook.len() - 1];
    let dt = (hook[hook.len() - 1] - hook[hook.len() - 2]).unit();
    f.add(Sphere(tip, rr[rr.len() - 1] * 1.15), 0.08);
    (tt, tip, dt, c)
}

/// Cord hanging from the hook tip, a bead and a carved disc with a sun sign.
fn charm(cfg: &Cfg, f: &mut Field, tip: V3, _seed: u64) {
    let rc = cfg.pick(0.34, 0.52);
    let bot = tip - v(0.0, 0.0, 2.0);
    f.add(Cone(tip, bot, rc, rc), 0.05);
    f.add(Sphere(tip - v(0.0, 0.0, 0.9), cfg.r_feature(0.5)), 0.06); // bead
    let dc = bot - v(0.0, 0.0, 0.95);
    let n = v(0.25, -1.0, 0.0).unit();
    let t = cfg.pick(0.55, 1.1);
    f.add(Disc(dc, n.unit(), 1.05, t / 2.0, 0.14), 0.05);
    f.add(Ring(bot + v(0.0, 0.0, -0.05), n.cross(v(0.0, 0.0, 1.0)).unit(), 0.3, cfg.r_feature(0.16)), 0.04); // eyelet
    if !cfg.fdm {
        f.sub(Sphere(dc + n * (t / 2.0 + 0.12), 0.35), 0.05); // sun disc
        let u = n.cross(v(0.0, 0.0, 1.0)).unit();
        let vv = n.cross(u);
        for a in (0..8).map(|i| (2.0 * PI) * i as f64 / 8.0) {
            let d = u * a.cos() + vv * a.sin();
            f.sub(Cone(dc + n * t / 2.0 + d * 0.5, dc + n * t / 2.0 + d * 0.85, 0.07, 0.07), 0.02);
        }
        f.sub(Ring(dc + n * t / 2.0, n.unit(), 0.95, 0.06), 0.02);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 37;
    let mut st = State::default();
    let dd = DIAM;
    let (_r_b, hh, r_top) = base_dims(dd);
    let h = cfg.vox(cfg.pick(0.1, 0.103));
    let (p, g) = pose(hh);
    let jj = p.solve();
    let s = jj.s;
    let (hs, rhrh, rc, rp) = (jj.hs, jj.rh, jj.rc, jj.rp);
    let pel = jj.pelvis;
    let mut rng = Rng::new(seed);
    let pc = |q: V3| jj.chest + rc * (q * s);
    let up_c = rc * v(0.0, 0.0, 1.0);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    let mut ops = pose::torso(&jj, 0.1, 0.92);
    ops.push(add(Ellipsoid(pc(v(0.0, 1.4, 1.2)), v(3.0, 1.9, 2.6) * s, rc), 0.9)); // hunched upper back
    for sx in [-1.0, 1.0] {
        ops.extend(bandit::arm_ops(&jj, sx, 0.95, false));
    }
    let (hb, hd) = bandit::head_ops(cfg, &jj, false, true, 0.95, 1.0, true);
    let pp = |q: V3| jj.on_head(q);
    let face = townsfolk::old_face(cfg, &jj, &pp);
    let (must, must_det) = townsfolk::moustache_ops(cfg, &jj, &pp);
    // bald crown, a fringe of long hair round the sides and the back
    let mut hair = townsfolk::hair_strands(
        cfg,
        &pp,
        hs,
        &mut rng,
        60,
        v(0.0, 0.3, 3.2),
        false,
        (2.2, 3.0),
        0.36,
        0.08,
        (v(0.0, 0.2, 0.1), v(1.95, 2.25, 2.25)),
    )
    .into_iter()
    .flat_map(|(pts, radii)| townsfolk::tube_ops(&pts, &radii, cfg.pick(0.12 * hs, 0.3)).into_iter().zip(pts))
    .filter(|(_, a)| (rhrh.inv(*a - jj.head) / hs)[2] <= 0.95) // no cap: the crown is bald
    .map(|(o, _)| o)
    .collect::<Vec<_>>();
    hair.push(add(Ellipsoid(pp(v(0.0, 0.95, -1.5)), v(1.95, 1.4, 2.4) * hs, rhrh), 0.5)); // hair down the nape
    for sx in [-1.0, 1.0] {
        hair.push(add(Ellipsoid(pp(v(sx * 1.6, 0.4, -1.5)), v(0.65, 1.05, 1.6) * hs, rhrh), 0.45));
    }
    let waist = pel + rp * (v(0.0, 0.0, 1.3) * s);
    let under = Gown::new(
        Dress {
            c: v(pel[0], pel[1] - 0.2, 0.0),
            rx: 3.0 * s,
            ry: 2.6 * s,
            z_top: waist[2] + 0.6,
            z_bot: g - 0.2,
            flare: 0.2,
            folds: (0.22, 14.0),
            hem_amp: 0.15,
            bead: 0.24,
            back_bulge: 0.4,
        },
        0.0,
        seed,
        0.0,
        (0.0, 0.0),
    );
    let over = Gown::new(
        Dress {
            c: v(pel[0], pel[1] - 0.1, 0.0),
            rx: 3.35 * s,
            ry: 2.95 * s,
            z_top: waist[2] + 0.8,
            z_bot: hh + 7.0,
            flare: 0.22,
            folds: (0.28, 11.0),
            hem_amp: 0.35,
            bead: 0.26,
            back_bulge: 0.6,
        },
        0.0,
        seed + 1,
        0.0,
        (0.0, 0.0),
    );
    // staff and hands
    let ax_s = AX_STAFF.unit();
    let b = staff_point(hh, hh - 0.2);
    let rs = cfg.r_haft(0.55);
    let (lh, rh) = (jj.hand[1.0], jj.hand[-1.0]);
    let (hp_l, hp_r) = (staff_point(hh, lh[2]), staff_point(hh, rh[2]));
    // jointed fingers wrapped round the staff, thumbs over the index fingers on top
    let (fb_l, fd_l) = (human::grip_ops(cfg, hp_l, ax_s, v(0.75, -0.6, 0.0), rs, s * 0.95, 1.0, 245.0, true), vec![]);
    let (fb_r, fd_r) = (human::grip_ops(cfg, hp_r, ax_s, v(-0.75, -0.6, 0.0), rs, s * 0.95, 1.0, 245.0, true), vec![]);
    let l_staff = (hh + 22.9 - b[2]) / ax_s[2];
    let (los, his) = townsfolk::bounds(&[&ops, &hb, &hd, &face, &hair, &fb_l, &fb_r], &[&under, &over]);
    let (mut lo, mut hi) = ((los) - V3::splat(1.2), (his) + V3::splat(1.2));
    lo[0] = lo[0].min(-r_top);
    lo[1] = lo[1].min(-r_top);
    hi[0] = hi[0].max(r_top);
    hi[1] = hi[1].max(r_top);
    lo[2] = lo[2].max(hh - 1.0);
    hi[2] = hi[2].max(b[2] + l_staff + 5.0);
    let mut f = Field::new(lo, hi, h);
    townsfolk::apply_padded(&mut f, &ops, 2.5);
    // over-robe, open at the front, then the under-robe showing in the gap
    f.add(&over, 0.8);
    let fy = v(0.0, -1.0, 0.0);
    let gap = Inter(
        Inter(
            Cuboid(v(pel[0], pel[1] - 4.5, (hh + 6.0 + waist[2]) / 2.0), v(1.1, 2.5, (waist[2] - hh) / 2.0 + 1.5), 0.3, M3::ID),
            Plane(v(0.0, 0.0, waist[2] - 1.0), v(0.0, 0.0, 1.0).unit()),
            0.0,
        ),
        Plane(v(0.0, 0.0, hh), v(0.0, 0.0, -1.0).unit()),
        0.0,
    );
    f.sub(gap, 0.3);
    f.add(&under, 0.3);
    // trim along the over-robe's front edges
    for sx in [-1.0, 1.0] {
        let mut pts: Vec<V3> = Vec::new();
        for z in linspace(waist[2] - 0.6, hh + 7.4, 9) {
            let o = v(pel[0] + sx * 1.35, pel[1], z);
            let q = f.surface_point(o, fy, 10.0).ok_or("no surface here")?;
            pts.push(q + fy * 0.05);
        }
        biped::tube(&mut f, &pts, &[cfg.r_feature(0.3)], 0.1, false);
    }
    // wide sleeves with turned cuffs
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (jj.sh[sx], jj.elbow[sx], jj.wrist[sx]);
        let ax = (wr - el).unit();
        let cuff = wr + ax * 0.1;
        f.add(Cone(sh + v(0.0, 0.0, 0.2), el, 1.35 * s, 1.15 * s), 0.5);
        f.add(Cone(el - ax * 0.4, cuff, 1.15 * s, 1.45 * s), 0.4);
        f.add(Cone(el.lerp(cuff, 0.3) - v(0.0, 0.0, 0.3), cuff - v(0.0, 0.0, 1.2) * s - ax * 0.3, 0.7 * s, 0.8 * s), 0.6); // sag
        f.sub(Cone(cuff - ax * 0.5, cuff + ax * 2.0, cfg.pick(0.8, 0.7) * s, cfg.pick(1.0, 0.85) * s), 0.3);
        f.add(Ring(cuff - ax * 0.1, ax.unit(), 1.38 * s, cfg.r_feature(0.3 * s)), 0.12);
        f.add(Cone(wr - ax * 1.0, wr + ax * 0.6, 0.58 * s, 0.54 * s), 0.15); // thin old wrist
        if !cfg.fdm {
            pose::sleeve_folds(&mut f, el, sh, 1.3 * s, 3, s, wr - el);
            pose::sleeve_folds(&mut f, el, wr, 1.25 * s, 2, s, sh - el);
        }
    }
    garb::cloth_noise(&mut f, seed, 0.05, 1.4, &[(jj.head, 3.0 * hs), (hp_l, 1.4), (hp_r, 1.4)]);
    // shawl over the shoulders and upper arms, higher in front, falling to a point on the back
    let bk = rc * v(0.0, 1.0, 0.0);
    let sdc = rc * v(1.0, 0.0, 0.0);
    let shawl_shell = |grow: f64| {
        let mut prims: Vec<Box<dyn Prim>> =
            vec![Box::new(Ellipsoid(pc(v(0.0, 0.55, 0.8)), v(4.3, 3.25, 3.5) * s + V3::splat(grow), rc))];
        for sx in [-1.0, 1.0] {
            let (sh, el) = (jj.sh[sx], jj.elbow[sx]);
            prims.push(Box::new(Sphere(sh, 1.75 * s + grow)));
            prims.push(Box::new(Cone(sh, sh.lerp(el, 0.55), 1.6 * s + grow, 1.42 * s + grow)));
        }
        Union(prims, 0.6)
    };
    let shawl_cut = |prim: Union, zoff: f64| {
        let p0 = pc(v(0.0, 0.0, zoff));
        let side = |sg: f64| Plane(p0, (-up_c + fwd_c * 0.6 + sdc * sg * 0.35).unit());
        Inter(Inter(prim, side(-1.0), 0.15), side(1.0), 0.15)
    };
    f.add(shawl_cut(shawl_shell(0.0), 0.0), 0.2);
    f.add(Inter(shawl_cut(shawl_shell(0.22), 0.0), Plane(pc(v(0.0, 0.0, 0.55)), (up_c - fwd_c * 0.6).unit()), 0.0), 0.08); // rolled edge
    f.sub(Cone(jj.neck - up_c * 1.5 * s, jj.neck + up_c * 3.0 * s, 1.35 * s, 1.6 * s), 0.3);
    f.add(Cone(jj.neck - up_c * 0.8 * s, jj.neck + up_c * 0.9 * s, 1.05 * s, 1.0 * s), 0.3); // thin neck
    // tasselled fringe along the back point: the edge height follows the cut planes
    for (j, lx) in linspace(-2.0, 2.0, 9).enumerate() {
        let mut ly: f64 = 3.6;
        let mut q0 = None;
        for _ in 0..2 {
            let lz = -0.6 * ly + 0.35 * lx.abs() - 0.15;
            q0 = f.surface_point(pc(v(lx, 0.0, lz)), bk, 6.0);
            let Some(q) = q0 else { break };
            ly = rc.inv(q - jj.chest)[1] / s;
        }
        let Some(q0) = q0 else { continue };
        let q1 = q0 - up_c * (1.0 + 0.3 * (j % 2) as f64) + bk * 0.2;
        f.add(Cone(q0 + up_c * 0.2, q1, cfg.r_feature(0.22), cfg.r_feature(0.2)), 0.05);
        f.add(Sphere(q1, cfg.r_feature(0.27)), 0.04);
    }
    if !cfg.fdm {
        // knitted rows across the shawl
        for zz in [0.6, 1.4, 2.2] {
            let ring = pose::surface_ring(&f, pc(v(0.0, 0.55, zz)), up_c, fwd_c, 48, 0.0, 8.0, None);
            for (aa, bb) in ring.iter().copied().zip(ring.iter().copied().cycle().skip(1))
            {
                if (bb - aa).len() < 1.2 && (aa - jj.chest).dot(fwd_c) < 1.0 * s {
                    f.sub(Cone(aa, bb, 0.07, 0.07), 0.03);
                }
            }
        }
    }
    // rope belt: two twisted strands round the waist, a knot and frayed hanging ends
    let upp = rp * v(0.0, 0.0, 1.0);
    let belt = pose::surface_ring(&f, waist, upp, rp * v(0.0, -1.0, 0.0), 48, 0.0, 12.0, None);
    if !belt.is_empty() {
        let bc = belt.iter().copied().fold(V3::default(), |a, b| a + b) / belt.len() as f64;
        for j in 0..2 {
            let mut pts: Vec<V3> = Vec::new();
            for (i, q) in belt.iter().copied().chain(belt[..1].iter().copied()).enumerate() {
                let ph = 2.0 * PI * 3.0 * i as f64 / belt.len() as f64 * 4.0 + j as f64 * PI;
                let rad = (q - bc - upp * (q - bc).dot(upp)).unit();
                pts.push(q + rad * (0.28 + 0.14 * ph.cos()) + upp * 0.2 * ph.sin());
            }
            for (aa, bb) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
                if (bb - aa).len() < 2.0 {
                    f.add(Cone(aa, bb, cfg.r_feature(0.27), cfg.r_feature(0.27)), 0.05);
                }
            }
        }
        let kd = rp * v(0.35, -1.0, 0.0).unit();
        let kq = f.surface_point(waist, kd, 8.0).ok_or("no surface here")?;
        f.add(Ellipsoid(kq + kd * 0.35, v(0.6, 0.5, 0.55), basis(kd, v(0.0, 0.0, 1.0))), 0.1);
        for (j, (ox, ln)) in [(-0.4, 6.0), (0.35, 4.6)].into_iter().enumerate() {
            let mut pts = vec![kq + kd * 0.35];
            for dz in linspace(0.8, ln, 6) {
                let o = waist - v(0.0, 0.0, dz) + rp * v(ox + 0.1 * dz * (if j != 0 { 1.0 } else { -1.0 }) * 0.3, 0.0, 0.0);
                let q2 = f.surface_point(o, kd, 9.0).ok_or("no surface here")?;
                pts.push(q2 + human::grad(&f, q2) * 0.32);
            }
            biped::tube(&mut f, &pts, &[cfg.r_feature(0.3)], 0.06, false);
            let e = pts[pts.len() - 1];
            f.add(Ring(e + v(0.0, 0.0, 0.35), v(0.0, 0.0, 1.0).unit(), 0.3, cfg.r_feature(0.15)), 0.03); // whipping
            for tt in [-0.25, 0.0, 0.25] {
                // frayed end
                f.add(Cone(e, e + v(tt * 0.7, 0.0, -0.8) + kd * 0.1, cfg.r_feature(0.17), cfg.r_feature(0.15)), 0.04);
            }
        }
    }
    // head, face, hair
    townsfolk::apply_padded(&mut f, &hb, 0.5);
    townsfolk::apply_padded(&mut f, &hd, 0.5);
    f.apply_each(&face);
    f.apply_each(&must);
    f.apply_each(&must_det);
    f.apply_each(&hair);
    if !cfg.fdm {
        // deeper furrows on the bald forehead and age lines
        for z in [1.45, 1.75] {
            // higher up the bald forehead (old_face cuts the lower ones)
            let pts = linspace(-0.9, 0.9, 7)
                .map(|x| pp(v(x, -1.95 + 0.2 * x * x - 0.1 * (z - 1.05), z + 0.06 * (x * 3.0).cos())))
                .collect::<Vec<_>>();
            for (aa, bb) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
                f.sub(Cone(aa, bb, 0.06 * hs, 0.06 * hs), 0.03);
            }
        }
        for sx in [-1.0, 1.0] {
            f.sub(Cone(pp(v(sx * 0.5, -2.35, -0.85)), pp(v(sx * 0.95, -2.15, -1.6)), 0.065 * hs, 0.065 * hs), 0.04);
        }
    }
    // beard: from the jaw down the front to the belt, strand clumps over it
    let chin = pp(v(0.0, -1.85, -1.95));
    let zb = waist[2] + 0.4;
    let fyb = (rc * v(0.0, -1.0, 0.0)).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
    let sideb = v(0.0, 0.0, 1.0).cross(fyb);
    let mut beard_ax: Vec<(V3, f64, f64)> = Vec::new();
    let n_b = 8;
    for i in 0..n_b {
        let t = i as f64 / (n_b as f64 - 1.0);
        let z = chin[2] + 0.4 - (chin[2] + 0.4 - zb) * t;
        let q = if i == 0 {
            chin
        } else {
            let o = v(pel[0] + 0.15 * (t * 2.5).sin(), pel[1] - 1.0, z);
            let Some(q) = f.surface_point(o, fyb, 12.0) else { continue };
            q
        };
        beard_ax.push((q, (1.9 - 1.35 * t.powf(1.3)) * s, (1.05 - 0.45 * t) * s));
    }
    let mb = M3([sideb, fyb, v(0.0, 0.0, 1.0)]);
    for (i, (q, w, dep)) in beard_ax.iter().copied().enumerate() {
        // the top mass sits back against the chin (pushed forward it jutted out like a lower jaw
        // in front of the moustache)
        f.add(
            Ellipsoid(
                q + fyb * (dep * (if i != 0 { 0.6 } else { 0.05 })),
                v(w, dep * (if i != 0 { 1.0 } else { 0.8 }), 1.15),
                mb,
            ),
            0.7,
        );
    }
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(pp(v(sx * 1.05, -1.45, -1.55)), v(0.6, 0.65, 0.95) * hs, rhrh), 0.4);
    }
    f.add(Ellipsoid(pp(v(0.0, -1.75, -2.2)), v(1.35, 0.85, 1.05) * hs, rhrh), 0.5); // full beard over the jaw and chin
    f.add(Ellipsoid(pp(v(0.0, -2.3, -2.0)), v(1.0, 0.55, 0.8) * hs, rhrh), 0.35); // beard under the moustache, flush with its ends
    f.add(Ellipsoid(pp(v(0.0, -2.15, -2.75)), v(1.15, 0.6, 0.8) * hs, rhrh), 0.4); // ... and on down to the strands
    if beard_ax.len() > 2 {
        let m = beard_ax.len();
        for (j, a0) in linspace(-1.2, 1.2, 12).enumerate() {
            let mut pts: Vec<V3> = Vec::new();
            for (i, (q, _w, dep)) in beard_ax.iter().copied().enumerate() {
                if i == 0 {
                    continue; // strands start below the chin, under the moustache
                }
                let t = i as f64 / (m as f64 - 1.0);
                let a = a0 * (1.0 - 0.7 * t) + 0.15 * (3.0 * t + j as f64).sin();
                let d = fyb * a.cos() + sideb * a.sin() * 1.4;
                let sp = f.surface_point(q + fyb * dep * 0.6 - d * 0.1, d.unit(), 4.0);
                if let Some(sp) = sp {
                    pts.push(sp - d.unit() * 0.08);
                }
            }
            if pts.len() > 2 {
                let rr = (0..pts.len())
                    .map(|i| ((0.32 - 0.18 * (i as f64 / (pts.len() as f64 - 1.0)).powf(1.5)) * s).max(cfg.pick(0.32, 0.5)))
                    .collect::<Vec<_>>();
                biped::tube(&mut f, &pts, &rr, cfg.pick(0.1, 0.25), false);
            }
        }
        let e = beard_ax[beard_ax.len() - 1].0 + fyb * 0.3;
        f.add(Cone(e, e - v(0.0, 0.0, 0.9), 0.5 * s, cfg.pick(0.38, 0.6)), 0.25);
    }
    // crook, charm, hands
    let (_tt2, tip, _dt, ck) = crook(cfg, &mut f, b, ax_s, l_staff, rs, seed);
    charm(cfg, &mut f, tip, seed);
    st.hook_top = (ck + ax_s * 1.75)[2] - hh;
    f.apply_each(&fb_l);
    f.apply_each(&fd_l);
    f.apply_each(&fb_r);
    f.apply_each(&fd_r);
    for sx in [-1.0, 1.0] {
        // bony wrists into the fists
        f.add(Cone(jj.wrist[sx], if sx == 1.0 { hp_l } else { hp_r }, 0.55 * s, 0.6 * s), 0.25);
    }
    // slippers under the hem
    for (x, y, yaw) in [(1.7, -3.2, 15.0_f64), (-1.9, -2.6, -18.0)] {
        let fw = v(yaw.to_radians().sin(), -yaw.to_radians().cos(), 0.0);
        let c0 = v(x, y, hh + 0.55);
        f.add(Ellipsoid(c0, v(0.9, 1.35, 0.6), basis(v(0.0, 0.0, 1.0), fw)), 0.3);
        f.add(Ellipsoid(c0 + fw * 1.1 + v(0.0, 0.0, 0.0), v(0.75, 0.9, 0.5), basis(v(0.0, 0.0, 1.0), fw)), 0.25);
    }
    f.apply_each(&base_props(cfg, hh, seed));
    for (x, y, r) in [(5.5, -6.0, 0.6), (6.3, -4.9, 0.45), (-7.0, 3.6, 0.55), (4.2, 6.5, 0.5)] {
        // pebbles
        f.add(Ellipsoid(v(x, y, hh + 0.05), v(r * 1.2, r, r * 0.6), M3::ID), 0.15);
    }
    f.map(|pt, dist| dist.max(hh - 0.6 - pt[2]));
    let m_body = f.to_solid()?;
    st.crown = jj.crown[2] - hh;
    let base = textured_base(dd, Style::Earth, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", st.crown), ("hook_top", st.hook_top)])
}

/// A cloth bundle tied at the top, sitting on the ground beside his left foot.
fn base_props(cfg: &Cfg, h: f64, _seed: u64) -> Vec<Op> {
    let c = v(6.0, 1.8, h);
    // the sack
    // gathered neck
    // tie
    let mut ops = vec![
        add(Ellipsoid(c + v(0.0, 0.0, 1.1), v(1.8, 1.5, 1.25), M3::ID), 0.35),
        add(Cone(c + v(0.0, 0.0, 2.0), c + v(0.0, 0.0, 2.55), 0.5, 0.4), 0.2),
        add(Ring(c + v(0.0, 0.0, 2.2), v(0.0, 0.0, 1.0).unit(), 0.45, cfg.r_feature(0.22)), 0.05),
    ];
    for a in [0.6_f64, 2.4] {
        // two knotted corners
        let d = v(a.cos(), a.sin(), 0.6);
        ops.push(add(Ellipsoid(c + v(0.0, 0.0, 2.55) + d * 0.5, v(0.45, 0.32, 0.3), basis(d.unit(), v(0.0, 0.0, 1.0))), 0.12));
    }
    if !cfg.fdm {
        for a in common::arange(0.0, 360.0, 45.0).map(|t| t.to_radians()) {
            // folds pulled up into the tie
            let d = v(a.cos(), a.sin(), 0.0);
            ops.push(sub(Cone(c + d * 1.55 + v(0.0, 0.0, 0.9), c + d * 0.55 + v(0.0, 0.0, 2.0), 0.09, 0.09), 0.05));
        }
    }
    ops
}
