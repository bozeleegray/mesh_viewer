//! Swamp Watchtower (1x1). Pieces: base, lookout, roof.
//!
//! Detail pass (#2809): the relief is on its way. The watchman has climbed the roof to look out for him, a hand at his brow. His
//! hourglass has run out, his beard hangs down the thatch and the eave beam is full of tally marks. It has not occurred to him
//! to look down: the relief is a sloth, halfway up the ladder, smiling, a toadstool on his helmet. A snail is overtaking him.
use crate::geom::{V3, linspace, rot, v};
use crate::kits::place::{Local, two_bone};
use crate::kits::sculpt::vine;
use crate::kits::swamp::{WATER, footing, lily_pad, reeds, round_pile, socket, water_plate, wattle_texture};
use crate::kits::village::{G, arange, at, bx, cone, cyl, cylinder, diff, hull, rod, solid, sphere, union};
use crate::kits::village_props::{cross_brace, deck, ladder, pin, stilts_lashing};
use crate::rng::Rng;
use crate::sdf::{Cone, Field, Op, add, sub};
use crate::{Built, Cfg, Manifold, Result};

/// Pile tops (underside of the deck).
const Z_P: f64 = 40.0;
/// Corner posts of the lookout, in x and y.
const POST: f64 = 10.0;
/// Ladder: its plane, foot, height and number of rungs. It is tied to the braces, so that a climber fits in front of it.
const Y_L: f64 = -9.4;
const Z_L: f64 = WATER - 0.5;
const H_L: f64 = Z_P - 0.5 - Z_L;
const RUNGS: i64 = 12;
/// Roof: half width of the eave frame, its height, half width of the flat top, and the height of that top.
const EAVE: f64 = 12.55;
const FRAME: f64 = 2.8;
const TOP: f64 = 2.2;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 305;
    let mut rng = Rng::new(seed);
    // pile tops = deck underside
    let z_p = Z_P;
    let pr = 1.6;
    let q = 8.5;
    let pile_xy = [-q, q].into_iter().flat_map(|y| [-q, q].into_iter().map(move |x| [x, y])).collect::<Vec<_>>();
    // deck half-width
    let a = 12.5;
    // base: water, piles, two tiers of braces on every side, ladder
    let plate = water_plate(cfg, 1.0, 1.0, &mut rng, &pile_xy.iter().map(|&[x, y]| [x, y, pr]).collect::<Vec<_>>(), None, &[]);
    let piles = pile_xy.iter().copied().map(|[x, y]| round_pile(cfg, x, y, 0.6, z_p, pr, &mut rng, true)).collect::<Vec<_>>();
    let feet = pile_xy.iter().copied().map(|[x, y]| footing(cfg, x, y, WATER, pr, &mut rng, "mud")).collect::<Vec<_>>();
    let corners = vec![[-q, -q], [q, -q], [q, q], [-q, q]];
    let mut braces = Vec::new();
    for [za, zb] in [[4.5, 21.0], [21.0, z_p - 3.0]] {
        for k in 0..4 {
            let (p, r) = (corners[k], corners[(k + 1) % 4]);
            braces.push(cross_brace(cfg, p, r, za, zb, pr, k % 2 == 0));
        }
    }
    let lad = climb(cfg);
    let mut deco = vec![
        reeds(cfg, -9.5, 1.0, 6, &mut rng, 2.4, 1.5, [6.0, 10.0]),
        reeds(cfg, 9.5, -2.0, 5, &mut rng, 2.4, 1.5, [5.0, 9.0]),
        reeds(cfg, 1.0, 1.0, 4, &mut rng, 2.4, 1.0, [5.0, 8.0]),
        lily_pad(cfg, 6.0, -9.5, 1.7, &mut rng),
        lily_pad(cfg, -6.5, -9.0, 1.5, &mut rng),
        lily_pad(cfg, -3.0, -2.5, 1.6, &mut rng),
    ];
    deco.extend([canoe(cfg, 0.0, 10.9, 12.0), fish_trap(cfg, -11.0, -2.6, -7.0), sculpted(cfg, &sloth(cfg)), sculpted(cfg, &snail(cfg))]);
    let hx = G / 2.0 - 0.05;
    let base = &union(&[vec![plate], piles, feet, braces, vec![lad], deco].concat()) ^ &bx(-hx, hx, -hx, hx, -1.0, 100.0);
    // lookout: deck, corner posts, rail stubs with reed screens, a signal horn
    let (deck_, zt) = deck(cfg, &[(-a, a, -a, a, "y", vec!["x0", "x1", "y0", "y1"])], &mut rng, z_p, &pile_xy);
    // corner post centres (roof sockets need 1 mm of wall outside them)
    let c = POST;
    let cp = cfg.pick(0.95, 1.0);
    let h_post = 22.0;
    let posts = [-1.0, 1.0]
        .into_iter()
        .flat_map(|sx| {
            [-1.0, 1.0].into_iter().map(move |sy| {
                union(&[cyl(sx * c, sy * c, zt - 0.3, cp, h_post + 0.3, cfg.seg(20)), pin(cfg, sx * c, sy * c, zt + h_post)])
            })
        })
        .collect::<Vec<_>>();
    // Rails run from each corner post out to two stub posts near the deck edges, splayed so that every
    // rail stays outside the 25 mm circle: a base drops straight onto the deck.
    // stub posts at (s_end, e) and (e, s_end) in each corner
    let (e, s_end) = (11.6, 7.4);
    let rr = cfg.r_haft(0.55);
    let sr = cfg.r_haft(0.75);
    let mut rail = Vec::new();
    let mut screens = Vec::new();
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let pc = [sx * c, sy * c];
            for [x, y] in [[sx * s_end, sy * e], [sx * e, sy * s_end]] {
                rail.push(cyl(x, y, zt - 0.3, sr, 9.8, cfg.seg(16)));
                rail.push(sphere(sr * 1.15, cfg.seg(16)).translate(x, y, zt + 9.6));
                for zr in [zt + 4.6, zt + 9.0] {
                    rail.push(rod(v(pc[0], pc[1], zr), v(x, y, zr), rr, cfg.seg(24)));
                }
                // woven reed screen between the rails in the two back corners
                if sy > 0.0 {
                    let l = (x - pc[0]).hypot(y - pc[1]) - 0.4;
                    let ang = (y - pc[1]).atan2(x - pc[0]).to_degrees();
                    let pan = wattle_texture(cfg, l, 0.0, 8.8, &mut rng, 1.8);
                    let flip = if (x - pc[0]) * sy * sx < 0.0 || y - pc[1] < 0.0 { 180.0 } else { 0.0 };
                    screens.push(pan.rotate(0.0, 0.0, ang + flip).translate((pc[0] + x) / 2.0, (pc[1] + y) / 2.0, zt));
                }
            }
            for zr in [zt + 4.6, zt + 9.0] {
                rail.push(stilts_lashing(cfg, pc[0], pc[1], zr - 0.5, cp, 1));
            }
        }
    }
    // signal horn hung on the back-right post by a cord
    let hz = zt + 12.5;
    let (hx_, hy) = (c + 0.9, c + 0.9);
    let horn = union(&[
        rod(v(c + 0.5, c + 0.5, hz + 3.2), v(hx_, hy, hz + 1.2), cfg.r_haft(0.35), cfg.seg(24)),
        cone(hx_, hy, hz - 3.6, 1.15, cfg.pick(0.55, 0.6), 4.8, cfg.seg(20)),
        sphere(cfg.pick(0.6, 0.65), cfg.seg(16)).translate(hx_, hy, hz + 1.2),
    ]);
    let gear = vec![spear_bundle(cfg, -c, -c, zt, -1.0, -1.0), lantern(cfg, c, -c, zt, 1.0, -1.0)];
    let lookout = union(&[vec![deck_], posts, rail, screens, vec![horn], gear].concat());
    let roof = roof(cfg, zt + h_post);
    Ok(Built { pieces: vec![("base", base), ("lookout", lookout), ("roof", roof)], info: Vec::new() })
}

