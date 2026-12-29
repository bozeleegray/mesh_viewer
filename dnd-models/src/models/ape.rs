//! Ape (#1086), Medium, 25 mm base: a gorilla has caught a knight and grooms him. He sits stiff between its feet while it
//! searches his hair; the louse it has found goes to its lips, little finger spread. Its young one has put on his helmet.
use crate::bases::{base_dims, heightfield, Style};
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::kits::limbs::FlatCone;
use crate::rng::Rng;
use crate::sdf::{add, rod, sub, Cone, Cuboid, Ellipsoid, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// The louse, between finger and thumb. Far over life size, so that it prints.
const LOUSE: V3 = v(-2.0, -4.6, 15.7);

/// The ape: joints of its limbs, right side first.
struct Pose {
    /// Shoulder, elbow, wrist.
    arms: [[V3; 3]; 2],
    /// Hip, knee, ankle.
    legs: [[V3; 3]; 2],
}

fn pose() -> Pose {
    let arm = |s: f64, wrist: V3| {
        let shoulder = at(4.9 * s, 3.3, 14.1);
        let (e, w) = two_bone(shoulder, wrist, 5.2, 4.9, v(s, 0.0, -0.8));
        [shoulder, e, w]
    };
    let leg = |s: f64| [at(3.0 * s, 3.5, 5.2), at(7.2 * s, -0.4, 6.7), at(7.3 * s, -2.0, 1.5)];
    Pose { arms: [arm(-1.0, at(-4.1, -3.0, 13.6)), arm(1.0, at(3.6, -1.2, 14.0))], legs: [leg(-1.0), leg(1.0)] }
}

/// Head of the ape, bent over its work.
fn head_frame() -> Local {
    Local(at(0.0, 0.8, 18.0), rot(16.0, 0.0, -5.0), 0.75)
}

fn trunk() -> Vec<Op> {
    vec![
        add(
            union![1.5; Ellipsoid(at(0.0, 4.0, 12.0), v(4.6, 3.3, 3.8), rot(12.0, 0.0, 0.0)), Ellipsoid(at(0.0, 3.8, 8.0), v(4.2, 3.6, 3.8), M3::ID),
                Ellipsoid(at(0.0, 4.9, 5.4), v(3.7, 3.1, 2.6), M3::ID), Cone(at(0.0, 4.2, 14.0), at(0.0, 2.2, 18.0), 3.0, 2.2)],
            0.2,
        ),
        // bare breast
        add(union![0.4; Ellipsoid(at(-1.9, 1.2, 12.4), v(2.0, 1.1, 1.6), M3::ID), Ellipsoid(at(1.9, 1.2, 12.4), v(2.0, 1.1, 1.6), M3::ID)], 0.4),
    ]
}

fn arm([s, e, w]: [V3; 3]) -> Vec<Op> {
    let (u, d) = ((e - s).unit(), (w - e).unit());
    vec![add(
        union![0.7; Sphere(s, 2.0), Ellipsoid(mix(s, e, 0.42), v(1.75, 1.75, 2.8), basis(u, UP)), Cone(s, e, 1.6, 1.25),
            Ellipsoid(mix(e, w, 0.36), v(1.6, 1.6, 2.6), basis(d, UP)), Cone(e, w, 1.3, 0.95)],
        0.8,
    )]
}

fn leg([h, k, a]: [V3; 3]) -> Vec<Op> {
    vec![add(union![0.8; Ellipsoid(mix(h, k, 0.45), v(1.9, 2.1, 3.6), basis(k - h, UP)), Cone(h, k, 2.1, 1.6), Cone(k, a, 1.5, 1.0), Ellipsoid(mix(k, a, 0.38), v(1.45, 1.6, 2.0), basis(a - k, v(0.0, 1.0, 0.0)))], 0.8)]
}

/// Hand with fingers bent by the given angles (first to little finger) toward the palm side n. `thumb`: the side of the
/// thumb, +1 for a right hand. `tips`: where the first finger and the thumb end, if they hold something.
#[allow(clippy::too_many_arguments)]
fn hand(cfg: &Cfg, w: V3, d: V3, n: V3, thumb: f64, bend: [f64; 4], fan: f64, tips: Option<[V3; 2]>) -> Vec<Op> {
    let d = d.unit();
    let n = n.perp(d);
    let a = d.cross(n) * thumb;
    let r = cfg.pick(0.42, 0.52);
    let mut o = vec![add(union![0.4; Ellipsoid(w + d * 0.95, v(1.3, 0.62, 1.35), M3([a, d.cross(a), d])), Sphere(w, 0.9)], 0.3)];
    for (i, b) in bend.into_iter().enumerate() {
        let x = 1.5 - i as f64;
        let k = w + d * (1.75 - 0.1 * x * x) + a * (0.66 * x);
        let ahead = (d + a * (fan * x)).unit();
        let long = 1.15 - 0.09 * (x - 0.5).abs();
        let (m, e) = match tips {
            Some([tip, _]) if i == 0 => (mix(k, tip, 0.5) - n * 0.55, tip),
            _ => {
                let m = k + (ahead * (0.5 * b).cos() + n * (0.5 * b).sin()) * long;
                (m, m + (ahead * (1.4 * b).cos() + n * (1.4 * b).sin()) * long)
            }
        };
        o.push(add(curve(&[k - d * 0.4, k, m, e], &[r, r * 1.1, r, r * 0.92]), 0.08));
    }
    let k = w + d * 0.6 + a * 0.95 + n * 0.15;
    let e = tips.map_or(k + d * 1.1 + a * 0.6 + n * 0.8, |t| t[1]);
    o.push(add(curve(&[k - a * 0.3, mix(k, e, 0.5) + a * 0.3, e], &[r * 1.25, r * 1.1, r]), 0.12));
    o
}

/// Grasping foot on the ground: four toes and a big toe set off to the inside.
fn foot(cfg: &Cfg, ankle: V3, side: f64) -> Vec<Op> {
    let f = v(0.5 * side, -0.87, 0.0).unit();
    let a = v(-side, 0.0, 0.0).perp(f); // to the inside
    let m = M3([f.cross(UP), f, UP]);
    let q = |x: f64, y: f64, z: f64| ankle + a * x + f * y + UP * (z - 1.5);
    let mut o = vec![add(union![0.5; Ellipsoid(q(0.0, -0.3, 0.75), v(1.05, 1.15, 0.95), m), Ellipsoid(q(0.0, 1.1, 0.7), v(1.35, 1.6, 0.75), m)], 0.4)];
    let r = cfg.pick(0.44, 0.54);
    for i in 0..4 {
        let x = 0.45 - 0.62 * f64::from(i);
        let back = 0.22 * f64::from(i);
        o.push(add(curve(&[q(x, 1.7 - back, 0.75), q(x * 1.1, 2.7 - back, 0.85), q(x * 1.15, 3.3 - back, 0.4)], &[r, r * 1.05, r]), 0.08));
    }
    o.push(add(curve(&[q(0.7, 0.3, 0.65), q(1.65, 1.1, 0.75), q(1.95, 2.0, 0.45)], &[r * 1.35, r * 1.25, r * 1.1]), 0.15));
    o
}

/// Face and skull of the ape: heavy brow, contented half-shut eyes, lips pushed out for the morsel.
fn head(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(l.ell([0.0, 0.6, 0.6], [3.4, 3.8, 3.4]), 0.8),
        add(l.cone([0.0, 0.4, 2.7], [0.0, 3.0, 3.4], 1.8, 2.0), 0.8), // crest
        add(l.ell([0.0, -2.7, -1.3], [2.5, 2.3, 1.9]), 0.6),
        add(l.ell([0.0, -2.3, -2.7], [2.0, 2.1, 1.25]), 0.5),
        add(l.tube(&[[-3.0, -1.4, 0.95], [-1.8, -3.0, 1.65], [0.0, -3.2, 1.35], [1.8, -3.0, 1.65], [3.0, -1.4, 0.95]], &[0.55, 0.74, 0.62, 0.74, 0.55]), 0.35),
        // pouting lips
        add(l.ell([0.0, -4.75, -1.75], [1.15, 1.05, 0.55]), 0.3),
        add(l.ell([0.0, -4.5, -2.75], [1.05, 0.95, 0.52]), 0.3),
        sub(l.ell([0.0, -5.5, -2.25], [0.66, 0.9, 0.34]), 0.08),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 2.2, -2.1, -0.4], [1.2, 1.2, 0.95]), 0.4)); // cheekbone
        o.push(sub(l.ell([s * 1.4, -3.5, 0.35], [0.85, 0.75, 0.6]), 0.15));
        o.push(add(l.sphere([s * 1.4, -2.75, 0.35], 0.72), 0.05));
        // both pupils on the louse
        o.push(sub(l.sphere([s * 1.4 - 0.2, -3.5, 0.12], cfg.pick(0.24, 0.3)), 0.03));
        o.push(add(l.tube(&[[s * 0.75, -3.25, 0.62], [s * 1.4, -3.5, 0.78], [s * 2.1, -3.05, 0.55]], &[cfg.pick(0.27, 0.34)]), 0.08)); // upper lid
        o.push(add(l.tube(&[[s * 0.75, -3.2, -0.2], [s * 1.4, -3.4, -0.36], [s * 2.1, -2.9, -0.15]], &[cfg.pick(0.24, 0.3)]), 0.1));
        // broad flared nose
        o.push(add(l.tube(&[[s * 0.25, -4.2, 0.2], [s * 1.0, -4.55, -0.05], [s * 1.35, -4.6, -0.6], [s * 0.7, -5.0, -0.95]], &[cfg.pick(0.38, 0.42)]), 0.2));
        o.push(sub(l.ell([s * 0.62, -5.05, -0.5], [0.4, 0.65, 0.3]), 0.08));
        // the corner of the mouth, drawn up
        o.push(sub(l.tube(&[[s * 1.1, -4.75, -2.3], [s * 1.75, -4.1, -2.15], [s * 2.15, -3.2, -1.6]], &[cfg.pick(0.14, 0.2)]), 0.08));
        o.push(add(l.ell_r([s * 3.5, 0.5, 0.6], [0.6, 0.95, 1.1], rot(0.0, 0.0, s * 25.0)), 0.15));
        o.push(sub(l.ell([s * 4.15, 0.1, 0.65], [0.4, 0.45, 0.6]), 0.08));
    }
    o
}

