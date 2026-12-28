//! Pirate Captain (#1070), Medium, 25 mm base: a scarred old sea wolf on his own quarterdeck, the left boot up on a
//! powder keg, the peg leg braced behind, rapier raised in the right fist and a flintlock levelled in the left.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::base_dims;
use crate::bases::bevel_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::UP;
use crate::geom::V3;
use crate::geom::basis;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::modulo;
use crate::geom::rot;
use crate::geom::v;
use crate::kits::bandit;
use crate::kits::common;
use crate::kits::human;
use crate::kits::pose;
use crate::kits::pose::Pose;
use crate::kits::pose::Sides;
use crate::kits::prims::Blade;
use crate::kits::prims::Skirt;
use crate::kits::undead;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Displace;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::Tube;
use crate::sdf::smin;
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const CROWN: f64 = 30.6;
const KEG: [f64; 2] = [4.3, -5.0];
const KEG_H: f64 = 4.5;

fn pose(h: f64) -> Pose {
    let s: f64 = 1.04;
    let mut p = Pose {
        scale: s,
        pelvis: v(-0.6, 1.0, 0.0),
        pelvis_rot: v(-2.0, -3.0, 8.0),
        chest_rot: v(-6.0, 2.0, -8.0),
        head_rot: v(3.0, 0.0, 12.0),
        ankle: Sides(v(-3.2, 2.0, h + 1.2), v(KEG[0] - 0.2, KEG[1] + 1.0, h + KEG_H + 1.25 * s)),
        toe: Sides(v(-0.4, -1.0, 0.0), v(0.25, -1.0, 0.0)),
        knee_pole: Sides(v(-0.3, -1.0, 0.0), v(0.45, -1.0, 0.3)),
        hand: Sides(v(-8.3, -3.0, h + 23.6), v(6.3, -5.0, h + 20.3)),
        elbow_pole: Sides(v(-0.6, 0.5, -1.0), v(0.9, 0.5, -0.7)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(-0.6, 1.0, h + CROWN - j0.crown[2]);
    p
}

/// Flintlock: grip centre c, barrel along a, `u` up. Returns the grip axis.
fn pistol(cfg: &Cfg, f: &mut Field, c: V3, a: V3, u: V3, s: f64) {
    let a = a.unit();
    let u = (u - a * u.dot(a)).unit();
    let sd = a.cross(u);
    let at = |x: f64, y: f64, z: f64| c + (a * x + u * y + sd * z) * s;
    let rb = cfg.pick(0.36, 0.55);
    f.add(
        Tube::new(
            &undead::spline(
                &[at(-0.75, -1.35, 0.0), at(-0.35, -0.3, 0.0), at(0.25, 0.65, 0.0), at(1.4, 0.85, 0.0), at(3.6, 0.95, 0.0)],
                4,
            ),
            &{
                let mut all: Vec<f64> = vec![0.52 * s; 5];
                all.extend(vec![0.55 * s; 7]);
                all.extend(vec![(0.4 * s).max(rb); 5]);
                all
            },
            false,
        ),
        0.05,
    ); // stock
    f.add(Cone(at(0.1, 1.3, 0.0), at(4.7, 1.3, 0.0), 0.45 * s, rb * s), 0.05); // barrel
    f.add(Ring(at(4.7, 1.3, 0.0), a.unit(), 0.36 * s, cfg.pick(0.26, 0.32) * s), 0.05); // muzzle ring
    if !cfg.choose(false, true) {
        f.sub(Cone(at(4.45, 1.3, 0.0), at(5.6, 1.3, 0.0), 0.2 * s, 0.2 * s), 0.02); // bore
    }
    for x in [2.0, 3.4] {
        f.add(Ring(at(x, 1.12, 0.0), a.unit(), 0.44 * s, 0.17 * s), 0.04);
    }
    f.add(Ellipsoid(at(-0.85, -1.6, 0.0), v(0.62, 0.62, 0.45) * s, basis(at(-0.85, -1.6, 0.0) - at(-0.35, -0.3, 0.0), a)), 0.05); // butt cap
    for z in [-1.0, 1.0] {
        // lock plate, cock and frizzen on both sides read as one mass from any view
        f.add(Cuboid(at(0.8, 0.95, 0.42 * z), v(0.95, 0.35, 0.16) * s, 0.08 * s, M3([a, u, sd])), 0.04);
    }
    f.add(
        Tube::new(&[at(0.3, 1.2, 0.25), at(-0.05, 1.95, 0.2), at(0.45, 2.3, 0.15)], &vec![cfg.pick(0.33, 0.55) * s; 3], false),
        0.05,
    );
    f.add(Tube::new(&[at(1.05, 1.5, 0.15), at(1.25, 2.1, 0.1)], &vec![cfg.pick(0.33, 0.55) * s; 2], false), 0.05);
    f.add(
        Tube::new(
            &undead::spline(&[at(1.6, 0.5, 0.0), at(1.2, -0.25, 0.0), at(0.35, -0.2, 0.0)], 4),
            &vec![cfg.pick(0.2, 0.42) * s; 9],
            false,
        ),
        0.04,
    ); // trigger guard
}

/// Cup-hilted rapier: grip centre c, blade along ax; `out`: the knuckle side.
fn rapier(cfg: &Cfg, f: &mut Field, c: V3, ax: V3, out: V3, l: f64) {
    let ax = ax.unit();
    let o = (out - ax * out.dot(ax)).unit();
    let w = o.cross(ax);
    f.add(Cone(c - ax * 1.3, c + ax * 1.3, cfg.r_haft(0.42), cfg.r_haft(0.42)), 0.0);
    let g = c + ax * 1.45;
    let pts = [0.0, 0.3, 0.7, 0.93, 1.0].into_iter().map(|t| g + ax * l * t).collect::<Vec<_>>();
    let hw = [cfg.pick(0.52, 0.66), cfg.pick(0.47, 0.62), cfg.pick(0.4, 0.58), cfg.pick(0.32, 0.55), cfg.pick(0.05, 0.5)];
    f.add(Blade::new(&pts, &hw, cfg.pick(0.66, 1.15), w), 0.05);
    f.add(Cone(g, g + ax * 1.5, 0.5, 0.36), 0.1); // ricasso
    let cup = {
        let cfg = *cfg;
        move |p: V3| {
            let (dx, dy, dz) = (p[0] - g[0], p[1] - g[1], p[2] - g[2]);
            let h = dx * ax[0] + dy * ax[1] + dz * ax[2];
            let r2 = dx * dx + dy * dy + dz * dz - h * h;
            let q = (r2.max(0.0) + (h + 1.35).powi(2)).sqrt(); // bowl opening towards the hand
            ((q - 1.75).abs() - cfg.pick(0.3, 0.5)).max(-h - 0.75)
        }
    };
    f.add(Func(cup, g - V3::splat(2.4), g + V3::splat(2.4)), 0.04);
    f.add(Ring(g - ax * 0.75, ax.unit(), 1.65, cfg.pick(0.27, 0.5)), 0.04);
    f.add(Tube::new(&[g + ax * 0.1 - w * 2.7, g + ax * 0.1 + w * 2.7], &vec![cfg.pick(0.3, 0.5); 2], false), 0.08);
    for sg in [-1.0, 1.0] {
        f.add(Sphere(g + ax * 0.1 + w * sg * 2.7, cfg.pick(0.44, 0.58)), 0.05);
    }
    f.add(
        Tube::new(
            &undead::spline(&[g - ax * 0.7 + o * 1.5, c - ax * 0.4 + o * 1.75, c - ax * 1.75 + o * 0.3], 5),
            &vec![cfg.pick(0.3, 0.5); 11],
            false,
        ),
        0.08,
    ); // knuckle bow
    f.add(Ellipsoid(c - ax * 1.85, v(0.62, 0.62, 0.75), basis(ax, o)), 0.08);
}

/// Macaw perched at `foot`, facing fwd (horizontal).
fn parrot(cfg: &Cfg, f: &mut Field, foot: V3, fwd: V3, s: f64) {
    let fw = v(fwd[0], fwd[1], 0.0).unit();
    let sd = fw.cross(UP);
    let m = M3([sd, fw, UP]);
    let p = |x: f64, y: f64, z: f64| foot + m * (v(x, y, z) * s);
    let tilt = rot(-20.0, 0.0, 0.0);
    f.add(Ellipsoid(p(0.0, -0.1, 1.5), v(0.88, 0.85, 1.5) * s, m * tilt), 0.1);
    f.add(Ellipsoid(p(0.0, 0.45, 3.05), v(0.68, 0.82, 0.74) * s, m), 0.3);
    f.add(
        Tube::new(
            &undead::spline(&[p(0.0, 1.0, 3.2), p(0.0, 1.55, 3.05), p(0.0, 1.68, 2.45)], 4),
            &linspace(0.44, cfg.pick(0.24, 0.52), 9).map(|t| t * s).collect::<Vec<_>>(),
            false,
        ),
        0.06,
    ); // hooked beak
    f.add(Sphere(p(0.0, 1.05, 2.72), 0.27 * s), 0.06);
    for sg in [-1.0, 1.0] {
        f.add(Sphere(p(sg * 0.6, 0.72, 3.22), 0.2 * s), 0.02);
        for (i, (r, z1)) in [(0.5, 0.15), (0.42, -0.45), (0.36, -1.1)].into_iter().enumerate() {
            // folded wing in three rows of feathers
            f.add(
                Tube::new(
                    &undead::spline(
                        &[
                            p(sg * 0.82, 0.25 - 0.3 * i as f64, 2.15 - 0.15 * i as f64),
                            p(sg * 0.95, -0.3 - 0.3 * i as f64, 1.1 - 0.1 * i as f64),
                            p(sg * 0.5, -0.95 - 0.22 * i as f64, z1),
                        ],
                        4,
                    ),
                    &linspace(r, cfg.pick(0.32, 0.54), 9).map(|t| t * s).collect::<Vec<_>>(),
                    false,
                ),
                0.04,
            );
        }
        f.add(Cone(p(sg * 0.35, 0.3, 0.3), p(sg * 0.38, 0.6, -0.2), cfg.pick(0.32, 0.54) * s, cfg.pick(0.32, 0.54) * s), 0.08);
    }
    for (x, ln) in [(-0.3, 3.4), (0.3, 3.7), (0.0, 4.6)] {
        f.add(
            Tube::new(
                &undead::spline(&[p(x, -0.7, 0.5), p(x * 1.2, -1.35, -0.6), p(x * 1.1, -1.75, -ln + 1.0)], 4),
                &linspace(0.42, cfg.pick(0.33, 0.56), 9).map(|t| t * s).collect::<Vec<_>>(),
                false,
            ),
            0.06,
        );
    }
}

/// A lock of hair through `qq`, combed into strands.
fn lock<'a>(cfg: &Cfg, nz: &'a Noise3, qq: &[V3], r0: f64, r1: f64, r2: f64) -> impl Prim + use<'a> {
    let w = linspace(0.0, 1.0, qq.len())
        .map(|t| interp(t, &[0.0, 0.45, 1.0], &[r0, r1, cfg.pick(r2, r2.max(0.56))]))
        .collect::<Vec<_>>();
    let strand = move |p: V3| 0.07 * nz.at(v(p[0] * 2.2, p[1] * 2.2, p[2] * 0.45));
    Displace(Tube::new(qq, &w, true), strand, 0.1)
}

