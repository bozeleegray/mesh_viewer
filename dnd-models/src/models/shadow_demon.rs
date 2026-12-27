//! Shadow Demon, Medium, 25 mm base: a winged demon of living darkness, crouched on a broken column and reaching
//! down to pinch out the last lantern.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, interp, linspace, rot, v};
use crate::kits::common::largest;
use crate::kits::fiend::ribbon;
use crate::kits::membrane::polyline;
use crate::kits::monster::imp::{Cyl, Panel};
use crate::kits::monster::undead::ik;
use crate::kits::spined::{GROW, claw, flame, horn, limb, slab, taper, tip, trim};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Local, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Raised ragged wing: arm, thumb hook, three fingers and torn webs between them.
fn wing(cfg: &Cfg, f: &mut Field, sx: f64, at: &dyn Fn(f64, f64, f64) -> V3) {
    let tm = cfg.pick(0.7, 0.95);
    let q = |x: f64, y: f64, z: f64| at(sx * x, y, z);
    let (sh, el, wr) = (q(1.4, 3.0, 18.6), q(5.0, 5.6, 22.2), q(6.6, 5.0, 27.6));
    let fing = [
        [wr, q(8.4, 4.6, 29.8), q(10.2, 3.6, 31.4)],
        [wr, q(9.4, 5.4, 26.6), q(11.0, 4.2, 23.0)],
        [wr, q(8.6, 6.8, 22.0), q(9.0, 6.6, 16.0)],
    ];
    let low = [sh, q(2.2, 4.8, 15.4), q(3.4, 5.8, 12.0)];
    let mid = q(5.4, 7.0, 15.6);
    let mut web = |a: &[V3], b: &[V3], n: (usize, usize), scallop: f64, sag: f64| {
        let panel = Panel::new(polyline(a), polyline(b), tm, scallop, sag, v(0.0, 1.0, 0.0), false);
        f.apply_each(&panel.ops(cfg, n));
    };
    web(&fing[0], &fing[1], (10, 6), 0.34, 0.4);
    web(&fing[1], &fing[2], (10, 6), 0.36, 0.45);
    web(&[el, wr, fing[2][1], fing[2][2]], &[el, mid], (12, 6), 0.22, 0.4);
    web(&[sh, el, mid], &low, (12, 6), 0.3, 0.55);
    f.add(Tube::new(&[sh, (sh + el) / 2.0, el], &[1.2, 0.95, 0.75], false), 0.4);
    f.add(Tube::new(&[el, (el + wr) / 2.0 + v(sx * 0.3, 0.0, 0.0), wr], &[0.75, 0.66, 0.66], false), 0.15);
    f.add(Sphere(el, 0.88), 0.15);
    f.add(Sphere(wr, 0.85), 0.15);
    let r = cfg.pick(0.0, 0.06);
    for g in [&fing[0][..], &fing[1], &fing[2], &[el, mid]] {
        let end = g[g.len() - 1];
        let past = end + (end - g[g.len() - 2]).unit() * 0.6;
        let pts = spline(&[g, &[past]].concat(), 6);
        f.add(Tube::new(&pts, &taper(0.6 + r, 0.4, pts.len(), 1.5), false), 0.12);
    }
    horn(cfg, f, &[wr, wr + v(-sx * 0.3, -1.1, 1.0), wr + v(-sx * 0.3, -2.2, 0.8)], 0.65, 0.24, 0.12, 1.8, 6);
}

