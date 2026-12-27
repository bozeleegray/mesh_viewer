//! Mountain Stone Town (#167): Mine Entrance (`mtn_mine_entrance`, #170).
//!
//! A timber-propped adit driven into a rock face, 2x2 squares. Two prints:
//!
//!     mine  - gravel yard plate and the craggy rock face across the back half (one SDF, with the
//!             spoil heap at the front-right corner); the adit cut into the rock with three timber
//!             sets (posts, caps and lagging boards) and a carved rune lintel stone over the mouth;
//!             a track of sleepers and flat-bottomed rails from the back of the adit to the front
//!             edge; a small winding headframe over a timber-collared shaft at the front-left, with
//!             a sheave wheel, rope, hanging kibble bucket and a hand windlass; a pick and an ore
//!             pile by the mouth
//!     cart  - a loose mine cart (tapered tub with iron bands, ore load, flanged wheels) that sits on
//!             the rails and can be pushed in and out of the adit
//!
//! Frame: front = -Y, x across the face, z up. The rock face stands at about y = 0.
use crate::geom::{rot, v, M3, V3};
use crate::kits::mountain::{gravel, rune_band};
use crate::kits::village::{arange, bx, cone, cyl, cyl_x, cyl_y, diff, hull, hull_points, rod, solid, union, G};
use crate::kits::village_terrain::crag;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Cuboid, Displace, Ellipsoid, Field};
use crate::{Built, Cfg, Manifold, Result};
use std::sync::Arc;

/// yard (ground) top
const ZG: f64 = 3.0;
/// adit / track center line
const XA: f64 = 8.0;
/// adit ceiling above the ground
const AH: f64 = 35.0;
/// adit half-width at the floor and at the ceiling
const AW0: f64 = 9.6;
/// shaft / headframe center
const HX: f64 = -14.5;
/// shaft half-width (inside the collar)
const SH: f64 = 4.2;
/// shaft / headframe center
const HY: f64 = -13.0;
/// back of the adit
const YB: f64 = 17.0;
/// adit half-width at the floor and at the ceiling
const AW1: f64 = 8.6;
/// timber set at the mouth (front face of the post)
const YM: f64 = -1.6;
/// sleeper top
const Z_SL: f64 = 3.9;
/// track gauge (rail centers)
const GA: f64 = 8.0;
/// headframe top
const ZT: f64 = 33.0;
/// windlass drum (axis along Y)
const DX: f64 = -3.0;
/// windlass drum (axis along Y)
const DZ: f64 = 9.0;
/// rail top
const Z_RAIL: f64 = 5.5;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed: i64 = 170;
    let mut rng = Rng::new(seed as u64);
    let base = ground_and_rock(cfg, seed);
    // adit cut and the shaft
    let shaft = bx(HX - SH, HX + SH, HY - SH, HY + SH, 0.9, ZG + 4.0);
    let base = diff(&base, &[adit_cut(), shaft, bx(HX - SH - 3.2, HX + SH + 3.2, HY - SH - 3.2, HY + SH + 3.2, ZG + 0.3, 30.0)]);
    // timbering: mouth set, two sets inside, lagging between them
    let (mut sets, mut caps) = (Vec::new(), Vec::new());
    for (k, y) in [YM, YM + 7.4, YM + 14.2].into_iter().enumerate() {
        let (s, zc) = timber_set(cfg, y, k == 0);
        sets.push(s);
        caps.push([y, zc]);
    }
    let lag = lagging(cfg, YM - 0.4, YB - 0.2, caps[1][1], &mut rng);
    let parts = [
        vec![base],
        sets,
        vec![
            lag,
            lintel_stone(cfg),
            track(cfg, &mut rng),
            shaft_collar(),
            headframe(cfg),
            windlass(cfg),
            pick(cfg, XA - AW0 - 3.0, -0.5),
            ore_pile(XA + AW0 + 2.4, -5.0, &mut Rng::new((seed + 3) as u64), 9.0, 2.6),
            lantern(cfg, XA - 3.5, YM + 0.2, caps[0][1] - 0.2),
        ],
    ]
    .concat();
    let mine = union(&parts);
    let cart = mine_cart(cfg, -13.0, &mut Rng::new((seed + 7) as u64));
    Ok(Built { pieces: vec![("mine", mine), ("cart", cart)], info: Vec::new() })
}

