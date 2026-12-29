//! Haunted Gothic Town (#141): the set kit. Crooked storeys, sagging slate roofs, wet cobbles, boarded openings, dead
//! growth, iron fences, graves and coffins, gargoyles, pews, a rose window. A face runs along x, y is the depth into the wall (0 = outer face), z is up.
use crate::geom::{M3, V3, v};
use crate::kits::capital::{FACES, relief};
use crate::kits::eth_house::courses;
use crate::kits::mountain::face_xf;
use crate::kits::ruin::{crack, creeper};
use crate::kits::village::{
    Opening, T, arange, at, bevel_plate, bx, cone, cyl, cyl_y, diff, face_ops, hull, place, prism, rod, rope, sphere, union,
};
use crate::kits::village_masonry::ashlar_texture;
use crate::kits::village_walls::{brace, floorboards, gable_roof, lip_frame, opening_cut, opening_dress, planks, pointed_shape, slope_xf};
use crate::rng::Rng;
use crate::{Cfg, Manifold};
use std::f64::consts::PI;

/// Top of the cobbles.
pub const ZG: f64 = 2.0;
/// Floor of a ground storey.
pub const ZF: f64 = 3.0;
/// Pitch of the slate rows of `gable_roof`.
const ROW: f64 = 2.6;

/// Slant of a storey that keeps its floors level: it moves by kx, ky per mm of height above z0, where it is off by dx, dy.
/// Build the storey upright, then slant it with `of`.
#[derive(Clone, Copy)]
pub struct Lean {
    kx: f64,
    ky: f64,
    z0: f64,
    dx: f64,
    dy: f64,
}

impl Lean {
    pub fn new(kx: f64, ky: f64, z0: f64) -> Lean {
        Lean { kx, ky, z0, dx: 0.0, dy: 0.0 }
    }

    /// The slant of the next storey, which stands on this one at the height z.
    pub fn above(self, kx: f64, ky: f64, z: f64) -> Lean {
        let h = z - self.z0;
        Lean { kx, ky, z0: z, dx: self.dx + self.kx * h, dy: self.dy + self.ky * h }
    }

    pub fn of(self, m: &Manifold) -> Manifold {
        let axes = M3([v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(self.kx, self.ky, 1.0)]);
        place(m, axes, v(self.dx - self.kx * self.z0, self.dy - self.ky * self.z0, 0.0))
    }
}

/// Ground plate of half sizes hx, hy: wet cobbles with puddles [x, y, r] and dead leaves. dry: rectangles
/// [x0, x1, y0, y1] under the buildings, where no cobbles are laid.
pub fn wet_plate(cfg: &Cfg, hx: f64, hy: f64, rng: &mut Rng, dry: &[[f64; 4]], puddles: &[[f64; 3]], leaves: usize) -> Manifold {
    let [sx, sy] = cfg.choose([3.0, 2.3], [4.2, 3.2]);
    let (gap, dep) = (cfg.pick(0.35, 0.6), cfg.pick(0.45, 0.5));
    let (ex, ey, bed) = (hx - 0.9, hy - 0.9, ZG - dep);
    let mut parts = vec![bevel_plate(-hx, hx, -hy, hy, bed, 0.6)];
    let covered = |x: f64, y: f64, m: f64| dry.iter().any(|r| x > r[0] + m && x < r[1] - m && y > r[2] + m && y < r[3] - m);
    let n = (2.0 * ey / sy).round();
    let dy = 2.0 * ey / n;
    for j in 0..n as usize {
        let y = -ey + (j as f64 + 0.5) * dy;
        let mut x = -ex;
        while x < ex - 0.1 {
            let mut b = x + sx * rng.uniform(0.75, 1.25) * if j % 2 == 1 && x == -ex { 0.6 } else { 1.0 };
            if ex - b < sx * 0.6 {
                b = ex;
            }
            let xm = (x + b) / 2.0;
            let rise = rng.uniform(-0.12, 0.12);
            if !covered(xm, y, 1.6) && !puddles.iter().any(|p| (xm - p[0]).hypot(y - p[1]) < p[2]) {
                let (x0, x1, y0, y1) = (x + gap / 2.0, b - gap / 2.0, y - (dy - gap) / 2.0, y + (dy - gap) / 2.0);
                let i = 0.35;
                parts.push(hull(&[
                    bx(x0, x1, y0, y1, bed - 0.3, ZG - 0.22),
                    bx(x0 + i, x1 - i, y0 + i, y1 - i, ZG - 0.1, ZG + rise),
                ]));
            }
            x = b;
        }
    }
    for &[x, y, r] in puddles {
        let mut water = vec![cyl(x, y, bed - 0.3, r + 0.8, dep + 0.1, cfg.seg(40))];
        if !cfg.fdm {
            // a drop has just fallen in
            let ring = |r: f64| &cyl(x, y, bed, r, dep, 32) - &cyl(x, y, bed - 1.0, r - 0.6, 3.0, 32);
            water.extend([ring(r * 0.75), ring(r * 0.4)]);
        }
        parts.push(&union(&water) ^ &bx(-ex, ex, -ey, ey, 0.5, 5.0));
    }
    let mut left = leaves;
    for _ in 0..leaves * 6 {
        let (x, y, a) = (rng.uniform(-ex + 1.6, ex - 1.6), rng.uniform(-ey + 1.6, ey - 1.6), rng.uniform(0.0, 360.0));
        if left > 0 && !covered(x, y, -1.8) {
            parts.push(leaf(cfg, a).translate(x, y, ZG + 0.05));
            left -= 1;
        }
    }
    union(&parts)
}

/// Fallen leaf, half sunk in what it lies on.
pub fn leaf(cfg: &Cfg, a: f64) -> Manifold {
    let s = cfg.pick(1.0, 1.35);
    let ball = |x: f64, r: [f64; 3]| sphere(1.0, 10).scale(r[0] * s, r[1] * s, r[2]).translate(x * s, 0.0, 0.0);
    hull(&[ball(0.0, [0.7, 0.75, 0.45]), ball(1.2, [0.3, 0.3, 0.35]), ball(-0.8, [0.3, 0.3, 0.35])]).rotate(0.0, 0.0, a)
}

/// Dark dressed stone with quoins for a face of length l.
pub fn stone(cfg: &Cfg, l: f64, z0: f64, z1: f64, rng: &mut Rng, parity: i64) -> Manifold {
    ashlar_texture(cfg, l, z0, z1, rng, parity, true, true, None, cfg.choose([4.5, 8.0], [7.0, 10.0]))
}

/// Warped half-timber for a face of length l: no post is upright and no rail level.
pub fn warped_timber(cfg: &Cfg, l: f64, z0: f64, z1: f64, rng: &mut Rng) -> Manifold {
    let (bw, p) = (cfg.pick(1.7, 1.9), 0.6);
    let (h, b) = (z1 - z0, bw / 2.0);
    let mut out = vec![
        bx(-l / 2.0 - p, -l / 2.0 + 2.2, -p, 0.3, z0, z1),
        bx(l / 2.0 - 2.2, l / 2.0 + p, -p, 0.3, z0, z1),
        bx(-l / 2.0, l / 2.0, -p, 0.3, z0, z0 + bw),
        bx(-l / 2.0, l / 2.0, -p, 0.3, z1 - bw, z1),
    ];
    let n = (l / 8.5).round().max(2.0);
    let step = l / n;
    for k in 1..n as usize {
        let x = -l / 2.0 + k as f64 * step + rng.uniform(-0.6, 0.6);
        let d = rng.uniform(0.3, 1.0) * if rng.unit() < 0.5 { -1.0 } else { 1.0 };
        out.push(relief(&[[x - b - d, z0], [x + b - d, z0], [x + b + d, z1], [x - b + d, z1]], p, 0.3));
    }
    let (zr, d) = (z0 + 0.42 * h, rng.uniform(-0.7, 0.7));
    out.push(relief(&[[-l / 2.0, zr - b - d], [l / 2.0, zr - b + d], [l / 2.0, zr + b + d], [-l / 2.0, zr + b - d]], p, 0.3));
    for s in [-1.0, 1.0] {
        out.push(brace(s * (l / 2.0 - 1.6), zr, s * (l / 2.0 - step + 0.6), z0 + b, bw));
    }
    union(&out)
}

