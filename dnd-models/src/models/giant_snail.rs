//! Giant Snail (#2703), Large, 50 mm base: the snail that beats armed knights in the margins of English and French manuscripts
//! of the 13th and 14th centuries. This knight has lost too: he kneels and begs for mercy, a rabbit on the shell trumpets the
//! victory, and a small snail has moved into his helmet.
//! The snail crawls toward -x with its neck reared; the knight kneels before it, so that both are seen from the side.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, tangents, v, M3, UP, V3};
use crate::kits::animal_lord::rabbit;
use crate::kits::common::mushroom;
use crate::kits::folk::{face, Mouth};
use crate::kits::legends::blades;
use crate::kits::place::Local;
use crate::kits::prims::Plate;
use crate::kits::sculpt::{boulder, finish, ground, ramp, spline, vine, Union};
use crate::kits::snail::shell;
use crate::rng::Rng;
use crate::sdf::{add, sub, Displace, Op, Prim, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 50.0;
const SEED: u64 = 2703;
/// Middle of the snail's head, and where it looks: down at the knight.
const HEAD: V3 = v(-8.0, 0.7, 17.0);
const FORWARD: V3 = v(-0.8, -0.5, -0.35);
/// The neck, from under the shell into the head.
const NECK: [V3; 5] = [v(2.0, 2.0, 2.8), v(-3.2, 2.0, 4.0), v(-6.3, 1.8, 8.8), v(-6.6, 1.4, 13.0), v(-7.2, 1.0, 16.4)];
const NECK_R: [f64; 5] = [3.6, 3.5, 2.9, 2.5, 2.2];
/// The foot: middle and radii.
const FOOT: [V3; 2] = [v(5.5, 2.0, 0.8), v(15.5, 5.0, 2.4)];
/// Under the shell, whose kit frame is scaled by `SHELL`.
const COIL: V3 = v(8.0, 2.0, 0.0);
const SHELL: f64 = 1.35;
/// Under the rabbit's feet, sunk a little into the top of the shell.
const PERCH: V3 = v(8.9, 0.8, 19.3);
const KNIGHT: V3 = v(-16.3, -4.5, 0.2);
/// Tips of the rabbit's ears over the base top.
const TOP: f64 = 27.6;

fn part(p: impl Prim + 'static) -> Box<dyn Prim> {
    Box::new(p)
}

/// Foot, reared neck, head and shell. at: the middle of the base top.
fn snail(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let [c, r] = FOOT;
    o.push(add(at.ell(c.0, r.0), 0.2));
    // folds round the edge of the foot
    let n = cfg.choose(48, 28);
    for a in linspace(0.0, std::f64::consts::TAU, n + 1).skip(1) {
        let (s, k) = a.sin_cos();
        let on = |f: f64, z: f64| [c[0] + f * r[0] * k, c[1] + f * r[1] * s, z];
        o.push(sub(at.cone(on(1.02, 0.7), on(0.78, 2.5), cfg.pick(0.2, 0.28), 0.12), 0.06));
    }
    let pts = spline(&NECK.map(|q| at.at(q)), 6);
    let radii = ramp(&NECK_R, pts.len());
    o.push(add(vine(&NECK.map(|q| at.at(q)), &NECK_R), 1.2));
    // warts on the neck, in staggered rows; none under the shell
    let dirs = tangents(&pts);
    for i in (7..pts.len() - 3).step_by(cfg.choose(2, 3)) {
        let m = basis(dirs[i], v(0.0, 1.0, 0.0));
        for a in linspace(0.0, 324.0, 10) {
            let (s, k) = (a + if i % 4 < 2 { 0.0 } else { 18.0 }).to_radians().sin_cos();
            let d = m.0[0] * s + m.0[1] * k;
            o.push(add(Sphere(pts[i] + d * radii[i], cfg.pick(0.36, 0.5)), 0.15));
        }
    }
    o.push(add(shell(cfg, &Local::new(at.at(COIL), at.r, SHELL)), 0.2));

    // x to its left, y up, z forward
    let l = Local::new(at.at(HEAD), at.r * basis(FORWARD, UP), 1.0);
    o.push(add(l.ell([0.0, 0.0, 0.0], [2.3, 2.1, 2.7]), 0.6));
    o.push(add(l.ell([0.0, -0.3, 1.6], [1.5, 1.1, 1.2]), 0.3));
    // a smug smile, higher on the side one sees
    let smile = [[-1.3, -0.35, 2.2], [-0.7, -0.95, 2.6], [0.6, -0.95, 2.65], [1.45, -0.1, 2.15]];
    o.push(sub(l.vine(&smile, &[cfg.pick(0.22, 0.3)]), 0.05));
    let tip = cfg.pick(0.4, 0.5);
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([0.9 * s, -0.7, 1.9], [1.9 * s, -1.5, 3.5], 0.55, tip), 0.15));
    }
    // the left eye bends down to the knight, the right one looks back at the rabbit
    let down = [[0.9, 1.3, 0.6], [1.6, 3.6, 1.0], [2.0, 5.4, 2.2], [1.9, 5.7, 4.0]];
    let back = [[-0.9, 1.3, 0.6], [-1.6, 3.4, 0.4], [-1.9, 5.2, -0.4], [-1.7, 6.6, -1.4]];
    for (path, look) in [(down, v(-0.1, -0.6, 0.8)), (back, v(0.45, 0.4, -0.75))] {
        o.push(add(l.vine(&path, &[0.95, 0.72, 0.65, 0.65]), 0.3));
        let (q, look) = (V3(path[3]), look.unit());
        o.push(add(l.sphere(path[3], 1.05), 0.08));
        o.push(sub(l.sphere((q + look * 1.05).0, cfg.pick(0.42, 0.5)), 0.03));
        // heavy lid
        o.push(add(l.sphere((q - look * 0.3 + v(0.0, 0.3, 0.0)).0, 0.98), 0.03));
    }
}