/// Spoil: tumbled angular rubble on a slumped heap.
fn spoil(seed: i64) -> impl Fn(V3) -> f64 + Clone + Send + Sync + 'static {
    let (n1, n2) = (Arc::new(Noise3::new(1.6, seed as u64)), Arc::new(Noise3::new(0.7, (seed + 1) as u64)));
    move |p: V3| 0.55 * n1.at(p) - 0.35 * n2.at(p).abs() + 0.15
}

/// Yard plate, rock face and spoil heap as one SDF mesh, clipped to the 2x2 footprint.
fn ground_and_rock(cfg: &Cfg, seed: i64) -> Manifold {
    let mut rng = Rng::new(seed as u64);
    let (crag_, grav, spoil_) = (crag(seed), gravel(cfg, seed + 10), spoil(seed + 20));
    let a = 2.1;
    let e = G - 0.6;
    let top = 50.0;
    // rock core, back half; solid backing behind the adit so its walls stay thick
    let mut ops = vec![
        add(Displace(Cuboid(v(0.0, 0.0, (ZG - 0.3) / 2.0), v(e + 1.0, e + 1.0, (ZG - 0.3) / 2.0), 0.0, M3::ID), grav, 0.5), 0.0),
        add(Cuboid(v(0.0, 0.0, 0.6), v(e + 1.0, e + 1.0, 0.6), 0.0, M3::ID), 0.0),
        add(Displace(Cuboid(v(0.0, 11.6, top / 2.0), v(e - 2.6, 10.6, top / 2.0), 2.0, M3::ID), crag_.clone(), a), 1.5),
        add(Cuboid(v(XA, 11.5, (AH + 6.0) / 2.0), v(AW0 + 3.0, 10.0, (AH + 6.0) / 2.0), 0.0, M3::ID), 0.0),
    ];
    // skyline crags
    for k in 0..5 {
        let x = -16.0 + k as f64 * 8.0 + rng.uniform(-2.0, 2.0);
        ops.push(add(
            Displace(
                Ellipsoid(
                    v(x, rng.uniform(9.0, 13.0), top - 1.0),
                    v(rng.uniform(5.0, 6.5), rng.uniform(5.5, 7.5), rng.uniform(5.0, 8.0)),
                    rot(rng.uniform(-12.0, 12.0), rng.uniform(-15.0, 15.0), 0.0),
                ),
                crag_.clone(),
                a,
            ),
            2.0,
        ));
    }
    // buttress of rock left of the mouth, stepping down to the yard
    ops.push(add(Displace(Ellipsoid(v(-12.0, 1.5, 14.0), v(11.0, 5.0, 16.0), M3::ID), crag_.clone(), a), 2.5));
    ops.push(add(Displace(Ellipsoid(v(20.0, 2.5, 18.0), v(3.5, 4.5, 18.0), M3::ID), crag_.clone(), a), 2.0));
    // boulders at the foot of the face
    for [c, r] in
        [[[-20.0, -1.5, 2.0], [3.0, 2.6, 3.4]], [[-3.5, -2.2, 2.0], [2.6, 2.0, 2.6]], [[19.5, -3.0, 2.2], [2.6, 2.4, 3.0]]]
    {
        ops.push(add(Displace(Ellipsoid(V3(c), V3(r), rot(0.0, 0.0, rng.uniform(-30.0, 30.0))), crag_.clone(), a), 1.0));
    }
    // spoil heap at the front-right corner: a long slumped tip with a lobe running off the front
    ops.push(add(Displace(Ellipsoid(v(19.8, -12.5, ZG - 1.0), v(4.8, 8.0, 8.5), rot(0.0, 0.0, 12.0)), spoil_.clone(), 0.8), 2.0));
    ops.push(add(Displace(Ellipsoid(v(19.8, -19.5, ZG - 1.5), v(4.4, 3.6, 5.0), M3::ID), spoil_, 0.8), 2.0));
    let m = solid(Field::from_ops(&ops, cfg.vox(0.3), 0.8));
    &m ^ &bx(-e, e, -e, e, 0.0, 200.0)
}

/// The adit: a trapezoid tunnel, slightly wider at the floor, from in front of the face to YB.
fn adit_cut() -> Manifold {
    hull(&[bx(XA - AW0, XA + AW0, -12.0, YB, ZG + 0.1, ZG + 0.2), bx(XA - AW1, XA + AW1, -12.0, YB, ZG + AH - 0.1, ZG + AH)])
}

