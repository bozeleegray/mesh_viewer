//! Cadejo, Large, 50 mm base: the night spirit of Central American and Mexican (Latin American) folklore, a
//! huge, shaggy black dog that wanders isolated roads at night. The black cadejo is described as a large
//! black dog with red eyes like embers that drags heavy chains; Costa Rican versions add goat legs and
//! jaguar teeth, and its footsteps sound like a goat's. Here it stalks along a lonely road, head low and
//! jaws parted, a heavy chain hanging from its neck and trailing behind it in the dust.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::kits::common::arclen;
use crate::kits::fur::{LockFur, fur_pass, surface_details};
use crate::kits::monster::chain_devil::Link;
use crate::kits::monster::dire_wolf::{foreleg_ops, hindleg_ops};
use crate::kits::{bones, wolf};
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Op, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Interlocked oval links (`chain_devil.Link`) along a polyline, each turned at right angles to the last.
fn chain(f: &mut Field, pts: &[V3], r: f64, hl: f64, wire: f64, k: f64, start: usize) {
    let pitch = 2.0 * (hl + r - wire) * 0.92;
    let at = arclen(pts);
    let total = at[at.len() - 1];
    let n = ((total / pitch) as usize).max(2);
    for i in 0..=n {
        let u = total * i as f64 / n as f64;
        let j = (at.partition_point(|&a| a <= u) - 1).min(pts.len() - 2);
        let t = (u - at[j]) / (at[j + 1] - at[j]).max(1e-9);
        let c = pts[j] + (pts[j + 1] - pts[j]) * t;
        let tg = (pts[j + 1] - pts[j]).unit();
        let mut side = if tg[2].abs() < 0.95 { tg.cross(UP).unit() } else { v(1.0, 0.0, 0.0) };
        if (i + start) % 2 == 1 {
            side = tg.cross(side);
        }
        f.add(Link::new(c, tg, side, r, hl, wire), k);
    }
}

