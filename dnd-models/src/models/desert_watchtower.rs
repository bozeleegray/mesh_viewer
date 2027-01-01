//! Desert Watchtower (#461), 1x1. Pieces: base (tower and ladder), platform.
//!
//! Detail pass (#2858): meerkats have taken over the watch. Three stand on the merlons and look outward, one of them asleep on
//! its feet. None of them watches the ladder, where a cobra climbs in and out between the rungs. Only the pup on top of the
//! signal pole has seen it; it points and squeaks.
use crate::geom::{interp, rot, v, V3};
use crate::kits::desert::{batter_xf, corners, frustum_rr, lip, lip_gap, pebbles, rbox, vigas};
use crate::kits::place::Local;
use crate::kits::serpent::Serpent;
use crate::kits::undead::spline;
use crate::kits::village::{at, bx, cyl, cyl_y, diff, field, hull, rod, section, solid, sphere, union, Opening, T};
use crate::kits::village_masonry::brick_patches;
use crate::kits::village_props::ladder;
use crate::kits::village_terrain::sand_plate;
use crate::kits::village_walls::{opening_cut, opening_dress};
use crate::kits::yuan_ti::{facing, head, hood};
use crate::rng::Rng;
use crate::sdf::{add, sub, Op};
use crate::{Built, Cfg, Manifold, Result};

const HALF: f64 = 12.7;
/// outer half-size at the plate and at the wall top
const WT_HB: f64 = 10.2;
/// sand plate top
const PH: f64 = 2.0;
/// outer half-size at the plate and at the wall top
const WT_HT: f64 = 8.2;
/// corner radius at the plate and at the wall top
const WT_RB: f64 = 1.6;
/// corner radius at the plate and at the wall top
const WT_RT: f64 = 1.0;
/// wall top
const WT_ZT: f64 = 58.0;
const WT_K: f64 = 0.035714285714;
/// floor slab above the plate
const FL: f64 = 1.6;
/// ladder axis distance in front of the face
const WT_LAD: f64 = 1.5;
/// deck top
const WT_ZD: f64 = 64.0;
/// ladder width between rail axes
const WT_LW: f64 = 5.2;
/// 45-degree corbel height
const WT_CB: f64 = 4.4;
/// platform half-size
const WT_HP: f64 = 12.6;
/// clear circle for a 25 mm base
const WT_RIN: f64 = 12.6;
/// ladder well, open to the front edge
const WT_HOLE: [f64; 4] = [-3.9, 3.9, -13.0, -8.3];
const WT_RUNGS: i64 = 12;
/// Nothing stands out farther than this, so that neighbors on the grid do not touch.
const EDGE: f64 = 12.6;
/// Signal pole: its place on both axes, and its top.
const POLE: f64 = 9.95;
const POLE_TOP: f64 = WT_ZD + 17.0;
/// Top of a merlon, and how far from the middle of the deck a meerkat stands on it.
const MERLON: f64 = WT_ZD + 6.8;
const POST: f64 = 14.1;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(292);
    Ok(Built { pieces: vec![("base", wt_base(cfg, &mut rng)), ("platform", wt_top(cfg))], info: Vec::new() })
}

fn wt_h(z: f64) -> f64 {
    WT_HB - WT_K * (z - PH)
}

fn wt_xf(m: &Manifold, turn: f64) -> Manifold {
    batter_xf(m, WT_HB, WT_K, PH, turn)
}