/// Squared timber post, leaning in (bottom x0..x1, top xt0..xt1), with adze facets on resin.
fn post(cfg: &Cfg, x0: f64, x1: f64, xt0: f64, xt1: f64, y0: f64, y1: f64, z0: f64, z1: f64) -> Manifold {
    let mut p = hull(&[bx(x0, x1, y0, y1, z0, z0 + 0.01), bx(xt0, xt1, y0, y1, z1 - 0.01, z1)]);
    if !cfg.fdm {
        let xc = (x0 + x1 + xt0 + xt1) / 4.0;
        p = &p
            - &union(
                &arange(z0 + 4.0, z1 - 3.0, 7.3)
                    .into_iter()
                    .map(|z| bx(xc - 3.0, xc + 3.0, y0 - 0.25, y0 + 0.12, z, z + 0.25).rotate(0.0, 0.0, 0.0))
                    .collect::<Vec<_>>(),
            );
    }
    p
}

/// Two leaning posts, a cap beam let into the rock, and wedges; mouth=True adds sill blocks.
fn timber_set(cfg: &Cfg, y0: f64, mouth: bool) -> (Manifold, f64) {
    let t = if mouth { 2.3 } else { 2.0 };
    let y1 = y0 + t;
    let z1 = ZG + 31.0;
    let zc = z1 + (if mouth { 2.8 } else { 2.4 });
    let (hw0, hw1) = (AW0 - 0.6, AW1 - 0.5);
    let posts = vec![
        post(cfg, XA - hw0, XA - hw0 + t, XA - hw1, XA - hw1 + t, y0, y1, ZG - 0.3, z1),
        post(cfg, XA + hw0 - t, XA + hw0, XA + hw1 - t, XA + hw1, y0, y1, ZG - 0.3, z1),
    ];
    let mut cap = bx(XA - AW1 - 2.0, XA + AW1 + 2.0, y0 - 0.1, y1 + 0.1, z1, zc);
    // checks cut into the cap ends over the posts
    if !cfg.fdm {
        cap = &cap
            - &union(
                &[-1.0, 1.0]
                    .into_iter()
                    .map(|s| {
                        bx(XA + s * (hw1 - t / 2.0) - 0.2, XA + s * (hw1 - t / 2.0) + 0.2, y0 - 0.5, y0 + 0.2, z1 - 1.0, zc - 1.0)
                    })
                    .collect::<Vec<_>>(),
            );
    }
    let wedges = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            hull(&[
                bx(XA + s * hw1 - 0.5, XA + s * hw1 + 0.5, y0 + 0.3, y1 - 0.3, zc, zc + 0.01),
                bx(XA + s * hw1 - 0.3, XA + s * hw1 + 0.3, y0 + 0.3, y1 - 0.3, ZG + AH - 0.1, ZG + AH + 0.5),
            ])
        })
        .collect::<Vec<_>>();
    let mut out = [posts, vec![cap], wedges].concat();
    // footing blocks under the posts
    if mouth {
        for s in [-1.0, 1.0] {
            out.push(bx(XA + s * (hw0 - t / 2.0) - 2.0, XA + s * (hw0 - t / 2.0) + 2.0, y0 - 0.8, y1 + 0.8, ZG - 0.5, ZG + 1.2));
        }
    }
    (union(&out), zc)
}

/// Boards laid across the caps along the tunnel, packing the roof.
fn lagging(cfg: &Cfg, y0: f64, y1: f64, zc: f64, rng: &mut Rng) -> Manifold {
    let bw = 2.0;
    let mut out: Vec<Manifold> = Vec::new();
    for x in arange(XA - AW1 + 0.2, XA + AW1 - bw, bw + 0.35) {
        let th = cfg.fdm_min(rng.uniform(0.9, 1.3), 1.25);
        let (ya, yb) = (y0 - rng.uniform(0.0, 0.8), y1 + rng.uniform(0.0, 0.8));
        out.push(bx(x, x + bw, ya, yb, zc - 0.05, zc + th));
    }
    &union(&out) ^ &adit_cut()
}

