//! Fenrir, Large, 50 mm base: the monstrous wolf of Norse mythology, son of Loki, bound by the gods with the
//! fetter Gleipnir, which the dwarves made from six impossible things, smooth and soft as a silken ribbon yet
//! unbreakable. When it was laid on him he bit off the hand of Tyr. He strains back against the fetter, a sword wedged upright
//! in his gaping jaws, hilt against the lower jaw and point against the palate, and the slaver running from his
//! mouth spreads into a stream across the ground (the river Ván).
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::monster::num::{arange, largest};
use crate::kits::monster::pelt::{fur_pass, seg_dist, Pelt};
use crate::kits::monster::{bugbear, canine, chain_devil, dire_wolf, wolf};
use crate::kits::biped;
use crate::kits::parts;
use crate::kits::place::frame;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;
const JAW: f64 = 56.0;

/// One flat segment of the fetter from a to b, its thickness along `normal`.
fn ribbon(f: &mut Field, a: V3, b: V3, normal: V3, width: f64, thick: f64, k: f64) {
    let (a, b) = (a, b);
    let l = (b - a).len();
    let t = (b - a) / l;
    let n = (normal - t * normal.dot(t)).unit();
    let m = M3([n.cross(t), n, t]);
    f.add(Cuboid((a + b) / 2.0, v(width / 2.0, thick / 2.0, l / 2.0 + 0.2), 0.2f64.min(thick * 0.4), m), k);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2071;
    let dd = DIAM;
    let (_, top_, r_top) = base_dims(dd);
    let h = cfg.vox(0.14);
    let g = top_ + 0.2;
    let (sh, sl_, shl, sp) = (1.85, 2.3, 2.25, 2.05);
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    // ---- torso: the weight thrown back, the croup low, the back rising steeply to the withers
    ops.push(add(Ellipsoid(v(0.0, -2.6, g + 17.6), v(5.0, 7.4, 6.4), rot(20.0, 0.0, 0.0)), 0.0)); // ribcage
    ops.push(add(Ellipsoid(v(0.0, -6.0, g + 15.8), v(3.5, 3.8, 4.4), M3::ID), 1.8)); // brisket
    ops.push(add(Ellipsoid(v(0.0, -7.8, g + 18.4), v(3.1, 2.6, 3.2), M3::ID), 1.4)); // point of the chest
    ops.push(add(Ellipsoid(v(0.0, -3.8, g + 22.6), v(3.4, 4.6, 2.5), rot(20.0, 0.0, 0.0)), 1.6)); // withers
    ops.push(add(Ellipsoid(v(0.0, 4.0, g + 15.8), v(3.7, 4.4, 4.0), rot(30.0, 0.0, 0.0)), 1.8)); // tuck
    ops.push(add(Ellipsoid(v(0.0, 9.4, g + 13.6), v(3.9, 4.4, 4.0), rot(20.0, 0.0, 0.0)), 1.8)); // croup
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(v(sx * 3.7, -4.8, g + 19.4), v(2.3, 3.7, 4.9), rot(-20.0, 0.0, 0.0)), 1.4)); // shoulder blades
        ops.push(add(Ellipsoid(v(sx * 3.3, 8.6, g + 11.6), v(2.3, 4.4, 4.6), rot(45.0, 0.0, 0.0)), 1.6));
        // thighs
    }
    // ---- neck raised, the head pulled forward and up against the collar
    let (n0, n1) = (v(0.0, -5.8, g + 20.6), v(0.0, -9.6, g + 26.6));
    ops.push(add(Cone(n0, n1, 4.3, 3.4), 1.4));
    ops.push(add(Ellipsoid(v(0.0, -7.2, g + 23.4), v(5.0, 4.0, 4.8), rot(-30.0, 0.0, 0.0)), 1.6)); // ruff mass
    ops.push(add(Ellipsoid(v(0.0, -8.0, g + 18.8), v(3.4, 2.5, 3.6), M3::ID), 1.6)); // chest bib

    // ---- legs: forelegs braced far out in front, hind legs folded under
    let mut legs: Vec<[V3; 4]> = Vec::new(); // right and left fore, left and right hind
    for sx in [-1.0, 1.0] {
        let dy = if sx > 0.0 { -0.8 } else { 0.0 };
        legs.push([
            v(sx * 3.7, -6.0, g + 17.0),
            v(sx * 3.9, -6.9 + dy * 0.3, g + 11.6),
            v(sx * 3.9, -12.4 + dy, g + 4.2),
            v(sx * 3.9, -13.9 + dy, g + 1.7),
        ]);
    }
    for sx in [1.0, -1.0] {
        let dy = if sx > 0.0 { 0.0 } else { 1.0 };
        legs.push([
            v(sx * 3.3, 10.0, g + 12.8),
            v(sx * 4.6, 4.2 + dy, g + 8.6),
            v(sx * 4.2, 13.8 + dy, g + 4.6),
            v(sx * 4.2, 11.6 + dy, g + 1.7),
        ]);
    }
    for j in &legs[..2] {
        ops.extend(dire_wolf::foreleg_ops(cfg, j, sl_));
    }
    for j in &legs[2..] {
        ops.extend(dire_wolf::hindleg_ops(cfg, j, shl));
    }
    for (i, jj) in legs.iter().enumerate() {
        let front = i < 2;
        let c = v(jj[3][0], jj[3][1] - 0.7, g - 0.12);
        let [b, d] = wolf::paw_ops(cfg, c, v(0.0, -1.0, 0.0), v(0.0, 0.0, 1.0), sp, front, jj[3][0].signum(), false);
        ops.extend(b);
        det.extend(d);
    }
    // ---- tail: low behind, the brush lying out along the ground
    let tail = vec![v(0.0, 11.6, g + 14.6), v(0.6, 16.0, g + 12.4), v(1.6, 18.0, g + 7.6), v(3.4, 19.4, g + 3.0)];
    ops.extend(parts::bezier_tube_ops(tail[0], v(0.2, 14.2, g + 14.8), tail[1], 1.5, 2.1, 8, 1.0));
    ops.extend(parts::bezier_tube_ops(tail[1], v(1.0, 18.0, g + 11.0), tail[2], 2.2, 2.4, 7, 0.5));
    ops.extend(parts::bezier_tube_ops(tail[2], v(2.2, 18.3, g + 4.0), tail[3], 2.4, cfg.r_haft(0.85), 7, 0.5));
    // ---- head: raised, nose lifted, jaws forced wide
    let hc = v(0.0, -11.2, g + 27.4);
    let h_r = rot(-13.0, 0.0, 0.0);
    let (hb, hd, info) = dire_wolf::head_ops(cfg, hc, h_r, sh, 1.08, 1.1, JAW);
    ops.extend(hb);
    det.extend(hd);
    let mut f = Field::from_ops(&ops, h, 3.0);
    // ---- fur
    let lf = legs.iter().map(|j| (dire_wolf::lerp(j[1], j[2], 0.5), j[3], 1.9)).collect::<Vec<_>>();
    let uf = legs.iter().map(|j| (j[0], dire_wolf::lerp(j[1], j[2], 0.4), 2.5)).collect::<Vec<_>>();
    let regions = vec![
        Pelt::sharp_locks(&[(info.muzzle0, info.muzzle1, 2.0)], h_r * v(0.0, 1.0, 0.3), 0.34, 0.55, 0.05, seed),
        Pelt::sharp_locks(&[(hc, info.skull, 3.0), (info.brow, info.muzzle0, 1.9)], h_r * v(0.0, 1.0, 0.2), 0.42, 0.8, 0.1, seed + 1),
        Pelt::sharp_locks(&[(n0, n1, 5.4)], v(0.0, 0.7, -0.7), 0.85, 2.6, 0.42, seed + 2),
        Pelt::sharp_locks(&[(v(0.0, -8.4, g + 21.0), v(0.0, -7.6, g + 15.8), 3.4)], v(0.0, 0.25, -0.97), 0.8, 2.2, 0.36, seed + 3),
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
        Pelt::sharp_locks(&uf, v(0.0, 0.3, -1.0), 0.6, 1.4, 0.2, seed + 5),
        Pelt::sharp_locks(&lf, v(0.0, 0.15, -1.0), 0.38, 0.65, 0.06, seed + 6),
        Pelt::sharp_locks(&[(tail[0], tail[1], 2.8), (tail[1], tail[3], 2.8)], v(0.2, 0.4, -0.9), 0.85, 2.4, 0.4, seed + 8),
    ]; // neck ruff; bib; cheek ruff
    let body_fur = Pelt::sharp_locks(&[], v(0.0, 0.85, -0.55), 0.7, 1.7, 0.24, seed + 9);
    let quiet = vec![(info.muzzle1, info.nose, 1.4), (info.jaw0, info.jaw1, 1.4), (info.muzzle0, info.muzzle1, 0.9)];
    fur_pass(&mut f, &regions, &body_fur, &quiet, 1.3);
    f.apply_each(&det);
    canine::surface_details(&mut f, &info);
    // raised hackles along the nape and shoulders
    let mut rng = Rng::new(seed);
    for (i, y) in linspace(-6.0, 4.0, 9).enumerate() {
        for sx in (if i % 2 != 0 { &[-0.75, 0.0, 0.75][..] } else { &[-0.4, 0.4][..] }).iter().copied() {
            let Some(top) = bugbear::first_hit(&mut f, v(sx, y, g + (if y < -2.0 { 21.0 } else { 17.0 })), v(0.0, 0.25, 1.0), 13.0) else {
                continue;
            };
            let ln = 2.6 - 0.12 * i as f64 + rng.uniform(-0.3, 0.3);
            let mid = top + v(sx * 0.3, 0.5 * ln, 0.35 * ln);
            let tip = mid + v(sx * 0.2, 0.55 * ln, 0.0);
            f.add(Cone(top - v(0.0, 0.0, 0.6), mid, 0.85, cfg.pick(0.42, 0.55)), 0.4);
            f.add(Cone(mid, tip, cfg.pick(0.42, 0.55), cfg.r_feature(0.15)), 0.15);
        }
    }
    f.apply_each(&dire_wolf::ear_ops(cfg, hc, h_r, sh, 1.08));
    // ---- Gleipnir: a collar ribbon behind the head
    let (tw, tt) = (1.6, cfg.pick(0.6, 1.0));
    let cc = dire_wolf::lerp(n0, n1, 0.36);
    let axis = (n1 - n0).unit();
    let M3([u, vv, _]) = frame(axis, UP);
    let collar = biped::rays_points(
        &mut f,
        &(0..44).map(|i| 0.0 + (2.0 * PI - 0.0) * i as f64 / 44 as f64).map(|a| (cc, u * a.cos() + vv * a.sin())).collect::<Vec<_>>(),
        0.15,
        11.0,
    );
    biped::strap(cfg, &mut f, &collar, tw, tt, 0.05, true, 0, 0.28);
    // ---- a loop round both forelegs just above the paws: a stadium hugging the two legs
    let zl = g + 4.6;
    let mut cen = Vec::new();
    for jj in &legs[..2] {
        let t = (jj[1][2] - zl) / (jj[1][2] - jj[2][2]);
        cen.push(jj[1] + (jj[2] - jj[1]) * t.min(1.0));
    }
    let rl = 1.75;
    let mut lp = Vec::new();
    for (k, a0, a1) in [(1, -90.0, 90.0), (0, 90.0, 270.0)] {
        for a in linspace(a0, a1, 9).map(|a| a.to_radians()) {
            lp.push(cen[k] + v(rl * a.cos(), rl * a.sin(), 0.0));
        }
    }
    for (pt, q) in lp.iter().copied().zip([(&lp[1..]).to_vec(), (&lp[..1]).to_vec()].concat().iter().copied()) {
        let d = q - pt;
        ribbon(&mut f, pt, q, v(d[1], -d[0], 0.0), tw, cfg.pick(0.6, 1.0), 0.05);
    }
    // ---- the sword gag: hilt on the lower jaw, point in the palate
    let pt = |q: V3| hc + h_r * q * sh;
    let lo_hit = bugbear::first_hit(&mut f, pt(v(0.0, -2.45, -1.9)), h_r * v(0.0, -0.15, -1.0).unit(), 1.0);
    let ja = info.jaw0;
    let jb = info.jaw1;
    let lower = dire_wolf::lerp(ja, jb, 0.8); // centre line of the lower jaw near its tip
    let foot = bugbear::first_hit(&mut f, lower, v(0.0, -0.35, 1.0), 6.0);
    let foot = foot.or(lo_hit).ok_or("no lower jaw for the sword gag")?;
    let mouth_mid = pt(v(0.0, -3.35, -1.9));
    let tip = first_hit_up(&mut f, mouth_mid, pt(v(0.0, -3.55, -0.5)));
    let ax = (tip - foot).unit();
    let foot = foot - ax * 0.15;
    let tip = tip + ax * 0.35;
    let l = (tip - foot).len();
    let mut side = ax.cross(v(0.0, 1.0, 0.0)).unit();
    if side[0] < 0.0 {
        side = -side;
    }
    let flat = side.cross(ax);
    let ms = M3([side, flat, ax]);
    let guard = foot + ax * 1.7f64.min(l * 0.34);
    f.add(Sphere(foot + ax * 0.3, cfg.pick(0.7, 0.8)), 0.08); // pommel
    f.add(Cone(foot + ax * 0.3, guard, cfg.pick(0.42, 0.55), cfg.pick(0.42, 0.55)), 0.05); // grip
    f.add(Cuboid(guard, v(cfg.pick(1.5, 1.6), cfg.pick(0.4, 0.55), cfg.pick(0.3, 0.5)), 0.15, ms), 0.04); // crossguard
    let bt = 0.3f64.max(cfg.r_feature(0.2));
    let end = tip - ax * 1.0;
    f.add(Cuboid((guard + end) / 2.0, v(cfg.pick(0.55, 0.65), bt, (end - guard).len() / 2.0), 0.15, ms), 0.03); // blade
    f.add(Cone(end - ax * 0.2, tip, cfg.pick(0.5, 0.6), cfg.r_feature(0.18)), 0.05); // point
    f.map(|p, d| d.max(top_ - 0.6 - p[2]));
    let top = f.surface_point(hc + v(0.0, 0.0, 1.0), v(0.0, 0.0, 1.0), 40.0);
    let head_top = top.map(|top| top[2] - top_); // -> info
    let m_body = f.to_solid()?;
    // ---- the fetter strand, slaver, stones and stream
    let slab_c = v(-8.6, -17.2, top_ + 0.5);
    let rs = rot(0.0, 0.0, -28.0);
    let boulder_c = v(-14.4, -12.6, top_ + 1.7);
    let hole = slab_c + v(0.0, 0.0, 1.0);
    let start = collar.iter().map(|c| c.0).reduce(|a, b| if b[0] < a[0] { b } else { a }).unwrap(); // rightmost point of the collar
    let (n1_, n2_) = (Arc::new(Noise3::new(1.6, seed + 3)), Arc::new(Noise3::new(1.5, seed + 4)));
    let mut gops = vec![
        add(Cuboid(slab_c, v(4.5, 3.0, 1.0), 0.45, rs), 0.0),
        sub(Cone(hole + v(0.0, 0.0, 2.0), hole - v(0.0, 0.0, 2.6), 1.15, 1.15), 0.15),
        add(
            Displace(
                Ellipsoid(boulder_c, v(3.0, 2.9, 3.4), rot(8.0, -10.0, 20.0)),
                {
                    let n1_ = n1_.clone();
                    let n2_ = n2_.clone();
                    move |p: V3| 0.55 * n1_.at(p) - 0.2 * n2_.at(v(p[0] * 1.8, p[1] * 1.8, p[2] * 1.8)).abs()
                },
                0.8,
            ),
            0.1,
        ),
    ];
    for (x, y, rx, ry, rz) in [
        (14.5, -6.0, 2.2, 1.9, 1.6),
        (-16.0, 6.0, 2.4, 2.0, 1.7),
        (13.0, 14.0, 2.0, 1.7, 1.4),
        (-11.0, 17.0, 1.5, 1.3, 1.0),
        (17.5, 3.0, 1.2, 1.1, 0.9),
    ] {
        let nn = Arc::new(Noise3::new(1.5, f64::trunc(x * 7.0 + y).abs() as u64 + 3));
        gops.push(add(
            Displace(
                Ellipsoid(v(x, y, top_ - 0.3), v(rx, ry, rz), M3::ID),
                {
                    let nn = nn.clone();
                    move |p: V3| 0.45 * nn.at(p)
                },
                0.6,
            ),
            0.2,
        ));
    }
    let mut gr = Field::from_ops(&gops, cfg.vox(0.12), 1.0);
    gr.map(|p, d| d.max(top_ - 0.7 - p[2]));
    let ground = gr.to_solid()?;
    // Gleipnir's strand, taut and sagging only slightly; near the slab it is the round cord Gelgja
    let enter = hole + v(0.0, 0.0, 1.6);
    let ctl = (start + enter) / 2.0 + v(-0.6, 0.0, -0.8);
    let path =
        linspace(0.0, 1.0, 13).map(|t| start * (1.0 - t).powi(2) + ctl * (2.0 * t * (1.0 - t)) + enter * (t * t)).collect::<Vec<_>>();
    let mut sf = Field::new(
        path.iter().copied().reduce(V3::min).unwrap().min(v(-17.0, -20.0, top_ - 0.7)) - V3::splat(2.0),
        path.iter().copied().reduce(V3::max).unwrap().max(v(-6.0, -10.0, top_ + 2.0)) + V3::splat(2.0),
        cfg.vox(0.12),
    );
    for (pt, q) in path.windows(2).map(|w| (w[0], w[1])) {
        ribbon(&mut sf, pt, q, v(-0.6, -0.8, 0.3), tw, tt, 0.05);
    }
    let rc = cfg.pick(0.45, 0.55);
    sf.add(Sphere(enter, rc + 0.25), 0.3);
    sf.add(Cone(enter, hole - v(0.0, 0.0, 1.2), rc + 0.1, rc + 0.1), 0.2); // down through the hole, fast in the rock
    let out = vec![
        hole + v(0.0, 0.0, -0.2),
        v(-10.4, -15.6, top_ + 1.9),
        v(-12.2, -14.2, top_ + 0.7),
        v(-14.6, -12.4, top_ + 0.6),
        v(-17.6, -10.4, top_ + 0.45),
        v(-19.2, -8.4, top_ + 0.3),
    ];
    for (pt, q) in out.windows(2).map(|w| (w[0], w[1])) {
        sf.add(Cone(pt, q, rc, rc), 0.1);
    }
    let strand = sf.to_solid()?;
    // slaver from the lower jaw to the ground
    let drip0 = dire_wolf::lerp(ja, jb, 0.93) + v(0.9, 0.0, -0.2);
    let land = v(2.0, drip0[1] - 0.6, top_ + 0.45);
    let (r0, r1) = (cfg.pick(0.5, 0.6), cfg.pick(0.35, 0.5));
    let mut drip = Vec::new(); // a slack, ropy string: it sways as it falls
    for t in linspace(0.0, 1.0, 25) {
        let sway = (2.5 * PI * t).sin() * (PI * t).sin();
        drip.push(dire_wolf::lerp(drip0, land, t) + v(0.7 * sway, -1.1 * (PI * t).sin(), 0.0));
    }
    let mut sl = drip
        .windows(2)
        .map(|w| (w[0], w[1]))
        .enumerate()
        .map(|(i, (a_, b_))| add(Cone(a_, b_, r0 + (r1 - r0) * i as f64 / 24.0, r0 + (r1 - r0) * (i as f64 + 1.0) / 24.0), 0.15))
        .collect::<Vec<_>>();
    sl.push(add(Sphere(drip0, 0.75), 0.4));
    sl.push(add(Ellipsoid(land, v(1.6, 1.6, 0.6), M3::ID), 0.6));
    sl.push(add(Ellipsoid(drip[17], v(0.55, 0.55, 0.85), M3::ID), 0.3)); // a drop running down it
    let slaver = Field::from_ops(&sl, cfg.vox(0.1), 0.6).to_solid()?;
    // the river Ván: a smooth, slightly raised stream meandering to the rim
    let way = [
        v(land[0], land[1], 0.0),
        v(3.8, -18.6, 0.0),
        v(8.0, -17.4, 0.0),
        v(10.0, -13.6, 0.0),
        v(9.4, -9.0, 0.0),
        v(12.0, -5.0, 0.0),
        v(15.8, -3.0, 0.0),
        v(17.4, 1.0, 0.0),
        v(18.6, 5.5, 0.0),
        v(22.0, 9.0, 0.0),
        v(26.0, 10.0, 0.0),
    ];
    let mut pts = Vec::new();
    for i in 0..way.len() - 1 {
        let [p0, p1, p2, p3] = [-1, 0, 1, 2].map(|j| way[(i as i32 + j).clamp(0, way.len() as i32 - 1) as usize]);
        for t in linspace(0.0, 1.0, 7).take(6) {
            pts.push(
                (p1 * 2.0 + (p2 - p0) * t + (p0 * 2.0 - p1 * 5.0 + p2 * 4.0 - p3) * t * t + (p1 * 3.0 - p0 - p2 * 3.0 + p3) * t.powi(3))
                    * 0.5,
            );
        }
    }
    let mut wf = Field::new(v(-2.0, -23.0, top_ - 0.8), v(24.5, 14.0, top_ + 1.2), cfg.vox(0.12));
    wf.map(|p, _| {
        let q = v(p[0], p[1], 0.0);
        let mut d2 = 1e9f64;
        for (i, w) in pts.windows(2).enumerate() {
            d2 = d2.min(seg_dist(q, w[0], w[1]) - (1.1 + 0.45 * (i as f64 / 25.0).min(1.0)));
        }
        let d2 = d2.max(q.len() - (r_top - 0.1));
        // smooth surface, rounded shoulders, a faint flow line down the middle
        let line = if (d2 + 0.65).abs() < 0.18 { 0.08 } else { 0.0 };
        let surf = top_ + 0.75 - 0.35 * (1.0 + d2 / 0.45).clamp(0.0, 1.0).powi(2) - line;
        d2.max(p[2] - surf).max(top_ - 0.6 - p[2])
    });
    let river = wf.to_solid()?;
    // Drómi (right, x < 0) and Læðingr (left, x > 0): heavy iron chains lying slack, each with a burst link
    let mut cf = Field::new(v(-r_top, -r_top, top_ - 0.8), v(r_top, r_top, top_ + 5.0), cfg.vox(0.11));
    let size = cfg.pick(2.0, 2.2);
    let wire = cfg.r_feature(0.2) * size;
    let zc = top_ + wire * 0.45; // bedded into the ground
    for (cpts, burst) in [
        ([[-9.0, -3.0], [-12.0, 2.0], [-11.5, 8.0], [-8.0, 13.0]], [-13.0, -6.5]),
        ([[8.0, 6.5], [10.0, 10.5], [9.5, 16.5], [7.5, 20.0]], [13.0, 8.0]),
    ] {
        let cp = cpts.iter().copied().map(|[x, y]| v(x, y, zc)).collect::<Vec<_>>();
        chain_devil::chain(cfg, &mut cf, &cp, size, 0.03);
        let b = v(burst[0], burst[1], zc);
        let lk = chain_devil::Link::new(
            b,
            (cp[0] - b).unit(),
            v(0.0, 0.0, 1.0),
            (wire + cfg.pick(0.22, 0.26)) * size,
            cfg.pick(0.42, 0.5) * size,
            wire,
        );
        let open = b + (cp[0] - b).unit() * (lk.hl + lk.r);
        cf.add(lk, 0.0);
        cf.sub(Sphere(open, 0.9 * size * 0.5), 0.05);
        // torn open toward the chain
    }
    cf.map(|p, d| d.max(top_ - 0.6 - p[2]));
    let chains = cf.to_solid()?;
    let base = textured_base(dd, Style::Rocky, seed, cfg)?;
    let mut out = base.union(&ground).union(&river).union(&strand).union(&slaver).union(&chains).union(&m_body);
    let parts = out.decompose();
    if parts.len() > 1 {
        // drop any crumb that does not touch the figure or the base
        out = largest(out);
    }
    let solid = out;
    Ok(Built { pieces: vec![("", solid)], info: head_top.map(|t| ("head_top", t)).into_iter().collect() })
}

/// The palate: the surface met going from inside the open mouth up toward the upper jaw.
fn first_hit_up(f: &Field, start: V3, goal: V3) -> V3 {
    let d = (goal - start).unit();
    let ts = arange(0.0, 7.0, f.h * 0.5).collect::<Vec<_>>();
    let vals = ts.iter().map(|&t| f.sample(start + d * t)).collect::<Vec<_>>();
    (1..ts.len()).find(|&i| vals[i - 1] > 0.0 && vals[i] <= 0.0).map_or(goal, |i| start + d * ts[i])
}
