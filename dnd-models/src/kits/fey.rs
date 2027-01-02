//! Feywild Court (#1582): flower meadow, daisies, tall flowers, creepers and cracks on round walls, doors and windows in them,
//! petal roofs, spiral stems, honey lamps, roses, brambles, bare branches, frost stars, tea things, instruments, small animals.
//! (Rust only)
//!
//! Round walls are surfaces of revolution (`Round`): what grows on one or is painted on it is placed by its angle (0 = front,
//! 90 = +X, as in `kits::underdark::polar`) and its height.
use crate::geom::{linspace, v, M3, UP, V3};
use crate::kits::eth::smooth;
use crate::kits::folk::{hoop, Local};
use crate::kits::forest::small_toadstool;
use crate::kits::jungle::{leaf, tube};
use crate::kits::underdark::{ball, lathe, polar, profile, turn, up};
use crate::kits::village::{bx, chain, cyl, cyl_y, cylinder, diff, hull, place, revolve, section, sphere, torus, union, warped_column};
use crate::kits::village_terrain::moss_plate;
use crate::rng::Rng;
use crate::sdf::{add, sub, Op};
use crate::{Cfg, Manifold};
use std::f64::consts::PI;

/// Top of the ground plate.
pub const GROUND: f64 = crate::kits::village_terrain::MOSS;

/// Surface of revolution about the axis (x, y): radius over height, [[z, r], ...] from the bottom up.
pub struct Round {
    pub x: f64,
    pub y: f64,
    pub prof: Vec<[f64; 2]>,
}

impl Round {
    pub fn r(&self, z: f64) -> f64 {
        profile(&self.prof, z)
    }

    /// Point and outward normal at the angle `ang` and the height z.
    pub fn on(&self, ang: f64, z: f64) -> (V3, V3) {
        let r = self.r(z);
        let [x, y] = polar(self.x, self.y, r, ang);
        let slope = (self.r(z + 0.8) - self.r(z - 0.8)) / 1.6;
        let a = ang.to_radians();
        (v(x, y, z), v(a.sin(), -a.cos(), -slope).unit())
    }

    /// The solid inside the surface, `grow` wider, between two heights.
    pub fn solid(&self, cfg: &Cfg, grow: f64, z0: f64, z1: f64) -> Manifold {
        let mut p = vec![[0.0, z0], [self.r(z0) + grow, z0]];
        p.extend(self.prof.iter().filter(|q| z0 < q[0] && q[0] < z1).map(|q| [q[1] + grow, q[0]]));
        p.extend([[self.r(z1) + grow, z1], [0.0, z1]]);
        revolve(&section(&p), cfg.seg(96)).translate(self.x, self.y, 0.0)
    }

    /// Bead round the wall at height z, its middle on the surface.
    pub fn bead(&self, cfg: &Cfg, z: f64, r: f64) -> Manifold {
        torus(self.r(z), r, cfg.seg(16), cfg.seg(96)).translate(self.x, self.y, z)
    }

    /// Points about 1.2 mm apart on the surface along a line through [[angle, z], ...], with their normals.
    fn line(&self, pts: &[[f64; 2]]) -> Vec<(V3, V3)> {
        let mut out = vec![self.on(pts[0][0], pts[0][1])];
        for w in pts.windows(2) {
            let (a, b) = (w[0], w[1]);
            let n = ((self.on(b[0], b[1]).0 - self.on(a[0], a[1]).0).len() / 1.2).ceil().max(1.0) as usize;
            out.extend((1..=n).map(|i| i as f64 / n as f64).map(|t| self.on(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)));
        }
        out
    }

    /// Creeper along a line on the wall, with a leaf l long at every `every`-th point, left and right in turn.
    pub fn creeper(&self, cfg: &Cfg, pts: &[[f64; 2]], rng: &mut Rng, every: usize, l: f64) -> Manifold {
        creeper(cfg, &self.line(pts), rng, every, l)
    }

    /// Raised frame of a round-headed door at the front, [width, height] clear from the floor `fz`, up to the height `top` at most.
    pub fn door_frame(&self, cfg: &Cfg, door: [f64; 2], fz: f64, top: f64) -> Manifold {
        &round_arch(cfg, door[0] + 4.0, door[1] + 2.0, fz, -24.0, -4.0).translate(self.x, self.y, 0.0) ^ &self.solid(cfg, 0.9, fz - 0.3, top)
    }

    /// Cutter for that door. It widens outward, so that its jambs meet the round wall squarely.
    pub fn door_cut(&self, cfg: &Cfg, door: [f64; 2], fz: f64) -> Manifold {
        let r = self.r(fz + door[1] - 1.1);
        let [near, far] = [6.0, 24.0].map(|d| round_arch(cfg, door[0] * d / r, door[1], fz, -d, -d + 0.01));
        hull(&[near, far]).translate(self.x, self.y, 0.0)
    }

    /// Cutter for a round opening of radius r, from the axis outward; it widens outward like that of the door.
    fn ray(&self, cfg: &Cfg, ang: f64, z: f64, r: f64) -> Manifold {
        let far = cylinder(24.0, 0.05, r * 24.0 / self.r(z), cfg.seg(40)).rotate(90.0, 0.0, 0.0).translate(0.0, 0.0, z);
        turn(&far, self.x, self.y, ang)
    }

    /// Round window at an angle: [frame, cutter, cross of the glazing bars].
    pub fn window(&self, cfg: &Cfg, ang: f64, z: f64, r: f64) -> [Manifold; 3] {
        let frame = &self.ray(cfg, ang, z, r + 1.3) ^ &(&self.solid(cfg, 0.8, z - 8.0, z + 8.0) - &self.solid(cfg, -1.5, z - 9.0, z + 9.0));
        let b = cfg.pick(0.5, 0.65);
        let cross = union(&[bx(-b, b, -24.0, 0.0, z - r - 0.6, z + r + 0.6), bx(-r - 0.6, r + 0.6, -24.0, 0.0, z - b, z + b)]);
        let sheet = &self.solid(cfg, -0.6, z - 8.0, z + 8.0) - &self.solid(cfg, -1.9, z - 9.0, z + 9.0);
        let bars = &turn(&cross, self.x, self.y, ang) ^ &sheet;
        // no bar beyond the frame
        [frame, self.ray(cfg, ang, z, r), &bars ^ &self.ray(cfg, ang, z, r + 0.7)]
    }

