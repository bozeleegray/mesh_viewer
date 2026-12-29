//! Goblinoid War Camp (#189): gear of the soldiers and of the smiths, on top of `kits::war`. A ridge tent of hides, bedrolls
//! and packs, straw dummies, pell posts, archery butts, a war drum; a furnace with a tusked mouth, bellows, an anvil on a
//! stump, casting molds and a heap of scrap. No Python original.
//!
//! Every part stands on z = 0 at the origin and faces -Y unless it says otherwise.
use crate::geom::{V3, linspace, v};
use crate::kits::infernal::{flame, horned_skull};
use crate::kits::steppe_camp::{loft, rock};
use crate::kits::underdark::lathe;
use crate::kits::village::{
    at, bx, ccw, chain, cone, cyl, cyl_x, cyl_y, diff, hull, on_face, prism, relief_slab, section, sphere, torus, union,
};
use crate::kits::village_props::anvil;
use crate::kits::war::{along, clan_mark, cleaver, iron_plate, log, put, round_shield, stake, tie, tusk};
use crate::rng::Rng;
use crate::{Cfg, Manifold};
use std::f64::consts::PI;

// ---- tent

/// Ridge tent of a soldier: half width at the ground and at the eave, half length, height of the eave and of the ridge.
pub const TENT_W: f64 = 9.4;
const TENT_E: f64 = 8.7;
pub const TENT_L: f64 = 7.8;
const EAVE: f64 = 20.0;
pub const TENT_H: f64 = 40.0;
/// Thickness of the hides below their folds, and of the two gables.
const HIDE: f64 = 1.6;
pub const TENT_GABLE: f64 = 1.8;
/// Where the ropes come down the sides: distances from the middle of the tent.
pub const ROPES: [f64; 4] = [-5.4, -1.8, 1.8, 5.4];
/// The ropes on the left side are this far behind those places, on the right side this far in front.
pub const STAGGER: f64 = 1.1;

/// Half the clear width inside the tent at the ground.
pub fn tent_room() -> f64 {
    TENT_W - HIDE
}

/// Sheet of hide in the XY plane, y from s0 to s1: folds over z = 0.5, 1 mm of it below z = 0, with a sewn seam at each x
/// of `seams` and patches (x, y, radius).
fn hide(cfg: &Cfg, rng: &mut Rng, half: f64, [s0, s1]: [f64; 2], seams: &[f64], patches: &[[f64; 3]]) -> Manifold {
    let w: Vec<[f64; 4]> = (0..3)
        .map(|_| [rng.uniform(0.5, 1.1), rng.uniform(-0.25, 0.25), rng.uniform(0.0, 6.0), rng.uniform(0.07, 0.12)])
        .collect();
    let top = |x: f64, s: f64| 0.5 + w.iter().map(|w| w[3] * (w[0] * x + w[1] * s + w[2]).sin()).sum::<f64>();
    let step = cfg.vox(cfg.pick(0.6, 0.9));
    let grid = |a: f64, b: f64| linspace(a, b, ((b - a) / step) as usize + 2).collect::<Vec<f64>>();
    let mut out = vec![relief_slab(&grid(-half, half), &grid(s0, s1), -1.0, top)];
    let bar = sphere(1.0, 10).scale(cfg.pick(0.9, 1.2), cfg.pick(0.36, 0.55), cfg.pick(0.45, 0.6));
    for &x in seams {
        let n = ((s1 - s0) / cfg.pick(2.2, 3.4)) as usize;
        let on = |t: f64| v(x + 0.25 * (5.0 * t + x).sin(), s0 + 0.6 + (s1 - s0 - 1.2) * t, 0.0);
        let on = |t: f64| on(t).with_z(top(on(t)[0], on(t)[1]));
        out.push(chain(&(0..=n).map(|i| on(i as f64 / n as f64)).collect::<Vec<_>>(), &[cfg.pick(0.35, 0.5)], 8));
        out.extend((0..n).map(|i| at(&bar, on((i as f64 + 0.5) / n as f64))));
    }
    for &[x, s, r] in patches {
        let a0 = rng.uniform(0.0, 6.0);
        let poly: Vec<[f64; 2]> = (0..5)
            .map(|i| {
                let (a, d) = (a0 + 2.0 * PI * i as f64 / 5.0, r * rng.uniform(0.85, 1.1));
                [x + d * a.cos(), s + d * a.sin()]
            })
            .collect();
        let up = cfg.pick(0.45, 0.6);
        let sheet = relief_slab(&grid(x - 1.2 * r, x + 1.2 * r), &grid(s - 1.2 * r, s + 1.2 * r), -0.4, |x, s| top(x, s) + up);
        out.push(&sheet ^ &Manifold::extrude(&section(&ccw(&poly)), 4.0));
        for (i, p) in poly.iter().enumerate() {
            let q = poly[(i + 1) % 5];
            for t in [0.25, 0.75] {
                let (px, ps) = (p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t);
                let across = (q[1] - p[1]).atan2(q[0] - p[0]).to_degrees() + 90.0;
                out.push(at(&bar.rotate(0.0, 0.0, across), v(px, ps, top(px, ps) + 0.6 * up)));
            }
        }
    }
    union(&out)
}