/// A place [x, z] where the plaster has come off the laths: what to cut from the wall and what to add.
pub fn bare_lath(cfg: &Cfg, outline: &[[f64; 2]]) -> [Manifold; 2] {
    let (pitch, w) = (cfg.pick(1.5, 2.4), cfg.pick(0.8, 1.3));
    let [lo, hi] = [f64::min, f64::max].map(|f| [0, 1].map(|i| outline.iter().map(|p| p[i]).reduce(f).unwrap_or(0.0)));
    let laths: Vec<Manifold> = arange(lo[1] + 0.3, hi[1], pitch).into_iter().map(|z| bx(lo[0], hi[0], 0.15, 0.9, z, z + w)).collect();
    [relief(outline, 0.1, 0.6), &union(&laths) ^ &relief(outline, 0.0, 0.9)]
}

/// Facing of a wall: the name of the face, its length.
pub type Skin<'a> = &'a dyn Fn(&str, f64, &mut Rng) -> Manifold;

/// `stone` for the walls of a storey; the quoins of neighboring faces alternate.
pub fn stone_skin<'a>(cfg: &'a Cfg, z0: f64, z1: f64) -> impl Fn(&str, f64, &mut Rng) -> Manifold + 'a {
    move |face, l, rng| stone(cfg, l, z0, z1, rng, if matches!(face, "front" | "back") { 0 } else { 1 })
}

/// `warped_timber` for the walls of a storey.
pub fn timber_skin<'a>(cfg: &'a Cfg, z0: f64, z1: f64) -> impl Fn(&str, f64, &mut Rng) -> Manifold + 'a {
    move |_, l, rng| warped_timber(cfg, l, z0, z1, rng)
}

/// What time has done to a face, [u, z].
pub enum Wear {
    /// The plaster is off the laths inside this outline.
    Lath(Vec<[f64; 2]>),
    /// A crack along these points; it runs under the timbers.
    Crack(Vec<[f64; 2]>),
}

/// Walls and floor of a storey round the rectangle r = [x0, x1, y0, y1]: from zb to zt, floor at zin, with openings, facing
/// and coursed (stone) or boarded inner faces. ops, wear: openings and decay of each face; style as in `opening_dress`.
pub fn storey(
    cfg: &Cfg,
    r: [f64; 4],
    [zb, zt, zin]: [f64; 3],
    ops: &[(&str, Vec<Opening>)],
    wear: &[(&str, Vec<Wear>)],
    style: &str,
    skin: Skin,
    rng: &mut Rng,
) -> Manifold {
    let [x0, x1, y0, y1] = r;
    let body = &bx(x0, x1, y0, y1, zb, zt) - &bx(x0 + T, x1 - T, y0 + T, y1 - T, zin, zt + 1.0);
    let (mut skins, mut cuts, mut dress, mut inner) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for face in FACES {
        let l = if matches!(face, "front" | "back") { x1 - x0 } else { y1 - y0 };
        let put = |m: &Manifold| face_xf(m, face, x0, x1, y0, y1);
        let facing = skin(face, l, rng);
        for w in face_ops(wear, face) {
            match w {
                Wear::Lath(outline) => {
                    let [cut, laths] = bare_lath(cfg, outline);
                    inner.push(put(&(&cut - &facing)));
                    dress.push(put(&laths));
                }
                Wear::Crack(pts) => inner.push(put(&crack(cfg, pts, 0.0, 0.5))),
            }
        }
        skins.push(put(&facing));
        for o in face_ops(ops, face) {
            cuts.push(put(&opening_cut(cfg, o, T)));
            dress.push(put(&opening_dress(cfg, o, style, T)));
        }
        let li = l - 2.0 * T;
        let joints = if style == "stone" {
            courses(cfg, li, zin + 0.2, zt, rng, 0.3, cfg.choose([3.4, 4.0], [4.4, 5.0]), cfg.choose([5.0, 9.0], [8.0, 12.0]))
        } else {
            let (g, pitch) = (cfg.pick(0.18, 0.3), cfg.pick(2.6, 3.6));
            let mut j: Vec<Manifold> =
                arange(-li / 2.0 + pitch, li / 2.0 - 1.2, pitch).into_iter().map(|x| bx(x - g, x + g, -1.0, 0.3, zin, zin + 8.0)).collect();
            j.push(bx(-li / 2.0, li / 2.0, -1.0, 0.3, zin + 8.0, zin + 8.0 + 2.0 * g));
            union(&j)
        };
        inner.push(match face {
            "front" => face_xf(&joints, "back", x0, x1, y0, y0 + T),
            "back" => face_xf(&joints, "front", x0, x1, y1 - T, y1),
            "left" => face_xf(&joints, "right", x0, x0 + T, y0, y1),
            _ => face_xf(&joints, "left", x1 - T, x1, y0, y1),
        });
    }
    let walls = diff(&union(&[vec![diff(&body, &inner)], skins].concat()), &cuts);
    union(&[vec![walls], dress].concat())
}

/// Locating lip under the floor at z inside the walls r = [x0, x1, y0, y1] of the floor below, without the solids `keep`.
pub fn floor_lip(r: [f64; 4], z: f64, keep: &[Manifold]) -> Manifold {
    let m = lip_frame(r[1] - r[0], r[3] - r[2], z + 0.5, 3.5, T, 1.6, 0.0);
    diff(&m.translate((r[0] + r[1]) / 2.0, (r[2] + r[3]) / 2.0, 0.0), keep)
}

/// Joints to cut into the boards of the floor at z between the walls r.
pub fn floor_joints(cfg: &Cfg, r: [f64; 4], z: f64) -> Manifold {
    floorboards(r[1] - r[0], r[3] - r[2], z, T, cfg.pick(2.8, 3.6)).translate((r[0] + r[1]) / 2.0, (r[2] + r[3]) / 2.0, 0.0)
}

/// Pointed window with its foot at z0.
pub fn window(u: f64, z0: f64, w: f64, h: f64) -> Opening {
    Opening { kind: "pointed", u, z0, w, h, shutters: false, ..Opening::default() }
}

/// Pointed doorway without a leaf.
pub fn doorway(u: f64, z0: f64, w: f64, h: f64) -> Opening {
    Opening { kind: "pointed_door", u, z0, w, h, shutters: false, ..Opening::default() }
}

/// Board nailed on a face, its middle at (u, z), turned by a degrees.
fn board(cfg: &Cfg, u: f64, z: f64, l: f64, a: f64) -> Manifold {
    let y = cfg.pick(-1.6, -1.8);
    let mut m = vec![bx(-l / 2.0, l / 2.0, y, 0.1, -1.1, 1.1)];
    if !cfg.fdm {
        m.extend([-1.0, 1.0].map(|s| cyl_y(s * (l / 2.0 - 1.0), 0.1, 0.42, y - 0.35, y + 0.2, 8)));
    }
    union(&m).rotate(0.0, a, 0.0).translate(u, 0.0, z)
}

