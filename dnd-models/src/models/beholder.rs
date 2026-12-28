//! Beholder, Large, 50 mm base: the floating eye tyrant hovering over its hoard in an Underdark cavern,
//! leaning forward and glaring down with its great central eye, its fanged maw split in a wide grin,
//! ten eyestalks writhing off its crown in every direction, one of them loosing a disintegration ray
//! that is punching a hole through the shield of the last adventurer to come looking for its treasure.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, frame, linspace, rot, v};
use crate::kits::monster::num::Cells;
use crate::kits::monster::undead::skull_ops;
use crate::kits::{bones, fiend};
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Prim, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const RAD: V3 = v(11.4, 11.0, 10.4);
/// Local unit direction: az from the front (-Y) toward its left (+X), el up from the equator.
fn dir(az: f64, el: f64) -> V3 {
    v(az.sin() * el.cos(), -az.cos() * el.cos(), el.sin())
}

/// Point of the body ellipsoid along local direction u, and the outward normal there.
fn surf(u: V3) -> [V3; 2] {
    let u = u.unit();
    let q = v(u[0] / RAD[0], u[1] / RAD[1], u[2] / RAD[2]);
    let p = u / q.len();
    [p, v(p[0] / RAD[0].powi(2), p[1] / RAD[1].powi(2), p[2] / RAD[2].powi(2)).unit()]
}

/// The body ellipsoid with overlapping chitin plates displaced into its surface: seams sunk between the cells of a
/// spherical Voronoi, each plate domed and tilted (trailing edge proud), fading into wrinkled flesh within the given
/// cones round the eye and the mouth.
struct ChitinBody {
    c: V3,
    r: M3,
    shell: Ellipsoid,
    /// Middle of each plate and the way it tilts.
    plates: Vec<(V3, V3)>,
    near: Cells,
    /// Width of a plate.
    cell: f64,
    /// Bare flesh: direction, cosines of the inner and the outer angle.
    bare: Vec<(V3, f64, f64)>,
    noise: [Noise3; 2],
}

impl ChitinBody {
    fn new(c: V3, r: M3, n: usize, seed: u64, bare: &[(V3, f64, f64)]) -> ChitinBody {
        let mut rng = Rng::new(seed);
        // the edge toward the back and the bottom stands proud: scales lie back off the face
        let back = v(0.0, 1.0, -0.5);
        let plates: Vec<(V3, V3)> = (0..n)
            .map(|i| {
                let i = i as f64 + 0.5;
                let (phi, th) = ((1.0 - 2.0 * i / n as f64).acos(), PI * (1.0 + 5.0_f64.sqrt()) * i);
                let s = (v(th.cos() * phi.sin(), th.sin() * phi.sin(), phi.cos()) + rng.normal3(0.0, 0.09)).unit();
                let t = back - s * s.dot(back);
                (s, t / (t.len() + 1e-9))
            })
            .collect();
        ChitinBody {
            c,
            r,
            shell: Ellipsoid(c, RAD, r),
            near: Cells::new(&plates.iter().map(|p| p.0).collect::<Vec<_>>(), 0.3),
            plates,
            cell: (4.0 * PI / n as f64).sqrt(),
            bare: bare.iter().map(|&(d, a, b)| (d.unit(), a.cos(), b.cos())).collect(),
            noise: [Noise3::new(0.55, seed + 1), Noise3::new(1.6, seed + 2)],
        }
    }
}

impl Prim for ChitinBody {
    fn bbox(&self) -> (V3, V3) {
        let e = V3::splat(RAD[0] + 0.8);
        (self.c - e, self.c + e)
    }
    fn at(&self, p: V3) -> f64 {
        let d = self.shell.at(p);
        if d.abs() >= 1.3 {
            return d;
        }
        let q = self.r.inv(p - self.c);
        let q = v(q[0] / RAD[0], q[1] / RAD[1], q[2] / RAD[2]).unit();
        let [(i, d0), (_, d1)] = self.near.nearest(q);
        let (seed, tilt) = self.plates[i];
        let seam = 0.34 * (1.0 - (d1 - d0) / 0.05).clamp(0.0, 1.0).powf(1.5);
        let dome = -0.14 * (1.0 - (d0 / (0.62 * self.cell)).powi(2)).clamp(0.0, 1.0);
        let proud = -0.11 * ((q - seed).dot(tilt) / (0.5 * self.cell)).clamp(-1.0, 1.0);
        let w = self.bare.iter().fold(1.0_f64, |w, (dir, ci, co)| w.min(((ci - q.dot(*dir)) / (ci - co)).clamp(0.0, 1.0)));
        let flesh = 0.07 * self.noise[0].at(p) + 0.1 * self.noise[1].at(p).abs() - 0.04;
        d + (w * (seam + dome + proud) + (1.0 - w) * flesh) * ((1.3 - d.abs()) / 0.4).clamp(0.0, 1.0)
    }
}

/// Eyelid: a shell of radius rl round the eyeball at c, kept only beyond the almond opening line (upper lid: sgn 1, local y
/// above op (1 - (x / w)^2); lower lid: sgn -1, below its mirror).
fn lid(c: V3, rl: f64, m: M3, sgn: f64, op: f64, w: f64) -> impl Prim {
    let shape = move |p: V3| {
        let V3([x, y, z]) = m.inv(p - c);
        (v(x, y, z).len() - rl).max(op * (1.0 - (x / w).powi(2)).clamp(0.0, 1.0) - sgn * y)
    };
    Func(shape, c - V3::splat(rl), c + V3::splat(rl))
}

fn cubic_d(c: &[V3], t: f64) -> V3 {
    (c[1] - c[0]) * (3.0 * (1.0 - t).powi(2)) + (c[2] - c[1]) * (6.0 * (1.0 - t) * t) + (c[3] - c[2]) * (3.0 * t * t)
}

