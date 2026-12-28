//! Outer corner of the wall: the front run turns to the left run; joints at +X and +Y.
use crate::geom::v;
use crate::kits::rampart::{EDGE, JOINT_Y, PT, WALK_Z, WALL_B, chip, ivy, parapet, rob, slit, spill, wall_sockets, wn};
use crate::kits::ruin::{PH, STOREY, block, crack, creeper, flags, gap, tuft};
use crate::kits::underdark::filled;
use crate::kits::village::{G, bx, diff, hull, union};
use crate::kits::village_masonry::ashlar_texture;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2221;
    let mut rng = Rng::new(seed);
    let (e, n) = (G / 2.0, wn(cfg));
    let c = STOREY / n as f64;
    let b = WALL_B;
    let l = e + b;
    let tex = [0, 1]
        .into_iter()
        .map(|p| ashlar_texture(cfg, l, PH, WALK_Z, &mut rng, p, false, true, Some([c, c]), cfg.choose([6.0, 9.0], [8.5, 12.0])))
        .collect::<Vec<_>>();
    let mut q = Vec::new();
    // quoins: long and short by turns on the two faces
    for k in 0..n {
        let [a, d] = if k % 2 != 0 { [7.0, 4.2] } else { [4.2, 7.0] };
        let g = gap(cfg) / 2.0;
        q.push(bx(-b - 0.55, -b + a, -b - 0.55, -b + d, PH + k as f64 * c + g, PH + (k + 1) as f64 * c - g));
    }
    let zone = (0..n)
        .map(|k| {
            bx(
                -b - 2.0,
                -b + (if k % 2 != 0 { 7.0 } else { 4.2 }) + gap(cfg),
                -b - 2.0,
                -b + (if k % 2 != 0 { 4.2 } else { 7.0 }) + gap(cfg),
                PH + k as f64 * c,
                PH + (k + 1) as f64 * c,
            )
        })
        .collect::<Vec<_>>();
    let xm = (e - b) / 2.0;
    let skin = diff(&union(&[tex[0].translate(xm, -b, 0.0), tex[1].rotate(0.0, 0.0, -90.0).translate(-b, xm, 0.0)]), &zone);
    let m = union(&[vec![bx(-b, e, -b, e, PH, WALK_Z), skin], q.clone()].concat());
    let (fr, sl) = slit(cfg, 0.0, 14.6);
    let m = diff(&m, &[bx(-b - 3.0, -b + 0.01, -0.5, 7.5, 12.4, 26.4)]);
    let m = diff(
        &union(&[m.clone(), fr.rotate(0.0, 0.0, -90.0).translate(-b, 3.5, 0.0)]),
        &[sl.rotate(0.0, 0.0, -90.0).translate(-b, 3.5, 0.0)],
    );
    let m = rob(cfg, &m, &[[3.4, 6.0, 5.6, -1.0], [7.6, 5.0, 4.6, -1.0], [-1.0, 2.0, 5.0, -1.0]], b, PH, c, &mut rng);
    let m = diff(
        &m,
        &[
            crack(cfg, &[[9.0, 36.0], [7.4, 31.0], [9.6, 27.0]], 0.0, 0.7).translate(0.0, -b, 0.0),
            crack(cfg, &[[2.0, 14.5], [0.6, 9.0], [2.6, 4.0]], 0.0, 0.7).translate(0.0, -b, 0.0),
        ],
    );
    let m = diff(&m, &[bx(-99.0, 99.0, -99.0, 99.0, WALK_Z - 1.4, 99.0)]);
    let lip = hull(&[bx(-b, e, -b, e, WALK_Z - 3.2, WALK_Z - 3.1), bx(-EDGE, e, -EDGE, e, WALK_Z - 2.1, WALK_Z)]);
    let lip = diff(&lip, &[bx(-EDGE + PT - 0.2, 99.0, -EDGE + PT - 0.2, 99.0, WALK_Z - 1.0, 99.0)]);
    let q = -EDGE + PT - 0.3;
    let m = union(&[
        m.clone(),
        lip,
        flags(cfg, q, e, q, e, WALK_Z - 1.6, WALK_Z, &mut rng, 6.0, 0.12, 0.25, None),
        parapet(cfg, -EDGE, e, &mut rng, &[(6.35, "low"), (-6.35, "left")]),
        parapet(cfg, -e, EDGE, &mut rng, &[(-6.35, "gone"), (6.35, "right")]).rotate(0.0, 0.0, -90.0),
    ]);
    let m = diff(&m, &[chip(v(-EDGE, -EDGE, WALK_Z + cfg.pick(3.0 * 3.6, 9.0) - 1.6), v(-0.8, -0.6, 1.0), 4.0)]);
    let m = union(
        &[
            vec![
                m.clone(),
                corner_plate(cfg, &mut rng),
                spill(cfg, 7.0, -9.6, 5.4, 3.6, 4.0, &mut rng, 6, &[], [-12.6, 12.6], PH, [1.6, 2.4]),
                block(cfg, -8.3, -8.3, WALK_Z + 0.5, 2.2, &mut rng, 25.0),
            ],
            vec![
                tuft(cfg, -11.6, 10.4, PH, &mut rng, 2.4, None),
                tuft(cfg, -4.4, -11.6, PH, &mut rng, 2.4, None),
                ivy(cfg, &[[-7.4, PH], [-5.4, 9.0], [-7.2, 16.0], [-5.2, 23.0], [-6.6, 29.0]], -1.0, b + 0.2, &mut rng),
                creeper(cfg, &[[9.4, PH], [8.4, 8.0], [10.2, 15.0], [9.0, 22.0], [10.2, 30.0]], &mut rng, None, None, 1.7)
                    .rotate(0.0, 0.0, -90.0)
                    .translate(-b, 0.0, 0.0),
            ],
        ]
        .concat(),
    );
    let m = diff(&(&m ^ &bx(-e, e, -e, e, 0.0, 99.0)), &[wall_sockets(cfg, &[v(e, JOINT_Y, 0.0), v(JOINT_Y, e, 90.0)])]);
    filled(vec![("wall", m)])
}

fn corner_plate(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let e = G / 2.0;
    let b = e - 0.1;
    let sl = hull(&[bx(-b, e, -b, e, 0.0, PH - 0.9), bx(-b + 0.7, e, -b + 0.7, e, PH - 0.3, PH - 0.2)]);
    union(&[sl, flags(cfg, -b + 0.8, e, -b + 0.8, e, PH - 1.0, PH, rng, 6.0, 0.12, 0.25, None)])
}
