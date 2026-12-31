//! Sacred Sinkhole (#133), 3x3, one piece.
//!
//! Detail pass (#2719): the god of the pool has come up. It is a giant axolotl with an offering bowl for a hat, its cheek on one
//! hand, and holds out the other one for more. The priest kneels on the landing and holds up one very small fish. Two young ones
//! look on, one of them from a lily pad.
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::deepworks::{on_side, side_len};
use crate::kits::jungle::{
    SIDES, Surface, bloom, bowl, brazier, course_joints, flags, garland, jaguar_mask, jar, leaf, plant, rect_at, root, sag,
    serpent_band, step_fret, sun_disk, tube, vine,
};
use crate::kits::folk::{Local, Mouth, face, two_bone};
use crate::kits::underdark::{PH, filled, inset, lathe, polar, rock, up};
use crate::kits::village::{G, arange, bx, cyl, diff, hull_points, solid, union};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Field, Func, Op, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Manifold, Result};

/// water surface
const ZWAT: f64 = PH + 1.4;
/// rim
const ZRIM: f64 = ZWAT + 18.2;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 133;
    let mut rng = Rng::new(seed as u64);
    let hx = 1.5 * G - 0.2;
    let (n1, n2, n3) = (Noise3::new(9.0, seed as u64), Noise3::new(3.2, (seed + 1) as u64), Noise3::new(1.3, (seed + 2) as u64));
    // bed boundaries
    let beds = vec![0.0, 2.6, 5.9, 8.2, 11.6, 14.0, 17.3, 99.0].iter().map(|q| q + PH).collect::<Vec<_>>();
    // how far each bed stands into the pool
    let ins = vec![0.6, -0.5, 0.7, -0.2, 0.9, 0.0, -0.7];
    let fn_ = move |V3([gx, gy, gz]): V3| {
        let rho = (gx * gx + gy * gy).sqrt();
        let w = 1.7 * n1.at(v(gx, gy, 0.0 * gz)) + 0.5 * n2.at(v(gx, gy, gz * 0.4)) + 0.2 * n3.at(v(gx, gy, gz));
        let z = gz + 0.35 * n1.at(v(gx, gy, 0.0));
        let k = beds.iter().filter(|&&b| b <= z).count().saturating_sub(1).min(6);
        let e = (gz - beds[k]).abs();
        let e = e.min((beds[k + 1] - gz).abs());
        // weathered bedding joints
        let joint = 0.5 * (1.0 - e / 0.45).clamp(0.0, 1.0);
        let rin = 25.6 + w - ins[k] + joint;
        let zz = ((beds[k] - PH) / (ZRIM - PH)).clamp(0.0, 1.0);
        let rout = 50.0 - 16.4 * zz.powf(0.55) + 1.2 * w - joint;
        let top = ZRIM + 0.35 * n2.at(v(gx, gy, 0.0 * gz)) * ((rho - 27.0) / 2.0).clamp(0.0, 1.0);
        // the beds also step in along the plate edges
        let side = hx - 1.4 - 3.4 * zz - 0.7 * (1.0 + n2.at(v(gx, gy, gz * 0.4))) - joint;
        let ring = (rin - rho).max((rho - rout).max(gx.abs().max(gy.abs()) - side)).max(gz - top) * 0.8;
        let ripple = 0.22
            * (((gx - 5.0).powi(2) + (gy + 4.0).powi(2)).sqrt() * 1.9).cos()
            * (1.0 - ((gx - 5.0).powi(2) + (gy + 4.0).powi(2)).sqrt() / 17.0).clamp(0.25, 1.0);
        let g = if rho < 32.0 { ZWAT + ripple } else { PH + 0.5 + 0.7 * n2.at(v(gx, gy, 0.0 * gz)) };
        let ed = (hx - gx.abs()).min(hx - gy.abs());
        ring.min((gz - g) * 0.8).max(-ed)
    };
    let base =
        &rock(cfg, &[add(Func(fn_, v(-hx, -hx, -1.0), v(hx, hx, ZRIM + 2.0)), 0.0)], 0.32) ^ &bx(-hx, hx, -hx, hx, 0.0, 200.0);
    // stair down the inner wall, from the rim at the left back to a landing at the front
    let (n, a0, a1) = (14, -142.0, -22.0);
    let da = (a1 - a0) / n as f64;
    let dz = (ZRIM - ZWAT - 1.0) / n as f64;
    let (ri, ro) = (19.6, 28.6);
    let mut steps = (0..n)
        .map(|k| wall(a0 + k as f64 * da - 0.2, a0 + (k + 1) as f64 * da, ri, ro, 1.0, ZRIM - (k + 1) as f64 * dz, 2))
        .collect::<Vec<_>>();
    steps.push(wall(a1 - 0.2, a1 + 26.0, ri - 1.6, ro, 1.0, ZWAT + 1.0, 4));
    let clear = [
        (0..n)
            .map(|k| {
                wall(a0 + k as f64 * da, a0 + (k + 1) as f64 * da + 0.01, ri - 1.0, 27.0, ZRIM - (k + 1) as f64 * dz, 60.0, 2)
            })
            .collect::<Vec<_>>(),
        vec![wall(a1, a1 + 26.0, ri - 2.0, 26.6, ZWAT + 1.0, 60.0, 4)],
    ]
    .concat();
    let base = union(&[&base - &union(&clear), union(&steps)]);
    let g = cfg.pick(0.35, 0.55);
    // treads split into two blocks; blocks in the open side of the stair
    let mut cut = Vec::new();
    for k in 0..n {
        let (zt, a) = (ZRIM - (k + 1) as f64 * dz, a0 + (k as f64 + 0.5) * da);
        let rm = if k % 2 != 0 { 23.4 } else { 22.4 };
        cut.push(wall(a - da / 2.0, a + da / 2.0, rm - g / 2.0, rm + g / 2.0, zt - 0.35, zt + 0.5, 1));
        for z in arange(ZWAT + 3.6, zt - 1.6, 3.6) {
            cut.push(wall(a - da / 2.0 - 0.1, a + da / 2.0 + 0.1, ri - 2.0, ri + 0.3, z - g / 2.0, z + g / 2.0, 1));
        }
        if k % 2 != 0 {
            cut.push(wall(a - 0.6, a + 0.6, ri - 2.0, ri + 0.3, ZWAT + 0.4, zt - 1.2, 1));
        }
    }
    let base = diff(&base, &cut);
    // rim paving: a flagged landing where the stair starts, two carved posts beside it
    let [lx, ly] = polar(0.0, 0.0, 29.6, a0 - 9.0);
    let base = union(&[
        base.clone(),
        diff(
            &cyl(lx, ly, ZRIM - 1.5, 4.4, 2.0, 40),
            &[flags(cfg, lx - 5.0, lx + 5.0, ly - 5.0, ly + 5.0, ZRIM + 0.5, &mut rng, 3.4, 0.4)],
        ),
    ]);
    let mut posts = Vec::new();
    for [a, r] in [[a0 - 1.0, 31.4], [a1 + 27.0, 24.4]] {
        let [px, py] = polar(0.0, 0.0, r, a);
        let z = if r > 30.0 { ZRIM - 0.4 } else { ZWAT };
        let b = union(&[
            bx(-1.9, 1.9, -1.9, 1.9, z - 0.6, z + 9.0),
            hull_points(
                &[[9.0, 1.9], [9.6, 2.5], [10.8, 2.5], [12.6, 0.9]]
                    .into_iter()
                    .flat_map(|[q, e]| [-e, e].into_iter().flat_map(move |x| [-e, e].into_iter().map(move |y| v(x, y, z + q))))
                    .collect::<Vec<_>>(),
            ),
        ]);
        let b = union(
            &[
                vec![b.clone()],
                SIDES
                    .iter()
                    .copied()
                    .flat_map(|s| {
                        [2.6, 6.2].into_iter().map(move |q| {
                            on_side(
                                &step_fret(
                                    cfg,
                                    0.0,
                                    z + q,
                                    1.15,
                                    -0.5,
                                    0.4,
                                    if matches!(s, "front" | "left") { 1.0 } else { -1.0 },
                                ),
                                s,
                                [-1.9, 1.9, -1.9, 1.9],
                            )
                        })
                    })
                    .collect::<Vec<_>>(),
            ]
            .concat(),
        );
        posts.push(b.rotate(0.0, 0.0, a).translate(px, py, 0.0));
    }
    // offering platform on a masonry pier at the back edge, standing in the water
    let r_ = [-9.0, 9.0, 16.4, 34.4];
    let zp = ZRIM + 4.0;
    let pier = diff(
        &bx(r_[0], r_[1], r_[2], r_[3], 0.5, zp - 1.4),
        &SIDES
            .iter()
            .copied()
            .map(|s| on_side(&course_joints(cfg, side_len(s, r_), ZWAT + 0.4, zp - 1.4, &mut rng, 4.2, 6.4, 0.35, 0.0), s, r_))
            .collect::<Vec<_>>(),
    );
    let cap = vec![hull_points(
        &[[zp - 2.2, 0.0], [zp - 1.4, -0.8], [zp, -0.8]]
            .into_iter()
            .flat_map(|[z, e]| rect_at(inset(r_, e), z))
            .collect::<Vec<_>>(),
    )];
    let plat = diff(
        &union(&[vec![pier], cap].concat()),
        &[{
            let p = inset(r_, 0.3);
            flags(cfg, p[0], p[1], p[2], p[3], zp, &mut rng, 4.8, 0.4)
        }],
    );
    let mut det = vec![
        on_side(&sun_disk(cfg, 0.0, ZWAT + 13.4, 5.4, -1.2, 0.4, 16), "front", r_),
        on_side(&serpent_band(cfg, -7.6, 7.6, ZWAT + 4.6, 4.2, -0.9, 0.4, 1.0), "front", r_),
    ];
    det.extend([
        on_side(&jaguar_mask(cfg, -3.6, ZWAT + 18.0 - 3.8, 3.0, -1.3, 0.4), "right", r_),
        on_side(&jaguar_mask(cfg, 3.6, ZWAT + 18.0 - 3.8, 3.0, -1.3, 0.4), "left", r_),
    ]);
    det.extend(
        [-5.6, 0.0, 5.6]
            .into_iter()
            .map(|u| on_side(&step_fret(cfg, u, ZRIM - 2.0, 1.7, -0.7, 0.4, if u > 0.0 { 1.0 } else { -1.0 }), "back", r_)),
    );
    // three steps up from the rim
    let st =
        (0..3).map(|k| bx(9.0, 9.0 + 1.9 * (3 - k) as f64, 25.4, 32.0, ZRIM - 1.5, ZRIM + k as f64 + 1.0)).collect::<Vec<_>>();
    // altar
    let a_ = [-3.8, 3.8, 22.6, 27.2];
    let mut alt = vec![
        {
            let p = inset(a_, 0.7);
            bx(p[0], p[1], p[2], p[3], zp - 0.3, zp + 4.0)
        },
        bx(a_[0], a_[1], a_[2], a_[3], zp - 0.3, zp + 1.0),
        hull_points(
            &[[zp + 3.2, 0.7], [zp + 3.9, 0.0], [zp + 5.2, 0.0]]
                .into_iter()
                .flat_map(|[z, e]| rect_at(inset(a_, e), z))
                .collect::<Vec<_>>(),
        ),
        on_side(&step_fret(cfg, 0.0, zp + 2.1, cfg.pick(1.0, 1.2), -0.4, 0.4, 1.0), "front", inset(a_, 0.7)),
    ];
    alt.extend([
        bowl(cfg, -1.9, 24.9, zp + 5.2, 1.6, 1.4, "fruit"),
        jar(cfg, 1.9, 24.9, zp + 5.2, 1.5, 3.6),
        brazier(cfg, -6.6, 19.0, zp - 0.1, 5.4, 2.0),
        brazier(cfg, 6.6, 19.0, zp - 0.1, 5.4, 2.0),
        jar(cfg, -6.4, 31.8, zp, 2.0, 5.2),
        bowl(cfg, -2.4, 31.6, zp, 1.7, 1.5, "fruit"),
    ]);
    alt.push(garland(
        cfg,
        &sag(v(-3.6, 22.7, zp + 4.6), v(3.6, 22.7, zp + 4.6), 1.6, 6)
            .into_iter()
            .map(|p| p + v(0.0, -0.2, 0.0))
            .collect::<Vec<_>>(),
        v(0.0, -1.0, 0.0),
        2,
    ));
    let m = union(&[vec![base, plat], posts, det, st, alt].concat());
    let sf = Surface::new(&m);
    let inner = |a: f64, z: f64| {
        let [dx, dy] = polar(0.0, 0.0, 1.0, a);
        sf.cast(&[v(0.0, 0.0, z)], v(dx, dy, 0.0))[0]
    };
    let mut ov = Vec::new();
    let mut lit = Vec::new();
    for V3([a, r0, out]) in
        [v(24.0, 1.5, 36.0), v(47.0, 1.9, 40.0), v(66.0, 1.3, 35.0), v(88.0, 1.8, 36.0), v(112.0, 1.4, 38.0), v(134.0, 1.6, 40.0)]
    {
        let p_ = {
            let mut list = Vec::new();
            for h in sf
                .down(
                    &arange(out, 26.2, -1.5).into_iter().map(|r| polar(0.0, 0.0, r, a + (r - 27.0) * 0.7)).collect::<Vec<_>>(),
                    200.0,
                )
                .into_iter()
                .flatten()
            {
                if h.0[2] > ZRIM - 3.0 {
                    list.push(h.0);
                }
            }
            list
        };
        let ha = arange(ZRIM - 1.6, ZWAT + 0.6, -1.6).into_iter().map(|z| inner(a, z).expect("inner wall").0).collect::<Vec<_>>();
        // hangs clear of the lower beds, plumb to the water
        let rmin = ha.iter().map(|p| p[0].hypot(p[1])).fold(f64::INFINITY, f64::min) - 0.3 * r0;
        let lip = vec![up(polar(0.0, 0.0, rmin + 0.8, a), ZRIM + 0.1)];
        let hang = linspace(ZRIM - 1.6, ZWAT - 0.6, 9)
            .enumerate()
            .map(|(i, z)| {
                let i = i as f64;
                up(polar(0.0, 0.0, rmin - 0.5 * (2.2 * i).sin(), a + 1.6 * (1.1 * i + a).sin()), z)
            })
            .collect::<Vec<_>>();
        let p_ = [p_, lip, hang.clone()].concat();
        let rs = linspace(r0, (0.55 * r0).max(cfg.pick(0.65, 0.8)), p_.len()).collect::<Vec<_>>();
        ov.push(tube(cfg, &p_, &rs, 12));
        // side roots back into the wall
        for i in [2_usize, 4, 6] {
            let b = a + (if i % 4 != 0 { 7 } else { -7 }) as f64;
            let q = inner(b, hang[i][2] + 2.4);
            if let Some((w, _)) = q.filter(|_| a > 30.0) {
                let mid = (hang[i] + w) / 2.0 + v(0.0, 0.0, 0.5);
                ov.push(tube(cfg, &[hang[i], mid, w], &[r0 * 0.6, cfg.pick(0.65, 0.75), cfg.pick(0.6, 0.75)], 10));
            }
        }
    }
    // creepers on the inner wall
    for (a, zs) in [
        (35.0, vec![20.0, 14.0, 9.0]),
        (78.0, vec![19.0, 12.0, 7.0]),
        (101.0, vec![20.0, 15.0, 10.0, 6.0]),
        (123.0, vec![19.0, 13.0, 9.0]),
        (12.0, vec![19.0, 13.0, 8.0]),
    ] {
        let h_ = arange(zs[0], zs[zs.len() - 1], -1.5)
            .into_iter()
            .filter_map(|z| inner(a + 2.5 * (z * 0.8).sin(), z))
            .collect::<Vec<_>>();
        let c = h_.iter().map(|&(q, n)| q + n * 0.1).collect::<Vec<_>>();
        ov.push(tube(cfg, &c, &vec![cfg.pick(0.6, 0.75); c.len()], 10));
        for i in (1..h_.len() as i64 - 1).step_by(2) {
            let s = h_[i as usize].1.cross(v(0.0, 0.0, 1.0)) * ((if i % 4 == 1 { 1 } else { -1 }) as f64);
            ov.push(leaf(cfg, h_[i as usize].0 + s, h_[i as usize].1, s + v(0.0, 0.0, -0.5), 3.0, 2.1));
        }
    }
    // strangler stump on the rim
    let [tx, ty] = polar(0.0, 0.0, 30.6, 40.0);
    ov.push(lathe(
        cfg,
        &[[0.0, -1.5], [3.6, -1.5], [2.7, 1.4], [2.3, 5.0], [2.5, 9.0], [1.5, 9.0], [1.1, 6.6], [0.0, 6.6]],
        tx,
        ty,
        ZRIM,
        9,
    ));
    ov.extend([[20.0, 8.6], [80.0, 9.0], [150.0, 8.6], [285.0, 7.6]].into_iter().map(|[b, l]| {
        root(
            cfg,
            &sf,
            &[polar(tx, ty, 1.5, b), polar(tx, ty, 5.0, b + 9.0), polar(tx, ty, l, b - 5.0)],
            None,
            1.6,
            0.8,
            1.8,
            0.25,
        )
    }));
    // rim and slopes
    for [a, r, kind, l_] in [
        [8.0, 30.4, 0.0, 3.8],
        [62.0, 31.4, 1.0, 3.8],
        [98.0, 30.6, 0.0, 3.4],
        [142.0, 32.0, 1.0, 3.6],
        [-60.0, 31.2, 0.0, 3.8],
        [-84.0, 32.0, 1.0, 3.4],
        [-104.0, 31.4, 0.0, 3.2],
        [-34.0, 30.8, 1.0, 3.8],
        [-10.0, 31.6, 0.0, 3.2],
    ] {
        let h = sf.down(&[polar(0.0, 0.0, r, a)], 200.0)[0].expect("rim under the plant");
        ov.push(plant(cfg, kind, h.0, l_, &mut rng));
    }
    for [sx, sy] in [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]] {
        for V3([ox, oy, kind]) in [v(33.6, 33.6, 0.0), v(33.2, if sy < 0.0 { 26.4 } else { 27.0 }, 1.0)] {
            if let Some(h) = sf.down(&[[sx * ox, sy * oy]], 200.0)[0] {
                ov.push(plant(cfg, kind, h.0, 3.6, &mut rng));
            }
        }
    }
    ov.extend(
        [
            (0.0, vec![[-14.0, 3.0], [-11.0, 9.0], [-15.0, 15.0], [-12.0, 21.0]]),
            (0.0, vec![[12.0, 3.0], [16.0, 9.0], [13.0, 16.0], [15.0, 21.0]]),
            (90.0, vec![[-8.0, 3.0], [-4.0, 10.0], [-8.0, 20.0]]),
            (90.0, vec![[17.0, 3.0], [14.0, 10.0], [18.0, 19.0]]),
            (180.0, vec![[-22.0, 3.0], [-19.0, 10.0], [-22.0, 18.0]]),
            (180.0, vec![[20.0, 3.0], [17.0, 9.0], [20.0, 18.0]]),
            (-90.0, vec![[-18.0, 3.0], [-14.0, 9.0], [-18.0, 19.0]]),
            (-90.0, vec![[8.0, 3.0], [12.0, 10.0], [9.0, 20.0]]),
        ]
        .into_iter()
        .map(|(a, p)| vine(cfg, &sf, &p, &mut rng, Some(a), 2, 3.0, 1.6)),
    );
    ov.extend(
        [
            (0.0, vec![[1.0, 21.0], [-2.0, 14.0], [2.0, 8.0], [-1.0, 2.6]]),
            (90.0, vec![[5.0, 21.0], [8.0, 13.0], [4.0, 7.0], [7.0, 2.6]]),
            (-90.0, vec![[-6.0, 21.0], [-3.0, 13.0], [-7.0, 7.0], [-4.0, 2.6]]),
        ]
        .into_iter()
        .map(|(a, p)| root(cfg, &sf, &p, Some(a), 1.8, 0.8, 1.8, 0.25)),
    );
    // pool: lily pads with a flower, offerings on the landing and in the shallows
    for [x, y, r, fl] in [
        [7.5, 6.0, 2.6, 1.0],
        [12.0, 1.4, 2.1, 0.0],
        [2.4, 10.4, 2.2, 0.0],
        [9.6, -9.4, 2.4, 1.0],
        [-9.0, 8.0, 2.3, 1.0],
        [-12.4, 3.2, 1.8, 0.0],
    ] {
        let pad = &cyl(x, y, ZWAT - 0.8, r, 1.5, 28)
            - &hull_points(
                &[
                    [0.0, 9.0].into_iter().map(|z| v(x, y, z)).collect::<Vec<_>>(),
                    [20.0 * x, 20.0 * x + 34.0]
                        .into_iter()
                        .flat_map(|q| [0.0, 9.0].into_iter().map(move |z| up(polar(x, y, 5.0, q), z)))
                        .collect::<Vec<_>>(),
                ]
                .concat(),
            );
        ov.push(if fl != 0.0 { union(&[pad.clone(), bloom(cfg, v(x, y, ZWAT + 0.6), v(0.0, 0.0, 1.0), 1.7)]) } else { pad });
    }
    let [bx_, by] = polar(0.0, 0.0, 21.4, a1 + 12.0);
    ov.extend([bowl(cfg, bx_, by, ZWAT + 1.0, 1.6, 1.4, "fruit"), {
        let p = polar(0.0, 0.0, 24.0, a1 + 7.0);
        jar(cfg, p[0], p[1], ZWAT + 1.0, 1.5, 3.8)
    }]);
    // they draw no random numbers, so everything else stays as it was
    ov.extend([god(cfg), priest(cfg), young_one(cfg, SWIMMER), young_one(cfg, BASKER)].map(|o| sculpted(cfg, &o)));
    ov.push(hat(cfg));
    for _ in 0..26 {
        if let Some(h) =
            sf.down(&[polar(0.0, 0.0, rng.uniform(27.5, 34.0), rng.uniform(-125.0, 145.0))], 200.0)[0].filter(|h| h.1[2] > 0.8)
        {
            let gg = rng.uniform(2.6, 3.8);
            let d = v(rng.normal(0.0, 1.0), rng.normal(0.0, 1.0), 0.0);
            lit.push(leaf(cfg, h.0, h.1, d, gg, gg * 0.6));
        }
    }
    filled(vec![(
        "sinkhole",
        &union(&[vec![m], ov, lit].concat()) ^ &bx(-1.5 * G + 0.05, 1.5 * G - 0.05, -1.5 * G + 0.05, 1.5 * G - 0.05, 0.0, 200.0),
    )])
}

