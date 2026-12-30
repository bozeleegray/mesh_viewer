//! Manes Vaporspawn (#1066), Medium, 25 mm base: a crack a finger wide is enough. It pours through the wall as vapor and puts itself together
//! on this side, not with every part where it belongs: the head hangs upside down, one arm has an elbow too many, a foot has gone ahead. The
//! first to breathe the vapor was a mouse.
use crate::geom::{linspace, rot, v, UP, V3};
use crate::kits::folk::{at, curve, mouse, Local, H};
use crate::kits::folklore::bare_foot;
use crate::kits::legends::{floor, hide};
use crate::kits::manes::{hand, head, limb, sores};
use crate::kits::sculpt::{self, courses, vine};
use crate::noise::Noise3;
use crate::sdf::{add, smax, Ellipsoid, Func, Op, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// The wall: depth of its middle, half its thickness, half its width.
const WALL: [f64; 3] = [5.0, 1.35, 8.6];
/// Where the neck ends and the head hangs, and how large it is.
const NAPE: V3 = at(-0.9, -5.4, 24.4);
const SKULL: f64 = 1.12;
const SHOULDER: V3 = at(3.3, -1.9, 18.6);

/// Height of the broken top of the wall.
fn top(x: f64) -> f64 {
    let step = |c: f64| ((x - c) / 0.25).clamp(-1.0, 1.0);
    H + 21.0 + 0.9 * step(-6.0) + 1.4 * step(-2.2) - 1.0 * step(2.6) - 1.3 * step(5.6)
}

/// Middle and half width of the crack at a height over the base top.
fn crack(z: f64) -> (f64, f64) {
    (0.5 * (0.55 * z).sin() + 0.25 * (1.7 * z).sin(), 0.62 + 0.2 * (0.9 * z + 1.0).sin())
}

fn skull() -> Local {
    let r = rot(0.0, 172.0, 0.0) * rot(8.0, 0.0, 6.0);
    let c = NAPE - r * v(0.0, 0.6, -1.3) * SKULL;
    Local(c, r, SKULL)
}

fn wall() -> Vec<Op> {
    let n = Noise3::new(1.1, 1671);
    let [y0, half, wide] = WALL;
    let stone = move |p: V3| {
        let (u, z) = (p[0], p[2] - H);
        let face = (p[1] - y0).abs() - half - 0.8 * courses(u, z, 2.6, 3.7) + 0.09 * n.at(p);
        let (c, w) = crack(z);
        let side = u.abs() - wide - 0.35 * (1.3 * (z / 2.6).floor()).sin();
        let body = smax(face.max(side), 0.8 * (p[2] - top(u)), 0.15);
        0.85 * smax(body, w - (u - c).abs(), 0.2)
    };
    let e = v(wide + 0.6, half + 0.6, 0.0);
    let mut o = vec![add(Func(stone, v(0.0, y0, H - 0.6) - e, v(0.0, y0, H + 25.4) + e), 0.1)];
    // stones that have fallen off
    for (i, (x, y, r)) in [(-8.6, 0.6, 1.35), (-7.0, -1.6, 0.95), (8.6, -2.0, 1.2), (-6.0, 8.4, 1.2)].into_iter().enumerate() {
        o.push(add(sculpt::Boulder::new(at(x, y, 0.6 * r), v(1.25 * r, r, 0.85 * r), rot(8.0, 0.0, 35.0 * i as f64), 1672 + i as u64, 12, 0.12), 0.08));
    }
    o
}

/// What comes through the crack: vapor at first, then flesh.
fn body(cfg: &Cfg) -> Vec<Op> {
    let l = |x: f64, y: f64, z: f64| at(x, y, z);
    let spine = [l(crack(8.6).0, 6.4, 8.6), l(crack(9.4).0, 4.2, 9.6), l(0.1, 1.9, 11.0), l(-0.5, -0.4, 13.6), l(0.1, -1.7, 17.0), l(0.2, -2.0, 19.2)];
    let mut o = vec![
        add(hide(vine(&spine, &[0.95, 1.0, 1.55, 2.0, 2.5, 1.7]), 1.5, 0.16, 1673), 0.1),
        add(hide(Ellipsoid(l(0.0, -1.7, 16.7), v(3.1, 2.3, 2.9), rot(14.0, -8.0, 0.0)), 1.5, 0.15, 1674), 0.8),
        add(Ellipsoid(l(0.1, -1.7, 18.7), v(3.7, 1.7, 1.3), rot(0.0, 5.0, 0.0)), 0.7),
    ];
    // ribs, wound round with the twist of the trunk
    for (i, z) in [14.6, 15.8, 17.0].into_iter().enumerate() {
        let k = 0.8 + 0.12 * i as f64;
        let line: Vec<V3> = linspace(-105.0, 105.0, 9).map(|a: f64| {
            let (s, c) = a.to_radians().sin_cos();
            l(-0.1 + 3.15 * k * s, -1.45 - 2.35 * k * c, z + 0.011 * a)
        }).collect();
        o.push(add(curve(&line, &[0.24, 0.4, 0.3, 0.4, 0.24]), 0.3));
    }
    // neck, too long, over and down
    let neck = [l(0.1, -1.8, 19.0), l(1.2, -2.1, 22.0), l(0.7, -3.5, 24.8), NAPE, skull().p(0.0, 0.1, -0.3)];
    o.push(add(hide(vine(&neck, &[1.5, 1.15, 1.05, 1.1, 1.2]), 1.2, 0.1, 1675), 0.45));
    o.extend(head(cfg, &skull(), 0.75, 1676));

    // the right arm reaches down to the floor
    let a = [l(-3.3, -1.8, 18.5), l(-6.9, -3.0, 14.6), l(-6.6, -6.2, 8.8), l(-4.9, -7.2, 5.2)];
    o.extend(limb(&a, &[1.35, 1.0, 0.85, 0.7], 1677));
    o.extend(hand(cfg, -1.0, a[3], v(0.35, -0.25, -1.0), v(0.5, 0.8, 0.0), 0.95));
    // the left one goes out, down, back up, and over the edge of the wall
    let x = 6.9;
    let edge = v(x, WALL[0] - WALL[1] - 0.2, top(x) + 0.5);
    let b = [SHOULDER, l(7.4, -3.4, 16.6), l(9.4, -0.6, 13.6), l(8.4, 1.8, 17.4), edge];
    o.extend(limb(&b, &[1.35, 0.95, 0.85, 0.82, 0.72], 1684));
    o.extend(hand(cfg, 1.0, edge, v(-0.1, 1.0, 0.05), -UP, 0.95));
    // a foot that has come out by itself, lower down
    let z = 4.6;
    let g = [l(crack(z).0, 6.0, z), l(crack(z + 0.6).0, 3.4, z + 0.6), l(2.0, -0.6, 7.0), l(3.0, -2.6, 1.3)];
    o.extend(limb(&g, &[0.95, 1.0, 1.15, 0.8], 1690));
    bare_foot(cfg, &mut o, g[3], v(0.25, -1.0, 0.0), UP, 1.0, 1.05, 0.7);
    o.extend(sores(cfg, &[(l(1.7, -3.6, 16.2), v(0.55, -0.85, 0.0), 0.65), (l(-1.6, -3.5, 18.2), v(-0.5, -0.8, 0.3), 0.5)]));
    o
}

/// The vapor: wisps from the crack, off the back and along the ground.
fn vapor(cfg: &Cfg) -> Vec<Op> {
    let (thick, thin) = (cfg.r_haft(0.8), cfg.r_haft(0.5));
    let mut o = Vec::new();
    let mut wisp = |p: &[V3]| {
        let e = p[p.len() - 1];
        o.push(add(curve(p, &[thick, 1.15 * thick, 0.8 * thick, thin]), 0.25));
        o.push(add(Sphere(e, 1.25 * thin), 0.1));
    };
    // from the crack to either side, close along the face of the wall
    wisp(&[at(crack(12.5).0, 4.0, 12.5), at(-1.8, 3.2, 13.6), at(-4.2, 3.0, 12.8), at(-5.3, 3.1, 14.6), at(-4.3, 3.0, 15.8), at(-3.5, 3.1, 14.9)]);
    wisp(&[at(crack(15.6).0, 4.0, 15.6), at(2.0, 3.1, 17.0), at(4.4, 3.1, 16.4), at(5.2, 3.1, 18.2), at(4.1, 3.1, 19.0), at(3.5, 3.1, 18.1)]);
    wisp(&[at(crack(7.0).0, 4.0, 7.0), at(-2.2, 3.1, 7.6), at(-4.8, 2.9, 6.6), at(-5.8, 3.0, 8.4), at(-4.9, 3.1, 9.4), at(-4.1, 3.1, 8.6)]);
    // behind it: the rest of the demon, still on its way
    wisp(&[at(crack(8.6).0, 6.6, 8.6), at(-0.6, 8.0, 7.4), at(0.9, 9.0, 4.6), at(-0.8, 9.0, 2.2), at(-3.0, 8.6, 0.6)]);
    wisp(&[at(crack(5.0).0, 6.2, 5.0), at(1.8, 7.6, 4.2), at(3.6, 8.2, 2.4), at(5.4, 7.6, 0.6)]);
    // off its back and down to the ground in front
    wisp(&[at(0.4, 0.4, 17.4), at(-1.4, 2.2, 19.4), at(-3.4, 3.0, 18.6), at(-4.6, 3.0, 20.0), at(-3.7, 3.0, 21.0), at(-3.0, 3.1, 20.2)]);
    wisp(&[at(-0.6, 0.0, 12.6), at(-2.6, -1.0, 9.6), at(-1.4, -1.6, 6.0), at(-3.0, -1.6, 2.6), at(-1.6, -3.4, 0.7), at(0.6, -4.6, 0.6)]);
    o
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let n = Noise3::new(3.0, 1679);
    // mist: low rolls, bent by a slow noise
    let mist = move |x: f64, y: f64| {
        let q = v(x, y, 0.0);
        (0.55 + 0.35 * (1.5 * y + 2.6 * n.at(q) + 0.5 * x).sin()).clamp(0.1, 1.0)
    };
    let mut o = vec![floor(DIAM, mist)];
    o.extend(wall());
    o.extend(body(cfg));
    o.extend(vapor(cfg));
    // the mouse, on its back
    let l = Local(at(6.4, -5.6, 1.45), rot(-90.0, 0.0, 128.0), 1.25);
    o.extend(mouse(cfg, &l, &[[0.0, 0.5, 0.25], [0.5, 0.75, -0.7], [-0.2, 0.75, -1.6]]));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &parts(cfg))?, &[("top", 26.0)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::gith;

    /// The head hangs with its crown down, in front of the breast and clear of it.
    #[test]
    fn head_hangs() {
        let l = skull();
        let (crown, chin) = (l.p(0.0, 0.0, 2.4), l.p(0.0, -1.0, -2.6));
        assert!(crown[2] < chin[2] - 4.0, "{crown:?} {chin:?}");
        assert!(l.p(0.0, 2.2, 0.4)[1] < -3.6, "{:?}", l.p(0.0, 2.2, 0.4));
    }

    #[test]
    fn one_piece() {
        gith::assert_whole(DIAM, parts);
    }
}