/// Ridge tent of stitched hides that lifts off its floor; its door is 4.8 mm wide at a height of 31 mm and 8.6 mm at the
/// ground. Two crossed poles in front carry the ridge pole. `tally`: strokes painted on each slope.
pub fn soldier_tent(cfg: &Cfg, rng: &mut Rng, tally: usize, mark: usize) -> Manifold {
    // built with the ridge along X and the door at +X
    let (l, h) = (TENT_L, TENT_H);
    let outer = [[-TENT_W, 0.0], [TENT_W, 0.0], [TENT_E, EAVE], [0.0, h], [-TENT_E, EAVE]];
    let slope = (h - EAVE).atan2(TENT_E);
    let up = HIDE / slope.cos();
    let e = TENT_E - HIDE;
    let ze = h - up - e * slope.tan();
    let inner = [[-tent_room(), -1.0], [tent_room(), -1.0], [e, ze], [0.0, h - up], [-e, ze]];
    let core = diff(&prism(&outer, -l, l), &[prism(&inner, -l + TENT_GABLE, l - TENT_GABLE)]);
    let mut skins = vec![core];
    let lean = EAVE.atan2(TENT_W - TENT_E).to_degrees();
    let len = TENT_E.hypot(h - EAVE);
    for back in [false, true] {
        let turned = |m: &Manifold| if back { m.rotate(0.0, 0.0, 180.0) } else { m.clone() };
        let wall = hide(cfg, rng, l, [0.0, EAVE], &[0.0], &[[if back { 3.6 } else { -3.6 }, 9.6, 2.2]]);
        skins.push(turned(&wall.rotate(lean, 0.0, 0.0).translate(0.0, -TENT_W, 0.0)));
        let mut roof = vec![hide(cfg, rng, l + 0.8, [-0.8, len], &[-4.2, 4.2], &[[6.2 * if back { 1.0 } else { -1.0 }, 14.0, 1.9]])];
        for k in 0..tally {
            let x = 1.7 * (k as f64 - (tally as f64 - 1.0) / 2.0);
            let w = cfg.pick(0.45, 0.6);
            roof.push(bx(-w, w, -3.2, 3.2, -0.4, 1.3).rotate(0.0, 0.0, 9.0).translate(x, 11.0, 0.0));
        }
        skins.push(turned(&union(&roof).rotate(slope.to_degrees(), 0.0, 0.0).translate(0.0, -TENT_E, EAVE)));
    }
    let outline = prism(&outer, -4.0, 4.0).rotate(0.0, 0.0, 90.0);
    let on = |m: &Manifold, face: &str| on_face(m, face, 2.0 * l, 2.0 * TENT_W);
    for face in ["left", "right"] {
        let seams: &[f64] = if face == "left" { &[-4.4, 4.4] } else { &[-6.9, 6.9] };
        let sheet = hide(cfg, rng, TENT_W, [0.0, h], seams, &[]).rotate(90.0, 0.0, 0.0);
        skins.push(on(&(&sheet ^ &outline), face));
    }
    let door = [[-4.3, -1.0], [4.3, -1.0], [3.9, 20.0], [2.4, 31.4], [0.0, 35.0], [-2.4, 31.4], [-3.9, 20.0]];
    let mut out = vec![diff(&union(&skins), &[prism(&door, l - TENT_GABLE - 0.4, l + 6.0)])];
    // the ridge pole reaches through the crossed poles
    out.push(log(cfg, v(-l - 0.8, 0.0, h + 0.2), v(l + 2.8, 0.0, h + 0.4), 1.3, rng));
    let mut front = Vec::new();
    for q in [-1.0, 1.0] {
        front.push(log(cfg, v(q * 9.0, -1.15, 0.0), v(-q * 0.6, -1.15, 51.2), 0.95, rng));
        // flap rolled back along the edge of the door
        let roll = [v(q * 5.0, -0.9, 0.85), v(q * 4.7, -1.0, 10.0), v(q * 4.6, -1.0, 20.0), v(q * 3.1, -0.9, 30.6)];
        front.push(chain(&roll, &[0.85, 0.85, 0.8, 0.7], cfg.seg(16)));
        front.push(tie(cfg, v(q * 4.7, -1.0, 10.0), v(0.0, 0.0, 1.0), 0.85));
        // ropes over the hides, held down by the pegs in the ground
        let r = cfg.pick(0.42, 0.55);
        for p in ROPES {
            let x = p - q * STAGGER;
            out.push(chain(&[v(x, q * (TENT_E + 0.5), EAVE), v(x, q * (TENT_W + 0.45), 0.9)], &[r], 10));
            out.push(sphere(0.75, 12).translate(x, q * (TENT_W + 0.4), 0.95));
        }
        out.push(chain(&[v(-l - 0.5, q * (TENT_E + 0.45), EAVE), v(l + 0.5, q * (TENT_E + 0.45), EAVE)], &[cfg.pick(0.5, 0.6)], 10));
        let hem = &chain(&[v(-l, q * (TENT_W + 0.1), 0.6), v(l, q * (TENT_W + 0.1), 0.6)], &[0.7], 12) ^ &bx(-20.0, 20.0, -20.0, 20.0, 0.0, 5.0);
        out.push(hem);
    }
    front.push(horned_skull(cfg, 0.0, -1.3, 35.8, 1.5, 0.0, true));
    front.push(bx(-1.0, 1.0, -1.6, 0.6, 36.2, 38.0));
    front.push(sphere(1.5, 14).translate(0.0, -1.15, 48.0));
    out.push(on(&union(&front), "right"));
    out.push(on(&clan_mark(cfg, mark, 3.4).translate(0.0, -0.8, 14.0), "left"));
    let m = &union(&out) ^ &bx(-20.0, 20.0, -20.0, 20.0, 0.0, 70.0);
    m.rotate(0.0, 0.0, -90.0)
}

