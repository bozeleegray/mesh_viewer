//! Lizardfolk Geomancer (#1064), Medium, 25 mm base: at a sign of its hand the bedrock rises out of the swamp. So does the snail that
//! sat on it, which takes the view as its due. Staff of root wood round a crystal, a mantle of leaves.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{rot, v, Pair, UP, V3};
use crate::kits::common::{leaf, mushroom};
use crate::kits::folk::{at, boulder, curve, H};
use crate::kits::folklore::earth;
use crate::kits::legends::floor;
use crate::kits::lizardfolk::{club_grip, Figure, Stance};
use crate::kits::sculpt::ice_crystal;
use crate::kits::{claws, modron};
use crate::sdf::{add, Cone, Ellipsoid, Field, Op, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const SEED: u64 = 1064;
const HEAD: V3 = at(0.1, -2.6, 27.6);
/// The stones of the pillar, from the ground up: place and radii.
const PILLAR: [(V3, V3); 5] = [
    (at(6.5, -6.2, 0.9), v(3.2, 3.0, 1.9)),
    (at(6.8, -6.0, 3.6), v(2.4, 2.5, 1.9)),
    (at(6.3, -6.3, 6.2), v(2.2, 2.0, 1.8)),
    (at(6.7, -6.0, 8.6), v(2.0, 2.2, 1.7)),
    (at(6.4, -6.2, 10.8), v(2.5, 2.4, 1.3)),
];

/// Axis of the staff, and its middle in the hand.
fn staff_grip(cfg: &Cfg, wrist: V3, elbow: V3) -> (V3, V3, V3) {
    let axis = v(0.03, -0.04, 1.0).unit();
    let out = v(-1.0, -0.15, 0.0).perp(axis);
    (axis, wrist + (wrist - elbow).unit() * 0.9 - out * (cfg.r_haft(0.62) + 0.55), out)
}

/// The lizardfolk with both hands; the parts that get no scales are in the second list.
fn body(cfg: &Cfg) -> (Figure, Vec<Op>) {
    let mut fig = Stance {
        pelvis: (at(0.0, 0.9, 13.8), rot(8.0, 0.0, 0.0)),
        head: (HEAD, rot(0.0, 0.0, 18.0)),
        legs: Pair([[at(-2.9, -1.4, 7.8), at(-3.2, 0.9, 2.1)], [at(2.9, -1.9, 7.9), at(3.1, 0.1, 2.1)]]),
        toes: Pair([v(-0.22, -1.0, 0.0), v(0.2, -1.0, 0.0)]),
        ground: H + 0.15,
        tail: vec![at(0.0, 5.0, 9.4), at(-1.2, 7.6, 4.6), at(-3.2, 8.6, 1.6), at(-6.0, 7.6, 1.2), at(-8.2, 5.0, 1.1), at(-9.0, 2.2, 1.1)],
        arms: Pair([[at(-6.8, 0.6, 16.6), at(-7.4, -2.9, 17.4)], [at(6.8, -0.9, 17.4), at(7.0, -4.4, 18.4)]]),
    }
    .figure(cfg);
    let ([_, el, wr], [_, el2, wr2]) = (fig.arms[-1.0], fig.arms[1.0]);
    let (axis, c, out) = staff_grip(cfg, wr, el);
    let [skin, post] = club_grip(cfg, c, axis, out, cfg.r_haft(0.62), -1.0);
    fig.ops.extend(skin);
    fig.post.extend(post);
    // open hand, the palm up
    let mut hand = Vec::new();
    claws::hand(cfg, &mut hand, wr2, (wr2 - el2).unit() + UP * 0.1, UP, 1.25, 17.0, 12.0, 0.9, 20.0);
    hand.extend(staff(cfg, axis, c));
    (fig, hand)
}

/// Root wood; its split end holds a crystal.
fn staff(cfg: &Cfg, axis: V3, c: V3) -> Vec<Op> {
    let r = cfg.r_haft(0.62);
    let foot = c - axis * ((c[2] - H + 0.2) / axis[2]);
    let top = foot + axis * 27.0;
    let n = 12;
    let line: Vec<V3> = (0..=n)
        .map(|i| {
            let t = f64::from(i) / f64::from(n);
            // straight in the hand
            let bend = 0.3 * (1.0 - (-((foot + axis * (27.0 * t) - c).len() / 4.0).powi(2)).exp());
            foot + axis * (27.0 * t) + v((7.0 * t).sin(), (9.0 * t + 1.0).cos(), 0.0) * bend
        })
        .collect();
    let mut o = vec![add(curve(&line, &[1.1 * r, r, r, 1.25 * r]), 0.0)];
    for (t, a) in [(0.25, 0.6f64), (0.4, 3.4), (0.83, 2.0)] {
        o.push(add(Ellipsoid(foot + axis * (27.0 * t) + v(a.cos(), a.sin(), 0.0) * (0.8 * r), v(0.55, 0.55, 0.85), rot(0.0, 0.0, 0.0)), 0.25));
    }
    o.push(add(ice_crystal(cfg, top + UP * 0.2, axis, 4.2, 1.15, 0.4), 0.03));
    for i in 0..4 {
        let (s, k) = (1.57 * f64::from(i) + 0.5).sin_cos();
        let d = v(k, s, 0.0);
        o.push(add(curve(&[top - axis * 0.8, top + d * 1.45 + UP * 0.5, top + d * 1.7 + UP * 1.9, top + d * 1.0 + UP * 3.0], &[0.75, 0.6, 0.5, cfg.pick(0.36, 0.5)]), 0.12));
    }
    // two leaves that still grow on it
    for (t, a) in [(0.72, 3.0f64), (0.78, 4.8)] {
        let d = v(a.cos(), a.sin(), 0.0);
        o.extend(leaf(cfg, foot + axis * (27.0 * t) + d * (0.6 * r), (UP + d * 0.6).unit(), d + UP * 0.35, 1.0));
    }
    o
}

/// The rising bedrock with splinters round its foot, the snail on top.
fn pillar(cfg: &Cfg) -> Vec<Op> {
    let mut o: Vec<Op> = PILLAR.iter().enumerate().map(|(i, &(c, r))| add(boulder(c, r, rot(0.0, 0.0, 47.0 * i as f64), SEED + 10 + i as u64), 0.06)).collect();
    let foot = PILLAR[0].0;
    for (deg, len, lean) in [(100.0f64, 4.4, 0.45), (150.0, 3.6, 0.6), (215.0, 4.0, 0.5), (265.0, 3.0, 0.6)] {
        let (s, c) = deg.to_radians().sin_cos();
        let d = v(c, s, 0.0);
        let q = foot + d * 2.2;
        o.push(add(ice_crystal(cfg, v(q[0], q[1], H + 0.1), d * lean + UP, len, 0.8, deg), 0.05));
    }
    let top = PILLAR[4].0 + UP * (PILLAR[4].1[2] - 0.15);
    modron::snail(cfg, &mut o, top, 24.0);
    // turf that came up with it
    for i in 0..7 {
        let (s, c) = (0.9 * f64::from(i)).sin_cos();
        let p = PILLAR[4].0 + v(2.1 * c, 2.0 * s, 0.75);
        o.push(add(curve(&[p, p + v(0.7 * c, 0.7 * s, -0.5), p + v(0.85 * c, 0.85 * s, -1.6)], &[0.5, cfg.tip(0.42), cfg.pick(0.36, 0.5)]), 0.12));
    }
    o
}

fn ground(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(DIAM, {
        let e = earth(cfg, SEED + 1);
        move |x, y| 0.7 * e(x, y)
    })];
    o.extend(pillar(cfg));
    for (x, y, s) in [(-6.6, -7.4, 1.1), (-5.2, -8.4, 0.8), (6.0, 6.8, 1.2), (7.4, 5.6, 0.85)] {
        o.extend(mushroom(cfg, at(x, y, 0.2), UP, s));
    }
    for (x, y, r, i) in [(-0.4, -9.2, 1.1, 0), (8.6, 2.0, 1.2, 1), (-9.8, -2.6, 0.8, 2), (2.6, 9.4, 1.0, 3)] {
        o.push(add(boulder(at(x, y, 0.3), v(r, 0.85 * r, 0.75 * r), rot(0.0, 0.0, 33.0 * i as f64), SEED + 20 + i), 0.1));
    }
    o
}

