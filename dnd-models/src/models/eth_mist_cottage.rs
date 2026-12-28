//! Mist Cottage (#1497), 2x2. Pieces: cottage, roof.
use crate::geom::{V3, v};
use crate::kits::eth::{Drift, bank, curl, drift, mark, mist_plate};
use crate::kits::eth_house::{Joints, tracery};
use crate::kits::eth_house::{
    LIM2, buttress, constellation, courses, crystal_row, door_leaf, doorway, fade, fade_gable, gable_hollow, gable_roof, globe,
    lantern, pale_hearth, round_table, seat_cut, star_finial, steps, string_course, walls, window,
};
use crate::kits::infernal::{inner, outer};
use crate::kits::underdark::Area;
use crate::kits::underdark::{PH, bed, chest, crystal, filled, frustum, inset, stool};
use crate::kits::village::{T, bx, cyl, diff, hull_points, union};
use crate::kits::village_walls::floor_flags;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Func, Op, add};
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1497;
    let mut rng = Rng::new(seed);
    // the star over the door ends below the roof
    let (fz, zw) = (14.0, 52.4);
    let r = [-17.4, 17.4, -8.8, 23.4];
    let inn = inset(r, T);
    let corner = [r[1], r[3]];
    // door axis
    let dx = -5.6;
    let l = LIM2;
    // ground: three columns of mist, billows round them, a star at the foot of the steps
    let cl = inset(r, 0.7);
    let mut ops = vec![
        mist_column(-10.4, -1.8, PH - 0.5, fz - 1.6, 5.4, seed, 1.0, 1.0, 0.36, 6.0, 9.0, 1.7, cl),
        mist_column(10.4, -1.8, PH - 0.5, fz - 1.6, 5.4, seed + 1, 1.0, 1.0, 0.36, 6.0, -9.0, 1.7, cl),
        mist_column(-2.4, 14.8, PH - 0.5, fz - 1.6, 5.8, seed + 2, 1.9, 1.1, 0.36, 8.0, 9.0, 1.7, cl),
    ];
    for [x, y, q, h] in [
        [-21.0, -14.5, 4.6, 4.4],
        [-22.0, 6.0, 3.6, 3.0],
        [20.6, -12.0, 5.0, 4.8],
        [22.0, 6.0, 3.4, 3.2],
        [-20.5, 21.0, 4.6, 3.8],
        [16.5, 20.5, 5.4, 4.6],
        [9.0, -19.5, 4.4, 3.2],
    ] {
        ops.extend(bank(x, y, q, h, &mut rng, 6));
    }
    let plate = mist_plate(
        cfg,
        2,
        2,
        seed,
        &[Area::Rect([dx - 8.6, dx + 8.6, -26.0, -9.0])],
        &[[15.0, -21.0, 5.0, 1.0], [-18.6, -21.4, 4.4, -1.0], [21.0, 14.0, 4.0, -1.0]],
        ops,
        0.3,
    )?;
    let slab = union(&[frustum(&inset(r, 2.6), fz - 3.5, &inset(r, -0.3), fz - 0.65), {
        let p = inset(r, -0.3);
        bx(p[0], p[1], p[2], p[3], fz - 0.66, fz)
    }]);
    let slab = &slab
        - &floor_flags(r[1] - r[0], r[3] - r[2], fz, &mut rng, 2.4, 5.0).translate((r[0] + r[1]) / 2.0, (r[2] + r[3]) / 2.0, 0.0);
    let st = steps(cfg, dx - 7.6, dx + 7.6, -24.6, r[2] + 0.6, PH, fz, 5);
    // walls
    let faces = vec![
        ("front", vec![doorway(cfg, dx, fz, 13.0, 30.4, T, true), window(cfg, 10.2, fz + 8.0, 6.0, 18.0, T, true, true, true)]),
        (
            "left",
            vec![
                window(cfg, -7.4, fz + 8.0, 6.4, 19.0, T, true, true, true),
                window(cfg, 7.4, fz + 8.0, 6.4, 19.0, T, true, true, true),
            ],
        ),
        ("right", vec![window(cfg, -8.6, fz + 9.0, 6.0, 18.0, T, true, true, true)]),
        ("back", vec![window(cfg, 9.0, fz + 8.0, 6.4, 19.0, T, true, true, true)]),
    ];
    let (shell, mut dress, cuts) = walls(cfg, r, fz, zw, &faces, &mut rng, &[]);
    dress.push(&string_course(r, fz + 1.3, 0.8, 1.3) - &bx(dx - 9.6, dx + 9.6, -99.0, r[2] + 1.0, 0.0, fz + 9.0));
    dress.extend(
        [("left", -14.0), ("left", 0.0), ("left", 14.4), ("right", -14.2), ("right", -0.4), ("back", 15.4), ("back", 2.4)]
            .into_iter()
            .map(|(f, u)| outer(&buttress(cfg, 30.0, 3.0, 2.3, true).translate(u, 0.0, fz), f, r)),
    );
    dress.extend(
        [(1, "front", 10.2), (0, "left", -7.4), (2, "left", 7.4), (2, "right", -8.6), (0, "back", 9.0)]
            .into_iter()
            .map(|(k, f, u)| outer(&mark(cfg, k, 1.9, -0.8, 0.3).translate(u, 0.0, zw - 2.7), f, r)),
    );
    dress.push(lantern(cfg, dx + 10.4, r[2], fz + 23.5, 4.4, 0.0, 1.0));
    // trough of crystals
    dress.push(union(
        &[
            vec![hull_points(
                &[-1.0, 1.0]
                    .into_iter()
                    .flat_map(|s| {
                        [
                            v(3.6, 0.4, fz + 0.2),
                            v(3.6, -0.9, fz + 0.2),
                            v(4.4, -3.0, fz + 2.3),
                            v(4.4, -3.0, fz + 3.8),
                            v(4.4, 0.4, fz + 3.8),
                        ]
                        .into_iter()
                        .map(move |V3([a, y, z])| v(10.2 + s * a, r[2] + y, z))
                    })
                    .collect::<Vec<_>>(),
            )],
            [[-3.0, 3.0], [-1.1, 4.4], [0.9, 3.6], [2.9, 2.6]]
                .into_iter()
                .map(|[x, h]| crystal(cfg, 10.2 + x, r[2] - 1.5, fz + 3.7, 0.8, h, 6.0 * x, 90.0, 0.0))
                .collect::<Vec<_>>(),
        ]
        .concat(),
    ));
    let m = diff(&union(&[vec![shell], dress].concat()), &cuts);
    // tracery back into the cut openings
    let m = union(&[vec![m], tracery(&faces, r)].concat());
    let m = union(&[diff(&m, &[seat_cut(inn, zw)]), slab]);
    // the rear corner breaks up
    let m = fade(
        &m,
        corner,
        [fz - 4.0, zw],
        &|z: f64| 6.0 + 0.36 * (z - fz),
        &mut rng,
        [4.2, 4.2, 3.6],
        0.0,
        2.2,
        [-1.0, -1.0],
        T + 0.7,
    );
    // inside
    let hx = inn[1];
    let mut fit = vec![
        door_leaf(cfg, 12.6, 29.6).rotate(0.0, 0.0, 90.0).translate(dx - 6.3 + 1.0, inn[2] - 0.4, fz),
        bed(cfg, inn[0] + 4.7, inn[3] - 8.0, fz, 8.4, 15.6, 0.0),
        inner(&pale_hearth(cfg, 11.0, 15.0, 3.6).translate(5.4, 0.0, fz), "right", inn),
        inner(&star_chart(cfg, 10.5, 9.0, 0.4).translate(-1.6, 0.0, fz + 15.0), "back", inn),
        round_table(cfg, hx - 5.2, inn[2] + 5.0, fz, 3.4, 7.6),
        globe(cfg, hx - 5.6, inn[2] + 5.4, fz + 7.5, 1.4),
        stool(cfg, hx - 10.6, inn[2] + 4.4, fz, 4.8, 1.9),
        chest(cfg, -2.0, inn[3] - 2.6, fz, 0.0, 6.4, 4.0, 3.2),
        bx(inn[0] - 0.3, inn[0] + 2.4, 1.0, 4.6, fz + 9.0, fz + 10.2),
    ];
    fit.push(hull_points(
        &[
            [1.4, 4.2]
                .into_iter()
                .flat_map(|y| [6.8, 9.1].into_iter().map(move |z| v(inn[0] - 0.2, y, fz + z)))
                .collect::<Vec<_>>(),
            [1.4, 4.2].into_iter().map(|y| v(inn[0] + 2.2, y, fz + 9.1)).collect::<Vec<_>>(),
        ]
        .concat(),
    ));
    fit.extend([[1.9, 2.6], [3.7, 1.9]].into_iter().map(|[y, h]| cyl(inn[0] + 1.2, y, fz + 10.0, 0.75, h, 16)));
    let m = union(&[m.clone(), &union(&fit) ^ &bx(inn[0] - 0.4, inn[1] + 0.4, inn[2] - 0.6, inn[3] + 0.4, fz - 0.4, zw - 4.0)]);
    // ribbons of mist carry the lost stones away
    let dr = vec![
        drift(
            cfg,
            &[v(17.0, 9.5, 26.0), v(19.8, 12.6, 32.5), v(20.6, 17.0, 39.0), v(17.6, 20.6, 46.0)],
            &mut rng,
            Drift { n: 4, size: [4.4, 2.4], r: 0.9, end: 5.0, ang: 150.0 },
        ),
        drift(
            cfg,
            &[v(4.8, 22.4, 26.0), v(9.0, 22.6, 31.5), v(13.8, 21.4, 37.0), v(17.0, 17.0, 43.0)],
            &mut rng,
            Drift { n: 3, size: [3.8, 2.4], r: 0.85, end: 0.0, ang: 0.0 },
        ),
        drift(
            cfg,
            &[v(12.0, 17.4, 12.0), v(16.4, 20.4, 16.5), v(19.6, 21.0, 22.5), v(18.4, 17.6, 29.0), v(20.0, 14.4, 34.0)],
            &mut rng,
            Drift { n: 3, size: [4.0, 2.6], r: 0.95, end: 0.0, ang: 0.0 },
        ),
    ];
    let cu = vec![
        curl(cfg, v(-22.0, -10.0, PH + 0.2), 7.5, 100.0, 0.95),
        curl(cfg, v(21.2, -16.0, PH + 0.6), 8.0, 80.0, 1.05),
        curl(cfg, v(-19.6, 23.2, PH + 1.0), 6.4, 0.0, 0.9),
        curl(cfg, v(-21.8, 10.4, PH), 5.6, -90.0, 0.85),
    ];
    let base = &union(&[vec![plate, st, m], dr, cu].concat()) ^ &bx(-l, l, -l, l, 0.0, zw + 14.0);
    // roof
    let h = 31.0;
    let mut jt = Joints::new();
    let rf = gable_roof(cfg, r, zw, h, &mut rng, 9, 1.7, 1.3, 2.7, (0, 0.0), &mut jt);
    let zr = zw + h + 1.7 + 0.6;
    let mut top = vec![
        crystal_row(cfg, [0.0, r[2] + 2.0], [0.0, r[3] - 9.0], zr, &mut rng, 6, [3.0, 7.4], [0.85, 1.3], 0.12),
        star_finial(cfg, 0.0, r[2] - 0.1, zr, 2.7, 2.4),
    ];
    // chimney: x, y, half width
    let ch = [-11.4, 7.6, 2.7];
    let zc = zw + 27.0;
    let cr = [ch[0] - ch[2], ch[0] + ch[2], ch[1] - ch[2], ch[1] + ch[2]];
    top.extend([
        diff(
            &bx(cr[0], cr[1], cr[2], cr[3], zw + 8.0, zc),
            &["front", "right", "back", "left"]
                .into_iter()
                .map(|f| outer(&courses(cfg, 2.0 * ch[2], zw + 10.0, zc - 1.0, &mut rng, 0.35, [3.5, 4.3], [2.6, 4.0]), f, cr))
                .collect::<Vec<_>>(),
        ),
        frustum(&inset(cr, 0.2), zc - 1.0, &inset(cr, -0.9), zc),
        {
            let p = inset(cr, -0.9);
            bx(p[0], p[1], p[2], p[3], zc - 0.01, zc + 1.2)
        },
        curl(cfg, v(ch[0] - 0.6, ch[1], zc + 0.8), 7.0, 180.0, 1.2),
    ]);
    let rf = union(&[vec![rf.clone()], top].concat());
    let under = gable_hollow(r, zw, h, 1.7, 1.3, 2.7);
    let rf = diff(&rf, &[&under ^ &bx(ch[0] - 4.0, ch[0] + 4.0, ch[1] - 4.0, ch[1] + 4.0, 0.0, 200.0)]);
    let rf = fade_gable(cfg, &rf, r, zw, h, &mut rng, 9, 1.7, 1.3, [14.0, 4.0], 9.0, &jt, 2.7);
    let rf = union(&[
        rf.clone(),
        drift(
            cfg,
            &[v(3.8, 14.6, zw + 23.0), v(6.6, 18.4, zw + 28.0), v(5.4, 20.0, zw + 33.0)],
            &mut rng,
            Drift { n: 3, size: [3.4, 2.0], r: 0.9, end: 5.0, ang: 180.0 },
        ),
    ]);
    filled(vec![("cottage", base), ("roof", &rf ^ &bx(-l, l, -l, l, 0.0, 200.0))])
}

