//! Set kit of the Goblinoid War Camp (#189): churned mud, crooked logs and stakes, walls of scrap timber and of boulders,
//! a gable roof frame with lips, its cover of stitched hides, tusks, iron plates, clan marks, weapons, trophies and
//! crude furniture. No Python original.
//!
//! A face part ("face-local") has x along the wall, z up and its wall behind y = 0, as for `village::on_face`.
use crate::geom::{V3, linspace, smoothstep, v};
use crate::kits::infernal::{bone, horn, horned_skull};
use crate::kits::village::{
    T, at, bx, ccw, chain, cyl, cyl_y, cylinder, diff, field, hull, lashing, on_face, prism, relief_slab, section, solid, sphere,
    torus, union,
};
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, add, sub};
use crate::{Cfg, Manifold};
use std::f64::consts::PI;

/// Mean height of the mud.
pub const PH: f64 = 2.0;
/// Underside of everything that stands in the mud: below its deepest rut.
pub const DEEP: f64 = 1.0;
/// Room beside a wall, under the roof, for planks and logs that stand proud of it.
pub const DRESS: f64 = 1.8;
/// Pitch of the roofs (degrees): steep enough to print without supports.
const PITCH: f64 = 46.0;
/// Thickness of the roof core.
const CORE: f64 = 1.6;
/// The lips under a roof: length, thickness and room beside them. Nothing inside may stand proud of a wall above
/// `LIP + 1.2` below its top.
pub const LIP: f64 = 2.2;
pub const LIP_T: f64 = 1.6;
const LIP_GAP: f64 = 0.35;

/// `m`, built upright on the origin, set down at (x, y, z) and turned by `ang` degrees.
pub fn put(m: &Manifold, x: f64, y: f64, z: f64, ang: f64) -> Manifold {
    m.rotate(0.0, 0.0, ang).translate(x, y, z)
}

/// `m`, built along +Z from the origin, with its axis from a towards b.
pub fn along(m: &Manifold, a: V3, b: V3) -> Manifold {
    let d = (b - a).unit();
    at(&m.rotate(0.0, d[2].clamp(-1.0, 1.0).acos().to_degrees(), d[1].atan2(d[0]).to_degrees()), a)
}

/// What is pressed into the mud.
#[derive(Default)]
pub struct Mud<'a> {
    /// Trodden floors that are nearly level: x0, x1, y0, y1.
    pub level: &'a [[f64; 4]],
    /// Wheel ruts: x0, y0, x1, y1.
    pub ruts: &'a [[f64; 4]],
    /// Footprints: x, y, direction (degrees from +X), length.
    pub prints: &'a [[f64; 4]],
    /// Pits: x0, x1, y0, y1 and the height of their floor.
    pub pits: &'a [[f64; 5]],
}

