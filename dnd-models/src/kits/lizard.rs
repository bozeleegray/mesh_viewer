//! Scaled lizard folk: the crocodilian head, granular skin and keeled scutes of `detailed/lizardfolk.py`.
use crate::Cfg;
use crate::geom::{M3, V3, basis, interp, linspace, rot, smoothstep, v};
use crate::kits::common::arange;
use crate::kits::kobold::Cells;
use crate::sdf::{Cone, Ellipsoid, Field, Op, Prim, Sphere, add};

/// Domed scales round the points of a jittered grid.
pub struct Granules {
    cells: Cells,
    size: f64,
    radius: f64,
    power: f64,
}

impl Granules {
    /// For the points of f. `radius`: of a scale, in grid steps; `power`: how full its dome is.
    pub fn new(f: &Field, size: f64, jitter: f64, radius: f64, power: f64, seed: u64) -> Granules {
        let hi = f.lo + V3(f.n.map(|n| n as f64 * f.h));
        Granules { cells: Cells::new((f.lo, hi), size, jitter, seed), size, radius, power }
    }
    /// Height of the dome at p, without a groove, and the offset of p from its center.
    pub fn dome(&self, p: V3) -> (f64, V3) {
        self.at(p, 0.0)
    }
    /// Height (0 to 1) of the scale at p with the groove round it, and the offset of p from its center.
    pub fn at(&self, p: V3, groove: f64) -> (f64, V3) {
        let (gap, off) = self.cells.at(p);
        let dome = (1.0 - (off.len() / (self.radius * self.size)).powi(2)).clamp(0.0, 1.0).powf(self.power);
        (if groove > 0.0 { dome * smoothstep(0.0, groove * self.size, gap) } else { dome }, off)
    }
}

/// Keeled crest scute: a flat, tapering, round-tipped blade from `base` (half width r.0) to `tip` (half width r.1), in the
/// plane of its axis and `side`, lens shaped across: t.0 thick along the midline at the root, t.1 at the tip, `edge` at the
/// front and back edges.
pub struct Scute {
    base: V3,
    tip: V3,
    m: M3,
    len: f64,
    r: (f64, f64),
    t: (f64, f64),
    edge: f64,
    round: f64,
}

impl Scute {
    pub fn new(base: V3, tip: V3, r: (f64, f64), t: (f64, f64), edge: f64, side: V3, round: f64) -> Scute {
        Scute { base, tip, m: basis(tip - base, side), len: (tip - base).len(), r, t, edge, round }
    }
}

impl Prim for Scute {
    fn bbox(&self) -> (V3, V3) {
        let e = V3::splat(self.r.0.max(self.t.0));
        (self.base.min(self.tip) - e, self.base.max(self.tip) + e)
    }
    fn at(&self, p: V3) -> f64 {
        let V3([a, b, c]) = self.m.inv(p - self.base);
        let h = (c / self.len).clamp(0.0, 1.0);
        let half = self.r.0 + (self.r.1 - self.r.0) * h;
        let thick = self.t.0 + (self.t.1 - self.t.0) * h;
        let e = (b.abs() / half.max(1e-6)).clamp(0.0, 1.0);
        let lens = 0.5 * (thick + (self.edge - thick) * e * e).max(self.edge);
        // the flanks of the lens slope: 0.85 keeps the distance a safe estimate
        let (q0, q1) = (b.hypot(c - h * self.len) - half + self.round, (a.abs() - lens) * 0.85 + self.round);
        q0.max(0.0).hypot(q1.max(0.0)) + q0.max(q1).min(0.0) - self.round
    }
}