fn wt_faces(cfg: &Cfg, rng: &mut Rng) -> [Vec<Manifold>; 2] {
    let (mut adds, mut cuts) = (Vec::new(), Vec::new());
    let pl = cfg.pick(1.0, 1.3);
    for turn in [0.0, 90.0, 180.0, 270.0] {
        let (mut a, mut c) = (Vec::new(), Vec::new());
        let mut avoid: Vec<[f64; 4]> = Vec::new();
        let us_v: Vec<f64>;
        if turn == 0.0 {
            avoid.push([-4.5, 4.5, 0.0, 99.0]);
            us_v = vec![-4.6, 4.6];
        } else {
            us_v = vec![-4.6, 0.0, 4.6];
        }
        let zs: f64;
        if turn == 180.0 {
            let o = Opening { kind: "pointed_door", u: 0.0, z0: PH + FL, w: 9.0, h: 30.0, ..Opening::default() };
            c.push(opening_cut(cfg, &o, T));
            a.extend([opening_dress(cfg, &o, "adobe", T), bx(-5.6, 5.6, -1.6, 0.5, PH - 0.1, PH + FL)]);
            avoid.push([-6.5, 6.5, 0.0, PH + FL + 33.0]);
            zs = 46.0;
        } else {
            zs = if [90.0, 270.0].contains(&turn) { 34.0 } else { 0.0 };
        }
        if zs > 0.0 {
            let o = Opening { kind: "slit", u: 0.0, z0: zs, w: cfg.pick(1.4, 1.6), h: 7.0, ..Opening::default() };
            c.push(opening_cut(cfg, &o, T));
            a.push(bx(-1.8, 1.8, -1.0, 0.5, zs - 1.0, zs));
            avoid.push([-2.5, 2.5, zs - 2.5, zs + 9.0]);
        }
        a.push(brick_patches(cfg, 14.0, PH + 5.0, WT_ZT - 7.0, rng, 2, &avoid));
        a.push(vigas(cfg, &us_v, WT_ZT - 2.6, 2.0, T, 1.0));
        for (i, z) in [13.0, 25.0, 37.0, 49.0].into_iter().enumerate() {
            for u in if i % 2 == 0 { vec![-4.0, 4.0] } else { vec![-1.6, 1.6] } {
                if turn == 180.0 && z < PH + FL + 33.0 {
                    continue;
                }
                if zs > 0.0 && f64::abs(u) < 3.0 && (zs - 3.0 < z && z < zs + 9.0) {
                    continue;
                }
                c.push(bx(u - pl / 2.0, u + pl / 2.0, -1.0, 0.9, z, z + pl));
            }
        }
        for m in &a {
            adds.push(wt_xf(m, turn));
        }
        for m in &c {
            cuts.push(wt_xf(m, turn));
        }
    }
    [adds, cuts]
}

fn wt_lad_y(z: f64) -> f64 {
    -wt_h(z) - WT_LAD
}

/// Hide shield on the left face with two crossed spears behind it.
fn wt_shield(cfg: &Cfg) -> Manifold {
    let (u_, z) = (0.0, 20.0);
    let rs = cfg.pick(0.5, 0.65);
    let rt = cfg.pick(0.35, 0.6);
    let mut a = vec![
        cyl_y(u_, z, 3.0, -1.1, 0.3, cfg.seg(40)),
        cyl_y(u_, z, 2.3, -1.4, -0.9, cfg.seg(40)),
        sphere(0.9, cfg.seg(16)).scale(1.0, 0.7, 1.0).translate(u_, -1.5, z),
    ];
    for s in [-1.0, 1.0] {
        let (p0, p1) = ([u_ - s * 5.0, -rs + 0.25, z - 5.0], [u_ + s * 4.4, -rs + 0.25, z + 4.4]);
        a.push(rod(V3(p0), V3(p1), rs, cfg.seg(12)));
        let tip = [u_ + s * 6.0, -rs + 0.25, z + 6.0];
        a.push(hull(&[at(&sphere(rs + 0.35, cfg.seg(12)), V3(p1)), at(&sphere(rt, cfg.seg(10)), V3(tip))]));
    }
    wt_xf(&union(&a), 270.0)
}

