//! Jörmungandr, Large, 50 mm base: the World Serpent of Norse mythology, which lies in the ocean encircling the
//! world, biting its own tail. Its great coils rise and dive through a heaving sea round the whole base, and its
//! horned head rears out of the water to clamp its jaws on the tip of its own tail, venom dripping from the fangs.
//!
//! Built here:
//! - Body: one seamless spline tube, once round the base, thickening from the tail tip to the neck, rising in four
//!   humps and diving between them; the neck rears at the front right and curves over so the head, seen in profile
//!   from the front, takes the lifted tail tip into its jaws.
//! - Head, horns, teeth and scale texture from the Young Dragon (`young_dragon.py`); a low fin crest on the neck
//!   and humps.
//! - Venom: three teardrops hanging from the upper fangs, one on a strand.
//! - Sea: a heaving surface over the whole base with wave and foam crests and foam rings where the coils break it,
//!   after the Bakunawa (`bakunawa.py`).
//!
//! Base (rocky): the swapped-in 50 mm ground, under the sea.
//!
//! Folklore creature (no SRD statistics).
//!
//! Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{interp, rot, v, UP, V3};
use crate::kits::common::{arange, arclen, gradient, tube_chunks};
use crate::kits::dragon::{self, Trunk};
use crate::kits::limbs::FlatCone;
use crate::kits::sea::sea;
use crate::kits::undead::spline;
use crate::rng::Rng;
use crate::sdf::{add, Cone, Field, Sphere};
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    const SEED: u64 = 2083;
    let dd = DIAM;
    let (_, hh, r_top) = base_dims(dd);
    let mut rng = Rng::new(SEED);
    let rf = |r| cfg.r_feature(r);
    let w = hh + 1.4; // sea level
    let h = cfg.vox(cfg.pick(0.11, 0.12));
    // head: seen in profile from the front, jaws toward -X
    let (hc, hr) = (v(2.6, -15.0, w + 17.0), rot(20.0, 0.0, -76.0));
    let qq = |q: V3| hc + hr * q;
    let dragon::Skull { body: hb, det, marks: info } = dragon::head(cfg, hc, hr, 33.0);
    // the one body tube, ordered from the neck end back to the tail tip in the mouth
    let mut ctrl = vec![qq(v(0.0, 1.6, -0.4)), qq(v(0.0, 4.6, -0.2))];
    ctrl.extend([v(10.4, -13.6, w + 16.4), v(12.8, -11.4, w + 10.0), v(13.4, -9.4, w + 2.5)]);
    let ring = |a: f64, rad: f64, z: f64| {
        let a = a.to_radians();
        v(rad * a.cos(), rad * a.sin(), w + z)
    };
    ctrl.push(ring(-30.0, 16.2, -2.6));
    // four humps round the ring, diving between them
    for a in [2.0, 58.0, 112.0, 164.0] {
        ctrl.extend([ring(a - 14.0, 16.3, 1.4), ring(a, 16.3, 5.6), ring(a + 14.0, 16.3, 1.4), ring(a + 28.0, 16.0, -2.6)]);
    }
    ctrl.pop();
    ctrl.extend([
        ring(-165.0, 16.2, -2.4),
        ring(-138.0, 16.4, -0.4),
        v(-9.6, -14.6, w + 4.2),
        qq(v(0.0, -8.8, -4.2)),
        qq(v(0.0, -6.0, -2.9)),
        qq(v(0.0, -3.6, -2.45)),
        qq(v(0.0, -1.2, -2.0)),
    ]);
    let pp = spline(&ctrl, 9);
    let s = arclen(&pp);
    let mut tt = gradient(&pp);
    tt.iter_mut().for_each(|t| *t = t.unit());
    let l = s[s.len() - 1];
    let r = s
        .iter()
        .map(|q| interp(l - q, &[0.0, 9.0, 28.0, 65.0, l - 18.0, l - 4.0, l], &[0.8, 1.1, 1.65, 2.1, 2.6, 2.4, 2.1]))
        .collect::<Vec<_>>();
    let r = r.iter().map(|q: &f64| q.max(cfg.r_haft(0.5))).collect::<Vec<_>>();
    let mut dors = Vec::new();
    for (&t, &sv) in tt.iter().zip(&s) {
        let hint = if sv < 24.0 { v(0.7, -0.1, 0.7).unit() } else { UP };
        dors.push((hint - t * hint.dot(t)).unit());
    }
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.8), v(r_top, r_top, hh + 26.0), h);
    f.apply_ops(&hb); // head first: its gape cut must not cut the tail
    f.apply_ops(&tube_chunks(&pp, &r, 20, true).into_iter().map(|tb| add(tb, 0.15)).collect::<Vec<_>>());
    let body = Trunk { p: &pp, r: &r, s: &s, t: &tt, back: &dors };
    dragon::scale_pass(&mut f, &body, &[(info.mouth.0, info.mouth.1, 1.0)], 0.6, SEED);
    det.iter().for_each(|o| f.apply_op(o));
    dragon::eyes(&mut f, &info);
    // low fin crest along the neck and the humps' backs
    let t_fin = cfg.pick(0.7, 1.1);
    for sv in arange(2.5, l - 14.0, 1.35) {
        let i = (s.partition_point(|q| *q < sv) as f64) as usize;
        let (p, t, d, rr) = (pp[i], tt[i], dors[i], r[i]);
        if p[2] < w + 0.6 {
            continue;
        }
        let lf = 0.5 + 0.45 * rr;
        let base = p + d * (rr - 0.35);
        f.add(FlatCone::new(base, base + d * lf + t * lf * 0.7, 0.3 * lf + 0.3, rf(0.15), t_fin, t).rounded(0.3 * t_fin), 0.2);
    }
    // venom: teardrops hanging from the upper fangs
    for (sx, i, strand) in [(1.0, 1.0, 2.0), (1.0, 3.0, 0.5), (-1.0, 1.0, 0.8)] {
        let u = i / (cfg.pick(7.0, 5.0) - 1.0);
        let (x, y) = (sx * (0.95 + 0.45 * u), -6.3 + 4.9 * u);
        let ln = if i == 1.0 { 0.95 } else { 0.6 - 0.15 * u };
        let tip = qq(v(x * 0.97, y - 0.06, -0.95 - ln * 0.8));
        let out = hr * v(sx * 0.45, 0.0, 0.0);
        let a = tip + out - v(0.0, 0.0, 0.5);
        let b = a - v(0.0, 0.0, strand);
        f.add(Cone(tip, a, rf(0.3), rf(0.3)), 0.1);
        f.add(Cone(a, b, rf(0.3), rf(0.25)), 0.1);
        let c = b - v(0.0, 0.0, 0.55);
        f.add(Sphere(c, cfg.pick(0.45, 0.6)), 0.1);
        f.add(Cone(b + v(0.0, 0.0, 0.15), c, rf(0.2), 0.4), 0.15);
    }
    f.map(|p, d| d.max(hh - 0.6 - p[2]));
    let top = f.surface_point(info.top, UP, 4.0);
    let head_top = top.map_or(0.0, |top| top[2] - hh);
    let m = f.to_solid()?;
    let sea = sea(cfg, hh, r_top, w, SEED, &mut rng, &[(&pp, &r)], 22);
    let base = textured_base(dd, Style::Rocky, SEED, cfg)?;
    Ok(Built { info: vec![("head_top", head_top)], ..Manifold::batch_union(&[base, sea.to_solid()?, m]).into() })
}