fn coat(cfg: &Cfg, q: &Pose, l: &Local) -> Vec<Op> {
    let down = v(0.0, 0.25, -1.0);
    let mut o = pelt(cfg, &field(cfg, &trunk(), 0.16), &[at(0.0, 4.8, 3.6), at(0.0, 4.2, 8.0), at(0.0, 4.2, 12.0), at(0.0, 3.2, 16.0)], 0.85, (0.4, 1.5), 861, |_, n| down + n * 0.12, |p| p[1] > 2.4);
    for (i, a) in q.arms.iter().enumerate() {
        let ([s, e, w], f) = (*a, field(cfg, &arm(*a), 0.16));
        // the hair of the forearm runs back to the elbow
        let (u, back) = ((e - s).unit(), (e - w).unit());
        o.extend(pelt(cfg, &f, &[s, mix(s, e, 0.5), mix(s, e, 0.95)], 0.8, (0.4, 1.5), 863 + i as u64, |_, _| u - UP * 0.4, |_| true));
        o.extend(pelt(cfg, &f, &[mix(e, w, 0.1), mix(e, w, 0.5), mix(e, w, 0.9)], 0.75, (0.38, 1.5), 865 + i as u64, |_, _| back - UP * 0.55, |_| true));
    }
    for (i, a) in q.legs.iter().enumerate() {
        let ([h, k, j], f) = (*a, field(cfg, &leg(*a), 0.16));
        o.extend(pelt(cfg, &f, &[mix(h, k, 0.2), mix(h, k, 0.6), k], 0.8, (0.39, 1.3), 867 + i as u64, |_, _| (k - h).unit() - UP * 0.5, |_| true));
        o.extend(pelt(cfg, &f, &[k, mix(k, j, 0.5), mix(k, j, 0.85)], 0.75, (0.38, 1.2), 869 + i as u64, |_, _| (j - k).unit(), |p| p[2] > H + 2.0));
    }
    // cap of short hair behind the brow
    let skull = vec![add(l.ell([0.0, 0.6, 0.6], [3.4, 3.8, 3.4]), 0.0), add(l.cone([0.0, 0.4, 2.7], [0.0, 3.0, 3.4], 1.8, 2.0), 0.8)];
    let (nape, face) = (l.dir(0.0, 1.0, -0.25), *l);
    o.extend(pelt(cfg, &field(cfg, &skull, 0.16), &[l.p(0.0, -2.0, 1.0), l.p(0.0, 0.5, 1.0), l.p(0.0, 3.4, 0.6)], 0.62, (0.34, 1.0), 871, |_, _| nape, move |p| {
        let q = face.local(p);
        (q[2] > 1.9 && q[1] > -2.0) || (q[1] > -0.3 && (q[0].abs() < 2.9 || q[1] > 1.6 || q[2] < -0.6))
    }));
    o
}