/// The ladder up the front.
fn climb(cfg: &Cfg) -> Manifold {
    ladder(cfg, [0.0, Y_L, Z_L], [0.0, Y_L, Z_L + H_L], 5.5, RUNGS, 0.6, 0.45, 0.0)
}

/// Height of rung k, counted from 1.
fn rung(k: i64) -> f64 {
    Z_L + H_L * k as f64 / (RUNGS + 1) as f64
}

/// Height of the flat top of the thatch on a roof that stands at z_r.
fn apex(z_r: f64) -> f64 {
    z_r + FRAME + (EAVE - 0.05 - TOP) * 50.0_f64.to_radians().tan()
}

/// The roof, its underside at z_r: log eave frame and slab, square thatch pyramid, pennant pole.
fn roof(cfg: &Cfg, z_r: f64) -> Manifold {
    let (c, fh, ar) = (POST, FRAME, EAVE);
    // squared eave beams round a flat slab, with a seam line and a chamfered lower edge
    let frame = bx(-ar, ar, -ar, ar, z_r, z_r + fh);
    let ch = cfg.pick(0.6, 0.3);
    let frame =
        &frame ^ &hull(&[bx(-ar + ch, ar - ch, -ar + ch, ar - ch, z_r, z_r + 0.01), bx(-ar, ar, -ar, ar, z_r + ch, z_r + fh)]);
    let (tally, tallied) = tally(cfg, z_r);
    let seams = if !cfg.fdm {
        vec![
            &bx(-ar - 1.0, ar + 1.0, -ar - 1.0, ar + 1.0, z_r + fh * 0.5 - 0.17, z_r + fh * 0.5 + 0.17)
                - &union(&[bx(-ar + 0.3, ar - 0.3, -ar + 0.3, ar - 0.3, z_r, z_r + fh), tallied]),
        ]
    } else {
        Vec::new()
    };
    let slab = diff(&frame, &[seams, vec![tally]].concat());
    let (pyr, z_ap) = thatch_pyramid(cfg, ar - 0.05, z_r + fh, 50.0, 2.2, 0.45, TOP);
    let finial =
        union(&[cone(0.0, 0.0, z_ap - 4.0, 2.6, 1.0, 4.8, cfg.seg(24)), cyl(0.0, 0.0, z_ap, cfg.r_haft(0.5), 14.0, cfg.seg(16))]);
    let ft = cfg.pick(0.8, 1.1);
    let flag = &bx(0.3, 5.5, -ft / 2.0, ft / 2.0, z_ap + 10.0, z_ap + 13.4)
        - &hull(&[bx(4.0, 6.0, -1.0, 1.0, z_ap + 11.7, z_ap + 11.71), bx(5.6, 6.0, -1.0, 1.0, z_ap + 10.6, z_ap + 12.8)]);
    // bound reed rolls capping the four hips, in short lengths with a binding at each joint
    let tp = 50.0_f64.to_radians().tan();
    let hr = cfg.pick(0.9, 1.1);
    let mut hips = Vec::new();
    for k in 0..4 {
        let [sx, sy] = [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]][k];
        let mut pts = Vec::new();
        for z in linspace(z_r + fh + 1.6, z_ap - 0.6, 7) {
            let a_ = ar - 0.05 - (z - z_r - fh) / tp - 0.6;
            pts.push(v(sx * a_, sy * a_, z + 0.25));
        }
        hips.extend(pts[..pts.len() - 1].iter().zip(&pts[1..]).map(|(&p, &q)| rod(p, q, hr, cfg.seg(20))));
        hips.extend(pts[..pts.len() - 1].iter().map(|&p| at(&sphere(hr + 0.35, cfg.seg(20)), p)));
    }
    let pyr = union(&[vec![pyr], hips].concat());
    let roof = union(&[slab, pyr, finial, flag, sculpted(cfg, &watchman(cfg)).translate(0.0, 0.0, apex(z_r))]);
    diff(
        &roof,
        &[-1.0, 1.0]
            .into_iter()
            .flat_map(|sx| [-1.0, 1.0].into_iter().map(move |sy| socket(cfg, sx * c, sy * c, z_r)))
            .collect::<Vec<_>>(),
    )
}

