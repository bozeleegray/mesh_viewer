//!
use crate::geom::{linspace, v, M3, V3};
use crate::kits::infernal::{
    basalt_joints, basalt_plate, brazier, extrude, flame, glyph, horn, horned_skull, iron_chain, jag, lava_pool, mark, octagon,
    pave, rect, tip, PH,
};
use crate::kits::underdark::{ball, turn};
use crate::kits::village::{bx, chain, cyl, diff, hull, hull_points, solid, union};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Field};
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::{CrossSection, JoinType};
use std::f64::consts::PI;

/// rise of a platform step
const STEP: f64 = 2.6;
/// ring channel, inner and outer apothem
const RING: [f64; 2] = [15.0, 18.8];
/// apothems of the three steps
const AP: [f64; 3] = [14.4, 11.2, 8.0];
/// width of a lava fall
const CH: f64 = 3.4;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(246);
    let z = PH + 3.0 * STEP;
    let channel = &oct_cs(RING[1]) - &oct_cs(RING[0]);
    let arms = &(&rect(-23.4, -RING[1] + 0.5, -2.0, 2.0) + &rect(RING[1] - 0.5, 23.4, -2.0, 2.0))
        + &rect(-2.0, 2.0, RING[1] - 0.5, 23.4);
    let lava = &channel + &arms;
    let mut cr =
        [[-1.0, 1.0].into_iter().map(|s| jag([s * 6.5, -19.4], [s * 11.0, -24.2], &mut rng, 5, 0.9)).collect::<Vec<_>>(), {
            let mut list = Vec::new();
            for s in [-1.0, 1.0] {
                for [a, b] in [[6.0, 9.0]] {
                    list.push(jag([s * a, 19.6], [s * b, 24.4], &mut rng, 5, 0.9));
                }
            }
            list
        }]
        .concat();
    for s in [-1.0, 1.0] {
        for t in [-1.0, 1.0] {
            cr.push(jag([s * 19.6, t * 5.5], [s * 24.4, t * 9.5], &mut rng, 5, 0.9));
        }
    }
    // kerb that sets the lava off from the paving
    let rim = &(&lava.offset(1.1, JoinType::Round, 2.0, 0) - &lava) - &oct_cs(RING[0]);
    let plate = diff(
        &(&basalt_plate(
            cfg,
            2.0,
            2.0,
            &mut rng,
            &(if cfg.fdm { Vec::new() } else { cr }),
            Some(&(&(&oct_cs(RING[0]) + &lava) + &rim)),
            cfg.pick(5.5, 6.5),
            0.2,
            PH,
        ) + &extrude(&rim, 0.6, PH + 0.75)),
        &[extrude(&lava, 0.8, 9.0)],
    );
    let (mut steps, mut joints) = (vec![extrude(&oct_cs(RING[0]), 0.5, PH)], Vec::new());
    for (i, a) in AP.into_iter().enumerate() {
        let zt = PH + STEP * (i as f64 + 1.0);
        let tread = oct_cs(a - 0.35);
        let tread = if i < 2 { &tread - &oct_cs(AP[i + 1] - 0.4) } else { tread };
        steps.extend([
            octagon(0.0, 0.0, PH - 0.5, zt - 0.45, a, None),
            pave(cfg, &tread, zt - 0.2, &mut rng, cfg.pick(4.6, 7.0), 0.2),
        ]);
        let l = 2.0 * a * (PI / 8.0).tan();
        for k in 0..8 {
            joints.push(turn(
                &basalt_joints(cfg, l, zt - STEP, zt + 1.0, &mut rng, 0.45).translate(0.0, -a, 0.0),
                0.0,
                0.0,
                45.0 * k as f64,
            ));
        }
    }
    let mut m = diff(&union(&steps), &joints);
    let mut add: Vec<Manifold> = Vec::new();
    for s in [-90.0, 90.0] {
        let [f, c] = lava_fall(&mut rng);
        m = diff(&m, &[turn(&c, 0.0, 0.0, s)]);
        add.push(turn(&f, 0.0, 0.0, s));
    }
    // slab bridge over the ring channel in front, with marks along its sides
    add.push(diff(
        &hull_points(&{
            let mut list = Vec::new();
            for i in [-1, 1] {
                for y in [-RING[1] - 0.9, -AP[0] + 0.4] {
                    for [q, zz] in [[4.6, 0.7], [4.6, PH + 0.2], [4.2, PH + 0.6]] {
                        list.push(v(i as f64 * q, y, zz));
                    }
                }
            }
            list
        }),
        &[-17.9, -16.2].into_iter().map(|y| bx(-9.0, 9.0, y - 0.2, y + 0.2, PH + 0.2, PH + 2.0)).collect::<Vec<_>>(),
    ));
    for i in [-1, 1] {
        add.push(horn(
            cfg,
            &[
                v(i as f64 * 4.9, -RING[1] - 0.6, PH - 0.4),
                v(i as f64 * 5.6, -RING[1] - 0.9, PH + 2.0),
                v(i as f64 * 5.4, -RING[1] - 0.8, PH + 4.2),
                v(i as f64 * 4.4, -RING[1] - 0.4, PH + 6.2),
            ],
            1.15,
            tip(cfg),
            0,
            14,
            1.0,
        ));
    }
    add.push(altar_block(cfg, z, &mut rng));
    let d_ = 12.9 / 2.0_f64.sqrt();
    for (k, (i, j)) in [(-1, -1.0), (1, -1.0), (1, 1.0), (-1, 1.0)].into_iter().enumerate() {
        let ang = [-45.0, 45.0, 135.0, -135.0][k];
        add.extend([
            brazier(cfg, i as f64 * d_, j * d_, PH + STEP, &mut rng, 8.6, cfg.pick(2.9, 3.4), 7.0),
            guardian(cfg, i as f64 * 19.8, j * 19.8, ang, k as f64),
        ]);
        // collar chain from the guardian's nape to the stem of the fire bowl
        let (a, b) = (27.6 / 2.0_f64.sqrt(), 14.2 / 2.0_f64.sqrt());
        add.push(iron_chain(
            cfg,
            v(i as f64 * a, j * a, PH + 4.6 + 9.4),
            v(i as f64 * b, j * b, PH + STEP + 6.7),
            1.6,
            Some(cfg.pick(1.25, 1.05)),
        ));
    }
    add.push(lava_pool(&lava, 1.15, &mut rng, 0.6));
    Ok(Built {
        pieces: vec![("altar", &union(&[vec![plate, m], add].concat()) ^ &bx(-25.2, 25.2, -25.2, 25.2, 0.0, 99.0))],
        info: Vec::new(),
    })
}