/// The louse, legs kicking.
fn louse(cfg: &Cfg) -> Vec<Op> {
    let c = LOUSE + UP * H;
    let m = rot(20.0, 15.0, -25.0);
    let mut o = vec![add(Ellipsoid(c, v(0.52, 0.78, 0.45), m), 0.02), add(Sphere(c + m * v(0.0, -0.85, 0.05), cfg.pick(0.36, 0.45)), 0.05)];
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            for (y, dy) in [(-0.4, -0.45), (0.1, 0.0), (0.5, 0.4)] {
                o.push(add(Cone(c + m * v(0.3 * s, y, 0.0), c + m * v(1.05 * s, y + dy, -0.15), 0.3, 0.27), 0.03));
            }
        }
    }
    o
}

/// The knight: seated on the ground, knees drawn up, hands on his knees.
fn knight(cfg: &Cfg) -> Vec<Op> {
    let ridge = |a: f64, z: f64| if z > 3.6 { 0.2 * (-(a / 0.16).powi(2)).exp() } else { 0.0 };
    let plate = Gown {
        rows: vec![[0.2, 2.3, 1.9, 0.0, 0.0], [1.6, 2.3, 1.9, 0.0, 0.0], [3.3, 1.95, 1.5, 0.0, 0.0], [5.8, 2.6, 1.95, 0.0, 0.0], [7.4, 2.35, 1.65, 0.0, 0.0], [8.6, 1.15, 1.05, 0.0, 0.0]],
        folds: ridge,
        frame: Local(at(0.0, -1.7, 0.0), M3::ID, 1.0),
    };
    let band = cfg.pick(0.3, 0.42);
    let mut o = Vec::new();
    for z in [1.0, 2.1, 3.3] {
        o.push(add(plate.band(-180.0, 180.0, z, 0.05, band), 0.06));
    }
    o.push(add(plate.band(-180.0, 180.0, 8.1, 0.1, band + 0.05), 0.06));
    // buckle and rivets
    let (b, out) = plate.on(0.0, 3.3, 0.25);
    o.push(add(Cuboid(b, v(0.62, 0.3, 0.55), 0.12, basis(UP, out)), 0.04));
    if !cfg.fdm {
        for a in [-62.0, -38.0, 38.0, 62.0] {
            o.push(add(Sphere(plate.on(a, 7.1, 0.0).0, 0.3), 0.03));
        }
    }
    o.insert(0, add(plate, 0.05));
    o.push(add(rod(at(0.0, -1.9, 8.0), at(0.0, -2.2, 9.6), 1.05), 0.15));
    for s in [-1.0, 1.0] {
        // legs in plate
        let (hip, knee, ankle) = (at(1.2 * s, -2.2, 1.6), at(2.5 * s, -5.9, 5.0), at(2.3 * s, -7.8, 1.05));
        o.push(add(Cone(hip, knee, 1.35, 1.0), 0.15));
        o.push(add(union![0.3; Cone(knee, ankle, 0.95, 0.78), Ellipsoid(mix(knee, ankle, 0.4), v(1.0, 1.05, 1.6), basis(ankle - knee, v(0.0, 1.0, 0.0)))], 0.05));
        o.push(add(Ellipsoid(knee, v(1.12, 1.2, 1.2), M3::ID), 0.04));
        o.push(add(Ellipsoid(knee + v(0.95 * s, 0.1, 0.0), v(0.35, 0.8, 0.8), M3::ID), 0.04)); // wing of the knee plate
        o.push(add(hoop(mix(hip, knee, 0.72), knee - hip, 1.12, band), 0.05));
        o.push(add(hoop(mix(knee, ankle, 0.3), ankle - knee, 1.02, band), 0.05));
        let toes = v(0.15 * s, -1.0, 0.0);
        o.extend(shoe(ankle, toes, 0.85));
        // arms: mail, elbow cup, vambrace, gauntlet
        let shoulder = at(2.7 * s, -1.8, 7.4);
        let (e, w) = two_bone(shoulder, at(2.75 * s, -4.6, 6.4), 2.3, 2.3, v(s, 0.4, -0.7));
        o.push(add(Cone(shoulder, e, 1.0, 0.8), 0.1));
        o.push(add(Cone(e, w, 0.8, 0.72), 0.06));
        o.push(add(Sphere(e, 0.98), 0.05));
        o.push(add(hoop(mix(e, w, 0.8), w - e, 0.82, band), 0.05)); // cuff
        let up = v(0.6 * s, 0.05, 1.0).unit();
        for (t, r) in [(0.0, 1.55), (0.95, 1.4)] {
            let c = shoulder + v(0.2 * s, 0.0, 0.35) - up * t + v(0.35 * s * t, 0.0, 0.0);
            o.push(add(Ellipsoid(c, v(r, r * 1.05, 0.85), basis(up, v(0.0, 1.0, 0.0))), 0.04));
        }
        // the grip on the knee
        let c = at(2.6 * s, -5.6, 6.2);
        o.push(add(union![0.3; Ellipsoid(c, v(0.95, 1.15, 0.5), rot(12.0, 0.0, 0.0)), Sphere(w, 0.72)], 0.05));
        let r = cfg.pick(0.32, 0.5);
        let xs: &[f64] = if cfg.fdm { &[-0.7, 0.2] } else { &[-0.85, -0.28, 0.29, 0.86] };
        for &x in xs {
            let q = |y: f64, z: f64| at(2.6 * s + x, y, z);
            o.push(add(curve(&[q(-6.2, 6.3), q(-6.85, 5.95), q(-7.15, 5.2), q(-7.05, 4.6)], &[r, r, r]), 0.04));
        }
    }
    // face: teeth clenched, eyes rolled up to the hands in his hair
    let l = Local(at(0.0, -2.5, 10.55), rot(-3.0, 0.0, 3.0), 0.93);
    o.extend(face(cfg, &l, Mouth::Grit, (0.0, 0.2), (0.5, 0.42), 0.4));
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 0.25, -2.12, 0.98], [s * 0.75, -2.08, 0.82], [s * 1.35, -1.6, 0.5]], &[cfg.pick(0.24, 0.32), cfg.pick(0.28, 0.35), cfg.pick(0.22, 0.32)]), 0.05)); // brows, inner ends up
    }
    // a drop of sweat
    o.push(add(l.cone([-1.5, -1.45, 0.75], [-1.45, -1.35, 1.3], 0.3, 0.2), 0.03));
    o.extend(hair(cfg, &l));
    o
}