/// Ground plate of churned mud, `DEEP` to about 2.6 mm high, with half sizes hx, hy.
pub fn mud(cfg: &Cfg, hx: f64, hy: f64, rng: &mut Rng, o: &Mud) -> Manifold {
    let step = cfg.vox(cfg.pick(0.55, 0.8));
    let line = |h: f64| linspace(-h, h, (2.0 * h / step) as usize + 1).collect::<Vec<f64>>();
    let waves: Vec<[f64; 4]> = (0..6)
        .map(|k| {
            let (a, f) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.25, 0.45) * (1.0 + 0.55 * k as f64));
            [f * a.cos(), f * a.sin(), rng.uniform(0.0, 2.0 * PI), 0.17 / (1.0 + 0.35 * k as f64)]
        })
        .collect();
    relief_slab(&line(hx), &line(hy), 0.0, |x, y| {
        let outside = |&[x0, x1, y0, y1]: &[f64; 4]| (x0 - x).max(x - x1).max(y0 - y).max(y - y1);
        let off = o.level.iter().map(outside).fold(9.0, f64::min);
        let rough: f64 = waves.iter().map(|w| w[3] * (w[0] * x + w[1] * y + w[2]).sin()).sum();
        let mut z = PH + rough * (0.25 + 0.75 * smoothstep(0.0, 2.5, off));
        for &[x0, y0, x1, y1] in o.ruts {
            let (dx, dy) = (x1 - x0, y1 - y0);
            let t = (((x - x0) * dx + (y - y0) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
            let d = (x - x0 - t * dx).hypot(y - y0 - t * dy) / 0.9;
            z += 0.22 * (-((d - 1.8) / 0.6).powi(2)).exp() - 0.55 * (-d * d).exp();
        }
        for &[px, py, a, l] in o.prints {
            let (s, c) = a.to_radians().sin_cos();
            let (u, w) = ((x - px) * c + (y - py) * s, (y - py) * c - (x - px) * s);
            // broader at the ball of the foot
            let q = (u / (0.5 * l)).powi(2) + (w / (l * (0.24 + 0.1 * u / l))).powi(2);
            z -= 0.5 * (1.0 - q * q).max(0.0);
        }
        z = z.min(1.3 + 0.9 * (hx - x.abs()).min(hy - y.abs()));
        for &[x0, x1, y0, y1, floor] in o.pits {
            if x > x0 && x < x1 && y > y0 && y < y1 {
                z = floor;
            }
        }
        z.max(DEEP)
    })
}

/// Crooked log from a to b: thinner at b, bent a little in the middle, with knots and (resin) cracks in its bark. Its
/// surface stays within 1.1 r.
pub fn log(cfg: &Cfg, a: V3, b: V3, r: f64, rng: &mut Rng) -> Manifold {
    let (l, s) = ((b - a).len(), cfg.seg(24));
    let bend = [rng.uniform(-0.08, 0.08) * r, rng.uniform(-0.08, 0.08) * r];
    let disc = |z: f64, r: f64, k: f64| cylinder(0.02, r, r, s).translate(k * bend[0], k * bend[1], z);
    let mut parts = vec![
        hull(&[disc(0.0, r, 0.0), disc(l / 2.0, 0.98 * r, 1.0)]),
        hull(&[disc(l / 2.0, 0.98 * r, 1.0), disc(l - 0.02, 0.9 * r, 0.0)]),
    ];
    for _ in 0..(l / 14.0) as usize + 1 {
        let knot = sphere(1.0, 12).scale(0.3 * r, 0.45 * r, 0.6 * r).translate(0.78 * r, 0.0, l * rng.uniform(0.15, 0.85));
        parts.push(knot.rotate(0.0, 0.0, rng.uniform(0.0, 360.0)));
    }
    let mut m = union(&parts);
    if !cfg.fdm && r >= 0.95 {
        let cracks: Vec<Manifold> = (0..4)
            .map(|k| {
                let (z0, z1) = (l * rng.uniform(0.05, 0.4), l * rng.uniform(0.6, 0.95));
                let c = cylinder(z1 - z0, 0.24, 0.24, 6).translate(0.98 * r, 0.0, z0);
                c.rotate(0.0, 0.0, 90.0 * k as f64 + rng.uniform(-30.0, 30.0))
            })
            .collect();
        m = diff(&m, &cracks);
    }
    along(&m, a, b)
}

/// Sharpened stake from its foot a to its point b.
pub fn stake(cfg: &Cfg, a: V3, b: V3, r: f64) -> Manifold {
    let p = (b - a).len() - 2.8 * r;
    let point = cylinder(2.8 * r, r, cfg.pick(0.35, 0.5), 12).translate(0.0, 0.0, p);
    along(&union(&[cylinder(p + 0.02, 1.05 * r, r, 12), point]), a, b)
}

/// Rope wound round a pole of radius r at p, which runs in the direction d.
pub fn tie(cfg: &Cfg, p: V3, d: V3, r: f64) -> Manifold {
    along(&lashing(cfg, 0.0, 0.0, 0.0, r), p, p + d)
}

/// Tusk or claw through the points, from radius r to a blunt tip.
pub fn tusk(cfg: &Cfg, pts: &[V3], r: f64) -> Manifold {
    horn(cfg, pts, r, cfg.pick(0.38, 0.52), 0, 14, 1.4)
}

/// Face-local covering of upright planks (`proud` gives the range by which they stand out) and, if `logs`, half logs,
/// from u0 to u1 and z0 to z1. No two are alike; some are pieced together from two.
pub fn boards(cfg: &Cfg, [u0, u1]: [f64; 2], [z0, z1]: [f64; 2], rng: &mut Rng, proud: [f64; 2], logs: bool) -> Manifold {
    let g = cfg.pick(0.35, 0.5);
    let mut out = Vec::new();
    let mut u = u0;
    while u1 - u > 0.5 {
        let mut w = rng.uniform(2.5, 4.3);
        if u1 - u - w < 2.2 {
            w = u1 - u;
        }
        let (c, h) = (u + w / 2.0, (w - g) / 2.0);
        u += w;
        let p = rng.uniform(proud[0], proud[1]);
        if logs && rng.unit() < 0.35 && h < 2.2 {
            out.push(cylinder(z1 - z0, h, h, cfg.seg(28)).scale(1.0, (p + 0.5) / h, 1.0).translate(c, 0.5, z0));
            continue;
        }
        let joint = if z1 - z0 > 9.0 && rng.unit() < 0.6 { z0 + (z1 - z0) * rng.uniform(0.3, 0.7) } else { z1 };
        let mut column = Vec::new();
        for (a, b) in [(z0, joint), (joint + g, z1)] {
            if b - a < 1.0 {
                continue;
            }
            let p = rng.uniform(proud[0], proud[1]);
            let mut m = bx(-h, h, -p, 0.5, a, b);
            if !cfg.fdm {
                let grain = [-0.4, 0.35].map(|k| {
                    let x = h * k + rng.uniform(-0.2, 0.2);
                    bx(x - 0.13, x + 0.13, -p - 1.0, -p + 0.22, a + rng.uniform(-1.0, 2.0), b - rng.uniform(-1.0, 2.0))
                });
                m = diff(&m, &grain);
            }
            column.push(m);
            if b - a > 4.0 && h > 1.0 {
                let r = cfg.pick(0.4, 0.55);
                column.extend([a + 1.3, b - 1.3].map(|z| sphere(r, 10).translate(rng.uniform(-0.3, 0.3) * h, -p, z)));
            }
        }
        let mid = (z0 + z1) / 2.0;
        out.push(union(&column).translate(0.0, 0.0, -mid).rotate(0.0, rng.uniform(-1.3, 1.3), 0.0).translate(c, 0.0, mid));
    }
    &union(&out) ^ &bx(u0, u1, -4.0, 0.5, z0, z1)
}

/// Opening of a wall: center, clear width, lower and upper edge.
#[derive(Clone, Copy)]
pub struct Gap {
    pub u: f64,
    pub w: f64,
    pub z0: f64,
    pub z1: f64,
}

impl Gap {
    pub const fn door(u: f64, w: f64, h: f64) -> Gap {
        Gap { u, w, z0: PH, z1: PH + h }
    }
    /// Arrow slit.
    pub const fn slit(u: f64, z0: f64) -> Gap {
        Gap { u, w: 2.2, z0, z1: z0 + 6.4 }
    }
    fn cut(&self) -> Manifold {
        bx(self.u - self.w / 2.0, self.u + self.w / 2.0, -6.0, 9.0, self.z0, self.z1)
    }
}

/// Face-local wall of scrap timber, l long and z1 high, planked on both sides, with a log along it at each height of
/// `rails`. Doors get posts and a lintel, slits a frame of boards.
pub fn timber_face(cfg: &Cfg, l: f64, z1: f64, rng: &mut Rng, gaps: &[Gap], rails: &[f64]) -> Manifold {
    let e = l / 2.0;
    let inner = boards(cfg, [-e + T, e - T], [DEEP, z1 - LIP - 1.2], rng, [0.35, 0.7], false);
    let mut out = vec![
        bx(-e, e, 0.0, T, DEEP, z1),
        boards(cfg, [-e, e], [DEEP, z1], rng, [0.5, 1.2], true),
        inner.rotate(0.0, 0.0, 180.0).translate(0.0, T, 0.0),
    ];
    for &z in rails {
        let tilt = rng.uniform(-0.7, 0.7);
        out.push(log(cfg, v(-e - 0.6, -1.0, z - tilt), v(e + 0.6, -1.0, z + tilt), 1.0, rng));
    }
    let mut on = vec![diff(&union(&out), &gaps.iter().map(Gap::cut).collect::<Vec<_>>())];
    for g in gaps {
        let (a, b) = (g.u - g.w / 2.0, g.u + g.w / 2.0);
        if g.w > 5.0 {
            for x in [a - 1.45, b + 1.45] {
                on.push(log(cfg, v(x, -0.7, DEEP), v(x, -0.7, g.z1 + 1.6), 1.3, rng));
            }
            on.push(log(cfg, v(a - 3.6, -0.8, g.z1 + 1.6), v(b + 3.2, -0.8, g.z1 + 2.0), 1.45, rng));
            on.extend([a - 1.45, b + 1.45].map(|x| tie(cfg, v(x, -0.8, g.z1 + 1.8), v(1.0, 0.0, 0.0), 1.5)));
        } else {
            on.extend([
                bx(a - 1.2, a, -1.5, 0.4, g.z0 - 1.5, g.z1 + 1.0),
                bx(b, b + 1.2, -1.6, 0.4, g.z0 - 0.9, g.z1 + 1.4),
                bx(a - 1.7, b + 1.4, -1.8, 0.4, g.z1, g.z1 + 1.2),
                bx(a - 1.0, b + 1.9, -1.7, 0.4, g.z0 - 1.2, g.z0),
            ]);
        }
    }
    union(&on)
}

/// Four walls of scrap timber round w x d (outer faces) on the origin, with logs at the corners.
pub fn timber_walls(cfg: &Cfg, w: f64, d: f64, z1: f64, rng: &mut Rng, gaps: &[(&str, Vec<Gap>)], rails: &[f64]) -> Manifold {
    let mut out = Vec::new();
    for face in ["front", "back", "left", "right"] {
        let l = if matches!(face, "front" | "back") { w } else { d };
        let mine = gaps.iter().find(|g| g.0 == face).map_or(&[][..], |g| &g.1);
        out.push(on_face(&timber_face(cfg, l, z1, rng, mine, rails), face, w, d));
    }
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let p = v(sx * (w / 2.0 - 0.4), sy * (d / 2.0 - 0.4), DEEP);
        out.push(log(cfg, p, p.with_z(z1 - 0.1), 1.9, rng));
    }
    union(&out)
}

