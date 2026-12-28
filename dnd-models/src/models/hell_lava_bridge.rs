//! Chain Bridge over Lava (#248), 3x1. The notes are in `dnd-minis/src/village/hell_terrain.py`.
use crate::geom::{linspace, modulo, v};
use crate::kits::infernal::{basalt_face, columns, crust_tile, fang, horn, horned_skull, iron_chain, mark, rect, LAVA, PH};
use crate::kits::underdark::{ball, turn};
use crate::kits::village::{arange, bx, ccw, cone, cyl, diff, hull_points, minmax, section, union, G};
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::CrossSection;

/// deck
const DZ: f64 = 11.0;
/// deck thickness
const DT: f64 = 3.0;
/// half length of the deck piece
const XD: f64 = 27.4;
/// lava face of the abutments
const XA: f64 = 17.6;
/// outer faces
const YE: f64 = 12.5;
/// half of the clear width between the railings
const CW: f64 = 10.3;
const PINS: [[f64; 2]; 4] = [[-24.2, -8.2], [-24.2, 8.2], [24.2, -8.2], [24.2, 8.2]];
/// pylon axis
const XP: f64 = 23.2;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(248);
    let tile = crust_tile(
        cfg,
        3,
        1,
        &mut rng,
        &[[-4.0, 2.5, 5.0], [10.0, -3.4, 4.2]],
        &[[-12.0, -3.0, 5.0, 0.7], [3.0, -3.0, 4.0, 0.8]],
        &[],
        6.0,
        0.55,
    );
    let e = abutment(cfg, &mut rng);
    let w = abutment(cfg, &mut rng).rotate(0.0, 0.0, 180.0);
    let mut parts = vec![tile, e, w, horned_skull(cfg, -4.4, 2.8, LAVA - 1.0, 1.9, 24.0, true).rotate(0.0, 0.0, 0.0)];
    // ribs of something that fell in
    for [x, y, d] in [[6.2, 5.4, 1.0], [8.8, 6.2, 1.0], [11.4, 6.6, 1.0]] {
        parts.push(horn(
            cfg,
            &[
                v(x, y, LAVA - 0.5),
                v(x + 0.6 * d, y - 0.4, LAVA + 2.2),
                v(x + 2.0 * d, y - 0.9, LAVA + 3.9),
                v(x + 3.8 * d, y - 1.2, LAVA + 4.6),
            ],
            0.95,
            cfg.pick(0.42, 0.55),
            0,
            12,
            1.0,
        ));
    }
    let base = &union(&parts) ^ &bx(-3.0 * G / 2.0, 3.0 * G / 2.0, -G / 2.0, G / 2.0, 0.0, 99.0);
    Ok(Built { pieces: vec![("base", base), ("deck", bridge_deck(cfg))], info: Vec::new() })
}

