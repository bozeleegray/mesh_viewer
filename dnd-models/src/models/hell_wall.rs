//! Citadel Wall, straight module (#231), 2x1. Pieces: wall, clip.
use crate::geom::{v, V3};
use crate::kits::infernal::{
    basalt_face, basalt_plate, bone, brazier, citadel_clip, claw_buttress, ends, horned_parapet, horned_skull, iron_chain, jag,
    mark, niche, pave, rack, rect, ring_bolt, shield, spike, DOG_BAR, DOG_D, DOG_L, DOG_R, PH, WALK,
};
use crate::kits::underdark::turn;
use crate::kits::village::{bx, diff, union};
use crate::kits::village_join::dogbone_socket;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// outer face of the wall body
const YW: f64 = -9.0;
/// half depth of a wall module
const HY: f64 = 12.5;
/// the masonry stops this far below a paved walk, so that the paving joints show
const BED: f64 = 0.7;
/// sockets: offset of the joint from the module's center line, on the middle of the walk
const YS: f64 = 1.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(231);
    let l = 25.2;
    let plate = {
        let cracks_a = vec![
            jag([-23.0, -10.6], [-15.5, -10.4], &mut rng, 4, 0.4),
            jag([-9.6, -10.6], [9.6, -10.6], &mut rng, 7, 0.4),
            jag([15.4, -10.4], [23.0, -10.6], &mut rng, 4, 0.4),
        ];
        basalt_plate(cfg, 2.0, 1.0, &mut rng, &cracks_a, Some(&rect(-26.0, 26.0, YW, 13.0)), 5.5, 0.2, PH)
    };
    let plate = &plate ^ &bx(-l, l, -HY, HY, 0.0, 9.0);
    let body = bx(-l, l, YW, HY - 0.9, 0.0, WALK - BED);
    let face =
        basalt_face(cfg, 2.0 * l, PH, WALK - 5.4, &mut rng, [2.8, 4.4], [6.0, 13.0], [0.15, 0.8], &[]).translate(0.0, YW, 0.0);
    let back = turn(
        &basalt_face(cfg, 2.0 * l, PH, WALK - 0.8, &mut rng, [2.8, 4.4], [6.0, 13.0], [0.1, 0.5], &[]).translate(
            0.0,
            -HY + 0.9,
            0.0,
        ),
        0.0,
        0.0,
        180.0,
    );
    let (mut fr, mut cu, mut inn) = (Vec::new(), Vec::new(), Vec::new());
    // casemates at the back
    for u_ in [-12.0, 12.0] {
        let [f, c] = niche(cfg, u_, PH + 0.6, 14.0, 27.0, -HY + 1.0, 10.5);
        fr.push(turn(&f, 0.0, 0.0, 180.0));
        cu.push(turn(&c, 0.0, 0.0, 180.0));
    }
    // back wall of the casemates, facing +Y
    let yb = 12.5 - 1.0 - 10.5;
    inn.push(turn(
        &union(&[rack(cfg, 12.0, -yb - 0.1, PH + 0.5, 9.0, 3, 21.0), shield(cfg, 12.0, -yb, PH + 23.0, 2, 2.4)]),
        0.0,
        0.0,
        180.0,
    ));
    inn.push(turn(
        &union(&[
            brazier(cfg, -12.0, -yb - 5.0, PH + 0.5, &mut rng, 7.0, 2.7, 6.5),
            shield(cfg, -12.0, -yb, PH + 20.5, 0, 3.4),
            bone(cfg, v(-16.6, -yb - 2.0, PH + 1.2), v(-16.4, -yb - 6.5, PH + 1.2), 0.7),
            horned_skull(cfg, -7.6, -yb - 3.0, PH + 0.4, 1.7, 20.0, true),
        ]),
        0.0,
        0.0,
        180.0,
    ));
    let m = diff(&union(&[vec![plate, body, face, back], fr].concat()), &cu);
    let walk = pave(cfg, &rect(-l, l, YW + 0.6, HY - 1.0), WALK - 0.25, &mut rng, 5.0, 0.25);
    let top = vec![horned_parapet(cfg, -l, l, YW, WALK, 4, 2.4, 3.2, 1.6, 2.6, 5.5, 4.4)];
    let dress = outer_dress(
        cfg,
        [-12.6, 12.6],
        [[-20.4, 12.0, 0.0], [-5.2, 14.5, 1.8], [5.2, 11.5, 0.0], [20.4, 13.5, 1.8]],
        &[[-24.0, 26.0], [-12.6, 26.0], [0.0, 26.0], [12.6, 26.0], [24.0, 26.0]],
    );
    let marks = [(3, 0.0_f64)]
        .into_iter()
        .map(|(k, u_)| {
            mark(cfg, k, 2.7, YW - 1.3, YW + 0.3, true, None).translate(u_, 0.0, if u_.abs() < 1.0 { 19.0 } else { 18.0 })
        })
        .collect::<Vec<_>>();
    let m = union(&[vec![m, walk], top, vec![dress], marks, inn].concat());
    let m = diff(
        &m,
        &[
            dogbone_socket(cfg, [25.4, YS, 0.0], WALK, DOG_D, DOG_BAR, DOG_R, DOG_L),
            dogbone_socket(cfg, [-25.4, YS, 180.0], WALK, DOG_D, DOG_BAR, DOG_R, DOG_L),
            ends(cfg, l, YW, HY - 0.9, WALK - 4.5, &mut rng, [-1.0, 1.0]),
        ],
    );
    Ok(Built {
        pieces: vec![("wall", &m ^ &bx(-l, l, -HY, HY, 0.0, 90.0)), ("clip", citadel_clip(cfg, 0.0, 3.0))],
        info: Vec::new(),
    })
}

/// Outer face of a wall run on the plane YW: claws at x, impaling spikes (x, z, skull) and a chain hung over bolts.
fn outer_dress(cfg: &Cfg, claws: [f64; 2], spikes: [[f64; 3]; 4], bolts: &[[f64; 2]]) -> Manifold {
    let mut out = claws.into_iter().map(|x| claw_buttress(24.0, HY + YW - 0.1, 4.0).translate(x, YW, 0.0)).collect::<Vec<_>>();
    for [x, z, sk] in spikes {
        let (p, q) = ([x, YW + 0.3, z], [x, YW - 2.4, z + 8.5]);
        out.push(spike(cfg, V3(p), V3(q), 1.0));
        if sk != 0.0 {
            out.push(horned_skull(cfg, x, YW - 1.5, z + 3.8, sk, 0.0, false));
        }
    }
    if !bolts.is_empty() {
        let big_p = bolts.iter().copied().map(|[x, z]| [x, YW - 0.9, z]).collect::<Vec<_>>();
        for [x, z] in bolts.iter().copied() {
            out.push(ring_bolt(cfg, x, YW + 0.1, z + 1.2, 1.5));
        }
        for (a, b) in big_p.windows(2).map(|w| (w[0], w[1])) {
            out.push(iron_chain(cfg, V3(a), V3(b), 3.4, Some(1.25)));
        }
    }
    union(&out)
}
