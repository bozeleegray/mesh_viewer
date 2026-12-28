//! Toll bridge, 3x1 squares (76.2 x 25.4 mm). West: half-timber toll hut (door onto the deck, hatch
//! window with a counter, north and west windows, toll board; inside a stool, a strongbox, a wall bench, a
//! water barrel and a lantern on a peg) on a fieldstone abutment. Middle: plank
//! deck on four stringers across a 28.8 mm clear span (bents on both banks; clear height under the
//! stringers 6.6 mm). East: trestle bent and a cleated plank ramp down to the ground. Handrails both
//! sides with posts 13.5 mm apart or more, so a 25 mm base fits between them under the rails. Lift
//! barrier across the deck by the hut door. Two pieces: bridge and roof (the hut roof).
use crate::geom::{M3, linspace, v};
use crate::kits::rustic_village::{ell, wall};
use crate::kits::village::{Opening, T, arange, at, bx, cone, cyl, diff, hull, on_face, prism_on, rod, sphere, union};
use crate::kits::village_walls::{floorboards, gable_roof, stone_texture};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const G: f64 = 25.4;
/// footprint -38.1 .. 38.1
const XA: f64 = -1.5 * G;
/// footprint -38.1 .. 38.1
const XB: f64 = 1.5 * G;
/// footprint half-width 12.7
const YH: f64 = 0.5 * G;
/// deck top (and hut floor) above the table
const ZD: f64 = 10.0;
/// clear span between the bents: 28.8 mm for a 25.4 mm stream piece
const SPAN_X0: f64 = -7.9;
/// clear span between the bents: 28.8 mm for a 25.4 mm stream piece
const SPAN_X1: f64 = 20.9;
const XZ: M3 = M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]);

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 164;
    let mut rng = Rng::new(seed as u64);
    // toll hut: walls in hut-local coordinates (z = 0 at the abutment top), centred at xh
    // roof overhang: 2.0 at the gables (to x = -38.1), 1.7 at the eaves (to y = +-12.7)
    let (w, d) = (22.0, 22.0);
    // 25.1
    let xh = XA + 2.0 + w / 2.0;
    let hw = 35.0;
    let zp = 5.0;
    let mut hut = vec![
        on_face(
            &wall(
                cfg,
                "front",
                w,
                hw,
                zp,
                &[Opening { kind: "window", u: -3.0, z0: 12.5, w: 8.0, h: 8.0, ..Default::default() }],
                &mut rng,
            ),
            "front",
            w,
            d,
        ),
        on_face(
            &wall(
                cfg,
                "back",
                w,
                hw,
                zp,
                &[Opening { kind: "window", u: 3.0, z0: 14.0, w: 8.0, h: 9.0, ..Default::default() }],
                &mut rng,
            ),
            "back",
            w,
            d,
        ),
        on_face(
            &wall(
                cfg,
                "left",
                d,
                hw,
                zp,
                &[Opening { kind: "window", u: 0.0, z0: 15.0, w: 7.0, h: 8.0, ..Default::default() }],
                &mut rng,
            ),
            "left",
            w,
            d,
        ),
        on_face(
            &wall(
                cfg,
                "right",
                d,
                hw,
                zp,
                &[Opening { kind: "door", u: 0.0, z0: 0.0, w: 10.0, h: 30.5, ..Default::default() }],
                &mut rng,
            ),
            "right",
            w,
            d,
        ),
    ];
    // door leaf swung inward against the north jamb
    let leaf_t = cfg.pick(1.0, 1.3);
    hut.push(diff(
        &bx(w / 2.0 - T - 10.0, w / 2.0 - T, 5.0, 5.0 + leaf_t, 0.3, 30.2),
        &arange(w / 2.0 - T - 10.0 + 2.5, w / 2.0 - T, 2.5)
            .into_iter()
            .map(|x| bx(x - 0.17, x + 0.17, 5.0 - 0.1, 5.0 + 0.3, 0.2, 30.4))
            .collect::<Vec<_>>(),
    ));
    hut.push(union(
        &[4.0, 25.0]
            .into_iter()
            .map(|z| {
                bx(
                    w / 2.0 - T - 9.6,
                    w / 2.0 - T - 0.4,
                    5.0 + leaf_t - 0.05,
                    5.0 + leaf_t + cfg.pick(0.5, 1.0),
                    z,
                    z + cfg.fdm_min(0.9, 1.1),
                )
            })
            .collect::<Vec<_>>(),
    ));
    // toll board on the south wall, east of the hatch
    hut.push(on_face(&sign(cfg, 6.0, 10.4, 12.5, 20.0), "front", w, d));
    // interior: counter under the hatch, stool, strongbox (lantern, bench and water barrel below)
    let iy0 = -d / 2.0 + T;
    hut.push(desk(cfg, -9.0, 1.0, iy0, iy0 + 4.6, 0.0));
    hut.push(stool(cfg, -4.0, iy0 + 8.0, 0.0));
    hut.push(strongbox(-6.0, d / 2.0 - T - 2.2, 0.0));
    let ix = w / 2.0 - T;
    hut.push(peg_lantern(cfg, 4.5, d / 2.0 - T, 18.0));
    hut.push(wall_bench(cfg, -ix, -3.4, 5.0, 0.0, 4.6, 2.4));
    hut.push(water_barrel(cfg, 5.0, -6.4, 0.0, 1.9, 5.0));
    let hut = union(&hut).translate(xh, 0.0, ZD);
    // abutment under the hut, with floorboards cut into its top
    let (ab_x0, ab_x1) = (XA + 0.7, -12.6);
    let abut = abutment(ab_x0, ab_x1, -YH + 0.7, YH - 0.7, ZD, &mut rng);
    let abut = diff(&abut, &[floorboards(w, d, 0.0, 2.4, 3.0).translate(xh, 0.0, ZD)]);
    // deck, bents, ramp
    // bent centres -9.1 and 22.1
    let (xb1, xb2) = (SPAN_X0 - 1.2, SPAN_X1 + 1.2);
    let deck_ = deck(cfg, xh + w / 2.0, xb2 + 1.2, &mut rng);
    let bents = vec![bent(cfg, xb1), bent(cfg, xb2)];
    let z_end = 2.2;
    let ramp_ = ramp(cfg, xb2 + 1.2, XB - 0.6, z_end);
    let zfun = |x: f64| {
        if x <= xb2 + 1.2 {
            return ZD;
        }
        return ramp_z(x, xb2 + 1.2, XB - 0.6, z_end);
    };
    let rails_ = rails(cfg, &[xh + w / 2.0 + 0.8, -0.2, 13.4, 27.0, XB - 1.5], zfun);
    let barrier_ = barrier(cfg, -7.0);
    // detail pass: ivy on the abutment's south face, a lamp on a rail post, a crow on another post
    let yo = YH - 0.9;
    let extras = vec![
        ivy(cfg, ab_x0 + 1.5, ab_x1 - 1.0, -YH + 0.7, 0.4, ZD - 1.0, &mut Rng::new((seed + 5) as u64), 3),
        post_lamp(cfg, -0.2, -yo, ZD + 13.0),
        crow(cfg, 13.4, yo - cfg.pick(0.15, 0.4), ZD + 13.3, 180.0),
    ];
    let bridge = &union(&[vec![abut, hut, deck_, ramp_, rails_, barrier_], bents, extras].concat())
        ^ &bx(-50.0, 50.0, -50.0, 50.0, 0.0, 200.0);
    // roof
    let (roof, _) = gable_roof(
        cfg,
        w,
        d,
        hw,
        &mut Rng::new((seed + 1) as u64),
        50.0,
        "shingle",
        1.7,
        2.0,
        2.4,
        "timber",
        None,
        None,
        3.0,
        None,
    );
    let roof = roof.translate(xh, 0.0, ZD);
    Ok(Built { pieces: vec![("bridge", bridge), ("roof", roof)], info: Vec::new() })
}

