//! Curved hip and hip-and-gable roofs.
//!
//! The roof is a height field over the plan, z = H(u), where u is the distance in from the eave outline, a rectangle with
//! half sides A x B (A >= B, ridge along X). A hip-and-gable roof is the same up to u = u_g; above that the end slopes stop
//! and the roof goes on as a gable. H is concave, so the eaves sweep outward and up. The underside is not curved: it is a
//! 45-degree cavity over a short flat soffit, so the roof prints upright without supports.
use crate::geom::{interp, linspace, v, M3, V3};
use crate::kits::village::{arange, bx, cylinder, from_triangles, prism, prism_on, rod, section, sphere, union, CLEAR};
use crate::{Cfg, Manifold};
use manifold_csg::CrossSection;
use std::f64::consts::PI;

/// Concave roof profile over the run from eave (u = 0) to ridge (u = run): slope s0 + (s1 - s0) * (u / run)^p.
#[derive(Clone, Copy, Debug)]
pub struct RoofProfile {
    pub run: f64,
    pub s0: f64,
    pub s1: f64,
    pub p: f64,
}

impl RoofProfile {
    /// Height above the eave.
    pub fn f(&self, u: f64) -> f64 {
        let (u, r, p) = (u.clamp(0.0, self.run), self.run, self.p);
        self.s0 * u + (self.s1 - self.s0) * r * (u / r).powf(p + 1.0) / (p + 1.0)
    }
    /// Slope.
    pub fn df(&self, u: f64) -> f64 {
        self.s0 + (self.s1 - self.s0) * (u.clamp(0.0, self.run) / self.run).powf(self.p)
    }
}

/// Thatch courses: a sawtooth `amp` high, its rows spaced by the length up the slope.
#[derive(Clone, Debug)]
struct Courses {
    amp: f64,
    row: f64,
    u: Vec<f64>,
    s: Vec<f64>,
}

/// What a building needs to know about its hip roof.
#[derive(Clone, Debug)]
pub struct HipInfo {
    pub ridge_top: f64,
    pub ridge_under: f64,
    pub eave_z: f64,
    pub fascia: f64,
    /// Half sides of the eave outline.
    pub a: f64,
    pub b: f64,
    /// Plane |x| of the gable; `a - b` for a full hip.
    pub gable_x: f64,
    pub u_g: f64,
    pub profile: RoofProfile,
    courses: Option<Courses>,
}

impl HipInfo {
    /// Height of the thatch courses at u, 0 without thatch.
    fn ts(&self, u: f64) -> f64 {
        self.courses.as_ref().map_or(0.0, |c| c.amp * (1.0 - (interp(u, &c.u, &c.s) + 1e-9) % c.row / c.row))
    }
    /// Height of the roof surface at the distance u in from the eave (`H`).
    pub fn h(&self, u: f64) -> f64 {
        self.eave_z + self.fascia + self.profile.f(u) + self.ts(u)
    }
}

/// Closed solid of nested rings, outermost first, each counterclockwise from above with the same number of points. The
/// first is dropped to z_bottom (the fascia) and capped, the last is capped flat.
fn loft(rings: &[Vec<V3>], z_bottom: f64) -> Manifold {
    let n = rings[0].len();
    let mut verts: Vec<V3> = rings[0].iter().map(|p| v(p[0], p[1], z_bottom)).collect();
    verts.extend(rings.iter().flatten());
    verts.extend([v(0.0, 0.0, z_bottom), v(0.0, 0.0, rings[rings.len() - 1][0][2])]);
    let (cb, ct) = (verts.len() - 2, verts.len() - 1);
    let mut tris = Vec::new();
    for k in 0..rings.len() {
        let (a, b) = (k * n, (k + 1) * n);
        for i in 0..n {
            let j = (i + 1) % n;
            tris.extend([[a + i, a + j, b + j], [a + i, b + j, b + i]]);
        }
    }
    let top = rings.len() * n;
    for i in 0..n {
        let j = (i + 1) % n;
        tris.extend([[cb, j, i], [ct, top + i, top + j]]);
    }
    from_triangles(&verts, &tris)
}

/// Upright prism over a plan polygon (x, y), from z = -500 to 500.
pub fn plan_prism(poly: &[[f64; 2]], z0: f64, z1: f64) -> Manifold {
    let far = |a: &[f64; 2], b: &[f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]) > 1e-6;
    let mut out: Vec<[f64; 2]> = Vec::new();
    for p in poly {
        if out.last().is_none_or(|q| far(p, q)) {
            out.push(*p);
        }
    }
    if !far(&out[0], &out[out.len() - 1]) {
        out.pop();
    }
    Manifold::extrude(&section(&crate::kits::village::ccw(&out)), z1 - z0).translate(0.0, 0.0, z0)
}

