//! Ice-Fishing Shelter (1x1). Piece: base.
use crate::geom::v;
use crate::kits::arctic_village::{H, TW, drift, lying_fish};
use crate::kits::village::{bevel_plate, bx, cone, cyl, diff, rod, sphere, union};
use crate::kits::village_terrain::SNOW;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// fishing hole centre
const HC: [f64; 2] = [-1.2, -4.2];
/// hole radius
const HR: f64 = 3.0;
/// windbreak arc centre and radius
const WC: [f64; 2] = [0.0, -1.5];
/// windbreak arc centre and radius
const WR: f64 = 9.8;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 196;
    let mut rng = Rng::new(seed);
    let mut parts = vec![ice_plate(cfg, &mut rng), hole_rim(cfg, &mut rng), windbreak(cfg), stool(cfg, 4.4, 2.0), jig_rig(cfg)];
    // snow patches on the ice, out of the shelter's lee
    for [x, y, a, b, yaw] in [[-9.5, -9.5, 2.6, 1.5, 30.0], [9.2, -10.2, 2.2, 1.3, -20.0], [-10.4, -2.5, 1.6, 1.2, 80.0]] {
        parts.push(drift(cfg, x, y, SNOW - 0.1, a, b, cfg.pick(0.7, 1.1), yaw));
    }
    for [x, y, yaw, l] in [[-6.0, -0.4, 35.0, 5.6], [-4.8, 2.3, -150.0, 5.0], [-6.6, -3.4, 95.0, 4.6]] {
        parts.push(lying_fish(cfg, x, y, SNOW - 0.05, yaw, l));
    }
    Ok(Built { pieces: vec![("base", &union(&parts) ^ &bx(-H, H, -H, H, 0.0, 200.0))], info: Vec::new() })
}

fn ice_plate(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let plate = bevel_plate(-H, H, -H, H, SNOW, 0.6);
    let dep = cfg.pick(1.2, 0.9);
    let mut cuts = vec![cyl(HC[0], HC[1], SNOW - dep, HR, dep + 1.0, cfg.seg(48))];
    if !cfg.fdm {
        let cr = 0.25;
        for [x0, y0, a0] in [[-9.0_f64, -9.0, 20.0_f64], [5.0, -10.5, 120.0], [-10.5, 2.0, -40.0], [8.5, -4.0, 200.0]] {
            let mut p = [x0, y0];
            let mut a = a0;
            for _ in 0..3 {
                a += rng.uniform(-35.0, 35.0);
                let len = rng.uniform(2.0, 3.5);
                let q = [p[0] + len * a.to_radians().cos(), p[1] + len * a.to_radians().sin()];
                if q[0].abs().max(q[1].abs()) > H - 1.2 || (q[0] - HC[0]).hypot(q[1] - HC[1]) < HR + 1.5 {
                    break;
                }
                cuts.push(rod(v(p[0], p[1], SNOW), v(q[0], q[1], SNOW), cr, cfg.seg(8)));
                cuts.push(sphere(cr, cfg.seg(8)).translate(q[0], q[1], SNOW));
                p = q;
            }
        }
    }
    diff(&plate, &cuts)
}

/// Slush rim and chopped ice chunks round the fishing hole.
fn hole_rim(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let rw = cfg.pick(0.7, 1.0);
    let ring = &cyl(HC[0], HC[1], SNOW - 0.2, HR + rw, 0.2 + cfg.pick(0.5, 0.7), cfg.seg(48))
        - &cyl(HC[0], HC[1], SNOW - 2.0, HR, 4.0, cfg.seg(48));
    let mut parts = vec![ring];
    for k in 0..9 {
        let a = 2.0 * PI * (k as f64 + rng.uniform(-0.25, 0.25)) / 9.0;
        if (a.to_degrees() - 45.0).abs() < 25.0 {
            // leave the line side clear
            continue;
        }
        let rr = HR + rw + rng.uniform(0.4, 0.9);
        let sz = rng.uniform(0.7, 1.1);
        let ch = bx(-sz, sz, -sz * 0.8, sz * 0.8, 0.0, sz * 1.1).rotate(0.0, 0.0, rng.uniform(0.0, 90.0)).rotate(
            rng.uniform(-12.0, 12.0),
            0.0,
            0.0,
        );
        parts.push(ch.translate(HC[0] + rr * a.cos(), HC[1] + rr * a.sin(), SNOW - 0.3));
    }
    union(&parts)
}