/// The nights the watchman has counted, cut into the front of the eave beam in fives; second, the stretch of the beam that
/// has no seam because of them.
fn tally(cfg: &Cfg, z_r: f64) -> (Manifold, Manifold) {
    let (middles, step, w) = cfg.choose((vec![-6.15, -2.05, 2.05, 6.15], 0.95, 0.17), (vec![-4.0, 4.0], 1.7, 0.25));
    let mut cuts = Vec::new();
    for x in middles {
        for k in 0..4 {
            let x = x + (k as f64 - 1.5) * step;
            cuts.push(bx(x - w, x + w, -EAVE - 1.0, -EAVE + 0.4, z_r + 0.8, z_r + 2.3));
        }
        let (a, y) = (1.5 * step + 0.4, -EAVE);
        cuts.push(rod(v(x - a, y, z_r + 0.95), v(x + a, y, z_r + 2.15), w + 0.05, cfg.seg(16)));
    }
    (union(&cuts), bx(-8.6, 8.6, -EAVE - 1.0, -EAVE + 1.0, z_r, z_r + FRAME))
}

/// Square reed-thatch pyramid: half-width a_e at z_e, faces at `pitch` degrees, built as courses hc mm
/// tall; each course's foot flares `drip` mm beyond the course below it (the first course does not), so
/// the courses read as overlapping thatch layers. The bottom is flat. Returns (pyramid, apex_z).
fn thatch_pyramid(cfg: &Cfg, a_e: f64, z_e: f64, pitch: f64, hc: f64, drip: f64, a_top: f64) -> (Manifold, f64) {
    let tp = pitch.to_radians().tan();
    let a = |z: f64| a_e - (z - z_e) / tp;
    let z_ap = z_e + (a_e - a_top) * tp;
    let mut parts = Vec::new();
    let mut z = z_e;
    let mut k = 0.0;
    while z < z_ap - 1e-06 {
        // no sliver course at the apex
        let z1 = if z + 1.6 * hc > z_ap { z_ap } else { z + hc };
        let lo = a(z) + (if k != 0.0 { drip } else { 0.0 });
        let hi = a(z1);
        let lip = cfg.pick(0.8, 1.2).min((z1 - z) * 0.5);
        parts.push(hull(&[bx(-lo, lo, -lo, lo, z, z + lip), bx(-hi, hi, -hi, hi, z1 - 0.01, z1)]));
        z = z1;
        k += 1.0;
    }
    (union(&parts), z_ap)
}

