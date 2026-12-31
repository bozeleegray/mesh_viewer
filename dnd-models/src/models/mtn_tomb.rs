//! Mountain Stone Town (#167): Ancestral Tomb Entrance (`mtn_tomb`, #186).
//!
//! A rock-cut tomb front on a 2x2 footprint: a dressed, recessed facade in the mountain with a
//! carved door frame, a sunk-roundel frieze and a stepped cornice, two guardian statues in niches
//! either side of the door, a flagged passage with a sun-disc relief on its back wall, and a flagstone
//! path from the threshold to the front edge with a clay bowl and a candle stub. Two prints:
//!
//! ```text
//! tomb - gravel plate, rock face, facade, frame, frieze, niches, statues, passage and path
//! door - the loose sealed stone door that seats in the opening (hidden in the open preview)
//! ```
//!
//! Frame: front = -Y, x across the facade, z up. The dressed facade stands at y = 2.
//!
//! Detail pass (#2787): the ancestor went out for his offerings in nightshirt and nightcap, and the door fell shut. He has
//! tipped out the basket, stands on it on tiptoe with his candle and stretches for the key, but a jackdaw on the hood of the
//! right guardian holds it a finger's breadth too high. Its nest is on the hood of the left one: two chicks, and a ring and a
//! spoon from the tomb. What was in the basket lies on the ground: a loaf and three apples.
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::bones::plain_skull;
use crate::kits::folk::{two_bone, Local};
use crate::kits::mountain::{band_cut, flags, gravel, post_carving, rune_band, statue, tool_marks};
use crate::kits::village::{arange, bx, cone, cyl, cyl_y, diff, hull, minmax, solid, union, CLEAR, G};
use crate::kits::village_terrain::crag;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Op, Ring, Sphere};
use crate::{Built, Cfg, Manifold, Result};

/// ground top
const ZG: f64 = 3.0;
/// half-width of the facade recess (widened for the statue niches)
const XF: f64 = 19.0;
/// dressed facade plane
const YF: f64 = 2.0;
/// top of the vertical facade
const Z2: f64 = 46.0;
/// door opening
const DW: f64 = 14.0;
/// lintel seat
const ZF: f64 = 33.0;
/// statue center |x|
const SX: f64 = 14.8;
/// niche half-width
const NW: f64 = 3.8;
/// back of the passage
const YP: f64 = 14.0;
/// door opening
const DH: f64 = 30.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed: i64 = 186;
    let mut rng = Rng::new(seed as u64);
    let base = &ground_and_rock(cfg, seed) - &facade_cut();
    let mut skip = vec![[-DW / 2.0 - 3.6, DW / 2.0 + 3.6, ZG, ZF + 5.0], [-XF, XF, ZF + 6.5, Z2 + 1.0]];
    for s in [-1.0, 1.0] {
        skip.push([s * SX - NW, s * SX + NW, ZG, ZG + 28.0]);
    }
    let marks = tool_marks(cfg, -XF, XF, ZG, Z2, &mut rng, &skip).translate(0.0, YF, 0.0);
    let cuts = [
        vec![marks, bx(-DW / 2.0, DW / 2.0, -5.0, YP, ZG + 0.1, ZF)],
        [-1.0, 1.0].into_iter().map(|s| niche_cut(cfg, s * SX)).collect::<Vec<_>>(),
    ]
    .concat();
    let base = diff(&base, &cuts);
    let mut floor = bx(-DW / 2.0 - 0.3, DW / 2.0 + 0.3, YF - 1.0, YP + 0.5, ZG - 0.6, ZG + 0.1);
    if !cfg.fdm {
        floor = diff(&floor, &[flags(-DW / 2.0, DW / 2.0, YF + 0.5, YP - 1.0, ZG + 0.1, &mut rng, 4.0)]);
    }
    let mut parts =
        vec![base, floor, door_frame(cfg), frieze(cfg), guardians(cfg), sun_disc(cfg), path_and_offerings(cfg, &mut rng)];
    parts.extend([ancestor(cfg), jackdaw(cfg), nest(cfg)].map(|o| sculpted(cfg, &o)));
    parts.extend(spilled(cfg).iter().map(|o| sculpted(cfg, o)));
    Ok(Built { pieces: vec![("tomb", union(&parts)), ("door", door(cfg))], info: Vec::new() })
}