/// East abutment: a seat for the deck, four steps down to the ground, horned cheeks.
fn abutment(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let zs = DZ - DT;
    let (x0, x1) = (XD + 0.25, 37.6);
    let n = 4;
    let (run, rise) = ((x1 - x0) / n as f64, (DZ - PH) / n as f64);
    let mut m = vec![bx(XA, x0 + 0.3, -YE + 0.5, YE - 0.5, 0.5, zs)];
    for i in 0..n {
        let (a, z) = (x0 + i as f64 * run, DZ - i as f64 * rise);
        m.push(bx(x0 - 0.1, a + run, -YE + 0.5, YE - 0.5, 0.5, z - 0.45));
        let mut y = -CW + 0.1;
        // slabs across the tread
        while y < CW - 0.2 {
            let w = if CW - y > 8.0 { rng.uniform(3.4, 6.0) } else { CW - 0.1 - y };
            m.push(bx(a + 0.02, a + run - 0.2, y, y + w - cfg.pick(0.4, 0.6), z - 1.0, z - rng.uniform(0.0, 0.18)));
            y += w;
        }
        // worn nosing
        m.push(bx(a + run - 0.7, a + run, -CW, CW, z - rise, z - 0.1));
    }
    // cheeks along the steps, ending in a horned post
    for s in [-1.0, 1.0] {
        m.push(hull_points(&{
            let mut list = Vec::new();
            for y in [s * CW, s * (YE - 0.5)] {
                for [x, z] in [[x0, 1.0], [x1, 1.0], [x0, DZ + 1.6], [x0 + 1.2, DZ + 1.6], [x1, PH + 2.6]] {
                    list.push(v(x, y, z));
                }
            }
            list
        }));
        let ph = PH + 6.0;
        m.push(bx(x1 - 2.6, x1, minmax(s * CW, s * YE)[0], minmax(s * CW, s * YE)[1], 1.0, ph));
        m.push(horn(
            cfg,
            &[
                v(x1 - 1.3, s * (CW + 1.1), ph - 0.6),
                v(x1 - 0.9, s * (CW + 1.15), ph + 2.4),
                v(x1 - 1.6, s * (CW + 1.1), ph + 4.6),
                v(x1 - 3.0, s * (CW + 1.0), ph + 6.4),
            ],
            1.1,
            cfg.pick(0.4, 0.55),
            3,
            14,
            1.0,
        ));
        let side = basalt_face(cfg, x1 - 2.7 - XA, PH - 0.3, DZ + 3.0, rng, [2.8, 4.4], [6.0, 13.0], [0.12, 0.45], &[])
            .translate((XA + x1 - 2.7) / 2.0, -YE + 0.5, 0.0);
        let side = &side
            ^ &hull_points(&{
                let mut list = Vec::new();
                for y in [-20.0, 0.0] {
                    for [x, z] in
                        [[XA, 0.0], [x1, 0.0], [XA, zs], [x0, zs], [x0 + 0.01, DZ + 1.2], [x0 + 1.2, DZ + 1.2], [x1, PH + 2.3]]
                    {
                        list.push(v(x, y, z));
                    }
                }
                list
            });
        let side = &side ^ &(&bx(XA, x0, -20.0, 0.0, 0.0, zs) + &bx(x0, x1, -20.0, 0.0, 0.0, 40.0));
        m.push(if s < 0.0 { side.clone() } else { side.mirror([0.0, 1.0, 0.0]) });
    }
    m.push(
        turn(
            &basalt_face(cfg, 2.0 * YE - 1.4, 0.8, zs - 0.3, rng, [2.4, 3.6], [2.4, 5.0], [0.2, 0.9], &[])
                .translate(0.0, -0.0, 0.0),
            0.0,
            0.0,
            -90.0,
        )
        .translate(XA, 0.0, 0.0),
    );
    for [y, k, h] in [[-9.6, 5.0, 5.6], [-2.0, 4.0, 3.4], [7.2, 6.0, 4.8]] {
        m.push(columns(XA - 1.2, y, LAVA, rng, k, h, 1.25));
    }
    for [x, y] in PINS.iter().copied() {
        if x > 0.0 {
            m.push(cone(x, y, zs - 0.3, 1.5, 1.25, 1.4, 24));
        }
    }
    union(&m)
}

