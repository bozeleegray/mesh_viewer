//! Field Smith (#1853), Medium NPC, 25 mm base: a dwarf shoes a horse that would rather not. The horse stands behind the felt
//! wind screen of the forge; what comes through is the hind leg, held in his lap with the sole up, and the tail, which has
//! knocked off his cap and lies across his bald head like a wig.
use crate::geom::{basis, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::kits::steppe_folk::{reach, slit, turf, TURF};
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const SIDES: [f64; 2] = [-1.0, 1.0];
const ARM: (f64, f64) = (3.4, 3.3);

// ---------------------------------------------------------------- frames

/// The scene as he stands in it: -Y ahead of him, x > 0 his left.
fn scene() -> Local {
    Local(at(0.0, 0.0, 0.0), rot(0.0, 0.0, 12.0), 1.0)
}
/// Trunk from the pelvis up, bent over the hoof.
fn trunk() -> Local {
    let g = scene();
    Local(g.p(-0.3, 1.1, 6.2), g.r * rot(26.0, -3.0, 0.0), 1.0)
}
/// Head: he looks up from the work at the tail.
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.9, 8.3), scene().r * rot(0.0, 0.0, -14.0) * rot(3.0, 4.0, 0.0), 1.1)
}
/// The leg of the horse in the scene: where it comes through the screen, and the fetlock.
const HOCK: [f64; 3] = [5.0, 6.8, 7.7];
const FETLOCK: [f64; 3] = [3.6, -0.2, 7.2];
/// Where the nail enters the shoe, in the frame of the hoof.
const NAIL: V3 = V3([-1.25, 0.35, 0.8]);
/// The hoof: z out of the sole, y toward the toe, 1 = 1 mm.
fn hoof_frame() -> Local {
    let g = scene();
    let sole = g.dir(-0.46, -0.5, 0.73);
    Local(g.p(0.4, -4.1, 6.8), basis(sole, g.dir(-0.69, -0.72, -0.05)), 1.0)
}
/// Hammer: the hand on it, the direction from the hand to the head, the middle of the head, the direction of the blow.
fn hammer_line() -> (V3, V3, V3, V3) {
    let g = scene();
    let (c, h) = (g.p(-5.9, -3.4, 13.0), g.dir(0.1, 0.3, 1.0));
    let head = c + h * 3.9;
    (c, h, head, (hoof_frame().at(NAIL) - head).perp(h).unit())
}

fn on(q: [f64; 3]) -> V3 {
    scene().p(q[0], q[1], q[2])
}

/// Horseshoe in the frame l: open toward -y, flat in z. `r`: half width.
fn shoe_iron(cfg: &Cfg, l: &Local, r: f64) -> Vec<Op> {
    let w = cfg.pick(0.36, 0.46);
    let q = |a: f64, d: f64, z: f64| {
        let (s, c) = a.to_radians().sin_cos();
        // branches straighter than the toe
        [(r + d) * s * (1.0 - 0.12 * (1.0 - c).max(0.0)), (r + d) * 1.08 * c, z]
    };
    let mut o = vec![];
    for d in [-0.17, 0.17] {
        o.push(add(l.tube(&linspace(-142.0, 142.0, 21).map(|a| q(a, d, 0.0)).collect::<Vec<_>>(), &[w]), 0.03));
    }
    if !cfg.fdm {
        for a in [-105.0, -75.0, -45.0, 45.0, 75.0, 105.0] {
            o.push(sub(l.cone(q(a, 0.0, 0.1), q(a, 0.0, 0.8), 0.13, 0.17), 0.02));
        }
    }
    o
}

// ---------------------------------------------------------------- base