/// n boards nailed across an opening.
pub fn boarded(cfg: &Cfg, o: &Opening, n: usize, rng: &mut Rng) -> Manifold {
    let boards: Vec<Manifold> = (0..n)
        .map(|k| {
            let z = o.z0 + o.h * (k as f64 + 0.55) / n as f64;
            let a = rng.uniform(4.0, 10.0) * if k % 2 == 0 { 1.0 } else { -1.0 };
            board(cfg, o.u + rng.uniform(-0.3, 0.3), z, o.w + rng.uniform(4.4, 5.6), a)
        })
        .collect();
    union(&boards)
}

/// Shut pair of plank shutters over a pointed window, with a round hole in each leaf.
pub fn shut_shutters(cfg: &Cfg, o: &Opening) -> Manifold {
    let (y, g) = (cfg.pick(-1.2, -1.5), cfg.pick(0.17, 0.28));
    let leaf = pointed_shape(cfg, o.u, o.z0, o.w, o.h, y, 0.3, 0.4, None);
    let mut cuts = vec![bx(o.u - 1.4 * g, o.u + 1.4 * g, y - 1.0, y + 0.5, o.z0 - 1.0, o.z0 + o.h + 1.0)];
    for s in [-1.0, 1.0] {
        cuts.push(bx(o.u + s * o.w / 4.0 - g, o.u + s * o.w / 4.0 + g, y - 1.0, y + 0.3, o.z0 - 1.0, o.z0 + o.h));
        cuts.push(cyl_y(o.u + s * o.w / 4.0, o.z0 + o.h * 0.62, 0.6, y - 1.0, y + 0.7, 14));
    }
    let battens = [0.14, 0.42].map(|f| {
        let z = o.z0 + o.h * f;
        &bx(o.u - o.w / 2.0, o.u + o.w / 2.0, y - 0.4, y + 0.4, z, z + 1.1) - &cuts[0]
    });
    union(&[vec![diff(&leaf, &cuts)], battens.to_vec()].concat())
}

/// Shutter on the side s (-1 or 1) of a window, turned by `tilt` degrees on its last hinge, cracked and short of a corner.
pub fn shutter(cfg: &Cfg, o: &Opening, s: f64, tilt: f64) -> Manifold {
    let (w, h, y) = (o.w * 0.62, o.h * 0.8, cfg.pick(-1.1, -1.4));
    let panel = planks(0.0, w, 0.0, h, y, 0.1, true, cfg.pick(1.8, 2.6), 0.3);
    let battens = [h * 0.14, h * 0.76].map(|z| bx(0.3, w - 0.3, y - 0.4, y + 0.4, z, z + 1.1));
    let split = crack(cfg, &[[w * 0.3, h + 0.5], [w * 0.55, h * 0.68], [w * 0.35, h * 0.45], [w * 0.7, h * 0.2]], y, 0.6);
    let corner = bx(-1.6, 1.6, -4.0, 2.0, -1.6, 1.6).rotate(0.0, 38.0, 0.0).translate(w, 0.0, 0.0);
    let m = diff(&union(&[vec![panel], battens.to_vec()].concat()), &[split, corner]);
    let m = if s < 0.0 { m.mirror([1.0, 0.0, 0.0]) } else { m };
    m.translate(0.0, 0.0, -h).rotate(0.0, tilt, 0.0).translate(o.u + s * (o.w / 2.0 + 1.6), 0.0, o.z0 + h)
}

/// What is painted or nailed on a door as a warning.
#[derive(Clone, Copy)]
pub enum Warning {
    /// A painted cross that has run.
    Cross,
    /// A notice under two crossed boards.
    Notice,
    /// A struck-out ring over a tally of the dead.
    Ring,
}

/// Shut plank door in a pointed doorway, with its warning.
pub fn shut_door(cfg: &Cfg, o: &Opening, warning: Warning) -> Manifold {
    let (y, g) = (0.9, cfg.pick(0.17, 0.28));
    let leaf = pointed_shape(cfg, o.u, o.z0 - 0.1, o.w, o.h + 0.1, y, y + 1.3, 0.15, None);
    let pitch = cfg.pick(2.2, 3.0);
    let grooves: Vec<Manifold> = arange(o.u - o.w / 2.0 + pitch, o.u + o.w / 2.0 - 1.0, pitch)
        .into_iter()
        .map(|x| bx(x - g, x + g, y - 1.0, y + 0.3, o.z0, o.z0 + o.h))
        .collect();
    let mut out = vec![diff(&leaf, &grooves)];
    // hinge straps, latch
    let iron = |x0: f64, x1: f64, z: f64| bx(x0, x1, y - 0.4, y + 0.4, z, z + cfg.pick(0.9, 1.1));
    out.extend([4.0, 19.0].map(|z| iron(o.u - o.w / 2.0 - 0.1, o.u + o.w * 0.16, o.z0 + z)));
    out.push(cyl_y(o.u + o.w / 2.0 - 1.5, o.z0 + 12.0, 0.75, y - 0.7, y + 0.4, 14));
    // paint: strokes that stand a little off the planks
    let w = cfg.pick(0.65, 0.75);
    let z = o.z0 + 13.0;
    let stroke = |a: [f64; 2], b: [f64; 2]| {
        let e = |p: [f64; 2]| cyl_y(o.u + p[0], z + p[1], w, y - 0.5, y + 0.4, 12);
        hull(&[e(a), e(b)])
    };
    match warning {
        Warning::Cross => {
            out.extend([stroke([-2.8, -3.6], [2.6, 3.8]), stroke([-2.6, 3.4], [2.8, -3.2])]);
            // the paint has run
            out.extend([stroke([-2.8, -3.6], [-2.8, -6.4]), stroke([0.0, 0.0], [0.0, -3.4]), stroke([2.8, -3.2], [2.8, -5.0])]);
        }
        Warning::Notice => {
            let sheet = bx(o.u - 2.3, o.u + 2.3, y - 0.6, y + 0.4, z - 3.4, z + 3.0);
            let lines = [1.4, 0.0, -1.4].map(|d| bx(o.u - 1.6, o.u + 1.6, y - 1.0, y - 0.3, z + d - 0.2, z + d + 0.2));
            out.push(if cfg.fdm { sheet } else { diff(&sheet, &lines) });
            out.extend([board(cfg, o.u, o.z0 + 5.0, o.w + 5.0, 11.0), board(cfg, o.u, o.z0 + 21.4, o.w + 5.0, -14.0)]);
        }
        Warning::Ring => {
            let r = 2.7;
            let c = |r: f64, y0: f64| cyl_y(o.u, z + 1.0, r, y0, y + 0.4, 40);
            out.extend([&c(r + w, y - 0.5) - &c(r - w, y - 2.0), stroke([-3.2, -2.2], [3.2, 4.2])]);
            out.extend([-2.4, -0.4, 1.6].map(|x| stroke([x, -4.2], [x + 0.4, -6.6])));
        }
    }
    union(&out)
}

/// Dead ivy on a face along the points [u, z]: bare stems with side shoots and a last few leaves.
pub fn dead_ivy(cfg: &Cfg, path: &[[f64; 2]], rng: &mut Rng) -> Manifold {
    let leaf = Some(cfg.pick(0.9, 1.4));
    let mut out = vec![creeper(cfg, path, rng, None, leaf, 6.0)];
    for (k, q) in path.windows(2).enumerate() {
        let s = if k % 2 == 0 { 1.0 } else { -1.0 };
        let (u, z) = ((q[0][0] + q[1][0]) / 2.0, (q[0][1] + q[1][1]) / 2.0);
        let tip = [u + s * rng.uniform(2.4, 3.6), z + rng.uniform(1.6, 3.0)];
        out.push(creeper(cfg, &[[u, z], [u + s * 1.4, z + 0.5], tip], rng, None, leaf, 9.0));
    }
    union(&out)
}

