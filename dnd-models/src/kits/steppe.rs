//! Steppe nomad camp kit (#162), from `village/steppe_kit.py` and the felt-making parts of `village/steppe_crafts.py`:
//! so far what the felt-making yard uses.
use crate::geom::{interp, linspace, v, V3};
use crate::kits::village::{at, bevel_plate, bx, cone, cyl, cyl_x, flat_rod, lashing, ring, rod, rope, sphere, torus, union, Axis};
use crate::rng::Rng;
use crate::{Cfg, Manifold};
use manifold_csg::{CrossSection, JoinType};
use std::f64::consts::{PI, TAU};

/// Grass plate top height.
pub const GP: f64 = 2.0;

/// Planar face frame: origin o, in-plane unit u (right) and v (up); n = u x v points out.
#[derive(Clone, Copy)]
pub struct Frame {
    pub o: V3,
    pub u: V3,
    pub v: V3,
    pub n: V3,
}

pub fn frame(o: V3, u: V3, w: V3) -> Frame {
    let u = u.unit();
    let w = (w - u * u.dot(w)).unit();
    Frame { o, u, v: w, n: u.cross(w) }
}

impl Frame {
    pub fn pt(&self, x: f64, y: f64, z: f64) -> V3 {
        self.o + self.u * x + self.v * y + self.n * z
    }
    /// Place a local solid (x = u, y = v, z = n) on the face (`_on`).
    pub fn on(&self, m: &Manifold) -> Manifold {
        let (o, u, w, n) = (self.o, self.u, self.v, self.n);
        m.transform(&[u[0], u[1], u[2], w[0], w[1], w[2], n[0], n[1], n[2], o[0], o[1], o[2]])
    }
}

/// Polygon scaled by s and centered, extruded h proud of the face frame (0.2 mm sunk). `blunt` rounds off points
/// narrower than 0.4 mm and thickens the outline (`_relief`).
fn relief(cfg: &Cfg, poly: &[(f64, f64)], fr: &Frame, s: f64, h: f64, blunt: bool) -> Manifold {
    let mut pts: Vec<[f64; 2]> = poly.iter().map(|&(x, y)| [x * s, y * s]).collect();
    let mid: [f64; 2] = std::array::from_fn(|i| {
        let lo = pts.iter().map(|p| p[i]).fold(f64::INFINITY, f64::min);
        let hi = pts.iter().map(|p| p[i]).fold(f64::NEG_INFINITY, f64::max);
        (lo + hi) / 2.0
    });
    pts.iter_mut().for_each(|p| *p = [p[0] - mid[0], p[1] - mid[1]]);
    let n = pts.len();
    let a: f64 = (0..n).map(|i| pts[i][0] * pts[(i + 1) % n][1]).sum();
    let b: f64 = (0..n).map(|i| pts[i][1] * pts[(i + 1) % n][0]).sum();
    if a < b {
        pts.reverse();
    }
    let mut cs = CrossSection::from_polygons(&[pts]);
    if blunt {
        cs = cs.offset(-0.2, JoinType::Round, 2.0, 12).offset(cfg.pick(0.4, 0.55), JoinType::Round, 2.0, 12);
    } else if cfg.fdm {
        cs = cs.offset(0.2, JoinType::Round, 2.0, 12);
    }
    fr.on(&Manifold::extrude(&cs, h + 0.2).translate(0.0, 0.0, -0.2))
}

const HORSE: [(f64, f64); 26] = [
    (0.0, 4.6), (1.2, 4.0), (1.9, 3.2), (2.0, 2.2), (1.3, 0.0), (2.3, 0.0), (2.9, 1.9), (3.5, 2.5), (6.3, 2.5),
    (7.0, 1.1), (6.6, 0.0), (7.6, 0.0), (8.1, 1.4), (8.0, 2.9), (8.5, 4.1), (8.9, 5.4), (9.8, 6.0), (10.2, 5.5),
    (10.0, 6.4), (9.3, 7.1), (8.5, 6.9), (7.5, 5.2), (6.8, 4.3), (2.7, 4.3), (1.6, 5.2), (0.6, 5.5),
];
/// Right half of the eagle; the left half mirrors it.
const EAGLE_R: [(f64, f64); 16] = [
    (0.0, 7.0), (0.7, 6.6), (0.8, 5.6), (2.2, 6.0), (4.2, 7.0), (6.4, 7.8), (5.9, 6.8), (6.9, 6.5),
    (5.8, 5.6), (6.6, 5.0), (5.2, 4.5), (5.6, 3.8), (3.8, 3.6), (1.2, 3.0), (1.9, 0.0), (0.0, 0.8),
];

