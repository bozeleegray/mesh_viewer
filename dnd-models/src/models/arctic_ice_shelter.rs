//! `arctic_ice_shelter` (1x1): a polar bear has taken over the fishing. It sits on the fisherman's stool in the lee of the
//! snow-block windbreak, both paws on his stick, and has eyes only for the line. Beside it a seal has broken through the ice
//! and makes off with the best fish of the catch. The fisherman peeks over the wall. His ice chisel and his bait box lie
//! where he dropped them. One piece: "base".
use crate::geom::{V3, rot, v};
use crate::kits::arctic_village::{H, TW, drift, lying_fish};
use crate::kits::place::Local;
use crate::kits::village::{bevel_plate, bx, cone, cyl, diff, hull, rod, solid, sphere, union};
use crate::kits::village_terrain::SNOW;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Displace, Field, Op, Ring, add, sub};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;
use std::sync::Arc;

/// fishing hole centre
const HC: [f64; 2] = [-1.2, -4.2];
/// hole radius
const HR: f64 = 3.0;
/// hole of the seal: centre and radius
const SC: [f64; 2] = [-8.2, -7.4];
const SR: f64 = 2.5;
/// windbreak arc centre and radius
const WC: [f64; 2] = [0.0, -1.5];
/// windbreak arc centre and radius
const WR: f64 = 9.8;
/// stool under the bear, and the height of its seat over the ice
const STOOL: [f64; 2] = [4.0, 2.0];
const SEAT: f64 = 5.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 196;
    let mut rng = Rng::new(seed);
    let mut parts = vec![
        ice_plate(cfg, &mut rng),
        hole_rim(cfg, &mut rng),
        broken_ice(),
        windbreak(cfg, &mut rng),
        stool(cfg, STOOL[0], STOOL[1]),
        chisel(cfg),
        bait_box(cfg),
    ];
    // snow patches on the ice, out of the shelter's lee
    for [x, y, a, b, yaw] in [[1.6, -10.9, 2.4, 1.1, 8.0], [9.2, -10.2, 2.2, 1.3, -20.0], [-10.4, -2.5, 1.6, 1.2, 80.0]] {
        parts.push(drift(cfg, x, y, SNOW - 0.1, a, b, cfg.pick(0.7, 1.1), yaw));
    }
    // what is left of the catch
    for [x, y, yaw, l] in [[-6.0, -0.4, 35.0, 5.6], [-4.8, 2.3, -150.0, 5.0]] {
        parts.push(lying_fish(cfg, x, y, SNOW - 0.05, yaw, l));
    }
    for ops in [bear(cfg), seal(cfg), fisherman(cfg)] {
        let part = solid(Field::from_ops(&ops, cfg.vox(0.1), 0.6));
        parts.push(&part ^ &bx(-H + 0.2, H - 0.2, -H + 0.2, H - 0.2, 0.4, 40.0));
    }
    Ok(Built { pieces: vec![("base", &union(&parts) ^ &bx(-H, H, -H, H, 0.0, 200.0))], info: Vec::new() })
}

/// Depth of the water under the surface of the ice.
fn water(cfg: &Cfg) -> f64 {
    cfg.pick(1.2, 0.9)
}

