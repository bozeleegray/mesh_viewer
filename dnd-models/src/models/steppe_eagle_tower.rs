//! Steppe Nomad Camp (#162), batch 7: the camp's defences, built on the set kit (village/steppe_kit.py).
//!
//!   steppe_eagle_tower   Eagle Lookout (#188, 1x1): four leaning legs with lashed cross-braces carry a plank
//!                        deck 32 mm up, with a ladder on the front. The corners of the deck hold the posts, so a
//!                        25 mm base fits on it: over the front posts, down, and back under the screen. Between the tall back posts hang a felt wind screen
//!                        and a perch bar with a hooded hunting eagle; a signal horn hangs from the bar and a
//!                        mast lashed to it carries a horsehair tassel and two streamers; a quiver hangs on a front post.
//!                        A saddle, a bedroll and a rope coil lie under the deck. Pieces: tower.
//!
//! Detail pass (#2750): three jerboas play blind man's buff with the hooded eagle. One sits on the bar with its back to it
//! and tickles it under the beak with the tuft of its tail, one wears a feather behind its ears and giggles into its paws,
//! one stands on the wind screen and pulls the jess like a bell rope.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::{basis, linspace, rot, v, M3, V3};
use crate::kits::place::{two_bone, Local};
use crate::kits::steppe::{eagle_relief, frame, grass_plate, horse_relief, GP};
use crate::kits::steppe_camp::{band, bedroll, cross_lash, defense_lashing, pole_head, quiver, rope_coil, saddle};
use crate::kits::village::{at, bx, cone, cyl, cyl_x, cylinder, hull, hull_points, rod, solid, sphere, union, G};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Field, Op, Sphere};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// top of the deck
const ZD: f64 = 32.0;
/// axis of the perch bar
const ZBAR: f64 = 65.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(188);
    let hp = G / 2.0;
    let z = GP;
    let (lr, pr) = (1.15, 1.05);
    // leg centers at the ground and under the deck
    let (big_b, big_c) = (11.0, 9.7);
    let mut parts: Vec<Manifold> = Vec::new();
    let leg = |sx: f64, sy: f64, h: f64| -> V3 {
        let f = (h - z) / (ZD - 2.0 - z);
        let k = big_b + (big_c - big_b) * f;
        v(sx * k, sy * k, h)
    };
    let corners = vec![[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    for [sx, sy] in corners.iter().copied() {
        parts.push(rod(leg(sx, sy, z - 0.3), leg(sx, sy, ZD - 1.0), lr, 16));
        // packed earth
        parts.push(at(&sphere(1.0, 14).scale(1.75, 1.75, 0.9), leg(sx, sy, z)));
    }
    // sides and back: crossed braces, lashed where they cross and at the legs; front: two tie poles for the ladder
    let br = cfg.pick(0.7, 0.8);
    let (zl, zh) = (z + 3.2, ZD - 6.0);
    let (b0, c0) = (leg(1.0, 1.0, zl)[0], leg(1.0, 1.0, zh)[0]);
    for [a, b] in [[1, 2], [2, 3], [3, 0]] {
        let (p0, p1) =
            (leg(corners[a as usize][0], corners[a as usize][1], zl), leg(corners[b as usize][0], corners[b as usize][1], zh));
        let (q0, q1) =
            (leg(corners[b as usize][0], corners[b as usize][1], zl), leg(corners[a as usize][0], corners[a as usize][1], zh));
        for [s, e] in [[p0, p1], [q0, q1]] {
            parts.push(rod(s, e, br, 12));
        }
        // the braces cross below the middle, as the legs lean in
        let t = b0 / (b0 + c0);
        let c = p0 + (p1 - p0) * t;
        parts.push(cross_lash(cfg, c, p1 - p0, q1 - q0, br));
    }
    for h in [z + 9.0, z + 20.5] {
        let (a, b) = (leg(-1.0, -1.0, h), leg(1.0, -1.0, h));
        parts.push(rod(a, b, br, 12));
        for sx in [-1.0, 1.0] {
            parts.push(defense_lashing(cfg, leg(sx, -1.0, h), leg(sx, -1.0, h + 1.0) - leg(sx, -1.0, h), lr, 3));
        }
    }
    for [sx, sy] in corners.iter().copied() {
        let d = leg(sx, sy, ZD) - leg(sx, sy, z);
        parts.push(defense_lashing(cfg, leg(sx, sy, zl), d, lr, 3));
        parts.push(defense_lashing(cfg, leg(sx, sy, zh), d, lr, 3));
    }
    // beams under the deck, their ends showing past the legs, and the deck of split planks
    for sy in [-1.0, 1.0] {
        parts.push(cyl_x(sy * big_c, ZD - 2.8, 1.1, -12.3, 12.3, 16));
    }
    for sx in [-1.0, 0.0, 1.0] {
        parts.push(rod(v(sx * big_c, if sx != 0.0 { -11.6 } else { -10.0 }, ZD - 2.3), v(sx * big_c, 12.2, ZD - 2.3), 0.95, 14));
    }
    let slab = bx(-12.3, 12.3, -12.2, 12.3, ZD - 1.9, ZD - 0.45);
    let (mut planks, mut x) = (Vec::new(), -12.5);
    for w_in in [2.9, 3.3, 2.7, 3.2, 3.0, 2.8, 3.3, 3.0] {
        // the widths add up to 24.2
        let w = w_in * 25.0 / 24.2;
        let (e0, e1) = (rng.uniform(0.0, 0.4), rng.uniform(0.0, 0.4));
        planks.push(bx(x + 0.16, x + w - 0.16, -12.6 + e0, 12.6 - e1, ZD - 1.7, ZD));
        // peg heads, flush enough for a base to stand flat
        for y in [-big_c, big_c] {
            planks.push(cyl(x + w / 2.0, y, ZD - 1.0, 0.5, 1.12, 10));
        }
        x += w;
    }
    let knots = vec![
        cyl(-7.4, 3.0, ZD - 0.25, 0.7, 1.0, 14),
        cyl(4.3, -4.2, ZD - 0.25, 0.6, 1.0, 14),
        cyl(1.4, 6.6, ZD - 0.25, 0.55, 1.0, 14),
    ];
    let notch = bx(-4.3, 4.3, -14.0, -10.3, ZD - 1.95, ZD + 2.0);
    parts.push(&(&union(&[vec![slab], planks].concat()) - &union(&knots)) - &notch);
    // ladder in the notch: its stiles stop level with the deck so that a base can stand over it
    let (sr, yl) = (cfg.pick(0.75, 0.85), -11.75);
    for sx in [-1.0, 1.0] {
        parts.push(rod(v(sx * 3.1, yl, z - 0.3), v(sx * 3.1, yl, ZD - 0.9), sr, 12));
        parts.push(sphere(sr, 12).translate(sx * 3.1, yl, ZD - 0.9));
        // lashed to the tie poles and the front beam
        for h in [z + 9.0, z + 20.5, ZD - 2.8] {
            let yb = if h > ZD - 5.0 { -big_c } else { leg(1.0, -1.0, h)[1] };
            parts.push(bx(sx * 3.1 - 0.7, sx * 3.1 + 0.7, yl - 0.4, yb, h - 0.7, h + 0.7));
            parts.push(defense_lashing(cfg, v(sx * 3.1, yl, h), v(0.0, 0.0, 1.0), sr - 0.05, 2));
        }
    }
    for i in 0..8 {
        let h = z + 2.6 + i as f64 * 3.35;
        parts.push(cyl_x(yl, h, cfg.pick(0.6, 0.7), -3.9, 3.9, 12));
    }
    // corner posts on the deck: tall at the back, short in front, with knee braces along the sides
    let q = 11.5;
    let hf = 12.5;
    for sx in [-1.0, 1.0] {
        parts.push(cyl(sx * q, q, ZD - 1.5, pr, ZBAR + 1.6 - ZD + 1.5, 16));
        parts.push(cone(sx * q, q, ZBAR + 1.6, pr, 0.5, 0.7, 16));
        parts.push(cyl(sx * q, -q, ZD - 1.5, pr, hf + 1.5, 16));
        parts.push(cone(sx * q, -q, ZD + hf, pr, 0.5, 0.7, 16));
        for [sy, hb, foot] in [[1.0, 11.0, 7.3], [-1.0, 7.0, 10.2]] {
            parts.push(rod(v(sx * 11.9, sy * q, ZD + hb), v(sx * 11.9, sy * foot, ZD - 0.5), 0.65, 12));
            // keep the turns inside the grid square: the outer sides are trimmed by the final clip
            parts.push(defense_lashing(cfg, v(sx * q, sy * q, ZD + hb), v(0.0, 0.0, 1.0), pr - 0.2, 3));
        }
    }
    // perch bar between the back posts, padded with wound leather under the eagle
    let (ex, big_yb) = (3.2, 10.7);
    parts.push(cyl_x(big_yb, ZBAR, 0.95, -12.6, 12.6, 16));
    for sx in [-1.0, 1.0] {
        parts.push(cross_lash(cfg, v(sx * q, (q + big_yb) / 2.0, ZBAR), v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), 0.72));
    }
    for i in 0..5 {
        parts.push(cyl_x(big_yb, ZBAR, 1.2, ex - 3.4 + i as f64 * 1.36, ex - 3.4 + i as f64 * 1.36 + 1.05, 20));
    }
    // knee braces under the bar
    for sx in [-1.0, 1.0] {
        parts.push(rod(v(sx * q, q, ZBAR - 6.0), v(sx * (q - 5.5), big_yb, ZBAR), 0.65, 12));
        parts.push(defense_lashing(cfg, v(sx * q, q, ZBAR - 6.0), v(0.0, 0.0, 1.0), pr - 0.2, 3));
    }
    parts.push(hooded_eagle(cfg).translate(ex, big_yb - 0.1, ZBAR));
    // they draw no random numbers, so everything else stays as it was
    parts.extend([tickler(cfg), giggler(cfg), ringer(cfg)].map(|o| sculpted(cfg, &o)));
    // felt wind screen between the back posts, clear of the deck so that the base edge passes under it
    let (yf, yb, z0, z1) = (11.05, 12.25, ZD + 4.6, ZD + 20.0);
    let mut screen = vec![bx(-q, q, yf, yb, z0, z1)];
    for h in [z0 + 0.4, z1 - 0.4] {
        screen.push(cyl_x((yf + yb) / 2.0, h, 0.9, -q, q, 14));
    }
    // rope ties over the top pole
    for k in -3..4 {
        screen.push(defense_lashing(cfg, v(k as f64 * 3.0, (yf + yb) / 2.0, z1 - 0.4), v(1.0, 0.0, 0.0), 0.68, 2));
    }
    let front = frame(v(0.0, yf, (z0 + z1) / 2.0 + 0.3), v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0));
    let back = frame(v(0.0, yb, (z0 + z1) / 2.0 + 0.3), v(-1.0, 0.0, 0.0), v(0.0, 0.0, 1.0));
    screen.extend([eagle_relief(cfg, &front, 13.0, None), horse_relief(cfg, &back, 12.0, Some(0.4))]);
    // stitched border
    for (f, h) in [(front, 0.35), (back, 0.35)] {
        let (o, u_, v_, n) = (f.o, f.u, f.v, f.n);
        for s in [-1.0, 1.0] {
            let c = o + v_ * s * 5.9 + n * (h / 2.0 - 0.05);
            screen.push(band(c - u_ * 9.4, c + u_ * 9.4, cfg.pick(0.7, 1.1), h + 0.1, n, 0.15));
            let c = o + u_ * s * 9.0 + n * (h / 2.0 - 0.05);
            screen.push(band(c - v_ * 5.9, c + v_ * 5.9, cfg.pick(0.7, 1.1), h + 0.1, n, 0.15));
        }
    }
    parts.push(union(&screen));
    // mast lashed to the bar: pole head with a horsehair tassel and two streamers
    let (mx, my, zm) = (-6.8, 9.2, ZBAR + 27.5);
    parts.push(cyl(mx, my, ZBAR - 4.0, 1.05, zm - ZBAR + 4.0, 14));
    parts.push(cone(mx, my, ZBAR - 5.0, 0.4, 1.05, 1.0, 14));
    parts.push(union(
        &(0..3)
            .map(|i| {
                hull(&[
                    cyl(mx, my, ZBAR + i as f64 * 1.05 - 1.5, 1.4, 0.75, 16),
                    cyl(mx, big_yb, ZBAR + i as f64 * 1.05 - 1.5, 1.15, 0.75, 16),
                ])
            })
            .collect::<Vec<_>>(),
    ));
    parts.push(pole_head(cfg, mx, my, zm, &mut rng));
    for h in [9.2, 13.3] {
        parts.push(cyl(mx, my, zm - h, 1.45, 1.0, 16));
    }
    // both fly over the eagle, clear of a figure
    parts.push(streamer(cfg, [mx, my, zm - 7.4], [1.0, 0.03, 0.0], 18.0, 2.3, 3.6, 0.9, 0.3));
    parts.push(streamer(cfg, [mx, my, zm - 11.4], [1.0, -0.06, 0.0], 12.5, 2.2, 1.6, 0.9, 2.6));
    // signal horn hung from the bar beside the eagle, tied back to the top pole of the screen
    let hc = v(8.6, 9.2, ZBAR - 8.4);
    let (horn, hp_, _) = signal_horn(cfg, hc, [1.0, 0.0, 0.0], 13.0, 1.75);
    let sr_ = cfg.pick(0.42, 0.58);
    parts.extend([horn, defense_lashing(cfg, v(hp_[hp_.len() - 1][0], big_yb, ZBAR), v(1.0, 0.0, 0.0), 0.8, 2)]);
    parts.push(path(
        cfg,
        &[hp_[hp_.len() - 1], hp_[hp_.len() - 1] + V3([0.0, -0.1, 1.0]), v(hp_[hp_.len() - 1][0], big_yb - 0.9, ZBAR - 0.2)],
        &vec![sr_; 3],
        10,
    ));
    parts.push(path(cfg, &[hp_[4], v(hp_[4][0], 11.4, z1 - 0.4)], &vec![sr_ + 0.2; 2], 10));
    // quiver on the left front post, in the deck corner
    let s2 = 0.5_f64.sqrt();
    parts.push(quiver(cfg, -14.75 * s2, -14.75 * s2, ZD - 0.1, 8.6, [0.0, 0.0, 0.0], 0.0));
    parts.push(defense_lashing(cfg, v(-(q + 14.75 * s2) / 2.0, -(q + 14.75 * s2) / 2.0, ZD + 6.0), v(0.0, 0.0, 1.0), 1.55, 2));
    // scouts' gear under the deck
    let gear = vec![
        saddle(cfg, -3.4, 3.6, z - cfg.pick(0.1, 0.45), 25.0, 0.95),
        bedroll(cfg, 4.6, 5.2, z - 0.15, 7.0, 1.5, 72.0),
        rope_coil(cfg, 4.6, -3.6, z - 0.15, 1.9, 3),
    ];
    parts.extend(gear.iter().cloned());
    let keep = union(
        &[
            gear,
            corners
                .iter()
                .copied()
                .map(|[sx, sy]| cyl(leg(sx, sy, z)[0], leg(sx, sy, z)[1], 0.0, 2.2, 8.0, 16))
                .collect::<Vec<_>>(),
            vec![bx(-4.6, 4.6, -13.0, -9.5, 0.0, 9.0)],
        ]
        .concat(),
    );
    let plate = grass_plate(cfg, hp, hp, &mut rng, &keep, 9, 2, &[[0.0, -5.0, 5.2, 4.2]], &[[-9.0, -3.0, -8.0, 7.0]]);
    let m = &union(&[vec![plate], parts].concat()) ^ &bx(-hp, hp, -hp, hp, 0.0, 300.0);
    Ok(Built { pieces: vec![("tower", m)], info: Vec::new() })
}

