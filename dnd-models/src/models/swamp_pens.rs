//! Eel and Frog Pens (2x2): two round woven-reed pens standing in a water base, an eel pen with
//! four eels swimming at the surface (one rearing its head) and a frog pen under a flat net lid
//! weighted with stones, with frogs on lily pads inside and on its rim; a wicker eel trap lies half
//! sunk between them. A feeding platform on four braced log piles (separate print) carries a drying
//! rack with a hanging net, a scoop net, sacks of feed, a bucket and baskets of bait fish, a jar and
//! a side handrail; a pole ladder climbs from the water. A mud bank with reeds fills the back-right
//! corner. Pieces: base, platform.
use crate::geom::{linspace, v};
use crate::kits::swamp::{WATER, basket, coil, footing, frog, handrail, jar, lily_pad, reeds, round_pile, sack, water_plate};
use crate::kits::village::{G, arange, at, bx, cone, cyl, diff, rod, sphere, union};
use crate::kits::village_organic::woven_wall;
use crate::kits::village_props::{cross_brace, ladder, plank_platform, stilts_lashing, walks_rope};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 310;
    let mut rng = Rng::new(seed);
    let (pw, pd, pcx, pcy) = (20.0, 17.0, -12.0, 14.0);
    let z_p = 9.0;
    let pr = 1.7;
    let (xs_p, ys_p) = ([-19.0, -5.0], [8.0, 20.0]);
    let pile_xy = ys_p.into_iter().flat_map(|y| xs_p.into_iter().map(move |x| [x, y])).collect::<Vec<_>>();
    let y_front = pcy - pd / 2.0;
    // base: water, piles, pens, eels, frogs, trap, ladder, bank
    let plate = water_plate(
        cfg,
        2.0,
        2.0,
        &mut rng,
        &pile_xy.iter().copied().map(|[x, y]| [x, y, pr]).collect::<Vec<_>>(),
        Some([18.0, 18.5, 7.0, 6.0]),
        &[],
    );
    let piles = pile_xy.iter().copied().map(|[x, y]| round_pile(cfg, x, y, 0.6, z_p, pr, &mut rng, true)).collect::<Vec<_>>();
    let feet = pile_xy.iter().copied().map(|[x, y]| footing(cfg, x, y, WATER, pr, &mut rng, "mud")).collect::<Vec<_>>();
    let braces = vec![
        cross_brace(cfg, [xs_p[0], ys_p[1]], [xs_p[1], ys_p[1]], 4.4, z_p - 3.0, pr, true),
        cross_brace(cfg, [xs_p[0], ys_p[0]], [xs_p[0], ys_p[1]], 4.4, z_p - 3.0, pr, false),
    ];
    let lad = ladder(cfg, [-16.5, y_front - 4.5, WATER - 0.5], [-16.5, y_front - 1.3, z_p + 4.6], 6.0, 4, 0.65, 0.5, 2.5);
    let (z0, z1) = (WATER - 0.3, WATER + 6.0);
    let (eel_c, eel_r) = ([-9.5, -11.0], 9.0);
    let (frog_c, frog_r) = ([12.0, -10.5], 7.5);
    let pens =
        vec![round_pen(cfg, eel_c[0], eel_c[1], eel_r, z0, z1, 28), round_pen(cfg, frog_c[0], frog_c[1], frog_r, z0, z1, 24)];
    let rim_top = z1 - 0.1 + cfg.fdm_min(0.9, 1.1);
    let eels = vec![
        swim_eel(cfg, eel_c[0] - 4.0, eel_c[1] + 3.5, 10.0, 8.5, 0.3, 0.0),
        swim_eel(cfg, eel_c[0] + 4.5, eel_c[1] - 1.0, 120.0, 9.0, 1.7, 2.2),
        swim_eel(cfg, eel_c[0] + 0.5, eel_c[1] - 5.0, 195.0, 7.5, 3.1, 0.0),
        swim_eel(cfg, eel_c[0] - 4.5, eel_c[1] - 2.0, 280.0, 6.5, 4.4, 0.0),
    ];
    let pads = vec![
        lily_pad(cfg, frog_c[0] - 2.5, frog_c[1] + 1.5, 2.2, &mut rng),
        lily_pad(cfg, frog_c[0] + 2.8, frog_c[1] - 1.5, 2.0, &mut rng),
    ];
    let zpad = WATER + cfg.fdm_min(0.6, 1.1);
    // swimming, half sunk
    let frogs = vec![
        frog(cfg, frog_c[0] - 2.5, frog_c[1] + 1.4, zpad - 0.05, -20.0, 1.0),
        frog(cfg, frog_c[0] + 2.8, frog_c[1] - 1.5, zpad - 0.05, 150.0, 0.9),
        frog(cfg, frog_c[0] + 0.8, frog_c[1] + 4.2, WATER - 0.4, 60.0, 0.85),
    ];
    let lid_z = rim_top - 0.05;
    let lid = net_disc(cfg, frog_c[0], frog_c[1], lid_z, frog_r - 0.2);
    let lid_t = cfg.fdm_min(0.8, 1.1) + 0.3;
    let stones = [30.0, 150.0, 270.0]
        .into_iter()
        .map(|a| {
            sphere(1.0, cfg.seg(20)).scale(1.5, 1.1, 0.9).rotate(0.0, 0.0, a).translate(
                frog_c[0] + (frog_r - 1.2) * a.to_radians().cos(),
                frog_c[1] + (frog_r - 1.2) * a.to_radians().sin(),
                lid_z + lid_t,
            )
        })
        .collect::<Vec<_>>();
    let rim_frog = frog(cfg, frog_c[0] - frog_r + 0.4, frog_c[1] - 3.0, rim_top - 0.05, -75.0, 0.9);
    let trap_ = trap(cfg, 2.0, 1.5, WATER, 9.0, 2.3, 1.0, -35.0);
    let stake = cyl(1.0, 4.2, 0.6, cfg.r_haft(0.8), 9.0, cfg.seg(16));
    let deco = vec![
        reeds(cfg, 19.5, 19.5, 8, &mut rng, WATER + 1.5, 1.8, [7.0, 12.0]),
        reeds(cfg, 22.0, 3.0, 5, &mut rng, 2.4, 1.4, [6.0, 9.0]),
        reeds(cfg, -22.5, -22.0, 5, &mut rng, 2.4, 1.3, [6.0, 9.0]),
        reeds(cfg, 2.5, -22.5, 4, &mut rng, 2.4, 1.2, [5.0, 8.0]),
        lily_pad(cfg, 21.0, -21.5, 2.0, &mut rng),
        lily_pad(cfg, 4.5, 11.0, 2.2, &mut rng),
        lily_pad(cfg, -23.0, 2.0, 1.8, &mut rng),
        lily_pad(cfg, 9.0, 22.0, 1.8, &mut rng),
    ];
    let hx = G - 0.05;
    let base = &union(
        &[
            vec![plate],
            piles,
            feet,
            braces,
            vec![lad],
            pens,
            eels,
            pads,
            frogs,
            vec![lid],
            stones,
            vec![rim_frog, trap_, stake],
            deco,
        ]
        .concat(),
    ) ^ &bx(-hx, hx, -hx, hx, 0.0, 100.0);
    // feeding platform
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
    );
    let zt = z_top - 0.1;
    // drying rack along the back edge with a net hanging from its pole
    let (rx0, rx1, ry) = (-20.5, -10.0, pcy + pd / 2.0 - 1.2);
    let prr = cfg.r_haft(0.8);
    let mut rack = [rx0, rx1].into_iter().map(|x| cyl(x, ry, zt, prr, 15.0, cfg.seg(16))).collect::<Vec<_>>();
    rack.extend([rx0, rx1].into_iter().map(|x| stilts_lashing(cfg, x, ry, zt + 13.4, prr, 1)));
    rack.push(rod(v(rx0 - 0.8, ry, zt + 14.2), v(rx1 + 0.8, ry, zt + 14.2), cfg.pick(0.7, 0.8), cfg.seg(16)));
    let net_ = net(cfg, rx0 + 1.2, rx1 - 1.2, ry, zt, zt + 13.8);
    let floats = arange(rx0 + 2.6, rx1 - 1.5, 2.4)
        .into_iter()
        .map(|x| sphere(0.9, cfg.seg(16)).scale(1.0, 1.0, 0.8).translate(x, ry, zt + 12.8))
        .collect::<Vec<_>>();
    // scoop net lying on the deck: handle, hoop and a net disc inside the hoop
    let hr = cfg.fdm_min(0.8, 1.1);
    let hoop_c = [-8.5, 15.5];
    let hoop = &cyl(hoop_c[0], hoop_c[1], zt, 2.9, hr, cfg.seg(40))
        - &cyl(hoop_c[0], hoop_c[1], zt - 1.0, 2.9 - cfg.pick(0.8, 1.1), hr + 2.0, cfg.seg(40));
    let scoop = vec![
        hoop,
        net_disc(cfg, hoop_c[0], hoop_c[1], zt, 2.3),
        rod(v(hoop_c[0] - 2.6, hoop_c[1] - 0.6, zt + 0.65), v(-19.0, 12.0, zt + 0.65), cfg.pick(0.55, 0.65), cfg.seg(12)),
    ];
    let mut props =
        vec![bucket(cfg, -4.5, 8.0, zt, 1.9, 3.2), jar(cfg, -4.3, 12.0, zt, 1.4, 3.8), coil(cfg, -14.0, 18.2, zt, 2.8, 3)];
    // FDM: plain sacks in place of the kit sacks and baskets (their necks and rims sample under 1 mm)
    if cfg.fdm {
        props.extend([
            feed_sack(cfg, -4.6, 19.5, zt, 2.0),
            feed_sack(cfg, -7.4, 20.0, zt, 1.7),
            feed_sack(cfg, -18.0, 8.0, zt, 1.9),
        ]);
    } else {
        props.extend([
            sack(cfg, -4.6, 19.5, zt, 2.0),
            sack(cfg, -7.4, 20.0, zt, 1.7),
            basket(cfg, -8.5, 8.5, zt, 2.0, 2.6, 3.2, 3, Some(&mut rng)),
            basket(cfg, -18.0, 8.0, zt, 1.8, 2.3, 3.0, 2, Some(&mut rng)),
        ]);
    }
    let rail = handrail(
        cfg,
        &[[pcx - pw / 2.0 + 0.8, y_front + 4.5], [pcx - pw / 2.0 + 0.8, pcy + pd / 2.0 - 3.0]],
        z_top,
        8.0,
        0.7,
        0.55,
        7.0,
        true,
    );
    let platform = union(&[vec![plat, rail, net_], rack, floats, scoop, props].concat());
    Ok(Built { pieces: vec![("base", base), ("platform", platform)], info: Vec::new() })
}