/// Gravel plate and the rock face across the back half as one SDF mesh, clipped to the 2x2 footprint.
fn ground_and_rock(cfg: &Cfg, seed: i64) -> Manifold {
    let mut rng = Rng::new(seed as u64);
    let (crag_, grav) = (crag(seed), gravel(cfg, seed + 10));
    let a = 2.1;
    let e = G - 0.6;
    let top = 52.0;
    let mut ops = vec![
        add(Displace(Cuboid(v(0.0, 0.0, (ZG - 0.3) / 2.0), v(e + 1.0, e + 1.0, (ZG - 0.3) / 2.0), 0.0, M3::ID), grav, 0.5), 0.0),
        add(Cuboid(v(0.0, 0.0, 0.6), v(e + 1.0, e + 1.0, 0.6), 0.0, M3::ID), 0.0),
        add(Displace(Cuboid(v(0.0, 12.0, top / 2.0), v(e - 1.0, 11.0, top / 2.0), 2.0, M3::ID), crag_.clone(), a), 1.5),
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
    // rock shoulders either side of the facade
    for sx in [-1.0, 1.0] {
        ops.push(add(Displace(Ellipsoid(v(sx * 19.0, 2.0, 16.0), v(6.0, 5.0, 17.0), M3::ID), crag_.clone(), a), 2.5));
    }
    for [c, r] in
        [[[-21.0, -3.0, 2.0], [2.8, 2.4, 3.0]], [[17.0, -5.0, 2.0], [2.4, 2.0, 2.6]], [[-9.0, -18.0, 1.8], [1.8, 1.6, 2.0]]]
    {
        ops.push(add(Displace(Ellipsoid(V3(c), V3(r), rot(0.0, 0.0, rng.uniform(-30.0, 30.0))), crag_.clone(), a), 1.0));
    }
    let m = solid(Field::from_ops(&ops, cfg.vox(0.3), 0.8));
    &m ^ &bx(-e, e, -e, e, 0.0, 200.0)
}

/// Recess: flat facade plane at YF, sloping back at 45 degrees above Z2 so the crag prints.
fn facade_cut() -> Manifold {
    hull(&[bx(-XF, XF, -30.0, YF, ZG - 0.2, Z2), bx(-XF - 0.01, XF + 0.01, -30.0, YF - 6.0, ZG - 0.2, Z2 + 6.0)])
}

fn niche_cut(cfg: &Cfg, x: f64) -> Manifold {
    union(&[
        bx(x - NW, x + NW, YF - 1.0, YF + 3.0, ZG + 1.8, ZG + 24.0),
        cyl_y(x, ZG + 24.0, NW, YF - 1.0, YF + 3.0, cfg.seg(48)),
    ])
}

/// Two carved posts, a carved lintel stone and a threshold slab.
fn door_frame(cfg: &Cfg) -> Manifold {
    let mut parts: Vec<Manifold> = Vec::new();
    let pw = 3.6;
    for s in [-1.0, 1.0] {
        let [xa, xb] = minmax(s * DW / 2.0, s * (DW / 2.0 + pw));
        let mut post = bx(xa, xb, YF - 1.0, YF + 0.3, ZG, ZF);
        if cfg.fdm {
            post = diff(&post, &post_carving(cfg, xa, xb, ZG + 2.0, ZF - 0.5, YF - 1.0));
        } else {
            post = diff(&post, &[bx(xa + 0.6, xb - 0.6, YF - 2.0, YF - 1.0 + 0.4, ZG + 0.6, ZF - 0.6)]);
        }
        parts.push(post);
    }
    let (x0, x1) = (-DW / 2.0 - 5.2, DW / 2.0 + 5.2);
    let yl = YF - 2.1;
    let mut lint =
        hull(&[bx(x0, x1, YF - 1.5, YF + 0.3, ZF, ZF + 5.0), bx(x0 + 0.6, x1 - 0.6, yl, YF + 0.3, ZF + 0.6, ZF + 4.4)]);
    if cfg.fdm {
        lint = diff(
            &lint,
            &arange(x0 + 1.6, x1 - 2.6, 3.0)
                .into_iter()
                .map(|x| bx(x, x + 1.6, yl - 0.7, yl + 0.6, ZF + 1.4, ZF + 3.6))
                .collect::<Vec<_>>(),
        );
    } else {
        lint = diff(&lint, &[rune_band(cfg, x0 + 1.0, x1 - 1.0, ZF + 0.6, ZF + 4.4, yl, 2.8)]);
    }
    let thr = bx(-DW / 2.0 - pw, DW / 2.0 + pw, YF - 3.0, YF + 0.3, ZG - 0.3, ZG + 1.0);
    union(&[parts, vec![lint, thr]].concat())
}

/// Proud carved band above the lintel with five sunk roundels, and the stepped cornice over it.
fn frieze(cfg: &Cfg) -> Manifold {
    let (xa, xb) = (-XF + 0.5, XF - 0.5);
    let (z0, z1) = (ZF + 6.5, ZF + 12.5);
    let yfc = YF - 0.9;
    let slab = bx(xa, xb, yfc, YF + 0.3, z0, z1);
    let mut cuts: Vec<Manifold> = Vec::new();
    let xs = [-2.0, -1.0, 0.0, 1.0, 2.0].into_iter().map(|k| (xa + xb) / 2.0 + k * 7.4).collect::<Vec<_>>();
    let zc = (z0 + z1) / 2.0;
    let mut band = band_cut(cfg, xa, xb, z0, z1, yfc, 3.6);
    if cfg.fdm {
        cuts.push(band.clone());
    } else {
        band = diff(
            &band,
            &xs.iter().copied().map(|x| bx(x - 2.2, x + 2.2, yfc - 2.0, yfc + 1.0, z0 - 1.0, z1 + 1.0)).collect::<Vec<_>>(),
        );
        cuts.push(band);
        for x in xs.iter().copied() {
            cuts.push(&cyl_y(x, zc, 1.6, yfc - 1.0, yfc + 0.4, 40) - &cyl_y(x, zc, 1.6 - 0.45, yfc - 2.0, yfc + 1.0, 40));
        }
    }
    let slab = diff(&slab, &cuts);
    let corn =
        hull(&[bx(xa, xb, yfc, YF + 0.3, z1, z1 + 0.01), bx(-XF - 0.3, XF + 0.3, YF - 2.3, YF + 0.3, ZF + 13.9, ZF + 15.0)]);
    union(&[slab, corn])
}

fn guardians(cfg: &Cfg) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let x = s * SX;
        out.push(statue(cfg, x, YF + 3.0, ZG));
        out.push(bx(x - 3.8, x + 3.8, YF - 2.6, YF + 0.3, ZG - 0.3, ZG + 1.8));
    }
    union(&out)
}