// ---------------------------------------------------------------- blind man's buff
/// Upper side of the perch bar, and of the top pole of the wind screen.
const BAR_TOP: f64 = ZBAR + 0.95;
const SCREEN_TOP: f64 = ZD + 20.5;

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// Jerboa on its hind legs, without head, arms and tail, about 5.5 mm to the shoulders. `feet` stands on the ground, `k`
/// carries the body; both face -y. `neck`: the middle of the head.
fn jerboa(cfg: &Cfg, feet: &Local, k: &Local, neck: V3) -> Vec<Op> {
    let mut o = vec![
        add(k.ell([0.0, 0.1, 2.7], [1.7, 1.75, 2.1]), 0.0),
        add(k.ell([0.0, -0.3, 4.2], [1.3, 1.25, 1.4]), 0.5),
        add(Cone(k.p(0.0, -0.3, 4.5), neck, 1.05, 1.0), 0.4),
    ];
    for s in [-1.0, 1.0] {
        // folded thigh, and the foot, as long as the body is wide
        o.push(add(k.ell([1.05 * s, 0.1, 1.7], [0.8, 1.35, 1.35]), 0.25));
        let (heel, ball) = (feet.p(0.6 * s, 0.7, 0.35), feet.p(0.7 * s, -1.7, 0.3));
        o.push(add(Cone(k.p(1.0 * s, 0.6, 1.2), heel, 0.7, 0.55), 0.25));
        o.push(add(Cone(heel, ball, 0.55, 0.5), 0.1));
        for t in cfg.choose(vec![-0.32, 0.0, 0.32], vec![0.0]) {
            let r = cfg.r_feature(0.3);
            o.push(add(Cone(ball, feet.p(0.7 * s + t, -2.4, 0.2), r, r), 0.05));
        }
    }
    o
}