/// Fieldstone abutment block with coursed stones (and quoins) proud on all four faces.
fn abutment(x0: f64, x1: f64, y0: f64, y1: f64, z1: f64, rng: &mut Rng) -> Manifold {
    let core = bx(x0, x1, y0, y1, 0.0, z1);
    let (l, w) = (x1 - x0, y1 - y0);
    let xc = (x0 + x1) / 2.0;
    let tex = vec![
        stone_texture(l, 0.0, z1, rng, 0, [3.0, 3.8], [4.0, 7.5], 0.35, [0.3, 0.6], true, 0.0).translate(xc, y0, 0.0),
        stone_texture(l, 0.0, z1, rng, 1, [3.0, 3.8], [4.0, 7.5], 0.35, [0.3, 0.6], true, 0.0)
            .rotate(0.0, 0.0, 180.0)
            .translate(xc, y1, 0.0),
        stone_texture(w, 0.0, z1, rng, 1, [3.0, 3.8], [4.0, 7.5], 0.35, [0.3, 0.6], true, 0.0)
            .rotate(0.0, 0.0, 90.0)
            .translate(x1, 0.0, 0.0),
        stone_texture(w, 0.0, z1, rng, 0, [3.0, 3.8], [4.0, 7.5], 0.35, [0.3, 0.6], true, 0.0)
            .rotate(0.0, 0.0, -90.0)
            .translate(x0, 0.0, 0.0),
    ];
    union(&[vec![core], tex.iter().map(|t| t ^ &bx(XA, XB, -YH, YH, 0.0, z1)).collect::<Vec<_>>()].concat())
}