/// The herald: a rabbit with a long trumpet, on which hangs a pennon. l: under its feet, facing -y.
fn herald(o: &mut Vec<Op>, l: &Local, cfg: &Cfg) {
    o.extend(rabbit(cfg, l));
    let r = cfg.r_haft(0.36);
    let (mouth, end) = (v(0.0, -1.8, 4.65), v(0.0, -6.0, 6.0));
    o.push(add(l.cone(mouth.0, end.0, r, r), 0.05));
    o.push(add(l.disc(mouth.lerp(end, 0.86).0, mouth.lerp(end, 1.18).0, r, 1.15, 0.08), 0.1));
    o.push(sub(l.cone(mouth.lerp(end, 1.12).0, mouth.lerp(end, 1.3).0, 0.35, 0.9), 0.05));
    // forearms up to the tube
    for (s, t) in [(-1.0, 0.3), (1.0, 0.48)] {
        let hand = mouth.lerp(end, t) + v(0.25 * s, 0.0, -0.1);
        o.push(add(l.cone([0.35 * s, -1.7, 3.0], hand.0, cfg.pick(0.38, 0.5), cfg.pick(0.42, 0.5)), 0.1));
    }
    // pennon with two tails, blown back a little
    let (a, b) = (mouth.lerp(end, 0.58), mouth.lerp(end, 0.86));
    let t = cfg.pick(0.32, 0.45);
    for k in linspace(0.0, 1.0, 4) {
        let top = a.lerp(b, k);
        let low = top + v(0.3 * (5.0 * k).sin(), 0.3, if (0.2..0.8).contains(&k) { -2.0 } else { -2.8 });
        o.push(add(l.cone(top.0, low.0, t, t), 0.15));
    }
}

