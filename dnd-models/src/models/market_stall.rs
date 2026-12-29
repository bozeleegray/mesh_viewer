//! `market_stall` (2x1): the stallkeeper has left his hat on the stool and the dog on guard. The dog sleeps in the shade
//! under the counter, and a goat that has chewed through its rope stands with its forefeet on the counter and eats a bolt
//! of cloth. A crow on the pole of the canopy has an apple from the crate.
//! Counter with an open bay, crates of apples and loaves, scales, cloth, a cheese; two sloped trays of cabbages and
//! carrots in front; a 45-degree canopy with raised stripes, a patch and a scalloped valance; behind the counter a rail
//! with sausages, onions, a ham and a pan, and a barrel, a sack of grain and the stool.
use crate::geom::{M3, V3, v};
use crate::kits::desert::open_sack;
use crate::kits::village::{
    G, arange, at, bevel_plate, bx, chain, cone, cyl, cyl_x, cyl_y, diff, hull, place, prism, rod, sphere, union,
};
use crate::kits::village_walls::planks;
use crate::{Built, Cfg, Manifold, Result};

/// top of the ground plate
const Z0: f64 = 1.6;
/// top of the counter
const ZC: f64 = 13.8;
/// front and back posts
const YF: f64 = -9.0;
const YB: f64 = 9.0;
const XP: f64 = 21.5;
/// underside of the canopy at the front posts
const ZF: f64 = 28.0;
/// half the width of the canopy
const XS: f64 = 23.0;
/// rail for the hanging goods, between the back posts
const Z_RAIL: f64 = 35.0;
/// roller along the upper edge of the canopy: y, z and radius
const POLE: [f64; 3] = [9.3, 47.1, 1.1];
/// middle of the goat
const GX: f64 = 8.0;

/// Underside of the canopy, 45 degrees.
fn line(y: f64) -> f64 {
    ZF + (y - YF)
}

/// Ellipsoid with the semi-axes r at c.
fn egg(cfg: &Cfg, c: [f64; 3], r: [f64; 3]) -> Manifold {
    at(&sphere(1.0, cfg.seg(24)).scale(r[0], r[1], r[2]), V3(c))
}

/// Plank counter with an open bay for the dog; the top bridges it on a beam.
fn counter() -> Manifold {
    let front = planks(-20.0, 20.0, Z0, 13.0, -8.4, -3.4, true, 2.4, 0.3);
    let bay = hull(&[bx(-6.6, 4.2, -9.0, -3.0, 1.0, 9.0), bx(-4.8, 2.4, -9.0, -3.0, 9.0, 10.8)]);
    &(&front - &bay) + &bx(-20.6, 20.6, -8.9, -3.0, 13.0, ZC)
}

/// Dog asleep in the bay, curled up with its chin on its tail.
fn dog(cfg: &Cfg) -> Manifold {
    let c = [-1.2, -7.0];
    // `deg` round the curl from +X towards the back
    let curl = |deg: f64, z: f64| {
        let (s, k) = deg.to_radians().sin_cos();
        v(c[0] + 2.7 * k, c[1] + 1.8 * s, z)
    };
    let back = [215.0, 180.0, 140.0, 95.0, 50.0, 10.0].map(|a| curl(a, Z0 + 1.3));
    let head = v(c[0] + 1.2, c[1] - 2.5, Z0 + 1.7);
    let nose = v(c[0] - 0.9, c[1] - 2.7, Z0 + 1.15);
    let mut parts = vec![
        chain(&back, &[1.45, 1.6, 1.5, 1.45, 1.6, 1.45], cfg.seg(24)),
        egg(cfg, [c[0], c[1], Z0 + 0.5], [2.6, 1.8, 1.2]),
        chain(&[back[5], head], &[1.3, 1.1], cfg.seg(24)),
        chain(&[head, nose], &[0.9, 0.6], cfg.seg(20)),
        at(&sphere(cfg.pick(0.35, 0.5), cfg.seg(12)), nose + v(-0.45, 0.0, 0.25)),
        // tail, forward from the rump and under the chin
        chain(
            &[back[0], v(c[0] - 2.4, c[1] - 2.6, Z0 + 0.5), v(c[0] - 0.4, c[1] - 3.1, Z0 + 0.45)],
            &[0.8, 0.6, 0.55],
            cfg.seg(16),
        ),
        // thigh and forepaw
        egg(cfg, [c[0] - 2.4, c[1] - 0.6, Z0 + 0.9], [1.4, 1.2, 1.2]),
        chain(&[v(c[0] + 2.6, c[1] - 1.6, Z0 + 0.6), v(c[0] + 2.9, c[1] - 3.2, Z0 + 0.5)], &[0.7, 0.6], cfg.seg(16)),
    ];
    // ears hang down beside the head
    for s in [-1.0, 1.0] {
        let root = head + v(0.3, s * 0.75, 0.65);
        parts.push(chain(&[root, root + v(0.25, s * 0.45, -0.95)], &[cfg.pick(0.45, 0.55)], cfg.seg(12)));
    }
    union(&parts)
}