/// Trestle bent across the bridge at x = xb: mudsill on the ground, two plumb inner posts and two
/// battered outer posts, a cap beam under the stringers and a diagonal sway brace on the stream face.
fn bent(cfg: &Cfg, xb: f64) -> Manifold {
    // cap beam
    let (zc0, zc1) = (ZD - 3.4 - 1.6, ZD - 3.4);
    // half post width
    let pw = 0.8;
    let sill = bx(xb - 1.3, xb + 1.3, -12.4, 12.4, 0.0, 1.0);
    let cap = bx(xb - 1.2, xb + 1.2, -12.4, 12.4, zc0, zc1);
    let mut posts = [-4.5, 4.5].into_iter().map(|y| bx(xb - pw, xb + pw, y - pw, y + pw, 0.8, zc0 + 0.2)).collect::<Vec<_>>();
    // battered outer posts: feet splayed out to the sill ends
    for s in [-1.0, 1.0] {
        posts.push(hull(&[
            bx(xb - pw, xb + pw, s * 11.6 - pw, s * 11.6 + pw, 0.8, 0.81),
            bx(xb - pw, xb + pw, s * 10.2 - pw, s * 10.2 + pw, zc0 + 0.19, zc0 + 0.2),
        ]));
    }
    // stream-facing side of the bent
    let face = if xb < 0.0 { xb + 1.2 } else { xb - 1.2 - 0.9 };
    let bt = cfg.fdm_min(0.9, 1.1);
    let brace = hull(&[bx(face, face + bt, -11.0, -9.8, 1.0, 2.2), bx(face, face + bt, 9.8, 11.0, zc0 - 1.2, zc0)]);
    union(&[vec![sill, cap, brace], posts].concat())
}

/// Plank deck from x0 to x1: a sub-floor slab with individual planks across it (ends staggered,
/// seams between them, nail heads at the stringers) and four stringers beneath.
fn deck(cfg: &Cfg, x0: f64, x1: f64, rng: &mut Rng) -> Manifold {
    let mut planks = Vec::new();
    let pitch = 2.6;
    // seams between the planks (resin only)
    let gap = if cfg.fdm { 0.0 } else { 0.3 };
    for xp in arange(x0, x1 - 0.5, pitch) {
        let xq = (xp + pitch - gap).min(x1);
        let ya = -12.0 - rng.uniform(0.0, 0.5);
        let yb = 12.0 + rng.uniform(0.0, 0.5);
        planks.push(bx(xp, xq, ya, yb, ZD - 1.4, ZD));
    }
    let mut nails = Vec::new();
    if !cfg.fdm {
        for xp in arange(x0, x1 - 0.5, pitch) {
            for y in [-9.5, 9.5] {
                for dx in [0.7, pitch - 1.0] {
                    nails.push(cyl(xp + dx, y, ZD - 0.05, 0.35, 0.18, 8));
                }
            }
        }
    }
    let stringers =
        [-9.5, -3.2, 3.2, 9.5].into_iter().map(|y| bx(x0 + 0.6, x1, y - 0.9, y + 0.9, ZD - 3.4, ZD - 1.35)).collect::<Vec<_>>();
    union(&[planks, nails, stringers].concat())
}