fn windbreak(cfg: &Cfg) -> Manifold {
    let [cx, cy] = WC;
    let mut parts = Vec::new();
    let (bl, bt, bh) = (4.2, TW, 2.2);
    let pitch = 4.0 / WR;
    for k in 0..4 {
        let z0 = SNOW - 0.2 + k as f64 * 2.0;
        let (a0, a1) = (15.0 + 9.0 * k as f64, 165.0 - 9.0 * k as f64);
        let n = ((a1 - a0).to_radians() / pitch) as i64;
        let off = 0.5 * (k % 2) as f64;
        for j in 0..n + 1 {
            let a = a0.to_radians() + pitch * (j as f64 + off);
            if a.to_degrees() > a1 + 0.1 {
                continue;
            }
            let (x, y) = (cx + WR * a.cos(), cy + WR * a.sin());
            let b = bx(-bl / 2.0, bl / 2.0, -bt / 2.0, bt / 2.0, z0, z0 + bh)
                .rotate(0.0, 0.0, a.to_degrees() + 90.0)
                .translate(x, y, 0.0);
            parts.push(b);
            if k == 3 || a.to_degrees() < a0 + 6.0 || a.to_degrees() > a1 - 6.0 {
                parts.push(drift(cfg, x, y, z0 + bh - 0.1, 1.9, 1.0, cfg.pick(0.5, 0.6), a.to_degrees() + 90.0));
            }
        }
    }
    // windward drifts banked against the outside of the arc
    for [ad, a_, h] in [[52.0_f64, 3.8, 1.8], [90.0, 4.6, 2.4], [126.0, 3.8, 2.0]] {
        let a = ad.to_radians();
        let (x, y) = (cx + (WR + 1.2) * a.cos(), cy + (WR + 1.2) * a.sin());
        parts.push(drift(cfg, x, y, SNOW - 0.1, a_, 2.2, h, ad + 90.0));
    }
    union(&parts)
}

fn stool(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let zt = SNOW + 5.0;
    let st = cfg.pick(0.9, 1.1);
    let seat = cyl(x, y, zt - st, 2.4, st, cfg.seg(32));
    // 45-degree underside
    let cone_ = cone(x, y, zt - st - 1.4, 1.0, 2.4, 1.41, cfg.seg(32));
    let lr = cfg.r_haft(0.45);
    let mut legs = Vec::new();
    for k in 0..3 {
        let a = (90.0 + 120.0 * k as f64).to_radians();
        legs.push(rod(
            v(x + 0.6 * a.cos(), y + 0.6 * a.sin(), zt - st - 1.2),
            v(x + 2.1 * a.cos(), y + 2.1 * a.sin(), SNOW - 0.2),
            lr,
            cfg.seg(12),
        ));
    }
    union(&[vec![seat, cone_], legs].concat())
}

/// Jigging stick resting on a forked prop, line down into the hole.
fn jig_rig(cfg: &Cfg) -> Manifold {
    let butt = v(3.2, -0.6, SNOW + 0.45);
    let tip = v(HC[0] + 0.3, HC[1] + 0.3, SNOW + 6.6);
    let sr = cfg.r_haft(0.5);
    let mut parts = vec![rod(butt, tip, sr, cfg.seg(12))];
    let pp = butt + (tip - butt) * 0.55;
    let prop_r = cfg.r_haft(0.5);
    parts.push(rod(v(pp[0], pp[1], SNOW - 0.2), v(pp[0], pp[1], pp[2] - 0.6), prop_r, cfg.seg(12)));
    for s in [-1.0, 1.0] {
        parts.push(rod(
            v(pp[0], pp[1], pp[2] - 0.8),
            v(pp[0] + s * 0.9, pp[1] + s * 0.9, pp[2] + 0.9),
            cfg.pick(0.4, 0.5),
            cfg.seg(10),
        ));
    }
    let lr = cfg.pick(0.35, 0.5);
    let dep = cfg.pick(1.2, 0.9);
    parts.push(rod(v(tip[0], tip[1], tip[2]), v(tip[0], tip[1], SNOW - dep - 0.05), lr, cfg.seg(10)));
    parts.push(sphere(cfg.pick(0.55, 0.65), cfg.seg(12)).translate(tip[0], tip[1], tip[2]));
    union(&parts)
}