fn ice_plate(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let plate = bevel_plate(-H, H, -H, H, SNOW, 0.6);
    let dep = water(cfg);
    let mut cuts = vec![
        cyl(HC[0], HC[1], SNOW - dep, HR, dep + 1.0, cfg.seg(48)),
        // broken from below: a ragged edge
        cyl(SC[0], SC[1], SNOW - dep, SR, dep + 1.0, 11),
    ];
    if !cfg.fdm {
        let cr = 0.25;
        // cracks that run out from the hole of the seal
        for a in [-62.0_f64, 62.0, 100.0, 140.0] {
            let on = |r: f64, a: f64| v(SC[0] + r * a.to_radians().cos(), SC[1] + r * a.to_radians().sin(), SNOW);
            let line = [on(SR - 0.3, a), on(SR + 0.9, a + 9.0), on(SR + 1.7, a - 2.0)];
            cuts.extend(line.windows(2).map(|w| rod(w[0], w[1], cr, cfg.seg(8))));
            cuts.push(sphere(cr, cfg.seg(8)).translate(line[1][0], line[1][1], SNOW));
        }
        for [x0, y0, a0] in [[5.0_f64, -10.5, 120.0_f64], [-10.5, 2.0, -40.0], [8.5, -4.0, 200.0]] {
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

/// Slabs of ice that the seal has pushed up round its hole.
fn broken_ice() -> Manifold {
    let slab = |a: f64, half: f64, tilt: f64| {
        let (s, c) = a.to_radians().sin_cos();
        let r = SR + 0.55;
        hull(&[bx(-half, half * 0.7, -0.75, 0.75, -0.45, 0.45), bx(-half * 0.6, half, -0.45, 0.95, -0.45, 0.45)])
            .rotate(tilt, 0.0, a + 90.0)
            .translate(SC[0] + r * c, SC[1] + r * s, SNOW + 0.35)
    };
    let at = [(38.0, 0.9, 24.0), (80.0, 1.2, 30.0), (120.0, 1.0, 18.0), (163.0, 1.1, 26.0), (293.0, 1.1, 20.0)];
    union(&at.map(|(a, half, tilt)| slab(a, half, tilt)))
}

/// Block of snow with broken edges and, on resin, the marks of the saw; middle of its underside at the origin.
fn block(cfg: &Cfg, l: f64, t: f64, h: f64, slant: f64) -> Manifold {
    let e = 0.3;
    let b = hull(&[
        bx(-l / 2.0, l / 2.0, -t / 2.0 + e, t / 2.0 - e, 0.0, h),
        bx(-l / 2.0 + e, l / 2.0 - e, -t / 2.0, t / 2.0, e, h - e),
    ]);
    if cfg.fdm {
        return b;
    }
    let mut cuts = Vec::new();
    for y in [-t / 2.0 - 0.08, t / 2.0 + 0.08] {
        for x in [-1.05, 0.0, 1.05] {
            let (a, c) = (v(x - slant, y, 0.55), v(x + slant, y, h - 0.55));
            cuts.push(rod(a, c, 0.22, 8));
        }
    }
    diff(&b, &cuts)
}

fn windbreak(cfg: &Cfg, rng: &mut Rng) -> Manifold {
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
            let b = block(cfg, bl, bt, bh, rng.uniform(-0.45, 0.45))
                .translate(0.0, rng.uniform(-0.15, 0.15), z0)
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
    let zt = SNOW + SEAT;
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

/// Ice chisel, dropped on the ice: a pole with an iron blade.
fn chisel(cfg: &Cfg) -> Manifold {
    let r = cfg.r_haft(0.5);
    let (a, b) = (v(4.9, -9.7, SNOW + 0.3), v(9.6, -7.6, SNOW + 0.3));
    let blade = hull(&[bx(-0.1, 0.2, -0.6, 0.6, -0.5, 0.5), bx(1.9, 2.1, -0.95, 0.95, -0.5, cfg.pick(0.1, 0.4))]);
    let turn = (b[1] - a[1]).atan2(b[0] - a[0]).to_degrees();
    let mut parts = vec![rod(a, b, r, cfg.seg(16)), blade.rotate(0.0, 0.0, turn).translate(b[0], b[1], b[2] + 0.1)];
    let d = (b - a).unit();
    parts.push(rod(b - d * 0.9, b + d * 0.3, r + 0.22, cfg.seg(16))); // socket
    parts.push(rod(a, a + d * 0.7, r + 0.22, cfg.seg(16))); // knob
    union(&parts)
}

/// Bait box with three small fish in it, their tails up.
fn bait_box(cfg: &Cfg) -> Manifold {
    let (hx, hy, h) = (1.8, 1.4, 2.3);
    let w = cfg.pick(0.65, 1.0);
    let room = bx(-hx + w, hx - w, -hy + w, hy - w, 1.3, h + 1.0);
    let mut cuts = vec![room];
    if !cfg.fdm {
        // gap between the two boards of each side
        for s in [-1.0, 1.0] {
            cuts.push(bx(-hx - 1.0, hx + 1.0, s * hy - 0.12, s * hy + 0.12, 1.05, 1.27));
            cuts.push(bx(s * hx - 0.12, s * hx + 0.12, -hy - 1.0, hy + 1.0, 1.05, 1.27));
        }
    }
    let mut parts = vec![diff(&bx(-hx, hx, -hy, hy, 0.0, h), &cuts)];
    let r = cfg.pick(0.4, 0.5);
    let ball = |x: f64, y: f64, z: f64, r: f64| sphere(r, cfg.seg(12)).translate(x, y, z);
    for (x, lean) in [(-0.7, -0.45), (0.0, 0.15), (0.7, 0.4)] {
        let top = 3.3 + 0.4 * lean;
        parts.push(hull(&[ball(x, 0.0, 1.5, r + 0.1), ball(x + lean, 0.0, top, r - 0.05)]));
        let fin = [-0.6, 0.6].map(|d| ball(x + lean + 0.3 * lean, d, top + 0.75, r - 0.05));
        parts.push(hull(&[ball(x + lean, 0.0, top, r - 0.05), fin[0].clone(), fin[1].clone()]));
    }
    union(&parts).rotate(0.0, 0.0, 24.0).translate(8.7, -4.1, SNOW - 0.1)
}

// ---------------------------------------------------------------- figures

/// Frame on the ice at (x, y), turned so that the front of a body looks `deg` degrees from -Y toward +X.
fn facing([x, y]: [f64; 2], deg: f64) -> Local {
    Local::new(v(x, y, SNOW), rot(0.0, 0.0, deg), 1.0)
}

/// Relief of a coat whose hair hangs down.
fn hair(cfg: &Cfg, seed: u64, amp: f64) -> impl Fn(V3) -> f64 + Clone + Send + Sync + 'static {
    let n = Arc::new(Noise3::new(1.0, seed));
    let amp = cfg.pick(amp, 0.5 * amp);
    move |p| amp * n.at(v(1.7 * p[0], 1.7 * p[1], 0.45 * p[2]))
}

/// The bear on the stool, elbows on its knees, the stick in both paws, its nose over the line.
fn bear(cfg: &Cfg) -> Vec<Op> {
    // from the stool the hole lies 8.1 mm along the view
    let k = facing(STOOL, -40.0);
    let fur = hair(cfg, 41, 0.2);
    let mut o = vec![
        // rump, wider than the stool; belly; chest; the hump of the shoulders
        add(Displace(k.ell([0.0, 0.1, SEAT + 1.6], [3.05, 2.75, 2.5]), fur.clone(), 0.2), 0.0),
        add(Displace(k.ell([0.0, -0.7, SEAT + 2.9], [2.6, 2.4, 2.6]), fur.clone(), 0.2), 0.8),
        add(Displace(k.ell([0.0, -0.4, 10.2], [2.55, 2.1, 2.3]), fur.clone(), 0.2), 0.8),
        // long neck, stretched forward
        add(Displace(k.cone([0.0, -0.7, 11.0], [0.0, -2.0, 13.0], 1.75, 1.25), fur.clone(), 0.2), 0.7),
    ];
    for s in [-1.0, 1.0] {
        // hind leg over the edge of the stool, the sole on the ice
        o.push(add(Displace(k.cone([1.6 * s, -0.7, 6.3], [2.6 * s, -2.8, 5.6], 1.75, 1.4), fur.clone(), 0.2), 0.4));
        o.push(add(Displace(k.cone([2.6 * s, -2.8, 5.6], [2.65 * s, -3.1, 1.2], 1.35, 1.0), fur.clone(), 0.2), 0.4));
        let f = Local::new(k.p(2.7 * s, -3.6, 0.55), k.r * rot(0.0, 0.0, 14.0 * s), 1.0);
        o.push(add(f.ell([0.0, 0.0, 0.05], [1.1, 1.55, 0.78]), 0.3));
        for x in [-0.68, -0.23, 0.23, 0.68] {
            o.push(add(f.sphere([x, -1.3 + 0.5 * x * x, -0.08], cfg.pick(0.38, 0.45)), 0.05));
        }
    }

    // stick, its butt in the lap and its tip over the hole
    let (butt, tip) = (v(0.0, -2.6, 6.2), v(0.0, -8.0, 8.8));
    let on = |t: f64| (butt + (tip - butt) * t).0;
    let r = cfg.r_haft(0.5);
    o.push(add(k.cone(butt.0, tip.0, r, cfg.r_haft(0.45)), 0.05));
    o.push(add(k.sphere(tip.0, cfg.pick(0.58, 0.65)), 0.05));
    let line = cfg.pick(0.35, 0.5);
    o.push(add(k.cone(tip.0, [0.0, -8.0, -water(cfg) - 0.2], line, line), 0.03));
    // float on the water
    o.push(add(k.ell([0.0, -8.0, 0.15 - water(cfg)], [0.75, 0.75, 0.6]), 0.05));

    // forelegs: the elbows rest on the knees
    for (s, t) in [(-1.0, 0.42), (1.0, 0.15)] {
        let paw = on(t);
        let elbow = [2.75 * s, -2.5, 7.6];
        o.push(add(Displace(k.cone([2.0 * s, -0.7, 10.6], elbow, 1.45, 1.1), fur.clone(), 0.2), 0.4));
        let wrist = [paw[0] + 0.75 * s, paw[1] + 0.35, paw[2] - 0.05];
        o.push(add(Displace(k.cone(elbow, wrist, 1.05, 0.8), fur.clone(), 0.2), 0.25));
        o.push(add(k.ell([paw[0] + 0.3 * s, paw[1], paw[2]], [0.95, 0.85, 0.85]), 0.2));
        // toes closed over the stick
        let toe = cfg.pick(0.32, 0.45);
        let row: &[f64] = cfg.choose(&[-0.55, 0.0, 0.55], &[-0.4, 0.4]);
        for d in row {
            let over = [paw[0] + 0.35 * s, paw[1] + d, paw[2] + 0.75 - 0.48 * d];
            let end = [paw[0] - 0.7 * s, paw[1] + d, paw[2] + 0.2 - 0.48 * d];
            o.push(add(k.cone(over, end, toe, toe), 0.05));
        }
    }

    // head bent over the line: skull, long muzzle, nose, small round ears
    let h = Local::new(k.p(0.0, -2.4, 13.4), k.r * rot(26.0, 0.0, 0.0), 1.0);
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.5, 1.6, 1.3]), 0.4));
    o.push(add(h.cone([0.0, -0.9, -0.2], [0.0, -2.6, -0.45], 1.0, 0.72), 0.3));
    o.push(add(h.ell([0.0, -3.2, -0.2], [0.5, 0.35, 0.38]), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([0.85 * s, -0.55, -0.45], [0.75, 0.85, 0.75]), 0.25)); // cheek
        o.push(add(h.ell([1.15 * s, 0.45, 0.95], [0.55, cfg.pick(0.38, 0.5), 0.6]), 0.1));
        // brow drawn down in concentration, the eye under it
        o.push(add(h.cone([0.35 * s, -1.35, 0.6], [0.95 * s, -0.95, 0.85], 0.24, 0.24), 0.08));
        o.push(add(h.sphere([0.6 * s, -1.35, 0.32], cfg.pick(0.23, 0.3)), 0.02));
        if !cfg.fdm {
            o.push(sub(h.cone([1.15 * s, 0.05, 1.05], [1.15 * s, 0.2, 1.05], 0.25, 0.25), 0.05));
            let mouth = [[0.85 * s, -1.6, -0.8], [0.7 * s, -2.4, -0.82], [0.1 * s, -3.15, -0.78]];
            o.push(sub(h.vine(&mouth, &[0.13; 3]), 0.03));
        }
    }
    // the tip of the tongue in the corner of the mouth
    if !cfg.fdm {
        o.push(add(h.ell([0.5, -2.85, -0.85], [0.34, 0.42, 0.3]), 0.03));
    }
    o
}