/// Dressed stone set in the face over the mouth, with an incised chevron rune band.
fn lintel_stone(cfg: &Cfg) -> Manifold {
    let zs = ZG + AH + 1.0;
    let (x0, x1) = (XA - 9.5, XA + 9.5);
    let s = hull(&[bx(x0, x1, -1.0, 6.0, zs, zs + 5.0), bx(x0 + 0.6, x1 - 0.6, -1.8, 6.0, zs + 0.6, zs + 4.4)]);
    if cfg.fdm {
        return diff(
            &s,
            &arange(x0 + 1.6, x1 - 2.6, 3.0)
                .into_iter()
                .map(|x| bx(x, x + 1.6, -2.5, -1.2, zs + 1.4, zs + 3.6))
                .collect::<Vec<_>>(),
        );
    }
    diff(&s, &[rune_band(cfg, x0 + 1.0, x1 - 1.0, zs + 0.6, zs + 4.4, -1.8, 2.8)])
}

/// Flat-bottomed rail along Y: foot, web and head.
fn rail(cfg: &Cfg, x: f64, y0: f64, y1: f64, z0: f64) -> Manifold {
    let web = bx(x - cfg.fdm_min(0.3, 0.5), x + cfg.fdm_min(0.3, 0.5), y0, y1, z0 - 0.3, z0 + 1.2);
    let head = bx(x - 0.5, x + 0.5, y0, y1, z0 + 1.0, z0 + 1.6);
    if cfg.fdm {
        return union(&[web.clone(), head.clone()]);
    }
    union(&[bx(x - 0.8, x + 0.8, y0, y1, z0 - 0.3, z0 + 0.4), web, head])
}

fn track(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (y0, y1) = (-G + 0.7, YB - 0.6);
    let mut sleepers: Vec<Manifold> = Vec::new();
    for y in arange(y0 + 1.2, y1 - 1.0, 3.6) {
        let (dx, dy) = (rng.uniform(-0.4, 0.4), rng.uniform(-0.25, 0.25));
        let mut sl = bx(-6.2, 6.2, -0.95, 0.95, 1.5, Z_SL);
        if !cfg.fdm {
            sl = &sl - &bx(-7.0, 7.0, -0.1, 0.1, Z_SL - 0.25, Z_SL + 1.0);
        }
        sleepers.push(sl.rotate(0.0, 0.0, rng.uniform(-3.0, 3.0)).translate(XA + dx, y + dy, 0.0));
    }
    // ballast shoulder between the rails
    let ballast = bx(XA - 5.0, XA + 5.0, y0, y1, 1.5, ZG + 0.3);
    let rails = [-1.0, 1.0].into_iter().map(|s| rail(cfg, XA + s * GA / 2.0, y0, y1, Z_SL - 0.05)).collect::<Vec<_>>();
    // buffer beam at the face
    // end stop at the yard edge
    let stop = vec![
        bx(XA - 5.4, XA + 5.4, y1 - 2.0, y1, Z_SL - 0.05, Z_SL + 3.6),
        bx(XA - 5.4, XA + 5.4, y0, y0 + 1.6, Z_SL - 0.05, Z_SL + 2.2),
    ];
    union(&[sleepers, vec![ballast], rails, stop].concat())
}

/// Two courses of squared timbers round the shaft, laid log-cabin style with crossed ends.
fn shaft_collar() -> Manifold {
    let o = SH + 2.0;
    let mut out: Vec<Manifold> = Vec::new();
    for c in 0..2 {
        let z0 = ZG - 0.4 + c as f64 * 1.9;
        if c % 2 == 0 {
            for s in [-1.0, 1.0] {
                out.push(bx(HX - o - 0.8, HX + o + 0.8, HY + s * (SH + 1.0) - 1.0, HY + s * (SH + 1.0) + 1.0, z0, z0 + 2.0));
            }
        } else {
            for s in [-1.0, 1.0] {
                out.push(bx(HX + s * (SH + 1.0) - 1.0, HX + s * (SH + 1.0) + 1.0, HY - o - 0.8, HY + o + 0.8, z0, z0 + 2.0));
            }
        }
    }
    union(&out)
}

