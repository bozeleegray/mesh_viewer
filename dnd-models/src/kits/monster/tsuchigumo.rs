//! Parts of `detailed/tsuchigumo.py` that other figures use.
use crate::geom::{modulo, V3};
use crate::kits::monster::loft;
use crate::kits::monster::mushhushshu::Swept;
use crate::kits::monster::num::smoothstep;
use crate::sdf::Prim;
use crate::Cfg;
use std::f64::consts::PI;

/// `loft.cord`, never thinner than 1.1 mm on FDM.
pub fn cord(cfg: &Cfg, pts: &[V3], rs: &[f64]) -> loft::Loft {
    loft::cord(pts, &rs.iter().copied().map(|r| cfg.pick(r, r.max(0.55))).collect::<Vec<_>>())
}

/// Relief 0..1 of one tier of pointed locks per unit of p, n_round locks to the circumference, points toward
/// +p; `gap` (0..1) is the part of the tier left bare between the points and the next roots: the stripe.
pub fn fur_tiers(cfg: &Cfg, p: f64, th: f64, n_round: f64, gap: f64) -> f64 {
    let k = p.floor();
    let x = p - k;
    let q = n_round * th / (2.0 * PI) + 0.5 * modulo(k, 2.0);
    let cell = q.round_ties_even();
    let vv = q - cell + 0.2 * x * (cell * 2.7 + k * 1.9).sin(); // locks lean a little to either side
    let y = vv.abs();
    let end = (1.0 - gap) * (1.0 - 0.4 * (y / 0.5).clamp(0.0, 1.0).powf(1.2)) * (0.92 + 0.08 * (cell * 4.3 + k).sin());
    let u = x / end.max(0.05);
    let strands = cfg.pick(0.1, 0.0) * (vv * 6.0 * PI).cos();
    let h = (0.12 + 0.88 * u.clamp(0.0, 1.0)) * (1.0 - 0.55 * (y / 0.5).clamp(0.0, 1.1).powf(1.6) + strands);
    h * smoothstep(0.0, cfg.pick(0.2, 0.3), 1.08 - u)
}

/// Coordinate of the tier and bare part of it, from the length along the line (mm) and the angle from the back.
pub type Tiers = fn(f64, f64) -> (f64, f64);

/// Swept form in tiers of fur with smooth stripes between them.
pub struct Furred {
    pub form: Swept,
    cfg: Cfg,
    n_round: f64,
    amp: f64,
    tiers: Tiers,
}

impl Furred {
    pub fn new(cfg: &Cfg, rows: &[[f64; 6]], dorsal: V3, n_round: f64, amp: f64, tiers: Tiers) -> Furred {
        Furred { form: Swept::new(rows, Some(dorsal)), cfg: *cfg, n_round, amp, tiers }
    }
}

impl Prim for Furred {
    fn bbox(&self) -> (V3, V3) {
        self.form.bbox()
    }
    fn at(&self, p: V3) -> f64 {
        let (d, j, th) = self.form.coords(p);
        if d.abs() >= 1.2 {
            return d;
        }
        let s = self.form.len[j] + (p - self.form.c[j]).dot(self.form.t[j]);
        let (q, gap) = (self.tiers)(s, th);
        d - self.amp * fur_tiers(&self.cfg, q, th, self.n_round, gap)
    }
    fn pad(&self) -> f64 {
        self.amp
    }
}