/// Rolled blanket along X, l long, with two straps.
pub fn bedroll(cfg: &Cfg, l: f64, r: f64) -> Manifold {
    let s = cfg.seg(28);
    let mut m = cyl_x(0.0, r, r, -l / 2.0, l / 2.0, s);
    if !cfg.fdm {
        let grooves = [-1.0, 1.0].map(|q| torus(0.55 * r, 0.16, 6, 20).rotate(0.0, 90.0, 0.0).translate(q * l / 2.0, 0.0, r));
        m = diff(&m, &grooves);
    }
    let strap = |x: f64| cyl_x(0.0, r, r + 0.25, x - 0.45, x + 0.45, s);
    &union(&[m, strap(-0.27 * l), strap(0.27 * l)]) ^ &bx(-l, l, -9.0, 9.0, 0.0, 9.0)
}

/// Soldier's pack, 3.4 mm wide, with a flap, two straps and a bedroll tied on top; 6 mm high.
pub fn pack(cfg: &Cfg) -> Manifold {
    let b = |x: f64, y: f64, z: f64, r: f64| sphere(r, 12).translate(x, y, z);
    let mut body = Vec::new();
    let mut flap = Vec::new();
    for q in [-1.0, 1.0] {
        body.extend([b(q * 1.1, -0.6, 0.6, 0.6), b(q * 1.1, 0.7, 0.6, 0.6), b(q * 1.0, -0.6, 3.4, 0.6), b(q * 1.0, 0.7, 3.4, 0.6)]);
        flap.extend([b(q * 1.15, 0.6, 3.8, 0.5), b(q * 1.15, -0.9, 3.7, 0.5), b(q * 0.95, -1.1, 2.2, 0.4)]);
    }
    let mut out = vec![hull(&body), hull(&flap), bedroll(cfg, 4.4, 1.05).translate(0.0, 0.1, 3.9)];
    let w = cfg.pick(0.32, 0.5);
    for q in [-1.0, 1.0] {
        out.push(bx(q * 0.75 - w, q * 0.75 + w, -1.75, 0.0, 0.5, 3.6));
    }
    &union(&out) ^ &bx(-9.0, 9.0, -9.0, 9.0, 0.0, 9.0)
}

// ---- training

/// A bundle of straw stalks that spread from a to b, r wide at b.
fn straw(cfg: &Cfg, a: V3, b: V3, r: f64, n: usize, rng: &mut Rng) -> Manifold {
    let d = (b - a).unit();
    let u = d.cross(v(0.31, 0.2, 0.93)).unit();
    let w = d.cross(u);
    let stalks = (0..n).map(|i| {
        let t = 2.0 * PI * (i as f64 + rng.uniform(-0.2, 0.2)) / n as f64;
        let side = u * t.cos() + w * t.sin();
        let end = b + side * r + d * rng.uniform(-0.5, 0.6);
        chain(&[a + side * (0.55 * r), end], &[cfg.pick(0.6, 0.75), cfg.pick(0.36, 0.52)], 8)
    });
    let mut out: Vec<Manifold> = stalks.collect();
    out.push(chain(&[a, b - d * 0.4], &[0.8 * r], cfg.seg(16)));
    union(&out)
}