/// Leaves in two rows over the shoulders, open at the crest of the back.
fn mantle(cfg: &Cfg, fig: &Figure, f: &mut Field) {
    for (z, step, size, up) in [(6.6, 24.0, 1.7, 0.25), (8.0, 28.0, 1.5, 0.75)] {
        let from = fig.tor(v(0.0, 0.2, z));
        let n = (320.0f64 / step) as i32;
        for i in 0..=n {
            let a = (-160.0 + step * f64::from(i)).to_radians();
            let d = v(a.sin(), -a.cos(), up).unit();
            let Some(q) = f.surface_point(from, d, 9.0) else { continue };
            let down = (v(a.sin(), -a.cos(), 0.0) * 0.35 - UP).unit();
            f.apply_each(&leaf(cfg, q - down * (0.7 * size) + d * 0.1, d, down, size));
        }
    }
    // cord at the neck
    let c = fig.neck[0].lerp(fig.neck[1], 0.2);
    let ring: Vec<V3> = (0..=24).filter_map(|i| f.surface_point(c, v((0.2618 * f64::from(i)).sin(), -(0.2618 * f64::from(i)).cos(), 0.1).unit(), 6.0)).collect();
    if ring.len() > 3 {
        f.add(curve(&ring, &[cfg.pick(0.42, 0.55)]), 0.06);
    }
    if let Some(q) = f.surface_point(c, v(0.0, -1.0, -0.5).unit(), 6.0) {
        f.add(Sphere(q, 0.75), 0.06);
        f.add(Cone(q, q + v(0.0, -0.2, -1.5), cfg.r_feature(0.42), cfg.r_feature(0.3)), 0.06);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let (fig, bare) = body(cfg);
    let mut f = fig.skin(cfg, cfg.vox(cfg.pick(0.11, 0.115)), SEED);
    f.apply_each(&bare);
    fig.loincloth(cfg, &mut f, SEED);
    mantle(cfg, &fig, &mut f);
    f.floor(h - 0.6);
    let mut g = Field::from_ops(&ground(cfg), cfg.vox(0.12), 0.8);
    g.floor(h - 0.6);
    g.map(|p, d| d.max(p[0].hypot(p[1]) - r_top));
    let base = textured_base(DIAM, Style::Earth, SEED, cfg)?;
    figure(base.union(&g.to_solid()?).union(&f.to_solid()?), &[("top", HEAD[2] + 1.6 - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, |cfg| {
            let (fig, bare) = body(cfg);
            ground(cfg).into_iter().chain(fig.ops).chain(fig.post).chain(bare).collect()
        });
    }
}