/// Raised roundel on the passage back wall with a rim groove and (resin) eight rays.
fn sun_disc(cfg: &Cfg) -> Manifold {
    let zd = ZG + 18.0;
    let (y0, y1) = (YP - 0.8, YP + 0.3);
    let disc = cyl_y(0.0, zd, 4.0, y0, y1, cfg.seg(64));
    let mut cut = vec![
        &cyl_y(0.0, zd, 3.4, y0 - 1.0, y0 + 0.4, cfg.seg(64))
            - &cyl_y(0.0, zd, 3.4 - cfg.pick(0.45, 0.6), y0 - 2.0, y0 + 1.0, cfg.seg(64)),
    ];
    if !cfg.fdm {
        for k in 0..8 {
            let ray = bx(-0.28, 0.28, y0 - 1.0, y0 + 0.4, 1.3, 2.9).rotate(0.0, 45.0 * k as f64, 0.0);
            cut.push(ray.translate(0.0, 0.0, zd));
        }
    }
    let disc = diff(&disc, &cut);
    let boss = cyl_y(0.0, zd, 0.9, y0 - 0.3, y0 + 0.1, 24);
    union(&[disc, boss])
}

fn path_and_offerings(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let e = G - 0.6;
    let zt = ZG + cfg.pick(0.4, 0.9);
    let mut slab = bx(-8.0, 8.0, -e, YF - 2.5, ZG - 0.4, zt);
    if !cfg.fdm {
        slab = diff(&slab, &[flags(-8.0, 8.0, -e, YF - 3.0, zt, rng, 4.6)]);
    }
    let bowl = cone(-3.0, -8.0, zt - 0.1, 1.6, 1.7, 1.1, cfg.seg(32));
    let bowl = &bowl - &cone(-3.0, -8.0, zt + 0.4, 1.6 - cfg.fdm_min(0.6, 0.8), 1.7 - cfg.fdm_min(0.6, 0.8), 1.0, cfg.seg(32));
    let rc = cfg.fdm_min(0.6, 0.7);
    let candle = union(&[cyl(3.4, -6.5, zt - 0.1, 1.1, 0.5, cfg.seg(24)), cyl(3.4, -6.5, zt + 0.3, rc, 1.8, cfg.seg(20))]);
    union(&[slab, bowl, candle])
}