/// Four legs leaning in from the collar corners to a cap frame, girts and cross braces, back
/// stays to the windlass side, a sheave wheel on top, the rope down the shaft to a kibble bucket
/// and back over to the windlass drum.
fn headframe(cfg: &Cfg) -> Manifold {
    let rl = cfg.pick(0.85, 1.0);
    let zb = ZG + 3.4;
    let (b, t) = (SH + 1.0, 2.6);
    let legs = {
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            for sy in [-1.0, 1.0] {
                list.push(rod(v(HX + sx * b, HY + sy * b, zb - 0.6), v(HX + sx * t, HY + sy * t, ZT), rl, 16));
            }
        }
        list
    };
    // leg position at height z
    let at = |sx: f64, sy: f64, z: f64| -> [f64; 3] {
        let f = (z - zb) / (ZT - zb);
        let r = b + (t - b) * f;
        [HX + sx * r, HY + sy * r, z]
    };
    let rg = cfg.pick(0.7, 0.85);
    let mut girts: Vec<Manifold> = Vec::new();
    let zg = ZG + 17.0;
    for [sx, sy, ex, ey] in [[-1.0, -1.0, 1.0, -1.0], [-1.0, 1.0, 1.0, 1.0], [-1.0, -1.0, -1.0, 1.0], [1.0, -1.0, 1.0, 1.0]] {
        girts.push(rod(V3(at(sx, sy, zg)), V3(at(ex, ey, zg)), rg, 12));
    }
    // X-braces on the two sides facing along X (front and back faces left open for the bucket)
    for sy in [-1.0, 1.0] {
        girts.push(rod(V3(at(-1.0, sy, zb + 1.0)), V3(at(1.0, sy, zg)), rg, 12));
        girts.push(rod(V3(at(1.0, sy, zb + 1.0)), V3(at(-1.0, sy, zg)), rg, 12));
    }
    // cap frame: two beams along X carrying the sheave, two short cross beams
    let cw = cfg.pick(1.4, 1.5);
    let mut cap = [-1.0, 1.0]
        .into_iter()
        .map(|s| bx(HX - t - 1.6, HX + 7.5, HY + s * t - cw / 2.0, HY + s * t + cw / 2.0, ZT - 0.3, ZT + 1.8))
        .collect::<Vec<_>>();
    for x in [-t, t] {
        cap.push(bx(HX + x - cw / 2.0, HX + x + cw / 2.0, HY - t - 1.0, HY + t + 1.0, ZT - 0.3, ZT + 1.8));
    }
    // back stays from the cantilever end down toward the windlass
    let mut stays = [-1.0, 1.0]
        .into_iter()
        .map(|s| rod(v(HX + 7.0, HY + s * t, ZT + 0.5), v(DX - 3.6, HY + s * 4.4, ZG + 0.2), rl, 16))
        .collect::<Vec<_>>();
    // mudsills
    for s in [-1.0, 1.0] {
        stays.push(bx(DX - 5.2, DX - 2.0, HY + s * 4.4 - 1.2, HY + s * 4.4 + 1.2, ZG - 0.4, ZG + 1.2));
    }
    // sheave wheel (plane XZ, axle along Y) between the cap beams; the down-rope falls at x = HX
    let big_r = 3.4;
    let (sx_, sz) = (HX + big_r, ZT + 1.8 + big_r - 0.4);
    let rim_w = 1.0;
    let mut sheave = &cyl_y(sx_, sz, big_r, HY - rim_w / 2.0, HY + rim_w / 2.0, cfg.seg(48))
        - &cyl_y(sx_, sz, big_r - 1.0, HY - 2.0, HY + 2.0, cfg.seg(48));
    let groove = &cyl_y(sx_, sz, big_r + 0.01, HY - 0.2, HY + 0.2, cfg.seg(48))
        - &cyl_y(sx_, sz, big_r - 0.35, HY - 1.0, HY + 1.0, cfg.seg(48));
    if !cfg.fdm {
        sheave = &sheave - &groove;
    }
    let spokes = arange(0.0, 360.0, 60.0)
        .into_iter()
        .map(|x| x + 15.0)
        .map(|x| x.to_radians())
        .map(|a| rod(v(sx_, HY, sz), v(sx_ + (big_r - 0.6) * a.cos(), HY, sz + (big_r - 0.6) * a.sin()), cfg.r_haft(0.45), 10))
        .collect::<Vec<_>>();
    let hub = cyl_y(sx_, sz, 1.0, HY - 1.0, HY + 1.0, cfg.seg(24));
    let axle = cyl_y(sx_, sz, 0.6, HY - t - 0.6, HY + t + 0.6, cfg.seg(20));
    let bearings = [-1.0, 1.0]
        .into_iter()
        .map(|s| bx(sx_ - 1.1, sx_ + 1.1, HY + s * t - cw / 2.0, HY + s * t + cw / 2.0, ZT + 1.7, sz + 0.9))
        .collect::<Vec<_>>();
    let rr = cfg.r_haft(0.45);
    // rope: down the shaft from the sheave's west side, over the top and down to the drum
    let zk = ZG + 9.0;
    let rope =
        vec![rod(v(HX, HY, sz), v(HX, HY, zk + 6.8), rr, 10), rod(v(sx_, HY, sz + big_r - 0.3), v(DX, HY, DZ + 2.4), rr, 10)];
    // kibble: an iron-banded bucket with a bail, hanging over the shaft
    let kr = 2.2;
    let kib = cone(HX, HY, zk, kr - 0.3, kr, 4.5, cfg.seg(32));
    let kib = &kib - &cone(HX, HY, zk + 1.2, kr - 0.3 - cfg.fdm_min(0.6, 1.0), kr - cfg.fdm_min(0.6, 1.0), 4.0, cfg.seg(32));
    let kb = [zk + 0.3, zk + 3.6]
        .into_iter()
        .map(|z| cyl(HX, HY, z, kr + 0.15 - 0.3 * (z == zk + 0.3) as i64 as f64, cfg.fdm_min(0.6, 1.0), cfg.seg(32)))
        .collect::<Vec<_>>();
    let bail = vec![
        rod(v(HX - kr + 0.1, HY, zk + 4.4), v(HX, HY, zk + 7.0), rr, 10),
        rod(v(HX + kr - 0.1, HY, zk + 4.4), v(HX, HY, zk + 7.0), rr, 10),
    ];
    union(&[legs, girts, cap, stays, bearings, spokes, rope, kb, bail, vec![sheave, hub, axle, kib]].concat())
}

