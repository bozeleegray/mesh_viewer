//! Legion Barracks (#243), 3x2. Pieces: base, roof. The plan is symmetric about x = 0.
use crate::geom::{linspace, v};
use crate::kits::infernal::{
    brazier, extrude, glaive, glyph, horn, horned_mask, horned_parapet, horned_skull, inner, life_shield, mark, outer, pave,
    rack, rect, ring_bolt, shell, tip, torch, PH,
};
use crate::kits::underdark::{ball, frustum, inset, lathe, seat_plate, turn};
use crate::kits::village::{bx, cyl, cyl_x, cyl_y, cylinder, diff, hull, hull_points, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::JoinType;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(243);
    let zw = 46.0;
    let r = [-35.0, 35.0, -22.3, 22.3];
    // (-32, 32, -19.3, 19.3)
    let inn = inset(r, 3.0);
    let lim = bx(-37.9, 37.9, -25.2, 25.2, 0.0, 200.0);
    let wins = {
        let mut list = Vec::new();
        for (f, u_) in [("front", 28.4), ("back", 23.0), ("left", 10.0), ("right", 10.0)] {
            for s in [-1.0, 1.0] {
                list.push((f, s * u_, 21.0, 4.0, 13.0));
            }
        }
        list
    };
    let spot = |u_: f64, z: f64, q: f64| cyl_y(u_, z, q, -9.0, 9.0, 24);
    let clear = vec![
        (
            "front",
            [
                [-1.0, 1.0].into_iter().map(|s| bx(s * 18.4 - 4.4, s * 18.4 + 4.4, -9.0, 9.0, 5.0, 33.0)).collect::<Vec<_>>(),
                [-1.0, 1.0].into_iter().map(|s| spot(s * 28.4, 10.2, 4.4)).collect::<Vec<_>>(),
            ]
            .concat(),
        ),
        (
            "back",
            [
                vec![spot(0.0, 26.0, 8.0)],
                [-23.0, -8.2, 0.0, 8.2, 23.0].into_iter().map(|q| spot(q, 9.6, 4.4)).collect::<Vec<_>>(),
            ]
            .concat(),
        ),
        ("left", [-1.0, 1.0].into_iter().map(|s| spot(s * 10.0, 10.0, 4.4)).collect::<Vec<_>>()),
        ("right", [-1.0, 1.0].into_iter().map(|s| spot(s * 10.0, 10.0, 4.4)).collect::<Vec<_>>()),
    ];
    let claws = [
        {
            let mut list = Vec::new();
            for (f, u_, h) in
                [("front", 12.9, 38.0), ("back", 14.2, 38.0), ("back", 31.4, 38.0), ("left", 18.6, 38.0), ("right", 18.6, 38.0)]
            {
                for s in [-1.0, 1.0] {
                    list.push((f, s * u_, h));
                }
            }
            list
        },
        vec![("left", 0.0, 38.0), ("right", 0.0, 38.0)],
    ]
    .concat();
    let [m, mut cut, mut ins] =
        shell(cfg, r, zw, &mut rng, [0.0, 16.0, 33.0], &wins, &[], &clear, &claws, 1.0, [37.9, 25.2], 0x81d36d833389eb75d880e);
    let mut add = vec![outer(
        &union(
            &[
                [-1.0, 1.0]
                    .into_iter()
                    .map(|s| standard(cfg, 35.0, 7.6, 1, 0.0).translate(s * 18.4, 0.0, PH))
                    .collect::<Vec<_>>(),
                [-1.0, 1.0].into_iter().map(|s| life_shield(cfg, s * 28.4, 10.2, 0, 3.4)).collect::<Vec<_>>(),
            ]
            .concat(),
        ),
        "front",
        r,
    )];
    add.push(outer(
        &union(
            &[
                vec![crest(cfg, 6.4, 26.0)],
                [(-23.0, 0), (-8.2, 2), (0.0, 1), (8.2, 2), (23.0, 0)]
                    .into_iter()
                    .map(|(q, k)| life_shield(cfg, q, 9.6, k, 3.4))
                    .collect::<Vec<_>>(),
            ]
            .concat(),
        ),
        "back",
        r,
    ));
    for f in ["left", "right"] {
        add.push(outer(
            &union(&[-1.0, 1.0].into_iter().map(|s| life_shield(cfg, s * 10.0, 10.0, 2, 3.4)).collect::<Vec<_>>()),
            f,
            r,
        ));
    }
    ins.push(outer(&horned_mask(cfg, 0.62).translate(0.0, -1.4, PH + 34.6), "front", r));
    // six bunks, their heads on the side walls
    for f in ["left", "right"] {
        for (_, y) in [-13.6, 0.0, 13.6].into_iter().enumerate() {
            let u_ = if f == "left" { y } else { -y };
            ins.push(inner(&bunk(cfg, 1).translate(u_, 0.0, PH), f, inn));
        }
        ins.push(inner(
            &union(
                &[
                    vec![torch(cfg, PH + 25.0)],
                    [-1.0, 1.0]
                        .into_iter()
                        .map(|s| life_shield(cfg, s * 17.0, PH + 27.6, 2, cfg.pick(2.1, 2.2)))
                        .collect::<Vec<_>>(),
                ]
                .concat(),
            ),
            f,
            inn,
        ));
        for (u_, k) in [(-10.0, 1), (0.0, 3), (10.0, 5)] {
            if u_ == 0.0 {
                ins.push(inner(
                    &union(&[
                        bx(-1.9, 1.9, -0.9, 0.4, -2.0, 2.0),
                        glyph(cfg, k, 2.4, 2.8, -1.7, -0.6, Some(cfg.pick(0.7, 1.05))).translate(0.0, 0.0, -1.4),
                    ])
                    .translate(u_, 0.0, PH + 33.4),
                    f,
                    inn,
                ));
            }
        }
    }
    // back wall: the standard between two polearm racks, shields in a row above and beside them
    ins.push(inner(&standard(cfg, 38.0, 9.6, 1, 0.0).translate(0.0, 0.0, PH), "back", inn));
    for s in [-1.0, 1.0] {
        ins.push(inner(&rack(cfg, s * 9.6, 0.0, PH, 6.8, cfg.choose(3, 2), 23.0), "back", inn));
    }
    let row = {
        let mut list = Vec::new();
        for s in [-1.0, 1.0] {
            for (u_, k) in [(16.4, 0), (29.6, 2)] {
                list.push([s * u_, k as f64]);
            }
        }
        list
    };
    ins.push(inner(
        &union(
            &[
                row.iter()
                    .copied()
                    .map(|[u_, k]| life_shield(cfg, u_, PH + 23.0, k as usize, cfg.pick(2.7, 2.8)))
                    .collect::<Vec<_>>(),
                [-1.0, 1.0].into_iter().map(|s| life_shield(cfg, s * 9.6, PH + 30.6, 1, 3.0)).collect::<Vec<_>>(),
                {
                    let mut list = Vec::new();
                    for s in [-1.0, 1.0] {
                        for (u_, k) in [(17.6, 2), (23.0, 1), (28.4, 0)] {
                            list.push(life_shield(cfg, s * u_, PH + 13.8, k, 2.6));
                        }
                    }
                    list
                },
            ]
            .concat(),
        ),
        "back",
        inn,
    ));
    // front wall: torches beside the door, shield rows over the front bunks
    ins.push(inner(
        &union(
            &[
                [-1.0, 1.0].into_iter().map(|s| torch(cfg, PH + 21.0).translate(s * 12.6, 0.0, 0.0)).collect::<Vec<_>>(),
                {
                    let mut list = Vec::new();
                    for s in [-1.0, 1.0] {
                        for (u_, z, k) in [(17.6, PH + 13.8, 0), (23.2, PH + 13.8, 1), (28.8, PH + 13.8, 2)] {
                            list.push(life_shield(cfg, s * u_, z, k, 2.6));
                        }
                    }
                    list
                },
                [-1.0, 1.0].into_iter().map(|s| life_shield(cfg, s * 19.8, PH + 24.6, 1, 3.4)).collect::<Vec<_>>(),
            ]
            .concat(),
        ),
        "front",
        inn,
    ));
    // the mark of the legion cut into the floor
    cut.push(lie(&mark(cfg, 1, 7.6, -1.0, 0.55, true, Some(1.3))).translate(0.0, -2.0, PH));
    let base = &union(&[vec![diff(&union(&[m, add].concat()), &cut)], ins].concat()) ^ &lim;
    // roof: a walk behind horned battlements; it seats in the 45-degree wall head like the hipped roofs of the set
    let (zr, e) = (zw + 4.2, 1.6);
    let o = inset(r, -e);
    let walk = rect(o[0] + 2.7, o[1] - 2.7, o[2] + 2.7, o[3] - 2.7);
    let hatch = rect(-6.4, 6.4, 7.4, 18.0);
    let fl = vec![
        seat_plate(inn, zw, 1.7),
        frustum(&r, zr - 1.4 - e, &o, zr - 1.4),
        bx(r[0], r[1], r[2], r[3], zw, zr - 0.45),
        pave(cfg, &(&walk - &hatch.offset(0.4, JoinType::Round, 2.0, 0)), zr, &mut rng, 5.5, 0.25),
    ];
    let mut fl = vec![diff(&union(&fl), &[lie(&mark(cfg, 1, 9.0, -2.0, 0.5, true, Some(1.6))).translate(0.0, -6.4, zr)])];
    let lo = bx(-99.0, 99.0, -99.0, 99.0, zw, 200.0);
    let par = |l: f64, y: f64, n: i64| &horned_parapet(cfg, -l, l, -y, zr, n, 2.4, 3.0, 1.4, e, 5.0, 4.4) ^ &lo;
    for a in [0.0, 180.0] {
        fl.push(turn(&par(o[1], r[3], 9), 0.0, 0.0, a));
    }
    for a in [90.0, -90.0] {
        fl.push(turn(&par(o[3], r[1], 5), 0.0, 0.0, a));
    }
    // hatch: plank door with straps, hinges and a ring
    fl.push(&extrude(&hatch, zr - 0.6, zr + 0.8) - &extrude(&hatch.offset(-1.4, JoinType::Round, 2.0, 0), zr + 0.2, zr + 9.0));
    for i in 0..4 {
        fl.push(bx(-4.9 + 2.45 * i as f64 + 0.17, -4.9 + 2.45 * (i as f64 + 1.0) - 0.17, 8.9, 16.5, zr - 0.6, zr + 0.75));
    }
    for y in [10.0, 14.2] {
        fl.push(bx(-4.9, 4.9, y, y + 1.3, zr, zr + 1.2));
    }
    for y in [10.0, 14.2] {
        for q in [-3.6, 0.0, 3.6] {
            fl.push(ball(cfg, q, y + 0.65, zr + 1.2, 0.6, [1.0, 1.0, 1.0], 10));
        }
    }
    for y in [10.0, 14.2] {
        fl.push(cyl_x(y + 0.65, zr + 0.9, 0.9, -7.0, -4.6, 14));
    }
    fl.push(lie(&ring_bolt(cfg, 0.0, 0.0, 0.0, 1.5)).translate(2.6, 13.8, zr + 0.75));
    for i in [-1.0, 1.0] {
        for j in [-1.0, 1.0] {
            fl.push(brazier(cfg, i * 31.4, j * 18.7, zr - 0.1, &mut rng, 7.0, 2.6, 5.6));
        }
    }
    // letters on both sides of the breast wall, a skull on each corner
    let (g, lw) = (cfg.pick(2.5, 2.9), cfg.pick(0.7, 1.05));
    for (a, n, u_, y) in [(0.0, 13, o[1] - 3.4, o[3]), (90.0, 7, o[3] - 3.4, o[1])] {
        for q in [0.0, 180.0] {
            for (i, x) in linspace(-u_, u_, n).enumerate() {
                fl.push(turn(
                    &union(&[
                        glyph(cfg, (3.0 * i as f64 + f64::floor(a / 45.0)) as usize, g, g, -0.7, 0.3, Some(lw)).translate(
                            x,
                            -y,
                            zr + 2.8 - g,
                        ),
                        if i < n - 1 {
                            ball(cfg, x + u_ / (n as f64 - 1.0), -y, zr + 1.4, 0.7, [1.0, 1.0, 1.0], 10)
                        } else {
                            Manifold::empty()
                        },
                    ]),
                    0.0,
                    0.0,
                    a + q,
                ));
            }
            for (i, x) in linspace(-u_ * 0.78, u_ * 0.78, n - 3).enumerate() {
                fl.push(turn(
                    &glyph(cfg, 3 * i + 2, g, g, -0.7, 0.3, Some(lw)).translate(x, y - 2.4, zr + 2.9 - g),
                    0.0,
                    0.0,
                    a + q,
                ));
            }
        }
    }
    for i in [-1.0, 1.0] {
        for j in [-1.0, 1.0] {
            fl.push(horned_skull(
                cfg,
                i * (o[1] - 1.5),
                j * (o[3] - 1.5),
                zr + 2.6,
                cfg.pick(1.5, 1.6),
                i.atan2(-j).to_degrees(),
                true,
            ));
        }
    }
    let roof = &union(&fl) ^ &lim;
    Ok(Built { pieces: vec![("base", base), ("roof", roof)], info: Vec::new() })
}

