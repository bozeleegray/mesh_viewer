//! Giant Owl, Large, 50 mm base: the great, silent hunting owl of old forests, wise enough to speak
//! Sylvan and to choose its own friends. It crouches on a broken, dead tree stump over the giant rat it
//! has just taken, mantling: both wings spread wide and swept down and forward like a cloak, so the
//! outer primaries touch the forest floor on either side. Its round head is turned toward the viewer.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::modulo;
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::parts::Band;
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Sphere, Tube, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const SCALE: f64 = 1.85;
/// Mantling wing: arm bones raised and swept out and forward, secondaries hanging from the forearm,
/// primaries fanned from the hand down to the ground, two rows of coverts over the arm.
fn wing(cfg: &Cfg, f: &mut Field, sx: f64, sh: V3, ground: f64) -> V3 {
    let el = sh + v(sx * 2.2, 0.3, 1.3);
    let wr = sh + v(sx * 4.5, -0.9, 0.0);
    let hd = sh + v(sx * 5.7, -2.0, -3.0);
    let hh = cfg.pick(0.17, 0.3);
    f.add(Cone(sh, el, 0.7, 0.52), 0.35);
    f.add(Cone(el, wr, 0.52, 0.4), 0.2);
    f.add(Cone(wr, hd, 0.4, 0.3), 0.15);
    let span = (hd - sh).unit();
    // wing surface normal: the wing is cupped forward around the prey, so it faces mostly -Y (inside) / +Y
    for i in 0..7 {
        // secondaries along the forearm
        let t = i as f64 / 6.0;
        let root = el + (wr - el) * t;
        let d = v(sx * (0.1 + 0.25 * t), -0.25 - 0.2 * t, -1.0).unit();
        let ll = 3.9 + 0.7 * t;
        let nrm = d.cross(span).unit() * sx;
        f.add(Band::new(root + d * ll * 0.5 + nrm * 0.05 * i as f64, nrm, ll * 0.5, 0.78, hh, Some(d)), 0.06);
    }
    for i in 0..3 {
        // tertials by the body
        let root = sh + (el - sh) * (0.3 + 0.3 * i as f64);
        let d = v(sx * 0.15, 0.1, -1.0).unit();
        let nrm = d.cross(span).unit() * sx;
        f.add(Band::new(root + d * 1.6, nrm, 1.7, 0.6, hh, Some(d)), 0.2);
    }
    for i in 0..10 {
        // primaries fanned to the ground
        let t = i as f64 / 9.0;
        let root = hd + (wr - hd) * t * 0.9;
        // fan from forward (outermost) round to the back; a broad, rounded owl wingtip, not a spike
        let d = v(sx * (0.55 - 0.3 * t), -1.0 + 1.5 * t, -1.0 + 0.15 * t).unit();
        let reach = (root[2] - (ground - 0.25)) / (-d[2]).max(0.3);
        // the longest primaries (2nd to 5th from the outside) reach the floor; the outermost is a little
        // shorter and the inner ones step back up, so the tip of the wing is rounded and the trailing edge stepped
        let ll = if 1 <= i && i <= 4 { reach } else { reach.min(if i == 0 { 5.4 } else { 6.2 - 1.5 * t }) };
        let nrm = d.cross(span).unit() * sx;
        let w = 0.82 + 0.22 * t; // inner primaries are broader
        f.add(Band::new(root + d * ll * 0.5 - nrm * 0.07 * i as f64, nrm, ll * 0.5, w, hh, Some(d)), 0.08);
        f.add(Cone(root, root + d * ll * 0.85, cfg.r_feature(0.15), cfg.r_feature(0.09)), 0.04); // rachis, stiffens the vane
    }
    for (a, b, off, w) in [(sh, el, 0.9, 1.2), (el, wr, 1.0, 1.15), (wr, hd, 0.8, 1.0), (sh, el, 1.9, 0.9), (el, wr, 2.0, 0.9)] {
        // coverts
        let d = v(sx * 0.15, -0.3, -1.0).unit();
        let nrm = d.cross(span).unit() * sx;
        let m = (a + b) / 2.0 + d * off;
        f.add(Band::new(m, nrm, (b - a).len() * 0.6, w, hh + 0.1, Some((b - a).unit())), 0.25);
    }
    hd
}

