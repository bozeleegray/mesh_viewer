//! Cairn Shrine (2x2). Piece: base.
//!
//! Detail pass (#2570): a snowy owl has landed on the arm of the stone figure to hunt, and three lemmings pretend to be part of
//! the shrine. One stands on the west cairn in the pose of the stone figure, arms out, with snow on its head. One lies on its
//! back beside the fish and plays the offering, one eye open. The third is stuffed into the pot and looks out from under the lid.
//! The owl leans forward, head on one side: it is sure that there was only one fish.
use crate::geom::{V3, rot, v};
use crate::kits::arctic_shore::G;
use crate::kits::arctic_village::{drift, lying_fish, pot, snow_cap, stone_lamp};
use crate::kits::limbs::FlatCone;
use crate::kits::place::{Local, facing};
use crate::kits::village::{at, bx, cyl, cyl_x, hull, rod, solid, sphere, union};
use crate::kits::village_terrain::{SNOW, snow_plate};
use crate::rng::Rng;
use crate::sdf::{Displace, Field, Op, add, sub};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 207;
    let mut rng = Rng::new(seed);
    let r = 19.6;
    let mut stones = Vec::new();
    let mut tops = Vec::new();
    for k in 0..7 {
        let a = (-58.0 + k as f64 * 296.0 / 6.0).to_radians();
        let (st, tp) = standing_stone(cfg, r * a.cos(), r * a.sin(), rng.uniform(11.0, 17.0), a.to_degrees() + 90.0, &mut rng);
        stones.push(st);
        tops.push(tp);
    }
    let mut parts = stones;
    parts.extend(tops.iter().copied().map(|V3([tx, ty, tz])| snow_cap(cfg, tx, ty, tz, 1.4, 1.1, 0.8)));
    // windward (+Y) drift at each foot
    for V3([tx, ty, _]) in tops.iter().copied() {
        parts.push(drift(cfg, tx, ty + 1.6, SNOW - 0.1, 2.6, 1.6, cfg.pick(1.1, 1.3), 0.0));
    }
    let (fx, fy) = (0.0, 5.0);
    parts.push(figure(cfg, fx, fy, &mut rng));
    parts.extend([stack_cairn(cfg, -10.5, 9.5, &mut rng, 4), stack_cairn(cfg, 10.5, 9.0, &mut rng, 3)]);
    // offering stone with a fish, a pot and a stone lamp
    let (ox, oy) = (0.0, -7.0);
    let slab = rough(cfg, ox, oy, SNOW - 0.4, 5.4, 3.8, 1.5, &mut rng, 0.15);
    let zt = SNOW + 2.4;
    parts.push(slab);
    // flat top of the slab
    parts.push(bx(ox - 4.4, ox + 4.4, oy - 2.8, oy + 2.8, SNOW, zt));
    parts.extend([
        lying_fish(cfg, ox - 1.8, oy + 0.9, zt - 0.05, 15.0, 4.2),
        pot(cfg, ox + 2.6, oy + 0.9, zt, 1.4, 2.0),
        stone_lamp(cfg, ox + 0.4, oy - 1.4, zt),
    ]);
    // detail pass: a whalebone rib arch across the open front of the circle, antlers laid before the figure
    parts.extend([rib_arch(cfg, -r - 0.6, 5.2, 16.0), antler_offering(cfg, 0.0, 0.6, 180.0)]);
    // second detail pass: the owl and the lemmings. They draw no random numbers, so the stones stay as they were.
    let scene = [owl(cfg), stone_lemming(cfg), offered_lemming(cfg), pot_lemming(cfg)];
    parts.extend(scene.map(|o| solid(Field::from_ops(&o, cfg.vox(0.08), 0.5))));
    let keep = union(&[
        &cyl(0.0, 0.0, 0.0, r + 4.0, 40.0, cfg.seg(48)) - &cyl(0.0, 0.0, -1.0, r - 4.0, 42.0, cfg.seg(48)),
        bx(-9.0, 9.0, -12.0, 9.0, 0.0, 40.0),
        cyl(-10.5, 9.5, 0.0, 4.2, 40.0, cfg.seg(48)),
        cyl(10.5, 9.0, 0.0, 4.2, 40.0, cfg.seg(48)),
    ]);
    parts.insert(0, snow_plate(cfg, G, &mut rng, &keep, 4, 2, None));
    Ok(Built { pieces: vec![("base", &union(&parts) ^ &bx(-G, G, -G, G, 0.0, 200.0))], info: Vec::new() })
}

