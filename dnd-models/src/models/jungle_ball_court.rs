//! Ball Court (#124), 3x2, one piece. Alley along X between two bench-and-slope walls; spectator steps at +X.
use crate::geom::{v, V3};
use crate::kits::deepworks::on_side;
use crate::kits::jungle::{
    broadleaf, cornice, course_joints, fern, flags, jaguar_mask, jungle_plate, litter, root, serpent_band, step_fret, sun_disk,
    vine, Surface,
};
use crate::kits::underdark::{ball, filled, polar, Area, PH};
use crate::kits::village::{arange, bx, cyl, cyl_x, cyl_y, diff, hull_points, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 124;
    let mut rng = Rng::new(seed as u64);
    // wall ends
    let (xa, xb) = (-30.0, 24.0);
    // alley half width (alley 26 mm), outer face (reliefs stay on the plate)
    let (ya, yo) = (13.0, 23.8);
    // bench top, slope top, wall top
    let (zb, zs, zt) = (PH + 4.5, PH + 12.0, PH + 26.0);
    // slope foot, upper wall face
    let (ys, yu) = (15.5, 20.0);
    let plate = jungle_plate(cfg, 3.0, 2.0, seed, &[Area::Rect([-37.9, 37.9, -24.0, 24.0])], Vec::new(), 0.8, 0.2, &[], 0.3);
    // +Y wall, mirrored for -Y
    let w = vec![
        bx(xa, xb, ya, yo, PH - 0.3, zb),
        hull_points(
            &[xa, xb]
                .into_iter()
                .flat_map(|x| [[ys, zb - 0.01], [yo, zb - 0.01], [yu, zs], [yo, zs]].into_iter().map(move |[y, z]| v(x, y, z)))
                .collect::<Vec<_>>(),
        ),
        bx(xa, xb, yu, yo, zs - 0.01, zt),
    ];
    let cor = hull_points(
        &[xa, xb]
            .into_iter()
            .flat_map(|x| {
                [[yu, zt - 3.6], [yu - 1.0, zt - 2.6], [yu - 1.0, zt], [yo, zt], [yo, zt - 3.6]]
                    .into_iter()
                    .map(move |[y, z]| v(x, y, z))
            })
            .collect::<Vec<_>>(),
    );
    let (rb, ru, rs) = ([xa, xb, ya, yo], [xa, xb, yu, yo], [xa, xb, ys, yo]);
    let l = xb - xa;
    let cut = vec![
        on_side(&course_joints(cfg, l, zb + 0.01, zs, &mut rng, 99.0, 7.0, 0.35, (yu - ys) / (zs - zb)), "front", rs),
        on_side(&course_joints(cfg, l, zs, zt - 3.6, &mut rng, 4.6, 8.0, 0.35, 0.0), "front", ru),
        on_side(&course_joints(cfg, l, PH, zt, &mut rng, 4.6, 8.0, 0.35, 0.0), "back", rb),
        on_side(&course_joints(cfg, yo - ya, PH, zb, &mut rng, 4.5, 6.0, 0.35, 0.0), "left", rb),
        on_side(&course_joints(cfg, yo - yu, zs, zt, &mut rng, 4.6, 6.0, 0.35, 0.0), "left", ru),
        flags(cfg, xa + 0.6, xb - 0.6, yu + 0.6, yo - 0.6, zt, &mut rng, 5.0, 0.4),
    ];
    let wall = diff(&union(&[w, vec![cor]].concat()), &cut);
    // stone ring on the upper wall
    let (xr, zr) = ((xa + xb) / 2.0, PH + 19.0);
    let yr = yu - 4.6;
    let ring = &cyl_x(yr, zr, 4.2, xr - 1.1, xr + 1.1, cfg.seg(48)) - &cyl_x(yr, zr, 2.3, xr - 2.0, xr + 2.0, cfg.seg(40));
    let ring = union(
        &[
            vec![ring.clone()],
            [-1.0, 1.0]
                .into_iter()
                .flat_map(|q| {
                    (0..360).step_by(45).map(move |a| {
                        let p = polar(yr, zr, 3.25, a as f64);
                        ball(cfg, xr + q * 1.1, p[0], p[1], cfg.pick(0.55, 0.7), [1.0, 1.0, 1.0], 10)
                    })
                })
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let ten = vec![
        bx(xr - 1.1, xr + 1.1, yr + 3.4, yu + 0.5, zr - 2.2, zr + 2.2),
        hull_points(
            &[xr - 1.1, xr + 1.1]
                .into_iter()
                .flat_map(|x| {
                    [[yu + 0.3, zr - 10.0], [yu + 0.3, zr - 2.0], [yr + 0.4, zr - 3.6]].into_iter().map(move |[y, z]| v(x, y, z))
                })
                .collect::<Vec<_>>(),
        ),
    ];
    let mut det = [vec![ring], ten].concat();
    det.extend(
        [v(xa + 3.0, xr - 6.0, 1.0), v(xr + 6.0, xb - 3.0, -1.0)]
            .into_iter()
            .map(|V3([a, b, f])| on_side(&serpent_band(cfg, a, b, zr, 4.2, -0.9, 0.4, f), "front", [0.0, 0.0, yu, yo])),
    );
    det.extend(arange(xa + 4.0, xb - 3.0, 6.0).into_iter().enumerate().map(|(k, u)| {
        on_side(
            &step_fret(cfg, u, zb / 2.0 + PH / 2.0, cfg.pick(1.4, 1.6), -0.7, 0.4, if k % 2 != 0 { 1.0 } else { -1.0 }),
            "front",
            [0.0, 0.0, ya, yo],
        )
    }));
    det.extend(arange(xa + 3.0, xb - 2.0, 4.5).into_iter().enumerate().map(|(k, u)| {
        on_side(
            &step_fret(cfg, u, zt - 1.4, cfg.pick(1.15, 1.35), -1.7, -0.6, if k % 2 != 0 { 1.0 } else { -1.0 }),
            "front",
            [0.0, 0.0, yu, yo],
        )
    }));
    det.extend([
        on_side(&step_fret(cfg, 0.0, zt - 7.0, 1.5, -0.7, 0.4, 1.0), "left", ru),
        on_side(&step_fret(cfg, 0.0, zb / 2.0 + PH / 2.0, 1.4, -0.7, 0.4, -1.0), "left", rb),
    ]);
    let wall = union(&[vec![wall.clone()], det].concat());
    let walls = union(&[wall.clone(), wall.mirror([0.0, 1.0, 0.0])]);
    // spectator steps across the +X end, up to the wall tops
    // back of the steps, inside the plate edge
    let xe = 35.6;
    let (n, dx) = (4, (xe - xb) / 4.0);
    let dz = (zt - PH) / n as f64;
    let mut steps = Vec::new();
    for k in 0..n {
        let r = [xb + k as f64 * dx, xe, -yo, yo];
        let (z0, z1) = (PH + k as f64 * dz, PH + (k + 1) as f64 * dz);
        let b = bx(r[0], r[1], r[2], r[3], z0 - 0.3, z1);
        let c = vec![
            on_side(&course_joints(cfg, 2.0 * yo, z0, z1 - 2.4, &mut rng, 3.4, 7.0, 0.35, 0.0), "left", r),
            flags(cfg, r[0] + 0.6, r[0] + dx - 0.6, -yo + 0.6, yo - 0.6, z1, &mut rng, 6.0, 0.4),
        ];
        steps.push(diff(&b, &c));
        steps.push(on_side(&cornice(2.0 * yo, z1 - 1.6, 0.6, 1.6, false), "left", r));
        steps.extend(
            arange(-yo + 3.0, yo - 2.0, 4.0)
                .into_iter()
                .map(|u| on_side(&cyl_y(u, z1 - 0.8, cfg.pick(0.55, 0.65), -1.0, -0.4, 12), "left", r)),
        );
    }
    let rs = [xb, xe, -yo, yo];
    let steps = diff(
        &union(&steps),
        &[
            ["back", "front"]
                .into_iter()
                .map(|s| on_side(&course_joints(cfg, xe - xb, PH, zt, &mut rng, 99.0, 6.5, 0.35, 0.0), s, rs))
                .collect::<Vec<_>>(),
            vec![on_side(&course_joints(cfg, 2.0 * yo, PH, zt - 1.6, &mut rng, 4.6, 8.0, 0.35, 0.0), "right", rs)],
        ]
        .concat(),
    );
    let steps = union(
        &[
            vec![
                steps.clone(),
                on_side(&sun_disk(cfg, 0.0, PH + 14.0, 6.4, -1.1, 0.4, 16), "right", rs),
                on_side(&cornice(2.0 * yo, zt - 1.6, 0.6, 1.6, false), "right", rs),
            ],
            [-14.0, 14.0]
                .into_iter()
                .map(|u| on_side(&jaguar_mask(cfg, u, PH + 14.6, 3.6, -1.4, 0.4), "right", rs))
                .collect::<Vec<_>>(),
            [v(-22.0, -3.0, 1.0), v(3.0, 22.0, -1.0)]
                .into_iter()
                .map(|V3([a, b, f])| on_side(&serpent_band(cfg, a, b, PH + 5.0, 4.2, -0.9, 0.4, f), "right", rs))
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let m = union(&[plate, walls, steps]);
    // floor: flags, three marker stones on the axis
    let mk = vec![(-20.0, "jaguar"), (xr, "sun"), (14.0, "jaguar")];
    let disc = mk.iter().copied().map(|(x, _)| cyl(x, 0.0, PH - 0.6, 5.4, 1.0, cfg.seg(48))).collect::<Vec<_>>();
    let fl = &flags(cfg, -37.4, xb - 0.4, -ya + 0.4, ya - 0.4, PH, &mut rng, 6.5, 0.4)
        - &union(&mk.iter().copied().map(|(x, _)| cyl(x, 0.0, 0.0, 6.0, 9.0, 40)).collect::<Vec<_>>());
    let fl2 = &flags(cfg, -37.4, xa - 0.4, -yo + 0.4, -ya, PH, &mut rng, 6.0, 0.4)
        + &flags(cfg, -37.4, xa - 0.4, ya, yo - 0.4, PH, &mut rng, 6.0, 0.4);
    let m = diff(&m, &[fl, fl2]);
    let mut mark = Vec::new();
    for (x, kind) in mk.iter().copied() {
        let rim = &cyl(x, 0.0, PH - 0.3, 5.4, 0.9, cfg.seg(48)) - &cyl(x, 0.0, PH + 0.3, 4.4, 1.0, cfg.seg(48));
        if kind == "sun" {
            mark.extend([rim.clone(), flat(&sun_disk(cfg, 0.0, 0.0, 4.0, -0.5, 0.5, 16), x, 0.0, PH + 0.1)]);
        } else {
            mark.extend([
                rim,
                flat(&jaguar_mask(cfg, 0.0, 0.0, 2.2, -0.4, 0.4), x, 0.0, PH + 0.2),
                cyl(x, 0.0, PH - 0.3, 4.6, 0.6, 40),
            ]);
        }
    }
    let m = union(&[vec![m.clone()], disc, mark].concat());
    let sf = Surface::new(&m);
    let gr = vec![
        vine(
            cfg,
            &sf,
            &[[-26.0, PH + 1.0], [-23.0, PH + 8.0], [-25.0, PH + 15.0], [-21.0, PH + 24.0]],
            &mut rng,
            Some(180.0),
            2,
            3.0,
            1.6,
        ),
        vine(
            cfg,
            &sf,
            &[[10.0, PH + 1.0], [13.0, PH + 9.0], [9.0, PH + 17.0], [12.0, PH + 25.0]],
            &mut rng,
            Some(180.0),
            2,
            3.0,
            1.6,
        ),
        vine(
            cfg,
            &sf,
            &[[-14.0, PH + 1.0], [-17.0, PH + 9.0], [-13.0, PH + 18.0], [-16.0, PH + 25.0]],
            &mut rng,
            Some(0.0),
            2,
            3.0,
            1.6,
        ),
        vine(cfg, &sf, &[[18.0, PH + 1.0], [15.0, PH + 10.0], [19.0, PH + 18.0]], &mut rng, Some(0.0), 2, 3.0, 1.6),
        root(
            cfg,
            &sf,
            &[[-4.0, PH + 0.5], [-1.0, PH + 9.0], [-5.0, PH + 17.0], [-2.0, PH + 26.0]],
            Some(180.0),
            1.8,
            0.9,
            1.8,
            0.25,
        ),
        root(cfg, &sf, &[[6.0, PH + 0.5], [3.0, PH + 10.0], [7.0, PH + 20.0]], Some(0.0), 1.7, 0.9, 1.8, 0.25),
        vine(cfg, &sf, &[[-23.0, PH + 1.0], [-21.0, PH + 9.0], [-24.0, PH + 16.0]], &mut rng, Some(-90.0), 2, 3.0, 1.6),
        vine(cfg, &sf, &[[18.0, PH + 1.0], [16.0, PH + 7.0], [19.0, PH + 12.0]], &mut rng, Some(-90.0), 2, 3.0, 1.6),
        root(cfg, &sf, &[[28.0, 30.0], [29.0, 20.0], [31.0, 10.0], [30.0, 0.0]], None, 1.6, 0.9, 1.8, 0.25),
        vine(cfg, &sf, &[[26.0, -20.0], [30.0, -14.0], [33.0, -6.0]], &mut rng, None, 2, 3.0, 1.6),
        vine(cfg, &sf, &[[-27.0, 22.6], [-20.0, 21.4], [-12.0, 23.2], [-6.0, 22.0]], &mut rng, None, 2, 3.0, 1.6),
        vine(cfg, &sf, &[[4.0, -22.0], [10.0, -23.2], [17.0, -21.4]], &mut rng, None, 2, 3.0, 1.6),
        vine(
            cfg,
            &sf,
            &[[-26.0, PH + 1.0], [-23.0, PH + 9.0], [-25.6, PH + 17.0], [-22.0, PH + 25.0]],
            &mut rng,
            Some(90.0),
            2,
            3.0,
            1.6,
        ),
        vine(
            cfg,
            &sf,
            &[[14.0, PH + 1.0], [17.0, PH + 10.0], [13.0, PH + 19.0], [16.0, PH + 25.0]],
            &mut rng,
            Some(90.0),
            2,
            3.0,
            1.6,
        ),
        root(
            cfg,
            &sf,
            &[[-2.0, PH + 0.5], [1.0, PH + 10.0], [-2.0, PH + 19.0], [1.0, PH + 26.0]],
            Some(90.0),
            1.8,
            0.9,
            1.8,
            0.25,
        ),
        fern(cfg, -34.0, 20.0, PH + 0.2, 3.8, &mut rng, 8),
        broadleaf(cfg, -34.0, -20.0, PH + 0.2, 3.8, &mut rng, 5, 52.0),
        broadleaf(cfg, -33.6, -14.8, PH + 0.2, 3.4, &mut rng, 5, 52.0),
        broadleaf(cfg, -33.8, 14.6, PH + 0.2, 3.4, &mut rng, 5, 52.0),
        litter(
            cfg,
            &sf,
            &[[-36.4, -31.0, -22.6, 22.6], [-29.0, xb - 1.0, -12.6, -10.6], [-29.0, xb - 1.0, 10.6, 12.6]],
            22,
            &mut rng,
            [2.6, 3.8],
        ),
    ];
    filled(vec![("court", &union(&[vec![m], gr].concat()) ^ &bx(-38.0, 38.0, -25.3, 25.3, 0.0, 200.0))])
}

/// Face-local relief (outward -Y) laid flat on a floor, facing up, its face plane at height z.
fn flat(m: &Manifold, x: f64, y: f64, z: f64) -> Manifold {
    m.rotate(-90.0, 0.0, 0.0).translate(x, y, z)
}