/// The knight's hair: a parting down the middle, combed locks at the sides, and tufts where the search has been.
fn hair(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![add(l.ell([0.0, 0.6, 0.75], [1.95, 1.85, 1.95]), 0.1)];
    let mut rng = Rng::new(872);
    for s in [-1.0, 1.0] {
        for (i, y) in linspace(-1.1, 1.9, if cfg.fdm { 4 } else { 7 }).enumerate() {
            let low = if i == 0 { 0.5 } else { -1.3 - 0.12 * i as f64 };
            let x = (1.0 - ((y - 0.5) / 2.3f64).powi(2)).sqrt();
            let pts = [[s * 0.12, y, 2.45 - 0.1 * (y - 0.5).powi(2)], [s * 1.25 * x, y + 0.05, 2.1 - 0.1 * (y - 0.5).powi(2)], [s * 2.0 * x, y + 0.2, 0.85], [s * 2.05 * x, y + 0.35 + rng.uniform(-0.1, 0.2), low]];
            o.extend(lock(cfg, l, &pts, [0.0, 1.0, 0.0], 0.28, 2, (0.27, 0.27), 0.06));
        }
    }
    // on his right side it stands on end
    for (x, y, dx, dy) in [(-0.5, -0.9, -0.3, -0.5), (-1.0, -0.2, -0.7, -0.2), (-0.7, 0.6, -0.4, 0.3), (-1.3, 0.8, -0.9, 0.2), (-0.2, -0.3, 0.1, -0.3)] {
        let r = cfg.pick(0.34, 0.5);
        o.push(add(l.tube(&[[x, y, 1.9], [x + 0.35 * dx, y + 0.35 * dy, 2.75], [x + dx, y + dy, 3.4]], &[r * 1.2, r, cfg.pick(0.29, 0.48)]), 0.08));
    }
    o
}