/// Eyeball of radius re centred at c, looking along `look`, between rolled upper and lower lids
/// opening `lid_up` / `lid_lo` (fractions of re above and below the centre), with a raised iris,
/// a sunk limbus ring, radial striations and a round pupil.
fn eye(
    cfg: &Cfg,
    f: &mut Field,
    c: V3,
    re: f64,
    look: V3,
    up_hint: V3,
    rng: &mut Rng,
    lid_up: f64,
    lid_lo: f64,
    pupil: bool,
    rim: Option<f64>,
    gaze: Option<V3>,
) {
    let mut look = look.unit(); // axis of the lid opening
    let mut up = (up_hint - look * up_hint.dot(look)).unit();
    let mut side = up.cross(look);
    let mut rl = M3([side, up, look]);
    f.add(Sphere(c, re), 0.1);
    let rim = rim.unwrap_or(cfg.r_feature((0.16 * re).max(0.38)));
    for [sgn, op] in [[1.0, lid_up], [-1.0, lid_lo]] {
        // lid skin: a shell hugging the eyeball past the opening
        f.add(lid(c, re + (if re > 3.0 { 0.65 } else { cfg.pick(0.15, 0.35) }), rl, sgn, op * re, re * 0.97), 0.12);
        let mut pts = Vec::new();
        for s in linspace(-1.0, 1.0, 11) {
            // rolled lid rim, an almond arc from corner to corner
            let y = sgn * op * (1.0 - s * s).powf(0.8);
            let x = 0.96 * s * (1.0 - y * y).max(0.0).sqrt();
            let z = (1.0 - x * x - y * y).max(0.0).sqrt();
            pts.push(c + (side * x + up * y + look * z) * (re * 1.08));
        }
        for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
            f.add(Cone(a, b, rim, rim), 0.12);
        }
    }
    for sx in [-1.0, 1.0] {
        // fleshy corners where the lids meet
        f.add(Sphere(c + side * sx * re * 0.98 + look * re * 0.12, rim * 1.25), 0.2);
    }
    // iris, limbus, striations, pupil: on the actual gaze, which may wander from the lid opening
    if let Some(gaze) = gaze {
        look = gaze.unit();
        up = (up - look * up.dot(look)).unit();
        side = up.cross(look);
        rl = M3([side, up, look]);
    }
    let ri = re * 0.5;
    let ic = c + look * re * 0.985;
    f.add(Ellipsoid(ic, v(ri, ri, (re * 0.05).max(0.16)), rl), 0.05);
    f.sub(Ring(c + look * re * (ri / re).min(0.95).asin().cos(), look.unit(), ri, (re * 0.03).max(0.09)), 0.03);
    if re > 2.5 {
        for j in 0..16 {
            let a = 2.0 * PI * j as f64 / 16.0 + rng.uniform(-0.08, 0.08);
            let dv = side * a.cos() + up * a.sin();
            f.sub(Cone(ic + dv * ri * 0.42 + look * 0.16, ic + dv * ri * 0.92 + look * 0.1, 0.1, 0.07), 0.02);
        }
    }
    if pupil {
        f.sub(Sphere(c + look * re * 1.08, re * 0.24), 0.06);
    }
}

