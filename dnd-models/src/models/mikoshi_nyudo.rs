//! Mikoshi-nyudo, Medium, 25 mm base: the looking-over monk of Japanese folklore, a shaven-headed priest
//! who appears at night by walls and fences; the more one looks up at him, the taller he grows, his neck
//! stretching up to peer down over the top of whatever the traveller hides behind. He stands behind a bamboo
//! fence, his robe and short body ordinary, but his neck rises in a long, sinuous S high over the fence, his big
//! bald head hanging down over the top to leer at the viewer with a wide grin and bulging eyes.
use crate::bases::{base_dims, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::common::{arange, on_base};
use crate::kits::garb::Dress;
use crate::kits::undead::{even, spline};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 6262;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 22.5), cfg.vox(0.075));
    let mut rng = Rng::new(SEED);
    let g = h + 0.2;

    // bamboo fence across the base: uneven culms, a few leaning, a gap with a broken culm, a lantern on the gate post
    let fy = 0.0;
    let fh = 9.0;
    for x in [-9.0, 0.0] {
        // posts
        f.add(Cone(v(x, fy, g - 0.4), v(x, fy, g + fh + 0.6), 0.65, 0.6), 0.1);
    }
    // the taller gate post, with a lantern hung from an arm
    let gp = v(9.0, fy, g);
    f.add(Cone(gp - v(0.0, 0.0, 0.4), gp + v(0.0, 0.0, fh + 2.6), 0.75, 0.66), 0.1);
    let arm = [gp + v(0.0, 0.0, fh + 2.0), gp + v(0.0, -1.4, fh + 2.1)];
    f.add(even(&arm, fp(0.3, 0.45)), 0.08);
    let lc = arm[1] + v(0.0, 0.0, -1.6);
    // cord
    f.add(Cone(arm[1], lc + v(0.0, 0.0, 0.9), rf(0.15), rf(0.15)), 0.03);
    // paper lantern
    f.add(Ellipsoid(lc, v(0.75, 0.75, 0.95), M3::ID), 0.05);
    for dz in [-0.55, -0.18, 0.18, 0.55] {
        // its hoops
        f.add(Ring(lc + v(0.0, 0.0, dz), UP, 0.75 * (1.0 - (dz / 0.95).powi(2)).sqrt(), fp(0.12, 0.22)), 0.03);
    }
    for dz in [-0.95, 0.95] {
        f.add(Cone(lc + v(0.0, 0.0, dz * 0.9), lc + v(0.0, 0.0, dz * 1.1), 0.42, 0.42), 0.04);
    }
    for z in [g + 2.5, g + 6.0, g + fh - 0.3] {
        // rails
        f.add(Cone(v(-10.5, fy - 0.7, z), v(10.5, fy - 0.7, z), fp(0.35, 0.5), fp(0.35, 0.5)), 0.08);
    }
    // vertical culms
    for x in arange(-10.0, 10.5, fp(0.85, 1.2)) {
        if -5.3 < x && x < -3.9 {
            // a gap where culms have fallen out
            continue;
        }
        let hs = fh - rng.uniform(0.0, 1.1);
        let lean = if rng.unit() < 0.3 { v(rng.uniform(-0.25, 0.25), 0.0, 0.0) } else { V3::splat(0.0) };
        let top = v(x, fy, g + hs) + lean * hs * 0.15;
        f.add(Cone(v(x, fy, g - 0.4), top, fp(0.36, 0.5), fp(0.34, 0.48)), 0.04);
        for z in arange(g + 1.5, g + hs - 0.3, 2.2) {
            let t = (z - g) / hs;
            // nodes
            f.add(Ring(v(x, fy, z) + lean * hs * 0.15 * t, UP, fp(0.36, 0.5), fp(0.1, 0.18)), 0.02);
        }
    }
    // a broken culm in the gap, snapped off with a splintered top
    let bx = -3.85;
    f.add(Cone(v(bx, fy, g - 0.4), v(bx, fy, g + 3.6), fp(0.36, 0.5), fp(0.35, 0.5)), 0.04);
    for j in 0..4 {
        let a = j as f64 * PI / 2.0 + 0.4;
        let q = v(bx + 0.18 * a.cos(), fy + 0.18 * a.sin(), g + 3.5);
        f.add(Cone(q, q + v(0.1 * a.cos(), 0.1 * a.sin(), rng.uniform(0.5, 1.1)), fp(0.18, 0.28), rf(0.12)), 0.03);
    }
    let top_piece = v(bx - 1.4, fy - 1.6, g + 0.3);
    // the snapped-off length lying on the ground
    f.add(Cone(top_piece, top_piece + v(2.4, -1.2, 0.1), fp(0.34, 0.5), fp(0.34, 0.5)), 0.05);
    for x in [-9.0, 0.0, 9.0] {
        for z in [g + 2.5, g + 6.0, g + fh - 0.3] {
            // bindings
            f.add(Ring(v(x, fy - 0.4, z), v(1.0, 0.0, 0.3).unit(), 0.55, fp(0.15, 0.22)), 0.03);
        }
    }

    // the monk behind the fence: robe folds, a kesa strap, a rosary looped over one hand, his straw hat fallen behind
    let (mx, my) = (1.5, 3.4);
    f.add(
        Dress {
            c: v(mx, my, 0.0),
            rx: 2.2,
            ry: 1.8,
            z_top: g + 8.0,
            z_bot: g + 0.0,
            flare: 0.12,
            folds: (0.2, 12.0),
            hem_amp: 0.12,
            bead: 0.3,
            back_bulge: 0.0,
        },
        0.2,
    );
    let ch = v(mx, my, g + 9.2);
    f.add(Ellipsoid(ch, v(2.3, 1.7, 1.9), M3::ID), 0.6);
    // deep robe folds falling from the chest
    for j in 0..6 {
        let a = (-150.0 + 50.0 * j as f64 + rng.uniform(-8.0, 8.0)).to_radians();
        let r0 = v(mx + 2.0 * a.cos(), my + 1.6 * a.sin(), g + 8.0);
        let r1 = v(mx + 3.0 * (a + 0.05).cos(), my + 2.5 * (a + 0.05).sin(), g + 0.6);
        f.add(
            Tube::new(
                &[r0, (r0 + r1) / 2.0 + v(a.cos() * 0.2, a.sin() * 0.2, 0.0), r1],
                &[0.4, rng.uniform(0.45, 0.6), 0.55],
                false,
            ),
            0.6,
        );
    }
    // kesa strap
    f.add(even(&[ch + v(1.8, -1.0, 1.0), ch + v(-1.2, -1.5, -1.6)], 0.45), 0.15);
    // arms forward, hands gripping the top rail
    for sx in [-1.0, 1.0] {
        let sh = ch + v(sx * 2.1, 0.0, 0.6);
        let hd = v(mx + sx * 2.0, fy - 0.3, g + fh - 0.1);
        f.add(Tube::new(&[sh, sh + v(sx * 0.4, -1.4, -0.5), hd], &[0.8, 0.65, 0.48], false), 0.3);
        // sleeve
        f.add(Ellipsoid(sh + v(sx * 0.4, -0.9, -1.3), v(0.7, 0.9, 1.2), M3::ID), 0.3);
        f.add(Ellipsoid(hd + v(0.0, -0.2, 0.25), v(0.55, 0.5, 0.45), M3::ID), 0.15);
        for j in 0..4 {
            // fingers over the rail
            f.add(
                Cone(hd + v(-0.3 + 0.2 * j as f64, -0.4, 0.3), hd + v(-0.3 + 0.2 * j as f64, -0.75, -0.25), rf(0.2), rf(0.18)),
                0.04,
            );
        }
        // a rosary looped over this wrist, hanging down the near side of the fence
        if sx < 0.0 {
            let loops = linspace(0.0, PI, 13)
                .map(|t| hd + v(-0.5 + 1.1 * t / PI, -0.75 - 0.15 * t.sin(), 0.1 - 2.2 * t.sin()))
                .collect::<Vec<_>>();
            for q in loops.iter().copied() {
                // beads, hanging in a swag from the wrist
                f.add(Sphere(q, fp(0.28, 0.4)), 0.06);
            }
            f.add(even(&loops, rf(0.12)), 0.03);
            let tas = loops[6] + v(0.0, 0.0, -0.35);
            // its tassel
            f.add(Cone(tas, tas + v(0.0, 0.0, -1.0), 0.3, 0.42), 0.08);
        }
    }
    let hat = v(4.8, 6.6, g + 0.2);
    // his straw hat, fallen behind him
    f.add(Cone(hat, hat + v(0.3, 0.4, 1.0).unit() * 1.2, 2.3, 0.3), 0.15);

    // the long sinuous neck: tapering toward the head, creased at its bends, an Adam's apple, cords down the throat
    let nk = spline(
        &[
            ch + v(0.0, -0.3, 1.4),
            ch + v(0.6, 0.4, 5.0),
            ch + v(-0.8, -0.6, 9.0),
            v(0.0, fy - 1.2, g + 19.0),
            v(-0.6, fy - 3.4, g + 17.2),
        ],
        5,
    );
    let nn = nk.len();
    let nr = (0..nn).map(|i| 1.05 - 0.33 * i as f64 / (nn as f64 - 1.0)).collect::<Vec<_>>();
    f.add(Tube::new(&nk, &nr, false), 0.3);
    for i in 2..(nn - 2) {
        let d = (nk[i + 1] - nk[i - 1]).unit();
        let cur = nk[i + 1] - nk[i] - (nk[i] - nk[i - 1]);
        if cur.len() < 0.001 {
            continue;
        }
        // the inside of the bend, where the skin bunches
        let inner = (cur - d * cur.dot(d)).unit();
        let side = d.cross(inner);
        if i % 2 == 0 {
            let arc =
                linspace(-1.0, 1.0, 7).map(|t| nk[i] + (inner * t.cos() + side * t.sin()) * (nr[i] + 0.05)).collect::<Vec<_>>();
            // a crease
            f.sub(even(&arc, fp(0.12, 0.17)), 0.04);
            let arc2 = linspace(-0.8, 0.8, 6)
                .map(|t| nk[i] + d * 0.32 + (inner * t.cos() + side * t.sin()) * (nr[i] + 0.02))
                .collect::<Vec<_>>();
            // the fold of skin between creases
            f.add(even(&arc2, fp(0.14, 0.2)), 0.06);
        }
    }
    let mut th_dir = Vec::new();
    // the throat: the underside of the arching neck
    for i in 0..nn {
        let d = (nk[(i + 1).min(nn - 1)] - nk[i.saturating_sub(1)]).unit();
        let down = v(0.0, -0.4, -1.0);
        th_dir.push((down - d * down.dot(d)).unit());
    }
    // neck cords
    for sx in [-1.0, 1.0] {
        let sideax = (0..nn)
            .map(|i| (nk[(i + 1).min(nn - 1)] - nk[i.saturating_sub(1)]).unit().cross(th_dir[i]).unit())
            .collect::<Vec<_>>();
        let cord = (nn / 2..(nn - 1)).map(|i| nk[i] + (th_dir[i] * 0.55 + sideax[i] * sx * 0.65) * nr[i]).collect::<Vec<_>>();
        f.add(even(&cord, fp(0.2, 0.28)), 0.15);
    }
    let ia = nn - 4;
    // Adam's apple
    f.add(Ellipsoid(nk[ia] + th_dir[ia] * nr[ia] * 0.85, v(0.4, 0.4, 0.45), M3::ID), 0.2);
    // big bald head hanging down over the near side: gaunt, heavy-lidded, staring, an ominous grin
    let hc = nk[nk.len() - 1] + v(0.0, -1.0, -1.4);
    let rh = rot(25.0, 0.0, 0.0);
    f.add(Ellipsoid(hc, v(1.85, 1.8, 2.1), rh), 0.3);
    let fys = hc[1] - 1.7;
    // heavy brow
    f.add(Ellipsoid(v(hc[0], fys + 0.35, hc[2] + 0.75), v(1.7, 0.5, 0.45), M3::ID), 0.25);
    for sx in [-1.0, 1.0] {
        // hollow temple
        f.sub(Ellipsoid(hc + v(sx * 1.55, -0.6, 0.55), v(0.45, 0.7, 0.6), M3::ID), 0.25);
        // sunken cheek
        f.sub(Ellipsoid(v(hc[0] + sx * 1.0, fys + 0.75, hc[2] - 0.75), v(0.45, 0.4, 0.5), M3::ID), 0.2);
        // sharp cheekbone
        f.add(Ellipsoid(v(hc[0] + sx * 1.15, fys + 0.55, hc[2] - 0.15), v(0.45, 0.3, 0.32), M3::ID), 0.12);
        let e = v(hc[0] + sx * 0.72, fys + 0.35, hc[2] + 0.2);
        // deep socket
        f.sub(Ellipsoid(e, v(0.55, 0.42, 0.42), M3::ID), 0.12);
        // staring eye
        f.add(Sphere(e + v(0.0, 0.12, 0.0), 0.38), 0.04);
        // pupil
        f.sub(Sphere(e + v(0.0, -0.26, -0.08), fp(0.17, 0.2)), 0.02);
        // heavy upper lid, half closed
        f.add(Ellipsoid(e + v(0.0, -0.05, 0.22), v(0.52, 0.3, 0.24), rot(0.0, -sx * 8.0, 0.0)), 0.06);
        // baggy lower lid
        f.add(Ellipsoid(e + v(0.0, -0.1, -0.33), v(0.45, 0.2, 0.14), M3::ID), 0.06);
        // long earlobe
        f.add(Ellipsoid(hc + v(sx * 1.85, 0.3, -0.5), v(fp(0.35, 0.46), 0.6, 1.2), M3::ID), 0.2);
    }
    // long nose
    f.add(Cone(v(hc[0], fys + 0.2, hc[2] - 0.1), v(hc[0], fys - 0.3, hc[2] - 0.7), 0.3, 0.48), 0.2);
    let mc = v(hc[0], fys + 0.45, hc[2] - 1.25);
    let grin = [-1.2, -0.6, 0.0, 0.6, 1.2].map(|x| mc + v(x, 0.1 * x.abs(), 0.35 * (x / 1.2).powi(2)));
    // thin, wide grin
    f.sub(Tube::new(&grin, &[0.18, 0.3, 0.33, 0.3, 0.18], false), 0.05);
    for x in [-0.6, -0.2, 0.2, 0.6] {
        // teeth
        f.add(Cuboid(mc + v(x, 0.15, 0.1 + 0.35 * (x / 1.2).powi(2)), v(fp(0.17, 0.2), 0.25, 0.25), 0.05, M3::ID), 0.02);
    }
    let head_top = nk.iter().copied().map(|p| p[2]).fold(f64::MIN, f64::max) + 1.05 - h;

    // a startled traveller's dropped lantern on the near side, its pole lying beside it
    let dl = v(-3.2, -6.6, g + 0.72);
    let da = v(1.0, 0.35, 0.0).unit();
    // paper lantern on its side
    f.add(Ellipsoid(dl, v(0.95, 0.72, 0.72), M3([da, v(-da[1], da[0], 0.0), UP])), 0.1);
    for k in [-0.55, -0.18, 0.18, 0.55] {
        f.add(Ring(dl + da * k, da.unit(), 0.72 * (1.0 - (k / 0.95).powi(2)).sqrt(), fp(0.12, 0.22)), 0.03);
    }
    for k in [-0.92, 0.92] {
        f.add(Cone(dl + da * k, dl + da * k * 1.15, 0.4, 0.4), 0.04);
    }
    // the pole
    f.add(Cone(dl + da * 1.1, dl + da * 1.1 + v(2.6, -1.0, -0.4), fp(0.22, 0.4), fp(0.22, 0.4)), 0.05);
    figure(on_base(cfg, f, DIAM, Style::Earth, SEED)?, &[("head_top", head_top)])
}