/// The seal, up to its chest in the hole that it has broken, with the best fish across its mouth and a straight face.
fn seal(cfg: &Cfg) -> Vec<Op> {
    let k = facing(SC, 20.0);
    let trunk = [[0.0, 0.5, -1.2], [0.0, 0.3, 1.4], [0.0, -0.2, 3.4], [0.0, -0.55, 4.7]];
    let mut o = vec![
        add(k.vine(&trunk, &[1.9, 1.85, 1.45, 1.15]), 0.0),
        add(k.ell([0.0, -0.55, 1.9], [1.45, 1.3, 1.6]), 0.4),
    ];
    let thin = cfg.pick(0.4, 0.55);
    for s in [-1.0, 1.0] {
        // fore flipper on the edge of the ice
        o.push(add(k.cone([1.3 * s, -0.4, 1.3], [2.4 * s, -1.0, 0.45], 0.75, 0.5), 0.25));
        o.push(add(k.ell_r([2.85 * s, -1.2, 0.4], [1.05, 0.72, thin], rot(0.0, 0.0, -20.0 * s)), 0.15));
    }

    let h = Local::new(k.p(0.0, -0.7, 5.3), k.r * rot(4.0, 0.0, 35.0), 1.0);
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.35, 1.45, 1.2]), 0.4));
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([0.4 * s, -1.25, -0.2], [0.6, 0.6, 0.52]), 0.12)); // whisker pad
        o.push(add(h.sphere([0.68 * s, -1.05, 0.42], cfg.pick(0.33, 0.4)), 0.02));
        if !cfg.fdm {
            for (x, z) in [(0.4, -0.1), (0.66, -0.2), (0.45, -0.42)] {
                o.push(sub(h.sphere([x * s, -1.85, z], 0.13), 0.02)); // roots of the whiskers
            }
        }
    }
    o.push(add(h.ell([0.0, -1.75, 0.1], [0.32, 0.25, 0.24]), 0.04));
    o.push(add(h.ell([0.0, -0.95, -0.95], [0.65, 0.75, 0.4]), 0.15)); // lower jaw

    // the fish, its head to the side of the bear
    let c = h.p(0.0, -1.6, -0.85);
    let f = Local::new(c, h.r * rot(0.0, 6.0, 0.0), 1.0);
    o.push(add(f.ell([0.3, 0.0, 0.0], [2.3, 0.6, 0.9]), 0.05));
    o.push(add(f.cone([-1.3, 0.0, 0.0], [-2.3, 0.0, 0.0], 0.55, thin), 0.15));
    for s in [-1.0, 1.0] {
        o.push(add(f.cone([-2.3, 0.0, 0.0], [-3.1, 0.0, 0.75 * s - 0.1], thin, thin), 0.1));
    }
    o.push(add(f.cone([0.5, 0.0, 0.7], [-0.4, 0.0, 0.85], thin, thin), 0.1)); // back fin
    for s in [-1.0, 1.0] {
        o.push(add(f.sphere([1.85, 0.36 * s, 0.2], cfg.pick(0.22, 0.3)), 0.02));
        if !cfg.fdm {
            o.push(sub(f.vine(&[[1.25, 0.58 * s, 0.6], [1.05, 0.64 * s, 0.0], [1.25, 0.58 * s, -0.6]], &[0.13; 3]), 0.02));
        }
    }
    o
}

