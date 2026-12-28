//! Dao, Large, 50 mm base: a greedy genie of the elemental plane of earth, bursting out of the floor of a mine and
//! winding up a stone maul in both fists.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, interp, linspace, rot, v};
use crate::kits::common::grain;
use crate::kits::elemental::{crack, crystal, octa};
use crate::kits::monster::imp::Cyl;
use crate::kits::pose;
use crate::kits::pose::{Pose, Sides};
use crate::kits::sculpt::boulder;
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Ring, Sphere, Tube, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

/// Right-handed frame whose third column is ax and whose second leans toward hint.
fn basis_part(ax: V3, hint: V3) -> M3 {
    let w = ax.unit();
    let vv = (hint - w * hint.dot(w)).unit();
    M3([vv.cross(w), vv, w])
}

/// A cut gem lying at c, randomly turned.
fn gem(f: &mut Field, c: V3, r: f64, seed: u64, k: f64) {
    let mut g = Rng::new(seed);
    f.add(octa(c, r, rot(g.uniform(-40.0, 40.0), g.uniform(-40.0, 40.0), g.uniform(-40.0, 40.0))), k);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1117;
    let diam = 50.0;
    let (r_b, hh, r_top) = base_dims(diam);
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-r_b, -r_b, hh - 0.7), v(r_b, r_b, zz(60.0)), cfg.vox(0.158));
    let (coarse, fine) = (Arc::new(Noise3::new(1.0 / 0.7, seed)), Arc::new(Noise3::new(1.0 / 2.2, seed)));
    let crag = || grain([(0.17, &coarse), (0.06, &fine)]);
    let pose = Pose {
        scale: 1.75,
        pelvis: v(0.8, 0.6, zz(18.5)),
        pelvis_rot: v(0.0, 3.0, 4.0),
        chest_rot: v(4.0, -3.0, -14.0),
        head_rot: v(6.0, 0.0, 16.0),
        span_mul: 1.24,
        arm_mul: 1.1,
        head_scale: 1.12,
        ankle: Sides(v(-2.0, 0.0, zz(6.0)), v(2.0, 0.0, zz(6.0))),
        hand: Sides(v(-10.2, -9.4, zz(36.0)), v(4.2, -12.4, zz(22.5))),
        elbow_pole: Sides(v(-1.0, 0.5, -0.5), v(1.0, 0.1, -0.5)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let (s, hs, rh, rc, rp) = (jt.s, jt.hs, jt.rh, jt.rc, jt.rp);
    let pp = |q: V3| jt.pelvis + rp * (q * s);
    let pcc = |q: V3| jt.chest + rc * (q * s);
    let ppp = |q: V3| jt.head + rh * (q * hs);
    let ee = |q: V3, r: V3, mm: Option<M3>| Ellipsoid(ppp(q), r * hs, mm.map_or(rh, |mm| rh * mm));
    let ec = |q: V3, r: V3, mm: Option<M3>| Ellipsoid(pcc(q), r * s, mm.map_or(rc, |mm| rc * mm));
    // body
    let mut o = Vec::new();
    o.extend(pose::torso(&jt, 0.75, 1.2));
    o.push(add(Ellipsoid(pp(v(0.0, -0.9, 2.5)), v(2.7, 2.2, 2.0) * s, rp), 0.8)); // paunch
    for sx in [-1.0, 1.0] {
        o.push(add(ec(v(sx * 1.7, -1.75, 1.0), v(1.75, 0.95, 1.2), Some(rot(0.0, sx * 12.0, 0.0))), 0.35)); // pectorals
        o.push(add(ec(v(sx * 2.0, 1.7, 1.2), v(1.5, 0.8, 1.5), Some(rot(0.0, -sx * 18.0, 0.0))), 0.4)); // shoulder blades
        o.push(add(
            Tube::new(
                &[pcc(v(sx * 0.6, 2.0, 1.6)), pp(v(sx * 0.7, 2.0, 2.8)), pp(v(sx * 0.8, 1.9, 0.8))],
                &[0.9, 1.0, 0.8],
                false,
            ),
            0.4,
        ));
        o.push(add(Cone(ppp(v(sx * 1.1, 0.5, -1.6)), jt.sh[sx] + UP * 0.8, 1.5, 1.7), 1.2)); // bull neck
        o.extend(pose::arm(&jt, sx, 1.24, false));
        let (sh, el, wr) = (jt.sh[sx], jt.elbow[sx], jt.wrist[sx]);
        let bend = ((sh + wr) / 2.0 - el).unit();
        let mm = basis_part(el - sh, bend);
        let ln = (el - sh).len();
        o.push(add(Ellipsoid(sh + (el - sh) * 0.55 + mm.0[1] * 0.9, v(1.8, 1.6, 0.33 * ln), mm), 0.2)); // biceps
        for w in [-0.7, 0.7] {
            o.push(add(Ellipsoid(sh + (el - sh) * 0.5 - mm.0[1] * 0.95 + mm.0[0] * w, v(1.4, 1.4, 0.34 * ln), mm), 0.2));
        }
        for w in [-1.2, 0.0, 1.2] {
            // deltoid
            o.push(add(Ellipsoid(sh + mm.0[2] * 0.9 + mm.0[0] * w - mm.0[1] * 0.2, v(1.45, 2.3, 3.1), mm), 0.2));
        }
        let mf = basis_part(wr - el, bend);
        for w in [-0.8, 0.8] {
            o.push(add(Ellipsoid(el + (wr - el) * 0.36 + mf.0[0] * w, v(1.4, 1.75, 3.0), mf), 0.25));
        }
    }
    // head masses
    o.push(add(ee(v(0.0, 0.2, 0.1), v(2.0, 2.2, 2.15), None), 0.3));
    o.push(add(ee(v(0.0, -0.75, -1.15), v(1.85, 1.6, 1.5), None), 0.6));
    o.push(add(ee(v(0.0, -1.5, -2.0), v(1.3, 0.9, 0.75), None), 0.4));
    f.apply_ops(&o);
    // fissured skin
    let cc = pcc(v(0.0, 0.0, 0.2));
    for dirs in [
        &[v(-0.9, -1.0, 0.75), v(-0.55, -1.0, 0.35), v(-0.75, -1.0, -0.1), v(-0.4, -1.0, -0.45)],
        &[v(0.95, -0.9, 0.6), v(0.6, -1.0, 0.15), v(0.75, -1.0, -0.35)],
        &[v(-0.8, 1.0, 0.6), v(-0.3, 1.0, 0.3), v(-0.5, 1.0, -0.2), v(0.1, 1.0, -0.6)],
        &[v(0.9, 1.0, 0.5), v(0.45, 1.0, 0.1), v(0.7, 1.0, -0.4)],
        &[v(-1.0, 0.2, -0.1), v(-1.0, -0.15, -0.6)],
        &[v(1.0, 0.2, -0.1), v(1.0, -0.1, -0.7)],
    ] as [&[V3]; 6]
    {
        crack(&mut f, cc, &dirs.iter().copied().map(|d| rc * d).collect::<Vec<_>>(), 0.34, 0.08);
    }
    let pc = pp(v(0.0, 0.0, 2.6));
    for dirs in [
        &[v(-0.8, -1.0, 0.3), v(-0.4, -1.0, 0.05), v(-0.5, -1.0, -0.25)],
        &[v(0.7, -1.0, 0.35), v(0.35, -1.0, 0.1), v(0.5, -1.0, -0.2)],
    ] as [&[V3]; 2]
    {
        crack(&mut f, pc, &dirs.iter().copied().map(|d| rp * d).collect::<Vec<_>>(), 0.32, 0.08);
    }
    // the maul: haft through both fists, block behind the right shoulder
    let (h_r, h_l) = (jt.hand[-1.0], jt.hand[1.0]);
    let ax = (h_r - h_l).unit();
    f.add(Cone(h_l - ax * 4.6, h_r + ax * 9.0, 0.95, 0.95), 0.05);
    f.add(octa(h_l - ax * 5.2, 2.0, basis_part(ax, UP)), 0.1); // gem pommel
    f.add(Ring(h_l - ax * 3.6, ax.unit(), 0.95, 0.4), 0.08);
    for i in 0..9 {
        // leather wrap between the fists
        f.add(Ring(h_l + (h_r - h_l) * (0.2 + 0.075 * i as f64), (ax + ax.cross(UP) * 0.25).unit(), 0.92, 0.34), 0.1);
    }
    for (c, sx) in [(h_r, -1.0), (h_l, 1.0)] {
        let (fb, fd) = pose::fist(cfg, c, ax, (c - jt.elbow[sx]).unit(), 1.95);
        f.apply_ops(&fb);
        f.apply_each(&fd);
        f.add(Cone(jt.wrist[sx], c, 1.45, 1.35), 0.4);
    }
    let mc = h_r + ax * 9.4;
    let mmm = basis_part(ax, v(0.35, -1.0, 0.3)); // columns: side, striking axis, haft
    f.add(Displace(Cuboid(mc, v(3.5, 5.7, 3.5), 0.45, mmm), crag(), 0.25), 0.05);
    for y in [-3.4, 3.4] {
        // iron bands with rivets
        f.add(Cuboid(mc + mmm.0[1] * y, v(3.85, 0.7, 3.85), 0.3, mmm), 0.05);
        for [u, vv] in [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]] {
            for w in [-1.7, 1.7] {
                f.add(
                    Sphere(
                        mc + mmm * v(u * 3.9 + (if u != 0.0 { 0.0 } else { w }), y, vv * 3.9 + (if vv != 0.0 { 0.0 } else { w })),
                        0.45,
                    ),
                    0.04,
                );
            }
        }
    }
    for g in [-1.0, 1.0] {
        f.add(octa(mc + mmm.0[1] * g * 5.4, 2.5, mmm), 0.05);
        let q = mc + mmm.0[0] * g * 3.55;
        f.sub(Ring(q, mmm.0[0].unit(), 1.25, 0.26), 0.05); // carved ring
        f.sub(Sphere(q, 0.5), 0.05);
    }
    f.add(Cyl::new(mc + ax * 4.0, ax, 1.5, 0.7, 0.2), 0.08); // cap over the haft end
    // column of boulders below the belt
    let top = pp(v(0.0, 0.0, -0.5));
    let foot = v(-1.0, 2.6, zz(0.4));
    let core = spline(&[foot, (foot + top) / 2.0 + v(-1.6, 1.0, 0.0), top], 8);
    f.add(
        Tube::new(
            &core,
            &linspace(0.0, 1.0, core.len()).map(|t| interp(t, &[0.0, 0.35, 0.7, 1.0], &[6.6, 3.7, 3.4, 4.6])).collect::<Vec<_>>(),
            false,
        ),
        0.6,
    );
    for (lev, (t, rr, n, r0)) in [
        (0.05, 7.6, 9, 3.2),
        (0.24, 5.2, 7, 3.0),
        (0.44, 3.7, 6, 2.7),
        (0.64, 3.4, 6, 2.5),
        (0.8, 3.7, 7, 2.3),
        (0.97, 4.3, 9, 2.1),
    ]
    .into_iter()
    .enumerate()
    {
        let c = core[(t * (core.len() as f64 - 1.0)).round_ties_even() as usize];
        for j in 0..n {
            let a = 2.0 * PI * (j as f64 + 0.5 * (lev % 2) as f64) / n as f64 + rng.uniform(-0.12, 0.12);
            let r = r0 * rng.uniform(0.85, 1.15);
            let q = c + v(rr * a.cos(), rr * a.sin(), rng.uniform(-0.7, 0.7));
            f.add(Displace(boulder(q, v(r, r, r * rng.uniform(0.85, 1.05)), &mut rng, 13), crag(), 0.25), 0.1);
        }
    }
    for (j, [a, t, ll, r]) in [
        [-1.9_f64, 0.33_f64, 4.6_f64, 0.95_f64],
        [-0.5, 0.52, 4.0, 0.85],
        [2.6, 0.5, 4.4, 0.9],
        [1.2, 0.35, 5.0, 1.0],
        [-2.5, 0.72, 3.2, 0.8],
    ]
    .into_iter()
    .enumerate()
    {
        let c = core[(t * (core.len() as f64 - 1.0)).round_ties_even() as usize]; // crystals in the joints of the column
        let d = v(a.cos(), a.sin(), 0.75).unit();
        for g in [-1.0, 0.0, 1.0] {
            let e = (d + v(-a.sin(), a.cos(), 0.3) * (0.35 * g)).unit();
            f.add(crystal(c + d * 3.4, e, ll + (if g == 0.0 { 1.6 } else { 0.0 }), r, 0.35, 20.0 * j as f64), 0.08);
        }
    }
    // belt: linked plates round the hips and a great gem
    let bc = pp(UP);
    for j in 0..16 {
        let a = 2.0 * PI * j as f64 / 16.0;
        let d = rp * v(a.sin(), -a.cos(), 0.0);
        let Some(q) = f.surface_point(bc, d, 8.2) else { continue };
        let mm = M3([d.cross(UP).unit(), d, UP]);
        let big = j == 0;
        f.add(Cuboid(q + d * 0.1, v(1.5, 0.75, if big { 2.1 } else { 1.25 }), 0.25, mm), 0.08);
        if big {
            f.add(Ring(q + d * 0.8, d.unit(), 1.75, 0.45), 0.08);
            f.add(octa(q + d * 1.0, 2.5, mm), 0.03);
        } else if j % 2 == 1 {
            f.add(Sphere(q + d * 0.85, 0.62), 0.04);
        } else {
            f.add(octa(q + d * 0.75, 1.0, mm), 0.03);
        }
    }
    // arm rings and bracers
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (jt.sh[sx], jt.elbow[sx], jt.wrist[sx]);
        let d = (el - sh).unit();
        for t in [0.62, 0.74] {
            f.add(Ring(sh + (el - sh) * t, d.unit(), 2.35, 0.55), 0.08);
        }
        let d = (wr - el).unit();
        let (a, b) = (el + (wr - el) * 0.62, el + (wr - el) * 1.0);
        f.add(Cyl::new((a + b) / 2.0, d, 1.95, (b - a).len() / 2.0, 0.25), 0.05);
        for q in [a, b] {
            f.add(Ring(q, d.unit(), 1.95, 0.48), 0.05);
        }
        let out = ((a + b) / 2.0 - (sh + wr) / 2.0).unit();
        let out = (out - d * out.dot(d)).unit();
        f.add(octa((a + b) / 2.0 + out * 1.9, 1.15, basis_part(d, out)), 0.03);
    }
    // jeweled collar on the chest: two rows, parted by the beard
    for (row, (n, drop, r)) in [(15, 0.0, 0.72), (13, 0.62, 0.85)].into_iter().enumerate() {
        for j in 0..n {
            let u = -1.0 + 2.0 * j as f64 / (n as f64 - 1.0);
            if u.abs() < 0.42 {
                // under the beard
                continue;
            }
            let q0 = pcc(v(u * (2.1 + 0.5 * row as f64), 0.0, 2.35 - (1.0 + drop) * (1.0 - u * u)));
            let d = rc * v(0.25 * u, -1.0, 0.15);
            let Some(q) = f.surface_point(q0, d, 6.5) else { continue };
            if (q - q0).len() > 6.0 {
                continue;
            }
            if (j + row) % 2 == 1 {
                f.add(Sphere(q, r), 0.05);
            } else {
                f.add(octa(q + d.unit() * 0.2, r * 1.5, rc), 0.05);
            }
        }
    }
    // crystals growing from the shoulders
    for sx in [-1.0, 1.0] {
        let sh = jt.sh[sx];
        for [dx, dy, ll, r] in [[0.15, 0.25, 6.6, 1.2], [0.75, -0.15, 4.8, 0.95], [0.6, 0.85, 5.0, 1.0], [-0.35, 0.8, 4.4, 0.9]] {
            let d = v(sx * dx, dy, 1.0).unit();
            f.add(crystal(sh + d * 1.1, d, ll, r, 0.35, 30.0 * dx * 3.0), 0.12);
        }
    }
    // face
    for sx in [-1.0, 1.0] {
        f.add(ee(v(sx * 1.12, -1.55, -0.6), v(0.62, 0.6, 0.45), None), 0.25); // cheekbones
        f.sub(ee(v(sx * 0.72, -2.2, -0.02), v(0.5, 0.55, 0.34), None), 0.12);
        f.add(Sphere(ppp(v(sx * 0.7, -1.78, -0.05)), 0.36 * hs), 0.03);
        f.add(ee(v(sx * 0.7, -1.98, -0.36), v(0.5, 0.22, 0.13), None), 0.07); // bags under the eyes
        f.add(
            Tube::new(
                &spline(&[ppp(v(sx * 0.12, -2.3, 0.22)), ppp(v(sx * 0.85, -2.3, 0.62)), ppp(v(sx * 1.7, -1.65, 1.05))], 4),
                &linspace(0.62, 0.45, 9).collect::<Vec<_>>(),
                false,
            ),
            0.2,
        );
        f.add(Sphere(ppp(v(sx * 0.44, -2.38, -0.85)), 0.33 * hs), 0.1); // nostrils
        f.add(ee(v(sx * 2.05, 0.2, -0.3), v(0.34, 0.62, 0.9), Some(rot(-12.0, 0.0, -sx * 20.0))), 0.12); // ears
        f.add(Cone(ppp(v(sx * 2.0, 0.4, 0.3)), ppp(v(sx * 2.75, 0.9, 1.3)), 0.6, cfg.r_feature(0.35)), 0.15);
        f.add(Ring(ppp(v(sx * 2.2, 0.1, -1.75)), (rh * v(0.25, 1.0, 0.0)).unit(), 1.25, cfg.r_feature(0.42)), 0.05); // earrings
    }
    f.add(Cone(ppp(v(0.0, -2.05, 0.3)), ppp(v(0.0, -2.7, -0.7)), 0.36 * hs, 0.5 * hs), 0.15);
    f.sub(ee(v(0.0, -2.35, -1.68), v(0.95, 0.6, 0.3), None), 0.08); // snarl
    f.add(ee(v(0.0, -1.8, -1.68), v(0.88, 0.4, 0.42), None), 0.03); // teeth
    if !cfg.fdm {
        for i in -2..3 {
            f.sub(Cone(ppp(v(0.3 * i as f64, -2.25, -1.35)), ppp(v(0.3 * i as f64, -2.25, -2.0)), 0.1, 0.1), 0.03);
        }
    }
    for sx in [-1.0, 1.0] {
        // moustache and tusks
        f.add(
            Tube::new(
                &spline(
                    &[
                        ppp(v(sx * 0.1, -2.5, -1.25)),
                        ppp(v(sx * 0.95, -2.4, -1.4)),
                        ppp(v(sx * 1.6, -1.95, -2.1)),
                        ppp(v(sx * 1.8, -1.8, -3.1)),
                    ],
                    5,
                ),
                &linspace(0.62, cfg.r_feature(0.36), 16).collect::<Vec<_>>(),
                false,
            ),
            0.1,
        );
        f.add(
            Tube::new(
                &[ppp(v(sx * 0.62, -2.15, -2.05)), ppp(v(sx * 0.7, -2.55, -1.6)), ppp(v(sx * 0.72, -2.6, -1.05))],
                &[0.5, 0.45, cfg.r_feature(0.3)],
                false,
            ),
            0.06,
        );
    }
    f.add(octa(ppp(v(0.0, -2.05, 1.15)), 1.35, rh), 0.04);
    f.add(Ring(ppp(v(0.0, -1.95, 1.15)), (rh * v(0.0, -1.0, 0.45)).unit(), 1.05, 0.36), 0.06);
    // beard: a square mass and three ringed braids lying down over the chest
    f.add(ee(v(0.0, -1.85, -2.5), v(1.35, 0.75, 0.75), None), 0.3);
    let skin = f.clone(); // so that one braid is not laid on top of another
    let lay = |q: V3| {
        let hit = skin.surface_point(v(q[0], jt.chest[1], q[2]), v(0.0, -1.0, 0.0), 8.5);

        hit.map_or(q, |hit| v(q[0], q[1].min(hit[1] - 0.45), q[2]))
    };
    for x in [-0.95, 0.0, 0.95] {
        let ln = if x == 0.0 { 3.1 } else { 2.4 };
        for i in 0..6 {
            let t = i as f64 / 5.0;
            let q = lay(ppp(v(x * (1.0 + 0.15 * t), -2.05 - 0.35 * t, -2.55 - ln * t)));
            for g in [-1.0, 1.0] {
                f.add(Ellipsoid(q + rh * v(g * 0.33, 0.0, 0.0), v(0.72, 0.8, 0.8), rh * rot(0.0, g * 38.0, 0.0)), 0.06);
            }
        }
        let e = lay(ppp(v(x * 1.17, -2.42, -2.6 - ln - 0.22)));
        f.add(Cyl::new(e, rh * UP, 1.0, 0.6, 0.2), 0.05);
        f.add(Cone(e, e - rh * UP * 1.9, 0.8, cfg.r_feature(0.36)), 0.05);
    }
    // crest of crystals from brow to nape
    for [x, y, z, dx, dy, ll, r] in [
        [0.0, -0.6, 1.75, 0.0, -0.12, 6.6, 1.15],
        [0.0, 0.7, 1.75, 0.0, 0.35, 7.4, 1.25],
        [0.0, 1.6, 1.0, 0.0, 1.0, 5.6, 1.05],
        [0.85, -0.2, 1.5, 0.55, -0.05, 4.4, 0.9],
        [-0.85, -0.2, 1.5, -0.55, -0.05, 4.4, 0.9],
        [0.95, 1.0, 1.2, 0.7, 0.6, 4.6, 0.9],
        [-0.95, 1.0, 1.2, -0.7, 0.6, 4.6, 0.9],
    ] {
        let d = rh * v(dx, dy, if y < 1.5 { 1.0 } else { 0.7 }).unit();
        f.add(crystal(ppp(v(x, y, z)) - d * 1.0, d, ll, r, 0.36, 15.0), 0.12);
    }
    // slabs heaved up round the hole
    for j in 0..11 {
        let a = 2.0 * PI * j as f64 / 11.0 + rng.uniform(-0.12, 0.12);
        let rr = 12.4 + rng.uniform(-0.6, 0.8);
        let u = v(a.cos(), a.sin(), 0.0);
        let q = foot + u * rr;
        let k = ((r_top - 2.5) / q[0].hypot(q[1])).min(1.0);
        let q = v(q[0] * k, q[1] * k, zz(1.3));
        let mm = basis_part((UP - u * rng.uniform(0.5, 0.85)).unit(), u);
        f.add(
            Displace(
                Cuboid(q, v(rng.uniform(2.2, 3.2), 2.7, 0.75), 0.2, mm * rot(0.0, 0.0, rng.uniform(-18.0, 18.0))),
                crag(),
                0.25,
            ),
            0.1,
        );
    }
    // crystals bursting up behind
    for [x, y, dx, dy, ll, r] in [
        [11.5, 14.0, 0.25, 0.2, 17.0, 2.1],
        [14.6, 11.4, 0.5, 0.05, 12.5, 1.8],
        [8.4, 17.0, 0.0, 0.32, 12.0, 1.7],
        [15.6, 15.2, 0.55, 0.45, 8.5, 1.5],
        [12.6, 9.0, 0.35, -0.35, 7.5, 1.4],
        [-13.5, 14.2, -0.35, 0.3, 11.0, 1.7],
        [-16.6, 11.2, -0.6, 0.1, 7.5, 1.35],
        [-10.6, 17.0, -0.05, 0.4, 7.8, 1.4],
    ] {
        let d = v(dx, dy, 1.0).unit();
        f.add(crystal(v(x, y, zz(-0.4)), d, ll, r, 0.28, x * 13.0), 0.1);
    }
    // tipped ore cart spilling gems
    let mk = rot(0.0, 0.0, 28.0) * rot(0.0, 38.0, 0.0);
    let k0 = v(14.4, -10.2, zz(4.3));
    let kk = |q: V3| k0 + mk * q;
    let w = cfg.pick(0.5, 0.62);
    f.add(Cuboid(kk(v(0.0, 0.0, 0.0)), v(3.9, 2.9, 2.3), 0.2, mk), 0.0);
    f.sub(Cuboid(kk(v(0.0, 0.0, 1.6)), v(3.9 - 2.0 * w, 2.9 - 2.0 * w, 2.6), 0.1, mk), 0.0);
    for z in [-1.9, 2.1] {
        for g in [-1.0, 1.0] {
            f.add(Cuboid(kk(v(0.0, g * 2.9, z)), v(4.1, 0.4, 0.4), 0.12, mk), 0.04);
            f.add(Cuboid(kk(v(g * 3.9, 0.0, z)), v(0.4, 3.1, 0.4), 0.12, mk), 0.04);
        }
    }
    for x in [-2.2, 2.2] {
        for g in [-1.0, 1.0] {
            f.add(Cuboid(kk(v(x, g * 2.95, 0.0)), v(0.45, 0.35, 2.2), 0.12, mk), 0.04);
            let c = kk(v(x, g * 3.0, -2.7));
            f.add(Cyl::new(c, mk.0[1], 1.55, 0.55, 0.15), 0.05);
            f.add(Ring(c - mk.0[1] * g * 0.35, mk.0[1].unit(), 1.55, 0.36), 0.05);
            f.add(Sphere(c + mk.0[1] * g * 0.55, 0.55), 0.05);
        }
    }
    f.add(Displace(boulder(v(12.4, -11.2, zz(0.8)), v(3.4, 3.0, 2.2), &mut rng, 13), crag(), 0.25), 0.1); // the stone it hit
    f.add(Displace(Ellipsoid(kk(v(0.6, 0.0, 0.3)), v(3.0, 2.3, 1.7), mk), crag(), 0.25), 0.05);
    for j in 0..16 {
        // gems heaped in the cart
        let q = kk(v(rng.uniform(-1.6, 3.0), rng.uniform(-1.7, 1.7), 1.75 + rng.uniform(-0.2, 0.3)));
        gem(&mut f, q, rng.uniform(1.0, 1.5), seed + j, 0.03);
    }
    let lip = kk(v(4.2, 0.0, 1.6));
    f.add(Displace(Ellipsoid(v(lip[0] + 0.6, lip[1], zz(0.3)), v(2.6, 3.0, 1.5), M3::ID), crag(), 0.25), 0.1);
    for j in 0..22 {
        // and spilled over its lip
        let (a, r) = (rng.uniform(0.0, 6.28), 3.4 * rng.uniform(0.0, 1.0).sqrt());
        let (x, y) = (lip[0] + 0.4 + r * a.cos(), lip[1] + 1.15 * r * a.sin());
        if x.hypot(y) < r_top - 1.4 {
            gem(&mut f, v(x, y, zz(0.65 + 1.1 * (1.0 - r / 3.0).max(0.0))), rng.uniform(0.95, 1.4), seed + 50 + j, 0.03);
        }
    }
    // pickaxe on the ground
    let (a, b) = (v(-15.6, -12.0, zz(0.8)), v(-5.0, -17.2, zz(0.8)));
    let d = (b - a).unit();
    let sd = UP.cross(d);
    f.add(Cone(a, b, 0.8, 0.7), 0.05);
    let hd = a + d * 1.3;
    f.add(Cuboid(hd, v(1.0, 0.95, 0.85), 0.2, M3([d, sd, UP])), 0.05);
    for g in [-1.0, 1.0] {
        f.add(
            Tube::new(
                &spline(&[hd, hd + sd * g * 2.6 + d * 0.3, hd + sd * g * 5.0 + d * 1.4], 5),
                &linspace(0.95, cfg.r_feature(0.42), 11).collect::<Vec<_>>(),
                false,
            ),
            0.05,
        );
    }
    for (x, y, r) in [
        (-18.6, 0.5, 1.6),
        (-19.6, -5.2, 1.1),
        (3.4, -18.6, 1.3),
        (0.6, -20.2, 0.9),
        (20.0, 2.4, 1.5),
        (18.6, 6.0, 1.0),
        (-2.0, 20.0, 1.3),
    ] {
        f.add(Displace(boulder(v(x, y, zz(0.35 * r)), v(r * 1.15, r, r * 0.85), &mut rng, 12), crag(), 0.25), 0.1);
    }
    if cfg.fdm {
        f.map(|_, d| d - 0.12);
    }
    // trim to the base
    f.floor(hh - 0.6);
    f.map(|p, d| if p[2] < hh + 0.4 { d.max(p[0].hypot(p[1]) - (r_top - 0.2)) } else { d });
    f.within(r_b - 0.05);
    f.fill_voids();
    let head_top = ppp(v(0.0, 0.2, 2.25))[2] - hh;
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(largest(base.union(&f.to_solid()?)), &[("head_top", head_top)])
}