/// Rough stone between two corners: the hull of its eight corners, each moved inward at random.
pub fn standing_stone(cfg: &Cfg, lo: V3, hi: V3, rng: &mut Rng) -> Manifold {
    let r = 0.7;
    let size = hi - lo;
    let corner = |k: usize, rng: &mut Rng| {
        V3(std::array::from_fn(|i| {
            let f = rng.uniform(0.0, 0.16).min(1.6 / size[i]);
            let t = if k >> i & 1 == 1 { 1.0 - f } else { f };
            (lo[i] + r) + (size[i] - 2.0 * r) * t
        }))
    };
    let mut parts: Vec<Manifold> = (0..8).map(|k| at(&sphere(r, cfg.seg(14)), corner(k, rng))).collect();
    let mid = (lo + hi) * 0.5;
    parts.push(at(&sphere(1.0, cfg.seg(14)).scale(0.5 * size[0], 0.5 * size[1], 0.36 * size[2]), mid));
    hull(&parts)
}

/// Four boulder walls, t thick, round w x d (outer faces) on the origin. Stones stand out by up to 1.5 mm. A door gets
/// two standing stones; its lintel is left to the model.
pub fn boulder_walls(cfg: &Cfg, w: f64, d: f64, t: f64, z1: f64, rng: &mut Rng, gaps: &[(&str, Vec<Gap>)]) -> Manifold {
    let mut out = Vec::new();
    for face in ["front", "back", "left", "right"] {
        let e = if matches!(face, "front" | "back") { w } else { d } / 2.0;
        let mut stones = Vec::new();
        for inner in [false, true] {
            let mut z = 1.4;
            while z < z1 + 1.0 {
                let row = rng.uniform(2.7, 3.9);
                let mut u = -e + rng.uniform(-1.0, 1.5);
                while u < e + 1.0 {
                    let r = row * rng.uniform(0.85, 1.15);
                    let ball = sphere(1.0, cfg.seg(14));
                    let lump: Vec<Manifold> = (0..4)
                        .map(|_| {
                            let k = [rng.uniform(0.55, 0.75), rng.uniform(1.0, 1.5), rng.uniform(0.55, 0.75)];
                            let o = [0; 3].map(|_| rng.uniform(-0.35, 0.35));
                            ball.scale(k[0] * r, k[1], k[2] * r).translate(o[0] * r, o[1], o[2] * r)
                        })
                        .collect();
                    stones.push(hull(&lump).translate(u, if inner { t - 0.4 } else { 0.3 }, z));
                    u += 1.62 * r;
                }
                z += 1.45 * row;
            }
        }
        let body = &union(&stones) ^ &bx(-e - 1.5, e + 1.5, -1.5, t + 1.2, DEEP, z1);
        let mut m = diff(&body, &[bx(-e, e, t, t + 3.0, z1 - LIP - 1.2, z1 + 1.0)]);
        m = &m + &bx(-e, e, 0.4, t - if cfg.fdm { 0.3 } else { 0.4 }, DEEP, z1);
        for g in gaps.iter().filter(|g| g.0 == face).flat_map(|g| &g.1) {
            m = diff(&m, &[g.cut()]);
            for q in [-1.0, 1.0] {
                let (a, b) = (g.u + q * g.w / 2.0, g.u + q * (g.w / 2.0 + 4.6));
                m = &m + &standing_stone(cfg, v(a.min(b), -2.0, DEEP), v(a.max(b), t + 1.0, g.z1 + 1.0), rng);
            }
        }
        out.push(on_face(&m, face, w, d));
    }
    union(&out)
}

/// Gable roof over a w x d building with its ridge along X, on the origin: it lies on the walls at z1, its gables stand on
/// the end walls, and lips inside the walls keep it in place.
#[derive(Clone, Copy)]
pub struct Roof {
    /// Half depth and half length of the building (outer faces).
    pub hw: f64,
    pub hl: f64,
    pub z1: f64,
    /// Thickness of its walls.
    pub t: f64,
    /// How far the core stands out over the gables.
    pub over: f64,
}

impl Roof {
    fn tan() -> f64 {
        PITCH.to_radians().tan()
    }
    /// Half depth at the lower edge of the core.
    fn half(&self) -> f64 {
        self.hw + DRESS + 1.0
    }
    /// Height of the inside under the ridge.
    pub fn apex(&self) -> f64 {
        self.z1 + (self.hw + DRESS) * Self::tan()
    }
    /// Height of the inside at the distance y from the ridge.
    pub fn under(&self, y: f64) -> f64 {
        self.apex() - y.abs() * Self::tan()
    }
    /// Length of a slope.
    pub fn slope(&self) -> f64 {
        self.half() / PITCH.to_radians().cos()
    }
    /// Axis of the ridge log.
    pub fn ridge(&self) -> f64 {
        self.apex() + CORE / PITCH.to_radians().cos() + 0.3
    }
    /// From the plane of a slope (x along the ridge, y up the slope from the lower edge, z out of the roof, z = 0 the
    /// inside) to the front or the back slope.
    pub fn on_slope(&self, m: &Manifold, back: bool) -> Manifold {
        let m = m.rotate(PITCH, 0.0, 0.0).translate(0.0, -self.half(), self.under(self.half()));
        if back { m.rotate(0.0, 0.0, 180.0) } else { m }
    }

