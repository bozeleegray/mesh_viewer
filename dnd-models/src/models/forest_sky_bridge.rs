//! Sky Bridge (3x1). One piece: bridge.
use crate::geom::{linspace, v};
use crate::kits::forest::tree_lantern;
use crate::kits::village::{arange, bx, chain, cone, diff, minmax, rod, sphere, union, G};
use crate::kits::village_organic::leaf_spray;
use crate::kits::village_props::{pin_r, walks_rope, PIN_H};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// connector pins on the bridge, from the bridge center
const BX_PIN: f64 = 34.5;
/// connector pin offset either side of the bridge axis
const PIN_OFF: f64 = 6.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(318);
    // plate outer ends
    let xe = 1.5 * G - 0.15;
    // plate inner ends = span ends
    let xi = 29.5;
    // plate thickness
    let tpl = 1.6;
    let hw = 9.5;
    let (mut plates, mut pins) = (Vec::new(), Vec::new());
    let pr = pin_r(cfg);
    for sx in [-1.0, 1.0] {
        let [x0, x1] = minmax(sx * xi, sx * xe);
        let pl = bx(x0, x1, -hw, hw, 0.0, tpl);
        let cuts = arange(x0 + 2.8, x1 - 1.0, 2.8)
            .into_iter()
            .map(|v_| bx(v_ - 0.17, v_ + 0.17, -hw - 1.0, hw + 1.0, tpl - 0.3, tpl + 1.0))
            .collect::<Vec<_>>();
        plates.push(diff(&pl, &cuts));
        for sy in [-1.0, 1.0] {
            pins.push(cone(sx * BX_PIN, sy * PIN_OFF, -PIN_H, pr - 0.25, pr, PIN_H + 0.1, cfg.seg(24)));
        }
    }
    // span: planks sagging 4 mm on two vine foot ropes
    let s = 4.0;
    let tp = cfg.pick(1.2, 1.3);
    let zt = |x: f64| -> f64 { tpl - s * (1.0 - (x / xi).powi(2)) };
    let mut planks: Vec<Manifold> = Vec::new();
    for x in arange(-xi + 1.35, xi - 1.0, 2.75) {
        let x = x;
        let slope = 2.0 * s * x / xi.powi(2);
        let hl = 6.7 + rng.uniform(-0.2, 0.2);
        let dy = rng.uniform(-0.1, 0.1);
        let pl = bx(-1.15, 1.15, -hl + dy, hl + dy, -tp, 0.0).rotate(0.0, -slope.atan().to_degrees(), rng.uniform(-3.0, 3.0));
        planks.push(pl.translate(x, 0.0, zt(x)));
    }
    let rf = cfg.r_haft(0.6);
    let yf = 6.7;
    let zf = |x: f64| -> f64 { zt(x) - tp - rf + 0.3 };
    let xs = linspace(-xi - 0.5, xi + 0.5, 27).collect::<Vec<_>>();
    let mut foot: Vec<Manifold> = Vec::new();
    for sy in [-1.0, 1.0] {
        let pts = xs.iter().copied().map(|x| v(x, sy * yf, zf(x.max(-xi).min(xi)))).collect::<Vec<_>>();
        foot.push(chain(&pts, &[rf], cfg.seg(12)));
    }
    // end posts: living-wood poles with knob tops and vine lashings
    let yp = 8.4;
    let xp = 31.6;
    let z_h = tpl + 11.0;
    let mut posts: Vec<Manifold> = Vec::new();
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let (x, y) = (sx * xp, sy * yp);
            posts.push(cone(x, y, tpl - 0.3, 1.35, 1.0, z_h + 1.6 - tpl, cfg.seg(20)));
            posts.push(sphere(1.3, cfg.seg(16)).scale(1.0, 1.0, 0.8).translate(x, y, z_h + 1.6));
            posts.push(sphere(1.0, cfg.seg(16)).scale(2.0, 2.0, 0.9).translate(x, y, tpl));
        }
    }
    // vine handrails: a sagging main vine, a thinner strand twisting round it, leaf pairs
    let sh = 3.0;
    let rh = cfg.r_haft(0.6);
    let zh = |x: f64| -> f64 { z_h - sh * (1.0 - (x / xp).powi(2)) };
    let mut rails: Vec<Manifold> = Vec::new();
    for sy in [-1.0, 1.0] {
        rails.push(walks_rope(cfg, [-xp, sy * yp, z_h], [xp, sy * yp, z_h], sh, rh, 2.5));
        let tw = linspace(-xp + 1.0, xp - 1.0, 60)
            .map(|x| v(x, sy * yp + 0.75 * (x * 0.9).cos(), zh(x) + 0.75 * (x * 0.9).sin()))
            .collect::<Vec<_>>();
        rails.push(chain(&tw, &[cfg.r_haft(0.55)], cfg.seg(10)));
        for x in arange(-xp + 5.0, xp - 4.0, 5.5) {
            let x = x + rng.uniform(-0.8, 0.8);
            rails.push(leaf_spray(cfg, v(x, sy * yp, zh(x) + 0.4), 90.0 * sy, &mut rng, 2, 1.5));
        }
    }
    let rs = cfg.r_haft(0.55);
    let susp = {
        let mut list = Vec::new();
        for x in arange(-24.0, 24.1, 6.0) {
            for sy in [-1.0, 1.0] {
                list.push(rod(v(x, sy * yp, zh(x)), v(x, sy * (yf + rf + 0.2), zf(x)), rs, cfg.seg(10)));
            }
        }
        list
    };
    // lanterns on brackets off the outer sides of the four end posts
    let mut lan: Vec<Manifold> = Vec::new();
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let (x, y) = (sx * xp, sy * yp);
            let yl = sy * 11.0;
            lan.push(rod(v(x, y, z_h + 0.6), v(x, yl, z_h + 0.6), cfg.r_haft(0.5), cfg.seg(12)));
            lan.push(tree_lantern(cfg, x, yl, z_h + 0.6));
        }
    }
    let (hx, hy) = (1.5 * G - 0.05, G / 2.0 - 0.05);
    let bridge = &union(&[plates, pins, planks, foot, posts, rails, susp, lan].concat()) ^ &bx(-hx, hx, -hy, hy, -20.0, 100.0);
    Ok(Built { pieces: vec![("bridge", bridge)], info: Vec::new() })
}
