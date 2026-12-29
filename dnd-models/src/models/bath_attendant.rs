//! Bath Attendant (#1750), human, Medium NPC, 25 mm base: towels on one arm, the ladle raised like a finger: not longer than a
//! quarter of an hour, he always says so. The guest in the basin did not listen. Two feet are all that is left of him.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::city::{brows, talking};
use crate::kits::folk::*;
use crate::kits::forest_folk::*;
use crate::kits::rustic::Hold;
use crate::kits::temple_folk::bare_arm;
use crate::noise::Noise2;
use crate::sdf::{add, rod, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const TILE: f64 = 0.55;
/// The basin: its middle, half its width and its height over the tiles.
const BASIN: V3 = v(4.7, -3.2, H + TILE - 0.1);
const WIDE: f64 = 4.1;
const DEEP: f64 = 4.6;
/// Height of the wooden soles under his feet.
const CLOG: f64 = 1.5;

fn body() -> Body {
    Body::new(at(-3.4, 2.6, TILE + CLOG - 0.1), rot(0.0, 0.0, 16.0), rot(-2.0, 0.0, 4.0), rot(4.0, 5.0, 10.0), 0.96)
}

/// Square tiles, each with a smaller one set in it on its corner; water stands between them in places.
fn floor(cfg: &Cfg) -> Vec<Op> {
    let wet = Noise2::new(3.0, 1750);
    let w = cfg.pick(0.17, 0.26);
    let relief = move |x: f64, y: f64| {
        let c = 3.4;
        let (a, b) = (((x / c).rem_euclid(1.0) - 0.5).abs() * c, ((y / c).rem_euclid(1.0) - 0.5).abs() * c);
        let joint = (0.5 * c - a.max(b)).min(((a + b) - 1.15).abs() / 1.414);
        let tile = TILE - 0.2 * (1.0 - (joint / w).powi(2)).max(0.0);
        // puddles: level, a little over the tiles, with a rounded shore
        let k = ((wet.at(x, y) - 0.25) / 0.12).clamp(0.0, 1.0);
        tile + (TILE + 0.17 - tile) * k * (2.0 - k)
    };
    vec![ground(base_dims(DIAM).2, 1.2, relief)]
}

/// Distance outside an upright prism with eight sides, r from the middle to a side.
fn octagon(q: V3, r: f64) -> f64 {
    let (a, b) = (q[0].abs(), q[1].abs());
    a.max(b).max((a + b) / std::f64::consts::SQRT_2) - r
}

/// The basin with an arch carved into every side, the water in it, and what still shows of the guest.
fn basin(cfg: &Cfg) -> Vec<Op> {
    let l = Local(BASIN, rot(0.0, 0.0, 10.0), 1.0);
    let water = DEEP - 0.85;
    let shape = move |p: V3| {
        let q = l.local(p);
        let foot = smax(octagon(q, WIDE - 0.1), (q[2] - 0.75).max(-q[2] - 0.2), 0.15);
        let wall = smax(octagon(q, WIDE - 0.55), (q[2] - DEEP).max(-q[2] - 0.2), 0.12);
        let lip = smax(octagon(q, WIDE), (q[2] - DEEP).abs() - 0.42, 0.2);
        // inside: water with rings round the feet
        let d = (q - v(0.5, -2.2, water))[0].hypot(q[1] + 2.0);
        let inner = smax(octagon(q, WIDE - 1.25), water + 0.1 * (3.4 * d).cos() / (1.0 + 0.25 * d) - q[2], 0.1);
        smax(foot.min(wall).min(lip), -inner, 0.12) * 0.9
    };
    let e = v(WIDE + 0.5, WIDE + 0.5, 0.0);
    let mut o = vec![add(Func(shape, BASIN - e * 1.1 - UP * 0.3, BASIN + e * 1.1 + UP * (DEEP + 0.8)), 0.0)];
    for i in 0..8 {
        let m = l.r * rot(0.0, 0.0, 45.0 * i as f64);
        let k = Local(BASIN, m, 1.0);
        let y = -(WIDE - 0.55);
        // pointed arch, a flower in it
        let arch = [[-0.95, y, 1.0], [-0.95, y, 2.3], [-0.6, y, 3.1], [0.0, y, 3.65], [0.6, y, 3.1], [0.95, y, 2.3], [0.95, y, 1.0]];
        o.push(sub(k.tube(&arch, &[cfg.pick(0.17, 0.25)]), 0.04));
        for a in round(cfg.choose(6, 4), 0.0) {
            o.push(add(k.ell([0.42 * a.cos(), y, 2.1 + 0.42 * a.sin()], [cfg.pick(0.27, 0.36), 0.28, cfg.pick(0.27, 0.36)]), 0.04));
        }
        o.push(add(k.sphere([0.0, y, 2.1], cfg.pick(0.32, 0.4)), 0.04));
    }
    // two feet over the rim, crossed at the ankles, the toes up
    for (s, x, lean, z) in [(-1.0, 0.15, 20.0, 0.0), (1.0, 1.15, -14.0, 0.35)] {
        let heel = l.p(x, -(WIDE - 0.1), DEEP + 1.0 + z);
        o.push(add(Cone(l.p(1.3 - 1.3 * x, -0.9, water - 0.4), heel + l.dir(0.0, 0.5, 0.05), 0.95, 0.72), 0.12));
        let f = Local(heel, l.r * rot(-12.0, lean, 0.0), 1.0); // z: along the sole to the toes, -y: out of the sole
        o.push(add(union![0.5; f.ell([0.0, 0.0, 0.0], [0.78, 0.72, 0.82]), f.ell([0.0, 0.12, 1.2], [0.72, 0.55, 1.1]), f.ell([0.05 * s, -0.02, 2.2], [0.95, 0.52, 0.75])], 0.12));
        for (i, t) in linspace(0.0, 1.0, cfg.choose(5, 4)).enumerate() {
            let r = if i == 0 { 0.4 } else { cfg.pick(0.29, 0.38) };
            o.push(add(f.ell([-s * (0.62 - 1.3 * t), -0.02, 3.05 - 0.6 * t * t], [r, r, r + 0.12]), 0.05));
        }
    }
    // bubbles
    for (x, y, r) in [(-1.6, 0.6, 0.42), (-1.0, 1.0, 0.3), (-1.5, 1.35, 0.32), (-0.7, 0.3, 0.3)] {
        o.push(add(Sphere(l.p(x, y, water + 0.1), cfg.pick(r, r + 0.15)), 0.05));
    }
    o
}

/// Steam in curls that grow out of the water.
fn steam(cfg: &Cfg) -> Vec<Op> {
    let l = Local(BASIN + UP * (DEEP - 1.1), rot(0.0, 0.0, 10.0), 1.0);
    let r = |k: f64| [0.75 * k, 0.7 * k, 0.62 * k, 0.55 * k, 0.46 * k, cfg.pick(0.32, 0.46)];
    let curls: [&[[f64; 3]]; 3] = [
        &[[1.6, 0.9, 0.0], [2.0, 1.1, 2.6], [1.1, 1.3, 5.2], [1.9, 1.2, 7.9], [1.2, 1.1, 10.0], [0.2, 1.1, 10.3], [0.1, 1.1, 9.4], [0.7, 1.1, 9.2]],
        &[[2.2, -0.6, 0.0], [2.7, -0.4, 1.9], [2.1, -0.3, 3.9], [2.7, -0.3, 5.6], [3.4, -0.3, 5.5], [3.3, -0.3, 4.8]],
        &[[0.4, 1.9, 0.0], [0.1, 2.0, 2.3], [0.8, 2.0, 4.4], [0.1, 1.9, 6.2], [-0.6, 1.9, 6.0], [-0.4, 1.9, 5.3]],
    ];
    let mut o = Vec::new();
    for (i, p) in curls.into_iter().enumerate() {
        let k = [1.1, 0.95, 0.95][i];
        o.push(add(l.tube(&spline(&p.iter().map(|q| V3(*q)).collect::<Vec<_>>(), 5).iter().map(|q| q.0).collect::<Vec<_>>(), &r(k)), 0.15));
        // a thinner thread beside it, joined at the foot and higher up
        let side: Vec<[f64; 3]> = p[..4].iter().enumerate().map(|(j, q)| [q[0] + [0.5, -0.45, 0.45, 0.0][j], q[1] - [0.3, 0.45, 0.3, 0.0][j], q[2]]).collect();
        o.push(add(curve(&side.iter().map(|q| l.p(q[0], q[1], q[2])).collect::<Vec<_>>(), &[0.42 * k, cfg.pick(0.34, 0.46), cfg.pick(0.32, 0.45)]), 0.15));
    }
    o
}

/// The cloth round his hips, wrapped over and tucked in.
fn wrap() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.15 * ((9.0 - z) / 5.0).clamp(0.0, 1.0) * (6.0 * a + 0.8).cos() + 0.18 * (-((a - 0.45) / 0.22).powi(2)).exp()
    }
    let rows = vec![[3.6, 3.0, 2.65, 0.0, 0.0], [6.6, 2.8, 2.4, 0.0, 0.05], [9.0, 2.6, 2.15, 0.0, 0.1], [10.0, 2.4, 1.95, 0.0, 0.05]];
    Gown { rows, folds, frame: body().stand }
}