/// Straw soldier on a post, 27 mm high, arms along X. `kind`: 0 with a shield and a cleaver, 1 with a horned skull for a
/// head, a clan mark on its chest and a cleaver through it, 2 has lost its head and an arm.
pub fn dummy(cfg: &Cfg, kind: usize, rng: &mut Rng) -> Manifold {
    let s = cfg.seg(28);
    let top = if kind == 2 { 21.6 } else { 23.0 };
    let mut out = vec![log(cfg, v(0.0, 0.0, 0.0), v(0.0, 0.0, top), 1.15, rng)];
    let arm = |q: f64| v(q * 6.4, 0.0, 17.2 + 0.5 * q);
    let cut = if kind == 2 { v(2.8, 0.0, 17.4) } else { arm(1.0) };
    out.push(log(cfg, arm(-1.0), cut, 0.9, rng));
    // trunk of straw in a sack, tied at the waist, and frayed at both ends
    let e = |z: f64, rx: f64, ry: f64, rz: f64| sphere(1.0, s).scale(rx, ry, rz).translate(0.0, 0.0, z);
    out.push(hull(&[e(16.4, 3.5, 2.5, 2.4), e(12.6, 2.7, 2.2, 1.6)]));
    out.push(hull(&[e(12.6, 2.6, 2.1, 1.4), e(10.0, 3.1, 2.6, 1.0)]));
    for (z, k) in [(12.6, 2.45), (15.2, 3.05)] {
        out.push(torus(k, cfg.pick(0.45, 0.6), 8, s).scale(1.12, 0.84, 1.0).translate(0.0, 0.0, z));
    }
    out.push(straw(cfg, v(0.0, 0.0, 10.4), v(0.0, 0.0, 6.6), 2.7, cfg.choose(16, 10), rng));
    for q in [-1.0, 1.0] {
        if q > 0.0 && kind == 2 {
            out.push(straw(cfg, v(2.6, 0.0, 17.4), v(4.4, 0.0, 17.0), 1.2, 7, rng));
            continue;
        }
        out.push(chain(&[v(q * 2.4, 0.0, 17.3), v(q * 4.6, 0.0, 17.2 + 0.4 * q)], &[1.6, 1.35], s));
        out.push(straw(cfg, v(q * 4.2, 0.0, 17.2 + 0.3 * q), v(q * 6.0, 0.0, 17.2 + 0.5 * q), 1.25, 7, rng));
        out.push(tie(cfg, v(q * 4.4, 0.0, 17.2 + 0.35 * q), v(1.0, 0.0, 0.0), 1.3));
    }
    let face = |y: f64| {
        let r = cfg.pick(0.34, 0.5);
        let p = |x: f64, z: f64| v(x, y, z);
        // eyes sewn as crosses and a crooked mouth
        let mut m = vec![chain(&[p(-1.2, 22.0), p(-0.3, 22.4), p(0.5, 21.9), p(1.2, 22.3)], &[r], 8)];
        for q in [-1.0, 1.0] {
            m.push(chain(&[p(q * 0.9 - 0.5, 23.6), p(q * 0.9 + 0.5, 24.6)], &[r], 8));
            m.push(chain(&[p(q * 0.9 - 0.5, 24.6), p(q * 0.9 + 0.5, 23.6)], &[r], 8));
        }
        union(&m)
    };
    match kind {
        0 => {
            // sack for a head, its neck tied, in an old iron cap
            out.push(hull(&[e(23.2, 2.3, 2.2, 2.2), e(20.6, 1.5, 1.4, 1.0)]));
            out.push(torus(1.5, cfg.pick(0.45, 0.6), 8, s).translate(0.0, 0.0, 20.2));
            out.push(face(-1.95));
            let cap = lathe(cfg, &[[0.0, 0.0], [2.9, 0.0], [2.9, 0.8], [2.3, 1.1], [1.5, 2.2], [0.5, 3.0], [0.5, 4.2], [0.0, 4.2]], 0.0, 0.0, 24.4, 36);
            out.push(cap);
            out.push(round_shield(cfg, 3.4).translate(5.0, -1.5, 16.6));
            out.push(cleaver(cfg, 12.0).rotate(0.0, -8.0, 0.0).translate(-6.0, -0.2, 14.6));
        }
        1 => {
            out.push(horned_skull(cfg, 0.0, 0.2, 20.2, 2.0, 6.0, true));
            out.push(cyl(0.0, 0.0, 18.0, 1.5, 3.4, s));
            out.push(clan_mark(cfg, 2, 1.7).translate(0.0, -2.3, 16.6));
            // run through from the side: only the grip and the point stand out
            out.push(along(&cleaver(cfg, 13.0), v(6.0, -3.0, 13.2), v(-6.2, 2.4, 14.6)));
        }
        _ => {
            out.push(straw(cfg, v(0.0, 0.0, 18.4), v(0.0, 0.0, 21.4), 1.4, 8, rng));
            // its head lies at its feet
            let head = hull(&[sphere(2.1, s).translate(0.0, 0.0, 1.7), sphere(1.2, s).translate(2.2, 0.4, 1.2)]);
            let eyes = [-0.7, 0.9].map(|x| {
                let r = cfg.pick(0.34, 0.5);
                let p = |a: f64, b: f64| v(x + a, -2.0, 2.0 + b);
                union(&[chain(&[p(-0.4, -0.4), p(0.4, 0.4)], &[r], 8), chain(&[p(-0.4, 0.4), p(0.4, -0.4)], &[r], 8)])
            });
            let head = &union(&[vec![head], eyes.to_vec()].concat()) ^ &bx(-9.0, 9.0, -9.0, 9.0, 0.0, 9.0);
            out.push(head.translate(1.6, -3.0, 0.0));
        }
    }
    // stones round the foot
    for k in 0..4 {
        let a = 1.57 * k as f64 + 0.6;
        out.push(rock(cfg, 1.7 * a.cos(), 1.7 * a.sin(), 0.7, 1.3, rng, 0.9, 0.12));
    }
    &union(&out) ^ &bx(-20.0, 20.0, -20.0, 20.0, 0.0, 60.0)
}

/// Pell: a thick post, h high, hacked by blades, with rope round it; `stuck` leaves a cleaver in it.
pub fn pell(cfg: &Cfg, h: f64, stuck: bool, rng: &mut Rng) -> Manifold {
    let r = 1.9;
    let post = log(cfg, v(0.0, 0.0, 0.0), v(0.0, 0.0, h), r, rng);
    let cuts: Vec<Manifold> = (0..9)
        .map(|k| {
            // wedge whose edge goes into the wood
            let (d, w) = (rng.uniform(1.0, 1.3), rng.uniform(0.35, 0.6));
            let wedge = prism(&[[-3.0, -w * 2.6], [-d, 0.0], [-3.0, w * 2.6]], -3.0, 3.0);
            wedge.rotate(0.0, rng.uniform(-28.0, 28.0), rng.uniform(-70.0, 70.0) + 180.0 * (k % 3 / 2) as f64).translate(0.0, 0.0, h * (0.42 + 0.052 * k as f64))
        })
        .collect();
    let mut out = vec![diff(&post, &cuts)];
    for z in [0.24 * h, 0.24 * h + 1.3, 0.24 * h + 2.6, 0.95 * h] {
        out.push(tie(cfg, v(0.0, 0.0, z), v(0.0, 0.0, 1.0), r));
    }
    if stuck {
        out.push(along(&cleaver(cfg, 12.0), v(-9.4, -1.6, 0.8 * h), v(2.0, 0.4, 0.62 * h)));
    }
    for k in 0..5 {
        let a = 2.0 * PI * k as f64 / 5.0 + 0.3;
        out.push(rock(cfg, 2.5 * a.cos(), 2.5 * a.sin(), 0.7, 1.4, rng, 0.9, 0.12));
    }
    &union(&out) ^ &bx(-20.0, 20.0, -20.0, 20.0, 0.0, 60.0)
}