/// Iron railing along x from x0 to x1 on the plane y = 0, standing on z: square posts, two rails, pales with spear heads.
pub fn fence(cfg: &Cfg, x0: f64, x1: f64, z: f64, h: f64) -> Manifold {
    let mut out: Vec<Manifold> = [x0 + 0.85, x1 - 0.85]
        .into_iter()
        .flat_map(|x| [bx(x - 0.85, x + 0.85, -0.85, 0.85, z - 0.5, z + h), sphere(1.05, 14).translate(x, 0.0, z + h + 0.5)])
        .collect();
    out.extend(rails(cfg, x0 + 0.5, x1 - 0.5, z, h));
    let l = x1 - x0 - 1.7;
    let n = (l / cfg.pick(2.3, 3.1)).round().max(2.0);
    out.extend((1..n as usize).map(|k| pale(cfg, x0 + 0.85 + l * k as f64 / n, z - 0.4, z + h - 0.8)));
    union(&out)
}

fn rails(cfg: &Cfg, x0: f64, x1: f64, z: f64, h: f64) -> [Manifold; 2] {
    let (t, w) = (cfg.pick(0.45, 0.6), cfg.pick(1.0, 1.2));
    [1.2, h - 3.0].map(|d| bx(x0, x1, -t, t, z + d, z + d + w))
}

fn pale(cfg: &Cfg, x: f64, z0: f64, z1: f64) -> Manifold {
    let [r, wide, tip] = cfg.choose([0.48, 0.8, 0.36], [0.65, 0.95, 0.6]);
    let head = hull(&[(0.0, r), (0.7, wide), (2.0, tip)].map(|(d, r)| sphere(r, 10).translate(x, 0.0, z1 + d)));
    union(&[cyl(x, 0.0, z0, r, z1 - z0, 12), head])
}

/// Leaf of an iron gate from its hinge at x = 0 to x = w on the plane y = 0; the heads of the pales rise to the middle.
pub fn gate(cfg: &Cfg, w: f64, z: f64, h: f64) -> Manifold {
    let s = 0.75;
    let mut out = vec![bx(0.0, 2.0 * s, -s, s, z - 0.3, z + h), bx(w - 2.0 * s, w, -s, s, z - 0.3, z + h)];
    out.extend(rails(cfg, 0.5, w - 0.5, z, h));
    let n = ((w - 2.0 * s) / cfg.pick(2.1, 3.0)).round().max(2.0);
    out.extend((1..n as usize).map(|k| {
        let f = k as f64 / n;
        pale(cfg, s + (w - 2.0 * s) * f, z + 1.4, z + h - 1.6 + 2.0 * (PI * f).sin())
    }));
    union(&out)
}

/// Gravestone on z, its face to -Y: 0 = pointed slab, 1 = rounded slab, 2 = cross.
pub fn grave(cfg: &Cfg, kind: usize, h: f64) -> Manifold {
    let (w, t) = (h * 0.62, 0.9);
    let foot = bx(-w / 2.0 - 0.6, w / 2.0 + 0.6, -t - 0.6, t + 0.6, -0.5, 1.1);
    if kind == 2 {
        let a = 1.0;
        let arm = bx(-w / 2.0, w / 2.0, -t, t, h * 0.62, h * 0.62 + 2.0 * a);
        let ring = &cyl_y(0.0, h * 0.62 + a, w * 0.4, -t * 0.7, t * 0.7, cfg.seg(36))
            - &cyl_y(0.0, h * 0.62 + a, w * 0.4 - cfg.pick(0.7, 1.0), -3.0, 3.0, cfg.seg(36));
        return union(&[foot, bx(-a, a, -t, t, 0.0, h), arm, ring]);
    }
    let slab = if kind == 0 {
        pointed_shape(cfg, 0.0, 0.0, w, h, -t, t, 0.0, None)
    } else {
        union(&[bx(-w / 2.0, w / 2.0, -t, t, 0.0, h - w / 2.0), cyl_y(0.0, h - w / 2.0, w / 2.0, -t, t, cfg.seg(40))])
    };
    let g = cfg.pick(0.2, 0.3);
    let lines = [0.32, 0.46].map(|f| bx(-w * 0.3, w * 0.3, -t - 1.0, -t + 0.35, h * f - g, h * f + g));
    let sign = [bx(-0.4, 0.4, -t - 0.35, 0.0, h * 0.58, h * 0.84), bx(-1.1, 1.1, -t - 0.35, 0.0, h * 0.7, h * 0.7 + 0.8)];
    union(&[vec![foot, diff(&slab, &lines)], sign.to_vec()].concat())
}

/// Bare tree with its foot at p. Every twig stays inside room = [x0, x1, y0, y1, top].
pub fn bare_tree(cfg: &Cfg, p: V3, h: f64, room: [f64; 5], rng: &mut Rng) -> Manifold {
    let least = cfg.pick(0.5, 0.75);
    let keep = |q: V3, r: f64| {
        let side = |a: f64, lo: f64, hi: f64| a.max(lo + r).min(hi - r);
        v(side(q[0], room[0], room[1]), side(q[1], room[2], room[3]), q[2].min(room[4] - r))
    };
    let r0 = h * 0.075;
    let ball = |q: V3, r: f64| at(&sphere(r, 12), q);
    // roots
    let mut out: Vec<Manifold> = (0..5)
        .map(|k| {
            let a = 2.0 * PI * (k as f64 + rng.uniform(-0.25, 0.25)) / 5.0;
            let tip = keep(p + v(a.cos(), a.sin(), 0.0) * (r0 * 2.3), least);
            hull(&[ball(p + v(0.0, 0.0, r0 * 1.3), r0 * 0.75), ball(tip, least)])
        })
        .collect();
    let mut todo = vec![(p, v(0.06, 0.04, 1.0).unit(), h * 0.4, r0, 4)];
    while let Some((a, d, l, r, depth)) = todo.pop() {
        // a limb of two lengths with a knee
        let bend = v(rng.uniform(-0.3, 0.3), rng.uniform(-0.3, 0.3), 0.0);
        let r2 = (r * 0.72).max(least);
        let m = keep(a + d * (l * 0.5), r);
        let b = keep(m + (d + bend).unit() * (l * 0.5), r2);
        out.push(hull(&[ball(a, r), ball(m, r * 0.88)]));
        out.push(hull(&[ball(m, r * 0.88), ball(b, r2)]));
        if depth == 0 {
            continue;
        }
        let turn = rng.uniform(0.0, 2.0 * PI);
        let n = if depth == 4 { 3 } else { 2 };
        for k in 0..n {
            let q = turn + 2.0 * PI * k as f64 / n as f64;
            let e = (d + v(q.cos(), q.sin(), rng.uniform(-0.1, 0.35)) * rng.uniform(0.6, 0.95)).unit();
            // no twig droops: it would need supports
            let e = v(e[0], e[1], e[2].max(0.3)).unit();
            todo.push((b, e, l * rng.uniform(0.6, 0.8), r2, depth - 1));
        }
    }
    union(&out)
}

