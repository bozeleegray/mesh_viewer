//! Stalagmite House (#100), 2x2. Pieces: ground, upper, cap.
use crate::geom::{v, V3};
use crate::kits::cavern::{path, paving};
use crate::kits::underdark::{
    bed, bracket, cabinet, cave_plate, chest, crystals, foot, fungi, glow_lamp, hearth, lancet, lathe, polar, portal, profile,
    rock, room, seat_cut, seat_plug, spire, stool, table, urn, web_panel, Area, PH,
};
use crate::kits::village::{bx, diff, make_room, union};
use crate::mesh::largest;
use crate::rng::Rng;
use crate::sdf::add;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 100;
    let mut rng = Rng::new(seed as u64);
    let (cx, cy, z1, z2) = (0.0, 3.0, 40.0, 72.0);
    let prof = vec![
        [0.0, 21.0],
        [6.0, 19.6],
        [20.0, 18.4],
        [z1, 16.8],
        [z2, 12.4],
        [z2 + 4.0, 12.1],
        [90.0, 8.0],
        [104.0, 3.8],
        [116.0, 0.7],
    ];
    let r = |z: f64| profile(&prof, z);
    let s = |a: f64, b: f64| (r(a) - r(b)) / (b - a);
    let mut ops = vec![add(spire(cx, cy, &prof, seed, 13.0, 1.1, [0.0, 0.0]), 0.0)];
    // fused side growths
    for (x, y, h, r_) in [(-17.0, 12.0, 46, 6.0), (15.5, 15.0, 34, 5.4), (17.5, -4.5, 22, 4.6), (-18.0, -7.0, 17, 4.2)] {
        ops.push(add(
            spire(
                x,
                y,
                &[[0.0, r_ + 1.6], [4.0, r_], [h as f64 * 0.6, r_ * 0.6], [h as f64, 0.7]],
                seed + h,
                7.0,
                0.7,
                [-0.12 * x, -0.12 * (y - cy)],
            ),
            3.0,
        ));
    }
    let body = &rock(cfg, &ops, 0.3) ^ &bx(-25.2, 25.2, -25.2, 25.2, 0.0, 200.0);
    let plate = cave_plate(
        cfg,
        2.0,
        2.0,
        seed,
        &[Area::Disc([0.0, -20.0, 6.0])],
        &[[15.5, -18.5, 5.2, 3.4], [-20.5, 21.0, 3.0, 2.6]],
        &[
            [-21.0, -20.5, 9.0, 1.9],
            [-17.2, -22.2, 5.0, 1.4],
            [22.6, -12.5, 6.0, 1.5],
            [22.0, 21.5, 11.0, 2.0],
            [6.0, 23.0, 5.0, 1.4],
        ],
        Vec::new(),
        0.7,
        0.2,
    );
    let (r0, r1, r2) = (r(PH) - 3.4, r(z1) - 3.0, r(z2) - 3.0);
    // ground storey
    let (ps, pc) = portal(cfg, 12.0, 31.0, cy - r(2.0) - 1.4, cy - 11.0, PH, 0.0, "crescent");
    let rm = room(cfg, cx, cy, r0, PH, r1, z1 + 1.0, 14, 0.5);
    let (mut fr, mut cu) = (vec![ps], vec![pc]);
    for [a, z] in [[62.0, 15.0], [-62.0, 15.0], [118.0, 20.0], [-122.0, 20.0]] {
        let (f, c) = lancet(cfg, cx, cy, a, z, 3.2, 13.0, r(z) + 0.9, r(z) - 6.0, false, 0.7, s(z, z + 13.0), 0.0);
        fr.push(f.clone());
        cu.push(c.clone());
    }
    let g = diff(
        &union(&[&body ^ &bx(-99.0, 99.0, -99.0, 99.0, 0.0, z1), plate, &union(&fr) ^ &bx(-99.0, 99.0, -99.0, 99.0, 0.0, z1)]),
        &[vec![rm, seat_cut(cfg, cx, cy, r1, z1, 180.0)], cu.clone(), vec![paving(cfg, cx, cy, r0, PH, &mut rng)]].concat(),
    );
    let inside = vec![
        hearth(cfg, 6.4, 7.0, PH, 4.2),
        table(cfg, -6.4, 1.6, PH, 4.6, 8.5),
        stool(cfg, -10.6, -4.4, PH, 5.0, 2.1),
        stool(cfg, -2.0, 7.0, PH, 5.0, 2.1),
        cabinet(cfg, cx, cy, 180.0, r0, PH, 12.0, 24.0, 4.2, 2, 2),
        cabinet(cfg, cx, cy, 90.0, r0, PH, 9.0, 12.0, 4.2, 1, 2),
        urn(cfg, -11.3, 10.0, PH, 2.0, 5.4),
        urn(cfg, -8.0, 13.2, PH, 1.6, 4.0),
    ];
    let mut outer = vec![
        fungi(cfg, -10.5, -21.0, PH + 0.2, &mut rng, 5, 0.85, 3.2),
        crystals(cfg, 20.2, 4.5, PH, 6, 10.0, &mut rng, 1.4, 2.4, 26.0),
        crystals(cfg, -22.0, 3.5, PH, 5, 7.0, &mut rng, 1.2, 2.4, 26.0),
        glow_lamp(cfg, 9.6, -21.6, PH, 11.0),
        path(&[[0.0, -20.6], [1.2, -23.0]], &mut rng, PH, [1.9, 2.7]),
    ];
    for V3([a, z, r_]) in [
        v(38.0, 27.0, 2.6),
        v(44.0, 22.5, 2.0),
        v(33.5, 19.0, 1.6),
        v(150.0, 14.0, 2.6),
        v(158.0, 19.0, 2.1),
        v(-150.0, 28.0, 2.4),
        v(-95.0, 30.0, 2.6),
        v(-88.0, 25.5, 1.8),
    ] {
        outer.push({
            let p = polar(cx, cy, r(z) + 0.2, a);
            bracket(cfg, p[0], p[1], z, r_, a)
        });
    }
    let g = union(&[vec![g.clone()], inside, outer].concat());
    // upper storey: sleeping loft
    let up = &body ^ &bx(-99.0, 99.0, -99.0, 99.0, z1, z2);
    let up = largest(up.clone());
    let mut fr = Vec::new();
    let mut cu = Vec::new();
    for (a, z, w, h) in
        [(0.0, z1 + 9.0, 5.6, 17), (90.0, z1 + 12.0, 3.0, 12), (-90.0, z1 + 12.0, 3.0, 12), (180.0, z1 + 12.0, 3.0, 12)]
    {
        let (f, c) = lancet(cfg, cx, cy, a, z, w, h as f64, r(z) + 0.9, r(z) - 6.0, false, 0.7, s(z, z + 13.0), 0.0);
        fr.push(f.clone());
        cu.push(c.clone());
    }
    let fz = z1 + 2.0;
    let u = diff(
        &union(&[vec![up], fr].concat()),
        &[
            vec![room(cfg, cx, cy, r1, fz, r2, z2 + 1.0, 14, 0.5), seat_cut(cfg, cx, cy, r2, z2, 180.0)],
            cu,
            vec![paving(cfg, cx, cy, r1, fz, &mut rng)],
        ]
        .concat(),
    );
    let mut u = union(&[
        u.clone(),
        seat_plug(cfg, cx, cy, r1, z1, 180.0, 0.0),
        web_panel(cfg, 5.6, 17.0, z1 + 9.0, -1.0, 0.2, 0.0, 8, 3, 0.4, None).rotate(0.0, 0.0, 0.0).translate(
            0.0,
            cy - r(z1 + 9.0) + 1.4,
            0.0,
        ),
        bed(cfg, -6.2, cy + 0.4, fz, 8.0, 16.0, 0.0),
        chest(cfg, 8.0, 7.6, fz, 90.0, 6.5, 4.4, 3.6),
        stool(cfg, 6.0, -4.6, fz, 5.0, 2.0),
        urn(cfg, 4.6, 12.4, fz, 1.5, 4.2),
        lathe(cfg, &[[0.0, -0.1], [0.6, -0.1], [0.6, 2.0], [0.0, 2.8]], 6.0, -4.6, fz + 5.0, 12),
    ]);
    for V3([a, z, r_]) in [
        v(48.0, 60.0, 2.0),
        v(54.0, 56.4, 1.6),
        v(-45.0, 50.0, 2.2),
        v(-140.0, 58.0, 2.2),
        v(-134.0, 54.0, 1.7),
        v(138.0, 49.0, 2.0),
    ] {
        u = &u
            + &{
                let p = polar(cx, cy, r(z) + 0.2, a);
                bracket(cfg, p[0], p[1], z, r_, a)
            };
    }
    // cap
    let cap = &body ^ &bx(-99.0, 99.0, -99.0, 99.0, z2, 200.0);
    let bl = [0.0, 90.0, 180.0, 270.0]
        .into_iter()
        .map(|a| {
            lancet(
                cfg,
                cx,
                cy,
                a,
                z2 + 4.0,
                2.6,
                10.0,
                r(z2 + 4.0) + 0.7,
                r(z2 + 4.0) - 3.0,
                false,
                0.7,
                s(z2 + 4.0, z2 + 14.0),
                1.4,
            )
        })
        .collect::<Vec<_>>();
    let cap = union(
        &[
            vec![diff(
                &union(&[vec![cap.clone()], bl.iter().cloned().map(|(f, _)| f).collect::<Vec<_>>()].concat()),
                &bl.iter().cloned().map(|(_, c)| c).collect::<Vec<_>>(),
            )],
            vec![seat_plug(cfg, cx, cy, r2, z2, 180.0, r2 - 2.2)],
        ]
        .concat(),
    );
    let mut pieces =
        vec![("ground", g), ("upper", foot(cfg, &u, cx, cy, r(z1), z1)), ("cap", foot(cfg, &cap, cx, cy, r(z2), z2))];
    make_room(&mut pieces, "upper", "cap", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}