/// Hand windlass: two A-frame trestles, a drum with a rope wrap and a crank on the front end.
fn windlass(cfg: &Cfg) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    let rl = cfg.pick(0.75, 0.9);
    for s in [-1.0, 1.0] {
        let y = HY + s * 4.6;
        out.push(rod(v(DX - 2.6, y, ZG - 0.2), v(DX, y, DZ + 0.4), rl, 12));
        out.push(rod(v(DX + 2.6, y, ZG - 0.2), v(DX, y, DZ + 0.4), rl, 12));
        out.push(bx(DX - 3.4, DX + 3.4, y - 0.9, y + 0.9, ZG - 0.4, ZG + 1.0));
        out.push(bx(DX - 1.0, DX + 1.0, y - 0.8, y + 0.8, DZ - 1.0, DZ + 1.2));
    }
    let drum = cyl_y(DX, DZ, 1.9, HY - 3.6, HY + 3.6, cfg.seg(32));
    let fh = cfg.pick(0.4, 0.55);
    let flanges = [HY - 3.4, HY + 3.4].into_iter().map(|y| cyl_y(DX, DZ, 2.6, y - fh, y + fh, cfg.seg(32))).collect::<Vec<_>>();
    let wraps = if cfg.fdm {
        Vec::new()
    } else {
        arange(HY - 2.6, HY + 2.8, 0.7)
            .into_iter()
            .map(|y| cyl_y(DX, DZ, 2.15, y - 0.25, y + 0.25, cfg.seg(32)))
            .collect::<Vec<_>>()
    };
    let shaft = cyl_y(DX, DZ, 0.6, HY - 6.8, HY + 5.6, cfg.seg(16));
    let ra = cfg.pick(0.6, 0.6);
    let crank = vec![
        bx(DX - 0.6, DX + 0.6, HY - 6.8, HY - 6.0, DZ - 0.6, DZ + 4.0),
        cyl_y(DX, DZ + 3.6, ra, HY - 8.8, HY - 6.0, cfg.seg(16)),
    ];
    union(&[out, vec![drum, shaft], flanges, wraps, crank].concat())
}

/// A pick leaning against the rock face (haft from the ground up to the face, iron head).
fn pick(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let rh = cfg.r_haft(0.55);
    let (a, bt) = (v(x, y - 4.5, ZG + 0.2), v(x + 1.0, y - 0.3, ZG + 13.0));
    let haft = rod(a, bt, rh, 12);
    let head = rod(bt + V3([-3.2, 0.1, -0.6]), bt + V3([3.2, 0.1, -0.6]), cfg.pick(0.6, 0.65), 10);
    let eye = bx(bt[0] - 0.8, bt[0] + 0.8, bt[1] - 0.6, bt[1] + 0.8, bt[2] - 1.5, bt[2] + 0.4);
    union(&[haft, head, eye])
}