/// Legion standard on a face (face-local), foot at z = 0: pole with a horned skull, crossbar with claw ends, a two-tailed
/// banner with a border, mark k, a row of letters and three tassels.
fn standard(cfg: &Cfg, h: f64, w: f64, k: usize, y: f64) -> Manifold {
    // crossbar
    let zb = h - 6.4;
    // tips of the tails
    let zl = (zb - 22.0).max(3.5);
    let a = w / 2.0;
    let mut m = vec![
        cyl(0.0, y - 1.5, -0.3, 0.8, h - 4.6, 14),
        cyl_x(y - 1.5, zb, 0.85, -a - 1.4, a + 1.4, 14),
        bx(-0.8, 0.8, y - 1.5, 0.4, 0.0, h - 5.4),
    ];
    for s in [-1.0, 1.0] {
        m.push(horn(
            cfg,
            &[v(s * (a + 1.0), y - 1.5, zb), v(s * (a + 2.2), y - 1.5, zb + 0.6), v(s * (a + 1.8), y - 1.5, zb + 3.2)],
            0.95,
            tip(cfg),
            0,
            12,
            1.0,
        ));
    }
    let cloth = |q: f64, y0: f64, y1: f64| {
        union(
            &[-1.0, 1.0]
                .into_iter()
                .map(|s| {
                    hull_points(
                        &[
                            {
                                let mut list = Vec::new();
                                for i in [0.0, s] {
                                    for b in [y0, y1] {
                                        for c in [zb, zl + 4.4 + q] {
                                            list.push(v(i * (a - q), b, c));
                                        }
                                    }
                                }
                                list
                            },
                            {
                                let mut list = Vec::new();
                                for b in [y0, y1] {
                                    for [i, c] in [[s * (a - q), zl + 4.4], [s * a * 0.55, zl + q * 1.6]] {
                                        list.push(v(i, b, c));
                                    }
                                }
                                list
                            },
                        ]
                        .concat(),
                    )
                })
                .collect::<Vec<_>>(),
        )
    };
    let e = cfg.pick(0.8, 1.1);
    m.extend([cloth(0.0, y - 2.3, 0.3), &cloth(0.0, y - 2.9, y - 2.0) - &cloth(e, y - 5.0, y + 1.0).translate(0.0, 0.0, -0.01)]);
    m.push(mark(cfg, k, a * 0.66, y - 3.1, y - 2.0, true, None).translate(0.0, 0.0, zb - 2.0 - a * 0.72));
    let g = cfg.pick(2.2, 2.7);
    let n = if w >= 9.0 { 3 } else { 2 };
    for i in 0..n {
        m.push(glyph(cfg, (2 + 3 * i) as usize, g, g, y - 2.9, y - 2.0, Some(cfg.pick(0.65, 1.0))).translate(
            (i as f64 - (n as f64 - 1.0) / 2.0) * (g + 0.45),
            0.0,
            zb - 4.4 - a * 1.4 - g,
        ));
    }
    for s in [-1.0, 1.0] {
        m.push(ball(cfg, s * a * 0.55, y - 1.7, zl + 0.2, 0.95, [0.9, 0.9, 1.3], 12));
    }
    m.extend([
        horned_skull(cfg, 0.0, y - 1.3, h - 6.0, 1.75, 0.0, true),
        lathe(cfg, &[[0.0, -0.3], [1.8, -0.3], [1.8, 0.8], [1.1, 1.6], [0.0, 1.6]], 0.0, y - 1.5, 0.0, 20),
    ]);
    union(&m)
}