/// The young ape: sits with a banana, lost in the knight's helmet.
fn young(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(5.5, -6.9, 0.0), rot(0.0, 0.0, -12.0), 1.0);
    let r = cfg.pick(0.52, 0.56);
    let mut o = vec![add(union![0.5; l.ell([0.0, 0.2, 1.7], [1.45, 1.3, 1.75]), l.sphere([0.0, 0.2, 3.9], 1.2)], 0.1)];
    let h = Local(l.p(0.0, -0.05, 4.0), l.r * rot(0.0, 9.0, 0.0), 1.0);
    // open helmet with a comb and a brow band, far too large
    o.push(add(h.ell([0.0, 0.3, 1.05], [1.95, 2.05, 1.75]), 0.0));
    o.push(sub(h.ell([0.0, -1.95, 0.0], [0.98, 1.25, 0.85]), 0.05));
    o.push(add(h.tube(&[[-1.75, 0.6, 0.6], [-1.4, -1.0, 0.85], [0.0, -1.75, 1.0], [1.4, -1.0, 0.85], [1.75, 0.6, 0.6]], &[cfg.pick(0.32, 0.44)]), 0.05));
    o.push(add(h.tube(&[[0.0, -1.35, 2.0], [0.0, -0.4, 2.75], [0.0, 0.9, 2.75], [0.0, 2.1, 1.7]], &[cfg.pick(0.34, 0.48)]), 0.06));
    // a feather, bent by its new owner
    let quill = [h.p(0.0, 1.4, 2.4), h.p(0.2, 2.1, 3.7), h.p(0.7, 3.2, 3.6), h.p(1.0, 3.7, 2.4)];
    o.push(add(curve(&quill, &[0.4, cfg.pick(0.6, 0.65), 0.6, cfg.pick(0.32, 0.48)]), 0.08));
    // its face in the opening
    o.push(add(l.sphere([0.0, 0.0, 3.9], 1.3), 0.05));
    o.push(add(h.ell([0.0, -0.95, -0.35], [0.85, 0.72, 0.62]), 0.2)); // muzzle
    o.push(sub(h.tube(&[[-0.6, -1.5, -0.35], [0.0, -1.72, -0.55], [0.6, -1.5, -0.35]], &[cfg.pick(0.12, 0.18)]), 0.04)); // smile
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([s * 0.5, -1.12, 0.3], cfg.pick(0.36, 0.4)), 0.04));
        o.push(sub(h.sphere([s * 0.45, -1.5, 0.34], cfg.pick(0.15, 0.2)), 0.02));
        // legs stretched out, soles to the front
        o.push(add(l.tube(&[[s * 0.8, -0.2, 0.9], [s * 1.35, -1.2, 0.95], [s * 1.2, -2.0, 0.6]], &[0.72, 0.62, 0.55]), 0.15));
        o.push(add(l.ell([s * 1.2, -2.25, 0.75], [0.55, 0.4, 0.8]), 0.1));
    }
    // one hand on the rim, the other with the banana
    o.push(add(l.tube(&[[1.1, 0.0, 2.7], [2.3, -0.5, 3.1], [1.85, -0.75, 4.5]], &[r * 1.1, r, r]), 0.1));
    o.push(add(l.sphere([1.75, -0.8, 4.7], 0.58), 0.08));
    o.push(add(l.tube(&[[-1.1, 0.0, 2.7], [-1.6, -1.1, 2.0], [-0.7, -1.75, 2.35]], &[r * 1.1, r, r]), 0.1));
    o.push(add(l.sphere([-0.55, -1.8, 2.4], 0.58), 0.08));
    o.push(add(l.tube(&[[-0.5, -1.75, 1.2], [-0.35, -2.2, 2.1], [-0.15, -2.15, 3.05]], &[cfg.pick(0.34, 0.48), 0.5, cfg.pick(0.32, 0.46)]), 0.05));
    o
}