/// Threads of a cobweb from the hub to each end, with two rows of cross threads between neighbors.
pub fn cobweb(cfg: &Cfg, hub: V3, ends: &[V3]) -> Manifold {
    let r = cfg.pick(0.36, 0.55);
    let mut out: Vec<Manifold> = ends.iter().map(|&e| rod(hub, e, r, 8)).collect();
    let rows: &[f64] = cfg.choose(&[0.45, 0.75], &[0.65]);
    for w in ends.windows(2) {
        for &f in rows {
            let (a, b) = (hub.lerp(w[0], f), hub.lerp(w[1], f));
            let m = a.lerp(b, 0.5).lerp(hub, 0.12);
            out.push(rope(&[a, m, b], r));
        }
    }
    union(&out)
}

/// Straight flight of n solid steps between x0 and x1, rising from (y0, z0) to (y1, z1).
pub fn stair(x0: f64, x1: f64, [y0, z0]: [f64; 2], [y1, z1]: [f64; 2], n: usize) -> Manifold {
    let (dy, dz) = ((y1 - y0) / n as f64, (z1 - z0) / n as f64);
    let mut poly = vec![[y1, z0 - 0.4], [y0, z0 - 0.4]];
    for k in 0..n {
        let y = y0 + k as f64 * dy;
        poly.extend([[y, z0 + k as f64 * dz + if k == 0 { 0.1 } else { 0.0 }], [y, z0 + (k + 1) as f64 * dz]]);
    }
    poly.push([y1, z1]);
    prism(&poly, x0, x1)
}

/// Two storeys that share a wall: the right wall of `a` is the left wall of `b`. Each is given with its rectangle
/// [x0, x1, y0, y1] and the height of its head. The facing of one does not stand in the room of the other. door: a pointed
/// doorway through the wall, its middle u along y, dressed on both sides.
pub fn party_wall(cfg: &Cfg, a: (&Manifold, [f64; 4], f64), b: (&Manifold, [f64; 4], f64), door: &Opening) -> Manifold {
    let (x0, x1) = (b.1[0], a.1[1]);
    let mid = (x0 + x1) / 2.0;
    let far = 200.0;
    let left = a.0 - &bx(mid + 0.1, far, b.1[2] + 1.0, b.1[3] - 1.0, -1.0, b.2);
    let right = b.0 - &bx(-far, mid - 0.1, a.1[2] + 1.0, a.1[3] - 1.0, -1.0, a.2);
    // the outline of the doorway between two values of x
    let shape = |xa: f64, xb: f64, z0: f64, grow: f64| {
        let m = pointed_shape(cfg, door.u, z0, door.w, door.h + door.z0 - z0, -xb, -xa, grow, None);
        m.rotate(0.0, 0.0, 90.0)
    };
    let cut = shape(x0 - 1.5, x1 + 1.5, door.z0, 0.0);
    let hole = shape(x0 - 3.0, x1 + 3.0, door.z0 - 1.0, 0.0);
    let ring = |xa: f64, xb: f64| &shape(xa, xb, door.z0, 1.8) - &hole;
    union(&[&(&left + &right) - &cut, ring(x0 - 0.6, x0 + 0.3), ring(x1 - 0.3, x1 + 0.6)])
}

/// Horned gargoyle crouching on z = 0 with its face to -Y, about 7 mm high at s = 1.
pub fn gargoyle(cfg: &Cfg, s: f64) -> Manifold {
    let thin = cfg.pick(0.42, 0.55) / s;
    let ball = |x: f64, y: f64, z: f64, r: f64| sphere(r, 16).translate(x, y, z);
    let mut out = vec![
        bx(-2.3, 2.3, -2.5, 2.4, -0.5, 0.5),
        hull(&[ball(0.0, 0.8, 1.7, 1.6), ball(0.0, -0.4, 3.7, 1.35)]),
        hull(&[ball(0.0, -0.4, 3.9, 1.1), ball(0.0, -1.3, 5.0, 1.05)]),
        // muzzle over a lower jaw
        hull(&[ball(0.0, -1.5, 5.1, 0.85), ball(0.0, -2.7, 4.9, 0.55)]),
        hull(&[ball(0.0, -1.3, 4.5, 0.7), ball(0.0, -2.4, 4.0, 0.45)]),
    ];
    for q in [-1.0, 1.0] {
        out.extend([
            // haunch, foot, foreleg
            hull(&[ball(q * 1.35, 0.6, 1.6, 1.0), ball(q * 1.5, -0.7, 1.9, 0.7)]),
            hull(&[ball(q * 1.5, -0.7, 1.9, 0.7), ball(q * 1.6, -0.9, 0.6, 0.55), ball(q * 1.7, -1.9, 0.5, 0.45)]),
            hull(&[ball(q * 1.1, -0.6, 3.7, 0.7), ball(q * 0.8, -1.9, 0.7, 0.55)]),
            // brow, horn, folded wing
            hull(&[ball(q * 0.35, -2.0, 5.65, 0.35), ball(q * 0.95, -1.3, 5.9, 0.35)]),
            hull(&[ball(q * 0.55, -1.0, 5.7, 0.5), ball(q * 1.15, -0.2, 7.0, thin)]),
            hull(&[ball(q * 0.9, 0.7, 4.3, 0.6), ball(q * 1.9, 1.7, 6.6, thin), ball(q * 1.5, 1.9, 1.0, 0.5)]),
        ]);
    }
    let eyes = [-1.0, 1.0].map(|q| ball(q * 0.62, -2.2, 5.35, 0.28));
    let m = union(&out);
    (if cfg.fdm { m } else { diff(&m, &eyes) }).scale(s, s, s)
}

/// Bat asleep under a ceiling at z = 0, wrapped in its wings, 4 mm long at s = 1.
pub fn bat(cfg: &Cfg, s: f64) -> Manifold {
    let r = cfg.pick(0.4, 0.55) / s;
    let ball = |x: f64, y: f64, z: f64, r: f64| sphere(r, 14).translate(x, y, z);
    let wing = |q: f64| hull(&[ball(q * 0.35, 0.0, -0.7, r), ball(q * 0.95, 0.15, -1.3, 0.45), ball(q * 0.25, -0.2, -3.0, 0.45)]);
    let ear = |q: f64| hull(&[ball(q * 0.3, 0.0, -3.3, 0.35), ball(q * 0.75, 0.0, -3.65, 0.34)]);
    let feet = cyl(0.0, 0.0, -1.0, 0.75, 1.3, 14);
    let body = hull(&[ball(0.0, 0.2, -1.2, 0.8), ball(0.0, 0.1, -2.7, 0.65)]);
    union(&[feet, body, wing(-1.0), wing(1.0), ball(0.0, -0.15, -3.3, 0.68), ear(-1.0), ear(1.0)]).scale(s, s, s)
}

