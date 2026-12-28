//! Mummy Lord, Medium, 25 mm base: an ancient embalmed king risen from his open anthropoid coffin, the
//! left claw reaching out to curse, the right fist planting a tall scepter crowned with an upright sun disc
//! cradled between lyre horns, a striped royal headcloth and the double crown over the rotted, wrapped face.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, V3, interp, linspace, rot, v};
use crate::kits::common::arange;
use crate::kits::folk::mix;
use crate::kits::parts::Band;
use crate::kits::{bones, claws, linen, pose};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};

/// Half-width of an anthropoid coffin's plan at u (0 = feet, L = crown of the head).
fn coffin_halfwidth(u: f64, ll: f64) -> f64 {
    let t = (u / ll).clamp(0.0, 1.0);
    interp(t, &[0.0, 0.08, 0.5, 0.7, 0.78, 0.86, 0.95, 1.0], &[0.9, 1.15, 1.55, 1.9, 1.85, 1.45, 1.35, 0.9])
}

/// Anthropoid coffin (or its lid) lying along local +u from its feet at c: plan from _coffin_halfwidth,
/// from z0 to z1; hollow = (wall, floor) cuts the inside out from the floor up.
fn coffin(c: V3, yaw: f64, ll: f64, z0: f64, z1: f64, hollow: Option<(f64, f64)>) -> impl Prim {
    let (ca, sa) = (yaw.to_radians().cos(), yaw.to_radians().sin());
    let fn_ = move |p: V3| {
        let (dx, dy) = (p[0] - c[0], p[1] - c[1]);
        let u = dx * ca + dy * sa;
        let vv = -dx * sa + dy * ca;
        let w = coffin_halfwidth(u, ll);
        let mut d = (vv.abs() - w).max((-u).max(u - ll)).max((z0 - p[2]).max(p[2] - z1));
        if let Some((wall, floor)) = hollow {
            let di = (vv.abs() - (w - wall)).max((wall - u).max(u - (ll - wall))).max(z0 + floor - p[2]);
            d = d.max(-di);
        }
        d
    };
    let e = ll + 2.5;
    Func(fn_, v(c[0] - e, c[1] - e, z0 - 0.3), v(c[0] + e, c[1] + e, z1 + 0.3))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1931;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.082, 0.088));
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let th = cfg.pick(0.8, 1.05); // loose-strip thickness
    let mut ops = Vec::new();
    // skeleton of the pose (lurching forward)
    let pel = v(0.0, 0.4, zz(14.6));
    let waist = v(0.0, -0.1, zz(17.6));
    let chest = v(0.0, -0.9, zz(21.4));
    let neck = v(0.0, -1.9, zz(24.6));
    let head_c = v(0.1, -2.8, zz(26.9));
    let head_r = rot(14.0, 0.0, -10.0);
    let sh = Pair([v(-3.4, -0.9, zz(23.4)), v(3.4, -0.7, zz(23.2))]);
    // reaching gripping the scepter
    let arm = Pair([
        [sh[-1.0], v(-4.3, -4.3, zz(22.3)), v(-3.9, -7.9, zz(22.4))],
        [sh[1.0], v(4.6, 0.2, zz(19.4)), v(5.0, -2.2, zz(20.2))],
    ]);
    let leg = Pair([
        [v(-1.7, 0.6, zz(13.8)), v(-2.0, 1.4, zz(7.7)), v(-2.2, 3.7, zz(2.2))],
        [v(1.7, 0.2, zz(13.8)), v(2.1, -2.7, zz(8.0)), v(2.2, -2.9, zz(1.9))],
    ]);
    // gaunt core
    let trunk = [pel, waist, chest, neck];
    let trunk_r: [[f64; 2]; 4] = [[2.55, 1.75], [2.05, 1.45], [2.8, 1.85], [0.95, 0.95]];
    for ((a, ra), (b, rb)) in trunk[..trunk.len() - 1]
        .iter()
        .copied()
        .zip(trunk_r[..trunk_r.len() - 1].iter().copied())
        .zip(trunk[1..].iter().copied().zip(trunk_r[1..].iter().copied()))
    {
        ops.push(add(
            Cone(a, b, ra.iter().copied().fold(f64::MAX, f64::min) * 0.95, rb.iter().copied().fold(f64::MAX, f64::min) * 0.95),
            0.6,
        ));
    }
    ops.push(add(Ellipsoid(chest, v(2.7, 1.7, 2.3), rot(12.0, 0.0, 0.0)), 0.6));
    ops.push(add(Ellipsoid(pel, v(2.5, 1.7, 1.6), M3::ID), 0.6));
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(sh[sx] + v(-sx * 0.3, 0.2, 0.1), v(1.2, 1.0, 0.9), M3::ID), 0.6)); // shoulder
        let aa = arm[sx];
        ops.push(add(Cone(aa[0], aa[1], 0.72, 0.58), 0.25));
        ops.push(add(Cone(aa[1], aa[2], 0.58, 0.42), 0.2));
        let lg = leg[sx];
        ops.push(add(Cone(lg[0], lg[1], 1.15, 0.82), 0.3));
        ops.push(add(Cone(lg[1], lg[2], 0.82, 0.52), 0.25));
    }
    // head core: cranium, brow, cheekbones; the jaw shows through the rotted wraps
    let pp = |q: V3| head_c + head_r * q;
    ops.push(add(Ellipsoid(head_c, v(1.55, 1.75, 1.85), head_r), 0.0));
    ops.push(add(Ellipsoid(pp(v(0.0, -0.9, -1.2)), v(1.15, 1.0, 1.0), head_r), 0.5)); // face, gaunt
    // feet: wrapped, the left flat, the right on its toes
    let feet = Pair([(leg[-1.0][2], v(-0.1, -0.7, -0.7), zz(0.6), true), (leg[1.0][2], v(0.1, -1.0, 0.0), zz(0.55), false)]);
    for sx in [1.0, -1.0] {
        let (aa, fd, gz, on_toes) = feet[sx];
        let fd = fd.unit();
        let toe = if on_toes { aa + fd * 2.6 } else { v(aa[0], aa[1] - 2.5, gz + 0.1) };
        let heel = if !on_toes { aa + v(0.0, 0.35, -0.9) } else { aa + v(0.0, 0.4, -0.2) };
        ops.push(add(Cone(heel, toe, 0.85, 0.62), 0.4));
        ops.push(add(Ellipsoid(mix(heel, toe, 0.65) + v(0.0, 0.0, -0.1), v(0.95, 1.2, 0.55), rot(0.0, 0.0, 0.0)), 0.3));
    }
    // linen wraps
    let mut wr: Vec<Op> = Vec::new();
    wr.extend(linen::wrap(
        cfg,
        &trunk,
        &trunk_r.iter().copied().map(|[a, b]| [a + 0.05, b + 0.05]).collect::<Vec<_>>(),
        &mut rng,
        v(1.0, 0.0, 0.0),
        0.95,
        0.72,
        0.2,
        11.0,
        0.0,
        1.0,
    ));
    for sx in [-1.0, 1.0] {
        let aa = arm[sx];
        wr.extend(linen::wrap(
            cfg,
            &aa[..2],
            &[[0.72, 0.72], [0.58, 0.58]],
            &mut rng,
            v(1.0, 0.0, 0.0),
            0.7,
            0.55,
            0.2,
            13.0,
            0.05,
            1.0,
        ));
        wr.extend(linen::wrap(
            cfg,
            &aa[1..],
            &[[0.58, 0.58], [0.44, 0.44]],
            &mut rng,
            v(1.0, 0.0, 0.0),
            0.65,
            0.5,
            0.2,
            13.0,
            0.0,
            if sx < 0.0 { 0.9 } else { 0.95 },
        ));
        let lg = leg[sx];
        wr.extend(linen::wrap(
            cfg,
            &lg[..2],
            &[[1.15, 1.15], [0.85, 0.85]],
            &mut rng,
            v(1.0, 0.0, 0.0),
            0.85,
            0.66,
            0.2,
            13.0,
            0.04,
            1.0,
        ));
        wr.extend(linen::wrap(
            cfg,
            &lg[1..],
            &[[0.85, 0.85], [0.54, 0.54]],
            &mut rng,
            v(1.0, 0.0, 0.0),
            0.75,
            0.58,
            0.2,
            13.0,
            0.0,
            1.0,
        ));
        let (aaa, fd, gz, on_toes) = feet[sx];
        let fd = fd.unit();
        let toe = if on_toes { aaa + fd * 2.6 } else { v(aaa[0], aaa[1] - 2.5, gz + 0.1) };
        let heel = if !on_toes { aaa + v(0.0, 0.35, -0.9) } else { aaa + v(0.0, 0.4, -0.2) };
        wr.extend(linen::wrap(
            cfg,
            &[heel, toe],
            &[[0.9, 0.62], [0.68, 0.48]],
            &mut rng,
            v(1.0, 0.0, 0.0),
            0.7,
            0.55,
            0.2,
            13.0,
            0.0,
            0.85,
        ));
    }
    // head: turns crossing at different angles
    for (ax, n_b) in [(v(0.0, 0.25, 1.0), 7), (v(0.9, 0.0, 0.45), 5), (v(-0.9, 0.0, 0.45), 5)] {
        let axw = head_r * ax.unit();
        for j in 0..n_b {
            let o = (j as f64 - (n_b as f64 - 1.0) / 2.0) * 0.62;
            let c = head_c + axw * o;
            let rr = (1.9_f64.powi(2) - o.powi(2)).max(0.4).sqrt() + 0.15;
            let n = linen::tilt(
                axw,
                (if j % 2 == 1 { 9.0 } else { -9.0 }) + rng.uniform(-3.0, 3.0),
                axw.cross(rng.normal3(0.0, 1.0)),
            );
            wr.push(add(Band::new(c, n, rr * 0.92, rr, 0.33, None), 0.04));
        }
    }
    // sizes the field for the crown and scepter head
    let span = Func(|_: V3| 50.0, v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(35.5)));
    let mut f = Field::from_ops(&[vec![add(span, 0.0)], ops, wr].into_iter().flatten().collect::<Vec<_>>(), h, 0.0);
    // the head: torn eye gap with a glaring eye, rotted mouth with a lipless jaw
    f.sub(Ellipsoid(pp(v(0.62, -1.75, -0.08)), v(0.72, 0.6, 0.42), head_r * rot(0.0, -14.0, 0.0)), 0.1); // torn gap, wider
    f.add(Sphere(pp(v(0.62, -1.4, -0.08)), cfg.r_feature(0.4)), 0.06); // the glaring eye, deep in the gap
    f.add(Ellipsoid(pp(v(0.62, -1.62, -0.34)), v(0.42, 0.2, 0.1), head_r), 0.05); // its lower lid, drawn tight
    for sx in [-1.0, 1.0] {
        // a heavy scowling brow, slanting down to the nose
        f.add(Cone(pp(v(sx * 1.15, -1.62, 0.62)), pp(v(sx * 0.18, -1.92, 0.3)), cfg.r_feature(0.3), cfg.r_feature(0.26)), 0.18);
        f.sub(Ellipsoid(pp(v(sx * 0.95, -1.5, -0.95)), v(0.36, 0.4, 0.5), head_r), 0.15); // sunken cheeks
    }
    // the ridge of the nose
    f.add(Cone(pp(v(0.0, -1.85, 0.25)), pp(v(0.0, -2.15, -0.7)), cfg.r_feature(0.24), cfg.r_feature(0.32)), 0.1);
    for sx in [-1.0, 1.0] {
        f.sub(Cone(pp(v(sx * 0.1, -1.95, 0.55)), pp(v(sx * 0.06, -2.0, 0.15)), 0.06, 0.06), 0.02); // furrows between the brows
    }
    f.add(Ellipsoid(pp(v(-0.65, -1.62, 0.25)), v(0.5, 0.35, 0.22), head_r), 0.15); // bandaged-over eye, bulging
    f.sub(Ellipsoid(pp(v(0.0, -1.9, -1.45)), v(0.95, 0.7, 0.52), head_r), 0.12); // rotted mouth, drawn back in a snarl
    for k in 0..6 {
        // teeth, upper and lower
        let x = -0.5 + 0.2 * k as f64;
        // rooted in the jaw
        f.add(Cone(pp(v(x, -1.2, -1.05)), pp(v(x, -1.7, -1.38)), cfg.r_feature(0.15), cfg.r_feature(0.12)), 0.03);
        f.add(Cone(pp(v(x * 0.9, -1.15, -2.0)), pp(v(x * 0.9, -1.6, -1.6)), cfg.r_feature(0.15), cfg.r_feature(0.12)), 0.03);
    }
    // hands: clawed fingers bursting from the wraps
    let mut hops = Vec::new();
    claws::hand(
        cfg,
        &mut hops,
        arm[-1.0][2] + v(0.0, -0.2, 0.0),
        v(0.05, -1.0, -0.1),
        v(0.1, 0.0, -1.0),
        1.05,
        20.0,
        26.0,
        1.45,
        18.0,
    );
    let (sc0, sc1) = (v(5.3, -2.7, zz(0.3)), v(4.8, -2.0, zz(30.0)));
    let sax = (sc1 - sc0).unit();
    let (fb, fd) = pose::fist(cfg, arm[1.0][2] + v(0.0, -0.3, 0.0), sax, v(1.0, 0.4, 0.0).unit(), 1.0);
    hops.extend([fb, fd].into_iter().flatten());
    hops.push(add(Cone(sc0, sc1, cfg.r_haft(0.4), cfg.r_haft(0.38)), 0.0)); // the scepter shaft
    f.apply_each(&hops);
    // loose ends of linen
    let mut loose = Vec::new();
    let wr_pt = arm[1.0][2] + v(0.2, 0.1, 0.1);
    let drop = linspace(0.0, 1.0, 11)
        .map(|t| {
            wr_pt + v(0.15 * (2.2 * t).sin(), 0.35 * (3.1 * t).sin(), 0.0) * 1.0 + v(0.5 * t, 0.6 * t, -(wr_pt[2] - zz(0.9)) * t)
        })
        .collect::<Vec<_>>();
    for i in 0..drop.len() - 1 {
        // hanging straight down from the wrist, twisting as it falls
        let tw = 1.4 * i as f64 / (drop.len() as f64 - 1.0);
        loose.extend(linen::strip(
            &drop[i..i + 2],
            1.45 - 0.3 * i as f64 / drop.len() as f64,
            th,
            v(tw.cos(), tw.sin(), 0.0),
            0.06,
        ));
    }
    let pool = vec![
        drop[drop.len() - 1],
        drop[drop.len() - 1] + v(0.5, 0.6, -0.55),
        drop[drop.len() - 1] + v(1.6, 1.0, -0.6),
        drop[drop.len() - 1] + v(2.6, 0.4, -0.6),
        drop[drop.len() - 1] + v(3.1, -0.6, -0.6),
    ];
    loose.extend(linen::strip(&pool, 1.2, th, v(0.0, 0.0, 1.0), 0.06)); // lying in a loose loop on the floor
    for [p0, d] in [
        [v(1.9, -1.45, zz(17.0)), v(0.4, -0.5, -3.2)],
        [v(-2.0, -0.9, zz(15.4)), v(-0.3, -0.2, -2.6)],
        [v(2.3, -3.4, zz(8.6)), v(0.3, -0.3, -2.2)],
    ] {
        loose.extend(linen::strip(
            &linen::curve(p0, p0 + d * 0.5 + v(0.0, -0.4, 0.0), p0 + d, 6),
            cfg.pick(0.7, 1.05),
            th,
            v(0.0, -1.0, 0.0),
            0.06,
        ));
    }
    let nape = pp(v(0.0, 1.7, -0.3));
    loose.extend(linen::strip(
        &linen::curve(nape, nape + v(0.3, 1.6, -1.2), nape + v(0.7, 2.2, -4.0), 7),
        0.75,
        th,
        v(0.0, 1.0, 0.0),
        0.06,
    ));
    f.apply_each(&loose);
    // burial goods: broad bead collar and a scarab pectoral
    for (row, dz) in [-0.6, -0.95, -1.35].into_iter().enumerate() {
        for a in arange(-95.0, 96.0, 11.0 - row as f64 * 2.5).map(f64::to_radians) {
            let d = v(a.sin() * 0.9, -a.cos(), dz).unit();
            if let Some(p) = f.surface_point(v(0.0, -1.3, zz(24.4)), d, 6.0) {
                f.add(Sphere(p, cfg.pick(cfg.r_feature(0.3), 0.6)), cfg.pick(0.05, 0.2)); // FDM: fat beads run together
            }
        }
    }
    if let Some(sp) = f.surface_point(v(0.0, -0.8, zz(21.4)), v(0.0, -1.0, 0.0), 6.0) {
        let s_r = rot(-75.0, 0.0, 0.0);
        f.add(Ellipsoid(sp + v(0.0, -0.2, 0.0), v(0.75, 0.38, 0.95), s_r), 0.12); // scarab body
        f.add(Ellipsoid(sp + v(0.0, -0.35, 0.95), v(0.45, 0.3, 0.32), M3::ID), 0.08); // head
        f.sub(Cone(sp + v(0.0, -0.62, -0.7), sp + v(0.0, -0.62, 0.6), 0.07, 0.07), 0.02); // wing seam
        for sx in [-1.0, 1.0] {
            // outspread wings
            f.add(Ellipsoid(sp + v(sx * 1.3, -0.1, 0.2), v(1.0, 0.25, 0.5), rot(0.0, sx * 18.0, 0.0)), 0.12);
        }
    }
    // regalia: striped nemes headcloth with side wings and lappets, a tall crown with a cobra
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r, head_r);
    f.add(ee(v(0.0, 0.3, 0.6), v(1.75, 1.85, 1.35)), 0.3);
    for sx in [-1.0, 1.0] {
        // side wings
        f.add(
            Cuboid(pp(v(sx * 1.7, -0.3, -0.4)), v(cfg.pick(0.3, 0.52), 0.85, 1.25), 0.15, head_r * rot(0.0, sx * 14.0, 0.0)),
            0.3,
        );
        f.add(Cuboid(pp(v(sx * 1.3, -0.9, -2.3)), v(cfg.pick(0.28, 0.5), 0.45, 1.2), 0.12, head_r), 0.2); // lappets
        for j in 0..cfg.choose(5, 0) {
            // lappet stripes (resin only)
            f.sub(Cuboid(pp(v(sx * 1.3, -1.36, -1.5 - 0.42 * j as f64)), v(0.34, 0.06, 0.06), 0.0, head_r), 0.02);
        }
    }
    for j in 0..cfg.choose(6, 0) {
        // headcloth stripes (resin only)
        f.sub(Cuboid(pp(v(0.0, -1.3 + 0.25 * j as f64, 1.65 - 0.1 * j as f64)), v(1.6, 0.05, 0.05), 0.0, head_r), 0.02);
    }
    let up = head_r * v(0.0, 0.0, 1.0);
    let cb = pp(v(0.0, 0.2, 1.4));
    // the double crown: a jewelled circlet, the red crown's flat-topped cap with its rear spire and coil,
    // and the tall bulbous white crown rising out of it
    let fw = head_r * v(0.0, -1.0, 0.0);
    let sd = head_r * v(1.0, 0.0, 0.0);
    f.add(Band::new(cb, up, 1.62, 1.72, 0.3, Some(sd)), 0.12); // circlet
    for j in 0..10 {
        let a = (-90.0 + 36.0 * j as f64).to_radians();
        f.add(Sphere(cb + (sd * a.cos() * 1.68 + fw * -a.sin() * 1.76) * 1.02, cfg.r_feature(0.27)), 0.04); // jewels
    }
    f.add(Cone(cb + up * 0.2, cb + up * 1.6, 1.58, 1.52), 0.15); // red crown cap
    f.add(Cuboid(cb - fw * 1.15 + up * 2.0, v(0.75, cfg.pick(0.35, 0.55), 1.35), 0.2, head_r), 0.2); // its tall rear spire
    // the coil
    f.apply_ops(&bones::bezier_tube(
        cb + fw * 0.6 + up * 1.3,
        cb + fw * 1.5 + up * 2.2,
        cb + fw * 1.1 + up * 2.9,
        cfg.r_feature(0.28),
        cfg.r_feature(0.3),
        8,
        0.06,
    ));
    f.add(Sphere(cb + fw * 1.0 + up * 2.95, cfg.r_feature(0.34)), 0.06);
    for j in 0..9 {
        // the white crown: a tall bulb with a knob
        let t = j as f64 / 8.0;
        f.add(Sphere(cb + up * (1.6 + 2.4 * t), 1.2 * (1.0 - 0.5 * t.powf(1.6))), 0.4);
    }
    f.add(Sphere(cb + up * 4.25, 0.72), 0.3);
    // the uraeus: a rearing cobra on the brow, hood spread, with a jewel in the hood
    let ub = cb + fw * 1.62 + up * 0.15;
    f.apply_ops(&bones::bezier_tube(
        ub - up * 0.2,
        ub + fw * 0.35 + up * 0.6,
        ub + fw * 0.2 + up * 1.35,
        cfg.r_feature(0.26),
        cfg.r_feature(0.26),
        6,
        0.05,
    ));
    f.add(Ellipsoid(ub + fw * 0.24 + up * 1.15, v(0.62, cfg.pick(0.18, 0.5), 0.62), head_r), 0.08); // hood
    f.add(Ellipsoid(ub + fw * 0.4 + up * 1.85, v(0.24, 0.34, 0.2), head_r), 0.06); // head
    f.add(Sphere(ub + fw * 0.42 + up * 1.15, cfg.r_feature(0.26)), 0.03);
    // a plaited royal beard under the chin
    let bt = pp(v(0.0, -1.45, -2.25));
    let bd = (head_r * v(0.0, -0.35, -1.0)).unit();
    f.add(Cone(bt, bt + bd * 2.1, cfg.r_feature(0.45), cfg.r_feature(0.38)), 0.15);
    for j in 0..5 {
        f.add(Ring(bt + bd * (0.4 + 0.38 * j as f64), bd.unit(), cfg.r_feature(0.42), cfg.r_feature(0.13)), 0.03);
    }
    f.add(Sphere(bt + bd * 2.15 + fw * 0.15, cfg.r_feature(0.36)), 0.08);
    let mut gold = Vec::new(); // gold bands over the wrappings
    for sx in [-1.0, 1.0] {
        let (aa, lg) = (arm[sx], leg[sx]);
        gold.push((aa[0] + (aa[1] - aa[0]) * 0.45, aa[1] - aa[0], 0.7 + 0.32));
        gold.push((lg[0] + (lg[1] - lg[0]) * 0.32, lg[1] - lg[0], 1.06 + 0.32));
        gold.push((lg[1] + (lg[2] - lg[1]) * 0.42, lg[2] - lg[1], 0.7 + 0.3));
    }
    for (c, ax, r) in gold.iter().copied() {
        f.add(Band::new(c, ax, r, r, 0.3, None), 0.08);
        f.add(Ring(c, ax.unit(), r + 0.02, cfg.r_feature(0.16)), 0.03); // a bead line round its middle
    }
    // belt and shendyt apron
    let bax = (waist - pel).unit();
    let bc = pel + bax * 1.25;
    f.add(Band::new(bc, bax, 2.75, 2.05, 0.45, Some(v(1.0, 0.0, 0.0))), 0.12);
    f.add(Ellipsoid(bc + v(0.0, -2.1, 0.0), v(0.75, 0.3, 0.55), M3::ID), 0.1); // clasp
    f.add(Ellipsoid(bc + v(0.0, -2.35, 0.0), v(0.42, 0.14, 0.3), M3::ID), 0.03); // its cartouche
    let (ap0, ap1) = (bc + v(0.0, -2.0, -0.4), v(0.25, -3.4, zz(10.6)));
    let ad = (ap1 - ap0).unit();
    let a_r = M3([v(1.0, 0.0, 0.0), ad.cross(v(1.0, 0.0, 0.0)).unit(), ad]);
    let alen = (ap1 - ap0).len();
    let apron = |p: V3| {
        let q = a_r.inv(p - ap0);
        (q[0].abs() - (1.1 + 0.45 * (q[2] / alen).clamp(0.0, 1.0)))
            .max(q[1].abs() - cfg.pick(0.38, 0.55))
            .max((-q[2]).max(q[2] - alen))
    };
    f.add(Func(apron, ap0.min(ap1) - V3::splat(2.5), ap0.max(ap1) + V3::splat(2.5)), 0.15);
    let an = -a_r.0[1];
    for j in 0..cfg.choose(5, 0) {
        // pleats (resin only: they cut most of the way through the apron)
        let x = -0.8 + 0.4 * j as f64;
        f.sub(
            Cone(ap0 + v(x, 0.0, 0.0) + an * 0.4 + ad * 0.5, ap1 + v(x * 1.35, 0.0, 0.0) + an * 0.4 - ad * 0.3, 0.09, 0.09),
            0.02,
        );
    }
    for j in 0..3 {
        // bead tassels on its hem
        let q = ap1 + v(-0.7 + 0.7 * j as f64, 0.0, 0.0) + an * 0.1;
        f.add(Cone(q, q - ad * 0.9 + v(0.0, 0.0, -0.1), cfg.r_feature(0.22), cfg.r_feature(0.22)), 0.04);
        f.add(Sphere(q - ad * 1.0, cfg.r_feature(0.3)), 0.04);
    }
    for sx in [-1.0, 1.0] {
        // banded wristlets
        let w = arm[sx][2];
        let e = arm[sx][1];
        f.add(Cone(w - (w - e) * 0.25, w - (w - e) * 0.08, 0.72, 0.68), 0.1);
    }
    // the scepter head: a sun disc held between two curving horns, bands down the shaft
    for j in 0..3 {
        f.add(Ring(sc1 - sax * (0.6 + 4.0 * j as f64), sax.unit(), cfg.r_haft(0.4) + 0.08, cfg.r_feature(0.2)), 0.03);
    }
    let disc = sc1 + sax * 2.1; // a flat sun disc set upright, facing forward, cradled between lyre horns
    let dn = v(0.0, -1.0, 0.0);
    f.add(Cone(disc - dn * 0.3, disc + dn * 0.3, 1.3, 1.3), 0.05);
    f.add(Ring(disc + dn * 0.3, dn.unit(), 1.12, cfg.r_feature(0.2)), 0.03); // raised rim
    f.add(Sphere(disc + dn * 0.32, cfg.r_feature(0.42)), 0.08); // central boss
    for sx in [-1.0, 1.0] {
        f.apply_ops(&bones::bezier_tube(
            sc1 + sax * 0.4,
            sc1 + v(sx * 2.2, 0.0, 0.6),
            disc + v(sx * 1.55, 0.0, 0.9),
            cfg.r_feature(0.36),
            cfg.r_feature(0.3),
            8,
            0.08,
        ));
        // horn tips
        f.add(Cone(disc + v(sx * 1.55, 0.0, 0.9), disc + v(sx * 1.3, 0.0, 1.6), cfg.r_feature(0.3), cfg.tip(0.12)), 0.05);
    }
    f.add(Cone(sc1 - sax * 0.1, sc1 + sax * 0.9, cfg.r_haft(0.4) + 0.05, 0.6), 0.1); // the socket under the horns
    f.floor(hh - 0.6);
    let tp = f.surface_point(head_c, v(0.0, 0.0, 1.0), 40.0);
    let head_top = tp.map(|tp| tp[2] - hh).ok_or("no surface at the head")?;
    let m_fig = f.to_solid()?;
    // tomb floor
    let mut gops = Vec::new();
    let jc = v(-6.4, -5.4, zz(1.15)); // toppled canopic jar, mouth toward the front-left
    let ja = v(-0.8, -0.6, 0.05).unit();
    gops.push(add(Cone(jc - ja * 1.6, jc + ja * 1.3, 0.95, 1.25), 0.6));
    gops.push(add(Ellipsoid(jc, v(1.3, 1.3, 1.3), M3::ID), 0.6));
    if !cfg.fdm {
        // open mouth (FDM: sealed, the lip would be too thin round it)
        gops.push(sub(Cone(jc + ja * 1.0, jc + ja * 2.0, 0.6, 0.6), 0.1));
    }
    for zzzz in cfg.choose(&[-0.9, 0.2][..], &[]).iter().copied() {
        // grooves round the jar (resin only)
        gops.push(sub(Ring(jc + ja * zzzz, ja.unit(), 1.28 + 0.1 * zzzz, 0.12), 0.02));
    }
    let lc = v(-8.4, -1.4, zz(0.9)); // jackal-head lid, rolled aside
    gops.push(add(Ellipsoid(lc, v(0.9, 0.9, 0.75), M3::ID), 0.0));
    gops.push(add(Cone(lc + v(0.0, -0.3, 0.2), lc + v(0.3, -1.7, 0.1), 0.55, 0.22), 0.3)); // snout
    for sx in [-1.0, 1.0] {
        gops.push(add(
            Cone(lc + v(sx * 0.45, 0.1, 0.5), lc + v(sx * 0.6, 0.2, 1.6), cfg.pick(0.3, 0.55), cfg.tip(cfg.pick(0.12, 0.45))),
            0.1,
        ));
    }
    // the open sarcophagus behind, its lid shoved aside and cracked
    // the open anthropoid coffin behind him, feet to the left
    let (cf, cyaw, c_l) = (v(-5.0, 7.3, 0.0), 10.0, 10.4);
    gops.push(add(coffin(cf, cyaw, c_l, zz(-0.2), zz(2.6), Some((cfg.pick(0.6, 1.15), 0.7))), 0.0));
    let cu = v(cyaw.to_radians().cos(), cyaw.to_radians().sin(), 0.0);
    let cv = v(-cu[1], cu[0], 0.0);
    for k in 0..4 {
        // carved bands round its sides
        let u = 1.6 + 2.0 * k as f64;
        let ww = coffin_halfwidth(u, c_l);
        for sv in [-1.0, 1.0] {
            let q = cf + cu * u + cv * sv * (ww + 0.02);
            gops.push(sub(Cuboid(v(q[0], q[1], zz(1.3)), v(0.12, 0.12, 1.0), 0.0, rot(0.0, 0.0, cyaw)), 0.02));
        }
    }
    // its lid, shoved off and lying on the floor at the right, head toward the front, the face carved on it
    let (lf, lyaw, l_l) = (v(8.6, 6.0, 0.0), -100.0, 9.0);
    gops.push(add(coffin(lf, lyaw, l_l, zz(-0.2), zz(0.85), None), 0.0));
    let lu = v(lyaw.to_radians().cos(), lyaw.to_radians().sin(), 0.0);
    let lv = v(-lu[1], lu[0], 0.0);
    let lp = |u: f64, vv: f64, zzzz: f64| lf + lu * u + lv * vv + v(0.0, 0.0, zz(0.85) + zzzz);
    let l_r = rot(0.0, 0.0, lyaw);
    // the face eyes nose beard
    gops.push(add(Ellipsoid(lp(l_l - 1.25, 0.0, 0.05), v(0.95, 0.75, 0.38), l_r), 0.15));
    gops.push(sub(Sphere(lp(l_l - 1.05, -0.33, 0.38), 0.15), 0.03));
    gops.push(sub(Sphere(lp(l_l - 1.05, 0.33, 0.38), 0.15), 0.03));
    gops.push(add(Ellipsoid(lp(l_l - 1.4, 0.0, 0.36), v(0.32, 0.12, 0.12), l_r), 0.05));
    gops.push(add(Cone(lp(l_l - 2.0, 0.0, 0.15), lp(l_l - 2.8, 0.0, 0.1), 0.3, 0.24), 0.08));
    for sv in [-1.0, 1.0] {
        // nemes lappets
        gops.push(add(Cuboid(lp(l_l - 2.0, sv * 1.05, 0.05), v(1.1, 0.3, 0.2), 0.08, l_r), 0.08));
    }
    for j in 0..3 {
        // bead collar arcs
        for a in linspace(-1.2, 1.2, 9) {
            gops.push(add(
                Sphere(lp(l_l - 3.1 - 0.42 * j as f64 - 0.5 * (1.0 - a.cos()), (1.0 + 0.2 * j as f64) * a.sin(), 0.05), 0.2),
                0.04,
            ));
        }
    }
    for sv in [-1.0, 1.0] {
        // crossed arms holding crook and flail
        gops.push(add(Cone(lp(l_l - 4.9, sv * 1.25, 0.05), lp(l_l - 4.1, -sv * 0.5, 0.15), 0.32, 0.3), 0.1));
        gops.push(add(Cone(lp(l_l - 4.2, -sv * 0.5, 0.15), lp(l_l - 2.9, -sv * 0.9, 0.15), 0.18, 0.18), 0.05));
    }
    gops.push(sub(Cone(lp(1.0, -1.6, 0.4), lp(4.0, 1.4, 0.4), 0.14, 0.14), 0.03)); // crack across the lid
    for (c, r) in [([-1.0, 10.0], 1.4), ([7.6, -4.6], 1.3), ([-8.0, 3.6], 1.1)] {
        // drifted sand
        gops.push(add(Ellipsoid(v(c[0], c[1], zz(0.0)), v(r * 1.4, r, 0.5), M3::ID), 0.4));
    }
    let ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