fn ramp_z(x: f64, x0: f64, x1: f64, z_end: f64) -> f64 {
    ZD + (x - x0) * (z_end - ZD) / (x1 - x0)
}

/// Plank ramp from the deck end (x0, deck height) down to a log sill on the ground at x1, with
/// stringers beneath and cleats nailed across it for footing.
fn ramp(cfg: &Cfg, x0: f64, x1: f64, z_end: f64) -> Manifold {
    let th = 1.4;
    let slab = prism_on(&[[x0, ZD - th], [x0, ZD], [x1, z_end], [x1, z_end - th]], -12.0, 12.0, XZ, v(0.0, 0.0, 0.0));
    // stringers: a 2 mm band under the slab, clipped at the ground; the foot rests on a log sill
    let zr = |x: f64| ramp_z(x, x0, x1, z_end);
    let stringers = [-9.5, -3.2, 3.2, 9.5]
        .into_iter()
        .map(|y| {
            &prism_on(
                &[
                    [x0 - 1.2, ZD - 3.4],
                    [x0 - 1.2, ZD - th + 0.05],
                    [x1 - 0.5, z_end - th + 0.05],
                    [x1 - 0.5, zr(x1 - 0.5) - th - 2.0],
                ],
                y - 0.9,
                y + 0.9,
                XZ,
                v(0.0, 0.0, 0.0),
            ) ^ &bx(x0 - 2.0, x1, -YH, YH, 0.0, ZD)
        })
        .collect::<Vec<_>>();
    let sill = bx(x1 - 3.4, XB - 0.3, -12.4, 12.4, 0.0, 1.2);
    let mut cleats = Vec::new();
    let cw = cfg.fdm_min(1.0, 1.2);
    let ang = (ZD - z_end).atan2(x1 - x0).to_degrees();
    // square to the slope: no acute edges
    for xc in arange(x0 + 2.0, x1 - 1.0, 2.8) {
        cleats.push(bx(-cw / 2.0, cw / 2.0, -11.0, 11.0, -0.6, 0.8).rotate(0.0, ang, 0.0).translate(xc, 0.0, zr(xc)));
    }
    let mut seams = Vec::new();
    // board seams along the ramp
    if !cfg.fdm {
        for y in arange(-12.0 + 3.0, 12.0, 3.0) {
            seams.push(prism_on(
                &[[x0 + 0.3, ZD - 0.25], [x0 + 0.3, ZD + 0.1], [x1 - 0.3, z_end + 0.1], [x1 - 0.3, z_end - 0.25]],
                y - 0.17,
                y + 0.17,
                XZ,
                v(0.0, 0.0, 0.0),
            ));
        }
    }
    union(&[vec![diff(&slab, &seams), sill], stringers, cleats].concat())
}

/// Handrails on both sides: square posts with chamfered caps at the given x positions, a mid rail and
/// a top rail between consecutive posts following the deck/ramp height zfun(x).
fn rails(cfg: &Cfg, posts: &[f64], zfun: impl Fn(f64) -> f64) -> Manifold {
    let mut parts = Vec::new();
    let pw = 0.8;
    let rh = cfg.fdm_min(1.2, 1.3);
    for s in [-1.0, 1.0] {
        let yo = s * (YH - 0.9);
        for x in posts.iter().copied() {
            let z0 = zfun(x);
            let top = z0 + 13.0;
            parts.push(bx(x - pw, x + pw, yo - pw, yo + pw, z0 - 1.4, top));
            parts.push(hull(&[
                bx(x - pw, x + pw, yo - pw, yo + pw, top - 0.01, top),
                bx(x - 0.4, x + 0.4, yo - 0.4, yo + 0.4, top + 0.6, top + 0.61),
            ]));
        }
        for (xa, xb) in posts[..posts.len() - 1].iter().copied().zip(posts[1..].iter().copied()) {
            for dz in [5.6, 11.2] {
                let (za, zb) = (zfun(xa) + dz, zfun(xb) + dz);
                parts.push(hull(&[
                    bx(xa, xa + 0.01, yo - 0.6, yo + 0.6, za, za + rh),
                    bx(xb - 0.01, xb, yo - 0.6, yo + 0.6, zb, zb + rh),
                ]));
            }
        }
    }
    union(&parts)
}

