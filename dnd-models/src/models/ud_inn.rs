//! Glowcap Tavern (#107), 3x2. Pieces: base, cap.
use crate::geom::M3;
use crate::geom::{interp, v, V3};
use crate::kits::cavern::{cask, path, paving};
use crate::kits::underdark::{
    ball, bracket, cave_plate, crystals, filled, fungi, glow_lamp, lancet, lathe, polar, portal, profile, rock, room, seat_cut,
    seat_plug, spire, stool, table, toadstool, turn, Area, PH,
};
use crate::kits::village::{bx, cyl, cyl_y, diff, hull, minmax, prism_on, rod, union};
use crate::kits::village_walls::pointed_shape;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Cone, Displace};
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 107;
    let mut rng = Rng::new(seed as u64);
    let (cx, cy, zw) = (-12.6, 1.0, 40.0);
    let pf = vec![[0.0, 21.8], [5.0, 20.2], [20.0, 18.9], [zw, 18.4]];
    let r = |z: f64| profile(&pf, z);
    // beer garden: a low rock wall round the east side
    let nz = Noise3::new(2.4, (seed + 4) as u64);
    let disp = move |V3([gx, gy, gz]): V3| 0.5 * nz.at(v(gx, gy, gz));
    let mut wall = Vec::new();
    let pts = vec![[9.0, 21.5], [20.0, 22.6], [31.0, 22.0], [35.2, 14.0], [35.6, 2.0], [35.0, -10.0]];
    for ([xa, ya], [xb, yb]) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
        for z in [2.0, 5.6] {
            wall.push(add(Displace(Cone(v(xa, ya, z), v(xb, yb, z), 2.0, 1.9), disp.clone(), 0.5), 1.2));
        }
    }
    wall.extend(
        [v(31.6, 21.6, 17.0), v(35.0, -11.0, 13.0), v(35.4, 8.0, 12.0), v(20.5, 22.4, 12.0)].into_iter().enumerate().map(
            |(i, V3([x, y, h]))| {
                add(spire(x, y, &[[0.0, 3.4], [3.0, 2.6], [h * 0.6, 1.5], [h, 0.6]], seed + i as i64, 5.0, 0.4, [0.0, 0.0]), 1.0)
            },
        ),
    );
    let plate = cave_plate(
        cfg,
        3.0,
        2.0,
        seed,
        &[Area::Disc([cx, -20.0, 7.0]), Area::Disc([23.0, 6.0, 11.0])],
        &[[28.0, -19.6, 6.0, 3.4]],
        &[[-35.6, -22.8, 12.0, 2.2], [-30.4, -23.4, 6.0, 1.5], [-35.6, 22.8, 9.0, 2.0]],
        wall,
        0.7,
        0.2,
    );
    let body = rock(cfg, &[add(spire(cx, cy, &pf, seed, 21.0, 0.8, [0.0, 0.0]), 0.0)], 0.3);
    let (r0, r1) = (r(PH) - 3.6, r(zw) - 3.0);
    let (ps, pc) = portal(cfg, 12.0, 31.0, cy - r(2.0) - 1.0, cy - 12.0, PH, cx, "crescent");
    let (mut fr, mut cu) = (vec![ps], vec![pc]);
    // side door to the garden
    let (pdoor, pdc) = portal(cfg, 10.5, 30.0, -r(2.0) - 0.6, -12.0, PH, 0.0, "none");
    fr.push(turn(&pdoor, cx, cy, 90.0));
    cu.push(turn(&pdc, cx, cy, 90.0));
    for [a, z] in [[48.0, 15.0], [-48.0, 15.0], [-95.0, 15.0], [135.0, 18.0], [-140.0, 18.0]] {
        let (f, c) = lancet(cfg, cx, cy, a, z, 5.0, 15.0, r(z) + 0.8, r(z) - 6.0, true, 0.7, 0.02, 0.0);
        fr.push(f);
        cu.push(c);
    }
    let base = diff(
        &union(&[vec![body, plate], fr].concat()),
        &[
            vec![
                room(cfg, cx, cy, r0, PH, r1, zw + 1.0, 18, 0.5),
                seat_cut(cfg, cx, cy, r1, zw, 180.0),
                paving(cfg, cx, cy, r0, PH, &mut rng),
            ],
            cu,
        ]
        .concat(),
    );
    // bar along the back with casks behind it
    let arc = |ri: f64, ro: f64, z0: f64, z1: f64, a0: f64, a1: f64| {
        let ring = &cyl(0.0, 0.0, z0, ro, z1 - z0, 96) - &cyl(0.0, 0.0, z0 - 1.0, ri, z1 - z0 + 2.0, 96);
        let k = (0..11).map(|i| polar(0.0, 0.0, 40.0, a0 + (a1 - a0) * i as f64 / 10.0)).collect::<Vec<_>>();
        let wedge = [vec![[0.0, 0.0]], k].concat();
        (&ring ^ &prism_on(&wedge, z0 - 1.0, z1 + 1.0, M3::ID, V3::splat(0.0))).translate(cx, cy, 0.0)
    };
    let bar = vec![arc(6.6, 9.0, PH - 0.3, PH + 8.6, 148.0, 252.0), arc(5.9, 9.4, PH + 8.5, PH + 9.9, 146.0, 254.0)];
    let mut bar = vec![diff(
        &union(&bar),
        &(161..245)
            .step_by(26)
            .map(|a| turn(&pointed_shape(cfg, 0.0, PH + 1.4, 1.9, 6.0, -7.2, -4.0, 0.0, None), cx, cy, a as f64))
            .collect::<Vec<_>>(),
    )];
    let zb = PH + 9.9;
    bar.extend([160.0, 172.0, 236.0].into_iter().map(|a| {
        let p = polar(cx, cy, 7.6, a);
        lathe(cfg, &[[0.0, -0.1], [0.8, -0.1], [0.95, 1.9], [0.0, 1.9]], p[0], p[1], zb, 16)
    }));
    bar.extend([200.0, 215.0].into_iter().map(|a| {
        let p = polar(cx, cy, 7.8, a);
        lathe(cfg, &[[0.0, -0.1], [1.0, -0.1], [1.0, 2.0], [0.5, 3.0], [0.5, 4.0], [0.0, 4.0]], p[0], p[1], zb, 16)
    }));
    for a in [172.0, 200.0, 228.0] {
        let [x, y] = polar(cx, cy, r0 - 2.6, a);
        bar.push(turn(&hull(&[bx(-3.0, 3.0, -2.6, 3.2, PH - 0.3, PH + 7.0)]), x, y, a));
        bar.push(cask(cfg, x, y, PH + 6.9, 2.6, 6.4, a + 180.0, true, true));
    }
    let [x, y] = polar(cx, cy, r0 - 2.6, 146.0);
    bar.push(cask(cfg, x, y, PH, 2.5, 7.0, 0.0, false, false));
    let mut inside =
        [bar, vec![table(cfg, cx - 7.6, cy - 6.0, PH, 3.9, 8.4), table(cfg, cx + 6.6, cy - 6.4, PH, 3.9, 8.4)]].concat();
    inside.extend(
        [[-12.6, -3.6], [-2.6, -3.4], [-6.6, 0.4], [1.6, -3.8], [10.2, -1.6], [6.6, -12.0], [-7.8, -11.8]]
            .into_iter()
            .map(|[a, b]| stool(cfg, cx + a, cy + b, PH, 5.0, 1.8)),
    );
    // garden: third table under a tall glowcap, casks, lamp
    let (gx_, gy_) = (22.0, 5.0);
    let mut garden = [
        vec![table(cfg, gx_, gy_, PH, 4.6, 8.4)],
        [15.0, 130.0, 250.0]
            .into_iter()
            .map(|a| {
                let p = polar(gx_, gy_, 8.0, a);
                stool(cfg, p[0], p[1], PH, 5.0, 1.9)
            })
            .collect::<Vec<_>>(),
    ]
    .concat();
    garden.extend([
        toadstool(cfg, 30.0, 15.4, PH, 27.0, 7.4, Some(1.9), Some(&mut rng), 64),
        toadstool(cfg, 25.0, 18.0, PH, 12.0, 4.0, Some(1.2), Some(&mut rng), 48),
        cask(cfg, 13.8, 17.4, PH, 2.7, 7.2, 0.0, false, false),
        cask(cfg, 19.0, 18.2, PH, 2.4, 6.4, 0.0, false, false),
        cask(cfg, 14.4, 11.6, PH, 2.2, 5.6, 40.0, false, false),
    ]);
    garden.extend([
        sign(cfg, 8.6, -21.4, PH),
        glow_lamp(cfg, -25.6, -21.6, PH, 11.0),
        fungi(cfg, 18.4, -21.0, PH + 0.2, &mut rng, 3, 1.1, 3.2),
        crystals(cfg, -35.0, 14.6, PH, 5, 8.0, &mut rng, 1.2, 2.4, 26.0),
        fungi(cfg, -19.6, 22.0, PH + 0.2, &mut rng, 3, 0.95, 3.2),
        path(&[[cx, -20.8], [cx + 1.4, -23.4], [13.0, -8.0], [17.6, -5.0], [22.8, -7.6]], &mut rng, PH, [1.9, 2.7]),
        glow_lamp(cfg, 27.8, -9.4, PH, 11.0),
    ]);
    garden.extend(
        [
            v(-70.0, 26.0, 2.6),
            v(-66.0, 21.0, 2.0),
            v(180.0, 24.0, 2.8),
            v(174.0, 18.5, 2.2),
            v(186.0, 14.0, 1.8),
            v(-118.0, 30.0, 2.4),
            v(110.0, 33.0, 2.2),
            v(28.0, 29.0, 2.0),
        ]
        .into_iter()
        .map(|V3([a, z, r_])| {
            let p = polar(cx, cy, r(z) + 0.4, a);
            bracket(cfg, p[0], p[1], z, r_, a)
        }),
    );
    let lim = bx(-37.9, 37.9, -25.2, 25.2, 0.0, 200.0);
    let base = &union(&[vec![base.clone()], inside, garden].concat()) ^ &lim;
    // cap
    let rc = 23.8;
    let ra = r(zw) + 0.5;
    let zr = zw + rc - ra;
    let dome = vec![
        [0.0, zr + 21.0],
        [rc * 0.14, zr + 20.8],
        [rc * 0.36, zr + 19.0],
        [rc * 0.6, zr + 15.6],
        [rc * 0.8, zr + 10.8],
        [rc * 0.93, zr + 5.6],
        [rc, zr + 1.6],
        [rc, zr],
    ];
    let b = r1 - 2.4;
    let cap =
        lathe(cfg, &[vec![[0.0, zw]], vec![[ra, zw]], dome.iter().rev().copied().collect::<Vec<_>>()].concat(), cx, cy, 0.0, 160);
    let mut cap = union(&[cap.clone(), seat_plug(cfg, cx, cy, r1, zw, 180.0, 0.0)]);
    let n = 56;
    // gills
    if !cfg.fdm {
        let g = lathe(
            cfg,
            &[[ra + 0.6, zw - 1.0], [rc + 1.0, zr - 1.4], [rc + 1.0, zr + 0.55], [ra + 0.6, zw + 0.95]],
            cx,
            cy,
            0.0,
            96,
        );
        cap = diff(
            &cap,
            &[&union(
                &(0..n)
                    .map(|k| turn(&bx(-0.32, 0.32, -rc - 2.0, -ra, zw - 2.0, zr + 2.0), cx, cy, (360 * k) as f64 / n as f64))
                    .collect::<Vec<_>>(),
            ) ^ &g],
        );
    }
    let cap = diff(
        &cap,
        &[lathe(cfg, &[[0.0, 0.0], [b, 0.0], [b, 5.0], [0.1, 5.0 + b * 1.15], [0.0, 5.0 + b * 1.15]], cx, cy, zw - 3.1, 96)],
    );
    let (dq, dz) = (
        dome.iter().rev().copied().collect::<Vec<_>>().into_iter().map(|[q, _]| q).collect::<Vec<_>>(),
        dome.iter().rev().copied().collect::<Vec<_>>().into_iter().map(|[_, z]| z).collect::<Vec<_>>(),
    );
    let zat = |q: f64| interp(q, &dq.iter().rev().copied().collect::<Vec<_>>(), &dz.iter().rev().copied().collect::<Vec<_>>());
    let mut spots = Vec::new();
    for (ring, m, s) in [(0.94, 11, 1.7), (0.74, 9, 2.3), (0.46, 6, 2.6), (0.12, 1, 2.6)] {
        for k in 0..m {
            let q = rc * ring * rng.uniform(0.97, 1.01);
            let [px, py] = polar(cx, cy, q, (360 * k) as f64 / m as f64 + 25.0 * ring * 10.0 + rng.uniform(-6.0, 6.0));
            spots.push(ball(cfg, px, py, zat(q) - 0.3, s * rng.uniform(0.75, 1.15), [1.0, 1.0, 0.7], 20));
        }
    }
    let chim = vec![
        lathe(
            cfg,
            &[[0.0, 0.0], [2.4, 0.0], [1.9, 6.0], [3.0, 7.1], [3.0, 8.4], [1.7, 8.4], [1.7, 5.4], [0.0, 5.4]],
            cx + 8.6,
            cy + 6.0,
            zat(12.6) + 1.0,
            32,
        ),
        cyl(cx + 8.6, cy + 6.0, zat(12.6) - 4.0, 2.4, 5.2, 32),
    ];
    filled(vec![("base", base), ("cap", &union(&[vec![cap], spots, chim].concat()) ^ &lim)])
}