/// Galloping-horse silhouette, `width` mm across, standing `h` proud of the face.
pub fn horse_relief(cfg: &Cfg, fr: &Frame, width: f64, h: Option<f64>) -> Manifold {
    relief(cfg, &HORSE, fr, width / 10.2, h.unwrap_or(cfg.pick(0.4, 0.6)), false)
}

/// Spread-winged eagle silhouette, `width` mm across, its feather tips blunted to a printable width.
pub fn eagle_relief(cfg: &Cfg, fr: &Frame, width: f64, h: Option<f64>) -> Manifold {
    let mut poly = EAGLE_R.to_vec();
    poly.extend(EAGLE_R[1..EAGLE_R.len() - 1].iter().rev().map(|&(x, y)| (-x, y)));
    relief(cfg, &poly, fr, width / 13.8, h.unwrap_or(cfg.pick(0.4, 0.6)), true)
}

/// Cloud scroll: two opposed spirals joined by an S stroke, as flat raised bands on the face.
pub fn cloud_scroll(cfg: &Cfg, fr: &Frame, width: f64, turns: Option<f64>) -> Manifold {
    let turns = turns.unwrap_or(cfg.pick(1.15, 0.8));
    let rmax = width / 4.6;
    let n = (24.0 * turns) as usize + 4;
    let sp: Vec<(f64, f64)> = (0..=n)
        .map(|i| {
            let a = TAU * turns * i as f64 / n as f64;
            let r = rmax * (0.18 + 0.82 * i as f64 / n as f64);
            (-width / 4.0 + r * (a + PI).cos(), r * (a + PI).sin())
        })
        .collect();
    let other: Vec<(f64, f64)> = sp.iter().map(|&(x, y)| (-x, -y)).collect();
    let (hw, hh) = (cfg.pick(0.36, 0.55), cfg.pick(0.3, 0.45));
    let pts: Vec<V3> = sp.iter().chain(other.iter().rev()).map(|&(x, y)| fr.pt(x, y, -0.1)).collect();
    union(&pts.windows(2).map(|w| flat_rod(cfg, w[0], w[1], hw, hh, fr.n)).collect::<Vec<_>>())
}

// ------------------------------------------------------------------ ground
fn blade(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64, lean: f64, az: f64) -> Manifold {
    let (r0, r1) = (cfg.pick(0.4, 0.55), cfg.pick(0.36, 0.5));
    Manifold::cylinder(h, r0, r1, 8, false).rotate(lean, 0.0, az).translate(x, y, z - 0.2)
}

/// Tuft of short grass blades standing at height `z`.
pub fn grass_tuft(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng) -> Manifold {
    let n = rng.choice(&[4, 5, 6]);
    let blades: Vec<Manifold> = (0..n)
        .map(|_| {
            let (bx, by) = (x + rng.uniform(-0.6, 0.6), y + rng.uniform(-0.6, 0.6));
            let h = rng.uniform(1.3, 2.3);
            let lean = rng.uniform(10.0, 30.0);
            let az = rng.uniform(0.0, 360.0);
            blade(cfg, bx, by, z, h, lean, az)
        })
        .collect();
    union(&blades)
}

/// Cutter for one hoof print: an oval with a notched heel, `depth` deep in the plate top.
pub fn hoof_print(x: f64, y: f64, ang: f64, depth: f64) -> Manifold {
    let o = Manifold::cylinder(1.0, 1.0, 1.0, 20, false).scale(1.05, 1.25, 1.0);
    let notch = Manifold::cylinder(1.0, 0.45, 0.45, 3, false).scale(1.0, 1.6, 1.0).translate(0.0, -1.25, 0.0);
    let c = o.difference(&notch).scale(1.0, 1.0, depth + 0.5);
    c.rotate(0.0, 0.0, ang).translate(x, y, GP - depth)
}