/// The knight on his knees in mail and surcoat, hands pressed together. l: on the ground between his knees, facing -y.
fn knight(o: &mut Vec<Op>, l: &Local, cfg: &Cfg) {
    let a = cfg.pick(0.09, 0.06);
    let mail = move |p: V3| a * (6.5 * (p[0] + p[1])).sin() * (6.5 * p[2]).sin();
    let (k, deep) = (*l, cfg.pick(0.16, 0.12));
    // folds of the surcoat below the belt
    let folds = move |p: V3| {
        let q = k.local(p);
        deep * (9.0 * q[0].atan2(0.8 - q[1])).sin() * ((10.0 - q[2]) / 4.0).clamp(0.0, 1.0)
    };
    let mut legs = Vec::new();
    let mut arms = Vec::new();
    let mut coat = vec![
        part(l.ell([0.0, 0.6, 8.9], [2.9, 2.2, 2.2])),
        part(l.ell([0.0, 0.1, 11.4], [2.8, 2.0, 2.6])),
        part(l.ell([0.0, -0.3, 14.2], [3.5, 2.3, 2.9])),
        part(l.ell([0.0, -0.3, 16.0], [4.1, 1.9, 1.5])),
        part(l.cone([0.0, 1.8, 7.5], [0.0, 3.6, 2.2], 2.2, 1.9)),
    ];
    for s in [-1.0, 1.0] {
        coat.push(part(l.cone([1.6 * s, 0.6, 8.3], [2.0 * s, -1.2, 2.3], 2.1, 2.4)));
        legs.push(part(l.cone([1.9 * s, -1.2, 1.2], [1.7 * s, 5.0, 1.0], 1.2, 1.0)));
        legs.push(part(l.cone([1.7 * s, 5.0, 1.0], [1.8 * s, 6.4, 0.5], 1.0, 0.65)));
        let (sh, el, wr) = ([3.8 * s, -0.3, 16.3], [4.3 * s, -2.9, 12.0], [1.0 * s, -5.1, 14.4]);
        arms.push(part(l.cone(sh, el, 1.4, 1.1)));
        arms.push(part(l.cone(el, wr, 1.1, 0.85)));
    }
    o.push(add(Displace(Union(legs, 0.3), mail, a), 0.1));
    o.push(add(Displace(Union(coat, 0.9), folds, deep), 0.1));
    o.push(add(Displace(Union(arms, 0.3), mail, a), 0.15));
    o.push(add(l.ell([0.0, 0.3, 10.2], [3.1, 2.4, 0.5]), 0.05));
    for s in [-1.0, 1.0] {
        // flared cuff, palm against palm
        o.push(add(l.cone([1.5 * s, -4.8, 14.0], [0.9 * s, -5.3, 14.8], 1.15, 0.8), 0.05));
        o.push(add(l.ell_r([0.45 * s, -5.8, 16.0], [0.52, 0.75, 1.5], rot(15.0, 0.0, 0.0)), 0.04));
    }
    // coif over neck and skull; the face looks up at the snail
    let h = Local::new(l.p(0.0, -1.0, 20.2), l.r * rot(-22.0, 0.0, 0.0), 1.1 * l.s);
    let coif = vec![
        part(l.cone([0.0, -0.2, 16.6], [0.0, -0.5, 18.6], 2.6, 1.9)),
        part(h.ell([0.0, 0.5, 0.45], [2.3, 2.25, 2.4])),
        part(h.ell([0.0, 0.1, -1.2], [1.95, 1.75, 1.6])),
    ];
    o.push(add(Displace(Union(coif, 0.4), mail, a), 0.1));
    o.extend(face(cfg, &h, Mouth::Grit, (0.0, 0.16), (0.5, 0.42), 0.0));
}

/// The knight's great helm with a small snail in it. l: on the ground, facing -y.
fn helm(o: &mut Vec<Op>, l: &Local, cfg: &Cfg) {
    o.push(add(l.ell([0.0, -1.2, 0.35], [1.7, 3.9, 0.75]), 0.1));
    o.push(add(l.disc([0.0, 0.0, 0.6], [0.0, 0.0, 4.2], 2.3, 2.4, 0.15), 0.05));
    o.push(add(l.disc([0.0, 0.0, 4.0], [0.0, 0.0, 5.6], 2.4, 1.8, 0.2), 0.05));
    // eye slit, and the cross of iron over it
    let slit = cfg.pick(0.24, 0.32);
    for s in [-1.0, 1.0] {
        o.push(sub(l.cuboid([1.15 * s, -2.3, 3.6], [0.75, 0.6, slit], 0.05), 0.03));
        for (x, z) in [(0.8, 2.2), (1.35, 2.2), (0.8, 1.6), (1.35, 1.6)] {
            o.push(sub(l.sphere([x * s, -(2.42_f64.powi(2) - x * x).sqrt(), z], cfg.pick(0.17, 0.24)), 0.02));
        }
    }
    o.push(add(l.cuboid([0.0, -2.25, 3.0], [0.3, 0.42, 2.2], 0.08), 0.05));
    o.push(add(Ring(l.p(0.0, 0.0, 4.1), l.dir(0.0, 0.0, 1.0), 2.35 * l.s, cfg.pick(0.22, 0.32)), 0.04));
    // the lodger
    o.push(add(l.cone([0.0, -2.6, 0.8], [0.0, -4.6, 1.5], 1.05, 0.95), 0.3));
    let thin = cfg.pick(0.34, 0.46);
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([0.45 * s, -4.7, 1.9], [1.0 * s, -5.2, 3.7], thin, thin), 0.1));
        o.push(add(l.sphere([1.0 * s, -5.2, 3.8], 0.58), 0.05));
        o.push(add(l.cone([0.4 * s, -5.2, 1.3], [0.85 * s, -5.9, 1.0], thin, thin), 0.08));
    }
}

