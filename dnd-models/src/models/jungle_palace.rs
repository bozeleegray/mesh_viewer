//! Ruler's Palace (#125), 3x2. Pieces: base (platform, three rooms, throne), roof (vault, frieze, roof comb).
use crate::geom::{linspace, v, V3};
use crate::kits::deepworks::{on_side, side_len};
use crate::kits::jungle::{
    bowl, brazier, broadleaf, corbel, corbel_frame, cornice, course_joints, fern, flags, jaguar_mask, jar, jungle_plate, litter,
    root, serpent_band, serpent_head, stair, step_fret, sun_disk, tier, vine, Surface, SIDES,
};
use crate::kits::underdark::{ball, filled, frustum, inset, lathe, Area, PH};
use crate::kits::village::{arange, bx, cyl_x, cyl_y, diff, hull, union, CLEAR};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 125;
    let mut rng = Rng::new(seed as u64);
    // platform
    let r0 = [-36.8, 36.8, -20.0, 22.6];
    // floor
    let zf = PH + 8.0;
    // walls, outside
    let b = [-32.2, 32.2, -12.0, 18.0];
    // 3 mm walls: room for the kerb and the roof's bearing rim
    let i = inset(b, 3.0);
    // wall top
    let zw = zf + 38.0;
    // roof top
    let zr = zw + 16.0;
    // front doors
    let xd = v(-20.65, 0.0, 20.65);
    // partitions
    let xp = [-10.3, 10.3];
    let sk = 8.0 + 2.4 + 1.2;
    let plate = jungle_plate(
        cfg,
        3.0,
        2.0,
        seed,
        &[Area::Rect(inset(r0, -0.3)), Area::Rect([-11.0, 11.0, -25.2, -18.0])],
        Vec::new(),
        0.8,
        0.2,
        &[],
        0.3,
    );
    let plat = tier(cfg, r0, PH, zf, "stud", &mut rng, &[("front", [-sk, sk])], 0.4, &["front", "right", "back", "left"]);
    let st = stair(cfg, 0.0, 16.0, -24.2, PH, -16.6, zf, 5, 2.4, 1.3);
    let walls = vec![bx(b[0], b[1], b[2], b[3], zf - 0.3, zw)];
    // kerb: 1.6 wide, upright to 1.0, then a 45-degree chamfer
    let kb = inset(i, -1.6);
    let kerb = &union(&[bx(kb[0], kb[1], kb[2], kb[3], zw - 0.01, zw + 1.0), frustum(&kb, zw + 0.99, &inset(i, -1.2), zw + 1.4)])
        - &bx(i[0], i[1], i[2], i[3], zw - 1.0, zw + 2.0);
    let parts = xp.into_iter().map(|x| bx(x - 1.2, x + 1.2, i[2] - 0.1, i[3] + 0.1, zf - 0.3, zw - 0.4)).collect::<Vec<_>>();
    // joints outside and in each room, flags
    let mut jo = SIDES
        .iter()
        .copied()
        .map(|s| on_side(&course_joints(cfg, side_len(s, b), zf, zw, &mut rng, 4.75, 8.0, 0.35, 0.0), s, b))
        .collect::<Vec<_>>();
    let rooms = vec![[i[0], xp[0] - 1.2, i[2], i[3]], [xp[0] + 1.2, xp[1] - 1.2, i[2], i[3]], [xp[1] + 1.2, i[1], i[2], i[3]]];
    for r in rooms.iter().copied() {
        // joints stop at the corners
        jo.extend(SIDES.iter().copied().map(|s| {
            on_side(
                &course_joints(cfg, side_len(s, r) - 2.0, zf, zw - 0.4, &mut rng, 4.75, 7.5, 0.35, 0.0).mirror([0.0, 1.0, 0.0]),
                s,
                r,
            )
        }));
        jo.push({
            let p = inset(r, 0.3);
            flags(cfg, p[0], p[1], p[2], p[3], zf, &mut rng, 6.0, 0.4)
        });
    }
    jo.push(flags(cfg, -31.8, 31.8, -19.4, -12.4, zf, &mut rng, 6.0, 0.4));
    jo.extend(
        [[-36.2, -32.6, -19.4, 22.0], [32.6, 36.2, -19.4, 22.0], [-32.6, 32.6, 18.4, 22.0]]
            .into_iter()
            .map(|q| flags(cfg, q[0], q[1], q[2], q[3], zf, &mut rng, 5.5, 0.4)),
    );
    // doors and windows
    let (dw, dh) = (11.4, 32.0);
    let mut fr =
        xd.0.into_iter()
            .map(|u| on_side(&corbel_frame(cfg, u, zf, dw, dh, 0.0, 1.0, 1.0, 2.0, false), "front", b))
            .collect::<Vec<_>>();
    let mut cu =
        xd.0.into_iter().map(|u| on_side(&corbel(cfg, u, zf, dw, dh, -1.6, 3.4, 0.0, 4, None), "front", b)).collect::<Vec<_>>();
    // inner doors through the partitions
    for x in xp {
        let pr = [x - 1.2, x + 1.2, i[2], i[3]];
        cu.push(on_side(&corbel(cfg, 0.0, zf, 9.0, 30.0, -1.0, 4.0, 0.0, 4, None), "left", pr));
        // raised surround on both faces
        fr.push(on_side(&corbel_frame(cfg, 0.0, zf, 9.0, 30.0, 0.0, 2.4 + 0.6, 0.6, 1.4, false), "left", pr));
    }
    for (s, us) in [("left", &[0.0][..]), ("right", &[0.0][..]), ("back", &[-20.65, 20.65][..])] {
        for &u in us {
            fr.push(on_side(&corbel_frame(cfg, u, zf + 15.0, 4.0, 10.0, 0.0, 1.0, 0.8, 1.8, true), s, b));
            cu.push(on_side(&corbel(cfg, u, zf + 15.0, 4.0, 10.0, -2.0, 4.0, 0.0, 4, None), s, b));
        }
    }
    let base = diff(
        &union(&[vec![plate, plat, st], vec![diff(&union(&[walls, parts.clone()].concat()), &jo)], fr, vec![kerb]].concat()),
        &[cu, vec![&bx(i[0], i[1], i[2], i[3], zf, zw + 2.0) - &union(&parts)]].concat(),
    );
    // carving on the walls: serpent bands over the doors, masks between them, back panels
    let mut x = [-10.3, 10.3]
        .into_iter()
        .map(|u| on_side(&jaguar_mask(cfg, u, zf + 33.6, 2.8, -1.4, 0.4), "front", b))
        .collect::<Vec<_>>();
    x.extend([-30.0, -14.2, 14.2, 30.0].into_iter().map(|u| {
        on_side(&step_fret(cfg, u, zf + 34.0, cfg.pick(1.6, 1.7), -0.8, 0.4, if u > 0.0 { 1.0 } else { -1.0 }), "front", b)
    }));
    x.extend(["left", "right"].into_iter().map(|s| on_side(&sun_disk(cfg, 0.0, zf + 32.4, 4.4, -1.0, 0.4, 16), s, b)));
    x.extend([-20.65, 20.65].into_iter().map(|u| {
        on_side(&serpent_band(cfg, u - 7.0, u + 7.0, zf + 32.0, 4.2, -0.9, 0.4, if u > 0.0 { 1.0 } else { -1.0 }), "back", b)
    }));
    x.push(on_side(&jaguar_mask(cfg, 0.0, zf + 22.0, 3.6, -1.4, 0.4), "back", b));
    x.extend(
        [-6.4, 6.4]
            .into_iter()
            .map(|u| on_side(&step_fret(cfg, u, zf + 22.0, 2.4, -0.8, 0.4, if u > 0.0 { 1.0 } else { -1.0 }), "back", b)),
    );
    // throne: bench with a jaguar head, forelegs, spots and tail
    let tb = [-6.5, 6.5, 9.4, i[3]];
    let zs = zf + 5.4;
    let mut th = vec![
        bx(tb[0], tb[1], tb[2], tb[3], zf - 0.2, zs),
        bx(-7.0, 7.0, 9.0, i[3], zs - 0.1, zs + 1.0),
        cyl_x(i[3] - 1.5, zs + 2.0, 1.5, -5.6, 5.6, 24),
    ];
    th.push(on_side(&jaguar_mask(cfg, 0.0, zf + 3.2, 2.8, -1.6, 0.4), "front", tb));
    for q in [-1.0, 1.0] {
        let px = q * 5.0;
        th.push(hull(&[
            ball(cfg, px, 8.4, zf + 0.8, 1.4, [1.0, 1.25, 0.6], 16),
            ball(cfg, px, 9.6, zf + 4.4, 1.15, [1.0, 1.0, 1.0], 14),
        ]));
        th.extend(
            [-0.8, 0.0, 0.8].into_iter().map(|d| ball(cfg, px + d, 6.9, zf + 0.5, cfg.pick(0.55, 0.7), [1.0, 1.2, 0.8], 10)),
        );
        th.extend(
            [[11.0, zf + 1.6], [13.2, zf + 3.4], [14.6, zf + 1.4], [12.0, zf + 4.2]]
                .into_iter()
                .map(|[y, z]| ball(cfg, q * 6.5, y, z, cfg.pick(0.5, 0.65), [0.6, 1.0, 1.0], 10)),
        );
    }
    th.extend(
        [-5.6, -2.8, 2.8, 5.6]
            .into_iter()
            .map(|u| ball(cfg, u, 9.0 + 0.05, zs + 0.6 + 0.0, cfg.pick(0.5, 0.65), [1.0, 0.6, 1.0], 10)),
    );
    th.push(balls(
        cfg,
        &[v(6.9, 14.6, zf + 0.9), v(6.9, 12.6, zf + 1.3), v(6.9, 10.8, zf + 2.4), v(6.9, 10.6, zf + 3.8), v(6.9, 11.6, zf + 4.6)],
        cfg.pick(0.6, 0.7),
        10,
    ));
    th.extend([
        bx(-5.0, 5.0, 1.6, 8.0, zf - 0.2, zf + 0.5),
        brazier(cfg, -6.6, -6.4, zf - 0.1, 6.0, 2.2),
        brazier(cfg, 6.6, -6.4, zf - 0.1, 6.0, 2.2),
    ]);
    // woven mat
    let mat = if cfg.fdm {
        Vec::new()
    } else {
        (1..6)
            .map(|k| bx(-5.0 + 1.8 * k as f64 - 0.15, -5.0 + 1.8 * k as f64 + 0.15, 1.2, 8.4, zf + 0.2, zf + 1.0))
            .collect::<Vec<_>>()
    };
    // left room: sleeping bench, jars, stool; right room: store
    let lb = [i[0] + 0.0, xp[0] - 1.2, 10.4, i[3]];
    let mut fu = vec![
        bx(lb[0], lb[1], lb[2], lb[3], zf - 0.2, zf + 5.0),
        on_side(&cornice(side_len("front", lb), zf + 3.6, 0.5, 1.4, false), "front", lb),
        cyl_x(12.4, zf + 6.0, 1.3, lb[0] + 1.5, lb[0] + 8.5, 20),
    ];
    fu.extend([-6.0, -2.0, 2.0, 6.0].into_iter().enumerate().map(|(k, u)| {
        on_side(&step_fret(cfg, u, zf + 1.9, cfg.pick(1.4, 1.5), -0.6, 0.4, if k % 2 != 0 { 1.0 } else { -1.0 }), "front", lb)
    }));
    fu.extend([
        jar(cfg, -26.6, -6.4, zf, 2.0, 5.4),
        jar(cfg, -22.6, -6.8, zf, 1.9, 4.2),
        bowl(cfg, -14.4, -7.0, zf, 1.8, 1.6, "fruit"),
        bowl(cfg, -18.0, 7.6, zf, 1.6, 1.4, "fruit"),
        lathe(cfg, &[[0.0, -0.2], [1.8, -0.2], [1.2, 1.0], [1.2, 2.6], [2.0, 3.2], [2.0, 3.8], [0.0, 3.8]], -20.0, 1.0, zf, 20),
    ]);
    fu.extend([14.2, 18.6, 23.0, 26.8].into_iter().map(|x0| jar(cfg, x0, 12.6, zf, 2.0, 5.2)));
    fu.extend([
        jar(cfg, 26.6, 8.0, zf, 1.9, 4.0),
        bowl(cfg, 14.6, -7.0, zf, 1.8, 1.6, "fruit"),
        bowl(cfg, 18.6, -7.4, zf, 1.6, 1.4, "fruit"),
        brazier(cfg, 26.4, -6.4, zf - 0.1, 5.6, 2.2),
    ]);
    fu.extend([(0, 6.4), (0, 3.8), (1, 5.1)].into_iter().map(|(k, y)| cyl_x(y, zf + 1.0 + 1.9 * k as f64, 1.2, 20.0, 26.0, 20)));
    let base = diff(&union(&[vec![base.clone()], th, fu, x].concat()), &mat);
    // stair foot: serpent heads; overgrowth
    let base = union(
        &[
            vec![base.clone()],
            [-1.0, 1.0].into_iter().map(|q| serpent_head(cfg, q * 9.2, -23.4, PH - 0.1, 0.8, 0.0)).collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let sb = Surface::new(&base);
    let gr = vec![
        vine(
            cfg,
            &sb,
            &[[-30.4, zf + 1.0], [-29.6, zf + 9.0], [-31.0, zf + 18.0], [-29.8, zf + 28.0]],
            &mut rng,
            Some(0.0),
            2,
            3.0,
            1.6,
        ),
        vine(
            cfg,
            &sb,
            &[[30.2, zf + 1.0], [31.0, zf + 10.0], [29.6, zf + 20.0], [30.6, zf + 28.0]],
            &mut rng,
            Some(0.0),
            2,
            3.0,
            1.6,
        ),
        vine(
            cfg,
            &sb,
            &[[-10.3, zf + 1.0], [-11.2, zf + 9.0], [-9.6, zf + 18.0], [-10.8, zf + 27.0]],
            &mut rng,
            Some(0.0),
            2,
            3.0,
            1.6,
        ),
        root(
            cfg,
            &sb,
            &[[-6.0, zf + 0.5], [-9.6, zf + 10.0], [-7.0, zf + 22.0], [-9.6, zf + 37.0]],
            Some(180.0),
            1.9,
            0.9,
            1.8,
            0.25,
        ),
        vine(
            cfg,
            &sb,
            &[[12.0, zf + 1.0], [8.0, zf + 9.0], [11.0, zf + 18.0], [7.0, zf + 28.0], [10.0, zf + 37.0]],
            &mut rng,
            Some(180.0),
            2,
            3.0,
            1.6,
        ),
        vine(
            cfg,
            &sb,
            &[[-22.0, zf + 1.0], [-26.0, zf + 10.0], [-22.0, zf + 22.0], [-26.0, zf + 31.0]],
            &mut rng,
            Some(180.0),
            2,
            3.0,
            1.6,
        ),
        vine(
            cfg,
            &sb,
            &[[8.0, zf + 1.0], [11.0, zf + 10.0], [7.0, zf + 20.0], [10.0, zf + 30.0]],
            &mut rng,
            Some(90.0),
            2,
            3.0,
            1.6,
        ),
        vine(
            cfg,
            &sb,
            &[[-6.0, zf + 1.0], [-10.0, zf + 9.0], [-6.0, zf + 20.0], [-9.0, zf + 31.0]],
            &mut rng,
            Some(-90.0),
            2,
            3.0,
            1.6,
        ),
        root(
            cfg,
            &sb,
            &[[9.0, zf + 0.5], [6.5, zf + 12.0], [9.4, zf + 26.0], [7.0, zf + 37.0]],
            Some(-90.0),
            1.7,
            0.9,
            1.8,
            0.25,
        ),
        vine(cfg, &sb, &[[-34.0, 3.0], [-30.0, 7.0], [-34.0, 10.0]], &mut rng, Some(0.0), 2, 3.0, 1.6),
        vine(cfg, &sb, &[[30.0, 3.0], [34.0, 6.0], [31.0, 10.0]], &mut rng, Some(0.0), 2, 3.0, 1.6),
        root(cfg, &sb, &[[26.0, 3.0], [22.0, 7.0], [25.0, 10.0]], Some(0.0), 1.5, 0.8, 1.8, 0.25),
        vine(cfg, &sb, &[[20.0, 3.0], [16.0, 7.0], [19.0, 10.0]], &mut rng, Some(180.0), 2, 3.0, 1.6),
        vine(cfg, &sb, &[[-15.0, 3.0], [-19.0, 7.0], [-14.0, 10.0]], &mut rng, Some(180.0), 2, 3.0, 1.6),
        fern(cfg, -33.6, -22.4, PH + 0.2, 3.4, &mut rng, 8),
        broadleaf(cfg, 33.6, -22.4, PH + 0.2, 3.4, &mut rng, 5, 52.0),
        fern(cfg, -26.0, -22.6, PH + 0.2, 2.8, &mut rng, 7),
        broadleaf(cfg, 26.0, -22.6, PH + 0.2, 2.8, &mut rng, 5, 52.0),
        litter(cfg, &sb, &[[-36.4, -12.0, -24.4, -21.0], [12.0, 36.4, -24.4, -21.0]], 16, &mut rng, [2.6, 3.8]),
    ];
    let base = &union(&[vec![base.clone()], gr].concat()) ^ &bx(-38.0, 38.0, -25.3, 25.3, 0.0, 200.0);
    // roof: vault, frieze, comb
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
        flags(cfg, rb[0] + 1.2, rb[1] - 1.2, rb[2] + 1.2, yc - 3.6, zr, &mut rng, 6.0, 0.4),
        flags(cfg, rb[0] + 1.2, rb[1] - 1.2, yc + 3.6, rb[3] - 1.2, zr, &mut rng, 6.0, 0.4),
    ];
    let roof = diff(&union(&roof), &[vault, rj].concat());
    let mut fz = Vec::new();
    let zc = zw + 8.6;
    for s in SIDES.iter().copied() {
        let ls = side_len(s, rb);
        fz.extend([
            on_side(&cornice(ls, zw + 3.0, 0.6, 1.0, true), s, rb),
            on_side(&cornice(ls - 0.1, zr - 3.9, 0.4, 0.6, true), s, rb),
        ]);
        let n = (((ls - 6.0) / 8.6).round_ties_even() as i64).max(2);
        let us =
            linspace(-ls / 2.0 + 3.0 + (ls - 6.0) / n as f64 / 2.0, ls / 2.0 - 3.0 - (ls - 6.0) / n as f64 / 2.0, n as usize)
                .collect::<Vec<_>>();
        for (k, u) in us.iter().copied().enumerate() {
            let kind = if matches!(s, "front" | "back") { k % 4 } else { (k + 1) % 4 };
            if kind == 0 {
                fz.push(on_side(&jaguar_mask(cfg, u, zc, 3.0, -0.9, 0.4), s, rb));
            } else if kind == 2 {
                fz.push(on_side(&sun_disk(cfg, u, zc, 3.4, -0.9, 0.4, 16), s, rb));
            } else {
                fz.push(on_side(
                    &step_fret(cfg, u, zc, cfg.pick(2.4, 2.7), -0.8, 0.4, if kind == 1 { 1.0 } else { -1.0 }),
                    s,
                    rb,
                ));
            }
        }
        fz.extend(
            arange(-ls / 2.0 + 2.0, ls / 2.0 - 1.5, 3.0)
                .into_iter()
                .map(|u| on_side(&cyl_y(u, zr - 5.0, cfg.pick(0.55, 0.65), -0.6, 0.4, 12), s, rb)),
        );
    }
    // roof comb: pierced, stepped crest, a sun face on each side
    let zb = zr - 0.3;
    let comb = union(&[
        bx(-20.0, 20.0, yc - 2.2, yc + 2.2, zb, zr + 10.0),
        bx(-16.0, 16.0, yc - 2.2, yc + 2.2, zr + 9.9, zr + 12.6),
        bx(-9.0, 9.0, yc - 2.2, yc + 2.2, zr + 12.5, zr + 14.8),
        frustum(&[-21.4, 21.4, yc - 3.4, yc + 3.4], zb, &[-20.0, 20.0, yc - 2.2, yc + 2.2], zr + 1.4),
    ]);
    let pier = [-15.6, -8.4, 8.4, 15.6]
        .into_iter()
        .map(|u| corbel(cfg, u, zr + 2.0, 3.6, 7.4, yc - 6.0, yc + 6.0, 0.0, 4, Some(1.2)))
        .collect::<Vec<_>>();
    let comb = diff(&comb, &pier);
    let mut co = vec![
        sun_disk(cfg, 0.0, zr + 5.8, 4.4, -0.8, 0.4, 16).translate(0.0, yc - 2.2, 0.0),
        sun_disk(cfg, 0.0, zr + 5.8, 4.4, -0.8, 0.4, 16).rotate(0.0, 0.0, 180.0).translate(0.0, yc + 2.2, 0.0),
    ];
    co.extend([
        jaguar_mask(cfg, 0.0, zr + 12.9, 2.0, -0.6, 0.4).translate(0.0, yc - 2.2, 0.0),
        jaguar_mask(cfg, 0.0, zr + 12.9, 2.0, -0.6, 0.4).rotate(0.0, 0.0, 180.0).translate(0.0, yc + 2.2, 0.0),
    ]);
    co.extend(
        [-12.6, -5.6, 5.6, 12.6].into_iter().map(|u| {
            step_fret(cfg, u, zr + 11.25, 1.5, -0.6, 0.4, if u > 0.0 { 1.0 } else { -1.0 }).translate(0.0, yc - 2.2, 0.0)
        }),
    );
    co.extend([-12.6, -5.6, 5.6, 12.6].into_iter().map(|u| {
        step_fret(cfg, u, zr + 11.25, 1.5, -0.6, 0.4, if u > 0.0 { 1.0 } else { -1.0 }).rotate(0.0, 0.0, 180.0).translate(
            0.0,
            yc + 2.2,
            0.0,
        )
    }));
    let roof = union(&[vec![roof.clone()], fz, vec![comb], co].concat());
    let sr = Surface::new(&roof);
    let gro = vec![
        vine(
            cfg,
            &sr,
            &[[-31.6, zw + 2.0], [-30.4, zw + 7.0], [-32.4, zw + 12.0], [-31.0, zr]],
            &mut rng,
            Some(0.0),
            2,
            3.0,
            1.6,
        ),
        vine(cfg, &sr, &[[26.0, zw + 2.0], [24.0, zw + 8.0], [26.6, zw + 14.0]], &mut rng, Some(0.0), 2, 3.0, 1.6),
        vine(cfg, &sr, &[[-10.0, zw + 2.0], [-12.0, zw + 8.0], [-9.0, zw + 14.0]], &mut rng, Some(90.0), 2, 3.0, 1.6),
        vine(cfg, &sr, &[[4.0, zw + 2.0], [7.0, zw + 7.0], [3.6, zw + 13.0]], &mut rng, Some(180.0), 2, 3.0, 1.6),
        root(cfg, &sr, &[[-16.0, zw + 1.4], [-18.0, zw + 8.0], [-15.0, zr - 1.0]], Some(180.0), 1.5, 0.8, 1.8, 0.25),
        vine(cfg, &sr, &[[-28.0, 0.0], [-24.0, 6.0], [-26.0, 14.0]], &mut rng, None, 2, 3.0, 1.6),
    ];
    let roof = &union(&[vec![roof.clone()], gro].concat()) ^ &bx(-38.0, 38.0, -25.3, 25.3, zw, 200.0);
    filled(vec![("base", base), ("roof", roof)])
}

/// Rod through points, as hulls of consecutive balls.
fn balls(cfg: &Cfg, pts: &[V3], r: f64, seg: i64) -> Manifold {
    let b = pts.iter().copied().map(|p| ball(cfg, p[0], p[1], p[2], r, [1.0, 1.0, 1.0], seg as usize)).collect::<Vec<_>>();
    union(&b[..b.len() - 1].iter().zip(&b[1..]).map(|(p, q)| hull(&[p.clone(), q.clone()])).collect::<Vec<_>>())
}
