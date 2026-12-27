//! Hitotsume-kozo, Small, 25 mm base: the one-eyed boy of Japanese folklore, a harmless yokai in the shape
//! of a small shaven-headed temple boy who appears on dark roads and in empty rooms, startles people with his
//! single great eye and a lick of his long tongue, and runs off. He stands on tall wooden geta on the
//! flagstones of a temple yard, both hands up beside his head to spook the viewer, the wide sleeves of his
//! short kimono hanging from his forearms, his tongue lolling down over his chin. The temple broom he was
//! meant to be sweeping with lies on the ground beside a scatter of maple leaves.
use crate::bases::{base_dims, Style};
use crate::geom::{interp, rot, v, M3, UP, V3};
use crate::kits::common::{flat_ellipse, on_base};
use crate::kits::garb::Dress;
use crate::kits::undead::{even, spline};
use crate::kits::yokai::{capped_cone, side_frames, sweep, Section};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{rod, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Prim, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 7351;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 19.0), cfg.vox(0.07));
    let nz = Noise3::new(0.5, SEED);
    let mut rng = Rng::new(SEED);
    let g = h + 0.15;

    // geta (tall wooden clogs with two teeth) and bare feet
    for sx in [-1.0, 1.0] {
        let gc = v(sx * 1.25, -0.3, g);
        let rg = rot(0.0, 0.0, -sx * 8.0);
        // platform
        f.add(Cuboid(gc + v(0.0, 0.0, 1.15), v(0.8, 1.75, fp(0.32, 0.48)), 0.12, rg), 0.05);
        for ty in [-1.0, 0.9] {
            // teeth
            f.add(Cuboid(gc + rg * v(0.0, ty, 0.5), v(0.74, fp(0.32, 0.47), 0.48), 0.08, rg), 0.04);
        }
        let ft = gc + v(0.0, -0.1, 1.62);
        // foot
        f.add(Ellipsoid(ft + rg * v(0.0, -0.2, 0.0), v(0.55, 1.2, 0.3), rg), 0.15);
        for (i, x) in [-0.35, -0.1, 0.12, 0.32].into_iter().enumerate() {
            // toes
            f.add(Sphere(ft + rg * v(x * sx, -1.25 + 0.06 * i as f64, -0.05), rf(0.26)), 0.08);
        }
        // thong
        f.add(
            even(
                &spline(&[ft + rg * v(-0.55, 0.2, -0.2), ft + rg * v(0.0, -0.55, 0.32), ft + rg * v(0.55, 0.2, -0.2)], 3),
                rf(0.26),
            ),
            0.06,
        );
        // shin
        f.add(Cone(ft + v(0.0, 0.25, 0.1), v(sx * 1.15, 0.0, g + 4.4), 0.48, 0.6), 0.3);
    }

    // short kimono hanging straight, with the left front panel overlapping the right; obi with a bow at the back
    f.add(
        Dress {
            c: v(0.0, 0.0, 0.0),
            rx: 2.0,
            ry: 1.65,
            z_top: g + 8.0,
            z_bot: g + 3.4,
            flare: 0.05,
            folds: (0.06, 9.0),
            hem_amp: 0.06,
            bead: fp(0.32, 0.45),
            back_bulge: 0.0,
        },
        0.2,
    );
    let over = Dress {
        c: v(0.0, 0.0, 0.0),
        rx: 2.14,
        ry: 1.79,
        z_top: g + 7.0,
        z_bot: g + 3.4,
        flare: 0.05,
        folds: (0.06, 9.0),
        hem_amp: 0.06,
        bead: fp(0.32, 0.45),
        back_bulge: 0.0,
    };
    // the overlap edge, slanting slightly
    let x_edges = |z: f64| -0.3 + 0.08 * (z - (g + 3.4));
    f.add(Func(|p: V3| over.at(p).max(x_edges(p[2]) - p[0]).max(p[1] - 0.3), over.bbox().0, over.bbox().1), 0.03);
    // chest
    f.add(Ellipsoid(v(0.0, 0.05, g + 8.9), v(2.15, 1.65, 1.9), M3::ID), 0.6);
    // obi
    f.add(Ellipsoid(v(0.0, 0.0, g + 7.4), v(2.25, 1.85, 0.65), M3::ID), 0.15);
    for sx in [-1.0, 1.0] {
        // bow loop
        f.add(Ellipsoid(v(sx * 0.9, 1.95, g + 7.5), v(0.95, 0.45, 0.6), rot(0.0, sx * 20.0, 0.0)), 0.12);
        // tail
        f.add(Cuboid(v(sx * 0.45, 1.85, g + 6.4), v(0.35, 0.18, 0.75), 0.12, rot(0.0, -sx * 12.0, 0.0)), 0.1);
    }
    // knot
    f.add(Sphere(v(0.0, 1.85, g + 7.5), 0.45), 0.08);
    // crossed lapels: the left side over the right
    for sx in [-1.0, 1.0] {
        let a = v(sx * 1.35, -0.75, g + 10.4);
        let b = v(-sx * 0.55, -1.55, g + 7.9);
        f.add(even(&spline(&[a, (a + b) / 2.0 + v(0.0, -0.38, 0.0), b], 3), 0.3), 0.15);
    }

    // arms raised beside the head: the sleeves slide back, bare forearms come out of their open mouths
    let mut tips = Vec::new();
    for sx in [-1.0, 1.0] {
        let sh = v(sx * 2.0, 0.1, g + 9.8);
        let el = v(sx * 3.35, -0.25, g + 9.1);
        let wr = v(sx * 3.45, -1.0, g + 12.0);
        let dfa = (wr - el).unit();
        // upper arm in its sleeve
        f.add(Tube::new(&[sh, el], &[0.85, 0.82], false), 0.4);
        // flaring sleeve mouth
        f.add(capped_cone(el + dfa * 0.15, dfa, fp(0.95, 1.05), fp(1.27, 1.2), 0.4, 0.1), 0.15);
        // rolled hem of the opening
        f.add(Ring(el + dfa * 0.55, dfa.unit(), fp(1.15, 1.05), fp(0.16, 0.25)), 0.05);
        if !cfg.fdm {
            // the open mouth of the sleeve
            f.sub(capped_cone(el + dfa * 0.55, dfa, 0.6, 0.66, 0.55, 0.05), 0.04);
        }
        // bare forearm
        f.add(Cone(el - dfa * 0.1, wr, fp(0.42, 0.52), fp(0.34, 0.5)), 0.05);
        // the hanging sleeve pouch (tamoto): a cloth bag falling from under the elbow, with a fold or two
        let pc = el + v(sx * 0.15, 0.3, -1.35);
        let rp = rot(4.0, -sx * 8.0, sx * 10.0);
        f.add(Displace(Cuboid(pc, v(fp(0.55, 0.62), 1.0, 1.35), 0.42, rp), |p: V3| 0.04 * nz.at(p), 0.05), 0.3);
        // soft folds down its outer face
        for (_, (dz0, dz1, dy)) in [(0.9, -0.9, -0.45), (0.6, -1.1, 0.25)].into_iter().enumerate() {
            let a = pc + rp * v(sx * fp(0.5, 0.56), dy - 0.15, dz0);
            let b = pc + rp * v(sx * fp(0.5, 0.56), dy + 0.2, dz1);
            f.add(Cone(a, b, fp(0.16, 0.26), fp(0.12, 0.24)), 0.12);
        }
        let hand = wr + v(0.0, -0.15, 0.7);
        // palm, facing forward
        f.add(Ellipsoid(hand, cfg.choose(v(0.5, 0.32, 0.58), v(0.55, 0.5, 0.62)), rot(0.0, sx * 10.0, 0.0)), 0.15);
        // spread fingers
        for (j, a) in [-36.0, -12.0, 10.0, 32.0].into_iter().enumerate() {
            let r = (a * sx).to_radians();
            let d = v(r.sin(), -0.12, r.cos());
            f.add(Cone(hand + d * 0.35, hand + d * (1.0 - 0.06 * (j as f64 - 1.5).abs()), rf(0.19), rf(0.17)), 0.05);
        }
        let d = v(-sx * 0.9, -0.2, 0.3).unit();
        // thumb
        f.add(Cone(hand + d * 0.25, hand + d * 0.8, rf(0.2), rf(0.18)), 0.05);
        tips.push(hand[2] + 1.0);
    }

    // big shaven head with a forelock tuft; one huge eye; brows, button nose, open mouth, tongue, ears
    let hc = v(0.0, -0.35, g + 13.4);
    // neck
    f.add(Cone(v(0.0, 0.0, g + 10.0), hc + v(0.0, 0.2, -1.6), 0.8, 0.85), 0.3);
    // cranium
    f.add(Ellipsoid(hc, v(2.4, 2.25, 2.5), M3::ID), 0.3);
    // round child's cheeks and jaw
    f.add(Ellipsoid(hc + v(0.0, -0.55, -1.05), v(1.75, 1.6, 1.35), M3::ID), 0.6);
    // tuft root
    f.add(Ellipsoid(hc + v(0.0, -0.62, 2.28), v(0.72, 0.52, 0.32), rot(-25.0, 0.0, 0.0)), 0.15);
    // forelock tuft, strands curling forward
    for (j, x) in [-0.5, -0.2, 0.12, 0.42].into_iter().enumerate() {
        let a = hc + v(x, -0.7 - 0.05 * j as f64, 2.35);
        let tip = hc + v(x * 1.35 + 0.08 * (j % 2) as f64, -1.45 + 0.1 * (j % 2) as f64, 2.62 - 0.08 * j as f64);
        f.add(
            Tube::new(
                &spline(&[a, (a + tip) / 2.0 + v(0.0, 0.0, 0.18), tip], 3),
                &[&[fp(0.32, 0.5); 4][..], &[fp(0.28, 0.47); 3]].concat(),
                false,
            ),
            0.08,
        );
    }
    let head_top = (hc[2] + 2.75).max(tips.iter().copied().fold(f64::MIN, f64::max)) - h;
    let ec = hc + v(0.0, -2.0, 0.55);
    // wide socket
    f.sub(Ellipsoid(ec + v(0.0, -0.1, 0.0), v(1.7, 0.85, 1.35), M3::ID), 0.15);
    // eyeball
    f.add(Sphere(ec + v(0.0, 0.75, 0.0), 1.45), 0.05);
    // iris, a low dome on the eyeball
    f.add(Sphere(ec + v(0.0, 0.05, -0.05), 0.82), 0.03);
    // iris ring
    f.add(Ring(ec + v(0.0, -0.5, -0.05), v(0.0, -1.0, 0.0).unit(), 0.74, fp(0.1, 0.17)), 0.03);
    // pupil
    f.sub(Sphere(ec + v(0.0, fp(-1.08, -1.2), -0.05), 0.38), 0.03);
    // upper lid
    f.add(Ellipsoid(ec + v(0.0, -0.15, 1.25), v(fp(1.8, 1.65), fp(0.6, 0.7), fp(0.4, 0.56)), rot(-12.0, 0.0, 0.0)), 0.12);
    // lower lid
    f.add(Ellipsoid(ec + v(0.0, -0.05, -1.22), v(fp(1.5, 1.4), fp(0.52, 0.62), fp(0.34, 0.5)), M3::ID), 0.12);
    for sx in [-1.0, 1.0] {
        // brow
        f.add(
            Ellipsoid(hc + v(sx * 0.85, -1.0, 2.25), v(0.72, fp(0.34, 0.48), fp(0.32, 0.48)), rot(-55.0, -sx * 12.0, -sx * 16.0)),
            0.15,
        );
        // ear
        f.add(Ellipsoid(hc + v(sx * 2.35, 0.1, -0.2), v(0.3, 0.45, 0.62), M3::ID), 0.15);
    }
    // button nose
    f.add(Sphere(hc + v(0.0, -2.2, -1.12), 0.27), 0.1);
    let mc = hc + v(0.0, -1.95, -1.65);
    // open mouth
    f.sub(Ellipsoid(mc, v(0.62, 0.5, 0.36), M3::ID), 0.08);
    // one smooth, broad tongue lolling over the lower lip and chin, its rounded tip curling forward
    let t = spline(
        &[
            hc + v(0.0, -1.75, -1.62),
            hc + v(0.0, -2.3, -1.75),
            hc + v(0.03, -2.5, -2.1),
            hc + v(0.06, -2.48, -2.5),
            hc + v(0.09, -2.72, -2.85),
            hc + v(0.12, -3.05, -2.82),
        ],
        4,
    );
    let n_t = t.len();
    let (sides, mut normals) = side_frames(&t, v(1.0, 0.0, 0.0));
    if normals[0][2] < 0.0 {
        normals.iter_mut().for_each(|n| *n = -*n);
    }
    let thick = fp(0.31, 0.5);
    let width = |i: usize| interp(i as f64 / (n_t - 1) as f64, &[0.0, 0.25, 0.7, 1.0], &[0.52, 0.62, 0.6, 0.5]);
    let band: Vec<Section> =
        (0..n_t).map(|i| Section { at: t[i], side: sides[i], normal: normals[i], w: width(i), t: thick }).collect();
    for part in sweep(&band, 6) {
        f.add(part, 0.08);
    }
    let end = band[n_t - 1];
    let tg_e = (t[t.len() - 1] - t[t.len() - 2]).unit();
    // rounded tip
    f.add(Ellipsoid(end.at, v(end.w, end.w * 0.8, end.t), M3([end.side, tg_e, end.normal])), 0.1);
    if !cfg.fdm {
        // central groove
        f.sub(even(&(2..(n_t - 3)).map(|i| t[i] + normals[i] * (thick + 0.05)).collect::<Vec<_>>(), 0.12), 0.04);
    }

    // the temple broom: a long handle and a bound fan of fine twigs, and fallen maple leaves
    let bh = v(-6.8, 2.4, g + 0.45);
    let bd = v(0.55, -0.85, 0.0).unit();
    let side = bd.cross(UP).unit();
    // handle
    f.add(Cone(bh, bh + bd * 7.6, fp(0.42, 0.52), fp(0.42, 0.52)), 0.15);
    let bb = bh + bd * 7.6;
    // bundled neck of the head
    f.add(Cone(bb - bd * 0.3, bb + bd * 0.9, 0.46, 0.62), 0.1);
    for o in [0.05, 0.6] {
        // bindings
        f.add(Ring(bb + bd * o, bd.unit(), 0.5 + 0.12 * o, fp(0.14, 0.22)), 0.04);
    }
    let nt = cfg.choose(17, 8);
    // twigs splaying into a fan, lying on the stones
    for j in 0..nt {
        let u = -1.0 + 2.0 * j as f64 / (nt as f64 - 1.0) + rng.uniform(-0.04, 0.04);
        let ang = (28.0 * u).to_radians();
        let dr = bd * ang.cos() + side * ang.sin();
        let l = rng.uniform(2.4, 3.2);
        let a = bb + bd * 0.7 + side * u * 0.35 + v(0.0, 0.0, 0.05);
        let mut tip = a + dr * l;
        tip[2] = g + 0.05;
        let mid = (a + tip) / 2.0 + side * rng.uniform(-0.12, 0.12) + v(0.0, 0.0, 0.04);
        f.add(
            Tube::new(
                &spline(&[a, mid, tip], 3),
                &[&[fp(0.3, 0.54); 3][..], &[fp(0.28, 0.52); 2], &[fp(0.27, 0.5); 2]].concat(),
                false,
            ),
            0.06,
        );
        // a side twiglet
        if !cfg.fdm && j % 4 == 1 {
            let b0 = a + dr * l * 0.55;
            f.add(
                Cone(b0, b0 + (dr + side * (if u < 0.0 { 0.6 } else { -0.6 })).unit() * 0.7 + v(0.0, 0.0, -0.05), 0.26, 0.24),
                0.04,
            );
        }
    }
    for (x, y) in [(4.6, -5.4), (6.2, -2.8), (-3.2, -6.4), (5.2, 4.6), (-1.8, 6.6), (2.6, -6.8)] {
        let c = v(x, y, g + 0.12);
        let ang = rng.uniform(0.0, TAU);
        // five-lobed maple leaf, pointed lobes, lying on the flagstones
        for lobe in 0..5 {
            let a = ang + (lobe as f64 - 2.0) * 0.62;
            let uu = v(a.cos(), a.sin(), 0.0);
            let ln = if [1, 2, 3].contains(&lobe) { 0.72 } else { 0.55 };
            f.add(flat_ellipse(c + uu * ln * 0.85, uu, v(-uu[1], uu[0], 0.0), UP, ln, fp(0.3, 0.46), fp(0.32, 0.5)), 0.08);
        }
        let sd = v(-ang.cos(), -ang.sin(), 0.0);
        // stem
        f.add(rod(c, c + sd * 0.75 + v(0.0, 0.0, -0.05), rf(0.15)), 0.05);
    }
    figure(on_base(cfg, f, DIAM, Style::Flagstone, SEED)?, &[("head_top", head_top)])
}