    /// Core, seats on the walls, lips, boarded gables, rafters at the places `at` along the ridge, and a ridge pole.
    pub fn frame(&self, cfg: &Cfg, rng: &mut Rng, places: &[f64]) -> Vec<Manifold> {
        let Roof { hw, hl, z1, t, over } = *self;
        let (a, top, thick) = (self.half(), self.apex(), CORE / PITCH.to_radians().cos());
        let low = self.under(a);
        let hi = hw - t;
        let core = [[-a, low], [0.0, top], [a, low], [a, low + thick], [0.0, top + thick], [-a, low + thick]];
        let mut out = vec![prism(&core, -hl - over, hl + over)];
        // seats and lips along the eaves
        let y = hi - LIP_GAP - LIP_T;
        for q in [-1.0, 1.0] {
            let seat = [[q * hw, z1], [q * y, z1], [q * y, self.under(y) + 0.6], [q * hw, self.under(hw) + 0.6]];
            out.push(prism(&seat, -hl, hl));
            let lip = bx(-hl + t + LIP_GAP, hl - t - LIP_GAP, y, y + LIP_T, z1 - LIP, z1 + 0.5);
            out.push(if q < 0.0 { lip.rotate(0.0, 0.0, 180.0) } else { lip });
        }
        // gables, with a lip each
        let tri = [[-hw, z1], [hw, z1], [hw, self.under(hw) + 0.5], [0.0, top + 0.5], [-hw, self.under(hw) + 0.5]];
        for face in ["left", "right"] {
            let planks = boards(cfg, [-hw, hw], [z1, top + 1.0], rng, [0.5, 1.2], true);
            let inside = boards(cfg, [-hw, hw], [z1 + 2.0, top + 1.0], rng, [0.35, 0.7], false);
            let clad = &union(&[planks, inside.rotate(0.0, 0.0, 180.0).translate(0.0, t, 0.0)])
                ^ &prism(&tri, -4.0, 9.0).rotate(0.0, 0.0, 90.0);
            let x = t + LIP_GAP + LIP_T;
            let wall = prism(&tri, -t, 0.0).rotate(0.0, 0.0, -90.0);
            let lip = bx(-y, y, t + LIP_GAP, x, z1 - LIP, z1 + 1.8);
            let root = bx(-y, y, t - 0.3, x, z1, z1 + 1.8);
            out.push(on_face(&union(&[clad, wall, lip, root]), face, 2.0 * hl, 2.0 * hw));
        }
        // rafters
        let s0 = (a - y) / PITCH.to_radians().cos() - 0.5;
        for back in [false, true] {
            for &x in places {
                let rafter = log(cfg, v(x, s0, 0.0), v(x, self.slope() - 0.3, 0.0), 1.0, rng);
                out.push(self.on_slope(&rafter, back));
            }
        }
        out.push(log(cfg, v(-hl + t - 0.5, 0.0, top - 0.7), v(hl - t + 0.5, 0.0, top - 0.7), 1.3, rng));
        out
    }

    /// The log on the ridge with ropes round it and a pair of tusks at each end.
    pub fn ridge_log(&self, cfg: &Cfg, rng: &mut Rng, tusks: f64) -> Vec<Manifold> {
        let (e, z) = (self.hl + self.over + 0.8, self.ridge());
        let mut out = vec![log(cfg, v(-e, 0.0, z), v(e, 0.0, z), 2.0, rng)];
        let n = (2.0 * e / 11.0) as usize;
        out.extend((1..n).map(|i| tie(cfg, v(-e + 2.0 * e * i as f64 / n as f64, 0.0, z), v(1.0, 0.0, 0.0), 2.05)));
        for s in [-1.0, 1.0] {
            let x = s * (e - 1.5);
            for q in [-1.0, 1.0] {
                let p = |a: f64, y: f64, h: f64| v(x + s * a * tusks, q * y * tusks, z + h * tusks);
                out.push(tusk(cfg, &[p(0.0, -0.1, -0.1), p(0.02, 0.36, 0.3), p(0.0, 0.48, 0.68), p(-0.05, 0.32, 1.0)], 0.13 * tusks));
            }
            out.push(tie(cfg, v(s * (e - 3.2), 0.0, z), v(1.0, 0.0, 0.0), 2.05));
        }
        out
    }

    /// Cover of hides: folds that hang between the rafters at `places`, stitched seams, patches (x, distance up the slope,
    /// radius, back slope) and a ragged edge. `holes`: smoke holes (x, distance up the slope, radius), in the back slope,
    /// with a rolled edge; the caller cuts them out of the frame with `hole`.
    pub fn hides(&self, cfg: &Cfg, rng: &mut Rng, pitch: f64, patches: &[(f64, f64, f64, bool)], hole: Option<[f64; 3]>) -> Vec<Manifold> {
        let (e, len) = (self.hl + self.over + 1.2, self.slope());
        let step = cfg.vox(cfg.pick(0.6, 0.9));
        let grid = |a: f64, b: f64| linspace(a, b, ((b - a) / step) as usize + 2).collect::<Vec<f64>>();
        let mut out = Vec::new();
        for back in [false, true] {
            let skin = Skin::new(rng, pitch);
            let sheet = relief_slab(&grid(-e, e), &grid(-2.0, len + 0.3), 0.7, |x, s| skin.top(x, s));
            let mut cuts = Vec::new();
            let mut x = -e;
            while x < e {
                cuts.push(cyl(x, -2.2, -1.0, rng.uniform(0.9, 1.8), 6.0, 9));
                x += rng.uniform(2.8, 4.6);
            }
            for q in [-1.0, 1.0] {
                let mut s = 1.0;
                while s < len - 2.0 {
                    cuts.push(cyl(q * (e + 0.3), s, -1.0, rng.uniform(0.6, 1.2), 6.0, 9));
                    s += rng.uniform(2.8, 5.0);
                }
            }
            let mut on = vec![diff(&sheet, &cuts)];
            // hides are sewn together along these lines
            let n = (2.0 * e / 17.0).round() as usize;
            let mut seams = Vec::new();
            for i in 0..=n {
                let x0 = -e + 2.0 * e * i as f64 / n as f64;
                if i > 0 && i < n {
                    let k = [0.0, 1.0, 2.0].map(|_| x0 + rng.uniform(-1.5, 1.5));
                    seams.push(vec![[k[0], 0.4], [k[1], len * 0.5], [k[2], len - 2.0]]);
                }
                if i < n {
                    let (s, x1) = (len * rng.uniform(0.38, 0.62), x0 + 2.0 * e / n as f64);
                    let ends = [if i == 0 { x0 + 1.0 } else { x0 }, if i == n - 1 { x1 - 1.0 } else { x1 }];
                    seams.push(vec![[ends[0], s], [(x0 + x1) / 2.0, s + rng.uniform(-1.2, 1.2)], [ends[1], s + rng.uniform(-1.0, 1.0)]]);
                }
            }
            on.extend(seams.iter().map(|line| skin.seam(cfg, line, true)));
            for &(x, s, r, side) in patches {
                if side == back {
                    on.push(skin.patch(cfg, x, s, r, rng));
                }
            }
            let mut m = union(&on);
            if let (Some([x, s, r]), true) = (hole, back) {
                let roll = torus(r + 0.6, cfg.pick(0.75, 0.9), 10, cfg.seg(32)).translate(x, s, skin.top(x, s) - 0.2);
                m = diff(&m, &[cyl(x, s, -5.0, r, 20.0, cfg.seg(32))]);
                m = &m + &roll;
            }
            out.push(self.on_slope(&m, back));
        }
        out
    }

    /// Cutter for a smoke hole in the back slope.
    pub fn hole(&self, cfg: &Cfg, [x, s, r]: [f64; 3]) -> Manifold {
        self.on_slope(&cyl(x, s, -4.0, r, 4.0 + CORE + 0.2, cfg.seg(32)), true)
    }
}