/// Dugout canoe moored along X, floating with its gunwale 1.2 mm above the water: an ellipsoid hull
/// cut flat at the gunwale and hollowed (walls >= 0.7 mm resin, 1.1 mm FDM), two thwarts, a paddle laid
/// along it and, on resin, adze facets along the outside.
fn canoe(cfg: &Cfg, cx: f64, cy: f64, l: f64) -> Manifold {
    let (rx, ry, rz) = (l / 2.0, cfg.pick(1.6, 1.8), 1.7);
    let zc = WATER + 0.3;
    let zg = WATER + 1.2;
    let w = cfg.pick(0.7, 1.1);
    let sp = sphere(1.0, cfg.seg(40));
    let hull_ = &sp.scale(rx, ry, rz).translate(cx, cy, zc) ^ &bx(cx - rx, cx + rx, cy - ry, cy + ry, WATER - 0.6, zg);
    let mut hull_ = &hull_ - &sp.scale(rx - 1.2, ry - w, rz - w).translate(cx, cy, zc + 0.2);
    if !cfg.fdm {
        hull_ = diff(&hull_, &{
            let mut list = Vec::new();
            for x in arange(cx - rx + 1.5, cx + rx - 1.2, 1.6) {
                if (x - cx).abs() > 0.3 {
                    list.push(bx(x - 0.12, x + 0.12, cy - ry - 1.0, cy + ry + 1.0, WATER + 0.2, zg - 0.3));
                }
            }
            list
        });
    }
    let mut parts = vec![hull_];
    let tw = cfg.pick(0.8, 1.1);
    // thwarts
    for dx in [-0.3 * l, 0.3 * l] {
        parts.push(bx(cx + dx - tw / 2.0, cx + dx + tw / 2.0, cy - ry + 0.2, cy + ry - 0.2, zg - 0.9, zg - 0.1));
    }
    let bt = cfg.pick(0.6, 1.0);
    let rp = cfg.r_haft(0.45);
    parts.push(rod(v(cx - 0.3 * l - 0.6, cy + 0.3, zg - 0.05), v(cx + 0.12 * l, cy + 0.3, zg - 0.05), rp, cfg.seg(24)));
    parts.push(hull(&[
        bx(cx + 0.12 * l, cx + 0.14 * l, cy + 0.3 - 0.4, cy + 0.3 + 0.4, zg - 0.3, zg - 0.3 + bt),
        sphere(1.0, 16).scale(1.4, 0.75, bt / 2.0).translate(cx + 0.3 * l, cy + 0.3, zg - 0.3 + bt / 2.0),
    ]));
    union(&parts)
}

/// Wicker fish trap lying half sunk in the water along Y: a cone from a 1.4 mm mouth ring at cy0 to a
/// tied tail at cy1, hoop rings standing proud, and a stake through its tail.
fn fish_trap(cfg: &Cfg, cx: f64, cy0: f64, cy1: f64) -> Manifold {
    let (r0, r1) = (1.5, 0.75);
    let zc = WATER + 0.3;
    let l = (cy1 - cy0).abs();
    let sgn = if cy1 > cy0 { 1.0 } else { -1.0 };
    let cone_ = cylinder(l, r0, r1, cfg.seg(28)).rotate(-90.0 * sgn, 0.0, 0.0).translate(cx, cy0, zc);
    let mut parts = vec![cone_];
    for t in [0.0, 0.35, 0.7] {
        let r = r0 + (r1 - r0) * t + 0.25;
        let y = cy0 + sgn * t * l;
        parts.push(cylinder(0.7, r, r, cfg.seg(28)).rotate(-90.0 * sgn, 0.0, 0.0).translate(cx, y - sgn * 0.35, zc));
    }
    let mouth = cylinder(0.8, r0 - cfg.pick(0.6, 1.0), r0 - cfg.pick(0.6, 1.0), cfg.seg(28))
        .rotate(-90.0 * sgn, 0.0, 0.0)
        .translate(cx, cy0 - sgn * 0.1, zc);
    let trap = &union(&parts) - &mouth;
    let stake = rod(v(cx, cy1 + sgn * 0.6, WATER - 0.4), v(cx + 0.3, cy1 + sgn * 0.8, WATER + 3.6), cfg.r_haft(0.5), cfg.seg(24));
    union(&[trap, stake])
}

/// Three spears leaning in a deck corner against the corner post at (px, py): hafts from the deck to
/// the post, a cord binding where they cross it and leaf blades above.
fn spear_bundle(cfg: &Cfg, px: f64, py: f64, zt: f64, sx: f64, sy: f64) -> Manifold {
    let rh = cfg.r_haft(0.45);
    let mut parts = Vec::new();
    let top_z = zt + 15.5;
    for (k, [dx, dy]) in [[0.0, 0.0], [0.9, -0.3], [-0.3, 0.9]].into_iter().enumerate() {
        let foot = v(px + sx * (1.6 + dx * 0.4), py + sy * (1.6 + dy * 0.4), zt - 0.1);
        let mid = v(px + sx * (0.95 + 0.15 * k as f64), py + sy * (0.95 + 0.15 * (2 - k as i64) as f64), zt + 10.5);
        let mut d = mid - foot;
        d = d / d.len();
        let top = foot + d * (top_z - foot[2] + k as f64 * 0.8) / d[2];
        parts.push(rod(foot, top, rh, cfg.seg(24)));
        let blade = sphere(1.0, 16).scale(cfg.pick(0.55, 0.6), cfg.pick(0.55, 0.6), 1.6);
        let tilt = d[0].hypot(d[1]).atan2(d[2]).to_degrees();
        let az = d[1].atan2(d[0]).to_degrees();
        parts.push(at(&blade.rotate(0.0, tilt, 0.0).rotate(0.0, 0.0, az), top + d * 1.3));
    }
    parts.push(stilts_lashing(cfg, px, py, zt + 10.0, cfg.pick(0.95, 1.0), 1));
    union(&parts)
}