/// A plait of three strands along `pts`, its crossings facing `front`.
fn braid(f: &mut Field, front: V3, pts: &[V3], r0: f64, r1: f64, turns: f64) {
    let qq = undead::spline(pts, 10);
    let n = qq.len();
    let grad = (0..n)
        .map(|j| {
            let (a, b) = (j.saturating_sub(1), (j + 1).min(n - 1));
            (qq[b] - qq[a]) / (b - a) as f64
        })
        .collect::<Vec<_>>();
    let core = linspace(r0, r1, n).collect::<Vec<_>>();
    f.add(Tube::new(&qq, &core.iter().map(|c| c * 0.75).collect::<Vec<_>>(), false), 0.04);
    for i in 0..3 {
        let mut out: Vec<V3> = Vec::new();
        for j in 0..n {
            let tt = grad[j].unit();
            let sd = tt.cross(front).unit();
            let ww = 2.0 * PI * (turns * j as f64 / (n as f64 - 1.0) + i as f64 / 3.0);
            out.push(qq[j] + sd * core[j] * 0.7 * ww.sin() + sd.cross(tt) * core[j] * 0.42 * (2.0 * ww).sin());
        }
        f.add(Tube::new(&out, &core.iter().map(|c| c * 0.6).collect::<Vec<_>>(), false), 0.03);
    }
}

