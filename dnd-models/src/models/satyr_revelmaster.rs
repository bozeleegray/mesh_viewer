//! Satyr Revelmaster, Medium, 25 mm base: the master of the revels, a stout old satyr roaring a toast with one hoof up
//! on a cask of wine that is emptying itself over the forest floor.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, UP, V3, basis, linspace, rot, v};
use crate::kits::common::{arange, grain};
use crate::kits::fur::{FurRegion, LockFur, fur_pass};
use crate::kits::limbs::FlatCone;
use crate::kits::monster::kobold::catmull;
use crate::kits::place::two_bone;
use crate::kits::satyr::{hoof_ops, leaf};
use crate::kits::{biped, human, monster};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Ring, Sphere, add, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

fn rf(cfg: &Cfg, r: f64) -> f64 {
    cfg.r_feature(r)
}

/// Ram's horn: from the forehead up, back and down round the ear, its tip coming forward beside the cheek.
fn ram_horn(cfg: &Cfg, f: &mut Field, pp: impl Fn(V3) -> V3, sx: f64) -> f64 {
    // 90: up, 180: back, 270: down, 360: forward
    let th = linspace(62.0, 385.0, 30).map(f64::to_radians).collect::<Vec<_>>();
    let (mut pts, mut rs) = (Vec::new(), Vec::new());
    for (i, a) in th.iter().copied().enumerate() {
        let t = i as f64 / (th.len() as f64 - 1.0);
        let r = 1.95 - 0.5 * t;
        pts.push(pp(v(sx * (1.15 + 2.0 * t.powf(0.8)), 0.55 - r * a.cos(), 0.55 + r * a.sin())));
        rs.push((0.88 * (1.0 - t).powf(0.55)).max(cfg.pick(0.34, 0.52)));
    }
    biped::tube(f, &pts, &rs, 0.06, false);
    for i in (2..pts.len() - 3).step_by(cfg.choose(2, 4)) {
        let tg = (pts[i + 1] - pts[i - 1]).unit();
        let w = cfg.pick(0.05, 0.12);
        f.add(Cone(pts[i] - tg * w, pts[i] + tg * w, rs[i] + 0.09, rs[i] + 0.09), 0.05);
    }
    pts.iter()
        .copied()
        .zip(rs.iter().copied())
        .map(|(p, r)| p[2] + r)
        .collect::<Vec<_>>()
        .iter()
        .copied()
        .fold(f64::MIN, f64::max)
}

