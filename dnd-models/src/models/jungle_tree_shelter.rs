//! Canopy Shelter (#129), 1x1. Pieces: tree (plate, buttressed trunk, knee braces, rung ladder, lianas, orchids),
//! deck (plank platform, corner posts, rails, bedding), roof (square leaf thatch).
use crate::geom::{linspace, v};
use crate::kits::jungle::{bloom, broadleaf, jungle_plate, leaf, litter, palm_thatch, root, vine, Surface};
use crate::kits::underdark::{ball, filled, lathe, polar, Area, PH};
use crate::kits::village::{arange, bx, chain, cyl, cyl_x, cyl_y, diff, rod, union, CLEAR};
use crate::kits::village_organic::{bark_trunk, buttress_roots};
use crate::kits::village_props::{pin, plank_platform, stilts_lashing};
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 129;
    let mut rng = Rng::new(seed as u64);
    let (tx, ty) = (0.0, 4.0);
    // deck underside
    let zd = 26.0;
    let rz = |z: f64| 4.3 - 1.0 * (z - PH) / (zd - PH);
    let plate = jungle_plate(cfg, 1.0, 1.0, seed, &[Area::Disc([tx, ty, 6.5])], Vec::new(), 0.8, 0.2, &[], 0.3);
    let trunk = bark_trunk(cfg, tx, ty, PH - 0.5, zd, &rz, &mut rng, 11, Some([PH + 6.0, zd - 1.0]));
    let roots = buttress_roots(cfg, tx, ty, 3.6, &[25.0, 95.0, 160.0, 210.0, 330.0], &mut rng, 8.0, 4.2, 2.0);
    let bp = vec![[-8.6, -10.0], [8.6, -10.0], [-8.6, 10.0], [8.6, 10.0]];
    let mut braces = Vec::new();
    let rb = cfg.r_haft(0.95);
    for [x, y] in bp.iter().copied() {
        let d = (x - tx).hypot(y - ty);
        let (ux, uy) = ((x - tx) / d, (y - ty) / d);
        let r0 = rz(zd - d);
        let a = v(tx + ux * (r0 - 0.6), ty + uy * (r0 - 0.6), zd - (d - r0 + 0.6));
        braces.push(&rod(a, v(x, y, zd + 1.0), rb, cfg.seg(24)) ^ &bx(-20.0, 20.0, -20.0, 20.0, 0.0, zd));
        // pad under the deck: no knife edge at the cut end
        braces.extend([pin(cfg, x, y, zd), cyl(x, y, zd - 1.8, 1.5, 1.8, 16)]);
    }
    // rung ladder up the trunk's front, through the deck hatch
    let yl = ty - 3.6;
    let rr = cfg.r_haft(0.7);
    // ladder and hatch between two plank seams
    let xl = 0.7;
    let mut lad =
        [-1.0, 1.0].into_iter().map(|s| cyl(xl + s * 2.4, yl + 0.3, PH - 0.3, rr, zd - PH - 0.2, 12)).collect::<Vec<_>>();
    lad.extend(arange(PH + 3.5, zd - 1.0, 3.6).into_iter().map(|z| cyl_x(yl - 0.1, z, cfg.r_haft(0.55), xl - 3.0, xl + 3.0, 12)));
    // lianas hanging from the deck to the ground, orchids on the trunk
    let mut lia = Vec::new();
    for ([x0, y0], [x1, y1]) in [([-11.0, -6.0], [-11.6, -9.0]), ([11.4, 2.0], [11.8, -2.0]), ([-6.0, 11.6], [-2.0, 11.8])] {
        let pts = linspace(0.0, 1.0, 9)
            .map(|t| v(x0 + (x1 - x0) * t + 0.8 * (7.0 * t).sin(), y0 + (y1 - y0) * t, PH - 0.2 + (zd - 0.5 - PH) * t))
            .collect::<Vec<_>>();
        lia.push(chain(&pts, &[cfg.r_haft(0.75)], cfg.seg(10)));
    }
    let tree = union(&[vec![plate, trunk, roots], braces, lad, lia, vec![pin(cfg, tx, ty, zd)]].concat());
    let st = Surface::new(&tree);
    let mut orch = Vec::new();
    for [a, z] in [[60.0, PH + 9.0], [200.0, PH + 13.0], [300.0, PH + 18.5], [140.0, PH + 20.0]] {
        let [px, py] = polar(tx, ty, rz(z) + 0.2, a);
        let n = v(px - tx, py - ty, 0.0) / 1e-06_f64.max((px - tx).hypot(py - ty));
        let c = v(px, py, z);
        orch.extend([
            bloom(cfg, c + n * 0.4 + v(0.0, 0.0, 0.0), n + v(0.0, 0.0, 0.4), 1.5),
            bloom(cfg, c + n * 0.3 + v(0.0, 0.0, 2.0), n + v(0.0, 0.0, 0.6), 1.3),
        ]);
        orch.push(leaf(cfg, c - v(0.0, 0.0, 1.6), n, v(n[1], -n[0], -0.4), 3.2, 1.6));
    }
    // FDM: too small
    let tree = union(
        &[
            vec![tree.clone()],
            orch,
            vec![
                vine(
                    cfg,
                    &st,
                    &[[-1.5, PH + 2.0], [1.5, PH + 8.0], [-1.0, PH + 14.0], [1.5, zd - 2.0]],
                    &mut rng,
                    Some(180.0),
                    2,
                    3.0,
                    1.6,
                ),
                vine(cfg, &st, &[[1.0, PH + 2.0], [-1.4, PH + 9.0], [1.2, PH + 16.0]], &mut rng, Some(90.0), 2, 3.0, 1.6),
                root(cfg, &st, &[[-1.0, PH + 1.0], [0.6, PH + 8.0], [-0.8, PH + 16.0]], Some(-90.0), 1.2, 0.8, 1.8, 0.25),
                litter(cfg, &st, &[[-12.0, 12.0, -12.0, -7.0]], 8, &mut rng, [2.6, 3.8]),
            ],
            if cfg.fdm {
                Vec::new()
            } else {
                vec![
                    broadleaf(cfg, -9.4, -9.0, PH + 0.2, 2.8, &mut rng, 5, 52.0),
                    broadleaf(cfg, 9.4, -9.4, PH + 0.2, 2.6, &mut rng, 5, 52.0),
                ]
            },
        ]
        .concat(),
    );
    let tree = &tree ^ &bx(-12.65, 12.65, -12.65, 12.65, 0.0, zd + 5.0);
    // deck: plank platform with sockets, a hatch, corner posts, rails at the back and sides, bedding
    let (mut deck, zt) = plank_platform(
        cfg,
        22.6,
        24.6,
        zd,
        &mut rng,
        &[-10.0, 0.0, 10.0],
        &[vec![[tx, ty]], bp].concat(),
        cfg.pick(3.0, 3.75),
        0.0,
        0.0,
    );
    // fill the deck-layer seam line on the sides: too fine for FDM
    if cfg.fdm {
        let jh = zt - zd - 1.8;
        deck = union(&[deck.clone(), bx(-11.3, 11.3, -12.3, 12.3, zd + jh - 0.35, zd + jh + 0.35)]);
    }
    let deck = diff(&deck, &[bx(xl - 3.0, xl + 3.0, yl - 2.6, yl + 1.2, zd - 1.0, zt + 1.0)]);
    let zw = zt + 30.0;
    // post tops sit at the edge of the roof's 45-degree hollow
    let pp = 9.0 + (-1.0 + 1.4 + CLEAR + 0.1) / 2.0_f64.sqrt();
    let rpo = cfg.r_haft(0.95);
    let mut po = [-1.0, 1.0]
        .into_iter()
        .flat_map(|sx| [-1.0, 1.0].into_iter().map(move |sy| cyl(sx * pp, sy * pp, zt - 0.2, rpo, zw - zt + 0.2, 14)))
        .collect::<Vec<_>>();
    po.extend(
        [-1.0, 1.0]
            .into_iter()
            .flat_map(|sx| [-1.0, 1.0].into_iter().map(move |sy| stilts_lashing(cfg, sx * pp, sy * pp, zt + 6.4, rpo, 1))),
    );
    let rl = cfg.r_haft(0.7);
    po.extend([
        cyl_x(pp, zt + 7.0, rl, -pp, pp, 12),
        cyl_y(-pp, zt + 7.0, rl, -pp, pp, 12),
        cyl_y(pp, zt + 7.0, rl, -pp, pp, 12),
    ]);
    let bed = vec![
        bx(-7.0, 6.0, 2.0, 10.0, zt - 0.2, zt + 0.7),
        cyl_x(8.8, zt + 1.9, 1.3, -6.0, 5.0, 16),
        lathe(cfg, &[[0.0, -0.2], [1.6, -0.2], [2.0, 1.6], [1.3, 3.0], [0.6, 3.4], [0.7, 4.0], [0.0, 4.0]], 8.6, -7.6, zt, 18),
    ];
    let deck = union(&[vec![deck.clone()], po, bed].concat());
    // roof: square leaf thatch resting on the four post tops, which stand at the rim of its 45-degree hollow and center it
    let (roof, _, zr) = palm_thatch(cfg, 0.0, 0.0, 9.0, 9.0, -1.0, zw, 15.0, &mut rng, 4.6, 0.0, 2.8, cfg.pick(2.2, 3.0));
    let roof = union(&[roof.clone(), ball(cfg, 0.0, 0.0, zr - 0.6, 1.8, [1.0, 1.0, 1.3], 14)]);
    filled(vec![
        ("tree", tree),
        ("deck", &deck ^ &bx(-12.65, 12.65, -12.65, 12.65, zd, 200.0)),
        ("roof", &roof ^ &bx(-12.65, 12.65, -12.65, 12.65, zw, 200.0)),
    ])
}