/// Head round the origin of `h`, looking along -y. `shut`: eyes squeezed shut; `ears`: how far they lean out, in degrees.
fn jerboa_head(cfg: &Cfg, h: &Local, shut: bool, ears: f64) -> Vec<Op> {
    let mut o = vec![
        add(h.ell([0.0, 0.0, 0.0], [1.45, 1.5, 1.35]), 0.0),
        add(h.cone([0.0, -0.8, -0.35], [0.0, -2.0, -0.5], 0.95, 0.58), 0.3),
        add(h.sphere([0.0, -2.5, -0.35], 0.32), 0.06),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.5 * s, -1.65, -0.65], 0.55), 0.15)); // cheeks
        if shut {
            let lid: Vec<[f64; 3]> = linspace(-70.0, 70.0, 6)
                .map(|a: f64| {
                    let (n, c) = a.to_radians().sin_cos();
                    [s * (1.17 - 0.12 * n), -0.95 + 0.55 * n, 0.1 + 0.42 * c]
                })
                .collect();
            o.push(add(h.sphere([0.95 * s, -0.9, 0.2], 0.52), 0.08));
            o.push(sub(h.tube(&lid, &[cfg.pick(0.13, 0.2)]), 0.03));
        } else {
            o.push(add(h.sphere([0.98 * s, -0.92, 0.25], 0.58), 0.03));
            if !cfg.fdm {
                // catchlight
                o.push(sub(h.sphere([1.4 * s, -1.28, 0.52], 0.13), 0.02));
            }
        }
        // long spoon ears, hollow in front
        let r = rot(0.0, ears * s, 0.0);
        let mid = V3([0.75 * s, 0.35, 0.7]) + r * v(0.0, 0.0, 1.8);
        o.push(add(h.ell_r(mid.0, [0.8, cfg.pick(0.42, 0.58), 1.9], r), 0.12));
        if !cfg.fdm {
            let front = mid + r * v(0.0, -0.45, 0.15);
            o.push(sub(h.ell_r(front.0, [0.45, 0.24, 1.3], r), 0.05));
        }
    }
    // two long teeth
    o.push(add(h.cone([0.0, -2.1, -0.85], [0.0, -2.1, -1.35], cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.03));
    o
}