    /// Round shut door of a sprite, in relief on the wall: [frame and knob, cutter of the recess, 0.6 mm deep].
    pub fn sprite_door(&self, cfg: &Cfg, ang: f64, z: f64, r: f64) -> [Manifold; 2] {
        let (z0, z1) = (z - r - 2.0, z + r + 2.0);
        let ring = &self.ray(cfg, ang, z, r + cfg.pick(0.7, 1.0)) ^ &(&self.solid(cfg, 0.6, z0, z1) - &self.solid(cfg, -0.8, z0 - 1.0, z1 + 1.0));
        let (p, _) = self.on(ang + (0.5 * r / self.r(z)).to_degrees(), z);
        let knob = ball(cfg, p[0], p[1], p[2], cfg.pick(0.45, 0.6), [1.0; 3], 12);
        let recess = &self.ray(cfg, ang, z, r) - &self.solid(cfg, -0.6, z0 - 1.0, z1 + 1.0);
        // the knob stands on the recessed door
        [union(&[ring, knob]), recess]
    }

    /// Cutter for a crack along a line on the wall, `w` wide in the middle and tapering to its last point; it goes about 0.6 mm
    /// into the wall.
    pub fn crack(&self, cfg: &Cfg, pts: &[[f64; 2]], w: f64) -> Manifold {
        let last = (pts.len() - 1) as f64;
        let rs: Vec<f64> = (0..pts.len()).map(|i| 0.5 * w * (1.0 - 0.45 * i as f64 / last)).map(|r| r.max(cfg.pick(0.35, 0.5))).collect();
        // the middle of the tool lies so far outside that every part of the crack is equally deep
        let c: Vec<V3> = pts.iter().zip(&rs).map(|(p, r)| (self.on(p[0], p[1]), r)).map(|((p, n), r)| p + n * (r - 0.6)).collect();
        chain(&c, &rs, cfg.seg(12))
    }

    /// Daisy of radius r painted in relief on the wall.
    pub fn daisy(&self, cfg: &Cfg, ang: f64, z: f64, r: f64, petals: usize) -> Manifold {
        let (p, n) = self.on(ang, z);
        daisy(cfg, p, n, r, petals, 1.0 / self.r(z))
    }
}

/// Creeper along points of a surface with their normals, with a leaf l long at every `every`-th point, left and right in turn.
pub fn creeper(cfg: &Cfg, line: &[(V3, V3)], rng: &mut Rng, every: usize, l: f64) -> Manifold {
    let r = cfg.pick(0.6, 0.75);
    let c: Vec<V3> = line.iter().map(|&(p, n)| p + n * (0.2 * r)).collect();
    let mut out = vec![tube(cfg, &c, &vec![r; c.len()], 10)];
    for (i, k) in (1..c.len() - 1).step_by(every).enumerate() {
        let (n, t) = (line[k].1, (c[k + 1] - c[k - 1]).unit());
        let s = n.cross(t).unit() * if i % 2 == 0 { 1.0 } else { -1.0 };
        let g = l * rng.uniform(0.88, 1.12);
        out.push(leaf(cfg, line[k].0 + s * (0.36 * g), n, s + t * 0.5, g, 0.7 * g));
    }
    union(&out)
}

/// Round-headed outline, w wide and h high from z0, as a solid between y0 and y1.
pub fn round_arch(cfg: &Cfg, w: f64, h: f64, z0: f64, y0: f64, y1: f64) -> Manifold {
    let r = w / 2.0;
    union(&[bx(-r, r, y0, y1, z0, z0 + h - r), cyl_y(0.0, z0 + h - r, r, y0, y1, cfg.seg(48))])
}

/// Leaf of a round-headed door [width, height]: planks, hinges and a round knob, with `holes` cut through it. It stands on z = 0,
/// its middle at x = 0, its front at y = 0 and its hinges at -X.
pub fn door_leaf(cfg: &Cfg, door: [f64; 2], holes: &[Manifold]) -> Manifold {
    let (w, h, t) = (door[0] - 1.4, door[1] - 0.8, cfg.pick(1.6, 1.8));
    let g = cfg.pick(0.15, 0.25);
    let mut cuts: Vec<Manifold> = [-0.25, 0.0, 0.25]
        .iter()
        .flat_map(|q| [[-1.0, 0.3], [t - 0.3, t + 1.0]].map(|[a, b]| bx(q * w - g, q * w + g, a, b, 0.6, 18.4)))
        .collect();
    cuts.extend_from_slice(holes);
    let knobs = [-0.4, t + 0.4].map(|y| sphere(0.95, cfg.seg(16)).translate(0.36 * w, y, 12.6));
    let hinges = [5.0, 17.0].map(|z| bx(-w / 2.0, w * 0.1, -0.35, t + 0.35, z - 0.6, z + 0.6));
    union(&[vec![diff(&round_arch(cfg, w, h, 0.0, 0.0, t), &cuts)], knobs.to_vec(), hinges.to_vec()].concat())
}

/// Closed body of n petals round the Z axis, each lying `lap` over the next. `prof`: [[z, radius, how far the middle of a petal
/// swells beyond it], ...] from the bottom up. The seams lie at the angles 90, 90 + 360 / n, ... of `polar`.
pub fn petals(cfg: &Cfg, prof: &[[f64; 3]], n: usize, lap: f64) -> Manifold {
    let col = |i: usize| prof.iter().map(|q| [q[0], q[i]]).collect::<Vec<[f64; 2]>>();
    let (rs, swell) = (col(1), col(2));
    let (z0, z1) = (prof[0][0], prof[prof.len() - 1][0]);
    let rib = cfg.pick(0.35, 0.5);
    let f = |a: f64, z: f64| {
        let u = (a * n as f64 / 360.0).rem_euclid(1.0);
        let r = profile(&rs, z);
        let vein = rib * (1.0 - (u - 0.5).abs() * 2.0 * PI * r / n as f64).max(0.0);
        r + lap * (u - 0.5) + profile(&swell, z) * (PI * u).sin() + vein
    };
    let (step, nt) = if cfg.draft { (1.5, 96) } else { (0.6, 360) };
    warped_column(f, z0, z1, ((z1 - z0) / step).ceil() as usize + 1, nt)
}