/// Small heap of ore lumps on the yard.
fn ore_pile(cx: f64, cy: f64, rng: &mut Rng, n: f64, spread: f64) -> Manifold {
    let zg = ZG;
    let mut out = Vec::new();
    for _ in 0..n as usize {
        let c =
            v(cx + rng.uniform(-spread, spread), cy + rng.uniform(-spread * 0.7, spread * 0.7), zg + 0.4 + rng.uniform(0.0, 1.4));
        let lump = (0..12).map(|_| c + v(1.1 * rng.normal(0.0, 1.0), rng.normal(0.0, 1.0), 0.8 * rng.normal(0.0, 1.0)));
        out.push(hull_points(&lump.map(|p| v(p[0], p[1], p[2].max(zg - 0.3))).collect::<Vec<_>>()));
    }
    union(&out)
}

/// Lantern hanging on a hook from the mouth cap beam.
fn lantern(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let ra = cfg.r_haft(0.45);
    let hook = rod(v(x, y, z), v(x, y, z - 2.5), ra, 10);
    let mut body = cyl(x, y, z - 6.0, 1.3, 3.0, cfg.seg(24));
    let roof = cone(x, y, z - 3.0, 1.6, 0.6, 0.8, cfg.seg(24));
    let base = cyl(x, y, z - 6.5, 1.5, 0.6, cfg.seg(24));
    if !cfg.fdm {
        body = &body
            - &union(&[
                bx(x - 2.0, x + 2.0, y - 0.35, y + 0.35, z - 5.6, z - 3.4),
                bx(x - 0.35, x + 0.35, y - 2.0, y + 2.0, z - 5.6, z - 3.4),
            ]);
        body = &body + &cyl(x, y, z - 6.0, 0.8, 3.0, cfg.seg(16));
    }
    union(&[hook, body, roof, base])
}