/// Wind screen: felt laced to three poles, hollowed by the wind, a rolled hem on top.
fn screen(cfg: &Cfg) -> Vec<Op> {
    let l = Local(on([0.0, 7.0, 0.0]), scene().r, 1.0);
    let half = cfg.pick(0.5, 0.6);
    let wave = |x: f64, z: f64| 0.32 * (1.15 * x + 0.12 * z).cos() * smoothstep(0.0, 4.0, z);
    let top = |x: f64| 14.6 - 1.1 * (std::f64::consts::PI * x / 7.0).sin().powi(2);
    let felt = move |p: V3| {
        let q = l.r.inv(p - l.c);
        smax(smax((q[1] - wave(q[0], q[2])).abs() - half, q[2] - top(q[0]), 0.2), q[0].abs() - 7.3, 0.2) * 0.85
    };
    let e = l.r.extent(v(7.6, 1.2, 8.0));
    let c = l.p(0.0, 0.0, 7.4);
    let mut o = vec![add(Func(felt, c - e, c + e), 0.08)];
    let rim: Vec<[f64; 3]> = linspace(-7.2, 7.2, 25).map(|x| [x, wave(x, 14.0), top(x)]).collect();
    o.push(add(l.tube(&rim, &[cfg.pick(0.62, 0.68)]), 0.1));
    for x in [-7.0, 0.0, 7.0] {
        let y = 0.75 + wave(x, 8.0);
        let r = cfg.pick(0.56, 0.62);
        o.push(add(l.cone([x, y, 0.1], [x, y, 16.0], r, r), 0.06));
        o.push(add(l.sphere([x, y, 16.1], 0.78), 0.05));
        for z in [2.5, 6.5, 10.5, 13.4] {
            o.push(add(hoop(l.p(x, y - 0.25, z), UP, 0.86, cfg.pick(0.29, 0.42)), 0.05));
        }
    }
    // scrolls of appliqué on both halves, front and back
    for s in SIDES {
        for f in [-1.0, 1.0] {
            for t in SIDES {
                let line: Vec<[f64; 3]> = linspace(0.0, 1.0, 12)
                    .map(|u| {
                        let (a, r) = (4.8 * u, 1.25 * (1.0 - 0.6 * u));
                        let (x, z) = (3.6 * s + t * (1.28 - r * a.cos()), 10.4 + r * a.sin());
                        [x, wave(x, z) + f * (half - 0.02), z]
                    })
                    .collect();
                o.push(add(l.tube(&line, &[cfg.pick(0.25, 0.38)]), 0.05));
            }
        }
    }
    o
}

/// Small anvil on a stump, a finished shoe over its horn.
fn anvil(cfg: &Cfg) -> Vec<Op> {
    let g = scene();
    let l = Local(on([7.0, -4.6, TURF]), g.r * rot(0.0, 0.0, -28.0), 1.0);
    let mut o = vec![
        add(l.disc([0.0, 0.0, -0.3], [0.0, 0.0, 3.2], 2.0, 1.85, 0.15), 0.05),
        add(l.cuboid([0.0, 0.0, 3.5], [1.05, 1.25, 0.4], 0.12), 0.05),
        add(l.cuboid([0.0, 0.0, 4.2], [0.62, 0.8, 0.6], 0.15), 0.2),
        add(l.cuboid([0.0, 0.35, 5.15], [0.8, 1.55, 0.5], 0.1), 0.12),
        add(l.cone([0.0, -0.9, 5.2], [0.0, -2.9, 5.35], 0.62, cfg.pick(0.3, 0.5)), 0.1),
    ];
    for a in round(cfg.choose(9, 6), 0.3) {
        // cracks in the bark
        o.push(sub(l.cone([2.05 * a.cos(), 2.05 * a.sin(), 0.2], [1.92 * a.cos(), 1.92 * a.sin(), 3.0], cfg.pick(0.15, 0.2), cfg.pick(0.13, 0.18)), 0.08));
    }
    let r = l.r * rot(90.0, 0.0, 0.0);
    o.extend(shoe_iron(cfg, &Local(l.p(0.0, -1.95, 4.45), r, 1.0), 1.15));
    o
}

/// Coal pan on three feet with a shoe in the heat.
fn coals(cfg: &Cfg) -> Vec<Op> {
    let l = Local(on([-6.5, -5.3, TURF]), scene().r * rot(0.0, 0.0, 30.0), 1.0);
    let mut o = vec![
        add(l.disc([0.0, 0.0, 0.75], [0.0, 0.0, 1.8], 1.9, 2.3, 0.15), 0.05),
        sub(l.disc([0.0, 0.0, 1.45], [0.0, 0.0, 2.4], 1.75, 2.0, 0.1), 0.05),
        add(hoop(l.p(0.0, 0.0, 1.8), UP, 2.2, cfg.pick(0.32, 0.45)), 0.06),
        add(l.cone([2.1, 0.0, 1.6], [4.6, 0.0, 2.2], cfg.r_haft(0.46), cfg.r_haft(0.46)), 0.08),
        add(l.sphere([4.7, 0.0, 2.2], 0.65), 0.05),
        add(l.ell([0.0, 0.0, 1.35], [1.85, 1.85, 0.5]), 0.05),
    ];
    for a in round(3, 0.5) {
        o.push(add(l.cone([1.3 * a.cos(), 1.3 * a.sin(), 0.9], [1.6 * a.cos(), 1.6 * a.sin(), -0.1], 0.55, 0.5), 0.08));
    }
    for (i, a) in round(cfg.choose(8, 5), 0.0).enumerate() {
        let (r, s) = (1.05 + 0.25 * (i % 2) as f64, cfg.pick(0.44, 0.55));
        o.push(add(l.cuboid_r([r * a.cos(), r * a.sin(), 1.85], [s, 0.8 * s, 0.75 * s], 0.12, rot(30.0 * i as f64, 15.0, 47.0 * i as f64)), 0.04));
    }
    o.extend(shoe_iron(cfg, &Local(l.p(-0.1, 0.0, 2.35), l.r * rot(12.0, 6.0, 40.0), 1.0), 1.05));
    o
}