/// Column grown as a stem of three twisted strands, from z0 to z1, with a spreading foot and a calyx that carries at z1.
pub fn stem(cfg: &Cfg, x: f64, y: f64, z0: f64, z1: f64, r: f64) -> Manifold {
    let f = |a: f64, z: f64| r * (1.0 + 0.14 * (3.0 * a - 26.0 * z).to_radians().cos() + 0.35 * (-(z - z0) / 1.6).exp());
    let (step, nt) = if cfg.draft { (1.5, 24) } else { (0.6, 72) };
    let shaft = warped_column(f, z0, z1 - 0.3, ((z1 - z0) / step).ceil() as usize + 1, nt).translate(x, y, 0.0);
    let calyx = lathe(cfg, &[[0.0, -2.4 - 0.55 * r], [0.85 * r, -2.4 - 0.55 * r], [1.4 * r, -2.4], [1.4 * r, -1.6], [1.15 * r, -1.2], [1.5 * r, -0.85], [1.5 * r, 0.0], [0.0, 0.0]], x, y, z1, 40);
    union(&[shaft, calyx])
}

/// Lamp on a wall: a cup on a curved stalk that holds a drop of glowing honey. Its foot is in the wall at y = 0, it stands out
/// 4.4 mm toward -Y and rises 9 mm.
pub fn honey_lamp(cfg: &Cfg) -> Manifold {
    let (y, z) = (-2.8, 2.4);
    let r = cfg.pick(0.7, 0.8);
    union(&[
        chain(&[v(0.0, 0.8, -1.4), v(0.0, -1.6, 0.2), v(0.0, y, z)], &[1.2 * r, r], cfg.seg(16)),
        lathe(cfg, &[[0.0, -0.6], [0.6, -0.6], [1.6, 0.4], [1.6, 1.0], [0.0, 1.0]], 0.0, y, z, 28),
        lathe(cfg, &[[0.0, 0.5], [1.0, 0.5], [1.35, 1.5], [1.25, 2.7], [0.75, 4.2], [0.5, 5.6], [0.0, 5.8]], 0.0, y, z, 28),
        // honey runs over the rim
        ball(cfg, 0.0, y - 1.35, z + 0.6, 0.6, [1.0, 0.8, 1.3], 12),
    ])
}

/// Full rose of radius r with its heart at p, open toward n: two rings of petals round a bud.
pub fn rose(cfg: &Cfg, p: V3, n: V3, r: f64) -> Manifold {
    let n = n.unit();
    let u = if n[2].abs() < 0.95 { UP.cross(n).unit() } else { v(1.0, 0.0, 0.0) };
    let w = n.cross(u);
    let thick = cfg.pick(0.5, 0.65);
    let mut out = vec![place(&sphere(1.0, cfg.seg(20)).scale(0.6 * r, 0.6 * r, 0.42 * r), M3([u, w, n]), p)];
    for (count, ring, tilt, size, a0) in [(6, 0.55, 28.0, 0.5, 0.0), (5, 0.33, 58.0, 0.42, 20.0f64)] {
        let (st, ct) = f64::to_radians(tilt).sin_cos();
        let petal = sphere(1.0, cfg.seg(18)).scale(size * r, 1.3 * PI * ring * r / count as f64, thick);
        for k in 0..count {
            let (s, c) = (a0.to_radians() + 2.0 * PI * k as f64 / count as f64).sin_cos();
            let e = u * c + w * s;
            let d = e * ct + n * st;
            let side = n.cross(e);
            out.push(place(&petal, M3([d, side, d.cross(side)]), p + e * (ring * r) + n * (0.22 * r)));
        }
    }
    out.push(place(&sphere(1.0, cfg.seg(20)).scale(0.27 * r, 0.27 * r, 0.45 * r), M3([u, w, n]), p + n * (0.4 * r)));
    union(&out)
}

/// Bramble of radius r along a smooth line through the points, with a thorn at every `every`-th point. No thorn points down.
pub fn bramble(cfg: &Cfg, pts: &[V3], r: f64, rng: &mut Rng, every: usize) -> Manifold {
    let c = smooth(pts, 5);
    let r = r.max(cfg.pick(0.5, 0.65));
    let mut out = vec![chain(&c, &[r], cfg.seg(12))];
    for k in (1..c.len() - 1).step_by(every) {
        let t = (c[k + 1] - c[k - 1]).unit();
        let a = rng.uniform(0.0, 2.0 * PI);
        let d = v(a.cos(), a.sin(), rng.uniform(0.1, 0.9)).perp(t).unit();
        let d = (if d[2] < 0.0 { -d } else { d } + t * 0.35).unit();
        out.push(chain(&[c[k], c[k] + d * (r + rng.uniform(1.3, 1.9))], &[0.9 * r, cfg.pick(0.3, 0.5)], cfg.seg(10)));
    }
    union(&out)
}

/// Bare branch from radius r0 to r1 along a smooth line through the points, with `twigs` forked twigs about l long that rise.
pub fn branch(cfg: &Cfg, pts: &[V3], [r0, r1]: [f64; 2], twigs: usize, l: f64, rng: &mut Rng) -> Manifold {
    let c = smooth(pts, 5);
    let n = c.len() - 1;
    let rs: Vec<f64> = linspace(r0, r1, n + 1).collect();
    let least = cfg.pick(0.45, 0.6);
    let mut out = vec![chain(&c, &rs, cfg.seg(16))];
    for i in 0..twigs {
        let k = (((i as f64 + rng.uniform(0.3, 0.9)) / twigs as f64 * 0.75 + 0.22) * n as f64) as usize;
        let a = rng.uniform(0.0, 2.0 * PI);
        let d = v(a.cos(), a.sin(), rng.uniform(0.9, 1.5)).unit();
        let g = l * rng.uniform(0.75, 1.2);
        let r = (0.55 * rs[k]).max(least);
        let knee = c[k] + d * (0.5 * g);
        for bend in [0.45, -0.45] {
            let e = (d + v(-a.sin(), a.cos(), 0.0) * bend).unit();
            out.push(chain(&[c[k], knee, knee + e * (0.5 * g)], &[r, 0.85 * r.max(least / 0.85), least], cfg.seg(10)));
        }
    }
    union(&out)
}