/// Rough block from z0: hull of eight jittered corner spheres inside +/-hx, +/-hy, 0..2hz.
fn rough(cfg: &Cfg, cx: f64, cy: f64, z0: f64, hx: f64, hy: f64, hz: f64, rng: &mut Rng, j: f64) -> Manifold {
    let r = hx.min(hy).min(hz) * 0.55;
    let s = sphere(r, cfg.seg(16));
    let mut pts = Vec::new();
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            for sz in [0.0, 1.0] {
                let o = rng.uniforms(-j, j, 3);
                pts.push(s.translate(
                    cx + sx * (hx - r) + o[0],
                    cy + sy * (hy - r) + o[1],
                    z0 + r + sz * (2.0 * hz - 2.0 * r) + o[2] * 0.5,
                ));
            }
        }
    }
    hull(&pts)
}

/// Tall rough stone h mm high with a slight lean; returns (stone, top point).
fn standing_stone(cfg: &Cfg, x: f64, y: f64, h: f64, yaw: f64, rng: &mut Rng) -> (Manifold, V3) {
    let s = sphere(1.0, cfg.seg(20));
    let lean = rng.uniforms(-0.8, 0.8, 2);
    let (a, b) = (rng.uniform(2.0, 2.6), rng.uniform(1.4, 1.8));
    let mut secs = Vec::new();
    for [f, k] in [[0.0, 1.0], [0.45, 0.92], [0.85, 0.75]] {
        secs.push(s.scale(a * k, b * k, 1.4).translate(lean[0] * f, lean[1] * f, SNOW - 0.5 + 1.4 + f * (h - 2.8)));
    }
    secs.push(s.scale(a * 0.5, b * 0.55, 1.0).translate(lean[0], lean[1], SNOW + h - 1.5));
    let m = hull(&secs).rotate(0.0, 0.0, yaw).translate(x, y, 0.0);
    (m, v(x + lean[0], y + lean[1], SNOW + h - 0.9))
}

fn stack_cairn(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng, n: i64) -> Manifold {
    let mut parts = Vec::new();
    let mut z = SNOW - 0.3;
    for k in 0..n {
        let r = 3.0 - 0.6 * k as f64;
        let hz = 0.8;
        parts.push(rough(cfg, x + rng.uniform(-0.3, 0.3), y + rng.uniform(-0.3, 0.3), z, r, r * 0.85, hz, rng, 0.2));
        z += 2.0 * hz - 0.35;
    }
    parts.push(snow_cap(cfg, x, y, z - 0.2, 1.1, 1.0, 0.7));
    union(&parts)
}

/// Stacked-stone figure: two-stone legs, a hip slab, a torso stone, an arm slab and a head.
fn figure(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng) -> Manifold {
    let z = SNOW - 0.3;
    let mut parts = Vec::new();
    for sx in [-1.0, 1.0] {
        parts.push(rough(cfg, x + sx * 2.5, y, z, 1.4, 1.5, 2.6, rng, 0.3));
        parts.push(rough(cfg, x + sx * 2.5, y, z + 4.9, 1.3, 1.4, 2.5, rng, 0.3));
    }
    let zh = z + 9.6;
    parts.push(rough(cfg, x, y, zh, 4.6, 1.9, 1.2, rng, 0.2));
    let zt = zh + 2.1;
    parts.push(rough(cfg, x, y, zt, 2.0, 1.6, 2.6, rng, 0.3));
    let za = zt + 4.8;
    parts.push(rough(cfg, x, y, za, 7.2, 1.5, 1.1, rng, 0.2));
    let zk = za + 1.9;
    parts.push(rough(cfg, x, y, zk, 1.6, 1.4, 1.8, rng, 0.3));
    parts.extend([
        snow_cap(cfg, x, y, zk + 3.3, 1.3, 1.1, 0.8),
        snow_cap(cfg, x - 5.6, y, za + 2.0, 1.4, 1.0, 0.6),
        snow_cap(cfg, x + 5.4, y, za + 2.0, 1.3, 1.0, 0.6),
        snow_cap(cfg, x + 3.6, y, zh + 2.2, 1.0, 1.0, 0.5),
    ]);
    union(&parts)
}