/// Twisting column of mist from z0 to z1: narrowest (r0) at `waist` of its height, a spread foot, and above it a
/// 45-degree flare that carries a floor. sx, sy stretch the plan of the waist, not the flare. clip: rectangle the
/// flare stays inside.
fn mist_column(
    x: f64,
    y: f64,
    z0: f64,
    z1: f64,
    r0: f64,
    seed: u64,
    sx: f64,
    sy: f64,
    waist: f64,
    flutes: f64,
    twist: f64,
    amp: f64,
    clip: [f64; 4],
) -> Op {
    let zw = z0 + waist * (z1 - z0);
    let n1 = Noise3::new(4.5, seed);
    let fn_ = move |V3([gx, gy, gz]): V3| {
        let (dx, dy) = (gx - x, gy - y);
        let a = dy.atan2(dx);
        let (c, s) = (a.cos(), a.sin());
        // ellipse radius along a
        let plan = r0 / ((c / sx).powi(2) + (s / sy).powi(2)).sqrt();
        let rise = (gz - zw).max(0.0);
        let foot = (zw - gz).max(0.0);
        let r = plan + rise + 0.35 * foot.powf(1.6);
        let fl = ((flutes * a / 2.0 + twist.to_radians() * (gz - z0) * flutes / 2.0).cos().powi(2) + 0.02).sqrt();
        let r = r - amp * (1.0 - fl) + 0.5 * n1.at(v(gx, gy, gz));
        let d = (((dx * dx + dy * dy).sqrt() - r) * 0.6).max(z0 - gz).max(gz - z1);
        let e = (clip[0] - gx).max(gx - clip[1]).max((clip[2] - gy).max(gy - clip[3]));
        d.max((e + 0.8 * (1.0 - fl)).min((gz - zw + 1.0) * 0.7))
    };
    let r_ = r0 * sx.max(sy) + (z1 - z0) + 1.5;
    add(Func(fn_, v(x - r_, y - r_, z0), v(x + r_, y + r_, z1)), 0.6)
}