/// Goat behind the counter: hind feet on the ground, forefeet on the counter, a strip of cloth in its mouth.
/// Its rope is chewed off and trails over the ground.
fn goat(cfg: &Cfg) -> Manifold {
    let p = |x: f64, y: f64, z: f64| v(GX + x, y, z);
    let e = |c: [f64; 3], r: [f64; 3]| egg(cfg, [GX + c[0], c[1], c[2]], r);
    let poll = p(0.0, -3.7, 21.0);
    let neck = [p(0.0, -1.2, 17.0), p(0.0, -3.3, 20.5)];
    let along = |t: f64| neck[0] + (neck[1] - neck[0]) * t;
    let mut parts = vec![
        hull(&[e([0.0, 3.6, 10.4], [2.0, 2.6, 2.7]), e([0.0, -0.6, 15.8], [1.9, 2.3, 2.6])]),
        // the belly hangs
        e([0.0, 0.8, 12.0], [2.25, 2.6, 2.6]),
        chain(&neck, &[1.7, 1.15], cfg.seg(24)),
        hull(&[at(&sphere(1.2, cfg.seg(24)), poll), e([0.0, -6.0, 19.6], [0.75, 0.8, 0.8])]),
        chain(&[p(0.0, -5.5, 18.9), p(0.0, -5.0, 17.3)], &[0.55, cfg.pick(0.35, 0.5)], cfg.seg(12)),
        chain(&[p(0.0, 5.4, 11.8), p(0.0, 6.9, 13.8)], &[0.8, 0.5], cfg.seg(16)),
        // collar of rope
        rod(along(0.3), along(0.52), 1.8, cfg.seg(24)),
    ];
    for s in [-1.0, 1.0] {
        parts.push(chain(
            &[p(s * 1.3, 3.8, 9.4), p(s * 1.5, 6.2, 5.4), p(s * 1.5, 5.5, Z0 + 0.7)],
            &[1.4, 0.75, cfg.pick(0.62, 0.7)],
            cfg.seg(16),
        ));
        parts.push(cone(GX + s * 1.5, 5.4, Z0 - 0.1, 0.9, 0.75, 1.2, cfg.seg(16)));
        parts.push(chain(
            &[p(s * 1.3, -0.9, 15.2), p(s * 1.4, -3.7, 16.5), p(s * 1.4, -4.0, ZC + 0.7)],
            &[1.1, 0.7, cfg.pick(0.6, 0.7)],
            cfg.seg(16),
        ));
        parts.push(cone(GX + s * 1.4, -4.1, ZC - 0.1, 0.85, 0.72, 1.1, cfg.seg(16)));
        // ears droop sideways, horns sweep back
        parts.push(chain(&[p(s * 0.9, -3.4, 21.3), p(s * 2.7, -3.1, 20.6)], &[0.55, cfg.pick(0.4, 0.5)], cfg.seg(12)));
        parts.push(chain(
            &[p(s * 0.5, -3.4, 21.9), p(s * 0.7, -2.8, 23.3), p(s * 0.95, -1.6, 24.0), p(s * 1.15, -0.5, 23.6)],
            &[0.6, 0.55, 0.5, cfg.pick(0.35, 0.5)],
            cfg.seg(16),
        ));
        if !cfg.fdm {
            parts.push(at(&sphere(0.35, cfg.seg(12)), p(s * 1.0, -4.4, 20.9)));
        }
    }
    let r = cfg.r_haft(0.45);
    let trail = [
        p(1.6, -1.9, 18.0),
        p(2.2, -0.6, 15.6),
        p(2.6, 0.8, 12.0),
        p(2.9, 1.5, 6.0),
        p(3.3, 1.7, Z0 + 0.3),
        p(5.4, 3.6, Z0 + 0.3),
        p(7.8, 2.6, Z0 + 0.3),
        p(9.4, 4.0, Z0 + 0.3),
    ];
    parts.push(chain(&trail, &[r], cfg.seg(12)));
    // frayed end
    parts.extend(
        [[1.2, -0.2], [0.8, 0.9]].map(|d| chain(&[trail[7], trail[7] + v(d[0], d[1], 0.0)], &[r, r - 0.05], cfg.seg(12))),
    );
    union(&parts)
}