/// Short arm from the shoulder on side s to a paw, the elbow toward `pole`.
fn arm(cfg: &Cfg, k: &Local, s: f64, paw: V3, bones: (f64, f64), pole: V3) -> Vec<Op> {
    let shoulder = k.p(1.0 * s, -0.5, 4.5);
    let (elbow, wrist) = two_bone(shoulder, paw, bones.0, bones.1, pole);
    let r = cfg.r_haft(0.45);
    vec![add(Cone(shoulder, elbow, 0.62, r), 0.2), add(Cone(elbow, wrist, r, r), 0.1), add(Sphere(wrist, cfg.pick(0.55, 0.65)), 0.1)]
}

/// Tail through the points with a tuft at its end.
fn tail(cfg: &Cfg, pts: &[V3]) -> Vec<Op> {
    let n = pts.len();
    let (end, d) = (pts[n - 1], (pts[n - 1] - pts[n - 2]).unit());
    let r = cfg.pick(0.5, 0.62);
    let hint = if d[0].abs() < 0.9 { v(1.0, 0.0, 0.0) } else { v(0.0, 1.0, 0.0) };
    vec![
        add(crate::kits::sculpt::vine(pts, &[0.75, r, r, r]), 0.2),
        add(Ellipsoid(end, v(0.78, 0.78, 1.25), basis(d, hint)), 0.15),
    ]
}