fn oct_cs(a: f64) -> CrossSection {
    octagon(0.0, 0.0, 0.0, 1.0, a, None).slice_to_cross_section(0.5)
}

/// Fall down the front steps (local, flowing to -y): (solid, cutter). Curbs carry it over the treads.
fn lava_fall(rng: &mut Rng) -> [Manifold; 2] {
    let h = (0..3).map(|i| PH + STEP * (i as f64 + 1.0)).collect::<Vec<_>>();
    let line = vec![[-AP[2] + 1.6, h[2]], [-AP[2], h[2]], [-AP[0], h[0]], [-RING[0] - 0.4, PH - 0.7]];
    let ramp = |x0: f64, x1: f64, up: f64| -> Manifold {
        let q = line.iter().copied().map(|[y, z]| [y, z + up]).collect::<Vec<_>>();
        union(
            &q.windows(2)
                .map(|w| (w[0], w[1]))
                .map(|(a, b)| [a, b])
                .map(|e| {
                    hull_points(&{
                        let mut list = Vec::new();
                        for x in [x0, x1] {
                            for [y, z] in e {
                                for zz in [z, 1.0] {
                                    list.push(v(x, y, zz));
                                }
                            }
                        }
                        list
                    })
                })
                .collect::<Vec<_>>(),
        )
    };
    let w = CH / 2.0;
    let mut s = vec![ramp(-w - 0.1, w + 0.1, -0.5)];
    for i in 0..6 {
        let f = (i as f64 + 0.5) / 6.0;
        let (y, z) = (-AP[2] + f * (AP[2] - AP[0]), h[2] + f * (h[0] - h[2]) - 0.5);
        let a = rng.uniform(-0.6, 0.6);
        s.push(hull_points(&{
            let mut list = Vec::new();
            for t in linspace(0.0, 2.0 * PI, 6).collect::<Vec<_>>()[..linspace(0.0, 2.0 * PI, 6).collect::<Vec<_>>().len() - 1]
                .iter()
                .copied()
            {
                for [q, e] in [[1.0, -0.2], [0.85, 0.5]] {
                    list.push(v(a + 0.95 * t.cos() * q, y + 0.95 * t.sin() * q, z + e - 0.8 * 0.95 * t.sin() * -q));
                }
            }
            list
        }));
    }
    let cut = bx(-w, w, -AP[0] - 1.0, -AP[2] + 1.6, PH, h[2] + 3.0);
    let curb = &union(&[[-w - 1.3, -w], [w, w + 1.3]].into_iter().map(|[a, b]| ramp(a, b, 0.55)).collect::<Vec<_>>())
        ^ &bx(-9.0, 9.0, -AP[0] - 0.3, 0.0, 0.0, 99.0);
    [union(&[s, vec![curb]].concat()), cut]
}