/// What is left of the rope, tied to the back post on the right.
fn rope_stub(cfg: &Cfg) -> Manifold {
    let r = cfg.r_haft(0.45);
    let (h, z) = (0.9 + 0.3, 12.0);
    let k = [[-h, -h], [h, -h], [h, h], [-h, h], [-h, -h]].map(|[x, y]| v(XP + x, YB + y, z));
    let end = [k[0], v(XP - 1.7, YB - 1.6, z - 1.6), v(XP - 1.6, YB - 1.6, z - 3.6)];
    union(&[chain(&k, &[r], cfg.seg(12)), chain(&end, &[r], cfg.seg(12))])
}

/// The bolt of cloth on its board. One end is in the goat's mouth, the other hangs over the front of the counter.
fn cloth(cfg: &Cfg) -> Vec<Manifold> {
    let (y, r) = (-6.9, 1.7);
    let z = ZC + r - 0.1;
    let mut parts = vec![cyl_x(y, z, r, GX - 4.0, GX + 4.0, cfg.seg(48)), cyl_x(y, z, 0.8, GX - 4.6, GX + 4.6, cfg.seg(24))];
    let t = cfg.pick(0.4, 0.55);
    // pulled up to a point in the mouth, a chewed scrap at each corner of it
    let row = |hw: f64, y: f64, z: f64| [-hw, hw].map(|x| at(&sphere(t, cfg.seg(12)), v(GX + x, y, z)));
    parts.push(hull(&[row(3.4, y + 0.3, z + r - 0.3), row(1.0, -6.3, 19.2)].concat()));
    parts.push(hull(&[row(1.0, -6.3, 19.2), row(1.3, -6.7, 18.3)].concat()));
    // down the front: a sheet against the counter, with folds and a hem
    let (x0, x1, zb) = (GX - 3.4, GX + 3.4, 5.4);
    parts.push(hull(&[bx(x0, x1, y - r + 0.05, y, z - 0.6, z), bx(x0, x1, -9.4, -8.6, ZC - 0.6, ZC + 0.4)]));
    parts.push(bx(x0, x1, -9.4, -8.3, zb, ZC));
    for (k, x) in arange(x0 + 0.6, x1, 1.4).into_iter().enumerate() {
        parts.push(cyl(x, -9.3, zb - if k % 2 == 0 { 0.5 } else { 0.0 }, 0.6, ZC - zb, cfg.seg(16)));
    }
    parts
}

/// Open crate on the counter, 7 x 4.4 mm; the filling reaches up to z = 15 inside.
fn goods_crate(cfg: &Cfg, cx: f64) -> Manifold {
    let cw = cfg.pick(0.6, 1.2);
    &planks(cx - 3.5, cx + 3.5, ZC - 0.1, 17.0, -8.0, -3.6, true, 2.0, 0.3)
        - &bx(cx - 3.5 + cw, cx + 3.5 - cw, -8.0 + cw, -3.6 - cw, 15.0, 18.0)
}

fn apple(cfg: &Cfg, c: V3) -> Manifold {
    at(&sphere(0.95, cfg.seg(16)), c)
}

