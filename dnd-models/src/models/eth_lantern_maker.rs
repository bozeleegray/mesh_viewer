//! Star-Lantern Maker (#1511), 2x2. Pieces: workshop, roof.
use crate::geom::v;
use crate::kits::eth::{Drift, bank, curl, drift, mark, mist_plate, star, upright, wisp};
use crate::kits::eth_house::{
    C8, Joints, LIM2, buttress, constellation, courses, crystal_row, door_leaf, doorway, fade, fade_gable, gable_hollow,
    gable_roof, lantern, lantern_body, pale_hearth, seat_cut, star_disc, star_finial, steps, string_course, tracery, walls,
    window,
};
use crate::kits::infernal::{inner, outer};
use crate::kits::underdark::{Area, PH, chest, crystal, filled, frustum, inset, lathe, polar, stool, turn};
use crate::kits::village::{T, bx, cyl, cyl_y, diff, hull_points, revolve, rod, section, union};
use crate::kits::village_walls::{floor_flags, pointed_shape};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Middle of the star funnel along the ridge.
const YF: f64 = 4.5;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1511;
    let mut rng = Rng::new(seed);
    // floor and wall head: a row of lanterns fits between the door and the eaves
    let (fz, zw) = (5.0, 49.0);
    let r = [-17.4, 17.4, -8.8, 23.4];
    let inn = inset(r, T);
    let (xc, yc) = (0.0, (r[2] + r[3]) / 2.0);
    // door axis
    let dx = -5.2;
    let l = LIM2;
    let mut ops = Vec::new();
    for [x, y, q, h] in [
        [-21.4, -13.0, 4.4, 4.4],
        [-23.0, 5.0, 2.8, 3.0],
        [22.0, -9.4, 4.0, 4.2],
        [23.0, 9.0, 2.8, 3.2],
        [-21.6, 21.4, 4.2, 4.0],
        [20.4, 20.4, 5.0, 5.0],
        [5.4, -21.4, 3.8, 3.0],
    ] {
        ops.extend(bank(x, y, q, h, &mut rng, 6));
    }
    let plate = mist_plate(
        cfg,
        2,
        2,
        seed,
        &[Area::Rect([dx - 8.4, dx + 8.4, -26.0, -9.0]), Area::Disc([17.0, -18.4, 3.0])],
        &[[-19.4, -21.0, 4.4, -1.0], [11.4, -16.8, 3.8, 1.0], [21.6, 1.0, 3.6, -1.0]],
        ops,
        0.3,
    )?;
    let plinth = &union(&[
        frustum(&inset(r, -1.6), PH - 0.4, &inset(r, -1.1), PH + 1.5),
        frustum(&inset(r, -0.8), PH + 1.4, &inset(r, -0.4), fz),
    ]) - &floor_flags(r[1] - r[0], r[3] - r[2], fz, &mut rng, T, 5.0).translate(xc, yc, 0.0);
    // walls
    let faces = vec![
        ("front", vec![doorway(cfg, dx, fz, 13.0, 30.4, T, false), window(cfg, 10.2, fz + 8.0, 6.0, 20.0, T, true, true, true)]),
        ("left", [-7.4, 7.4].map(|u| window(cfg, u, fz + 10.5, 6.4, 17.5, T, true, true, true)).to_vec()),
        ("right", vec![window(cfg, -8.6, fz + 8.0, 6.0, 20.0, T, true, true, true)]),
    ];
    let (shell, mut dress, cuts) = walls(cfg, r, fz, zw, &faces, &mut rng, &[]);
    dress.push(&string_course(r, fz + 1.3, 0.8, 1.3) - &bx(dx - 9.6, dx + 9.6, -99.0, r[2] + 1.0, 0.0, fz + 9.0));
    dress.extend(
        [("left", -14.0), ("left", 0.0), ("left", 14.0), ("right", -14.2), ("right", -2.0), ("back", 15.4), ("back", -0.4)]
            .into_iter()
            .map(|(f, u)| outer(&buttress(cfg, 30.0, 3.0, 2.3, true).translate(u, 0.0, fz), f, r)),
    );
    // the blind rear wall carries an invented sky
    let sky = [[-0.9, -0.95], [-0.45, -0.3], [0.35, -0.5], [0.85, 0.2], [0.15, 0.45], [-0.6, 0.85]];
    let links = [[0, 1], [1, 2], [2, 3], [3, 4], [4, 5], [4, 1]];
    dress.push(outer(&constellation(cfg, &sky, &links, 5.6, -0.8, 0.3, 1.3).translate(7.5, 0.0, fz + 15.0), "back", r));
    dress.extend([(1, 7.5, 2.8), (0, 13.0, 1.9), (2, 1.4, 1.9)].into_iter().map(|(k, u, q)| {
        outer(&mark(cfg, k, q, -0.8, 0.3).translate(u, 0.0, zw - 5.4), "back", r)
    }));
    // the wares, in a row under the eaves
    for (f, u) in [
        ("front", -13.2),
        ("front", -4.4),
        ("front", 4.4),
        ("front", 13.2),
        ("left", -12.0),
        ("left", -4.0),
        ("left", 4.0),
        ("left", 12.0),
        ("right", -12.4),
        ("right", -6.4),
    ] {
        dress.push(outer(&lantern(cfg, u, 0.0, zw - 3.0, 4.4, 0.0, 1.0), f, r));
    }
    let m = diff(&union(&[vec![shell], dress].concat()), &cuts);
    let m = union(&[vec![m], tracery(&faces, r)].concat());
    let m = union(&[diff(&m, &[seat_cut(inn, zw)]), plinth]);
    // the rear corner breaks up
    let m = fade(
        &m,
        [r[1], r[3]],
        [PH - 0.5, zw],
        &|z: f64| 5.0 + 0.3 * (z - fz).max(0.0),
        &mut rng,
        [4.2, 4.2, 3.6],
        0.0,
        2.2,
        [-1.0, -1.0],
        T + 0.7,
    );
    // inside: the bench under the left windows, the furnace, the lens under the spout of the funnel
    let fit = vec![
        door_leaf(cfg, 12.6, 29.6).rotate(0.0, 0.0, 90.0).translate(dx - 6.3 + 1.0, inn[2] - 0.4, fz),
        inner(&bench(cfg, 15.0, 6.0, 8.6).translate(14.0 - yc, 0.0, fz), "left", inn),
        inner(&pale_hearth(cfg, 10.0, 14.0, 3.4).translate(-2.8, 0.0, fz), "back", inn),
        lens(cfg, 0.0, YF, fz),
        stool(cfg, -6.4, 11.4, fz, 5.0, 1.9),
        chest(cfg, inn[1] - 2.9, inn[2] + 3.6, fz, -90.0, 6.0, 4.0, 3.0),
        inner(&ware_shelf(cfg).translate(yc - 6.6, 0.0, fz + 9.0), "right", inn),
        star_disc(cfg, 6.0, 0.4, fz, 2.8, 0.35, false, 0.0),
    ];
    let m = union(&[m.clone(), &union(&fit) ^ &bx(inn[0] - 0.4, inn[1] + 0.4, inn[2] - 0.6, inn[3] + 0.4, fz - 0.4, zw - 4.0)]);
    let dr = vec![
        drift(
            cfg,
            &[v(17.0, 9.5, 17.0), v(19.8, 12.6, 23.5), v(20.6, 17.0, 30.0), v(17.6, 20.6, 37.0)],
            &mut rng,
            Drift { n: 4, size: [4.4, 2.4], r: 0.9, end: 5.0, ang: 150.0 },
        ),
        drift(
            cfg,
            &[v(4.8, 22.4, 17.0), v(9.0, 22.6, 22.5), v(13.8, 21.4, 28.0), v(17.0, 17.0, 34.0)],
            &mut rng,
            Drift { n: 3, size: [3.8, 2.4], r: 0.85, end: 0.0, ang: 0.0 },
        ),
        drift(
            cfg,
            &[v(12.0, 17.4, 3.4), v(16.4, 20.4, 7.5), v(19.6, 21.0, 13.5), v(18.4, 17.6, 20.0), v(20.0, 14.4, 25.0)],
            &mut rng,
            Drift { n: 3, size: [4.0, 2.6], r: 0.95, end: 0.0, ang: 0.0 },
        ),
    ];
    let yard = vec![
        steps(cfg, dx - 7.6, dx + 7.6, -14.4, r[2] + 0.4, PH, fz, 2),
        star_disc(cfg, dx, -19.6, PH + 0.3, 4.2, 0.4, true, 0.0),
        lamp_post(cfg, 17.0, -18.4),
        crystal_row(cfg, [5.8, -11.8], [14.6, -11.8], PH + 0.4, &mut rng, 5, [3.0, 7.4], [0.8, 1.2], 0.6),
        curl(cfg, v(-22.0, -9.0, PH + 0.6), 7.0, 100.0, 0.95),
        curl(cfg, v(21.6, -13.6, PH + 0.6), 6.4, 80.0, 0.95),
        curl(cfg, v(-20.2, 23.4, PH + 1.0), 6.0, 0.0, 0.9),
    ];
    let base = &union(&[vec![plate, m], yard, dr].concat()) ^ &bx(-l, l, -l, l, 0.0, zw + 14.0);
    // roof
    let (h, over, bow, t) = (27.0, 1.7, 1.3, 2.7);
    let mut jt = Joints::new();
    let rf = gable_roof(cfg, r, zw, h, &mut rng, 8, over, bow, t, (0, 0.0), &mut jt);
    let rf = fade_gable(cfg, &rf, r, zw, h, &mut rng, 8, over, bow, [14.0, 4.0], 9.0, &jt, t);
    let zr = zw + h + over;
    // chimney of the furnace: x, y, half width
    let ch = [-6.8, 17.2, 2.5];
    let cr = [ch[0] - ch[2], ch[0] + ch[2], ch[1] - ch[2], ch[1] + ch[2]];
    let zc = zw + 25.0;
    let cap = inset(cr, -0.9);
    let stack = union(&[
        diff(
            &bx(cr[0], cr[1], cr[2], cr[3], zw + 7.0, zc),
            &["front", "right", "back", "left"].map(|f| {
                outer(&courses(cfg, 2.0 * ch[2], zw + 9.0, zc - 1.0, &mut rng, 0.35, [3.5, 4.3], [2.6, 4.0]), f, cr)
            }),
        ),
        frustum(&inset(cr, 0.2), zc - 1.0, &cap, zc),
        bx(cap[0], cap[1], cap[2], cap[3], zc - 0.01, zc + 1.2),
        curl(cfg, v(ch[0] - 0.6, ch[1], zc + 0.8), 6.6, 180.0, 1.15),
    ]);
    let roof = union(&[
        rf,
        diff(&stack, &[gable_hollow(r, zw, h, over, bow, t)]),
        crystal_row(cfg, [xc, r[2] + 1.6], [xc, YF - 7.4], zr + 0.6, &mut rng, 4, [2.2, 4.4], [0.8, 1.1], 0.12),
        star_finial(cfg, xc, r[2] - 0.1, zr + 0.6, 2.5, 2.2),
        funnel(cfg, xc, YF, zw - 3.0, zw + 13.0, zr),
        drift(
            cfg,
            &[v(4.4, 14.2, zw + 20.0), v(7.4, 18.4, zw + 24.5), v(6.4, 20.6, zw + 30.0)],
            &mut rng,
            Drift { n: 3, size: [3.4, 2.0], r: 0.9, end: 5.0, ang: 180.0 },
        ),
    ]);
    filled(vec![("workshop", base), ("roof", &roof ^ &bx(-l, l, -l, l, 0.0, 200.0))])
}