/// Feathered leg to the ankle, four toes with long hooked talons.
fn foot(cfg: &Cfg, f: &mut Field, knee: V3, ankle: V3, toes: &[(V3, f64)]) {
    f.add(Ellipsoid((knee + ankle) * 0.5, v(0.85, 0.8, (knee - ankle).len() * 0.6), M3::ID), 0.45);
    f.add(Sphere(ankle, 0.55), 0.25);
    for (end, sink) in toes.iter().copied() {
        let end = end;
        let mid = (ankle + end) * 0.5 + v(0.0, 0.0, 0.25);
        f.add(Tube::new(&[ankle, mid, end], &[0.36, 0.3, 0.26], false), 0.1);
        let d = (end - ankle).unit();
        let c1 = end + d * 0.35 + v(0.0, 0.0, -0.1);
        let c2 = c1 + d * 0.15 + v(0.0, 0.0, -sink);
        f.add(Tube::new(&[end, c1, c2], &[0.24, cfg.r_feature(0.18), cfg.r_feature(0.1)], false), 0.04); // talon hooks down
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1937;
    let (_, hh, _) = base_dims(25.0);
    let (_, h50, r_top50) = base_dims(50.0);
    let h = cfg.vox(0.06);
    let mut rng = Rng::new(seed);
    let zz = |z: f64| hh + z;
    let lim = r_top50 / SCALE;
    let mut f = Field::new(v(-lim, -lim, hh - 0.5), v(lim, lim, zz(17.5)), h);
    let sn = Noise3::new(0.8, seed);
    let bn = Noise3::new(1.6, seed + 1);
    // stump
    let sc = [0.0, 0.7];
    let cr = zz(5.0); // top of the break
    let bark = |p: V3| {
        let a = (p[1] - sc[1]).atan2(p[0] - sc[0]);
        0.13 * (a * 8.0 + 1.6 * bn.at(p) + 0.15 * p[2]).sin().abs() - 0.06 + 0.05 * sn.at(p)
    };
    f.add(Displace(Cone(v(sc[0], sc[1], hh - 0.5), v(sc[0], sc[1], cr - 0.3), 2.75, 2.35), bark, 0.2), 0.0);
    for j in 0..6 {
        // spreading roots
        let a = 2.0 * PI * j as f64 / 6.0 + 0.4;
        let dr = v(a.cos(), a.sin(), 0.0);
        let p0 = v(sc[0], sc[1], zz(1.6)) + dr * 2.0;
        let p1 = v(sc[0], sc[1], zz(0.2)) + dr * (3.6 + 0.5 * (j % 2) as f64);
        f.add(Displace(Cone(p0, p1, 0.85, 0.35), bark, 0.2), 0.6);
    }
    f.sub(Ellipsoid(v(sc[0] + 0.2, sc[1] + 0.3, cr + 0.2), v(1.3, 1.1, 0.7), M3::ID), 0.3); // rotten hollow in the break
    for [x, y, zt, r] in [[-1.6, 2.2, 2.2, 0.55], [-0.5, 2.7, 3.0, 0.5], [0.9, 2.6, 2.4, 0.5], [1.9, 1.8, 1.5, 0.45]] {
        let b = v(sc[0] + x, sc[1] + y - 0.5, cr - 0.8);
        f.add(Cone(b, b + v(x * 0.25, 0.35, zt), r * 0.8, cfg.r_feature(0.1)), 0.15); // splintered spikes at the back
    }
    let stub0 = v(sc[0] - 2.2, sc[1] + 0.6, zz(3.2));
    f.add(Displace(Cone(stub0, stub0 + v(-1.7, 0.5, 0.9), 0.65, 0.42), bark, 0.2), 0.35); // snapped branch
    for [x, y, z, s] in [[2.3, -0.4, zz(2.3), 1.0], [2.0, 0.6, zz(3.2), 0.75]] {
        let a = (y - sc[1]).atan2(x - sc[0]);
        // bracket fungi
        f.add(Ellipsoid(v(x, y, z), v(1.0 * s, 0.75 * s, cfg.fdm_min(0.26, 0.6) * s + 0.1), rot(0.0, 0.0, a.to_degrees())), 0.15);
    }
    // prey: a giant rat across the front of the stump
    let rc = v(0.3, -1.85, cr + 0.3);
    f.add(Ellipsoid(rc, v(1.75, 0.9, 0.68), rot(0.0, 8.0, -10.0)), 0.3);
    let rh0 = rc + v(-1.3, -0.35, 0.0);
    let rh1 = rh0 + v(-1.1, -0.55, -0.55);
    f.add(Cone(rh0, rh1, 0.55, cfg.r_feature(0.2)), 0.25); // head hanging over the edge
    for e in [v(0.0, 0.32, 0.28), v(0.05, -0.32, 0.22)] {
        f.add(Ellipsoid(rh0 + v(-0.25, 0.0, 0.0) + e, v(0.12 + cfg.pick(0.0, 0.1), 0.26, 0.26), M3::ID), 0.05); // ears
    }
    let rt = spline(
        &[
            rc + v(1.45, 0.2, 0.0),
            rc + v(2.2, 0.0, -0.2),
            v(2.55, -0.9, cr - 1.0),
            v(2.35, -1.2, cr - 2.6),
            v(2.75, -1.0, zz(0.9)),
        ],
        8,
    );
    // tail down the bark
    f.add(Tube::new(&rt, &linspace(cfg.pick(0.3, 0.38), cfg.pick(0.2, 0.34), rt.len()).collect::<Vec<_>>(), false), 0.06);
    // owl body
    let bc = v(0.0, 0.9, cr + 3.3);
    f.add(Ellipsoid(bc, v(2.15, 1.95, 2.7), rot(-18.0, 0.0, 0.0)), 0.0);
    f.add(Ellipsoid(bc + v(0.0, -0.9, 0.8), v(1.85, 1.3, 1.7), M3::ID), 0.7); // deep breast
    f.add(Ellipsoid(bc + v(0.0, 0.6, 1.9), v(2.2, 1.6, 1.1), M3::ID), 0.8); // hunched shoulders
    // head, turned to its right
    let turn = rot(0.0, 0.0, -28.0);
    let hc = bc + v(0.0, -0.6, 3.25);
    let ll = |x: f64, y: f64, z: f64| hc + turn * v(x, y, z);
    f.add(Ellipsoid(hc, v(1.8, 1.55, 1.5), turn), 0.7);
    for sx in [-1.0, 1.0] {
        f.sub(Ellipsoid(ll(sx * 0.68, -1.6, 0.05), v(0.78, 0.45, 0.85), turn), 0.3); // facial disc: a bowl round each eye
    }
    for sx in [-1.0, 1.0] {
        // ruff framing the disc: one soft rim
        let rim = linspace(90.0_f64.to_radians(), (-128.0_f64).to_radians(), 14)
            .map(|a| ll(sx * 1.42 * a.cos(), -1.05 + 0.25 * a.cos().abs(), 0.05 + 1.12 * a.sin()))
            .collect::<Vec<_>>();
        f.add(Tube::new(&spline(&rim, 4), &vec![0.26; spline(&rim, 4).len()], false), 0.2);
    }
    let mut disc = Vec::new();
    for sx in [-1.0, 1.0] {
        // radiating disc feathers round each eye
        for j in 0..14 {
            let a = 2.0 * PI * j as f64 / 14.0;
            let c0 = ll(sx * 0.68 + 0.5 * a.cos(), -1.55, 0.05 + 0.55 * a.sin());
            let c1 = ll(sx * 0.68 + 0.82 * a.cos(), -1.3, 0.05 + 0.85 * a.sin());
            disc.push(Cone(c0, c1, cfg.r_feature(0.07), cfg.r_feature(0.05)));
        }
    }
    for c in disc {
        f.add(c, 0.05);
    }
    f.add(Ellipsoid(ll(0.0, -1.45, 0.25), v(0.26, 0.3, 0.7), turn), 0.2); // ridge between the eyes
    for sx in [-1.0, 1.0] {
        f.add(Sphere(ll(sx * 0.66, -1.28, 0.12), 0.43), 0.04); // eye
        f.sub(Sphere(ll(sx * 0.66, -1.78, 0.12), 0.2), 0.03); // sunken pupil
        // brow, raised to the outer corner
        f.add(Ellipsoid(ll(sx * 0.66, -1.3, 0.56), v(0.55, 0.38, 0.16), turn * rot(-10.0, -sx * 14.0, 0.0)), 0.08);
        for j in 0..3 {
            // ear tuft: three flat feathers, fanned
            let b = ll(sx * (0.75 + 0.2 * j as f64), -0.5 + 0.28 * j as f64, 0.95);
            let tip = ll(sx * (1.45 + 0.1 * j as f64), -0.25 + 0.4 * j as f64, 2.25 - 0.32 * j as f64);
            let ax = (tip - b).unit();
            let nrm = ax.cross(turn * v(1.0, 0.0, 0.0)).unit();
            let lt = (tip - b).len();
            f.add(Band::new((b + tip) * 0.5, nrm, lt * 0.55, 0.3 - 0.04 * j as f64, cfg.pick(0.14, 0.3), Some(ax)), 0.15);
        }
    }
    f.add(Cone(ll(0.0, -1.55, -0.2), ll(0.0, -1.95, -0.45), 0.3, 0.18), 0.08); // beak
    f.add(Cone(ll(0.0, -1.95, -0.45), ll(0.0, -1.85, -0.9), 0.18, cfg.r_feature(0.1)), 0.05); // hooked tip
    // legs and talons
    for sx in [-1.0, 1.0] {
        let ank = v(sx * 0.95, -0.55, cr + 1.1);
        let knee = bc + v(sx * 1.0, -0.4, -1.4);
        let toes = vec![
            (ank + v(sx * 0.25, -1.3, -0.1), 0.45),
            (ank + v(-sx * 0.35, -1.25, -0.05), 0.45),
            (ank + v(sx * 1.05, -0.4, -0.45), 0.35),
            (ank + v(-sx * 0.1, 1.05, -0.6), 0.3),
        ];
        foot(cfg, &mut f, knee, ank, &toes);
    }
    // wings, mantling down to the ground
    for sx in [-1.0, 1.0] {
        wing(cfg, &mut f, sx, bc + v(sx * 1.7, 0.4, 1.7), hh);
    }
    // short tail pressed over the back of the stump
    let t0 = bc + v(0.0, 2.0, -1.7);
    f.add(Ellipsoid(t0 + v(0.0, -0.4, 0.2), v(1.2, 1.0, 0.9), M3::ID), 0.5);
    for j in 0..7 {
        let a = (-36.0 + 12.0 * j as f64).to_radians();
        let d = v(a.sin() * 0.7, 0.9, -0.8).unit();
        let ll = 2.0 - 0.3 * (j as f64 - 3.0).abs() / 3.0;
        f.add(
            Ellipsoid(
                t0 + d * ll * 0.55,
                v(0.42, ll * 0.55, cfg.pick(0.2, 0.32)),
                rot(-(-d[2]).atan2(d[0].hypot(d[1])).to_degrees(), 0.0, -d[0].atan2(d[1]).to_degrees()),
            ),
            0.08,
        );
    }
    // feather textures
    // overlapping feather-tip scallops, finer than before and only on the body, the arm coverts and the
    // back; the flight feathers keep their smooth vanes with a faint lengthwise grain
    f.ripple(0.2, |p| {
        let [xb, yb, zb] = p.0;
        let vv = zb * 4.2 + yb * 0.8;
        let row = vv.floor();
        let u = xb * 4.2 + 0.5 * modulo(row, 2.0);
        let sd = ((u - u.floor() - 0.5).powi(2) + (vv - row - 0.3).powi(2)).sqrt().clamp(0.0, 0.6);
        let owl = zb > cr + 0.9 && (xb - hc[0]).hypot(yb - hc[1]) < 9.0;
        // body, head, and the arm with its coverts
        let body = xb.abs() < 2.6 || zb > cr + 4.3;
        let breast = owl && yb < bc[1] - 0.6 && xb.abs() < 2.0 && zb < hc[2] - 1.3;
        let head = ((xb - hc[0]).powi(2) + (yb - hc[1]).powi(2) + (zb - hc[2]).powi(2)) < 2.4_f64.powi(2);
        // breast: soft, broken bars over a fine scallop, not continuous rings round the body
        let brk = (0.5 + sn.at(v(xb * 2.5, yb * 2.5, zb * 2.5))).clamp(0.0, 1.0);
        let bars = 0.022 * (zb * 9.0 + 2.2 * sn.at(v(xb * 1.5, yb, zb)) + 0.8 * xb).sin().abs() * brk + 0.05 * sd.powi(2);
        let vane = 0.012 * ((xb + yb) * 14.0 + 3.0 * sn.at(p)).sin();
        let tex = if breast {
            bars
        } else {
            if head {
                0.03 * sn.at(v(xb * 3.0, yb * 3.0, zb * 3.0))
            } else if body {
                0.08 * sd.powi(2) + 0.02 * sn.at(p)
            } else {
                vane
            }
        };
        if owl { tex } else { 0.0 }
    });
    let head_top = (hc[2] + 2.2 - hh) * SCALE;
    // clip, mesh, scale onto the 50 mm base
    f.floor(hh - 0.5);
    f.within(lim - 0.2);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let m = f.to_solid()?;
    let m = largest(m);
    let m = m.translate(0.0, 0.0, -hh).scale(SCALE, SCALE, SCALE).translate(0.0, 0.0, h50);
    // ground: fallen leaves and pebbles
    let mut gops = Vec::new();
    for _ in 0..14 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(5.0, lim - 1.4));
        let c = v(r * a.cos(), r * a.sin(), hh + 0.28);
        let yaw = rng.uniform(0.0, 180.0);
        let ln = rng.uniform(0.75, 1.05);
        let th = cfg.pick(0.16, 0.3);
        gops.push(add(Ellipsoid(c, v(ln, ln * 0.55, th + 0.1), rot(rng.uniform(-8.0, 8.0), rng.uniform(-8.0, 8.0), yaw)), 0.05));
        gops.push(sub(Ellipsoid(c + v(0.0, 0.0, th + 0.1), v(ln * 0.85, 0.05, 0.06), rot(0.0, 0.0, yaw)), 0.02)); // midrib
    }
    for (x, y, r) in [(8.6, 3.0, 0.6), (-4.0, -9.4, 0.5), (-9.0, 4.6, 0.55), (5.6, -8.8, 0.45)] {
        gops.push(add(Ellipsoid(v(x, y, hh + 0.2), v(r, r * 0.85, r * 0.6), rot(0.0, 0.0, x * 13.0)), 0.2));
    }
    let mut gf = Field::new(v(-lim, -lim, hh - 0.5), v(lim, lim, hh + 1.4), h);
    gf.apply_ops(&gops);
    gf.floor(hh - 0.45);
    gf.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let ground = gf.to_solid()?.translate(0.0, 0.0, -hh).scale(SCALE, SCALE, SCALE).translate(0.0, 0.0, h50);
    let base = textured_base(50.0, Style::Earth, seed, cfg)?;
    figure(base.union(&m).union(&ground), &[("head_top", head_top)])
}