/// Beam scales with an apple weighed against two weights.
fn scales(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let r = cfg.r_haft(0.45);
    let top = ZC + 5.4;
    let mut parts = vec![
        cone(x, y, ZC - 0.1, 1.5, 1.2, 0.9, cfg.seg(24)),
        cyl(x, y, ZC, cfg.pick(0.55, 0.65), 5.4, cfg.seg(16)),
        at(&sphere(0.8, cfg.seg(16)), v(x, y, top)),
        rod(v(x - 2.5, y, top - 0.6), v(x + 2.5, y, top + 0.6), r, cfg.seg(16)),
    ];
    // the pan with the apple is down on the counter, the other one is up
    for (s, zp) in [(-1.0, ZC - 0.1), (1.0, ZC + 1.6)] {
        let px = x + s * 2.4;
        parts.push(cone(px, y, zp, 0.8, 1.4, 0.8, cfg.seg(24)));
        parts.push(rod(v(px, y, zp + 0.5), v(px, y, top + s * 0.6), r, cfg.seg(12)));
    }
    parts.push(apple(cfg, v(x - 2.4, y - 0.7, ZC + 1.4)));
    parts.push(cyl(x + 2.4, y - 0.7, ZC + 2.2, 0.55, 1.0, cfg.seg(16)));
    union(&parts)
}

/// Round cheese with a wedge cut out; the wedge lies on top.
fn cheese(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let h = 2.0;
    let wedge = |r: f64, z0: f64, z1: f64| {
        let prof = [[0.0, 0.0], [r, -0.45 * r], [r, 0.45 * r]];
        hull(&prof.map(|[a, b]| bx(a, a + 0.01, b, b + 0.01, z0, z1)))
    };
    let wheel = &cyl(0.0, 0.0, -0.1, 2.3, h + 0.1, cfg.seg(48)) - &wedge(4.0, -1.0, h + 1.0).rotate(0.0, 0.0, -110.0);
    let piece = wedge(1.9, h - 0.1, h + 1.1).rotate(0.0, 0.0, 40.0).translate(-0.7, -0.3, 0.0);
    (&wheel + &piece).translate(x, y, ZC)
}

/// Sloped tray in front of the counter from x0 to x1; returns it with the point on its filling at (u, w), u along x from
/// x0 and w up the slope from the front.
fn tray(cfg: &Cfg, x0: f64, x1: f64) -> (Manifold, impl Fn(f64, f64) -> V3 + use<>) {
    let (ya, yb, za, zb) = (-11.6, -8.3, 4.6, 7.0);
    let w = cfg.pick(0.6, 1.0);
    let body = prism(&[[ya, Z0 - 0.1], [yb, Z0 - 0.1], [yb, zb], [ya, za]], x0, x1);
    let slope = (zb - za) / (yb - ya);
    let low = |y: f64| za + (y - ya) * slope - 0.9;
    let room = prism(&[[ya + w, low(ya + w)], [yb - w, low(yb - w)], [yb - w, 9.0], [ya + w, 9.0]], x0 + w, x1 - w);
    let slats =
        arange(Z0 + 1.2, za - 0.6, 1.2).into_iter().map(|z| bx(x0 - 1.0, x1 + 1.0, ya - 1.0, ya + 0.25, z - 0.17, z + 0.17));
    let m = diff(&body, &[vec![room], slats.collect()].concat());
    (m, move |u, y| v(x0 + u, ya + y, za + y * slope - 0.9))
}

/// Cabbage: a head in four outer leaves.
fn cabbage(cfg: &Cfg, c: V3, r: f64, turn: f64) -> Manifold {
    let leaf = |k: usize| {
        egg(cfg, [r * 0.42, 0.0, -0.1 * r], [r * 0.62, r * 0.85, r * 0.9]).rotate(0.0, -14.0, turn + 90.0 * k as f64)
    };
    let mut parts: Vec<Manifold> = (0..4).map(leaf).collect();
    parts.push(egg(cfg, [0.0, 0.0, 0.25 * r], [r * 0.75; 3]));
    at(&union(&parts), c)
}

/// The trays with their vegetables.
fn trays(cfg: &Cfg) -> Vec<Manifold> {
    let (left, l) = tray(cfg, -19.4, -13.2);
    let (right, r) = tray(cfg, -12.9, -7.0);
    let mut parts = vec![left, right];
    for (k, (u, y)) in [(1.6, 1.1), (4.5, 1.1), (3.1, 2.4)].into_iter().enumerate() {
        parts.push(cabbage(cfg, l(u, y) + v(0.0, 0.0, 0.6), 1.25, 25.0 + 40.0 * k as f64));
    }
    // carrots side by side, the tops up the slope
    for k in 0..4 {
        let u = 1.2 + 1.17 * k as f64;
        let (tip, top) = (r(u, 0.8) + v(0.0, 0.0, 0.35), r(u, 2.5) + v(0.0, 0.0, 0.6));
        parts.push(chain(&[tip, top], &[cfg.pick(0.35, 0.5), 0.65], cfg.seg(16)));
        parts.push(chain(&[top, top + v(0.15, 0.6, 1.3)], &[cfg.pick(0.4, 0.5), 0.55], cfg.seg(12)));
    }
    parts
}