/// Outer surface of the hides on one slope.
struct Skin {
    waves: Vec<[f64; 4]>,
    pitch: f64,
}

impl Skin {
    fn new(rng: &mut Rng, pitch: f64) -> Skin {
        let waves = (0..4)
            .map(|k| [rng.uniform(-0.25, 0.25), rng.uniform(0.35, 0.8), rng.uniform(0.0, 6.0), 0.16 - 0.02 * k as f64])
            .collect();
        Skin { waves, pitch }
    }
    /// Height over the inside of the roof: 2.0 to 3.1 mm. The hides rise over the rafters, which stand `pitch` apart.
    fn top(&self, x: f64, s: f64) -> f64 {
        let folds: f64 = self.waves.iter().map(|w| w[3] * (w[0] * x + w[1] * s + w[2]).sin()).sum();
        CORE + 0.75 + 0.45 * (PI * x / self.pitch).cos().powi(4) + 0.6 * folds
    }
    /// Cord sewn along a line with stitches across it.
    fn seam(&self, cfg: &Cfg, line: &[[f64; 2]], cord: bool) -> Manifold {
        let pitch = cfg.pick(2.1, 3.2);
        let bar = sphere(1.0, 10).scale(cfg.pick(1.0, 1.35), cfg.pick(0.34, 0.55), cfg.pick(0.45, 0.6));
        let mut out = Vec::new();
        for w in line.windows(2) {
            let (dx, dy) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
            let n = (dx.hypot(dy) / pitch).round().max(1.0) as usize;
            let on = |t: f64| {
                let (x, s) = (w[0][0] + dx * t, w[0][1] + dy * t);
                v(x, s, self.top(x, s))
            };
            for i in 0..n {
                let across = dy.atan2(dx).to_degrees() + 90.0;
                out.push(at(&bar.rotate(0.0, 0.0, across), on((i as f64 + 0.5) / n as f64)));
            }
            if cord {
                let pts: Vec<V3> = (0..=2 * n).map(|i| on(i as f64 / (2 * n) as f64)).collect();
                out.push(chain(&pts, &[cfg.pick(0.35, 0.5)], 8));
            }
        }
        union(&out)
    }
    /// Patch of another hide, about r in radius, sewn on round its edge.
    fn patch(&self, cfg: &Cfg, x: f64, s: f64, r: f64, rng: &mut Rng) -> Manifold {
        let k = 5 + (rng.unit() * 2.0) as usize;
        let a0 = rng.uniform(0.0, 6.0);
        let poly: Vec<[f64; 2]> = (0..k)
            .map(|i| {
                let (a, d) = (a0 + 2.0 * PI * (i as f64 + rng.uniform(-0.18, 0.18)) / k as f64, r * rng.uniform(0.8, 1.1));
                [x + d * a.cos(), s + d * a.sin()]
            })
            .collect();
        let grid = |c: f64| linspace(c - 1.2 * r, c + 1.2 * r, (2.4 * r / cfg.vox(0.7)) as usize + 3).collect::<Vec<f64>>();
        let up = cfg.pick(0.45, 0.6);
        let sheet = relief_slab(&grid(x), &grid(s), 0.9, |x, s| self.top(x, s) + up);
        let mut line = poly.clone();
        line.push(poly[0]);
        let shape = Manifold::extrude(&section(&ccw(&poly)), 12.0);
        &(&sheet ^ &shape) + &self.seam(cfg, &line, false).translate(0.0, 0.0, up * 0.6)
    }
}

/// Face-local scrap of iron, about w x h, held by rivets. It reaches 1.6 mm behind y = 0, so that it lies on uneven planks.
pub fn iron_plate(cfg: &Cfg, w: f64, h: f64, rng: &mut Rng) -> Manifold {
    let r = 0.6;
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(a, b)| {
        [a * (w / 2.0 - r) * rng.uniform(0.82, 1.0), b * (h / 2.0 - r) * rng.uniform(0.82, 1.0)]
    });
    let mut out = vec![hull(&corners.map(|[x, z]| cyl_y(x, z, r, -0.6, 1.6, 10)))];
    let k = cfg.pick(0.45, 0.6);
    let mut rivets: Vec<[f64; 2]> = corners.iter().map(|[x, z]| [x * 0.8, z * 0.8]).collect();
    if w > 6.0 {
        rivets.extend([corners[0], corners[2]].map(|[_, z]| [0.0, z * 0.8]));
    }
    out.extend(rivets.iter().map(|&[x, z]| sphere(k, 10).translate(x, -0.6, z)));
    union(&out)
}

/// Face-local clan mark in thick paint, 2 s wide: 0 a jaw with two fangs, 1 a slit eye under a claw, 2 three gashes.
pub fn clan_mark(cfg: &Cfg, k: usize, s: f64) -> Manifold {
    let lines: &[&[[f64; 2]]] = match k {
        0 => &[&[[-1.0, 0.75], [-0.1, 0.95], [1.0, 0.7]], &[[-0.8, 0.75], [-0.5, -0.9], [-0.15, 0.85]], &[[0.2, 0.85], [0.55, -0.7], [0.85, 0.7]]],
        1 => &[
            &[[-1.0, -0.2], [-0.1, 0.45], [1.0, -0.1], [0.05, -0.8], [-1.0, -0.2]],
            &[[0.0, 0.3], [0.0, -0.65]],
            &[[-0.8, 0.6], [0.0, 1.0], [0.75, 0.75]],
        ],
        _ => &[&[[-0.9, 0.9], [-0.35, -0.9]], &[[-0.2, 1.0], [0.3, -0.8]], &[[0.5, 0.85], [0.95, -0.6]], &[[-0.9, -0.1], [0.95, 0.25]]],
    };
    let r = cfg.pick(0.42, 0.6);
    let dot = |p: [f64; 2]| cyl_y(p[0] * s, p[1] * s, r, -0.5, 1.5, 10);
    union(&lines.iter().flat_map(|l| l.windows(2)).map(|w| hull(&[dot(w[0]), dot(w[1])])).collect::<Vec<_>>())
}