/// Between the mast and the eagle, its back to it: the tail comes round in front and tickles the eagle under the beak. It
/// looks round with one paw on its lips.
fn tickler(cfg: &Cfg) -> Vec<Op> {
    let turn = rot(0.0, 0.0, -70.0);
    let (feet, k) = (Local::new(v(-2.55, 10.7, BAR_TOP - 0.05), turn, 1.0), Local::new(v(-2.6, 10.3, BAR_TOP), turn, 1.0));
    let h = Local::new(k.p(0.0, -0.4, 6.5), rot(0.0, 0.0, 22.0), 1.0);
    let mut o = jerboa(cfg, &feet, &k, h.c);
    o.extend(jerboa_head(cfg, &h, false, 14.0));
    o.extend(arm(cfg, &k, 1.0, h.p(0.15, -2.35, -1.45), (2.0, 2.0), v(0.3, -0.6, -1.0)));
    o.extend(arm(cfg, &k, -1.0, k.p(-0.5, -1.75, 3.0), (1.6, 1.6), k.dir(-1.0, 0.0, -0.3)));
    // the beak ends at (3.2, 5.65, 73.45)
    o.extend(tail(cfg, &[k.p(0.0, 1.4, 1.5), v(-0.3, 9.2, 67.5), v(0.0, 7.2, 68.2), v(1.4, 5.6, 70.2), v(2.6, 5.0, 72.0), v(3.0, 5.15, 72.85)]));
    o
}

/// Between the eagle and the right post, shaking with laughter: eyes shut, both paws on its mouth, a feather behind its ears.
fn giggler(cfg: &Cfg) -> Vec<Op> {
    let turn = rot(0.0, 0.0, -37.0);
    let (feet, k) = (Local::new(v(9.1, 10.7, BAR_TOP - 0.05), turn, 1.0), Local::new(v(9.1, 10.2, BAR_TOP), turn, 1.0));
    let h = Local::new(k.p(0.0, -0.5, 6.4), rot(0.0, 0.0, -28.0) * rot(-10.0, 0.0, 0.0), 1.0);
    let mut o = jerboa(cfg, &feet, &k, h.c);
    o.extend(jerboa_head(cfg, &h, true, 20.0));
    for s in [-1.0, 1.0] {
        o.extend(arm(cfg, &k, s, h.p(0.5 * s, -2.1, -1.2), (1.8, 1.8), k.dir(0.3 * s, 0.0, -1.0)));
    }
    // feather upright behind the ears, under the streamers: quill, vane and a notch in its edge
    let q = Local::new(h.p(0.0, 0.7, 0.6), rot(-4.0, 6.0, -28.0), 1.0);
    let quill = cfg.r_haft(0.4);
    o.push(add(q.cone([0.0, 0.0, 0.0], [0.0, 0.0, 4.6], quill, quill), 0.1));
    o.push(add(q.ell([0.0, 0.0, 3.4], [1.05, cfg.pick(0.36, 0.52), 2.1]), 0.1));
    if !cfg.fdm {
        for (s, z) in [(1.0, 3.0), (-1.0, 4.1)] {
            o.push(sub(q.cone([0.55 * s, 0.0, z], [1.4 * s, 0.0, z + 0.7], 0.12, 0.2), 0.03));
        }
    }
    // the tail stands up beside it, over the post
    o.extend(tail(cfg, &[k.p(0.0, 1.3, 1.6), v(10.9, 11.0, 67.9), v(11.4, 10.8, 70.0), v(11.0, 10.7, 72.4), v(11.2, 10.7, 74.2)]));
    o
}

/// On the top pole of the wind screen, stretched up to the eagle's jess, which ends at (0.65, 9.0, 62.6): pulls it with both
/// paws, the ears laid out flat with the effort.
fn ringer(cfg: &Cfg) -> Vec<Op> {
    let (feet, k) = (Local::new(v(0.65, 11.2, SCREEN_TOP - 0.1), M3::ID, 1.0), Local::new(v(0.65, 10.0, SCREEN_TOP), M3::ID, 1.0));
    let h = Local::new(k.p(0.0, -0.7, 6.4), rot(-20.0, 0.0, 0.0), 1.0);
    let mut o = jerboa(cfg, &feet, &k, h.c);
    o.extend(jerboa_head(cfg, &h, false, 72.0));
    for s in [-1.0, 1.0] {
        o.extend(arm(cfg, &k, s, v(0.65 + 0.4 * s, 8.95, 62.3), (3.2, 3.2), v(s, -0.6, 0.0)));
    }
    // the tail hangs down in front of the screen and rests on the felt
    o.extend(tail(cfg, &[k.p(0.0, 1.0, 1.3), v(2.6, 10.4, 52.9), v(3.7, 10.3, 51.4), v(3.9, 10.6, 49.0), v(3.6, 10.7, 47.2)]));
    o
}

fn ell(cfg: &Cfg, c: V3, r: V3, rot: [f64; 3], n: usize) -> Manifold {
    at(&sphere(1.0, cfg.seg(n)).scale(r[0], r[1], r[2]).rotate(rot[0], rot[1], rot[2]), c)
}

