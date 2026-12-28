//! Jungle Watch Platform (#137), 1x1. Pieces: tower (plate, four poles with X braces and vine lashings, plank deck,
//! railing, ladder, signal drum), roof (square palm thatch resting on the pole tops).
use crate::geom::v;
use crate::kits::jungle::{Surface, broadleaf, fern, jungle_plate, leaf, litter, palm_thatch, vine};
use crate::kits::underdark::{PH, ball, filled, lathe, polar, up};
use crate::kits::village::{CLEAR, arange, bx, cyl, cyl_x, cyl_y, rod, union};
use crate::kits::village_props::{cross_brace, plank_platform, stilts_lashing};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 137;
    let mut rng = Rng::new(seed as u64);
    let h = 12.65;
    // deck underside
    let zd = 24.0;
    let plate = jungle_plate(cfg, 1.0, 1.0, seed, &[], Vec::new(), 0.8, 0.2, &[], 0.3);
    // pole tops stand at the rim of the roof's 45-degree hollow
    let pp = 9.0 + (-1.0 + 1.4 + CLEAR + 0.1) / 2.0_f64.sqrt();
    let rpo = cfg.r_haft(1.1);
    let p = [-1.0, 1.0].into_iter().flat_map(|sx| [-1.0, 1.0].into_iter().map(move |sy| [sx * pp, sy * pp])).collect::<Vec<_>>();
    let (mut deck, zt) = plank_platform(cfg, 22.6, 22.6, zd, &mut rng, &[-pp, 0.0, pp], &[], cfg.pick(3.0, 3.75), 0.0, 0.0);
    // fill the deck-layer seam line on the sides: too fine for FDM
    if cfg.fdm {
        let jh = zt - zd - 1.8;
        deck = union(&[deck.clone(), bx(-11.3, 11.3, -11.3, 11.3, zd + jh - 0.35, zd + jh + 0.35)]);
    }
    let zw = zt + 28.0;
    let poles = p.iter().copied().map(|[x, y]| cyl(x, y, PH - 0.6, rpo, zw - PH + 0.6, 16)).collect::<Vec<_>>();
    let br = [(0, 2), (1, 3), (0, 1), (2, 3)]
        .into_iter()
        .map(|(a, b)| cross_brace(cfg, p[a as usize], p[b as usize], PH + 3.0, zd - 1.4, rpo, true))
        .collect::<Vec<_>>();
    let lash = {
        let mut list = Vec::new();
        for [x, y] in p.iter().copied() {
            for z in [zd - 2.6, zt + 6.0] {
                list.push(stilts_lashing(cfg, x, y, z, rpo, 2));
            }
        }
        list
    };
    // vine lashings: a leaf tucked into each lashing at the deck
    let mut lv = Vec::new();
    for [x, y] in p.iter().copied() {
        let n = v(x, y, 0.0) / x.hypot(y);
        lv.push(leaf(cfg, v(x + n[0] * (rpo + 0.5), y + n[1] * (rpo + 0.5), zd - 2.0), n, v(-n[1], n[0], -0.5), 3.0, 1.8));
    }
    // railing on the sides and back, split at the front for the ladder
    let rl = cfg.r_haft(0.7);
    let xl = 0.0;
    let mut rail = [
        [-1.0, 1.0].into_iter().map(|s| cyl_y(s * pp, zt + 6.6, rl, -pp, pp, 12)).collect::<Vec<_>>(),
        vec![cyl_x(pp, zt + 6.6, rl, -pp, pp, 12)],
    ]
    .concat();
    rail.extend([cyl_x(-pp, zt + 6.6, rl, -pp, xl - 3.4, 12), cyl_x(-pp, zt + 6.6, rl, xl + 3.4, pp, 12)]);
    rail.extend([xl - 3.4, xl + 3.4].into_iter().map(|x| cyl(x, -pp, zt - 0.2, rl, 6.8, 12)));
    rail.extend([xl - 3.4, xl + 3.4].into_iter().map(|x| ball(cfg, x, -pp, zt + 6.6, rl * 1.3, [1.0, 1.0, 1.0], 12)));
    rail.extend([1.0].into_iter().map(|s| cyl_x(s * pp, zt + 3.4, rl, -pp, pp, 12)));
    rail.extend([-1.0, 1.0].into_iter().map(|s| cyl_y(s * pp, zt + 3.4, rl, -pp, pp, 12)));
    // ladder in front of the deck, rails standing on the plate and rising past the deck edge as handholds
    let yl = -11.9;
    let rr = cfg.r_haft(0.7);
    let mut lad = [
        [-1.0, 1.0].into_iter().map(|s| cyl(xl + s * 2.6, yl, PH - 0.3, rr, zt + 4.0 - PH, 12)).collect::<Vec<_>>(),
        [-1.0, 1.0].into_iter().map(|s| ball(cfg, xl + s * 2.6, yl, zt + 3.9, rr * 1.2, [1.0, 1.0, 1.0], 12)).collect::<Vec<_>>(),
    ]
    .concat();
    lad.extend(arange(PH + 3.2, zd - 0.5, 3.4).into_iter().map(|z| cyl_x(yl, z, cfg.r_haft(0.55), xl - 3.2, xl + 3.2, 12)));
    // tied to the deck edge
    lad.extend([-1.0, 1.0].into_iter().map(|s| stilts_lashing(cfg, xl + s * 2.6, yl, zd - 2.2, rr, 1)));
    lad.extend([bx(xl - 3.0, xl + 3.0, yl, -10.9, zd - 2.0, zd + 0.4)]);
    let drum = signal_drum(cfg, 4.0, 3.6, zt - 0.2, 3.0, 7.6);
    // water gourd
    // spear
    // spear rest
    let gear = vec![
        lathe(cfg, &[[0.0, -0.2], [1.6, -0.2], [1.9, 1.6], [1.2, 3.0], [0.5, 3.4], [0.6, 4.0], [0.0, 4.0]], -6.4, 6.2, zt, 18),
        rod(v(-7.6, -5.6, zt + 0.6), v(-7.0, 7.4, zt + 0.9), cfg.r_haft(0.6), 12),
        bx(-7.6 - 0.9, -7.6 + 0.9, -7.4, -5.2, zt - 0.1, zt + cfg.pick(0.5, 1.0)),
    ];
    let tower = union(&[vec![plate, deck], poles, br, lash, lv, rail, lad, vec![drum], gear].concat());
    let st = Surface::new(&tower);
    let mut ov = vec![
        vine(
            cfg,
            &st,
            &arange(PH + 1.5, zd - 3.5, 2.6).into_iter().map(|z| [-pp + 0.6 * z.sin(), z]).collect::<Vec<_>>(),
            &mut rng,
            Some(0.0),
            2,
            3.0,
            1.4,
        ),
        litter(
            cfg,
            &st,
            &[[-12.0, 12.0, -12.0, -9.0], [-12.0, 12.0, 9.0, 12.0], [-12.0, -9.0, -9.0, 9.0], [9.0, 12.0, -9.0, 9.0]],
            10,
            &mut rng,
            [2.6, 3.8],
        ),
    ];
    ov.extend([fern(cfg, -4.6, 6.0, PH + 0.1, 3.4, &mut rng, 8), broadleaf(cfg, 5.2, -5.4, PH + 0.1, 3.4, &mut rng, 6, 52.0)]);
    if !cfg.fdm {
        ov.extend([
            broadleaf(cfg, -6.4, -6.2, PH + 0.1, 2.8, &mut rng, 5, 52.0),
            fern(cfg, 6.0, 6.6, PH + 0.1, 3.0, &mut rng, 8),
        ]);
    }
    let tower = &union(&[vec![tower.clone()], ov].concat()) ^ &bx(-h, h, -h, h, 0.0, zw + 0.01);
    let (roof, _, zr) = palm_thatch(cfg, 0.0, 0.0, 9.0, 9.0, -1.0, zw, 14.0, &mut rng, 4.6, 0.0, 2.8, cfg.pick(2.2, 3.0));
    let roof = union(&[roof.clone(), ball(cfg, 0.0, 0.0, zr - 0.6, 1.8, [1.0, 1.0, 1.3], 14)]);
    filled(vec![("tower", tower), ("roof", &roof ^ &bx(-h, h, -h, h, zw, 200.0))])
}