/// The slate on the front of the counter: an apple, and its price in coins.
fn slate(cfg: &Cfg) -> Manifold {
    let (x0, x1, z0, z1) = (13.2, 19.2, 6.0, 10.6);
    let rim = cfg.pick(0.6, 1.0);
    let board = &bx(x0, x1, -9.3, -8.3, z0, z1) - &bx(x0 + rim, x1 - rim, -10.0, -8.9, z0 + rim, z1 - rim);
    let disc = |x: f64, z: f64, r: f64| cyl_y(x, z, r, -9.3, -8.5, cfg.seg(24));
    let zm = (z0 + z1) / 2.0;
    union(&[board, disc(14.9, zm, 0.8), disc(17.4, zm + 0.75, 0.55), disc(17.4, zm - 0.75, 0.55)])
}

/// Rail between the back posts with the goods that hang from it.
fn hanging(cfg: &Cfg) -> Vec<Manifold> {
    let (y, z) = (YB, Z_RAIL);
    let r = cfg.r_haft(0.45);
    let mut parts = vec![
        cyl_x(y, z, 0.8, -XP, XP, cfg.seg(24)),
        // tied up to the canopy in the middle
        rod(v(0.0, y, z), v(0.0, y, line(y) + 0.6), 0.6, cfg.seg(16)),
    ];
    // sausages in two loops over the rail
    for x in [-17.0, -13.4] {
        for (s, n) in [(-1.0, 4), (1.0, 3)] {
            let pts: Vec<V3> = (0..=n).map(|k| v(x + s * (0.2 + 0.25 * k as f64), y - 0.1, z - 2.2 * k as f64)).collect();
            for w in pts.windows(2) {
                let c = (w[0] + w[1]) * 0.5;
                parts.push(egg(cfg, c.0, [0.8, 0.8, 1.35]));
            }
        }
    }
    // braid of onions
    parts.push(rod(v(-7.4, y, z), v(-7.4, y, z - 9.0), r, cfg.seg(12)));
    for k in 0..4 {
        let zk = z - 2.4 - 1.9 * k as f64;
        for a in [0.0, 120.0, 240.0] {
            let (s, c) = (a + 50.0 * k as f64).to_radians().sin_cos();
            parts.push(egg(cfg, [-7.4 + 0.95 * c, y + 0.95 * s, zk], [1.0, 1.0, 0.9]));
        }
    }
    // ham: shank up
    parts.push(rod(v(6.0, y, z), v(6.0, y, z - 2.6), r, cfg.seg(12)));
    parts.push(chain(&[v(6.0, y, z - 2.2), v(6.0, y, z - 3.6), v(6.3, y, z - 6.4)], &[0.75, 0.8, 2.0], cfg.seg(24)));
    // pan, its bottom to the front
    parts.push(rod(v(14.0, y, z), v(14.0, y, z - 4.4), cfg.pick(0.5, 0.6), cfg.seg(16)));
    parts.push(cyl_y(14.0, z - 6.6, 2.6, y - 0.7, y + 0.7, cfg.seg(40)));
    parts
}