/// Lantern hung from a bracket on the corner post at (px, py), outside the 25 mm circle: a bent iron
/// arm, a hanger, a cage of four bars between a base and a cone cap with a ring.
fn lantern(cfg: &Cfg, px: f64, py: f64, zt: f64, sx: f64, sy: f64) -> Manifold {
    let rr = cfg.r_haft(0.4);
    let (lx, ly) = (px + sx * 1.6, py + sy * 1.6);
    let zt0 = zt + 16.0;
    let mut parts = vec![
        rod(v(px, py, zt0), v(lx, ly, zt0 + 0.6), rr, cfg.seg(24)),
        rod(v(lx, ly, zt0 + 0.6), v(lx, ly, zt0 - 1.0), rr, cfg.seg(24)),
    ];
    let (zb, zc) = (zt0 - 4.4, zt0 - 1.8);
    parts.push(cyl(lx, ly, zb, 0.95, 0.6, cfg.seg(20)));
    parts.push(cone(lx, ly, zc, 1.05, 0.35, 0.9, cfg.seg(20)));
    let cb = cfg.pick(0.3, 0.5);
    for a in [45.0_f64, 135.0, 225.0, 315.0] {
        let ar = a.to_radians();
        parts.push(cyl(lx + 0.7 * ar.cos(), ly + 0.7 * ar.sin(), zb + 0.5, cb, zc - zb - 0.4, 10));
    }
    // candle
    parts.push(cyl(lx, ly, zb + 0.55, 0.45, 1.4, cfg.seg(16)));
    union(&parts)
}

// ---------------------------------------------------------------- the change of the guard

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// Round helmet of the watch in the frame of a head of radius 1.4, its rim just above the eyes.
fn helmet(h: &Local) -> Vec<Op> {
    vec![
        add(h.ell([0.0, 0.1, 0.8], [1.5, 1.45, 1.05]), 0.05),
        add(h.disc([0.0, 0.05, 0.5], [0.0, 0.05, 1.0], 1.65, 1.6, 0.15), 0.05),
    ]
}

/// Claw bent round a bar of radius `bar` at c: it starts on the side `from` and passes the side `over`.
fn claw(cfg: &Cfg, c: V3, from: V3, over: V3, bar: f64) -> Op {
    let r = cfg.pick(0.3, 0.5);
    let ring = bar + 0.7 * r;
    let pts: Vec<V3> = linspace(0.0, 200.0, 6)
        .map(|a| {
            let (s, c_) = a.to_radians().sin_cos();
            c + (from * c_ + over * s) * ring
        })
        .collect();
    add(vine(&pts, &[r, r, r, r, r, cfg.pick(0.22, 0.5)]), 0.05)
}