/// His cap, and nails that he has dropped.
fn dropped(cfg: &Cfg) -> Vec<Op> {
    let l = Local(on([-1.6, -8.6, TURF]), scene().r * rot(0.0, 0.0, 25.0), 1.0);
    let mut o = vec![
        add(l.ell([0.0, 0.0, 0.35], [1.75, 1.65, 1.35]), 0.08),
        add(l.tube(&linspace(0.0, TAU, 25).map(|a| [1.8 * a.sin(), 1.7 * a.cos(), 0.3]).collect::<Vec<_>>(), &[cfg.pick(0.38, 0.48)]), 0.08),
        add(l.sphere([0.0, 0.0, 1.75], 0.38), 0.06),
    ];
    for (x, y, a) in cfg.choose(vec![(2.6, -8.4, 0.6), (3.6, -7.4, 2.2), (4.2, -8.7, 4.4)], vec![(3.4, -8.0, 0.6)]) {
        let (c, d) = (on([x, y, TURF + 0.2]), v(f64::cos(a), f64::sin(a), 0.0));
        let r = cfg.pick(0.26, 0.45);
        o.push(add(Cone(c, c + d * 1.6, r, r), 0.05));
        o.push(add(Ellipsoid(c, v(0.45, 0.45, 0.4), M3::ID), 0.05));
    }
    o
}

// ---------------------------------------------------------------- the horse

fn horse(cfg: &Cfg) -> Vec<Op> {
    let g = scene();
    let l = hoof_frame();
    let (hock, fet) = (on(HOCK), on(FETLOCK));
    let d = (fet - hock).unit();
    let coronet = l.p(0.0, -0.5, -0.95);
    let mut o = vec![
        slit(cfg, hock - d * 0.4, d, 1.45),
        // point of the hock, cannon with its tendon, fetlock, pastern
        add(union![0.4; Cone(hock, hock + d * 1.2, 1.25, 0.95), Cone(hock + d, fet, 0.88, 0.8), Cone(hock + d * 0.6 + UP * 0.45, fet + UP * 0.3, 0.68, 0.62), Sphere(fet, 1.08)], 0.1),
        add(Cone(fet, coronet, 0.92, 1.0), 0.3),
        // hoof: wider at the sole than at the coronet
        add(l.disc([0.0, -0.35, -1.05], [0.0, 0.0, 0.6], 1.2, 1.62, 0.14), 0.05),
        add(hoop(coronet, l.dir(0.0, -0.2, 1.0), 1.12, cfg.pick(0.32, 0.42)), 0.12),
        // sole with the frog
        sub(l.ell([0.0, 0.1, 0.75], [1.0, 1.05, 0.38]), 0.06),
        add(l.cone([0.0, -1.0, 0.42], [0.0, 0.45, 0.4], 0.42, cfg.pick(0.24, 0.35)), 0.06),
    ];
    o.extend(shoe_iron(cfg, &Local(l.p(0.0, 0.0, 0.72), l.r, 1.0), 1.32));
    // the nail that he holds
    let (n, top) = (l.at(NAIL), l.at(NAIL) + l.dir(0.0, 0.0, 1.0) * 2.4);
    let r = cfg.pick(0.27, 0.45);
    o.push(add(Cone(n, top, r, r), 0.04));
    o.push(add(Sphere(top, cfg.pick(0.42, 0.55)), 0.03));
    // long hair at the fetlock
    let q = Local(fet, g.r, 1.0);
    for (x, z) in cfg.choose(vec![(0.9, 0.2), (0.7, 0.7), (0.95, -0.4)], vec![(0.85, 0.3)]) {
        o.extend(lock(cfg, &q, &[[x * 0.8, 0.0, z], [x * 1.5, -0.7, z * 0.9 - 0.2], [x * 1.8, -1.6, z * 0.6 - 0.9]], [0.0, 0.4, 1.0], 0.4, 3, (0.34, 0.24), 0.1));
    }
    o
}

