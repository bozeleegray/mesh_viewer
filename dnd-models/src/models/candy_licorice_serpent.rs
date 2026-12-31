//! Licorice Serpent, Large, 50 mm base: a constrictor of twisted black licorice, six strands wound as tight as cable.
//! Somebody has been eating it from the tail end. The halfling sits astride its coils with a napkin round the neck and
//! winds the unraveled strands on a fork like spaghetti, and the head has just come round to see who it is.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, tangents, v, UP, V3};
use crate::kits::candy::{frosting, glaze, gumdrop, sprinkles, TwistTube};
use crate::kits::common::{arange, arclen};
use crate::kits::figure::grip_ops;
use crate::kits::limbs::{limb, limb_swell, FlatCone};
use crate::kits::monster::num::interp3;
use crate::kits::person;
use crate::kits::sculpt::*;
use crate::noise::{bubbles, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, rod, smax, smin, sub, Cone, Cuboid, Displace, Ellipsoid, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

const DIAM: f64 = 50.0;
const SEED: u64 = 4816;
/// Top of the base.
const H: f64 = 3.6;
/// Strands of the body.
const STRANDS: usize = 6;

fn a(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    assert_eq!(h, H);
    let line = Arc::new(center_line());
    let skin = (!cfg.fdm).then(|| Arc::new(wear()) as Skin);
    let mut o: Vec<Op> = (0..line.len() - 1).step_by(20).map(|i| add(Rope::new(cfg, &line, &skin, i, i + 21), 0.0)).collect();
    head(cfg, &mut o);
    let seat = Seat::on(&line);
    halfling(cfg, &seat, &mut o);
    tail(cfg, &line, &seat, &mut o);
    o.push(frosting(H, r_top, SEED, 0.7, 1.0));
    litter(cfg, &mut o);
    let clear = [(1.0, 2.0, 5.6), (-8.0, -20.5, 3.4), (-3.2, -20.6, 2.8), (3.0, -20.2, 3.0), (-20.4, -9.0, 3.0), (8.5, -19.5, 3.0), (-6.0, -4.5, 3.0)];
    o.extend(sprinkles(cfg, H, r_top, 90, SEED, &clear, 0.7));
    Ok(finish(cfg, DIAM, 0.137, cfg.pick(0.03, 0.08), &o)?.into())
}

// ---------------------------------------------------------------- the serpent
/// A point of the center line: place, radius, way along the line, and the frame (tangent, two normals that do not twist).
struct Knot {
    p: V3,
    r: f64,
    s: f64,
    m: [V3; 3],
}

/// From the back of the head over the arched neck and once round the base; the tail comes back outside the first coil.
fn center_line() -> Vec<Knot> {
    let k = head_frame();
    let mut ctrl = vec![k.p(0.0, -0.3, 0.1), k.p(0.0, 2.8, 0.5)];
    ctrl.extend(
        [
            (-14.4, -2.2, 21.9),
            (-15.6, 2.6, 17.4),
            (-13.6, 7.2, 12.0),
            (-8.6, 10.8, 8.2),
            (-1.4, 12.6, 6.0),
            (6.6, 12.0, 4.4),
            (13.0, 7.4, 3.6),
            (15.0, 0.4, 3.4),
            (13.2, -7.2, 3.4),
            (7.2, -12.8, 3.3),
            (-1.4, -14.6, 3.2),
            (-9.8, -11.8, 3.1),
            (-14.8, -4.8, 3.0),
            (-15.6, 4.0, 2.9),
            (-12.0, 12.4, 2.7),
            (-3.6, 18.0, 2.5),
            (6.4, 18.2, 2.3),
            (15.0, 13.4, 2.1),
            (19.8, 5.6, 2.0),
            (20.8, -2.0, 2.4),
            (19.6, -7.6, 5.0),
        ]
        .map(|(x, y, z)| a(x, y, z)),
    );
    let p = spline(&ctrl, 14);
    let s = arclen(&p);
    let len = s[s.len() - 1];
    let u: Vec<f64> = arange(0.0, len, 0.35).collect();
    let p: Vec<V3> = u.iter().map(|&u| interp3(u, &s, &p)).collect();
    let radii = [(0.0, 2.3), (6.0, 2.35), (16.0, 2.75), (30.0, 3.2), (75.0, 3.25), (105.0, 2.9), (135.0, 2.2), (len, 1.55)];
    let (at, r): (Vec<f64>, Vec<f64>) = radii.into_iter().unzip();
    let mut side = v(0.31, 0.52, 0.8);
    tangents(&p)
        .into_iter()
        .enumerate()
        .map(|(i, t)| {
            side = (side - t * side.dot(t)).unit();
            Knot { p: p[i], r: crate::geom::interp(u[i], &at, &r), s: u[i], m: [t, side, t.cross(side)] }
        })
        .collect()
}

/// A stretch of the body: round strands laid side by side, each with the fine ridges of the nozzle it was pressed through.
struct Rope {
    line: Arc<Vec<Knot>>,
    from: usize,
    to: usize,
    ridges: f64,
    /// None on FDM, which would lose it between its layers.
    skin: Option<Skin>,
}

/// Relief of the skin, inward where positive.
type Skin = Arc<dyn Fn(V3) -> f64 + Send + Sync>;

/// What the skin has been through: flat-bottomed nicks where it scraped along, the pits of burst bubbles, and patches of
/// the corn sugar it was dusted with.
fn wear() -> impl Fn(V3) -> f64 + Send + Sync {
    let (nick, pit) = (bubbles(4.2, 0.3, (0.6, 1.1), SEED + 70), bubbles(1.5, 0.22, (0.17, 0.3), SEED + 71));
    let (patch, grain) = (Noise3::new(4.5, SEED + 72), Noise3::new(0.42, SEED + 73));
    move |p| {
        let dusted = (4.0 * (patch.at(p) - 0.08)).clamp(0.0, 1.0);
        (0.26 * (2.5 * nick(p)).min(1.0)).max(0.16 * pit(p)) - 0.16 * dusted * (grain.at(p) - 0.12).clamp(0.0, 0.5)
    }
}

impl Rope {
    fn new(cfg: &Cfg, line: &Arc<Vec<Knot>>, skin: &Option<Skin>, from: usize, to: usize) -> Rope {
        Rope { line: line.clone(), from, to: to.min(line.len()), ridges: cfg.pick(0.045, 0.0), skin: skin.clone() }
    }
}

impl Prim for Rope {
    fn bbox(&self) -> (V3, V3) {
        let part = &self.line[self.from..self.to];
        crate::sdf::bounds(part.iter().map(|k| Sphere(k.p, k.r + 0.2).bbox()))
    }
    fn at(&self, p: V3) -> f64 {
        let d2 = |k: &Knot| (p - k.p).dot(p - k.p);
        let part = &self.line[self.from..self.to];
        let k = part.iter().min_by(|a, b| d2(a).total_cmp(&d2(b))).expect("a stretch has points");
        let q = p - k.p;
        let on = q.dot(k.m[0]);
        let d = if on.abs() < 0.3 { (q.dot(q) - on * on).max(0.0).sqrt() } else { q.len() };
        // the way along the line is carried on past the point: no steps in the grooves
        let turn = q.dot(k.m[2]).atan2(q.dot(k.m[1])) / TAU - (k.s + on) / 16.0;
        let x = 2.0 * (turn * STRANDS as f64).rem_euclid(1.0) - 1.0;
        let round = (1.0 - 0.94 * x * x).sqrt();
        let deep = 0.31 * step(0.5, 5.0, k.s);
        let fine = self.ridges * (3.0 * PI * x).cos() * round * step(3.0, 7.0, k.s);
        let bare = d - k.r * (1.0 - deep * (1.0 - round)) - fine;
        // only near the surface: the rest of the field does not need it
        let worn = match &self.skin {
            Some(skin) if bare.abs() < 1.2 => skin(p) * step(4.0, 9.0, k.s),
            _ => 0.0,
        };
        (bare + worn) * 0.85
    }
}

fn head_frame() -> Local {
    Local::new(a(-8.6, -6.6, 22.0), rot(0.0, 0.0, 62.0) * rot(15.0, 0.0, 0.0) * rot(0.0, -8.0, 0.0), 1.16)
}

/// Jaws wide open, corn-sugar fangs, a tongue of red lace; four loose strands curl up behind the brows.
fn head(cfg: &Cfg, o: &mut Vec<Op>) {
    let k = head_frame();
    let j = Local::new(k.p(0.0, 0.5, -0.9), k.r * rot(40.0, 0.0, 0.0), k.s);
    let fat = |r: f64| cfg.pick(r, 0.5);
    o.push(add(k.ell([0.0, -0.6, 0.35], [2.95, 3.3, 1.75]), 0.6));
    o.push(add(k.ell_r([0.0, -4.3, 0.5], [2.15, 3.4, 1.15], rot(5.0, 0.0, 0.0)), 0.8));
    o.push(add(j.ell([0.0, -3.4, -0.45], [2.05, 4.0, 0.8]), 0.4));
    for s in [-1.0, 1.0] {
        o.push(add(k.ell_r([2.05 * s, -0.2, -0.35], [1.35, 2.3, 1.45], rot(0.0, 0.0, 8.0 * s)), 0.5)); // glands
        // the skin stretched between the jaws, in two folds
        for (y, r) in [(-0.7, 0.62), (-1.7, 0.45)] {
            o.push(add(Tube::new(&spline(&[k.p(2.15 * s, y, -0.5), k.p(1.95 * s, y + 0.25, -1.7), j.p(1.75 * s, y - 0.2, 0.0)], 5), &[r; 11], false), 0.3));
        }
    }
    // the mouth: roof with ridges, throat, the trough of the lower jaw
    o.push(sub(k.ell_r([0.0, -4.0, -1.05], [1.75, 3.7, 0.95], rot(4.0, 0.0, 0.0)), 0.2));
    o.push(sub(j.ell([0.0, -3.7, 0.35], [1.45, 3.4, 0.75]), 0.2));
    o.push(sub(k.vine(&[[0.0, -2.2, -1.2], [0.0, -0.6, -1.4], [0.0, 0.7, -1.1]], &[1.25, 1.0, 0.6]), 0.25));
    for i in 0..4 {
        let y = -2.4 - 1.05 * f64::from(i);
        o.push(add(k.vine(&[[-1.2, y + 0.3, -0.45], [0.0, y - 0.2, -0.2], [1.2, y + 0.3, -0.45]], &[fat(0.2)]), 0.12));
    }
    // lips
    let lip = [[2.75, 0.3, -0.75], [2.45, -2.6, -0.5], [1.95, -5.6, -0.2], [0.95, -7.5, 0.0], [0.0, -7.95, 0.05]];
    let low = [[1.95, -0.6, 0.0], [1.95, -3.4, 0.1], [1.45, -6.2, 0.1], [0.7, -7.25, 0.05], [0.0, -7.45, 0.05]];
    for (f, l) in [(&k, lip), (&j, low)] {
        let mut whole = l.to_vec();
        whole.extend(l.iter().rev().skip(1).map(|q| [-q[0], q[1], q[2]]));
        o.push(add(f.vine(&whole, &[0.42, 0.45, 0.4, 0.42, 0.45, 0.42, 0.4, 0.45, 0.42]), 0.15));
    }
    for s in [-1.0, 1.0] {
        // brow, eye like a boiled sweet with a slit, the lid below it
        let e = [1.95 * s, -2.75, 1.0];
        o.push(sub(k.sphere(e, 1.0), 0.15));
        o.push(add(k.sphere([1.9 * s, -2.75, 0.95], 1.02), 0.03));
        let look = v(0.86 * s, -0.42, 0.2).unit();
        let pupil = k.at(v(1.9 * s, -2.75, 0.95) + look * 1.02);
        o.push(sub(Ellipsoid(pupil, v(0.2, 0.62, 0.34) * cfg.pick(1.0, 1.25), basis(k.r * look, k.dir(0.0, 0.25, 1.0))), 0.04));
        o.push(add(k.vine(&[[0.8 * s, -4.7, 1.25], [1.6 * s, -3.6, 1.85], [2.3 * s, -2.3, 1.95], [2.5 * s, -0.4, 1.35]], &[0.3, 0.45, 0.5, 0.36]), 0.3));
        o.push(add(k.vine(&[[1.6 * s, -4.0, 0.6], [2.5 * s, -3.1, 0.02], [2.85 * s, -1.8, 0.4]], &[fat(0.26), 0.36, fat(0.26)]), 0.12));
        // nostril with a raised rim, heat pit
        o.push(add(k.ell([0.95 * s, -6.7, 1.0], [0.5, 0.62, 0.42]), 0.2));
        o.push(sub(k.ell([1.12 * s, -6.95, 1.1], [0.26, 0.34, 0.24]), 0.06));
        o.push(sub(k.ell([1.75 * s, -5.0, 0.5], [0.3, 0.4, 0.26]), 0.1));
        // the strands of the neck run on over the crown
        for (x, w) in [(0.45, 0.3), (1.35, 0.26)] {
            o.push(sub(k.vine(&[[x * s, 1.7, 1.95], [(x + 0.15) * s, -0.4, 2.1 - 0.12 * x], [0.5 * x * s, -3.2, 1.75]], &[w, w * 0.8, 0.1]), 0.15));
        }
        // loose strands, lying back along the neck, their ends rolled up
        for (x, z, l) in [(1.6, 1.5, 1.0), (2.6, 0.5, 0.78)] {
            let c = [[0.0, -0.4, 0.0], [0.5, 1.4, 0.55], [1.1, 3.1, 0.6], [1.9, 4.3, 0.1], [2.8, 3.9, -0.3], [2.8, 2.9, 0.1], [2.2, 2.9, 0.4]].map(|q| [(x + q[0] * l) * s, q[1] * l, z + q[2] * l]);
            o.push(add(k.vine(&c, &[0.7, 0.64, 0.58, 0.54, 0.5, 0.46]), 0.2));
        }
        // fangs in their sheaths, small teeth behind
        o.push(add(k.ell([1.05 * s, -6.1, -0.45], [0.62, 0.75, 0.7]), 0.15));
        o.push(add(k.vine(&[[1.05 * s, -6.2, -0.7], [1.1 * s, -6.5, -2.0], [1.0 * s, -6.0, -3.5]], &[0.5, 0.42, cfg.pick(0.16, 0.45)]), 0.06));
        for (x, y) in [(1.65, -4.6), (1.8, -3.5), (1.9, -2.4)] {
            o.push(add(k.cone([x * s, y, -0.5], [x * 0.96 * s, y + 0.25, -1.45], fat(0.32), fat(0.14)), 0.08));
        }
        for (x, y, l) in [(0.8, -6.75, 1.5), (1.4, -5.7, 1.1), (1.7, -4.5, 0.95), (1.8, -3.3, 0.85)] {
            o.push(add(j.cone([x * s, y, 0.1], [x * 0.96 * s, y + 0.2, 0.1 + l], fat(0.34), fat(0.14)), 0.08));
        }
    }
    // syrup strung between the jaws
    for (x, y, u) in [(-1.5, -2.9, -3.0), (1.2, -5.4, -5.0)] {
        let (p, q) = (k.p(x, y, -0.4), j.p(x, u, 0.1));
        o.push(add(vine(&[p, p.lerp(q, 0.45), q], &[0.4, cfg.pick(0.28, 0.5), 0.42]), 0.15));
    }
    // the tongue
    let t = [j.p(0.0, 0.2, 0.2), j.p(0.0, -3.0, 0.55), k.p(0.0, -7.0, -3.6), k.p(0.1, -9.0, -3.0)];
    o.push(add(TwistTube::new(&t, 0.6, 2, 0.14, 2.6), 0.1));
    for s in [-1.0, 1.0] {
        o.push(add(vine(&[t[3], k.p(0.5 * s, -10.0, -2.75), k.p(1.3 * s, -10.9, -2.0), k.p(1.45 * s, -11.2, -1.2)], &[0.5, 0.46, 0.42, cfg.pick(0.34, 0.5)]), 0.06));
    }
}

/// Where the tail comes apart: strands over the halfling's lap, down the coil and across the frosting, two bitten off.
fn tail(cfg: &Cfg, line: &[Knot], seat: &Seat, o: &mut Vec<Op>) {
    let end = &line[line.len() - 3];
    let k = &seat.k;
    let lap = |x: f64, y: f64, z: f64| k.p(x, y, z);
    let paths: [Vec<V3>; STRANDS] = [
        // up to the left hand
        vec![lap(3.4, 0.6, 2.6), lap(2.6, -2.2, 3.0), lap(1.9, -3.5, 4.0), lap(0.7, -4.4, 3.4), lap(0.2, -4.6, 1.2)],
        vec![lap(3.6, 0.0, 2.3), lap(1.6, -2.0, 2.4), lap(-0.6, -2.7, 2.2), lap(-2.4, -2.6, 1.6), lap(-4.2, -2.6, -0.8), lap(-4.6, -3.0, -3.0)],
        vec![lap(3.7, -0.7, 2.2), lap(1.7, -2.8, 2.0), lap(0.2, -3.6, 1.0), lap(-1.0, -4.8, 0.6), lap(-0.6, -6.2, 0.5), lap(0.9, -6.3, 0.4), lap(1.2, -5.2, 0.6)],
        // outside, down to the ground
        vec![lap(5.6, -1.6, 0.0), lap(5.6, -3.6, -3.0), lap(5.2, -5.6, -5.0), a(8.6, -20.6, 1.1), a(4.6, -21.4, 1.1), a(2.2, -19.8, 1.1), a(4.0, -18.6, 1.1), a(5.4, -19.7, 1.3)],
        vec![lap(5.3, -1.2, 1.0), lap(5.5, -3.2, 0.4), lap(4.6, -4.8, -0.8), lap(3.6, -5.9, -2.0)],
        vec![lap(6.2, 0.4, -1.4), lap(6.6, -1.2, -3.6), a(19.4, -12.2, 1.1), a(17.0, -15.4, 1.1), a(14.6, -17.6, 1.2)],
    ];
    let bitten = [false, false, false, false, true, true];
    for (i, path) in paths.into_iter().enumerate() {
        let w = TAU * i as f64 / STRANDS as f64;
        let off = (end.m[1] * w.cos() + end.m[2] * w.sin()) * 0.95;
        let mut q = vec![end.p - end.m[0] * 1.2 + off * 0.7, end.p + off];
        q.extend(path);
        let r = cfg.pick(0.52, 0.56);
        let n = q.len();
        o.push(add(vine(&q, &[r * 1.15, r * 1.05, r, r]), 0.08));
        if bitten[i] {
            // flattened by the teeth
            let d = (q[n - 1] - q[n - 2]).unit();
            o.push(add(Ellipsoid(q[n - 1], v(0.95, cfg.pick(0.5, 0.6), 0.9), basis(d, UP)), 0.1));
            for x in [-0.45, 0.3] {
                o.push(sub(Sphere(q[n - 1] + d * 0.95 + d.cross(UP).unit() * x, 0.36), 0.05));
            }
        }
    }
}

// ---------------------------------------------------------------- the halfling
/// Astride the body: the origin on top of it, facing along it toward the front.
struct Seat {
    k: Local,
}

impl Seat {
    fn on(line: &[Knot]) -> Seat {
        let to = a(12.6, -8.2, 3.4);
        let q = line.iter().min_by(|a, b| (a.p - to).len().total_cmp(&(b.p - to).len())).expect("a line has points");
        let t = q.m[0];
        Seat { k: Local::new(q.p + UP * (q.r - 0.2), rot(0.0, 0.0, t[0].atan2(-t[1]).to_degrees()), 1.0) }
    }
}

fn halfling(cfg: &Cfg, seat: &Seat, o: &mut Vec<Op>) {
    let k = &seat.k;
    let folds = Noise3::new(1.1, SEED + 3);
    let cloth = move |p: V3| 0.16 * folds.at(p.zip(v(1.0, 1.0, 0.6), |a, b| a * b));
    // a paunch that has had second breakfast
    o.push(add(k.ell([0.0, 0.2, 1.3], [2.2, 1.9, 1.6]), 0.0));
    o.push(add(Displace(k.ell([0.0, -0.45, 3.2], [2.3, 2.15, 2.0]), cloth.clone(), 0.2), 0.4));
    o.push(add(Displace(k.ell([0.0, 0.05, 5.1], [2.05, 1.5, 1.7]), cloth, 0.2), 0.5));
    o.push(add(k.cone([0.0, 0.0, 6.2], [0.0, -0.3, 7.6], 0.95, 0.85), 0.3));
    // waistcoat: open edges, buttons under strain, belt
    let belly = |w: f64, z: f64, lift: f64| {
        let t = ((z - 3.2) / 2.0_f64).clamp(-0.95, 0.95);
        let r = (1.0 - t * t).sqrt();
        k.p((2.3 * r + lift) * w.sin(), -0.45 - (2.15 * r + lift) * w.cos(), z)
    };
    for s in [-1.0, 1.0] {
        let edge: Vec<V3> = linspace(1.9, 4.4, 9).map(|z| belly((0.3 + 0.05 * (z - 3.0).powi(2)) * s, z, 0.05)).collect();
        o.push(add(Tube::new(&edge, &[cfg.pick(0.24, 0.4); 9], false), 0.1));
    }
    for z in [2.3, 3.2, 4.1] {
        o.push(add(Sphere(belly(0.0, z, 0.1), cfg.pick(0.34, 0.48)), 0.03));
    }
    let belt: Vec<V3> = linspace(0.0, TAU, 25).map(|w| k.p(2.3 * w.sin(), 0.0 - 2.05 * w.cos(), 1.75 + 0.15 * w.cos())).collect();
    o.push(add(Tube::new(&belt, &[cfg.pick(0.34, 0.5); 25], false), 0.05));

    // legs down both sides of the coil, big hairy feet
    for s in [-1.0, 1.0] {
        let (hip, knee, ankle) = (k.p(1.1 * s, -0.3, 1.2), k.p(3.7 * s, -2.5, 0.4), k.p(3.95 * s, -1.9, -3.1));
        o.push(add(limb(&[hip, hip.lerp(knee, 0.5) + UP * 0.25, knee], &[1.45, 1.35, 1.05], 6), 0.3));
        let d = (ankle - knee).unit();
        o.push(add(Ring(knee + d * 1.0, d, 0.78, cfg.pick(0.36, 0.48)), 0.08)); // cuff of the breeches
        o.push(add(limb_swell(&[knee, knee.lerp(ankle, 0.45) + k.dir(0.0, 1.0, 0.0) * 0.2, ankle], &[0.85, 0.85, 0.6], 6, &[(0.4, 0.1)]), 0.15));
        let toe = k.dir(0.35 * s, -0.85, -0.35);
        let m = basis(toe, UP);
        o.push(add(Sphere(ankle - toe * 0.3, 0.75), 0.2)); // heel
        o.push(add(Ellipsoid(ankle + toe * 1.1 - m.0[1] * 0.1, v(0.95, 0.62, 1.7), m), 0.25));
        for i in 0..cfg.choose(5, 3) {
            let u = linspace(-1.0, 1.0, cfg.choose(5, 3)).nth(i).unwrap_or(0.0);
            let big = if u * s < -0.9 { 0.44 } else { 0.34 };
            o.push(add(Sphere(ankle + toe * (2.6 - 0.25 * u.abs()) + m.0[0] * (0.78 * u) - m.0[1] * 0.1, cfg.pick(big, 0.52)), 0.05));
        }
        for i in 0..cfg.choose(7, 3) {
            let u = (i as f64 * 2.4).sin();
            let q = ankle + toe * (0.4 + 0.2 * i as f64) + m.0[0] * (0.5 * u) + m.0[1] * 0.45;
            o.push(add(Cone(q, q + toe * 0.5 + m.0[1] * 0.25 + m.0[0] * (0.2 * u), cfg.pick(0.28, 0.45), cfg.pick(0.16, 0.42)), 0.06));
        }
    }

    // the left hand holds the strands together, the right one winds them on the fork
    let axis = k.dir(-0.15, -0.25, 1.0);
    let fork = k.p(-3.2, -3.7, 6.2);
    let grip = k.dir(-0.75, -0.75, -0.2);
    for (s, hand, pole) in [(1.0, k.p(1.9, -3.5, 4.0), k.dir(1.0, 0.6, -0.4)), (-1.0, fork, k.dir(-1.0, 0.5, -0.7))] {
        let sh = k.p(1.95 * s, 0.1, 5.9);
        let (el, _) = two_bone(sh, hand, 3.1, 3.1, pole);
        let wr = hand - (hand - el).unit() * 0.75;
        o.push(add(Sphere(sh, 1.1), 0.4));
        o.push(add(limb(&[sh, sh.lerp(el, 0.5), el], &[1.05, 1.0, 0.85], 6), 0.25));
        for (u, r) in [(0.4, 0.95), (0.68, 0.9)] {
            o.push(add(Ring(sh.lerp(el, u), ((el - sh).unit() + UP * 0.4).unit(), r, cfg.pick(0.18, 0.28)), 0.14));
        }
        o.push(add(Ring(el.lerp(wr, 0.28), (wr - el).unit(), 0.72, cfg.pick(0.32, 0.45)), 0.08)); // sleeve rolled up
        o.push(add(limb(&[el, el.lerp(wr, 0.45), wr], &[0.72, 0.7, 0.5], 6), 0.1));
    }
    let haft = cfg.pick(0.45, 0.52);
    o.extend(grip_ops(cfg, fork, axis, grip, haft, 0.88));
    o.extend(grip_ops(cfg, k.p(1.9, -3.5, 4.0), k.dir(0.75, 0.55, -0.3), k.dir(0.5, -0.8, -0.1), 0.56, 0.88));
    let side = axis.cross(k.dir(0.4, -1.0, 0.0)).unit();
    let neck = fork + axis * 2.6;
    o.push(add(rod(fork - axis * 2.2, neck, haft), 0.03));
    o.push(add(Sphere(fork - axis * 2.3, haft + 0.15), 0.08));
    // the skein on the fork, tines sticking out of it
    o.push(add(Cone(neck - side * 0.6, neck + side * 0.6, 0.55, 0.55), 0.15));
    for x in [-1.0, 0.0, 1.0] {
        let q = neck + side * (0.78 * x);
        o.push(add(Cone(q, q + axis * 3.5, cfg.pick(0.34, 0.5), cfg.pick(0.22, 0.46)), 0.05));
    }
    for (i, r) in [1.15, 1.45, 1.4, 1.05].into_iter().enumerate() {
        let i = i as f64;
        let n = (axis + side * (0.28 * (2.1 * i).sin()) + side.cross(axis) * (0.22 * (1.7 * i).cos())).unit();
        o.push(add(Ring(neck + axis * (0.55 + 0.62 * i), n, r, 0.5), 0.06));
        o.push(add(Ellipsoid(neck + axis * (0.55 + 0.62 * i), v(r, r, 0.5), basis(axis, side)), 0.06));
    }
    face(cfg, k, neck + axis * 1.6, side, o);
}

/// Cheeks full, a strand still between the lips; the eyes have gone to the serpent, the head does not dare to follow.
fn face(cfg: &Cfg, seat: &Local, skein: V3, side: V3, o: &mut Vec<Op>) {
    let c = seat.p(0.0, -0.75, 9.6);
    let m = seat.r * rot(0.0, 0.0, -14.0) * rot(-7.0, 0.0, 0.0) * rot(0.0, -5.0, 0.0);
    let hs = 1.0;
    let k = Local::new(c, m, hs);
    let fat = |r: f64| cfg.pick(r, 0.46);
    o.extend(person::head(cfg, c, m, hs, 0.0));
    // napkin: tied at the nape, spread over the chest
    let knot = seat.p(0.0, 1.15, 7.2);
    let ring: Vec<V3> = linspace(0.0, TAU, 21).map(|w| seat.p(1.25 * w.sin(), -0.1 - 1.3 * w.cos(), 7.0 - 0.25 * w.cos())).collect();
    o.push(add(Tube::new(&ring, &[0.5; 21], false), 0.12));
    let l = *seat;
    let (chest, paunch) = (l.ell([0.0, 0.05, 5.1], [2.05, 1.5, 1.7]), l.ell([0.0, -0.45, 3.2], [2.3, 2.15, 2.0]));
    let thick = cfg.pick(0.3, 0.5);
    let seam = cfg.pick(0.16, 0.0);
    let bib = move |p: V3| {
        let q = l.local(p);
        // a corner points down; the cloth waves toward its hem
        let hem = q[0].abs() * 0.9 + 3.1 + 0.18 * (2.6 * q[0]).sin() - q[2];
        let over = smin(chest.at(p), paunch.at(p), 0.6) - 0.3 + 0.12 * (3.4 * q[0]).cos() * step(6.6, 4.4, q[2]);
        smax(smax(over.abs() - thick + seam * bump(hem * 0.74 + 0.5, 0.2), hem * 0.74, 0.12), (q[1] + 0.5).max(q[2] - 7.1), 0.15) * 0.8
    };
    o.push(add(Func(bib, seat.c + v(-4.0, -4.0, 2.4), seat.c + v(4.0, 4.0, 7.2)), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(FlatCone::new(knot, knot + seat.dir(0.8 * s, 0.55, 0.35) * 1.9, 0.35, 0.75, cfg.pick(0.6, 1.0), seat.dir(0.0, 0.3, -1.0)).rounded(0.2), 0.1));

        o.push(add(k.ell([1.15 * s, -1.3, -1.3], [0.85, 0.85, 0.75]), 0.25)); // cheeks
        // wide eyes, the pupils in the corner
        o.push(add(k.sphere([0.72 * s, -1.85, 0.16], 0.64), 0.03));
        o.push(sub(k.sphere([0.72 * s - 0.2, -2.42, 0.26], cfg.pick(0.25, 0.28)), 0.03));
        o.push(add(k.vine(&[[0.25 * s, -1.98, 0.95], [0.75 * s, -1.85, 1.18], [1.3 * s, -1.42, 0.92]], &[0.22, 0.27, 0.2].map(|r| cfg.pick(r, 0.38))), 0.08));
        // pointed ear with its hollow
        let (p, q) = (k.p(1.7 * s, 0.15, -0.35), k.p(3.0 * s, 0.75, 0.95));
        o.push(add(FlatCone::new(p, q, 0.85, cfg.pick(0.3, 0.5), cfg.pick(0.7, 1.0), k.dir(0.0, 0.3, -1.0)).rounded(0.22), 0.15));
        o.push(sub(Ellipsoid(p.lerp(q, 0.42) + k.dir(0.1 * s, -1.0, 0.0) * 0.42, v(0.42, 0.28, 0.8), basis(q - p, k.dir(0.0, -1.0, 0.0))), 0.08));
    }
    // curls
    let mut rng = Rng::new(SEED + 41);
    o.push(add(k.ell([0.0, 0.65, 0.8], [2.0, 2.05, 1.95]), 0.15));
    let n = cfg.choose(56, 28);
    for i in 0..n {
        let z = 1.0 - 1.3 * (f64::from(i) + 0.5) / f64::from(n);
        let t = 2.399_963 * f64::from(i);
        let q = v((1.0 - z * z).sqrt() * t.cos(), (1.0 - z * z).sqrt() * t.sin(), z);
        if q[1] < -0.42 && q[2] < 0.5 || (q[0].abs() > 0.75 && q[2] < 0.12 && q[1] < 0.4) {
            continue;
        }
        let r = cfg.pick(rng.uniform(0.44, 0.62), 0.72);
        let p = k.p(2.05 * q[0], 0.65 + 2.15 * q[1], 0.85 + 1.95 * q[2]);
        o.push(add(Sphere(p, r), 0.06));
        if !cfg.fdm {
            // the hole of the curl
            o.push(sub(Sphere(p + k.r * (q + v(0.3 * t.sin(), 0.0, 0.3)).unit() * r, 0.17), 0.06));
        }
    }
    // lips round the strand, which sags across to the fork
    let mouth = k.p(0.0, -2.35, -1.45);
    o.push(add(Ring(mouth, k.dir(0.0, -1.0, -0.1), 0.52, fat(0.24)), 0.1));
    let to = skein - side * 1.3;
    let way = [k.p(0.0, -1.6, -1.4), mouth, mouth + k.dir(-0.2, -1.0, -0.35) * 0.9, mouth.lerp(to, 0.6) - UP * 0.9, to];
    o.push(add(vine(&way, &[0.5, 0.48, 0.47, 0.47, 0.5]), 0.06));
}

// ---------------------------------------------------------------- the ground
/// Layered sweet with a bite of it gone if `bite`.
fn layered(k: Local, e: f64, layers: usize, bite: bool, o: &mut Vec<Op>) {
    let t = 1.9 * e / layers as f64;
    let coconut = Noise3::new(0.5, SEED + 74);
    for i in 0..layers {
        let z = -0.95 * e + t * (i as f64 + 0.5);
        let wide = if i % 2 == 0 { e } else { e - 0.2 };
        // the pale layers are coconut paste, coarser than the licorice between them
        let (coarse, n) = (if i % 2 == 0 { 0.17 } else { 0.05 }, coconut.clone());
        o.push(add(Displace(k.cuboid([0.0, 0.0, z], [wide, wide, 0.5 * t + 0.03], 0.22), move |p: V3| coarse * n.at(p), 0.12), 0.0));
    }
    if bite {
        for (x, y, r) in [(1.0, 0.75, 0.62), (0.75, 1.05, 0.6), (1.15, 0.3, 0.5)] {
            o.push(sub(k.cone([x * e, y * e, -0.2 * e], [x * e, y * e, 1.5 * e], r * e, r * e), 0.06));
        }
    }
}

/// The picnic: basket with a bottle and a cloth in the middle of the coil, sweets of every sort round it.
fn litter(cfg: &Cfg, o: &mut Vec<Op>) {
    // cloth
    let folds = Noise3::new(2.2, SEED + 9);
    let (m, mid, line) = (rot(0.0, 0.0, 18.0), a(1.0, 1.6, 0.75), cfg.pick(0.1, 0.0));
    // checked: sunk lines in pairs both ways
    let check = move |u: f64| (1.0 - ((u.rem_euclid(1.7) - 0.85).abs() - 0.2).abs() / 0.11).max(0.0);
    let cloth = move |p: V3| {
        let q = m.inv(p - mid);
        0.3 * folds.at(p) + line * check(q[0]).max(check(q[1]))
    };
    o.push(add(Displace(Cuboid(mid, v(6.4, 5.6, 0.45), 0.2, m), cloth, 0.4), 0.1));
    // basket: woven wall, rolled rim, handle
    let b = Local::new(a(1.6, 2.8, 1.0), rot(0.0, 0.0, 24.0), 1.0);
    let weave = cfg.pick(0.16, 0.2);
    let wall = b.disc([0.0, 0.0, 0.0], [0.0, 0.0, 3.6], 2.9, 3.6, 0.2);
    let c = b.c;
    let woven = move |p: V3| {
        let q = p - c;
        let row = (q[2] / 0.72).floor();
        let u = q[1].atan2(q[0]) * 10.0 + PI * row;
        -weave * u.sin() * (PI * (q[2] / 0.72 - row)).sin()
    };
    o.push(add(Displace(wall, woven, 0.25), 0.05));
    o.push(sub(b.disc([0.0, 0.0, 2.5], [0.0, 0.0, 4.2], 2.75, 3.1, 0.2), 0.1));
    let rim = TAU / 40.0;
    let ring: Vec<V3> = (0..=40).map(|i| b.p(3.55 * (rim * f64::from(i)).cos(), 3.55 * (rim * f64::from(i)).sin(), 3.6)).collect();
    o.push(add(TwistTube::new(&ring, 0.45, 2, 0.14, 1.7), 0.08));
    let bow: Vec<V3> = linspace(0.0, PI, 9).map(|w| b.p(3.5 * w.cos(), 0.0, 3.5 + 4.4 * w.sin())).collect();
    o.push(add(TwistTube::new(&bow, cfg.pick(0.45, 0.52), 2, 0.12, 1.9), 0.1));
    // in it: a bottle, a roll of licorice, sweets
    let (p, d) = (b.p(-1.0, 1.0, 2.0), b.dir(-0.35, 0.25, 1.0));
    o.push(add(rod(p, p + d * 2.4, 1.0), 0.05));
    o.push(add(Cone(p + d * 2.6, p + d * 4.4, 0.85, 0.42), 0.4));
    o.push(add(rod(p + d * 4.2, p + d * 5.0, 0.52), 0.05));
    let cork = Noise3::new(0.35, SEED + 75);
    o.push(add(Displace(rod(p + d * 5.0, p + d * 5.6, 0.38), move |p: V3| 0.12 * cork.at(p), 0.08), 0.03));
    o.push(add(rod(p + d * 1.35, p + d * 2.35, 1.09), 0.0)); // label
    layered(Local::new(b.p(1.2, -0.9, 3.3), rot(14.0, 10.0, 20.0), 1.0), 1.15, 3, false, o);
    let skin = glaze(SEED + 76, 0.12);
    o.push(add(Displace(b.sphere([-0.9, -1.3, 3.0], 1.15), skin.clone(), 0.12), 0.05));
    o.push(add(Displace(b.sphere([1.4, 1.4, 2.9], 1.1), skin, 0.12), 0.05));

    layered(Local::new(a(-8.2, -20.2, 2.3), rot(0.0, 0.0, 24.0), 1.0), 1.75, 5, true, o);
    layered(Local::new(a(-20.4, -9.0, 2.1), rot(0.0, 0.0, 55.0), 1.0), 1.6, 3, false, o);
    layered(Local::new(a(-6.2, -4.6, 2.2), rot(0.0, 0.0, 10.0), 1.0), 1.7, 3, false, o);
    layered(Local::new(a(-6.0, -4.4, 5.0), rot(0.0, 0.0, 42.0), 1.0), 1.4, 5, true, o);
    // sweet rolled in sugar beads, on its side
    let k = Local::new(a(-2.9, -20.6, 1.7), rot(0.0, 0.0, -14.0), 1.0);
    o.push(add(k.disc([-1.2, 0.0, 0.0], [1.2, 0.0, 0.0], 1.4, 1.4, 0.3), 0.05));
    for i in 0..cfg.choose(64, 30) {
        let i = f64::from(i);
        let w = 2.399_963 * i;
        o.push(add(k.sphere([-1.0 + 2.0 * (i * 0.618).fract(), 1.45 * w.cos(), 1.45 * w.sin()], cfg.pick(0.3, 0.4)), 0.03));
    }
    o.push(gumdrop(a(-18.8, -14.2, 0.0), 1.5, 5));
    o.push(gumdrop(a(5.8, 6.8, 0.0), 1.7, 4));
}