/// Horned portal across the deck at the origin (faces to -x and +x; built along Y after a turn).
fn pylon(cfg: &Cfg) -> Manifold {
    let top = DZ + 37.0;
    let d_ = 2.5;
    let prof = vec![
        [-YE, DZ - DT],
        [YE, DZ - DT],
        [YE, DZ + 29.0],
        [YE - 1.0, DZ + 31.0],
        [YE - 1.0, DZ + 33.0],
        [5.2, top],
        [3.4, top + 2.4],
        [-3.4, top + 2.4],
        [-5.2, top],
        [-YE + 1.0, DZ + 33.0],
        [-YE + 1.0, DZ + 31.0],
        [-YE, DZ + 29.0],
    ];
    let pf = section(&ccw(&prof));
    let slab =
        |cs: &CrossSection, y0: f64, y1: f64| Manifold::extrude(cs, y1 - y0).rotate(90.0, 0.0, 0.0).translate(0.0, y1, 0.0);
    let m = vec![slab(&pf, -d_ + 0.7, d_ - 0.7), slab(&(&pf ^ &rect(-YE, YE, 0.0, DZ + 6.0)), -d_, d_)];
    let arch = pointed_shape(cfg, 0.0, DZ, 2.0 * CW, 33.0, -9.0, 9.0, 0.0, None);
    let ringy = vec![&pointed_shape(cfg, 0.0, DZ - 0.3, 2.0 * CW, 33.3, -d_, d_, 1.3, None) ^ &bx(-YE, YE, -9.0, 9.0, 0.0, 99.0)];
    let m = vec![diff(&union(&[m, ringy].concat()), &[arch.clone()])];
    let mut out: Vec<Manifold> = Vec::new();
    for q in [0.0, 180.0] {
        let mut f: Vec<Manifold> = Vec::new();
        // fangs under the arch
        for [t, l] in [[14.0_f64, 3.0], [26.0, 4.4], [38.0, 6.0], [49.0, 4.2]] {
            let zsp = DZ + 33.0 - 2.0 * CW * 3.0_f64.sqrt() / 2.0;
            let (x, z) = (-CW + 2.0 * CW * t.to_radians().cos(), zsp + 2.0 * CW * t.to_radians().sin());
            if q == 0.0 {
                for s in [-1.0, 1.0] {
                    f.push(fang(cfg, s * (x + 0.4), 0.0, z + 0.6, l, cfg.pick(1.15, 1.25), [-s * 0.6, 0.0], false));
                }
            }
        }
        f.push(mark(cfg, 2, 2.9, -d_ + 0.1, -d_ + 1.2, true, None).translate(0.0, 0.0, DZ + 36.2));
        // iron straps with rivets up the legs
        for s in [-1.0, 1.0] {
            for z in [DZ + 8.5, DZ + 15.5, DZ + 22.5] {
                f.push(if z < DZ + 16.0 {
                    bx(minmax(s * (CW + 0.01), s * YE)[0], minmax(s * (CW + 0.01), s * YE)[1], -d_ + 0.1, 0.0, z, z + 1.5)
                } else {
                    hull_points(&{
                        let mut list = Vec::new();
                        for x_ in [CW + 0.3, YE] {
                            for y_ in [-d_ + 0.1, 0.0] {
                                for z_ in [z, z + 1.5] {
                                    list.push(v(s * x_, y_, z_));
                                }
                            }
                        }
                        list
                    })
                });
                f.push(ball(cfg, s * (YE - 1.0), -d_ + 0.15, z + 0.75, 0.55, [1.0, 1.0, 1.0], 12));
            }
        }
        let f = &diff(&union(&f), &[arch.clone()]) + &union(&(if q == 0.0 { f[..8].to_vec() } else { Vec::new() }));
        out.push(f.rotate(0.0, 0.0, q));
    }
    // the great horns, and a spur below each
    for s in [-1.0, 1.0] {
        out.push(horn(
            cfg,
            &[
                v(s * 9.0, 0.0, DZ + 32.0),
                v(s * 10.2, 0.0, DZ + 36.5),
                v(s * 10.6, 0.0, DZ + 41.5),
                v(s * 9.6, 0.0, DZ + 46.5),
                v(s * 6.8, 0.0, DZ + 51.0),
            ],
            2.0,
            cfg.pick(0.45, 0.6),
            cfg.choose(4, 0),
            20,
            1.0,
        ));
        out.push(horn(
            cfg,
            &[v(s * 5.0, 0.0, top - 0.8), v(s * 5.7, 0.0, top + 2.4), v(s * 5.4, 0.0, top + 5.2), v(s * 4.4, 0.0, top + 7.4)],
            1.3,
            cfg.pick(0.42, 0.55),
            0,
            14,
            1.0,
        ));
    }
    out.push(horned_skull(cfg, 0.0, 0.0, top + 2.0, 2.3, 0.0, true));
    // outer sides of the legs: sunk panels with a mark, and masonry joints on the faces above the arch
    let g = cfg.pick(0.4, 0.6);
    let mut cut: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let lozenge = |z: f64| {
            hull_points(&{
                let mut list = Vec::new();
                for [y, f] in [[-0.5, 0.45], [0.3, 1.0]] {
                    for [x, v_] in [[-1.5 * f, 0.0], [1.5 * f, 0.0], [0.0, -2.4 * f], [0.0, 2.4 * f]] {
                        list.push(v(x, y, z + v_));
                    }
                }
                list
            })
        };
        let mut side =
            cfg.choose(vec![5.4, 19.4], vec![5.4, 12.4, 19.4, 26.0]).into_iter().map(|z| lozenge(DZ + z)).collect::<Vec<_>>();
        if !cfg.fdm {
            // strokes and sizes that leave no sliver between them or at the edges of the 3.6 mm wide face
            for (k, r, z) in [(3, 1.75, 12.4), (1, 1.25, 26.0)] {
                side.push(mark(cfg, k, r, -0.5, 1.0, false, Some(0.45)).translate(0.0, 0.0, DZ + z));
            }
        }
        for z in [DZ + 1.6, DZ + 8.8, DZ + 15.8, DZ + 22.8, DZ + 28.8] {
            side.push(bx(-9.0, 9.0, -0.45, 1.0, z, z + g));
        }
        cut.push(turn(&union(&side).mirror([0.0, 1.0, 0.0]).translate(0.0, -YE, 0.0), 0.0, 0.0, 90.0 * s));
        for q in [-1.0, 1.0] {
            let f = {
                let mut list = Vec::new();
                for e in [0.0] {
                    for y in [d_ - 0.7 - 0.4] {
                        for [x0, z0, x1, z1] in [[6.6, DZ + 29.0, 8.0, DZ + 35.4]] {
                            list.push(hull_points(&vec![
                                v(s * (x0 + e), q * y, z0 + 0.0),
                                v(s * (x0 + e + g), q * y, z0),
                                v(s * (x1 + e), q * y, z1),
                                v(s * (x1 + e + g), q * y, z1),
                                v(s * (x0 + e), q * 9.0, z0),
                                v(s * (x0 + e + g), q * 9.0, z0),
                                v(s * (x1 + e), q * 9.0, z1),
                                v(s * (x1 + e + g), q * 9.0, z1),
                            ]));
                        }
                    }
                }
                list
            };
            cut.extend(f);
        }
    }
    diff(&union(&[m, out].concat()), &cut).rotate(0.0, 0.0, 90.0)
}