/// The tail: over the screen, down on his head, one strand before his face.
fn tail(cfg: &Cfg) -> Vec<Op> {
    let l = scene();
    let h = head_frame();
    let crown = l.local(h.p(0.1, 0.1, 2.35));
    let (cx, cy, cz) = (crown[0], crown[1], crown[2]);
    let mut o = vec![add(curve(&[on([0.9, 7.0, 13.2]), on([0.8, 5.6, 16.2]), on([0.5, 3.2, 17.4])], &[1.15, 1.05, 0.9]), 0.25)];
    let ends = [
        [[cx - 1.7, cy - 1.4, cz - 0.7], [cx - 2.75, cy - 1.7, cz - 2.9]],
        [[cx - 0.9, cy - 2.1, cz - 0.55], [cx - 1.6, cy - 3.2, cz - 2.6]],
        [[cx + 0.7, cy - 2.0, cz - 0.5], [cx + 1.9, cy - 2.9, cz - 1.9]],
        [[cx + 1.7, cy - 1.0, cz - 0.75], [cx + 2.8, cy - 1.2, cz - 3.1]],
    ];
    for (i, e) in ends.iter().enumerate() {
        let u = i as f64 - 1.5;
        let line = [[0.8 + 0.25 * u, 6.0, 15.6], [0.5 + 0.35 * u, 3.0, 17.5], [cx + 0.5 * u + 0.2, cy + 1.6, cz + 0.9], [cx + 0.6 * u, cy - 0.3, cz + 0.12], e[0], e[1]];
        o.extend(lock(cfg, &l, &line, [1.0, 0.0, 0.15], 0.62, 4, (0.42, 0.27), 0.1));
    }
    o
}

// ---------------------------------------------------------------- the smith

fn legs(cfg: &Cfg) -> Vec<Op> {
    let g = scene();
    let mut o = vec![add(Ellipsoid(on([-0.3, 1.2, 6.0]), v(2.9, 2.5, 1.7), g.r), 0.1)];
    for s in SIDES {
        let hip = on([s * 1.5 - 0.3, 0.9, 5.9]);
        let toe = g.dir(0.4 * s, -1.0, 0.0);
        let (k, a) = two_bone(hip, on([s * 3.0 - 0.2, 0.7, TURF + 1.24]), 2.95, 2.9, g.dir(0.12 * s, -1.0, 0.1));
        let d = (a - k).unit();
        o.push(add(union![0.5; Cone(hip, k, 1.75, 1.45), Cone(k, a, 1.4, 1.1)], 0.3));
        // leather leggings, strapped on over the trousers, with a flap over the knee
        o.push(add(Cone(mix(k, a, 0.12), mix(k, a, 0.85), 1.55, 1.4), 0.05));
        o.push(add(Ellipsoid(k + g.dir(0.0, -1.0, 0.25) * 0.55, v(1.3, 1.1, 1.35), g.r), 0.12));
        for u in cfg.choose(vec![0.3, 0.62], vec![0.45]) {
            o.push(add(hoop(mix(k, a, u), d, 1.55 - 0.15 * u, cfg.pick(0.32, 0.45)), 0.05));
            o.push(add(Sphere(mix(k, a, u) + basis(d, g.dir(s, -0.7, 0.0)).0[1] * 1.65, cfg.pick(0.42, 0.5)), 0.05));
        }
        o.extend(shoe(a, toe, 1.06));
    }
    // the apron between his knees, on which the hoof lies
    o.push(add(union![0.5; Ellipsoid(on([0.0, -1.7, 4.9]), v(2.3, 1.9, 0.8), g.r * rot(12.0, 0.0, 0.0)), Ellipsoid(on([0.0, -2.9, 3.9]), v(1.9, 0.75, 1.6), g.r * rot(-8.0, 0.0, 0.0))], 0.15));
    o.push(add(curve(&[on([-1.8, -3.0, 2.9]), on([0.0, -3.4, 2.45]), on([1.8, -3.0, 2.9])], &[cfg.pick(0.36, 0.5)]), 0.12));
    o
}

