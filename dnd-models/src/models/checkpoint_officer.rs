//! Checkpoint Officer (#1812), human, Medium NPC, 25 mm base: at arm's length he compares a wanted portrait with the traveler
//! before him, eyes narrowed. The portrait shows a cat with a notched ear. She sits on the notice board behind him.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::city::brows;
use crate::kits::folk::*;
use crate::kits::kimono::{collar, obi, sleeve};
use crate::kits::samurai::*;
use crate::kits::temple_folk::{paved, PAVE};
use crate::sdf::{add, sub, Cone, Ellipsoid, Op};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const SIDES: [f64; 2] = [-1.0, 1.0];

fn stand() -> Local {
    Local(at(0.0, 0.2, PAVE - 0.05), rot(0.0, 0.0, 6.0), 1.0)
}
/// Trunk from the pelvis up, held stiffly.
fn trunk() -> Local {
    let b = stand();
    Local(b.p(0.0, 0.0, 7.6), b.r * rot(-2.0, 0.0, 0.0), 0.93)
}
/// Turned half toward the portrait; the eyes have gone back to the traveler.
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.45, 11.1), rot(4.0, 0.0, 22.0), 0.93)
}
fn portrait_hand() -> V3 {
    stand().p(4.9, -6.0, 14.3)
}
/// The portrait: origin on its lower roller, z up, -y away from his face, x to his right.
fn portrait() -> Local {
    let c = portrait_hand();
    let to = (head_frame().c - c).with_z(0.0).unit();
    let y = to * -1.0;
    Local(c, M3([y.cross(UP), y, UP]) * rot(5.0, 0.0, 0.0), 1.0)
}
/// Forked staff: the hand on it, and its way up.
fn staff() -> (V3, V3) {
    let b = stand();
    (b.p(-5.2, -3.0, 11.2), b.dir(-0.03, 0.02, 1.0))
}

/// Notice board under a little roof, at his right behind him.
fn board() -> Local {
    Local(at(-3.4, 7.4, PAVE - 0.1), rot(0.0, 0.0, -14.0), 1.0)
}

fn notice_board(cfg: &Cfg) -> Vec<Op> {
    let b = board();
    let r = cfg.pick(0.52, 0.6);
    let mut o = Vec::new();
    for s in SIDES {
        o.push(add(b.cuboid([s * 3.0, 0.0, 5.5], [r, r, 5.9], 0.1), 0.05));
        o.push(add(b.cuboid([s * 3.0, 0.0, 0.1], [0.95, 0.95, 0.4], 0.12), 0.05));
    }
    let th = cfg.pick(0.42, 0.52);
    o.push(add(b.cuboid([0.0, 0.0, 7.3], [2.9, th, 2.7], 0.08), 0.04));
    for z in [4.5, 10.1] {
        o.push(add(b.cuboid([0.0, 0.0, z], [3.6, th + 0.16, 0.38], 0.1), 0.05));
    }
    if !cfg.fdm {
        for z in [6.4, 8.2] {
            o.push(sub(b.cone([-2.4, -th - 0.02, z], [2.4, -th - 0.02, z], 0.08, 0.08), 0.03)); // joints of the planks
        }
    }
    // notices, the wanted ones with a face
    let f = th + 0.06;
    for (x, z, w, h, tilt) in [(-1.75, 7.5, 0.85, 1.55, 3.0), (0.35, 7.7, 0.95, 1.35, -5.0), (2.05, 7.1, 0.62, 1.2, 4.0)] {
        o.push(add(b.cuboid_r([x, -f, z], [w, cfg.pick(0.16, 0.26), h], 0.05, rot(0.0, tilt, 0.0)), 0.02));
        let y = -f - cfg.pick(0.17, 0.27);
        for u in cfg.choose(vec![-0.5, 0.0, 0.5], vec![-0.35, 0.35]) {
            // columns of writing
            o.push(sub(b.cone([x + u * w, y, z + 0.7 * h], [x + u * w, y, z - h * (0.65 - 0.4 * (u * 7.0).sin().abs())], cfg.pick(0.09, 0.16), cfg.pick(0.09, 0.16)), 0.03));
        }
    }
    // roof of two slopes, front and back
    for s in SIDES {
        let m = rot(s * -24.0, 0.0, 0.0);
        o.push(add(b.cuboid_r([0.0, s * 0.72, 11.5], [4.0, 0.98, 0.34], 0.1, m), 0.05));
    }
    o.push(add(b.cone([-4.0, 0.0, 11.85], [4.0, 0.0, 11.85], 0.46, 0.46), 0.05));
    o.push(add(b.cuboid([0.0, 0.0, 11.1], [3.5, 0.6, 0.5], 0.1), 0.05));
    o
}