/// Framed portrait of a bust on a face, its foot at (u, z), w x h inside the frame. torn: someone has slashed the canvas.
pub fn portrait(cfg: &Cfg, u: f64, z: f64, w: f64, h: f64, torn: bool) -> Manifold {
    let f = 0.9;
    let zm = z + h * 0.58;
    let rim = |g: f64, y: f64| bx(u - w / 2.0 - g, u + w / 2.0 + g, y, 0.3, z - g, z + h + g);
    let frame = &rim(f, -1.1) - &bx(u - w / 2.0, u + w / 2.0, -3.0, -0.45, z, z + h);
    let ball = |x: f64, z: f64, r: [f64; 3]| sphere(1.0, 20).scale(r[0], r[1], r[2]).translate(u + x, -0.4, z);
    let bust = [
        ball(0.0, zm, [w * 0.18, 0.65, h * 0.15]),
        // shoulders and a high collar
        hull(&[ball(0.0, zm - h * 0.2, [w * 0.12, 0.5, h * 0.05]), ball(-w * 0.26, z + h * 0.16, [w * 0.13, 0.5, h * 0.12]), ball(w * 0.26, z + h * 0.16, [w * 0.13, 0.5, h * 0.12])]),
        hull(&[ball(-w * 0.2, zm - h * 0.08, [w * 0.05, 0.55, h * 0.05]), ball(0.0, zm - h * 0.24, [w * 0.08, 0.55, h * 0.04]), ball(w * 0.2, zm - h * 0.08, [w * 0.05, 0.55, h * 0.05])]),
    ];
    let bust = &union(&bust) ^ &bx(u - w / 2.0 - 0.1, u + w / 2.0 + 0.1, -2.0, 0.2, z - 0.1, z + h);
    // knob on the frame
    let m = union(&[frame, bust, cyl_y(u, z + h + f, 0.9, -1.4, 0.3, 18)]);
    if !torn {
        return m;
    }
    let slash = |d: f64| crack(cfg, &[[u - w * 0.36 + d, z + h * 0.8], [u + w * 0.2 + d, z + h * 0.24]], -0.6, 0.75);
    diff(&m, &[slash(0.0), slash(w * 0.24)])
}

/// Candelabrum with three burned-down candles, its foot on z = 0 and its arms along x; h to the pans.
pub fn candelabrum(cfg: &Cfg, h: f64) -> Manifold {
    let (r, arm) = (cfg.pick(0.5, 0.7), cfg.pick(2.0, 2.4));
    let mut out = vec![
        cone(0.0, 0.0, -0.2, 1.5, 0.7, 1.2, 20),
        cyl(0.0, 0.0, 0.5, r, h - 0.4, 14),
        sphere(r + 0.35, 14).translate(0.0, 0.0, h * 0.5),
    ];
    for (q, up) in [(-1.0, 1.5), (0.0, 2.6), (1.0, 0.9)] {
        let x = q * arm;
        if q != 0.0 {
            out.push(rod(v(0.0, 0.0, h - arm - 0.2), v(x, 0.0, h), r, 12));
        }
        out.extend([
            cone(x, 0.0, h - 0.7, r, 1.05, 0.8, 16),
            cyl(x, 0.0, h, cfg.pick(0.55, 0.75), up, 14),
            // flame, wax that has run down
            hull(&[sphere(cfg.pick(0.42, 0.6), 10).translate(x, 0.0, h + up + 0.2), sphere(cfg.pick(0.3, 0.5), 10).translate(x, 0.0, h + up + 1.0)]),
            hull(&[sphere(0.4, 10).translate(x + 0.4, -0.3, h + up * 0.6), sphere(0.4, 10).translate(x + 0.45, -0.35, h)]),
        ]);
    }
    union(&out)
}

/// Church pew l long centered on x = 0, facing +y, its back at y = 0, standing on z = 0.
pub fn pew(cfg: &Cfg, l: f64) -> Manifold {
    let t = cfg.pick(0.9, 1.2);
    let (d, h) = (3.8, 8.0);
    let end = |x: f64| {
        let side = [[0.0, 0.0], [d, 0.0], [d, 4.6], [1.7, 5.4], [1.4, h + 0.8], [0.0, h + 0.8]];
        prism(&side, x, x + t)
    };
    let panel = |k: i64| bx(-l / 2.0 + l * k as f64 / 4.0 + 0.5, -l / 2.0 + l * (k + 1) as f64 / 4.0 - 0.5, -1.0, 0.25, 4.4, h - 0.9);
    let back = diff(&bx(-l / 2.0, l / 2.0, 0.0, t, 0.0, h), &(0..4).map(panel).collect::<Vec<_>>());
    let seat = bx(-l / 2.0, l / 2.0, 0.1, d - 0.4, 3.9 - t, 3.9);
    union(&[back, seat, end(-l / 2.0), end(l / 2.0 - t), bx(-l / 2.0, l / 2.0, -0.3, t + 0.3, h - 0.5, h + 0.5)])
}

/// Round window with eight spokes and a circle between each two, on a face at (u, z). lost: from which to which angle
/// (degrees, from +x toward +z) the tracery has fallen out. Returns the solid and the cutter.
pub fn rose_window(cfg: &Cfg, u: f64, z: f64, r: f64, lost: [f64; 2]) -> [Manifold; 2] {
    let (b, s) = (cfg.pick(0.8, 1.15), cfg.seg(64));
    let (y0, y1) = (T / 2.0 - 0.65, T / 2.0 + 0.65);
    let ring = |r: f64, w: f64, ya: f64, yb: f64| &cyl_y(0.0, 0.0, r + w / 2.0, ya, yb, s) - &cyl_y(0.0, 0.0, r - w / 2.0, ya - 1.0, yb + 1.0, s);
    let mut bars = vec![ring(r * 0.4, b, y0, y1), cyl_y(0.0, 0.0, b * 0.9, y0, y1, 20)];
    for k in 0..8 {
        bars.push(bx(-b / 2.0, b / 2.0, y0, y1, 0.0, r + 0.3).rotate(0.0, 45.0 * k as f64, 0.0));
        if !cfg.fdm {
            let a = PI * (k as f64 + 0.5) / 4.0;
            bars.push(ring(r * 0.27, 0.7, y0, y1).translate(r * 0.72 * a.cos(), 0.0, r * 0.72 * a.sin()));
        }
    }
    // the stubs in the rim stay
    let n = 12;
    let far = |a: f64, r: f64| [r * a.to_radians().cos(), r * a.to_radians().sin()];
    let mut gap: Vec<[f64; 2]> = (0..=n).map(|k| far(lost[0] + (lost[1] - lost[0]) * k as f64 / n as f64, r - if k % 3 == 1 { 0.9 } else { 1.5 })).collect();
    gap.push(far(lost[1], r * 0.3));
    gap.push(far(lost[0], r * 0.3));
    let bars = &union(&bars) - &relief(&gap, 9.0, 9.0);
    let moldings = [ring(r + 0.6, 1.2, -1.0, 0.3), ring(r + 1.7, 1.2, -0.6, 0.3)];
    let m = union(&[vec![bars], moldings.to_vec()].concat());
    [m.translate(u, 0.0, z), cyl_y(u, z, r, -4.0, T + 4.0, s)]
}

/// Sagging slate roof on the walls round r = [x0, x1, y0, y1], whose head is at z; lifts off.
pub struct Roof<'a> {
    pub r: [f64; 4],
    pub z: f64,
    pub pitch: f64,
    /// How far the middle of the ridge has sunk.
    pub sag: f64,
    /// Overhang at the eaves and at the gables.
    pub over: [f64; 2],
    /// Facing of the gables, front and back, as in `gable_roof`; the ridge runs along y.
    pub gable: &'static str,
    /// Opening in the front gable.
    pub window: Option<Opening>,
    /// Crooked chimney: x and y from the middle of the roof, width.
    pub stack: Option<[f64; 3]>,
    /// Missing slates: side (-1 = left, 1 = right), y from the middle, row from the eave, width.
    pub lost: &'a [[f64; 4]],
}

