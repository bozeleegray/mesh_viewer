//! Gingerbread Scout, Medium, 25 mm base: an archer of the candy realm's gingerbread folk, leaning into the draw of a
//! licorice bow, the tip of its tongue out, with a pretzel-stick arrow on the string. One candy eye is gone and iced over
//! with a cross. The sugar mouse that ate it is back: it sits right in front of the scout, the eye in its paws, and the
//! scout aims past it. There are tooth marks in its head too, and the left leg has been broken and iced together again.
//! A rolled waffle cone, belted on with a licorice lace and a candy ring, holds the spare arrows. The arrows are salted
//! pretzel sticks; the bars of the cooling rack have left their print on the back.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::candy::{self, TwistTube};
use crate::kits::gingerbread::{eye, mitt, pretzel, strokes, trim, vanes, Cookie, P2};
use crate::kits::undead::even;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};

/// Open waffle cone from its closed point a along d, radii r0 to r1, with a pressed diamond grid.
fn waffle_cone(a: V3, d: V3, len: f64, r0: f64, r1: f64, wall: f64) -> impl Prim {
    let d = d.unit();
    let m = basis(d, if d[2].abs() < 0.9 { UP } else { v(0.0, 1.0, 0.0) });
    let at = move |p: V3| {
        let l = m.inv(p - a);
        let (q, th, z) = (l[0].hypot(l[1]), l[1].atan2(l[0]), l[2]);
        let rc = r0 + (r1 - r0) * (z / len).clamp(0.0, 1.0);
        let grid = (6.0 * th + 2.6 * z).cos().max((6.0 * th - 2.6 * z).cos());
        let out = q - rc - 0.14 * (3.0 * (grid - 0.75)).clamp(0.0, 1.0);
        0.9 * smax(out.max(z - len), -z, 0.3).max(-(q - rc + wall).max(0.6 * len - z))
    };
    let (e, m) = (a + d * len, V3::splat(r0.max(r1) + 0.3));
    Func(at, a.min(e) - m, a.max(e) + m)
}

/// The scars: a leg snapped across and iced together on both faces, and the fold between upper arm and forearm.
fn scars(cfg: &Cfg, ck: &Cookie) -> Vec<Op> {
    const CRACK: [P2; 6] = [(0.3, 5.0), (1.3, 5.5), (2.2, 4.7), (3.1, 5.3), (4.0, 4.6), (5.0, 5.1)];
    let mut ops = vec![sub(ck.pipe(cfg, &[(-1.2, 15.9), (-3.2, 16.1), (-5.4, 15.9)], 0.22, -1.0), 0.1)];
    for face in [-1.0, 1.0] {
        ops.push(sub(ck.pipe(cfg, &CRACK, 0.2, face), 0.05));
        for (i, x) in [1.1, 2.2, 3.3, 4.3].into_iter().enumerate() {
            let tilt = if i % 2 == 0 { 0.2 } else { -0.2 };
            ops.push(add(ck.pipe(cfg, &[(x - tilt, 4.1), (x + tilt, 6.0)], 0.32, face), 0.04));
        }
    }
    ops
}

/// Licorice lace round the waist, between the buttons and under the quiver, with a ring of hard candy as its buckle.
fn belt(cfg: &Cfg, ck: &Cookie) -> [Op; 2] {
    let z = |x: f64| 11.4 - 0.13 * x;
    // across the front, and over the rounded edges of the biscuit
    let half = [(-4.0, -1.5), (-3.65, -0.2), (-3.35, 0.0), (0.0, 0.1), (3.35, 0.0), (3.65, -0.2), (4.0, -1.5)];
    let front = half.iter().map(|&(x, out)| ck.pt(x, z(x), out, -1.0));
    let back = half.iter().rev().map(|&(x, out)| ck.pt(x, z(x), out, 1.0));
    let line: Vec<V3> = front.chain(back).collect();
    let buckle = Ring(ck.pt(2.0, z(2.0), 0.3, -1.0), ck.r.0[1], 0.85, cfg.r_feature(0.36));
    [add(even(&line, cfg.r_feature(0.42)), 0.06), add(buckle, 0.04)]
}