/// The cat, sitting on the ridge as if nothing had happened.
fn cat(cfg: &Cfg) -> Vec<Op> {
    let b = board();
    let c = Local(b.p(-1.7, 0.0, 12.0), rot(0.0, 0.0, 12.0), 1.0);
    let mut o = vec![
        add(union![0.6; c.ell([0.0, 0.45, 0.95], [1.05, 1.1, 1.15]), c.ell([0.0, -0.1, 2.0], [0.75, 0.75, 1.05])], 0.1),
        // tail, hanging down over the front of the roof
        add(c.tube(&[[0.7, 0.9, 0.5], [1.5, 0.3, 0.35], [1.85, -0.75, 0.1], [1.9, -1.35, -0.7], [1.75, -1.4, -1.5]], &[0.44, 0.46, 0.46, 0.46, cfg.pick(0.38, 0.5)]), 0.1),
    ];
    for s in SIDES {
        o.push(add(c.cone([s * 0.4, -0.55, 1.6], [s * 0.36, -0.85, 0.2], 0.42, 0.42), 0.08));
        o.push(add(c.ell([s * 0.38, -1.02, 0.12], [0.38, 0.5, 0.32]), 0.06));
        o.push(add(c.ell([s * 0.9, 0.15, 0.65], [0.5, 0.95, 0.75]), 0.12)); // haunch
    }
    let l = Local(c.p(0.0, -0.4, 3.35), c.r * rot(2.0, 0.0, 14.0), 0.95);
    o.push(add(l.ell([0.0, 0.0, 0.0], [1.22, 1.02, 1.0]), 0.12));
    o.push(add(l.ell([0.0, -0.85, -0.3], [0.62, 0.45, 0.4]), 0.12));
    o.push(add(l.sphere([0.0, -1.27, -0.12], cfg.pick(0.17, 0.27)), 0.05));
    for s in SIDES {
        o.push(add(l.cone([s * 0.72, 0.05, 0.6], [s * 1.0, 0.1, 1.5], 0.52, cfg.pick(0.28, 0.46)), 0.1));
        if !cfg.fdm {
            // half-closed eyes, no conscience
            o.push(add(l.ell([s * 0.46, -0.84, 0.15], [0.28, 0.2, 0.22]), 0.03));
            o.push(sub(l.cone([s * 0.26, -1.06, 0.13], [s * 0.68, -0.98, 0.17], 0.09, 0.09), 0.02));
        }
    }
    // the notch in her left ear
    o.push(sub(l.sphere([1.5, 0.05, 1.2], cfg.pick(0.32, 0.4)), 0.03));
    o
}

/// Barrier: a post, the bar with its painted rings, the forked rest at the other end.
fn barrier(cfg: &Cfg) -> Vec<Op> {
    let (p, q) = (at(6.6, 6.6, PAVE), at(9.6, -2.6, PAVE));
    let mut o = vec![
        add(Disc(p - UP * 0.4, p + UP * 6.9, 0.98, 0.2), 0.05),
        add(Cone(p + UP * 6.8, p + UP * 7.4, 0.95, 0.35), 0.08),
        add(Cone(q - UP * 0.4, q + UP * 3.9, 0.62, 0.58), 0.05),
    ];
    let (a, b) = (p + UP * 4.9 - (q - p).unit() * 1.5, q + UP * 4.6 + (q - p).with_z(0.0).unit() * 0.9);
    let d = (b - a).unit();
    let r = cfg.pick(0.62, 0.7);
    o.push(add(Disc(a, b, r, 0.12), 0.05));
    for t in linspace(0.3, 0.86, 4) {
        o.push(add(Disc(mix(a, b, t) - d * 0.42, mix(a, b, t) + d * 0.42, r + cfg.pick(0.13, 0.18), 0.08), 0.03));
    }
    // horns of the rest
    let side = d.cross(UP).unit();
    for s in SIDES {
        o.push(add(curve(&[q + UP * 3.6, q + side * (0.95 * s) + UP * 4.1, q + side * (1.05 * s) + UP * 5.5], &[0.5, 0.5, cfg.pick(0.4, 0.5)]), 0.1));
    }
    // rope that ties the bar to the post
    for (z, t) in [(4.3, 0.15), (5.5, -0.15)] {
        o.push(add(hoop(p + UP * z, UP + side * t, 0.98, cfg.pick(0.32, 0.44)), 0.05));
    }
    o
}