/// Sealed stone door, one body, seated in the opening with CLEAR each side.
fn door(cfg: &Cfg) -> Manifold {
    let hw = DW / 2.0 - CLEAR;
    let (yb, yt) = (YF - 0.6, YF + 1.8);
    let z0 = ZG + 1.1;
    let z1 = ZF - CLEAR;
    let h = z1 - z0;
    let ch = 0.6;
    let body = union(&[
        hull(&[bx(-hw + ch, hw - ch, yb + ch, yt - ch, z0, z0 + 0.01), bx(-hw, hw, yb, yt, z0 + ch, z0 + ch + 0.01)]),
        bx(-hw, hw, yb, yt, z0 + ch, z1),
    ]);
    let bw = 1.6;
    let border =
        &bx(-hw, hw, yb - 0.6, yb + 0.1, z0 + 0.6, z1) - &bx(-hw + bw, hw - bw, yb - 1.0, yb + 1.0, z0 + 0.6 + bw, z1 - bw);
    let zr = z0 + h * 0.72;
    let gw = cfg.fdm_min(0.45, 0.6);
    let groove =
        &cyl_y(0.0, zr, 3.6, yb - 1.0, yb + 0.4, cfg.seg(48)) - &cyl_y(0.0, zr, 3.6 - gw, yb - 2.0, yb + 1.0, cfg.seg(48));
    let la = 1.7;
    let loz = bx(-la / 2.0, la / 2.0, yb - 1.0, yb + 0.4, -la / 2.0, la / 2.0).rotate(0.0, 45.0, 0.0).translate(0.0, 0.0, zr);
    let body = diff(&(&body + &border), &[groove, loz]);
    let rw = cfg.fdm_min(0.6, 1.0);
    let mut pulls: Vec<Manifold> = Vec::new();
    for sx in [-1.0, 1.0] {
        let (x, z) = (sx * 3.2, z0 + DH * 0.45);
        let ring = &cyl_y(x, z, 1.8, yb - 0.6, yb + 0.4, cfg.seg(32)) - &cyl_y(x, z, 1.8 - rw, yb - 2.0, yb + 2.0, cfg.seg(32));
        let boss = cyl_y(x, z + 1.8 - rw / 2.0, 1.0, yb - 0.6, yb + 0.4, cfg.seg(20));
        pulls.extend([ring, boss]);
    }
    let mut out = union(&[vec![body], pulls].concat());
    // small piece: refine flat faces so the mesh meets the triangle floor
    for l in [2.0, 1.4, 1.0, 0.7] {
        if out.num_tri() >= 3000 {
            break;
        }
        out = out.refine_to_length(l);
    }
    out
}

// ---------------------------------------------------------------- locked out