/// Wicker fish trap: a long cone with wicker hoops and lengthwise ribs, tied off at the narrow end.
/// heading=None: standing on its mouth with its base at z (solid). heading (degrees): lying with its
/// axis along that plan direction at height z, mouth at (x, y), with the entrance funnel open.
fn trap(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64, r_mouth: f64, r_tail: f64, heading: f64) -> Manifold {
    let s = cfg.seg(24);
    let body = cone(0.0, 0.0, 0.0, r_mouth, r_tail, l, s);
    let tie = cyl(0.0, 0.0, l - 0.1, r_tail * 0.55, 1.3, cfg.seg(12));
    let bh = cfg.fdm_min(0.6, 1.6);
    let mut rings = Vec::new();
    for zz in linspace(0.5, l - 1.6, 4) {
        let rr = r_mouth + (r_tail - r_mouth) * zz / l;
        rings.push(cone(0.0, 0.0, zz, rr + 0.3, rr + 0.3 + (r_tail - r_mouth) * bh / l, bh, s));
    }
    let mut ribs = Vec::new();
    // FDM: hoops only (ribs this fine leave thin lips)
    for k in 0..(if cfg.fdm { 0 } else { 8 }) {
        let a = 2.0 * PI * (k as f64 + 0.5) / 8.0;
        let (c, sn) = (a.cos(), a.sin());
        ribs.push(rod(
            v(r_mouth * c, r_mouth * sn, 0.0),
            v((r_tail + 0.05) * c, (r_tail + 0.05) * sn, l - 0.3),
            cfg.r_haft(0.3),
            cfg.seg(8),
        ));
    }
    let m = union(&[vec![body, tie], rings, ribs].concat());
    let wall = cfg.pick(0.8, 1.2);
    let m = diff(&m, &[cone(0.0, 0.0, -0.5, r_mouth - wall, 0.7, l * 0.45 + 0.5, s)]);
    m.rotate(0.0, 90.0, 0.0).rotate(0.0, 0.0, heading).translate(x, y, z)
}