/// Eight-sided crystal funnel over the ridge zr that gathers starlight. Its pipe runs down through the roof to a spout at
/// z0, level with the foot of the roof, so that the roof prints standing; zs: where the pipe widens.
fn funnel(cfg: &Cfg, x: f64, y: f64, z0: f64, zs: f64, zr: f64) -> Manifold {
    let oct = |p: &[[f64; 2]]| {
        revolve(&section(&p.iter().map(|&[a, b]| [a / C8, b]).collect::<Vec<_>>()), 8).rotate(0.0, 0.0, 22.5).translate(x, y, 0.0)
    };
    // apothem of the rim, its height, wall across
    let (a, zt, t) = (10.4, zr + 9.4, cfg.pick(1.5, 1.8));
    let body = oct(&[
        [0.0, z0],
        [2.9, z0],
        [2.9, zs],
        [4.1, zs + 1.4],
        [4.1, zr + 1.6],
        [a, zt],
        [a + 0.6, zt + 0.7],
        [a + 0.6, zt + 1.7],
        [0.0, zt + 1.7],
    ]);
    let bore = oct(&[
        [0.0, z0 - 1.0],
        [1.4, z0 - 1.0],
        [1.4, zr + 0.2],
        [4.1 - t, zr + 1.6],
        [a - t, zt],
        [a - t, zt + 3.0],
        [0.0, zt + 3.0],
    ]);
    // ribs inside and outside on the hips, long crystals on the rim
    let mut ribs = Vec::new();
    let mut gems = Vec::new();
    for k in 0..8 {
        let ang = 45.0 * k as f64 + 22.5;
        let p = |q: f64, z: f64| {
            let [px, py] = polar(x, y, q / C8, ang);
            v(px, py, z)
        };
        ribs.push(rod(p(4.0, zr + 1.4), p(a, zt + 0.2), cfg.pick(0.65, 0.8), 12));
        ribs.push(rod(p(4.2 - t, zr + 1.9), p(a - t, zt + 0.6), cfg.pick(0.5, 0.65), 12));
        let g = p(a - 0.4, zt + 1.6);
        gems.push(crystal(cfg, g[0], g[1], g[2], 0.95, if k % 2 == 0 { 6.6 } else { 4.6 }, 0.0, 0.0, 15.0));
    }
    // a star on every pane of the funnel's collar
    let stars = (0..4).map(|k| {
        turn(&upright(&star(cfg, 1.5, 4, 0.4), -4.8, -3.8).translate(0.0, 0.0, zr + 0.6), x, y, 90.0 * k as f64)
    });
    union(&[vec![diff(&body, &[bore])], ribs, gems, stars.collect()].concat())
}