/// Removable curved hip roof (`gable` None) or hip-and-gable roof (`gable`: the distance in from the eave at which the
/// gable triangle stands) over a w x d wall shell of height hw, ridge along X.
///
/// `kind`: "tile" (round-tile columns and hip ridges), "thatch" (sawtooth courses of pitch `row`) or "plain". `oe`: eave
/// overhang. s0, s1, p: eave slope, ridge slope and exponent of the profile. `lift`: height of the upturned eave corners.
/// `ridge_rise`: height of the ridge ends above the middle. `dress`: width of the step round the shell under the eave that
/// leaves room for wall dressing. A lip drops inside the wall shell.
pub fn hip_roof(
    cfg: &Cfg,
    w: f64,
    d: f64,
    hw: f64,
    kind: &str,
    gable: Option<f64>,
    oe: f64,
    s0: f64,
    s1: f64,
    p: f64,
    lift: f64,
    row: Option<f64>,
    t: f64,
    lip_depth: f64,
    ridge_rise: Option<f64>,
    dress: f64,
) -> (Manifold, HipInfo) {
    assert!(w >= d, "hip_roof: the ridge runs along X, so w must be >= d");
    let (a, b) = (w / 2.0 + oe, d / 2.0 + oe);
    let re = 0.35; // ridge half-width left for the cap
    let ug = gable.map_or(b, |g| g.max(oe + t + 1.0).min(b - 3.0));
    let xg = a - ug.min(b);
    let prof = RoofProfile { run: b, s0, s1, p };
    let sf = cfg.pick(0.9, 1.4); // flat soffit land at the eave (no knife edge)
    let ze = hw - oe + sf; // underside: ze + max(0, u - sf); = hw at u = oe
    let thatch = kind == "thatch";
    let amp = if thatch { cfg.pick(0.9, 1.2) } else { 0.0 };
    let courses = thatch.then(|| {
        // spaced by slope length, not plan distance: s(u) is the length up the curve
        let u: Vec<f64> = linspace(0.0, b, 801).collect();
        let mut s = vec![0.0];
        for q in u.windows(2) {
            s.push(s[s.len() - 1] + (1.0 + prof.df(0.5 * (q[0] + q[1])).powi(2)).sqrt() * (q[1] - q[0]));
        }
        Courses { amp, row: row.unwrap_or(3.0), u, s }
    });
    let gap = linspace(0.0, b, 400).map(|u| prof.f(u) - (u - sf).max(0.0)).fold(f64::INFINITY, f64::min);
    let fascia = cfg.pick(1.6, 2.0).max(t - gap);
    let mut info =
        HipInfo { ridge_top: 0.0, ridge_under: 0.0, eave_z: ze, fascia, a, b, gable_x: xg, u_g: ug, profile: prof, courses };

    let (ul, dl) = (2.0 * oe, 3.0 * oe);
    let edge = |x: f64, y: f64| ((a - x.abs()) - (b - y.abs())).abs();
    let raised = |x: f64, y: f64, u: f64| {
        if lift <= 0.0 {
            return 0.0;
        }
        lift * (1.0 - u / ul).max(0.0).powi(2) * (1.0 - edge(x, y) / dl).max(0.0).powi(2)
    };

    // ring u values
    let u_end = b - re;
    let step = if cfg.draft { 1.6 } else { 0.8 };
    let mut us = arange(0.0, u_end, step);
    us.extend([u_end, ug.min(u_end)]);
    if let Some(c) = &info.courses {
        let n = (c.s[c.s.len() - 1] / c.row).floor() as usize;
        for uk in (1..=n).map(|k| interp(k as f64 * c.row, &c.s, &c.u)) {
            us.extend([uk - 0.1, uk + 1e-3]);
        }
    }
    if lift > 0.0 {
        us.extend(linspace(0.0, ul, 12));
    }
    us.retain(|&u| (0.0..=u_end).contains(&u));
    us.iter_mut().for_each(|u| *u = (*u * 1e4).round_ties_even() / 1e4);
    us.sort_by(f64::total_cmp);
    us.dedup();
    // points round the outline: corners and parts of the edges (dense for the reed ripple of thatch, close together at the
    // corners for the corner lift)
    let lam = cfg.pick(1.6, 2.6); // reed ripple wavelength along the eave
    let rip = if thatch { cfg.pick(0.25, 0.4) } else { 0.0 };
    let (frx, fry): (Vec<f64>, Vec<f64>) = if thatch {
        let even = |l: f64| {
            let n = (2.0 * l / (lam / 4.0)).ceil();
            (0..n as usize).map(|i| i as f64 / n).collect()
        };
        (even(a), even(b))
    } else {
        let n = if lift > 0.0 { 16 } else { 1 };
        let f: Vec<f64> = (0..n).map(|i| 0.5 - 0.5 * (PI * i as f64 / n as f64).cos()).collect();
        (f.clone(), f)
    };
    let mut rings = Vec::new();
    for (i, &u) in us.iter().enumerate() {
        let (ax, by) = (a - u.min(ug), b - u);
        let cs = [[ax, -by], [ax, by], [-ax, by], [-ax, -by]];
        let mut ring = Vec::new();
        for c in 0..4 {
            let ([xa, ya], [xb, yb]) = (cs[c], cs[(c + 1) % 4]);
            let end = c % 2 == 0;
            for f in if end { &fry } else { &frx } {
                let (x, y) = (xa + (xb - xa) * f, ya + (yb - ya) * f);
                let mut z = info.h(u) + raised(x, y, u);
                if rip > 0.0 && !(end && u > ug - 1e-6) {
                    let wgt = info.ts(u) / amp * (edge(x, y) / 1.5).clamp(0.0, 1.0);
                    z += rip * wgt * (2.0 * PI * if end { y } else { x } / lam).sin();
                }
                ring.push(v(x, y, if i == us.len() - 1 { info.h(u) } else { z }));
            }
        }
        rings.push(ring);
    }
    let z_bot = (ze - 1.0).min(hw - lip_depth - 1.0);
    let solid = loft(&rings, z_bot);

    // 45-degree underside cavity: hip frustum, and a gable cavity inside gable walls t thick
    let (a0, b0) = (a - sf, b - sf);
    let hh = b0 - 0.05;
    let square = CrossSection::square(2.0 * a0, 2.0 * b0, true);
    let mut cav = vec![
        bx(-a - 2.0, a + 2.0, -b - 2.0, b + 2.0, z_bot - 5.0, ze),
        Manifold::extrude_with_options(&square, hh, 0, 0.0, (a0 - hh) / a0, (b0 - hh) / b0).translate(0.0, 0.0, ze),
    ];
    if ug < b && xg - t > 1.0 {
        cav.push(prism(&[[-b0, ze - 0.5], [b0, ze - 0.5], [0.05, ze + b0 - 0.05], [-0.05, ze + b0 - 0.05]], -(xg - t), xg - t));
    }
    // room for wall dressing that stands proud of the shell under the falling underside
    let (wx, wy) = (w / 2.0 + dress, d / 2.0 + dress);
    if dress > 0.0 {
        let shell = bx(-w / 2.0, w / 2.0, -d / 2.0, d / 2.0, z_bot - 6.0, hw + 1.0);
        cav.push(&bx(-wx, wx, -wy, wy, z_bot - 5.0, hw) - &shell);
    }
    let mut parts = vec![&solid - &union(&cav)];

    // locating lip
    let (ix, iy, lw) = (w / 2.0 - t - CLEAR, d / 2.0 - t - CLEAR, 1.6);
    let (lo, hi) = (hw - lip_depth, hw + 12.0);
    let rails = [
        bx(-ix, ix, -iy, -iy + lw, lo, hi),
        bx(-ix, ix, iy - lw, iy, lo, hi),
        bx(-ix, -ix + lw, -iy, iy, lo, hi),
        bx(ix - lw, ix, -iy, iy, lo, hi),
    ];
    parts.push(&union(&rails) ^ &solid);

    // ridge cap with raised ends
    let zr = info.h(u_end);
    let xr = a - u_end.min(ug);
    let wr = if thatch { cfg.pick(2.2, 2.4) } else { cfg.pick(1.2, 1.4) };
    let hc = if thatch { 2.0 } else { 1.2 };
    let rise = ridge_rise.unwrap_or(if thatch { 2.5 } else { 2.0 });
    let zs = info.h(b - wr) - 0.5 - amp;
    let ch = 0.6;
    let cap = [[-wr, zs], [wr, zs], [wr, zr + hc - ch], [wr - ch, zr + hc], [-wr + ch, zr + hc], [-wr, zr + hc - ch]];
    parts.push(prism(&cap, -xr, xr));
    let fl = (0.4 * xr).min(6.0);
    if rise > 0.0 && fl > 1.0 {
        let xz = M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]); // (a, b, e) -> x = a, y = e, z = b
        for s in [-1.0, 1.0] {
            let mut poly = vec![[s * (xr - fl), zr - 0.5]];
            poly.extend(linspace(0.0, 1.0, 9).map(|f| [s * (xr - fl + f * fl), zr + hc + rise * f.powi(2)]));
            poly.push([s * xr, zr - 0.5]);
            parts.push(prism_on(&poly, -wr * 0.85, wr * 0.85, xz, V3::splat(0.0)));
        }
    }

    // hip ridges (tile, plain): rods along the hip lines, following the curve and the corner lift
    if !thatch {
        let rh = cfg.pick(0.9, 1.1);
        for (sx, sy) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
            let up = |u: f64| if lift > 0.0 { lift * (1.0 - u / ul).max(0.0).powi(2) } else { 0.0 };
            let pts: Vec<V3> =
                linspace(rh, ug.min(u_end), 14).map(|u| v(sx * (a - u), sy * (b - u), info.h(u) + up(u))).collect();
            let mut line: Vec<Manifold> = pts.windows(2).map(|q| rod(q[0], q[1], rh, cfg.seg(16))).collect();
            line.extend(pts.iter().map(|q| sphere(rh, cfg.seg(16)).translate(q[0], q[1], q[2])));
            parts.push(union(&line));
        }
    }

    // round-tile columns warped onto the curve, clipped to each roof face
    if kind == "tile" {
        let pc = cfg.pick(2.2, 2.6);
        let rt = cfg.pick(0.6, 0.75);
        let yg = b - ug.min(b);
        // eave origin, unit along the eave, unit inward, eave half-length, plan region, run
        let faces: [([f64; 2], [f64; 2], [f64; 2], f64, Vec<[f64; 2]>, f64); 4] = [
            ([0.0, -b], [1.0, 0.0], [0.0, 1.0], a, vec![[-a, -b], [a, -b], [xg, -yg], [xg, 0.0], [-xg, 0.0], [-xg, -yg]], u_end),
            ([0.0, b], [-1.0, 0.0], [0.0, -1.0], a, vec![[a, b], [-a, b], [-xg, yg], [-xg, 0.0], [xg, 0.0], [xg, yg]], u_end),
            ([a, 0.0], [0.0, 1.0], [-1.0, 0.0], b, vec![[a, -b], [a, b], [xg, yg], [xg, -yg]], ug.min(u_end)),
            ([-a, 0.0], [0.0, -1.0], [1.0, 0.0], b, vec![[-a, b], [-a, -b], [-xg, -yg], [-xg, yg]], ug.min(u_end)),
        ];
        let mut cols = Vec::new();
        for (e0, tv, iv, half, region, run) in &faces {
            let tile = cylinder(run + rt, rt, rt, cfg.seg(12)).rotate(-90.0, 0.0, 0.0).refine_to_length(step);
            let column = |c: f64| {
                tile.warp(|s, u, h| {
                    let u = u.max(0.0);
                    let g = prof.df(u);
                    let nrm = (1.0 + g * g).sqrt();
                    let q = u - h * g / nrm;
                    let [x, y] = [0, 1].map(|i| e0[i] + (c + s) * tv[i] + q * iv[i]);
                    [x, y, info.h(u) + raised(x, y, u) + h / nrm]
                })
            };
            let columns: Vec<Manifold> = arange(-half + pc / 2.0, half - pc / 4.0, pc).into_iter().map(column).collect();
            if !columns.is_empty() {
                cols.push(&union(&columns) ^ &plan_prism(region, -500.0, 500.0));
            }
        }
        parts.push(union(&cols));
    }

    let roof = &union(&parts) ^ &bx(-a, a, -b, b, z_bot - 10.0, zr + 50.0);
    info.ridge_top = zr + hc;
    info.ridge_under = zr;
    (roof, info)
}

/// The gable triangle as a (y, z) polygon in the plane |x| = `gable_x`: from the hip slope at u_g up the curved roof line to
/// the ridge, without the thatch courses.
pub fn gable_outline(info: &HipInfo, n: usize) -> Vec<[f64; 2]> {
    let z0 = info.eave_z + info.fascia;
    let right: Vec<[f64; 2]> = linspace(info.u_g, info.b, n).map(|u| [info.b - u, z0 + info.profile.f(u)]).collect();
    let left = right.iter().rev().skip(1).map(|p| [-p[0], p[1]]);
    right.iter().copied().chain(left).collect()
}