/// Behind the counter on the left: barrel with the stallkeeper's supper, sack of grain, stool with his hat.
fn behind(cfg: &Cfg) -> Vec<Manifold> {
    let z = Z0 - 0.1;
    let (ax, ay) = (-17.0, 4.0);
    let mut parts = vec![cone(ax, ay, z, 2.5, 3.0, 4.6, cfg.seg(40)), cone(ax, ay, z + 4.59, 3.0, 2.5, 4.6, cfg.seg(40))];
    for (dz, r) in [(1.2, 2.63), (3.4, 2.87), (5.1, 2.94), (7.3, 2.7)] {
        parts.push(cyl(ax, ay, z + dz, r + cfg.pick(0.25, 0.3), 0.9, cfg.seg(40)));
    }
    let zt = z + 9.1;
    parts.push(egg(cfg, [ax - 0.6, ay + 0.7, zt + 0.5], [1.5, 0.95, 0.9]));
    let mug = [ax + 1.0, ay - 1.1];
    parts.push(cone(mug[0], mug[1], zt, 0.95, 0.85, 1.9, cfg.seg(20)));
    parts.push(chain(
        &[v(mug[0] + 0.7, mug[1], zt + 1.5), v(mug[0] + 1.45, mug[1], zt + 1.3), v(mug[0] + 0.7, mug[1], zt + 0.5)],
        &[cfg.pick(0.35, 0.5)],
        cfg.seg(12),
    ));
    parts.push(open_sack(cfg, -10.4, 6.6, z, 2.5, 5.6));
    // stool
    let (sx, sy, zs) = (-4.0, 2.8, 8.6);
    parts.push(cyl(sx, sy, zs - 1.2, 2.7, 1.2, cfg.seg(32)));
    for a in [90.0_f64, 210.0, 330.0] {
        let (s, c) = a.to_radians().sin_cos();
        parts.push(rod(
            v(sx + 1.4 * c, sy + 1.4 * s, zs - 0.5),
            v(sx + 2.4 * c, sy + 2.4 * s, z),
            cfg.pick(0.55, 0.65),
            cfg.seg(16),
        ));
    }
    // hat: brim, crown, band
    parts.push(cyl(sx, sy, zs - 0.1, 2.5, cfg.pick(0.7, 1.0), cfg.seg(32)));
    parts.push(cyl(sx, sy, zs, 1.65, 1.5, cfg.seg(32)));
    parts.push(egg(cfg, [sx, sy, zs + 1.3], [1.45, 1.45, 1.5]));
    parts
}

/// 45-degree canopy: slab, raised stripes, patch, scalloped valance, and the pole along its upper edge.
fn canopy(cfg: &Cfg) -> Vec<Manifold> {
    let tv = cfg.fdm_min(1.2, 1.5) * 2.0_f64.sqrt();
    let (ya, yb) = (YF - 2.2, YB + 1.0);
    // parallelogram section: both end faces perpendicular to the slope, so no 45-degree knife edges
    // point on the end face through (y, line(y)), dz above the underside
    let end = |y: f64, dz: f64| [y - dz / 2.0, line(y - dz / 2.0) + dz];
    let mut parts = vec![prism(&[[ya, line(ya)], [yb, line(yb)], end(yb, tv), end(ya, tv)], -XS, XS)];
    parts.extend(
        arange(-XS, XS - 1.0, 6.0)
            .into_iter()
            .map(|x| prism(&[end(ya, tv - 0.1), end(yb, tv - 0.1), end(yb, tv + 0.35), end(ya, tv + 0.35)], x, x + 3.0)),
    );
    let val = bx(-XS, XS, ya - cfg.fdm_min(0.6, 1.1), ya + 0.1, line(ya) - 3.0, line(ya) + 0.6);
    let scallops = arange(-XS + 3.0, XS, 6.0)
        .into_iter()
        .map(|x| cyl_y(x, line(ya) - 3.0, 1.5, ya - 2.0, ya + 1.0, cfg.seg(48)))
        .collect::<Vec<_>>();
    parts.push(diff(&val, &scallops));
    let [py, pz, pr] = POLE;
    parts.push(cyl_x(py, pz, pr, -XS - 0.6, XS + 0.6, cfg.seg(32)));
    // patch, sewn on with big stitches: x along the stall, y up the slope, z off the cloth
    let (hx, hy) = (3.0, 2.4);
    let mut patch = vec![bx(-hx, hx, -hy, hy, -0.4, cfg.pick(0.6, 0.8))];
    if !cfg.fdm {
        for t in [-0.6, 0.0, 0.6] {
            for s in [-1.0, 1.0] {
                patch.push(rod(v(t * hx, s * (hy - 0.6), 0.55), v(t * hx, s * (hy + 0.7), 0.2), 0.32, 12));
                patch.push(rod(v(s * (hx - 0.6), t * hy, 0.55), v(s * (hx + 0.7), t * hy, 0.2), 0.32, 12));
            }
        }
    }
    let c = 0.5_f64.sqrt();
    let on_top = M3([v(1.0, 0.0, 0.0), v(0.0, c, c), v(0.0, -c, c)]);
    let [oy, oz] = end(-1.0, tv);
    parts.push(place(&union(&patch).rotate(0.0, 0.0, 11.0), on_top, v(9.5, oy, oz)));
    parts
}