/// Lift barrier across the deck at x = xb: a boom pinned to a pivot post on the north rail line, its
/// butt weighted with a lashed stone, its tip lying in the fork of a rest post on the south side.
fn barrier(cfg: &Cfg, xb: f64) -> Manifold {
    let rb = cfg.r_haft(0.85);
    let zb = ZD + 12.2;
    let yp = YH - 0.9;
    let piv = bx(xb - 2.4, xb - 0.8, yp - 0.8, yp + 0.8, ZD - 1.2, zb + 2.6);
    let cap = hull(&[
        bx(xb - 2.4, xb - 0.8, yp - 0.8, yp + 0.8, zb + 2.59, zb + 2.6),
        bx(xb - 2.0, xb - 1.2, yp - 0.4, yp + 0.4, zb + 3.2, zb + 3.21),
    ]);
    let pin = rod(v(xb - 3.0, yp, zb + 0.6), v(xb + 1.0, yp, zb + 0.6), cfg.r_haft(0.45), cfg.seg(24));
    let boom = rod(v(xb, YH - 0.5, zb + 0.6), v(xb, -YH + 1.0, zb), rb, 16);
    let tip = ell(cfg, xb, -YH + 1.2, zb, rb, 0.8, rb, 12);
    // counterweight: a rough stone lashed under the butt, between the pivot post and the hut side
    let stone = ell(cfg, xb + 0.4, yp - 0.6, zb - 3.4, 1.7, 1.3, 1.6, 16);
    let rope = rod(v(xb + 0.4, yp - 0.6, zb - 2.2), v(xb, yp - 0.4, zb + 0.6), cfg.r_haft(0.45), cfg.seg(24));
    // banding stripes on the boom (raised iron hoops)
    let bands = [5.0, -2.0, -9.0]
        .into_iter()
        .map(|y| {
            cyl(0.0, 0.0, 0.0, rb + 0.25, cfg.fdm_min(0.6, 1.0), 16).rotate(90.0, 0.0, 0.0).translate(
                xb,
                y,
                zb + 0.6 - 0.6 * (YH - y) / (2.0 * YH),
            )
        })
        .collect::<Vec<_>>();
    // rest post with a fork on the south rail line
    let yr = -YH + 0.9;
    let rest = bx(xb - 0.8, xb + 0.8, yr - 0.8, yr + 0.8, ZD - 1.2, zb - rb);
    let fw = cfg.fdm_min(0.7, 1.0);
    let fork = vec![
        bx(xb - rb - fw, xb - rb, yr - 0.8, yr + 0.8, zb - rb - 0.05, zb + rb + 0.4),
        bx(xb + rb, xb + rb + fw, yr - 0.8, yr + 0.8, zb - rb - 0.05, zb + rb + 0.4),
        bx(xb - rb - fw, xb + rb + fw, yr - 0.8, yr + 0.8, zb - rb - 0.8, zb - rb + 0.05),
    ];
    union(&[vec![piv, cap, pin, boom, tip, stone, rope, rest], bands, fork].concat())
}

fn strongbox(x: f64, y: f64, z0: f64) -> Manifold {
    let b = bx(x - 2.4, x + 2.4, y - 1.7, y + 1.7, z0, z0 + 3.0);
    let lid = hull(&[
        bx(x - 2.5, x + 2.5, y - 1.8, y + 1.8, z0 + 3.0, z0 + 3.3),
        bx(x - 2.5, x + 2.5, y - 1.0, y + 1.0, z0 + 3.9, z0 + 4.0),
    ]);
    let bands = [x - 1.4, x + 1.4]
        .into_iter()
        .map(|xx| bx(xx - 0.4, xx + 0.4, y - 1.95, y + 1.95, z0 - 0.0, z0 + 3.9))
        .collect::<Vec<_>>();
    let hasp = bx(x - 0.5, x + 0.5, y - 2.2, y - 1.6, z0 + 1.8, z0 + 3.4);
    union(&[vec![b, lid, hasp], bands].concat())
}