/// Ring sector between the angles a0 < a1 (0 = front, 90 = right).
fn wall(a0: f64, a1: f64, r0: f64, r1: f64, z0: f64, z1: f64, n: i64) -> Manifold {
    let a = linspace(a0, a1, (n + 1) as usize).collect::<Vec<_>>();
    union(
        &a[..a.len() - 1]
            .iter()
            .copied()
            .zip(a[1..].iter().copied())
            .map(|(p, q)| {
                hull_points(
                    &[p, q]
                        .into_iter()
                        .flat_map(|a_| {
                            [r0, r1]
                                .into_iter()
                                .flat_map(move |r| [z0, z1].into_iter().map(move |z| up(polar(0.0, 0.0, r, a_), z)))
                        })
                        .collect::<Vec<_>>(),
                )
            })
            .collect::<Vec<_>>(),
    )
}

// ---------------------------------------------------------------- the god of the pool
fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// The young ones: x, y, height over the water, turn and size. The basker lies on the pad at (-12.4, 3.2), 0.7 mm above the
/// water.
const SWIMMER: [f64; 5] = [13.2, -4.2, 0.0, -20.0, 0.42];
const BASKER: [f64; 5] = [-12.4, 3.6, 0.65, 10.0, 0.4];

/// Frame of the god: z from the water, facing the landing (-Y).
fn risen() -> Local {
    Local::new(v(0.0, -4.5, ZWAT), M3::ID, 1.0)
}