fn bridge_deck(cfg: &Cfg) -> Manifold {
    let zb = DZ - DT;
    let g = 0.3;
    let mut m = vec![
        bx(-XD, XD, -CW - 0.6, CW + 0.6, zb, DZ - 0.45),
        bx(-XD, XD, -YE, -CW, zb, DZ + 1.2),
        bx(-XD, XD, CW, YE, zb, DZ + 1.2),
    ];
    let mut cut: Vec<Manifold> = Vec::new();
    let xs = linspace(-XD, XD, 12).collect::<Vec<_>>();
    // tread plates, every second one an open grate
    for (i, (a, b)) in xs.windows(2).map(|w| (w[0], w[1])).enumerate() {
        m.push(bx(
            a + (if i == 0 { 0.0 } else { g / 2.0 }),
            b - (if i == 10 { 0.0 } else { g / 2.0 }),
            -CW - 0.1,
            CW + 0.1,
            zb + 1.0,
            DZ,
        ));
        if i % 2 != 0 && (1 < i && i < 9) {
            let n = 7;
            let p = 17.6 / n as f64;
            let w = p - cfg.pick(1.1, 1.3);
            for k in 0..n {
                cut.push(bx(
                    a + cfg.pick(0.95, 1.35),
                    b - cfg.pick(0.95, 1.35),
                    -8.8 + p * (k as f64 + 0.5) - w / 2.0,
                    -8.8 + p * (k as f64 + 0.5) + w / 2.0,
                    0.0,
                    40.0,
                ));
            }
        } else {
            // checker studs, low enough for a base to stand on
            for (ix, x) in linspace(a + 1.2, b - 1.2, 3).enumerate() {
                for y in arange(-8.6 + 1.1 * modulo(ix as f64, 2.0), 9.0, 2.45) {
                    m.push(hull_points(&{
                        let mut list = Vec::new();
                        for [z, r] in [[DZ - 0.2, 0.62], [DZ + 0.22, 0.3]] {
                            for [dx, dy] in [[r * 1.6, 0.0], [-r * 1.6, 0.0], [0.0, r], [0.0, -r]] {
                                list.push(v(x + dx, y + dy, z));
                            }
                        }
                        list
                    }));
                }
            }
        }
    }
    let m = diff(&union(&m), &cut);
    let py = pylon(cfg);
    // skulls look outward
    let mut m = [
        vec![m],
        [-1.0, 1.0]
            .into_iter()
            .map(|s| py.rotate(0.0, 0.0, if s > 0.0 { 0.0 } else { 180.0 }).translate(s * XP, 0.0, 0.0))
            .collect::<Vec<_>>(),
    ]
    .concat();
    // main chains from the pylons, hangers, a lower guard chain, fascia with rivets and marks
    let yc = CW + 1.1;
    let (xt, zt, zm) = (XP - 1.6, DZ + 28.5, DZ + 11.0);
    let sag = zt - zm;
    let r = cfg.pick(0.62, 0.8);
    let zc = |x: f64| zm + sag * (x / xt).powi(2);
    let hx = vec![-15.6, -10.4, -5.2, 0.0, 5.2, 10.4, 15.6];
    let nodes = [vec![-xt], hx.clone(), vec![xt]].concat();
    for s in [-1.0, 1.0] {
        let y = s * yc;
        for (a, b) in nodes.windows(2).map(|w| (w[0], w[1])) {
            m.push(iron_chain(cfg, v(a, y, zc(a)), v(b, y, zc(b)), 0.15, Some(cfg.pick(1.45, 0.94))));
        }
        for (_, x) in hx.iter().copied().enumerate() {
            m.extend([
                cyl(x, y, DZ + 0.6, r, zc(x) - DZ - 0.4, 14),
                ball(cfg, x, y, zc(x), 1.15, [1.0, 1.0, 1.0], 16),
                cone(x, y, DZ + 1.0, 1.15, r + 0.1, 1.3, 16),
                ball(cfg, x, y, DZ + 6.0, r + 0.45, [1.0, 1.0, 1.0], 14),
            ]);
        }
        for (a, b) in [vec![-XP + 2.0], hx.clone()].concat().into_iter().zip([hx.clone(), vec![XP - 2.0]].concat()) {
            m.push(iron_chain(cfg, v(a, y, DZ + 6.0), v(b, y, DZ + 6.0), 0.9, Some(cfg.pick(1.4, 0.94))));
        }
        for x in [-13.0, -7.8, -2.6, 2.6, 7.8, 13.0] {
            m.push(horn(
                cfg,
                &[v(x, y, DZ + 1.0), v(x, y, DZ + 2.4), v(x + 0.15, y, DZ + 4.2)],
                0.95,
                cfg.pick(0.4, 0.55),
                0,
                12,
                1.0,
            ));
        }
        let mut fas = if cfg.fdm {
            Vec::new()
        } else {
            vec![bx(-XD, XD, -YE - 0.15, -YE + 0.2, zb, zb + 1.2), bx(-XD, XD, -YE - 0.15, -YE + 0.2, DZ, DZ + 1.2)]
        };
        for x in linspace(-26.0, 26.0, 27) {
            fas.push(ball(cfg, x, -YE, zb + 2.2, 0.55, [1.0, 0.35, 1.0], 12));
        }
        let fas = &union(&fas) ^ &bx(-XD, XD, -G / 2.0 + 0.03, 0.0, 0.0, 99.0);
        m.push(if s < 0.0 { fas.clone() } else { fas.mirror([0.0, 1.0, 0.0]) });
    }
    let m = diff(&union(&m), &PINS.iter().copied().map(|[x, y]| cyl(x, y, zb - 1.0, 1.75, 2.55, 24)).collect::<Vec<_>>());
    &m ^ &bx(-XD, XD, -G / 2.0 + 0.02, G / 2.0 - 0.02, zb, 200.0)
}