fn clothes(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let shirt = Gown {
        rows: vec![[-0.9, 3.05, 2.55, 0.0, 0.0], [1.1, 3.05, 2.55, 0.0, 0.0], [3.0, 3.35, 2.55, 0.0, 0.0], [4.7, 3.4, 2.25, 0.0, 0.1], [5.9, 2.4, 1.75, 0.0, 0.1], [6.8, 1.5, 1.4, 0.0, -0.1]],
        folds: |a: f64, z: f64| 0.09 * ((3.2 - z) / 2.0).clamp(0.0, 1.0) * (10.0 * a + 1.5 * (2.0 * a).sin()).cos(),
        frame: t,
    };
    let mut trim = vec![add(shirt.band(-180.0, 180.0, 0.9, 0.05, cfg.pick(0.48, 0.56)), 0.1)];
    // bib of the apron with its straps, crossed on the back
    let r = cfg.pick(0.36, 0.48);
    trim.push(add(curve(&shirt.line(&[(-38.0, 0.9), (-32.0, 3.0), (-26.0, 4.9), (0.0, 5.1), (26.0, 4.9), (32.0, 3.0), (38.0, 0.9)], 0.1), &[r]), 0.12));
    for s in SIDES {
        trim.push(add(t.tube(&[[s * 1.35, -2.0, 4.9], [s * 1.75, -0.9, 6.25], [s * 1.5, 0.9, 6.1], [s * 0.4, 2.2, 4.4], [-s * 1.0, 2.6, 2.6], [-s * 1.7, 2.35, 1.0]], &[r]), 0.12));
        trim.push(add(t.tube(&[[0.0, 1.2, 6.7], [s * 1.35, 0.5, 6.7], [s * 1.1, -1.0, 6.2], [s * 0.25, -1.8, 5.5]], &[cfg.pick(0.36, 0.48)]), 0.1)); // collar
    }
    // hoof knife and pincers in the belt behind his right hip
    for (a, tilt) in cfg.choose(vec![(-112.0, 8.0), (-132.0, -6.0)], vec![(-120.0, 0.0)]) {
        let k = Local(shirt.on(a, 1.0, 0.55).0, t.r * rot(tilt, 0.0, 0.0), 1.0);
        trim.push(add(k.cone([0.0, 0.0, -1.7], [0.0, 0.0, 0.8], 0.42, 0.45), 0.05));
        trim.push(add(k.cone([0.0, 0.0, 0.8], [0.0, 0.0, 2.0], 0.42, 0.52), 0.05));
    }
    let mut o = vec![add(t.cone([-2.7, 0.1, 4.7], [2.7, 0.1, 4.7], 1.55, 1.55), 0.4), add(shirt, 0.35)];
    o.extend(trim);
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let (g, t, l) = (scene(), trunk(), hoof_frame());
    let (c, h, head, blow) = hammer_line();
    let r = cfg.r_haft(0.45);
    // farrier's hammer: round face, claw
    let mut o = vec![
        add(Cone(c - h * 1.9, head + h * 0.6, r, r), 0.05),
        add(Sphere(c - h * 1.9, r * 1.35), 0.1),
        add(Cone(head - blow * 0.5, head + blow * 0.7, 0.72, 0.66), 0.05),
        add(Disc(head + blow * 0.6, head + blow * 1.45, 0.85, 0.12), 0.06),
    ];
    let side = blow.cross(h).unit();
    for s in SIDES {
        o.push(add(curve(&[head - blow * 0.3 + side * (0.25 * s), head - blow * 1.2 + side * (0.4 * s) + h * 0.1, head - blow * 2.0 + side * (0.5 * s) - h * 0.45], &[0.45, 0.38, cfg.pick(0.27, 0.45)]), 0.06));
    }
    // right: the hammer; left: the nail on the shoe
    let sole = l.dir(0.0, 0.0, 1.0);
    for (s, hand, axis, rh, pole) in [(-1.0, c, h * -1.0, r, g.dir(-1.0, 0.3, -0.6)), (1.0, l.at(NAIL) + sole * 1.25, sole, 0.3, g.dir(1.0, 0.2, -0.3))] {
        let sh = t.p(s * 3.2, 0.0, 4.7);
        let (e, w, out) = reach(sh, hand, axis, rh, pole, ARM);
        o.extend(sleeved(cfg, sh, e, w, 1.04));
        o.push(add(Cone(w, hand + out * (rh + 0.4), 0.7, 0.62), 0.2));
        o.extend(grip(cfg, hand, axis.unit(), out, rh, 1.12, s));
        // leather band round the wrist
        o.push(add(hoop(mix(e, w, 0.86), w - e, 0.68, cfg.pick(0.36, 0.46)), 0.1));
    }
    o
}