/// The shield against a stone, with the arms of a snail hunter. l: at its middle, x across, y toward its top, z out of its face.
fn shield(o: &mut Vec<Op>, l: &Local, cfg: &Cfg) {
    let t = cfg.pick(0.8, 1.1);
    let half = [(2.7, 3.3), (2.7, 0.6), (2.1, -1.6), (1.1, -3.1), (0.0, -4.0)];
    let mut pts: Vec<(f64, f64)> = half.iter().rev().map(|&(x, y)| (x, y)).collect();
    pts.extend(half[..4].iter().map(|&(x, y)| (-x, y)));
    o.push(add(Plate::new(l.c, l.dir(1.0, 0.0, 0.0), l.dir(0.0, 1.0, 0.0), &pts, t), 0.05));
    let z = 0.5 * t;
    let line = cfg.pick(0.24, 0.32);
    let coil: Vec<[f64; 3]> = linspace(0.0, 1.8, 16)
        .map(|n| {
            let (s, c) = (std::f64::consts::TAU * n).sin_cos();
            let r = 1.45 - 0.68 * n;
            [0.35 - r * c, 0.9 - r * s, z]
        })
        .collect();
    o.push(add(l.tube(&coil, &[line]), 0.03));
    o.push(add(l.tube(&[[1.8, -0.9, z], [0.2, -0.95, z], [-1.3, -0.75, z], [-1.7, 0.4, z], [-1.9, 1.5, z]], &[line, 0.4, 0.45, 0.36, line]), 0.05));
}

/// Sword on the ground from a to b, the hilt at b.
fn sword(o: &mut Vec<Op>, at: &Local, a: V3, b: V3, cfg: &Cfg) {
    let d = (b - a).unit();
    let m = basis(d, UP); // x across the blade, y up
    let guard = a.lerp(b, 0.74);
    let len = (guard - a).len();
    let side = m.0[0];
    o.push(add(at.cuboid_r(a.lerp(guard, 0.55).0, [0.8, 0.42, 0.45 * len], 0.1, m), 0.05));
    o.push(add(at.cone((a + d * (0.12 * len)).0, a.0, 0.62, cfg.pick(0.35, 0.5)), 0.1));
    o.push(sub(at.cone((a + d * (0.35 * len) + UP * 0.5).0, (guard + UP * 0.5).0, 0.18, 0.2), 0.04));
    o.push(add(at.cone((guard - side * 2.1).0, (guard + side * 2.1).0, 0.55, 0.55), 0.05));
    o.push(add(at.cone(guard.0, b.0, 0.5, 0.5), 0.05));
    o.push(add(at.sphere(b.0, 0.85), 0.05));
}

/// The lance, in three pieces.
fn lance(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let r = 0.62;
    let mut piece = |a: V3, b: V3, ends: &[V3]| {
        o.push(add(at.cone(a.0, b.0, r, r), 0.05));
        // splinters
        for &e in ends {
            let d = if e[0] == a[0] { (a - b).unit() } else { (b - a).unit() };
            let side = d.cross(UP).unit();
            for (x, z, n) in [(-0.3, 0.1, 1.5), (0.05, 0.35, 2.1), (0.32, 0.0, 1.2)] {
                let root = e + side * x + UP * z;
                o.push(add(at.cone(root.0, (root + d * n + side * x + UP * (0.8 * z)).0, 0.38, cfg.pick(0.24, 0.42)), 0.05));
            }
        }
    };
    let (a, b, c, d) = (v(-17.5, 8.0, 0.9), v(-12.5, 13.0, 0.9), v(-10.0, 17.5, 0.9), v(-3.5, 14.5, 0.9));
    piece(a, b, &[b]);
    piece(c, d, &[c, d]);
    let (e, f) = (v(-13.5, 5.0, 0.9), v(-9.2, 9.0, 0.9));
    piece(e, f, &[f]);
    // vamplate on the butt, steel point on the last piece
    let q = a.lerp(b, 0.55);
    let along = (b - a).unit();
    o.push(add(at.cone((q - along * 0.5).0, (q + along * 0.3).0, 0.95, 1.3), 0.08));
    let back = (e - f).unit();
    o.push(add(at.cone(e.0, (e + back * 2.4).0, 0.95, cfg.pick(0.32, 0.5)), 0.08));
}