fn stool(cfg: &Cfg, x: f64, y: f64, z0: f64) -> Manifold {
    let seat = cyl(x, y, z0 + 5.6, 1.9, 1.0, cfg.seg(24));
    let legs = [0.4_f64, 2.5, 4.6]
        .into_iter()
        .map(|a| {
            rod(
                v(x + 1.1 * a.cos(), y + 1.1 * a.sin(), z0 + 5.8),
                v(x + 1.9 * a.cos(), y + 1.9 * a.sin(), z0 - 0.2),
                cfg.r_haft(0.5),
                cfg.seg(24),
            )
        })
        .collect::<Vec<_>>();
    union(&[vec![seat], legs].concat())
}

/// Toll keeper's counter under the hatch: a plank top on two trestle ends, a ledger, a coin bowl and
/// a stack of coins.
fn desk(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64) -> Manifold {
    let zt = z0 + 11.0;
    let top = bx(x0, x1, y0, y1, zt - 1.2, zt);
    let ends = [x0 + 1.2, x1 - 1.2]
        .into_iter()
        .map(|x| bx(x - 0.7, x + 0.7, y0 + 0.4, y1 - 0.4, z0 - 0.1, zt - 1.1))
        .collect::<Vec<_>>();
    let stretch = bx(x0 + 1.0, x1 - 1.0, (y0 + y1) / 2.0 - 0.5, (y0 + y1) / 2.0 + 0.5, z0 + 2.5, z0 + 3.5);
    let xm = (x0 + x1) / 2.0;
    let ledger = bx(xm - 2.6, xm + 0.4, y0 + 0.8, y1 - 0.8, zt - 0.05, zt + 0.9);
    let spine = cyl(0.0, 0.0, 0.0, 0.5, 3.0, 12).rotate(0.0, 90.0, 0.0).translate(xm - 2.6, y0 + 0.8, zt + 0.45);
    let bowl = &cone(x1 - 2.6, (y0 + y1) / 2.0, zt - 0.05, 1.5, 1.9, 1.0, 20)
        - &ell(cfg, x1 - 2.6, (y0 + y1) / 2.0, zt + 1.0, 1.9 - cfg.fdm_min(0.8, 1.1), 1.9 - cfg.fdm_min(0.8, 1.1), 0.5, 16);
    let coins = (0..3).map(|k| cyl(x1 - 5.2, y0 + 1.6, zt - 0.05 + k as f64 * 0.45, 0.9, 0.5, 16)).collect::<Vec<_>>();
    union(&[vec![top, stretch, ledger, spine, bowl], ends, coins].concat())
}

/// Lantern hung on a peg from the wall y = yw (toward -y): peg, ring, lantern body with a
/// pyramid cap and a foot.
fn peg_lantern(cfg: &Cfg, x: f64, yw: f64, z: f64) -> Manifold {
    let peg = bx(x - 0.45, x + 0.45, yw - 2.2, yw + 0.3, z - 0.45, z + 0.45);
    let ring = rod(v(x, yw - 1.8, z + 0.3), v(x, yw - 1.8, z - 1.2), cfg.r_haft(0.4), 12);
    let mut body = bx(x - 1.0, x + 1.0, yw - 2.8, yw - 0.8, z - 4.4, z - 1.6);
    if !cfg.fdm {
        body = &diff(&body, &[bx(x - 0.6, x + 0.6, yw - 3.0, yw - 0.6, z - 4.0, z - 2.0)])
            + &bx(x - 0.7, x + 0.7, yw - 2.5, yw - 1.1, z - 4.2, z - 1.8);
    }
    let cap = hull(&[
        bx(x - 1.2, x + 1.2, yw - 3.0, yw - 0.6, z - 1.61, z - 1.2),
        bx(x - 0.3, x + 0.3, yw - 2.1, yw - 1.5, z - 0.5, z - 0.49),
    ]);
    let foot = bx(x - 1.2, x + 1.2, yw - 3.0, yw - 0.6, z - 4.8, z - 4.39);
    union(&[peg, ring, body, cap, foot])
}