/// Head of an axolotl in the frame k, chin at the origin: broad and flat, a smile it cannot help, three feathery gills on each
/// side. Lengths in units of k, but no part thinner than the printer allows.
fn axolotl_head(cfg: &Cfg, k: &Local, feathers: bool) -> Vec<Op> {
    let thin = |r: f64| r.max(cfg.r_feature(0.36) / k.s);
    let groove = cfg.pick(0.14, 0.24) / k.s;
    let mut o = vec![
        add(k.ell([0.0, 0.0, 2.3], [4.2, 3.4, 2.2]), 0.0),
        add(k.ell([0.0, -1.0, 1.7], [3.6, 3.2, 1.5]), 0.4 * k.s),
        sub(k.vine(&[[-3.55, -1.6, 2.9], [-2.4, -3.3, 1.95], [0.0, -4.15, 1.75], [2.4, -3.3, 1.95], [3.55, -1.6, 2.9]], &[groove; 5]), 0.03),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.sphere([2.7 * s, -1.9, 3.45], thin(0.62)), 0.05));
        if !cfg.fdm && feathers {
            o.push(sub(k.sphere([2.95 * s, -2.42, 3.6], 0.22), 0.03));
            o.push(sub(k.sphere([0.6 * s, -3.35, 2.75], 0.2), 0.03));
        }
        for (root, mid, tip) in [
            ([3.4, 0.8, 2.0], [5.4, 1.5, 1.9], [7.4, 1.6, 2.9]),
            ([3.1, 1.0, 3.0], [5.0, 1.7, 4.1], [6.5, 1.7, 5.9]),
            ([2.4, 1.1, 3.8], [3.6, 1.9, 5.7], [4.4, 1.7, 7.7]),
        ] {
            let q = |p: [f64; 3]| [p[0] * s, p[1], p[2]];
            o.push(add(k.vine(&[q(root), q(mid), q(tip)], &[thin(0.8), thin(0.65), thin(0.5)]), 0.1 * k.s));
            if !feathers {
                continue;
            }
            // filaments on both sides of the stalk, in the plane of the gills
            let d = V3(tip) - V3(mid);
            let side = v(-d[2], 0.0, d[0]).unit();
            for t in [0.05, 0.4, 0.75] {
                for u in [-1.0, 1.0] {
                    let a = V3(mid).lerp(V3(tip), t);
                    let b = a + side * (1.35 * u) + d.unit() * 0.75;
                    o.push(add(k.cone(q(a.0), q(b.0), thin(0.42), thin(0.32)), 0.06));
                }
            }
        }
    }
    o
}