/// Snow on the upper side of a `branch` through the same points with the same radii, over a range of its smoothed points
/// (five from each point to the next).
pub fn snow_on(cfg: &Cfg, pts: &[V3], [r0, r1]: [f64; 2], part: std::ops::RangeInclusive<usize>) -> Manifold {
    let c = smooth(pts, 5);
    let r = |k: usize| r0 + (r1 - r0) * k as f64 / (c.len() - 1) as f64;
    let line: Vec<V3> = part.clone().map(|k| c[k] + UP.perp((c[k + 1] - c[k - 1]).unit()) * (0.75 * r(k))).collect();
    chain(&line, &part.map(|k| 0.85 * r(k)).collect::<Vec<_>>(), cfg.seg(16))
}

/// Cutter for a frost star of radius r in a level surface at z, `deep` mm deep: six arms with side needles round a hexagon.
pub fn frost_star(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, deep: f64) -> Manifold {
    let g = cfg.pick(0.3, 0.5);
    let bar = |l: f64| bx(-g, g, 0.0, l, z - deep, z + 1.0);
    let mut arm = vec![bar(r)];
    for q in if r > 6.0 { vec![0.34, 0.56, 0.78] } else { vec![0.55] } {
        let l = 0.4 * r * (1.2 - q);
        arm.extend([-60.0, 60.0].map(|a| bar(l).rotate(0.0, 0.0, a).translate(0.0, q * r, 0.0)));
    }
    let arm = union(&arm);
    let mut out: Vec<Manifold> = (0..6).map(|k| arm.rotate(0.0, 0.0, 60.0 * k as f64)).collect();
    let hex = |q: f64| cylinder(deep + 1.0, q, q, 6).translate(0.0, 0.0, z - deep);
    out.push(&hex(0.2 * r + 2.0 * g) - &hex(0.2 * r).scale(1.0, 1.0, 3.0).translate(0.0, 0.0, -2.0 * z));
    union(&out).translate(x, y, 0.0)
}

/// Snail that crawls toward -Y on z = 0 of l, 5 long and 3.2 high.
pub fn snail(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let r = |a: f64| a * l.s;
    let mut o = vec![
        add(l.tube(&[[0.0, 2.3, 0.2], [0.0, 1.0, 0.4], [0.0, -0.8, 0.5], [0.0, -2.0, 0.75], [0.0, -2.5, 1.35]], &[r(0.4).max(cfg.pick(0.0, 0.5)), r(0.7), r(0.75), r(0.62), r(0.58)]), 0.1),
        add(l.ell([0.0, 0.3, 1.75], [0.95, 1.45, 1.45]), 0.12),
    ];
    for s in [-1.0, 1.0] {
        // on FDM the stalks of the eyes are at least 0.9 mm thick at any scale
        let [foot, eye] = [0.3, 0.32].map(|q| cfg.pick(q, (0.5 / l.s).max(0.45)));
        o.push(add(l.cone([s * 0.25, -2.5, 1.5], [s * 0.6, -2.85, 2.6], foot, eye), 0.05));
        if !cfg.fdm {
            // the coil of its house
            let coil: Vec<[f64; 3]> = linspace(0.0, 1.0, 14)
                .map(|t| {
                    let (q, a) = (1.15 * (1.0 - 0.85 * t), -0.6 + 10.0 * t);
                    [s * 0.95 * (1.0 - (q / 1.5).powi(2)).sqrt(), 0.3 + q * a.cos(), 1.75 + q * a.sin()]
                })
                .collect();
            o.push(sub(l.tube(&coil, &[0.15]), 0.04));
        }
    }
    o
}

/// Saddled snail to ride, in the frame of `snail`: saddle with a horn, girth, bedroll and halter; 4 high.
pub fn snail_mount(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = snail(cfg, l);
    // the girth follows the house of the snail
    let girth: Vec<[f64; 3]> = linspace(0.0, 2.0 * PI, 25).map(|a| [0.97 * a.sin(), 0.2, 1.75 + 1.47 * a.cos()]).collect();
    let neck = l.dir(0.0, -0.64, 0.77);
    o.extend([
        add(l.tube(&girth, &[cfg.pick(0.38, 0.55)]), 0.05),
        add(l.ell([0.0, 0.2, 3.15], [0.8, 1.0, 0.35]), 0.08),
        add(l.ell([0.0, 1.0, 3.3], [0.65, 0.25, 0.42]), 0.1),
        add(l.cone([0.0, -0.6, 3.2], [0.0, -0.75, 3.7], cfg.pick(0.24, 0.45), cfg.pick(0.26, 0.45)), 0.05),
        add(l.cone([-0.75, 1.5, 2.75], [0.75, 1.5, 2.75], cfg.pick(0.38, 0.5), cfg.pick(0.38, 0.5)), 0.05),
        add(hoop(l.p(0.0, -2.25, 1.05), neck, 0.62 * l.s, cfg.pick(0.35, 0.5)), 0.05),
    ]);
    o
}

