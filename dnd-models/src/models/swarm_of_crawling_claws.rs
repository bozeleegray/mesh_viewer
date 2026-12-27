//! Swarm of Crawling Claws, Medium, 25 mm base: severed hands boiling out of a robbed grave.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::common::arange;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Displace, Ellipsoid, Field, Func, Local, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result, figure};

const FINGERS: [V3; 4] = [v(-1.32, -1.25, 0.9), v(-0.45, -1.6, 1.06), v(0.45, -1.55, 1.0), v(1.3, -1.15, 0.8)];
/// Frame of a hand standing at `at` on a surface with that normal, fingers pointing along heading.
fn place(at: V3, heading: V3, normal: V3, s: f64) -> Local {
    let z = normal.unit();
    let h = heading;
    let y = -(h - z * h.dot(z)).unit();
    Local { c: at, r: M3([y.cross(z), y, z]), s: s }
}

/// One severed hand in the frame L. side: +1 has the thumb at +x, -1 at -x.
fn hand(cfg: &Cfg, f: &mut Field, ll: &Local, rng: &mut Rng, pose: &str, side: f64, bare: bool, ring: bool) {
    let s = ll.s;
    let pp = |x: f64, y: f64, z: f64| ll.p(v(side * x, y, z));
    let grip = pose == "grip";
    let zp = if pose == "crawl" { 2.05 } else { 0.0 }; // height of the palm
    let rw = if bare { 0.5 } else { 0.62 };
    // wrist and palm
    if bare {
        for V3([x, y, _]) in FINGERS.iter().copied() {
            f.add(
                Tube::new(
                    &[pp(x, y, zp + 0.25), pp(x * 0.8, 0.1, zp + 0.25), pp(x * 0.55, 1.5, zp + 0.1)],
                    &[0.52 * s, 0.42 * s, 0.5 * s],
                    false,
                ),
                0.1,
            );
        }
        f.add(ll.ell(v(0.0, 0.2, zp - 0.1), v(1.3, 1.6, 0.45), M3::ID), 0.15); // dried sinew holds the bones together
        f.add(ll.ell(v(0.0, 1.75, zp), v(1.0, 0.7, 0.62), M3::ID), 0.2);
    } else {
        f.add(ll.ell(v(0.0, -0.1, zp), v(1.75, 1.95, 0.85), M3::ID), 0.2);
        f.add(ll.ell(v(side * 1.0, 0.45, zp - 0.3), v(0.85, 1.25, 0.75), rot(0.0, 0.0, side * 22.0)), 0.4); // ball of the thumb
        f.add(
            Tube::new(
                &[pp(0.0, 1.2, zp), pp(0.0, 2.3, zp + 0.05), pp(0.0, 3.5, zp + 0.25)],
                &[1.1 * s, 0.95 * s, 1.12 * s],
                false,
            ),
            0.4,
        );
        for V3([x, y, _]) in FINGERS.iter().copied() {
            // tendons fanning over the back
            f.add(
                Tube::new(
                    &[pp(x, y, zp + 0.52), pp(x * 0.7, 0.1, zp + 0.78), pp(x * 0.3, 1.7, zp + 0.72)],
                    &[0.34 * s, 0.24 * s, 0.24 * s],
                    false,
                ),
                0.12,
            );
        }
        let turn = rng.uniform(0.0, 1.0);
        for a in arange(0.0, 6.2, 1.05).map(|a| a + turn) {
            // torn cuff of skin
            let (c, d) = (a.cos(), a.sin());
            f.add(
                Tube::new(
                    &[pp(0.75 * c, 3.1, zp + 0.2 + 0.75 * d), pp(0.95 * c, 3.8 + rng.uniform(0.0, 0.55), zp + 0.25 + 0.95 * d)],
                    &[0.5 * s, cfg.r_feature(0.42)],
                    false,
                ),
                0.15,
            );
        }
        f.sub(ll.ell(v(0.0, 4.2, zp + 0.3), v(0.72, 0.75, 0.72), M3::ID), 0.1);
    }
    for V3([x, z, l]) in [v(-0.42, 0.1, 4.9), v(0.42, 0.35, 4.5)] {
        // the two bones of the forearm
        let (a, b) = (pp(x, 1.8, zp + z * 0.5), pp(x * 1.1, l - (if bare { 0.8 } else { 0.0 }), zp + z));
        f.add(Tube::new(&[a, b], &[cfg.r_feature(0.38), cfg.r_feature(0.42)], false), 0.06);
        f.add(Sphere(b, cfg.r_feature(0.5)), 0.08);
    }
    // fingers
    let lift = if pose == "crawl" { rng.integers(0, 4) as f64 } else { -1.0 };
    for (i, V3([mut x, y, k])) in FINGERS.iter().copied().enumerate() {
        let j = V3(std::array::from_fn(|_| rng.uniform(-0.18, 0.18)));
        // round a haft along x at y = -2.05, z = -1.25
        let qq;
        if grip {
            x *= 0.94;
            qq = vec![pp(x, y, 0.1), pp(x, -3.0, 0.05), pp(x, -3.45, -1.4), pp(x, -2.35, -2.55), pp(x, -1.3, -2.25)];
        } else if pose == "claw" {
            let sp = 1.0 + 0.62 * k;
            qq = vec![
                pp(x, y, 0.1),
                pp(x * sp, y - 2.1 * k, 0.75 + j[0]),
                pp(x * sp * 1.18, y - 3.7 * k + j[1], -0.35),
                pp(x * sp * 1.12, y - 4.2 * k, -1.9),
            ];
        } else {
            let r = 1.0 + (if [0, 3].contains(&i) { 0.25 } else { 0.1 });
            let up = if i as f64 == lift { 1.15 } else { 0.0 };
            qq = vec![
                pp(x, y, zp + 0.15),
                pp(x * r + j[0], y - 1.55 * k, zp + 0.95 + j[1] + 0.4 * up),
                pp(x * r * 1.12 + j[0], y - 2.9 * k, 1.55 + up),
                pp(x * r * 1.15 + j[0], y - 3.35 * k + j[2] - 0.4 * up, 0.05 + up),
            ];
        }
        let n = qq.len();
        let rs = linspace(rw, rw * 0.8, n).map(|r| r * s).collect::<Vec<_>>();
        f.add(Tube::new(&qq, &rs.iter().copied().map(|r| r.max(cfg.r_feature(0.4))).collect::<Vec<_>>(), false), 0.1);
        for (q, r) in qq[..qq.len() - 1].iter().copied().zip(rs.iter().copied()) {
            // knuckles
            f.add(Sphere(q, r * (if bare { 1.3 } else { 1.07 })), 0.1);
        }
        let d = (qq[qq.len() - 1] - qq[qq.len() - 2]).unit();
        if !grip {
            // black nail grown into a claw
            f.add(
                Tube::new(
                    &[qq[qq.len() - 1] - d * 0.1, qq[qq.len() - 1] + d * 0.5 * s],
                    &[cfg.r_feature(0.45), cfg.r_feature(0.36)],
                    false,
                ),
                0.05,
            );
        }
        if ring && i == 1 {
            let m = qq[0] * 0.5 + qq[1] * 0.5;
            f.add(Ring(m, (qq[1] - qq[0]).unit(), rs[0] + 0.1, cfg.r_feature(0.27)), 0.03);
            f.add(Sphere(m + ll.r.0[2] * (rs[0] + 0.35), 0.45), 0.05);
        }
    }
    // thumb
    let qq;
    if grip {
        qq = vec![pp(1.2, 0.6, -0.2), pp(2.15, -0.7, -1.1), pp(1.75, -2.0, -2.45), pp(0.6, -3.0, -2.7)];
    } else if pose == "claw" {
        qq = vec![pp(1.1, 0.8, -0.2), pp(2.7, -0.3, -0.2), pp(3.5, -1.7, -0.9), pp(3.2, -2.6, -1.8)];
    } else {
        qq = vec![pp(1.1, 0.7, zp - 0.1), pp(2.5, 0.0, zp + 0.1), pp(3.1, -1.1, 1.1), pp(3.0, -1.7, 0.05)];
    }
    let rs = [0.72, 0.62, 0.58, 0.48].map(|r| r * s * if bare { 0.82 } else { 1.0 });
    f.add(Tube::new(&qq, &rs.iter().copied().map(|r| r.max(cfg.r_feature(0.4))).collect::<Vec<_>>(), false), 0.15);
    for (q, r) in qq[1..qq.len() - 1].iter().copied().zip(rs[1..].iter().copied()) {
        f.add(Sphere(q, r * (if bare { 1.3 } else { 1.06 })), 0.1);
    }
    if !grip {
        let d = (qq[qq.len() - 1] - qq[qq.len() - 2]).unit();
        f.add(
            Tube::new(
                &[qq[qq.len() - 1] - d * 0.1, qq[qq.len() - 1] + d * 0.45 * s],
                &[cfg.r_feature(0.45), cfg.r_feature(0.36)],
                false,
            ),
            0.05,
        );
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1051;
    let diam = 25.0;
    let (r_b, hh, r_top) = base_dims(diam);
    let vv = |p: V3| p + v(0.0, 0.0, hh);
    let fdm = cfg.fdm;
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-r_b, -r_b, hh - 0.7), v(r_b, r_b, hh + 27.5), cfg.vox(0.129));
    let (n1, n2) = (Noise3::new(1.7, seed), Noise3::new(0.6, seed + 1));
    // headstone: round-topped slab leaning back, chipped, with a winged skull
    let ss = Local { c: vv(v(0.4, 4.0, 0.0)), r: rot(0.0, 0.0, 5.0) * rot(-7.0, 4.0, 0.0), s: 1.0 };
    let (hw, ht, sh) = (4.7, 1.35, 10.6); // half width, half thickness, height of the shoulders
    let stone = |p: V3| {
        let V3([x, y, z]) = ss.r.inv(p - ss.c);
        let flat = if z > sh { (x * x + (z - sh).max(0.0).powi(2)).sqrt() - hw } else { x.abs() - hw };
        let q = (flat + 0.3_f64).max(0.0).powi(2) + (y.abs() - ht + 0.3).max(0.0).powi(2);
        let d = q.sqrt() + (flat + 0.3).max(y.abs() - ht + 0.3).min(0.0) - 0.3;
        // line cut round both faces
        let rim = ((flat + 0.95).abs() - 0.22).max((y.abs() - ht).abs() - 0.25);
        d.max(-rim).max(-z - 1.0) + 0.1 * n1.at(p) + 0.05 * n2.at(p)
    };
    f.add(Func(stone, ss.c - v(8.0, 5.0, 1.0), ss.c + v(8.0, 6.0, 16.5)), 0.0);
    f.sub(ss.ell(v(4.6, -0.6, 12.6), v(1.3, 1.6, 1.0), rot(0.0, 35.0, 0.0)), 0.1); // chips
    f.sub(ss.ell(v(-4.9, 0.8, 6.3), v(0.9, 1.4, 1.2), M3::ID), 0.1);
    for [y0, g] in [[-ht, -1.0], [ht, 1.0]] {
        let c = v(0.0, y0, 10.6);
        f.add(ss.ell(c + v(0.0, 0.0, 0.35), v(1.45, 0.65, 1.35), M3::ID), 0.1);
        f.add(ss.ell(c + v(0.0, 0.0, -0.95), v(0.85, 0.55, 0.75), M3::ID), 0.15);
        for s in [-1.0, 1.0] {
            f.sub(ss.ell(c + v(s * 0.6, g * 0.6, 0.2), v(0.42, 0.55, 0.45), M3::ID), 0.05);
            for (k, [a, l]) in [[28.0_f64, 2.5_f64], [4.0, 2.6], [-22.0, 2.1]].into_iter().enumerate() {
                // wing feathers
                let a = a.to_radians();
                let r = c + v(s * 1.3, 0.0, 0.35 - 0.45 * k as f64);
                f.add(
                    Tube::new(&[ss.p(r), ss.p(r + v(s * l * a.cos(), 0.0, l * a.sin()))], &[0.45, cfg.r_feature(0.4)], false),
                    0.04,
                );
            }
        }
        f.sub(ss.ell(c + v(0.0, g * 0.6, -0.4), v(0.2, 0.45, 0.3), M3::ID), 0.04);
    }
    let crack = [v(-4.8, ht, 8.0), v(-2.6, ht, 7.0), v(-1.6, ht, 5.2), v(0.8, ht, 4.6), v(1.6, ht, 2.4)]
        .into_iter()
        .map(|p| ss.p(p))
        .collect::<Vec<_>>();
    f.sub(Tube::new(&crack, &[0.3, 0.26, 0.26, 0.22, 0.18], false), 0.03);
    // heap of broken earth in front of the stone, and clods
    let heap = |p: V3| {
        let (x, y, z) = (p[0] - 0.2, p[1] - 0.6, p[2] - hh);
        let top =
            5.6 * (-(x / 5.6).powi(2) - (y / 4.6).powi(2)).exp() + 1.2 * (-(x / 8.5).powi(2) - ((y - 3.0) / 5.5).powi(2)).exp();
        // the base texture takes over at the rim
        let top = top - 0.7 * (((p[0] * p[0] + p[1] * p[1]).sqrt() - 8.8) / 2.2).clamp(0.0, 1.0);
        (z - top + 0.35 * n1.at(p) + 0.16 * n2.at(p)) * 0.68
    };
    f.add(Func(heap, v(-r_b, -r_b, hh - 0.7), v(r_b, r_b, hh + 7.6)), 0.15);
    let ground = |x: f64, y: f64| {
        let z = 5.6 * (-((x - 0.2) / 5.6).powi(2) - ((y - 0.6) / 4.6).powi(2)).exp()
            + 1.2 * (-((x - 0.2) / 8.5).powi(2) - ((y - 3.6) / 5.5).powi(2)).exp();
        vv(v(x, y, z.max(0.2)))
    };
    let slope = |x: f64, y: f64| {
        let e = 0.6;
        let gx = (ground(x + e, y)[2] - ground(x - e, y)[2]) / (2.0 * e);
        let gy = (ground(x, y + e)[2] - ground(x, y - e)[2]) / (2.0 * e);
        v(-gx, -gy, 1.0).unit()
    };
    for V3([x, y, r]) in
        [v(-4.6, -9.6, 0.8), v(1.2, -10.4, 0.7), v(9.6, -4.4, 0.8), v(-10.4, 1.5, 0.75), v(4.8, 9.6, 0.9), v(-3.2, 10.3, 0.8)]
    {
        f.add(Displace(Sphere(vv(v(x, y, 0.35)), r), |p: V3| 0.22 * n2.at(p), 0.25), 0.15);
    }
    // the swarm on the ground: x, y, heading (degrees, 0 = toward the viewer, + = to its left), size, side, bare
    for (x, y, a, s, side, bare, ring) in [
        (-0.4_f64, -5.3_f64, 4.0_f64, 1.05_f64, 1.0_f64, false, true),
        (-5.0, -3.4, -48.0, 0.95, -1.0, false, false),
        (4.9, -2.8, 62.0, 0.97, 1.0, true, false),
        (-6.0, 2.2, -97.0, 0.9, 1.0, false, false),
        (1.0, 7.9, 98.0, 0.9, -1.0, false, false),
        (-0.4, -0.9, -84.0, 1.0, -1.0, false, false),
    ] {
        let a = a.to_radians();
        hand(cfg, &mut f, &place(ground(x, y), v(a.sin(), -a.cos(), 0.0), slope(x, y), s), &mut rng, "crawl", side, bare, ring);
    }
    // climbing the stone: position in the stone's frame, heading there, face
    for (p, h, n, s, side, bare) in [
        (v(2.7, -ht, 7.4), v(0.22, 0.0, 1.0), v(0.0, -1.0, 0.0), 0.95, -1.0, false),
        (v(-hw, 0.0, 8.6), v(0.0, 0.0, 1.0), v(-1.0, 0.0, 0.0), 0.92, 1.0, true),
        (v(2.0, ht, 7.8), v(0.3, 0.0, 1.0), v(0.0, 1.0, 0.0), 0.98, 1.0, false),
    ] {
        hand(cfg, &mut f, &place(ss.p(p), ss.r * h, ss.r * n, s), &mut rng, "crawl", side, bare, false);
    }
    // on the crown, reared up on its stump
    let top = ss.p(v(-0.3, 0.0, sh + hw));
    let h = v(-0.12, -0.1, 1.0).unit();
    hand(cfg, &mut f, &place(top + h * 3.5, h, v(0.1, 1.0, 0.1), 1.12), &mut rng, "claw", 1.0, false, false);
    // grave robber's shovel, with a hand shinning up it
    let (a, b) = (vv(v(7.7, 4.0, -0.3)), vv(v(8.5, 5.2, 19.0)));
    let d = (b - a).unit();
    f.add(Tube::new(&[a, b], &[cfg.r_feature(0.62), cfg.r_feature(0.62)], false), 0.05);
    let side = d.cross(v(0.3, 1.0, 0.0)).unit();
    f.add(Tube::new(&[b - side * 1.7, b + side * 1.7], &[0.62, 0.62], false), 0.15);
    let bb = Local { c: a, r: M3([side, d.cross(side).unit(), d]), s: 1.0 };
    f.add(bb.cuboid(v(0.0, 0.0, 1.6), v(1.9, 0.6, 1.9), 0.35, M3::ID), 0.1);
    f.add(bb.cone(v(0.0, 0.0, 3.0), v(0.0, 0.0, 5.0), 0.95, 0.7), 0.3);
    // grip frame: haft along local x, so x = the shaft and the wrist hangs out behind
    let y = (v(-0.3, -1.0, -0.45) - d * v(-0.3, -1.0, -0.45).dot(d)).unit();
    let rr = M3([d, y, d.cross(y)]);
    let q = a + d * 12.2;
    hand(cfg, &mut f, &Local { c: q - rr * v(0.0, -2.05, -1.25) * 0.95, r: rr, s: 0.95 }, &mut rng, "grip", 1.0, false, false);
    // fist breaking out of the ground with a dagger
    let w = vv(v(4.2, -8.3, 0.3));
    let y = -v(0.1, -0.12, 1.0).unit(); // knuckles up
    let x = v(-0.85, -0.45, 0.3);
    let x = (x - y * x.dot(y)).unit();
    let rr = M3([x, y, x.cross(y)]);
    let gg = Local { c: w - rr * v(0.0, 3.0, 0.0), r: rr, s: 1.0 };
    hand(cfg, &mut f, &gg, &mut rng, "grip", 1.0, false, false);
    let c = |t: f64, u: f64, vvv: f64| gg.p(v(t, -2.05 + u, -1.25 + vvv));
    f.add(Tube::new(&[c(-2.7, 0.0, 0.0), c(2.4, 0.0, 0.0)], &[0.62, 0.62], false), 0.04);
    f.add(Sphere(c(-2.8, 0.0, 0.0), 0.85), 0.05);
    f.add(Tube::new(&[c(2.45, -1.5, 0.0), c(2.45, 1.5, 0.0)], &[0.48, 0.48], false), 0.05);
    f.add(Ellipsoid(c(2.4, 0.0, 0.0), v(6.4, 1.15, cfg.pick(0.58, 0.66)), rr), 0.03); // leaf-shaped blade
    for k in 0..7 {
        // earth thrown up round the wrist
        let t = k as f64 * 0.9;
        f.add(Displace(Sphere(w + v(1.6 * t.cos(), 1.6 * t.sin(), -0.2), 0.75), |p: V3| 0.2 * n2.at(p), 0.25), 0.2);
    }
    // dropped purse with spilt coins
    let p = vv(v(-8.2, 6.2, 0.9));
    f.add(Displace(Ellipsoid(p, v(1.7, 1.5, 1.25), M3::ID), |p: V3| 0.12 * n1.at(p), 0.15), 0.1);
    f.add(Tube::new(&[p + v(0.9, 0.6, 0.4), p + v(1.9, 1.3, 0.3)], &[0.6, 1.0], false), 0.2);
    for V3([x, y, t]) in [v(-5.2, 8.2, 8.0), v(-6.3, 9.0, -10.0), v(-4.6, 9.3, 14.0)] {
        let cc = Local { c: vv(v(x, y, 0.45)), r: rot(t, t * 0.6, 0.0), s: 1.0 };
        f.add(cc.ell(v(0.0, 0.0, 0.0), v(0.85, 0.85, 0.42), M3::ID), 0.03);
    }
    if fdm {
        f.map(|_, d| d - 0.1);
    }
    // trim to the base
    f.floor(hh - 0.6);
    f.map(|p, d| if p[2] < hh + 0.4 { d.max(p[0].hypot(p[1]) - (r_top - 0.15)) } else { d });
    f.within(r_b - 0.05);
    f.fill_voids();
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(largest(base.union(&f.to_solid()?)), &[])
}