/// Horned altar 13 x 8 mm: clawed corners, a skull and marks on its faces, runnels in the slab, two great horns.
fn altar_block(cfg: &Cfg, z: f64, rng: &mut Rng) -> Manifold {
    let zt = z + 8.4;
    let m = vec![
        hull_points(&{
            let mut list = Vec::new();
            for i in [-1.0, 1.0] {
                for j in [-1.0, 1.0] {
                    for [a, b, q] in [[6.0, 3.6, z - 0.3], [6.0, 3.6, z + 1.2], [5.2, 2.9, z + 2.0]] {
                        list.push(v(i * a, j * b, q));
                    }
                }
            }
            list
        }),
        bx(-5.0, 5.0, -2.8, 2.8, z, zt - 1.6),
        hull_points(&{
            let mut list = Vec::new();
            for i in [-1.0, 1.0] {
                for j in [-1.0, 1.0] {
                    for [a, b, q] in [[5.0, 2.8, zt - 2.9], [6.4, 4.1, zt - 1.5], [6.4, 4.1, zt]] {
                        list.push(v(i * a, j * b, q));
                    }
                }
            }
            list
        }),
    ];
    let cut = vec![bx(-9.0, 9.0, -1.8, -0.8, zt - 0.6, zt + 1.0), cyl(0.0, -1.3, zt - 0.6, 1.9, 2.0, 32)];
    let mut m = vec![diff(&union(&m), &cut)];
    let t = tip(cfg);
    for i in [-1.0, 1.0] {
        for j in [-1.0, 1.0] {
            m.push(horn(
                cfg,
                &[
                    v(i * 5.5, j * 3.2, zt - 1.0),
                    v(i * 6.1, j * 3.7, zt + 0.9),
                    v(i * 6.3, j * 3.8, zt + 2.4),
                    v(i * 5.6, j * 3.4, zt + 4.0),
                ],
                0.95,
                t,
                0,
                14,
                1.0,
            ));
            m.push(horn(
                cfg,
                &[
                    v(i * 4.9, j * 2.7, zt - 2.2),
                    v(i * 5.7, j * 3.3, z + 4.2),
                    v(i * 5.5, j * 3.2, z + 2.4),
                    v(i * 6.3, j * 3.9, z + 0.1),
                ],
                1.0,
                0.75,
                0,
                14,
                1.0,
            ));
        }
        m.push(horn(
            cfg,
            &[
                v(i * 4.6, 3.0, z + 0.4),
                v(i * 7.0, 4.0, z + 7.0),
                v(i * 9.6, 4.2, z + 14.0),
                v(i * 8.0, 3.6, z + 21.0),
                v(i * 4.0, 3.0, z + 25.0),
            ],
            1.75,
            0.6,
            6,
            18,
            1.0,
        ));
        m.push(turn(&mark(cfg, 3, 2.0, -5.0 - 0.6, -4.6, true, None), 0.0, 0.0, 90.0 * i).translate(0.0, 0.0, z + 4.6));
    }
    m.extend([
        horned_skull(cfg, 0.0, -3.2, z + 2.4, 1.75, 0.0, true),
        turn(&mark(cfg, 0, 2.4, -2.8 - 0.7, -2.4, true, None), 0.0, 0.0, 180.0).translate(0.0, 0.0, z + 4.7),
    ]);
    for i in [-1.0, 1.0] {
        m.push(mark(cfg, 1, 1.7, -2.8 - 0.6, -2.4, false, None).translate(i * 3.5, 0.0, z + 4.6));
    }
    union(&[m, vec![flame(cfg, 0.0, 1.7, zt - 0.4, 11.0, 2.4, rng, 6)]].concat())
}