/// Middle of the basket's bottom, which is the upper side now: the ancestor stands on it, clear of the way of the door.
const STAND: V3 = V3([10.2, -4.3, 5.8]);

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// The ancestor on the basket, 14 high like the guardians. He faces the right guardian, his right side to the front.
fn ancestor(cfg: &Cfg) -> Vec<Op> {
    let turn = rot(0.0, 0.0, 110.0);
    // on his feet; and leaning after the key
    let (g, k) = (Local::new(STAND, turn, 1.0), Local::new(STAND, turn * rot(8.0, 0.0, 0.0), 1.0));
    let bone = cfg.pick(0.5, 0.6);
    let mut o = upturned_basket(cfg);
    for s in [-1.0, 1.0] {
        // on tiptoe
        let (toe, heel, knee) = ([0.75 * s, -1.0, 0.25], [0.75 * s, 0.35, 1.25], [0.75 * s, -0.2, 3.4]);
        o.push(add(g.cone(toe, heel, cfg.pick(0.48, 0.55), bone), 0.05));
        o.push(add(g.sphere(heel, 0.68), 0.08));
        o.push(add(g.cone(heel, knee, bone, bone), 0.08));
    }

    // nightshirt
    o.push(add(k.disc([0.0, 0.0, 2.4], [0.0, 0.1, 6.7], 2.35, 1.4, 0.2), 0.05));
    o.push(add(k.ell([0.0, 0.1, 7.2], [1.75, 1.3, 1.75]), 0.4));
    if !cfg.fdm {
        for a in [-150.0_f64, -115.0, -80.0, -50.0, -20.0, 10.0, 40.0, 70.0, 105.0, 140.0, 175.0] {
            let (s, c) = a.to_radians().sin_cos();
            o.push(sub(k.cone([1.55 * s, 0.1 - 1.55 * c, 5.9], [2.5 * s, -2.5 * c, 2.3], 0.1, 0.3), 0.12));
        }
        // open at the neck, the ribs behind it
        o.push(sub(k.ell([0.0, -1.35, 7.9], [0.6, 0.6, 1.0]), 0.05));
        for z in [7.4, 8.0] {
            o.push(add(k.cone([-0.75, -0.9, z], [0.75, -0.9, z], 0.3, 0.3), 0.04));
        }
    }

    // left arm: all it has, and still too short
    let wrist = v(13.0, -1.9, 16.9);
    let up = v(0.55, -0.1, 0.83).unit();
    let across = up.cross(v(1.0, 0.0, -0.66)).unit();
    let wrist = arm(cfg, &mut o, &k, 1.0, wrist, k.dir(1.0, 0.3, 0.0));
    let palm = wrist + up * 0.35;
    o.push(add(Sphere(palm, 0.6), 0.12));
    let f = cfg.r_feature(0.3);
    for t in cfg.choose(vec![-0.6, -0.2, 0.2, 0.6], vec![-0.55, 0.55]) {
        o.push(add(Cone(palm + across * (0.7 * t), palm + across * t + up * (1.0 - 0.3 * t * t), f, f), 0.04));
    }

    // right arm: the candle on its saucer
    let hand = arm(cfg, &mut o, &k, -1.0, k.p(-3.2, -1.4, 6.5), k.dir(-0.6, 0.6, -1.0));
    o.push(add(Sphere(hand, 0.72), 0.1));
    o.push(add(k.disc([-3.4, -2.2, 6.7], [-3.4, -2.2, 7.3], 1.05, 1.3, 0.12), 0.08));
    o.push(add(k.disc([-3.4, -2.2, 7.1], [-3.4, -2.2, 9.2], 0.6, 0.55, 0.1), 0.05));
    o.push(add(k.cone([-3.4, -2.1, 9.5], [-3.4, -1.7, 10.7], 0.42, cfg.r_feature(0.3)), 0.08));

    // skull, thrown back; the jaw hangs
    o.push(add(k.vine(&[[0.0, 0.1, 8.2], [-0.15, 0.15, 9.4], [-0.3, 0.1, 10.7]], &[0.7, 0.62, 0.7]), 0.12));
    let h = Local::new(k.p(-0.35, -0.1, 11.2), turn * rot(-30.0, 0.0, 0.0), 0.8);
    o.extend(plain_skull(cfg, h.c, h.r, h.s, None));
    o.push(add(h.ell([0.0, -1.0, -2.9], [1.05, 1.15, 0.55]), 0.08));
    // nightcap, its bobble down his back
    o.push(add(h.ell([0.0, 0.45, 1.25], [2.15, 2.4, 1.2]), 0.05));
    o.push(add(h.vine(&[[0.0, 0.5, 1.9], [-0.1, 1.9, 3.0], [-0.8, 3.3, 2.3], [-1.3, 3.7, 0.7]], &[1.5, 1.15, 0.85, 0.65]), 0.2));
    o.push(add(h.sphere([-1.4, 3.75, 0.0], 0.95), 0.06));
    o
}