/// Face-local banner that hangs flat on a wall from z = 0 down: a crossbar, a cloth w wide and h long with folds and a torn
/// lower edge, and a clan mark.
pub fn banner(cfg: &Cfg, w: f64, h: f64, mark: usize, rng: &mut Rng) -> Manifold {
    let (n, k) = (cfg.choose(26, 18), rng.uniform(0.0, 6.0));
    let us: Vec<f64> = linspace(-w / 2.0, w / 2.0, n).collect();
    let zs: Vec<f64> = linspace(-h, 0.0, n + 8).collect();
    // deeper folds further down
    let top = |u: f64, z: f64| 0.7 + 0.3 * (0.4 - z / h) * (2.0 * PI * u / 3.4 + 0.12 * z + k).sin();
    let cloth = relief_slab(&us, &zs, -1.6, top).rotate(90.0, 0.0, 0.0);
    let tears = [-0.32, 0.02, 0.36].map(|f| {
        let (x, d) = (f * w, rng.uniform(1.6, 3.2));
        prism(&[[x - 0.9, -h - 0.1], [x + 0.9, -h - 0.1], [x + 0.1, -h + d]], -3.0, 3.0).rotate(0.0, 0.0, -90.0)
    });
    // `prism` takes (y, z): after the turn its y runs along the wall
    let mut out = vec![diff(&cloth, &tears)];
    out.push(clan_mark(cfg, mark, 0.36 * w).translate(0.0, -0.55, -0.46 * h));
    out.push(log(cfg, v(-w / 2.0 - 1.2, -0.4, -0.3), v(w / 2.0 + 1.2, -0.4, 0.2), 0.85, rng));
    out.extend([-1.0, 1.0].map(|q| tie(cfg, v(q * w * 0.36, -0.4, 0.0), v(1.0, 0.0, 0.0), 0.85)));
    union(&out)
}

/// Face-local round shield of radius r with an iron rim, a cross of straps and a spiked boss.
pub fn round_shield(cfg: &Cfg, r: f64) -> Manifold {
    let s = cfg.seg(36);
    let b = cfg.pick(0.5, 0.6);
    let rim = torus(r - b, b, 10, s).rotate(90.0, 0.0, 0.0).translate(0.0, -0.8, 0.0);
    union(&[
        cyl_y(0.0, 0.0, r, -0.8, 1.6, s),
        rim,
        bx(-r + 0.6, r - 0.6, -1.25, 0.0, -0.55, 0.55).rotate(0.0, 24.0, 0.0),
        bx(-0.55, 0.55, -1.25, 0.0, -r + 0.6, r - 0.6).rotate(0.0, 24.0, 0.0),
        sphere(1.0, 16).scale(0.34 * r, 1.0, 0.34 * r).translate(0.0, -0.9, 0.0),
        stake(cfg, v(0.0, -1.0, 0.0), v(0.0, -3.4, 0.0), 0.6),
    ])
}

/// Blade cut from the outline (across, up), flat in the XZ plane.
fn blade(cfg: &Cfg, outline: &[[f64; 2]]) -> Manifold {
    let d = cfg.pick(0.4, 0.55);
    prism(outline, -d, d).rotate(0.0, 0.0, 90.0)
}

/// Notched cleaver sword, l long, pommel at the origin, point up.
pub fn cleaver(cfg: &Cfg, l: f64) -> Manifold {
    let edge = [
        [-0.7, 3.2], [0.7, 3.2], [1.2, 0.5 * l], [0.8, 0.54 * l], [1.4, 0.6 * l], [1.9, l - 2.4], [0.5, l], [-0.7, l - 1.8],
    ];
    union(&[
        blade(cfg, &edge),
        cyl(0.0, 0.0, 0.0, cfg.pick(0.55, 0.65), 3.4, 12),
        sphere(0.95, 12),
        bx(-1.7, 1.7, -0.6, 0.6, 2.7, 3.7),
    ])
}

/// Axe with a haft l long from the origin up; a spike behind the blade.
pub fn axe(cfg: &Cfg, l: f64) -> Manifold {
    let head = [[-0.4, l - 3.6], [2.4, l - 4.8], [3.2, l - 2.6], [2.7, l - 0.4], [-0.4, l - 1.4], [-2.2, l - 2.4]];
    union(&[blade(cfg, &head), cyl(0.0, 0.0, 0.0, cfg.pick(0.55, 0.65), l, 12), bx(-0.9, 0.9, -0.85, 0.85, l - 3.7, l - 1.3)])
}

/// Spear, l long, foot at the origin.
pub fn spear(cfg: &Cfg, l: f64) -> Manifold {
    let head = [[-0.4, l - 5.0], [0.4, l - 5.0], [1.2, l - 3.2], [0.0, l], [-1.2, l - 3.2]];
    union(&[
        blade(cfg, &head),
        cyl(0.0, 0.0, 0.0, cfg.pick(0.5, 0.6), l - 3.6, 12),
        lashing(cfg, 0.0, 0.0, l - 5.0, cfg.pick(0.5, 0.6)),
    ])
}

/// Weapons on a rack against a wall at y = 0 behind it, w wide: posts, two rails and five weapons.
pub fn weapon_rack(cfg: &Cfg, w: f64, rng: &mut Rng) -> Manifold {
    let e = w / 2.0;
    let mut out = Vec::new();
    for x in [-e, e] {
        out.push(log(cfg, v(x, -1.4, -0.4), v(x, -1.0, 15.0), 1.0, rng));
        out.push(bx(x - 1.0, x + 1.0, -3.6, 1.0, -0.4, 1.0));
        out.push(bx(x - 0.7, x + 0.7, -1.4, 1.0, 11.0, 12.4));
    }
    out.push(bx(-e, e, -3.4, -1.0, -0.4, 1.0));
    out.push(log(cfg, v(-e - 1.0, -1.3, 11.6), v(e + 1.0, -1.3, 12.0), 0.9, rng));
    let kinds = [axe(cfg, 17.0), spear(cfg, 24.0), cleaver(cfg, 16.0), axe(cfg, 19.0), spear(cfg, 22.0)];
    let n = kinds.len();
    for (i, m) in kinds.iter().enumerate() {
        let x = -e + w * (i as f64 + 1.0) / (n + 1) as f64;
        // from the foot board to the front of the rail
        out.push(m.rotate(-1.6, rng.uniform(-3.0, 3.0), 0.0).translate(x, -2.4, 0.5));
    }
    union(&out)
}

/// Pole h high with its foot at the origin: a horned skull on top, a crossbar with bones hanging from it, and a scrap of hide.
pub fn trophy_pole(cfg: &Cfg, h: f64, rng: &mut Rng) -> Manifold {
    let bar = h - 4.0;
    let mut out = vec![
        log(cfg, v(0.0, 0.0, 0.0), v(0.0, 0.0, h), 1.0, rng),
        horned_skull(cfg, 0.0, 0.2, h - 0.8, 1.7, 0.0, true),
        log(cfg, v(-4.0, -1.0, bar - 0.4), v(4.0, -1.0, bar + 0.4), 0.8, rng),
        lashing(cfg, 0.0, 0.0, bar, 1.05),
    ];
    for (x, l) in [(-3.0, 3.4), (3.1, 2.6)] {
        out.push(cyl(x, -1.0, bar - 2.2, cfg.pick(0.38, 0.55), 2.2, 8));
        out.push(bone(cfg, v(x, -1.0, bar - 2.2 - l), v(x, -1.0, bar - 2.2), 0.5));
    }
    // a pair of ribs lower down
    for q in [-1.0, 1.0] {
        let z = h * 0.55;
        out.push(tusk(cfg, &[v(q * 0.4, -0.4, z), v(q * 2.6, -1.0, z + 0.8), v(q * 3.4, -1.4, z + 3.2)], 0.65));
    }
    out.push(lashing(cfg, 0.0, 0.0, h * 0.55, 1.05));
    union(&out)
}