/// Crouching horned guardian, 15 mm tall, facing -y: fists planted between splayed feet, folded wings.
fn sacred_guardian(cfg: &Cfg) -> Manifold {
    let r = cfg.pick(0.7, 0.8);
    let mut ops = vec![
        add(Ellipsoid(v(0.0, 0.9, 3.2), v(2.1, 1.8, 2.0), M3::ID), 0.0),
        add(Cone(v(0.0, 0.8, 4.0), v(0.0, -0.5, 7.6), 1.7, 2.0), 0.9),
        add(Ellipsoid(v(0.0, -0.7, 8.2), v(2.7, 1.8, 1.8), M3::ID), 0.6),
        add(Cone(v(0.0, -0.9, 9.2), v(0.0, -1.7, 10.6), 1.1, 1.0), 0.5),
        add(Ellipsoid(v(0.0, -2.2, 11.4), v(1.45, 1.6, 1.65), M3::ID), 0.35),
        add(Cone(v(0.0, -3.0, 10.7), v(0.0, -3.9, 10.4), 0.85, 0.65), 0.3),
        add(Cone(v(-1.2, -3.2, 12.0), v(0.0, -3.75, 11.6), 0.4, 0.4), 0.2),
        add(Cone(v(1.2, -3.2, 12.0), v(0.0, -3.75, 11.6), 0.4, 0.4), 0.2),
        sub(Ellipsoid(v(-0.65, -3.75, 11.35), v(0.38, 0.5, 0.26), M3::ID), 0.08),
        sub(Ellipsoid(v(0.65, -3.75, 11.35), v(0.38, 0.5, 0.26), M3::ID), 0.08),
    ];
    for s in [-1.0, 1.0] {
        ops.extend([
            add(Cone(v(s * 1.2, 0.6, 3.0), v(s * 3.3, -1.7, 4.4), 1.45, 1.05), 0.5),
            add(Cone(v(s * 3.3, -1.7, 4.4), v(s * 2.9, -0.8, 0.9), 1.0, r), 0.3),
            add(Cone(v(s * 2.9, -0.8, 0.6), v(s * 3.2, -2.6, 0.4), 0.85, 0.75), 0.3),
            add(Ellipsoid(v(s * 2.7, -0.7, 8.4), v(1.25, 1.2, 1.3), M3::ID), 0.4),
            add(Cone(v(s * 2.9, -0.9, 8.1), v(s * 2.6, -2.9, 5.2), 0.95, 0.8), 0.35),
            add(Cone(v(s * 2.6, -2.9, 5.2), v(s * 1.1, -3.3, 1.4), 0.8, 0.75), 0.3),
            add(Ellipsoid(v(s * 1.1, -3.4, 0.7), v(0.95, 0.95, 0.9), M3::ID), 0.3),
            add(Ellipsoid(v(s * 1.1, -2.0, 8.0), v(1.2, 0.8, 0.95), M3::ID), 0.35),
        ]);
    }
    let mut m = vec![solid(Field::from_ops(&ops, cfg.vox(0.2), 0.6))];
    let t = tip(cfg);
    for s in [-1.0, 1.0] {
        m.push(horn(
            cfg,
            &[v(s * 0.9, -2.0, 12.4), v(s * 2.2, -1.6, 13.2), v(s * 2.7, -1.6, 14.4), v(s * 2.1, -2.2, 15.7)],
            0.75,
            t,
            0,
            12,
            1.0,
        ));
        // folded wing: three fingers from the shoulder knuckle, membrane between them
        let k = [s * 2.4, 1.6, 12.4];
        let f = vec![[s * 4.4, 1.6, 2.2], [s * 3.2, 2.7, 1.4], [s * 1.3, 3.2, 1.8]];
        let w = cfg.pick(0.5, 0.6);
        m.extend([
            chain(&[v(s * 1.4, 0.6, 8.6), V3(k)], &[1.0, 0.8], 12),
            horn(
                cfg,
                &[v(k[0], k[1], k[2] - 0.6), v(k[0] + s * 0.2, k[1], k[2] + 0.9), v(k[0] - s * 0.2, k[1] - 0.5, k[2] + 2.2)],
                0.75,
                t,
                0,
                10,
                1.0,
            ),
        ]);
        for a in f.iter().copied() {
            m.push(chain(
                &[V3(k), v((k[0] + a[0]) / 2.0 + s * 0.5, (k[1] + a[1]) / 2.0 + 0.4, (k[2] + a[2]) / 2.0 + 0.6), V3(a)],
                &[0.75, 0.7, 0.6],
                12,
            ));
        }
        for (a, b) in f.windows(2).map(|w| (w[0], w[1])) {
            let mid = [a, b]
                .into_iter()
                .map(|q| [(k[0] + q[0]) / 2.0 + s * 0.35, (k[1] + q[1]) / 2.0 + 0.2, (k[2] + q[2]) / 2.0 + 0.6])
                .collect::<Vec<_>>();
            m.extend([
                hull(
                    &[k, mid[0], mid[1]]
                        .into_iter()
                        .map(|q| ball(cfg, q[0], q[1], q[2], w, [1.0, 1.0, 1.0], 8))
                        .collect::<Vec<_>>(),
                ),
                hull(
                    &[mid[0], mid[1], a, b]
                        .into_iter()
                        .map(|q| ball(cfg, q[0], q[1], q[2], w, [1.0, 1.0, 1.0], 8))
                        .collect::<Vec<_>>(),
                ),
            ]);
        }
        m.push(hull(&[
            ball(cfg, s * 1.0, 1.8, 7.5, 0.8, [1.0, 1.0, 1.0], 10),
            ball(cfg, s * 1.9, 2.2, 7.6, 0.8, [1.0, 1.0, 1.0], 10),
        ]));
    }
    // iron collar
    m.push(
        (&cyl(0.0, 0.0, -0.6, 1.75, 1.2, 24) - &cyl(0.0, 0.0, -1.0, 0.8, 2.0, 16))
            .rotate(28.0, 0.0, 0.0)
            .translate(0.0, -1.35, 9.9),
    );
    union(&m)
}