/// Bare foot on a wooden sole with two cleats and a strap.
fn clog(cfg: &Cfg, s: f64, y: f64) -> Vec<Op> {
    let b = body();
    let f = b.stand.dir(0.32 * s, -1.0, 0.0).unit();
    let (k, a) = two_bone(b.hip(s), b.stand.p(1.55 * s, y, 1.05), 4.4, 4.3, f);
    let mut o = crate::kits::temple_folk::bare_leg([b.hip(s), k, a], f * -1.0, 0.95);
    let l = Local(a, M3([f.cross(UP), f, UP]), 1.0);
    o.push(add(union![0.4; l.ell([0.0, -0.25, -0.5], [0.7, 0.78, 0.55]), l.cone([0.0, 0.0, -0.1], [0.0, 1.35, -0.6], 0.66, 0.44), l.ell([0.0, 1.3, -0.62], [0.86, 0.75, 0.36])], 0.15));
    for t in linspace(-0.6, 0.6, cfg.choose(5, 3)) {
        let big = t * s < -0.5;
        let r = if big { 0.36 } else { cfg.pick(0.28, 0.38) };
        o.push(add(l.cone([t, 1.5, -0.6], [1.12 * t, 2.1 - if big { 0.0 } else { 0.25 * (t * s + 0.6) }, -0.66], r, r), 0.06));
    }
    let g = TILE + H - a[2]; // the tiles
    o.push(add(l.cuboid([0.0, 0.7, -1.12], [1.05, 2.15, 0.34], 0.15), 0.05));
    for y in [-0.6, 1.75] {
        o.push(add(l.cuboid([0.0, y, 0.5 * (g - 1.1)], [1.0, 0.42, 0.5 * (-1.1 - g) + 0.15], 0.1), 0.06));
    }
    o.push(add(l.tube(&[[-1.0, 0.75, -0.95], [-0.62, 0.85, -0.08], [0.62, 0.85, -0.08], [1.0, 0.75, -0.95]], &[cfg.pick(0.4, 0.5)]), 0.06));
    o
}