/// Fat bumblebee asleep on its belly, its wings folded; 3.4 long, 2 high, it faces -Y and lies on z = 0 of l.
pub fn bumblebee(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(l.ell([0.0, 0.3, 0.95], [1.05, 1.4, 0.95]), 0.1),
        add(l.ell([0.0, -1.15, 0.85], [0.72, 0.62, 0.66]), 0.12),
    ];
    for y in [-0.25, 0.45, 1.1f64] {
        let q = (1.0 - ((y - 0.3) / 1.4).powi(2)).sqrt();
        o.push(add(hoop(l.p(0.0, y, 0.95), l.dir(0.0, 1.0, 0.0), 0.98 * q * l.s, cfg.pick(0.2, 0.3)), 0.05));
    }
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 0.5, 0.85, 1.75], [0.5, 1.25, cfg.pick(0.32, 0.5) / l.s]), 0.06));
        o.push(add(l.cone([s * 0.3, -1.5, 1.2], [s * 0.55, -1.95, 0.75], cfg.pick(0.25, 0.5), cfg.pick(0.27, 0.5)), 0.05));
    }
    o
}

/// Drum of radius r and height h standing on z: two hoops with a zigzag cord between them.
pub fn drum(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let e = cfg.pick(0.3, 0.45);
    let body = lathe(cfg, &[[0.0, -0.2], [r + e, -0.2], [r + e, 0.55], [r, 0.55 + e], [r, h - 0.6 - e], [r + e, h - 0.6], [r + e, h], [r - 0.3, h], [r - 0.45, h - 0.15], [0.0, h - 0.15]], 0.0, 0.0, 0.0, 32);
    let n = cfg.choose(10, 6);
    let at = |k: usize| up(polar(0.0, 0.0, r, 360.0 * k as f64 / n as f64), if k % 2 == 0 { 0.5 } else { h - 0.5 });
    let cords = (0..n).map(|k| chain(&[at(k), at(k + 1)], &[cfg.pick(0.3, 0.42)], 8));
    union(&[vec![body], cords.collect()].concat()).translate(x, y, z)
}

/// Harp h high, in the plane y = 0, its foot at the origin: the pillar toward +X, the sound box toward -X, 0.8 h wide.
pub fn harp(cfg: &Cfg, h: f64) -> Manifold {
    let q = |x: f64, z: f64| v(x * h, 0.0, z * h);
    let (foot, box_top) = ([0.36, 0.02], [-0.36, 0.66]);
    let neck = [[-0.36, 0.66], [-0.24, 0.84], [0.0, 0.84], [0.2, 0.83], [0.38, 0.98]];
    let r = cfg.pick(0.5, 0.65);
    let mut out = vec![
        chain(&[q(0.36, 0.0), q(0.41, 0.5), q(0.38, 0.98)], &[1.1 * r, r], cfg.seg(14)),
        chain(&[q(foot[0], foot[1]), q(box_top[0], box_top[1])], &[1.5 * r, 1.15 * r], cfg.seg(14)),
        chain(&neck.map(|[a, b]| q(a, b)), &[1.1 * r, r], cfg.seg(14)),
        ball(cfg, 0.38 * h, 0.0, 0.98 * h, 1.5 * r, [1.0; 3], 16),
        // it stands on a flat foot
        cyl(0.33 * h, 0.0, -0.2, 0.17 * h, 1.0, cfg.seg(24)),
    ];
    let n = cfg.choose(5, 3);
    for x in linspace(-0.22, 0.28, n) {
        let low = foot[1] + (foot[0] - x) / (foot[0] - box_top[0]) * (box_top[1] - foot[1]);
        let high = neck.windows(2).find(|w| w[0][0] <= x && x <= w[1][0]).map_or(0.84, |w| w[0][1] + (x - w[0][0]) / (w[1][0] - w[0][0]) * (w[1][1] - w[0][1]));
        out.push(chain(&[q(x, low), q(x, high)], &[cfg.pick(0.32, 0.5)], 10));
    }
    union(&out)
}

/// Dancing shoe with a curled toe, 6 long, its sole on z = 0 and its toe toward -Y.
pub fn dancing_shoe(cfg: &Cfg) -> Manifold {
    let b = |y: f64, z: f64, r: f64| ball(cfg, 0.0, y, z, r, [1.0; 3], 20);
    let sole = hull(&[cyl(0.0, -1.3, -0.2, 1.15, 0.8, cfg.seg(20)), cyl(0.0, 1.8, -0.2, 0.95, 0.8, cfg.seg(20)), b(-2.9, 0.55, 0.55)]);
    let upper = union(&[hull(&[b(-1.1, 0.8, 1.05), b(-2.8, 0.6, 0.55)]), hull(&[b(-0.6, 0.9, 1.05), b(1.75, 1.15, 0.95), b(1.95, 2.0, 0.6)])]);
    // on FDM the mouth is a dent, so that the heel behind it stays 1 mm thick
    let ([a, b, c], y) = cfg.choose(([0.62, 1.35, 1.0], 0.75), ([0.45, 0.95, 0.8], 0.5));
    let mouth = sphere(1.0, cfg.seg(20)).scale(a, b, c).translate(0.0, y, 2.3);
    let tip = cfg.pick(0.5, 0.56);
    let toe = chain(&[v(0.0, -2.8, 0.6), v(0.0, -3.5, 1.1), v(0.0, -3.4, 1.9)], &[0.55, tip, tip], cfg.seg(12));
    let body = &union(&[sole, upper, toe]) ^ &bx(-4.0, 4.0, -6.0, 6.0, -0.2, 6.0);
    &body - &mouth
}

/// Open daisy on a surface at p with the outward normal n; `bend`: curvature of the surface in the horizontal direction (0: flat).
/// The petals overlap and are half sunk, so none has a free tip.
pub fn daisy(cfg: &Cfg, p: V3, n: V3, r: f64, petals: usize, bend: f64) -> Manifold {
    let n = n.unit();
    let u = if n[2].abs() < 0.95 { UP.cross(n).unit() } else { v(1.0, 0.0, 0.0) };
    let w = n.cross(u);
    let thick = cfg.pick(0.6, 0.75);
    let wide = (1.25 * PI * 0.62 * r / petals as f64).max(cfg.pick(0.45, 0.6));
    let petal = sphere(1.0, cfg.seg(16)).scale(0.42 * r, wide, thick);
    let mut out: Vec<Manifold> = (0..petals)
        .map(|k| {
            let (s, c) = (2.0 * PI * (k as f64 + 0.25) / petals as f64).sin_cos();
            let (d, x) = (u * c + w * s, 0.62 * r * c);
            place(&petal, M3([d, n.cross(d), n]), p + d * (0.62 * r) - n * (0.5 * bend * x * x))
        })
        .collect();
    let q = p + n * (0.5 * thick);
    out.push(ball(cfg, q[0], q[1], q[2], (0.32 * r).max(0.6), [1.0; 3], 16));
    union(&out)
}

