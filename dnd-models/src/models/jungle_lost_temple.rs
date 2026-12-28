//! Overgrown Lost Temple (#139), 3x3. Pieces: base (plate, stepped platform with a stair, vaulted sanctuary with a
//! corbelled door; the right half of the roof has fallen in, its blocks lie on the floor and the terrace; cracked idol
//! at the back, trapped treasure niche with a pressure slab, a strangler fig grown through the broken back-right corner,
//! its roots over the walls and the doorway), roof (the surviving left half of the vault, broken off in steps).
use crate::geom::{M3, V3, linspace, v};
use crate::kits::deepworks::{on_side, side_len};
use crate::kits::jungle::{
    SIDES, Surface, corbel, corbel_frame, cornice, course_joints, flags, jaguar_mask, jungle_plate, leaf, litter, moss, root,
    serpent_band, skull_relief, stair, step_fret, stone_head, sun_disk, tier, tuft, vine,
};
use crate::kits::underdark::{Area, PH, ball, filled, frustum, inset, lathe, rock};
use crate::kits::village::{CLEAR, arange, bounds, bx, cyl, cyl_x, cyl_y, diff, hull, hull_points, make_room, union};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Op, add};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 139;
    let mut rng = Rng::new(seed as u64);
    let hx = 37.9;
    // platform
    let r0 = [-34.0, 34.0, -27.0, 31.0];
    // terrace and floor (tall enough for carved tier panels)
    let zf = PH + 8.0;
    // sanctuary walls, outside
    let b = [-27.0, 27.0, -8.0, 24.0];
    // 3 mm walls: room for the kerb and the roof's rim
    let i = inset(b, 3.0);
    // wall top
    let zw = zf + 36.0;
    // roof top
    let zr = zw + 17.5;
    // the roof (and its kerb) reaches at least this far right
    let xk = 2.0;
    // door
    let (dw, dh) = (13.0, 32.0);
    let sk = 7.0 + 2.4 + 1.2;
    let plate = jungle_plate(
        cfg,
        3.0,
        3.0,
        seed,
        &[Area::Rect(inset(r0, -0.3)), Area::Rect([-11.5, 11.5, -37.4, -26.0])],
        Vec::new(),
        0.8,
        0.2,
        &[],
        0.3,
    );
    let plat = tier(cfg, r0, PH, zf, "fret", &mut rng, &[("front", [-sk, sk])], 0.4, &SIDES);
    let st = stair(cfg, 0.0, 14.0, -35.4, PH, -23.6, zf, 5, 2.4, 1.3);
    let walls = bx(b[0], b[1], b[2], b[3], zf - 0.3, zw);
    let kb = inset(i, -1.6);
    let kerb =
        &(&union(&[bx(kb[0], kb[1], kb[2], kb[3], zw - 0.01, zw + 1.0), frustum(&kb, zw + 0.99, &inset(i, -1.2), zw + 1.4)])
            - &bx(i[0], i[1], i[2], i[3], zw - 1.0, zw + 2.0))
            ^ &bx(-40.0, xk, -40.0, 40.0, 0.0, 100.0);
    let mut jo = SIDES
        .iter()
        .copied()
        .map(|q| on_side(&course_joints(cfg, side_len(q, b), zf, zw, &mut rng, 4.5, 8.0, 0.35, 0.0), q, b))
        .collect::<Vec<_>>();
    jo.extend(SIDES.iter().copied().map(|q| {
        on_side(
            &course_joints(cfg, side_len(q, i) - 2.0, zf, zw - 0.4, &mut rng, 4.5, 7.5, 0.35, 0.0).mirror([0.0, 1.0, 0.0]),
            q,
            i,
        )
    }));
    jo.extend(
        [[-33.4, -27.6, -26.4, 30.4], [27.6, 33.4, -26.4, 30.4], [-27.6, 27.6, 24.6, 30.4], [-27.6, 27.6, -26.4, -8.6]]
            .into_iter()
            .map(|q| flags(cfg, q[0], q[1], q[2], q[3], zf, &mut rng, 6.0, 0.4)),
    );
    // the ruin: wall tops broken down in steps towards the fallen right half and the back-right corner
    let mut brk = Vec::new();
    // front wall
    for V3([x0, x1, z]) in [v(9.0, 14.0, zw - 2.2), v(14.0, 20.0, zw - 4.5), v(20.0, 28.0, zw - 7.0)] {
        brk.push(bx(x0, x1, b[2] - 1.0, b[2] + 3.1, z, zw + 2.0));
    }
    // right wall
    for V3([y0, y1, z]) in [
        v(-9.0, -2.0, zw - 7.0),
        v(-2.0, 6.0, zw - 9.5),
        v(6.0, 13.0, zw - 7.0),
        v(13.0, 25.0, zw - 11.0),
        v(17.0, 20.0, zw - 14.0),
    ] {
        brk.push(bx(b[1] - 3.1, b[1] + 1.0, y0, y1, z, zw + 2.0));
    }
    // back wall
    for V3([x0, x1, z]) in [v(11.0, 16.0, zw - 2.2), v(16.0, 22.0, zw - 6.6), v(22.0, 28.0, zw - 11.0)] {
        brk.push(bx(x0, x1, b[3] - 3.1, b[3] + 1.0, z, zw + 2.0));
    }
    for V3([x, y, z]) in [
        v(12.0, b[2], zw - 2.2),
        v(18.0, b[2], zw - 4.5),
        v(b[1], 8.0, zw - 7.0),
        v(20.0, b[3], zw - 6.6),
        v(b[1], -4.0, zw - 7.0),
    ] {
        // single blocks missing from the top course (ending on a step: no fins)
        brk.push(bx(x - 2.0, x + 2.0, y - 2.0, y + 2.0, z - 2.25, z + 0.1));
    }
    let mut fr = vec![on_side(&corbel_frame(cfg, 0.0, zf, dw, dh, 0.0, 1.0, 1.0, 2.0, false), "front", b)];
    let mut cu = vec![on_side(&corbel(cfg, 0.0, zf, dw, dh, -1.6, 3.4, 0.0, 4, None), "front", b)];
    // small corbelled windows under the surviving roof
    for (q, u) in [("left", 11.0), ("back", 14.0)] {
        fr.push(on_side(&corbel_frame(cfg, u, zf + 16.0, 4.0, 10.0, 0.0, 1.0, 0.8, 1.8, true), q, b));
        cu.push(on_side(&corbel(cfg, u, zf + 16.0, 4.0, 10.0, -2.0, 4.0, 0.0, 4, None), q, b));
    }
    // treasure niche: a shrine block against the left wall, its corbelled niche facing the room; dart holes either side
    let bx_ = [i[0] - 0.1, i[0] + 6.0, 1.0, 14.0];
    let zb = zf + 21.0;
    let shrine = union(&[
        bx(bx_[0], bx_[1], bx_[2], bx_[3], zf - 0.2, zb - 3.0),
        frustum(&bx_, zb - 3.01, &[bx_[0], bx_[1] - 3.0, bx_[2] + 3.0, bx_[3] - 3.0], zb),
    ]);
    let shrine = union(&[shrine.clone(), on_side(&cornice(side_len("right", bx_), zf + 15.6, 0.6, 1.2, false), "right", bx_)]);
    let mut nc = vec![on_side(&corbel(cfg, 0.0, zf + 4.0, 7.0, 10.0, -1.0, 4.2, 0.0, 4, None), "right", bx_)];
    let rd = cfg.pick(0.5, 0.65);
    nc.extend(
        [bx_[2] + 1.6, bx_[3] - 1.6].into_iter().flat_map(|y| {
            [zf + 6.0, zf + 9.0, zf + 12.0].into_iter().map(move |z| cyl_x(y, z, rd, bx_[1] - 1.8, bx_[1] + 1.0, 10))
        }),
    );
    // pressure slab on the floor before the niche: a raised flag in a gap, a warning skull carved on it
    let (px, py) = (-14.4, 7.5);
    let ps = 3.2;
    let slab_gap = bx(px - ps - 0.6, px + ps + 0.6, py - ps - 0.6, py + ps + 0.6, zf - 0.7, zf + 1.0);
    let floor_cut = &(&{
        let p = inset(i, 0.3);
        flags(cfg, p[0], p[1], p[2], p[3], zf, &mut rng, 6.5, 0.4)
    } - &bx(px - ps - 1.6, px + ps + 1.6, py - ps - 1.6, py + ps + 1.6, 0.0, 100.0))
        - &bx(bx_[0], bx_[1], bx_[2], bx_[3], 0.0, 100.0);
    let slab = bx(px - ps, px + ps, py - ps, py + ps, zf - 0.7, zf + 0.4);
    let slab =
        union(&[slab.clone(), skull_relief(cfg, 0.0, 0.0, 2.4, -0.5, 0.4).rotate(-90.0, 0.0, 0.0).translate(px, py, zf + 0.4)]);
    let room = bx(i[0], i[1], i[2], i[3], zf, zw + 2.0);
    let base = diff(
        &union(&[vec![plate, plat, st], vec![diff(&union(&[walls]), &jo)], fr, vec![kerb]].concat()),
        &[cu, brk, vec![room, floor_cut, slab_gap]].concat(),
    );
    let base = diff(&union(&[base.clone(), shrine, slab]), &nc);
    // carving: masks and frets on the walls, a serpent band along the back
    let mut cv = [-19.0, -12.0]
        .into_iter()
        .map(|u| on_side(&jaguar_mask(cfg, u, zf + 31.6, 2.6, -1.4, 0.4), "front", b))
        .collect::<Vec<_>>();
    cv.extend([-24.0, -15.5, 12.5].into_iter().enumerate().map(|(k, u)| {
        on_side(&step_fret(cfg, u, zf + 31.8, cfg.pick(1.6, 1.7), -0.8, 0.4, if k % 2 != 0 { 1.0 } else { -1.0 }), "front", b)
    }));
    cv.extend([
        on_side(&serpent_band(cfg, 4.0, 24.0, zf + 31.0, 4.2, -0.9, 0.4, 1.0), "back", b),
        on_side(&sun_disk(cfg, 0.0, zf + 31.0, 3.6, -1.0, 0.4, 16), "left", b),
    ]);
    let base = union(&[vec![base.clone()], cv].concat());
    // idol at the back under the surviving roof, its broken forearm on the floor
    let (xi, yi) = (-4.0, i[3] - 3.4);
    let pl = [xi - 5.6, xi + 5.6, yi - 3.6, i[3] + 0.1];
    let plinth = union(
        &[
            vec![
                bx(pl[0], pl[1], pl[2], pl[3], zf - 0.2, zf + 3.6),
                on_side(&cornice(side_len("front", pl), zf + 2.4, 0.5, 1.2, false), "front", pl),
            ],
            [-3.4, 3.4]
                .into_iter()
                .map(|u| {
                    on_side(
                        &step_fret(cfg, u, zf + 1.4, cfg.pick(1.1, 1.3), -0.6, 0.4, if u > 0.0 { 1.0 } else { -1.0 }),
                        "front",
                        pl,
                    )
                })
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let mut fall = vec![
        plinth,
        idol(cfg, xi, yi - 0.4, zf + 3.6),
        hull(&[
            ball(cfg, xi - 7.6, yi - 5.0, zf + 0.8, 0.95, [1.0, 1.0, 1.0], 12),
            ball(cfg, xi - 9.8, yi - 6.4, zf + 0.8, 0.85, [1.0, 1.0, 1.0], 12),
        ]),
    ];
    // treasure in the niche
    fall.push(treasure(cfg, 0.0, 0.0, 0.0, &mut rng, 5.6).rotate(0.0, 0.0, 90.0).translate(
        bx_[1] - 2.1,
        (bx_[2] + bx_[3]) / 2.0,
        zf + 4.0,
    ));
    // fallen roof: blocks heaped in the right half of the room, a vault stone leaning on the right wall, blocks on the terrace
    let blocks = vec![
        (12.0, 4.0, 20, [0.0, 0.0]),
        (17.6, 8.6, -14, [0.0, 8.0]),
        (15.0, -1.4, 35, [12.0, 0.0]),
        (20.0, 15.6, 70, [0.0, 0.0]),
        (9.6, 13.0, -40, [-10.0, 6.0]),
        (19.6, -0.4, 5, [0.0, -18.0]),
    ];
    for (x, y, a, t) in blocks.iter().copied() {
        fall.push(ashlar(cfg, x, y, zf, 8.0, 4.4, 4.4, a as f64, t, &mut rng, None));
    }
    // one on the heap
    fall.push(ashlar(cfg, 16.0, 4.4, zf + 4.2, 7.0, 4.4, 4.0, 60.0, [6.0, 0.0], &mut rng, None));
    // a fallen frieze block
    fall.push(ashlar(
        cfg,
        14.0,
        10.6,
        zf + 0.0,
        9.0,
        4.4,
        3.6,
        10.0,
        [0.0, 0.0],
        &mut rng,
        Some(&step_fret(cfg, 0.0, 1.8, 1.3, -0.6, 0.4, 1.0)),
    ));
    fall.extend([
        ashlar(cfg, -22.0, -17.0, zf, 8.0, 4.4, 4.4, 25.0, [0.0, 0.0], &mut rng, None),
        ashlar(cfg, 20.0, -16.6, zf, 8.0, 4.4, 4.4, -30.0, [8.0, 0.0], &mut rng, None),
        ashlar(cfg, 26.6, -21.4, zf, 7.0, 4.4, 4.0, 80.0, [0.0, 10.0], &mut rng, None),
        ashlar(cfg, -28.6, 4.0, zf, 7.0, 4.4, 4.0, 85.0, [0.0, 0.0], &mut rng, None),
    ]);
    // leaning on the right wall
    let lean = ashlar(cfg, 0.0, 0.0, 0.0, 10.0, 5.0, 3.6, 0.0, [0.0, 0.0], &mut rng, None).rotate(0.0, -62.0, 0.0);
    let lb = bounds(&lean);
    fall.push(lean.translate(i[1] + 0.3 - lb[3], -2.6, zf - 0.3 - lb[2]));
    let base = union(&[vec![base.clone()], fall].concat());
    // strangler fig: foot on the terrace behind the back-right corner, leaning in over the broken corner
    let gz = |x: f64, y: f64| if r0[0] + 0.6 < x && x < r0[1] - 0.6 && r0[2] + 0.6 < y && y < r0[3] - 0.6 { zf } else { PH };
    let (tops, crowns) = fig_tree(29.2, 27.2, 26.0, 25.0, zw + 3.0, &gz, seed + 5);
    let fig = &rock(cfg, &tops, 0.32) ^ &bx(-hx, hx, -hx, hx, PH - 1.0, 200.0);
    // roots follow the walls, not the fig's crown
    let sb = Surface::new(&base);
    // roots: over the broken corner into the room and across the floor; down the right and back walls; along the right
    // wall top and across the front wall, over the lintel and down beside the door
    let mut gr = vec![
        root(
            cfg,
            &sb,
            &[[25.4, 22.4], [21.0, 20.0], [17.0, 15.0], [12.6, 9.0], [11.0, 1.0], [13.0, -4.0]],
            None,
            1.6,
            0.8,
            1.8,
            0.25,
        ),
        root(cfg, &sb, &[[25.4, 18.6], [22.4, 17.6], [22.6, 12.0], [23.0, 4.0], [22.4, -3.6]], None, 1.4, 0.8, 1.8, 0.25),
        root(
            cfg,
            &sb,
            &[[22.6, zw - 12.0], [21.0, zf + 18.0], [23.4, zf + 10.0], [20.0, zf + 0.6], [16.0, zf + 0.4]],
            Some(90.0),
            1.7,
            0.9,
            1.8,
            0.25,
        ),
        root(
            cfg,
            &sb,
            &[[14.6, zw - 12.0], [12.0, zf + 18.0], [14.0, zf + 10.0], [10.4, zf + 0.6]],
            Some(90.0),
            1.4,
            0.8,
            1.8,
            0.25,
        ),
        root(
            cfg,
            &sb,
            &[[-25.0, zw - 12.0], [-21.0, zf + 22.0], [-23.6, zf + 12.0], [-19.0, zf + 0.6]],
            Some(180.0),
            1.7,
            0.9,
            1.8,
            0.25,
        ),
        root(
            cfg,
            &sb,
            &[[-17.0, zw - 8.0], [-14.6, zf + 18.0], [-16.6, zf + 8.0], [-13.0, zf + 0.5]],
            Some(180.0),
            1.3,
            0.8,
            1.8,
            0.25,
        ),
        root(cfg, &sb, &[[25.6, 20.0], [25.6, 10.0], [25.4, 2.0], [25.6, -6.6]], None, 1.5, 0.85, 1.8, 0.25),
        root(
            cfg,
            &sb,
            &[
                [26.6, zf + 26.0],
                [20.0, zf + 27.6],
                [14.0, zf + 29.6],
                [9.0, zf + 31.0],
                [3.0, zf + 34.6],
                [-3.0, zf + 34.6],
                [-8.6, zf + 29.0],
                [-9.4, zf + 19.0],
                [-10.4, zf + 9.0],
                [-11.6, zf + 0.5],
            ],
            Some(0.0),
            1.9,
            1.0,
            1.8,
            0.25,
        ),
        root(
            cfg,
            &sb,
            &[[6.0, zf + 34.6], [8.6, zf + 27.0], [9.2, zf + 16.0], [9.8, zf + 6.0], [11.4, zf + 0.5]],
            Some(0.0),
            1.4,
            0.8,
            1.8,
            0.25,
        ),
        root(
            cfg,
            &sb,
            &[[26.4, zf + 26.0], [25.6, zf + 16.0], [26.4, zf + 6.0], [25.0, zf + 0.5]],
            Some(0.0),
            1.3,
            0.8,
            1.8,
            0.25,
        ),
    ];
    let sf = Surface::new(&union(&[base.clone(), fig.clone()]));
    // leaves on the crown puffs; vines on the surviving walls; plants and litter
    for c in crowns.iter().copied() {
        for _ in 0..10 {
            let V3([dx, dy, dz]) = rng.normal3(0.0, 2.4);
            let from = c + v(dx, dy, dz * 0.4 + 12.0);
            let hit = sf.cast(&[from], v(0.0, 0.0, -1.0))[0];
            if let Some((p, n)) = hit.filter(|h| h.0[2] > zw) {
                let d = v(rng.normal(0.0, 1.0), rng.normal(0.0, 1.0), 0.2);
                gr.push(leaf(cfg, p, n, d, rng.uniform(2.8, 3.6), 2.0));
            }
        }
    }
    gr.extend([
        vine(
            cfg,
            &sb,
            &[[-26.0, zf + 1.0], [-24.0, zf + 10.0], [-25.6, zf + 20.0], [-23.4, zf + 32.0]],
            &mut rng,
            Some(0.0),
            2,
            3.0,
            1.6,
        ),
        vine(cfg, &sb, &[[-13.0, zf + 1.0], [-14.2, zf + 8.0], [-12.4, zf + 15.0]], &mut rng, Some(0.0), 2, 3.0, 1.6),
        vine(
            cfg,
            &sb,
            &[[-4.0, zf + 1.0], [-1.0, zf + 12.0], [-4.6, zf + 22.0], [-2.0, zf + 33.0]],
            &mut rng,
            Some(-90.0),
            2,
            3.0,
            1.6,
        ),
        vine(
            cfg,
            &sb,
            &[[-18.0, zf + 1.0], [-14.6, zf + 12.0], [-19.0, zf + 22.0], [-15.0, zf + 33.0]],
            &mut rng,
            Some(-90.0),
            2,
            3.0,
            1.6,
        ),
        vine(
            cfg,
            &sb,
            &[[6.0, zf + 1.0], [2.0, zf + 12.0], [6.4, zf + 24.0], [3.0, zf + 34.0]],
            &mut rng,
            Some(180.0),
            2,
            3.0,
            1.6,
        ),
        vine(cfg, &sb, &[[-30.0, -24.0], [-30.6, -10.0], [-29.6, 4.0], [-30.6, 18.0]], &mut rng, None, 2, 3.0, 1.6),
        vine(cfg, &sb, &[[-6.0, 27.6], [6.0, 28.4], [16.0, 27.4]], &mut rng, None, 2, 3.0, 1.6),
    ]);
    gr.push(moss(
        cfg,
        &sb,
        &[[-20.0, -20.0], [14.0, 6.0], [17.6, 9.0], [-31.0, 26.0], [31.0, -12.0], [12.0, -6.4]],
        &mut rng,
        None,
        [0.7, 1.05],
        5,
        1.3,
    ));
    gr.push(litter(
        cfg,
        &sb,
        &[
            [-37.0, 37.0, -37.4, -36.0],
            [-37.0, -12.6, -36.0, -28.0],
            [12.6, 37.0, -36.0, -28.0],
            [-37.0, -35.0, -28.0, 37.0],
            [35.0, 37.0, -28.0, 37.0],
            [-33.0, 33.0, 31.6, 37.0],
        ],
        34,
        &mut rng,
        [2.6, 3.8],
    ));
    gr.push(leaves_below(
        cfg,
        &sb,
        &[[-26.0, -12.0, -25.0, -10.0], [12.0, 26.0, -25.0, -10.0], [-21.0, -8.0, -3.4, 18.0], [6.0, 20.0, -3.4, 18.0]],
        16,
        &mut rng,
        zf + 2.2,
    ));
    gr.extend([
        tuft(cfg, -35.0, -34.6, PH + 0.2, 3.4, &mut rng, 5, 54.0),
        tuft(cfg, 35.0, -34.0, PH + 0.2, 3.2, &mut rng, 5, 54.0),
        tuft(cfg, -35.2, 34.8, PH + 0.2, 3.4, &mut rng, 5, 54.0),
        tuft(cfg, -30.6, -22.6, zf + 0.1, 3.0, &mut rng, 5, 54.0),
        tuft(cfg, 30.4, 9.0, zf + 0.1, 3.0, &mut rng, 5, 54.0),
    ]);
    let base = &union(&[vec![base.clone(), fig], gr].concat()) ^ &bx(-hx, hx, -hx, hx, 0.0, 200.0);
    // roof: the surviving left half of the vault, broken in steps
    let g = CLEAR + 0.1;
    let rb = inset(b, -1.2);
    let roof = vec![
        frustum(&b, zw, &rb, zw + 1.2),
        bx(rb[0], rb[1], rb[2], rb[3], zw + 1.19, zr - 2.0),
        frustum(&rb, zr - 2.01, &inset(rb, -0.8), zr - 1.2),
        {
            let p = inset(rb, -0.8);
            bx(p[0], p[1], p[2], p[3], zr - 1.21, zr)
        },
    ];
    let h0 = inset(i, -1.6 - g);
    let dv = (h0[3] - h0[2]) / 2.0 - 0.6;
    let vault = vec![bx(h0[0], h0[1], h0[2], h0[3], zw - 1.0, zw + 1.0), frustum(&h0, zw + 0.99, &inset(h0, dv), zw + 1.0 + dv)];
    let yc = (b[2] + b[3]) / 2.0;
    let rj = vec![
        flags(cfg, rb[0] + 1.2, 12.0, rb[2] + 1.2, yc - 3.0, zr, &mut rng, 6.0, 0.4),
        flags(cfg, rb[0] + 1.2, 12.0, yc + 3.0, rb[3] - 1.2, zr, &mut rng, 6.0, 0.4),
    ];
    let roof = diff(&union(&roof), &[vault, rj].concat());
    let mut fz = Vec::new();
    let zc = zw + 8.6;
    for q in ["front", "back", "left"] {
        let ls = side_len(q, rb);
        fz.extend([
            on_side(&cornice(ls, zw + 3.0, 0.6, 1.0, true), q, rb),
            on_side(&cornice(ls - 0.1, zr - 3.9, 0.4, 0.6, true), q, rb),
        ]);
        let us = if q != "left" { v(-21.0, -12.0, -3.0) } else { v(-8.0, 0.0, 8.0) };
        for (k, u) in us.0.into_iter().enumerate() {
            let u = if q == "back" { -u } else { u };
            if k == 1 {
                fz.push(on_side(&jaguar_mask(cfg, u, zc, 3.2, -0.9, 0.4), q, rb));
            } else {
                fz.push(on_side(&step_fret(cfg, u, zc, cfg.pick(2.4, 2.7), -0.8, 0.4, if k == 0 { 1.0 } else { -1.0 }), q, rb));
            }
        }
        let pegs = {
            let mut list = Vec::new();
            for u in arange(-ls / 2.0 + 2.0, ls / 2.0 - 1.5, 3.0) {
                if q == "left" || (if q == "front" { u } else { -u }) < xk {
                    list.push(u);
                }
            }
            list
        };
        fz.extend(pegs.iter().copied().map(|u| on_side(&cyl_y(u, zr - 5.0, cfg.pick(0.55, 0.65), -0.6, 0.4, 12), q, rb)));
    }
    let roof = union(&[vec![roof.clone()], fz].concat());
    // broken edge: over the hollow the vault has sheared off in one face (a stepped face would leave knife edges
    // against the 45-degree soffit); over the front and back walls the solid
    // courses survive further, each ending left of the one below (no overhangs)
    let mut cut = vec![bx(4.6, 60.0, h0[2], h0[3], zw - 0.5, zr + 2.0)];
    for V3([yb0, yb1, x0]) in [v(-20.0, h0[2], 8.8), v(h0[3], 40.0, 10.6)] {
        let mut xb = rng.uniform(x0 - 1.2, x0);
        for za in arange(zw, zr + 1.0, 3.5) {
            cut.push(bx(xb, 60.0, yb0, yb1, za - (if za == zw { 0.5 } else { 0.0 }), za + 3.51));
            xb = (xb - rng.uniform(0.6, 1.8)).max(xk + 1.6);
        }
    }
    let roof = diff(&roof, &cut);
    let sr = Surface::new(&roof);
    let gro = vec![
        vine(
            cfg,
            &sr,
            &[[-26.0, zw + 2.0], [-24.6, zw + 7.0], [-26.4, zw + 12.0], [-25.0, zr]],
            &mut rng,
            Some(0.0),
            2,
            3.0,
            1.6,
        ),
        vine(cfg, &sr, &[[-8.0, zw + 2.0], [-10.0, zw + 8.0], [-7.0, zw + 14.0]], &mut rng, Some(0.0), 2, 3.0, 1.6),
        vine(cfg, &sr, &[[2.0, zw + 2.0], [4.0, zw + 8.0], [1.6, zw + 14.0]], &mut rng, Some(-90.0), 2, 3.0, 1.6),
        vine(cfg, &sr, &[[-24.0, 0.0], [-18.0, 6.0], [-10.0, 3.0], [-2.0, 8.0]], &mut rng, None, 2, 3.0, 1.6),
        moss(cfg, &sr, &[[-20.0, 4.0], [-6.0, 18.0], [2.0, 0.0], [-14.0, 12.0]], &mut rng, None, [0.7, 1.0], 5, 1.3),
    ];
    let roof = &union(&[vec![roof.clone()], gro].concat()) ^ &bx(-hx, hx, -hx, hx, zw, 200.0);
    let mut pieces = vec![("base", base), ("roof", roof)];
    make_room(&mut pieces, "base", "roof", 60.0, 80.0);
    filled(pieces)
}

/// Fallen block, bottom center at (x, y, z): chamfered edges, a chipped corner; face: carved relief (face-local,
/// on its -Y face) or None. tilt: (about X, about Y) in degrees; the block is sunk so its lowest corner meets z.
#[allow(clippy::too_many_arguments)]
fn ashlar(
    cfg: &Cfg,
    x: f64,
    y: f64,
    z: f64,
    l: f64,
    w: f64,
    h: f64,
    ang: f64,
    tilt: [f64; 2],
    rng: &mut Rng,
    face: Option<&Manifold>,
) -> Manifold {
    let c = cfg.pick(0.6, 0.8);
    let mut m = hull_points(
        &[(l / 2.0 - c, w / 2.0, [0.0, h]), (l / 2.0, w / 2.0 - c, [c, h - c]), (l / 2.0 - c, w / 2.0 - c, [-0.01, h + 0.01])]
            .into_iter()
            .flat_map(|(a, b, zz)| {
                [-a, a]
                    .into_iter()
                    .flat_map(move |a| [-b, b].into_iter().flat_map(move |b| zz.into_iter().map(move |z| v(a, b, z))))
            })
            .collect::<Vec<_>>(),
    );
    if let Some(face) = face {
        m = union(&[m, face.translate(0.0, -w / 2.0, 0.0)]);
    }
    // a corner knocked off
    let q = v(rng.choice(&[-1.0, 1.0]) * l / 2.0, rng.choice(&[-1.0, 1.0]) * w / 2.0, h);
    m = &m - &ball(cfg, q[0], q[1], q[2], rng.uniform(1.4, 2.0), [1.2, 1.0, 0.9], 12);
    let m = m.rotate(tilt[0], tilt[1], 0.0);
    let z0 = bounds(&m)[2];
    m.rotate(0.0, 0.0, ang).translate(x, y, z - z0 - 0.4)
}

/// Cracked seated idol (original design) on its plinth top z, facing -Y: crossed legs, hands on the knees holding
/// a bowl, broad chest with a collar, stone head with a sun halo behind. A crack splits it from the crown down the
/// chest; the left forearm has broken off (it lies on the floor beside the plinth).
fn idol(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    // crossed legs
    let mut m = vec![hull_points(
        &[-1.0, 1.0]
            .into_iter()
            .flat_map(|q| {
                [v(4.6, -2.6, 0.0), v(4.6, 1.8, 0.0), v(4.0, -2.8, 2.4), v(4.0, 1.8, 2.6)]
                    .into_iter()
                    .map(move |V3([a, b, c])| v(q * a, b, c))
            })
            .collect::<Vec<_>>(),
    )];
    // knees
    m.extend([-1.0, 1.0].into_iter().map(|q| ball(cfg, q * 2.6, -2.2, 1.8, 1.6, [1.4, 1.0, 0.8], 16)));
    // torso
    m.push(hull_points(
        &[-1.0, 1.0]
            .into_iter()
            .flat_map(|q| {
                [v(2.8, -1.4, 2.0), v(2.8, 1.6, 2.0), v(3.4, -1.2, 7.6), v(3.4, 1.6, 7.6), v(2.2, -0.6, 8.6), v(2.2, 1.2, 8.6)]
                    .into_iter()
                    .map(move |V3([a, b, c])| v(q * a, b, c))
            })
            .collect::<Vec<_>>(),
    ));
    // collar
    m.push(hull_points(
        &[-1.0, 1.0]
            .into_iter()
            .flat_map(|q| {
                [v(3.0, -1.6, 6.8), v(3.0, -1.0, 8.2), v(1.2, -2.0, 6.0)].into_iter().map(move |V3([a, b, c])| v(q * a, b, c))
            })
            .collect::<Vec<_>>(),
    ));
    // right arm
    m.push(hull(&[
        ball(cfg, 3.6, 0.2, 7.4, 1.1, [1.0, 1.0, 1.0], 14),
        ball(cfg, 3.9, -1.0, 4.4, 0.95, [1.0, 1.0, 1.0], 12),
        ball(cfg, 3.0, -2.4, 2.9, 0.85, [1.0, 1.0, 1.0], 12),
    ]));
    // left arm, broken at the elbow
    m.push(hull(&[ball(cfg, -3.6, 0.2, 7.4, 1.1, [1.0, 1.0, 1.0], 14), ball(cfg, -3.8, -0.6, 5.4, 0.95, [1.0, 1.0, 1.0], 12)]));
    // bowl in the lap
    m.push(lathe(cfg, &[[0.0, 0.0], [1.6, 0.0], [2.0, 1.2], [1.6, 1.2], [0.0, 0.6]], 0.0, -2.6, 2.4, 20));
    m.push(stone_head(cfg, 0.0, 0.2, 8.2, cfg.pick(3.0, 3.2), 0.0));
    let halo = sun_disk(cfg, 0.0, 11.6, 5.4, -0.6, 1.2, 16).translate(0.0, 2.7, 0.0);
    let body = union(&[m, vec![halo]].concat());
    let g = cfg.pick(0.6, 1.0);
    let crack = union(
        &[([0.6, 17.6], [-0.4, 14.0]), ([-0.4, 14.0], [0.9, 11.2]), ([0.9, 11.2], [0.2, 8.0]), ([0.2, 8.0], [1.0, 5.4])]
            .into_iter()
            .map(|seg| {
                hull_points(
                    &[seg.0, seg.1]
                        .into_iter()
                        .flat_map(|[a, c]| {
                            [-g / 2.0, g / 2.0]
                                .into_iter()
                                .flat_map(move |e| [-6.0, 1.0].into_iter().map(move |yy| v(a + e, yy, c)))
                        })
                        .collect::<Vec<_>>(),
                )
            })
            .collect::<Vec<_>>(),
    );
    let body = diff(&body, &[crack]);
    body.translate(x, y, z)
}

/// Hoard on a niche floor at z: a heap of coins with a lidded chest behind and a goblet.
fn treasure(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng, w: f64) -> Manifold {
    let t = cfg.pick(0.7, 1.0);
    let mut m = vec![lathe(cfg, &[[0.0, 0.0], [w * 0.5, 0.0], [w * 0.3, 1.2], [0.0, 2.0]], x, y, z - 0.1, 24)];
    for _ in 0..9 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.6, w * 0.42));
        let zz = z + 2.0 * (1.0 - r / (w * 0.5)) - 0.25;
        m.push(cyl(x + r * a.cos(), y + r * a.sin(), zz, cfg.pick(0.85, 1.0), t, 14));
    }
    let (cx, cy) = (x, y + w * 0.25);
    m.extend([
        bx(cx - 2.2, cx + 2.2, cy - 0.6, cy + 1.4, z - 0.1, z + 2.2),
        hull_points(
            &[-1.0, 1.0]
                .into_iter()
                .flat_map(|q| {
                    [[-0.7, 2.1], [1.5, 2.1], [-0.3, 3.0], [1.1, 3.0]]
                        .into_iter()
                        .map(move |[b, c]| v(cx + q * 2.3, cy + b, z + c))
                })
                .collect::<Vec<_>>(),
        ),
    ]);
    // iron bands
    m.extend([-1.3, 1.3].into_iter().map(|q| bx(cx + q - 0.3, cx + q + 0.3, cy - 0.8, cy + 1.5, z - 0.1, z + 3.0)));
    // goblet
    m.push(lathe(
        cfg,
        &[[0.0, 0.0], [0.9, 0.0], [0.5, 0.4], [0.45, 1.4], [1.0, 2.2], [1.1, 3.0], [0.6, 3.0], [0.0, 2.6]],
        x + w * 0.42,
        y - 0.6,
        z - 0.1,
        16,
    ));
    union(&m)
}