/// Whalebone arch over the approach: two great curved ribs set in the snow either side of the path,
/// leaning together to cross at the top, lashed there, each tapering toward its tip.
fn rib_arch(cfg: &Cfg, y: f64, half: f64, h: f64) -> Manifold {
    let mut parts = Vec::new();
    let n = 9;
    for s in [-1.0, 1.0] {
        let mut pts = Vec::new();
        let mut rs = Vec::new();
        for k in 0..n + 1 {
            let t = k as f64 / n as f64;
            let x = s * (half - (half + 0.9) * (1.0 - (t * PI / 2.0).cos()));
            let z = SNOW - 0.4 + h * (t * PI / 2.0).sin();
            pts.push(v(x, y + 0.3 * s * t, z));
            rs.push(cfg.pick(1.2, 1.3) - cfg.pick(0.5, 0.35) * t);
        }
        for ((a, ra), (b, rb)) in pts[..pts.len() - 1]
            .iter()
            .copied()
            .zip(rs[..rs.len() - 1].iter().copied())
            .zip(pts[1..].iter().copied().zip(rs[1..].iter().copied()))
        {
            parts.push(hull(&[at(&sphere(ra, 12), a), at(&sphere(rb, 12), b)]));
        }
        parts.push(snow_cap(cfg, s * half, y, SNOW - 0.1, 2.0, 1.6, 1.0));
    }
    // lashing where they cross
    parts.push(cyl_x(y, SNOW - 0.4 + h - 0.6, 1.1, -1.4, 1.4, 16));
    union(&parts)
}

/// A pair of antlers on their skull plate laid on the snow as an offering: two curving beams lying
/// flat, each with three tines rising from it.
fn antler_offering(cfg: &Cfg, x: f64, y: f64, rot: f64) -> Manifold {
    let r0 = cfg.pick(0.5, 0.6);
    let mut parts = vec![sphere(1.0, 14).scale(1.2, 0.9, 0.6).translate(0.0, 0.0, SNOW + 0.4)];
    for s in [-1.0, 1.0] {
        let pts = vec![
            v(s * 0.6, 0.3, SNOW + 0.6),
            v(s * 2.4, 1.2, SNOW + 0.6),
            v(s * 3.6, 2.8, SNOW + 0.6),
            v(s * 4.0, 4.6, SNOW + 0.6),
        ];
        for (a, b) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
            parts.push(hull(&[at(&sphere(r0, 10), a), at(&sphere(r0 * 0.9, 10), b)]));
        }
        for p in pts[1..].iter().copied() {
            parts.push(rod(p, v(p[0] + s * 0.3, p[1] - 0.6, p[2] + 2.2), cfg.pick(0.4, 0.5), 8));
        }
    }
    union(&parts).rotate(0.0, 0.0, rot).translate(x, y, 0.0)
}