/// Flower on a stem that stands at (x, y) on height z: h to the calyx, r the radius of the blossom, `lean` how far the head
/// stands off the foot. The calyx flares at 45 degrees and carries the petals; two leaves rise from the stem.
#[allow(clippy::too_many_arguments)]
pub fn flower(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64, r: f64, lean: [f64; 2], rng: &mut Rng) -> Manifold {
    let rs = cfg.r_haft(0.9);
    let foot = v(x, y, z - 0.3);
    let at = |t: f64| foot + v(lean[0] * t * t, lean[1] * t * t, (h + 0.3) * t);
    let line: Vec<V3> = linspace(0.0, 1.0, 8).map(at).collect();
    let radii: Vec<f64> = linspace(1.35 * rs, rs, 8).collect();
    let top = line[7];
    let cup = 0.6 * r;
    let mut out = vec![
        chain(&line, &radii, cfg.seg(16)),
        sphere(2.2 * rs, cfg.seg(16)).scale(1.0, 1.0, 0.5).translate(x, y, z),
        lathe(cfg, &[[0.0, rs - cup], [rs, rs - cup], [cup, 0.0], [cup, 0.6], [0.0, 0.6]], top[0], top[1], top[2], 32),
        ball(cfg, top[0], top[1], top[2] + 0.7, 0.42 * r, [1.0, 1.0, 0.75], 24),
    ];
    // petals rise at 40 degrees
    let (n, a0, thick) = (7, rng.uniform(0.0, 2.0 * PI), cfg.pick(0.55, 0.7));
    let (st, ct) = 40f64.to_radians().sin_cos();
    let petal = sphere(1.0, cfg.seg(20)).scale(0.42 * r / ct, 1.25 * PI * 0.62 * r / n as f64, thick);
    for k in 0..n {
        let (s, c) = (a0 + 2.0 * PI * k as f64 / n as f64).sin_cos();
        let side = v(-s, c, 0.0);
        let d = v(c * ct, s * ct, st);
        out.push(place(&petal, M3([d, side, d.cross(side)]), top + v(c, s, 0.0) * (0.6 * r) + UP * (0.2 * r)));
    }
    let yaw = rng.uniform(0.0, 360.0);
    for (t, turn) in [(0.28, 0.0), (0.45, 170.0)] {
        out.push(crate::kits::village_organic::leaf(cfg, at(t), yaw + turn, 40.0, 0.24 * h.min(14.0)));
    }
    union(&out)
}

/// Meadow of nx x ny squares: moss, daisies in the grass and fairy rings of toadstools `rings` [(x, y, r)], all kept off the
/// discs `keep` [(x, y, r)].
pub fn meadow(cfg: &Cfg, nx: f64, ny: f64, rng: &mut Rng, keep: &[[f64; 3]], rings: &[[f64; 3]], daisies: usize) -> Manifold {
    let half = [nx, ny].map(|n| n * crate::kits::village::G / 2.0 - 0.2);
    let mut taken = keep.to_vec();
    taken.extend(rings.iter().map(|&[x, y, r]| [x, y, r + 1.6]));
    let mut out = Vec::new();
    for &[x, y, r] in rings {
        let n = (2.0 * PI * r / 3.0).round().max(5.0);
        let a0 = rng.uniform(0.0, 90.0);
        for k in 0..n as usize {
            let [px, py] = polar(x, y, r, a0 + 360.0 * k as f64 / n);
            out.push(small_toadstool(cfg, px, py, GROUND, rng.uniform(1.4, 2.6), rng.uniform(1.0, 1.35)));
        }
    }
    let mut left = daisies;
    for _ in 0..60 * daisies {
        if left == 0 {
            break;
        }
        let r = rng.uniform(1.4, 2.0);
        let [x, y] = half.map(|h| rng.uniform(-h + r + 0.8, h - r - 0.8));
        if taken.iter().all(|&[a, b, c]| (x - a).hypot(y - b) > c + r) {
            left -= 1;
            taken.push([x, y, r]);
            out.push(daisy(cfg, v(x, y, GROUND + 0.15), UP, r, 6, 0.0));
        }
    }
    out.push(moss_plate(cfg, half[0], half[1], rng, &taken, &[], 24.0 * nx * ny / 4.0, 10.0 * nx * ny / 4.0, [400.0, 300.0], 2.0, 1.8, [1.7, 0.85]));
    union(&out)
}

/// Cup on its saucer, full to just below the rim; r: radius of the rim, z: what the saucer stands on, `ang`: where its handle
/// points (degrees from +X).
pub fn teacup(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, ang: f64) -> Manifold {
    let (w, h) = (cfg.pick(0.6, (r - 0.4).clamp(0.8, 1.0)), 1.35 * r);
    // underside of the saucer: [foot, height of the edge]; on FDM it is a thick disc, 1 mm or more, as its flange would be 0.5 mm
    let [foot, edge] = cfg.choose([0.9 * r, 0.55 * r - 0.2], [1.45 * r - 0.3, 0.1]);
    let cup = lathe(
        cfg,
        &[
            [0.0, -0.2],
            [foot, -0.2],
            [1.45 * r, edge],
            [1.45 * r, cfg.pick(0.55 * r + 0.3, 0.3 * r + 0.5)],
            [0.75 * r, 0.3 * r + cfg.pick(0.0, 0.4)],
            [r, h],
            [r - w, h],
            [r - w - 0.1, h - 0.4],
            [0.0, h - 0.4],
        ],
        0.0,
        0.0,
        0.0,
        32,
    );
    let hr = cfg.pick(0.4, 0.5);
    let ear = torus(0.42 * r, hr, 10, 20).rotate(90.0, 0.0, 0.0).translate(0.95 * r + 0.25 * r, 0.0, 0.85 * r);
    union(&[cup, ear]).rotate(0.0, 0.0, ang).translate(x, y, z)
}