/// The fisherman behind the wall: hood, eyes and two mittens on the top course.
fn fisherman(cfg: &Cfg) -> Vec<Op> {
    // 2.5 mm behind the middle of the wall, before the block that carries both mittens
    let (s, c) = 122.0_f64.to_radians().sin_cos();
    let r = WR + 2.5;
    let k = facing([WC[0] + r * c, WC[1] + r * s], 32.0);
    let folds = hair(cfg, 77, 0.22);
    let mut o = vec![
        add(Displace(k.disc([0.0, 0.0, -0.3], [0.0, -0.1, 7.0], 2.1, 1.75, 0.5), folds.clone(), 0.25), 0.0),
        add(Displace(k.ell([0.0, -0.2, 7.0], [2.0, 1.6, 1.3]), folds.clone(), 0.25), 0.5),
    ];
    // fur on the hem of the parka, over the drift that he stands in
    let tuft = hair(cfg, 78, 0.35);
    o.push(add(Displace(Ring(k.p(0.0, 0.0, 2.6), k.dir(0.0, 0.0, 1.0), 1.95, 0.5), tuft.clone(), 0.35), 0.1));
    for s in [-1.0, 1.0] {
        o.push(add(Displace(k.cone([1.6 * s, -0.2, 7.0], [1.95 * s, -1.5, 8.7], 0.95, 0.72), folds.clone(), 0.25), 0.25));
        o.push(add(k.ell([1.95 * s, -2.3, 8.55], [0.75, 0.95, 0.6]), 0.12));
        o.push(add(k.ell([1.2 * s, -2.05, 8.5], [0.42, 0.5, 0.45]), 0.08)); // thumb
    }
    // head, the chin behind the wall: hood with a trim of fur, wide eyes under raised brows, on the bear
    let h = Local::new(k.p(0.0, -0.8, 9.2), k.r * rot(8.0, 0.0, 22.0), 1.0);
    o.push(add(Displace(h.ell([0.0, 0.3, 0.1], [1.8, 1.75, 1.9]), folds, 0.25), 0.4));
    o.push(sub(h.ell([0.0, -1.7, 0.0], [1.2, 1.0, 1.35]), 0.1));
    o.push(add(h.ell([0.0, -0.35, -0.05], [1.25, 1.15, 1.45]), 0.03));
    let trim = Ring(h.p(0.0, -0.95, 0.05), h.dir(0.0, 1.0, 0.0), 1.45, cfg.pick(0.42, 0.52));
    o.push(add(Displace(trim, tuft, 0.35), 0.08));
    o.push(add(h.ell([0.0, -1.5, -0.2], [0.32, 0.4, 0.32]), 0.06));
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.46 * s, -1.33, 0.25], cfg.pick(0.3, 0.36)), 0.02));
        if !cfg.fdm {
            o.push(add(h.cone([0.25 * s, -1.33, 0.8], [0.75 * s, -1.15, 0.72], 0.17, 0.15), 0.04));
        }
    }
    o
}