impl Roof<'_> {
    /// Iron cresting along the sunken ridge: a band with pales, some of them lost, and a tall one at each end.
    pub fn cresting(&self, cfg: &Cfg, rng: &mut Rng) -> Manifold {
        let ([x0, x1, y0, y1], p) = (self.r, self.pitch.to_radians());
        let (x, l) = ((x0 + x1) / 2.0, y1 - y0);
        // the ridge roll of `gable_roof` stands 1.8 mm over the slabs
        let top = self.z + (x1 - x0) / 2.0 * p.tan() + T / p.cos() + 1.8;
        let height = |y: f64| top - self.sag * (1.0 - (2.0 * (y - (y0 + y1) / 2.0) / l).powi(2));
        let n = (l / cfg.pick(2.4, 3.2)).round();
        let (ya, step) = (y0 + 0.8, (l - 1.6) / n);
        let t = cfg.pick(0.45, 0.6);
        let foot = |y: f64| bx(x - t, x + t, y - 0.1, y + 0.1, height(y) - 0.7, height(y) + 1.0);
        let mut out = Vec::new();
        for k in 0..=n as usize {
            let y = ya + k as f64 * step;
            let end = k == 0 || k == n as usize;
            if !end {
                out.push(hull(&[foot(y), foot(y + step)]));
                if rng.unit() < 0.14 {
                    continue;
                }
            } else if k == 0 {
                out.push(hull(&[foot(y), foot(y + step)]));
            }
            let h = if end { 5.0 } else if k % 2 == 0 { 3.0 } else { 1.7 };
            out.push(pale(cfg, 0.0, height(y) - 0.5, height(y) + h).translate(x, y, 0.0));
        }
        union(&out)
    }

    pub fn build(&self, cfg: &Cfg, rng: &mut Rng) -> Manifold {
        let ([x0, x1, y0, y1], z) = (self.r, self.z);
        // modeled with the ridge along x, front = -X, then turned: local (a, b) is (y, -x)
        let (l, w) = (y1 - y0, x1 - x0);
        let [oe, og] = self.over;
        let ops = self.window.map(|o| [o]);
        let gable_ops = ops.as_ref().map(|o| &o[..]);
        let (roof, info) =
            gable_roof(cfg, l, w, z, rng, self.pitch, "slate", oe, og, T, self.gable, gable_ops, None, 3.0, None);
        let (sin, cos) = self.pitch.to_radians().sin_cos();
        let (mut cuts, mut adds) = (Vec::new(), Vec::new());
        for &[side, y, row, wide] in self.lost {
            let s = -side;
            let (dir, n) = (v(0.0, -s * cos, sin), v(0.0, s * sin, cos));
            let eave = v(0.0, s * (w / 2.0 + oe), z - oe * sin / cos + T / cos);
            let x = dir.cross(n);
            // slope frame: a up the slope, b off it, e along the eave
            let put = |m: &Manifold| slope_xf(m, eave, x, dir, n);
            let (a, e) = (row * ROW, y * x[0]);
            cuts.push(put(&bx(a, a + ROW, -0.3, 2.0, e - wide / 2.0, e + wide / 2.0)));
            adds.push(put(&bx(a + 0.8, a + 1.8, -0.5, 0.15, e - wide / 2.0 - 0.2, e + wide / 2.0 + 0.2)));
            if row >= 3.0 {
                // one of them has slid down and caught
                let slate = bx(-1.3, 1.3, 0.3, cfg.pick(1.3, 1.6), -1.6, 1.6).rotate(0.0, rng.uniform(10.0, 24.0), 0.0);
                adds.push(put(&slate.translate(a - 2.4, 0.0, e + rng.uniform(-0.6, 0.6))));
            }
        }
        let mut parts = vec![diff(&roof, &cuts)];
        parts.extend(adds);
        if let Some([sx, sy, sw]) = self.stack {
            let low = z + (w / 2.0 - sx.abs() - sw / 2.0) * sin / cos;
            let m = crooked_stack(cfg, sw, info.ridge_top + 5.0 - low).translate(sy, -sx, low);
            let hollow = prism(&[[-w / 2.0, z], [w / 2.0, z], [0.0, info.ridge_under]], -l, l);
            parts.push(&m - &hollow);
        }
        let (rise, sag) = (info.ridge_under - z, self.sag);
        let sunk = union(&parts).refine_to_length(5.0).warp(|a, b, c| {
            let (t, q) = (((c - z) / rise).clamp(0.0, 1.0), (2.0 * a / l).clamp(-1.0, 1.0));
            [a, b, c - sag * t * (1.0 - q * q)]
        });
        sunk.rotate(0.0, 0.0, 90.0).translate((x0 + x1) / 2.0, (y0 + y1) / 2.0, 0.0)
    }
}

/// Chimney of width w and height h on the origin that leans one way below and the other way above; two pots.
fn crooked_stack(cfg: &Cfg, w: f64, h: f64) -> Manifold {
    let part = |w: f64, h: f64| {
        let q = w / 2.0;
        let g = cfg.pick(0.3, 0.45);
        let rows: Vec<Manifold> = arange(1.6, h - 0.8, cfg.pick(1.9, 3.0))
            .into_iter()
            .map(|z| {
                let d = 0.3;
                &bx(-w, w, -w, w, z, z + g) - &bx(d - q, q - d, d - q, q - d, z - 1.0, z + 1.0)
            })
            .collect();
        diff(&bx(-q, q, -q, q, 0.0, h), &rows)
    };
    let (h1, w2) = (h * 0.6, w - 0.7);
    let tilt = |m: Manifold| m.rotate(5.0, -7.0, 0.0).translate(0.0, 0.0, h1 - 0.8);
    let h2 = h - h1;
    let cap = hull(&[
        bx(-w2 / 2.0, w2 / 2.0, -w2 / 2.0, w2 / 2.0, h2 - 1.0, h2),
        bx(-w2 / 2.0 - 0.6, w2 / 2.0 + 0.6, -w2 / 2.0 - 0.6, w2 / 2.0 + 0.6, h2 - 0.2, h2 + 0.7),
    ]);
    let r = w2 * 0.2;
    let pots = [(-1.0, 2.6), (1.0, 1.7)].map(|(s, t)| {
        let m = cone(0.0, 0.0, 0.0, r * 1.15, r * 0.9, t + 0.2, 16);
        m.rotate(0.0, s * 5.0, 0.0).translate(s * w2 * 0.25, 0.0, h2 + 0.5)
    });
    let collar = bx(-w / 2.0 - 0.4, w / 2.0 + 0.4, -w / 2.0 - 0.4, w / 2.0 + 0.4, h1 - 1.0, h1);
    union(&[vec![part(w, h1), collar, tilt(part(w2, h2)), tilt(cap)], pots.map(tilt).to_vec()].concat())
}

/// How far a coffin has got.
#[derive(Clone, Copy, PartialEq)]
pub enum Coffin {
    /// The bottom board with its first side.
    Begun,
    /// The box without its lid.
    Open,
    /// Closed, with moldings, handles and a cross on the lid.
    Done,
}

/// Outline of a coffin with its foot on y = 0, wider by `grow` all round.
fn outline(l: f64, w: f64, grow: f64) -> Vec<[f64; 2]> {
    let (foot, head, ys) = (w * 0.27, w * 0.32, l * 0.7);
    let right = [[foot + grow, -grow], [w / 2.0 + grow, ys], [head + grow, l + grow]];
    let left = right.iter().rev().map(|p| [-p[0], p[1]]);
    right.into_iter().chain(left).collect()
}

fn lid(l: f64, w: f64, grow: f64, z0: f64, z1: f64) -> Manifold {
    crate::kits::ruin_props::plan(&outline(l, w, grow), z0, z1)
}