/// n fallen leaves on any surface below zmax inside the rectangles (x0, x1, y0, y1).
fn leaves_below(cfg: &Cfg, sf: &Surface, areas: &[[f64; 4]], n: i64, rng: &mut Rng, zmax: f64) -> Manifold {
    let sizes = areas.iter().map(|a| (a[1] - a[0]) * (a[3] - a[2])).collect::<Vec<_>>();
    let mut xy = Vec::new();
    for _ in 0..n {
        let a = areas[rng.weighted(&sizes)];
        xy.push([rng.uniform(a[0], a[1]), rng.uniform(a[2], a[3])]);
    }
    let mut out = Vec::new();
    for (p, n) in sf.down(&xy, 200.0).into_iter().flatten() {
        if n[2] > 0.8 && p[2] < zmax {
            let g = rng.uniform(2.6, 3.6);
            let d = v(rng.normal(0.0, 1.0), rng.normal(0.0, 1.0), 0.0);
            out.push(leaf(cfg, p, n, d, g, g * rng.uniform(0.5, 0.7)));
        }
    }
    union(&out)
}

/// SDF ops of a strangler fig: a bole of eight root strands twisting round each other and fused, flaring at the foot
/// (each strand ends on the ground below it, ground(x, y) = z), leaning from (x0, y0) to (x1, y1, z1); three limbs,
/// each ending in a crown of leafy puffs. Returns (ops, crown centers).
fn fig_tree(x0: f64, y0: f64, x1: f64, y1: f64, z1: f64, ground: &dyn Fn(f64, f64) -> f64, seed: i64) -> (Vec<Op>, Vec<V3>) {
    let mut rng = Rng::new(seed as u64);
    let nb = Noise3::new(1.4, seed as u64);
    let z0 = ground(x0, y0);
    let mut ops = Vec::new();
    let ax = |t: f64| v(x0, y0, z0).lerp(v(x1, y1, z1), t);
    for k in 0..8 {
        let a0 = 2.0 * PI * k as f64 / 8.0 + rng.uniform(-0.25, 0.25);
        let tw = rng.uniform(1.6, 2.4);
        let p = [0.0, 0.06]
            .into_iter()
            .chain(linspace(0.14, 1.0, 14))
            .map(|t| {
                let r = 2.0 + 5.4 * (1.0 - t).powf(2.6) + 0.35 * (9.0 * t + k as f64).sin();
                let a = a0 + tw * t;
                let mut q = ax(t) + v(r * a.cos(), r * a.sin(), 0.0);
                if t == 0.0 {
                    q.0[2] = ground(q[0], q[1]) - 0.5;
                }
                q
            })
            .collect::<Vec<_>>();
        let thick = rng.uniform(0.85, 1.1);
        let rs = [1.5, 1.8].into_iter().chain(linspace(1.9, 1.3, 14).map(|r| r * thick)).collect::<Vec<_>>();
        ops.extend((1..p.len()).map(|i| add(Cone(p[i - 1], p[i], rs[i - 1], rs[i]), 0.8)));
    }
    ops.push(add(Cone(ax(0.1), ax(1.0), 2.4, 2.0), 1.0));
    let top = ax(1.0);
    let mut crowns = Vec::new();
    for (d, el, l) in [([1.0, 0.25], 30.0_f64, 6.4), ([0.15, 1.0], 62.0, 9.0), ([-0.6, -0.2], 34.0, 8.4)] {
        let e = el.to_radians();
        let limb = (v(d[0], d[1], 0.0).unit() * e.cos() + v(0.0, 0.0, e.sin())) * l;
        let (mid, end) = (top + limb * 0.5 + v(0.0, 0.0, 0.8), top + limb);
        ops.push(add(Cone(top - v(0.0, 0.0, 2.0), mid, 2.2, 1.7), 0.9));
        ops.push(add(Cone(mid, end, 1.7, 1.3), 0.7));
        crowns.push(end);
    }
    for (&c, f) in crowns.iter().zip([0.85, 1.1, 0.95]) {
        for _ in 0..6 {
            let V3([dx, dy, dz]) = rng.normal3(0.0, 2.0);
            let q = c + v(dx, dy, dz * 0.45 + 2.6);
            let puff = Ellipsoid(q, v(4.4, 4.0, 3.0) * f * rng.uniform(0.8, 1.1), M3::ID);
            let nb = nb.clone();
            ops.push(add(Displace(puff, move |p: V3| 0.6 * nb.at(p), 0.7), 1.4));
        }
    }
    (ops, crowns)
}