/// The knight's things: shield with bananas on it, sword in the ground behind.
fn gear(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-5.6, -7.3, 0.55), rot(5.0, -7.0, 20.0), 1.0);
    let mut o = vec![
        add(Disc(l.p(0.0, 0.0, -0.9), l.p(0.0, 0.0, 0.25), 2.5, 0.1), 0.05),
        add(hoop(l.p(0.0, 0.0, 0.25), l.r.0[2], 2.3, cfg.pick(0.32, 0.42)), 0.04),
        add(l.ell([0.0, 0.0, 0.25], [0.85, 0.85, 0.6]), 0.06),
    ];
    // a hand of bananas, joined at the stalk
    let stalk = [-1.5, 0.9, 0.95];
    o.push(add(l.cone([-1.5, 0.9, 0.3], [-1.65, 1.1, 1.5], 0.55, 0.42), 0.08));
    for (a, up) in if cfg.fdm { vec![(-95.0f64, 0.75), (-35.0, 0.8)] } else { vec![(-110.0, 0.65), (-72.0, 0.85), (-35.0, 0.85), (2.0, 0.65)] } {
        let (s, c) = a.to_radians().sin_cos();
        let p = |d: f64, z: f64| [stalk[0] + c * d, stalk[1] + s * d, z];
        o.push(add(l.tube(&[stalk, p(0.9, up + 0.25), p(1.9, up + 0.1), p(2.6, up + 0.45)], &[0.36, 0.5, 0.5, cfg.pick(0.31, 0.48)]), 0.05));
    }
    // sword: blade with a ridge, guard, grip, pommel
    let l = Local(at(8.3, 5.4, 0.0), rot(-4.0, -6.0, 35.0), 1.0);
    let half = cfg.pick(0.42, 0.55);
    o.push(add(FlatCone::new(l.p(0.0, 0.0, 7.6), l.p(0.0, 0.0, -0.4), 0.9, 0.72, 2.0 * half, l.r.0[0]).rounded(0.12), 0.05));
    o.push(add(l.cone([0.0, 0.0, 7.5], [0.0, 0.0, 1.0], half + 0.14, half), 0.1));
    o.push(add(l.tube(&[[-2.1, 0.0, 7.5], [0.0, 0.0, 7.8], [2.1, 0.0, 7.5]], &[0.5, 0.55, 0.5]), 0.08));
    o.push(add(l.cone([0.0, 0.0, 7.8], [0.0, 0.0, 10.4], 0.5, 0.48), 0.05));
    for z in [8.6, 9.2, 9.8] {
        o.push(add(hoop(l.p(0.0, 0.0, z), l.r.0[2], 0.46, cfg.pick(0.18, 0.24)), 0.05));
    }
    o.push(add(l.sphere([0.0, 0.0, 10.8], 0.8), 0.05));
    o
}