/// Giant horned skull with its jaws open, facing -Y, its back in the wall at y = 0. About 1.7 s wide without the horns,
/// 1.5 s deep and 1.9 s high; z = 0 is the lower jaw.
pub fn beast_skull(cfg: &Cfg, s: f64) -> Manifold {
    let p = |x: f64, y: f64, z: f64| v(x * s, y * s, z * s);
    let id = crate::geom::M3::ID;
    let r = |a: f64| cfg.r_feature(a * s);
    let k = 0.08 * s;
    let mut ops = vec![
        add(Ellipsoid(p(0.0, -0.3, 1.25), p(0.75, 0.6, 0.6), id), 0.0),
        add(Cone(p(0.0, -0.7, 0.95), p(0.0, -1.22, 0.56), 0.4 * s, 0.3 * s), 1.6 * k),
        add(Ellipsoid(p(0.0, -1.05, 0.46), p(0.42, 0.42, 0.22), id), k),
        add(Ellipsoid(p(0.0, -1.16, 0.0), p(0.32, 0.22, 0.14), id), k),
        // crest
        add(Cone(p(0.0, -0.75, 1.62), p(0.0, 0.0, 1.8), 0.09 * s, 0.12 * s), k),
    ];
    for q in [-1.0, 1.0] {
        ops.extend([
            add(Ellipsoid(p(q * 0.42, -0.78, 1.26), p(0.32, 0.22, 0.17), id), k),
            add(Cone(p(q * 0.64, -0.5, 0.95), p(q * 0.36, -1.1, 0.56), 0.15 * s, 0.13 * s), k),
            // jaw: down from the skull, then forward
            add(Cone(p(q * 0.58, -0.3, 0.95), p(q * 0.52, -0.42, 0.14), 0.17 * s, 0.15 * s), k),
            add(Cone(p(q * 0.52, -0.42, 0.14), p(q * 0.24, -1.14, 0.0), 0.15 * s, 0.13 * s), k),
        ]);
    }
    for q in [-1.0, 1.0] {
        ops.extend([
            sub(Ellipsoid(p(q * 0.4, -0.98, 1.0), p(0.19, 0.3, 0.16), id), 0.4 * k),
            sub(Ellipsoid(p(q * 0.12, -1.52, 0.7), p(0.07, 0.24, 0.13), id), 0.2 * k),
            sub(Ellipsoid(p(q * 0.84, -0.32, 1.12), p(0.14, 0.24, 0.2), id), 0.6 * k),
        ]);
    }
    // teeth: tusks from below, fangs from above, and three small ones on each side
    for q in [-1.0, 1.0] {
        ops.push(add(Cone(p(q * 0.25, -1.22, 0.02), p(q * 0.36, -1.4, 0.78), r(0.1), r(0.035)), 0.3 * k));
        ops.push(add(Cone(p(q * 0.13, -1.38, 0.42), p(q * 0.13, -1.4, 0.16), r(0.065), r(0.03)), 0.2 * k));
        for (i, y) in [-0.62, -0.8, -0.98].into_iter().enumerate() {
            let x = q * (0.42 - 0.05 * i as f64);
            ops.push(add(Cone(p(x, y, 0.44), p(x, y - 0.02, 0.2), r(0.06), r(0.03)), 0.2 * k));
        }
    }
    let skull = solid(field(cfg, &ops, cfg.pick(0.2, 0.25), 0.8));
    let horns = [-1.0, 1.0].map(|q| {
        let pts = [p(q * 0.5, -0.35, 1.5), p(q * 1.15, -0.5, 1.62), p(q * 1.75, -0.65, 2.05), p(q * 1.9, -0.7, 2.75)];
        horn(cfg, &pts, 0.2 * s, cfg.pick(0.45, 0.6), 5, 18, 1.2)
    });
    union(&[vec![skull], horns.to_vec()].concat())
}

/// Plank table on splayed legs, l along X, w wide, h high.
pub fn table(cfg: &Cfg, l: f64, w: f64, h: f64, rng: &mut Rng) -> Manifold {
    let n = (w / 2.3).round().max(1.0) as usize;
    let (p, g) = (w / n as f64, cfg.pick(0.3, 0.5));
    let mut out = vec![bx(-l / 2.0 + 0.8, l / 2.0 - 0.8, -w / 2.0 + 0.3, w / 2.0 - 0.3, h - 1.4, h - 0.5)];
    for i in 0..n {
        let y = -w / 2.0 + p * i as f64;
        let (a, b) = (rng.uniform(0.0, 0.7), rng.uniform(0.0, 0.7));
        out.push(bx(-l / 2.0 + a, l / 2.0 - b, y + g / 2.0, y + p - g / 2.0, h - 1.0, h + rng.uniform(-0.15, 0.1)));
    }
    let k = (w / 2.0 - 0.9).max(0.0);
    for x in [-l / 2.0 + 2.2, l / 2.0 - 2.2] {
        for q in [-1.0, 1.0] {
            out.push(log(cfg, v(x, q * k * 0.8, h - 0.9), v(x + rng.uniform(-0.5, 0.5), q * (k + 0.3), -0.5), 0.8, rng));
        }
        if w > 4.0 {
            out.push(bx(x - 0.6, x + 0.6, -k, k, 0.35 * h, 0.35 * h + 1.2));
        }
    }
    union(&out)
}

/// Heap of bones about r in radius on the ground: a mound, long bones, ribs and skulls.
pub fn bone_heap(cfg: &Cfg, r: f64, rng: &mut Rng) -> Manifold {
    let h = 0.5 * r;
    let on = |a: f64, d: f64| v(r * d * a.cos(), r * d * a.sin(), h * (1.0 - d * d).max(0.0).sqrt());
    let mut out = vec![&sphere(1.0, cfg.seg(28)).scale(r, r, h) ^ &bx(-r, r, -r, r, -0.5, h)];
    for _ in 0..cfg.choose((r * 5.0) as usize, (r * 3.0) as usize) {
        let c = on(rng.uniform(0.0, 2.0 * PI), rng.uniform(0.1, 0.92));
        let (t, l) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(1.5, 2.5));
        let half = v(l * t.cos(), l * t.sin(), rng.uniform(-0.5, 0.5));
        let z = v(0.0, 0.0, half[2].abs() * 0.4);
        out.push(bone(cfg, c - half + z, c + half + z, 0.5));
    }
    for (i, d) in [0.55, 0.8, 0.12].into_iter().enumerate() {
        let c = on(rng.uniform(-0.4, 0.4) + 2.1 * i as f64 - 1.6, d);
        out.push(horned_skull(cfg, c[0], c[1], c[2] - 0.6, 1.3 + 0.25 * i as f64, rng.uniform(-50.0, 50.0), i == 2));
    }
    for k in 0..3 {
        let c = on(1.2 + 0.32 * k as f64, 0.62) - v(0.0, 0.0, 0.6);
        let y = 0.7 * k as f64;
        out.push(tusk(cfg, &[c, c + v(1.4, y, 2.4), c + v(0.4, y, 4.8), c + v(-1.6, y, 5.6)], 0.6));
    }
    union(&out)
}