/// Post with a braced arm and a hanging board: a glowcap over a crescent, rays round it, on both faces.
fn sign(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let r = cfg.pick(0.95, 1.05);
    let mut m = vec![
        cyl(0.0, 0.0, z - 0.5, r + 0.2, 27.5, 16),
        lathe(cfg, &[[0.0, -0.4], [2.4, -0.4], [1.6, 1.8], [r, 3.6], [0.0, 3.6]], 0.0, 0.0, z, 20),
        lathe(cfg, &[[0.0, 0.0], [1.5, 0.0], [0.3, 2.6], [0.0, 2.6]], 0.0, 0.0, z + 26.6, 16),
        bx(0.0, 10.6, -0.7, 0.7, z + 23.0, z + 24.4),
        rod(v(0.0, 0.0, z + 17.0), v(6.2, 0.0, z + 23.4), 0.75, 12),
    ];
    let b = hull(&[
        bx(2.6, 10.2, -0.6, 0.6, z + 20.0, z + 20.6),
        bx(2.6, 10.2, -0.6, 0.6, z + 14.0, z + 14.1),
        bx(5.8, 7.0, -0.6, 0.6, z + 10.4, z + 10.5),
    ]);
    m.extend([b]);
    m.extend([3.8, 9.0].into_iter().map(|q| bx(q - 0.5, q + 0.5, -0.5, 0.5, z + 20.4, z + 23.2)));
    for s in [-1.0, 1.0] {
        let [ya, yb] = minmax(s * 0.4, s * 1.15);
        m.extend([
            &cyl_y(6.4, z + 15.8, 2.5, ya, yb, 32) ^ &bx(0.0, 12.0, -3.0, 3.0, z + 15.8, z + 30.0),
            bx(5.8, 7.0, ya, yb, z + 12.6, z + 16.0),
        ]);
        m.extend([-2.1, 2.1].into_iter().map(|q| cyl_y(6.4 + q, z + 15.0 - 0.2 * q.abs(), 0.45, ya, yb, 10)));
    }
    turn(&union(&m), x, y, 0.0)
}
