//! Citadel Wall, corner module (#231), 1x1. Outer faces -Y and -X; ends at +X and +Y. Pieces: corner, clip.
use crate::geom::v;
use crate::kits::infernal::{
    basalt_face, basalt_joints, basalt_plate, citadel_clip, claw_buttress, horn, horned_parapet, horned_skull, iron_chain, jag,
    mark, oct_faces, octagon, pave, rect, ring_bolt, spike, DOG_BAR, DOG_D, DOG_L, DOG_R, PH, WALK,
};
use crate::kits::underdark::{polar, turn};
use crate::kits::village::{bx, diff, union};
use crate::kits::village_join::dogbone_socket;
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

/// outer face of the wall body
const YW: f64 = -9.0;
/// half depth of a wall module
const HY: f64 = 12.5;
/// the masonry stops this far below a paved walk, so that the paving joints show
const BED: f64 = 0.7;
/// sockets: offset of the joint from the module's center line, on the middle of the walk
const YS: f64 = 1.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(2312);
    let plate = {
        let cracks_a =
            vec![jag([-3.0, -10.5], [6.5, -10.6], &mut rng, 4, 0.4), jag([-10.5, -3.0], [-10.6, 6.5], &mut rng, 4, 0.4)];
        basalt_plate(cfg, 1.0, 1.0, &mut rng, &cracks_a, Some(&rect(YW, 13.0, YW, 13.0)), 5.5, 0.2, PH)
    };
    let body = bx(YW, HY, YW, HY, 0.0, WALK - BED);
    let f1 = basalt_face(cfg, HY - YW, PH, WALK - 5.4, &mut rng, [2.8, 4.4], [6.0, 13.0], [0.15, 0.8], &[]).translate(
        (HY + YW) / 2.0,
        YW,
        0.0,
    );
    let f2 = turn(
        &basalt_face(cfg, HY - YW, PH, WALK - 5.4, &mut rng, [2.8, 4.4], [6.0, 13.0], [0.15, 0.8], &[]).translate(
            -(HY + YW) / 2.0,
            YW,
            0.0,
        ),
        0.0,
        0.0,
        -90.0,
    );
    // both inner faces butt the next module, so their joints are cut in, not proud
    let ends = [[1.0, 90.0], [-1.0, 180.0]]
        .into_iter()
        .map(|[k, a]| {
            turn(
                &basalt_joints(cfg, HY - YW, PH + 1.0, WALK - 4.5, &mut rng, 0.4).translate(k * (HY + YW) / 2.0, -HY, 0.0),
                0.0,
                0.0,
                a,
            )
        })
        .collect::<Vec<_>>();
    let walk = pave(cfg, &rect(YW + 0.6, HY, YW + 0.6, HY), WALK - 0.25, &mut rng, 5.0, 0.25);
    let par = horned_parapet(cfg, -HY + 0.9, HY, YW, WALK, 2, 2.4, 3.2, 1.6, 2.6, 5.5, 4.4);
    let par2 = turn(&horned_parapet(cfg, -HY, HY - 0.9, YW, WALK, 2, 2.4, 3.2, 1.6, 2.6, 5.5, 4.4), 0.0, 0.0, -90.0);
    // corner bastion: a basalt column that rises past the walk and ends in a great horn
    let cx = -8.6;
    let cy = -8.6;
    let mut bast = vec![
        octagon(cx, cy, 0.0, WALK - 4.0, 3.3, None),
        octagon(cx, cy, WALK - 4.01, WALK - 3.4, 3.3, Some(3.9)),
        octagon(cx, cy, WALK - 3.41, WALK + 7.0, 3.9, None),
        octagon(cx, cy, WALK + 6.99, WALK + 9.0, 3.9, Some(2.4)),
    ];
    bast.push(oct_faces(cfg, cx, cy, 3.3, PH, WALK - 5.0, &mut rng, &[3.0, 4.0, 5.0], [2.7, 3.4], [6.0, 13.0], [0.05, 0.3]));
    bast.push(horn(
        cfg,
        &[
            v(cx, cy, WALK + 8.0),
            v(cx - 0.4, cy - 0.4, WALK + 12.0),
            v(cx + 0.6, cy + 0.6, WALK + 17.0),
            v(cx + 2.8, cy + 2.8, WALK + 21.0),
        ],
        2.3,
        0.6,
        5,
        16,
        1.0,
    ));
    for a in [-90.0, 0.0, 90.0, 180.0] {
        bast.push(horn(
            cfg,
            &[
                {
                    let pt = polar(cx, cy, 3.0, a);
                    v(pt[0], pt[1], WALK + 5.6)
                },
                {
                    let pt = polar(cx, cy, 3.8, a);
                    v(pt[0], pt[1], WALK + 8.6)
                },
                {
                    let pt = polar(cx, cy, 2.7, a);
                    v(pt[0], pt[1], WALK + 12.0)
                },
            ],
            1.1,
            cfg.pick(0.4, 0.55),
            0,
            12,
            1.0,
        ));
    }
    let dress = vec![
        spike(cfg, v(2.4, YW + 0.3, 13.0), v(2.4, YW - 2.4, 21.5), 1.0),
        horned_skull(cfg, 2.4, YW - 1.5, 16.8, 1.8, 0.0, false),
        ring_bolt(cfg, -3.6, YW + 0.1, 27.2, 1.5),
        ring_bolt(cfg, 9.6, YW + 0.1, 27.2, 1.5),
        iron_chain(cfg, v(-3.6, YW - 0.9, 26.0), v(9.6, YW - 0.9, 26.0), 3.4, Some(1.25)),
        claw_buttress(20.0, HY + YW - 0.1, 3.6).translate(9.4, YW, 0.0),
    ];
    let side = vec![
        spike(cfg, v(-2.0, YW + 0.3, 13.0), v(-2.0, YW - 2.4, 21.5), 1.0),
        mark(cfg, 2, 2.5, YW - 1.3, YW + 0.3, true, None).translate(-2.0, 0.0, 26.0),
        claw_buttress(20.0, HY + YW - 0.1, 3.6).translate(-9.4, YW, 0.0),
    ];
    let m =
        union(&[vec![plate, body, f1, f2, walk, par, par2], bast, dress, vec![turn(&union(&side), 0.0, 0.0, -90.0)]].concat());
    let m = diff(
        &m,
        &[
            vec![
                dogbone_socket(cfg, [12.7, YS, 0.0], WALK, DOG_D, DOG_BAR, DOG_R, DOG_L),
                dogbone_socket(cfg, [YS, 12.7, 90.0], WALK, DOG_D, DOG_BAR, DOG_R, DOG_L),
            ],
            ends,
        ]
        .concat(),
    );
    Ok(Built {
        pieces: vec![("corner", &m ^ &bx(-HY, HY, -HY, HY, 0.0, 90.0)), ("clip", citadel_clip(cfg, 3.0, 6.6))],
        info: Vec::new(),
    })
}