/// The sloth on the front of the ladder, its back and, as only a sloth can, its face to the front. It has two claws on each
/// foot, hooked over rungs 5 and 9 and round the left rail.
fn sloth(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(0.0, -10.75, 17.6), rot(0.0, 0.0, 0.0), 1.0);
    let h = Local::new(k.p(-0.7, -0.1, 7.0), rot(0.0, -9.0, 0.0), 1.0);
    let front = v(0.0, -1.0, 0.0);
    let mut o = vec![
        add(k.ell([0.0, 0.0, 1.0], [1.75, 1.45, 1.6]), 0.0),
        add(k.ell([0.0, 0.0, 3.0], [1.85, 1.4, 2.6]), 0.3),
        add(k.cone([0.0, 0.0, 3.4], [-0.3, 0.0, 5.6], 1.4, 1.05), 0.4),
    ];
    // arms and legs: root, wrist, lengths, elbow direction
    let (bar, rail) = (cfg.r_haft(0.45), cfg.r_haft(0.6));
    let limbs = [
        (k.p(1.15, 0.1, 4.9), v(1.45, Y_L - 0.85, rung(9)), 3.1, 2.9, v(1.0, -0.3, 0.0), 0.75),
        (k.p(-1.15, 0.1, 4.7), v(-2.75, Y_L - 1.0, 20.3), 2.4, 2.2, v(-1.0, -0.2, 0.5), 0.75),
        (k.p(1.0, 0.1, 0.9), v(1.3, Y_L - 0.85, rung(5)), 1.7, 1.6, v(1.0, -0.4, 0.3), 0.85),
        (k.p(-1.0, 0.1, 0.9), v(-1.3, Y_L - 0.85, rung(5)), 1.7, 1.6, v(-1.0, -0.4, 0.3), 0.85),
    ];
    for (i, (root, wrist, l1, l2, pole, r)) in limbs.into_iter().enumerate() {
        let (mid, end) = two_bone(root, wrist, l1, l2, pole);
        o.push(add(Cone(root, mid, r, 0.68), 0.25));
        o.push(add(Cone(mid, end, 0.68, 0.55), 0.12));
        for d in [-0.45, 0.45] {
            o.push(if i == 1 {
                claw(cfg, v(-2.75, Y_L, end[2] + d), front, v(-1.0, 0.0, 0.0), rail)
            } else {
                claw(cfg, v(end[0] + d, Y_L, wrist[2]), front, v(0.0, 0.0, 1.0), bar)
            });
        }
    }
    // shaggy coat, parted along the spine
    if !cfg.fdm {
        for x in [-1.25, -0.75, -0.25, 0.25, 0.75, 1.25] {
            let strand: Vec<[f64; 3]> = linspace(4.9, 0.5, 7)
                .map(|z| {
                    let x = x * (1.0 + 0.05 * (5.0 - z)) + 0.1 * (2.6 * z + 3.0 * x).sin();
                    let a: f64 = 1.0 - (x / 1.85).powi(2) - ((z - 3.0) / 2.6).powi(2);
                    let b: f64 = 1.0 - (x / 1.75).powi(2) - ((z - 1.0) / 1.6).powi(2);
                    [x, -(1.4 * a.max(0.0).sqrt()).max(1.45 * b.max(0.0).sqrt()), z]
                })
                .collect();
            o.push(sub(k.vine(&strand, &[0.13; 7]), 0.05));
        }
    }
    // the spear of the watch slung across the hips, its strap over the shoulder
    let haft = cfg.r_haft(0.45);
    let (butt, neck, point) = (k.p(-4.6, -1.2, 1.3), k.p(3.9, -1.2, 2.9), k.p(6.5, -1.2, 3.39));
    o.push(add(k.vine(&[[-1.35, -0.7, 5.0], [-0.55, -1.3, 4.2], [0.35, -1.3, 3.2], [1.0, -1.25, 2.4]], &[cfg.pick(0.32, 0.5); 4]), 0.05));
    o.push(add(Cone(butt, neck, haft, haft), 0.05));
    o.push(add(Cone(neck, neck + (point - neck) * 0.35, haft, 0.65), 0.05));
    o.push(add(Cone(neck + (point - neck) * 0.35, point, 0.65, cfg.pick(0.3, 0.5)), 0.05));

    // head: pale mask, stripes from the eyes down the cheeks, a smile
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.4, 1.35, 1.3]), 0.3));
    o.push(add(h.ell([0.0, -0.7, -0.1], [1.15, 0.75, 1.0]), 0.08));
    o.push(add(h.ell([0.0, -1.08, -0.42], [0.72, 0.5, 0.5]), 0.12));
    o.push(add(h.ell([0.0, -1.5, -0.16], [0.36, 0.22, 0.25]), 0.04));
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            o.push(sub(h.vine(&[[0.42 * s, -1.4, 0.18], [0.8 * s, -1.2, 0.0], [1.12 * s, -0.8, -0.4]], &[0.2, 0.2, 0.14]), 0.04));
        }
        let smile = [[-0.78, -1.2, -0.42], [-0.45, -1.42, -0.62], [0.0, -1.5, -0.68], [0.45, -1.42, -0.62], [0.78, -1.2, -0.42]];
        o.push(sub(h.vine(&smile, &[0.13; 5]), 0.03));
    }
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.5 * s, -1.28, 0.16], cfg.pick(0.27, 0.36)), 0.03));
    }
    o.extend(helmet(&h));
    // he has been on his way for so long that something grows on him
    o.push(add(h.cone([0.35, 0.1, 1.6], [0.45, -0.2, 2.8], haft, haft), 0.12));
    o.push(add(h.ell([0.45, -0.25, 2.95], [0.95, 0.9, cfg.pick(0.5, 0.6)]), 0.08));
    o
}

/// The snail that overtakes him, on the front of the left rail.
fn snail(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(-2.75, Y_L - 0.75, 29.3), rot(0.0, 0.0, 0.0), 1.0);
    let foot = cfg.pick(0.5, 0.55);
    let mut o = vec![
        add(k.vine(&[[0.0, 0.0, -2.1], [0.0, -0.1, -0.6], [0.0, -0.1, 0.9], [0.0, -0.6, 2.0]], &[0.4, 0.65, 0.65, 0.6]), 0.0),
        add(k.ell([0.0, -1.05, 0.0], [0.9, 1.2, 1.25]), 0.08),
        add(k.sphere([0.0, -0.8, 2.2], 0.62), 0.1),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([0.25 * s, -0.9, 2.4], [0.55 * s, -1.05, 3.35], 0.32, cfg.pick(0.3, foot)), 0.05));
        if !cfg.fdm {
            // whorl of the shell
            let whorl: Vec<[f64; 3]> = linspace(0.0, 1.0, 14)
                .map(|t| {
                    let (a, r) = (720.0_f64.to_radians() * t * 0.9, 0.95 - 0.75 * t);
                    let (dy, dz) = (r * a.cos(), r * a.sin());
                    let x = 0.9 * (1.0 - (dy / 1.2).powi(2) - (dz / 1.25).powi(2)).max(0.0).sqrt();
                    [x * s, -1.05 + dy, dz]
                })
                .collect();
            o.push(sub(k.vine(&whorl, &[0.12; 14]), 0.03));
        }
    }
    o
}