/// Lines of the cat on the portrait; they show through the paper, so both sides have them.
fn drawing(cfg: &Cfg, f: &Local, y: f64) -> Vec<Op> {
    let w = cfg.pick(0.13, 0.22);
    let z0 = 2.35;
    let q = |x: f64, z: f64| [x, y, z0 + z];
    let mut o = vec![
        // round of the cheeks, ears; a piece is missing from the left one
        sub(f.tube(&linspace(-2.45, 2.45, 11).map(|a: f64| q(1.12 * a.sin(), -0.15 - 0.95 * a.cos())).collect::<Vec<_>>(), &[w]), 0.03),
        sub(f.tube(&[q(-0.72, 0.6), q(-0.95, 1.45)], &[w]), 0.03),
        sub(f.tube(&[q(-0.95, 1.45), q(-0.25, 0.8)], &[w]), 0.03),
        sub(f.tube(&[q(-0.25, 0.8), q(0.25, 0.8)], &[w]), 0.03),
        sub(f.tube(&[q(0.25, 0.8), q(0.85, 1.45)], &[w]), 0.03),
        sub(f.tube(&[q(0.85, 1.45), q(0.72, 1.1)], &[w]), 0.03),
        sub(f.tube(&[q(0.72, 1.1), q(1.02, 1.0)], &[w]), 0.03),
        sub(f.tube(&[q(1.02, 1.0), q(0.72, 0.6)], &[w]), 0.03),
    ];
    for s in SIDES {
        o.push(sub(f.tube(&[q(s * 0.25, 0.05), q(s * 0.65, 0.12)], &[w]), 0.03));
        if !cfg.fdm {
            for dz in [-0.12, 0.1] {
                o.push(sub(f.tube(&[q(s * 0.55, -0.45 + dz), q(s * 1.5, -0.45 + 2.4 * dz)], &[0.08]), 0.02));
            }
        }
    }
    o.push(sub(f.sphere(q(0.0, -0.32), cfg.pick(0.16, 0.24)), 0.03));
    o
}

fn wanted(cfg: &Cfg) -> Vec<Op> {
    let f = portrait();
    let th = cfg.pick(0.34, 0.5);
    let r = cfg.pick(0.42, 0.52);
    let mut o = vec![
        add(f.cuboid([0.0, 0.0, 2.3], [1.85, th, 2.3], 0.1), 0.04),
        add(f.cone([-2.3, 0.0, 0.0], [2.3, 0.0, 0.0], r, r), 0.05),
        add(f.cone([-2.2, 0.0, 4.7], [2.2, 0.0, 4.7], r, r), 0.05),
    ];
    for s in SIDES {
        for (x, z) in [(2.3, 0.0), (2.2, 4.7)] {
            o.push(add(f.sphere([s * x, 0.0, z], r + 0.12), 0.05));
        }
        o.extend(drawing(cfg, &f, s * (th + 0.02)));
    }
    o
}

/// Staff with a two-pronged fork for pinning people down, spikes below it.
fn forked_staff(cfg: &Cfg) -> Vec<Op> {
    let (c, d) = staff();
    let r = cfg.r_haft(0.5);
    let foot = c - d * ((c[2] - H - 0.2) / d[2]);
    let top = c + d * 8.6;
    let x = d.cross(v(0.35, -1.0, 0.0)).unit();
    let q = |a: f64, z: f64| top + x * a + d * z;
    let mut o = vec![
        add(Cone(foot, top, r, r), 0.05),
        add(Disc(foot, foot + d * 1.1, r + 0.16, 0.1), 0.04),
        add(Disc(top - d * 1.0, top + d * 0.1, r + 0.16, 0.1), 0.04),
        add(curve(&[q(-2.0, 3.0), q(-1.75, 1.6), q(-0.95, 0.45), q(0.0, 0.05), q(0.95, 0.45), q(1.75, 1.6), q(2.0, 3.0)], &[cfg.pick(0.42, 0.5), 0.52, 0.56, 0.52, cfg.pick(0.42, 0.5)]), 0.08),
    ];
    for s in SIDES {
        // the ends turn outward
        o.push(add(curve(&[q(s * 2.0, 2.9), q(s * 2.15, 3.35), q(s * 2.6, 3.6)], &[cfg.pick(0.42, 0.5), cfg.pick(0.38, 0.5), cfg.pick(0.3, 0.5)]), 0.05));
    }
    for (i, z) in cfg.choose(vec![-1.5, -2.2, -2.9, -3.6], vec![-1.8, -3.2]).into_iter().enumerate() {
        let n = if i % 2 == 0 { x } else { x.cross(d) };
        o.push(add(Cone(top + d * z - n * (r + 0.55), top + d * z + n * (r + 0.55), cfg.pick(0.24, 0.42), cfg.pick(0.24, 0.42)), 0.06));
    }
    o
}

