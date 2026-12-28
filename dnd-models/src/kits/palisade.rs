//! Parts of the Rustic palisade (`village/palisade.py`): the earth base slab, a run of overlapping logs with rails,
//! the double gate leaf, a horned cattle skull, a torch in a bracket, the drop bar and the walkway over a tower.
use crate::geom::{linspace, v};
use crate::kits::carpenter::{earth, ell};
use crate::kits::village::{arange, at, bx, cone, cyl, diff, hull, rod, sphere, union};
use crate::rng::Rng;
use crate::{Cfg, Manifold};

/// Packed-earth base slab (`palisade.BASE`).
pub const BASE: f64 = 3.0;

/// Options of a run of logs along one axis (`_wall_run`): radius, points, rails and the side the rails are on.
#[derive(Clone, Copy)]
pub struct Run {
    pub r: f64,
    pub point: bool,
    pub rails: bool,
    pub side: f64,
}

impl Default for Run {
    fn default() -> Self {
        Run { r: 1.6, point: true, rails: true, side: 1.0 }
    }
}

/// Options of one vertical log (`_log`).
#[derive(Clone, Copy)]
pub struct Log {
    pub point: bool,
    pub vary: bool,
    pub tip: f64,
    pub tl: f64,
}

impl Default for Log {
    fn default() -> Self {
        Log { point: true, vary: true, tip: 0.55, tl: 2.4 }
    }
}

/// Base slab from x0..x1, y0..y1 with a packed-earth top; `cuts` are taken from the slab as well (`_strip`).
pub fn strip(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, rng: &mut Rng, cuts: &[Manifold]) -> Vec<Manifold> {
    let base = bx(x0, x1, y0, y1, 0.0, BASE);
    let (mut c, adds) = earth(cfg, x0 + 0.8, x1 - 0.8, y0 + 0.8, y1 - 0.8, BASE, rng);
    c.extend_from_slice(cuts);
    let mut out = vec![diff(&base, &c)];
    out.extend(adds);
    out
}

/// Vertical log from z0 of height h and radius r, sharpened when `o.point`; the random length and radius are drawn
/// only when `o.vary`. Resin gets a bark groove (`_log`).
pub fn log(cfg: &Cfg, x: f64, y: f64, z0: f64, h: f64, r: f64, rng: &mut Rng, o: Log) -> Manifold {
    let (mut r, mut h) = (r, h);
    if o.vary {
        r += rng.uniform(-0.15, 0.15);
        h += if o.point { rng.uniform(-1.2, 1.2) } else { -rng.uniform(0.0, 1.2) };
    }
    let sg = cfg.seg(20);
    let mut body = cyl(x, y, z0, r, h, sg);
    if !cfg.fdm && r >= 1.5 {
        let a = rng.uniform(250.0, 290.0);
        let g = hull(&[
            bx(r - 0.3, r - 0.29, -0.02, 0.02, z0 + 3.0, z0 + h * 0.6),
            bx(r + 0.5, r + 0.51, -0.6, 0.6, z0 + 3.0, z0 + h * 0.6),
        ])
        .rotate(0.0, 0.0, a);
        body = diff(&body, &[at(&g, v(x, y, 0.0))]);
    }
    let mut parts = vec![body];
    if o.point {
        parts.push(cone(x, y, z0 + h - 0.05, r, cfg.r_feature(o.tip), o.tl * r + 0.05, sg));
    }
    union(&parts)
}

/// Run of overlapping logs along x (`axis` 'x') or y from a to b at the other coordinate c, with two rails on the
/// side `run.side` of the logs (`_wall_run`).
pub fn wall_run(cfg: &Cfg, axis: char, a: f64, b: f64, c: f64, z0: f64, h: f64, rng: &mut Rng, run: Run) -> Vec<Manifold> {
    let n = ((b - a).abs() / (2.0 * run.r - 0.25)).ceil() as usize + 1;
    let mut parts = Vec::new();
    let o = Log { point: run.point, ..Log::default() };
    for t in linspace(a, b, n) {
        let (x, y) = if axis == 'x' { (t, c) } else { (c, t) };
        parts.push(log(cfg, x, y, z0, h, run.r, rng, o));
    }
    if run.rails {
        let off = run.side * (run.r + 0.5);
        for f in [0.3, 0.75] {
            let z = z0 + h * f;
            let (pa, pb) = if axis == 'x' {
                (v(a, c + off, z), v(b, c + off, z))
            } else {
                (v(c + off, a, z), v(c + off, b, z))
            };
            parts.push(rod(pa, pb, cfg.r_haft(0.9), cfg.seg(24)));
        }
    }
    parts
}