/// Teapot of radius r with its lid on, standing on z; the spout points toward `ang` (degrees from +X), the handle away from it.
pub fn teapot(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, ang: f64) -> Manifold {
    let q = |p: &[[f64; 2]]| p.iter().map(|a| a.map(|b| b * r)).collect::<Vec<[f64; 2]>>();
    let t = cfg.pick(0.45, 0.6);
    let body = lathe(
        cfg,
        &q(&[
            [0.0, -0.1],
            [0.65, -0.1],
            [0.7, 0.12],
            [0.93, 0.4],
            [1.0, 0.75],
            [0.9, 1.1],
            [0.66, 1.38],
            [0.74, 1.42],
            [0.74, 1.54],
            [0.4, 1.78],
            [0.16, 1.86],
            [0.16, 1.92],
            [0.0, 1.92],
        ]),
        0.0,
        0.0,
        0.0,
        32,
    );
    let on = |p: &[[f64; 2]]| p.iter().map(|&[a, b]| v(a * r, 0.0, b * r)).collect::<Vec<V3>>();
    union(&[
        body,
        ball(cfg, 0.0, 0.0, 2.02 * r, 0.24 * r, [1.0; 3], 16),
        chain(&on(&[[0.8, 0.5], [1.25, 0.85], [1.45, 1.35]]), &[1.6 * t, 1.2 * t, t], cfg.seg(12)),
        chain(&on(&[[-0.7, 1.2], [-1.3, 1.3], [-1.5, 0.95], [-1.3, 0.55], [-0.85, 0.4]]), &[t], cfg.seg(12)),
    ])
    .rotate(0.0, 0.0, ang)
    .translate(x, y, z)
}