/// Smooth tube through pts with the given radii: hulls of consecutive spheres.
fn path(cfg: &Cfg, pts: &[V3], radii: &[f64], n: usize) -> Manifold {
    let b = pts.iter().copied().zip(radii.iter().copied()).map(|(p, r)| at(&sphere(r, cfg.seg(n)), p)).collect::<Vec<_>>();
    union(&b.windows(2).map(|w| (&w[0], &w[1])).map(|(p, q)| hull(&[p.clone(), q.clone()])).collect::<Vec<_>>())
}

/// Hunting eagle at rest, facing -Y, its feet round a bar along X through the origin; about 12 mm from the
/// bar to the crown. Leather hood with a seam and a feather knot, hooked beak, folded wings in three rows of
/// feathers, wedge tail behind the bar, feathered legs, toes and two jesses.
fn hooded_eagle(cfg: &Cfg) -> Manifold {
    let g = cfg.pick(0.0, 0.18);
    let mut p: Vec<Manifold> = Vec::new();
    // body leaning back over the bar, breast forward
    p.push(hull(&[
        ell(cfg, v(0.0, -0.9, 5.6), v(2.3, 2.0, 2.4), [0.0, 0.0, 0.0], 24),
        ell(cfg, v(0.0, 0.1, 3.2), v(1.8, 1.6, 1.6), [0.0, 0.0, 0.0], 24),
    ]));
    p.push(hull(&[
        ell(cfg, v(0.0, -0.8, 6.8), v(1.9, 1.7, 1.5), [0.0, 0.0, 0.0], 24),
        ell(cfg, v(0.0, -1.1, 8.6), v(1.45, 1.5, 1.2), [0.0, 0.0, 0.0], 24),
    ]));
    // breast feathers: short scales in staggered rows, on the front of the breast
    for (i, z) in [4.0, 5.1, 6.2, 7.2].into_iter().enumerate() {
        let n = 3 + i % 2;
        for k in 0..n {
            let x = (k as f64 - (n as f64 - 1.0) / 2.0) * 1.05;
            let y = -0.9 - 2.0 * (1.0 - (x / 2.3).powi(2) - f64::powi((z - 5.6) / 2.6, 2)).max(0.0).sqrt();
            p.push(ell(cfg, v(x, y + 0.12, z), v(0.5 + g, 0.36 + g, 0.72 + g), [-12.0, 0.0, 0.0], 12));
        }
    }
    // legs and feet
    for sx in [-1.0, 1.0] {
        let x = sx * 1.25;
        p.push(hull(&[
            ell(cfg, v(x, -0.4, 3.2), v(0.95, 1.05, 1.0), [0.0, 0.0, 0.0], 16),
            ell(cfg, v(x, -0.1, 1.3), v(0.6 + g, 0.65 + g, 0.5), [0.0, 0.0, 0.0], 16),
        ]));
        for dx in [-0.62, 0.0, 0.62] {
            p.push(path(
                cfg,
                &[v(x + dx * 0.4, -0.2, 1.35), v(x + dx, -1.15, 0.95), v(x + dx * 1.1, -1.5, 0.0)],
                &[0.42 + g / 2.0, 0.42 + g / 2.0, 0.34 + g],
                10,
            ));
        }
        // jess: a strap from the ankle, over the bar and down in front
        p.push(path(
            cfg,
            &[v(x + sx * 0.75, -0.3, 1.5), v(x + sx * 1.15, -1.55, 0.6), v(x + sx * 1.3, -1.6, -2.4)],
            &[0.4 + g / 2.0, 0.42 + g / 2.0, 0.42 + g / 2.0],
            10,
        ));
    }
    // folded wings: shoulder, coverts, long primaries crossing over the tail
    for sx in [-1.0, 1.0] {
        p.push(hull(&[
            ell(cfg, v(sx * 2.05, -0.7, 7.1), v(0.8, 1.35, 1.2), [0.0, 0.0, 0.0], 20),
            ell(cfg, v(sx * 1.75, 1.0, 3.2), v(0.75, 1.1, 1.6), [0.0, 0.0, 0.0], 20),
            ell(cfg, v(sx * 0.75, 1.55, -0.6), v(0.6, 0.55, 0.7), [0.0, 0.0, 0.0], 16),
        ]));
        for (row, (zt, n, l)) in [(7.2, 3, 1.0), (5.9, 4, 1.2), (4.2, 4, 1.7)].into_iter().enumerate() {
            for k in 0..n {
                let t = k as f64 / (n as f64 - 1.0);
                let y = -1.7 + 2.9 * t + 0.25 * row as f64;
                let x = 2.72 - 0.17 * row as f64 - 0.42 * t - (y - 1.0).max(0.0) * 0.4;
                p.push(ell(cfg, v(sx * x, y, zt - 0.55 * t), v(0.38 + g, 0.5 + g * 0.6, l), [14.0, 0.0, 0.0], 12));
            }
        }
        for k in 0..3 {
            p.push(path(
                cfg,
                &[
                    v(sx * (2.0 - 0.35 * k as f64), 1.5 + 0.12 * k as f64, 3.4),
                    v(sx * (1.05 - 0.3 * k as f64), 1.75, -0.9 - 0.9 * k as f64),
                ],
                &[0.55 + g / 2.0, 0.42 + g / 2.0],
                10,
            ));
        }
    }
    // back: scales between the wings, then the tail behind the bar, its feathers stepped like roof tiles
    for (i, z) in [7.6, 6.4, 5.2, 4.0].into_iter().enumerate() {
        let n = 3 - i % 2;
        for k in 0..n {
            p.push(ell(
                cfg,
                v(
                    (k as f64 - (n as f64 - 1.0) / 2.0) * 1.15,
                    0.95 + 0.17 * i as f64 - 0.12 * (k as f64 - (n as f64 - 1.0) / 2.0).abs(),
                    z,
                ),
                v(0.6 + g / 2.0, 0.42 + g, 0.95),
                [8.0, 0.0, 0.0],
                12,
            ));
        }
    }
    for k in [-2.0_f64, -1.0, 1.0, 2.0, 0.0] {
        p.push(band(
            v(k * 0.25, 1.35, 2.6),
            v(k * 0.8, 1.72 - 0.14 * k.abs(), -4.6 + 0.45 * k.abs()),
            1.05,
            cfg.pick(0.85, 1.25),
            v(0.1 * k, 1.0, 0.0),
            0.15,
        ));
    }
    // hooded head, set low on the shoulders: hood with flat eye panels, a stitched rim and a brow seam, a heavy
    // hooked beak, a small knot of feathers on the crown and the two braces that tie the hood
    p.push(hull(&[
        ell(cfg, v(0.0, -1.5, 9.8), v(1.5, 1.75, 1.3), [0.0, 0.0, 0.0], 24),
        ell(cfg, v(0.0, -2.1, 9.6), v(1.15, 1.6, 0.95), [0.0, 0.0, 0.0], 24),
    ]));
    p.push(ell(cfg, v(0.0, -1.35, 8.95), v(1.68, 1.8, 0.42 + g), [0.0, 0.0, 0.0], 24));
    for sx in [-1.0, 1.0] {
        p.push(ell(cfg, v(sx * 1.2, -1.95, 9.8), v(0.5, 0.95, 0.7), [0.0, 0.0, sx * 12.0], 18));
    }
    p.push(path(cfg, &[v(0.0, -3.1, 10.45), v(0.0, -2.2, 11.0), v(0.0, -1.0, 11.05), v(0.0, 0.1, 10.3)], &vec![0.36 + g; 4], 10));
    p.push(path(
        cfg,
        &[v(0.0, -3.2, 9.75), v(0.0, -4.3, 9.7), v(0.0, -4.95, 9.1), v(0.0, -4.95, 8.45)],
        &[0.85, 0.7, 0.5 + g / 2.0, 0.36 + g],
        16,
    ));
    p.push(cyl(0.0, -1.0, 10.8, 0.6, 0.65, 14));
    for t in [-0.3_f64, 0.3] {
        p.push(path(cfg, &[v(0.0, -1.0, 11.3), v(0.9 * t.sin(), -0.4, 12.3)], &[0.42, 0.4 + g / 2.0], 10));
    }
    for sx in [-1.0, 1.0] {
        p.push(path(cfg, &[v(sx * 0.6, 0.1, 9.0), v(sx * 0.95, 0.75, 8.0)], &[0.42 + g / 2.0, 0.42 + g / 2.0], 10));
    }
    union(&p)
}