/// The god: head, back and tail fin over the water, the left elbow in it and the cheek on the hand, the right hand held out.
fn god(cfg: &Cfg) -> Vec<Op> {
    let k = risen();
    let mut o = axolotl_head(cfg, &Local::new(k.p(0.0, 0.0, 1.5), k.r, 1.0), true);
    o.extend([
        add(k.cone([0.0, 0.5, 0.6], [0.0, 6.5, -0.4], 3.2, 2.3), 0.6),
        add(k.cone([0.0, 6.5, -0.5], [1.2, 10.0, -1.0], 2.2, 1.6), 0.5),
        // fin along the back, and the tail that comes up again behind
        add(k.vine(&[[0.0, 2.4, 3.2], [0.0, 4.6, 3.1], [0.0, 7.0, 1.9]], &[0.5, 0.75, 0.6]), 0.25),
        add(k.ell_r([1.6, 9.8, 0.6], [cfg.pick(0.55, 0.65), 2.2, 2.6], rot(0.0, 0.0, -20.0)), 0.3),
    ]);
    // the hand held out: over the water, palm up, one berry in it
    let (elbow, wrist, palm) = (k.p(-4.2, -4.6, 0.6), k.p(-2.4, -7.2, 1.5), k.p(-1.8, -8.2, 1.6));
    o.push(add(Cone(k.p(-2.6, -0.4, 0.4), elbow, 1.35, 1.0), 0.3));
    o.push(add(Cone(elbow, wrist, 0.95, 0.75), 0.2));
    o.push(add(k.ell([-1.8, -8.2, 1.6], [1.15, 1.15, 0.6]), 0.2));
    let finger = cfg.pick(0.42, 0.52);
    for (x, y) in [(-1.7, -0.9), (-0.7, -2.0), (0.6, -2.0), (1.7, -1.0)] {
        o.push(add(Cone(palm + v(0.45 * x, 0.45 * y, 0.0), palm + v(x, y, 0.35), 0.5, finger), 0.08));
    }
    o.push(add(Sphere(palm + v(0.0, 0.0, 1.0), cfg.pick(0.62, 0.7)), 0.03));
    // the hand under the cheek
    let (elbow, wrist) = (k.p(5.0, -4.6, 0.3), k.p(2.8, -3.6, 2.5));
    o.push(add(Cone(k.p(2.6, -0.4, 0.4), elbow, 1.35, 1.0), 0.3));
    o.push(add(Cone(elbow, wrist, 0.95, 0.8), 0.2));
    for (x, y, z) in [(2.0, -3.2, 4.0), (2.7, -2.5, 4.4), (3.3, -1.8, 4.4)] {
        o.push(add(Cone(wrist, k.p(x, y, z), 0.6, finger), 0.08));
    }
    o
}