/// Lantern frame on a bench: 0 base and posts, 1 with its upper ring, 2 with the cap and a crystal inside.
fn frame(cfg: &Cfg, x: f64, y: f64, z: f64, stage: i64) -> Manifold {
    let (p, q) = (cfg.pick(0.5, 0.65), 1.45);
    let mut m = vec![lathe(cfg, &[[0.0, -0.2], [1.7, -0.2], [2.1, 0.3], [2.1, 0.9], [0.0, 0.9]], x, y, z, 24)];
    let top = if stage == 0 { 3.6 } else { 4.4 };
    m.extend([45.0, 135.0, 225.0, 315.0].map(|a| {
        let [px, py] = polar(x, y, q, a);
        cyl(px, py, z + 0.5, p, top - 0.5 - if stage == 0 && a > 300.0 { 1.2 } else { 0.0 }, 12)
    }));
    if stage > 0 {
        let w = cfg.pick(0.9, 1.15);
        m.push(&cyl(x, y, z + 3.9, 2.1, w, cfg.seg(24)) - &cyl(x, y, z + 3.0, 0.95, 4.0, cfg.seg(24)));
    }
    if stage > 1 {
        m.push(crystal(cfg, x, y, z + 0.8, 0.7, 3.6, 0.0, 0.0, 0.0));
        m.push(lathe(cfg, &[[0.0, 4.2], [2.3, 4.2], [2.3, 4.9], [0.8, 6.6], [0.6, 7.4], [0.0, 7.4]], x, y, z, 24));
    }
    union(&m)
}