/// Crocodilian / monitor head masses, local -Y forward: a flat skull table, a long tapering snout
/// ending in a slightly bulbous rostrum, a separate, narrower lower jaw tucked under the overhanging
/// upper jaw, jaw-closing muscles behind the eyes and a small gular pouch. Returns the
/// masses and the capsule (ends, radius) that holds the head.
pub fn head_ops(c: V3, rrr: M3) -> (Vec<Op>, (V3, V3, f64)) {
    let cc = c;
    let pp = |q: V3| cc + rrr * q;
    let ee = |q: V3, rad: V3, rr: Option<M3>| Ellipsoid(pp(q), rad, rr.map_or(rrr, |rr| rrr * rr));
    // braincase flat skull table upper jaw / snout rostrum lower jaw, narrower, under the lip jaw muscles
    let mut body = vec![
        add(ee(v(0.0, 0.65, 0.3), v(1.7, 1.85, 1.3), None), 0.0),
        add(ee(v(0.0, 0.2, 0.8), v(1.4, 1.9, 0.62), None), 0.5),
        add(ee(v(0.0, -2.3, 0.05), v(1.0, 2.75, 0.64), Some(rot(-4.0, 0.0, 0.0))), 0.7),
        add(ee(v(0.0, -4.2, 0.05), v(0.8, 0.7, 0.58), None), 0.35),
        add(ee(v(0.0, -1.85, -0.84), v(0.88, 2.65, 0.4), None), 0.18),
        add(ee(v(0.0, 0.55, -0.7), v(1.55, 1.3, 1.0), None), 0.55),
    ];
    for sx in [-1.0, 1.0] {
        body.push(add(ee(v(sx * 1.2, 0.8, -0.65), v(0.5, 1.0, 0.7), None), 0.3)); // angular bone at the jaw hinge
    }
    body.push(add(ee(v(0.0, 0.1, -1.5), v(0.62, 1.2, 0.8), Some(rot(-20.0, 0.0, 0.0))), 0.5)); // gular pouch
    (body, (pp(v(0.0, 0.6, 0.2)), pp(v(0.0, -4.2, -0.2)), 1.9))
}