/// Hoof-print cutters in a staggered pair along a line.
fn hoof_trail(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<Manifold> {
    let step: f64 = 3.2;
    let l = (x1 - x0).hypot(y1 - y0);
    let ang = (y1 - y0).atan2(x1 - x0).to_degrees() - 90.0;
    let (nx, ny) = (-(y1 - y0) / l, (x1 - x0) / l);
    (0..(l / step).floor() as usize + 1)
        .map(|i| {
            let t = i as f64 * step / l;
            let s = if i % 2 == 1 { 1.0 } else { -1.0 };
            hoof_print(x0 + (x1 - x0) * t + nx * s * 1.4, y0 + (y1 - y0) * t + ny * s * 1.4, ang, 0.35)
        })
        .collect()
}

/// Rough stone of radius about `r`, set 0.4 mm into the ground at height `z`.
pub fn stone(x: f64, y: f64, r: f64, rng: &mut Rng, z: f64) -> Manifold {
    let off: Vec<f64> = (0..12).map(|_| rng.normal(0.0, r * 0.3)).collect();
    let pts: Vec<Manifold> = off
        .chunks(3)
        .map(|o| sphere(r * rng.uniform(0.6, 0.85), 14).scale(1.0, 1.0, 0.55).translate(x + o[0], y + o[1], z + o[2] * 0.4))
        .collect();
    Manifold::batch_hull(&pts).intersection(&bx(x - 3.0 * r, x + 3.0 * r, y - 3.0 * r, y + 3.0 * r, z - 0.4, z + 3.0 * r))
}

/// Grass plate of half-size hx x hy (z 0..GP) with grass tufts and stones kept off `keep_out`, trampled earth patches
/// (x, y, rx, ry) sunk 0.3 mm with pebbles, and hoof-print trails (x0, y0, x1, y1) cut into the top.
#[allow(clippy::too_many_arguments)]
pub fn grass_plate(
    cfg: &Cfg,
    hx: f64,
    hy: f64,
    rng: &mut Rng,
    keep_out: &Manifold,
    tufts: usize,
    stones: usize,
    trampled: &[[f64; 4]],
    prints: &[[f64; 4]],
) -> Manifold {
    let mut plate = bevel_plate(-hx, hx, -hy, hy, GP, 0.6);
    let (mut cuts, mut adds) = (Vec::new(), Vec::new());
    for &[x, y, rx, ry] in trampled {
        cuts.push(Manifold::cylinder(1.0, 1.0, 1.0, 40, false).scale(rx, ry, 1.0).translate(x, y, GP - 0.3));
        for _ in 0..(rx * ry / 8.0) as usize {
            let (a, f) = (rng.uniform(0.0, TAU), rng.uniform(0.0, 0.8));
            let (px, py) = (x + a.cos() * rx * f, y + a.sin() * ry * f);
            let pr = cfg.pick(0.45, 0.6) * rng.uniform(1.0, 1.4);
            adds.push(sphere(pr, 10).scale(1.0, 1.0, 0.7).translate(px, py, GP - 0.3));
        }
    }
    for &[x0, y0, x1, y1] in prints {
        cuts.extend(hoof_trail(x0, y0, x1, y1));
    }
    let mut keep = keep_out.clone();
    if !cuts.is_empty() {
        let c = union(&cuts);
        plate = plate.difference(&c);
        keep = keep.union(&c);
    }
    let lim = bx(-hx + 1.2, hx - 1.2, -hy + 1.2, hy - 1.2, -1.0, 50.0);
    let mut placed = 0;
    for _ in 0..tufts * 30 {
        if placed >= tufts {
            break;
        }
        let (x, y) = (rng.uniform(-hx + 1.8, hx - 1.8), rng.uniform(-hy + 1.8, hy - 1.8));
        let t = grass_tuft(cfg, x, y, GP, rng);
        if t.intersection(&keep).is_empty() && t.difference(&lim).is_empty() {
            adds.push(t);
            placed += 1;
        }
    }
    let mut placed = 0;
    for _ in 0..stones * 40 {
        if placed >= stones {
            break;
        }
        let r = rng.uniform(1.0, 1.7);
        let (x, y) = (rng.uniform(-hx + 3.0, hx - 3.0), rng.uniform(-hy + 3.0, hy - 3.0));
        let s = stone(x, y, r, rng, GP);
        if s.intersection(&keep).is_empty() {
            adds.push(s);
            placed += 1;
        }
    }
    let mut all = vec![plate];
    all.extend(adds);
    union(&all)
}

// ------------------------------------------------------------------ felt making
/// Solid through elliptical sections (z, a, b), hulled pair by pair (`_loft`).
fn loft(cfg: &Cfg, sections: &[(f64, f64, f64)], sg: usize) -> Manifold {
    let disc: Vec<Manifold> = sections
        .iter()
        .map(|&(z, a, b)| cyl(0.0, 0.0, 0.0, 1.0, 0.02, cfg.seg(sg)).scale(a, b, 1.0).translate(0.0, 0.0, z))
        .collect();
    union(&disc.windows(2).map(Manifold::batch_hull).collect::<Vec<_>>())
}

/// Mat of reeds along X, bound by four cords.
pub fn reed_mat(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64) -> Manifold {
    let n = (((y1 - y0) / cfg.pick(0.95, 1.5)).round_ties_even() as usize).max(4);
    let p = (y1 - y0) / n as f64;
    let mut parts = vec![bx(x0, x1, y0, y1, z - 0.1, z + 0.45)];
    parts.extend((0..n).map(|k| cyl_x(y0 + (k as f64 + 0.5) * p, z + 0.42, p * 0.52, x0, x1, 10)));
    let cr = cfg.pick(0.35, 0.5);
    for f in [0.06, 0.35, 0.65, 0.94] {
        let x = x0 + (x1 - x0) * f;
        parts.push(bx(x - cr, x + cr, y0 - 0.1, y1 + 0.1, z, z + 0.42 + p * 0.52 + 0.2));
    }
    union(&parts)
}

/// Teased fleece in overlapping rows: a solid batt under a coat of curled locks, thinner at the open edge.
pub fn fleece(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, rng: &mut Rng) -> Manifold {
    let sp = cfg.pick(1.75, 2.3);
    let s = sphere(1.0, if cfg.fdm { 10 } else { 12 });
    let mut parts = vec![bx(x0 + 0.8, x1 - 0.8, y0 + 0.8, y1 - 0.8, z - 0.2, z + 0.9)];
    let (nx, ny) = (((x1 - x0) / sp) as i64, ((y1 - y0) / sp) as i64);
    for i in 0..=nx {
        for j in 0..=ny {
            let x = x0 + (x1 - x0) * i as f64 / nx as f64 + rng.uniform(-0.35, 0.35);
            let shift = 0.5 * (i % 2) as f64 * f64::from(u8::from(j < ny));
            let y = y0 + (y1 - y0) * (j as f64 + shift) / ny as f64 + rng.uniform(-0.3, 0.3);
            let e = i.min(nx - i).min(j).min(ny - j);
            let h = 0.55 + 0.35 * e.min(2) as f64 + rng.uniform(0.0, 0.4);
            let r = sp * rng.uniform(0.56, 0.7);
            let lock = s.scale(r * 1.15, r, r * 0.8).rotate(0.0, 0.0, rng.uniform(0.0, 180.0));
            parts.push(lock.translate(x, y, z + h * 0.7));
            if !cfg.fdm && e > 0 && rng.unit() < 0.55 {
                // a curl on top of the lock
                let a = rng.uniform(0.0, 360.0);
                let curl = Manifold::revolve(&CrossSection::circle(0.36, 8).translate(0.55, 0.0), 16, 215.0)
                    .union(&sphere(0.42, 8).translate(0.5, 0.0, 0.0));
                let (rx, ry) = (rng.uniform(-18.0, 18.0), rng.uniform(-18.0, 18.0));
                parts.push(curl.rotate(rx, ry, a).translate(x, y, z + h * 0.7 + r * 0.72));
            }
        }
    }
    union(&parts).intersection(&bx(x0 - 2.0, x1 + 2.0, y0 - 2.0, y1 + 2.0, z - 0.2, z + 9.0))
}

/// Wet felt rolled round a pole along X and lashed into a hide, a spiral at each end; drag ropes run from the pole ends
/// forward to a toggle bar on the grass.
pub fn felt_roll(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64, r: f64) -> Manifold {
    let sg = cfg.seg(56);
    let zc = z + r - 0.35;
    let mut parts = vec![cyl_x(y, zc, r, x - l / 2.0, x + l / 2.0, sg), cyl_x(y, zc, 1.0, x - l / 2.0 - 2.6, x + l / 2.0 + 2.6, 16)];
    for s in [-1.0, 1.0] {
        parts.push(cyl_x(y, zc, r + 0.4, x + s * (l / 2.0 - 1.6) - 0.9, x + s * (l / 2.0 - 1.6) + 0.9, sg));
    }
    let a = 38.0f64.to_radians(); // the free edge of the felt, stitched down along the top
    for (da, h) in [(0.0, 0.45), (0.13, 0.3)] {
        let (py, pz) = (y - (r + 0.05) * f64::sin(a + da), zc + (r + 0.05) * f64::cos(a + da));
        let rr = cfg.pick(0.5, 0.6) * if h > 0.4 { 1.0 } else { 0.85 };
        parts.push(rod(v(x - l / 2.0 + 0.4, py, pz), v(x + l / 2.0 - 0.4, py, pz), rr, 8));
    }
    let (sr, hh) = (cfg.pick(0.36, 0.55), cfg.pick(0.4, 0.5));
    let turns = cfg.pick(2.6, 1.5);
    for s in [-1.0, 1.0] {
        // spiral of the layers on the end faces
        let xe = x + s * l / 2.0;
        let n = (turns * 22.0) as usize;
        let pts: Vec<V3> = (0..=n)
            .map(|k| {
                let rad = 1.3 + (r - 1.75) * k as f64 / n as f64;
                let t = TAU * turns * k as f64 / n as f64;
                v(xe, y + rad * t.cos(), zc + rad * t.sin())
            })
            .collect();
        parts.extend(pts.windows(2).map(|w| flat_rod(cfg, w[0], w[1], sr, hh, v(s, 0.0, 0.0))));
    }
    let rr = cfg.pick(0.45, 0.6);
    for f in [-0.27, 0.0, 0.27] {
        // lashings round the roll, knotted on top
        let xx = x + f * l;
        let offsets: &[f64] = if cfg.fdm { &[0.0] } else { &[-0.45, 0.45] };
        parts.extend(offsets.iter().map(|d| ring(r + rr * 0.4, rr, Axis::X).translate(xx + d, y, zc)));
        parts.push(sphere(rr * 2.0, 12).scale(1.0, 1.0, 0.8).translate(xx, y, zc + r + rr * 0.6));
    }
    let m = union(&parts);
    let yb = y - r - 6.6;
    let zb = z + 0.45;
    let bar = rod(v(x - 4.2, yb, zb), v(x + 4.2, yb, zb), cfg.r_haft(0.62), 12);
    let mut drag = vec![m, bar];
    for s in [-1.0, 1.0] {
        let xe = x + s * (l / 2.0 + 1.7);
        drag.push(ring(1.0 + rr * 0.5, rr, Axis::X).translate(xe, y, zc));
        let line = [
            v(xe, y - 1.0, zc - 0.5),
            v(xe, y - r * 0.8, z + r * 0.42),
            v(xe - s * 0.4, y - r - 0.6, z + 0.35),
            v(xe - s * 2.2, y - r - 3.6, z + 0.3),
            v(x + s * 3.6, yb, zb),
        ];
        drag.push(rope(&line, rr));
        drag.push(sphere(rr * 1.8, 12).translate(x + s * 3.6, yb, zb));
    }
    union(&drag)
}

/// Round-bellied pot full of dye, runs down its side from the rim.
#[allow(clippy::too_many_arguments)]
pub fn dye_pot(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64, handles: bool) -> Manifold {
    let sections = [
        (-0.2, r * 0.62, r * 0.62),
        (h * 0.22, r * 0.93, r * 0.93),
        (h * 0.48, r, r),
        (h * 0.75, r * 0.88, r * 0.88),
        (h * 0.88, r * 0.76, r * 0.76),
        (h, r * 0.9, r * 0.9),
    ];
    let pot = loft(cfg, &sections, 44);
    let w = cfg.pick(0.7, 1.05);
    let pot = pot.difference(&cyl(0.0, 0.0, h - cfg.pick(0.9, 0.7), r * 0.76 - w + 0.25, 3.0, cfg.seg(40)));
    let mut parts = vec![pot, torus(r * 0.88, cfg.pick(0.4, 0.55), 10, cfg.seg(44)).translate(0.0, 0.0, h - 0.1)];
    if handles {
        parts.extend([-1.0, 1.0].map(|s| ring(1.05, cfg.pick(0.42, 0.55), Axis::Y).translate(s * r * 0.98, 0.0, h * 0.58)));
    }
    for (a, ln, dw) in [(250.0f64, 0.42, 0.62), (290.0, 0.62, 0.7), (322.0, 0.35, 0.55), (120.0, 0.5, 0.65)] {
        // runs of dye
        let (s, c) = a.to_radians().sin_cos();
        let rad = |q: f64| r * interp(q, &[0.22, 0.48, 0.75, 0.88, 1.0], &[0.93, 1.0, 0.88, 0.76, 0.9]);
        let pts: Vec<V3> = linspace(0.98, 0.98 - ln, 7).map(|k| v(rad(k) * c, rad(k) * s, k * h)).collect();
        let dr = f64::max(dw * 0.75, cfg.pick(0.4, 0.55));
        parts.push(rope(&pts, dr));
        parts.push(at(&sphere(dr * 1.35, 10), pts[pts.len() - 1]));
    }
    union(&parts).translate(x, y, z)
}

/// The big cauldron on three stones over a fire, a felt half lifted out of it over the stirring pole.
pub fn dye_fire(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64, rng: &mut Rng) -> Manifold {
    let mut parts = Vec::new();
    for k in 0..9 {
        // ring of hearth stones
        let a = TAU * k as f64 / 9.0 + rng.uniform(-0.08, 0.08);
        let sr = rng.uniform(1.0, 1.3);
        let s = sphere(1.0, 12).scale(sr, sr * 1.15, sr * 0.8).rotate(0.0, 0.0, a.to_degrees());
        parts.push(s.translate(x + (r + 0.9) * a.cos(), y + (r + 0.9) * a.sin(), z + 0.3));
    }
    parts.push(cyl(x, y, z - 0.1, r + 0.4, 0.5, cfg.seg(32)));
    for a in [30.0f64, 150.0, 270.0] {
        let (s, c) = a.to_radians().sin_cos();
        parts.push(bx(-0.9, 0.9, -0.8, 0.8, -0.2, 2.5).rotate(0.0, 0.0, a).translate(x + c * r * 0.62, y + s * r * 0.62, z));
    }
    for k in 0..6 {
        // logs pushed in under the pot
        let a = f64::from(60 * k + 4).to_radians();
        let p = v(x + 0.8 * a.cos(), y + 0.8 * a.sin(), z + 1.0);
        let q = v(x + (r + 2.3) * a.cos(), y + (r + 2.3) * a.sin(), z + 0.7);
        parts.push(rod(p, q, 0.68, 8));
    }
    for k in 0..12 {
        // flames
        let a = TAU * (k as f64 + 0.5) / 12.0;
        let fh = rng.uniform(2.2, 3.2);
        let foot = sphere(0.75, 8).translate(x + r * 0.72 * a.cos(), y + r * 0.72 * a.sin(), z + 0.7);
        let tip = sphere(cfg.pick(0.35, 0.55), 8).translate(x + r * 0.95 * a.cos(), y + r * 0.95 * a.sin(), z + 0.6 + fh);
        parts.push(Manifold::batch_hull(&[foot, tip]));
    }
    let zp = z + 1.9;
    parts.push(dye_pot(cfg, x, y, zp, r, h, true));
    let zr = zp + h;
    let pr = cfg.r_haft(0.6);
    parts.push(rod(v(x - 1.6, y + 0.4, zp + h - 2.2), v(x + 2.4, y + 1.0, zr + 9.6), pr, 12)); // stirring pole, standing in the dye
    parts.push(sphere(pr * 1.4, 12).translate(x + 2.4, y + 1.0, zr + 9.6));
    let c = v(x + 0.72, y + 0.75, zr + 4.6); // felt draped over it, both ends down in the pot
    let th = cfg.pick(0.9, 1.15);
    for (sgn, w) in [(-1.0, 2.0), (1.0, 1.7)] {
        let mut prev: Option<Manifold> = None;
        for t in linspace(0.0, 1.0, 9) {
            let o = c + v(-0.55 * t, sgn * (0.2 + 1.15 * (PI * 0.5 * t).sin()), -5.7 * t);
            let ww = w * (1.0 - 0.18 * t);
            let ends = [-1.0, 1.0].map(|q: f64| at(&sphere(th * 0.62, 10), o + v(q * ww, 0.22 * (3.0 * q).cos(), 0.0)));
            let sec = union(&ends).hull();
            if let Some(prev) = prev {
                parts.push(Manifold::batch_hull(&[prev, sec.clone()]));
            }
            prev = Some(sec);
        }
    }
    for q in [-0.55, 0.1, 0.7] {
        // folds
        let pts: Vec<V3> = linspace(0.08, 1.0, 6)
            .map(|t| c + v(q * 1.8 - 0.55 * t, -(0.2 + 1.15 * (PI * 0.5 * t).sin()) - th * 0.45, -5.2 * t))
            .collect();
        parts.push(rope(&pts, cfg.pick(0.4, 0.5)));
    }
    union(&parts)
}

/// Finished felts folded and stacked: rounded folds toward the front, a stitched edge between the layers, the top one
/// with a border, a cloud scroll and four corner knots.
#[allow(clippy::too_many_arguments)]
pub fn felt_stack(cfg: &Cfg, x: f64, y: f64, z: f64, wd: f64, d: f64, rng: &mut Rng, n: usize, ang: f64) -> Manifold {
    let th = 1.5;
    let (mut parts, mut zz) = (Vec::new(), z - 0.1);
    for k in 0..n {
        let (dx, dy) = (rng.uniform(-0.35, 0.35), rng.uniform(-0.25, 0.25));
        let w = wd - 0.12 * k as f64;
        if cfg.fdm {
            // one thick leaf, the two would be a line wide each
            parts.push(bx(-w / 2.0 + dx, w / 2.0 + dx, -d / 2.0 + 0.4 + dy, d / 2.0 + dy, zz, zz + th - 0.3));
        }
        let leaves: &[u8] = if cfg.fdm { &[] } else { &[0, 1] };
        for &j in leaves {
            // the two leaves of a fold, round where they meet
            let j = f64::from(j);
            let z0 = zz + j * th * 0.5;
            let z1 = z0 + th * 0.5 - if j > 0.0 { 0.0 } else { 0.18 };
            parts.push(bx(-w / 2.0 + dx, w / 2.0 + dx, -d / 2.0 + 0.4 + dy, d / 2.0 + dy - 0.3 * j, z0, z1));
        }
        parts.push(bx(-w / 2.0 + dx + 0.25, w / 2.0 + dx - 0.25, -d / 2.0 + 0.6 + dy, d / 2.0 + dy - 0.5, zz, zz + th + 0.02));
        parts.push(cyl_x(-d / 2.0 + 0.6 + dy, zz + th * 0.5, th * 0.5, -w / 2.0 + dx, w / 2.0 + dx, 20));
        zz += th;
    }
    let (w, d) = (wd - 0.12 * n as f64 - 0.5, d - 1.4);
    let fr = frame(v(0.0, 0.1, zz), v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0));
    let (bw, hh) = (cfg.pick(0.6, 1.0), cfg.pick(0.35, 0.5));
    let outer = bx(-w / 2.0, w / 2.0, 0.1 - d / 2.0, 0.1 + d / 2.0, zz - 0.1, zz + hh);
    let inner = bx(-w / 2.0 + bw, w / 2.0 - bw, 0.1 - d / 2.0 + bw, 0.1 + d / 2.0 - bw, zz - 1.0, zz + 2.0);
    parts.push(outer.difference(&inner));
    parts.push(cloud_scroll(cfg, &fr, w - 4.2, None));
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            parts.push(cyl(sx * (w / 2.0 - 2.0), 0.1 + sy * (d / 2.0 - 1.9), zz - 0.1, cfg.pick(0.6, 0.75), hh + 0.1, 4));
        }
    }
    union(&parts).rotate(0.0, 0.0, ang).translate(x, y, 0.0)
}