/// Plank bench along the wall x = xw (bench toward +x) on two slab ends.
fn wall_bench(cfg: &Cfg, xw: f64, y0: f64, y1: f64, z0: f64, h: f64, d: f64) -> Manifold {
    let st = cfg.pick(0.9, 1.2);
    let seat = bx(xw - 0.01, xw + d, y0, y1, z0 + h - st, z0 + h);
    let ends = [y0 + 0.6, y1 - 1.8]
        .into_iter()
        .map(|y| bx(xw - 0.01, xw + d - 0.3, y, y + cfg.pick(1.0, 1.2), z0 - 0.1, z0 + h - st + 0.01))
        .collect::<Vec<_>>();
    union(&[vec![seat], ends].concat())
}

/// Water barrel with a dished water surface, two hoops (resin) and a dipper hooked on the rim.
fn water_barrel(cfg: &Cfg, x: f64, y: f64, z0: f64, r: f64, h: f64) -> Manifold {
    let body = &cone(x, y, z0 - 0.1, r * 0.9, r, h / 2.0, cfg.seg(24))
        + &cone(x, y, z0 + h / 2.0 - 0.11, r, r * 0.9, h / 2.0, cfg.seg(24));
    let body = &body - &cyl(x, y, z0 + h - 0.6, r * 0.9 - cfg.pick(0.6, 0.9), 1.0, cfg.seg(24));
    let mut parts = vec![body];
    if !cfg.fdm {
        parts.extend([z0 + 0.8, z0 + h - 1.4].into_iter().map(|zz| cyl(x, y, zz, r * 0.95 + 0.2, 0.5, cfg.seg(24))));
    }
    let hr = cfg.r_haft(0.4);
    // dipper handle
    parts.push(rod(v(x + r * 0.6, y, z0 + h - 0.4), v(x + r * 0.9 + 0.3, y, z0 + h + 2.0), hr, 12));
    // dipper bowl in the water
    parts.push(cyl(x + r * 0.2, y, z0 + h - 0.8, 0.7, 0.8, 16));
    union(&parts)
}

/// Toll board for the south wall (face-local, outer face at y = 0): a plank board fixed over the
/// framing with a raised frame, a raised coin and three tally strokes.
fn sign(cfg: &Cfg, u0: f64, u1: f64, z0: f64, z1: f64) -> Manifold {
    let fy = cfg.pick(-1.1, -1.3);
    let board = bx(u0, u1, fy, 0.05, z0, z1);
    let fw = cfg.fdm_min(0.7, 1.0);
    let frame = &board - &bx(u0 + fw, u1 - fw, -3.0, 1.0, z0 + fw, z1 - fw);
    let frame = frame.translate(0.0, -0.3, 0.0);
    let (uc, zc) = ((u0 + u1) / 2.0, z0 + (z1 - z0) * 0.62);
    let coin = cyl(0.0, 0.0, 0.0, 1.3, 0.6, 20).rotate(90.0, 0.0, 0.0).translate(uc, fy + 0.3, zc);
    let tallies = [uc - 1.1, uc, uc + 1.1]
        .into_iter()
        .map(|u| bx(u - 0.3, u + 0.3, fy - 0.3, fy + 0.05, z0 + 1.2, z0 + 2.6))
        .collect::<Vec<_>>();
    union(&[vec![board, frame, coin], tallies].concat())
}