/// Goatskin water bag hung from a peg on the right face.
fn wt_waterskin(cfg: &Cfg) -> Manifold {
    let (u_, z) = (-5.6, 23.0);
    let peg = cyl_y(u_, z + 6.0, 0.6, -1.6, 0.5, cfg.seg(12));
    let bag = hull(&[
        sphere(2.1, cfg.seg(24)).scale(1.0, 0.6, 1.0).translate(u_, -0.6, z),
        sphere(1.6, cfg.seg(24)).scale(1.0, 0.6, 1.0).translate(u_ + 0.4, -0.6, z + 2.4),
    ]);
    let neck = cyl(u_ + 0.6, -0.9, z + 3.4, 0.7, 1.3, cfg.seg(12));
    let strap = rod(v(u_ + 0.6, -0.9, z + 4.5), v(u_, -1.2, z + 6.0), cfg.pick(0.4, 0.55), cfg.seg(10));
    wt_xf(&union(&[peg, bag, neck, strap]), 90.0)
}

fn wt_ladder(cfg: &Cfg) -> Manifold {
    let p0 = [0.0, wt_lad_y(PH), PH - 0.2];
    let p1 = [0.0, wt_lad_y(WT_ZD), WT_ZD];
    ladder(cfg, p0, p1, WT_LW, WT_RUNGS, 0.65, 0.5, 2.5)
}

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(field(cfg, ops, 0.11, 0.6))
}

/// Height of rung k (from 1).
fn rung(k: i64) -> f64 {
    PH - 0.2 + (WT_ZD - PH + 0.2) * k as f64 / (WT_RUNGS as f64 + 1.0)
}

/// Middle line and radii of the cobra, from the tip of the tail in the sand to the neck. It passes behind the odd rungs and in
/// front of the even ones.
fn cobra_line(cfg: &Cfg) -> (Vec<V3>, Vec<f64>) {
    let tip = cfg.r_haft(0.45);
    let thick = |z: f64| interp(z, &[PH, 7.0, 22.0, 42.0, 53.0], &[tip + 0.03, 0.72, 0.9, 0.9, 0.75]);
    // on the sand, then between the wall and the right rail
    let mut way = vec![v(9.0, -11.3, PH + 0.3), v(6.9, -11.75, PH + 0.35), v(4.7, -11.35, PH + 0.4), v(2.7, -10.9, PH + 0.8), v(1.5, -10.85, 4.6)];
    for k in 1..=10 {
        let z = rung(k);
        let r = thick(z);
        let y = if k % 2 == 1 {
            // against the wall
            -wt_h(z) - r + 0.1
        } else {
            (wt_lad_y(z) - r - 0.3).max(0.15 + r - EDGE)
        };
        way.push(v(if k % 2 == 1 { 1.1 } else { -1.1 }, y, z));
    }
    way.push(HOOD + v(0.0, 0.55, -3.6));
    way.push(HOOD + v(0.0, 0.3, -1.4));
    let p = spline(&way, 6);
    let r = p.iter().map(|q| thick(q[2])).collect();
    (p, r)
}

/// Where the cobra's neck meets its head, in the ladder well.
const HOOD: V3 = v(0.0, -10.2, 57.2);

/// The cobra on the ladder. It climbs with its belly to the wall: from the front one sees the back of its hood, with the two eyes
/// on it, and the top of its head. It looks up through the ladder well.
fn cobra(cfg: &Cfg) -> Vec<Op> {
    let (p, r) = cobra_line(cfg);
    let front = v(0.0, -1.0, 0.0);
    let mut o = vec![add(Serpent::new(cfg, p, r, 0.0, move |t| if t < 0.12 { v(0.0, -0.3, 1.0) } else { front }), 0.0)];
    o.extend(hood(cfg, &facing(HOOD, -front, v(0.0, 0.0, 1.0), 0.72), 2.6));
    o.extend(head(cfg, &facing(HOOD + v(0.0, -0.25, 0.9), v(0.0, -0.12, 1.0), front, 0.68), 0.0));
    o
}

