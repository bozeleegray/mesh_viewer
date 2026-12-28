//! Jaguar Gate (#136), 3x1. Pieces: gate (plate, gate block whose front is a jaguar face with the corbelled passage
//! as its open jaws, two guard ledges, wall sockets at both ends), clip (dog-bone clip for the wall joint).
use crate::geom::v;
use crate::kits::deepworks::{on_side, side_len};
use crate::kits::jungle::{
    Surface, broadleaf, corbel, corbel_frame, course_joints, fern, flags, jungle_plate, rect_at, root, tier, vine,
};
use crate::kits::underdark::{Area, PH, ball, filled, inset};
use crate::kits::village::{arange, bx, cyl_y, diff, hull_points, union};
use crate::kits::village_join::{dogbone_clip, dogbone_socket};
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 136;
    let mut rng = Rng::new(seed as u64);
    let (hx, hy) = (1.5 * 25.4 - 0.2, 0.5 * 25.4 - 0.2);
    // gate block half length, half depth, top
    let (xg, yg, zg) = (17.0, 9.4, PH + 52.0);
    // passage width and height
    let (w, hp) = (16.0, 34.0);
    // guard ledge top
    let zl = PH + 16.0;
    let plate = jungle_plate(cfg, 3.0, 1.0, seed, &[Area::Rect([-hx, hx, -hy, hy])], Vec::new(), 0.8, 0.2, &[], 0.3);
    let r = [-xg, xg, -yg, yg];
    let blk = bx(r[0], r[1], r[2], r[3], PH - 0.4, zg);
    let mut cut = ["back"]
        .into_iter()
        .map(|q| on_side(&course_joints(cfg, side_len(q, r), PH + 0.5, zg - 3.0, &mut rng, 4.4, 7.0, 0.35, 0.0), q, r))
        .collect::<Vec<_>>();
    cut.push(corbel(cfg, 0.0, PH, w, hp, -yg - 2.0, yg + 2.0, 0.0, 4, None));
    cut.push({
        let p = inset(r, 0.6);
        flags(cfg, p[0], p[1], p[2], p[3], zg, &mut rng, 5.0, 0.4)
    });
    // plain surround on the back
    let frame = corbel_frame(cfg, 0.0, PH, w, hp, yg, yg, 0.8, 2.0, false).rotate(0.0, 0.0, 180.0);
    let cor = hull_points(
        &[[zg - 2.6, 0.0], [zg - 1.6, -1.0], [zg, -1.0]]
            .into_iter()
            .flat_map(|[z, e]| rect_at(inset(r, e), z))
            .collect::<Vec<_>>(),
    );
    let gate =
        diff(&union(&[blk, cor, frame]), &[cut, vec![corbel(cfg, 0.0, PH, w, hp, -yg - 4.0, yg + 4.0, 0.0, 4, None)]].concat());
    // jaguar face on the front: brow over the jaws, eyes, ears on the top corners, muzzle, fangs at the jaw corners
    let yf = -yg;
    // FDM: blunt fang tips
    let tip = cfg.pick(0.0, 0.55);
    let mut face = Vec::new();
    // upper lip
    face.push(hull_points(
        &[-xg + 1.0, xg - 1.0]
            .into_iter()
            .flat_map(|x| {
                [[yf + 0.2, PH + hp + 2.0], [yf - 1.6, PH + hp + 3.0], [yf - 1.6, PH + hp + 5.4], [yf + 0.2, PH + hp + 6.4]]
                    .into_iter()
                    .map(move |[y, z]| v(x, y, z))
            })
            .collect::<Vec<_>>(),
    ));
    for q in [-1.0, 1.0] {
        // brows
        face.push(hull_points(
            &[yf + 0.2, yf - 1.8]
                .into_iter()
                .flat_map(|y| {
                    [[2.0, zg - 8.0], [13.0, zg - 5.4], [13.0, zg - 3.6], [2.0, zg - 5.6]]
                        .into_iter()
                        .map(move |[a, z]| v(q * a, y, z))
                })
                .collect::<Vec<_>>(),
        ));
        // eyes
        face.push(ball(cfg, q * 7.6, yf + 0.2, zg - 9.6, 2.6, [1.2, 0.7, 0.8], 24));
        // pupils
        face.push(ball(cfg, q * 7.6, yf - 1.4, zg - 9.6, 1.0, [1.0, 0.8, 1.3], 14));
        // ears
        face.push(
            &cyl_y(q * (xg - 3.4), zg - 0.6, 3.6, yf - 0.8, yg - 2.0, 32) ^ &bx(-40.0, 40.0, -20.0, 20.0, zg - 2.0, zg + 4.0),
        );
        face.push(
            &cyl_y(q * (xg - 3.4), zg - 0.4, 1.6, yf - 1.4, yf + 0.4, 24) ^ &bx(-40.0, 40.0, -20.0, 20.0, zg - 1.0, zg + 4.0),
        );
        // upper fangs on the jamb edges
        for (k, [u, h]) in [[w / 2.0 + 0.2, 7.0], [w / 2.0 - 1.6, 4.6]].into_iter().enumerate() {
            let fw = if k == 0 { 1.4 } else { 1.0 };
            face.push(hull_points(
                &[yf + 0.6, yf - 1.2]
                    .into_iter()
                    .flat_map(|y| {
                        [
                            [-fw, PH + hp - 2.0 - 1.0 * k as f64],
                            [fw, PH + hp - 2.0 - 1.0 * k as f64],
                            [-tip, PH + hp - 2.0 - h],
                            [tip, PH + hp - 2.0 - h],
                        ]
                        .into_iter()
                        .map(move |[e, z]| v(q * (u + e), y, z))
                    })
                    .collect::<Vec<_>>(),
            ));
        }
        // lower fangs
        face.push(hull_points(
            &[yf + 0.6, yf - 1.2]
                .into_iter()
                .flat_map(|y| {
                    [[-1.4, PH + 1.2], [1.4, PH + 1.2], [-tip, PH + 6.6], [tip, PH + 6.6]]
                        .into_iter()
                        .map(move |[e, z]| v(q * (w / 2.0 + 0.2 + e), y, z))
                })
                .collect::<Vec<_>>(),
        ));
        // rosette spots on the cheeks
        for [x, z] in
            [[12.4, PH + 22.0], [14.0, PH + 15.0], [12.0, PH + 9.0], [14.4, PH + 28.0], [11.6, PH + 32.0], [13.6, PH + 38.0]]
        {
            // FDM: solid spots
            face.push(diff(
                &cyl_y(q * x, z, 1.6, yf - 0.6, yf + 0.2, 24),
                &if cfg.fdm { vec![] } else { vec![cyl_y(q * x, z, 0.75, yf - 1.0, yf - 0.1, 16)] },
            ));
        }
    }
    // muzzle
    face.push(hull_points(
        &[yf + 0.2, yf - 2.6]
            .into_iter()
            .flat_map(|y| {
                [
                    [-3.4, PH + hp + 6.0],
                    [3.4, PH + hp + 6.0],
                    [2.0, PH + hp + 9.6],
                    [-2.0, PH + hp + 9.6],
                    [-1.2, zg - 8.4],
                    [1.2, zg - 8.4],
                ]
                .into_iter()
                .map(move |[a, z]| v(a, y, z))
            })
            .collect::<Vec<_>>(),
    ));
    // lower lip sill
    face.push(hull_points(
        &[-w / 2.0 - 3.0, w / 2.0 + 3.0]
            .into_iter()
            .flat_map(|x| {
                [[yf - 1.6, PH - 0.3], [yf - 1.6, PH + 0.9], [yf + 0.2, PH + 0.9], [yf + 0.2, PH - 0.3]]
                    .into_iter()
                    .map(move |[y, z]| v(x, y, z))
            })
            .collect::<Vec<_>>(),
    ));
    // guard ledges either side: a sloped-and-panelled platform reached by a narrow stair at the back
    let mut wings = Vec::new();
    for q in [-1.0, 1.0] {
        let r_ = if q > 0.0 { [xg - 0.4, hx, -hy, hy] } else { [-hx, -xg + 0.4, -hy, hy] };
        wings.push(tier(
            cfg,
            r_,
            PH - 0.4,
            zl,
            "mixed",
            &mut rng,
            &[],
            0.4,
            &["front", "back", if q > 0.0 { "right" } else { "left" }],
        ));
        let x0 = q * (xg + 2.0);
        // parapet against the gate
        wings.push(
            &hull_points(
                &[0.0, 4.0]
                    .into_iter()
                    .flat_map(|e| {
                        [[hy - 1.6, zl + 3.4], [hy - 1.6, zl + 0.0], [-hy + 1.6, zl + 0.0], [-hy + 1.6, zl + 3.4]]
                            .into_iter()
                            .map(move |[y, z]| v(x0 + q * e, y, z))
                    })
                    .collect::<Vec<_>>(),
            ) ^ &bx(-40.0, 40.0, -20.0, 20.0, 0.0, 200.0),
        );
    }
    let socks = vec![
        dogbone_socket(cfg, [hx + 0.2, 0.0, 0.0], zl, 3.0, 2.4, 2.2, 4.0),
        dogbone_socket(cfg, [-hx - 0.2, 0.0, 180.0], zl, 3.0, 2.4, 2.2, 4.0),
    ];
    let m = diff(
        &union(&[vec![plate, gate.clone()], face, wings].concat()),
        &[
            socks,
            if cfg.fdm {
                Vec::new()
            } else {
                vec![
                    flags(cfg, xg + 2.0 + 4.2, hx - 1.0, -hy + 1.4, hy - 1.4, zl, &mut rng, 4.4, 0.4),
                    flags(cfg, -hx + 1.0, -xg - 6.2, -hy + 1.4, hy - 1.4, zl, &mut rng, 4.4, 0.4),
                ]
            },
        ]
        .concat(),
    );
    // overgrowth
    let sf = Surface::new(&m);
    let mut ov = vec![
        vine(
            cfg,
            &sf,
            &arange(zg - 4.0, PH + 6.0, -2.4).into_iter().map(|z| [-xg + 2.0 + 0.8 * z.sin(), z]).collect::<Vec<_>>(),
            &mut rng,
            Some(180.0),
            2,
            3.0,
            1.6,
        ),
        vine(
            cfg,
            &sf,
            &arange(zg - 3.0, PH + 8.0, -2.4).into_iter().map(|z| [xg - 2.4 + 0.8 * z.sin(), z]).collect::<Vec<_>>(),
            &mut rng,
            Some(180.0),
            2,
            3.0,
            1.6,
        ),
        root(
            cfg,
            &sf,
            &[[-xg + 3.0, zg + 1.0], [-xg + 2.0, zg - 6.0], [-xg + 3.2, zg - 14.0]],
            Some(180.0),
            1.4,
            0.75,
            1.8,
            0.25,
        ),
    ];
    // FDM: plants too fine on the narrow ledges
    if !cfg.fdm {
        ov.extend([
            fern(cfg, -hx + 3.4, -hy + 3.6, zl, 3.2, &mut rng, 8),
            fern(cfg, hx - 3.4, hy - 3.6, zl, 3.2, &mut rng, 8),
            broadleaf(cfg, xg + 3.0, -hy + 2.4, PH + 0.1, 2.6, &mut rng, 5, 52.0),
        ]);
    }
    let gate = &union(&[vec![m], ov].concat()) ^ &bx(-hx, hx, -hy, hy, 0.0, 200.0);
    // spare clip shown lying on the ledge
    filled(vec![("gate", gate), ("clip", dogbone_clip(cfg, 27.6, 0.0, zl + 0.01, 0.0, 3.0, 2.4, 2.2, 4.0))])
}