/// Fishing net hanging flat in the XZ plane at y: a cord panel with square meshes.
fn net(cfg: &Cfg, x0: f64, x1: f64, y: f64, z0: f64, z1: f64) -> Manifold {
    let t = cfg.fdm_min(0.8, 1.1);
    let cord = cfg.pick(0.7, 1.1);
    let hole = cfg.pick(1.3, 1.6);
    let p = cord + hole;
    let holes = arange(x0 + cord, x1 - hole - cord + 1e-06, p)
        .into_iter()
        .flat_map(|xa| {
            arange(z0 + cord + 2.0, z1 - hole - cord + 1e-06, p)
                .into_iter()
                .map(move |za| bx(xa, xa + hole, y - 1.0, y + 1.0, za, za + hole))
        })
        .collect::<Vec<_>>();
    diff(&bx(x0, x1, y - t / 2.0, y + t / 2.0, z0, z1), &holes)
}

/// Round woven-reed pen standing in the water at (x, y), outer radius R, from z0 (buried in the
/// plate) to z1: a 1.0 mm core wall behind the round_wattle weave (stakes and withies), a bound
/// withy rim on top and four taller corner poles.
fn round_pen(cfg: &Cfg, x: f64, y: f64, r: f64, z0: f64, z1: f64, n_stakes: i64) -> Manifold {
    let core =
        &cyl(0.0, 0.0, z0, r - 0.5, z1 - z0, cfg.seg(128)) - &cyl(0.0, 0.0, z0 - 1.0, r - 1.5, z1 - z0 + 2.0, cfg.seg(128));
    let weave = woven_wall(cfg, r, z0, z1, n_stakes as usize);
    let rh = cfg.fdm_min(0.9, 1.1);
    let rim = &cyl(0.0, 0.0, z1 - 0.1, r + 0.55, rh, cfg.seg(128)) - &cyl(0.0, 0.0, z1 - 1.0, r - 1.9, rh + 2.0, cfg.seg(128));
    let pr = cfg.r_haft(0.85);
    let poles = [45.0, 135.0, 225.0, 315.0]
        .map(f64::to_radians)
        .to_vec()
        .into_iter()
        .map(|a| cyl((r + 0.3) * a.cos(), (r + 0.3) * a.sin(), z0, pr, z1 - z0 + 3.0, cfg.seg(16)))
        .collect::<Vec<_>>();
    union(&[vec![core, weave, rim], poles].concat()).translate(x, y, 0.0)
}