fn torso(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let t = b.trunk;
    let mut o = clog(cfg, -1.0, 0.1);
    o.extend(clog(cfg, 1.0, -1.0));
    // broad back, soft belly
    o.push(add(b.jerkin(1.0, 0.0), 0.15));
    o.push(add(t.ell([0.0, -0.75, 10.9], [1.95, 1.65, 1.75]), 0.6));
    for s in [-1.0, 1.0] {
        o.push(add(t.ell_r([s * 1.05, -1.25, 14.0], [1.2, 0.75, 0.95], rot(0.0, s * 12.0, s * 14.0)), 0.3));
        o.push(add(t.sphere([s * 1.3, -1.97, 13.75], cfg.pick(0.17, 0.26)), 0.05));
        o.push(add(t.ell_r([s * 1.15, 1.25, 14.2], [1.0, 0.65, 1.4], rot(0.0, s * -14.0, 0.0)), 0.35)); // shoulder blade
        o.push(add(t.cone([s * 0.45, -1.2, 16.1], [s * 1.95, -0.65, 16.2], 0.3, 0.32), 0.25)); // collarbone
    }
    o.push(sub(t.ell([0.0, -2.42, 10.9], [0.2, 0.3, 0.26]), 0.12));
    o.push(sub(t.tube(&[[0.0, 1.75, 15.2], [0.0, 1.7, 12.8], [0.0, 1.85, 10.6]], &[0.16]), 0.25));
    if !cfg.fdm {
        // hair on the chest
        for (x, z) in [(-0.45, 14.5), (0.4, 14.4), (0.0, 13.9), (-0.3, 13.4), (0.3, 13.3), (0.0, 12.7)] {
            let y = -1.82 - 0.06 * (14.5 - z);
            o.push(add(t.tube(&[[x, y, z], [0.7 * x, y - 0.2, z - 0.35], [0.4 * x, y - 0.05, z - 0.7]], &[0.22, 0.17]), 0.08));
        }
    }
    o.push(b.neck(1.05));
    let w = wrap();
    let mut late = vec![add(w.band(-180.0, 180.0, 3.95, 0.0, cfg.pick(0.34, 0.46)), 0.05)];
    if !cfg.fdm {
        for z in [4.7, 5.2] {
            late.push(add(w.band(-180.0, 180.0, z, 0.0, 0.22), 0.05)); // woven stripes
        }
    }
    late.push(add(curve(&w.line(&[(-150.0, 9.5), (-80.0, 9.9), (0.0, 9.5), (32.0, 9.3)], 0.12), &[0.42, 0.5, 0.55]), 0.1));
    late.push(add(curve(&w.line(&[(180.0, 9.6), (110.0, 9.8), (32.0, 9.3)], 0.12), &[0.42, 0.5, 0.55]), 0.1));
    let k = w.on(32.0, 9.3, 0.4).0;
    late.push(add(Sphere(k, 0.75), 0.1));
    late.push(add(curve(&[k, w.on(34.0, 8.0, 0.4).0, w.on(30.0, 6.4, 0.35).0], &[0.5, 0.62, 0.7]), 0.08));
    // string of soap at his right hip
    let p = [w.on(-52.0, 9.5, 0.3).0, w.on(-50.0, 7.6, 0.75).0, w.on(-47.0, 5.6, 0.75).0, w.on(-48.0, 3.8, 0.7).0];
    late.push(add(curve(&p, &[cfg.pick(0.3, 0.44)]), 0.06));
    let n = w.on(-50.0, 7.0, 0.0).1;
    for (i, t) in [0.24, 0.52, 0.8].into_iter().enumerate() {
        let q = spline(&p, 10);
        let c = q[(t * (q.len() - 1) as f64) as usize];
        let m = basis(n, UP + v(0.3 * (i as f64 - 1.0), 0.0, 0.0));
        late.push(add(Cuboid(c, v(0.85, 0.72, 0.52), 0.25, m), 0.05));
        late.push(sub(Sphere(c + n * 0.75, cfg.pick(0.34, 0.4)), 0.06));
    }
    o.push(add(w, 0.1));
    o.extend(late);
    o
}