/// Gate leaf at y = 0 from x0 to x1: a row of flattened vertical logs, two battens, a diagonal brace on +y, and two
/// iron strap hinges on the outer face with nail heads on resin (`_leaf`).
pub fn leaf(cfg: &Cfg, x0: f64, x1: f64) -> Manifold {
    let th = cfg.fdm_min(1.4, 1.6) / 2.0;
    let (z0, z1) = (BASE - 0.2, BASE + 33.6);
    let cols: Vec<Manifold> =
        linspace(x0 + 1.0, x1 - 1.0, 6).map(|x| cyl(x, 0.0, z0, 1.0, z1 - z0, cfg.seg(16))).collect();
    let slab = bx(x0, x1, -th, th, z0, z1);
    let body = union(&cols).intersection(&slab);
    let (yb0, yb1) = (th - 0.1, th + 0.8);
    let mut parts = vec![body];
    for zz in [5.0, 26.0] {
        parts.push(bx(x0, x1, yb0, yb1, BASE + zz, BASE + zz + 2.0));
    }
    parts.push(hull(&[
        bx(x0, x0 + 1.6, yb0, yb1, BASE + 6.0, BASE + 7.6),
        bx(x1 - 1.6, x1, yb0, yb1, BASE + 26.4, BASE + 28.0),
    ]));
    // detail pass: iron strap hinges and nail heads
    let sh = cfg.fdm_min(1.2, 1.3);
    let sp = cfg.fdm_min(0.4, 0.5);
    for zz in [8.0, 29.0] {
        let zc = BASE + zz;
        parts.push(bx(x0 + 0.3, x1 - 0.3, -th - sp, -th + 0.05, zc - sh / 2.0, zc + sh / 2.0));
        if !cfg.fdm {
            for x in linspace(x0 + 1.0, x1 - 1.0, 5) {
                parts.push(at(&sphere(0.32, 10), v(x, -th - sp, zc)));
            }
        }
    }
    union(&parts)
}

/// Horned cattle skull at (x, y, z) facing -y: cranium, tapering muzzle, eye sockets and nasal slot (cut), and two
/// curving horns (`_skull`).
pub fn skull(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let cran = ell(cfg, v(x, y - 0.6, z), v(1.6, 1.1, 1.3), 20);
    let muz = hull(&[
        ell(cfg, v(x, y - 0.9, z - 0.6), v(1.1, 0.8, 0.8), 16),
        ell(cfg, v(x, y - 1.2, z - 3.2), v(0.7, 0.55, 0.55), 12),
    ]);
    let sk = union(&[cran, muz]);
    let mut cuts: Vec<Manifold> = [-1.0, 1.0]
        .iter()
        .map(|&s| ell(cfg, v(x + s * 0.7, y - 1.8, z + 0.1), v(0.42, 0.5, 0.45), 12))
        .collect();
    cuts.push(ell(cfg, v(x, y - 1.75, z - 2.4), v(0.22, 0.4, 0.5), 10));
    let sk = diff(&sk, &cuts);
    let rh = cfg.r_haft(0.55);
    let mut parts = vec![sk];
    for s in [-1.0, 1.0] {
        let pts = [
            v(x + s * 1.2, y - 0.5, z + 0.6),
            v(x + s * 2.6, y - 0.7, z + 1.0),
            v(x + s * 3.5, y - 0.9, z + 2.0),
            v(x + s * 3.7, y - 1.0, z + 3.1),
        ];
        let rs = [rh + 0.25, rh + 0.15, rh + 0.05, rh];
        for i in 0..3 {
            parts.push(rod(pts[i], pts[i + 1], rs[i], cfg.seg(24)));
            parts.push(at(&sphere(rs[i], 12), pts[i + 1]));
        }
    }
    union(&parts)
}