/// Points on the surface round c, all the way round in the plane the pelvis faces (`rp`).
fn ring(f: &Field, rp: M3, c: V3, n: usize) -> Vec<V3> {
    linspace(0.0, 2.0 * PI, n + 1).filter_map(|a| f.surface_point(c, rp * v(a.sin(), -a.cos(), 0.0), 5.5)).collect()
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1070;
    let dd = DIAM;
    let (rr, hh, r_top) = base_dims(dd);
    let fdm = cfg.fdm;
    let h = cfg.vox(cfg.pick(0.122, 0.126));
    let p = pose(hh);
    let jj = p.solve();
    let (s, hs, rcrc, rp, rh) = (jj.s, jj.hs, jj.rc, jj.rp, jj.rh);
    let crown = jj.crown[2] - hh;
    let mut rng = Rng::new(seed);
    let nz = Noise3::new(0.8, seed);
    let pc = |q: V3| jj.chest + rcrc * (q * s);
    let pp = |q: V3| jj.pelvis + rp * (q * s);
    let pp2 = |q: V3| jj.head + rh * (q * hs);
    let mut f = Field::new(v(-rr - 0.3, -rr - 0.3, hh - 0.7), v(rr + 0.3, rr + 0.3, hh + 41.0), h);
    // torso and legs
    let mut ops = pose::torso(&jj, 0.35, 1.06);
    ops.extend(bandit::torso_extra_ops(&jj));
    ops.extend(bandit::garment_ops(&jj, 1.05));
    ops.extend(bandit::leg_ops(&jj, 1.0, 1.12));
    ops.extend(bandit::leg_ops(&jj, -1.0, 1.14).into_iter().take(6));
    f.apply_ops(&ops);
    // coat over the waistcoat, its lapels and the baldric: steps in the surface, in body coordinates
    // body coordinates of a point and how far up the coat reaches there
    let torso_band = |w: V3| {
        let q = rcrc.inv(w - jj.chest) / s;
        let z0 = rp.inv(w - jj.pelvis)[2] / s;
        (q, ((z0 - 0.2) / 0.3).clamp(0.0, 1.0) * ((q[2] - 3.6) / -0.4).clamp(0.0, 1.0))
    };
    let ss = |x: f64| (0.5 + x / (2.0 * 0.24)).clamp(0.0, 1.0);
    f.ripple(1.2, |w| {
        let (q, m) = torso_band(w);
        let (x, y, z) = (q[0].abs(), q[1], q[2]);
        let front = y < 0.3;
        let edge = 1.15 + 0.1 * (z + 1.0).clamp(0.0, 9.0).powf(1.5); // half gap between the coat fronts, wider upward
        let coat = if front { ss(x - edge) } else { 1.0 };
        let lap = if front { ss(x - edge) * ss(edge + (0.55 + 0.42 * (z + 1.8).clamp(0.0, 3.2)) - x) * ss(z + 2.6) } else { 0.0 };
        let seam = if !front { (-(q[0] / 0.1).powi(2)).exp() } else { 0.0 };
        -(m * (0.42 * coat + 0.34 * lap - cfg.pick(0.12, 0.0) * seam))
    });
    let fwd = (rcrc * v(0.0, -1.0, 0.0)).unit();
    let n_b = 6;
    for i in 0..n_b {
        // waistcoat: button line
        if let Some(c) = f.surface_point(pc(v(0.0, 0.0, -2.9 + 0.95 * i as f64)), fwd, 6.0) {
            f.add(Sphere(c, cfg.pick(0.27, 0.5)), 0.03);
        }
    }
    if !fdm {
        for zz in common::arange(-3.4, 2.0, 0.1) {
            if let Some(c) = f.surface_point(pc(v(0.38, 0.0, zz)), fwd, 6.0) {
                f.sub(Sphere(c, 0.09), 0.03);
            }
        }
    }
    for sx in [-1.0, 1.0] {
        for zz in [-3.0, -1.9, -0.8] {
            // coat buttons outside the edge
            let e = 1.15 + 0.1 * 0.0_f64.max(zz + 1.0).powf(1.5);
            if let Some(c) = f.surface_point(pc(v(sx * (e + 1.15), 0.0, zz)), (fwd + rcrc * v(sx * 0.25, 0.0, 0.0)).unit(), 6.0) {
                f.add(Ellipsoid(c, v(0.36, 0.36, 0.36), M3::ID), 0.03);
            }
        }
    }
    // baldric from the right shoulder to the left hip
    let bn = v(0.72, 0.0, 0.69).unit();
    f.ripple(1.2, |w| {
        let (q, m) = torso_band(w);
        let dist = q.dot(bn) - 0.25;
        -(((3.6 - q[2]) / 0.3).clamp(0.0, 1.0) * m * cfg.pick(0.46, 0.5) * ss(0.75 - dist.abs()))
    });
    // coat skirt, windblown folds
    let pel = jj.pelvis;
    f.add(
        Skirt {
            c: v(pel[0], pel[1] + 0.1, 0.0),
            rx: 2.95 * s,
            ry: 2.2 * s,
            z_top: pel[2] + 1.0,
            z_bot: pel[2] - 9.6 * s,
            t: cfg.pick(0.95, 1.25),
            flare: 0.29,
            open: (0.3, 1.25),
            folds: (0.42, 11.0),
            hem_amp: 0.35,
            vent: 0.0,
            yaw: 10.0,
        },
        0.3,
    );
    // pocket flaps
    for sx in [-1.0, 1.0] {
        let d = (rp * v(sx * 1.0, -0.12, 0.0)).unit();
        let Some(c) = f.surface_point(pp(v(0.0, 0.0, -2.6)), d, 8.0) else { continue };
        f.add(Cuboid(c + d * 0.08, v(1.05, cfg.pick(0.32, 0.5), 0.5), 0.12, basis(v(-d[0] * 0.28, -d[1] * 0.28, 1.0), d)), 0.05);
        for o in [-0.6, 0.6] {
            f.add(Sphere(c + d * 0.42 + d.cross(UP) * o - UP * 0.15, cfg.pick(0.22, 0.5)), 0.03);
        }
    }
    // sash, belt, buckle, sash ends
    let wc = pp(v(0.0, 0.0, 1.55));
    let up_p = rp * UP;
    let rows = [-0.75, -0.25, 0.25, 0.75].map(|dz| ring(&f, rp, wc + up_p * dz, 60));
    for (i, row) in rows.into_iter().enumerate() {
        // sash: four soft rolls, slightly wavering
        let mut rg = row
            .into_iter()
            .enumerate()
            .map(|(j, qq)| qq + up_p * 0.13 * (0.35 * j as f64 + 1.7 * i as f64).sin())
            .collect::<Vec<_>>();
        let last = rg.len() - 1;
        rg[last] = rg[0];
        f.add(Tube::new(&rg, &vec![cfg.pick(0.4, 0.52); rg.len()], false), 0.1);
    }
    let rg = ring(&f, rp, wc - up_p * 0.25, 60);
    let fr = rg[0];
    for dz in [-0.28, 0.28] {
        f.add(
            Tube::new(
                &rg.iter().copied().map(|qq| qq + up_p * dz).collect::<Vec<_>>(),
                &vec![cfg.pick(0.32, 0.5); rg.len()],
                false,
            ),
            0.25,
        );
    }
    let fd = (rp * v(0.0, -1.0, 0.0)).unit();
    let mb = M3([fd.cross(up_p), fd, up_p]);
    f.add(Cuboid(fr + fd * 0.2, v(1.15, 0.45, 0.95), 0.2, mb), 0.05);
    f.sub(Cuboid(fr + fd * 0.85, v(0.68, 0.45, 0.5), 0.1, mb), 0.03);
    f.add(Cone(fr + fd * 0.35, fr + fd * 0.4 + mb.0[0] * 0.9, cfg.pick(0.2, 0.35), cfg.pick(0.2, 0.35)), 0.03);
    let kd = (rp * v(-0.72, -0.7, 0.0)).unit();
    let kn = f.surface_point(wc, kd, 6.0).ok_or("no surface here")?;
    f.add(Ellipsoid(kn + kd * 0.1, v(0.75, 0.75, 0.62), M3::ID), 0.12);
    for (ww, ln, r1) in [(-0.35, 5.4, 0.62), (0.45, 4.2, 0.56)] {
        let sd = kd.cross(UP);
        let qq = undead::spline(
            &[
                kn + kd * 0.1,
                kn + kd * 0.75 + sd * ww - UP * 1.3,
                kn + kd * 1.15 + sd * ww * 1.8 - UP * ln * 0.65,
                kn + kd * 1.7 + sd * ww * 2.4 - UP * ln,
            ],
            4,
        );
        let nr = (kd + UP * 0.25).unit();
        let qq = qq.iter().copied().map(|qq2| qq2 - nr * (qq2 - qq[0]).dot(nr)).collect::<Vec<_>>(); // a Blade is flat: keep its line in the plane
        let hw = linspace(0.42, r1 + 0.12, qq.len()).collect::<Vec<_>>();
        f.add(Blade::new(&qq, &hw, cfg.pick(0.7, 1.05), nr), 0.08);
        if !fdm {
            for o in [-0.22, 0.2] {
                f.sub(
                    Tube::new(
                        &qq[3..].iter().copied().map(|qq2| qq2 + sd * o + nr * 0.38).collect::<Vec<_>>(),
                        &vec![0.08; qq.len() - 3],
                        false,
                    ),
                    0.04,
                );
            }
        }
        for o in linspace(-0.5, 0.5, cfg.choose(4, 2)) {
            let e = qq[qq.len() - 1] + sd * o;
            f.add(Cone(e, e - UP * 0.95 + kd * 0.1, cfg.pick(0.24, 0.5), cfg.pick(0.2, 0.5)), 0.05);
        }
    }
    // second pistol, thrust through the sash at the left front
    let dl = (rp * v(0.62, -0.8, 0.0)).unit();
    let c = f.surface_point(wc, dl, 6.0).ok_or("no surface here")?;
    pistol(cfg, &mut f, c + dl * 0.15 + UP * 1.5, v(0.45, 0.1, -1.0).unit(), dl.cross(v(0.45, 0.1, -1.0)).unit() * -1.0, 0.86);
    // arms: sleeves, folds, cuffs
    let mut ao: Vec<Op> = Vec::new();
    for sx in [-1.0, 1.0] {
        ao.extend(bandit::arm_ops(&jj, sx, 1.2, false));
    }
    f.apply_ops(&ao);
    for sx in [-1.0, 1.0] {
        let (el, wr, sh) = (jj.elbow[sx], jj.wrist[sx], jj.sh[sx]);
        pose::sleeve_folds(&mut f, el, sh, 1.12 * s, cfg.choose(3, 1), s, wr - el);
        pose::sleeve_folds(&mut f, el, wr, 1.05 * s, cfg.choose(2, 1), s, sh - el);
        let ax = (wr - el).unit();
        let (aa, bb) = (wr - ax * 0.25, wr - ax * 2.2); // deep cuff, flaring to the elbow, with braid and buttons
        f.add(Cone(aa, bb, 1.02 * s, 1.36 * s), 0.0);
        f.add(Cone(el, bb + ax * 0.2, 1.0 * s, 0.95 * s), 0.2);
        f.add(Ring(bb - ax * 0.3, ax.unit(), 1.34 * s, cfg.pick(0.2, 0.45)), 0.05);
        f.add(Ring(aa + ax * 0.65, ax.unit(), 0.88 * s, cfg.pick(0.24, 0.4)), 0.05);
        let e1 = ax.cross(UP).unit() * sx;
        let e2 = ax.cross(e1);
        for a in [-0.9_f64, 0.0, 0.9] {
            let d = e1 * a.cos() + e2 * a.sin();
            f.add(Sphere(bb + ax * 0.75 + d * 1.3 * s, cfg.pick(0.3, 0.5)), 0.03);
        }
        for j in 0..cfg.choose(11, 7) {
            // lace at the wrist
            let a = 2.0 * PI * j as f64 / cfg.choose(11, 7) as f64;
            let d = e1 * a.cos() + e2 * a.sin();
            f.add(Cone(wr + ax * 0.35 + d * 0.6, wr + ax * 1.0 + d * 0.95, cfg.pick(0.3, 0.45), cfg.pick(0.22, 0.45)), 0.12);
        }
    }
    // epaulettes with bullion fringe
    for sx in [-1.0, 1.0] {
        let sh = jj.sh[sx];
        let ax = (jj.elbow[sx] - sh).unit();
        let out = (v(sx, 0.0, 0.0) * 0.8 + ax * 0.45).unit();
        let top = sh + UP * 1.15 + out * 0.35;
        let nrm = (UP + out * 0.45).unit();
        let mm = basis(nrm, v(0.0, 1.0, 0.0));
        f.add(Ellipsoid(top, v(1.75, 1.55, 0.5), mm), 0.08);
        f.add(Cuboid(top - v(0.0, 1.0, 0.0).cross(nrm).unit() * sx * 1.5 + UP * 0.05, v(1.2, 0.75, 0.36), 0.15, mm), 0.1);
        let cen = top - nrm * 0.1;
        let n_f = cfg.choose(17, 9);
        for j in 0..n_f {
            let a = (-105.0 + 210.0 * j as f64 / (n_f as f64 - 1.0)).to_radians();
            let d = mm * v(sx * a.cos() * 1.7 * (if mm.0[0][0] > 0.0 { 1.0 } else { -1.0 }), a.sin() * 1.5, 0.0);
            let q0 = cen + d;
            f.add(Cone(q0, q0 + d.unit() * 0.3 - UP * 1.25, cfg.pick(0.27, 0.5), cfg.pick(0.23, 0.48)), 0.05);
        }
        f.add(
            Tube::new(
                &linspace(0.0, 2.0 * PI, 25)
                    .map(|a| cen + UP * 0.18 + mm * v(a.cos() * 1.62, a.sin() * 1.44, 0.0))
                    .collect::<Vec<_>>(),
                &vec![cfg.pick(0.27, 0.45); 25],
                false,
            ),
            0.05,
        );
    }
    // collar
    let up_c = rcrc * UP;
    let mut col: Vec<V3> = Vec::new();
    for a in linspace(-2.25, 2.25, 25) {
        col.push(jj.neck + rcrc * (v(1.72 * a.sin(), 0.1 + 1.72 * a.cos(), -0.45 + 0.1 * a.cos()) * s));
    }
    for (dz, rr2) in [(0.0, 0.5), (0.45, 0.48), (0.9, 0.46), (1.3, 0.5)] {
        f.add(
            Tube::new(
                &col.iter().copied().map(|qq2| qq2 + up_c * dz + (qq2 - jj.neck) * 0.06 * dz).collect::<Vec<_>>(),
                &vec![cfg.pick(rr2, 0.55); col.len()],
                false,
            ),
            0.12,
        );
    }
    // boot, and the peg leg
    let g = hh + KEG_H - 0.32;
    let (bo, bd) = bandit::boot_ops(cfg, &jj, 1.0, g, 0.62, false, 0.3);
    f.apply_ops(&{
        let mut all: Vec<Op> = bo;
        all.extend(bd);
        all
    });
    let (an, knkn) = (jj.ankle[1.0], jj.knee[1.0]);
    let ax = (knkn - an).unit();
    let t0 = an + (knkn - an) * 0.58;
    f.add(Cone(t0, t0 + ax * 1.7, 1.12 * s, 1.5 * s), 0.12); // bucket top
    f.add(Ring(t0 + ax * 2.3, ax.unit(), 1.5 * s, cfg.pick(0.3, 0.45)), 0.08);
    f.sub(Cone(t0 + ax * 3.4, t0 + ax * 4.2, 1.35 * s, 1.2 * s), 0.08);
    f.apply_ops(&bandit::leg_ops(&jj, 1.0, 1.12)[..7]); // breeches bloused into the bucket top
    let (kr, ar) = (jj.knee[-1.0], jj.ankle[-1.0]);
    let foot = v(ar[0], ar[1], hh - 0.2);
    let ax = (foot - kr).unit();
    let l = (foot - kr).len();
    f.add(Cone(kr + ax * 0.5, kr + ax * 2.6, 1.42 * s, 1.0 * s), 0.06); // leather cup
    f.add(Ring(kr + ax * 0.25, ax.unit(), 1.3 * s, 0.36), 0.08);
    f.add(Ring(kr + ax * 1.7, ax.unit(), 1.2 * s, cfg.pick(0.24, 0.4)), 0.05);
    let prof =
        vec![(2.4, 0.8), (3.1, 0.92), (3.5, 0.62), (3.9, 0.86), (4.4, 0.72), (0.62 * l, 0.66), (0.86 * l, 0.55), (l, 0.52)];
    f.add(
        Tube::new(
            &prof.iter().copied().map(|(t, _)| kr + ax * t).collect::<Vec<_>>(),
            &prof.iter().copied().map(|(_, rr2)| rr2 * s).collect::<Vec<_>>(),
            false,
        ),
        0.05,
    );
    f.add(Cone(foot - ax * 1.3, foot, 0.7, 0.7), 0.03); // iron ferrule
    f.add(Cone(foot - ax * 0.35, foot, 0.85, 0.85), 0.05);
    // hands and weapons
    let hr = jj.hand[-1.0];
    let r_ax = v(-0.1, -0.12, 1.0).unit();
    let fa = (hr - jj.elbow[-1.0]).unit();
    f.add(Cone(jj.wrist[-1.0], hr - fa * 0.3, 0.55 * s, 0.6 * s), 0.2);
    rapier(cfg, &mut f, hr, r_ax, v(-0.35, -1.0, 0.0), 12.6);
    f.apply_ops(&human::grip_ops(cfg, hr, r_ax, v(-1.0, -0.15, 0.0), cfg.r_haft(0.42), s, 1.0, 245.0, true));
    let hl = jj.hand[1.0];
    let a_l = v(0.05, -1.0, 0.1).unit();
    let fa = (hl - jj.elbow[1.0]).unit();
    f.add(Cone(jj.wrist[1.0], hl - fa * 0.2, 0.55 * s, 0.62 * s), 0.2);
    pistol(cfg, &mut f, hl, a_l, UP, 1.08);
    f.apply_ops(&human::grip_ops(
        cfg,
        hl,
        (UP * 0.93 + a_l * 0.38).unit(),
        v(0.8, 0.55, 0.0).unit(),
        0.5 * s,
        0.95 * s,
        1.0,
        245.0,
        true,
    ));
    // head
    let (hb, hd) = bandit::head_ops(cfg, &jj, false, true, 1.06, 1.0, true);
    f.apply_ops(&{
        let mut all: Vec<Op> = hb;
        all.extend(hd);
        all
    });
    let ee = |qq2: V3, rr2: V3| Ellipsoid(pp2(qq2), rr2 * hs, rh);
    f.add(
        Tube::new(
            &undead::spline(&[pp2(v(0.0, -2.2, 0.1)), pp2(v(0.0, -2.72, -0.3)), pp2(v(0.0, -2.72, -0.88))], 4),
            &linspace(0.2, 0.31, 9).map(|t| t * hs).collect::<Vec<_>>(),
            false,
        ),
        0.12,
    ); // hooked nose
    for sx in [-1.0, 1.0] {
        // bushy brows
        f.add(
            Tube::new(
                &undead::spline(&[pp2(v(sx * 0.25, -2.3, 0.4)), pp2(v(sx * 0.75, -2.3, 0.62)), pp2(v(sx * 1.3, -1.85, 0.42))], 3),
                &vec![cfg.pick(0.24, 0.45); 7],
                false,
            ),
            0.08,
        );
    }
    // patch over his left eye, strap round the head
    f.add(ee(v(0.68, -2.08, -0.05), v(0.62, 0.34, 0.58)), 0.05);
    for (aa2, bb2, cc) in [
        (v(0.3, -2.3, 0.35), v(-0.7, -2.1, 0.75), v(-1.75, -0.8, 0.95)),
        (v(1.15, -1.9, 0.1), v(1.75, -0.9, 0.35), v(1.95, 0.2, 0.6)),
    ] {
        f.add(Tube::new(&undead::spline(&[pp2(aa2), pp2(bb2), pp2(cc)], 4), &vec![cfg.pick(0.17, 0.42) * hs; 9], false), 0.04);
    }
    for j in 0..15 {
        // long hair from under the hat to the collar
        let a = (-108.0 + 216.0 * j as f64 / 14.0).to_radians();
        let (c, sn) = (a.cos(), a.sin());
        let (r1, r2) = (pp2(v(1.85 * sn, 0.3 + 2.05 * c, 0.6)), pp2(v(2.05 * sn, 0.35 + 2.3 * c, -1.0)));
        let o = v(r2[0] - jj.head[0], r2[1] - jj.head[1], 0.0).unit();
        let ln = rng.uniform(2.4, 3.3) + 1.0 * 0.0_f64.max(c);
        f.add(
            lock(
                cfg,
                &nz,
                &undead::spline(
                    &[
                        r1,
                        r2,
                        r2 + o * 0.5 - UP * ln * 0.55,
                        r2 + o * rng.uniform(0.8, 1.3) - UP * ln + V3(std::array::from_fn(|_| rng.uniform(-0.2, 0.2))),
                    ],
                    4,
                ),
                0.46,
                0.54,
                0.32,
            ),
            0.06,
        );
    }
    // beard: two rows of combed locks, then three plaits
    f.add(ee(v(0.0, -1.7, -2.5), v(1.15, 0.85, 1.1)), 0.3);
    for (row, (nb, y0, z0, ln0)) in [(13, -1.15, -1.3, 2.5), (9, -1.8, -1.95, 2.9)].into_iter().enumerate() {
        for j in 0..nb {
            let u = -1.0 + 2.0 * j as f64 / (nb as f64 - 1.0);
            let q0 = pp2(v(1.6 * u * (1.0 - 0.2 * row as f64), y0 + 0.95 * u * u, z0 + 0.95 * u * u));
            let d = rh * v(0.45 * u, -0.8 + 0.5 * u * u, -0.2).unit();
            let tip = q0 + d * 0.75 - UP * (ln0 * (1.1 - 0.35 * u.abs())) + v(-0.4 * u, -0.25, 0.0);
            f.add(
                lock(cfg, &nz, &undead::spline(&[q0, q0 + d * 0.6, (q0 + d * 0.9 + tip) * 0.5, tip], 3), 0.36, 0.5, 0.24),
                0.04,
            );
        }
    }
    for (sx, ln) in [(-1.0, 3.0), (1.0, 3.0), (0.0, 4.0)] {
        let r0 = cfg.pick(0.68, 0.72) * (if sx == 0.0 { 1.1 } else { 1.0 });
        let a = pp2(v(sx * 1.05, -2.0 - 0.3 * f64::from(sx == 0.0), -3.3 - 0.35 * f64::from(sx == 0.0)));
        let e = a + v(sx * 1.0, -0.8, -ln);
        braid(
            &mut f,
            rh * v(0.0, -1.0, 0.0),
            &[a, a + v(sx * 0.7, -0.7, -ln * 0.5), e],
            r0,
            r0 * 0.8,
            if sx == 0.0 { 1.7 } else { 1.3 },
        );
        let d = v(0.0, 0.0, -1.0);
        f.add(Ring(e, d.unit(), r0 * 0.75, cfg.pick(0.27, 0.35)), 0.04); // ribbon
        f.add(Cone(e, e + d * 0.2, r0 * 0.75, r0 * 0.75), 0.04);
        f.add(lock(cfg, &nz, &[e, e + d * 0.55, e + d * 1.3], 0.42, 0.52, 0.24), 0.05);
    }
    for sx in [-1.0, 1.0] {
        f.add(
            lock(
                cfg,
                &nz,
                &undead::spline(
                    &[
                        pp2(v(sx * 0.05, -2.5, -1.12)),
                        pp2(v(sx * 0.7, -2.52, -1.35)),
                        pp2(v(sx * 1.35, -2.2, -1.85)),
                        pp2(v(sx * 2.0, -2.0, -1.75)),
                        pp2(v(sx * 2.3, -1.9, -1.25)),
                    ],
                    4,
                ),
                0.34,
                0.46,
                0.16,
            ),
            0.05,
        );
    }
    // bicorne
    let (ww2, ycyc, t) = (4.15, 2.75, cfg.pick(0.38, 0.56) / hs * 1.02);
    let zlo = |xx: f64| 0.82 + 0.85 * (xx.abs() / ww2).powf(1.8);
    let ztop = |xx: f64| 1.45 + 0.42 + 2.35 * (1.0 - (xx.abs() / ww2).powf(2.2)).clamp(0.0, 1.0).powf(0.85);
    let hat = |w: V3| {
        let l = rh.inv(w - jj.head) / hs;
        let (aa, bb, cc2) = (l[0], l[1], l[2]);
        let bb = bb - 0.1;
        let lean = 1.0 + 0.1 * (cc2 - 0.6).clamp(0.0, 4.0); // the flaps open a little upward
        let yc = ycyc * (1.0 - (aa / ww2).powi(2)).clamp(0.0, 1.0).powf(0.75) * lean;
        let sl = (1.0 + (ycyc * 1.5 * aa / ww2.powi(2)).powi(2)).sqrt();
        let side = (bb.abs() - yc) / sl;
        let over = aa.abs() - ww2;
        let shell = (side.abs() - t).max(over);
        let zt = ztop(aa) - 0.25 * f64::from(bb > 0.0);
        let d1 = shell.max((cc2 - zt) * 0.75).max((zlo(aa) - cc2) * 0.85);
        // crown inside the flaps, closed below by the brim
        let crown =
            (((aa / 2.2).powi(2) + (bb / 2.4).powi(2) + ((cc2 - 0.9).max(0.0) / 2.0).powi(2)).sqrt() - 1.0).max(0.75 - cc2) * 1.5;
        let floor = side.max(over).max((zlo(aa) - cc2).max(cc2 - zlo(aa) - 0.75) * 0.85);
        smin(d1, crown.min(floor), 0.1) * hs * 0.9
    };
    let c = pp2(v(0.0, 0.1, 2.0));
    f.add(Func(hat, c - V3::splat(6.2), c + V3::splat(6.2)), 0.0);
    for sg in [-1.0, 1.0] {
        // braid along the flap edges and the lower rim
        let top = |xx: f64| ztop(xx) - 0.25 * f64::from(sg > 0.0);
        for (zf, rr2) in [(&top as &dyn Fn(f64) -> f64, 0.3), (&zlo, 0.26)] {
            let mut qq: Vec<V3> = Vec::new();
            for xx in linspace(-PI / 2.0, PI / 2.0, 37).map(|w| w.sin() * ww2 * 0.985) {
                let zz = zf(xx);
                qq.push(pp2(v(
                    xx,
                    0.1 + sg * ycyc * 0.0_f64.max(1.0 - (xx / ww2).powi(2)).powf(0.75) * (1.0 + 0.1 * 0.0_f64.max(zz - 0.6)),
                    zz,
                )));
            }
            f.add(Tube::new(&qq, &vec![cfg.pick(rr2 * hs, 0.56); qq.len()], false), 0.05);
        }
    }
    // skull and crossed bones on the front flap
    let yf = |zz: f64| 0.1 - ycyc * (1.0 + 0.1 * (zz - 0.6)) - t;
    for sx in [-1.0, 1.0] {
        let (aa2, bb2) = ((sx * 1.45, 1.15), (-sx * 1.45, 2.85));
        let pt = |qq2: (f64, f64)| pp2(v(qq2.0, yf(qq2.1) + 0.2 * qq2.0.abs().powi(2) * 0.3, qq2.1));
        f.add(
            Tube::new(
                &linspace(0.0, 1.0, 7)
                    .map(|u| pt((aa2.0 + (bb2.0 - aa2.0) * u, aa2.1 + (bb2.1 - aa2.1) * u)))
                    .collect::<Vec<_>>(),
                &vec![cfg.pick(0.24, 0.4); 7],
                false,
            ),
            0.04,
        );
        for qq2 in [aa2, bb2] {
            for o in [-0.17, 0.17] {
                f.add(Sphere(pt((qq2.0, qq2.1 + o)), cfg.pick(0.27, 0.4)), 0.04);
            }
        }
    }
    f.add(ee(v(0.0, yf(2.25) + 0.05, 2.25), v(0.78, 0.42, 0.72)), 0.04);
    f.add(ee(v(0.0, yf(1.6) + 0.02, 1.6), v(0.46, 0.36, 0.36)), 0.06);
    for sx in [-1.0, 1.0] {
        f.sub(Sphere(pp2(v(sx * 0.3, yf(2.15) - 0.38, 2.12)), 0.25 * hs), 0.03);
    }
    f.sub(Sphere(pp2(v(0.0, yf(1.8) - 0.36, 1.8)), 0.13 * hs), 0.02);
    if !fdm {
        for xx in [-0.18, 0.0, 0.18] {
            f.sub(Cone(pp2(v(xx, yf(1.5) - 0.36, 1.25)), pp2(v(xx, yf(1.6) - 0.36, 1.58)), 0.055 * hs, 0.055 * hs), 0.02);
        }
    }
    // parrot on the left epaulette
    let sh = jj.sh[1.0];
    parrot(cfg, &mut f, sh + v(1.35, -0.1, 1.55), v(0.35, -1.0, 0.0), 0.98);
    // keg
    let kc = v(KEG[0], KEG[1], 0.0);
    let keg = move |w: V3| {
        let (dx, dy, zzzz) = (w[0] - kc[0], w[1] - kc[1], w[2]);
        let rr2 = (dx * dx + dy * dy).sqrt();
        let u = (zzzz - hh) / KEG_H * 2.0 - 1.0;
        let rad = 2.75 - 0.42 * u * u;
        let a = dy.atan2(dx) * 14.0 / (2.0 * PI);
        let gr = (a - a.round_ties_even()).abs() * 2.0 * PI / 14.0 * 2.6;
        let rad = rad - cfg.pick(0.16, 0.0) * (1.0 - gr / 0.12).clamp(0.0, 1.0);
        let lid = if rr2 < 2.0 { 0.12 } else { 0.0 };
        (rr2 - rad).max((zzzz - (hh + KEG_H - lid)).max(hh - 0.5 - zzzz)) * 0.95
    };
    let kf = Func(keg, kc + v(-3.0, -3.0, hh - 0.6), kc + v(3.0, 3.0, hh + KEG_H + 0.1));
    f.add(kf, 0.03);
    for zz in [0.75, 1.55, KEG_H - 1.45, KEG_H - 0.6] {
        let u = zz / KEG_H * 2.0 - 1.0;
        let rr20 = 2.75 - 0.42 * u * u;
        f.add(
            Func(
                |w: V3| {
                    (((w[0] - kc[0]).hypot(w[1] - kc[1]) - rr20).abs() - 0.17).max((w[2] - hh - zz).abs() - cfg.pick(0.24, 0.32))
                },
                kc + v(-3.3, -3.3, hh + zz - 0.5),
                kc + v(3.3, 3.3, hh + zz + 0.5),
            ),
            0.03,
        );
    }
    f.add(Sphere(kc + v(-0.5, -2.75, hh + KEG_H / 2.0), 0.38), 0.05); // bung
    // round shot, rope coil, coins
    let rr2: f64 = 1.12;
    let b0 = v(-6.6, -4.6, hh + 0.25 + rr2 * 0.86);
    let tri = vec![b0 + v(0.0, 0.0, 0.0), b0 + v(2.2, 0.25, 0.0), b0 + v(0.9, 2.1, 0.0)];
    for qq2 in tri.iter().copied().chain([tri.iter().copied().fold(V3::default(), |a, b| a + b) / 3.0 + UP * 1.72]) {
        f.add(Sphere(qq2, rr2), 0.12);
    }
    let rc = v(5.3, 5.2, hh + 0.2);
    let mut qq: Vec<V3> = Vec::new();
    for a in linspace(0.0, 2.0 * PI * 3.3, 110) {
        let lv = a / (2.0 * PI);
        qq.push(rc + v(2.45 * a.cos() * (1.0 - 0.03 * lv), 2.45 * a.sin() * (1.0 - 0.03 * lv), 0.42 + 0.78 * lv));
    }
    qq.extend(
        vec![
            qq[qq.len() - 1] + v(0.0, -0.9, -0.5),
            qq[qq.len() - 1] + v(-0.5, -2.0, -1.7),
            qq[qq.len() - 1] + v(-1.3, -2.8, -2.55),
        ][..3]
            .to_vec(),
    );
    // laid strands on the coil
    let rope = move |w: V3| {
        let (xx2, yy, zzzz) = (w[0], w[1], w[2]);
        let a = (yy - rc[1]).atan2(xx2 - rc[0]);
        0.07 * (26.0 * a + 6.0 * (zzzz - rc[2]) + 3.0 * (xx2 - rc[0]).hypot(yy - rc[1])).sin()
    };
    f.add(Displace(Tube::new(&qq, &vec![cfg.pick(0.52, 0.62); qq.len()], false), rope, 0.1), 0.05);
    for (xx, yy, tx, ty) in [
        (-0.6, -7.6, 0.1, 0.0),
        (0.7, -8.4, 0.0, 0.2),
        (-1.6, -8.9, 0.15, 0.1),
        (-2.6, -7.4, -0.1, 0.2),
        (-0.4, -9.7, 0.0, -0.1),
        (-3.4, -8.8, 0.2, 0.0),
        (0.0, -8.5, 0.4, 0.3),
    ] {
        let c = v(xx, yy, hh + cfg.pick(0.42, 0.45) + (if tx == 0.4 { 0.3 } else { 0.0 }));
        let nn = v(tx, ty, 1.0).unit();
        f.add(Cone(c, c + nn * 0.01, 0.2, 0.2), 0.0);
        f.add(
            Func(
                |w: V3| {
                    let q = w - c;
                    let along = q.dot(nn);
                    ((q.dot(q) - along * along).max(0.0).sqrt() - 0.68).max(along.abs() - cfg.pick(0.26, 0.4))
                },
                c - V3::splat(1.0),
                c + V3::splat(1.0),
            ),
            0.05,
        );
        f.add(Ring(c + nn * cfg.pick(0.24, 0.36), nn.unit(), 0.5, 0.12), 0.03);
    }
    // deck: planks across the base
    let pw: f64 = 2.9;
    let off = rng.uniforms(0.0, 1.0, 12);
    let lift = rng.uniforms(-0.07, 0.07, 40);
    let deck = |w: V3| {
        let (xx2, yy2, zzzz) = (w[0], w[1], w[2]);
        let yaw = 12.0_f64.to_radians();
        let u = xx2 * yaw.cos() + yy2 * yaw.sin();
        let vv = -xx2 * yaw.sin() + yy2 * yaw.cos();
        let i = (vv / pw + 0.5).floor();
        let e = pw * (0.5 - (vv / pw - i).abs()); // distance to the seam
        let ph = u / 13.0 + off[modulo(i, 12.0) as usize];
        let j = ph.floor();
        let eb = (ph - j).min(1.0 - (ph - j)) * 13.0; // to the butt joint
        let gg = e.min(eb);
        let top = hh + 0.26 + lift[modulo(i * 7.0 + j * 3.0, 40.0) as usize] - 0.42 * (1.0 - gg / 0.24).clamp(0.0, 1.0);
        let top = top + 0.035 * (vv * 9.0 + 1.3 * (u * 0.55 + i).sin() + i).sin() * (gg / 0.5).clamp(0.0, 1.0); // grain
        let nail = (eb - 0.65).hypot((vv / pw - i).abs() * pw - 0.85);
        let top = top + 0.13 * ((0.33 - nail) / 0.08).clamp(0.0, 1.0);
        let r = (xx2 * xx2 + yy2 * yy2).sqrt();
        let top = top - 0.45 * ((r - (r_top - 0.9)) / 0.7).clamp(0.0, 1.0).powi(2); // worn down to the rim
        ((zzzz - top) * 0.9).max(r - (r_top - 0.2))
    };
    f.add(Func(deck, v(-rr, -rr, hh - 0.7), v(rr, rr, hh + 0.8)), 0.06);
    // clip and join
    f.map(|w, dist| dist.max(hh - 0.6 - w[2]));
    f.map(|w, dist| {
        let rr20 = (w[0].powi(2) + w[1].powi(2)).sqrt();
        let low = ((w[2] - hh - 1.0) / 3.0).clamp(0.0, 1.0);
        dist.max(rr20 - (r_top - 0.2) - 0.95 * low)
    });
    f.map(|_, dist| if dist == 0.0 { 0.0001 } else { dist });
    let mm2 = f.to_solid()?;
    figure(bevel_base(dd, cfg).union(&common::largest(mm2)), &[("crown", crown)])
}
