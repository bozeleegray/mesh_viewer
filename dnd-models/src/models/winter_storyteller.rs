//! Winter Storyteller (#1793), Medium NPC, 25 mm base: an old woman hooks her hands over the oil lamp to make a monster on
//! the wall, and the monster has stood up. It leans over her from behind with the same hooked hands and a grin of its own.
//! She has not noticed. The two carvings that act out the story have: the hunter and the bear cling to each other.
//! The shadow is a sheet, flat as a shadow, with eyes and mouth cut right through it. It grows out of her blanket's hem.
use crate::bases::base_dims;
use crate::geom::{linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::kits::person;
use crate::noise::{Noise2, Noise3};
use crate::sdf::{add, smax, smin, sub, Cone, Cuboid, Displace, Ellipsoid, Func, Op, Prim, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
/// Height of the rug's leather above the base top.
const RUG: f64 = 0.7;
/// The lamp: middle of its straight edge, where the wick burns.
const WICK: V3 = v(0.0, -6.6, H + 2.3);

/// Her head, bent toward the light.
fn skull() -> Local {
    Local(at(0.0, -2.8, 15.8), rot(14.0, 0.0, 0.0), 0.98)
}

/// The blanket: round her shoulders, over the folded legs and out over the rug, its back hem reaching the shadow.
fn blanket(cfg: &Cfg) -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync> {
    let (n, m) = cfg.choose((9.0, 14.0), (7.0, 11.0));
    let deep = cfg.pick(1.0, 0.85);
    Gown {
        rows: vec![
            [-0.3, 7.0, 5.6, 0.0, 0.4],
            [0.6, 6.8, 5.4, 0.0, 0.4],
            [2.5, 6.2, 4.9, 0.0, 0.1],
            [5.0, 5.2, 4.1, 0.0, -0.1],
            [8.0, 4.5, 3.3, 0.0, -0.5],
            [10.5, 4.3, 2.9, 0.0, -1.0],
            [12.2, 3.3, 2.4, 0.0, -1.6],
            [13.2, 2.1, 1.75, 0.0, -1.9],
        ],
        folds: move |a: f64, z: f64| {
            let amp = interp(z, &[(0.0, 0.42), (3.0, 0.3), (8.0, 0.13), (11.0, 0.03), (13.0, 0.0)]);
            // the knees push the cloth out in front
            let knee = 0.6 * (-((a.abs() - 0.52) / 0.33).powi(2) - ((z - 2.4) / 1.9).powi(2)).exp();
            deep * amp * ((n * a + 0.12 * z).sin() + 0.4 * (m * a - 0.2 * z + 1.3).sin()) + knee
        },
        frame: Local(at(0.0, 1.5, 0.0), M3::ID, 1.0),
    }
}

/// Collar, edge and woven border of the blanket.
fn trim(cfg: &Cfg, g: &Gown<impl Fn(f64, f64) -> f64 + Send + Sync>) -> Vec<Op> {
    let mut o = Vec::new();
    let r = cfg.pick(0.32, 0.5);
    // two lines and a zigzag between them
    for z in cfg.choose(vec![1.7, 4.3], vec![1.6, 4.6]) {
        let p: Vec<V3> = linspace(-180.0, 180.0, 121).map(|a| g.on(a, z, 0.0).0).collect();
        o.push(add(Tube::new(&p, &vec![r; p.len()], true), 0.06));
    }
    let teeth = cfg.choose(26, 16);
    let zig: Vec<V3> = (0..=teeth * 4)
        .map(|i| {
            let (tooth, t) = (i / 4, (i % 4) as f64 / 4.0);
            let up = if tooth % 2 == 0 { t } else { 1.0 - t };
            g.on(-180.0 + 360.0 * i as f64 / (teeth * 4) as f64, 2.25 + 1.5 * up, 0.0).0
        })
        .collect();
    o.push(add(Tube::new(&zig, &vec![cfg.pick(0.27, 0.42); zig.len()], true), 0.05));
    // the edge that lies on top runs down the front to her right
    let edge = g.line(&linspace(0.0, 1.0, 16).map(|t| (-6.0 - 26.0 * t * t, 12.4 - 12.2 * t)).collect::<Vec<_>>(), 0.05);
    o.push(add(Tube::new(&edge, &[cfg.pick(0.42, 0.55); 16], true), 0.1));
    // fur round the neck
    let hair = Noise3::new(0.5, 1793);
    let amp = cfg.pick(0.2, 0.12);
    o.push(add(Displace(g.band(-180.0, 180.0, 12.75, 0.05, 0.75), move |p: V3| amp * hair.at(v(p[0], p[1], p[2] * 0.5)), 0.25), 0.15));
    o
}

/// Sleeves with fur cuffs, and the hooked hands over the flame.
fn arms(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let cut = 0.8;
    for sx in [-1.0, 1.0] {
        let sh = at(sx * 3.1, 0.4, 10.5);
        let palm = at(sx * 2.5, -5.4, 9.4);
        let f = v(-sx * 0.3, -0.93, 0.2).unit();
        let wrist = palm - f * 1.45;
        let (parts, e, w) = wide_sleeve(cfg, sh, wrist, v(sx, 0.1, -0.75), cut, palm - f * 0.5, 1.4, 0.45);
        o.extend(parts);
        // the kit's thumb is on the inner side for the right hand when `left` is set (#2186)
        o.extend(person::open_hand(cfg, palm, f, v(0.0, 0.15, -1.0), 1.15, 0.95, 0.42, sx < 0.0));
        // cuff: tufts of fur round the opening, folded back along the sleeve
        let d = (w - e).unit();
        let sag = (UP * -1.0 - d * -d[2]) * 0.45;
        let c = mix(e, w, cut) + sag - d * 0.15;
        let m = crate::geom::basis(d, UP);
        for a in round(cfg.choose(14, 9), 0.2) {
            let out = m.0[0] * a.cos() + m.0[1] * a.sin();
            let p = c + out * 1.35;
            o.push(add(Cone(p, p + out * 0.4 - d * 0.75, cfg.pick(0.4, 0.5), cfg.pick(0.32, 0.5)), 0.12));
        }
    }
    o
}

/// Three strands plaited along a line, with beads; the strands cross in the plane of `side`.
fn braid(cfg: &Cfg, line: &[V3], side: V3) -> Vec<Op> {
    let p = spline(line, 14);
    let n = p.len();
    let mut o = Vec::new();
    if cfg.fdm {
        o.push(add(Tube::new(&p, &vec![0.7; n], true), 0.1));
    } else {
        for k in 0..3 {
            let q: Vec<V3> = (0..n)
                .map(|i| {
                    let d = (p[(i + 1).min(n - 1)] - p[i.saturating_sub(1)]).unit();
                    let s = side.perp(d).unit();
                    let t = i as f64 * 0.42 + TAU * k as f64 / 3.0;
                    p[i] + s * (0.4 * t.sin()) + d.cross(s) * (0.2 * (2.0 * t).sin())
                })
                .collect();
            o.push(add(Tube::new(&q, &vec![0.36; n], true), 0.04));
        }
    }
    for t in [0.62, 0.72, 0.93] {
        let i = ((n - 1) as f64 * t) as usize;
        let d = (p[i + 1] - p[i - 1]).unit();
        o.push(add(hoop(p[i], d, cfg.pick(0.5, 0.55), cfg.pick(0.34, 0.44)), 0.04));
    }
    // loose end below the last bead
    let d = (p[n - 1] - p[n - 2]).unit();
    o.push(add(Cone(p[n - 1], p[n - 1] + d * 0.8, 0.5, cfg.pick(0.36, 0.5)), 0.08));
    o
}

/// Her face in the middle of the word, lined, with the tattooed chin; white hair with a parting, two braids.
fn head(cfg: &Cfg, g: &Gown<impl Fn(f64, f64) -> f64 + Send + Sync>) -> Vec<Op> {
    let l = skull();
    let open = 0.7;
    let mut o = vec![add(Cone(at(0.0, -0.3, 11.6), l.p(0.0, 0.5, -1.3), 1.35, 1.2), 0.4)];
    o.extend(person::head(cfg, l.0, l.1, l.2, open));
    if !cfg.fdm {
        let line = |a: [f64; 3], b: [f64; 3], c: [f64; 3], r: f64| sub(l.tube(&[a, b, c], &[r]), 0.04);
        for s in [-1.0, 1.0] {
            // crow's feet, bags under the eyes, folds from the nose past the mouth
            for (z, dz) in [(0.12, 0.22), (-0.08, 0.0), (-0.26, -0.2)] {
                o.push(sub(l.cone([s * 1.15, -1.48, z], [s * 1.5, -1.02, z + dz], 0.07, 0.06), 0.03));
            }
            o.push(line([s * 0.36, -2.24, -0.46], [s * 0.66, -2.15, -0.56], [s * 0.98, -2.08, -0.42], 0.06));
            o.push(line([s * 0.5, -2.23, -0.85], [s * 0.85, -1.9, -1.25], [s * 0.98, -1.7, -1.85], 0.08));
        }
        for z in [0.82, 1.08] {
            o.push(line([-0.75, -1.98 + 0.43 * z, z], [0.0, -2.05 + 0.23 * z, z + 0.06], [0.75, -1.98 + 0.43 * z, z], 0.06));
        }
        // the tattoo: lines from the lip to the edge of the chin
        for x in [-0.42, -0.14, 0.14, 0.42] {
            o.push(sub(l.cone([x * 0.9, -2.2 + 0.6 * x * x, -2.3], [x * 1.1, -2.08 + 0.6 * x * x, -2.82], 0.1, 0.1), 0.02));
        }
    }
    // hair combed down from the parting to both sides
    let teeth = cfg.pick(5.5, 3.2);
    let amp = cfg.pick(0.1, 0.09);
    let comb = move |p: V3| {
        let q = l.1.inv(p - l.0) / l.2;
        let part = (-(q[0] / 0.16).powi(2)).exp() * smoothstep(0.4, 1.4, q[2]);
        amp * (teeth * q[1] + 1.2 * q[0].abs()).sin() * smoothstep(0.1, 0.6, q[0].abs()) + 0.2 * part
    };
    o.push(add(Displace(l.ell([0.0, 0.5, 0.58], [2.06, 2.22, 2.12]), comb.clone(), 0.3), 0.06));
    o.push(add(Displace(l.ell([0.0, 1.2, -0.6], [1.8, 1.45, 1.7]), comb, 0.3), 0.3));
    for s in [-1.0, 1.0] {
        let p = [l.p(s * 1.55, 0.9, -0.7), l.p(s * 1.85, 0.45, -2.0), g.on(s * 44.0, 11.7, 0.45).0, g.on(s * 32.0, 9.8, 0.3).0, g.on(s * 26.0, 7.6, 0.3).0];
        o.extend(braid(cfg, &p, v(1.0, 0.0, 0.0)));
    }
    o
}

/// Middle plane of the shadow: y at a height above the base top, and its slope. It rises straight, then leans forward.
fn lean(z: f64) -> (f64, f64) {
    let u = (z - 14.0).max(0.0) / 19.5;
    (8.0 - 7.2 * u.powf(2.2), -7.2 * 2.2 / 19.5 * u.powf(1.2))
}

/// The monster: its outline drawn in x and z, given thickness and bent along `lean`.
fn shadow(cfg: &Cfg) -> Op {
    let c = |x0: f64, z0: f64, x1: f64, z1: f64, r0: f64, r1: f64| Cone(v(x0, 0.0, z0), v(x1, 0.0, z1), r0, r1);
    let tip = cfg.pick(0.48, 0.62);
    let mut body = vec![
        c(0.0, 0.0, 0.0, 9.0, 6.6, 5.6),
        c(0.0, 9.0, 0.0, 18.5, 5.6, 4.9),
        c(-4.0, 20.6, 4.0, 20.6, 2.5, 2.5), // shoulders
        c(0.0, 21.0, 0.0, 26.0, 2.6, 3.0),
        c(0.0, 26.7, 0.0, 26.9, 3.6, 3.6),
    ];
    let mut fingers = Vec::new();
    for s in [-1.0, 1.0] {
        body.push(c(s * 2.2, 28.6, s * 4.0, 33.3, 1.5, tip)); // ear
        body.push(c(s * 2.6, 25.6, s * 4.5, 24.0, 1.2, tip)); // ruff
        // the upper arm rises outward, so that it prints without support; `finish` cuts at the rim of the base, so it stays inside
        body.push(c(s * 4.4, 16.2, s * 8.3, 20.6, 1.7, 1.15));
        body.push(c(s * 8.3, 20.6, s * 8.9, 25.2, 1.15, 1.0));
        body.push(c(s * 9.1, 25.8, s * 9.0, 26.7, 1.35, 1.35));
        // fingers fan out and hook inward at the tips, as hers do
        let r = cfg.pick(0.68, 0.72);
        for (dx, dz, len) in [(-0.66, 0.75, 4.2), (-0.17, 0.985, 5.6), (0.31, 0.95, 5.5)] {
            let at = |t: f64| (9.1 + dx * t, 26.6 + dz * t);
            let (a, b, e) = (at(0.9), at(len * 0.66), at(len));
            fingers.push(c(s * a.0, a.1, s * b.0, b.1, r, r * 0.95));
            fingers.push(c(s * b.0, b.1, s * (e.0 - 0.85), e.1 - 0.3, r * 0.95, tip));
        }
        fingers.push(c(s * 8.4, 25.6, s * 6.8, 26.0, r, r));
        fingers.push(c(s * 6.8, 26.0, s * 5.9, 25.1, r, tip));
    }
    let mouth = [c(-2.3, 25.1, -1.1, 24.5, 0.34, 0.75), c(-1.1, 24.5, 1.1, 24.5, 0.8, 0.8), c(1.1, 24.5, 2.3, 25.1, 0.75, 0.34)];
    let eyes = [-1.0, 1.0].map(|s| c(s * 1.0, 26.7, s * 2.1, 27.6, cfg.pick(0.42, 0.5), 0.6));
    let teeth: Vec<Cone> = cfg.choose(vec![-1.3, 0.0, 1.3], vec![-0.8, 0.8]).into_iter().map(|x| c(x, 25.5, x, 24.6, 0.5, cfg.pick(0.32, 0.5))).collect();
    let half = cfg.pick(0.85, 0.95);
    let smoke = Noise3::new(1.5, 93);
    let amp = cfg.pick(0.16, 0.12);
    let f = move |p: V3| {
        let z = p[2] - H;
        let q = v(p[0], 0.0, z);
        let join = |parts: &[Cone], k: f64| parts.iter().map(|c| c.at(q)).fold(1e3, |a, b| smin(a, b, k));
        let mut d = join(&body, 0.9);
        d = smin(d, join(&fingers, 0.15), 0.35);
        d = smax(d, -join(&mouth, 0.0), 0.1);
        d = smax(d, -join(&eyes, 0.0), 0.1);
        d = smin(d, join(&teeth, 0.0), 0.08);
        let (y, slope) = lean(z);
        // streaks as of rising smoke
        let sheet = (p[1] - y).abs() / 1f64.hypot(slope) - half - amp * smoke.at(v(p[0], 0.0, z * 0.22));
        smax(d, sheet, 0.45) * 0.9
    };
    add(Func(f, at(-12.6, -1.2, -0.5), at(12.6, 9.4, 34.2)), 0.6)
}

/// Half-moon lamp of soapstone with a row of flames along the straight edge.
fn lamp(cfg: &Cfg) -> Vec<Op> {
    let c = WICK;
    let mut o = vec![
        add(Clip(Ellipsoid(c, v(3.0, 2.95, 2.0), M3::ID), Cuboid(c + v(0.0, -1.7, -0.95), v(3.4, 2.0, 1.0), 0.15, M3::ID), 0.15), 0.05),
        sub(Ellipsoid(c + v(0.0, -1.35, 0.15), v(2.05, 1.1, 0.95), M3::ID), 0.1),
    ];
    for (x, h) in [(-1.7, 1.3), (-0.85, 2.2), (0.0, 3.0), (0.85, 2.0), (1.7, 1.4)] {
        o.push(tongue(cfg, c + v(x, -0.05, -0.35), v(-0.18 * x, 0.12, 0.0), h, cfg.pick(0.5, 0.58)));
    }
    o
}

/// The carved hunter and the carved bear, in each other's arms, looking up at the shadow.
fn carvings(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(7.1, -5.0, RUG - 0.1), rot(0.0, 0.0, -104.0), 1.0);
    let mut o = vec![
        // bear on its hind legs
        add(l.ell([0.0, 0.3, 1.6], [1.2, 1.05, 1.75]), 0.1),
        add(l.sphere([0.0, 0.1, 3.75], 0.88), 0.35),
        add(l.cone([0.0, -0.35, 4.05], [0.0, -1.05, 4.75], 0.52, cfg.pick(0.38, 0.5)), 0.15),
        // hunter in his hood, his back against the bear
        add(l.cone([0.0, -1.85, 0.35], [0.0, -1.75, 2.4], 0.9, 0.72), 0.08),
        add(l.sphere([0.0, -1.9, 3.1], 0.7), 0.12),
        add(hoop(l.p(0.0, -2.2, 3.3), l.dir(0.0, -0.75, 0.66), 0.5, cfg.pick(0.3, 0.36)), 0.05),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 0.68, 0.35, 4.35], cfg.pick(0.36, 0.48)), 0.06)); // ear
        o.push(add(l.ell([s * 0.65, -0.35, 0.35], [0.52, 0.8, 0.42]), 0.1)); // hind paw
        o.push(add(l.tube(&[[s * 1.0, 0.0, 2.75], [s * 1.2, -1.0, 2.5], [s * 0.6, -2.3, 2.2]], &[0.52, cfg.pick(0.42, 0.52)]), 0.08)); // the bear hugs
        o.push(add(l.ell([s * 0.42, -2.35, 0.25], [0.42, 0.6, 0.35]), 0.06)); // boot
        if !cfg.fdm {
            o.push(sub(l.sphere([s * 0.38, -0.82, 4.3], 0.15), 0.02));
            o.push(sub(l.sphere([s * 0.22, -2.5, 3.52], 0.13), 0.02));
        }
    }
    // his spear, thrown away
    let r = cfg.r_haft(0.45);
    let (a, b) = (at(3.6, -8.9, RUG + 0.25), at(7.0, -8.1, RUG + 0.25));
    o.push(add(Cone(a, b, r, r), 0.08));
    let d = (b - a).unit();
    o.push(add(Ellipsoid(b + d * 0.5, v(0.75, 1.15, 0.45), M3([d.cross(UP), d, UP])), 0.05));
    o
}