/// Standing log drum: waisted body, a hide head pegged round its rim with zigzag lacing, two beaters on the deck.
fn signal_drum(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let mut m = vec![lathe(
        cfg,
        &[[0.0, -0.2], [r * 0.9, -0.2], [r * 0.78, h * 0.3], [r * 0.82, h * 0.7], [r, h - 0.6], [r, h], [0.0, h]],
        x,
        y,
        z,
        32,
    )];
    let t = cfg.pick(0.3, 0.6);
    // hide lapped over the rim
    m.push(lathe(cfg, &[[0.0, h - t], [r + 0.35, h - t], [r + 0.35, h + t], [0.0, h + t]], x, y, z, 32));
    let rp = cfg.pick(0.5, 0.6);
    let n = 10;
    for k in 0..n {
        let (a0, a1) = ((360 * k) as f64 / n as f64, 360.0 * (k as f64 + 0.5) / n as f64);
        let p = up(polar(x, y, r + 0.05, a0), z + h - 0.4);
        let q = up(polar(x, y, r * 0.84, a1), z + h * 0.42);
        m.extend([rod(p, q, rp, 8), ball(cfg, q[0], q[1], q[2], rp * 1.5, [1.0, 1.0, 1.0], 10)]);
        let p2 = up(polar(x, y, r + 0.05, (360 * (k + 1)) as f64 / n as f64), z + h - 0.4);
        m.push(rod(q, p2, rp, 8));
    }
    let rs = cfg.r_haft(0.55);
    for ([ax, ay], [bx_, by]) in
        [([x + r + 0.8, y - 2.4], [x + r + 1.2, y + 3.6]), ([x - 1.6, y - r - 1.2], [x + 3.6, y - r - 0.6])]
    {
        m.extend([
            rod(v(ax, ay, z + rs), v(bx_, by, z + rs), rs, 10),
            ball(cfg, bx_, by, z + rs + 0.15, rs * 2.0, [1.0, 1.0, 1.0], 12),
        ]);
    }
    union(&m)
}