/// Hanging bunch of grapes: a tapering cone of berries round a solid core.
fn grapes(f: &mut Field, top: V3, down: V3, n: usize, r: f64, rng: &mut Rng, spread: f64) {
    let (top, down) = (top, down.unit());
    let mm = basis(down, v(0.0, -1.0, 0.01));
    let ln = r * (1.5 + 0.42 * (n as f64).powf(0.75));
    f.add(Cone(top, top + down * ln, r * 1.2 * spread, r * 0.7), 0.05);
    for i in 0..n {
        let t = (i as f64 + 0.5) / n as f64;
        let a = i as f64 * 2.4 + rng.uniform(-0.2, 0.2);
        let q = top + down * ln * t + (mm.0[0] * a.cos() + mm.0[1] * a.sin()) * r * (1.5 * (1.0 - t) + 0.4) * spread;
        f.add(Sphere(q, r), 0.03);
    }
    f.add(Sphere(top + down * (ln + r * 0.5), r), 0.03);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 57;
    let mut rng = Rng::new(seed);
    let fine = !cfg.fdm;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let zz = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 37.5), cfg.vox(cfg.pick(0.103, 0.107)));
    let n1 = Arc::new(Noise3::new(0.9, seed + 1));
    let skin = grain([(0.02, &n1)]);
    let amp = 0.03;
    let lean = rot(-7.0, 3.0, 8.0);
    let pc = zz(-0.5, 1.2, 13.6);
    let tor = |q: V3| pc + lean * q;
    let ll = |vv: V3| lean * vv;
    let ee =
        |q: V3, r: V3, rrr: Option<M3>| Displace(Ellipsoid(tor(q), r, rrr.map_or(lean, |rrr| lean * rrr)), skin.clone(), amp);
    // trunk
    // belly ribcage upper back
    let mut ops = vec![
        add(Ellipsoid(tor(v(0.0, 0.15, 0.0)), v(2.85, 2.25, 2.0), lean), 0.0),
        add(ee(v(0.0, -0.85, 2.75), v(2.75, 2.45, 2.45), None), 0.8),
        add(ee(v(0.0, 0.05, 5.7), v(3.0, 2.0, 2.3), None), 1.0),
        add(ee(v(0.0, 0.5, 6.7), v(2.8, 1.35, 1.8), None), 0.9),
    ];
    let sh = Pair([tor(v(-3.3, 0.2, 7.0)), tor(v(3.25, 0.1, 7.6))]);
    for sx in [-1.0, 1.0] {
        // soft chest collarbones flanks over the belt
        ops.push(add(Displace(Sphere(sh[sx], 1.3), skin.clone(), amp), 0.8));
        ops.push(add(ee(v(sx * 1.4, -1.45, 5.95), v(1.4, 0.7, 1.0), Some(rot(10.0, 0.0, sx * 12.0))), 0.4));
        ops.push(add(Cone(tor(v(sx * 0.45, -1.35, 7.7)), tor(v(sx * 2.8, -0.4, 7.7)), 0.32, 0.32), 0.35));
        ops.push(add(ee(v(sx * 2.15, 0.3, 2.1), v(0.8, 1.3, 0.8), None), 0.5));
    }
    let hc = tor(v(-0.1, -0.6, 11.2));
    let h_r = rot(-14.0, 0.0, 6.0);
    ops.push(add(Displace(Cone(tor(v(0.0, 0.3, 7.4)), hc + h_r * v(0.0, 0.35, -1.6), 1.5, 1.2), skin.clone(), amp), 0.6));
    let (hb, mut hdet) = monster::human::head_at(cfg, hc, h_r, 1.05, false, false, 1.1, false);
    let pp = |q: V3| hc + h_r * q * 1.05;
    hdet.truncate(hdet.len() - 2); // the lips give way to an open mouth
    ops.extend(hb);
    ops.push(add(Ellipsoid(pp(v(0.0, -1.35, -2.3)), v(1.2, 1.0, 0.75), h_r), 0.4)); // dropped jaw
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(pp(v(sx * 1.12, -1.75, -0.65)), v(0.62, 0.55, 0.5), h_r), 0.25)); // laughing cheeks
    }
    // goat legs
    let (cask_c, cask_r, cask_top) = ([4.4, -4.0], 2.35, 4.75);
    // hip, hock, fetlock, top and bottom of the hoof, direction of the toes
    let spec = Pair([
        (
            [tor(v(-1.75, 0.3, -0.3)), zz(-3.0, 2.9, 4.6), zz(-3.2, 1.2, 1.85), zz(-3.3, 0.35, 1.05), zz(-3.35, -0.05, 0.0)],
            v(-0.2, -1.0, 0.0),
        ),
        (
            [
                tor(v(1.75, 0.3, -0.3)),
                zz(3.9, 0.3, 9.0),
                zz(4.2, -2.1, 6.75),
                zz(4.35, -3.2, 5.9),
                zz(4.4, -3.75, cask_top - 0.2),
            ],
            v(0.12, -1.0, 0.0),
        ),
    ]);
    let (mut legs, mut hoof_cut) = (Pair([[V3::default(); 5]; 2]), Vec::new());
    for sx in [-1.0, 1.0] {
        let ([hip, hock, fetlock, top, sole], fwd) = spec[sx];
        let (knee, _) = two_bone(hip, hock, 5.3, 4.9, v(sx * 0.3, -1.0, 0.25));
        let jt = [hip, knee, hock, fetlock, top];
        legs[sx] = jt;
        ops.extend(biped::limb_ops(&jt, &[1.95, 1.05, 0.74, 0.56, 0.56], 0.4, 1.1));
        ops.push(add(
            Ellipsoid(
                jt[0] + (jt[1] - jt[0]) * 0.42 + v(0.0, 0.35, 0.0),
                v(2.05, 2.1, 2.9),
                basis(jt[1] - jt[0], v(0.0, -1.0, 0.0)),
            ),
            0.7,
        ));
        ops.push(add(
            Ellipsoid(
                jt[1] + (jt[2] - jt[1]) * 0.3 + v(0.0, 0.35, 0.05),
                v(1.1, 1.2, 1.9),
                basis(jt[2] - jt[1], v(0.0, 1.0, 0.0)),
            ),
            0.45,
        ));
        ops.push(add(Sphere(jt[2] + v(0.0, 0.25, 0.1), 0.68), 0.25));
        ops.push(add(Sphere(jt[3] + v(0.0, 0.12, 0.0), 0.62), 0.2));
        let (a, c) = hoof_ops(cfg, top, sole, fwd);
        ops.extend(a);
        hoof_cut.push(c);
    }
    let (tb, tt) = (tor(v(0.0, 1.6, 0.0)), tor(v(0.2, 2.7, -2.4)));
    ops.push(add(Cone(tb, tt, 0.8, 0.5), 0.4));
    // arms
    let (st0, st1) = (zz(-7.4, -4.0, -0.3), zz(-6.7, -2.9, 30.0)); // thyrsus
    let st_ax = (st1 - st0).unit();
    let r_st = cfg.pick(0.5, 0.62);
    let gr = st0 + (st1 - st0) * 0.62;
    let gb_ax = v(0.28, -0.12, 1.0).unit(); // goblet axis
    let gb = zz(6.3, -1.6, 26.6); // hand on its stem
    let out_r = v(-0.35, 0.75, -0.1).unit();
    let out_l = v(0.1, 0.9, -0.35).unit();
    let hands = Pair([gr + out_r * 1.35, gb + out_l * 1.1 - gb_ax * 0.4]);
    let mut arms = Pair([[V3::default(); 2]; 2]);
    for (sx, pole) in [(-1.0, v(-0.7, 0.8, -0.9)), (1.0, v(1.0, 0.5, -0.5))] {
        let (el, w) = two_bone(sh[sx], hands[sx], 4.6, 4.3, pole);
        arms[sx] = [el, w];
        ops.extend(biped::limb_ops(&[sh[sx], el, w], &[1.12, 0.82, 0.6], 0.35, 1.04));
        ops.push(add(
            Displace(
                Ellipsoid(sh[sx] + (el - sh[sx]) * 0.45, v(1.12, 1.05, 1.8), basis(el - sh[sx], v(0.0, -1.0, 0.1))),
                skin.clone(),
                amp,
            ),
            0.4,
        ));
        ops.push(add(Ellipsoid(el + (w - el) * 0.32, v(0.92, 0.86, 1.5), basis(w - el, v(0.0, 1.0, 0.1))), 0.35));
    }
    f.apply_ops(&ops);
    // leopard pelt down the back
    let hem = Noise3::new(1.3, seed + 5);
    let pelt_y = |x: f64, z: f64| {
        let u = ((8.2 - z) / 13.0).clamp(0.0, 1.0); // 0 at the shoulders, 1 at the hem
        1.5 + 2.1 * (u * 2.2).min(1.57).sin() + 0.8 * u - 0.075 * x * x * (1.0 - 0.65 * u) + 0.42 * u * (x * 1.75 + 0.6).cos()
    };
    let pelt_w = |z: f64| {
        let u = ((8.2 - z) / 13.0).clamp(0.0, 1.0);
        3.3 + 0.9 * u + 0.5 * (z * 1.1).sin() * u
    };
    let pelt = |p: V3| {
        let (dx, dy, dz) = (p[0] - pc[0], p[1] - pc[1], p[2] - pc[2]);
        let x = lean.0[0][0] * dx + lean.0[0][1] * dy + lean.0[0][2] * dz;
        let y = lean.0[1][0] * dx + lean.0[1][1] * dy + lean.0[1][2] * dz;
        let z = lean.0[2][0] * dx + lean.0[2][1] * dy + lean.0[2][2] * dz;
        let (ys, w) = (pelt_y(x, z), pelt_w(z));
        let t = cfg.pick(0.6, 0.98);
        let low = (-5.0) + (x * 1.7).cos() * 1.0 + (0.7 * hem.at(v(x, x * 0.0, x * 0.0 + 3.0)));
        0.75 * smax((y - ys).abs() - t, (x.abs() - w).max(z - 8.1).max(low - z), 0.45)
    };
    f.add(Func(pelt, tor(v(0.0, 2.0, 1.5)) - v(6.5, 6.0, 8.5), tor(v(0.0, 2.0, 1.5)) + v(6.5, 6.0, 8.5)), 0.3);
    if !fine {
        // rounded side edges
        for sx in [-1.0, 1.0] {
            biped::tube(
                &mut f,
                &arange(-4.4, 7.6, 0.8)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .map(|z| tor(v(sx * (pelt_w(z) - 0.35), pelt_y(sx * (pelt_w(z) - 0.35), z), z)))
                    .collect::<Vec<_>>(),
                &[0.78],
                0.2,
                false,
            );
        }
    }
    for sx in [-1.0, 1.0] {
        // rolled over the shoulders, forepaws knotted on the chest
        let roll = catmull(
            &[tor(v(sx * 2.4, 1.7, 7.3)), tor(v(sx * 2.35, 0.5, 8.3)), tor(v(sx * 1.9, -1.2, 7.7)), tor(v(sx * 0.3, -2.35, 6.4))],
            4,
        );
        biped::tube(&mut f, &roll, &linspace(0.95, 0.62, roll.len()).collect::<Vec<_>>(), 0.25, false);
    }
    // fur
    let mut regions = Vec::new();
    for sx in [-1.0, 1.0] {
        let [hp, kk, aa, ft, _] = legs[sx];
        regions.push(
            LockFur::new(
                cfg,
                vec![(hp + UP, hp + (kk - hp) * 0.95, 2.7)],
                v(0.0, 0.25, -1.0),
                0.65,
                1.3,
                0.22,
                (seed as f64 + 10.0 + sx) as u64,
            )
            .strands(cfg, (seed as f64 + 10.0 + sx) as u64, 0.9, 0.3),
        );
        regions.push(
            LockFur::new(
                cfg,
                vec![(kk, aa, 1.7)],
                (aa - kk).unit() + v(0.0, 0.0, -0.6),
                0.5,
                0.9,
                0.16,
                (seed as f64 + 20.0 + sx) as u64,
            )
            .strands(cfg, (seed as f64 + 20.0 + sx) as u64, 0.8, 0.28),
        );
        regions.push(
            LockFur::new(cfg, vec![(aa, ft, 1.1)], (ft - aa).unit(), 0.4, 0.6, 0.08, (seed as f64 + 30.0 + sx) as u64).strands(
                cfg,
                (seed as f64 + 30.0 + sx) as u64,
                0.7,
                0.24,
            ),
        );
    }
    regions.push(
        LockFur::new(
            cfg,
            vec![(tor(v(0.0, 0.2, 0.2)), tor(v(0.0, 0.3, -1.2)), 2.9)],
            v(0.0, 0.2, -1.0),
            0.6,
            1.2,
            0.2,
            seed + 40,
        )
        .strands(cfg, seed + 40, 0.9, 0.3),
    );
    regions.push(LockFur::new(cfg, vec![(tb, tt, 1.1)], (tt - tb).unit(), 0.4, 0.8, 0.15, seed + 41).strands(
        cfg,
        seed + 41,
        0.9,
        0.3,
    ));
    regions.push(
        LockFur::new(
            cfg,
            vec![(tor(v(-1.6, 3.6, 6.5)), tor(v(-2.0, 4.4, -4.0)), 2.6), (tor(v(1.6, 3.6, 6.5)), tor(v(2.0, 4.4, -4.0)), 2.6)],
            v(0.0, 0.1, -1.0),
            0.5,
            1.3,
            cfg.pick(0.1, 0.06),
            seed + 42,
        )
        .strands(cfg, seed + 42, 0.8, 0.26),
    );
    let none = FurRegion::new(&[], v(0.0, 0.0, 1.0), 1.0, 1.0, 0.0, seed);
    fur_pass(&mut f, &regions, &none, &[(tor(v(0.0, -1.2, 3.4)), tor(v(0.0, -0.4, 9.0)), 3.0)], 0.9);
    let wc = tor(v(0.0, 0.0, 1.0));
    let turn = rng.uniforms(-5.0, 5.0, 20);
    for a in arange(0.0, 360.0, 18.0).zip(turn).map(|(a, b)| (a + b).to_radians()) {
        // ragged fringe under the belly
        let d = ll(v(a.cos(), a.sin(), 0.0));
        if d[1] > 0.45 {
            continue; // under the pelt
        }
        if let Some(q) = f.surface_point(wc, d, 5.0) {
            f.add(Cone(q - d * 0.35, q + d * 0.25 - UP * rng.uniform(1.2, 1.9), rf(cfg, 0.55), cfg.tip(0.22)), 0.18);
        }
    }
    for sx in [-1.0, 1.0] {
        let jt = legs[sx];
        // feathering and dewclaws behind the fetlock
        let fw = spec[sx].1.unit();
        let sd = fw.cross(UP);
        for a in [-70.0_f64, -35.0, 0.0, 35.0, 70.0].into_iter().map(f64::to_radians).collect::<Vec<_>>() {
            let d = -fw * a.cos() + sd * a.sin();
            let q = jt[3] + d * 0.4;
            f.add(Cone(q + UP * 0.35, q + d * 0.45 - UP * 0.8, rf(cfg, 0.4), cfg.tip(0.24)), 0.12);
        }
    }
    for (dx, dy, dz) in [(0.0, 0.2, -1.3), (-0.5, 0.1, -0.9), (0.5, 0.1, -0.9)] {
        // tail tuft
        f.add(Cone(tt - (tt - tb).unit() * 0.3, tt + v(dx, dy, dz), 0.6, cfg.tip(0.28)), 0.12);
    }
    f.apply_each(&hoof_cut);
    if !fine {
        // keep only the front of the cleft, so the toes do not stand as thin plates
        for (joints, fwd) in spec.0 {
            f.add(Ellipsoid(joints[4] + fwd.unit() * 0.3 + UP * 0.6, v(0.6, 0.85, 0.6), M3::ID), 0.1);
        }
    }
    // rosettes on the pelt: broken rings of pits round a raised centre
    for zc in arange(-3.2, 7.0, if fine { 1.75 } else { 2.6 }).collect::<Vec<_>>() {
        for xc in arange(-3.0, 3.1, if fine { 1.75 } else { 2.6 }).collect::<Vec<_>>() {
            let x = xc + (if (zc * 4.0).round_ties_even() as i64 % 2 != 0 { 0.8 } else { 0.0 }) + rng.uniform(-0.2, 0.2);
            let Some(q) = f.surface_point(tor(v(x, 0.8, zc)), ll(v(0.0, 1.0, 0.0)), 6.0) else { continue };
            if x.abs() > 3.4 {
                continue;
            }
            let nn = human::grad(&f, q);
            let bb = basis(nn, v(0.0, 0.0, 1.0));
            let rr = cfg.pick(0.48, 0.7);
            let turn = rng.uniform(0.0, 360.0);
            for a in arange(0.0, 290.0, cfg.pick(36.0, 48.0)).map(|a| (a + turn).to_radians()) {
                f.sub(Sphere(q + (bb.0[0] * a.cos() + bb.0[1] * a.sin()) * rr + nn * 0.08, cfg.pick(0.17, 0.24)), 0.04);
            }
        }
    }
    // knot of the paws on the chest
    let kn = f.surface_point(tor(v(0.0, 0.0, 6.2)), ll(v(0.0, -1.0, 0.0)), 6.0).ok_or("no skin where kn belongs")?;
    f.add(Ellipsoid(kn, v(0.85, 0.65, 0.7), lean), 0.12);
    for sx in [-1.0, 1.0] {
        let e = f.surface_point(tor(v(sx * 0.8, 0.0, 4.5)), ll(v(0.0, -1.0, 0.0)), 6.0).ok_or("no skin where e belongs")?
            + ll(v(0.0, -0.12, 0.0));
        f.add(Cone(kn, e, 0.5, 0.55), 0.12);
        f.add(Ellipsoid(e, v(0.68, 0.52, 0.62), lean), 0.12);
        for j in [-1.0, 0.0, 1.0] {
            // toes
            f.add(Sphere(e + ll(v(j * 0.38, -0.12, -0.55)), rf(cfg, 0.29)), 0.06);
        }
    }
    // belly and face
    let nv = f.surface_point(tor(v(0.0, -0.5, 2.5)), ll(v(0.0, -1.0, -0.05)), 6.0).ok_or("no skin where nv belongs")?;
    f.sub(Ellipsoid(nv, v(0.3, 0.5, 0.36), lean), 0.15);
    f.apply_each(&hdet);
    for sx in [-1.0, 1.0] {
        // moustache and bushy brows
        biped::tube(
            &mut f,
            &[pp(v(sx * 0.12, -2.5, -1.12)), pp(v(sx * 0.85, -2.4, -1.12)), pp(v(sx * 1.7, -1.9, -0.95))],
            &(v(0.33, 0.36, 0.3) * cfg.pick(1.0, 1.15)).0,
            0.1,
            false,
        );
        biped::tube(
            &mut f,
            &[pp(v(sx * 0.3, -2.25, 0.72)), pp(v(sx * 0.8, -2.15, 0.85)), pp(v(sx * 1.4, -1.7, 0.35))],
            &(v(0.26, 0.3, 0.22) * cfg.pick(1.0, 1.25)).0,
            0.08,
            false,
        );
    }
    // beard: curling locks from the jaw line to the chest
    f.add(Ellipsoid(pp(v(0.0, -1.35, -3.55)), v(1.35, 0.8, 1.0), h_r), 0.3);
    for (i, a) in linspace(-1.0, 1.0, 9).enumerate() {
        let root = pp(v(a * 1.85, -1.75 + 1.35 * a * a, -3.15 + 2.0 * a * a));
        let ln = 3.0 - 1.35 * a.abs() + (if i % 2 == 1 { 0.35 } else { 0.0 });
        let s = if i % 2 == 1 { 1 } else { -1 };
        let pts = catmull(
            &[
                root,
                root + v(a * 0.45 + s as f64 * 0.2, -0.45, -ln * 0.4),
                root + v(a * 0.4 - s as f64 * 0.25, -0.35, -ln * 0.8),
                root + v(a * 0.3 + s as f64 * 0.25, -0.75, -ln),
            ],
            4,
        );
        biped::tube(&mut f, &pts, &linspace(0.58, cfg.pick(0.3, 0.52), pts.len()).collect::<Vec<_>>(), 0.1, false);
    }
    f.sub(Ellipsoid(pp(v(0.0, -2.3, -2.05)), v(0.98, 1.2, cfg.pick(0.78, 0.9)), h_r), 0.12); // roaring mouth
    f.add(Ellipsoid(pp(v(0.0, -1.7, cfg.pick(-2.6, -2.85))), v(0.55, 0.75, 0.3), h_r * rot(12.0, 0.0, 0.0)), 0.08); // tongue
    if fine {
        f.add(Cuboid(pp(v(0.0, -1.95, -1.42)), v(0.6, 0.35, 0.18), 0.08, h_r), 0.05); // upper teeth
    }
    // hair at the back and sides
    for _ in 0..cfg.choose(130, 70) {
        let (az, zzz) = (rng.uniform(-PI, PI), rng.uniform(-0.55, 1.0));
        let c = (1.0 - zzz * zzz).max(0.0).sqrt();
        let dl = v(az.sin() * c, -az.cos() * c, zzz);
        if dl[1] < 0.05 && dl[2] < 0.55 {
            continue;
        }
        if let Some(q) = f.surface_point(hc, h_r * dl, 2.9) {
            let rc = cfg.pick(rng.uniform(0.38, 0.52), 0.56);
            f.add(Sphere(q + h_r * dl * rc * 0.25, rc), 0.08);
        }
    }
    let crown = [-1.0, 1.0]
        .into_iter()
        .map(|sx| ram_horn(cfg, &mut f, pp, sx))
        .collect::<Vec<_>>()
        .iter()
        .copied()
        .fold(f64::MIN, f64::max);
    for sx in [-1.0, 1.0] {
        // ears through the coil of the horns
        let (b0, tip) = (pp(v(sx * 1.7, 0.1, 0.05)), pp(v(sx * 4.3, -0.15, 0.55)));
        f.add(FlatCone::new(b0, tip, 0.7, if fine { 0.2 } else { 0.5 }, cfg.pick(0.75, 1.05), h_r.0[2]).rounded(0.14), 0.2);
    }
    // vine wreath, leaves and grapes at the temples
    let mut ring = Vec::new();
    for a in arange(-165.0, 166.0, 22.0).collect::<Vec<_>>().into_iter().map(f64::to_radians).collect::<Vec<_>>() {
        if let Some(q) = f.surface_point(hc, h_r * v(a.sin() * 0.74, -a.cos() * 0.74, 0.68), 3.4) {
            ring.push(q);
        }
    }
    biped::tube(&mut f, &ring, &[rf(cfg, 0.3)], 0.08, false);
    for i in 1..ring.len() - 1 {
        let nn = (ring[i] - hc).unit();
        let tg = (ring[i + 1] - ring[i - 1]).unit() * (if i % 2 == 1 { 1.0 } else { -1.0 });
        leaf(
            cfg,
            &mut f,
            ring[i],
            ring[i] + (tg * 0.7 + nn * 0.35 + UP * 0.45).unit() * 1.55,
            nn,
            0.62,
            cfg.pick(0.95, 1.2),
            false,
        );
    }
    for sx in [-1.0, 1.0] {
        let q = f
            .surface_point(hc, h_r * v(sx * cfg.pick(0.42, 0.72), -0.72, cfg.pick(0.62, 0.8)).unit(), 5.0)
            .ok_or("no skin where q belongs")?;
        grapes(&mut f, q + UP * 0.1, h_r * v(sx * 0.35, -0.25, -1.0), cfg.choose(6, 4), cfg.pick(0.34, 0.5), &mut rng, 0.7);
    }
    // thyrsus
    biped::tube(
        &mut f,
        &[st0, st0 + (st1 - st0) * 0.3 + v(0.12, 0.0, 0.0), st0 + (st1 - st0) * 0.7 - v(0.08, 0.0, 0.0), st1],
        &[r_st],
        0.05,
        false,
    );
    let (u, vv) = (basis(st_ax, v(0.0, 1.0, 0.0)).0[0], basis(st_ax, v(0.0, 1.0, 0.0)).0[1]);
    let ls = (st1 - st0).len();
    for [lo, hi] in [[0.1, 0.53], [0.71, 0.97]] {
        // ivy climbing the staff on either side of the hand
        let n = ((hi - lo) * 70.0) as usize;
        let mut vine = Vec::new();
        for i in 0..n + 1 {
            let t = lo + (hi - lo) * i as f64 / n as f64;
            let a = t * ls * 0.95;
            let d = u * a.cos() + vv * a.sin();
            let p = st0 + (st1 - st0) * t + d * (r_st + 0.08);
            vine.push(p);
            if i % 4 == 2 {
                let tg = st_ax.cross(d);
                leaf(
                    cfg,
                    &mut f,
                    p,
                    p + (tg * (if i % 8 == 2 { 0.8 } else { -0.8 }) + st_ax * 0.55 + d * 0.15).unit() * 1.5,
                    d,
                    0.66,
                    cfg.pick(0.95, 1.2),
                    false,
                );
            }
        }
        biped::tube(&mut f, &vine, &[rf(cfg, 0.24)], 0.05, false);
    }
    let pc0 = st1 + st_ax * 0.1; // pine cone: scales in a golden-angle spiral
    f.add(Ellipsoid(pc0 + st_ax * 1.7, v(1.15, 1.15, 1.95), basis(st_ax, v(0.0, 1.0, 0.0))), 0.15);
    f.add(Cone(pc0 - st_ax * 0.25, pc0 + st_ax * 0.1, 0.8, 0.8), 0.1);
    let ns = cfg.choose(44, 24);
    for i in 0..ns {
        let t = 0.06 + 0.9 * i as f64 / ns as f64;
        let a = i as f64 * 2.39996;
        let zc = -1.95 + 3.9 * t;
        let rr = 1.15 * (1.0 - (zc / 1.95).powi(2)).max(0.0).sqrt();
        let d = u * a.cos() + vv * a.sin();
        let q = pc0 + st_ax * (1.7 + zc) + d * rr;
        f.add(Cone(q - d * 0.3 - st_ax * 0.15, q + d * 0.05 + st_ax * 0.2, cfg.pick(0.42, 0.56), cfg.pick(0.32, 0.5)), 0.04);
    }
    f.apply_ops(&biped::grip_ops(cfg, gr, st_ax, out_r, r_st, 1.05, 4, None));
    f.add(Cone(arms[-1.0][1], gr + out_r * (r_st + 0.7), 0.62, 0.7), 0.25);
    // goblet, held by the stem, slopping over
    let gg = basis(gb_ax, v(0.0, 1.0, 0.0));
    let gp = |x: f64, y: f64, z: f64| gb + gg * v(x, y, z);
    f.add(Cone(gp(0.0, 0.0, -1.7), gp(0.0, 0.0, 1.6), 0.48, 0.48), 0.05);
    f.add(Ellipsoid(gp(0.0, 0.0, -1.75), v(1.35, 1.35, cfg.pick(0.42, 0.55)), gg), 0.15); // foot
    f.add(Ellipsoid(gp(0.0, 0.0, 3.0), v(1.75, 1.75, 1.75), gg), 0.2);
    f.add(Cone(gp(0.0, 0.0, 3.1), gp(0.0, 0.0, 3.5), 1.75, 1.85), 0.1);
    f.sub(Cuboid(gp(0.0, 0.0, 6.4), v(3.0, 3.0, 2.2), 0.0, gg), 0.0); // level rim
    f.add(Ring(gp(0.0, 0.0, 4.1), gb_ax.unit(), 1.62, rf(cfg, 0.34)), 0.05);
    f.add(Ring(gp(0.0, 0.0, 2.6), gb_ax.unit(), 1.66, rf(cfg, 0.3)), 0.05);
    f.sub(Ellipsoid(gp(0.0, 0.0, 4.5), v(1.3, 1.3, 0.75), gg), 0.08);
    for a in arange(0.0, 360.0, 45.0).collect::<Vec<_>>().into_iter().map(f64::to_radians).collect::<Vec<_>>() {
        // gadroons on the bowl
        f.add(Ellipsoid(gp(1.25 * a.cos(), 1.25 * a.sin(), 1.95), v(0.36, 0.36, 0.62), gg), 0.06);
    }
    f.add(Ellipsoid(gp(0.7, -0.4, 4.1), v(1.0, 0.95, 0.55), gg), 0.2); // wave of wine at the rim
    let a0 = gp(1.35, -0.75, 4.35);
    biped::tube(
        &mut f,
        &[gp(0.6, -0.3, 4.2), a0, a0 + v(0.6, -0.35, -0.7), a0 + v(0.7, -0.42, -2.0)],
        &[0.55, 0.58, 0.5, rf(cfg, 0.36)],
        0.15,
        false,
    );
    f.add(Sphere(a0 + v(0.7, -0.42, -2.15), 0.5), 0.15); // drop
    for [x, y, z, ex, ey, ez] in
        [[0.7, 0.3, 4.2, 1.5, 0.9, 5.2], [0.2, -0.8, 4.2, 0.5, -1.7, 5.4], [-0.4, 0.2, 4.1, -0.7, 0.2, 4.9]]
    {
        f.add(Cone(gp(x, y, z), gp(ex, ey, ez), 0.7, rf(cfg, 0.36)), 0.3); // tongues of wine thrown up
    }
    f.apply_ops(&biped::grip_ops(cfg, gb, gb_ax, out_l, 0.48, 1.0, 4, None));
    f.add(Cone(arms[1.0][1], gb + out_l * 1.05, 0.62, 0.7), 0.25);
    // rope belt, drinking horn
    let belt = biped::rays_points(
        &f,
        &arange(-205.0, 26.0, 9.0)
            .collect::<Vec<_>>()
            .into_iter()
            .map(f64::to_radians)
            .collect::<Vec<_>>()
            .into_iter()
            .map(|a| (tor(v(0.0, 0.0, 0.75)), ll(v(a.cos(), a.sin(), 0.0))))
            .collect::<Vec<_>>(),
        0.0,
        5.5,
    );
    let pts = belt.iter().copied().map(|(p, _)| p).collect::<Vec<_>>();
    biped::tube(&mut f, &pts, &[rf(cfg, 0.36)], 0.06, false);
    if fine {
        for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
            // lay of the rope
            f.add(Ellipsoid((a + b) / 2.0, v(0.32, 0.4, 0.48), basis(b - a + UP * 0.35, UP)), 0.03);
        }
    }
    let q = f.surface_point(tor(v(0.0, 0.0, 0.75)), ll(v(-1.0, -0.45, 0.0)), 5.5).ok_or("no skin where q belongs")?;
    let horn =
        catmull(&[q + v(-0.3, -0.2, -0.3), q + v(-0.75, -0.35, -1.8), q + v(-0.6, -0.85, -3.3), q + v(-0.2, -1.7, -4.2)], 5);
    let rs = linspace(0.95, cfg.pick(0.34, 0.52), horn.len()).collect::<Vec<_>>();
    biped::tube(&mut f, &horn, &rs, 0.08, false);
    let ax = (horn[0] - horn[1]).unit();
    f.add(Ring(horn[0] + ax * 0.45, ax.unit(), 0.72, rf(cfg, 0.32)), 0.06);
    f.sub(Sphere(horn[0] + ax * cfg.pick(1.0, 1.15), cfg.pick(0.62, 0.5)), 0.05);
    // clip and mesh
    f.map(|p, d| d.max((hh - 0.6 - p[2]).max((p[0].powi(2) + p[1].powi(2)).sqrt() - (r_top - 0.15))));
    f.fill_voids();
    let body = f.to_solid()?;
    // base: cask, wine, grapes, panpipes
    let mut g = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 6.5), cfg.vox(0.12));
    let cx = v(0.62, 0.78, 0.0).unit(); // cask axis; the head with the bung faces front right
    let side = UP.cross(cx);
    let cc = v(cask_c[0], cask_c[1], hh + cask_top - cask_r - 0.05);
    let hl = 3.1;
    let cask = |p: V3| {
        let (dx, dy, dz) = (p[0] - cc[0], p[1] - cc[1], p[2] - cc[2]);
        let a = dx * cx[0] + dy * cx[1];
        let b = dx * side[0] + dy * side[1];
        let r = (b * b + dz * dz).sqrt();
        let rrr = cask_r - 0.055 * a * a;
        let phi = dz.atan2(b) * 14.0 / (2.0 * PI);
        let groove = cfg.pick(0.1, 0.16) * (1.0 - (phi - phi.round_ties_even()).abs() / 0.09).clamp(0.0, 1.0);
        let mut hoop = 0.0_f64;
        for h0 in [-2.55, -1.35, 1.35, 2.55] {
            hoop = hoop.max(((0.33 - (a - h0).abs()) / 0.08).clamp(0.0, 1.0));
        }
        let d = r - (rrr - groove * (1.0 - hoop) + 0.17 * hoop);
        let d = d.max(a.abs() - hl);
        let recess = (r - (rrr - cfg.pick(0.5, 0.8))).max(hl - 0.35 - a.abs()); // sunken heads
        0.9 * d.max(-recess)
    };
    g.add(Func(cask, cc - V3::splat(4.4), cc + V3::splat(4.4)), 0.0);
    let on_ground = |p: V3, z: f64| v(p[0], p[1], hh + z);
    for s in [-1.0, 1.0] {
        // chocks
        g.add(Ellipsoid(on_ground(cc + cx * s * 1.2 + side * 1.7, 0.2), v(1.0, 0.8, 0.8), M3::ID), 0.15);
        g.add(Ellipsoid(on_ground(cc + cx * s * 1.2 - side * 1.7, 0.2), v(1.0, 0.8, 0.8), M3::ID), 0.15);
    }
    let fr = -cx;
    let bung = cc + fr * (hl - 0.3) + UP * 0.1;
    g.add(Cone(bung, bung + fr * 0.75, 0.75, 0.68), 0.08);
    let pud = bung + fr * 2.6 - side * 0.6;
    biped::tube(
        &mut g,
        &[bung + fr * 0.5, bung + fr * 1.2 - UP * 0.1, bung + fr * 1.75 - UP * 1.0, on_ground(bung + fr * 1.95, 0.2)],
        &[0.55, 0.58, 0.55, 0.75],
        0.12,
        false,
    );
    let (xp, yp) = (pud[0], pud[1]);
    let edge = Noise3::new(2.2, seed + 8);
    let wine = |p: V3| {
        let (dx, dy) = ((p[0] - xp) / 1.6, p[1] - yp);
        let r = (dx * dx + dy * dy).sqrt();
        let d0 = ((p[0] - bung[0] - fr[0] * 1.95).powi(2) + (p[1] - bung[1] - fr[1] * 1.95).powi(2)).sqrt();
        let rip = 0.09 * (d0 * 3.6).cos() * (-d0 / 3.5).exp();
        0.7 * smax(p[2] - (hh + 0.5 + rip), r - (2.7 + 0.7 * edge.at(v(p[0], p[1], p[0] * 0.0))), 0.8)
    };
    g.add(Func(wine, v(xp - 5.8, yp - 3.6, hh - 0.7), v(xp + 5.8, yp + 3.6, hh + 0.9)), 0.12);
    grapes(&mut g, v(-7.6, 3.4, hh + 0.55), v(0.75, 0.7, 0.0), 15, cfg.pick(0.48, 0.56), &mut rng, 1.0);
    leaf(cfg, &mut g, v(-7.7, 3.3, hh + 0.7), v(-9.2, 1.5, hh + 0.65), UP, 1.0, cfg.pick(0.7, 1.0), true);
    let pr = cfg.pick(0.42, 0.54);
    for (i, ln) in [4.2, 3.7, 3.2, 2.8, 2.4, 2.0].into_iter().enumerate() {
        // panpipes dropped behind
        let a = v(4.2 + 0.2 * i as f64, 5.0 + 2.0 * pr * i as f64 * 0.96, hh + 0.5);
        g.add(Cone(a, a + v(ln * 0.98, -ln * 0.2, 0.0), pr, pr), 0.04);
    }
    g.add(
        Cuboid(v(5.35, 5.0 + pr * 5.0, hh + 0.55), v(cfg.pick(0.2, 0.35), pr * 5.6, pr + 0.12), 0.1, rot(0.0, 0.0, -12.0)),
        0.04,
    );
    for (x, y, r) in [(-9.4, -2.2, 0.6), (-1.0, 9.8, 0.6), (9.9, 2.4, 0.55), (-4.6, 8.4, 0.7), (1.2, 7.2, 0.5)] {
        g.add(Ellipsoid(v(x, y, hh), v(r, r * 0.85, r * 0.7), rot(0.0, 0.0, x * 13.0)), 0.2);
    }
    g.map(|p, d| d.max((hh - 0.6 - p[2]).max((p[0].powi(2) + p[1].powi(2)).sqrt() - (r_top - 0.05))));
    g.fill_voids();
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&g.to_solid()?).union(&body), &[("crown", crown - hh)])
}