/// Finished felt on a frame of two forked posts and a rail, its long sides hanging front and back: horse, border and
/// fringe on the front, eagle on the back.
#[allow(clippy::too_many_arguments)]
pub fn drying_frame(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64, h: f64, rng: &mut Rng) -> Manifold {
    let pr = cfg.r_haft(0.8);
    let mut parts = Vec::new();
    for s in [-1.0, 1.0] {
        let px = x + s * (l / 2.0 + 1.2);
        parts.push(cone(px, y, z - 0.2, pr * 1.15, pr, h + 0.4, 14));
        parts.push(lashing(cfg, px, y, z + h * 0.42, pr));
        for sy in [-1.0, 1.0] {
            // fork at the top, brace at the foot
            parts.push(rod(v(px, y, z + h - 0.6), v(px, y + sy * 1.1, z + h + 1.7), cfg.r_haft(0.55), 10));
            parts.push(rod(v(px, y + sy * 2.7, z - 0.1), v(px, y, z + 5.6), cfg.r_haft(0.55), 10));
        }
    }
    let zr = z + h + 0.5;
    parts.push(cyl_x(y, zr, cfg.r_haft(0.7), x - l / 2.0 - 2.6, x + l / 2.0 + 2.6, 14));
    let th = cfg.pick(1.0, 1.2);
    let zb = z + 3.4;
    parts.push(cyl_x(y, zr, 0.7 + th, x - l / 2.0, x + l / 2.0, 24));
    parts.push(bx(x - l / 2.0, x + l / 2.0, y - 0.7 - th, y + 0.7 + th, zb, zr));
    let fw = cfg.pick(0.6, 1.0);
    let hh = cfg.pick(0.35, 0.5);
    let zm = (zb + zr) / 2.0;
    type Motif = fn(&Cfg, &Frame, f64, Option<f64>) -> Manifold;
    for (s, motif) in [(-1.0, horse_relief as Motif), (1.0, eagle_relief as Motif)] {
        let fr = frame(v(x, y + s * (0.7 + th), zm - 0.2), v(-s, 0.0, 0.0), v(0.0, 0.0, 1.0));
        let bz = zr - zb - 1.8;
        let outer = bx(-l / 2.0 + 0.7, l / 2.0 - 0.7, -bz / 2.0, bz / 2.0, -0.1, hh);
        let inner = bx(-l / 2.0 + 0.7 + fw, l / 2.0 - 0.7 - fw, -bz / 2.0 + fw, bz / 2.0 - fw, -1.0, 2.0);
        parts.push(fr.on(&outer.difference(&inner)));
        parts.push(motif(cfg, &fr, f64::min(l - 5.0, (bz - 3.4) * 1.35), None));
        let nb = (l / cfg.pick(1.35, 1.9)) as usize;
        for k in 0..nb {
            // fringe
            let xx = x - l / 2.0 + (k as f64 + 0.5) * l / nb as f64;
            let q = cfg.pick(0.42, 0.55);
            let yy = y + s * (0.7 + th - q);
            let end = v(xx + rng.uniform(-0.12, 0.12), yy, zb - 1.5);
            parts.push(rod(v(xx, yy, zb + 0.4), end, q, 8));
        }
    }
    union(&parts)
}

/// Coiled basket heaped with raw wool.
pub fn wool_basket(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng, r: f64, h: f64) -> Manifold {
    let mut parts = vec![cone(x, y, z - 0.2, r * 0.82, r, h + 0.2, cfg.seg(32))];
    let n = if cfg.fdm { 3 } else { 5 };
    for k in 0..n {
        let f = (k as f64 + 0.5) / n as f64;
        parts.push(torus(r * (0.82 + 0.18 * f), h / n as f64 * 0.52, 10, cfg.seg(32)).translate(x, y, z + f * h));
    }
    let m = if cfg.fdm { 11 } else { 17 };
    for k in 0..m {
        let (a, q) = (2.4 * k as f64, r * 0.9 * ((k as f64 + 0.5) / m as f64).sqrt());
        let rr = rng.uniform(0.85, 1.15);
        parts.push(sphere(rr, 10).translate(x + q * a.cos(), y + q * a.sin(), z + h + 0.9 * (1.0 - (q / r).powi(2))));
    }
    union(&parts)
}