/// Arms of the legion on a face: an octagonal iron plate with the trident over two crossed glaives.
fn crest(cfg: &Cfg, r: f64, z: f64) -> Manifold {
    let o = |q: f64, y0: f64, y1: f64| {
        cylinder(y1 - y0, q, q, 8).rotate(0.0, 0.0, 22.5).rotate(-90.0, 0.0, 0.0).translate(0.0, y0, z)
    };
    let l = 3.5 * r;
    let mut m = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            glaive(cfg, l, s * 38.0, s).translate(
                -s * l * 0.5 * 38.0_f64.to_radians().sin(),
                0.0,
                z - l * 0.5 * 38.0_f64.to_radians().cos(),
            )
        })
        .collect::<Vec<_>>();
    m.extend([o(r + 1.0, -1.4, 0.4), o(r, -2.0, 0.4), mark(cfg, 1, r * 0.82, -2.8, -1.6, true, None).translate(0.0, 0.0, z)]);
    for i in 0..8 {
        m.push(ball(
            cfg,
            r * 1.02 * (45.0 * i as f64 + 22.5).to_radians().cos(),
            -1.4,
            z + r * 1.02 * (45.0 * i as f64 + 22.5).to_radians().sin(),
            0.7,
            [1.0, 1.0, 1.0],
            10,
        ));
    }
    union(&m)
}

