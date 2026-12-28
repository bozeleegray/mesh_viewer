//! Sun Altar Platform (#122), 2x2. One piece: two steps, stairs front and back, sun disk altar, four braziers.
use crate::geom::{linspace, v};
use crate::kits::deepworks::on_side;
use crate::kits::jungle::{
    bowl, brazier, broadleaf, fern, garland, jungle_plate, litter, root, stair, step_fret, sun_disk, tier, vine, Surface,
};
use crate::kits::underdark::{filled, frustum, inset, polar, turn, up, Area, PH};
use crate::kits::village::{bx, cyl, cyl_y, diff, hull_points, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 122;
    let mut rng = Rng::new(seed as u64);
    let r = vec![[-22.6, 22.6, -19.4, 19.4], [-17.4, 17.4, -14.6, 14.6]];
    let (z1, z2) = (PH + 7.4, PH + 14.8);
    let w = 11.0;
    let sk = w / 2.0 + 2.4 + 1.0;
    let skip = vec![("front", [-sk, sk]), ("back", [-sk, sk])];
    let plate = jungle_plate(
        cfg,
        2.0,
        2.0,
        seed,
        &[Area::Rect(inset(r[0], -0.3)), Area::Rect([-9.0, 9.0, -26.0, 26.0])],
        Vec::new(),
        0.8,
        0.2,
        &[],
        0.3,
    );
    let st = stair(cfg, 0.0, w, -24.0, PH, -14.4, z2, 7, 2.4, 1.4);
    let m = union(&[
        plate,
        tier(cfg, r[0], PH, z1, "fret", &mut rng, &skip, 0.4, &["front", "right", "back", "left"]),
        tier(cfg, r[1], z1, z2, "stud", &mut rng, &skip, 0.4, &["front", "right", "back", "left"]),
        st.clone(),
        st.rotate(0.0, 0.0, 180.0),
    ]);
    // floor: flags round a carved ring
    let g = cfg.pick(0.4, 0.55);
    let ring = &cyl(0.0, 0.0, z2 - 0.4, 11.6 + g / 2.0, 2.0, 72) - &cyl(0.0, 0.0, z2 - 1.0, 11.6 - g / 2.0, 4.0, 72);
    let rays = (0..360)
        .step_by(30)
        .map(|a| {
            &turn(&bx(-g / 2.0, g / 2.0, -30.0, -11.6, z2 - 0.4, z2 + 1.0), 0.0, 0.0, a as f64)
                ^ &bx(-15.4, 15.4, -12.6, 12.6, 0.0, 99.0)
        })
        .collect::<Vec<_>>();
    let spot = {
        let mut list = Vec::new();
        for a in (0..360i64).step_by(30) {
            if ((a + 90) % 180 - 90).abs() < 61 {
                list.push(turn(
                    &hull_points(
                        &[z2 - 0.45, z2 + 1.0]
                            .into_iter()
                            .flat_map(|z| [[-1.3, -10.4], [1.3, -10.4], [0.0, -7.8]].into_iter().map(move |[q, y]| v(q, y, z)))
                            .collect::<Vec<_>>(),
                    ),
                    0.0,
                    0.0,
                    a as f64,
                ));
            }
        }
        list
    };
    let m = diff(&m, &[vec![ring], rays, spot].concat());
    // altar: stepped block with a cradle, the sun disk standing in it, faced on both sides
    let mut x = vec![
        bx(-8.0, 8.0, -4.6, 4.6, z2 - 0.3, z2 + 1.3),
        frustum(&[-7.0, 7.0, -3.8, 3.8], z2 + 1.2, &[-6.2, 6.2, -3.2, 3.2], z2 + 4.6),
        bx(-7.4, 7.4, -4.2, 4.2, z2 + 4.5, z2 + 6.0),
    ];
    x.extend(["front", "back"].into_iter().flat_map(|s| {
        [-4.6, 4.6].into_iter().map(move |u| {
            on_side(&step_fret(cfg, u, z2 + 2.9, 1.25, -0.6, 0.7, if u > 0.0 { 1.0 } else { -1.0 }), s, [-6.6, 6.6, -3.5, 3.5])
        })
    }));
    x.extend(
        ["front", "back", "left", "right"]
            .into_iter()
            .map(|s| on_side(&cyl_y(0.0, z2 + 2.9, 1.2, -0.6, 0.7, 20), s, [-6.6, 6.6, -3.5, 3.5])),
    );
    let zc = z2 + 14.6;
    x.extend([
        cyl_y(0.0, zc, 7.6, -1.2, 1.2, cfg.seg(64)),
        sun_disk(cfg, 0.0, zc, 8.8, -2.0, 0.0, 20),
        sun_disk(cfg, 0.0, zc, 8.8, -2.0, 0.0, 20).rotate(0.0, 0.0, 180.0),
    ]);
    x.push(hull_points(
        &[[-5.0, z2 + 5.9], [5.0, z2 + 5.9], [-6.2, z2 + 9.4], [6.2, z2 + 9.4]]
            .into_iter()
            .flat_map(|[q, z]| [-1.6, 1.6].into_iter().map(move |y| v(q, y, z)))
            .collect::<Vec<_>>(),
    ));
    x.extend([-1.0, 1.0].into_iter().map(|s| {
        hull_points(
            &[
                (5.0, -2.2, z2 + 5.9),
                (5.0, 2.2, z2 + 5.9),
                (7.2, -2.2, z2 + 5.9),
                (7.2, 2.2, z2 + 5.9),
                (7.6, -1.5, z2 + 11.4),
                (7.6, 1.5, z2 + 11.4),
                (6.0, -1.5, z2 + 10.0),
                (6.0, 1.5, z2 + 10.0),
            ]
            .into_iter()
            .map(|(a, y, z)| v(s * a, y, z))
            .collect::<Vec<_>>(),
        )
    }));
    // braziers, bowls, garlands
    let (bx_, by) = (14.0, 11.2);
    x.extend(
        [-1.0, 1.0]
            .into_iter()
            .flat_map(|s| [-1.0, 1.0].into_iter().map(move |t| brazier(cfg, s * bx_, t * by, z2 - 0.1, 7.0, 2.4))),
    );
    x.extend(
        [-1.0, 1.0]
            .into_iter()
            .flat_map(|s| [-1.0, 1.0].into_iter().map(move |t| bowl(cfg, s * 4.0, t * 3.0, z2 + 5.9, 1.1, 1.2, "fruit"))),
    );
    x.extend([-1.0, 1.0].into_iter().map(|s| bowl(cfg, s * 11.6, 0.0, z2 - 0.1, 2.1, 1.8, "fruit")));
    x.extend(
        [-1.0, 1.0]
            .into_iter()
            .flat_map(|s| [-1.0, 1.0].into_iter().map(move |t| bowl(cfg, s * 9.8, t * 17.0, z1 - 0.1, 1.7, 1.5, "fruit"))),
    );
    let m = union(&[vec![m.clone()], x].concat());
    let sf = Surface::new(&m);
    let mut ga = Vec::new();
    for (a, lim, _z) in [(0.0, None, 0.0), (90.0, Some(11.4), 0.0), (-90.0, Some(11.4), 0.0)] {
        // swags on the upper step's side panels
        if let Some(lim) = lim {
            for (c, d) in [(-lim, 0.0), (0.0, lim)] {
                let pts =
                    linspace(0.0, 1.0, 7).map(|t| [c + (d - c) * t, z2 - 0.9 - 3.2 * 4.0 * t * (1.0 - t)]).collect::<Vec<_>>();
                let _h_ = {
                    let mut list = Vec::new();
                    for h in sf.side(&pts, a, 80.0) {
                        if h.is_some() {
                            list.push(h);
                        }
                    }
                    list
                };
                let n = up(polar(0.0, 0.0, 1.0, a), 0.0);
                let hits = sf.side(&pts, a, 80.0).into_iter().flatten().map(|h| h.0 + n * 0.1).collect::<Vec<_>>();
                ga.push(garland(cfg, &hits, n, 2));
            }
        }
    }
    for ang in [0.0, 180.0] {
        for [c, d] in [[-16.6, -9.6], [9.6, 16.6]] {
            let pts = linspace(0.0, 1.0, 5).map(|t| [c + (d - c) * t, z2 - 0.9 - 2.4 * 4.0 * t * (1.0 - t)]).collect::<Vec<_>>();
            let n = up(polar(0.0, 0.0, 1.0, ang), 0.0);
            let hits = sf.side(&pts, ang, 80.0).into_iter().flatten().map(|h| h.0 + n * 0.1).collect::<Vec<_>>();
            ga.push(garland(cfg, &hits, n, 2));
        }
    }
    ga.extend([1.0, -1.0].into_iter().map(|f| {
        garland(
            cfg,
            &linspace(-6.6, 6.6, 9).map(|q| v(q, f * -4.25, z2 + 5.3 - 2.6 * (1.0 - (q / 6.6).powi(2)))).collect::<Vec<_>>(),
            v(0.0, -f, 0.0),
            2,
        )
    }));
    let gr = [
        ga,
        vec![
            vine(cfg, &sf, &[[-21.0, 3.0], [-18.0, 7.0], [-19.6, 10.0], [-14.0, 13.0]], &mut rng, Some(0.0), 2, 3.0, 1.6),
            vine(cfg, &sf, &[[21.0, 3.0], [19.0, 8.0], [15.0, 12.0]], &mut rng, Some(180.0), 2, 3.0, 1.6),
            vine(cfg, &sf, &[[14.0, 3.0], [17.0, 8.0], [12.0, 11.0]], &mut rng, Some(90.0), 2, 3.0, 1.6),
            vine(cfg, &sf, &[[-15.0, 3.0], [-11.0, 8.0], [-13.0, 12.0]], &mut rng, Some(-90.0), 2, 3.0, 1.6),
            root(cfg, &sf, &[[-4.0, 2.6], [-8.0, 6.0], [-6.0, 10.0], [-10.0, 13.0]], Some(90.0), 1.6, 0.9, 1.8, 0.25),
            root(cfg, &sf, &[[15.0, 2.6], [12.0, 7.0], [16.0, 10.0], [13.4, 14.0]], Some(0.0), 1.6, 0.9, 1.8, 0.25),
            broadleaf(cfg, -21.6, -22.4, PH + 0.2, 4.2, &mut rng, 5, 52.0),
            fern(cfg, 21.4, 22.2, PH + 0.2, 4.4, &mut rng, 8),
            fern(cfg, 20.6, -22.4, PH + 0.2, 3.8, &mut rng, 7),
            broadleaf(cfg, -21.4, 22.4, PH + 0.2, 4.0, &mut rng, 5, 52.0),
            litter(
                cfg,
                &sf,
                &[[-24.0, -10.0, -24.2, -20.4], [10.0, 24.0, -24.2, -20.4], [-24.0, -10.0, 20.4, 24.2], [10.0, 24.0, 20.4, 24.2]],
                18,
                &mut rng,
                [2.6, 3.8],
            ),
        ],
    ]
    .concat();
    filled(vec![("altar", &union(&[vec![m], gr].concat()) ^ &bx(-25.2, 25.2, -25.2, 25.2, 0.0, 200.0))])
}