/// Head features traced onto the finished skin: lip line and jaw groove, interlocking teeth,
/// labial scales, raised nostrils, brow ridge, eye with lids and slit pupil, tympanum.
pub fn head_details(cfg: &Cfg, f: &mut Field, c: V3, rr: M3) {
    let cc = c;
    let pp = |q: V3| cc + rr * q;
    let (up, fw) = (rr * v(0.0, 0.0, 1.0), rr * v(0.0, -1.0, 0.0));
    for sx in [-1.0, 1.0] {
        let sd = rr * v(sx * 1.0, 0.0, 0.0);
        // lip line: where the upper jaw overhangs the lower
        let ys = linspace(-4.55, 0.9, 16).collect::<Vec<_>>();
        let mut lip = Vec::new();
        for y in ys.iter().copied() {
            let z = -0.5 + 0.18 * ((y + 0.4) / 1.3).max(0.0).powf(1.5); // rises a little toward the jaw hinge
            if let Some(q) = f.surface_point(pp(v(0.0, y, z)), sd, 3.0) {
                lip.push((y, q));
            }
        }
        for ((_, a), (_, b)) in lip.windows(2).map(|w| (w[0], w[1])) {
            f.sub(Cone(a + sd * 0.05, b + sd * 0.05, cfg.pick(0.1, 0.13), cfg.pick(0.1, 0.13)), 0.04);
        }
        let ly = lip.iter().map(|l| l.0).collect::<Vec<_>>();
        let lp = [0, 1, 2].map(|k| lip.iter().map(|l| l.1[k]).collect::<Vec<_>>());
        let at = |y: f64| V3([0, 1, 2].map(|k| interp(y, &ly, &lp[k])));
        // labial scales: short vertical grooves above the lip (resin only)
        if !cfg.fdm {
            for y in arange(-4.2, 0.0, 0.5).collect::<Vec<_>>() {
                let q = at(y);
                f.sub(Cone(q + up * 0.12 + sd * 0.02, q + up * 0.5 - sd * 0.06, 0.06, 0.06), 0.02);
            }
        }
        // teeth: upper row hanging over the lower jaw, lower row interlocking up outside the lip
        let n_up = cfg.choose(8, 4);
        for (j, y) in linspace(-4.35, -0.65, n_up).enumerate() {
            let q = at(y);
            let ln = (if [1, 4].contains(&j) { 0.78 } else { 0.56 }) * cfg.pick(1.0, 1.1);
            f.add(Cone(q + up * 0.12 - sd * 0.1, q - up * ln + sd * 0.2 + fw * 0.04, cfg.r_feature(0.16), cfg.tip(0.07)), 0.04);
        }
        let lo_y = linspace(-4.35, -0.65, n_up).collect::<Vec<_>>();
        let lower = if cfg.fdm { vec![-3.85, -2.3, -1.2] } else { lo_y.windows(2).map(|w| (w[0] + w[1]) / 2.0).collect() };
        for (j, y) in lower.into_iter().enumerate() {
            let q = at(y);
            let ln = (if j == 0 { 0.7 } else { 0.45 }) * cfg.pick(1.0, 1.2); // the big fourth tooth sits in a notch
            f.add(Cone(q - up * 0.18 + sd * 0.02, q + up * ln + sd * 0.16, cfg.r_feature(0.16), cfg.tip(0.07)), 0.04);
        }
        // nostrils on raised bosses at the tip of the snout
        let q = f.surface_point(pp(v(sx * 0.36, -4.3, -0.1)), up, 2.5);
        if let Some(q) = q {
            f.add(Ellipsoid(q - up * 0.05, v(0.3, 0.42, 0.24), rr), 0.12);
            f.sub(Sphere(q + up * 0.16 - fw * 0.04, cfg.pick(0.15, 0.24)), 0.05);
        }
        // eye under a raised supraorbital ridge
        let ne = (rr * v(sx * 1.0, -0.3, 0.45)).unit();
        let q = f.surface_point(pp(v(sx * 0.3, -0.85, 0.45)), ne, 3.0);
        if let Some(q) = q {
            f.add(Ellipsoid(q + up * 0.5 - ne * 0.1 - fw * 0.05, v(0.5, 0.34, 1.05), basis(fw, up)), 0.18); // bony brow ridge
            // boss behind the eye
            f.add(Ellipsoid(q + up * 0.6 - ne * 0.25 - fw * 0.55, v(0.26, 0.22, 0.36), basis(fw, up)), 0.12);
            f.sub(Sphere(q + ne * 0.1, 0.48), 0.08); // socket
            let ec = q - ne * 0.2;
            f.add(Sphere(ec, cfg.pick(0.42, 0.46)), 0.03); // eyeball
            if !cfg.fdm {
                f.add(Ellipsoid(ec + up * 0.3 + ne * 0.12, v(0.26, 0.24, 0.48), basis(fw, up)), 0.08); // upper lid
                f.add(Ellipsoid(ec - up * 0.32 + ne * 0.1, v(0.22, 0.2, 0.42), basis(fw, up)), 0.08); // lower lid
                f.sub(Cone(ec + ne * 0.42 + up * 0.28, ec + ne * 0.42 - up * 0.28, 0.05, 0.05), 0.02); // slit pupil
            }
        }
        // tympanum: a round, rimmed eardrum behind the eye above the jaw hinge
        let nt = (rr * v(sx * 1.0, 0.25, 0.1)).unit();
        if let Some(q) = f.surface_point(pp(v(sx * 0.4, 1.3, 0.05)), nt, 3.0) {
            let mt = basis(nt, up);
            f.add(Ellipsoid(q - nt * 0.12, v(0.7, 0.64, 0.26), mt), 0.12); // rim
            f.sub(Ellipsoid(q + nt * 0.24, v(0.5, 0.46, 0.32), mt), 0.05); // drum
            f.add(Ellipsoid(q + up * 0.62 - nt * 0.05, v(0.3, 0.75, 0.22), basis(nt, fw)), 0.15); // squamosal ridge above
        }
    }
    // cranial table: raised bony rims along its edges, with a few bosses behind
    for sx in [-1.0, 1.0] {
        let a = f.surface_point(pp(v(sx * 0.85, -0.3, 0.3)), up, 3.0);
        let b = f.surface_point(pp(v(sx * 1.05, 1.35, 0.3)), up, 3.0);
        if let (Some(a), Some(b), false) = (a, b, cfg.fdm) {
            f.add(Cone(a - up * 0.08, b - up * 0.05, cfg.r_feature(0.24), cfg.r_feature(0.3)), 0.15);
        }
        for y in [1.6, 2.15] {
            if let Some(q) = f.surface_point(pp(v(sx * 0.45, y, 0.2)), (up + rr * v(sx * 0.3, 0.3, 0.0)).unit(), 3.0) {
                f.add(Ellipsoid(q - up * 0.05, v(0.32, 0.4, 0.2), basis(up, fw)), 0.1);
                if !cfg.fdm {
                    f.add(Ellipsoid(q + up * 0.08, v(cfg.r_feature(0.12), 0.32, 0.12), basis(up, fw)), 0.06);
                }
            }
        }
    }
    // a low median ridge down the snout and small knobs on the skull table
    let (a, b) = (f.surface_point(pp(v(0.0, -0.6, 0.0)), up, 3.0), f.surface_point(pp(v(0.0, -3.6, 0.0)), up, 3.0));
    if let (Some(a), Some(b)) = (a, b) {
        f.add(Cone(a - up * 0.12, b - up * 0.12, cfg.r_feature(0.3), cfg.r_feature(0.25)), 0.25);
    }
}