fn lie(m: &Manifold) -> Manifold {
    // face-local relief laid on its back: (x, 0, z) -> (x, z, 0), relief up
    m.rotate(-90.0, 0.0, 0.0)
}

/// Bunk 9.4 x 18.6 mm, its head against a wall (face-local, foot at z = 0): stone frame with arched lockers in its sides,
/// clawed corner posts, straw mattress, rolled pillow, a blanket with mark k tucked over the foot, a horned headboard.
fn bunk(cfg: &Cfg, k: usize) -> Manifold {
    let (w, l, h) = (4.7, 18.6, 5.6);
    let m = vec![bx(-w + 0.4, w - 0.4, -l + 0.5, 0.3, -0.3, h)];
    let mut m = vec![diff(&m[0], &{
        let mut list = Vec::new();
        for s in [-1.0, 1.0] {
            for q in [-4.4, 1.6] {
                list.push(hull_points(&{
                    let mut list = Vec::new();
                    for x in [s * (w - 1.7), s * (w + 1.0)] {
                        for [a, z] in [[-2.2, 0.9], [2.2, 0.9], [2.2, 2.6], [-2.2, 2.6], [0.0, 4.6]] {
                            list.push(v(x, -l / 2.0 + q + a, z));
                        }
                    }
                    list
                }));
            }
        }
        list
    })];
    m.extend([bx(-w, w, -l, 0.3, h - 1.0, h + 0.6), bx(-w, w, -l, 0.3, -0.3, 0.7)]);
    // posts at the foot
    for s in [-1.0, 1.0] {
        m.extend([
            cyl(s * (w - 0.9), -l + 0.9, -0.3, 1.0, h + 3.0, 14),
            horn(
                cfg,
                &[v(s * (w - 0.9), -l + 0.9, h + 2.2), v(s * (w - 0.7), -l + 0.6, h + 3.8), v(s * (w - 1.3), -l + 1.0, h + 5.4)],
                1.0,
                tip(cfg),
                0,
                12,
                1.0,
            ),
        ]);
        m.push(ball(cfg, s * (w - 0.8), -l + 0.7, 0.4, 1.15, [1.0, 1.0, 0.8], 12));
    }
    m.push(bx(-w + 0.9, w - 0.9, -l + 0.2, -l + 1.5, h, h + 2.4));
    for q in [-1.9, 0.0, 1.9] {
        m.push(ball(cfg, q, -l + 0.2, h + 1.4, 0.62, [1.0, 1.0, 1.0], 10));
    }
    // mattress, pillow, blanket
    let x = w - 0.8;
    m.push(hull_points(&{
        let mut list = Vec::new();
        for s in [-1.0, 1.0] {
            for y in [-l + 1.2, -0.6] {
                for [a, z] in [[0.0, h], [0.0, h + 1.3], [0.6, h + 1.9]] {
                    list.push(v(s * (x - a), y, z));
                }
            }
        }
        list
    }));
    m.extend([
        hull(
            &[-1.0, 1.0]
                .into_iter()
                .map(|s| ball(cfg, s * (x - 1.3), -3.2, h + 2.4, 1.25, [1.0, 1.25, 0.9], 16))
                .collect::<Vec<_>>(),
        ),
        cyl_x(-3.2, h + 2.4, 1.5, -0.5, 0.5, 16),
    ]);
    let yb = -7.0;
    m.push(hull_points(&{
        let mut list = Vec::new();
        for s in [-1.0, 1.0] {
            for y in [-l + 1.3, yb] {
                for [a, z] in [[0.0, h], [0.0, h + 1.8], [0.7, h + 2.5]] {
                    list.push(v(s * (x + 0.3 - a), y, z));
                }
            }
        }
        list
    }));
    m.push(hull(
        &[-1.0, 1.0].into_iter().map(|s| ball(cfg, s * (x - 0.6), yb, h + 2.1, 0.95, [1.0, 1.2, 0.9], 14)).collect::<Vec<_>>(),
    ));
    m.push(lie(&mark(cfg, k, 2.7, -0.75, 0.3, true, None)).translate(0.0, -12.6, h + 2.5));
    // headboard
    m.extend([
        hull_points(&{
            let mut list = Vec::new();
            for s in [-1.0, 1.0] {
                for y in [-1.3, 0.3] {
                    for [a, z] in [[w, 0.0], [w, h + 5.0], [w - 1.6, h + 7.6]] {
                        list.push(v(s * a, y, z));
                    }
                }
            }
            list
        }),
        mark(cfg, (k + 2) % 4, 1.9, -2.0, -1.0, false, None).translate(0.0, 0.0, h + 5.0),
    ]);
    for s in [-1.0, 1.0] {
        m.push(horn(
            cfg,
            &[v(s * (w - 1.0), -0.5, h + 5.0), v(s * (w + 0.1), -0.8, h + 7.4), v(s * (w - 0.4), -0.7, h + 10.6)],
            1.05,
            tip(cfg),
            0,
            12,
            1.0,
        ));
    }
    union(&m)
}
