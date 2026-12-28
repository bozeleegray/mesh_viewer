//! Fishing Platform (2x2): a plank platform on six braced log piles over open water. The platform
//! (separate print) carries a small A-frame reed shelter with a woven back wall and a coil of rope, a
//! basket and a jar inside; a drying rack with a hanging net piled on the deck; three upright wicker fish
//! traps; a basket of fish; a fishing pole; and a pole handrail on the side and back. In the water (base
//! print) a stake-and-wattle weir funnels fish into a wicker trap lying half-submerged; a pole ladder
//! climbs from the water to the open front; a punt is moored alongside and a mud bank with reeds fills
//! the back corner. Pieces: base, platform.
use crate::geom::v;
use crate::kits::swamp::{
    WATER, a_frame, basket, coil, cross_brace, footing, handrail, jar, lily_pad, net, plank_platform, punt, reeds, round_pile,
    trap, water_plate,
};
use crate::kits::village::{G, arange, bx, cyl, rod, sphere, union};
use crate::kits::village_props::ladder;
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(299);
    let (pw, pd, pcx, pcy) = (34.0, 30.0, -5.0, 3.0);
    let z_p = 10.0;
    let pr = 1.9;
    let (xs_p, ys_p) = ([-19.0, -5.0, 9.0], [-9.0, 15.0]);
    let pile_xy = {
        let mut o = Vec::new();
        for y in ys_p {
            for x in xs_p {
                o.push([x, y]);
            }
        }
        o
    };
    let y_front = pcy - pd / 2.0;
    let plate = water_plate(
        cfg,
        2.0,
        2.0,
        &mut rng,
        &pile_xy.iter().copied().map(|[x, y]| [x, y, pr]).collect::<Vec<_>>(),
        Some([19.0, 19.5, 6.0, 5.0]),
        &[],
    );
    let piles = pile_xy.iter().copied().map(|[x, y]| round_pile(cfg, x, y, 0.6, z_p, pr, &mut rng, true)).collect::<Vec<_>>();
    let feet = pile_xy.iter().copied().map(|[x, y]| footing(cfg, x, y, WATER, pr, &mut rng, "mud")).collect::<Vec<_>>();
    let mut braces = Vec::new();
    for y in ys_p {
        for (xa, xb) in xs_p.windows(2).map(|w| (w[0], w[1])) {
            braces.push(cross_brace(cfg, [xa, y], [xb, y], 4.4, z_p - 3.0, pr, true));
        }
    }
    for x in [xs_p[0], xs_p[xs_p.len() - 1]] {
        braces.push(cross_brace(cfg, [x, ys_p[0]], [x, ys_p[1]], 4.4, z_p - 3.0, pr, false));
    }
    let lad_x = -17.0;
    let lad = ladder(cfg, [lad_x, y_front - 5.0, WATER - 0.5], [lad_x, y_front - 1.5, z_p + 4.6], 7.0, 5, 0.65, 0.5, 2.5);
    let mouth = [-2.0, -19.2];
    let trap_ = trap(cfg, mouth[0], mouth[1], WATER, 9.0, 2.4, 1.0, Some(0.0));
    let mut weir = Vec::new();
    let rk = cfg.r_haft(0.55);
    let rw = cfg.r_haft(0.45);
    for ([ax, ay], [bx_, by]) in
        [([-18.0, -23.0], [mouth[0] - 0.6, mouth[1] - 2.2]), ([-11.0, -14.0], [mouth[0] - 0.6, mouth[1] + 2.2])]
    {
        let (dx, dy) = (bx_ - ax, by - ay);
        let n = ((dx.hypot(dy) / 2.5).ceil() as i64).max(2);
        for k in 0..=n {
            let t = k as f64 / n as f64;
            weir.push(cyl(ax + dx * t, ay + dy * t, WATER - 0.5, rk, rng.uniform(5.0, 6.2), cfg.seg(12)));
        }
        for zw in [1.2, 2.6, 4.0] {
            weir.push(rod(v(ax, ay, WATER + zw), v(bx_, by, WATER + zw), rw, cfg.seg(12)));
        }
    }
    // the punt is resin-only: at the FDM 1.2 mm hull wall its raked ends sample thin
    let boat = punt(cfg, 18.5, 2.0, WATER - 0.9, 18.0, 7.0, 90.0);
    let deco = vec![
        reeds(cfg, 19.5, 19.5, 8, &mut rng, WATER + 1.5, 1.8, [7.0, 12.0]),
        reeds(cfg, -19.5, 19.5, 5, &mut rng, WATER, 1.5, [6.0, 9.0]),
        reeds(cfg, 19.5, -19.5, 5, &mut rng, WATER, 1.5, [6.0, 9.0]),
        lily_pad(cfg, 12.0, -21.0, 2.0, &mut rng),
        lily_pad(cfg, -22.5, -5.0, 1.8, &mut rng),
        lily_pad(cfg, -8.0, 21.0, 2.2, &mut rng),
        lily_pad(cfg, 4.0, -10.0, 1.8, &mut rng),
    ];
    let (hx, hy) = (G - 0.05, G - 0.05);
    let base = &union(
        &[vec![plate], piles, feet, braces, vec![lad, trap_], if cfg.fdm { vec![] } else { vec![boat] }, weir, deco].concat(),
    ) ^ &bx(-hx, hx, -hy, hy, 0.0, 100.0);
    let (plat, z_top) = plank_platform(
        cfg,
        pw,
        pd,
        z_p,
        &mut rng,
        &ys_p.into_iter().map(|y| y - pcy).collect::<Vec<_>>(),
        &pile_xy,
        3.0,
        pcx,
        pcy,
        2.4,
        true,
    );
    let zt = z_top - 0.1;
    let (sx, sy) = (-12.5, 9.0);
    let shelter = a_frame(cfg, 15.0, 9.0, 60.0).translate(sx, sy, zt);
    let inside = vec![
        coil(cfg, sx + 0.5, sy - 2.5, zt, 2.6, 3),
        basket(cfg, sx - 2.0, sy + 4.0, zt, 2.0, 2.5, 3.6, 0, None),
        jar(cfg, sx + 2.0, sy + 4.5, zt, 1.5, 4.2),
    ];
    // drying rack with a net hanging from the pole and piled on the deck
    let (rx0, rx1, ry) = (-2.0, 8.0, -7.5);
    let pr_r = cfg.r_haft(0.8);
    let mut rack = [rx0, rx1].into_iter().map(|x| cyl(x, ry, zt, pr_r, 17.0, cfg.seg(16))).collect::<Vec<_>>();
    rack.push(rod(v(rx0 - 0.8, ry, zt + 16.0), v(rx1 + 0.8, ry, zt + 16.0), cfg.r_haft(0.7), cfg.seg(16)));
    let net_ = net(cfg, rx0 + 1.2, rx1 - 1.2, ry, zt, zt + 15.6);
    let heap = arange(rx0 + 2.0, rx1 - 1.0, 2.6)
        .into_iter()
        .map(|x| sphere(1.0, cfg.seg(24)).scale(rng.uniform(2.0, 3.0), 1.8, 1.0).translate(x, ry - 0.4, zt))
        .collect::<Vec<_>>();
    let floats = arange(rx0 + 2.4, rx1 - 1.5, 2.4)
        .into_iter()
        .map(|x| sphere(0.9, cfg.seg(16)).scale(1.0, 1.0, 0.8).translate(x, ry, zt + 14.6))
        .collect::<Vec<_>>();
    let traps = vec![
        trap(cfg, 7.5, 14.3, zt, 8.5, 2.2, 0.9, None),
        trap(cfg, 3.2, 14.6, zt, 7.5, 2.0, 0.85, None),
        trap(cfg, 8.4, 9.6, zt, 7.0, 1.9, 0.8, None),
    ];
    let props = vec![
        basket(cfg, -6.5, -8.0, zt, 2.2, 2.8, 3.4, 3, Some(&mut rng)),
        jar(cfg, -9.5, -9.0, zt, 1.6, 4.4),
        rod(v(-2.0, 1.6, zt), v(-5.8, 0.6, zt + 14.0), cfg.r_haft(0.5), cfg.seg(12)),
    ];
    let rail = handrail(
        cfg,
        &[[pcx + pw / 2.0 - 0.8, y_front + 0.8], [pcx + pw / 2.0 - 0.8, pcy + pd / 2.0 - 0.8], [-1.0, pcy + pd / 2.0 - 0.8]],
        z_top,
        8.0,
        0.7,
        0.55,
        7.0,
        true,
    );
    let platform = union(&[vec![plat, shelter, rail], inside, rack, vec![net_], heap, floats, traps, props].concat());
    Ok(Built { pieces: vec![("base", base), ("platform", platform)], info: Vec::new() })
}