/// The string of charms that keeps the order of the stories, and her cup.
fn belongings(cfg: &Cfg) -> Vec<Op> {
    let z = RUG + 0.12;
    let p = spline(&[at(-4.0, -5.0, z), at(-4.5, -7.2, z), at(-6.5, -7.1, z), at(-6.5, -5.4, z), at(-8.5, -4.9, z)], 9);
    let n = p.len();
    let mut o = vec![add(Tube::new(&p, &vec![cfg.pick(0.38, 0.5); n], true), 0.08)];
    for (k, t) in linspace(0.02, 0.96, cfg.choose(8, 6)).enumerate() {
        let i = ((n - 1) as f64 * t) as usize;
        let d = (p[(i + 1).min(n - 1)] - p[i.saturating_sub(1)]).unit();
        let m = M3([d.cross(UP).unit(), d, UP]);
        let c = p[i] + UP * 0.15;
        match k % 3 {
            0 => o.push(add(Sphere(c, 0.66), 0.05)),
            1 => o.push(add(Cuboid(c, v(0.62, 0.5, 0.55), 0.15, m), 0.05)),
            _ => {
                // a fish of bone
                let s = m.0[0];
                o.push(add(Ellipsoid(c + s * 0.6, v(1.05, 0.55, 0.5), m), 0.05));
                o.push(add(Cone(c + s * 1.5, c + s * 2.0, 0.4, 0.55), 0.08));
            }
        }
    }
    let c = at(-7.6, -2.6, RUG - 0.2);
    let wall = cfg.pick(0.4, 0.52);
    o.push(add(Disc(c, c + UP * 1.9, 1.2, 0.15), 0.05));
    o.push(sub(Disc(c + UP * 1.1, c + UP * 2.6, 1.2 - wall, 0.05), 0.06));
    o.push(add(hoop(c + UP * 0.7, UP, 1.12, cfg.pick(0.24, 0.32)), 0.04));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (drift, hair) = (Noise2::new(3.2, 1793), Noise2::new(1.0, 1794));
    let fur = cfg.pick(0.17, 0.11);
    let floor = ground(base_dims(DIAM).2, 1.4, move |x, y| {
        let (dy, a) = (y + 0.6, (y + 0.6).atan2(x));
        let r = x.hypot(dy);
        // a whole hide with a ragged edge on trodden snow; the hair lies outward
        let edge = 9.7 + 0.45 * (5.0 * a).sin() + 0.25 * (17.0 * a + 1.0).sin();
        let rug = smoothstep(edge + 0.35, edge - 0.35, r);
        let snow = 0.22 + 0.14 * drift.at(x, y);
        snow + rug * (RUG - 0.22 + fur * hair.at(a * 128.0 / TAU, r * 0.55))
    });
    let g = blanket(cfg);
    let mut ops = vec![floor, shadow(cfg)];
    ops.push(add(blanket(cfg), 0.35));
    ops.extend(trim(cfg, &g));
    ops.extend(arms(cfg));
    ops.extend(head(cfg, &g));
    ops.extend(lamp(cfg));
    ops.extend(carvings(cfg));
    ops.extend(belongings(cfg));
    Ok(finish(cfg, field(cfg, &ops, 0.112), DIAM)?.into())
}