/// The watchman, 8 mm from the seat to the crest of his helmet, on the front edge of the flat top (z = 0) of the thatch, which
/// falls at 50 degrees from y = -2.2. He leans on the pole of the pennant.
fn watchman(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(0.0, -TOP, 0.0), rot(0.0, 0.0, 0.0), 1.0);
    let h = Local::new(k.p(0.0, 0.5, 5.5), rot(5.0, 0.0, -14.0), 1.05);
    let mut o = vec![
        add(k.ell([0.0, 0.1, 0.8], [1.75, 1.5, 1.35]), 0.0),
        add(k.cone([0.0, 0.5, 1.6], [0.0, 0.75, 3.9], 1.5, 1.15), 0.35),
        add(k.cone([-0.8, 0.5, 3.9], [0.8, 0.5, 3.9], 0.85, 0.85), 0.3),
    ];
    for s in [-1.0, 1.0] {
        // leg down the thatch, turned-up shoe
        o.push(add(k.cone([0.85 * s, -0.3, 0.7], [1.75 * s, -2.1, 0.2], 0.95, 0.75), 0.2));
        o.push(add(k.cone([1.75 * s, -2.1, 0.2], [1.85 * s, -2.7, -2.2], 0.75, 0.6), 0.1));
        o.push(add(k.ell([1.95 * s, -3.2, -2.75], [0.68, 1.2, 0.6]), 0.1));
        o.push(add(k.cone([2.0 * s, -4.0, -2.7], [2.05 * s, -4.45, -2.1], 0.5, cfg.pick(0.35, 0.5)), 0.12));
    }
    // belt
    let belt = |a: f64| [1.55 * a.sin(), 0.5 - 1.5 * a.cos(), 1.75];
    o.push(add(k.vine(&linspace(-1.7, 1.7, 9).map(belt).collect::<Vec<_>>(), &[cfg.pick(0.3, 0.5); 9]), 0.04));

    // head
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.38, 1.38, 1.4]), 0.2));
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([1.4 * s, 0.1, -0.15], [0.42, 0.45, 0.62]), 0.1));
        if !cfg.fdm {
            o.push(sub(h.ell([0.55 * s, -1.42, 0.08], [0.4, 0.25, 0.3]), 0.08));
        }
        o.push(add(h.sphere([0.55 * s, -1.2, 0.08], cfg.pick(0.29, 0.36)), 0.03));
    }
    o.push(add(h.ell([0.0, -1.6, -0.3], [0.45, 0.55, 0.42]), 0.08));
    o.extend(helmet(&h));
    o.push(add(h.cone([0.0, 0.1, 1.7], [0.0, 0.1, 2.35], 0.5, cfg.pick(0.35, 0.5)), 0.08));

    // the beard: over the belly, between the knees and on down the thatch, which it has reached at the fifth point
    let beard = [
        [0.0, -0.45, 4.6],
        [0.0, -0.95, 3.2],
        [0.0, -1.35, 1.8],
        [0.0, -1.75, 0.3],
        [0.0, -2.2, -1.5],
        [0.1, -3.2, -3.1],
        [0.3, -4.6, -4.8],
        [0.9, -5.4, -6.0],
        [1.6, -5.5, -6.15],
    ];
    let wide = [1.1, 1.15, 1.05, 0.9, 0.85, 0.75, 0.65, 0.55, 0.5];
    o.push(add(k.vine(&beard, &wide), 0.1));
    if !cfg.fdm {
        for x in [-0.5_f64, 0.0, 0.5] {
            // strands: on the outer side of the beard, which turns from the front to the top
            let strand: Vec<[f64; 3]> = (1..8)
                .map(|i| {
                    let (b, c, r) = (beard[i], beard[i + 1], wide[i]);
                    let d = v(0.0, c[1] - b[1], c[2] - b[2]).unit();
                    let up = (1.0 - x * x).sqrt() * r;
                    let sway = 0.12 * (2.1 * i as f64).sin();
                    [b[0] + x * r + sway, b[1] + d[2] * up, b[2] - d[1] * up]
                })
                .collect();
            o.push(sub(k.vine(&strand, &[0.13; 7]), 0.04));
        }
    }
    for s in [-1.0, 1.0] {
        let tache = [[0.05 * s, -1.5, -0.72], [0.75 * s, -1.45, -0.85], [1.35 * s, -1.2, -1.3]];
        o.push(add(h.vine(&tache, &[0.42, 0.42, cfg.pick(0.3, 0.48)]), 0.05));
    }

    // right hand at the brow
    let (shoulder, wrist) = (k.p(-1.3, 0.4, 3.9), h.p(-1.65, -1.35, 0.35));
    let (elbow, wrist) = two_bone(shoulder, wrist, 1.75, 1.6, v(-1.0, -0.4, -0.3));
    o.push(add(Cone(shoulder, elbow, 0.8, 0.65), 0.2));
    o.push(add(Cone(elbow, wrist, 0.65, 0.5), 0.08));
    o.push(add(Cone(wrist, h.p(-1.05, -1.7, 0.7), 0.5, 0.45), 0.05));
    o.push(add(h.ell_r([-0.55, -1.85, 0.78], [1.05, 0.62, cfg.pick(0.34, 0.5)], rot(-8.0, 0.0, -10.0)), 0.06));

    // left hand on the hourglass that stands on his thigh
    let g = Local::new(k.p(2.0, -1.55, 0.9), rot(0.0, 0.0, 0.0), 1.0);
    let lid = cfg.pick(0.5, 0.6);
    o.push(add(g.disc([0.0, 0.0, -0.2], [0.0, 0.0, 0.35], 1.0, 1.0, 0.1), 0.04));
    o.push(add(g.disc([0.0, 0.0, 2.75], [0.0, 0.0, 2.75 + lid], 1.0, 1.0, 0.1), 0.04));
    o.push(add(g.cone([0.0, 0.0, 0.8], [0.0, 0.0, 1.55], 0.75, 0.45), 0.04));
    o.push(add(g.cone([0.0, 0.0, 1.55], [0.0, 0.0, 2.3], 0.45, 0.75), 0.04));
    let (shoulder, palm) = (k.p(1.3, 0.4, 3.9), g.p(0.75, 0.15, 1.5));
    let (elbow, wrist) = two_bone(shoulder, palm, 1.7, 1.55, v(1.0, 0.5, -0.2));
    o.push(add(Cone(shoulder, elbow, 0.8, 0.65), 0.2));
    o.push(add(Cone(elbow, wrist, 0.65, 0.5), 0.08));
    let finger = cfg.pick(0.27, 0.5);
    for z in cfg.choose(vec![1.05, 1.5, 1.95], vec![1.5]) {
        o.push(add(g.vine(&[[0.75, 0.1, z], [0.5, -0.65, z], [-0.1, -0.75, z]], &[finger; 3]), 0.05));
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    fn whole(m: &Manifold) -> bool {
        m.decompose().iter().filter(|b| b.volume() > 0.01).count() == 1
    }

    /// Each of the three is one body. The sloth and the snail hold on to the ladder, clear of each other and inside the square;
    /// the watchman sits in the thatch, above the eave, and neither he nor his helmet reaches the pennant.
    #[test]
    fn the_relief_is_on_its_way() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let half = G / 2.0 - 0.05;
            let [relief, faster, waiting] = [sloth(cfg), snail(cfg), watchman(cfg)].map(|o| sculpted(cfg, &o));
            for (name, m) in [("sloth", &relief), ("snail", &faster), ("watchman", &waiting)] {
                assert!(whole(m), "{name}, fdm {fdm}");
            }
            let way_up = climb(cfg);
            for (name, m) in [("sloth", &relief), ("snail", &faster)] {
                assert!((m ^ &way_up).volume() > 0.3 && whole(&(m + &way_up)), "{name} on the ladder, fdm {fdm}");
                let e = bounds(m);
                assert!(e[1] > -half && e[4] < -7.5 && e[5] < Z_P - 1.0, "{name} {e:?}, fdm {fdm}");
            }
            assert!((&relief ^ &faster).is_empty(), "sloth at the snail, fdm {fdm}");
            // clear of the front piles
            let e = bounds(&relief);
            assert!(e[0] > -6.5 && e[3] < 7.7 && e[2] > 14.5, "sloth {e:?}, fdm {fdm}");

            let e = bounds(&waiting);
            assert!(e[1] > -EAVE && e[2] > FRAME - apex(0.0) + 1.0 && e[5] < 9.5, "watchman {e:?}, fdm {fdm}");
            let top = roof(cfg, 0.0);
            assert!(whole(&top), "roof, fdm {fdm}");
            let (thatch, z) = thatch_pyramid(cfg, EAVE - 0.05, FRAME, 50.0, 2.2, 0.45, TOP);
            assert!((z - apex(0.0)).abs() < 1e-9);
            let seat = &waiting.translate(0.0, 0.0, z) ^ &thatch;
            assert!(seat.volume() > 1.0, "seat {}, fdm {fdm}", seat.volume());
            // the end of the beard and both shoes lie on the thatch
            let low = bounds(&seat);
            assert!(low[1] < -7.0 && low[0] < -1.5 && low[3] > 1.5, "on the thatch {low:?}, fdm {fdm}");
        }
    }
}