/// Towel wound round his head, the big mustache, the raised eyebrow.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = body().head;
    let mut o = face(cfg, &l, Mouth::Shut, (0.12, -0.03), (0.7, 0.36), 0.0);
    o.extend(talking(cfg, &l, 0.42, 0.28));
    o.extend(brows(cfg, &l, [(0.5, 0.75), (0.7, 1.12)], 0.24));
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 1.0, -1.5, -0.9], [0.62, 0.55, 0.6]), 0.25));
        o.extend(lock(cfg, &l, &[[s * 0.15, -2.4, -0.95], [s * 0.85, -2.4, -1.05], [s * 1.6, -2.05, -0.95], [s * 2.05, -1.75, -0.35]], [0.0, 0.0, 1.0], 0.26, 3, (0.4, 0.28), 0.1));
        o.extend(lock(cfg, &l, &[[s * 1.75, -0.6, 0.8], [s * 1.85, -0.75, 0.0], [s * 1.7, -0.95, -0.8]], [0.0, 1.0, 0.0], 0.24, 2, (0.32, 0.27), 0.08));
    }
    o.push(add(l.ell([0.0, 0.35, 0.75], [1.95, 2.05, 1.95]), 0.1));
    // three turns of the towel, the end tucked in over his left ear
    for k in 0..3 {
        let k = k as f64;
        let turn: Vec<[f64; 3]> = linspace(0.0, 360.0, 25)
            .map(|a| {
                let (s, c) = a.to_radians().sin_cos();
                [(2.1 - 0.28 * k) * s, 0.35 - (2.2 - 0.28 * k) * c, 1.35 + 0.68 * k + 0.22 * c + 0.2 * (a.to_radians() * 1.0 + 2.1 * k).sin()]
            })
            .collect();
        o.push(add(l.tube(&turn, &[cfg.pick(0.58, 0.64)]), 0.12));
    }
    o.push(add(l.ell([0.0, 0.35, 2.7], [1.35, 1.4, 0.75]), 0.15));
    o.push(add(l.tube(&[[1.5, -0.6, 2.0], [2.15, -0.1, 1.9], [2.65, 0.3, 1.1], [2.6, 0.5, 0.0]], &[0.5, 0.6, 0.6, 0.66]), 0.1));
    if !cfg.fdm {
        for a in linspace(-150.0, 150.0, 9) {
            // twist of the cloth
            let (s, c) = a.to_radians().sin_cos();
            o.push(sub(l.tube(&[[2.6 * s, 0.35 - 2.7 * c, 1.0 + 0.2 * c], [2.62 * s + 0.35 * c, 0.35 - 2.7 * c + 0.35 * s, 1.75 + 0.2 * c]], &[0.12]), 0.06));
        }
    }
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let t = b.trunk;
    let bare: Sleeve = |c, j| bare_arm(c, j, 1.0, 0.0);
    let mut o = Vec::new();
    // the ladle: a copper bowl on a long handle, water running over its edge
    let c = t.p(-4.9, -3.0, 17.6);
    let d = t.dir(-0.12, -0.16, 1.0);
    let r = cfg.r_haft(0.45);
    let top = c + d * 6.2;
    o.push(add(rod(c - d * 2.6, top, r), 0.05));
    o.push(add(Sphere(c - d * 2.7, r + 0.18), 0.06));
    let e = t.dir(-0.2, -1.0, 0.0).perp(UP).unit();
    let q = top + e * 1.35 - UP * 0.35;
    o.push(add(curve(&[top - d * 0.4, top + UP * 0.35 + e * 0.15, q - e * 1.0 + UP * 0.45], &[r, r, r]), 0.08));
    let bowl = Local(q, M3::ID, 1.0);
    o.push(add(turned(bowl, &[(-1.45, 0.5), (-1.0, 1.15), (-0.3, 1.55), (0.5, 1.7)]), 0.08));
    o.push(add(hoop(bowl.p(0.0, 0.0, 0.45), UP, 1.6, cfg.pick(0.28, 0.42)), 0.05));
    o.push(sub(bowl.ell([0.0, 0.0, 0.75], [1.3, 1.3, 0.75]), 0.08));
    let g = q + e * 1.55 + UP * 0.35;
    o.push(add(curve(&[g - e * 0.4, g + e * 0.12 - UP * 0.5, g - e * 0.05 - UP * 1.6], &[cfg.pick(0.34, 0.45), cfg.pick(0.3, 0.42), cfg.pick(0.42, 0.52)]), 0.08));
    let sh = b.shoulder(-1.0);
    o.extend(holding(cfg, sh, Hold { c, axis: d, rh: r, out: sh - c, thumb: 1.0 }, t.dir(-1.0, 0.2, -0.6), bare).0);
    // left forearm level before him, palm up, five folded towels on it
    let sh = b.shoulder(1.0);
    let c = t.p(3.0, -5.2, 10.4);
    let fwd = t.dir(-0.1, -1.0, 0.06).unit();
    let (p, el, _) = open_arm(cfg, 1.0, sh, c, fwd, UP, t.dir(0.5, 0.7, -1.0), [(5.0, 1.0), (4.0, 1.05), (4.0, 1.0), (6.0, 0.95)], 0.0, bare);
    o.extend(p);
    let mid = mix(el, c, 0.68);
    let f = (c - el).with_z(0.0).unit();
    let m = M3([f.cross(UP), f, UP]);
    let mut z = 0.55;
    let h = cfg.pick(0.52, 0.62);
    for (i, turn) in cfg.choose(vec![3.0, -5.0, 4.0, -2.0, 6.0], vec![3.0, -5.0, 4.0, -2.0]).into_iter().enumerate() {
        let k = Local(mid + UP * (z + h) + m * v(0.1 * (i as f64 * 1.7).sin(), 0.1 * (i as f64).cos(), 0.0), m * rot(0.0, 0.0, turn), 1.0);
        o.push(add(k.cuboid([0.0, 0.0, 0.0], [2.05, 1.75, h], 0.42), if i == 0 { 0.15 } else { 0.03 }));
        // the fold on one side, the layers on the other
        if !cfg.fdm {
            o.push(sub(k.tube(&[[-1.6, -1.77, 0.0], [2.05, -1.77, 0.0]], &[0.12]), 0.06));
            o.push(sub(k.tube(&[[2.07, -1.6, 0.0], [2.07, 1.6, 0.0]], &[0.12]), 0.06));
            for x in [-1.2, -0.85] {
                o.push(sub(k.tube(&[[x, -1.78, -h], [x, -1.78, h]], &[0.08]), 0.04)); // woven border
            }
        }
        z += 2.0 * h - 0.08;
    }
    o.push(add(Ellipsoid(mid + UP * 0.45, v(0.9, 1.4, 0.5), m), 0.1)); // bears the lowest one
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = floor(cfg);
    ops.extend(basin(cfg));
    ops.extend(steam(cfg));
    ops.extend(torso(cfg));
    ops.extend(head(cfg));
    ops.extend(arms(cfg));
    let crown = body().head.p(0.0, 0.35, 3.4)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
