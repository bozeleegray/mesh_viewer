//! Lizardfolk Sovereign (#1064), Medium, 25 mm base: crown of stone, the earthen maul at rest, a cattail for a scepter. A wren has
//! landed on the royal snout in the middle of the audience. The frog who is received pretends not to have seen it.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{rot, v, Pair, UP, V3};
use crate::kits::deer::wren;
use crate::kits::folk::{at, boulder, curve, Local, H};
use crate::kits::folklore::earth;
use crate::kits::forest_folk::frog;
use crate::kits::legends::floor;
use crate::kits::lizardfolk::{club_grip, Figure, Stance};
use crate::kits::sculpt::ice_crystal;
use crate::sdf::{add, Cone, Ellipsoid, Field, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const SEED: u64 = 1065;
const HEAD: V3 = at(0.0, -2.2, 28.0);

/// Axis of what a hand holds upright, its middle in the hand, and the way the back of the hand faces.
fn hold(cfg: &Cfg, [_, elbow, wrist]: [V3; 3], side: f64, axis: V3, r: f64) -> (V3, V3, V3) {
    let axis = axis.unit();
    let out = v(side, -0.12, 0.0).perp(axis);
    (axis, wrist + (wrist - elbow).unit() * 0.9 - out * (cfg.r_haft(r) + 0.55), out)
}

/// The sovereign with both hands, and what goes on without scales.
fn body(cfg: &Cfg) -> (Figure, Vec<Op>) {
    let turn = rot(-7.0, 0.0, -8.0);
    let mut fig = Stance {
        pelvis: (at(0.0, 0.9, 13.9), rot(6.0, 0.0, 0.0)),
        head: (HEAD, turn),
        legs: Pair([[at(-2.9, -1.2, 7.9), at(-3.2, 1.0, 2.1)], [at(3.0, -2.2, 7.9), at(3.2, -0.6, 2.1)]]),
        toes: Pair([v(-0.2, -1.0, 0.0), v(0.25, -1.0, 0.0)]),
        ground: H + 0.15,
        tail: vec![at(0.3, 5.2, 9.6), at(1.4, 7.6, 4.6), at(3.4, 8.6, 1.6), at(6.2, 7.6, 1.2), at(8.3, 5.0, 1.1), at(8.9, 2.2, 1.1)],
        arms: Pair([[at(-6.9, 0.6, 16.4), at(-7.6, -2.9, 16.6)], [at(6.9, -0.4, 16.9), at(7.1, -3.7, 18.4)]]),
    }
    .figure(cfg);
    let (axis, c, out) = hold(cfg, fig.arms[-1.0], -1.0, v(0.02, 0.06, 1.0), 0.75);
    let [skin, post] = club_grip(cfg, c, axis, out, cfg.r_haft(0.75), -1.0);
    fig.ops.extend(skin);
    fig.post.extend(post);
    let mut o = maul(cfg, axis, c);
    let (axis, c, out) = hold(cfg, fig.arms[1.0], 1.0, v(0.08, -0.12, 1.0), 0.5);
    let [skin, post] = club_grip(cfg, c, axis, out, cfg.r_haft(0.5), 1.0);
    fig.ops.extend(skin);
    fig.post.extend(post);
    o.extend(cattail(cfg, axis, c));
    // crown: a band round the skull with splinters of stone
    let l = Local(HEAD, turn, 1.0);
    o.push(add(Ring(l.p(0.0, 0.75, 1.0), l.dir(0.0, 0.0, 1.0), 1.55, cfg.pick(0.38, 0.5)), 0.08));
    for i in 0..7 {
        let a = 0.9 * f64::from(i) + 0.45;
        let d = l.dir(a.sin(), -a.cos(), 0.0);
        let (len, k) = (if i % 2 == 0 { 2.6 } else { 1.9 }, l.dir(0.0, 0.0, 1.0));
        o.push(add(ice_crystal(cfg, l.p(1.5 * a.sin(), 0.75 - 1.5 * a.cos(), 0.9), k + d * 0.22, len, cfg.pick(0.46, 0.55), a), 0.05));
    }
    // the wren, eye to eye with the king
    let p = l.p(0.0, -3.1, 0.62);
    o.extend(wren(cfg, p, l.dir(0.1, 1.0, 0.0)));
    // stone that grows from the shoulders since the rite
    for s in [-1.0, 1.0] {
        let sh = fig.arms[s][0];
        for (x, y, len) in [(0.75, -0.35, 2.9), (0.35, 0.25, 3.4), (1.1, 0.55, 2.6)] {
            let d = v(s * x, y, 1.0);
            o.push(add(ice_crystal(cfg, sh + d.unit() * 0.7, d, len, cfg.pick(0.7, 0.75), x), 0.08));
        }
    }
    (fig, o)
}

/// The maul stands on its head: a lashed boulder with crystals in it.
fn maul(cfg: &Cfg, axis: V3, c: V3) -> Vec<Op> {
    let r = cfg.r_haft(0.75);
    let foot = c - axis * ((c[2] - H - 1.0) / axis[2]);
    let end = c + axis * 2.6;
    let b = v(foot[0], foot[1], H + 2.4);
    let mut o = vec![
        add(Cone(foot, end, r, r), 0.0),
        add(Sphere(end + axis * 0.3, 1.5 * r), 0.1),
        add(boulder(b, v(3.1, 2.4, 2.4), rot(0.0, 0.0, 12.0), SEED + 5), 0.08),
        add(Ellipsoid(b + axis * 2.4, v(1.3, 1.3, 0.7), rot(0.0, 0.0, 0.0)), 0.2),
    ];
    for i in 0..4 {
        o.push(add(Ring(b + axis * (3.0 + 0.6 * f64::from(i)), axis, r + 0.1, cfg.pick(0.3, 0.42)), 0.05));
    }
    // straps over the stone
    for s in [-1.0, 1.0] {
        o.push(add(Ring(b + v(s * 1.05, 0.0, 0.0), v(1.0, 0.2, 0.0).unit(), 2.25, cfg.pick(0.4, 0.5)), 0.1));
    }
    for (x, y, z, len) in [(-1.0, -0.35, 0.15, 1.9), (-0.8, 0.5, 0.5, 1.6), (1.0, -0.4, 0.3, 1.5)] {
        let d = v(x, y, z).unit();
        o.push(add(ice_crystal(cfg, b + d.zip(v(2.4, 1.8, 1.8), |a, b| a * b), d, len, 0.7, x), 0.05));
    }
    o
}

/// The scepter grew by the water this morning.
fn cattail(cfg: &Cfg, axis: V3, c: V3) -> Vec<Op> {
    let r = cfg.r_haft(0.5);
    let p = |t: f64| c + axis * t;
    let side = v(1.0, -0.4, 0.0).perp(axis);
    vec![
        add(Cone(p(-2.8), p(8.0), r, r), 0.0),
        add(Cone(p(5.2), p(8.2), 1.0, 0.95), 0.1),
        add(Cone(p(8.0), p(10.2), cfg.r_feature(0.4), cfg.r_feature(0.3)), 0.1),
        // a leaf, bent over
        add(curve(&[p(-2.0), p(2.2) + side * 0.75, p(4.6) + side * 2.0, p(4.0) + side * 3.4, p(2.0) + side * 4.0], &[0.55, 0.6, 0.55, 0.5, cfg.pick(0.36, 0.5)]), 0.08),
    ]
}

fn ground(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(DIAM, {
        let e = earth(cfg, SEED + 1);
        move |x, y| 0.7 * e(x, y)
    })];
    // the frog on its stone, looking up at the crown
    let p = at(4.4, -7.8, 0.0);
    o.push(add(boulder(p + UP * 0.4, v(2.5, 2.3, 0.8), rot(0.0, 0.0, 30.0), SEED + 2), 0.08));
    o.extend(frog(cfg, &Local(p + UP * 1.0, rot(0.0, 0.0, 205.0), 1.1)));
    // its hat, held out of politeness: an acorn cup
    o.push(add(Ellipsoid(p + v(-3.4, 0.6, 0.7), v(0.95, 0.95, 0.6), rot(0.0, 0.0, 0.0)), 0.08));
    o.push(add(Cone(p + v(-3.4, 0.6, 1.0), p + v(-3.3, 0.6, 1.8), cfg.r_feature(0.32), cfg.r_feature(0.28)), 0.08));
    for (x, y, r, i) in [(-6.4, 6.6, 1.5, 0), (-8.6, 4.4, 1.0, 1), (9.2, -3.2, 0.9, 2), (-1.0, -9.8, 0.8, 3)] {
        o.push(add(boulder(at(x, y, 0.3), v(r, 0.85 * r, 0.75 * r), rot(0.0, 0.0, 41.0 * i as f64), SEED + 10 + i), 0.1));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let (fig, bare) = body(cfg);
    let mut f = fig.skin(cfg, cfg.vox(cfg.pick(0.11, 0.115)), SEED);
    fig.loincloth(cfg, &mut f, SEED);
    fig.necklace(cfg, &mut f);
    f.apply_each(&bare);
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
