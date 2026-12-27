//! Grendel, Large, 50 mm base: the man-eating monster of the Old English poem Beowulf, the Anglo-Saxon epic of
//! Britannic legend, a descendant of Cain who stalks out of the fens and misty moors by night to raid Heorot, the
//! mead-hall of King Hrothgar of the Danes, and carry off his thanes, until the hero Beowulf tears off his arm.
//! No blade can bite him; his hand ends in nails like steel, and from his eyes shines an unlovely light like
//! flame. He is shown inside the hall, lurching forward across the floorboards, one clawed hand reaching for
//! the next sleeper, the other dragging a mead bench he has wrenched aside by its end.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, v};
use crate::kits::common::flat_ellipse;
use crate::kits::pose::{Pose, Sides};
use crate::kits::{bones, claws, fiend, pose};
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Ring, Sphere, Tube, add};
use crate::{Built, Cfg, Result, figure};

const FLOOR: f64 = 0.7;
const BOARD: f64 = 3.3;
/// Seat axis a, seat normal n, side w and the seat's low end, solved so the low end's leg pair stands on
/// the floor at low_feet and the high end lies in the hand.
fn bench(low_feet: [f64; 2], hand: V3, hh: f64) -> [V3; 4] {
    let leg = 4.6;
    let g = v(low_feet[0], low_feet[1], hh + FLOOR);
    let mut lo = g + v(0.0, 0.0, leg);
    let mut axes = [V3::splat(0.0); 3];
    for _ in 0..8 {
        let a = (hand - lo).unit();
        let w = a.cross(v(0.0, 0.0, 1.0)).unit();
        let mut n = w.cross(a).unit();
        if n[2] < 0.0 {
            n = -n;
        }
        axes = [a, n, w];
        lo = g + n * (leg + 0.6) - a * 2.6; // the leg pair sits 2.6 mm in from the end
    }
    let [a, n, w] = axes;
    [a, n, w, lo]
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1017;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.15);
    let zz = |z: f64| hh + z;
    let gg = FLOOR;
    let mut rng = Rng::new(seed);
    let hand_r = v(-12.8, 3.2, zz(16.5)); // right fist on the bench end
    let pose = Pose {
        scale: 1.72,
        pelvis: v(0.0, 2.6, zz(22.0)),
        pelvis_rot: v(16.0, 0.0, 6.0),
        chest_rot: v(26.0, 0.0, -4.0),
        head_rot: v(-38.0, 0.0, 6.0),
        arm_mul: 1.22,
        leg_mul: 1.02,
        span_mul: 1.08,
        torso_mul: 1.05,
        head_scale: 0.98,
        ankle: Sides(v(-5.6, 12.5, zz(gg + 2.6)), v(5.2, -6.5, zz(gg + 2.6))),
        toe: Sides(v(-0.25, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        knee_pole: Sides(v(-0.3, -1.0, 0.0), v(0.35, -1.0, 0.0)),
        hand: Sides(hand_r, v(9.5, -16.0, zz(27.0))),
        elbow_pole: Sides(v(-0.8, 0.6, -0.1), v(1.0, 0.2, -0.5)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    ops.extend(pose::torso(&jt, 0.2, 1.08));
    let pp = |q: V3| jt.pelvis + jt.rp * (q * s);
    let pc = |q: V3| jt.chest + jt.rc * (q * s);
    ops.push(add(Ellipsoid(pc(v(0.0, 1.3, 1.6)), v(3.6, 2.0, 2.7) * s, jt.rc), 1.0 * s)); // hunched upper back
    ops.push(add(Ellipsoid(pc(v(0.0, -1.3, 0.2)), v(3.1, 1.3, 2.2) * s, jt.rc), 0.9 * s)); // deep chest
    for sx in [-1.0, 1.0] {
        ops.push(add(Sphere(jt.sh[sx] + jt.rc * v(0.0, 0.2, 0.3) * s, 1.75 * s), 0.8 * s)); // massive shoulders
        ops.extend(pose::arm(&jt, sx, 1.08, false));
        ops.extend(pose::leg(&jt, sx, 1.05));
        ops.push(add(Sphere(jt.elbow[sx], 1.0 * s), 0.3 * s));
        ops.push(add(Sphere(jt.knee[sx] + v(0.0, -0.35, 0.0) * s, 1.15 * s), 0.3 * s));
        fiend::troll_foot(cfg, &mut ops, jt.ankle[sx], jt.toe[sx], s * 0.95);
    }
    let (hb, hd) = pose::head(cfg, &jt, false, false, 1.2, false);
    let ppp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    // keep the kit's eye sockets; the face is rebuilt below
    det.extend(hd.into_iter().filter(|o| o.cut));
    let hs = jt.hs;
    let ee = |q: V3, r: V3| Ellipsoid(ppp(q), r * hs, jt.rh);
    let mut hops = Vec::new();
    // left hand reaching forward, fingers spread; right hand clenched round the bench end
    let wl = jt.wrist[1.0];
    claws::hand(cfg, &mut hops, wl, (jt.hand[1.0] - jt.elbow[1.0]).unit(), v(-0.3, -0.6, -0.75), s * 1.3, 24.0, 26.0, 1.35, 18.0);
    let wr = jt.wrist[-1.0];
    claws::hand(cfg, &mut hops, wr, (jt.hand[-1.0] - jt.elbow[-1.0]).unit(), v(1.0, -0.2, 0.1), s * 1.3, 8.0, 78.0, 1.2, 60.0);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(50.0)), h);
    f.apply_ops(&ops);
    f.apply_each(&det);
    f.apply_each(&hops);
    // the face: heavy brow, glowing domed eyes, broad flat nose, gaping fanged mouth, small flat ears
    f.add(ee(v(0.0, -1.9, 0.5), v(1.5, 0.45, 0.34)), 0.45); // overhanging brow
    for sx in [-1.0, 1.0] {
        f.sub(Sphere(ppp(v(sx * 0.62, -2.05, -0.05)), 0.46 * hs), 0.12); // deep sockets
        f.add(Sphere(ppp(v(sx * 0.62, -1.92, -0.08)), 0.36 * hs), 0.04); // big domed eyes: the flame light
        f.add(ee(v(sx * 0.62, -2.02, 0.2), v(0.44, 0.2, 0.12)), 0.06); // heavy upper lids
        f.add(ee(v(sx * 1.95, 0.2, -0.35), v(cfg.pick(0.32, 0.45), 0.5, 0.62)), 0.15); // small flat ears
        f.add(ee(v(sx * 0.95, -1.75, -0.85), v(0.55, 0.42, 0.42)), 0.2); // heavy cheeks
    }
    f.add(ee(v(0.0, -2.35, -0.55), v(0.62, 0.42, 0.55)), 0.2); // broad flat nose
    for sx in [-1.0, 1.0] {
        f.add(Sphere(ppp(v(sx * 0.48, -2.4, -0.9)), 0.3 * hs), 0.12); // flared nostril wings
        f.sub(Sphere(ppp(v(sx * 0.3, -2.62, -0.95)), 0.13 * hs), 0.04); // nostrils
    }
    f.add(ee(v(0.0, -1.0, -3.05), v(1.45, 1.2, 0.62)), 0.4); // heavy lower jaw, dropped open
    f.add(ee(v(0.0, -1.65, -2.15), v(1.35, 0.8, 0.85)), 0.35); // lips framing the gape
    f.sub(ee(v(0.0, -1.55, -2.2), v(1.0, 1.3, 0.62)), 0.12); // the gaping mouth
    f.sub(ee(v(0.0, -0.6, -2.1), v(0.62, 0.7, 0.38)), 0.1); // throat
    f.add(ee(v(0.0, -1.2, -2.72), v(0.58, 0.85, 0.16)), 0.12); // tongue
    for j in 0..6 {
        // uneven fangs, long ones at the corners
        let x = -0.8 + 0.32 * j as f64;
        let ln = if [0, 5].contains(&j) { 0.55 } else { 0.28 + 0.1 * (j * 7 % 3) as f64 / 2.0 };
        f.add(Cone(ppp(v(x, -2.07, -1.62)), ppp(v(x * 1.05, -2.14, -1.62 - ln)), cfg.r_feature(0.15 * hs), cfg.tip(0.08)), 0.03);
        f.add(
            Cone(ppp(v(x * 0.95, -1.97, -2.75)), ppp(v(x, -2.06, -2.75 + ln * 0.8)), cfg.r_feature(0.14 * hs), cfg.tip(0.08)),
            0.03,
        );
    }
    // sinew: forearm bellies, calves and quads, and a furrowed brow
    for sx in [-1.0, 1.0] {
        let (el, wrr) = (jt.elbow[sx], jt.wrist[sx]);
        let ax = (wrr - el).unit();
        let side = (ax.cross(v(0.0, 0.0, 1.0)) + V3::splat(1e-06)).unit();
        for vv in [side, -side] {
            if let Some(tp) = f.surface_point(el + (wrr - el) * 0.35, vv, 6.0) {
                f.add(Ellipsoid(tp - vv * 0.3 * s, v(0.5, 0.5, 1.7) * s, fiend::frame_to(ax, vv)), 0.35);
            }
        }
        let (kn, an) = (jt.knee[sx], jt.ankle[sx]);
        let ax = (an - kn).unit();
        let back = v(0.0, 1.0, 0.0) - ax * ax[1];
        let back = back.unit();
        let sd = ax.cross(back).unit();
        for vv in [sd, -sd] {
            if let Some(tp) = f.surface_point(kn + (an - kn) * 0.3, (back + vv * 0.6).unit(), 6.0) {
                f.add(Ellipsoid(tp - back * 0.35 * s, v(0.6, 0.55, 1.6) * s, fiend::frame_to(ax, back)), 0.35);
            }
        }
    }
    for j in 0..3 {
        let (a, b) = (ppp(v(-0.9, -2.15, 0.95 + 0.2 * j as f64)), ppp(v(0.9, -2.15, 0.95 + 0.2 * j as f64)));
        f.sub(Tube::new(&[a, ppp(v(0.0, -2.3, 0.88 + 0.2 * j as f64)), b], &vec![0.06 * hs; 3], false), 0.03);
    }
    // shaggy pelt: hanging matted locks over the shoulders, back, arms, hips and thighs
    let mut regions = Vec::new(); // (origin, direction spread centre, weight)
    for sx in [-1.0, 1.0] {
        regions.push((jt.sh[sx], v(sx * 0.6, 0.4, 0.6), 3.0));
        regions.push((jt.sh[sx] * 0.5 + jt.elbow[sx] * 0.5, v(sx * 1.0, 0.5, 0.0), 3.0));
        regions.push((jt.elbow[sx] * 0.55 + jt.wrist[sx] * 0.45, v(sx * 0.6, 0.6, 0.4), 2.0));
        regions.push((jt.hip[sx] * 0.6 + jt.knee[sx] * 0.4, v(sx * 0.9, 0.3, 0.0), 3.0));
        regions.push((jt.hip[sx], v(sx * 0.7, 0.4, 0.0), 2.0));
    }
    regions.push((pc(v(0.0, 0.6, 1.0)), v(0.0, 1.0, 0.3), 5.0));
    regions.push((pc(v(0.0, 0.4, -1.5)), v(0.0, 1.0, 0.0), 4.0));
    regions.push((pp(v(0.0, 0.4, 1.0)), v(0.0, 1.0, 0.0), 3.0));
    regions.push((pp(v(0.0, -0.5, 0.0)), v(0.0, -1.0, -0.2), 2.0));
    let all: f64 = regions.iter().map(|r| r.2).sum();
    let down = v(0.0, 0.0, -1.0);
    for _ in 0..240 {
        let mut left = rng.unit() * all;
        let pick = regions.iter().find(|r| {
            left -= r.2;
            left < 0.0
        });
        let &(o, dc, _) = pick.unwrap_or(&regions[regions.len() - 1]);
        let d = (dc.unit() + rng.normal3(0.0, 1.0) * 0.45).unit();
        let Some(tp) = f.surface_point(o, d, 8.0) else { continue };
        if tp[2] < zz(gg + 6.0) {
            continue;
        }
        let out = d.unit();
        let ln = rng.uniform(2.0, 4.2);
        let r0 = cfg.r_feature(rng.uniform(0.42, 0.6));
        let p0 = tp - out * 0.25;
        let p1 = p0 + out * 0.9 + down * 0.4;
        let p2 = p0 + out * 0.6 + down * ln + rng.normal3(0.0, 1.0) * 0.35;
        f.apply_ops(&bones::bezier_tube(p0, p1, p2, r0, cfg.r_feature(0.2), 6, 0.18));
    }
    // matted mane down the back of the skull and neck
    for j in 0..9 {
        let a = (-100.0 + 200.0 * j as f64 / 8.0 + rng.uniform(-8.0, 8.0)).to_radians();
        let q0 = ppp(v(1.6 * a.sin(), 0.7 + 1.1 * a.cos(), 1.4 - 0.4 * a.sin().abs()));
        let out = (jt.rh * v(0.6 * a.sin(), 1.0, 0.2)).unit();
        let ln = rng.uniform(4.0, 7.0);
        let q2 = q0
            + out * ln * 0.5
            + v(0.0, 0.0, -ln * 0.8)
            + (out.cross(v(0.0, 0.0, 1.0)) + V3::splat(1e-06)).unit() * rng.uniform(-1.0, 1.0);
        f.apply_ops(&bones::bezier_tube(q0, q0 + out * 1.6, q2, cfg.r_feature(0.7), cfg.r_feature(0.3), 8, 0.22));
    }
    // coarse hide texture in a thin band around the surface
    let n1 = Noise3::new(1.4, seed + 3);
    f.ripple(0.5, |p| 0.07 * n1.at(p));
    f.floor(hh + gg - 0.4);
    f.within(r_top - 0.3);
    let tp = f.surface_point(jt.head, jt.rh * v(0.0, 0.2, 1.0), 6.0);
    let head_top = tp.map(|tp| tp[2] - hh).ok_or("no surface at the head")?;
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);
    // Heorot's floor, the dragged bench, a shield, a sword, a spilled horn
    let mut gops = Vec::new();
    let nb = (2.0 * r_top / BOARD).ceil() as usize + 1;
    for i in 0..nb {
        let y = -r_top + (i as f64 + 0.5) * BOARD;
        let dz = rng.uniform(-0.08, 0.08);
        gops.push(add(
            Cuboid(v(0.0, y, hh + (gg + dz - 0.9) / 2.0), v(r_top, BOARD / 2.0 - 0.12, (gg + dz + 0.9) / 2.0), 0.12, M3::ID),
            0.0,
        ));
    }
    let mut ground = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(20.0)), cfg.vox(0.1));
    ground.apply_ops(&gops);
    for i in 0..nb {
        // butt joints, nail heads, wear and grain
        let y0 = -r_top + i as f64 * BOARD;
        let xj = rng.uniform(-14.0, 14.0);
        ground.sub(Cuboid(v(xj, y0 + BOARD / 2.0, hh + gg), v(0.1, BOARD / 2.0 - 0.1, 0.25), 0.0, M3::ID), 0.03);
        for xn in [xj - 1.0, xj + 1.0] {
            for yy in [0.8, BOARD - 0.8] {
                ground.add(Sphere(v(xn, y0 + yy, hh + gg - 0.12), cfg.r_feature(0.3)), 0.04);
            }
        }
        for _ in 0..3 {
            let xa = rng.uniform(-r_top, r_top);
            let yy = y0 + rng.uniform(0.6, BOARD - 0.6);
            ground.sub(
                Cone(
                    v(xa, yy, hh + gg + 0.05),
                    v(xa + rng.uniform(3.0, 7.0), yy + rng.uniform(-0.15, 0.15), hh + gg + 0.05),
                    0.08,
                    0.08,
                ),
                0.02,
            );
        }
    }
    // the mead bench: low end's legs on the boards, high end in his fist
    let [a, n, w, lo] = bench([-15.5, -11.5], hand_r, hh);
    let ll = (hand_r - lo).len() + 0.8;
    let mb = M3([w, a, n]);
    ground.add(Cuboid(lo + a * ll / 2.0, v(1.75, ll / 2.0, 0.6), 0.2, mb), 0.05); // seat
    // seat plank seam
    ground.sub(Cone(lo + n * 0.62 + a * 0.6, lo + n * 0.62 + a * (ll - 0.6), 0.09, 0.09), 0.02);
    for t in [2.6, ll - 2.6] {
        for sw in [-1.0, 1.0] {
            let top = lo + a * t + w * sw * 1.1 - n * 0.4;
            let foot = top - n * 4.6 + w * sw * 1.2;
            ground.add(Cone(top, foot, cfg.r_feature(0.55), cfg.r_feature(0.45)), 0.1); // splayed legs
        }
        // stretcher
        ground.add(
            Cone(lo + a * t - n * 2.6 - w * 1.55, lo + a * t - n * 2.6 + w * 1.55, cfg.r_feature(0.3), cfg.r_feature(0.3)),
            0.05,
        );
    }
    // a thane's round shield lying flat, boss up
    let sc = v(11.5, 9.0, hh + gg + 0.35);
    let (us, vs, sn) = (v(0.94, 0.34, 0.0), v(-0.34, 0.94, 0.0), v(0.0, 0.0, 1.0));
    ground.add(flat_ellipse(sc, us, vs, sn, 5.2, 5.2, 0.4), 0.05);
    ground.add(Ring(sc + sn * 0.2, sn.unit(), 5.05, cfg.r_feature(0.42)), 0.05); // rim
    ground.add(Sphere(sc + sn * 0.2, 1.3), 0.15); // boss
    for j in [-3.0, -2.0, -1.0, 1.0, 2.0, 3.0] {
        // board seams
        ground.sub(
            Cuboid(
                sc + us * j * 1.45 + sn * 0.42,
                v(0.07, 4.6 * (1.0 - (j * 1.45 / 5.2).powi(2)).max(0.0).sqrt(), 0.08),
                0.02,
                M3([us, vs, sn]),
            ),
            0.02,
        );
    }
    for q in [sc + us * 3.9 + vs * 2.4, sc - us * 1.8 - vs * 4.3] {
        ground.sub(Sphere(q + sn * 0.45, 0.6), 0.04); // gouges from his nails
    }
    // a sword that could not bite him, dropped by the shield
    let tip = v(16.0, -4.0, hh + gg + 0.55);
    let sd = v(-0.55, 0.83, 0.0).unit();
    ground.apply_each(&bones::sword(cfg, tip, sd, 12.5, 0.0));
    // a drinking horn spilled on the boards, with its puddle
    let hb0 = v(-3.0, -16.5, hh + gg + 0.75);
    ground.add(
        Tube::new(
            &[hb0, hb0 + v(2.0, -0.6, 0.0), hb0 + v(3.8, 0.2, 0.25), hb0 + v(4.8, 1.6, 0.6)],
            &[0.85, 0.7, 0.5, cfg.r_feature(0.3)],
            false,
        ),
        0.1,
    );
    ground.add(Ring(hb0 - v(0.1, 0.0, 0.0), v(-0.95, 0.3, 0.0).unit(), 0.8, cfg.r_feature(0.2)), 0.04); // rim band
    ground.add(Ellipsoid(hb0 + v(-1.6, 0.0, -0.75), v(2.2, 1.5, 0.12), M3::ID), 0.1); // spilled mead
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
