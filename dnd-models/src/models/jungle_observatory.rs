//! Star Observatory (#123), 2x2. Pieces: base (platform, tower, spiral stair), dome.
use crate::geom::{v, V3};
use crate::kits::jungle::{
    bowl, brazier, broadleaf, corbel, corbel_frame, fern, flags, jaguar_mask, jar, jungle_plate, litter, ring_joints, root,
    stair, step_fret, sun_disk, tier, vine, Surface,
};
use crate::kits::underdark::{ball, filled, inset, lathe, polar, turn, up, Area, PH};
use crate::kits::village::{arange, bx, cone, cyl, cyl_y, diff, hull, hull_points, union, CLEAR};
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 123;
    let mut rng = Rng::new(seed as u64);
    let rf = [-23.0, 23.0, -18.6, 23.6];
    let zf = PH + 7.0;
    let (ro, ri) = (17.4, 14.2);
    let (cx, cy) = (0.0, 4.0);
    // wall top
    let zw = zf + 40.0;
    let w = 11.0;
    let plate = jungle_plate(
        cfg,
        2.0,
        2.0,
        seed,
        &[Area::Rect(inset(rf, -0.3)), Area::Rect([-9.0, 9.0, -26.0, -18.0])],
        Vec::new(),
        0.8,
        0.2,
        &[],
        0.3,
    );
    let m = vec![
        plate,
        tier(
            cfg,
            rf,
            PH,
            zf,
            "mixed",
            &mut rng,
            &[("front", [-w / 2.0 - 3.6, w / 2.0 + 3.6])],
            0.4,
            &["front", "right", "back", "left"],
        ),
        stair(cfg, 0.0, w, -24.2, PH, -18.0, zf, 4, 2.4, 1.3),
    ];
    let seg = cfg.seg(96);
    let tower = vec![
        lathe(
            cfg,
            &[
                [0.0, zf - 0.3],
                [ro + 1.6, zf - 0.3],
                [ro + 1.6, zf + 1.6],
                [ro, zf + 3.2],
                [ro, zf + 33.0],
                [ro + 1.3, zf + 34.3],
                [ro + 1.3, zf + 36.4],
                [ro + 0.4, zf + 37.3],
                [ro + 0.4, zw],
                [0.0, zw],
            ],
            cx,
            cy,
            0.0,
            96,
        ),
        lathe(
            cfg,
            &[[0.0, zw - 0.5], [ro - 0.4, zw - 0.5], [ro - 0.4, zw], [ri + 1.2, zw + 1.6], [0.0, zw + 1.6]],
            cx,
            cy,
            0.0,
            96,
        ),
    ];
    let jo = vec![ring_joints(cfg, cx, cy, ro, zf + 3.2, zf + 32.6, &mut rng, 4.9, 13, 0.35)];
    // inner joints
    let mut ij = Vec::new();
    let g = cfg.pick(0.35, 0.55);
    for (i, z) in arange(zf + 5.0, zf + 38.0, 5.0).into_iter().enumerate() {
        ij.push(cyl(cx, cy, z - g / 2.0, ri + 0.35, g, seg));
        ij.extend((0..11).map(|k| {
            turn(
                &bx(-g / 2.0, g / 2.0, -ri - 0.35, -ri + 1.0, z - 5.0, z),
                cx,
                cy,
                360.0 / 11.0 * (k as f64 + 0.5 * (i % 2) as f64),
            )
        }));
    }
    let bore = vec![cyl(cx, cy, zf, ri, 80.0, seg)];
    // star chart: sky rings, a compass star and constellations sunk in the floor
    let d = 0.5;
    let mut ch = [12.0, 9.2, 4.6]
        .into_iter()
        .map(|q| &cyl(cx, cy, zf - d, q + g / 2.0, 3.0, seg) - &cyl(cx, cy, zf - 2.0, q - g / 2.0, 6.0, seg))
        .collect::<Vec<_>>();
    ch.extend((0..360).step_by(20).map(|a| turn(&bx(-g / 2.0, g / 2.0, -12.0, -9.2, zf - d, zf + 1.0), cx, cy, a as f64)));
    ch.extend((0..360).step_by(45).map(|a| {
        turn(
            &hull_points(
                &[zf - d, zf + 1.0]
                    .into_iter()
                    .flat_map(|z| [[-1.0, -1.2], [1.0, -1.2], [0.0, -3.9]].into_iter().map(move |[q, y]| v(q, y, z)))
                    .collect::<Vec<_>>(),
            ),
            cx,
            cy,
            a as f64,
        )
    }));
    let stars = vec![
        vec![[-6.4, 4.4], [-4.0, 6.8], [-0.6, 6.0], [2.4, 7.4]],
        vec![[5.6, 3.6], [7.4, 0.2], [5.6, -2.8]],
        vec![[-7.2, 0.4], [-6.0, -3.0], [-3.0, -6.0], [0.8, -7.2], [3.4, -5.6]],
    ];
    for c in &stars {
        ch.extend(c.iter().copied().map(|[a, b]| cyl(cx + a, cy + b, zf - d, 0.85, 3.0, 14)));
        for (p, q) in c[..c.len() - 1].iter().copied().zip(c[1..].iter().copied()) {
            ch.push(hull(&[p, q].map(|[a, b]| cyl(cx + a, cy + b, zf - 0.4, g / 2.0, 3.0, 8))));
        }
    }
    // door through the wall, sighting slots
    let (dw, dh) = (11.0, 30.0);
    let yd = -(ro.powi(2) - (dw / 2.0 + 2.0_f64).powi(2)).sqrt();
    let mut fr = vec![corbel_frame(cfg, 0.0, zf, dw, dh, yd, -ri + 1.0, 1.4, 2.2, false).translate(cx, cy, 0.0)];
    let mut cu = vec![
        corbel(cfg, 0.0, zf, dw, dh, -40.0, -8.0, 0.0, 4, None).translate(cx, cy, 0.0),
        flags(cfg, -9.0, 9.0, -25.0, -20.0, PH, &mut rng, 5.0, 0.4),
    ];
    let (zs, sh) = (zf + 23.4, 7.4);
    let az = [50.0, 90.0, 130.0, 180.0, 230.0, 270.0, 310.0];
    for a in az {
        fr.push(turn(&corbel_frame(cfg, 0.0, zs, 2.4, sh, -ro + 0.2, -ri + 0.6, 0.9, 1.6, true), cx, cy, a));
        cu.push(turn(&union(&[corbel(cfg, 0.0, zs, 2.4, sh, -40.0, -8.0, 0.0, 1, Some(1.0))]), cx, cy, a));
    }
    // spiral stair inside, growing out of the wall; undersides 45 degrees
    let (n, da, rise) = (15, 14.5, 1.34);
    let (a0, sw) = (32.0, 5.4);
    let mut st = Vec::new();
    for k in 0..n {
        let (a, z) = (a0 + da * k as f64, zf + rise * (k + 1) as f64);
        let q = [-1.0, 1.0].into_iter().map(|e| polar(cx, cy, ri - sw, a + e * da * 0.62)).collect::<Vec<_>>();
        let p = [-1.0, 1.0].into_iter().map(|e| polar(cx, cy, ri + 1.2, a + e * da * 0.66)).collect::<Vec<_>>();
        st.push(hull_points(
            &[
                {
                    let mut list = Vec::new();
                    for c in q.iter().copied() {
                        for zz in [(zf - 0.3).max(z - 1.5), z] {
                            list.push(up(c, zz));
                        }
                    }
                    list
                },
                {
                    let mut list = Vec::new();
                    for c in p.iter().copied() {
                        for zz in [(zf - 0.3).max(z - 1.5 - sw - 1.2), z] {
                            list.push(up(c, zz));
                        }
                    }
                    list
                },
            ]
            .concat(),
        ));
    }
    let al = a0 + da * (n as f64 - 0.2);
    let zl = zf + rise * n as f64;
    let lnd = (0..5)
        .map(|i| {
            hull_points(
                &[
                    [al + (i * 13) as f64, al + ((i + 1) * 13) as f64 + 0.5]
                        .into_iter()
                        .flat_map(|e| [zl - 1.5, zl].into_iter().map(move |zz| up(polar(cx, cy, ri - sw, e), zz)))
                        .collect::<Vec<_>>(),
                    [al + (i * 13) as f64 - 1.0, al + ((i + 1) * 13) as f64 + 1.0]
                        .into_iter()
                        .flat_map(|e| [zl - 2.7 - sw, zl].into_iter().map(move |zz| up(polar(cx, cy, ri + 1.2, e), zz)))
                        .collect::<Vec<_>>(),
                ]
                .concat(),
            )
        })
        .collect::<Vec<_>>();
    let core = diff(&union(&[vec![diff(&union(&tower), &[jo, ij].concat())], fr].concat()), &[bore, cu].concat());
    let base = diff(
        &union(&m),
        &[vec![&flags(cfg, -20.6, 20.6, -17.2, 22.0, zf, &mut rng, 6.5, 0.4) - &cyl(cx, cy, 0.0, ro, 50.0, 48)], ch].concat(),
    );
    let inner = &union(&[st, lnd].concat()) ^ &cyl(cx, cy, 0.0, ri + 1.0, 200.0, seg);
    let base = union(&[
        base.clone(),
        core,
        diff(&inner, &[corbel(cfg, 0.0, zf, dw + 0.5, dh, -40.0, -10.4, 0.0, 4, None).translate(cx, cy, 0.0)]),
    ]);
    // carved band: suns, serpents; figures beside the door
    let zb = zf + 35.35;
    let mut x = {
        let mut list = Vec::new();
        for a in (0..360).step_by(15) {
            if a % 45 != 0 {
                list.push(turn(&cyl_y(0.0, zb, 0.8, -ro - 1.9, -ro, 16), cx, cy, a as f64));
            }
        }
        list
    };
    x.extend((0..360).step_by(45).map(|a| turn(&sun_disk(cfg, 0.0, zb, 2.6, -ro - 2.3, -ro, 12), cx, cy, a as f64)));
    x.extend(
        [70, -70, 180].into_iter().map(|a| turn(&jaguar_mask(cfg, 0.0, zf + 11.0, 3.0, -ro - 1.0, -ro + 1.2), cx, cy, a as f64)),
    );
    x.extend([110, -110, 145, -145, 40, -40].into_iter().map(|a| {
        turn(&step_fret(cfg, 0.0, zf + 11.0, 2.2, -ro - 0.7, -ro + 1.0, if a > 0 { 1.0 } else { -1.0 }), cx, cy, a as f64)
    }));
    // sighting staff and a stool inside, jars outside
    x.extend([
        lathe(
            cfg,
            &[[0.0, 0.0], [2.2, 0.0], [2.2, 0.6], [1.0, 1.4], [0.9, 4.4], [2.0, 5.4], [2.0, 6.0], [0.0, 6.0]],
            cx,
            cy,
            zf - 0.1,
            20,
        ),
        sun_disk(cfg, 0.0, 0.0, 2.6, -0.7, 0.7, 10).rotate(-35.0, 0.0, 0.0).translate(cx, cy, zf + 7.8),
    ]);
    x.extend([
        bowl(cfg, -20.2, -15.4, zf - 0.1, 1.7, 1.5, "fruit"),
        jar(cfg, 20.0, -15.2, zf - 0.1, 1.8, 5.0),
        jar(cfg, 16.2, -16.0, zf - 0.1, 1.4, 3.4),
        brazier(cfg, 20.0, 20.8, zf - 0.1, 4.4, 1.9),
        jar(cfg, -20.2, 20.6, zf - 0.1, 1.8, 4.4),
    ]);
    let base = union(&[vec![base.clone()], x].concat());
    let sf = Surface::new(&base);
    let gr = vec![
        vine(
            cfg,
            &sf,
            &[[-13.0, zf + 1.0], [-11.4, zf + 9.0], [-14.0, zf + 18.0], [-12.0, zf + 30.0]],
            &mut rng,
            Some(0.0),
            2,
            3.0,
            1.6,
        ),
        vine(
            cfg,
            &sf,
            &[[10.0, zf + 1.0], [8.0, zf + 8.0], [11.0, zf + 16.0], [7.0, zf + 24.0], [9.0, zf + 33.0]],
            &mut rng,
            Some(180.0),
            2,
            3.0,
            1.6,
        ),
        vine(
            cfg,
            &sf,
            &[[-5.0, zf + 1.0], [-9.0, zf + 7.0], [-8.0, zf + 16.0], [-12.0, zf + 22.0]],
            &mut rng,
            Some(90.0),
            2,
            3.0,
            1.6,
        ),
        vine(
            cfg,
            &sf,
            &[[7.0, zf + 1.0], [8.0, zf + 9.0], [4.0, zf + 17.0], [6.0, zf + 21.0]],
            &mut rng,
            Some(-90.0),
            2,
            3.0,
            1.6,
        ),
        root(
            cfg,
            &sf,
            &[[-7.0, zf + 0.5], [-9.0, zf + 9.0], [-6.0, zf + 18.0], [-9.0, zf + 32.0]],
            Some(180.0),
            1.9,
            0.9,
            1.8,
            0.25,
        ),
        root(cfg, &sf, &[[-7.0, zf + 9.0], [-3.0, zf + 4.0], [-1.0, zf + 0.5]], Some(180.0), 1.3, 0.8, 1.8, 0.25),
        root(
            cfg,
            &sf,
            &[[13.0, zf + 0.6], [12.0, zf + 9.0], [14.0, zf + 18.0], [12.0, zf + 31.0]],
            Some(0.0),
            1.7,
            0.9,
            1.8,
            0.25,
        ),
        vine(cfg, &sf, &[[-20.0, 3.0], [-17.0, 8.0]], &mut rng, Some(0.0), 2, 3.0, 1.6),
        vine(cfg, &sf, &[[17.0, 3.0], [20.0, 8.0]], &mut rng, Some(90.0), 2, 3.0, 1.6),
        vine(cfg, &sf, &[[-14.0, 3.0], [-18.0, 8.0]], &mut rng, Some(180.0), 2, 3.0, 1.6),
        vine(cfg, &sf, &[[4.0, 3.0], [0.0, 8.0]], &mut rng, Some(-90.0), 2, 3.0, 1.6),
        fern(cfg, -21.4, -21.8, PH + 0.2, 4.4, &mut rng, 8),
        broadleaf(cfg, 21.2, -22.0, PH + 0.2, 4.4, &mut rng, 5, 52.0),
        litter(cfg, &sf, &[[-24.0, -10.0, -24.4, -20.0], [10.0, 24.0, -24.4, -20.0]], 12, &mut rng, [2.6, 3.8]),
    ];
    let base = union(&[vec![base.clone()], gr].concat());
    // dome: three corbelled courses, a viewing slit, knobbed crown; hollow is a 45-degree cone
    let c = CLEAR + 0.1;
    let rr = |a: f64| ro - 0.4 + a;
    let dome = lathe(
        cfg,
        &[
            [0.0, zw],
            [rr(1.4), zw],
            [rr(2.0), zw + 0.8],
            [rr(2.0), zw + 2.4],
            [rr(0.6), zw + 3.4],
            [rr(0.1), zw + 6.2],
            [rr(-1.6), zw + 9.2],
            [rr(-2.4), zw + 9.3],
            [rr(-5.0), zw + 13.0],
            [rr(-6.0), zw + 13.1],
            [rr(-10.0), zw + 16.6],
            [rr(-11.6), zw + 16.7],
            [rr(-12.4), zw + 18.4],
            [rr(-14.4), zw + 19.4],
            [rr(-14.0), zw + 21.0],
            [rr(-15.2), zw + 22.6],
            [0.0, zw + 23.0],
        ],
        cx,
        cy,
        0.0,
        96,
    );
    let hol = cone(cx, cy, zw - 0.01, rr(c), 0.05, rr(c) + 0.0, seg);
    let ribs = (30..331)
        .step_by(30)
        .map(|a| {
            turn(
                &hull_points(&{
                    let mut list = Vec::new();
                    for q in [-0.8, 0.8] {
                        for [y, z] in [
                            [-rr(1.2), zw + 3.0],
                            [-rr(0.9), zw + 6.4],
                            [-rr(-1.0), zw + 9.8],
                            [-rr(-4.4), zw + 13.6],
                            [-rr(-9.6), zw + 17.2],
                            [-rr(-11.0), zw + 16.0],
                            [-rr(-2.0), zw + 3.2],
                        ] {
                            list.push(v(q, y, z));
                        }
                    }
                    list
                }),
                cx,
                cy,
                a as f64,
            )
        })
        .collect::<Vec<_>>();
    let slit = vec![hull_points(
        &[-1.0, 1.0]
            .into_iter()
            .flat_map(|s| {
                [cy - 30.0, cy - 2.0].into_iter().flat_map(move |y| {
                    [[1.7, zw + 4.6], [1.7, zw + 11.0], [0.7, zw + 12.6]].into_iter().map(move |[q, z]| v(cx + s * q, y, z))
                })
            })
            .collect::<Vec<_>>(),
    )];
    let sfr = vec![hull_points(&{
        let mut list = Vec::new();
        for s in [-1.0, 1.0] {
            for V3([y, z, q]) in [
                v(cy - rr(1.0), zw + 2.6, 3.4),
                v(cy - rr(1.0), zw + 6.4, 3.4),
                v(cy - rr(-0.4), zw + 10.6, 3.2),
                v(cy - rr(-3.6), zw + 14.6, 2.2),
                v(cy - rr(-5.0), zw + 2.6, 3.4),
                v(cy - rr(-8.0), zw + 14.0, 2.2),
            ] {
                list.push(v(cx + s * q, y, z));
            }
        }
        list
    })];
    let stud = (0..360)
        .step_by(15)
        .map(|a| turn(&ball(cfg, 0.0, -rr(2.0), zw + 1.6, 0.8, [1.0, 1.0, 1.0], 12), cx, cy, a as f64))
        .collect::<Vec<_>>();
    let dome = diff(&union(&[vec![dome.clone()], ribs, sfr, stud].concat()), &[vec![hol], slit].concat());
    let sd = Surface::new(&dome);
    let dome = union(&[
        dome.clone(),
        vine(
            cfg,
            &sd,
            &[[6.0, zw + 1.5], [8.0, zw + 7.0], [5.0, zw + 12.0], [7.0, zw + 15.0]],
            &mut rng,
            Some(180.0),
            2,
            3.0,
            1.6,
        ),
        vine(cfg, &sd, &[[-9.0, zw + 1.5], [-6.0, zw + 7.0], [-8.0, zw + 12.0]], &mut rng, Some(90.0), 2, 3.0, 1.6),
        vine(cfg, &sd, &[[-8.0, zw + 1.5], [-10.0, zw + 6.0], [-7.0, zw + 11.0]], &mut rng, Some(0.0), 2, 3.0, 1.6),
    ]);
    let lim = bx(-25.2, 25.2, -25.2, 25.2, 0.0, 200.0);
    filled(vec![("base", &base ^ &lim), ("dome", &(&dome ^ &lim) ^ &bx(-50.0, 50.0, -50.0, 50.0, zw, 200.0))])
}