/// Snowy owl on the right arm of the stone figure, whose top is at z = 20.4 there. It bends forward to the offering stone.
fn owl(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(-4.9, 5.0, 20.3), rot(0.0, 0.0, 8.0), 1.0);
    let lean = rot(22.0, 0.0, 0.0);
    // the face down and toward the stone, the crown tipped to one side
    let h = Local::new(k.p(0.0, -1.35, 5.75), rot(26.0, 0.0, 18.0) * rot(0.0, 32.0, 0.0), 1.0);

    // rows of round feathers
    let amp = cfg.pick(0.16, 0.0);
    let feathers = move |p: V3| {
        let q = k.local(p);
        let row = (q[2] - 0.4 * q[1]) / 0.75;
        let shift = if row.floor().rem_euclid(2.0) < 1.0 { 0.0 } else { 0.5 };
        let arc = (PI * (2.2 * q[0].atan2(1.0 - q[1]) + shift)).sin().abs();
        amp * (row + 0.45 * arc).rem_euclid(1.0) - 0.5 * amp
    };
    let mut o = vec![
        add(Displace(k.ell_r([0.0, 0.1, 2.6], [1.95, 1.75, 2.65], lean), feathers, 0.2), 0.0),
        add(h.ell([0.0, 0.0, 0.0], [1.85, 1.65, 1.6]), 0.3),
    ];
    let thick = cfg.pick(0.9, 1.15);
    // tail, over the back edge of the arm
    o.push(add(FlatCone::new(k.p(0.0, 1.2, 1.5), k.p(0.0, 3.1, -0.5), 1.0, 0.85, thick, k.dir(1.0, 0.0, 0.0)), 0.2));
    for s in [-1.0, 1.0] {
        // folded wing and its long feathers
        o.push(add(Displace(k.ell_r([1.6 * s, 0.55, 2.8], [0.7, 1.45, 2.3], lean), feathers, 0.2), 0.1));
        for (y, z) in [(1.9, 0.9), (2.5, 1.25)] {
            let (root, tip) = (k.p(1.6 * s, 0.9, 2.6), k.p(0.95 * s, y, z));
            o.push(add(FlatCone::new(root, tip, 0.7, 0.45, cfg.pick(0.7, 1.0), k.dir(0.0, 0.6, 1.0)), 0.08));
        }
        // feathered foot, the toes over the front edge
        o.push(add(k.ell([0.8 * s, -0.75, 0.45], [0.68, 0.85, 0.55]), 0.15));
        for d in cfg.choose(vec![-0.36, 0.0, 0.36], vec![-0.3, 0.3]) {
            let r = cfg.pick(0.3, 0.5);
            o.push(add(k.cone([0.8 * s + d, -1.0, 0.4], [0.8 * s + 1.2 * d, -1.6, 0.0], r, r), 0.06));
        }
        // disc of the face, eye, brow
        o.push(add(h.ell([0.78 * s, -1.2, 0.05], [0.95, 0.5, 1.05]), 0.06));
        o.push(sub(h.sphere([0.76 * s, -2.0, 0.05], 0.6), 0.05));
        o.push(add(h.sphere([0.74 * s, -1.45, 0.05], cfg.pick(0.52, 0.56)), 0.02));
        if !cfg.fdm {
            o.push(sub(h.sphere([0.7 * s, -1.99, 0.03], 0.2), 0.02)); // pupil
        }
        // one brow up, one down
        let brow = cfg.pick(0.3, 0.45);
        let up = if s > 0.0 { 0.35 } else { 0.0 };
        o.push(add(h.cone([0.2 * s, -1.75, 0.5 + up], [1.4 * s, -1.35, 0.8 + 0.6 * up], brow, brow), 0.08));
    }
    o.push(add(h.cone([0.0, -1.65, -0.1], [0.0, -2.0, -0.85], cfg.pick(0.38, 0.5), cfg.pick(0.3, 0.5)), 0.05)); // beak
    o
}

/// Head of a lemming, 1.9 mm wide at scale 1. `open`: whether the eye on its right and the one on its left are open.
fn lemming_head(cfg: &Cfg, h: &Local, open: [bool; 2]) -> Vec<Op> {
    let mut o = vec![
        add(h.ell([0.0, 0.0, 0.0], [0.97, 0.98, 0.84]), 0.2),
        add(h.ell([0.0, -0.8, -0.2], [0.5, 0.45, 0.4]), 0.15),
        add(h.sphere([0.0, -1.22, -0.08], cfg.pick(0.2, 0.3)), 0.04), // nose
    ];
    for (s, open) in [(-1.0, open[0]), (1.0, open[1])] {
        o.push(add(h.ell([0.45 * s, -0.55, -0.3], [0.48, 0.45, 0.42]), 0.1)); // cheek
        o.push(add(h.sphere([0.72 * s, 0.2, 0.58], cfg.pick(0.32, 0.45)), 0.06)); // ear
        if open {
            o.push(add(h.sphere([0.46 * s, -0.76, 0.3], cfg.pick(0.27, 0.36)), 0.02));
        } else if !cfg.fdm {
            // squeezed shut
            o.push(sub(h.vine(&[[0.24 * s, -0.94, 0.3], [0.47 * s, -0.84, 0.17], [0.72 * s, -0.62, 0.32]], &[0.12; 3]), 0.03));
        }
    }
    o
}