/// Ivy climbing the south face of the abutment (outer face at y = yw, proud toward -y): n stems
/// snaking up from the ground with side shoots, leaves as flattened lumps on resin.
fn ivy(cfg: &Cfg, x0: f64, x1: f64, yw: f64, z0: f64, z1: f64, rng: &mut Rng, n: i64) -> Manifold {
    let rs = cfg.pick(0.45, 0.6);
    let mut parts = Vec::new();
    for k in 0..n {
        let x = x0 + (x1 - x0) * (k as f64 + 0.5) / n as f64 + rng.uniform(-1.5, 1.5);
        let mut pts = Vec::new();
        for (j, z) in linspace(z0, z1, 7).enumerate() {
            // stems stand 0.6 mm proud (footprint)
            pts.push(v(x + 1.2 * (j as f64 * 1.3 + k as f64).sin(), yw + rs - 0.6, z));
        }
        for (a, b) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
            parts.push(hull(&[at(&sphere(rs, 10), a), at(&sphere(rs, 10), b)]));
        }
        for j in [2, 4] {
            let a = pts[j as usize];
            let b = v(a[0] + rng.choice(&[-1.0, 1.0]) * 2.4, a[1], a[2] + 1.6);
            parts.push(hull(&[at(&sphere(rs * 0.9, 10), a), at(&sphere(rs * 0.9, 10), b)]));
        }
        if !cfg.fdm {
            for p in pts[1..].iter().copied() {
                for sx in [-1.0, 1.0] {
                    parts.push(sphere(1.0, 12).scale(0.85, 0.4, 0.7).rotate(0.0, sx * 35.0, 0.0).translate(
                        p[0] + sx * 0.8,
                        yw - 0.15,
                        p[2] + 0.3,
                    ));
                }
            }
        }
    }
    union(&parts)
}

/// Small lamp standing on a rail-post cap: a base plate, a box lantern with recessed panes (resin) and
/// a pyramid roof with a ring.
fn post_lamp(cfg: &Cfg, x: f64, y: f64, z_top: f64) -> Manifold {
    let zb = z_top + 0.4;
    let parts = vec![bx(x - 0.85, x + 0.85, y - 0.85, y + 0.85, z_top - 0.2, zb + cfg.pick(0.6, 1.0))];
    let zl = zb + cfg.pick(0.6, 1.0) - 0.05;
    let mut lan = bx(x - 0.75, x + 0.75, y - 0.75, y + 0.75, zl, zl + 2.4);
    if !cfg.fdm {
        lan = diff(
            &lan,
            &[
                bx(x - 0.3, x + 0.3, y - 1.2, y - 0.5, zl + 0.4, zl + 2.0),
                bx(x - 0.3, x + 0.3, y + 0.5, y + 1.2, zl + 0.4, zl + 2.0),
                bx(x - 1.2, x - 0.5, y - 0.3, y + 0.3, zl + 0.4, zl + 2.0),
                bx(x + 0.5, x + 1.2, y - 0.3, y + 0.3, zl + 0.4, zl + 2.0),
            ],
        );
    }
    let roof = hull(&[
        bx(x - 0.88, x + 0.88, y - 0.88, y + 0.88, zl + 2.35, zl + 2.35 + cfg.pick(0.6, 1.0)),
        bx(x - 0.2, x + 0.2, y - 0.2, y + 0.2, zl + 3.6, zl + 3.65),
    ]);
    let ring = sphere(cfg.pick(0.45, 0.6), 12).translate(x, y, zl + 3.9);
    union(&[parts, vec![lan, roof, ring]].concat())
}

/// A crow perched on a post top, facing rot degrees from +X: plump body, head, heavy beak and a
/// wedge tail; feet tucked under (no thin legs).
fn crow(cfg: &Cfg, x: f64, y: f64, z: f64, rot: f64) -> Manifold {
    let k = cfg.pick(1.0, 1.25);
    let body = sphere(1.0, 16).scale(1.4, 0.85, 0.95).translate(0.0, 0.0, 1.0);
    let head = sphere(0.65, 14).translate(1.25, 0.0, 1.75);
    let beak = hull(&[sphere(0.3, 8).translate(1.75, 0.0, 1.7), sphere(cfg.pick(0.12, 0.3), 6).translate(2.45, 0.0, 1.6)]);
    let tw = cfg.pick(0.35, 0.5);
    let tail = hull(&[bx(-1.2, -1.1, -0.45, 0.45, 0.8, 0.8 + 2.0 * tw), bx(-2.5, -2.45, -0.55, 0.55, 0.5, 0.5 + 2.0 * tw)]);
    let feet = bx(-0.4, 0.4, -0.45, 0.45, -0.1, 0.4);
    union(&[body, head, beak, tail, feet]).scale(k, k, k).rotate(0.0, 0.0, rot).translate(x, y, z)
}