/// Arrow, l long, along +Z with its point at the origin: shaft and three feathers.
pub fn arrow(cfg: &Cfg, l: f64) -> Manifold {
    let (r, t) = (cfg.pick(0.42, 0.55), cfg.pick(0.32, 0.5));
    let feather = hull(&[bx(0.0, 0.3, -t, t, l - 3.2, l - 0.2), bx(0.0, 1.15, -t, t, l - 2.4, l - 0.5)]);
    let mut out = vec![cyl(0.0, 0.0, 0.0, r, l, 10)];
    out.extend((0..3).map(|k| feather.rotate(0.0, 0.0, 120.0 * k as f64 + 30.0)));
    union(&out)
}

/// Archery butt: a disc of coiled straw, 12.8 mm across, on an easel of three poles, with arrows at `shots` (across, up from
/// the middle). The disc is centered 2.2 mm behind its face, over the origin; the easel reaches 5.6 mm behind it.
pub fn butt(cfg: &Cfg, shots: &[[f64; 2]], rng: &mut Rng) -> Manifold {
    let (r, z, s) = (6.4, 11.2, cfg.seg(48));
    let mut out = vec![cyl_y(0.0, z, r - 0.5, -2.0, 2.2, s)];
    // turns of the straw rope on the face and round the edge
    let ring = |r: f64, k: f64, y: f64| torus(r, k, 10, s).rotate(90.0, 0.0, 0.0).translate(0.0, y, z);
    out.extend([1.7, 3.2, 4.7].map(|q| ring(q, 0.82, -1.85)));
    out.extend([-1.4, 0.1, 1.5].map(|y| ring(r - 0.8, 0.85, y)));
    out.push(sphere(1.0, 16).scale(1.0, 0.9, 1.0).translate(0.0, -1.95, z));
    // bindings across the turns
    for k in 0..8 {
        let a = 45.0 * k as f64 + 20.0;
        let w = cfg.pick(0.4, 0.55);
        out.push(hull(&[cyl_y(1.6, 0.0, w, -2.85, 0.0, 10), cyl_y(r - 0.6, 0.0, w, -2.85, 0.0, 10)]).rotate(0.0, a, 0.0).translate(0.0, 0.0, z));
    }
    for q in [-1.0, 1.0] {
        out.push(log(cfg, v(q * 6.2, 2.4, 0.0), v(-q * 0.8, 2.8, 20.6), 1.0, rng));
    }
    out.push(log(cfg, v(0.0, 4.6, 0.0), v(0.0, 2.6, 20.0), 1.0, rng));
    out.push(tie(cfg, v(0.0, 2.7, 18.2), v(0.0, 0.0, 1.0), 0.95));
    out.push(log(cfg, v(-6.6, 1.4, 4.4), v(6.6, 1.4, 4.7), 1.1, rng));
    for (i, &[x, u]) in shots.iter().enumerate() {
        let to = v(rng.uniform(-0.14, 0.14), -1.0, 0.1 + 0.05 * i as f64);
        let p = v(x, -0.8, z + u);
        out.push(along(&arrow(cfg, 8.4), p, p + to));
    }
    &union(&out) ^ &bx(-20.0, 20.0, -20.0, 20.0, 0.0, 60.0)
}

/// War drum, r in radius at its belly, h high, on three stub feet: a hide laced over a cask, with two beaters on it.
pub fn war_drum(cfg: &Cfg, r: f64, h: f64, rng: &mut Rng) -> Manifold {
    let s = cfg.seg(56);
    let (z0, r1) = (1.4, 0.9 * r);
    let mut out = vec![lathe(cfg, &[[0.0, 0.0], [0.76 * r, 0.0], [0.94 * r, 0.24 * h], [r, 0.5 * h], [0.97 * r, 0.78 * h], [r1, h], [0.0, h]], 0.0, 0.0, z0, 56)];
    // hide with a rolled edge, and the ring it is laced to
    let ring = |r: f64, z: f64| torus(r, cfg.pick(0.55, 0.65), 10, s).translate(0.0, 0.0, z0 + z);
    out.push(cyl(0.0, 0.0, z0 + h - 1.6, r1 + 0.45, 2.0, s));
    out.extend([ring(r1 + 0.4, h - 1.6), ring(0.9 * r, 0.2 * h)]);
    let n = 9;
    for k in 0..2 * n {
        let a = |i: usize| PI * i as f64 / n as f64;
        let p = |a: f64, r: f64, z: f64| v(r * a.cos(), r * a.sin(), z0 + z);
        let (hi, lo) = ((r1 + 0.4, h - 1.6), (0.92 * r, 0.2 * h));
        let (f, g) = if k % 2 == 0 { (hi, lo) } else { (lo, hi) };
        let mid = p((a(k) + a(k + 1)) / 2.0, r + 0.05, 0.5 * h);
        out.push(chain(&[p(a(k), f.0, f.1), mid, p(a(k + 1), g.0, g.1)], &[cfg.pick(0.38, 0.52)], 8));
    }
    for k in 0..3 {
        let a = 2.0 * PI * k as f64 / 3.0 + 0.5;
        out.push(log(cfg, v(0.8 * r * a.cos(), 0.8 * r * a.sin(), 0.0), v(0.66 * r * a.cos(), 0.66 * r * a.sin(), z0 + 1.2), 1.1, rng));
    }
    let zt = z0 + h + 0.4;
    for (x, y, a) in [(-0.6, 0.9, 24.0), (0.4, -1.0, -14.0)] {
        let stick = union(&[
            chain(&[v(-0.72 * r, 0.0, 0.35), v(0.5 * r, 0.0, 0.45)], &[cfg.pick(0.45, 0.6)], 10),
            sphere(1.15, 16).translate(0.5 * r, 0.0, 0.75),
        ]);
        out.push(put(&stick, x, y, zt, a));
    }
    union(&out)
}