/// Torch in an iron bracket on a wall face at y (the bracket sticks out to -y): wall plate, arm, ring, the shaft
/// tilted outward and a flame of stacked tongues (`_torch`).
pub fn torch(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let rh = cfg.r_haft(0.45);
    let mut parts = vec![
        bx(x - 0.6, x + 0.6, y - 0.4, y + 1.8, z - 1.6, z + 1.0),
        rod(v(x, y - 0.2, z), v(x, y - 1.6, z + 0.3), rh, cfg.seg(24)),
        diff(&cyl(x, y - 1.9, z - 0.1, 0.8, cfg.fdm_min(0.6, 1.0), 16), &[cyl(x, y - 1.9, z - 1.0, 0.45, 3.0, 16)]),
    ];
    let (tx, ty, tz) = (x, y - 2.5, z + 3.6);
    parts.push(rod(v(x, y - 1.75, z - 2.4), v(tx, ty, tz), cfg.r_haft(0.5), cfg.seg(24)));
    parts.push(ell(cfg, v(tx, ty, tz + 0.3), v(0.75, 0.75, 0.6), 14));
    let tip = cfg.fdm_min(0.2, 0.5);
    let fl = hull(&[
        ell(cfg, v(tx, ty, tz + 1.0), v(0.75, 0.75, 0.7), 14),
        ell(cfg, v(tx, ty - 0.2, tz + 3.0), v(tip, tip, 0.3), 8),
    ]);
    let side = hull(&[
        ell(cfg, v(tx + 0.35, ty, tz + 1.0), v(0.45, 0.45, 0.5), 10),
        ell(cfg, v(tx + 0.8, ty - 0.1, tz + 2.2), v(tip, tip, 0.25), 8),
    ]);
    parts.push(fl);
    parts.push(side);
    union(&parts)
}

/// Locking bar for the gate: two iron staples on the inner face of the closed west leaf and the bar leaning against
/// that leaf beside them (`_drop_bar`).
pub fn drop_bar(cfg: &Cfg) -> Manifold {
    let zc = BASE + 16.0;
    let w = cfg.fdm_min(0.8, 1.1);
    let mut parts = Vec::new();
    for x in [-8.2, -1.8] {
        parts.push(diff(
            &bx(x - 1.1, x + 1.1, 0.5, 3.9, zc - 1.6, zc + 0.3),
            &[bx(x - 2.0, x + 2.0, 0.5 + w + 0.6, 3.9 - w, zc - 1.6 + w, zc + 1.0)],
        ));
    }
    parts.push(hull(&[
        bx(-6.4, -4.4, 1.7, 3.7, BASE - 0.1, BASE + 0.4),
        bx(-5.9, -4.9, 1.0, 2.6, BASE + 19.0, BASE + 19.6),
    ]));
    union(&parts)
}

/// Removable walkway over one tower, from xa to xb: a plank deck with post sockets and a log parapet with a gap on
/// the inner edge for the ladder (`_walk`).
pub fn walk(cfg: &Cfg, xa: f64, xb: f64, rng: &mut Rng) -> Manifold {
    let xc = (xa + xb) / 2.0;
    let (dx0, dx1, dy) = (xa - 3.4, xb + 3.4, 9.4);
    let zd0 = BASE + 36.0;
    let ztop = zd0 + 2.4;
    let mut cuts = Vec::new();
    for px in [xa, xb] {
        for py in [-6.0, 6.0] {
            cuts.push(cyl(px, py, zd0 - 0.1, 2.3, 1.3, cfg.seg(24)));
        }
    }
    if !cfg.fdm {
        for x in arange(dx0 + 1.2, dx1 - 1.0, 2.4) {
            cuts.push(bx(x, x + 0.3, -dy - 1.0, dy + 1.0, ztop - 0.3, ztop + 0.1));
        }
    }
    let mut parts = vec![diff(&bx(dx0, dx1, -dy, dy, zd0, ztop), &cuts)];
    let (pr, ph) = (1.2, 6.0);
    let zp = ztop - 0.2;
    let cr = 1.6;
    let corners = [
        (dx0 + cr, -dy + cr),
        (dx0 + cr, dy - cr),
        (dx1 - cr, -dy + cr),
        (dx1 - cr, dy - cr),
    ];
    for (cx, cy) in corners {
        parts.push(log(cfg, cx, cy, zp, 9.0, cr, rng, Log { point: false, vary: false, ..Log::default() }));
    }
    let near_corner = |x: f64, y: f64| corners.iter().any(|&(cx, cy)| (x - cx).abs() < 2.4 && (y - cy).abs() < 2.4);
    let mut pos = Vec::new();
    for x in arange(dx0 + pr, dx1 - pr + 0.01, 2.2) {
        for y in [-dy + pr, dy - pr] {
            pos.push((x, y));
        }
    }
    for y in arange(-dy + pr, dy - pr + 0.01, 2.2) {
        for x in [dx0 + pr, dx1 - pr] {
            pos.push((x, y));
        }
    }
    for (x, y) in pos {
        if near_corner(x, y) {
            continue;
        }
        if y > dy - 2.0 && (x - xc).abs() < 3.0 {
            continue; // ladder gap on the inner edge
        }
        let o = Log { tip: cfg.fdm_min(0.7, 0.8), tl: 1.6, ..Log::default() };
        parts.push(log(cfg, x, y, zp, ph, pr, rng, o));
    }
    union(&parts)
}