/// Flat net lid of radius R lying at height z: a cord disc with square meshes and a rope hem.
fn net_disc(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64) -> Manifold {
    let t = cfg.fdm_min(0.8, 1.1);
    let cord = cfg.pick(0.7, 1.1);
    let hole = cfg.pick(1.3, 1.6);
    let p = cord + hole;
    let disc = cyl(0.0, 0.0, 0.0, r, t, cfg.seg(64));
    let holes = {
        let mut list = Vec::new();
        for a in arange(-r, r, p) {
            for b in arange(-r, r, p) {
                if (a + hole / 2.0).hypot(b + hole / 2.0) < r - cord - hole * 0.75 {
                    list.push(bx(a, a + hole, b, b + hole, -1.0, t + 1.0));
                }
            }
        }
        list
    };
    let hem = &cyl(0.0, 0.0, 0.0, r + 0.4, t + 0.3, cfg.seg(64)) - &cyl(0.0, 0.0, -1.0, r - cord, t + 2.0, cfg.seg(64));
    union(&[diff(&disc, &holes), hem]).translate(x, y, z)
}

/// Eel swimming at the water surface, half submerged: a tapering S-curved body heading along
/// `heading` degrees from (x, y) (the head end). rise > 0 lifts the head that far out of the water.
fn swim_eel(cfg: &Cfg, x: f64, y: f64, heading: f64, l: f64, phase: f64, rise: f64) -> Manifold {
    let r = cfg.pick(0.6, 0.6);
    let n = 8;
    let (c, s) = (heading.to_radians().cos(), heading.to_radians().sin());
    let mut pts = Vec::new();
    for k in 0..n + 1 {
        let t = k as f64 / n as f64;
        // back along the body from the head
        let a = -t * l;
        // sideways wave
        let b = 1.1 * (phase + t * 2.2 * PI).sin();
        let z = WATER + 0.1 + rise * (1.0 - t * 3.0).max(0.0);
        pts.push(v(x + a * c - b * s, y + a * s + b * c, z));
    }
    let r_min = cfg.pick(0.4, 0.55);
    let segs = pts[..pts.len() - 1]
        .iter()
        .copied()
        .zip(pts[1..].iter().copied())
        .enumerate()
        .map(|(k, (p, q))| rod(p, q, r_min.max(r * (1.0 - 0.45 * k as f64 / n as f64)), cfg.seg(12)))
        .collect::<Vec<_>>();
    let joints = pts[1..pts.len() - 1]
        .iter()
        .copied()
        .enumerate()
        .map(|(k, p)| at(&sphere(r_min.max(r * (1.0 - 0.45 * k as f64 / n as f64)), cfg.seg(12)), p))
        .collect::<Vec<_>>();
    let head = at(&sphere(1.0, cfg.seg(16)).scale(1.0, 0.8, 0.7).rotate(0.0, 0.0, heading), pts[0]);
    union(&[segs, joints, vec![head]].concat())
}