/// The lemming on the west cairn, whose top is at z = 7.1: the stone figure once more, snow included.
fn stone_lemming(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(-10.5, 9.5, 6.95), rot(0.0, 0.0, 0.0), 1.0);
    let arm = cfg.r_haft(0.45);
    let mut o = vec![add(k.ell([0.0, 0.0, 1.45], [1.15, 1.05, 1.45]), 0.0)];
    o.extend(lemming_head(cfg, &Local::new(k.p(0.0, -0.15, 3.2), rot(0.0, 0.0, 0.0), 1.0), [true, true]));
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([0.65 * s, -0.1, 0.35], [0.8 * s, -1.0, 0.25], 0.45, cfg.pick(0.36, 0.5)), 0.1)); // foot
        o.push(add(k.cone([0.6 * s, 0.0, 2.05], [2.25 * s, 0.0, 2.1], arm + 0.1, arm), 0.12));
        o.push(add(k.ell([1.85 * s, 0.0, 2.55], [0.62, 0.48, 0.32]), 0.03)); // snow on the arm
    }
    o.push(add(k.ell([0.0, 0.0, 4.0], [0.6, 0.65, 0.42]), 0.03)); // and on the head
    o
}

/// The lemming on the offering stone (top at z = 4.6): on its back beside the fish, legs in the air, tongue out.
/// Here x runs along the body, the head at -x.
fn offered_lemming(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(-2.95, -8.75, 4.5), rot(0.0, 0.0, 10.0), 1.0);
    let mut o = vec![add(k.ell([0.3, 0.0, 0.75], [1.2, 0.85, 0.8]), 0.0)];
    // the face up and a little to the front, the open eye toward the owl
    let h = Local::new(k.p(-1.1, 0.0, 0.75), k.r * facing(v(-0.2, -0.45, 1.0), v(-1.0, 0.0, 0.0)), 0.85);
    o.extend(lemming_head(cfg, &h, [false, true]));
    let (r, tongue) = (cfg.pick(0.33, 0.5), cfg.pick(0.6, 1.0));
    o.push(add(FlatCone::new(h.p(-0.2, -0.95, -0.5), h.p(-0.75, -1.0, -0.95), 0.32, 0.3, tongue, h.dir(0.6, 0.0, -0.8)), 0.04));
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([-0.3, 0.45 * s, 1.1], [-0.25, 0.55 * s, 2.0], 0.4, r), 0.1));
        o.push(add(k.cone([0.95, 0.45 * s, 1.0], [1.15, 0.55 * s, 2.15], 0.45, r), 0.1));
        o.push(add(k.cone([1.15, 0.55 * s, 2.15], [0.8, 0.6 * s, 2.3], r, r), 0.05)); // hind foot
    }
    o
}

/// The lemming in the pot, whose rim is at z = 6.3: head and forepaws over the rim, the lid on its head.
fn pot_lemming(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(2.6, -6.1, 6.3), rot(0.0, 0.0, -14.0), 1.0);
    // it fills the pot, so nothing stays hollow under it
    let mut o = vec![add(k.cone([0.0, 0.0, -0.6], [0.0, 0.0, 0.5], 0.9, 0.85), 0.0)];
    let h = Local::new(k.p(0.0, -0.1, 0.7), k.r * rot(-12.0, 0.0, 0.0), 1.0);
    o.extend(lemming_head(cfg, &h, [true, true]));
    let r = cfg.pick(0.34, 0.5);
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([0.85 * s, -0.6, 0.2], [0.95 * s, -1.4, -0.15], r, r), 0.06));
    }
    // the lid, lifted in front, with its knob
    let l = Local::new(k.p(0.0, 0.1, 1.35), k.r * rot(-14.0, 7.0, 0.0), 1.0);
    o.push(add(l.disc([0.0, 0.0, 0.0], [0.0, 0.0, cfg.pick(0.65, 1.0)], 1.5, 1.45, 0.12), 0.03));
    o.push(add(l.sphere([0.0, 0.0, cfg.pick(0.85, 1.2)], cfg.pick(0.42, 0.55)), 0.05));
    o
}