/// Workbench for an inner wall, face-local, standing on z = 0: stone front with pointed knee holes, a board with three
/// half-made lantern frames, a vise, a hammer and a rack with finished rings above it.
fn bench(cfg: &Cfg, w: f64, d: f64, h: f64) -> Manifold {
    let e = w / 2.0;
    let mut holes = Vec::new();
    for u in [-1.0, 0.0, 1.0] {
        holes.push(pointed_shape(cfg, u * w * 0.31, 0.6, w * 0.24, h - 2.8, -d - 1.0, -1.4, 0.0, None));
    }
    let (z, r) = (h, cfg.pick(0.5, 0.65));
    let mut m = vec![
        diff(&bx(-e + 0.5, e - 0.5, -d + 0.6, 0.4, -0.3, h - 1.0), &holes),
        hull_points(
            &[-e, e]
                .into_iter()
                .flat_map(|x| {
                    [[-d + 0.6, h - 1.8], [-d - 0.1, h - 1.1], [-d - 0.1, h], [0.4, h], [0.4, h - 1.8]]
                        .into_iter()
                        .map(move |[y, z]| v(x, y, z))
                })
                .collect::<Vec<_>>(),
        ),
        frame(cfg, -4.6, -3.4, z, 0),
        frame(cfg, 0.2, -2.9, z, 1),
        frame(cfg, 4.8, -3.2, z, 2),
        // vise on the front edge: two jaws and a screw with its bar
        bx(-2.9, -1.7, -d - 0.4, -d + 1.0, z - 0.2, z + 1.5),
        bx(-1.75, -0.95, -d + 0.0, -d + 0.7, z - 0.2, z + 0.7),
        bx(-1.0, 0.1, -d - 0.4, -d + 1.0, z - 0.2, z + 1.5),
        // hammer
        rod(v(1.6, -5.2, z + 0.3), v(3.9, -5.6, z + 0.3), r, 10),
        bx(3.5, 4.5, -6.0, -4.6, z - 0.1, z + 1.0),
    ];
    // rings for the next lanterns, hung between the windows
    for zz in [12.8, 17.4] {
        m.push(&cyl_y(-6.7, zz, 1.9, -0.9, 0.3, cfg.seg(28)) - &cyl_y(-6.7, zz, 1.0, -2.0, 0.0, cfg.seg(20)));
        m.push(rod(v(-6.7, 0.3, zz + 1.5), v(-6.7, -1.3, zz + 1.9), r, 10));
    }
    union(&m)
}

