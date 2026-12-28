//! Step Pyramid (#121), 3x3. Pieces: base (two steps round the burial chamber), upper (two steps), sanctum.
use crate::geom::{v, V3};
use crate::kits::deepworks::{on_side, side_len};
use crate::kits::jungle::{
    bowl, brazier, broadleaf, corbel, corbel_frame, course_joints, fern, flags, jaguar_mask, jar, jungle_plate, litter, root,
    serpent_band, serpent_head, stair, step_fret, sun_disk, tier, vine, Surface,
};
use crate::kits::underdark::{ball, filled, frustum, inset, Area, PH};
use crate::kits::village::{bx, cyl, cyl_y, diff, hull_points, union, CLEAR};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 121;
    let mut rng = Rng::new(seed as u64);
    // step height; joint between base and upper
    let (h, zb) = (9.0, 20.0);
    let r = vec![[-35.0, 35.0, -29.0, 35.0], [-29.4, 29.4, -23.4, 30.4], [-23.8, 23.8, -17.8, 25.8], [-18.2, 18.2, -12.2, 21.2]];
    // summit
    let zt = PH + 4.0 * h;
    // stair
    let w = 12.0;
    let sk = w / 2.0 + 2.4 + 1.2;
    let mot = vec!["fret", "stud", "mixed", "stud"];
    let t = r
        .iter()
        .copied()
        .enumerate()
        .map(|(i, r_)| {
            tier(
                cfg,
                r_,
                PH + i as f64 * h,
                PH + (i + 1) as f64 * h,
                mot[i],
                &mut rng,
                &[("front", [-sk, sk])],
                0.4,
                &["front", "right", "back", "left"],
            )
        })
        .collect::<Vec<_>>();
    let st = stair(cfg, 0.0, w, -33.6, PH, -12.4, zt, 18, 2.4, 1.5);
    let plate = jungle_plate(
        cfg,
        3.0,
        3.0,
        seed,
        &[Area::Rect(inset(r[0], -0.4)), Area::Rect([-10.0, 10.0, -39.0, -28.0])],
        Vec::new(),
        0.8,
        0.2,
        &[],
        0.3,
    );
    // base: chamber, kerb
    let inn = [-15.5, 15.5, -9.0, 18.0];
    let (k0, k1) = (inset(inn, -3.0), inset(inn, -1.2));
    let base = union(&[
        plate,
        t[0].clone(),
        t[1].clone(),
        between(&st, 0.0, zb),
        frustum(&k0, zb - 0.3, &inset(inn, -2.7), zb),
        frustum(&k0, zb - 0.01, &k1, zb + 1.8),
    ]);
    let mut cut = vec![
        bx(inn[0], inn[1], inn[2], inn[3], PH, 60.0),
        flags(cfg, inn[0], inn[1], inn[2], inn[3], PH, &mut rng, 6.5, 0.4),
        flags(cfg, -10.0, 10.0, -38.4, -34.6, PH, &mut rng, 5.0, 0.4),
    ];
    // chamber walls: masonry seen from inside
    for s in ["front", "right", "back", "left"] {
        cut.push(on_side(
            &course_joints(cfg, side_len(s, inn), PH, zb + 2.0, &mut rng, 4.6, 8.5, 0.35, 0.0).mirror([0.0, 1.0, 0.0]),
            s,
            inn,
        ));
    }
    let mut niche = Vec::new();
    for (s, us) in [("left", [-7.0, 7.0]), ("right", [-7.0, 7.0])] {
        for u in us {
            niche.push(on_side(
                &corbel(cfg, u, PH + 5.0, 6.0, 9.0, -3.0, 0.5, 0.0, 4, Some(2.4)).mirror([0.0, 1.0, 0.0]),
                s,
                inn,
            ));
        }
    }
    let base = diff(&base, &[cut, niche].concat());
    let mut x = Vec::new();
    // a jar or a mask in each niche
    for s in [-1.0, 1.0] {
        x.extend([jar(cfg, s * 17.0, 4.5 - 7.0, PH + 5.0, 1.5, 4.2), jar(cfg, s * 17.0, 4.5 + 7.0, PH + 5.0, 1.6, 3.8)]);
        x.push(cyl_y(0.0, 0.0, 2.2, 0.0, 1.4, 24).rotate(0.0, 0.0, s * 90.0).translate(s * 15.8, 4.5, PH + 9.5));
    }
    x.push(sun_disk(cfg, 0.0, 0.0, 4.4, 0.0, 1.6, 16).translate(0.0, 17.0, PH + 11.0));
    // carved sarcophagus with the ruler's figure on the lid, grave goods
    let (cx, cy) = (0.0, 5.5);
    x.extend([
        frustum(&[cx - 9.6, cx + 9.6, cy - 5.4, cy + 5.4], PH - 0.2, &[cx - 9.0, cx + 9.0, cy - 4.8, cy + 4.8], PH + 1.4),
        bx(cx - 8.4, cx + 8.4, cy - 4.2, cy + 4.2, PH + 1.3, PH + 5.4),
        bx(cx - 9.2, cx + 9.2, cy - 5.0, cy + 5.0, PH + 5.3, PH + 6.8),
    ]);
    x.extend(["front", "back"].into_iter().flat_map(|s| {
        [-6.2, -2.1, 2.1, 6.2].into_iter().map(move |u| {
            on_side(
                &step_fret(cfg, u, PH + 3.4, 1.35, -0.5, 0.3, if u > 0.0 { 1.0 } else { -1.0 }),
                s,
                [cx - 8.4, cx + 8.4, cy - 4.2, cy + 4.2],
            )
        })
    }));
    let z = PH + 6.7;
    x.extend([
        ball(cfg, cx - 5.4, cy, z + 0.3, 1.5, [1.15, 1.0, 0.9], 20),
        hull_points(
            &[
                v(-4.2, -2.3, 0.0),
                v(-4.2, 2.3, 0.0),
                v(2.0, -1.7, 0.0),
                v(2.0, 1.7, 0.0),
                v(-3.6, -1.5, 1.3),
                v(-3.6, 1.5, 1.3),
                v(1.6, -1.1, 1.1),
                v(1.6, 1.1, 1.1),
            ]
            .into_iter()
            .map(|V3([a, b, c])| v(cx + a, cy + b, z + c))
            .collect::<Vec<_>>(),
        ),
    ]);
    x.extend([-1.0, 1.0].into_iter().map(|s| {
        hull_points(
            &[
                v(1.4, 0.3, 0.0),
                v(1.4, 1.7, 0.0),
                v(6.6, 0.4, 0.0),
                v(6.6, 1.5, 0.0),
                v(1.6, 0.5, 1.1),
                v(1.6, 1.4, 1.1),
                v(6.4, 0.5, 1.0),
                v(6.4, 1.4, 1.0),
            ]
            .into_iter()
            .map(|V3([a, b, c])| v(cx + a, cy + s * b, z + c))
            .collect::<Vec<_>>(),
        )
    }));
    x.extend([cyl(cx - 1.6, cy, z + 0.6, 1.2, 1.1, 20), cyl(cx - 5.4, cy, z, 2.6, 0.7, 24)]);
    x.extend([100.0, 130.0, 160.0, 180.0, 200.0, 230.0, 260.0].map(f64::to_radians).to_vec().into_iter().map(|a| {
        hull_points(
            &[z - 0.1, z + 0.6]
                .into_iter()
                .flat_map(|zz| {
                    [[2.0, 0.6], [2.0, -0.6], [3.2, 0.45], [3.2, -0.45]]
                        .into_iter()
                        .map(move |[q, e]| v(cx - 5.4 + q * a.cos() - e * a.sin(), cy + q * a.sin() + e * a.cos(), zz))
                })
                .collect::<Vec<_>>(),
        )
    }));
    x.extend([
        jar(cfg, -13.0, -6.6, PH, 1.9, 5.2),
        jar(cfg, -8.8, -7.0, PH, 1.5, 3.8),
        bowl(cfg, 12.6, -6.4, PH, 2.0, 1.7, "fruit"),
        bowl(cfg, 8.0, -6.8, PH, 1.6, 1.4, "fruit"),
        jar(cfg, 13.0, 15.4, PH, 1.8, 5.6),
        jar(cfg, -13.0, 15.4, PH, 1.8, 4.6),
    ]);
    x.extend([-1.0, 1.0].into_iter().map(|s| serpent_head(cfg, s * 7.2, -32.5, PH - 0.1, 0.95, 0.0)));
    let base = union(&[vec![base.clone()], x].concat());
    // upper: two steps, hollow below with a 45-degree ceiling
    let g = CLEAR + 0.1;
    let hollow = vec![
        frustum(&inset(k0, -g), zb, &inset(k0, 13.0 - g), zb + 13.0),
        frustum(&inset(k0, -g - 0.6), zb - 0.3, &inset(k0, -g + 0.3), zb + 0.6),
    ];
    // sanctum, outside
    let s0 = [-11.4, 11.4, -8.4, 14.6];
    let s1 = inset(s0, 3.0);
    let up = union(&[t[2].clone(), t[3].clone(), between(&st, zb, 200.0)]);
    let up = &diff(&up, &[hollow, vec![flags(cfg, -16.6, 16.6, -10.8, 19.8, zt, &mut rng, 6.4, 0.4)]].concat())
        ^ &bx(-100.0, 100.0, -100.0, 100.0, zb, 200.0);
    let pad = inset(s1, g);
    let up = union(&[up.clone(), bx(pad[0], pad[1], pad[2], pad[3], zt - 0.5, zt + 1.4)]);
    let up = diff(&up, &[flags(cfg, pad[0], pad[1], pad[2], pad[3], zt + 1.4, &mut rng, 5.5, 0.4)]);
    let ax = vec![
        frustum(&[-5.4, 5.4, 6.0, 10.6], zt + 1.3, &[-4.8, 4.8, 6.4, 10.4], zt + 4.4),
        bx(-5.6, 5.6, 5.8, 10.8, zt + 4.3, zt + 5.7),
        bowl(cfg, -3.2, 8.2, zt + 5.6, 1.5, 1.4, "fruit"),
        bowl(cfg, 3.2, 8.2, zt + 5.6, 1.5, 1.4, "fruit"),
        jaguar_mask(cfg, 0.0, zt + 3.0, 1.9, 5.0, 6.6),
        brazier(cfg, 0.0, 8.4, zt + 5.6, 2.6, 1.6),
        jar(cfg, -6.4, -2.6, zt + 1.3, 1.4, 3.6),
        jar(cfg, 6.4, -2.4, zt + 1.3, 1.5, 4.0),
    ];
    let up = union(&[vec![up.clone()], ax].concat());
    // sanctum
    let zw = zt + 34.0;
    let b0 = inset(s0, -1.4);
    let top = inset(s0, 5.6);
    let san = vec![
        bx(s0[0], s0[1], s0[2], s0[3], zt, zw),
        frustum(&b0, zt, &b0, zt + 2.2),
        frustum(&b0, zt + 2.19, &s0, zt + 3.4),
        frustum(&s0, zw - 4.4, &inset(s0, -1.5), zw - 2.9),
        {
            let p = inset(s0, -1.5);
            bx(p[0], p[1], p[2], p[3], zw - 2.91, zw)
        },
        frustum(&inset(s0, -1.5), zw - 0.01, &top, zw + 7.0),
    ];
    let (dw, dh, dz) = (11.4, 30.0, zt);
    let inside = vec![bx(s1[0], s1[1], s1[2], s1[3], zt - 1.0, zw - 1.0), frustum(&s1, zw - 1.01, &inset(s1, 6.0), zw + 4.99)];
    let fr = vec![on_side(&corbel_frame(cfg, 0.0, dz, dw, dh, 0.0, 1.0, 1.0, 2.2, false), "front", s0)];
    let mut jo = ["front", "right", "back", "left"]
        .into_iter()
        .map(|s| on_side(&course_joints(cfg, side_len(s, s0), zt + 3.4, zw - 4.6, &mut rng, 4.8, 7.5, 0.35, 0.0), s, s0))
        .collect::<Vec<_>>();
    jo.extend(["right", "back", "left"].into_iter().map(|s| {
        on_side(&course_joints(cfg, side_len(s, s1), zt, zw - 1.0, &mut rng, 4.8, 7.5, 0.35, 0.0).mirror([0.0, 1.0, 0.0]), s, s1)
    }));
    let win = ["left", "right"]
        .into_iter()
        .flat_map(|s| {
            [0.0]
                .into_iter()
                .map(move |u| on_side(&corbel(cfg, u, zt + 14.0, 3.4, 9.0, -4.0, 6.0, 0.0, cfg.choose(2, 1), Some(1.6)), s, s0))
        })
        .collect::<Vec<_>>();
    let wfr = ["left", "right"]
        .into_iter()
        .map(|s| on_side(&corbel_frame(cfg, 0.0, zt + 14.0, 3.4, 9.0, 0.0, 1.0, 0.8, 1.8, true), s, s0))
        .collect::<Vec<_>>();
    let dd = cfg.pick(0.45, 0.6);
    // roof courses: a step cut into the slope, so no knife edge
    for z in [zw + 1.8, zw + 4.2] {
        let q = inset(s0, -1.5 + 7.1 * (z - zw) / 7.0);
        jo.push(
            &bx(-30.0, 30.0, -30.0, 30.0, z, z + dd + 0.6)
                - &{
                    let p = inset(q, dd * 7.1 / 7.0);
                    bx(p[0], p[1], p[2], p[3], z - 1.0, z + dd + 1.0)
                },
        );
    }
    let sanc = diff(
        &union(&[vec![diff(&union(&san), &jo)], fr, wfr].concat()),
        &[inside, win, vec![on_side(&corbel(cfg, 0.0, dz - 1.0, dw, dh + 1.0, -6.0, 6.0, 0.0, 4, None), "front", s0)]].concat(),
    );
    let e0 = inset(s0, -1.5);
    let zf = zw - 1.45;
    let mut orn = ["front", "back", "left", "right"]
        .into_iter()
        .flat_map(|s| {
            [-10.2, -6.1, 6.1, 10.2].into_iter().map(move |u| {
                on_side(&step_fret(cfg, u, zf, cfg.pick(1.3, 1.6), -0.7, 0.4, if u > 0.0 { 1.0 } else { -1.0 }), s, e0)
            })
        })
        .collect::<Vec<_>>();
    orn.extend(
        ["front", "back", "left", "right"].into_iter().map(|s| on_side(&jaguar_mask(cfg, 0.0, zf + 0.3, 2.5, -1.4, 0.4), s, e0)),
    );
    orn.push(on_side(&sun_disk(cfg, 0.0, zt + 17.0, 6.6, -1.1, 0.4, 16), "back", s0));
    orn.extend(
        ["left", "right"].into_iter().map(|s| on_side(&serpent_band(cfg, -8.6, 8.6, zt + 6.4, 4.0, -0.9, 0.4, 1.0), s, s0)),
    );
    orn.push(on_side(&serpent_band(cfg, -9.0, 9.0, zt + 6.6, 4.2, -0.9, 0.4, -1.0), "back", s0));
    // roof comb: pierced wall with a sun face
    let yc = (s0[2] + s0[3]) / 2.0;
    let zc = zw + 5.0;
    let comb = hull_points(
        &[
            [-8.4, zw + 2.6],
            [8.4, zw + 2.6],
            [-8.4, zc],
            [8.4, zc],
            [-8.4, zc + 9.0],
            [8.4, zc + 9.0],
            [-5.6, zc + 13.4],
            [5.6, zc + 13.4],
        ]
        .into_iter()
        .flat_map(|[q, z]| [-1.9, 1.9].into_iter().map(move |y| v(q, yc + y, z)))
        .collect::<Vec<_>>(),
    );
    let pier = [-6.3, 6.3]
        .into_iter()
        .map(|q| corbel(cfg, q, zc + 2.6, 2.0, 5.4, yc - 5.0, yc + 5.0, 0.0, 1, Some(0.8)))
        .collect::<Vec<_>>();
    let mut orn2 = vec![
        sun_disk(cfg, 0.0, 0.0, 4.9, 0.0, 1.6, 16).translate(0.0, yc - 2.7, zc + 7.4),
        sun_disk(cfg, 0.0, 0.0, 4.9, 0.0, 1.6, 16).rotate(0.0, 0.0, 180.0).translate(0.0, yc + 2.7, zc + 7.4),
    ];
    orn2.extend([[-7.2, 11.4], [7.2, 11.4], [-4.2, 15.4], [4.2, 15.4], [0.0, 16.2]].into_iter().map(|[q, top_]| {
        hull_points(
            &[
                v(-1.0, -1.6, zc + 8.4),
                v(1.0, -1.6, zc + 8.4),
                v(-1.0, 1.6, zc + 8.4),
                v(1.0, 1.6, zc + 8.4),
                v(-0.7, -1.2, zc + top_),
                v(0.7, -1.2, zc + top_),
                v(-0.7, 1.2, zc + top_),
                v(0.7, 1.2, zc + top_),
            ]
            .into_iter()
            .map(|V3([a, b, zz])| v(q + a, yc + b, zz))
            .collect::<Vec<_>>(),
        )
    }));
    let sanc = union(&[vec![sanc.clone()], orn, vec![diff(&comb, &pier)], orn2].concat());
    // overgrowth
    let (sb, su, ss) = (Surface::new(&base), Surface::new(&up), Surface::new(&sanc));
    let gr = vec![
        vine(cfg, &sb, &[[-31.0, 3.0], [-27.0, 8.0], [-29.0, 12.0], [-24.0, 19.0]], &mut rng, Some(0.0), 2, 3.0, 1.6),
        vine(cfg, &sb, &[[31.0, 3.0], [28.0, 9.0], [25.6, 14.0], [25.0, 19.0]], &mut rng, Some(0.0), 2, 3.0, 1.6),
        vine(cfg, &sb, &[[20.0, 3.0], [16.0, 9.0], [18.0, 13.0], [12.0, 19.0]], &mut rng, Some(90.0), 2, 3.0, 1.6),
        vine(cfg, &sb, &[[-24.0, 3.0], [-26.0, 9.0], [-21.0, 14.0], [-22.0, 19.0]], &mut rng, Some(-90.0), 2, 3.0, 1.6),
        vine(cfg, &sb, &[[-8.0, 3.0], [-4.0, 9.0], [-9.0, 13.0], [-6.0, 19.0]], &mut rng, Some(180.0), 2, 3.0, 1.6),
        vine(cfg, &sb, &[[22.0, 3.0], [18.0, 9.0], [20.0, 13.0], [15.0, 19.0]], &mut rng, Some(180.0), 2, 3.0, 1.6),
        root(cfg, &sb, &[[4.0, 2.6], [7.0, 8.0], [5.0, 12.0], [9.0, 19.0]], Some(180.0), 1.9, 1.0, 1.8, 0.25),
        root(cfg, &sb, &[[5.0, 9.0], [2.0, 5.0], [-1.0, 2.6]], Some(180.0), 1.4, 0.8, 1.8, 0.25),
        root(cfg, &sb, &[[-6.0, 2.6], [-9.0, 8.0], [-6.0, 13.0], [-8.0, 19.0]], Some(90.0), 1.8, 1.0, 1.8, 0.25),
        broadleaf(cfg, -35.0, -34.0, PH + 0.3, 5.2, &mut rng, 6, 52.0),
        fern(cfg, 34.4, -34.4, PH + 0.3, 5.6, &mut rng, 8),
        fern(cfg, -28.0, -34.4, PH + 0.3, 4.6, &mut rng, 8),
        broadleaf(cfg, 26.6, -34.6, PH + 0.3, 4.4, &mut rng, 5, 52.0),
        litter(
            cfg,
            &sb,
            &[[-37.0, -12.0, -37.0, -31.0], [12.0, 37.0, -37.0, -31.0], [-37.4, -36.4, -28.0, 34.0], [36.4, 37.4, -28.0, 34.0]],
            26,
            &mut rng,
            [2.6, 3.8],
        ),
    ];
    let base = &union(&[vec![base.clone()], gr].concat()) ^ &bx(-37.9, 37.9, -37.9, 37.9, 0.0, 100.0);
    let gu = vec![
        vine(cfg, &su, &[[-20.0, 21.0], [-17.0, 27.0], [-19.0, 31.0], [-14.0, 37.0]], &mut rng, Some(0.0), 2, 3.0, 1.6),
        vine(cfg, &su, &[[6.0, 21.0], [2.0, 27.0], [5.0, 31.0], [0.0, 37.0]], &mut rng, Some(90.0), 2, 3.0, 1.6),
        vine(cfg, &su, &[[-8.0, 21.0], [-12.0, 27.0], [-9.0, 32.0], [-12.0, 37.0]], &mut rng, Some(180.0), 2, 3.0, 1.6),
        vine(cfg, &su, &[[10.0, 21.0], [14.0, 26.0], [11.0, 31.0], [13.0, 37.0]], &mut rng, Some(-90.0), 2, 3.0, 1.6),
        root(cfg, &su, &[[6.0, 21.0], [9.0, 27.0], [5.0, 32.0], [8.0, 37.0]], Some(180.0), 1.6, 0.9, 1.8, 0.25),
    ];
    let gs = vec![
        vine(
            cfg,
            &ss,
            &[[-9.6, zt + 5.0], [-9.4, zt + 12.0], [-8.8, zt + 20.0], [-9.6, zt + 28.0]],
            &mut rng,
            Some(0.0),
            2,
            3.0,
            1.6,
        ),
        vine(
            cfg,
            &ss,
            &[[8.0, zt + 5.0], [6.0, zt + 13.0], [8.4, zt + 20.0], [6.0, zt + 29.0]],
            &mut rng,
            Some(90.0),
            2,
            3.0,
            1.6,
        ),
        vine(
            cfg,
            &ss,
            &[[-7.6, zt + 5.0], [-8.6, zt + 12.0], [-7.0, zt + 18.0], [-8.0, zt + 28.0]],
            &mut rng,
            Some(-90.0),
            2,
            3.0,
            1.6,
        ),
        root(
            cfg,
            &ss,
            &[[9.4, zt + 4.0], [9.0, zt + 12.0], [9.6, zt + 20.0], [8.4, zt + 29.0]],
            Some(180.0),
            1.3,
            0.8,
            1.8,
            0.25,
        ),
    ];
    filled(vec![
        ("base", base),
        ("upper", &union(&[vec![up], gu].concat()) ^ &bx(-100.0, 100.0, -100.0, 100.0, zb, 200.0)),
        ("sanctum", &union(&[vec![sanc], gs].concat()) ^ &bx(-100.0, 100.0, -100.0, 100.0, zt, 200.0)),
    ])
}

fn between(m: &Manifold, z0: f64, z1: f64) -> Manifold {
    m ^ &bx(-200.0, 200.0, -200.0, 200.0, z0, z1)
}