fn wt_base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let plate = sand_plate(cfg, -HALF, HALF, -HALF, HALF, rng, &[[0.0, 0.0, WT_HB + 1.0]], &[[-11.8, 11.8, -11.8, 11.8]], 2.4);
    let peb = pebbles(cfg, &corners(PH, 9.8, 10.8), rng, 8.0);
    let body = frustum_rr(cfg, WT_HB, WT_HT, WT_RB, WT_RT, PH - 0.3, WT_ZT);
    let cav = frustum_rr(cfg, wt_h(PH + FL) - T, wt_h(WT_ZT + 1.0) - T, 0.4, 0.4, PH + FL, WT_ZT + 1.0);
    let ih = WT_HT - T;
    let lipm = lip(cfg, -ih, ih, -ih, ih, WT_ZT, 0.0);
    let [adds, cuts] = wt_faces(cfg, rng);
    let tower = diff(&union(&[vec![&body - &cav, lipm], adds].concat()), &cuts);
    let lad = wt_ladder(cfg);
    let ties = {
        let mut list = Vec::new();
        for z in [20.0, 42.0] {
            for s in [-1.0, 1.0] {
                list.push(rod(v(s * WT_LW / 2.0, wt_lad_y(z), z), v(s * WT_LW / 2.0, -wt_h(z) + 0.8, z), 0.5, cfg.seg(24)));
            }
        }
        list
    };
    union(&[vec![plate, peb, tower, lad, wt_shield(cfg), wt_waterskin(cfg), sculpted(cfg, &cobra(cfg))], ties].concat())
}

fn wt_wedges(span: f64, z1: f64) -> Manifold {
    let r = 20.0;
    let (a0, a1) = ((45.0 - span).to_radians(), (45.0 + span).to_radians());
    let cs = section(&[[0.0, 0.0], [r * a0.cos(), r * a0.sin()], [r * a1.cos(), r * a1.sin()]]);
    let w = Manifold::extrude(&cs, z1 - WT_ZD + 0.1).translate(0.0, 0.0, WT_ZD - 0.1);
    union(&(0..4).map(|k| w.rotate(0.0, 0.0, 90.0 * k as f64)).collect::<Vec<_>>())
}

/// What a meerkat does on its post.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Watch {
    /// shades its eyes with its right paw
    Shade,
    /// both paws on its belly, the head turned
    Gaze,
    /// asleep on its feet, the chin on its chest
    Sleep,
    /// the pup: points down at the ladder and squeaks
    Alarm,
}

/// The guards on the three merlons without the pole, and the pup on the pole.
fn guards() -> [(Watch, Local); 4] {
    let on = |deg: f64| {
        let m = rot(0.0, 0.0, deg);
        Local::new(m * v(0.0, -POST, 0.0) + v(0.0, 0.0, MERLON - 0.1), m, 1.0)
    };
    let pup = Local::new(v(POLE, POLE, POLE_TOP + 0.5), rot(0.0, 0.0, -26.0), 0.72);
    [(Watch::Shade, on(-45.0)), (Watch::Gaze, on(45.0)), (Watch::Sleep, on(-135.0)), (Watch::Alarm, pup)]
}