/// Eyes turned up to the tail, nails between the teeth, a beard cropped short; bald, with a ring of hair.
fn head(cfg: &Cfg) -> Vec<Op> {
    let (t, l) = (trunk(), head_frame());
    let thin = |r: f64, f: f64| cfg.pick(r, f);
    let mut o = vec![add(Cone(t.p(0.0, 0.1, 5.8), l.p(0.0, 0.4, -1.0), 1.6, 1.5), 0.3)];
    o.extend(face(cfg, &l, Mouth::Grit, (-0.02, 0.2), (0.45, 0.62), 0.0));
    // short beard: a mass with rows of blunt locks
    o.push(add(l.ell([0.0, -0.95, -1.95], [1.55, 1.05, 0.8]), 0.25));
    for (row, (n, z, len)) in cfg.choose(vec![(9, -1.6, 1.15), (8, -2.2, 1.3)], vec![(6, -1.9, 1.3)]).into_iter().enumerate() {
        for a in linspace(-92.0, 92.0, n) {
            let (s, c) = a.to_radians().sin_cos();
            let (x, y) = (1.62 * s, -0.55 - 1.35 * c);
            let k = 1.0 - 0.12 * row as f64;
            let up = 0.75 * s * s;
            o.push(add(l.tube(&[[x * k, y * k, z + up], [x * 1.12 * k, (y - 0.25 * c) * k, z + up - 0.5 * len], [x * 0.98 * k, (y - 0.3 * c) * k, z + up - len]], &[0.4, 0.42, thin(0.27, 0.5)]), 0.08));
        }
    }
    for s in SIDES {
        // mustache, brows raised, hair round the back of the head
        o.push(add(l.tube(&[[s * 0.15, -2.3, -0.95], [s * 0.75, -2.15, -1.0], [s * 1.35, -1.75, -1.45], [s * 1.55, -1.45, -1.9]], &[thin(0.3, 0.38), thin(0.36, 0.42), thin(0.24, 0.35)]), 0.06));
        o.push(add(l.tube(&[[s * 0.25, -2.0, 0.72], [s * 0.85, -1.98, 1.08], [s * 1.5, -1.5, 0.75]], &[thin(0.27, 0.34), thin(0.3, 0.36), thin(0.18, 0.3)]), 0.08));
        for (i, a) in linspace(100.0, 172.0, cfg.choose(5, 3)).enumerate() {
            let (n, c) = f64::to_radians(a).sin_cos();
            let (x, y) = (1.86 * n * s, 0.1 - 2.02 * c);
            o.push(add(l.tube(&[[x, y, 0.55], [x * 1.1, y * 1.08, -0.3], [x * 1.06, y * 1.12, -1.3 - 0.15 * (i % 2) as f64]], &[0.42, 0.52, thin(0.3, 0.5)]), 0.1));
        }
    }
    // nails in the mouth, heads outward
    for (x, z) in cfg.choose(vec![(-0.42, -0.1), (0.05, -0.25), (0.46, -0.05)], vec![(-0.4, -0.1), (0.42, -0.15)]) {
        let (a, b) = ([x * 0.9, -1.9, -1.25], [x * 1.9, -3.25, -1.3 + z]);
        o.push(add(l.cone(a, b, thin(0.22, 0.4), thin(0.22, 0.4)), 0.03));
        o.push(add(l.sphere(b, thin(0.34, 0.46)), 0.03));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = turf(cfg, DIAM, 1853, &[(-10.4, 0.6), (10.2, 1.4), (6.0, -9.0), (-3.2, 10.4)]);
    ops.extend(screen(cfg));
    ops.extend(anvil(cfg));
    ops.extend(coals(cfg));
    ops.extend(dropped(cfg));
    ops.extend(legs(cfg));
    ops.extend(clothes(cfg));
    ops.extend(head(cfg));
    ops.extend(horse(cfg));
    ops.extend(arms(cfg));
    ops.extend(tail(cfg));
    let crown = head_frame().p(0.0, 0.1, 2.4)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