// ---- smithy

/// Furnace of stones and clay in the shape of a head: about 17 mm wide, 16 mm deep, its chimney `h` high. The fire burns in
/// a mouth with tusks, 7.6 mm wide, whose face is at y = -8.2; the tusks reach 3.1 mm further.
pub fn furnace(cfg: &Cfg, h: f64, rng: &mut Rng) -> Manifold {
    let s = cfg.seg(56);
    let b = |x: f64, y: f64, z: f64, r: f64| sphere(r, cfg.seg(20)).translate(x, y, z);
    let body = loft(cfg, &[[0.0, 8.4, 7.4], [9.0, 8.2, 7.2], [17.0, 6.6, 6.0], [23.0, 4.4, 4.2], [h, 3.5, 3.5]], 56);
    let mut jaw = Vec::new();
    for q in [-1.0, 1.0] {
        jaw.extend([b(q * 5.2, -6.6, 1.4, 1.6), b(q * 5.4, -6.6, 11.0, 1.6), b(q * 3.6, -6.0, 15.6, 1.6), b(q * 5.6, -2.0, 1.4, 1.6), b(q * 4.4, -2.0, 15.4, 1.6)]);
    }
    let mut head = vec![body, hull(&jaw)];
    // courses of stones
    for (row, z) in [1.2, 4.4, 19.6, 22.6].into_iter().enumerate() {
        let (rx, ry, n) = [(8.3, 7.3, 15), (8.2, 7.2, 15), (5.6, 5.1, 11), (4.5, 4.3, 9)][row];
        for k in 0..n {
            let a = 2.0 * PI * (k as f64 + 0.5 * (row % 2) as f64) / n as f64;
            // the mouth stays free
            if row < 2 && a.sin() < -0.72 {
                continue;
            }
            head.push(rock(cfg, rx * a.cos(), ry * a.sin(), z, 1.9, rng, 0.9, 0.08));
        }
    }
    let mouth = union(&[
        hull(&[bx(-3.8, 3.8, -14.0, -2.4, 3.6, 8.6), bx(-0.6, 0.6, -14.0, -2.4, 8.6, 12.2)]),
        // eyes
        sphere(1.0, 16).scale(1.3, 1.3, 0.75).rotate(0.0, 24.0, 0.0).translate(2.6, -8.0, 14.2),
        sphere(1.0, 16).scale(1.3, 1.3, 0.75).rotate(0.0, -24.0, 0.0).translate(-2.6, -8.0, 14.2),
        cyl(0.0, 0.0, 25.0, 2.1, 80.0, s),
    ]);
    let mut out = vec![diff(&union(&head), &[mouth])];
    // lips, brows and the smoke-black rim of the chimney
    let y = -7.9;
    let lip = [v(-4.4, y, 3.4), v(-4.5, y, 8.8), v(-0.9, y - 0.2, 12.9), v(0.9, y - 0.2, 12.9), v(4.5, y, 8.8), v(4.4, y, 3.4), v(-4.4, y, 3.4)];
    out.push(chain(&lip, &[1.0], cfg.seg(16)));
    for q in [-1.0, 1.0] {
        out.push(chain(&[v(q * 0.9, -7.7, 14.6), v(q * 2.8, -8.0, 16.0), v(q * 4.8, -6.6, 16.8)], &[0.9, 1.0, 0.7], cfg.seg(16)));
        out.push(tusk(cfg, &[v(q * 3.9, y - 0.2, 3.6), v(q * 5.0, y - 2.2, 5.6), v(q * 5.0, y - 2.6, 8.8), v(q * 4.2, y - 2.2, 11.6)], 1.2));
        for (x, l) in [(1.0, 2.6), (2.7, 2.2)] {
            let z = if x < 2.0 { 12.4 } else { 10.6 };
            out.push(tusk(cfg, &[v(q * x, y - 0.3, z), v(q * x, y - 0.7, z - 0.6 * l), v(q * x, y - 0.5, z - l)], 0.65));
        }
    }
    out.push(torus(3.1, cfg.pick(0.8, 0.95), 10, s).translate(0.0, 0.0, h));
    out.push(cyl(0.0, 0.0, 0.62 * h, 4.4, 1.6, s));
    for k in 0..8 {
        let a = PI * k as f64 / 4.0;
        out.push(sphere(cfg.pick(0.5, 0.65), 10).translate(4.4 * a.cos(), 4.4 * a.sin(), 0.62 * h + 0.8));
    }
    // embers and fire
    out.push(hull(&[b(-2.6, -3.6, 3.4, 1.0), b(2.6, -3.6, 3.4, 1.0), b(-2.4, -7.2, 3.2, 0.8), b(2.4, -7.2, 3.2, 0.8)]));
    for (x, y) in [(-2.2, -6.6), (0.6, -7.0), (2.4, -5.4), (-0.8, -5.0)] {
        out.push(rock(cfg, x, y, 4.2, 1.0, rng, 0.9, 0.1));
    }
    out.push(flame(cfg, 0.0, -4.6, 3.9, 5.6, 1.7, rng, 5));
    &union(&out) ^ &bx(-20.0, 20.0, -20.0, 20.0, 0.0, 90.0)
}