/// Shoulder, wide sleeve and bare forearm on side s; returns where the wrist comes to lie.
fn arm(cfg: &Cfg, o: &mut Vec<Op>, k: &Local, s: f64, wrist: V3, pole: V3) -> V3 {
    let shoulder = k.p(1.7 * s, 0.0, 8.2);
    let (elbow, wrist) = two_bone(shoulder, wrist, 2.05, 1.95, pole);
    let bone = cfg.pick(0.45, 0.55);
    o.push(add(Cone(k.p(0.6 * s, 0.1, 8.0), shoulder, 0.95, 0.8), 0.25));
    o.push(add(Cone(shoulder, shoulder.lerp(elbow, 0.85), 0.8, 0.88), 0.15));
    o.push(add(Sphere(elbow, 0.6), 0.08));
    o.push(add(Cone(elbow, wrist, bone, bone), 0.08));
    wrist
}

/// The offering basket, upside down in the gravel.
fn upturned_basket(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(STAND, M3::ID, 1.0);
    let mut o = vec![
        add(k.disc([0.0, 0.0, -4.2], [0.0, 0.0, 0.0], 2.75, 2.15, 0.15), 0.0),
        // the rim, half sunk in
        add(Ring(k.p(0.0, 0.0, -3.1), UP, 2.55, cfg.pick(0.42, 0.5)), 0.05),
    ];
    if !cfg.fdm {
        for (i, z) in [-2.2, -1.6, -1.0, -0.4].into_iter().enumerate() {
            let r = 2.15 - z * 0.6 / 4.2;
            o.push(sub(Ring(k.p(0.0, 0.0, z), UP, r + 0.08, 0.17), 0.03));
            for j in 0..12 {
                // weave: upright cuts, set off from row to row
                let (s, c) = ((j as f64 + 0.5 * (i % 2) as f64) * 30.0).to_radians().sin_cos();
                let r = r + 0.1;
                o.push(sub(k.cone([r * c, r * s, z - 0.45], [r * c, r * s, z - 0.15], 0.16, 0.16), 0.02));
            }
        }
    }
    o
}

/// The jackdaw on the hood of the right guardian, its tail against the back of the niche, and the key in its beak.
fn jackdaw(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(SX, YF + 0.2, ZG + 15.0), rot(0.0, 0.0, -4.0), 1.0);
    let leg = cfg.pick(0.38, 0.5);
    let mut o = vec![
        add(k.ell_r([0.0, -0.5, 2.6], [1.3, 1.95, 1.3], rot(-10.0, 0.0, 0.0)), 0.0),
        add(k.ell([0.0, -1.6, 3.2], [1.05, 1.1, 1.1]), 0.35),
        add(k.sphere([0.0, -2.5, 4.05], 1.05), 0.25),
        add(k.vine(&[[0.0, 0.9, 2.7], [0.0, 2.0, 2.9], [0.0, 3.0, 3.1]], &[0.8, 0.65, 0.6]), 0.2),
        add(k.cone([0.0, -3.2, 4.0], [0.0, -4.6, 3.85], 0.55, cfg.r_feature(0.32)), 0.06),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([0.55 * s, -0.1, 1.8], [0.55 * s, 0.0, -0.3], leg, leg), 0.1));
        // folded wing, eye
        o.push(add(k.ell_r([1.1 * s, 0.2, 2.75], [0.45, 1.9, 0.85], rot(-6.0, 0.0, 6.0 * s)), 0.05));
        o.push(add(k.sphere([0.78 * s, -2.95, 4.35], cfg.pick(0.3, 0.38)), 0.02));
        if !cfg.fdm {
            for z in [2.5, 2.9] {
                o.push(sub(k.cone([1.58 * s, 0.1, z], [1.3 * s, 1.8, z + 0.1], 0.12, 0.12), 0.03));
            }
        }
    }
    // the key: ring in the beak, bit away from the hand
    let t = cfg.pick(0.32, 0.5);
    let q = Local::new(k.p(0.0, -4.5, 3.85), M3::ID, 1.0);
    o.push(add(Ring(q.p(0.0, 0.0, -0.6), v(0.0, 1.0, 0.0), cfg.pick(0.75, 0.95), t), 0.04));
    o.push(add(q.cone([0.0, 0.0, -1.35], [0.0, 0.0, -2.9], t, t), 0.04));
    for z in cfg.choose(vec![-2.0, -2.75], vec![-2.6]) {
        o.push(add(q.cone([0.0, 0.0, z], [0.95, 0.0, z], t, t), 0.02));
    }
    o
}