/// A ribbed eyestalk from `root` (on the body, normal n0) rising and bending toward `out`.
/// Returns the tip point and the tangent there.
fn stalk(cfg: &Cfg, f: &mut Field, root: V3, n0: V3, out: V3, ll: f64, rng: &mut Rng, r0: f64, r1: f64) -> [V3; 2] {
    let side = (n0.cross(out) + V3::splat(1e-06)).unit();
    let wig = rng.uniform(0.18, 0.32) * (if rng.unit() < 0.5 { 1.0 } else { -1.0 });
    let ctrl = vec![
        root - n0 * 0.6,
        root + n0 * ll * 0.42,
        root + n0 * ll * 0.5 + out * ll * 0.32 + side * wig * ll,
        root + n0 * ll * 0.38 + out * ll * 0.78 - side * wig * ll * 0.5,
    ];
    let n = ((ll / 0.32) as usize).max(12);
    let ts = linspace(0.0, 1.0, n + 1).collect::<Vec<_>>();
    let pts = ts.iter().copied().map(|t| fiend::cubic(&ctrl, t)).collect::<Vec<_>>();
    let mut arc = vec![0.0];
    arc.extend(pts.windows(2).scan(0.0, |s, w| {
        *s += (w[1] - w[0]).len();
        Some(*s)
    }));
    for i in 0..n {
        let (t0, t1) = (ts[i], ts[i + 1]);
        let mut ra = r0 + (r1 - r0) * t0.powf(0.8);
        let mut rb = r0 + (r1 - r0) * t1.powf(0.8);
        ra *= 1.0 + 0.09 * (2.0 * PI * arc[i] / 0.85).cos(); // annular ribs
        rb *= 1.0 + 0.09 * (2.0 * PI * arc[i + 1] / 0.85).cos();
        f.add(Cone(pts[i], pts[i + 1], cfg.r_feature(ra), cfg.r_feature(rb)), if i < 2 { 0.9 } else { 0.12 });
    }
    f.add(Ring(root + n0 * 0.15, n0.unit(), r0 * 1.15, 0.5), 0.5); // fleshy collar where it leaves the body
    f.add(Ring(root + n0 * 0.75, n0.unit(), r0 * 0.95, 0.32), 0.3);
    let tan = cubic_d(&ctrl, 1.0).unit();
    [pts[pts.len() - 1], tan]
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1717;
    let diam = 50.0;
    let (_, hhh, r_top) = base_dims(diam);
    let h = cfg.vox(0.13);
    let mut rng = Rng::new(seed);
    let ccc = v(0.0, 1.8, hhh + 24.0);
    let rbb = rot(2.0, 0.0, -14.0); // face pitched down toward the floor, turned to its right
    let pp = |q: V3| ccc + rbb * q;
    let vv = |q: V3| rbb * q;
    let up_w = UP;
    // eyestalk layout (local): root az, root el, length, out az, out el (degrees)
    let stalks: [[f64; 5]; 10] = [
        [-28.0, 52.0, 13.0, -40.0, 28.0],
        [64.0, 26.0, 12.0, 80.0, -58.0],
        [-78.0, 44.0, 13.5, -100.0, 22.0],
        [100.0, 50.0, 13.0, 118.0, 22.0],
        [-128.0, 48.0, 12.5, -146.0, 30.0],
        [124.0, 50.0, 12.5, 144.0, 34.0],
        [178.0, 46.0, 12.0, 182.0, 36.0],
        [-6.0, 76.0, 14.0, -12.0, 30.0],
        [62.0, 74.0, 13.5, 50.0, 58.0],
        [-150.0, 78.0, 12.5, -168.0, 62.0],
    ];
    let ray_idx = 1;
    let target = v(9.0, -11.0, hhh + 1.2); // on the shield
    // field extent from the stalk tips
    let mut tips = Vec::new();
    for [az, el, ll, oa, oe] in stalks {
        let [r0, n0] = surf(dir(az.to_radians(), el.to_radians()));
        tips.push(pp(r0 + n0 * ll * 0.5 + dir(oa.to_radians(), oe.to_radians()) * ll * 0.8));
    }
    let big = V3::splat(RAD[0]);
    let far = V3::splat(f64::INFINITY);
    let (a, b) = tips.iter().fold((far, -far), |(a, b), &p| (a.min(p), b.max(p)));
    let lo = (ccc - big - V3::splat(1.5)).min(a - V3::splat(3.0)).max(v(-r_top, -r_top, -1e9));
    let hi = (ccc + big + V3::splat(1.5)).max(b + V3::splat(3.0)).min(v(r_top, r_top, 1e9)); // the eyestalks: smooth ribbed tubes, a coarser voxel than the face
    let mut fs = Field::new(lo, hi, cfg.vox(cfg.pick(0.16, 0.17)));
    let mut f = Field::new(ccc - big - V3::splat(2.5), ccc + big + V3::splat(2.5), h);
    // body: chitin plates, bare flesh round the eye and the mouth
    let eye_dir = dir(0.0, 21.0_f64.to_radians());
    let mouth_dir = dir(0.0, (-24.0_f64).to_radians());
    f.add(
        ChitinBody::new(
            ccc,
            rbb,
            96,
            seed,
            &[(eye_dir, 30.0_f64.to_radians(), 40.0_f64.to_radians()), (mouth_dir, 36.0_f64.to_radians(), 48.0_f64.to_radians())],
        ),
        0.0,
    );
    // central eye
    let [ss, ne] = surf(eye_dir);
    let ree = 4.7;
    let ec = ss - ne * 1.7;
    f.sub(Sphere(pp(ec + ne * 0.9), ree * 1.15), 0.6); // socket
    let up_l = (UP - ne * ne[2]).unit();
    let side_l = up_l.cross(ne);
    // heavy brow: a bony ridge arching over the eye
    let mut brow = Vec::new();
    for s in linspace(-1.0, 1.0, 13) {
        let u = (ne + side_l * 1.05 * s + up_l * (0.95 - 0.35 * s * s)).unit();
        let [p, nn] = surf(u);
        brow.push(p + nn * (0.2 + 0.3 * (1.0 - s * s)));
    }
    for (a, b) in brow.windows(2).map(|w| (w[0], w[1])) {
        f.add(Cone(pp(a), pp(b), 0.9, 0.9), 0.5);
    }
    let look = vv(ne);
    eye(
        cfg,
        &mut f,
        pp(ec),
        ree,
        look,
        vv(up_l),
        &mut rng,
        0.6,
        0.62,
        true,
        Some(0.62),
        Some(vv((ne - up_l * 0.12 + side_l * 0.1).unit())),
    );
    // swollen veins over the white, from the corners toward the iris
    for sx in [-1.0, 1.0] {
        for j in 0..3 {
            let a0 = sx * 0.95;
            let mut pts = Vec::new();
            let y0 = rng.uniform(-0.25, 0.2);
            for t in linspace(0.0, 1.0, 7) {
                let x = a0 * (1.0 - 0.48 * t);
                let y = y0 * (1.0 - t) + (j as f64 - 1.0) * 0.12 * t + 0.05 * (9.0 * t + j as f64).sin();
                let z = (1.0 - x * x - y * y).max(0.0).sqrt();
                pts.push(pp(ec) + (vv(side_l) * x + vv(up_l) * y + look * z) * (ree * 0.97));
            }
            for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
                f.add(Cone(a, b, cfg.r_feature(0.3), cfg.r_feature(0.28)), 0.08);
            }
        }
    }
    // the maw
    let aaa = 70.0_f64.to_radians();
    let e0 = (-24.0_f64).to_radians();
    let lip_el = |a: f64, sgn: f64| {
        let x = a / aaa;
        let mid = e0 + 11.0_f64.to_radians() * x * x; // corners turn up: a grin
        let hop = 12.5_f64.to_radians() * (1.0 - x * x).powf(0.55);
        mid + (if sgn > 0.0 { hop } else { -hop * 1.2 })
    };
    let az_s = linspace(-aaa, aaa, 33).collect::<Vec<_>>();
    for a in az_s.iter().copied() {
        // cavity: a slot following the body, deepest at the centre
        let (eu, ell) = (lip_el(a, 1.0), lip_el(a, -1.0));
        let [p, nn] = surf(dir(a, 0.5 * (eu + ell)));
        let gap = ((eu - ell) * 10.6 * 0.5).max(0.25);
        let tg = (dir(a + 0.01, 0.5 * (eu + ell)) - dir(a, 0.5 * (eu + ell))).unit();
        let vt = nn.cross(tg);
        let rm = rbb * M3([tg, vt, nn]);
        let depth = 3.0 + 3.6 * (1.0 - (a / aaa).powi(2));
        f.sub(Ellipsoid(pp(p - nn * (depth * 0.5 - 0.6)), v(0.75, gap, depth * 0.5 + 0.6), rm), 0.25);
    }

    for sgn in [1.0, -1.0] {
        let mut pts = Vec::new();
        for a in linspace(-aaa * 1.02, aaa * 1.02, 29) {
            let [p, nn] = surf(dir(a, lip_el((-aaa).max(aaa.min(a)), sgn)));
            pts.push((p + nn * 0.1, nn, a));
        }

        for ((pa, _, aa), (pb, _, _)) in pts.windows(2).map(|w| (w[0], w[1])) {
            let r = 0.6 - 0.2 * (aa / aaa).powi(2);
            f.add(Cone(pp(pa), pp(pb), r, r), 0.45);
        }
    }
    for sx in [-1.0, 1.0] {
        // bunched cheeks at the corners of the grin
        let [p, nn] = surf(dir(sx * aaa * 1.04, lip_el(sx * aaa, 1.0) - 2.0_f64.to_radians()));
        f.add(Sphere(pp(p + nn * 0.1), 1.25), 0.5);
    }
    // teeth: irregular, curved, with longer fangs that overlap the lips

    for sgn in [1.0, -1.0] {
        let fangs = if sgn > 0.0 { &[-0.72, -0.3, 0.32, 0.74][..] } else { &[-0.55, 0.55] };
        for mut a in linspace(-aaa * 0.86, aaa * 0.86, if sgn > 0.0 { 17 } else { 15 }) {
            a += rng.uniform(-0.02, 0.02);
            let (eu, ell) = (lip_el(a, 1.0), lip_el(a, -1.0));
            let gap = (eu - ell) * 10.6;
            let erim = (if sgn > 0.0 { eu } else { ell }) - sgn * 1.6_f64.to_radians();
            let [p, nn] = surf(dir(a, erim));
            let vt = (dir(a, erim - sgn * 0.05) - dir(a, erim)).unit(); // toward the other jaw
            let fang = fangs.iter().any(|fx| (a / aaa - fx).abs() < 0.07);
            let ln = gap * (if fang { rng.uniform(0.72, 0.9) } else { rng.uniform(0.32, 0.5) });
            let rb = if fang { 0.6 } else { rng.uniform(0.46, 0.54) };
            let root = p - nn * (if !fang { 0.6 } else { 0.2 });
            let mid = root + vt * ln * 0.55 + nn * (if fang { 0.35 } else { 0.12 });
            let tip = root + vt * ln - nn * 0.15 + nn * (if fang { 0.35 } else { 0.0 });
            f.add(Cone(pp(root), pp(mid), cfg.r_feature(rb), cfg.r_feature(rb * 0.62)), 0.06);
            f.add(Cone(pp(mid), pp(tip), cfg.r_feature(rb * 0.62), cfg.tip(0.12)), 0.02);
        }
    }
    // tongue lolling to its left over the lower lip, with a midline groove; drool between the jaws
    let [pt, nt] = surf(dir(0.18, e0 - 6.0_f64.to_radians()));
    let tt = (dir(0.24, 0.0) - dir(0.18, 0.0)).unit();
    let rt = rbb * M3([tt, nt.cross(tt), nt]);
    f.add(Ellipsoid(pp(pt - nt * 1.6), v(3.2, 1.7, 1.6), rt), 0.3);
    let [pl, nl] = surf(dir(0.42, lip_el(0.42, -1.0)));
    let tip_t = pl + nl * 1.2 - v(0.0, 0.0, 1.3);
    f.apply_ops(&bones::bezier_tube(pp(pt - nt * 0.4), pp(pl + nl * 1.0 + v(0.0, 0.0, 0.2)), pp(tip_t), 1.05, 0.75, 8, 0.3));
    f.sub(Cone(pp(pt + nt * 0.25 - tt * 1.8), pp(pl + nl * 1.6), 0.16, 0.16), 0.05);
    for a in [-0.28, 0.05] {
        let [pu, nu] = surf(dir(a, lip_el(a, 1.0) - 2.5_f64.to_radians()));
        let [pd, nd] = surf(dir(a + 0.03, lip_el(a + 0.03, -1.0) + 2.5_f64.to_radians()));
        f.add(Cone(pp(pu - nu * 0.5), pp(pd - nd * 0.5), cfg.r_feature(0.32), cfg.r_feature(0.3)), 0.08);
    }
    let [pdr, ndr] = surf(dir(-0.12, lip_el(-0.12, -1.0))); // a drool string from the lower lip ending in a drop
    let d0 = pdr + ndr * 0.5;
    let d1 = d0 + ndr * 0.35 - v(0.0, 0.0, 2.2);
    f.apply_ops(&bones::bezier_tube(pp(d0), pp(d0 + ndr * 0.5 - UP), pp(d1), cfg.r_feature(0.34), cfg.r_feature(0.3), 6, 0.08));
    f.add(Sphere(pp(d1) - v(0.0, 0.0, 0.15), cfg.r_feature(0.48)), 0.1);
    // jowl folds under the jaw
    for (_, a) in [-0.6, -0.2, 0.2, 0.6].into_iter().enumerate() {
        let [p0, n0] = surf(dir(a, lip_el(a, -1.0) - 9.0_f64.to_radians()));
        let [p1, n1] = surf(dir(a * 1.25, lip_el(a, -1.0) - 22.0_f64.to_radians()));
        f.add(Cone(pp(p0 + n0 * 0.05), pp(p1 + n1 * 0.05), 0.55, 0.35), 0.35);
    }
    // healed scars across the back plates: a gouge with puckered raised edges
    for [az, e_a, e_b, sw] in [[150.0_f64, 18.0_f64, -12.0_f64, 0.25_f64], [-160.0, 36.0, 8.0, -0.2]] {
        let pts = linspace(0.0, 1.0, 9)
            .map(|t| surf(dir(az.to_radians() + sw * t, (e_a + (e_b - e_a) * t).to_radians())))
            .collect::<Vec<_>>();
        for ([pa, na], [pb, nb]) in pts.windows(2).map(|w| (w[0], w[1])) {
            let tg = (pb - pa).unit();
            let sd = na.cross(tg).unit();
            f.sub(Cone(pp(pa + na * 0.2), pp(pb + nb * 0.2), 0.34, 0.34), 0.1);
            for s in [-1.0, 1.0] {
                f.add(
                    Cone(
                        pp(pa + na * 0.05 + sd * s * 0.62),
                        pp(pb + nb * 0.05 + sd * s * 0.62),
                        cfg.r_feature(0.3),
                        cfg.r_feature(0.3),
                    ),
                    0.15,
                );
            }
        }
    }
    // eyestalks
    let mut ray_eye = None;
    for (i, [az, el, ll, oa, oe]) in stalks.into_iter().enumerate() {
        let [root, n0] = surf(dir(az.to_radians(), el.to_radians()));
        let out = dir(oa.to_radians(), oe.to_radians());
        let [tip, tan] = stalk(cfg, &mut fs, pp(root), vv(n0), vv(out), ll, &mut rng, 1.25, 0.72);
        let re = rng.uniform(1.35, 1.6);
        let c = tip + tan * re * 0.7;
        fs.add(Cone(tip - tan * 0.7, c, cfg.r_feature(0.78), cfg.r_feature(re * 0.78)), 0.35); // flared neck
        fs.add(Ring(tip + tan * 0.15, tan.unit(), 0.92, cfg.r_feature(0.3)), 0.15);
        if i == ray_idx {
            let lk = (target - c).unit();
            eye(
                cfg,
                &mut fs,
                c,
                re,
                lk,
                if lk[2].abs() < 0.9 { up_w } else { vv(v(0.0, -1.0, 0.0).unit()) },
                &mut rng,
                0.62,
                0.6,
                false,
                None,
                None,
            );
            ray_eye = Some((c, re, lk));
        } else {
            let lk = (tan + rng.normal3(0.0, 0.3)).unit();
            let mut hint = if lk[2].abs() < 0.85 { up_w } else { (tan - lk * tan.dot(lk) + v(0.0, 0.0, 0.01)).unit() };
            if (hint - lk * hint.dot(lk)).len() < 0.001 {
                hint = v(1.0, 0.0, 0.0);
            }
            let (lid_up, lid_lo) = (rng.uniform(0.3, 0.6), rng.uniform(0.35, 0.6));
            eye(cfg, &mut fs, c, re, lk, hint, &mut rng, lid_up, lid_lo, true, None, None);
        }
    }
    // body top above the base, stalks excluded
    let tp = f.surface_point(ccc, UP, big[0] + 2.0);
    let head_top = tp.ok_or("no surface at the head")?[2] - hhh;
    fs.within(r_top - 0.3);
    let m_fig = f.to_solid()?.union(&fs.to_solid()?);
    // the ray: core, three helical strands, energy rings
    let (c, re, lk) = ray_eye.ok_or("no eye for the ray")?;
    let s0 = c + lk * (re * 0.75);
    let s1 = target;
    let mut rops = Vec::new();
    rops.push(add(Cone(s0, s1, cfg.r_feature(0.5), cfg.r_feature(0.62)), 0.0));
    let (u, vvv, _) = frame(lk, UP);
    let lr = (s1 - s0).len();
    let nseg = (lr / 0.45) as usize;
    for k3 in 0..3 {
        let mut pts = Vec::new();
        for t in linspace(0.04, 0.97, nseg) {
            let a = 2.0 * PI * (k3 as f64 / 3.0 + 2.6 * t);
            let rr = 0.62 + 0.4 * t;
            pts.push(s0 + (s1 - s0) * t + (u * a.cos() + vvv * a.sin()) * rr);
        }
        for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
            rops.push(add(Cone(a, b, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.12));
        }
    }
    for t in [0.22, 0.45, 0.66, 0.84] {
        rops.push(add(Ring(s0 + (s1 - s0) * t, lk.unit(), 1.25 + 0.5 * t, cfg.r_feature(0.3)), 0.12));
    }
    for a in linspace(0.0, 2.0 * PI, 6 + 1).take(6) {
        // flare where the ray leaves the pupil
        let d = u * a.cos() + vvv * a.sin();
        rops.push(add(Cone(s0 - lk * 0.1, s0 + lk * 0.9 + d * 0.8, cfg.r_feature(0.32), cfg.r_feature(0.3)), 0.15));
    }
    let ray = Field::from_ops(&rops, cfg.vox(0.14), 0.6);
    // the cavern floor
    let mut gops = Vec::new();
    // the snapped stalagmite the beholder rests on
    let [pc, nc] = surf(v(0.08, 0.32, -1.0).unit());
    let top = pp(pc - nc * 0.9);
    let foot = v(top[0] + 1.6, top[1] + 2.4, hhh - 0.3);
    let nst = 22;
    for j in 0..nst {
        let (t0, t1) = (j as f64 / nst as f64, (j as f64 + 1.0) / nst as f64);
        let q0 = foot + (top - foot) * t0 + v(0.6 * (3.0 * t0).sin(), 0.0, 0.0);
        let q1 = foot + (top - foot) * t1 + v(0.6 * (3.0 * t1).sin(), 0.0, 0.0);
        let r0 = (4.6 * (1.0 - t0).powf(1.2) + 1.9 * t0) * (1.0 + 0.07 * (14.0 * t0).sin());
        let r1 = (4.6 * (1.0 - t1).powf(1.2) + 1.9 * t1) * (1.0 + 0.07 * (14.0 * t1).sin());
        gops.push(add(Cone(q0, q1, r0, r1), 0.4));
    }
    let ax = (top - foot).unit();
    for (_, t) in [0.2, 0.41, 0.6, 0.77].into_iter().enumerate() {
        // flowstone bands: lopsided, tilted, broken lobes
        let q = foot + (top - foot) * t + v(0.6 * (3.0 * t).sin(), 0.0, 0.0);
        let r = 4.6 * (1.0 - t).powf(1.2) + 1.9 * t;
        let tilt = rot(rng.uniform(-14.0, 14.0), rng.uniform(-14.0, 14.0), 0.0) * ax;
        let a0 = rng.uniform(0.0, 2.0 * PI);
        for k in 0..5 {
            let a = a0 + 2.0 * PI * k as f64 / 5.0 + rng.uniform(-0.3, 0.3);
            let (uu, vvvv, _) = frame(tilt, UP);
            let d = uu * a.cos() + vvvv * a.sin();
            gops.push(add(
                Ellipsoid(
                    q + d * r * 0.92 - tilt * 0.3,
                    v(r * 0.62, cfg.pick(0.62, 0.78), cfg.pick(0.5, 0.68)),
                    M3([tilt.cross(d), d, tilt]),
                ),
                cfg.pick(0.35, 0.6),
            ));
        }
    }
    for _ in 0..18 {
        // drip bulges and knobs all over the column
        let t = rng.uniform(0.05, 0.85);
        let q = foot + (top - foot) * t + v(0.6 * (3.0 * t).sin(), 0.0, 0.0);
        let r = 4.6 * (1.0 - t).powf(1.2) + 1.9 * t;
        let a = rng.uniform(0.0, 2.0 * PI);
        let d = v(a.cos(), a.sin(), 0.0);
        let sz = rng.uniform(0.5, 0.9) * (r * 0.45).min(1.6);
        gops.push(add(Ellipsoid(q + d * r * 0.9, v(sz, sz, sz * 1.8), M3::ID), 0.4));
    }
    for j in 0..7 {
        // flutes down the sides
        let a = 2.0 * PI * j as f64 / 7.0 + 0.3;
        let d = v(a.cos(), a.sin(), 0.0);
        gops.push(sub(Cone(foot + d * 4.9 + v(0.0, 0.0, 1.2), top + d * 2.1 - v(0.0, 0.0, 1.4), 0.36, 0.2), 0.2));
    }
    for j in 0..5 {
        // jagged snapped rim round the top
        let a = 2.0 * PI * j as f64 / 5.0 + 0.5;
        let d = v(a.cos(), a.sin(), 0.0);
        let q = top - UP + d * 1.7;
        gops.push(add(Cone(q, q + d * 0.4 + v(0.0, 0.0, 0.8), 0.75, cfg.pick(0.45, 0.58)), 0.2));
    }
    let sis = foot + v(-4.2, 2.6, 0.0); // a smaller sister stalagmite at its foot
    gops.push(add(Cone(sis, sis + v(0.4, 0.3, 7.5), 2.2, cfg.pick(cfg.r_feature(0.4), 0.65)), 0.6));
    gops.push(add(Cone(foot + v(3.4, -1.6, 0.0), foot + v(3.9, -2.0, 4.2), 1.6, cfg.pick(cfg.r_feature(0.38), 0.65)), 0.5));
    for k in 0..6 {
        // flowstone skirt spreading over the floor in lobes
        let a = 2.0 * PI * k as f64 / 6.0 + rng.uniform(-0.3, 0.3);
        gops.push(add(
            Ellipsoid(
                foot + v(a.cos() * 3.8, a.sin() * 3.4, 0.1),
                v(rng.uniform(2.2, 3.2), 2.0, 0.9),
                rot(0.0, 0.0, a.to_degrees()),
            ),
            0.8,
        ));
    }
    // low stalagmites and rubble round the rim
    for [x, y, hh, rr] in [[-19.0, -6.0, 4.5, 1.9], [-16.5, 11.0, 6.0, 2.2], [18.0, -2.5, 3.6, 1.6], [4.0, 20.5, 3.0, 1.5]] {
        let b = v(x, y, hhh - 0.2);
        let mid = b + v(0.3, -0.2, hh * 0.5);
        gops.push(add(Cone(b, mid, rr, rr * 0.55), 0.4));
        gops.push(add(
            Cone(
                mid,
                mid + v(0.5 * rng.uniform(-1.0, 1.0), 0.5 * rng.uniform(-1.0, 1.0), hh * 0.5),
                rr * 0.55,
                cfg.r_feature(0.35),
            ),
            0.3,
        ));
        for _ in 0..3 {
            let a = rng.uniform(0.0, 2.0 * PI);
            gops.push(add(Sphere(b + v(a.cos() * rr * 0.6, a.sin() * rr * 0.6, hh * rng.uniform(0.15, 0.45)), rr * 0.38), 0.3));
        }
        gops.push(add(Ellipsoid(b + v(0.0, 0.0, 0.2), v(rr * 1.5, rr * 1.4, 0.6), M3::ID), 0.4));
    }
    for _ in 0..16 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(8.0, 21.5));
        let q = v(r * a.cos(), r * a.sin(), hhh + 0.25);
        if (q[0] - 9.0).hypot(q[1] + 11.0) < 5.0 || (q[0] + 8.0).hypot(q[1] + 11.0) < 6.0 {
            continue;
        }
        let s = rng.uniform(0.5, 1.2);
        gops.push(add(Ellipsoid(q, v(s, s * rng.uniform(0.6, 0.9), s * 0.6), rot(0.0, 0.0, rng.uniform(0.0, 180.0))), 0.2));
    }
    // the shield the ray is striking: rim, boss, planks; a ragged hole, a crater, shards and dust
    let sc = v(9.0, -11.0, hhh + 0.75);
    let s_r = rot(-8.0, 6.0, 20.0);
    let sn = s_r * UP;
    gops.push(add(Ellipsoid(sc, v(3.6, 3.6, cfg.pick(0.42, 0.58)), s_r), 0.0));
    gops.push(add(Ring(sc + sn * 0.1, sn.unit(), 3.45, cfg.pick(0.42, 0.56)), 0.1));
    for j in [-1.0, 1.0] {
        gops.push(sub(Cuboid(sc + s_r * v(j * 1.2, 0.0, 0.45), v(0.06, 3.2, 0.12), 0.0, s_r), 0.02));
    }
    for j in 0..8 {
        // rim rivets
        let a = 2.0 * PI * j as f64 / 8.0 + 0.2;
        gops.push(add(Sphere(sc + s_r * v(3.0 * a.cos(), 3.0 * a.sin(), 0.42), cfg.r_feature(0.32)), 0.05));
    }
    let hole = target + v(0.0, 0.0, -0.5);
    gops.push(sub(Sphere(hole, 1.6), 0.2)); // the hole and crater beneath it
    for j in 0..cfg.choose(9, 0) {
        // ragged, crumbling edge (resin only: it leaves knife edges at FDM thickness)
        let a = 2.0 * PI * j as f64 / 9.0 + rng.uniform(-0.2, 0.2);
        let d = v(a.cos(), a.sin(), 0.0);
        gops.push(sub(Sphere(hole + d * rng.uniform(1.4, 1.9), rng.uniform(0.45, 0.7)), 0.15));
    }
    for j in 0..7 {
        // shards flung up and out round the strike
        let a = 2.0 * PI * j as f64 / 7.0 + 0.4;
        let d = v(a.cos(), a.sin(), 0.0);
        let q0 = target + d * 2.2 + v(0.0, 0.0, -0.5);
        let q1 = q0 + d * rng.uniform(1.0, 1.7) + v(0.0, 0.0, rng.uniform(1.0, 2.0));
        gops.push(add(Cone(q0, q1, 0.5, cfg.r_feature(0.3)), 0.1));
    }
    gops.push(add(Ring(v(target[0], target[1], hhh + 0.3), UP, 4.3, cfg.pick(0.42, 0.56)), 0.3)); // dust ring
    // the dead adventurer: skull, ribs, long bones, sword
    let (sk, _) = skull_ops(cfg, v(-8.5, -13.0, hhh + 1.85), rot(12.0, 25.0, -40.0), 0.9, 0.0, true);
    gops.extend(sk);
    let rb_c = v(-12.5, -7.5, hhh + 0.6);
    for j in 0..5 {
        let rrr = rot(80.0, 0.0, 30.0) * rot(0.0, 0.0, 0.0);
        gops.extend(bones::rib(
            cfg,
            rb_c + v(0.9 * j as f64 * 0.5, -0.9 * j as f64 * 0.86, 0.0),
            rrr,
            2.6 - 0.15 * j as f64,
            0.2,
            2.6,
            0.36,
        ));
    }
    gops.extend(bones::bone(cfg, v(-14.5, -5.5, hhh + 0.55), v(-10.0, -2.5, hhh + 0.55), 0.42, 0.72)); // spine
    gops.extend(bones::bone(cfg, v(-5.5, -7.0, hhh + 0.5), v(-1.0, -9.6, hhh + 0.5), 0.42, 0.75));
    gops.extend(bones::bone(cfg, v(-16.0, -12.0, hhh + 0.5), v(-12.0, -15.5, hhh + 0.5), 0.38, 0.7));
    gops.extend(bones::sword(cfg, v(3.5, -19.0, hhh + 0.55), v(-1.0, 0.35, 0.0).unit(), 10.0, 90.0));
    // the hoard: an open iron-bound chest, lid thrown back, and a spill of coins
    let cc = v(14.5, 9.5, hhh + 1.9);
    let c_r = rot(0.0, 0.0, -35.0);
    let xx = |q: V3| cc + c_r * q;
    gops.push(add(Cuboid(cc, v(3.2, 2.2, 1.9), 0.2, c_r), 0.0));
    let w = cfg.pick(0.0, 0.3);
    gops.push(sub(Cuboid(xx(v(0.0, 0.0, 1.4)), v(2.4 - w, 1.4 - w, 1.5), 0.15, c_r), 0.05));
    gops.push(add(Cuboid(xx(UP), v(2.5, 1.5, 0.5), 0.1, c_r), 0.05)); // heap of coins inside
    for _ in 0..16 {
        let q = xx(v(rng.uniform(-1.9, 1.9) * (1.0 - w), rng.uniform(-1.0, 1.0) * (1.0 - w), 1.45 + rng.uniform(0.0, 0.4)));
        gops.push(add(
            Ellipsoid(q, v(0.75, 0.75, cfg.pick(0.34, 0.55)), rot(rng.uniform(-25.0, 25.0), rng.uniform(-25.0, 25.0), 0.0)),
            0.04,
        ));
    }
    let lid_r = c_r * rot(-105.0, 0.0, 0.0);
    let hinge = xx(v(0.0, 2.2, 1.9));
    gops.push(add(Cuboid(hinge + lid_r * v(0.0, -2.2, 0.35), v(3.25, 2.2, cfg.pick(0.38, 0.56)), 0.15, lid_r), 0.05));
    gops.push(add(Cone(hinge + c_r * v(-3.25, 0.0, 0.3), hinge + c_r * v(3.25, 0.0, 0.3), 0.55, 0.55), 0.1));
    for xb in [-2.2, 2.2] {
        // iron bands over body and lid, with rivets
        gops.push(add(Cuboid(xx(v(xb, 0.0, 0.0)), v(0.32, 2.3, 2.0), 0.08, c_r), 0.03));
        gops.push(add(Cuboid(hinge + lid_r * v(xb, -2.2, 0.45), v(0.32, 2.25, 0.4), 0.08, lid_r), 0.03));
        for yb in [-1.4, 0.0, 1.4] {
            gops.push(add(Sphere(xx(v(xb, -2.3, yb * 0.9)), cfg.r_feature(0.3)), 0.03));
        }
    }
    gops.push(add(Cuboid(xx(v(0.0, -2.3, 1.0)), v(0.6, 0.25, 0.7), 0.1, c_r), 0.05)); // lock plate
    gops.push(sub(Cone(xx(v(0.0, -2.6, 1.15)), xx(v(0.0, -2.6, 0.7)), 0.14, 0.14), 0.02));
    for _ in 0..26 {
        // coins spilling out of the front of the chest across the floor
        let t = rng.uniform(0.0, 1.0);
        let mut q = xx(v(rng.uniform(-3.0, 3.0) * (1.0 - 0.3 * t), -2.6 - 5.5 * t, 0.0));
        q[2] = hhh + 0.35 + (if t < 0.35 { 1.4 * (1.0 - t).powi(2) } else { 0.0 }) + rng.uniform(0.0, 0.2);
        gops.push(add(
            Ellipsoid(q, v(0.78, 0.78, cfg.pick(0.34, 0.55)), rot(rng.uniform(-30.0, 30.0), rng.uniform(-30.0, 30.0), 0.0)),
            0.03,
        ));
    }
    for j in 0..4 {
        // a few coins standing on edge
        let mut q = xx(v(rng.uniform(-2.5, 2.5), -4.0 - 1.5 * j as f64, 0.0));
        q[2] = hhh + 0.75;
        gops.push(add(Ellipsoid(q, v(0.78, cfg.pick(0.34, 0.55), 0.78), rot(0.0, 0.0, rng.uniform(0.0, 180.0))), 0.03));
    }
    // a cluster of crystals at the back
    let cb = v(-4.0, 18.0, hhh);
    for (j, [dx, dy, ln, tl]) in
        [[0.0, 0.0, 6.5, 0.0], [1.4, 0.6, 4.6, 22.0], [-1.3, 0.8, 4.0, -24.0], [0.4, -1.2, 3.2, 30.0], [-0.6, 1.6, 3.6, -12.0]]
            .into_iter()
            .enumerate()
    {
        let axis = rot(tl * 0.8, tl, j as f64 * 40.0) * UP;
        let b = cb + v(dx, dy, -0.3);
        let (fx, fy, fz) = frame(axis, UP);
        let rc = M3([fx, fy, fz]);
        let r = if j > 0 { 0.85 } else { 1.1 };
        gops.push(add(Cuboid(b + axis * ln * 0.4, v(r, r * 0.87, ln * 0.4), 0.05, rc * rot(0.0, 0.0, 30.0 * j as f64)), 0.1));
        gops.push(add(Cone(b + axis * ln * 0.78, b + axis * ln, r * 1.05, cfg.r_feature(0.3)), 0.02));
    }
    // Underdark mushrooms
    for [x, y, hh, rr] in
        [[-15.0_f64, 3.0_f64, 3.2_f64, 1.6_f64], [-13.6, 4.8, 2.2, 1.1], [-16.4, 5.4, 1.6, 0.85], [-12.6, 2.2, 1.2, 0.7]]
    {
        let b = v(x, y, hhh);
        gops.push(add(Cone(b, b + v(0.15, 0.1, hh), cfg.r_feature(0.45 * rr), cfg.r_feature(0.32 * rr)), 0.2));
        gops.push(add(Ellipsoid(b + v(0.15, 0.1, hh), v(rr, rr, rr * 0.55), M3::ID), 0.15));
        gops.push(sub(Ellipsoid(b + v(0.15, 0.1, hh - rr * 0.38), v(rr * 0.82, rr * 0.82, rr * 0.3), M3::ID), 0.1));
        gops.push(add(
            Cone(b + v(0.15, 0.1, hh - rr * 0.5), b + v(0.15, 0.1, hh), cfg.r_feature(0.35 * rr), cfg.r_feature(0.35 * rr)),
            0.1,
        ));
        for j in 0..5 {
            // spots on the cap
            let a = 2.0 * PI * j as f64 / 5.0 + x;
            gops.push(add(
                Sphere(
                    b + v(0.15 + rr * 0.55 * a.cos(), 0.1 + rr * 0.55 * a.sin(), hh + rr * 0.42),
                    cfg.r_feature(0.3) * rr.min(1.0),
                ),
                0.05,
            ));
        }
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(cfg.pick(0.18, 0.19)), 0.8);
    ground.floor(hhh - 0.6);
    ground.within(r_top - 0.4);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    let (mg, mr) = (ground.to_solid()?, ray.to_solid()?);
    let out = base.union(&mg).union(&mr).union(&m_fig);
    figure(largest(out), &[("head_top", head_top)])
}