/// Stiff vest: pleats that run from the sash up over the shoulders and stand out beyond them.
fn vest(cfg: &Cfg, t: &Local) -> Vec<Op> {
    let r = cfg.pick(0.46, 0.56);
    let n = cfg.choose(6, 5);
    let mut o = Vec::new();
    for s in SIDES {
        for u in linspace(0.0, 1.0, n) {
            let q = |a: f64, b: f64, y: f64, z: f64| [s * (a + (b - a) * u), y, z];
            let line = [
                q(0.55, 1.75, -2.45 + 0.35 * u * u, 1.9),
                q(1.15, 2.9, -2.5 + 0.9 * u * u, 5.2),
                q(1.5, 4.0, -1.75 + 1.0 * u, 7.9),
                q(1.55, 4.55, 0.1, 9.0 - 0.1 * u),
                q(1.5, 4.0, 1.9 - 1.0 * u, 7.9),
                q(1.15, 2.9, 2.35 - 0.8 * u * u, 5.2),
                q(0.55, 1.75, 2.25 - 0.3 * u * u, 1.9),
            ];
            o.push(add(t.tube(&line, &[0.8 * r, r, r, r, r, r, 0.8 * r]), 0.16));
        }
        // crest on the breast
        o.push(add(t.ell([s * 1.75, -2.55, 6.1], [0.62, 0.42, 0.62]), 0.05));
    }
    o.push(add(t.ell([0.0, 2.3, 7.0], [0.75, 0.5, 0.75]), 0.05));
    // the back is closed between the pleats
    o.push(add(union![0.4; t.cone([0.0, 1.75, 2.0], [0.0, 1.95, 6.8], 0.75, 0.95), t.cone([-1.2, 1.4, 7.6], [1.2, 1.4, 7.6], 0.8, 0.8)], 0.15));
    o
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (b, t, l) = (stand(), trunk(), head_frame());
    let g = || Gown {
        rows: vec![[-0.4, 2.4, 2.05, 0.0, 0.0], [1.6, 2.35, 2.0, 0.0, 0.0], [4.2, 2.5, 2.0, 0.0, 0.0], [6.4, 2.65, 1.85, 0.0, 0.0], [7.9, 2.25, 1.55, 0.0, 0.15], [8.9, 1.2, 1.05, 0.0, 0.2]],
        folds: |_: f64, _: f64| 0.0,
        frame: t,
    };
    let mut o = pleated_trousers(cfg, &b);
    o.push(add(g(), 0.2));
    o.push(add(Cone(t.p(0.0, 0.1, 8.0), l.p(0.0, 0.4, -1.2), 1.15, 1.08), 0.25));
    o.extend(collar(cfg, &g(), 8.6, 3.0));
    o.extend(obi(cfg, g(), 0.7, 2.3, 0.3));
    o.extend(vest(cfg, &t));

    // left arm out straight, the lower roller of the portrait in the fist
    let f = portrait();
    let sh = t.p(2.6, 0.1, 7.5);
    let (arm, hand) = grasp(cfg, sh, f.c, f.dir(-1.0, 0.0, 0.0), cfg.pick(0.42, 0.52), 1.0, 0.98, b.dir(0.5, 0.3, -1.0));
    o.extend(sleeve(cfg, arm, 0.62, 0.92, 2.6));
    o.extend(hand);
    // right hand on the staff
    let (c, d) = staff();
    let sh = t.p(-2.6, 0.1, 7.5);
    let (arm, hand) = grasp(cfg, sh, c, d, cfg.r_haft(0.5), -1.0, 0.98, b.dir(-0.6, 0.6, -1.0));
    o.extend(sleeve(cfg, arm, 0.62, 0.92, 2.6));
    o.extend(hand);
    // short sword in the sash
    o.extend(sword(cfg, &Sword { g: t.p(0.8, -3.1, 2.2), d: b.dir(0.48, 0.84, -0.26), hilt: 2.5, sheath: 7.2, drawn: 0.0 }));
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = face(cfg, &l, Mouth::Shut, (-0.14, 0.0), (0.6, 0.45), 0.5);
    o.extend(brows(cfg, &l, [(0.4, 0.62), (0.46, 0.86)], 0.24));
    for s in SIDES {
        // eyes narrowed to slits
        let z = if s > 0.0 { 0.24 } else { 0.19 };
        for (h, r) in cfg.choose(vec![(z, 0.17), (-0.2, 0.15)], vec![(0.26, 0.24)]) {
            o.push(add(l.tube(&[[s * 0.28, -1.98, 0.02 + 0.6 * h], [s * 0.72, -2.08, 0.04 + h], [s * 1.18, -1.8, 0.02 + 0.6 * h]], &[r]), 0.05));
        }
        // hair under the hat
        o.push(add(l.tube(&[[s * 1.85, -0.55, 0.8], [s * 1.98, -0.35, -0.1], [s * 1.75, 0.6, -0.9]], &[cfg.pick(0.32, 0.45)]), 0.12));
        // cord of the hat, tied under the chin
        o.push(add(l.tube(&[[s * 2.0, -0.75, 1.3], [s * 1.75, -1.0, -0.8], [s * 0.7, -1.4, -2.15], [0.0, -1.55, -2.4]], &[cfg.pick(0.29, 0.44)]), 0.06));
        o.push(add(l.tube(&[[0.0, -1.6, -2.4], [s * 0.35, -1.85, -2.9], [s * 0.5, -1.85, -3.3]], &[cfg.pick(0.31, 0.46)]), 0.06));
        // moustache
        o.push(add(l.tube(&[[s * 0.2, -2.28, -0.98], [s * 0.6, -2.18, -1.05], [s * 0.95, -1.9, -1.32]], &[cfg.pick(0.17, 0.3), cfg.pick(0.19, 0.32), cfg.pick(0.15, 0.3)]), 0.05));
    }
    o.push(add(l.ell([0.0, 0.5, 0.3], [1.95, 1.9, 2.0]), 0.15)); // hair behind
    // flat lacquered hat: a low cone with a rolled brim, a crest in front
    let h = Local(l.p(0.0, 0.15, 1.25), l.r * rot(3.0, 0.0, 0.0), l.s);
    o.push(add(h.disc([0.0, 0.0, 0.0], [0.0, 0.0, 1.75], 3.9, 0.75, 0.12), 0.05));
    o.push(add(hoop(h.p(0.0, 0.0, 0.12), h.r.0[2], 3.8 * h.s, cfg.pick(0.32, 0.44)), 0.06));
    o.push(add(h.ell([0.0, 0.0, 1.8], [0.85, 0.85, 0.35]), 0.06));
    o.push(add(h.sphere([0.0, 0.0, 2.15], cfg.pick(0.34, 0.46)), 0.06));
    let n = h.dir(0.0, -0.49, 0.87);
    o.push(add(Ellipsoid(h.p(0.0, -2.25, 0.98), v(0.72, 0.72, cfg.pick(0.32, 0.42)), basis(n, UP)), 0.05));
    if !cfg.fdm {
        for a in linspace(22.5, 337.5, 8) {
            let (s, c) = f64::to_radians(a).sin_cos();
            o.push(add(h.cone([1.0 * s, -1.0 * c, 1.62], [3.5 * s, -3.5 * c, 0.24], 0.16, 0.16), 0.08)); // seams
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![paved(cfg, DIAM, 4.6, 1812)];
    ops.extend(notice_board(cfg));
    ops.extend(cat(cfg));
    ops.extend(barrier(cfg));
    ops.extend(body(cfg));
    ops.extend(wanted(cfg));
    ops.extend(forked_staff(cfg));
    ops.extend(head(cfg));
    let crown = head_frame().p(0.0, 0.15, 3.9)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.11), DIAM)?, &[("crown", crown)])
}