/// Framed chart of an invented sky, face-local relief centered on (0, 0).
fn star_chart(cfg: &Cfg, w: f64, h: f64, y: f64) -> Manifold {
    let f = cfg.pick(0.8, 1.15);
    let p = vec![[-0.72, -0.35], [-0.4, 0.25], [-0.02, -0.05], [0.3, 0.42], [0.72, 0.1], [0.42, -0.42]];
    let m = vec![
        &bx(-w / 2.0, w / 2.0, -0.5, y, -h / 2.0, h / 2.0)
            - &bx(-w / 2.0 + f, w / 2.0 - f, -2.0, -0.1, -h / 2.0 + f, h / 2.0 - f),
        bx(-w / 2.0, w / 2.0, -0.95, -0.4, h / 2.0 - f, h / 2.0),
        bx(-w / 2.0, w / 2.0, -0.95, -0.4, -h / 2.0, -h / 2.0 + f),
        bx(-w / 2.0, -w / 2.0 + f, -0.95, -0.4, -h / 2.0, h / 2.0),
        bx(w / 2.0 - f, w / 2.0, -0.95, -0.4, -h / 2.0, h / 2.0),
    ];
    let s = w.min(h * 1.15) / 2.0 - f;
    union(
        &[m, vec![constellation(cfg, &p, &[[0, 1], [1, 2], [2, 3], [3, 4], [2, 5]], s, -0.75, 0.2, (w * 0.1).max(0.95))]]
            .concat(),
    )
}
