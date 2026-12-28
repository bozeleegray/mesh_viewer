//! Net loft, 2x1. A tall, narrow tarred clapboard store on a shingle plot with its gable end to the
//! west. In the west end wall: a ground-floor doorway and, above it, a loft hatch with both doors
//! open and a bracketed hoist arm with pulley block, rope and hook over it. Inside, nets hang from
//! two cross poles below the roof; the open floor is reachable once the roof is lifted. In the yard: a
//! net drying between two posts, a tar barrel and a heap of net. Two pieces: loft and a removable
//! 50-degree tarred-shingle gable roof.
use crate::geom::{M3, V3, v};
use crate::kits::coast::{SH, glass_float, shingle_plate};
use crate::kits::swamp::{coil, net};
use crate::kits::village::{FLOOR, G, Opening, T, arange, bx, cone, cyl, cyl_x, cyl_y, diff, hull, prism_on, rod, sphere, union};
use crate::kits::village_walls::{floorboards, gable_roof, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(253);
    let (w, d, hw) = (24.0, 19.0, 48.0);
    let cx = 11.2;
    let faces = [
        (
            "left",
            vec![
                Opening { kind: "door", u: 0.0, z0: FLOOR, w: 10.0, h: 31.0, ..Opening::default() },
                Opening { kind: "door", u: 0.0, z0: 37.0, w: 7.0, h: 8.0, leaf: "both", ..Opening::default() },
            ],
        ),
        ("right", vec![Opening { kind: "window", u: 0.0, z0: 30.0, w: 5.0, h: 7.0, shutters: false, ..Opening::default() }]),
        ("front", vec![Opening { kind: "window", u: 3.0, z0: 16.0, w: 5.0, h: 7.0, shutters: true, ..Opening::default() }]),
    ];
    let body = &walls(cfg, w, d, hw, &faces, "plank", &mut rng, 0.0, 0.0, T, FLOOR) - &floorboards(w, d, FLOOR, T, 2.8);
    let iy = d / 2.0 - T;
    let mut parts = vec![body];
    // nets hung from two cross poles under the wall top
    let rp = cfg.pick(0.8, 0.9);
    for xp in [-4.0, 4.5] {
        parts.push(cyl_y(xp, 42.0, rp, -iy - 0.6, iy + 0.6, cfg.seg(16)));
        let net_ = net(cfg, -iy + 0.4, iy - 0.4, 0.0, 22.0, 42.0).rotate(0.0, 0.0, 90.0).translate(xp + 1.2, 0.0, 0.0);
        parts.push(net_);
        parts.push(cyl_y(xp + 1.2, 41.8, rp, -iy - 0.6, iy + 0.6, cfg.seg(16)));
    }
    // a coil of rope and two barrels on the floor
    parts.push(coil(cfg, 5.0, -3.0, FLOOR - 0.1, 3.2, 3));
    parts.push(cyl(-5.0, 3.5, FLOOR - 0.1, 2.6, 7.0, cfg.seg(32)));
    // hoist arm over the loft hatch on the west end wall: bracket with a 45-degree underside
    let xw = -w / 2.0;
    let ta = cfg.fdm_min(1.6, 1.8);
    let arm = prism_on(
        &[[xw + 0.5, 39.5], [xw + 0.5, hw - 0.2], [xw - 8.0, hw - 0.2], [xw - 8.0, hw - 2.0], [xw - 0.5 - 0.0, 39.5 + 0.0]],
        -ta / 2.0,
        ta / 2.0,
        M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]),
        V3::splat(0.0),
    );
    let arm = &arm
        ^ &hull(&[
            bx(xw - 8.0, xw + 0.5, -ta / 2.0, ta / 2.0, hw - 2.0, hw - 0.2),
            bx(xw + 0.4, xw + 0.5, -ta / 2.0, ta / 2.0, hw - 2.0 - 8.5, hw - 0.2),
        ]);
    let block = &cyl_y(xw - 6.8, hw - 3.4, 1.4, -1.0, 1.0, cfg.seg(24)) + &bx(xw - 7.5, xw - 6.1, -0.7, 0.7, hw - 3.4, hw - 1.9);
    let rope = rod(v(xw - 5.4, 0.0, hw - 3.4), v(xw - 5.4, 0.0, hw - 9.0), cfg.r_haft(0.45), cfg.seg(12));
    let hook = cone(xw - 5.4, 0.0, hw - 10.6, 0.35, cfg.pick(0.9, 1.0), 1.8, cfg.seg(12));
    parts.extend([arm, block, rope, hook]);
    let loft = union(&parts).translate(cx, 0.0, 0.0);
    // yard to the west: drying net between two posts, tar barrel and a heap of net
    let mut yard = Vec::new();
    let rpo = cfg.pick(0.9, 1.0);
    for xpst in [-22.5, -6.5] {
        yard.push(cyl(xpst, 7.5, SH - 0.2, rpo, 22.0, cfg.seg(16)));
    }
    yard.push(cyl_x(7.5, 21.0, cfg.r_haft(0.5), -22.5, -6.5, cfg.seg(12)));
    yard.push(net(cfg, -21.5, -7.5, 7.5, 9.0, 21.0));
    // tar barrel
    yard.push(cyl(-9.5, -7.5, SH - 0.1, 2.8, 7.4, cfg.seg(32)));
    for zh in [SH + 1.0, SH + 6.0] {
        yard.push(cyl(-9.5, -7.5, zh, 3.05, cfg.fdm_min(0.8, 1.0), cfg.seg(32)));
    }
    let mut heap = Vec::new();
    for _ in 0..6 {
        heap.push(sphere(1.0, cfg.seg(16)).scale(rng.uniform(2.0, 3.0), rng.uniform(1.6, 2.4), rng.uniform(1.0, 1.6)).translate(
            -17.5 + rng.uniform(-2.5, 2.5),
            -6.0 + rng.uniform(-1.5, 1.5),
            SH,
        ));
    }
    let mut heap = &union(&heap) ^ &bx(-24.0, -10.0, -12.0, 0.0, SH - 0.2, 20.0);
    if !cfg.fdm {
        heap = diff(
            &heap,
            &arange(-10.0, -1.0, 1.4)
                .into_iter()
                .map(|y| bx(-25.0, -9.0, y - 0.15, y + 0.15, SH + 0.8, 20.0))
                .collect::<Vec<_>>(),
        );
    }
    yard.push(heap);
    yard.push(glass_float(cfg, -14.0, -1.0, SH, 1.6));
    let yard = union(&yard);
    let keep = union(&[bx(cx - w / 2.0 - 1.0, cx + w / 2.0 + 1.0, -20.0, 20.0, -1.0, 80.0), hull(&[yard.clone()])]);
    let plate = shingle_plate(cfg, 1.0 * G - 0.2, 0.5 * G - 0.2, &mut rng, &keep, Some(40));
    let (roof, _) =
        gable_roof(cfg, w, d, hw, &mut Rng::new(253 + 1), 50.0, "shingle", 2.0, 1.6, T, "plank", None, None, 3.0, None);
    // mirrored in X so the hoist gable faces east, toward the 3/4 preview camera
    Ok(Built {
        pieces: vec![
            ("loft", union(&[plate, loft, yard]).mirror([1.0, 0.0, 0.0])),
            ("roof", roof.translate(cx, 0.0, 0.0).mirror([1.0, 0.0, 0.0])),
        ],
        info: Vec::new(),
    })
}