/// The nest on the hood of the left guardian, against the back of the niche.
fn nest(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(-SX, YF + 0.4, ZG + 15.0), M3::ID, 1.0);
    let twig = cfg.pick(0.32, 0.5);
    let mut o = vec![
        add(k.disc([0.0, 0.0, -0.8], [0.0, 0.0, 1.8], 1.3, 2.75, 0.2), 0.0),
        sub(k.ell([0.0, 0.0, 2.3], [2.1, 2.1, 1.2]), 0.1),
    ];
    // twigs laid round it, each slanting a little
    let n = cfg.choose(9, 6);
    for (row, (z, r)) in [(0.3, 2.0), (1.0, 2.4), (1.7, 2.65)].into_iter().enumerate() {
        for i in 0..n {
            let a = std::f64::consts::TAU * (i as f64 + 0.37 * row as f64) / n as f64;
            let (s, c) = a.sin_cos();
            let slant = if (i + row) % 2 == 0 { 0.3 } else { -0.25 };
            let at = |t: f64| [r * c - t * s, r * s + t * c, z + slant * t];
            o.push(add(k.cone(at(-1.25), at(1.25), twig, twig), 0.05));
        }
    }
    // two chicks, all beak
    for (s, turn, tilt) in [(-1.0, -24.0, -42.0), (1.0, 16.0, -30.0)] {
        o.push(add(k.ell([0.95 * s, 0.2, 1.9], [1.0, 1.1, 1.0]), 0.1));
        let h = Local::new(k.p(0.95 * s, -0.2, 3.1), rot(0.0, 0.0, turn) * rot(tilt, 0.0, 0.0), 1.0);
        o.push(add(h.sphere([0.0, 0.0, 0.0], 0.9), 0.15));
        for (z, y) in [(0.75, -1.9), (-0.75, -1.75)] {
            o.push(add(h.cone([0.0, -0.45, 0.3 * z], [0.0, y, z], 0.5, cfg.r_feature(0.32)), 0.05));
        }
        for e in [-1.0, 1.0] {
            o.push(add(h.sphere([0.68 * e, -0.35, 0.5], cfg.pick(0.3, 0.36)), 0.02));
        }
    }
    // from the tomb: a ring on a twig, a spoon in the wickerwork
    o.push(add(Ring(k.p(1.2, -2.5, 0.8), v(0.35, 1.0, 0.0).unit(), cfg.pick(0.7, 0.9), cfg.pick(0.32, 0.5)), 0.03));
    o.push(add(k.cone([-1.0, -1.7, 1.4], [-2.0, -3.6, 2.4], cfg.r_haft(0.4), cfg.r_haft(0.4)), 0.05));
    o.push(add(k.ell_r([-2.25, -4.1, 2.65], [0.62, 0.95, 0.42], rot(-25.0, 0.0, -28.0)), 0.08));
    o
}