/// Square-framed lantern standing at c (its foot), with a flame dragged up and back toward the claws.
fn lantern(cfg: &Cfg, f: &mut Field, c: V3) {
    let post = cfg.pick(0.34, 0.48);
    let up = |z: f64| c + UP * z;
    f.add(Cuboid(up(0.35), v(1.5, 1.5, 0.4), 0.15, M3::ID), 0.0);
    for x in [-1.15, 1.15] {
        for y in [-1.15, 1.15] {
            f.add(Cone(c + v(x, y, 0.5), c + v(x, y, 3.9), post, post), 0.05);
        }
    }
    f.add(Cuboid(up(3.95), v(1.55, 1.55, 0.32), 0.15, M3::ID), 0.05);
    f.add(Cone(up(0.5), up(1.5), 0.55, 0.5), 0.05); // candle
    flame(cfg, f, up(1.85), 1.9, 0.62, 1.3);
    f.add(Cone(up(4.1), up(4.8), 1.1, 0.45), 0.08); // cap
    f.add(Ring(up(5.35), v(0.0, 1.0, 0.0), 0.65, cfg.pick(0.3, 0.45)), 0.08);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 1159;
    let (r_b, h, r_top) = base_dims(DIAM);
    let vox = cfg.vox(cfg.pick(0.128, 0.138));
    let mut f = Field::new(v(-r_b - 0.4, -r_b - 0.4, h - 0.7), v(r_b + 0.4, r_b + 0.4, h + 34.0), vox);
    let at = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let (n3, n1) = (Noise3::new(2.4, SEED + 1), Noise3::new(0.8, SEED + 2));
    let stone = |p: V3| 0.16 * n3.at(p) + 0.08 * n1.at(p);

    // trunk: hips low, starved chest thrown forward
    let pelvis = at(0.0, 2.8, 14.0);
    let c = Local { c: at(0.0, 0.9, 18.4), r: rot(28.0, 0.0, 0.0), s: 1.0 };
    f.add(Ellipsoid(pelvis, v(1.9, 1.6, 1.7), M3::ID), 0.0);
    f.add(Ellipsoid(at(0.0, 2.4, 15.8), v(1.35, 1.2, 2.2), rot(20.0, 0.0, 0.0)), 0.9);
    f.add(c.ball(v(0.0, 0.0, 0.1), v(2.8, 2.0, 2.5)), 0.9);
    f.add(c.ball(v(0.0, 0.9, 1.2), v(3.0, 1.7, 1.7)), 0.7);
    for sx in [-1.0, 1.0] {
        // ribs
        for z in [-0.2, -1.0, -1.8] {
            let pts = [c.p(v(sx * 2.7, 0.4, z + 0.5)), c.p(v(sx * 2.2, -1.35, z)), c.p(v(sx * 0.8, -2.0, z + 0.3))];
            f.add(Tube::new(&spline(&pts, 5), &[0.32; 11], false), 0.15);
        }
    }
    f.add(c.cone(v(0.0, -1.95, 0.9), v(0.0, -1.75, -1.2), 0.34, 0.34), 0.2); // breastbone
    for (y, z) in [(1.7, 2.3), (2.2, 1.0), (2.1, -0.4), (1.7, -1.8), (1.3, -3.1)] {
        // spine knobs
        let pts = [c.p(v(0.0, y - 0.5, z)), c.p(v(0.0, y + 0.6, z + 0.2)), c.p(v(0.0, y + 1.2, z + 0.9))];
        horn(cfg, &mut f, &pts, 0.6, 0.25, 0.25, 1.8, 6);
    }

    // legs: folded, talons hooked over the front of the stump
    for sx in [-1.0, 1.0] {
        let (hip, knee) = (at(sx * 1.4, 2.7, 14.0), at(sx * 4.3, -0.9, 17.2));
        let (hock, foot) = (at(sx * 3.0, 3.3, 12.0), at(sx * 2.3, -0.9, 10.3));
        limb(&mut f, hip, knee, &[(0.0, 1.5), (0.4, 1.35), (0.85, 0.85), (1.0, 0.9)], 0.6);
        limb(&mut f, knee, hock, &[(0.0, 0.85), (0.35, 0.95), (0.8, 0.6), (1.0, 0.65)], 0.2);
        limb(&mut f, hock, foot, &[(0.0, 0.65), (0.5, 0.6), (1.0, 0.75)], 0.2);
        f.add(Sphere(knee, 0.95), 0.15);
        f.add(Ellipsoid(foot, v(1.1, 1.2, 0.75), M3::ID), 0.3);
        for t in [-1.0, 0.0, 1.0] {
            let a = foot + v(t * 0.55, -0.5, 0.0);
            let pts = [a, a + v(t * 0.45, -1.2, 0.35), a + v(t * 0.7, -2.1, -0.2), a + v(t * 0.7, -2.4, -1.5)];
            horn(cfg, &mut f, &pts, 0.68, 0.3, 0.12, 2.3, 6);
        }
    }

    // arms: the right one long and low to the lantern, the left lifted and open
    let lamp = at(-3.6, -7.8, 2.6);
    for (sx, wr, pole, a0, a1) in
        [(-1.0, at(-4.6, -7.0, 10.8), v(-1.0, 0.5, 0.4), 6.8, 6.4), (1.0, at(8.0, -4.6, 21.0), v(0.8, 0.6, -1.0), 5.0, 5.0)]
    {
        let sh = c.p(v(sx * 2.9, -0.1, 1.5));
        let el = ik(sh, wr, a0, a1, pole);
        f.add(Sphere(sh, 1.3), 0.45);
        limb(&mut f, sh, el, &[(0.0, 1.05), (0.45, 0.9), (0.9, 0.65), (1.0, 0.75)], 0.3);
        limb(&mut f, el, wr, &[(0.0, 0.72), (0.3, 0.88), (0.85, 0.56), (1.0, 0.62)], 0.2);
        f.add(Sphere(el, 0.82), 0.12);
        let o = (el - (sh + wr) / 2.0).unit();
        horn(cfg, &mut f, &[el, el + o * 1.3 + UP * 0.2, el + o * 2.3 + UP * 1.1], 0.6, 0.24, 0.15, 1.8, 6);
        if sx < 0.0 {
            claw(cfg, &mut f, wr, lamp + UP * 3.6 - wr, v(0.4, 0.3, -0.8), 2.9);
        } else {
            claw(cfg, &mut f, wr, v(0.25, -0.55, 0.8), v(-0.6, -0.7, -0.2), 3.0);
        }
    }
    for sx in [-1.0, 1.0] {
        wing(cfg, &mut f, sx, &at);
    }

    // tail: down behind the stump, its barbed end lifting clear to one side
    let tail = spline(
        &[
            pelvis + v(0.0, 0.6, -0.2),
            at(0.4, 6.4, 12.4),
            at(1.8, 8.0, 8.6),
            at(4.4, 7.4, 6.4),
            at(7.0, 4.6, 6.0),
            at(8.4, 1.2, 7.6),
            at(8.4, -0.8, 10.0),
        ],
        8,
    );
    let n = tail.len();
    let rs: Vec<f64> = linspace(0.0, 1.0, n).map(|t| interp(t, &[0.0, 0.15, 0.55, 1.0], &[1.2, 0.95, 0.72, 0.52])).collect();
    f.add(Tube::new(&tail, &rs, false), 0.4);
    let (end, td) = (tail[n - 1], (tail[n - 1] - tail[n - 4]).unit());
    let side = td.cross(v(0.0, 1.0, 0.0)).unit();
    for g in [-1.0_f64, 0.0, 1.0] {
        let e = (td + side * g * 0.9).unit();
        let far = end + e * if g == 0.0 { 2.6 } else { 1.9 } - td * 0.2 * g.abs();
        horn(cfg, &mut f, &[end - td * 0.3, end + e * 1.2, far], 0.62, 0.24, 0.2, 1.8, 6);
    }

    // head: narrow skull thrust forward and tipped down at the light
    let k = Local { c: at(-0.3, -3.1, 21.7), r: rot(2.0, 0.0, -10.0), s: 1.22 };
    f.add(Cone(c.p(v(0.0, -0.2, 1.9)), k.p(v(0.0, 0.8, -0.3)), 1.5, 1.3), 0.6);
    f.add(k.ball(v(0.0, 0.2, 0.5), v(1.85, 2.1, 1.75)), 0.4);
    f.add(k.ball(v(0.0, -1.45, -0.35), v(1.4, 1.35, 0.9)), 0.35); // muzzle
    f.add(k.ell(v(0.0, -1.05, -2.05), v(1.3, 1.75, 0.62), rot(20.0, 0.0, 0.0)), 0.25); // jaw
    f.add(k.cone(v(0.0, -2.2, -2.45), v(0.0, -2.9, -3.2), 0.55, tip(cfg, 0.26)), 0.2); // chin barb
    for sx in [-1.0, 1.0] {
        f.add(k.cone(v(sx * 1.3, 0.2, -0.4), v(sx * 1.05, -0.6, -1.85), 0.6, 0.5), 0.25);
    }
    f.sub(k.ell(v(0.0, -2.15, -1.33), v(1.45, 1.7, 0.62), rot(9.0, 0.0, 0.0)), 0.08); // grin
    for sx in [-1.0, 1.0] {
        f.sub(k.ell(v(sx * 0.82, -1.75, 0.45), v(0.72, 0.8, 0.55), rot(0.0, sx * -22.0, 0.0)), 0.08);
        f.add(k.sphere(v(sx * 0.8, -1.26, 0.42), cfg.pick(0.34, 0.38)), 0.02); // ember
        f.add(k.cone(v(sx * 0.2, -2.0, 0.95), v(sx * 1.75, -1.15, 1.6), 0.3, 0.34), 0.1); // brow
        for (x, ln) in [(0.95, 0.75), (0.35, 0.4)] {
            let (a, b) = (v(sx * x, -2.55 + 0.4 * x, -0.75), v(sx * x, -2.65 + 0.4 * x, -0.8 - ln));
            f.add(k.cone(a, b, 0.3, tip(cfg, 0.24)), 0.04);
        }
        f.add(k.cone(v(sx * 0.68, -2.3, -2.15), v(sx * 0.7, -2.45, -1.55), 0.36, tip(cfg, 0.22)), 0.06);
        // long horns swept back and up, small ones below
        let long = [(1.0, -0.6, 1.5), (2.3, 0.2, 3.1), (3.3, 1.8, 3.7), (3.5, 3.4, 3.4), (3.4, 4.4, 4.4)];
        horn(cfg, &mut f, &long.map(|(x, y, z)| k.p(v(sx * x, y, z))), 0.85, 0.26, 0.2, 1.4, 6);
        let small = [(1.5, 0.3, 0.2), (2.8, 1.1, 0.4), (3.5, 2.3, 1.4)];
        horn(cfg, &mut f, &small.map(|(x, y, z)| k.p(v(sx * x, y, z))), 0.6, 0.24, 0.2, 1.8, 6);
    }

    // smoky hide, and smoke peeling off elbows, heels and the small of the back
    let (s1, s2) = (Noise3::new(1.4, SEED + 3), Noise3::new(0.6, SEED + 4));
    f.ripple(0.6, |p| 0.09 * s1.at(p) + 0.04 * s2.at(p));
    for sx in [-1.0, 1.0] {
        ribbon(cfg, &mut f, at(sx * 3.2, 3.3, 11.8), v(sx * 0.8, 0.7, -0.5), UP, 5.0, -1.0, 1.05, 26, 0.45, sx * 0.8);
        ribbon(cfg, &mut f, at(sx * 1.8, 3.6, 16.0), v(sx * 0.6, 1.0, 0.1), UP, 4.8, 1.0, 1.1, 26, 0.42, -sx * 0.6);
    }

    // the column stump, fluted and broken, with smoke wound down it
    let (cx, cy) = (0.0, 1.5);
    for (r, z0, z1) in [(4.9, -0.6, 1.1), (4.3, 1.0, 2.0)] {
        let step = Ellipsoid(at(cx, cy, (z0 + z1) / 2.0), v(r, r, z1 - z0), M3::ID);
        f.add(Displace(step, stone, 0.25), 0.05);
    }
    f.add(slab((cx, cy), 3.3, h + 1.5, h + 8.6, (0.16, -0.05), SEED + 5, &stone), 0.1);
    f.add(slab((cx - 0.2, cy - 0.1), 2.9, h + 8.0, h + 9.9, (-0.12, 0.08), SEED + 6, &stone), 0.1);
    for j in 0..12 {
        // flutes
        let a = 2.0 * PI * f64::from(j) / 12.0;
        let u = v(a.cos(), a.sin(), 0.0) * 3.45;
        f.sub(Cone(at(cx, cy, 2.4) + u, at(cx, cy, 7.6) + u, 0.5, 0.5), 0.08);
    }
    let coil = |t: f64| {
        let (a, rr) = (-0.4 + 7.0 * t, 3.3 + 0.35 * t);
        at(cx + rr * a.cos(), cy + rr * a.sin(), 9.6 - 8.6 * t)
    };
    let rs: Vec<f64> = linspace(0.0, 1.0, 44).map(|t| interp(t, &[0.0, 0.2, 0.8, 1.0], &[0.5, 0.85, 0.65, 0.4])).collect();
    f.add(Tube::new(&linspace(0.0, 1.0, 44).map(coil).collect::<Vec<_>>(), &rs, false), 0.45);

    // lantern on a low block
    f.add(Displace(Cuboid(at(-3.6, -7.8, 1.0), v(2.2, 2.0, 1.6), 0.35, rot(0.0, 0.0, 17.0)), stone, 0.3), 0.15);
    lantern(cfg, &mut f, lamp);

    // broken sword
    let (a, b) = (at(3.0, -10.0, 0.45), at(7.4, -6.2, 0.45));
    let d = (b - a).unit();
    let s = d.cross(UP).unit();
    let m = M3([s, d, UP]);
    f.add(Sphere(a, 0.75), 0.05);
    f.add(Cone(a, a + d * 1.9, 0.55, 0.55), 0.05);
    f.add(Cone(a + d * 1.9 - s * 1.5, a + d * 1.9 + s * 1.5, 0.52, 0.52), 0.1);
    f.add(Cuboid(a + d * 3.6, v(0.75, 1.7, 0.45), 0.2, m), 0.1);
    f.add(Cuboid(a + d * 6.4 + s * 0.7, v(0.72, 0.9, 0.4), 0.2, rot(0.0, 0.0, 28.0) * m), 0.05);

    // fallen capital and drum with joint grooves round it, loose stones
    f.add(Displace(Cuboid(at(8.2, 4.4, 1.2), v(1.9, 1.9, 1.3), 0.4, rot(14.0, -8.0, 33.0)), stone, 0.3), 0.15);
    let (drum, axis) = (at(-8.1, 2.5, 1.6), v(0.3, 1.0, -0.04).unit());
    f.add(Displace(Cyl::new(drum, axis, 1.9, 2.3, 0.3), stone, 0.3), 0.15);
    for t in [-1.0, 1.0] {
        f.sub(Ring(drum + axis * t, axis, 2.0, 0.35), 0.05);
    }
    for (x, y, r) in [(-7.8, -3.8, 0.8), (8.9, -2.4, 0.9), (-3.8, 8.8, 0.9), (2.4, 9.2, 0.7), (1.0, -8.6, 0.6)] {
        let loose = Ellipsoid(at(x, y, 0.15), v(r * 1.2, r, r * 0.8), rot(8.0, 11.0, 53.0 * x));
        f.add(Displace(loose, stone, 0.3), 0.2);
    }
    if cfg.fdm {
        f.map(|_, d| d - GROW);
    }
    trim(&mut f, h, r_b, r_top, 0.2);
    let head_top = k.p(v(0.0, 0.2, 2.25))[2] - h;
    let base = textured_base(DIAM, Style::Flagstone, SEED, cfg)?;
    figure(largest(base.union(&f.to_solid()?)), &[("head_top", head_top)])
}