/// Leaf from a point along d, broad side up.
fn leaf(o: &mut Vec<Op>, at: &Local, q: V3, d: V3, cfg: &Cfg) {
    let d = d.unit();
    o.push(add(at.ell_r((q + d * 0.95).0, [0.95, cfg.pick(0.36, 0.48), 1.45], basis(d, v(0.1, -1.0, 0.3))), 0.06));
}

/// A tendril that has grown out of the border of the page: up behind the shell and rolled in at its end.
fn tendril(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let path = [
        v(12.0, 15.0, -0.2),
        v(13.4, 15.2, 5.5),
        v(11.4, 15.2, 11.0),
        v(7.2, 15.0, 13.2),
        v(3.8, 14.8, 11.0),
        v(4.6, 14.6, 7.8),
        v(7.4, 14.6, 7.6),
        v(7.8, 14.6, 9.8),
    ];
    let fine = cfg.r_feature(0.6);
    o.push(add(at.vine(&path.map(|q| q.0), &[1.1, 0.95, 0.85, 0.8, 0.72, 0.65, fine, fine]), 0.2));
    o.push(add(at.sphere(path[7].0, 0.95), 0.1));
    for (i, d) in [(1, v(1.0, 0.0, 0.35)), (1, v(-0.9, 0.0, 0.7)), (2, v(0.8, 0.0, 0.8)), (3, v(0.1, 0.0, 1.0)), (4, v(-1.0, 0.0, 0.4)), (4, v(-0.8, 0.0, -0.7))] {
        leaf(o, at, path[i], d, cfg);
    }
}

/// Grass over (x, y).
fn turf(x: f64, y: f64) -> f64 {
    0.45 + 0.14 * (0.7 * x + (0.5 * y).sin()).sin() + 0.1 * (0.9 * y - 0.4 * x).sin()
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let (_, h, r_top) = base_dims(DIAM);
    let at = Local::new(UP * h, M3::ID, 1.0);
    let facing = |x: f64, y: f64| crate::kits::place::facing(v(x, y, 0.0), UP);
    let mut o = vec![ground(h, r_top, 1.0, turf)];
    snail(&mut o, &at, cfg);
    herald(&mut o, &Local::new(at.at(PERCH), facing(-0.8, -0.6), 1.0), cfg);
    knight(&mut o, &Local::new(at.at(KNIGHT), facing(0.9, 0.35), 0.7), cfg);
    helm(&mut o, &Local::new(at.p(6.0, -10.5, 0.2), facing(-0.6, -0.8), 0.9), cfg);
    let mut g = Rng::new(SEED);
    // the shield leans on the first of the stones
    for (x, y, s) in [(-6.4, -12.4, 2.6), (17.5, -9.0, 1.4), (-2.0, 19.5, 1.2), (19.0, 9.0, 1.3)] {
        o.push(add(boulder(at.p(x, y, 0.4), v(s, 0.85 * s, 0.8 * s), &mut g, 16), 0.1));
    }
    let lean = basis(v(-0.15, -0.8, 0.6), UP);
    shield(&mut o, &Local::new(at.p(-6.4, -13.6, 2.7), lean, 1.0), cfg);
    sword(&mut o, &at, v(4.0, -19.5, 0.75), v(15.0, -14.0, 0.8), cfg);
    lance(&mut o, &at, cfg);
    tendril(&mut o, &at, cfg);
    for (i, (x, y, z)) in [(-20.0, 3.5, 2.8), (-11.5, -17.0, 2.6), (19.5, -4.0, 3.0), (16.8, 13.0, 2.6), (4.0, 19.8, 2.4), (-0.5, -14.5, 2.0)].into_iter().enumerate() {
        o.extend(blades(cfg, at.p(x, y, 0.2), z, 6, SEED + 1 + i as u64));
    }
    for (x, y, s) in [(18.8, 6.2, 1.0), (17.4, 5.2, 0.7)] {
        o.extend(mushroom(cfg, at.p(x, y, 0.3), UP, s));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(finish(cfg, DIAM, 0.11, cfg.pick(0.0, 0.05), &parts(cfg))?, &[("top", TOP)])
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_part_is_attached() {
        crate::kits::gith::assert_whole(super::DIAM, super::parts);
    }
}