/// The offerings that were in the basket, each half sunk into the gravel: three apples and a loaf.
fn spilled(cfg: &Cfg) -> Vec<Vec<Op>> {
    let mut all: Vec<Vec<Op>> = [(15.4, -9.4, 20.0), (17.9, -7.6, -35.0), (12.6, -11.6, 100.0)]
        .into_iter()
        .map(|(x, y, turn)| {
            let k = Local::new(v(x, y, ZG), rot(18.0, 0.0, turn), 1.0);
            vec![
                add(k.ell([0.0, 0.0, 0.0], [1.1, 1.1, 1.0]), 0.0),
                sub(k.sphere([0.0, 0.0, 1.35], 0.5), 0.25),
                add(k.cone([0.0, 0.0, 0.6], [0.15, 0.1, 1.5], cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.05),
            ]
        })
        .collect();
    let k = Local::new(v(18.2, -12.4, ZG), rot(0.0, 0.0, 28.0), 1.0);
    let mut loaf = vec![add(k.ell([0.0, 0.0, 0.1], [2.5, 1.35, 1.2]), 0.0)];
    for x in [-1.2, 0.0, 1.2] {
        let z = 1.3 - 0.13 * x * x;
        loaf.push(sub(k.cone([x - 0.35, -0.75, z - 0.15], [x + 0.35, 0.75, z - 0.15], 0.22, 0.22), 0.08));
    }
    all.push(loaf);
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    fn bodies(m: &Manifold) -> usize {
        m.status().unwrap();
        m.decompose().iter().filter(|b| b.volume() > 0.01).count()
    }

    /// The ground at its lowest, without the rock.
    fn ground() -> Manifold {
        bx(-G + 0.6, G - 0.6, -G + 0.6, 0.0, 0.0, 2.3)
    }

    /// The ancestor is one body with his basket and stands in the ground beside the way of the door; the jackdaw sits on the
    /// guardian, within the niche, and the key is out of his reach.
    #[test]
    fn the_key_is_out_of_reach() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let (man, bird) = (sculpted(cfg, &ancestor(cfg)), sculpted(cfg, &jackdaw(cfg)));
            assert_eq!([bodies(&man), bodies(&bird)], [1, 1], "fdm {fdm}");
            assert_eq!(bodies(&(&man + &ground())), 1, "ground, fdm {fdm}");
            assert!((&man ^ &bx(-7.0, 7.0, -G, YP, 0.0, 60.0)).is_empty(), "way of the door {:?}, fdm {fdm}", bounds(&man));
            let guard = statue(cfg, SX, YF + 3.0, ZG);
            assert!((&bird ^ &guard).volume() > 0.1, "hood, fdm {fdm}");
            assert!((&man ^ &guard).is_empty(), "guardian, fdm {fdm}");
            assert!((&man ^ &bird).is_empty(), "key, fdm {fdm}");
            let b = bounds(&bird);
            assert!(b[0] > SX - NW && b[3] < SX + NW && b[4] < YF + 4.0, "niche {b:?}, fdm {fdm}");
            // the hand reaches the height of the key, all but
            assert!(b[5] > 22.0 && bounds(&man)[5] > 17.5, "fdm {fdm}");
        }
    }

    /// The nest is one body with all that is in it and sits on the guardian, within the niche at the sides; each of the
    /// offerings is one body in the ground, clear of the basket and of the way of the door.
    #[test]
    fn the_nest_holds_and_the_offerings_lie() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let nest = sculpted(cfg, &nest(cfg));
            assert_eq!(bodies(&nest), 1, "nest, fdm {fdm}");
            assert!((&nest ^ &statue(cfg, -SX, YF + 3.0, ZG)).volume() > 0.5, "hood, fdm {fdm}");
            let b = bounds(&nest);
            assert!(b[0] > -SX - NW && b[3] < -SX + NW && b[4] < YF + 4.0, "niche {b:?}, fdm {fdm}");
            let man = sculpted(cfg, &ancestor(cfg));
            for (i, o) in spilled(cfg).iter().enumerate() {
                let m = sculpted(cfg, o);
                assert_eq!([bodies(&m), bodies(&(&m + &ground()))], [1, 1], "offering {i}, fdm {fdm}");
                let b = bounds(&m);
                assert!(b[0] > 8.0 && b[1] > -G + 0.6 && b[3] < G - 0.6 && b[2] > 0.8, "offering {i} {b:?}, fdm {fdm}");
                assert!((&m ^ &man).is_empty(), "offering {i} at the basket, fdm {fdm}");
            }
        }
    }
}