/// Cloth streamer flying from p along the horizontal unit vector d for L mm, falling drop mm, w deep, with a
/// rippling path and a swallow tail.
fn streamer(cfg: &Cfg, p: [f64; 3], d: [f64; 3], l: f64, w: f64, drop: f64, amp: f64, phase: f64) -> Manifold {
    let (p, d) = (V3(p), V3(d));
    let s = v(-d[1], d[0], 0.0);
    let t = cfg.pick(0.85, 1.25);
    // the swallow tail starts at rib nf
    let (n, nf) = (20, 14.0);
    let pts = (0..n + 1)
        .map(|i| {
            p + d * l * i as f64 / n as f64 + s * amp * (phase + 2.4 * PI * i as f64 / n as f64).sin() * (i as f64 / 4.0).min(1.0)
                - v(0.0, 0.0, drop * (i as f64 / n as f64).powf(1.2))
        })
        .collect::<Vec<_>>();
    let rib = |i: i64, lo: f64, hi: f64| -> Vec<V3> {
        let e = pts[(i + 1).min(n) as usize] - pts[(i - 1).max(0) as usize];
        let mut nr = e.cross(v(0.0, 0.0, 1.0));
        nr = nr * (t / 2.0 / nr.len());
        {
            let mut list = Vec::new();
            for a in [-1.0, 1.0] {
                for z in [lo, hi] {
                    list.push(pts[i as usize] + nr * a + v(0.0, 0.0, z));
                }
            }
            list
        }
    };
    // upper and lower strip of the cloth at rib i
    let edges = |i: i64| -> [[f64; 2]; 2] {
        let k = w / 2.0 * (1.0 - 0.1 * i as f64 / n as f64);
        let f = ((i as f64 - nf) / (n as f64 - nf)).max(0.0);
        [
            [k - (k + 0.1) * (1.0 - f) - 0.95 * f + 0.6 * f, k + 0.6 * f],
            [-k - 0.6 * f, -k + (k + 0.1) * (1.0 - f) + 0.95 * f - 0.6 * f],
        ]
    };
    union(&{
        let mut list = Vec::new();
        for i in 0..n {
            for j in [0, 1] {
                list.push(hull_points(
                    &[
                        rib(i, edges(i)[j as usize][0], edges(i)[j as usize][1]),
                        rib(i + 1, edges(i + 1)[j as usize][0], edges(i + 1)[j as usize][1]),
                    ]
                    .concat(),
                ));
            }
        }
        list
    })
}

