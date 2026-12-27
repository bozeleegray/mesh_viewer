//! Lemure (new monster), Medium, 25 mm base: the lowest of devils, a shapeless mass of molten flesh
//! dragging itself across the cinder rock of the Nine Hells, a vaguely human head sunk into its
//! shoulders and two long, boneless arms reaching forward.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, UP, V3, frame, interp, linspace, rot, v};
use crate::kits::bones;
use crate::kits::common::arange;
use crate::kits::gnoll::raised_claw_hand;
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Sphere, Tube, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Closed ring (a chain link or a shackle): an ellipse of semi-axes a, b in the local XY plane of R.
fn ring_ops(c: V3, rr: M3, a: f64, b: f64, r: f64, n: usize) -> Vec<Op> {
    let pts = linspace(0.0, 2.0 * PI, n).map(|t| c + rr * v(a * t.cos(), b * t.sin(), 0.0)).collect::<Vec<_>>();
    vec![add(Tube::new(&pts, &vec![r; pts.len()], false), 0.0)]
}

/// Jagged radial crack from radius r0 to r1 at angle a0 (degrees), at height z.
fn crack_path(rng: &mut Rng, a0: f64, r0: f64, r1: f64, z: f64, n: usize, jitter: f64) -> Vec<V3> {
    let a = a0.to_radians();
    let (out, side) = (v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0));
    let mut pts = Vec::new();
    for i in 0..n {
        let t = i as f64 / (n as f64 - 1.0);
        let j = if i == 0 { 0.0 } else { rng.uniform(-jitter, jitter) };
        pts.push(out * (r0 + (r1 - r0) * t) + side * j + v(0.0, 0.0, z));
    }
    pts
}