/// Cloven goat hoof under the pastern end e (ground at g): body ops (the pastern) and detail ops (the
/// two claws, the cleft between them and the dewclaws behind).
fn hoof_ops(cfg: &Cfg, e: V3, g: f64, s: f64) -> [Vec<Op>; 2] {
    let (x, y) = (e[0], e[1]);
    let body = vec![add(Cone(e, v(x, y - 0.35 * s, g + 1.35 * s), 0.62 * s, 0.7 * s), 0.3)];
    // coronet
    let mut det = vec![add(Ellipsoid(v(x, y - 0.3 * s, g + 1.3 * s), v(1.0 * s, 0.95 * s, 0.32 * s), M3::ID), 0.25)];
    for cx in [-1.0, 1.0] {
        // claw
        det.push(add(
            Ellipsoid(v(x + cx * 0.5 * s, y - 0.7 * s, g + 0.7 * s), v(0.55 * s, 1.05 * s, 0.82 * s), rot(-18.0, 0.0, cx * 4.0)),
            0.12,
        ));
        // the toe of the claw
        det.push(add(
            Cone(
                v(x + cx * 0.45 * s, y - 0.9 * s, g + 0.65 * s),
                v(x + cx * 0.36 * s, y - 1.75 * s, g + 0.22 * s),
                0.48 * s,
                0.22 * s,
            ),
            0.12,
        ));
        // dewclaw
        det.push(add(
            Cone(
                v(x + cx * 0.42 * s, y + 0.55 * s, g + 1.6 * s),
                v(x + cx * 0.48 * s, y + 0.95 * s, g + 1.0 * s),
                0.26 * s,
                cfg.r_feature(0.14 * s),
            ),
            0.05,
        ));
    }
    det.push(sub(Cuboid(v(x, y - 1.25 * s, g + 0.6 * s), v(0.08 * s, 0.85 * s, 0.75 * s), 0.02, M3::ID), 0.04)); // cleft
    [body, det]
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1803;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.14);
    let g = hh + 0.2;
    let sh = 2.15; // head scale relative to the wolf kit
    let sl = 2.35; // forelegs
    let shl = 2.3; // hind legs
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    // torso (the Cù-sìth's), the back level and the forehand a little lowered for the stalk
    // ribcage deep brisket point of the chest withers last ribs loin croup tuck-up
    ops.push(add(Ellipsoid(v(0.0, -3.0, g + 19.2), v(4.7, 7.4, 6.4), rot(-3.0, 0.0, 0.0)), 0.0));
    ops.push(add(Ellipsoid(v(0.0, -6.4, g + 15.4), v(3.4, 3.8, 4.4), M3::ID), 1.8));
    ops.push(add(Ellipsoid(v(0.0, -9.2, g + 18.4), v(3.0, 2.5, 3.1), M3::ID), 1.4));
    ops.push(add(Ellipsoid(v(0.0, -5.0, g + 24.2), v(3.4, 4.4, 2.6), M3::ID), 1.6));
    ops.push(add(Ellipsoid(v(0.0, 3.4, g + 20.0), v(3.8, 4.0, 4.0), rot(12.0, 0.0, 0.0)), 1.8));
    ops.push(add(Ellipsoid(v(0.0, 7.0, g + 20.6), v(3.2, 4.4, 3.0), rot(-4.0, 0.0, 0.0)), 1.8));
    ops.push(add(Ellipsoid(v(0.0, 11.0, g + 19.8), v(3.7, 4.0, 3.7), rot(-12.0, 0.0, 0.0)), 1.8));
    ops.push(sub(Ellipsoid(v(0.0, 6.0, g + 13.0), v(6.5, 3.6, 3.6), rot(-14.0, 0.0, 0.0)), 1.4));
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(v(sx * 3.6, -5.2, g + 20.2), v(2.2, 3.7, 5.0), rot(-18.0, 0.0, 0.0)), 1.4)); // shoulder blades
        ops.push(add(Ellipsoid(v(sx * 2.9, 10.0, g + 16.6), v(2.3, 4.4, 4.8), rot(26.0, 0.0, 0.0)), 1.8)); // thighs
    }
    // neck: thrust forward and a little down, carrying the head low
    let (neck0, neck1) = (v(0.0, -7.8, g + 21.4), v(0.0, -11.4, g + 20.6));
    ops.push(add(Cone(neck0, neck1, 4.0, 3.3), 1.4));
    ops.push(add(Ellipsoid(v(0.0, -9.4, g + 22.6), v(4.6, 3.9, 4.6), rot(-10.0, 0.0, 0.0)), 1.6)); // ruff
    ops.push(add(Ellipsoid(v(0.0, -10.4, g + 18.6), v(3.3, 2.6, 3.4), M3::ID), 1.6)); // chest bib
    // legs (front: point of shoulder, elbow, carpus, pastern end; hind: hip, stifle, hock, pastern end)
    let legs = [
        [v(-3.6, -7.4, g + 17.6), v(-3.8, -6.6, g + 11.8), v(-3.9, -8.0, g + 4.4), v(-4.0, -8.8, g + 2.0)],
        [v(3.6, -7.4, g + 17.6), v(3.8, -7.6, g + 11.8), v(3.9, -10.0, g + 4.6), v(4.0, -11.0, g + 2.0)],
        [v(3.2, 11.2, g + 18.4), v(3.6, 6.4, g + 11.8), v(3.5, 13.4, g + 6.2), v(3.4, 13.0, g + 2.0)],
        [v(-3.2, 11.2, g + 18.4), v(-3.6, 7.0, g + 11.6), v(-3.5, 14.4, g + 6.0), v(-3.4, 14.2, g + 2.0)],
    ];
    for leg in &legs[..2] {
        ops.extend(foreleg_ops(cfg, leg, sl));
    }
    for leg in &legs[2..] {
        ops.extend(hindleg_ops(cfg, leg, shl));
    }
    for leg in &legs {
        let [hb, hd] = hoof_ops(cfg, leg[3], g, 1.3);
        ops.extend(hb);
        det.extend(hd);
    }
    // tail: thick and shaggy, hanging low behind
    let tail = vec![
        v(0.0, 13.8, g + 20.6),
        v(0.2, 16.4, g + 18.6),
        v(0.8, 17.8, g + 14.6),
        v(1.6, 17.8, g + 10.4),
        v(2.4, 16.6, g + 7.4),
    ];
    let ctrl = vec![v(0.0, 15.6, g + 20.4), v(0.5, 17.6, g + 16.8), v(1.2, 18.4, g + 12.4), v(2.1, 17.6, g + 8.6)];
    let rad = vec![2.0, 2.1, 1.9, 1.6, 1.25];
    for i in 0..4 {
        ops.extend(bones::bezier_tube(tail[i], ctrl[i], tail[i + 1], rad[i], rad[i + 1], 7, if i > 0 { 0.6 } else { 1.0 }));
    }
    // head: low and thrust forward, turned a little to its right, the jaws parted
    let hc = v(0.0, -12.6, g + 21.0);
    let h_r = rot(14.0, 0.0, -8.0);
    let jaw = 26.0;
    let (hb, hd, info) = wolf::head_ops(cfg, hc, h_r, sh, 0.9, 0.92, jaw, 0.16);
    ops.extend(hb);
    det.extend(hd);
    let mh = 0.92;
    let st = |q: V3| v(q[0], q[1] + 0.16 * (q[1] + 1.5).min(0.0), q[2]);
    let pp = |q: V3| hc + h_r * st(q) * sh;
    for sx in [-1.0, 1.0] {
        // long upper fangs: the jaguar teeth
        det.push(add(
            Cone(
                pp(v(sx * 0.5 * mh, -4.05, -0.8)),
                pp(v(sx * 0.46 * mh, -4.22, -2.05)),
                cfg.r_feature(0.32 * sh),
                cfg.tip(0.08 * sh),
            ),
            0.05 * sh,
        ));
    }
    let mut f = Field::from_ops(&ops, h, 2.6);
    // fur: thick and very long all over, directional locks graded by region
    let on = |leg: &[V3; 4], t: f64| leg[1] + (leg[2] - leg[1]) * t;
    let [rf, lf, lh, rh] = &legs;
    let lower = [(on(rf, 0.5), rf[3], 1.9), (on(lf, 0.5), lf[3], 1.9), (on(lh, 0.55), lh[3], 1.8), (on(rh, 0.55), rh[3], 1.8)];
    let upper = [(rf[0], on(rf, 0.4), 2.4), (lf[0], on(lf, 0.4), 2.4), (lh[1], on(lh, 0.45), 2.3), (rh[1], on(rh, 0.45), 2.3)];
    let both = |a: V3, b: V3, r: f64| [-1.0, 1.0].map(|sx| (v(sx * a[0], a[1], a[2]), v(sx * b[0], b[1], b[2]), r));
    let cheek = |q: V3| hc + h_r * (q * sh);
    let fa = cfg.pick(1.0, 0.8); // FDM: shallower lock tiers
    let fur = |caps: &[(V3, V3, f64)], flow: V3, width: f64, length: f64, amp: f64, n: u64| {
        LockFur::plain(caps, flow, width, length, amp * fa, seed + n)
    };
    let (muzzle0, muzzle1) = info.muzzle;
    let regions = [
        fur(&[(muzzle0, muzzle1, 1.9)], h_r * v(0.0, 1.0, 0.3), 0.34, 0.55, 0.05, 0), // muzzle: short
        fur(&[(hc, info.skull, 3.0), (info.brow, muzzle0, 1.9)], h_r * v(0.0, 1.0, 0.2), 0.42, 0.85, 0.1, 1),
        fur(&[(neck0, neck1, 5.4)], v(0.0, 0.75, -0.65), 0.9, 2.4, 0.42, 2), // shaggy ruff
        // chest bib
        fur(&[(v(0.0, -11.2, g + 20.4), v(0.0, -10.4, g + 15.8), 3.3)], v(0.0, 0.25, -0.97), 0.85, 2.3, 0.38, 3),
        // cheek tufts
        fur(
            &[-1.0, 1.0].map(|sx| (cheek(v(sx * 1.25, 0.3, -0.9)), cheek(v(sx * 1.35, 1.3, -1.05)), 1.7)),
            h_r * v(0.0, 1.0, -0.3).unit(),
            0.65,
            1.7,
            0.3,
            10,
        ),
        // feathering and breeches
        fur(
            &[
                &[(on(rf, 0.05), on(rf, 0.55), 1.5), (on(lf, 0.05), on(lf, 0.55), 1.5)],
                &both(v(2.9, 13.0, g + 17.0), v(3.4, 10.2, g + 11.0), 1.9)[..],
            ]
            .concat(),
            v(0.0, 0.25, -1.0),
            0.75,
            2.2,
            0.34,
            11,
        ),
        fur(&[(v(0.0, -5.0, g + 24.8), v(0.0, 9.0, g + 23.6), 3.4)], v(0.0, 0.6, -0.8), 0.82, 2.0, 0.32, 9), // shaggy saddle
        // flanks hang down
        fur(&both(v(4.2, -3.0, g + 18.6), v(3.6, 5.0, g + 19.0), 3.0), v(0.0, 0.3, -0.95), 0.8, 2.1, 0.34, 12),
        fur(&upper, v(0.0, 0.3, -1.0), 0.62, 1.5, 0.22, 5),
        fur(&lower, v(0.0, 0.15, -1.0), 0.4, 0.7, 0.07, 6),
        fur(&both(v(2.9, 10.0, g + 18.6), v(3.5, 7.8, g + 12.2), 3.2), v(0.0, 0.45, -0.9), 0.7, 1.7, 0.26, 7),
        // tail: locks hang down
        fur(&[(tail[0], tail[2], 2.8), (tail[2], tail[4], 2.4)], v(0.1, 0.2, -0.95), 0.75, 1.9, 0.32, 8),
    ];
    let body_fur = fur(&[], v(0.0, 0.9, -0.4), 0.76, 1.8, 0.26, 9);
    let mut quiet = vec![(muzzle1, info.nose, 1.4), (info.jaw.0, info.jaw.1, 1.6), (muzzle0, muzzle1, 0.9)];
    quiet.extend(legs.iter().map(|leg| (leg[3], v(leg[3][0], leg[3][1] - 1.2, g), 1.7))); // hooves stay smooth
    fur_pass(&mut f, &regions, &body_fur, &quiet, 1.3);
    f.apply_each(&det);
    surface_details(&mut f, &info);
    for (o, d) in info.eyes.iter().copied() {
        // domed eyes standing proud of the sockets: the embers
        if let Some(p) = f.surface_point(o, d, 40.0) {
            let n = d.unit();
            f.add(Sphere(p - n * 0.2 * sh, 0.4 * sh), 0.05);
        }
    }
    f.apply_each(&wolf::ear_ops(cfg, hc, h_r, sh));
    // the chain: a loop round the neck, sunk into the ruff, and a length hanging and trailing behind
    let wire = cfg.pick(0.42, 0.62);
    let (lr, lhl) = (wire + cfg.pick(0.42, 0.45), cfg.pick(0.75, 0.8));
    let nc = neck0 + (neck1 - neck0) * 0.5 + v(0.0, 0.0, 0.6);
    let na = (neck1 - neck0 + v(0.0, 0.0, 2.2)).unit();
    let mut u = na.cross(v(1.0, 0.0, 0.0)).unit();
    if u[2] > 0.0 {
        u = -u;
    }
    let vv = na.cross(u);
    let rr = 4.9;
    let loop_ = linspace(0.0, 2.0 * PI, 33).map(|a| nc + (u * a.cos() + vv * a.sin()) * rr).collect::<Vec<_>>();
    chain(&mut f, &loop_, lr, lhl, wire, 0.03, 0);
    let mut hang0 = nc + (u * 0.9_f64.cos() + vv * 0.9_f64.sin()) * rr;
    if hang0[0] < 0.0 {
        hang0 = nc + (u * (-0.9_f64).cos() + vv * (-0.9_f64).sin()) * rr;
    }
    let gz = g + wire * 0.55;
    let drop = vec![
        hang0,
        hang0 + v(1.3, -1.0, -4.0),
        v(6.3, -12.4, g + 9.0),
        v(6.8, -12.6, g + 4.0),
        v(7.0, -11.6, gz + 0.5),
        v(7.8, -8.6, gz),
        v(8.6, -1.0, gz),
        v(8.6, 6.0, gz),
        v(7.4, 12.6, gz),
        v(4.8, 18.0, gz),
    ];
    chain(&mut f, &drop, lr, lhl, wire, 0.03, 1);
    f.floor(hh - 0.6);
    let top = f.surface_point(hc, v(0.0, 0.0, 1.0), 40.0);
    let head_top = top.map(|top| top[2] - hh).ok_or("no surface at the head")?;
    let m_body = f.to_solid()?;
    // ground: the roadside cross on its cairn, and the dropped bottle
    let crag = |n: Noise3| move |p: V3| 0.5 * n.at(p) - 0.22 * n.at(v(p[0] * 1.8, p[1] * 1.8, p[2] * 1.8)).abs();
    let (cxx, cy) = (-16.2, 11.6);
    let c_r = rot(3.0, -5.0, 20.0); // leaning a little
    let cb = v(cxx, cy, hh);
    // upright crossbar the lashing plate
    let mut gops = vec![
        add(Cuboid(cb + c_r * v(0.0, 0.0, 6.6), v(0.75, 0.6, 6.6), 0.18, c_r), 0.05),
        add(Cuboid(cb + c_r * v(0.0, -0.05, 9.4), v(3.0, 0.55, 0.62), 0.16, c_r), 0.05),
        add(Cuboid(cb + c_r * v(0.0, -0.62, 9.4), v(0.85, 0.12, 0.85), 0.08, c_r), 0.05),
    ];
    for (i, V3([dx, dy, r])) in
        [v(-1.6, 0.4, 1.4), v(1.5, 0.2, 1.3), v(0.2, -1.5, 1.2), v(0.0, 1.6, 1.25), v(-0.3, 0.1, 1.1)].into_iter().enumerate()
    {
        let z = hh + (if i == 4 { 1.5 } else { 0.3 });
        gops.push(add(
            Displace(
                Ellipsoid(v(cxx + dx, cy + dy, z), v(r, r * 0.85, r * 0.75), M3::ID),
                crag(Noise3::new(1.6, seed + i as u64)),
                0.45,
            ),
            0.15,
        ));
    }
    let bc = v(-7.4, -16.0, hh + 0.6);
    let bd = v(0.85, -0.5, 0.0).unit();
    // body shoulder neck lip cork
    gops.push(add(Cone(bc - bd * 2.0, bc + bd * 1.0, 1.0, 1.0), 0.25));
    gops.push(add(Cone(bc + bd * 1.0, bc + bd * 2.1, 1.0, 0.42), 0.3));
    gops.push(add(Cone(bc + bd * 2.1, bc + bd * 3.3, 0.42, 0.42), 0.05));
    gops.push(add(Ring(bc + bd * 3.2, bd.unit(), 0.42, cfg.r_feature(0.14)), 0.03));
    gops.push(add(Cone(bc + bd * 3.3, bc + bd * 3.9, 0.34, 0.36), 0.03));
    for [x, y, ax, ay, az] in [[16.4_f64, 9.0, 1.6, 1.3, 1.0], [14.6, -14.4, 1.3, 1.1, 0.9], [-17.0, -8.0, 1.2, 1.0, 0.8]] {
        gops.push(add(
            Displace(
                Ellipsoid(v(x, y, hh - 0.3), v(ax, ay, az), M3::ID),
                crag(Noise3::new(1.5, ((x * 7.0 + y) as i64).unsigned_abs() + 3)),
                0.5,
            ),
            0.3,
        ));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.1), 0.8);
    ground.floor(hh - 0.7);
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    // cart ruts down the road and cloven goat prints behind the hound
    let mut cut = Vec::new();
    let rd = rot(0.0, 0.0, 20.0); // the road runs a little across the base
    for x in [-11.6, 11.6] {
        let half = ((r_top - 2.8).powi(2) - x * x).max(1.0).sqrt();
        cut.push(add(Cuboid(rd * v(x, 0.0, 0.0) + v(0.0, 0.0, hh + 0.1), v(0.95, half, 0.42), 0.38, rd), 0.15));
    }
    for V3([x, y, a]) in [v(-1.6, 20.0, 4.0), v(1.8, 17.4, -6.0), v(-2.2, 15.0, 2.0)] {
        for cx in [-1.0, 1.0] {
            let q = v(x, y, hh + 0.12) + rot(0.0, 0.0, a) * v(cx * 0.5, 0.0, 0.0);
            cut.push(add(Ellipsoid(q, v(0.42, 0.85, 0.32), rot(0.0, 0.0, a + cx * 6.0)), 0.05));
        }
    }
    let ruts = Field::from_ops(&cut, cfg.vox(0.08), 0.4);
    let out = base.difference(&ruts.to_solid()?).union(&ground.to_solid()?).union(&m_body);
    let out = largest(out);
    // drop any crumb that does not touch the figure or the base
    figure(out, &[("head_top", head_top)])
}