/// Curved signal horn hung upright at c (its middle), curving in the vertical plane that holds the unit
/// vector u: bell at the foot, mouthpiece at the head, two metal bands and a mouthpiece ball.
/// Returns (horn, axis points, radii), bell first.
fn signal_horn(cfg: &Cfg, c: V3, u: [f64; 3], l: f64, r1: f64) -> (Manifold, Vec<V3>, Vec<f64>) {
    let (c, u) = (c, V3(u));
    let (mut pts, mut rad) = (Vec::new(), Vec::new());
    for i in 0..15 {
        let t = i as f64 / 14.0;
        let bow = 2.3 * (1.0 - (2.0 * t - 1.0).powi(2)) - 1.1;
        pts.push(c + u * bow + v(0.0, 0.0, l * (t - 0.5)));
        rad.push(cfg.pick(0.5, 0.62).max(r1 * (1.0 - t).powf(0.8) * 0.92 + 0.42));
    }
    let m = path(cfg, &pts, &rad, 20);
    let mut ax = pts[0] - pts[1];
    ax = ax / ax.len();
    let (th, ph) = (ax[2].acos().to_degrees(), ax[1].atan2(ax[0]).to_degrees());
    // flat-cut bell with a rim and a bore
    let big = at(&cylinder(6.0, 5.0, 5.0, 24).rotate(0.0, th, ph), pts[0]);
    let m = &m - &big;
    let m = &m + &at(&cylinder(0.9, rad[0] + 0.05, rad[0] + 0.3, 28).rotate(0.0, th, ph), pts[0] - ax * 0.7);
    let mut m = &m - &at(&cylinder(2.2, 0.35, rad[0] - cfg.pick(0.6, 0.95), 24).rotate(0.0, th, ph), pts[0] - ax * 1.95);
    for i in [4, 9] {
        let d = pts[(i + 1) as usize] - pts[(i - 1) as usize];
        m = &m + &defense_lashing(cfg, pts[i as usize], d, rad[i as usize] - 0.1, 2);
    }
    let m = &m + &at(&sphere(rad[rad.len() - 1] + 0.3, 14), pts[pts.len() - 1]);
    (m, pts, rad)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    /// Each jerboa is one body inside the tile, stands on something, and touches the eagle only where it teases it.
    #[test]
    fn the_jerboas_tease_the_eagle() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let eagle = hooded_eagle(cfg).translate(3.2, 10.6, ZBAR);
            let bar = cyl_x(10.7, ZBAR, 0.95, -12.6, 12.6, 16);
            let pole = cyl_x(11.65, ZD + 19.6, 0.9, -11.5, 11.5, 14);
            let mast = cyl(-6.8, 9.2, ZBAR - 4.0, 1.05, 31.5, 14);
            let (horn, _, _) = signal_horn(cfg, v(8.6, 9.2, ZBAR - 8.4), [1.0, 0.0, 0.0], 13.0, 1.75);
            let zm = ZBAR + 27.5;
            let streamers = &streamer(cfg, [-6.8, 9.2, zm - 7.4], [1.0, 0.03, 0.0], 18.0, 2.3, 3.6, 0.9, 0.3)
                + &streamer(cfg, [-6.8, 9.2, zm - 11.4], [1.0, -0.06, 0.0], 12.5, 2.2, 1.6, 0.9, 2.6);
            let [tickler, giggler, ringer] = [tickler(cfg), giggler(cfg), ringer(cfg)].map(|o| sculpted(cfg, &o));
            for (name, m) in [("tickler", &tickler), ("giggler", &giggler), ("ringer", &ringer)] {
                m.status().unwrap();
                assert_eq!(m.decompose().iter().filter(|b| b.volume() > 0.01).count(), 1, "{name}, fdm {fdm}");
                let (b, e) = (bounds(m), G / 2.0 - 0.1);
                assert!(b[0] > -e && b[1] > 4.0 && b[3] < e && b[4] < e, "{name} {b:?}, fdm {fdm}");
            }
            for (name, a, b) in [
                ("tickler on the bar", &tickler, &bar),
                ("tuft under the beak", &tickler, &eagle),
                ("giggler on the bar", &giggler, &bar),
                ("ringer on the screen", &ringer, &pole),
                ("ringer at the jess", &ringer, &eagle),
            ] {
                assert!(!(a ^ b).is_empty(), "{name}, fdm {fdm}");
            }
            for (name, a, b) in [
                ("tickler and mast", &tickler, &mast),
                ("tickler and streamers", &tickler, &streamers),
                ("tickler and ringer", &tickler, &ringer),
                ("giggler and eagle", &giggler, &eagle),
                ("giggler and streamers", &giggler, &streamers),
                ("giggler and horn", &giggler, &horn),
                ("ringer and horn", &ringer, &horn),
                ("ringer and bar", &ringer, &bar),
            ] {
                assert!((a ^ b).is_empty(), "{name}, fdm {fdm}");
            }
        }
    }
}