/// Bellows that blow towards -X, 13 mm long: two boards with pleated hide between them, a stone on top, on two logs. The
/// nozzle ends at x = -7.6, 3.4 mm up.
pub fn bellows(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let s = cfg.seg(28);
    let z = 2.4;
    // a layer that opens by `a` degrees round the hinge at x = -4.6
    let layer = |a: f64, k: f64, t: f64| {
        let m = hull(&[cyl(8.6, 0.0, 0.0, 3.4 * k, t, s), cyl(1.0, 0.0, 0.0, 1.3 * k, t, s)]);
        m.rotate(0.0, -a, 0.0).translate(-4.6, 0.0, z)
    };
    let mut out = vec![layer(0.0, 1.0, 1.0), layer(30.0, 1.0, 1.0), hull(&[layer(0.0, 0.86, 0.9), layer(30.0, 0.86, 0.9)])];
    out.extend([10.0, 20.0].map(|a| layer(a, 0.98, cfg.pick(0.7, 1.0))));
    out.push(chain(&[v(-3.6, 0.0, z + 1.0), v(-7.4, 0.0, z + 1.0)], &[1.3, 0.85], s));
    for x in [-2.6, 4.6] {
        out.push(log(cfg, v(x, -3.4, 1.2), v(x, 3.4, 1.4), 1.35, rng));
    }
    let on_top = |x: f64| {
        let (sn, c) = 30.0_f64.to_radians().sin_cos();
        v(-4.6 + x * c - sn, 0.0, z + x * sn + c)
    };
    let p = on_top(6.4);
    out.push(rock(cfg, p[0], p[1], p[2] + 0.6, 1.9, rng, 0.8, 0.12));
    let g = on_top(10.8);
    out.push(chain(&[g - v(0.4, 0.0, 0.6), g + v(2.4, 0.0, 2.0)], &[0.7], 12));
    &union(&out) ^ &bx(-20.0, 20.0, -20.0, 20.0, 0.0, 60.0)
}

/// Anvil on a stump with an iron hoop, a glowing blade and a hammer on it; about 10 mm high.
pub fn stump_anvil(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (h, s, k) = (4.4, cfg.seg(32), 1.45);
    let stump = log(cfg, v(0.0, 0.0, 0.0), v(0.0, 0.0, h), 3.2, rng);
    let iron = anvil(cfg, 0.0, 0.0, 0.0).scale(k, k, k).translate(-1.0, 0.0, h - 0.1);
    // on the free end of its face; a hammer lies on the other
    let top = h - 0.1 + 3.5 * k;
    let t = cfg.pick(0.8, 1.1);
    let blade = hull(&[bx(-0.8, 0.8, -2.6, 3.4, top - 0.1, top - 0.1 + t), bx(-0.3, 0.3, -4.4, -4.0, top - 0.1, top - 0.1 + t)]);
    union(&[stump, cyl(0.0, 0.0, h - 1.8, 3.3, cfg.pick(0.9, 1.1), s), iron, blade.translate(1.6, 0.0, 0.0)])
}

/// Slab of fired clay, 12.4 x 7.6 mm and 3.6 mm high, with three molds for blades side by side; one is full of metal.
pub fn molds(cfg: &Cfg) -> Manifold {
    let h = 3.6;
    let slab = hull(&[bx(-6.2, 6.2, -3.8, 3.8, 0.0, 2.9), bx(-5.7, 5.7, -3.3, 3.3, 2.9, h)]);
    let blade = [[-5.2, -0.45], [-2.6, -0.45], [-2.6, -0.8], [3.0, -0.85], [4.9, 0.3], [2.4, 0.75], [-2.6, 0.7], [-2.6, 0.45], [-5.2, 0.45]];
    let cut = Manifold::extrude(&section(&blade), 3.0);
    let mut cuts = Vec::new();
    for (i, y) in [-2.2, 0.0, 2.2].into_iter().enumerate() {
        let depth = if i == 1 { 0.35 } else { 1.0 };
        cuts.push(cut.translate(0.0, y, h - depth));
    }
    let mut out = vec![diff(&slab, &cuts)];
    let w = cfg.pick(0.5, 0.6);
    // iron clamps over the ends
    for x in [-3.7, 3.4] {
        for y in [-4.2, 3.0] {
            out.push(bx(x - w, x + w, y, y + 1.2, 0.0, h + 0.4));
        }
    }
    union(&out)
}