/// Mine cart sitting on the rails at y: tapered plank tub with iron straps and a rim band,
/// a heaped ore load, axle boxes and four flanged wheels.
fn mine_cart(cfg: &Cfg, y: f64, rng: &mut Rng) -> Manifold {
    // wheel radius
    let rw = 2.3;
    // axle height
    let zc = Z_RAIL + rw;
    // tub bottom
    let zb = zc + 1.2;
    // half-lengths / half-widths at bottom and top
    let (l0, l1, w0, w1, h) = (5.0, 6.4, 4.6, 6.0, 7.0);
    let tub =
        hull(&[bx(XA - w0, XA + w0, y - l0, y + l0, zb, zb + 0.01), bx(XA - w1, XA + w1, y - l1, y + l1, zb + h - 0.01, zb + h)]);
    let wt = cfg.fdm_min(1.1, 1.3);
    let inner = hull(&[
        bx(XA - w0 + wt, XA + w0 - wt, y - l0 + wt, y + l0 - wt, zb + 1.2, zb + 1.21),
        bx(XA - w1 + wt, XA + w1 - wt, y - l1 + wt, y + l1 - wt, zb + h + 0.5, zb + h + 0.51),
    ]);
    let tub = &tub - &inner;
    // iron rim band and corner straps
    let bp = cfg.pick(0.35, 0.4);
    let band = &bx(XA - w1 - bp, XA + w1 + bp, y - l1 - bp, y + l1 + bp, zb + h - 1.2, zb + h)
        - &bx(XA - w1 + wt, XA + w1 - wt, y - l1 + wt, y + l1 - wt, zb, zb + h + 1.0);
    let sp = cfg.pick(0.45, 0.6);
    let mut straps: Vec<Manifold> = Vec::new();
    for sx in [-1.0, 1.0] {
        for oy in [-l0 + 1.6, l0 - 1.6] {
            let ot = oy * l1 / l0;
            let xs = [w0, w1].into_iter().map(|w| [XA + sx * (w - 1.0), XA + sx * (w + sp)]).collect::<Vec<_>>();
            straps.push(
                &hull(&[
                    bx(
                        xs[0].into_iter().fold(f64::INFINITY, f64::min),
                        xs[0].into_iter().fold(f64::NEG_INFINITY, f64::max),
                        y + oy - 0.7,
                        y + oy + 0.7,
                        zb,
                        zb + 0.01,
                    ),
                    bx(
                        xs[1].into_iter().fold(f64::INFINITY, f64::min),
                        xs[1].into_iter().fold(f64::NEG_INFINITY, f64::max),
                        y + ot - 0.7,
                        y + ot + 0.7,
                        zb + h - 0.01,
                        zb + h,
                    ),
                ]) - &inner,
            );
        }
    }
    // heaped ore load
    let lumpy = Arc::new(Noise3::new(1.3, 17));
    let ore = move |p: V3| 0.45 * lumpy.at(p);
    let mut ops =
        vec![add(Displace(Cuboid(v(XA, y, zb + h - 2.0), v(w1 - 0.4, l1 - 0.4, 1.4), 0.0, M3::ID), ore.clone(), 0.5), 0.0)];
    for _ in 0..9 {
        let c =
            [XA + rng.uniform(-w1 + 2.2, w1 - 2.2), y + rng.uniform(-l1 + 2.4, l1 - 2.4), zb + h - 0.4 + rng.uniform(0.0, 1.0)];
        ops.push(add(
            Displace(
                Ellipsoid(
                    V3(c),
                    v(rng.uniform(1.4, 2.2), rng.uniform(1.4, 2.2), rng.uniform(1.0, 1.6)),
                    rot(0.0, 0.0, rng.uniform(0.0, 90.0)),
                ),
                ore.clone(),
                0.5,
            ),
            0.8,
        ));
    }
    let heap = solid(Field::from_ops(&ops, cfg.vox(0.18), 0.6));
    let load = union(&[
        &heap ^ &(&inner + &bx(XA - 20.0, XA + 20.0, y - 20.0, y + 20.0, zb + h - 0.2, zb + h + 6.0)),
        &inner ^ &bx(XA - 20.0, XA + 20.0, y - 20.0, y + 20.0, zb, zb + h - 1.6),
    ]);
    let load = &load ^ &bx(XA - w1 + wt - 0.2, XA + w1 - wt + 0.2, y - l1 + wt - 0.2, y + l1 - wt + 0.2, zb, zb + h + 3.5);
    // underframe: two longitudinal sills, axle boxes, axles and flanged wheels
    let mut under = [-1.0, 1.0]
        .into_iter()
        .map(|s| bx(XA + s * 3.0 - 0.9, XA + s * 3.0 + 0.9, y - l0 - 0.8, y + l0 + 0.8, zc + 0.2, zb + 0.1))
        .collect::<Vec<_>>();
    let mut wheels: Vec<Manifold> = Vec::new();
    for ay in [y - 3.0, y + 3.0] {
        under.push(cyl_x(ay, zc, cfg.pick(0.6, 0.7), XA - GA / 2.0 - 0.6, XA + GA / 2.0 + 0.6, cfg.seg(24)));
        for s in [-1.0, 1.0] {
            let xr = XA + s * GA / 2.0;
            let tread = cyl_x(ay, zc, rw, xr - 0.6, xr + 0.6, cfg.seg(40));
            let fw = cfg.pick(0.8, 1.15);
            let flange = cyl_x(
                ay,
                zc,
                rw + 0.6,
                (xr - s * 0.6).min(xr - s * (0.6 + fw)),
                (xr - s * 0.6).max(xr - s * (0.6 + fw)),
                cfg.seg(40),
            );
            let hub = cyl_x(ay, zc, 0.95, xr.min(xr + s * 1.2), xr.max(xr + s * 1.2), cfg.seg(24));
            wheels.extend([tread, flange, hub]);
            // axle box
            under.push(bx(XA + s * 3.0 - 0.9, XA + s * 3.0 + 0.9, ay - 1.0, ay + 1.0, zc - 0.6, zc + 0.4));
        }
    }
    // end headstocks across the sills, with couplings
    let mut cpl = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            bx(
                XA - 4.2,
                XA + 4.2,
                y + s * (l0 + 0.8) - 1.2 * (s > 0.0) as i64 as f64,
                y + s * (l0 + 0.8) + 1.2 * (s < 0.0) as i64 as f64,
                zc + 0.2,
                zb + 0.1,
            )
        })
        .collect::<Vec<_>>();
    cpl.extend([
        bx(XA - 1.1, XA + 1.1, y + l0 + 0.4, y + l0 + 2.0, zc + 0.2, zc + 1.8),
        bx(XA - 1.1, XA + 1.1, y - l0 - 2.0, y - l0 - 0.4, zc + 0.2, zc + 1.8),
    ]);
    union(&[vec![tub, band, load], straps, under, wheels, cpl].concat())
}