/// A meerkat, upright on the origin of k, looking toward -y, 6.3 units high.
fn meerkat(cfg: &Cfg, k: &Local, watch: Watch) -> Vec<Op> {
    let r = cfg.r_haft(0.45) / k.s;
    let least = |x: f64| cfg.r_feature(x * k.s) / k.s;
    let pup = watch == Watch::Alarm;
    let mut o = vec![
        add(k.ell([0.0, 0.1, 1.55], [1.1, 1.0, 1.45]), 0.0),
        add(k.cone([0.0, 0.05, 2.0], [0.0, -0.1, 4.1], 0.92, 0.72), 0.3),
        add(k.cone([0.0, -0.1, 4.1], [0.0, -0.15, 5.1], 0.62, 0.6), 0.2),
    ];
    // tail: a third leg on the next step of the merlon, or round the pole
    o.push(add(
        if pup {
            k.vine(&[[0.0, 0.8, 0.7], [0.5, 1.1, -0.5], [0.85, 0.5, -1.6], [0.6, -0.5, -2.5]], &[r + 0.05, r, r, r])
        } else {
            k.vine(&[[0.0, 0.75, 0.9], [0.9, 0.95, 0.35], [1.8, 0.85, -0.35], [2.2, 0.5, -1.05]], &[r + 0.05, r, r, r])
        },
        0.15,
    ));
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([0.65 * s, -0.25, 0.95], [0.52, 0.8, 0.85]), 0.2));
        o.push(add(k.ell([0.6 * s, -0.7, 0.3], [0.48, 0.75, 0.42]), 0.1));
    }
    // shoulder, elbow, paw
    let belly = |s: f64| [[0.6 * s, -0.25, 3.9], [1.05 * s, -0.55, 2.9], [0.4 * s, -1.0, 2.5]];
    let arms = match watch {
        Watch::Shade => [[[-0.6, -0.25, 3.9], [-1.5, -0.85, 4.6], [-0.75, -1.15, 5.95]], belly(1.0)],
        Watch::Gaze => [belly(-1.0), belly(1.0)],
        Watch::Sleep => [[[-0.6, -0.25, 3.9], [-1.05, -0.3, 2.9], [-0.95, -0.7, 1.8]], [[0.6, -0.25, 3.9], [1.05, -0.3, 2.9], [0.95, -0.7, 1.8]]],
        Watch::Alarm => [[[-0.6, -0.25, 3.9], [-1.15, -1.1, 3.4], [-1.05, -2.4, 2.8]], belly(1.0)],
    };
    for [a, b, c] in arms {
        o.push(add(k.cone(a, b, r + 0.05, r), 0.15));
        o.push(add(k.cone(b, c, r, r), 0.06));
        o.push(add(k.sphere(c, r + 0.07), 0.05));
    }
    // (pitch, turn) of the head; a positive pitch looks down
    let (pitch, turn) = match watch {
        Watch::Shade => (-4.0, 0.0),
        Watch::Gaze => (-10.0, 42.0),
        Watch::Sleep => (42.0, 8.0),
        Watch::Alarm => (30.0, 0.0),
    };
    let h = Local::new(k.p(0.0, -0.2, 5.4), k.r * rot(0.0, 0.0, turn) * rot(pitch, 0.0, 0.0), k.s);
    o.push(add(h.ell([0.0, 0.0, 0.0], [0.9, 0.88, 0.8]), 0.15));
    o.push(add(h.cone([0.0, -0.5, -0.1], [0.0, -1.45, -0.2], 0.55, least(0.3)), 0.15));
    if pup {
        // lower jaw, wide open
        o.push(add(h.cone([0.0, -0.3, -0.5], [0.0, -0.95, -1.15], 0.45, least(0.3)), 0.08));
    }
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([0.85 * s, 0.25, 0.2], [least(0.32), least(0.3), 0.42]), 0.06));
        if watch == Watch::Sleep {
            // closed lids
            if !cfg.fdm {
                o.push(sub(h.vine(&[[0.2 * s, -0.86, 0.1], [0.45 * s, -0.8, 0.0], [0.7 * s, -0.58, 0.1]], &[0.11; 3]), 0.02));
            }
        } else {
            o.push(add(h.sphere([0.43 * s, -0.66, 0.24], least(0.27)), 0.03));
            if !cfg.fdm {
                o.push(sub(h.sphere([0.5 * s, -0.96, 0.28], 0.14 / k.s), 0.02));
            }
        }
    }
    o
}

/// Signal pole on the back-right merlon, with a pennant in the resin build. It carries the pup.
fn wt_flag(cfg: &Cfg) -> Manifold {
    let (x, y) = (POLE, POLE);
    let (z0, zt) = (WT_ZD + 6.0, POLE_TOP);
    let pole = cyl(x, y, z0, cfg.pick(0.75, 0.95), zt - z0, cfg.seg(16));
    let knob = sphere(cfg.pick(0.9, 1.1), cfg.seg(16)).translate(x, y, zt);
    let mut parts = vec![pole, knob];
    if !cfg.fdm {
        let t = 0.8;
        parts.push(hull(&[
            bx(x - 0.8, x + 0.1, y - t / 2.0, y + t / 2.0, zt - 5.5, zt - 0.6),
            bx(x - 7.0, x - 6.6, y - t / 2.0, y + t / 2.0, zt - 2.6, zt - 2.0),
        ]));
    }
    union(&parts)
}