/// Heap of scrap about r in radius: plates, shields, broken blades, a wheel hoop and an iron cap.
pub fn scrap_heap(cfg: &Cfg, r: f64, rng: &mut Rng) -> Manifold {
    let h = 0.55 * r;
    let on = |a: f64, d: f64| v(r * d * a.cos(), r * d * a.sin(), h * (1.0 - d * d).max(0.0).sqrt());
    let mut out = vec![&sphere(1.0, cfg.seg(28)).scale(r, r, h) ^ &bx(-r, r, -r, r, -0.5, h)];
    // laid on the slope at a, its face outward
    let lay = |m: &Manifold, a: f64, d: f64, turn: f64| {
        let tilt = (h * d / (r * (1.0 - d * d).max(0.05).sqrt())).atan().to_degrees();
        at(&m.rotate(-90.0, 0.0, 0.0).rotate(0.0, 0.0, turn).rotate(0.0, tilt, a.to_degrees()), on(a, d))
    };
    for k in 0..(1.7 * r) as usize {
        let (a, d) = (2.4 * k as f64, rng.uniform(0.35, 0.85));
        let m = iron_plate(cfg, rng.uniform(3.0, 5.0), rng.uniform(2.4, 3.6), rng);
        out.push(lay(&m, a, d, rng.uniform(0.0, 180.0)));
    }
    out.push(lay(&round_shield(cfg, 2.5), -1.2, 0.62, 20.0));
    for (a, d, l) in [(0.4, 0.4, 9.0), (2.0, 0.5, 8.0), (3.6, 0.35, 10.0), (5.2, 0.3, 8.6)] {
        let p = on(a, d) - v(0.0, 0.0, 1.6);
        let to = v(a.cos() * 0.8, a.sin() * 0.8, 1.0);
        // some stand on their point
        let (from, dir) = if l > 8.8 { (p, to) } else { (p + to.unit() * l, to * -1.0) };
        out.push(along(&cleaver(cfg, l), from, from + dir));
    }
    let hoop = torus(2.4, cfg.pick(0.5, 0.65), 10, cfg.seg(32));
    out.push(hoop.rotate(58.0, 0.0, 30.0).translate(-0.4 * r, 0.3 * r, h + 0.4));
    let cap = union(&[&sphere(1.7, 20) ^ &bx(-3.0, 3.0, -3.0, 3.0, 0.0, 3.0), cyl(0.0, 0.0, -0.4, 2.1, 0.8, 20), cone(0.0, 0.0, 1.4, 0.7, 0.4, 1.5, 10)]);
    out.push(cap.rotate(16.0, 8.0, 0.0).translate(0.25 * r, -0.1 * r, h - 0.2));
    out.push(stake(cfg, v(-0.3 * r, -0.2 * r, 0.4 * h), v(-0.75 * r, -0.4 * r, 1.9 * h), 0.7));
    union(&out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each part is one closed body that stands on the ground, at both print targets.
    #[test]
    fn parts_are_one_body() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let rng = &mut Rng::new(197);
            let parts = [
                ("soldier_tent", soldier_tent(cfg, rng, 3, 0)),
                ("bedroll", bedroll(cfg, 5.0, 1.1)),
                ("pack", pack(cfg)),
                ("dummy with a shield", dummy(cfg, 0, rng)),
                ("dummy with a skull", dummy(cfg, 1, rng)),
                ("broken dummy", dummy(cfg, 2, rng)),
                ("pell", pell(cfg, 19.0, true, rng)),
                ("butt", butt(cfg, &[[0.6, 0.4], [-2.6, 2.0]], rng)),
                ("arrow", arrow(cfg, 8.0)),
                ("war_drum", war_drum(cfg, 4.6, 7.6, rng)),
                ("furnace", furnace(cfg, 44.0, rng)),
                ("bellows", bellows(cfg, rng)),
                ("stump_anvil", stump_anvil(cfg, rng)),
                ("molds", molds(cfg)),
                ("scrap_heap", scrap_heap(cfg, 5.4, rng)),
            ];
            let mut wrong = Vec::new();
            for (name, m) in parts {
                m.status().unwrap();
                let bodies: Vec<f64> = m.decompose().iter().map(Manifold::volume).filter(|x| *x > 0.01).collect();
                let b = crate::kits::village::bounds(&m);
                println!("{name}, fdm {fdm}: {b:.2?}");
                if bodies.len() != 1 {
                    wrong.push(format!("{name}, fdm {fdm}: {bodies:?}"));
                }
            }
            assert!(wrong.is_empty(), "{wrong:#?}");
        }
    }

    /// The tent stands inside its ropes and pegs, and its doorway is open to a height of 31 mm.
    #[test]
    fn tent_has_a_doorway() {
        let cfg = &Cfg { draft: true, ..Cfg::default() };
        let m = soldier_tent(cfg, &mut Rng::new(1), 1, 1);
        let b = crate::kits::village::bounds(&m);
        assert!(b[0] > -10.8 && b[3] < 10.8, "{b:?}");
        let figure = bx(-1.9, 1.9, -20.0, TENT_L - 3.0, 0.2, 31.0);
        let shared = (&m ^ &figure).volume();
        assert!(shared < 0.01, "{shared}");
    }
}