/// Sack of feed on the deck at z: a squat rounded body with a tied, knobbed neck (no flat rims,
/// so it stays solid at the FDM minimum).
fn feed_sack(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64) -> Manifold {
    let body = sphere(1.0, cfg.seg(24)).scale(r, r * 0.85, r * 1.1).translate(x, y, z + r * 0.9);
    let body = &body ^ &bx(x - 3.0 * r, x + 3.0 * r, y - 3.0 * r, y + 3.0 * r, z, z + 3.0 * r);
    let neck = cyl(x, y, z + r * 1.7, 0.9, r * 0.6, cfg.seg(16));
    let knob = sphere(1.1, cfg.seg(16)).scale(1.0, 1.0, 0.8).translate(x, y, z + r * 2.3 + 0.4);
    union(&[body, neck, knob])
}

/// Stave bucket standing at z: tapered open tub with two hoops and a rope bail handle.
fn bucket(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let wt = cfg.pick(0.7, 1.4);
    let tub = &cone(x, y, z, r * 0.85, r, h, cfg.seg(28)) - &cone(x, y, z + 0.8, r * 0.85 - wt, r - wt, h, cfg.seg(28));
    let bh = cfg.fdm_min(0.6, 1.1);
    let hoops = [0.5, h - bh - 0.4]
        .into_iter()
        .map(|hh| {
            &cyl(x, y, z + hh, r * (0.85 + 0.15 * hh / h) + 0.25, bh, cfg.seg(28))
                - &cyl(x, y, z + hh - 1.0, r * 0.85 - wt + 0.1, bh + 2.0, cfg.seg(28))
        })
        .collect::<Vec<_>>();
    let bail = walks_rope(cfg, [x - r - 0.1, y, z + h - 0.4], [x + r + 0.1, y, z + h - 0.4], -2.2, cfg.pick(0.45, 0.6), 1.0);
    union(&[vec![tub, bail], hoops].concat())
}