/// Rows of a stitched fur on a heap of straw, l along Y (head at +Y), w wide.
pub fn sleeping_place(cfg: &Cfg, w: f64, l: f64, rng: &mut Rng) -> Manifold {
    let k = rng.uniform(0.0, 6.0);
    let line = |a: f64, n: usize| linspace(-a, a, n).collect::<Vec<f64>>();
    let (e, f) = (w / 2.0, l / 2.0);
    // body of straw with a hollow, and the fur over the lower part of it with tufts in rows
    let bed = move |x: f64, y: f64| {
        let q = (x / e).powi(4) + (y / f).powi(4);
        2.1 * (1.0 - q).max(0.0).powf(0.35) - 0.5 * (-(x / (0.5 * e)).powi(2)).exp()
    };
    let n = cfg.choose(30, 18);
    let straw = relief_slab(&line(e, n), &line(f, 2 * n), -0.5, |x, y| bed(x, y) + 0.14 * (3.1 * x + 1.3 * y + k).sin());
    let (fe, up) = (e - 0.2, cfg.pick(0.8, 1.1));
    let ys: Vec<f64> = linspace(-f + 0.5, 0.35 * f, 2 * n).collect();
    let fur = relief_slab(&line(fe, n), &ys, -0.3, |x, y| {
        bed(x, y) + up + 0.22 * (2.6 * y + 1.6 * (1.9 * x + k).sin()).sin() + 0.12 * (2.3 * x + k).sin()
    });
    let roll = chain(&[v(-e + 1.3, 0.72 * f, 2.3), v(0.0, 0.76 * f, 2.1), v(e - 1.3, 0.7 * f, 2.3)], &[1.15, 1.3, 1.15], cfg.seg(18));
    let hem = chain(&[v(-fe + 0.7, 0.35 * f, 2.4), v(0.0, 0.38 * f, 2.3), v(fe - 0.7, 0.33 * f, 2.4)], &[0.8], cfg.seg(14));
    union(&[straw, fur, roll, hem])
}

/// What the face of a small goblin shows (`goblin_head`).
#[derive(Clone, Copy, PartialEq)]
pub enum Mood {
    /// Eyes shut, mouth open.
    Laughs,
    /// Eyes and mouth wide open.
    Terror,
    /// Eyes squeezed shut, teeth clenched.
    Winces,
}

/// Head of a small goblin, 3 mm high. It faces -Y with the origin in the middle. `ears`: middle and tip of the right ear,
/// mirrored for the left one.
pub fn goblin_head(cfg: &Cfg, mood: Mood, ears: [V3; 2]) -> Manifold {
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let mut out = vec![
        e([0.0, 0.0, 0.0], [1.65, 1.5, 1.5]),
        e([0.0, -0.7, -0.95], [0.95, 0.8, 0.8]),
        chain(&[v(0.0, -1.3, -0.05), v(0.0, -2.3, -0.35)], &[0.5, cfg.pick(0.4, 0.5)], 12),
    ];
    let mouth = match mood {
        Mood::Laughs => [0.62, 0.45, 0.42],
        Mood::Terror => [0.42, 0.45, 0.5],
        Mood::Winces => [0.7, 0.4, cfg.pick(0.2, 0.3)],
    };
    let mut cut = vec![e([0.0, -1.6, -1.1], mouth)];
    for q in [-1.0, 1.0] {
        let side = |p: V3| v(q * p[0], p[1], p[2]);
        out.push(chain(&[v(q * 1.2, 0.2, 0.0), side(ears[0]), side(ears[1])], &[0.85, 0.65, cfg.pick(0.35, 0.55)], 12));
        let lid = match mood {
            Mood::Laughs => [v(q * 0.4, -1.38, 0.45), v(q * 0.75, -1.2, 0.75), v(q * 1.1, -1.05, 0.45)],
            Mood::Winces => [v(q * 1.15, -0.8, 0.85), v(q * 0.5, -1.36, 0.5), v(q * 1.15, -1.05, 0.15)],
            Mood::Terror => {
                out.push(sphere(0.52, 14).translate(q * 0.7, -1.2, 0.55));
                cut.push(sphere(cfg.pick(0.22, 0.3), 10).translate(q * 0.7, -1.72, 0.55));
                continue;
            }
        };
        cut.push(chain(&lid, &[cfg.pick(0.2, 0.3)], 8));
    }
    diff(&union(&out), &cut)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Small parts of the kit, at both print targets: each is one closed body.
    #[test]
    fn parts_are_one_body() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let rng = &mut Rng::new(189);
            let up = v(0.0, 0.0, 14.0);
            let parts = [
                ("log", log(cfg, v(0.0, 0.0, 0.0), v(9.0, 2.0, 14.0), 1.2, rng)),
                ("stake", stake(cfg, v(0.0, 0.0, 0.0), up, 1.0)),
                ("iron_plate", iron_plate(cfg, 7.0, 5.0, rng)),
                ("banner", banner(cfg, 7.0, 16.0, 0, rng)),
                ("round_shield", round_shield(cfg, 3.2)),
                ("cleaver", cleaver(cfg, 15.0)),
                ("knife", cleaver(cfg, 6.0)),
                ("axe", axe(cfg, 13.0)),
                ("spear", spear(cfg, 18.0)),
                ("weapon_rack", weapon_rack(cfg, 16.0, rng)),
                ("trophy_pole", trophy_pole(cfg, 27.0, rng)),
                ("beast_skull", beast_skull(cfg, 6.4)),
                ("table", table(cfg, 21.0, 7.0, 7.4, rng)),
                ("bench", table(cfg, 19.0, 2.6, 4.2, rng)),
                ("bone_heap", bone_heap(cfg, 4.6, rng)),
                ("sleeping_place", sleeping_place(cfg, 7.4, 14.4, rng)),
                ("standing_stone", standing_stone(cfg, v(0.0, 0.0, 0.0), v(4.6, 6.2, 47.0), rng)),
            ];
            for (name, m) in parts {
                m.status().unwrap();
                let bodies: Vec<f64> = m.decompose().iter().map(Manifold::volume).filter(|x| *x > 0.01).collect();
                assert_eq!(bodies.len(), 1, "{name}, fdm {fdm}: {bodies:?}");
            }
        }
    }

    /// A roof rises from the top of the walls just outside them, at more than 45 degrees.
    #[test]
    fn roof_clears_the_walls() {
        let r = Roof { hw: 20.0, hl: 25.0, z1: 40.0, t: T, over: 2.0 };
        assert!((r.under(r.hw + DRESS) - r.z1).abs() < 1e-9);
        assert!(r.under(r.hw) > r.z1 + DRESS);
        assert!(r.apex() - r.z1 > r.hw);
    }
}
