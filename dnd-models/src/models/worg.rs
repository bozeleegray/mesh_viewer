//! Worg (new monster), Large, 50 mm base. An evil, intelligent wolf of goblin war-bands, built on the
//! Dire Wolf realism kit (`dire_wolf.py`: stout canine legs, compact paws, the heavy broad-skulled
//! snarling head, directional lock fur) but posed and dressed differently: stalking, all four paws
//! planted, the left fore paw stepping out ahead, the head carried low and thrust forward below the
//! line of the back with the jaws open in a snarl. A worg reads as more intelligent and malevolent
//! than the dire wolf: a heavy overhanging brow that narrows the eyes, frown furrows between them and
//! deep wrinkling across the muzzle.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::monster::num::FieldExt;
use crate::kits::monster::pelt::{fur_pass, Pelt};
use crate::kits::monster::{bugbear, canine, dire_wolf, wolf};
use crate::kits::biped;
use crate::kits::parts;
use crate::kits::place::frame;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Op, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 50.0;

/// Closed elliptical band of cones around axis through c (rx along the frame's first axis).
fn ring_ops(c: V3, axis: V3, rx: f64, ry: f64, r: f64, n: usize, k: f64) -> (Vec<Op>, Vec<V3>, [V3; 2]) {
    let M3([u, vv, _]) = frame(axis.unit(), UP);
    let pts = linspace(0.0, 2.0 * PI, n + 1).map(|a| c + u * (rx * a.cos()) + vv * (ry * a.sin())).collect::<Vec<_>>();
    (pts.windows(2).map(|w| add(Cone(w[0], w[1], r, r), k)).collect(), pts[..n].to_vec(), [u, vv])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 47;
    let dd_ = DIAM;
    let (_, top_, _) = base_dims(dd_);
    let h = cfg.vox(0.14);
    let g = top_ + 0.2;
    let sh = 1.85;
    let sl = 2.3;
    let shl = 2.25;
    let sp_ = 2.05;
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    // ---- torso: level back, deep chest, a lean tucked-up loin (a hungrier animal than the dire wolf)
    ops.push(add(Ellipsoid(v(0.0, -2.5, g + 19.2), v(5.0, 7.6, 6.6), rot(-6.0, 0.0, 0.0)), 0.0));
    ops.push(add(Ellipsoid(v(0.0, -6.4, g + 15.8), v(3.5, 3.9, 4.2), M3::ID), 1.8)); // brisket
    ops.push(add(Ellipsoid(v(0.0, -9.0, g + 18.2), v(3.1, 2.5, 3.0), M3::ID), 1.4)); // point of the chest
    ops.push(add(Ellipsoid(v(0.0, -5.0, g + 24.8), v(3.4, 4.8, 2.5), M3::ID), 1.6)); // withers
    ops.push(add(Ellipsoid(v(0.0, 3.6, g + 19.8), v(3.8, 4.2, 4.0), rot(18.0, 0.0, 0.0)), 1.8)); // tuck
    ops.push(add(Ellipsoid(v(0.0, 6.8, g + 21.0), v(3.2, 4.6, 3.0), rot(-4.0, 0.0, 0.0)), 1.8)); // loin
    ops.push(add(Ellipsoid(v(0.0, 11.4, g + 20.2), v(3.7, 4.2, 3.7), rot(-10.0, 0.0, 0.0)), 1.8)); // croup
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(v(sx * 3.7, -5.6, g + 20.8), v(2.3, 3.9, 5.0), rot(-22.0, 0.0, 0.0)), 1.4)); // shoulder blades
        ops.push(add(Ellipsoid(v(sx * 2.9, 10.4, g + 17.0), v(2.2, 4.6, 5.0), rot(22.0, 0.0, 0.0)), 1.8));
        // thighs
    }
    // ---- neck reaching forward and down; the head carried low
    let (n0, n1) = (v(0.0, -7.4, g + 22.2), v(0.2, -11.6, g + 22.8));
    ops.push(add(Cone(n0, n1, 4.4, 3.6), 1.4));
    ops.push(add(Ellipsoid(v(0.0, -9.8, g + 22.6), v(5.4, 4.6, 5.0), rot(-8.0, 0.0, 0.0)), 1.6)); // ruff mass
    ops.push(add(Ellipsoid(v(0.0, -10.4, g + 18.4), v(3.6, 2.8, 3.4), M3::ID), 1.6)); // chest bib

    // ---- legs: all four planted, the left fore stepping out ahead
    // right and left fore, left and right hind
    let legs = [
        [v(-3.7, -7.6, g + 18.0), v(-3.8, -7.4, g + 12.2), v(-3.6, -8.4, g + 4.2), v(-3.6, -9.6, g + 1.7)],
        [v(3.7, -7.6, g + 18.0), v(3.9, -9.0, g + 12.3), v(3.8, -12.2, g + 4.3), v(3.8, -13.5, g + 1.7)],
        [v(3.2, 11.8, g + 18.6), v(3.7, 7.6, g + 12.2), v(3.5, 14.6, g + 6.6), v(3.4, 14.0, g + 1.6)],
        [v(-3.2, 11.8, g + 18.6), v(-3.7, 8.6, g + 12.0), v(-3.5, 16.2, g + 6.5), v(-3.4, 15.6, g + 1.6)],
    ];
    for j in &legs[..2] {
        ops.extend(dire_wolf::foreleg_ops(cfg, j, sl));
    }
    for j in &legs[2..] {
        ops.extend(dire_wolf::hindleg_ops(cfg, j, shl));
    }
    let paws = [
        (v(-3.6, -10.2, g - 0.12), true, -1.0),
        (v(3.8, -14.1, g - 0.12), true, 1.0),
        (v(3.4, 13.4, g - 0.12), false, 1.0),
        (v(-3.4, 15.0, g - 0.12), false, -1.0),
    ];
    for (c, front, side) in paws {
        let [b, d] = wolf::paw_ops(cfg, c, v(0.0, -1.0, 0.0), v(0.0, 0.0, 1.0), sp_, front, side, false);
        ops.extend(b);
        det.extend(d);
    }
    // ---- tail: held out low and stiff behind, the tip curling down (threat, not fear)
    let tail = vec![v(0.0, 13.2, g + 22.0), v(0.2, 16.8, g + 21.0), v(0.5, 18.6, g + 18.0), v(0.6, 19.0, g + 14.6)];
    ops.extend(parts::bezier_tube_ops(tail[0], v(0.1, 15.0, g + 21.8), tail[1], 1.5, 2.1, 8, 1.0));
    ops.extend(parts::bezier_tube_ops(tail[1], v(0.4, 18.2, g + 20.2), tail[2], 2.3, 2.5, 7, 0.5));
    ops.extend(parts::bezier_tube_ops(tail[2], v(0.6, 19.1, g + 16.4), tail[3], 2.5, cfg.r_haft(0.85), 7, 0.5));
    // ---- head: low, thrust forward and turned a little to its left, snarling
    let hc = v(0.5, -14.2, g + 22.6);
    let h_r = rot(-2.0, 0.0, 9.0);
    let (hb, hd, info) = dire_wolf::head_ops(cfg, hc, h_r, sh, 1.08, 1.1, 34.0);
    ops.extend(hb);
    det.extend(hd);
    let mut f = Field::from_ops(&ops, h, 3.0);
    // ---- fur
    let lf = legs.iter().map(|j| (dire_wolf::lerp(j[1], j[2], 0.5), j[3], 1.9)).collect::<Vec<_>>();
    let uf = legs.iter().map(|j| (j[0], dire_wolf::lerp(j[1], j[2], 0.4), 2.5)).collect::<Vec<_>>();
    let regions = vec![
        Pelt::sharp_locks(&[(info.muzzle0, info.muzzle1, 2.0)], h_r * v(0.0, 1.0, 0.3), 0.34, 0.55, 0.05, seed),
        Pelt::sharp_locks(&[(hc, info.skull, 3.0), (info.brow, info.muzzle0, 1.9)], h_r * v(0.0, 1.0, 0.2), 0.42, 0.8, 0.1, seed + 1),
        Pelt::sharp_locks(&[(n0, n1, 5.4)], v(0.0, 0.9, -0.4), 0.85, 2.5, 0.4, seed + 2),
        Pelt::sharp_locks(&[(v(0.0, -10.4, g + 21.0), v(0.0, -10.0, g + 16.2), 3.4)], v(0.0, 0.25, -0.97), 0.8, 2.2, 0.36, seed + 3),
        Pelt::sharp_locks(
            &[-1.0, 1.0]
                .into_iter()
                .map(|sx| (hc + h_r * (v(sx * 1.45, 0.3, -0.9) * sh), hc + h_r * (v(sx * 1.55, 1.3, -1.05) * sh), 1.7))
                .collect::<Vec<_>>(),
            h_r * v(0.0, 1.0, -0.3).unit(),
            0.7,
            1.9,
            0.32,
            seed + 10,
        ),
        Pelt::sharp_locks(
            &[
                legs[..2].iter().map(|j| (dire_wolf::lerp(j[1], j[2], 0.05), dire_wolf::lerp(j[1], j[2], 0.55), 1.5)).collect::<Vec<_>>(),
                [-1.0, 1.0].into_iter().map(|sx| (v(sx * 2.9, 13.6, g + 17.8), v(sx * 3.4, 10.6, g + 12.0), 1.9)).collect::<Vec<_>>(),
            ]
            .concat(),
            v(0.0, 0.25, -1.0),
            0.7,
            2.0,
            0.3,
            seed + 11,
        ),
        Pelt::sharp_locks(&uf, v(0.0, 0.3, -1.0), 0.6, 1.4, 0.2, seed + 5),
        Pelt::sharp_locks(&lf, v(0.0, 0.15, -1.0), 0.38, 0.65, 0.06, seed + 6),
        Pelt::sharp_locks(&[(tail[0], tail[1], 2.8), (tail[1], tail[3], 2.8)], v(0.05, 0.6, -0.8), 0.85, 2.4, 0.4, seed + 8),
    ]; // neck ruff; bib; cheek ruff; feathering and breeches
    let body_fur = Pelt::sharp_locks(&[], v(0.0, 0.95, -0.3), 0.7, 1.6, 0.22, seed + 9);
    let quiet = vec![(info.muzzle1, info.nose, 1.4), (info.jaw0, info.jaw1, 1.4), (info.muzzle0, info.muzzle1, 0.9)];
    fur_pass(&mut f, &regions, &body_fur, &quiet, 1.3);
    f.apply_each(&det);
    canine::surface_details(&mut f, &info);
    // malevolent face: a heavy brow ridge overhanging each eye (narrowing it), frown furrows between
    // the brows, and deeper transverse wrinkles across the top of the muzzle
    for [o, d] in info.eyes.iter().copied() {
        let Some(pt) = f.surface_point(o, d, 40.0) else {
            continue;
        };
        let upv = h_r * v(0.0, 0.0, 1.0);
        let fwd = h_r * v(0.0, -1.0, 0.0);
        let dn = d.unit();
        let rb = M3([upv.cross(dn).unit(), dn, upv]);
        f.add(Ellipsoid(pt + upv * 0.38 * sh - dn * 0.12 + fwd * 0.05, v(0.7, 0.38, 0.26) * sh, rb), 0.4);
    }
    let brow_c = dire_wolf::lerp(info.brow, hc, 0.25);
    for sx in [-0.28, 0.28] {
        canine::surface_groove(&mut f, brow_c, h_r * v(sx, -0.6, 1.0).unit(), h_r * v(sx * 1.3, 0.4, 1.0).unit(), 0.12 * sh, 0.06, 6, 0.0);
    }
    for t in [0.2, 0.42, 0.64] {
        let c_ = dire_wolf::lerp(info.muzzle0, info.muzzle1, t);
        canine::surface_groove(&mut f, c_, h_r * v(-1.0, 0.1, 0.75).unit(), h_r * v(1.0, 0.1, 0.75).unit(), 0.1 * sh, 0.06, 9, 0.0);
    }
    // tail brush: long locks parted by V grooves running down the tail, twisting toward the tip
    let tp = parts::polyline(&tail.iter().copied().collect::<Vec<_>>());
    let n_grooves = if cfg.fdm { 6 } else { 8 };
    for j in 0..n_grooves {
        let a0 = 2.0 * PI * j as f64 / n_grooves as f64;
        let mut pts = Vec::new();
        for uu in linspace(0.2, 0.96, 15) {
            let c_ = tp(uu);
            let tg = (tp((uu + 0.04).min(1.0)) - tp((uu - 0.04).max(0.0))).unit();
            let M3([u1, v1, _]) = frame(tg, UP);
            let a = a0 + 0.5 * uu + 0.25 * (7.0 * uu + j as f64).sin();
            let dv = u1 * a.cos() + v1 * a.sin();
            let hit = bugbear::first_hit(&mut f, c_, dv, 5.0);
            if let Some(hit) = hit {
                pts.push(hit + dv * 0.07);
            }
        }
        for (q0, q1) in pts.windows(2).map(|w| (w[0], w[1])) {
            f.sub(Cone(q0, q1, cfg.pick(0.2, 0.22), cfg.pick(0.2, 0.22)), 0.1);
        }
    }
    // an old spear wound: a puckered groove across the right haunch
    canine::surface_groove(&mut f, v(0.0, 10.0, g + 19.0), v(-1.0, -0.3, 0.6), v(-1.0, 0.4, -0.3), 0.3, 0.12, 9, 0.0);
    // ---- saddle pad: a hide layer draped over the withers and down the flanks. It is an offset of
    // the smoothed body surface (so the fur does not show through it) inside a mask: between the
    // front and back edges (y), and above the side edges (z).
    let (py0, py1, pz) = (-7.0, 2.2, g + 17.6);
    let mut sm = Field { d: f.d.clone(), ..f };
    sm.blur(2.5);
    f.zip(&sm, |p, d, sm| {
        let yy = p[1];
        let zz = p[2];
        let xx = p[0];
        let region = (py0 - yy).max(yy - py1).max(pz - zz + 0.25 * xx.abs());
        let pad_d = (sm - cfg.pick(0.75, 0.9)).max(region);
        d.min(pad_d)
    });
    // rolled hem round the edge, and stitch holes just inside it
    let mut hem = Vec::new();
    let hem_hit = |f: &Field, y: f64, th: f64| {
        let dv = v(th.sin(), 0.0, th.cos());
        (bugbear::first_hit(f, v(0.0, y, g + 19.5), dv, 10.0), dv)
    };
    let ths = linspace(-100.0, 100.0, 17).map(|a| a.to_radians()).collect::<Vec<_>>();
    for th in ths.iter().copied() {
        // front edge, over the withers
        hem.push(hem_hit(&f, py0 + 0.25, th));
    }
    for y in linspace(py0 + 0.9, py1 - 0.9, 7) {
        // left side edge
        hem.push(hem_hit(&f, y, ths[ths.len() - 1]));
    }
    for th in ths.iter().rev().copied() {
        // back edge
        hem.push(hem_hit(&f, py1 - 0.25, th));
    }
    for y in linspace(py1 - 0.9, py0 + 0.9, 7) {
        // right side edge
        hem.push(hem_hit(&f, y, ths[0]));
    }
    let hem = hem.into_iter().filter_map(|(q, dv)| q.map(|q| (q, dv))).collect::<Vec<_>>();
    for ((p0, d0), (p1, d1)) in hem.iter().copied().zip(hem.iter().copied().cycle().skip(1)) {
        if (p1 - p0).len() < 3.0 {
            f.add(Cone(p0 - d0 * 0.1, p1 - d1 * 0.1, cfg.pick(0.48, 0.6), cfg.pick(0.48, 0.6)), 0.15);
        }
    }
    for ((pt, dv), (q, _)) in hem.iter().step_by(2).copied().zip(hem[1..].iter().step_by(2).copied()) {
        let c_ = (pt + q) * 0.5;
        let inward = (v(0.0, -2.4, g + 26.0) - c_).unit();
        let hit = f.surface_point(c_ + inward * 1.0 - dv * 1.5, dv, 4.0);
        if let Some(hit) = hit {
            f.sub(Sphere(hit, cfg.pick(0.2, 0.3)), 0.04);
        }
    }
    for (yy_, rr, kk) in [(-6.0, v(2.6, 1.0, 1.0), 0.5), (1.3, v(3.0, 1.0, 1.25), 0.5)] {
        // pommel roll, cantle
        let top = bugbear::first_hit(&mut f, v(0.0, yy_, g + 20.0), v(0.0, 0.0, 1.0), 14.0);
        if let Some(top) = top {
            f.add(Ellipsoid(top + v(0.0, 0.0, 0.2), rr, rot(if yy_ > 0.0 { -15.0 } else { 0.0 }, 0.0, 0.0)), kk);
        }
    }
    // rope stirrup loops hanging from the side hems, behind the elbows
    for sx in [-1.0, 1.0] {
        let (pt, _) = hem_hit(&f, -2.6, if sx > 0.0 { ths[ths.len() - 1] } else { ths[0] });
        let Some(pt) = pt else {
            continue;
        };
        let c_ = pt + v(sx * 0.7, 0.0, -1.45);
        let ring =
            linspace(PI / 2.0, 5.0 * PI / 2.0, 21).map(|t| c_ + v(sx * 0.4 * t.sin(), 1.0 * t.cos(), 1.3 * t.sin())).collect::<Vec<_>>();
        for (q0, q1) in ring.windows(2).map(|w| (w[0], w[1])) {
            f.add(Cone(q0, q1, cfg.pick(0.4, 0.55), cfg.pick(0.4, 0.55)), 0.06);
        }
    }
    // ---- raised hackles: clumped locks standing up and sweeping back along the spine, rising out
    // of the neck ruff at the nape, tallest over the shoulders, lying flatter toward the loin
    let mut rng = Rng::new(seed);
    for (i, y) in linspace(-13.2, 5.5, 16).enumerate() {
        if -7.8 < y && y < 2.9 {
            continue; // under the saddle pad
        }
        for sx in (if i % 2 != 0 { &[-0.75, 0.0, 0.75][..] } else { &[-0.4, 0.4][..] }).iter().copied() {
            let o = v(sx, y, g + (if y < -7.0 { 22.0 } else { 19.0 })); // inside the neck / barrel
            let Some(top) = bugbear::first_hit(&mut f, o, v(0.0, 0.0, 1.0), 12.0) else {
                continue;
            };
            let w = (PI * ((y + 14.0) / 21.0).clamp(0.0, 1.0)).sin();
            let ln = 1.8 + 1.7 * w + rng.uniform(-0.3, 0.3);
            let lift = 1.15 - 0.4 * f64::from(y > 2.0);
            let mid = top + v(sx * 0.35, 0.3 * ln, lift * 0.55 * ln);
            let tip = mid + v(sx * 0.25, 0.5 * ln, lift * 0.2 * ln);
            let r0 = cfg.pick(0.85, 0.95);
            f.add(Cone(top - v(0.0, 0.0, 0.7), mid, r0, cfg.pick(0.42, 0.55)), 0.45); // a lock: broad root
            f.add(Cone(mid, tip, cfg.pick(0.42, 0.55), cfg.r_feature(0.15)), 0.15);
            // tapering to a point
        }
    }
    // girth strap round the barrel behind the elbows, with a ring under the chest
    let gc0 = v(0.0, -3.6, g + 19.6);
    let M3([gu, gv, _]) = frame(v(0.0, 1.0, 0.12).unit(), UP);
    let girth = biped::rays_points(
        &mut f,
        &(0..36).map(|i| 0.0 + (2.0 * PI - 0.0) * i as f64 / 36 as f64).map(|a| (gc0, gu * a.cos() + gv * a.sin())).collect::<Vec<_>>(),
        -0.1,
        12.0,
    );
    biped::strap(cfg, &mut f, &girth, 1.3, cfg.pick(0.55, 0.65), 0.08, true, 0, 0.28);
    let lo = girth.iter().map(|c| c.0).reduce(|a, b| if b[2] < a[2] { b } else { a }).unwrap();
    f.add(Cone(lo + v(0.0, -0.5, -0.4), lo + v(0.0, 0.5, -0.4), 0.9, 0.9), 0.1);
    f.sub(Cone(lo + v(0.0, -1.0, -0.4), lo + v(0.0, 1.0, -0.4), cfg.pick(0.4, 0.3), cfg.pick(0.4, 0.3)), 0.05);
    // ---- spiked collar round the neck: a broad riveted band and a ring of conical spikes
    let cc = dire_wolf::lerp(n0, n1, 0.55) + v(0.0, 0.0, 0.3);
    let axis = (n1 - n0).unit();
    let (band, bpts, _) = ring_ops(cc, axis, 4.9, 5.2, cfg.pick(0.75, 0.85), 32, 0.25);
    f.apply_each(&band);
    let (band2, _, _) = ring_ops(cc + axis * 0.9, axis, 4.8, 5.1, cfg.pick(0.7, 0.8), 32, 0.25);
    f.apply_each(&band2);
    for (j, pt) in bpts.iter().step_by(2).copied().enumerate() {
        let out = (pt - cc).unit();
        let base_pt = pt + axis * 0.45 + out * 0.5;
        if j % 2 == 0 {
            f.add(Cone(base_pt, base_pt + out * cfg.pick(2.2, 1.8), cfg.pick(0.6, 0.8), cfg.r_feature(0.15)), 0.1);
        } else {
            f.add(Sphere(base_pt, cfg.pick(0.42, 0.55)), 0.05); // rivet
        }
    }
    // buckle at the throat: a square frame with its tongue across, on the lowest point of the band
    let bp = bpts.iter().copied().reduce(|a, b| if b[2] < a[2] { b } else { a }).unwrap();
    let out = (bp - cc).unit();
    let bt = axis.cross(out).unit();
    let rb = M3([bt, axis, out]);
    let bc = bp + out * 0.75 + axis * 0.45;
    f.add(Cuboid(bc, v(1.05, 0.85, cfg.pick(0.3, 0.45)), 0.12, rb), 0.08);
    f.sub(Cuboid(bc + out * 0.35, v(0.6, 0.42, 0.6), 0.05, rb), 0.03);
    f.add(Cone(bc + axis * 0.6 + out * 0.15, bc - axis * 0.55 + out * 0.15, cfg.pick(0.22, 0.35), cfg.pick(0.22, 0.35)), 0.05); // tongue

    // ears last
    f.apply_each(&dire_wolf::ear_ops(cfg, hc, h_r, sh, 1.08));
    f.map(|p, d| d.max(top_ - 0.6 - p[2]));
    let top = f.surface_point(hc + v(0.0, 0.0, 1.0), v(0.0, 0.0, 1.0), 40.0);
    let head_top = top.map(|top| top[2] - top_); // -> info
    let m_body = f.to_solid()?;
    // ---- ground: rocks, a gnawed skull and a long bone
    let crag = |n: Noise3| move |p: V3| 0.55 * n.at(p) - 0.25 * n.at(v(p[0] * 1.8, p[1] * 1.8, p[2] * 1.8)).abs();
    let mut gops = Vec::new();
    for (x, y, rx, ry, rz) in [
        (-15.5, -4.0, 2.6, 2.2, 1.8),
        (14.5, -6.5, 2.2, 1.8, 1.5),
        (-11.0, 14.0, 2.4, 2.0, 1.6),
        (15.0, 10.5, 1.6, 1.4, 1.1),
        (5.5, 19.5, 1.3, 1.1, 0.9),
    ] {
        gops.push(add(
            Displace(
                Ellipsoid(v(x, y, top_ - 0.4), v(rx, ry, rz), M3::ID),
                crag(Noise3::new(1.5, (x * 7.0 + y).trunc().abs() as u64 + 3)),
                0.6,
            ),
            0.3,
        ));
    }
    gops.extend(parts::small_skull(cfg, v(-9.5, -15.5, top_ + 1.3), -35.0, 8.0, 12.0, 1.25, false, Some(seed)));
    gops.extend(parts::bone_ops(cfg, v(9.0, -16.0, top_ + 0.5), v(16.0, -9.5, top_ + 0.6), 0.6, 0.95));
    for i in 0..4 {
        // tooth marks on the bone
        let q = dire_wolf::lerp(v(9.0, -16.0, top_ + 0.5), v(16.0, -9.5, top_ + 0.6), 0.3 + 0.12 * i as f64);
        gops.push(sub(Cone(q + v(-0.4, 0.4, 0.9), q + v(0.4, -0.4, 0.9), 0.22, 0.22), 0.05));
    }
    // a goblin arrow snapped in two: the fletched half and the head half
    let (a0, a1) = (v(-17.0, 4.5, top_ + 0.45), v(-12.0, 7.5, top_ + 0.5));
    gops.push(add(Cone(a0, a1, cfg.r_haft(0.32), cfg.r_haft(0.32)), 0.05));
    let ad = (a1 - a0).unit();
    let an = ad.cross(v(0.0, 0.0, 1.0)).unit();
    for k in 0..3 {
        // fletching: three vanes as thick, tapering fins
        let vn = [an, -an, v(0.0, 0.0, 1.0)][k];
        let q0 = a0 + ad * 0.3 + vn * 0.35;
        gops.push(add(
            Cuboid(q0 + ad * 0.8 + vn * 0.25, v(if k < 2 { 0.25 } else { 0.25 }, 0.9, 0.3), 0.1, M3([ad.cross(vn), ad, vn])),
            0.05,
        ));
    }
    for j in 0..3 {
        // splintered break
        gops.push(add(Cone(a1, a1 + ad * 0.7 + an * (j as f64 - 1.0) * 0.15, cfg.pick(0.3, 0.5), cfg.r_feature(0.12)), 0.03));
    }
    let (b0, b1) = (v(-10.5, 12.5, top_ + 0.45), v(-7.6, 14.2, top_ + 0.45));
    gops.push(add(Cone(b0, b1, cfg.r_haft(0.32), cfg.r_haft(0.32)), 0.05));
    let bd = (b1 - b0).unit();
    gops.push(add(Cone(b1 - bd * 0.1, b1 + bd * 1.5, cfg.pick(0.75, 0.85), cfg.r_feature(0.12)), 0.05)); // leaf head

    // a torn harness strap with a buckle, lying in an S on the rocks
    let sp = linspace(0.0, 3.0, 8).map(|t| v(12.0 + 1.6 * t, 14.0 + 2.2 * (t * 1.4).sin(), top_ + 0.3)).collect::<Vec<_>>();
    for (q0, q1) in sp.windows(2).map(|w| (w[0], w[1])) {
        let dd = (q1 - q0).unit();
        let rs_ = M3([v(0.0, 0.0, 1.0).cross(dd), dd, v(0.0, 0.0, 1.0)]);
        gops.push(add(Cuboid((q0 + q1) * 0.5, v(0.75, (q1 - q0).len() / 2.0 + 0.25, cfg.pick(0.32, 0.5)), 0.1, rs_), 0.05));
    }
    for j in 0..3 {
        // torn end
        gops.push(add(
            Cone(
                sp[sp.len() - 1],
                sp[sp.len() - 1] + v(0.8 + 0.3 * j as f64, (j as f64 - 1.0) * 0.5, 0.0),
                cfg.pick(0.3, 0.5),
                cfg.r_feature(0.15),
            ),
            0.03,
        ));
    }
    let d0 = (sp[1] - sp[0]).unit();
    let rs_ = M3([v(0.0, 0.0, 1.0).cross(d0), d0, v(0.0, 0.0, 1.0)]);
    gops.push(add(Cuboid(sp[0] + v(0.0, 0.0, 0.2), v(1.05, 0.75, cfg.pick(0.3, 0.45)), 0.1, rs_), 0.05));
    gops.push(sub(Cuboid(sp[0] + v(0.0, 0.0, 0.6), v(0.6, 0.35, 0.5), 0.05, rs_), 0.02));
    let mut ground = Field::from_ops(&gops, cfg.vox(0.12), 0.8);
    ground.map(|p, d| d.max(top_ - 0.7 - p[2]));
    let base = textured_base(dd_, Style::Rocky, seed, cfg)?;
    let solid = base.union(&ground.to_solid()?).union(&m_body);
    Ok(Built { pieces: vec![("", solid)], info: head_top.map(|t| ("head_top", t)).into_iter().collect() })
}