/// Guardian on a round clawed pedestal, chained by the wrists to the pedestal and by the collar to the platform.
fn guardian(cfg: &Cfg, x: f64, y: f64, ang: f64, k: f64) -> Manifold {
    let z = PH + 4.6;
    let mut p = vec![
        octagon(0.0, 0.0, PH - 0.6, PH + 1.2, 4.35, None),
        octagon(0.0, 0.0, PH + 1.19, PH + 3.2, 3.6, None),
        octagon(0.0, 0.0, PH + 3.19, z - 0.7, 3.6, Some(4.3)),
        octagon(0.0, 0.0, z - 0.71, z, 4.3, None),
    ];
    for i in (0..8).step_by(cfg.choose(1, 2)) {
        p.push(turn(
            &glyph(cfg, (k + 3.0 * i as f64) as usize, 2.0, 1.9, -0.45, 0.4, Some(cfg.pick(0.62, 1.05))).translate(
                0.0,
                -3.6,
                PH + 1.25,
            ),
            0.0,
            0.0,
            45.0 * i as f64,
        ));
    }
    let mut m = vec![union(&p), sacred_guardian(cfg).translate(0.0, 0.4, z - 0.15)];
    for s in [-1.0, 1.0] {
        m.extend([
            ball(cfg, s * 3.5, -2.4, z + 0.1, 0.85, [1.0, 1.0, 1.0], 12),
            iron_chain(cfg, v(s * 2.45, -2.6, z + 5.0), v(s * 3.5, -2.4, z + 0.3), 0.0, Some(cfg.pick(1.2, 1.0))),
        ]);
        m.push(cyl(0.0, 0.0, -0.55, 1.35, 1.1, 16).translate(s * 1.7, -2.75, z + 3.0));
    }
    turn(&union(&m), x, y, ang)
}