/// Rock for a seat, clods heaped round the sword, broad jungle leaves and grass.
fn place(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![
        add(boulder(at(0.0, 6.0, 0.0), v(5.4, 4.2, 3.5), rot(0.0, 0.0, 12.0), 873), 0.0),
        add(boulder(at(-4.8, 7.4, 0.0), v(2.9, 2.6, 2.0), rot(0.0, 8.0, 40.0), 874), 0.1),
        add(Ellipsoid(at(8.3, 5.4, 0.0), v(1.7, 1.6, 0.8), M3::ID), 0.2),
    ];
    let mut rng = Rng::new(875);
    let t = cfg.pick(0.7, 1.05);
    for (x, y, a, long, high) in [(-8.6, 4.0, 200.0f64, 3.0, 5.4), (-8.6, 4.4, 130.0, 2.8, 6.6), (-8.2, 4.6, 75.0, 2.6, 4.6), (4.6, 9.2, 60.0, 2.0, 5.0), (4.2, 9.2, 130.0, 2.2, 6.0)] {
        let (s, c) = a.to_radians().sin_cos();
        let d = v(c, s, 0.0);
        let p = |u: f64, z: f64| at(x, y, z) + d * u;
        // rises, widens, bends over
        let line = [p(0.0, -0.3), p(0.35, 0.55 * high), p(0.42 * long, 0.92 * high), p(0.8 * long, 0.72 * high)];
        let w = [0.5, 1.0, 1.15, 0.4];
        for i in 0..3 {
            o.push(add(FlatCone::new(line[i], line[i + 1], w[i], w[i + 1], t, d.cross(UP)).rounded(0.25), 0.15));
        }
        o.push(add(curve(&line, &[cfg.pick(0.46, 0.6), cfg.pick(0.42, 0.58), cfg.pick(0.4, 0.56), cfg.pick(0.36, 0.54)]), 0.12)); // rib
    }
    for (x, y) in [(-9.6, -1.0), (9.9, 1.6), (0.6, 10.6), (0.0, -10.4), (9.4, -6.0)] {
        for a in round(if cfg.fdm { 3 } else { 6 }, rng.uniform(0.0, 1.0)) {
            let d = v(a.cos(), a.sin(), 0.0);
            let h = rng.uniform(1.3, 2.3);
            o.push(add(curve(&[at(x, y, -0.1) + d * 0.3, at(x, y, h * 0.6) + d * 0.5, at(x, y, h) + d], &[cfg.pick(0.36, 0.52), cfg.pick(0.33, 0.52), cfg.pick(0.31, 0.5)]), 0.08));
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (q, l) = (pose(), head_frame());
    let relief = heightfield(Style::Earth, 1087);
    let mut o = vec![ground(base_dims(DIAM).2, 1.4, move |x, y| relief(x, y))];
    o.extend(place(cfg));
    o.extend(trunk());
    o.extend(q.arms.into_iter().flat_map(arm));
    o.extend(q.legs.into_iter().flat_map(leg));
    o.extend(coat(cfg, &q, &l));
    o.extend(head(cfg, &l));
    for (i, s) in [-1.0, 1.0].into_iter().enumerate() {
        o.extend(foot(cfg, q.legs[i][2], s));
    }
    o.extend(knight(cfg));
    // the right hand holds the louse, the left one parts the hair
    let c = LOUSE + UP * H;
    o.extend(hand(cfg, q.arms[0][2], v(0.59, -0.48, 0.65), v(0.6, 0.8, 0.0), 1.0, [0.0, 0.9, 0.5, 0.05], 0.12, Some([c + v(-0.35, -0.25, 0.1), c + v(-0.15, 0.35, 0.3)])));
    o.extend(hand(cfg, q.arms[1][2], v(-0.86, -0.4, -0.15), v(-0.3, -0.05, -0.95), -1.0, [0.5, 0.45, 0.45, 0.5], 0.12, None));
    o.extend(louse(cfg));
    o.extend(young(cfg));
    o.extend(gear(cfg));
    // the crest of the ape
    let top = l.p(0.0, 2.6, 5.35)[2] - H;
    figure(finish(cfg, field(cfg, &o, 0.12), DIAM)?, &[("top", top)])
}