/// Round biscuit lying on z, pricked with holes (not on FDM), with a scalloped rim.
pub fn biscuit(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let n = (2.0 * PI * r / 1.7).round() as usize;
    let mut out = vec![lathe(cfg, &[[0.0, -0.3], [r - 0.3, -0.3], [r - 0.3, h], [0.0, h]], 0.0, 0.0, 0.0, 48)];
    out.extend((0..n).map(|k| polar(0.0, 0.0, r - 0.55, 360.0 * k as f64 / n as f64)).map(|[a, b]| {
        lathe(cfg, &[[0.0, -0.3], [0.95, -0.3], [0.95, h - 0.15], [0.0, h - 0.15]], a, b, 0.0, 16)
    }));
    let m = union(&out);
    let holes: Vec<Manifold> = if cfg.fdm {
        vec![]
    } else {
        let ring = (0..6).map(|k| polar(0.0, 0.0, 0.5 * r, 60.0 * k as f64)).chain([[0.0, 0.0]]);
        ring.map(|[a, b]| cyl(a, b, h - 0.4, 0.3, 1.0, 12)).collect()
    };
    diff(&m, &holes).translate(x, y, z)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    /// Each part is one closed body within the expected box, at both print targets.
    #[test]
    fn parts_are_one_body() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let rng = &mut Rng::new(1582);
            let wall = Round { x: 1.0, y: 2.0, prof: vec![[0.0, 10.0], [12.0, 14.0], [30.0, 11.0]] };
            let body = wall.solid(cfg, 0.0, 0.0, 30.0);
            let grown = union(&[
                body.clone(),
                wall.creeper(cfg, &[[-20.0, 4.0], [0.0, 14.0], [30.0, 24.0]], rng, 3, 2.6),
                wall.daisy(cfg, 180.0, 14.0, 4.0, 9),
                wall.bead(cfg, 26.0, 0.7),
            ]);
            let cracked = &body - &wall.crack(cfg, &[[90.0, 26.0], [100.0, 20.0], [92.0, 14.0]], 1.8);
            let parts = [
                ("grown", grown, [-14.6, -13.6, 0.0], [16.6, 17.6, 30.0]),
                ("cracked", cracked, [-13.1, -12.1, 0.0], [15.1, 16.1, 30.0]),
                ("flower", flower(cfg, 0.0, 0.0, GROUND, 20.0, 4.6, [1.0, -1.0], rng), [-5.5, -7.5, 0.0], [7.5, 5.5, 27.0]),
                ("meadow", meadow(cfg, 2.0, 2.0, rng, &[[0.0, 4.0, 20.0]], &[[-14.0, -19.0, 3.0]], 6), [-25.3, -25.3, 0.0], [25.3, 25.3, 7.5]),
                ("teacup", teacup(cfg, 0.0, 0.0, 0.0, 1.6, 0.0), [-2.5, -2.5, -0.3], [3.3, 2.5, 2.8]),
                ("teapot", teapot(cfg, 0.0, 0.0, 0.0, 2.2, 0.0), [-4.0, -2.3, -0.3], [4.0, 2.3, 5.2]),
                ("biscuit", biscuit(cfg, 0.0, 0.0, 0.0, 3.2, 0.9), [-3.8, -3.8, -0.3], [3.8, 3.8, 0.9]),
            ];
            let l = Local(v(0.0, 0.0, 0.0), M3::ID, 1.0);
            let rise = [v(0.0, 0.0, 0.0), v(1.0, 0.0, 8.0), v(5.0, 1.0, 14.0)];
            let bell = [[0.0, 10.0, 0.0], [4.0, 13.0, 1.0], [12.0, 9.0, 0.4], [16.0, 4.0, 0.0]];
            let new = [
                ("leaf of a door", door_leaf(cfg, [12.0, 30.5], &[]), [-5.4, -1.4, 0.0], [5.4, 3.2, 29.7]),
                ("petals", petals(cfg, &bell, 5, 1.0), [-14.9, -14.9, 0.0], [14.9, 14.9, 16.0]),
                ("stem", stem(cfg, 0.0, 0.0, 0.0, 30.0, 2.2), [-4.1, -4.1, 0.0], [4.1, 4.1, 30.0]),
                ("honey lamp", honey_lamp(cfg), [-1.7, -5.0, -2.6], [1.7, 1.8, 8.3]),
                ("rose", rose(cfg, v(0.0, 0.0, 0.0), UP, 3.2), [-3.6, -3.6, -1.4], [3.6, 3.6, 3.4]),
                ("bramble", bramble(cfg, &rise, 0.7, rng, 2), [-3.4, -3.4, -0.8], [7.6, 4.0, 17.0]),
                ("branch", branch(cfg, &rise, [1.6, 0.8], 4, 6.0, rng), [-7.0, -7.0, -1.7], [11.5, 8.0, 21.0]),
                ("snail", crate::kits::underdark::rock(cfg, &snail(cfg, &l), 0.14), [-1.6, -3.5, -0.8], [1.6, 2.9, 3.5]),
                ("snail mount", crate::kits::underdark::rock(cfg, &snail_mount(cfg, &l), 0.14), [-1.7, -3.5, -0.8], [1.7, 2.9, 4.2]),
                ("bumblebee", crate::kits::underdark::rock(cfg, &bumblebee(cfg, &l), 0.14), [-1.6, -2.5, -0.4], [1.6, 2.4, 2.5]),
                ("drum", drum(cfg, 0.0, 0.0, 0.0, 1.8, 2.6), [-2.5, -2.5, -0.3], [2.5, 2.5, 2.7]),
                ("harp", harp(cfg, 8.4), [-4.2, -1.5, -0.9], [4.6, 1.5, 9.3]),
                ("shoe", dancing_shoe(cfg), [-1.2, -4.1, -0.2], [1.2, 2.8, 2.7]),
            ];
            for (name, m, low, high) in parts.into_iter().chain(new) {
                m.status().unwrap();
                let bodies = m.decompose().iter().filter(|b| b.volume() > 0.01).count();
                assert_eq!(bodies, 1, "{name}, fdm {fdm}: loose parts");
                let b = bounds(&m);
                assert!((0..3).all(|i| b[i] > low[i] - 0.02 && b[i + 3] < high[i] + 0.02), "{name}, fdm {fdm}: {b:?}");
            }
            // snow lies on a branch, most of it in the open
            let limb = [v(0.0, 0.0, 0.0), v(4.0, 0.0, 6.0), v(12.0, 1.0, 12.0), v(22.0, 1.0, 17.0)];
            let (bare, snow) = (branch(cfg, &limb, [1.7, 1.3], 0, 0.0, rng), snow_on(cfg, &limb, [1.7, 1.3], 8..=13));
            assert_eq!((&bare + &snow).decompose().len(), 1, "snow, fdm {fdm}");
            assert!((&snow - &bare).volume() > 0.3 * snow.volume(), "snow, fdm {fdm}: {} of {}", (&snow - &bare).volume(), snow.volume());
            // a sprite's door hangs together with the wall; a door and a window go through it, and the frost star is no deeper than asked
            let [ring, recess] = wall.sprite_door(cfg, 40.0, 14.0, 2.0);
            let shut = &(&body - &recess) + &ring;
            assert_eq!(shut.decompose().len(), 1, "sprite's door, fdm {fdm}");
            let hollow = &body - &wall.solid(cfg, -2.4, 2.0, 31.0);
            let [frame, pane, bars] = wall.window(cfg, 120.0, 18.0, 3.0);
            let open = union(&[diff(&union(&[hollow, frame]), &[pane, wall.door_cut(cfg, [8.0, 20.0], 2.0)]), bars]);
            assert_eq!(open.decompose().iter().filter(|b| b.volume() > 0.01).count(), 1, "window, fdm {fdm}");
            assert!((&open ^ &bx(0.5, 1.5, -20.0, 2.0, 3.0, 20.0)).is_empty(), "door, fdm {fdm}");
            let ice = bx(-9.0, 9.0, -9.0, 9.0, 0.0, 3.0);
            let etched = &ice - &frost_star(cfg, 0.0, 0.0, 3.0, 8.0, 0.4);
            assert!(ice.volume() - etched.volume() > 5.0 && (&ice ^ &bx(-9.0, 9.0, -9.0, 9.0, 0.0, 2.59)).volume() <= etched.volume(), "star, fdm {fdm}");
            // what is cut or added is there, and the crack does not go through a wall 2.4 mm thick
            let groove = &body - &(&body - &wall.crack(cfg, &[[90.0, 26.0], [100.0, 20.0], [92.0, 14.0]], 1.8));
            assert!(groove.volume() > 3.0, "crack, fdm {fdm}");
            let inner = &groove ^ &wall.solid(cfg, -1.2, 0.0, 30.0);
            assert!(inner.is_empty() || inner.volume() < 1e-3, "deep crack, fdm {fdm}");
        }
    }

    /// FDM: hardly any of the surface is thinner than 1 mm. What is left are the edges of grooves, feet and dents.
    #[test]
    fn small_parts_are_not_too_thin_for_fdm() {
        use super::*;
        let cfg = &Cfg { fdm: true, ..Cfg::default() };
        let check = |name: &str, m: &Manifold, most: f64| {
            let thin = crate::check::thin_share(cfg, m);
            println!("{name}: {thin:.4}");
            assert!(thin < most, "{name}: {thin}");
        };
        let l = |s: f64| Local(v(0.0, 0.0, 0.0), M3::ID, s);
        check("shoe", &dancing_shoe(cfg), 0.09);
        check("small snail", &crate::kits::underdark::rock(cfg, &snail(cfg, &l(0.85)), 0.13), 0.04);
        check("snail", &crate::kits::underdark::rock(cfg, &snail(cfg, &l(1.75)), 0.14), 0.01);
        check("snail mount", &crate::kits::underdark::rock(cfg, &snail_mount(cfg, &l(1.85)), 0.14), 0.01);
        check("bumblebee", &crate::kits::underdark::rock(cfg, &bumblebee(cfg, &l(1.0)), 0.14), 0.12);
        check("teacup", &teacup(cfg, 0.0, 0.0, 0.0, 1.4, 0.0), 0.15);
        check("harp", &harp(cfg, 7.4), 0.01);
    }
}
