//! Elemental features for the genasi and the Lorwyn elemental kin (#1320).
use crate::Cfg;
use crate::geom::{V3, v};
use crate::heroes::core::Hero;
use crate::kits::wizard::Crystal;
use crate::kits::{biped, townsfolk};
use crate::rng::Rng;
use crate::sdf::{Field, Local};
use std::f64::consts::PI;

pub fn crystal_cluster(f: &mut Field, c: V3, up: V3, s: f64, n: usize, seed: u64) {
    let mut rng = Rng::new(seed);
    for _j in 0..n {
        let d = (up + rng.normal3(0.0, 0.35)).unit();
        let l = (0.8 + 0.7 * rng.unit()) * s;
        f.add(Crystal::new(c + d * 0.2 * s, d, (0.42 * s).max(0.4), (l * 0.7, l), 35.0, rng.uniform(0.0, 60.0)), 0.04);
    }
}

pub fn crack_texture(cfg: &Cfg, f: &mut Field, _hero: &Hero, on: impl Fn(V3) -> bool + Sync, seed: u64, amp: f64, cell: f64) {
    if !cfg.fdm {
        townsfolk::texture(f, on, amp, cell, seed, v(1.0, 1.0, 1.0), 0.3);
    }
}

pub fn head_zone(hero: &Hero, r: f64) -> impl Fn(V3) -> bool + Sync + use<> {
    let (cc, rh, hs) = (hero.j.head, hero.rh, hero.hs);
    move |x: V3| {
        let ql = rh.inv(x - cc) / hs;
        (ql - v(0.0, 0.2, 0.1)).len() < r
    }
}

/// Hair of flame: twisting, tapering tongues rising from the scalp, tallest at the crown.
pub fn flame_crown(cfg: &Cfg, f: &mut Field, hero: &Hero, p: Local, n: usize, height: f64, seed: u64, spread: f64) {
    let (hs, rh) = (hero.hs, hero.rh);
    let mut rng = Rng::new(seed);
    for i in 0..n {
        let a = -PI * 0.85 + 1.7 * PI * i as f64 / (n as f64 - 1.0);
        let e = 0.55 + 0.35 * rng.unit();
        let loc = v(1.7 * a.sin() * e.cos() * spread, 0.3 + 1.9 * a.cos() * e.cos() * 0.7, 0.4 + 1.9 * e.sin());
        let root = p.p(loc);
        let hgt = height * (0.6 + 0.4 * (a * 0.5).cos()) * (0.8 + 0.4 * rng.unit());
        let up = rh * v(a.sin() * 0.25, 0.25 + 0.2 * a.cos(), 1.0).unit();
        let sw = rh * v(a.cos(), -a.sin(), 0.0) * 0.35;
        let pts = vec![
            root - up * 0.3 * hs,
            root + up * hgt * 0.35 * hs + sw * hs * 0.3,
            root + up * hgt * 0.7 * hs - sw * hs * 0.2,
            root + up * hgt * hs + sw * hs * 0.25,
        ];
        biped::tube(
            f,
            &pts,
            &[0.55 * hs, 0.42 * hs, cfg.r_feature(0.24 * hs).max(0.32), cfg.r_feature(0.1).max(0.3)],
            0.15,
            false,
        );
    }
}