/// A sugar mouse with a tail of string, sitting on its haunches at `at` and facing along f, a candy eye in its paws.
fn sugar_mouse(cfg: &Cfg, at: V3, f: V3) -> Vec<Op> {
    let f = f.unit();
    let side = UP.cross(f);
    let m = M3([side, -f, UP]);
    // to its left, forward, up
    let p = |a: f64, b: f64, c: f64| at + side * a + f * b + UP * c;
    let ball = |c: V3, x: f64, y: f64, z: f64| Ellipsoid(c, v(x, y, z), m);
    let mut ops = vec![
        add(ball(p(0.0, -0.3, 1.5), 1.6, 1.5, 1.7), 0.0),
        add(ball(p(0.0, 0.1, 3.0), 1.15, 1.05, 1.4), 0.5),
        add(Sphere(p(0.0, 0.5, 4.7), 1.1), 0.25),
        add(Cone(p(0.0, 0.9, 4.7), p(0.0, 2.05, 4.6), 0.85, 0.42), 0.2),
    ];
    let ear = cfg.fdm_min(0.36, 0.58);
    for s in [-1.0, 1.0] {
        ops.push(add(Sphere(p(0.55 * s, 1.1, 4.4), 0.6), 0.2));
        ops.push(add(ball(p(1.05 * s, 0.2, 5.75), 0.88, ear, 0.92), 0.1));
        if !cfg.fdm {
            ops.push(sub(ball(p(1.1 * s, 0.6, 5.82), 0.52, 0.2, 0.56), 0.08));
        }
        // thigh, foot, arm
        ops.push(add(ball(p(1.2 * s, 0.3, 1.2), 0.75, 1.15, 1.1), 0.12));
        ops.push(add(Cone(p(1.1 * s, 0.6, 0.35), p(1.2 * s, 2.2, 0.3), 0.5, 0.45), 0.1));
        ops.push(add(Tube::new(&[p(1.0 * s, 0.5, 3.4), p(1.35 * s, 1.1, 2.7), p(0.7 * s, 1.85, 2.95)], &[0.46, 0.45, 0.45], false), 0.1));
    }
    ops.push(add(Sphere(p(0.0, 2.35, 4.72), 0.32), 0.04));
    ops.extend([-1.0, 1.0].map(|s| add(Sphere(p(0.72 * s, 1.18, 5.05), 0.28), 0.03)));
    let loot = p(0.0, 1.95, 2.9);
    ops.push(add(Sphere(loot, 0.82), 0.04));
    ops.push(sub(Sphere(loot + f * 0.85, 0.34), 0.05));
    let tail = [p(0.0, -1.4, 0.6), p(1.2, -2.5, 0.4), p(2.8, -2.1, 0.4), p(3.3, -0.4, 0.4), p(2.7, 1.0, 0.4)];
    ops.push(add(TwistTube::new(&tail, cfg.r_haft(0.5), 3, 0.18, 2.4), 0.05));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 4812;
    let (_, h, r_top) = base_dims(DIAM);
    let g = h + 0.35;
    let r = rot(0.0, -4.0, 24.0);
    let (hx, hz) = (0.5, 20.6);
    let outline = strokes(((-6.0, 16.6), (-2.6, 17.2)), ((5.6, 16.2), (8.4, 16.6)), (hx, hz));
    // two tooth marks side by side in the edge of the head, the angle in degrees
    let tooth = |a: f64| ((hx + 4.7 * a.to_radians().cos(), hz + 4.7 * a.to_radians().sin()), 1.1);
    let ck = Cookie::new(v(0.0, 1.2, g), r, outline, 2.0, &[tooth(52.0), tooth(70.0)], SEED);
    let mut ops = vec![add(ck.clone(), 0.0)];
    // the bars of the cooling rack across the back
    if !cfg.fdm {
        for i in 0..13 {
            let z = 1.4 + 1.95 * f64::from(i);
            let bar: Vec<P2> = linspace(-9.6, 9.6, 25).map(|x| (x, z - 0.04 * x)).collect();
            ops.push(sub(ck.pipe(cfg, &bar, 0.3, 1.0), 0.12));
        }
    }
    ops.extend(eye(&ck, hx + 1.45, hz + 0.6));
    for a in [-1.0, 1.0] {
        // the iced-over eye
        let stroke = [(hx - 2.1, hz + 0.6 - 0.65 * a), (hx - 0.8, hz + 0.6 + 0.65 * a)];
        ops.push(add(ck.pipe(cfg, &stroke, 0.34, -1.0), 0.04));
    }
    let mouth = [(hx - 1.4, hz - 1.4), (hx - 0.4, hz - 1.8), (hx + 0.8, hz - 1.6), (hx + 1.6, hz - 1.0)];
    ops.push(add(ck.pipe(cfg, &mouth, 0.34, -1.0), 0.04));
    let cuffs = [((-4.7, 1.8), (-1.6, 2.6)), ((1.6, 2.6), (4.7, 1.8)), ((6.5, 15.0), (6.2, 17.7))];
    // the tip of the tongue, out at the corner of the mouth
    ops.push(add(Ellipsoid(ck.pt(hx + 0.9, hz - 1.95, 0.05, -1.0), v(0.5, 0.45, 0.6), r), 0.05));
    // holes pricked in the back of the head
    for (x, z) in [(-1.6, 0.6), (1.6, 0.6), (0.0, -0.4), (-1.6, -1.5), (1.6, -1.5)] {
        ops.push(sub(Sphere(ck.pt(hx + x, hz + z, 0.0, 1.0), 0.34), 0.06));
    }
    ops.extend(scars(cfg, &ck));
    ops.extend(trim(cfg, &ck, &[(0.0, 13.35), (0.0, 9.45)], &cuffs));
    ops.extend(belt(cfg, &ck));

    // fruit-leather headband with a knot and two tails
    let band = [
        (-4.1, 2.0, -1.0),
        (0.5, 2.5, -1.0),
        (4.7, 2.0, -1.0),
        (4.7, 2.0, 1.0),
        (0.5, 2.5, 1.0),
        (-4.1, 2.0, 1.0),
        (-4.1, 2.0, -1.0),
    ];
    for dz in [-0.3, 0.3] {
        ops.push(add(even(&band.map(|(x, z, face)| ck.pt(x, hz + z, 0.1, face) + UP * dz), 0.42), 0.08));
    }
    let kn = ck.pt(-4.2, hz + 2.0, -1.4, -1.0);
    ops.push(add(Sphere(kn, 0.85), 0.1));
    for (e, w) in [(v(-2.2, 1.6, -1.6), v(-3.2, 2.8, -4.2)), (v(-2.6, 0.9, -0.8), v(-4.4, 1.6, -2.4))] {
        ops.push(add(Tube::new(&[kn, kn + e, kn + w], &[0.5, 0.48, 0.42], false), 0.1));
    }

    // licorice bow: held out at the left hand, the string drawn back to the right one
    let (bow, draw) = (ck.pt(8.4, 16.8, 0.8, -1.0), ck.pt(-2.4, 17.2, 0.8, -1.0));
    let aim = (bow - draw).unit();
    let lean = (UP + aim.cross(UP) * 0.18).unit().perp(aim);
    let limb: Vec<V3> = linspace(-1.0, 1.0, 9).map(|u| bow + lean * (u * 8.2) - aim * (3.6 * u * u)).collect();
    ops.push(add(TwistTube::tapered(&limb, &[0.55, 0.65, 0.75, 0.85, 0.9, 0.85, 0.75, 0.65, 0.55], 4, 0.22, 4.0), 0.05));
    ops.push(add(even(&[limb[0], draw, limb[8]], cfg.r_feature(0.33)), 0.05));
    // the string is whipped with lace where the arrow sits
    for u in [-0.12, 0.12] {
        let to = draw.lerp(limb[if u < 0.0 { 0 } else { 8 }], 0.12);
        ops.push(add(TwistTube::new(&[draw, to], cfg.r_feature(0.42), 3, cfg.pick(0.1, 0.0), 0.8), 0.04));
    }
    ops.extend(pretzel(cfg, draw - aim * 0.4, bow + aim * 1.6, 0.47, SEED + 1));
    ops.extend(candy::corn_in(cfg, bow + aim * 1.3, aim, 2.4, 0.85, 0.05, 0.09));
    // vanes up, down and outward: the fourth side lies against the biscuit
    ops.extend(vanes(cfg, draw + aim * 2.4, aim, 0.9, [0.0, 0.5, 0.75]));
    ops.extend([limb[0], limb[8]].map(|p| add(Sphere(p, 0.8), 0.08)));
    ops.extend([mitt(bow, 1.2), mitt(draw, 1.15)]);

    // waffle-cone quiver on the back
    let (qa, qd) = (ck.pt(2.6, 9.6, 0.9, 1.0), (r * v(-0.42, 0.1, 1.0)).unit());
    ops.push(add(waffle_cone(qa, qd, 8.0, 0.8, 2.1, cfg.pick(0.75, 1.15)), 0.15));
    for (i, (u, w)) in [(0.8, 0.2), (-0.7, 0.5), (0.0, -0.8), (0.1, 0.9)].into_iter().enumerate() {
        let s0 = qa + qd * 4.4 + r * v(u, w, 0.0) * 0.8;
        // they fan out of the cone, but not toward the head
        let e = s0 + qd * (5.6 + 0.5 * i as f64) + r * v(u, w.max(0.4), 0.0);
        let along = (e - s0).unit();
        ops.extend(pretzel(cfg, s0, e, 0.45, SEED + 2 + i as u64));
        ops.extend(vanes(cfg, e - along * 1.1, along, 0.9, [0.0, 1.0 / 3.0, 2.0 / 3.0]));
    }

    // the thief, in front of the left leg
    let (mx, my) = (5.0, -4.5);
    ops.extend(sugar_mouse(cfg, v(mx, my, h + 0.25), v(-0.35, -0.94, 0.0)));

    candy::stout_ops(cfg, &mut ops);
    let f = candy::figure_field(cfg, &ops, h, 0.098);
    let mut clear = [-3.1, 3.1].map(|x| ck.pt(x, 1.0, 0.0, -1.0)).map(|p| (p[0], p[1], 3.2)).to_vec();
    clear.push((-6.2, 4.6, 3.1));
    clear.push((mx, my, 3.9));
    let mint = candy::mint(v(-6.2, 4.6, h + 0.9), v(0.2, -0.1, 1.0), 2.2, 1.2, 6.0, 0.24);
    let mut ground = vec![candy::frosting(h, r_top, SEED, 0.6, 1.0), add(mint, 0.05)];
    // crumbs of its last meal
    for (x, y, e, a) in [(0.9, -5.6, 0.75, 20.0), (2.0, -7.7, 0.6, 70.0), (3.9, -8.4, 0.5, 45.0)] {
        ground.push(add(Cuboid(v(x, y, h + 0.5), v(e, 0.8 * e, 0.7 * e), 0.18, rot(18.0, -12.0, a)), 0.05));
    }
    ground.extend(candy::sprinkles(cfg, h, r_top, 26, SEED, &clear, 0.6));
    Ok(candy::assemble(cfg, DIAM, SEED, vec![f], &ground, 0.098)?.into())
}