/// Coffin of length l, width w and height h on its back, foot at the origin and head toward +y.
pub fn coffin(cfg: &Cfg, l: f64, w: f64, h: f64, state: Coffin) -> Manifold {
    let t = cfg.pick(1.0, 1.3);
    let shell = || &lid(l, w, 0.0, 0.0, h) - &lid(l, w, -t, t, h + 1.0);
    match state {
        Coffin::Begun => {
            let side = &shell() ^ &bx(0.0, w, -1.0, l * 0.7, 0.0, h);
            // the foot board is not on yet
            let side = diff(&side, &[bx(-1.0, w * 0.27 - t, -1.0, t + 0.1, t, h + 1.0)]);
            union(&[lid(l, w, 0.0, 0.0, t), side])
        }
        Coffin::Open => {
            let ribs = [0.25, 0.75].map(|f| &bx(-w, w, l * f - 0.5, l * f + 0.5, 0.0, t + 0.5) ^ &lid(l, w, -0.3, 0.0, h));
            union(&[vec![shell()], ribs.to_vec()].concat())
        }
        Coffin::Done => {
            let top = hull(&[lid(l, w, 0.5, h, h + 0.7), lid(l, w, -0.5, h + 0.7, h + 1.5)]);
            let (z, c) = (h + 1.2, cfg.pick(0.5, 0.65));
            let cross = [bx(-c, c, l * 0.36, l * 0.84, z, z + 0.8), bx(-w * 0.22, w * 0.22, l * 0.66 - c, l * 0.66 + c, z, z + 0.8)];
            let foot = lid(l, w, 0.35, 0.0, 0.9);
            let grips = [-1.0, 1.0].map(|s| {
                let at = |f: f64| s * (w * 0.27 + (w * 0.23) * f / 0.7 + 0.1);
                let k = cfg.pick(0.5, 0.65);
                rod(v(at(0.3), l * 0.3, h * 0.6), v(at(0.5), l * 0.5, h * 0.6), k, 10)
            });
            union(&[vec![lid(l, w, 0.0, 0.0, h + 0.1), top, foot], cross.to_vec(), grips.to_vec()].concat())
        }
    }
}

/// A coffin (or anything on its back, foot at the origin) stood up at p with its top toward -X.
pub fn upright(m: &Manifold, p: V3) -> Manifold {
    place(m, M3([v(0.0, -1.0, 0.0), v(0.0, 0.0, 1.0), v(-1.0, 0.0, 0.0)]), p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storeys_meet_when_they_lean() {
        let (low, z) = (Lean::new(0.08, -0.03, 36.0), 62.0);
        let high = low.above(0.13, -0.04, z);
        let mark = bx(-1.0, 1.0, -1.0, 1.0, z, z + 1e-6);
        let [a, b] = [low.of(&mark), high.of(&mark)].map(|m| crate::kits::village::bounds(&m));
        assert!(a.iter().zip(b).all(|(p, q)| (p - q).abs() < 1e-3), "{a:?} {b:?}");
    }

    #[test]
    fn cresting_stands_on_the_ridge() {
        let cfg = Cfg::default();
        let roof = Roof { r: [-8.0, 8.0, -9.0, 9.0], z: 20.0, pitch: 58.0, sag: 1.6, over: [1.8, 1.0], gable: "timber", window: None, stack: None, lost: &[] };
        let m = &roof.build(&cfg, &mut Rng::new(3)) + &roof.cresting(&cfg, &mut Rng::new(4));
        assert_eq!(m.decompose().len(), 1);
    }

    #[test]
    fn rooms_on_both_sides_of_a_party_wall_are_empty() {
        let (cfg, rng) = (Cfg::default(), &mut Rng::new(5));
        let (ra, rb, z) = ([-20.0, 7.0, -12.0, 14.0], [4.6, 25.0, -6.0, 14.0], 38.0);
        let [a, b] = [ra, rb].map(|r| storey(&cfg, r, [0.0, z, 2.0], &[], &[], "stone", &stone_skin(&cfg, 0.0, z), rng));
        let door = doorway(3.0, 2.0, 8.0, 30.0);
        let m = party_wall(&cfg, (&a, ra, z), (&b, rb, z), &door);
        assert_eq!(m.decompose().len(), 1);
        let empty = |x: [f64; 2], y: [f64; 2], z: [f64; 2]| (&m ^ &bx(x[0], x[1], y[0], y[1], z[0], z[1])).volume();
        // 0.1 mm off the walls; the dressing of the doorway stays under 34 mm
        assert!(empty([-17.5, 4.5], [-9.5, 11.5], [35.0, 37.0]) < 1e-6);
        assert!(empty([7.1, 22.5], [-3.5, 11.5], [35.0, 37.0]) < 1e-6);
        assert!(empty([3.0, 9.0], [0.0, 6.0], [2.5, 20.0]) < 1e-6);
        // the wall itself is there
        assert!(empty([5.0, 6.6], [9.0, 11.0], [10.0, 12.0]) > 6.39);
    }

    #[test]
    fn small_parts_are_whole() {
        for fdm in [false, true] {
            let cfg = Cfg { fdm, ..Cfg::default() };
            let rng = &mut Rng::new(1);
            let (o, d) = (window(0.0, 10.0, 5.0, 12.0), doorway(0.0, 3.0, 9.0, 30.0));
            let mut parts = vec![
                ("fence", fence(&cfg, 0.0, 15.0, ZG, 12.0)),
                ("gate", gate(&cfg, 8.2, ZG, 12.0)),
                ("tree", bare_tree(&cfg, v(0.0, 0.0, 0.0), 30.0, [-6.0, 4.0, -6.0, 8.0, 32.0], rng)),
                ("shut shutters", shut_shutters(&cfg, &o)),
                ("shutter", shutter(&cfg, &o, 1.0, 12.0)),
                ("stair", stair(0.0, 6.0, [0.0, 3.0], [25.0, 35.0], 11)),
                ("chimney", crooked_stack(&cfg, 5.2, 24.0)),
                ("begun", coffin(&cfg, 24.0, 8.4, 6.6, Coffin::Begun)),
                ("open", coffin(&cfg, 24.0, 8.4, 5.0, Coffin::Open)),
                ("done", coffin(&cfg, 24.0, 8.4, 4.6, Coffin::Done)),
            ];
            parts.extend((0..3).map(|k| ("grave", grave(&cfg, k, 8.4))));
            let roof = Roof { r: [-10.0, 10.0, -20.0, 20.0], z: 30.0, pitch: 58.0, sag: 2.0, over: [1.8, 1.0], gable: "timber", window: None, stack: None, lost: &[] };
            let rose = rose_window(&cfg, 0.0, 40.0, 5.8, [20.0, 110.0]);
            parts.extend([
                ("gargoyle", gargoyle(&cfg, 1.0)),
                ("bat", bat(&cfg, 1.0)),
                ("portrait", portrait(&cfg, 0.0, 10.0, 5.0, 7.6, false)),
                ("torn portrait", portrait(&cfg, 0.0, 10.0, 5.0, 7.6, true)),
                ("candelabrum", candelabrum(&cfg, 6.0)),
                ("pew", pew(&cfg, 8.2)),
                ("cresting", roof.cresting(&cfg, rng)),
                ("rose", &(&bx(-9.0, 9.0, 0.0, T, 31.0, 49.0) - &rose[1]) + &rose[0]),
            ]);
            parts.extend([Warning::Cross, Warning::Ring].map(|w| ("door", shut_door(&cfg, &d, w))));
            let bodies: Vec<_> = parts.iter().map(|(name, m)| (*name, m.decompose().len())).filter(|p| p.1 != 1).collect();
            assert!(bodies.is_empty(), "fdm {fdm}: {bodies:?}");
        }
    }
}
