//! Gingerbread Scout, Medium, 25 mm base: an archer of the candy realm's gingerbread folk, leaning into the draw of a
//! licorice bow with a pretzel-stick arrow on the string. A rolled waffle cone on its back holds the spare arrows, a
//! strip of fruit leather is tied round its head, and one candy eye has been lost and iced over with a cross.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, UP, V3};
use crate::kits::candy::{self, TwistTube};
use crate::kits::gingerbread::{eye, mitt, strokes, trim, Cookie};
use crate::kits::undead::even;
use crate::sdf::{add, rod, smax, Cone, Func, Prim, Sphere, Tube};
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

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 4812;
    let (_, h, r_top) = base_dims(DIAM);
    let g = h + 0.35;
    let r = rot(0.0, -4.0, 24.0);
    let (hx, hz) = (0.5, 20.6);
    let outline = strokes(((-6.0, 16.6), (-2.6, 17.2)), ((5.6, 16.2), (8.4, 16.6)), (hx, hz));
    let ck = Cookie::new(v(0.0, 1.2, g), r, outline, 2.0, &[], SEED);
    let mut ops = vec![add(ck.clone(), 0.0)];
    ops.extend(eye(&ck, hx + 1.45, hz + 0.6));
    for a in [-1.0, 1.0] {
        // the iced-over eye
        let stroke = [(hx - 2.1, hz + 0.6 - 0.65 * a), (hx - 0.8, hz + 0.6 + 0.65 * a)];
        ops.push(add(ck.pipe(cfg, &stroke, 0.34, -1.0), 0.04));
    }
    let mouth = [(hx - 1.4, hz - 1.4), (hx - 0.4, hz - 1.8), (hx + 0.8, hz - 1.6), (hx + 1.6, hz - 1.0)];
    ops.push(add(ck.pipe(cfg, &mouth, 0.34, -1.0), 0.04));
    let cuffs = [((-4.7, 1.8), (-1.6, 2.6)), ((1.6, 2.6), (4.7, 1.8))];
    ops.extend(trim(cfg, &ck, &[(0.0, 12.9), (0.0, 10.2)], &cuffs));

    // fruit-leather headband with a knot and two tails
    let band = [
        (-4.1, 2.0, -1.0),
        (0.5, 2.5, -1.0),
        (4.0, 2.0, -1.0),
        (4.0, 2.0, 1.0),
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
    ops.push(add(rod(draw - aim * 0.4, bow + aim * 1.6, cfg.r_haft(0.47)), 0.05));
    ops.push(add(Cone(bow + aim * 1.4, bow + aim * 2.9, 0.75, 0.14), 0.05));
    ops.extend([mitt(bow, 1.2), mitt(draw, 1.15)]);

    // waffle-cone quiver on the back
    let (qa, qd) = (ck.pt(2.6, 9.6, 0.9, 1.0), (r * v(-0.42, 0.1, 1.0)).unit());
    ops.push(add(waffle_cone(qa, qd, 8.0, 0.8, 2.1, cfg.pick(0.75, 1.15)), 0.15));
    for (i, (u, w)) in [(0.8, 0.2), (-0.7, 0.5), (0.0, -0.8), (0.1, 0.9)].into_iter().enumerate() {
        let s0 = qa + qd * 4.4 + r * v(u, w, 0.0) * 0.8;
        let e = s0 + qd * (5.6 + 0.5 * i as f64);
        ops.push(add(rod(s0, e, cfg.r_haft(0.45)), 0.05));
        ops.push(add(Cone(e - qd * 0.9, e, 0.7, 0.5), 0.05));
    }

    candy::stout_ops(cfg, &mut ops);
    let f = candy::figure_field(cfg, &ops, h, 0.098);
    let mut clear = [-3.1, 3.1].map(|x| ck.pt(x, 1.0, 0.0, -1.0)).map(|p| (p[0], p[1], 3.2)).to_vec();
    clear.push((-6.2, 4.6, 3.1));
    let mint = candy::mint(v(-6.2, 4.6, h + 0.9), v(0.2, -0.1, 1.0), 2.2, 1.2, 6.0, 0.24);
    let mut ground = vec![candy::frosting(h, r_top, SEED, 0.6, 1.0), add(mint, 0.05)];
    ground.extend(candy::sprinkles(cfg, h, r_top, 26, SEED, &clear, 0.6));
    Ok(candy::assemble(cfg, DIAM, SEED, vec![f], &ground, 0.098)?.into())
}