/// Shelf for an inner wall with two finished lanterns, face-local, its top on z = 0.
fn ware_shelf(cfg: &Cfg) -> Manifold {
    let d = 4.6;
    let mut m = vec![hull_points(
        &[-5.0, 5.0]
            .into_iter()
            .flat_map(|x| [[0.3, 0.0], [-d, 0.0], [-d, -1.0], [0.3, -1.3 - d]].into_iter().map(move |[y, z]| v(x, y, z)))
            .collect::<Vec<_>>(),
    )];
    for x in [-2.5, 2.5] {
        // the point of the lantern stands in a small ring
        m.push(lathe(cfg, &[[0.0, -0.2], [1.5, -0.2], [1.5, 0.5], [1.0, 1.6], [0.0, 1.6]], x, -2.5, 0.0, 20));
        m.push(lantern_body(cfg, 1.0).translate(x, -2.5, 8.2));
        m.push(&cyl_y(x, 9.0, 1.2, -2.5 - 0.35, -2.5 + 0.35, 20) - &cyl_y(x, 9.0, cfg.pick(0.55, 0.4), -9.0, 9.0, 12));
    }
    union(&m)
}

/// Pedestal under the spout: ribbons of mist lift a long crystal that takes up the gathered light.
fn lens(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let mut m = vec![
        lathe(
            cfg,
            &[[0.0, -0.3], [3.0, -0.3], [3.0, 0.8], [1.5, 2.2], [1.3, 5.0], [2.9, 6.6], [2.9, 7.6], [2.0, 7.6], [1.6, 7.0], [0.0, 7.0]],
            x,
            y,
            z,
            32,
        ),
        crystal(cfg, x, y, z + 7.0, 1.2, 9.0, 0.0, 0.0, 15.0),
    ];
    for k in 0..3 {
        let p = |a: f64, q: f64, h: f64| {
            let [px, py] = polar(x, y, q, 120.0 * k as f64 + a);
            v(px, py, z + h)
        };
        m.push(wisp(cfg, &[p(0.0, 2.3, 7.0), p(50.0, 2.1, 9.4), p(110.0, 1.5, 11.8), p(160.0, 0.9, 13.6)], 0.7, 0.5, 12));
    }
    union(&m)
}

/// Standing sign of the shop: a slim shaft with lanterns on two brackets and a star.
fn lamp_post(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let h = 25.0;
    union(&[
        lathe(
            cfg,
            &[[0.0, -0.4], [2.6, -0.4], [2.6, 1.0], [1.4, 2.4], [1.25, h - 1.4], [1.9, h - 0.6], [1.9, h + 0.4], [0.0, h + 0.4]],
            x,
            y,
            PH,
            24,
        ),
        lantern(cfg, x, y - 1.0, PH + h - 5.0, 4.0, 0.0, 1.0),
        lantern(cfg, x - 1.0, y, PH + h - 5.0, 4.0, -90.0, 1.0),
        star_finial(cfg, x, y, PH + h + 0.3, 2.4, 0.8),
    ])
}