fn wt_top(cfg: &Cfg) -> Manifold {
    let z0 = WT_ZT;
    // concentric corner radius keeps the corbel at 45 degrees all round
    let rp = WT_RT + WT_CB;
    let corb = hull(&[
        rbox(cfg, -WT_HT, WT_HT, -WT_HT, WT_HT, z0, z0 + 0.01, WT_RT),
        rbox(cfg, -WT_HP, WT_HP, -WT_HP, WT_HP, z0 + WT_CB - 0.01, z0 + WT_CB, rp),
    ]);
    let slab = rbox(cfg, -WT_HP, WT_HP, -WT_HP, WT_HP, z0 + WT_CB - 0.01, WT_ZD, rp);
    let band = &rbox(cfg, -WT_HP, WT_HP, -WT_HP, WT_HP, WT_ZD - 0.1, WT_ZD + 8.0, rp)
        - &cyl(0.0, 0.0, WT_ZD - 1.0, WT_RIN, 10.0, cfg.seg(192));
    let merl = union(&[
        &band ^ &wt_wedges(18.0, WT_ZD + 4.0),
        &band ^ &wt_wedges(11.0, WT_ZD + 5.4),
        &band ^ &wt_wedges(5.0, WT_ZD + 6.8),
    ]);
    // palm-trunk beam ends carrying the platform, out of the corbel (the front pair flank the ladder well)
    let (zb, rb) = (z0 + 2.2, 1.0);
    let mut beams: Vec<Manifold> = Vec::new();
    for turn in [0.0, 90.0, 180.0, 270.0] {
        for u_ in if turn == 0.0 { vec![-6.4, 6.4] } else { vec![-6.4, 0.0, 6.4] } {
            let b = cyl_y(u_, zb, rb, -(WT_HT + 3.6), -(WT_HT - 1.0), cfg.seg(48));
            beams.push(b.rotate(0.0, 0.0, turn));
        }
    }
    let ih = WT_HT - T;
    let groove = lip(cfg, -ih, ih, -ih, ih, z0, lip_gap(cfg));
    let [hx0, hx1, hy0, hy1] = WT_HOLE;
    let hole = bx(hx0, hx1, hy0, hy1, z0 - 1.0, WT_ZD + 1.0);
    let cw = cfg.pick(1.0, 1.4);
    let coping = &diff(
        &rbox(cfg, hx0 - cw, hx1 + cw, -WT_HP - 1.0, hy1 + cw, WT_ZD - 0.1, WT_ZD + 0.5, 0.6),
        &[bx(hx0, hx1, hy0, hy1, z0, WT_ZD + 2.0)],
    ) ^ &rbox(cfg, -WT_HP, WT_HP, -WT_HP, WT_HP, z0, WT_ZD + 1.0, rp);
    let mut out = vec![diff(&union(&[vec![corb, slab, merl], beams].concat()), &[groove, hole]), coping, wt_flag(cfg)];
    out.extend(guards().iter().map(|(watch, k)| sculpted(cfg, &meerkat(cfg, k, *watch))));
    union(&out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    fn cfgs() -> [Cfg; 2] {
        [false, true].map(|fdm| Cfg { draft: true, fdm, ..Cfg::default() })
    }

    fn hit(a: &Manifold, b: &Manifold) -> f64 {
        (a ^ b).volume()
    }

    /// One body, without a sealed hollow (which would be a body with a negative volume).
    fn whole(m: &Manifold) -> bool {
        let parts = m.decompose();
        parts.iter().filter(|b| b.volume() > 0.01).count() == 1 && parts.iter().all(|b| b.volume() > -1e-3)
    }

    /// The cobra lies on the sand, holds on to every rung it passes, and stays on the square and clear of the platform.
    #[test]
    fn the_cobra_climbs_the_ladder() {
        for cfg in &cfgs() {
            let fdm = cfg.fdm;
            let m = sculpted(cfg, &cobra(cfg));
            let b = bounds(&m);
            assert!(whole(&m), "{b:.2?}, fdm {fdm}");
            assert!(b[1] > -12.7 && b[2] > 0.5 && b[2] < PH, "{b:.2?}, fdm {fdm}");
            let lad = wt_ladder(cfg);
            for k in 1..=11 {
                let z = rung(k);
                let near = &lad ^ &bx(-1.9, 1.9, -13.0, 0.0, z - 1.0, z + 1.0);
                assert!(hit(&m, &near) > 0.05, "rung {k}: {:.3}, fdm {fdm}", hit(&m, &near));
            }
            // it may lean on the wall, not run inside it
            let wall = frustum_rr(cfg, WT_HB, WT_HT, WT_RB, WT_RT, PH, WT_ZT);
            assert!(hit(&m, &wall) < 0.05 * m.volume(), "{:.2} of {:.2}, fdm {fdm}", hit(&m, &wall), m.volume());
            // head and hood pass through the ladder well and end below the deck
            let up = &m ^ &bx(-20.0, 20.0, -20.0, 20.0, WT_ZT, 99.0);
            let u = bounds(&up);
            assert!(u[0] > WT_HOLE[0] + 0.5 && u[3] < WT_HOLE[1] - 0.5 && u[4] < WT_HOLE[3] - 0.3 && u[5] < WT_ZD, "{u:.2?}, fdm {fdm}");
            assert!(whole(&union(&[m, lad, wall])), "fdm {fdm}");
        }
    }

    /// The way of the cobra has no kink.
    #[test]
    fn the_cobra_bends_smoothly() {
        for cfg in &cfgs() {
            crate::kits::yuan_ti::assert_smooth(&cobra_line(cfg).0);
        }
    }

    /// Every guard is one body with its feet on its post, stays on the square and leaves the deck to a 25 mm base.
    #[test]
    fn the_guards_stand_on_their_posts() {
        for cfg in &cfgs() {
            let fdm = cfg.fdm;
            let base = cyl(0.0, 0.0, WT_ZD, 12.5, 30.0, 96);
            for (watch, k) in guards() {
                let m = sculpted(cfg, &meerkat(cfg, &k, watch));
                let b = bounds(&m);
                assert!(whole(&m), "{watch:?} {b:.2?}, fdm {fdm}");
                assert!(b[0] > -12.7 && b[1] > -12.7 && b[3] < 12.7 && b[4] < 12.7, "{watch:?} {b:.2?}, fdm {fdm}");
                if watch == Watch::Alarm {
                    // high over the deck, like the pennant
                    assert!(b[2] > MERLON + 5.0, "{b:.2?}, fdm {fdm}");
                    assert!(hit(&m, &wt_flag(cfg)) > 0.5, "fdm {fdm}");
                    continue;
                }
                assert!(hit(&m, &base) < 1e-3, "{watch:?}: {:.3} over the deck, fdm {fdm}", hit(&m, &base));
                let merlon = &bx(-EDGE, EDGE, -EDGE, EDGE, WT_ZD, MERLON) ^ &(&wt_wedges(5.0, MERLON) + &wt_wedges(11.0, WT_ZD + 5.4));
                for s in [-1.0, 1.0] {
                    let p = k.p(0.6 * s, -0.7, 0.0);
                    let foot = &m ^ &cyl(p[0], p[1], MERLON - 0.2, 0.5, 0.6, 24);
                    assert!(hit(&foot, &merlon) > 0.02, "{watch:?}, foot {s}: {:.3}, fdm {fdm}", hit(&foot, &merlon));
                }
                let tip = k.p(2.2, 0.5, -1.05);
                let tail = &m ^ &bx(tip[0] - 0.7, tip[0] + 0.7, tip[1] - 0.7, tip[1] + 0.7, tip[2] - 0.7, tip[2] + 0.7);
                assert!(hit(&tail, &merlon) > 0.02, "{watch:?}, tail: {:.3}, fdm {fdm}", hit(&tail, &merlon));
            }
        }
    }
}