/// Crow on the pole, facing the front, with an apple in its beak.
fn crow(cfg: &Cfg, x: f64) -> Manifold {
    let [y, z, r] = POLE;
    let o = v(x, y, z + r);
    let p = |a: f64, b: f64, c: f64| o + v(a, b, c);
    let head = p(0.0, -1.9, 3.7);
    let mut parts = vec![
        hull(&[at(&sphere(1.3, cfg.seg(24)), p(0.0, -0.6, 2.0)), at(&sphere(0.8, cfg.seg(24)), p(0.0, 1.6, 1.3))]),
        chain(&[p(0.0, -0.9, 2.4), head], &[1.15, 1.0], cfg.seg(24)),
        // beak, closed on the apple
        chain(&[head + v(0.0, -0.6, -0.1), head + v(0.0, -2.0, -0.4)], &[0.6, cfg.pick(0.35, 0.5)], cfg.seg(16)),
        apple(cfg, head + v(0.0, -2.6, -0.7)),
        // tail
        hull(&[
            at(&sphere(0.6, cfg.seg(16)), p(0.0, 1.6, 1.4)),
            egg(cfg, p(-0.6, 3.1, 0.7).0, [0.5, 0.5, cfg.pick(0.4, 0.55)]),
            egg(cfg, p(0.6, 3.1, 0.7).0, [0.5, 0.5, cfg.pick(0.4, 0.55)]),
        ]),
    ];
    for s in [-1.0, 1.0] {
        // folded wing and foot
        parts.push(hull(&[
            egg(cfg, p(s * 1.05, -0.8, 2.3).0, [0.5, 0.8, 0.9]),
            egg(cfg, p(s * 0.7, 2.4, 1.3).0, [0.45, 0.6, 0.45]),
        ]));
        parts.push(rod(p(s * 0.55, -0.1, 1.2), p(s * 0.6, -0.2, -0.3), cfg.r_haft(0.45), cfg.seg(12)));
    }
    union(&parts)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (sx, sy) = (2.0 * G - 1.8, G - 1.8);
    let base = bevel_plate(-sx / 2.0, sx / 2.0, -sy / 2.0, sy / 2.0, Z0, 0.6);
    let joints = arange(-sx / 2.0 + 3.0, sx / 2.0, 3.2).into_iter().map(|x| bx(x - 0.18, x + 0.18, -sy, sy, 1.3, 2.0));
    let base = diff(&base, &joints.collect::<Vec<_>>());
    let p = 0.9;
    let post = |x: f64, y: f64| bx(x - p, x + p, y - p, y + p, Z0 - 0.1, line(y) + 0.5);
    let mut parts = vec![base, counter(), post(-XP, YF), post(XP, YF), post(-XP, YB), post(XP, YB)];
    // apples, one of them gone; loaves
    parts.extend([goods_crate(cfg, -16.2), goods_crate(cfg, -8.4)]);
    for a in [-1.9, 0.0, 1.9] {
        for b in [-0.9, 0.9] {
            if (a, b) != (1.9, -0.9) {
                parts.push(apple(cfg, v(-16.2 + a, -5.8 + b, 15.8)));
            }
        }
    }
    for a in [-1.9, 0.0, 1.9] {
        parts.push(egg(cfg, [-8.4 + a, -5.8, 15.9], [0.95, 1.6, 1.1]));
    }
    parts.extend([scales(cfg, -0.6, -5.8), cheese(cfg, 17.4, -5.9), slate(cfg)]);
    parts.extend(cloth(cfg));
    parts.extend(trays(cfg));
    parts.extend([dog(cfg), goat(cfg), rope_stub(cfg)]);
    parts.extend(hanging(cfg));
    parts.extend(behind(cfg));
    parts.extend(canopy(cfg));
    parts.push(crow(cfg, -11.0));
    Ok(Built { pieces: vec![("stall", union(&parts))], info: Vec::new() })
}