/// The offering bowl on its head, still full, a little to one side.
fn hat(cfg: &Cfg) -> Manifold {
    let k = risen();
    let p = k.p(0.4, 0.1, 5.75);
    bowl(cfg, 0.0, 0.0, 0.0, 2.1, 1.7, "fruit").rotate(0.0, 7.0, 0.0).translate(p[0], p[1], p[2])
}

/// One of the young, only head and back.
fn young_one(cfg: &Cfg, [x, y, z, turn, s]: [f64; 5]) -> Vec<Op> {
    let k = Local::new(v(x, y, ZWAT + z - 0.35), rot(0.0, 0.0, turn), s);
    let mut o = axolotl_head(cfg, &k, false);
    o.push(add(k.cone([0.0, 1.0, 1.2], [0.6, 7.5, 0.6], 2.6, 1.3), 0.2));
    o
}

/// The priest on his knees at the edge of the landing, facing the god (+Y): a crown of feathers, both arms up, and the fish.
fn priest(cfg: &Cfg) -> Vec<Op> {
    // x to his left, which is -X; z from the landing
    let k = Local::new(v(-0.6, -20.4, ZWAT + 1.0), rot(0.0, 0.0, 180.0), 1.0);
    let thin = cfg.r_feature(0.34);
    let mut o = vec![
        // hips, back and chest, a cloth round the hips
        add(k.ell([0.0, 1.0, 2.3], [1.7, 1.5, 1.2]), 0.0),
        add(k.cone([0.0, 0.8, 2.6], [0.0, 0.0, 6.0], 1.4, 1.4), 0.3),
        add(k.ell([0.0, 0.0, 6.3], [1.9, 1.35, 1.6]), 0.3),
        add(Ring(k.p(0.0, 0.7, 3.4), k.dir(0.0, -0.2, 1.0), 1.4, cfg.pick(0.42, 0.52)), 0.05),
        add(k.cone([0.0, -0.1, 7.3], [0.0, -0.3, 8.9], 0.8, 0.75), 0.2),
        // broad collar
        add(Ring(k.p(0.0, -0.1, 7.5), k.dir(0.0, -0.25, 1.0), 1.25, cfg.pick(0.42, 0.52)), 0.08),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([0.85 * s, 1.0, 2.0], [0.95 * s, -1.4, 0.7], 1.1, 0.85), 0.2));
        o.push(add(k.cone([0.95 * s, -1.4, 0.55], [0.95 * s, 1.7, 0.4], 0.8, 0.6), 0.1));
        let (shoulder, hand) = (k.p(1.8 * s, 0.0, 6.9), k.p(0.75 * s, -3.0, 10.9));
        let (elbow, wrist) = two_bone(shoulder, hand, 2.8, 2.7, k.dir(s, -0.6, -0.6));
        o.push(add(Sphere(shoulder, 0.9), 0.2));
        o.push(add(Cone(shoulder, elbow, 0.85, 0.68), 0.12));
        o.push(add(Cone(elbow, wrist, 0.68, 0.55), 0.1));
        o.push(add(Sphere(hand, 0.72), 0.1));
    }
    // the fish across both hands
    o.push(add(k.ell([0.0, -3.0, 11.7], [1.6, 0.6, 0.7]), 0.05));
    for z in [-0.7, 0.7] {
        o.push(add(k.cone([1.3, -3.0, 11.7], [2.4, -3.0, 11.7 + z], 0.4, thin), 0.05));
    }
    // head raised to the god
    let h = Local::new(k.p(0.0, -0.4, 10.4), k.r * rot(-16.0, 0.0, 0.0), 0.8);
    o.extend(face(cfg, &h, Mouth::Grit, (0.0, 0.18), (0.4, 0.5), 0.0));
    o.push(add(h.ell([0.0, 0.5, 0.4], [2.0, 1.9, 2.1]), 0.05)); // hair
    o.push(add(Ring(h.p(0.0, 0.2, 1.2), h.dir(0.0, -0.15, 1.0), 1.95, cfg.pick(0.5, 0.6)), 0.05));
    for a in cfg.choose(vec![-64.0_f64, -32.0, 0.0, 32.0, 64.0], vec![-60.0, -20.0, 20.0, 60.0]) {
        let (n, c) = a.to_radians().sin_cos();
        let (root, eye) = ([1.2 * n, 0.9, 1.4 + 0.9 * c], [3.9 * n, 1.5, 1.4 + 4.0 * c]);
        o.push(add(h.cone(root, eye, 0.6, 0.8), 0.06));
        o.push(add(h.sphere(eye, 0.95), 0.05));
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    /// Each guest is one body on its place, the bowl sits on the head of the god, and nobody touches anybody else.
    #[test]
    fn the_god_has_risen() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let landing = ZWAT + 1.0;
            let parts = [
                ("god", god(cfg), ZWAT),
                ("priest", priest(cfg), landing),
                ("swimmer", young_one(cfg, SWIMMER), ZWAT),
                ("basker", young_one(cfg, BASKER), ZWAT + 0.7),
            ]
            .map(|(name, o, ground)| (name, sculpted(cfg, &o), ground));
            for (i, (name, m, ground)) in parts.iter().enumerate() {
                m.status().unwrap();
                assert_eq!(m.decompose().iter().filter(|b| b.volume() > 0.01).count(), 1, "{name}, fdm {fdm}");
                let b = bounds(m);
                assert!(b[2] < ground - 0.1 && b[2] > 0.0 - 1.0 && b[5] < ZRIM, "{name} {b:?}, fdm {fdm}");
                for (other, n, _) in &parts[i + 1..] {
                    assert!((m ^ n).is_empty(), "{name} and {other}, fdm {fdm}");
                }
            }
            let [god, priest, swimmer, basker] = parts.map(|p| p.1);
            assert!(!(&god ^ &hat(cfg)).is_empty(), "bowl, fdm {fdm}");
            // the god has the water to itself: clear of the lily pads and of the landing (18 mm from the middle)
            for [x, y, r] in [[7.5, 6.0, 2.6], [12.0, 1.4, 2.1], [2.4, 10.4, 2.2], [9.6, -9.4, 2.4], [-9.0, 8.0, 2.3]] {
                let pad = cyl(x, y, ZWAT, r, 2.5, 28);
                for m in [&god, &swimmer, &basker] {
                    assert!((m ^ &pad).is_empty(), "pad at {x}, {y}, fdm {fdm}");
                }
            }
            let shore = &cyl(0.0, 0.0, ZWAT, 40.0, 18.0, 64) - &cyl(0.0, 0.0, 0.0, 17.9, 40.0, 64);
            for m in [&god, &swimmer, &basker] {
                assert!((m ^ &shore).is_empty(), "shore, fdm {fdm}");
            }
            let edge = wall(-22.2, 4.0, 18.0, 28.6, 1.0, landing, 4);
            assert!(!(&priest ^ &edge).is_empty(), "landing, fdm {fdm}");
        }
    }
}