/// Boneless arm: one seamless tube sagging through the control points J, three soft wrinkle rolls on
/// the inside of the elbow (J[2]) and a pouch of skin hanging under it.
fn limp_arm(ops: &mut Vec<Op>, jt: &[V3; 5]) {
    let radii = [1.35, 1.05, 0.92, 0.8, 0.7];
    let pts = spline(jt, 5);
    let t: Vec<f64> = linspace(0.0, 1.0, radii.len()).collect();
    let rs: Vec<f64> = linspace(0.0, 1.0, pts.len()).map(|x| interp(x, &t, &radii)).collect();
    ops.push(add(Tube::new(&pts, &rs, false), 0.0));
    let el = jt[2];
    let ax = (jt[3] - jt[1]).unit();
    let (u, vv, w) = frame(ax, UP);
    let rr = M3([u, vv, w]);
    let re = interp(0.5, &t, &radii);
    for o in [-0.55, 0.0, 0.55] {
        ops.push(add(Ellipsoid(el + ax * o - v(0.0, 0.0, 0.12), v(re + 0.09, re + 0.07, 0.26), rr), 0.3));
    }
    ops.push(add(Ellipsoid(el + v(0.0, 0.0, -0.55), v(0.6, 0.55, 0.8), M3::ID), 0.45)); // sagging pouch
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 13;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.09, 0.1));
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let mut ops = Vec::new();
    // melting mass: a flat pool with a rolled meniscus edge, a slumping body, hunched shoulders
    // pool, spread flat tongue under the dragging hand slumped lower mass body hunched shoulders
    ops.push(add(Ellipsoid(v(0.3, 1.2, zz(0.2)), v(8.6, 8.2, 1.15), M3::ID), 0.0));
    ops.push(add(Ellipsoid(v(-4.4, -5.0, zz(0.15)), v(3.4, 2.0, 0.85), rot(0.0, 0.0, 52.0)), 0.8));
    ops.push(add(Ellipsoid(v(0.0, 1.0, zz(4.4)), v(5.6, 5.0, 4.0), M3::ID), 2.2));
    ops.push(add(Ellipsoid(v(0.0, 0.0, zz(9.6)), v(4.2, 3.6, 3.6), rot(18.0, 0.0, 0.0)), 1.8));
    ops.push(add(Ellipsoid(v(0.0, 0.6, zz(12.6)), v(4.4, 3.0, 2.2), rot(25.0, 0.0, 0.0)), 1.4));
    let rim = linspace(0.0, 2.0 * PI, 41).map(|t| v(0.3 + 8.0 * t.cos(), 1.2 + 7.6 * t.sin(), zz(0.3))).collect::<Vec<_>>();
    ops.push(add(Tube::new(&rim, &vec![0.62; rim.len()], false), 0.55)); // meniscus: the pool edge rolls over and stands proud
    // head: pushed forward, half sunk into the shoulders
    let hc = v(0.4, -3.4, zz(14.6));
    let h_r = rot(-12.0, 8.0, -8.0);
    ops.push(add(Ellipsoid(hc, v(2.1, 2.3, 2.3), h_r), 0.9));
    ops.push(add(Ellipsoid(hc + h_r * v(0.0, -1.2, -1.7), v(1.6, 1.4, 1.35), h_r), 0.7)); // jowls
    ops.push(add(Ellipsoid(hc + h_r * v(-1.35, -1.1, -2.3), v(0.95, 0.95, 1.3), h_r), 0.5)); // cheek slid down below the jaw
    // arms: long, soft and boneless, sagging between shoulder and hand
    let arms = Pair([
        [v(-3.6, 0.2, zz(12.2)), v(-5.7, -1.4, zz(10.0)), v(-6.6, -3.3, zz(7.2)), v(-6.2, -5.0, zz(3.6)), v(-5.5, -5.9, zz(1.0))],
        [v(3.7, 0.1, zz(12.3)), v(5.9, -0.8, zz(10.4)), v(6.9, -2.3, zz(9.0)), v(7.0, -3.9, zz(10.6)), v(6.8, -5.2, zz(12.2))],
    ]);
    let mut det: Vec<Op> = Vec::new();
    for sx in [-1.0, 1.0] {
        let jt = &arms[sx];
        limp_arm(&mut ops, jt);
        // the right hand drags: palm down, fingers forward along the ground, half sunk in the pool
        let (fa, palm) = if sx < 0.0 {
            (v(0.15, -1.0, -0.25).unit(), v(0.0, 0.1, -1.0))
        } else {
            ((jt[4] - jt[3]).unit(), v(-0.2, -0.6, 0.4))
        };
        let (hand, claws) = raised_claw_hand(cfg, jt[4] + fa * 0.7, fa, palm, cfg.pick(1.15, 1.35), 1.2, 1.0);
        det.extend(hand);
        det.extend(claws);
    }
    let mut f = Field::from_ops(&ops, h, 2.0);
    // melting folds: overlapping rolls that sag between where they cling, and teardrop lobes
    let out_point = |f: &Field, a: f64, z: f64| {
        let d = v(a.cos(), a.sin(), 0.0);
        (f.surface_point(v(0.0, 0.8, zz(z)), d, 9.0), d)
    };
    for z in [2.8, 5.6] {
        let mut a = rng.uniform(0.0, 2.0 * PI);
        for _ in 0..2 {
            let span = rng.uniform(1.0, 2.1);
            let mut pts = Vec::new();
            for i in 0..7 {
                let ai = a + span * i as f64 / 6.0;
                let sag = 0.75 * (PI * i as f64 / 6.0).sin(); // sags under its weight between the ends
                let (p, d) = out_point(&f, ai, z + 0.4 - sag);
                let Some(p) = p else { break };
                pts.push(p - d * 0.45);
            }
            if pts.len() >= 4 {
                let rr = rng.uniform(1.3, 1.6);
                let rs = (0..pts.len())
                    .map(|i| rr * (0.45 + 0.55 * (PI * i as f64 / (pts.len() as f64 - 1.0)).sin()))
                    .collect::<Vec<_>>();
                f.add(Tube::new(&pts, &rs, false), 0.55);
            }
            a += span + rng.uniform(0.4, 0.9);
        }
    }
    for k in 0..7 {
        // teardrop lobes hanging off the mass, drawn out downward, undercut at the bottom
        let a = 2.0 * PI * k as f64 / 7.0 + rng.uniform(-0.25, 0.25);
        let z = rng.uniform(3.2, 8.6);
        let (p, d) = out_point(&f, a, z);
        let Some(p) = p else { continue };
        let ll = rng.uniform(1.8, 2.8);
        let c = p + d * 0.2 - v(0.0, 0.0, 0.85 * ll); // hangs from p: its top end tucks into the mass
        f.add(Ellipsoid(c, v(1.25, 1.0, ll), rot(0.0, 0.0, a.to_degrees())), 0.45);
        f.add(Cone(c, c + d * 0.3 - v(0.0, 0.0, ll + 0.6), 0.9, cfg.r_haft(0.4)), 0.3);
    }
    // flesh: slow lumpy noise and blisters
    let (n1, n2) = (Noise3::new(2.2, seed), Noise3::new(0.8, seed + 1));
    f.ripple(1.2, |p| cfg.pick(0.24, 0.3) * n1.at(p) + cfg.pick(0.08, 0.12) * n2.at(p));
    f.apply_each(&det);
    // face: the left eye slid low with the brow skin sliding over it, a drooping nose, slack mouth
    for sx in [-1.0, 1.0] {
        let low = sx == -1.0;
        let e = hc + h_r * v(sx * (if low { 0.95 } else { 0.8 }), -2.0, if low { -0.45 } else { 0.35 });
        f.sub(Sphere(e, 0.5), 0.25); // sunken eye
        f.add(Sphere(e + h_r * v(0.0, 0.25, -0.1), cfg.pick(0.22, 0.32)), 0.1); // dull eye
        if low {
            // brow skin slid down over the upper half of the eye, a bag of skin under it
            f.add(Ellipsoid(e + h_r * v(0.0, -0.1, 0.38), v(0.95, 0.55, 0.5), h_r * rot(0.0, 12.0, 0.0)), 0.3);
            f.add(Ellipsoid(e + h_r * v(0.05, -0.05, -0.65), v(0.75, 0.42, 0.38), h_r), 0.25);
        } else {
            f.add(Ellipsoid(e + h_r * v(0.0, -0.05, 0.6), v(0.8, 0.45, 0.4), h_r), 0.3); // sagging brow
        }
    }
    f.add(Ellipsoid(hc + h_r * v(-0.1, -2.35, -0.6), v(0.5, 0.6, 0.85), h_r * rot(-20.0, 0.0, 10.0)), 0.25); // drooping nose
    let mc = hc + h_r * v(0.1, -2.1, -1.7);
    f.sub(Ellipsoid(mc, v(0.8, 0.62, 0.6), h_r), 0.2); // slack mouth
    // gums and a few ruined teeth in the slack mouth: a lower gum ridge with stumps, two teeth hanging from above
    f.add(Ellipsoid(mc + h_r * v(0.0, 0.3, -0.48), v(0.55, 0.3, 0.16), h_r), 0.1);
    f.add(Ellipsoid(mc + h_r * v(0.0, 0.35, 0.47), v(0.5, 0.28, 0.14), h_r), 0.1);
    let (rt, tt) = (cfg.r_feature(0.17), cfg.r_feature(0.09));
    for [x, ln] in [[-0.42, 0.32], [-0.14, 0.42], [0.2, 0.26], [0.46, 0.36]] {
        let b = mc + h_r * v(x * 0.9, 0.12, -0.38);
        f.add(Cone(b, b + h_r * v(0.03 * x, -0.04, ln * 0.8), rt, tt), 0.04);
    }
    for [x, ln] in [[-0.3, 0.34], [0.32, 0.28]] {
        let b = mc + h_r * v(x, 0.15, 0.4);
        f.add(Cone(b, b + h_r * v(0.0, -0.05, -ln * 0.8), rt, tt), 0.04);
    }
    // drips hanging from the chin, elbows and folds
    let elbow = |sx: f64| arms[sx][2] + v(0.0, 0.0, -1.7);
    let mut drips = vec![hc + h_r * v(0.0, -1.6, -2.7), elbow(-1.0), elbow(1.0)];
    for _ in 0..5 {
        let a = rng.uniform(0.0, 2.0 * PI);
        drips.push(v(4.6 * a.cos(), 1.0 + 4.2 * a.sin(), zz(rng.uniform(4.0, 8.0))));
    }
    for q in drips.iter().copied() {
        let Some(p) = f.surface_point(q + v(0.0, 0.0, 2.0), v(0.0, 0.0, -1.0), 4.0) else { continue };
        let ln = rng.uniform(0.9, 1.6);
        f.add(Cone(p + v(0.0, 0.0, 0.2), p - v(0.0, 0.0, ln), 0.5, cfg.r_haft(0.35)), 0.3);
        f.add(Sphere(p - v(0.0, 0.0, ln + 0.25), 0.55), 0.2);
    }
    // things sinking into the pool: a half-melted helmet, a femur, two ribs (blended in with a meniscus)
    let hcn = v(5.5, -4.4, zz(0.35));
    let hax = v(0.45, -0.35, 0.8).unit(); // helmet crown direction, tipped over
    let (u, vv, w) = frame(hax, UP);
    let hr = M3([u, vv, w]);
    let helm = Ellipsoid(hcn, v(1.85, 1.75, 1.6), hr);
    f.add(helm, 0.3);
    f.sub(Cuboid(hcn - hax * 1.0, v(2.5, 2.5, 1.0), 0.0, hr), 0.1); // the open rim side, sunk out of sight
    let band_pts = linspace(0.0, 2.0 * PI, 21).map(|t| hcn + hr * v(1.9 * t.cos(), 1.8 * t.sin(), 0.05)).collect::<Vec<_>>();
    f.add(Tube::new(&band_pts, &vec![cfg.r_feature(0.3); band_pts.len()], false), 0.08); // rim band
    // comb
    f.add(Cone(hcn + hr * v(0.0, -1.85, 0.0), hcn + hr * v(0.0, -1.2, 1.15), cfg.r_feature(0.32), cfg.r_feature(0.3)), 0.08);
    for t in [-0.9_f64, 0.6, 2.2] {
        // sagging metal running down off the rim
        let q = hcn + hr * v(1.95 * t.cos(), 1.85 * t.sin(), 0.0);
        f.add(Cone(q, q + v(0.0, 0.0, -0.9) + (q - hcn) * 0.12, 0.42, cfg.r_haft(0.3)), 0.15);
    }
    f.apply_each(&bones::bone(cfg, v(-1.4, -8.6, zz(0.55)), v(1.6, -6.2, zz(1.0)), 0.45, 0.75));
    for x0 in [2.4, 3.8] {
        // ribs arching out of the back of the pool, curving round to the ground
        f.apply_each(&bones::bezier_tube(
            v(x0, 8.0, zz(0.6)),
            v(x0 + 1.8, 9.0, zz(1.9)),
            v(x0 + 2.6, 10.0, zz(0.15)),
            cfg.r_haft(cfg.pick(0.34, 0.6)),
            cfg.r_haft(cfg.pick(0.27, 0.55)),
            8,
            0.05,
        ));
    }
    f.floor(hh - 0.6);
    // the dragging hand's claws stay on the base top
    f.map(|p, d| if p[2] < hh + 1.5 { d.max(p[0].hypot(p[1]) - (r_top - 0.25)) } else { d });
    let top = f.surface_point(hc, v(0.0, 0.0, 1.0), 40.0);
    let head_top = top.map(|top| top[2] - hh).ok_or("no surface at the head")?;
    let m_body = f.to_solid()?;
    // hellish rock: brimstone crystals, cinder lumps, a chain trailing into the pool, a horn shard
    let ttt = hh + 0.1;
    let mut gops = Vec::new();
    for (x, y, r) in [(-10.0, -1.0, 0.9), (9.6, 4.6, 0.8), (1.0, 10.6, 0.7)] {
        // cinder lumps
        gops.push(add(Ellipsoid(v(x, y, hh), v(r, r * 0.85, r * 0.6), rot(0.0, 0.0, x * 13.0)), 0.2));
    }
    for [cx, cy] in [[-9.4, 2.6], [10.2, -2.2], [-3.0, -10.6], [7.6, 8.2], [-10.4, -4.2]] {
        // brimstone crystal clusters
        for _ in 0..5 {
            let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 0.55));
            let q = v(cx + r * a.cos(), cy + r * a.sin(), hh + 0.05);
            let rr = rng.uniform(0.28, 0.45) * cfg.pick(1.0, 1.4); // FDM: at least one 1 mm line across
            gops.push(add(
                Cuboid(
                    q,
                    v(rr, rr * 0.8, rr * 1.2),
                    rr * 0.25,
                    rot(rng.uniform(-25.0, 25.0), rng.uniform(-25.0, 25.0), rng.uniform(0.0, 90.0)),
                ),
                0.05,
            ));
        }
    }
    // chain: a shackle on the rock and links running into the flesh pool, the last ones sinking
    let link_r = cfg.pick(0.22, 0.45);
    let path = [v(-8.0, 5.3, ttt + 0.25), v(-5.5, 2.7, ttt + 0.25)];
    let nl = 4;
    for i in 0..nl {
        let mut q = path[0] + (path[1] - path[0]) * i as f64 / (nl as f64 - 1.0);
        q[2] -= 0.3 * (i as f64 - 1.0).max(0.0); // the last links sink
        let rl = rot(if i % 2 == 1 { 90.0 } else { 0.0 }, 0.0, 40.0);
        gops.extend(ring_ops(q, rl, 0.65, 0.4, link_r, 13));
    }
    let sh = path[0] + v(-0.5, 1.25, -0.15);
    gops.extend(ring_ops(sh, rot(0.0, 0.0, 0.0), 0.85, 0.85, cfg.pick(0.35, 0.5), 17));
    gops.push(add(Cone(v(6.0, 9.4 - 1.2, ttt + 0.5), v(9.0, 7.6, ttt + 0.6), 0.75, cfg.r_haft(0.3)), 0.1)); // horn shard
    gops.extend(bones::bone(cfg, v(-8.8, -6.2, ttt + 0.05), v(-6.4, -8.6, ttt + 0.05), 0.45, 0.75));
    let mut gf = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    gf.floor(hh - 0.6);
    // fire cracks cut into the base itself: low crusted lips raised along each crack (their inner faces
    // set back from the cut with a smooth blend, so no knife-edge walls), then the fissure subtracted from
    // the base manifold; and brimstone pits
    // clear of the helmet and femur
    let cracks = vec![[15.0, 11.2], [100.0, 11.2], [172.0, 11.0], [250.0, 11.2], [356.0, 11.2]];
    let (mut lops, mut cops) = (Vec::new(), Vec::new());
    let gr = cfg.pick(0.4, 0.6);
    let rim_r = |a0: f64| {
        // outermost radius along angle a0 where the flesh (pool, tongue, sunk props) nears the rock
        let d = v(a0.to_radians().cos(), a0.to_radians().sin(), 0.0);
        let last = arange(3.0, 12.0, 0.05).filter(|&r| f.sample(d * r + v(0.0, 0.0, hh + 0.2)) < 0.6).last();
        last.unwrap_or(3.0)
    };
    for [a0, r1] in cracks.iter().copied() {
        // each fissure starts under the pool and runs out across the rock; the groove is cut through the flesh as well (the pool drains into it), so no thin skin of flesh is left bridging the groove, while the crusted lips are raised only on the rock, clear of the meniscus rim
        let re = rim_r(a0);
        let r0 = (re - 1.2).max(6.5);
        let pts = crack_path(&mut rng, a0, r0, r1, 0.0, 6, 0.45);
        let rock = pts.iter().copied().filter(|&p| p[0].hypot(p[1]) > re + 0.3).collect::<Vec<_>>();
        let topp = pts.iter().copied().map(|p| p + v(0.0, 0.0, hh - 0.05)).collect::<Vec<_>>();
        let n = pts.len();
        if rock.len() >= 2 && !cfg.fdm {
            // FDM: no crusted lips, the plain fissure prints cleaner
            lops.push(add(
                Tube::new(
                    &rock.iter().copied().map(|p| p + v(0.0, 0.0, hh - 1.2)).collect::<Vec<_>>(),
                    &[vec![1.4; rock.len() - 1], vec![1.0]].concat(),
                    false,
                ),
                0.0,
            ));
        }
        cops.push(add(Tube::new(&topp, &[vec![gr; n - 2], vec![gr * 0.8, gr * 0.6]].concat(), false), 0.0));
        // clear the rock texture standing over the groove (it left slivers bridging it); for FDM the cutter
        // flares upward into a V, so its edges meet the bumpy rock at an obtuse angle instead of a knife edge
        // the rock part only
        let ro =
            pts.iter().copied().filter(|&p| p[0].hypot(p[1]) > re - 0.1).map(|p| p + v(0.0, 0.0, hh - 0.05)).collect::<Vec<_>>();
        for &[dz, fl] in cfg.choose(&[[0.35, 1.0], [0.75, 1.0]][..], &[[0.35, 1.45], [0.75, 1.9], [1.15, 2.35]]) {
            if ro.len() >= 2 {
                cops.push(add(
                    Tube::new(
                        &ro.iter().copied().map(|p| p + v(0.0, 0.0, dz)).collect::<Vec<_>>(),
                        &[vec![gr * fl; ro.len() - 1], vec![gr * 0.6 * fl]].concat(),
                        false,
                    ),
                    0.0,
                ));
            }
        }
        lops.push(sub(Tube::new(&topp, &[vec![gr + 0.06; n - 2], vec![gr * 0.8 + 0.06, gr * 0.6 + 0.06]].concat(), false), 0.18));
        // a side branch off the middle of the crack
        let under = pts.iter().copied().filter(|&p| p[0].hypot(p[1]) < re + 0.8).collect::<Vec<_>>();
        if under.len() >= 1 {
            // slice the pool edge the full height of the flesh, so the groove is open to the sky
            let mut seg = under.clone();
            seg.extend(pts.get(under.len()));
            for dz in [0.5, 1.1, 1.7, 2.3] {
                cops.push(add(
                    Tube::new(
                        &seg.iter().copied().map(|p| p + v(0.0, 0.0, hh + dz)).collect::<Vec<_>>(),
                        &vec![gr; seg.len()],
                        false,
                    ),
                    0.0,
                ));
            }
        }
        let m = pts[3];
        if cfg.fdm || m[0].hypot(m[1]) < re + 0.6 {
            // FDM: no side branches (they printed as slivers)
            continue;
        }
        let a = (a0 + rng.choice(&[-1.0, 1.0]) * rng.uniform(35.0, 55.0)).to_radians();
        let b = m + v(a.cos(), a.sin(), 0.0) * 1.6;
        if b[0].hypot(b[1]) < r_top - 0.8 {
            for &[dz, fl] in
                cfg.choose(&[[-0.05, 1.0], [0.3, 1.0], [0.7, 1.0]][..], &[[-0.05, 1.0], [0.35, 1.45], [0.75, 1.9], [1.15, 2.35]])
            {
                cops.push(add(Cone(m + v(0.0, 0.0, hh + dz), b + v(0.0, 0.0, hh + dz), gr * 0.85 * fl, gr * 0.6 * fl), 0.0));
            }
            if !cfg.fdm {
                lops.push(add(Cone(m + v(0.0, 0.0, hh - 1.2), b + v(0.0, 0.0, hh - 1.2), 1.25, 1.0), 0.0));
            }
            lops.push(sub(Cone(m + v(0.0, 0.0, hh - 0.05), b + v(0.0, 0.0, hh - 0.05), gr * 0.85 + 0.06, gr * 0.6 + 0.06), 0.18));
        }
    }
    for _ in 0..14 {
        // brimstone pits
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(9.0, r_top - 0.9));
        cops.push(add(Sphere(v(r * a.cos(), r * a.sin(), hh + 0.05), rng.uniform(0.25, 0.4)), 0.0));
    }
    let mut base = textured_base(diam, Style::Rocky, seed, cfg)?;
    if lops.iter().any(|op| !op.cut) {
        let mut lf = Field::from_ops(&lops, cfg.vox(0.07), 0.4);
        lf.floor(hh - 1.5);
        lf.within(r_top - 0.3); // inside the base edge
        base = base.union(&lf.to_solid()?);
    }
    let cf = Field::from_ops(&cops, cfg.vox(0.07), 0.4);
    let fig = largest(base.union(&m_body).difference(&cf.to_solid()?)); // drop specks a crack cut can leave on a texture bump
    figure(fig.union(&gf.to_solid()?), &[("head_top", head_top)])
}
