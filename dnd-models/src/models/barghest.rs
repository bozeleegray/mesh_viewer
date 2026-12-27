//! Barghest, Large, 50 mm base: the monstrous black dog of northern English folklore, chiefly of Yorkshire
//! (Britannic), a huge black hound with great teeth and claws and eyes as big as saucers. It haunts the
//! snickelways of York, the ravine of Troller's Gill and the roads round Whitby, and lurks in churchyards;
//! to see it, or hear its howl, foretells a death. Here it has climbed onto a fallen gravestone in a
//! churchyard at night, forepaws planted on the slab, hackles up, head low and jaws parted, glaring with its
//! saucer eyes at whoever came through the gate with a lantern.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, rot, v};
use crate::kits::bones::bezier_tube;
use crate::kits::common::largest;
use crate::kits::fur::{LockFur, fur_pass, surface_details};
use crate::kits::monster::dire_wolf::{foreleg_ops, hindleg_ops};
use crate::kits::wolf;
use crate::noise::Noise3;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};

/// Fallen gravestone: center (x, y) on the base top, half extents, turn about Z (degrees).
const SLAB_C: V3 = v(0.0, -10.6, 0.0);
const SLAB_E: V3 = v(6.9, 3.7, 1.25);
const SLAB_ROT: f64 = 6.0;
/// The slab top above the base top, less a little texture.
const LIFT: f64 = 2.15;

/// Extra height of the forehand: the whole front of the dog rises toward the slab.
fn lift(y: f64) -> f64 {
    ((-y + 9.0) / 18.0).clamp(0.0, 1.0) * LIFT
}

fn crag(n: Noise3) -> impl Fn(V3) -> f64 + Send + Sync {
    move |p: V3| 0.5 * n.at(p) - 0.22 * n.at(p * 1.8).abs()
}

fn weather(n: Noise3) -> impl Fn(V3) -> f64 + Send + Sync {
    move |p: V3| 0.1 * n.at(p)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    const SEED: u64 = 4417;
    let rf = |r| cfg.r_feature(r);
    let (_, h, _) = base_dims(DIAM);
    let g = h + 0.2;
    // scale of the head, the forelegs, the hind legs and the paws relative to the wolf kit
    let (sh, sl, shl, sp) = (2.2, 2.4, 2.3, 2.5);
    let l = |x: f64, y: f64, z: f64| v(x, y, z + lift(y));
    let (mut ops, mut det) = (Vec::new(), Vec::new());

    // torso (the Cù-sìth's), the forehand raised toward the slab
    // ribcage
    // deep brisket
    // point of the chest
    // withers
    // last ribs
    // loin
    // croup
    // tuck-up
    ops.extend([
        add(Ellipsoid(l(0.0, -3.0, g + 19.4), v(4.9, 7.5, 6.5), rot(-10.0, 0.0, 0.0)), 0.0),
        add(Ellipsoid(l(0.0, -6.4, g + 15.6), v(3.5, 3.8, 4.4), M3::ID), 1.8),
        add(Ellipsoid(l(0.0, -9.2, g + 18.8), v(3.1, 2.5, 3.2), M3::ID), 1.4),
        add(Ellipsoid(l(0.0, -5.0, g + 24.6), v(3.5, 4.4, 2.7), M3::ID), 1.6),
        add(Ellipsoid(l(0.0, 3.4, g + 20.0), v(3.9, 4.0, 4.0), rot(12.0, 0.0, 0.0)), 1.8),
        add(Ellipsoid(l(0.0, 7.0, g + 20.4), v(3.3, 4.4, 3.0), rot(-4.0, 0.0, 0.0)), 1.8),
        add(Ellipsoid(l(0.0, 11.0, g + 19.4), v(3.8, 4.0, 3.7), rot(-12.0, 0.0, 0.0)), 1.8),
        sub(Ellipsoid(l(0.0, 6.0, g + 13.0), v(6.5, 3.6, 3.6), rot(-14.0, 0.0, 0.0)), 1.4),
    ]);
    for sx in [-1.0, 1.0] {
        // shoulder blades
        ops.push(add(Ellipsoid(l(sx * 3.7, -5.2, g + 20.6), v(2.3, 3.7, 5.0), rot(-18.0, 0.0, 0.0)), 1.4));
        // thighs
        ops.push(add(Ellipsoid(l(sx * 3.0, 10.0, g + 16.4), v(2.4, 4.4, 4.8), rot(26.0, 0.0, 0.0)), 1.8));
    }

    // neck: thrust forward and a little down, the head carried low
    let (neck0, neck1) = (l(0.0, -7.8, g + 22.4), v(0.0, -11.0, g + 22.6 + LIFT));
    ops.push(add(Cone(neck0, neck1, 4.1, 3.4), 1.4));
    // ruff
    ops.push(add(Ellipsoid(l(0.0, -9.2, g + 23.6), v(4.7, 3.9, 4.9), rot(-15.0, 0.0, 0.0)), 1.6));
    // chest bib
    ops.push(add(Ellipsoid(l(0.0, -10.6, g + 19.2), v(3.4, 2.6, 3.5), M3::ID), 1.6));

    // legs (front: point of shoulder, elbow, carpus, pastern end; hind: hip, stifle, hock, pastern end)
    let lf = LIFT;
    let fore = [
        [v(-3.7, -7.4, g + 18.0 + lf), v(-3.9, -6.8, g + 12.4 + lf), v(-4.0, -8.8, g + 4.6 + lf), v(-4.1, -9.8, g + 1.8 + lf)],
        [v(3.7, -7.4, g + 18.0 + lf), v(3.9, -7.4, g + 12.4 + lf), v(4.0, -9.6, g + 4.6 + lf), v(4.1, -10.6, g + 1.8 + lf)],
    ];
    let hind = [
        [v(3.3, 11.2, g + 18.2), v(3.7, 6.4, g + 11.8), v(3.6, 13.4, g + 6.2), v(3.5, 12.8, g + 1.5)],
        [v(-3.3, 11.2, g + 18.2), v(-3.7, 6.8, g + 11.6), v(-3.6, 13.8, g + 6.0), v(-3.5, 13.2, g + 1.5)],
    ];
    fore.iter().for_each(|j| ops.extend(foreleg_ops(cfg, j, sl)));
    hind.iter().for_each(|j| ops.extend(hindleg_ops(cfg, j, shl)));
    let mut claws = Vec::new();
    for (e, side, front) in
        [(fore[0][3], -1.0, true), (fore[1][3], 1.0, true), (hind[0][3], 1.0, false), (hind[1][3], -1.0, false)]
    {
        let sole = g - 0.12 + if front { lf } else { 0.0 };
        let c = v(e[0], e[1] - 0.8, sole);
        let (b, d) = wolf::paw_ops(cfg, c, v(0.0, -1.0, 0.0), UP, sp, front, side, false);
        ops.extend(b);
        det.extend(d);
        // long hooked claws over the kit's short ones; on the forepaws they hook over the slab's front edge
        for x in [-0.47_f64, -0.16, 0.16, 0.47] {
            let yt = if x.abs() < 0.3 { -0.95 } else { -0.7 };
            let a = v(c[0] + x * sp, c[1] + yt * sp, sole + 0.38 * sp);
            claws.push((a, a + v(x * 0.25, -0.75, if front { -0.55 } else { -0.5 }) * sp * 0.5));
        }
    }

    // tail: thick and shaggy, hanging low and swept a little aside
    let tail =
        [l(0.0, 13.8, g + 20.4), v(0.3, 16.4, g + 18.4), v(1.0, 17.8, g + 14.4), v(2.0, 17.6, g + 10.2), v(3.0, 16.4, g + 7.2)];
    let ctrl = [v(0.0, 15.6, g + 20.2), v(0.6, 17.6, g + 16.6), v(1.4, 18.4, g + 12.2), v(2.6, 17.4, g + 8.4)];
    let rad = [2.1, 2.2, 2.0, 1.7, 1.3];
    for i in 0..4 {
        ops.extend(bezier_tube(tail[i], ctrl[i], tail[i + 1], rad[i], rad[i + 1], 7, if i > 0 { 0.6 } else { 1.0 }));
    }

    // head: low and thrust forward over the slab, turned a little to its left, the jaws parted
    let hc = v(0.0, -12.0, g + 22.2 + LIFT);
    let h_r = rot(12.0, 0.0, 7.0);
    let w = 0.9;
    let (hb, hd, mut info) = wolf::head_ops(cfg, hc, h_r, sh, 0.9, 0.92, 24.0, 0.16);
    ops.extend(hb);
    det.extend(hd);
    let mh = 0.92;
    // (wolf.head_ops stretch)
    let st = |q: V3| v(q[0], q[1] + 0.16 * (q[1] + 1.5).min(0.0), q[2]);
    let ps = |q: V3| hc + h_r * st(q) * sh;
    let piv = v(0.0, -1.0, -0.9);
    let rj0 = rot(24.0, 0.0, 0.0);
    let j = |q: V3| hc + h_r * (st(piv) + rj0 * (st(q) - st(piv))) * sh;
    // great fangs, upper and lower
    for sx in [-1.0, 1.0] {
        det.push(add(
            Cone(ps(v(sx * 0.5 * mh, -4.05, -0.8)), ps(v(sx * 0.46 * mh, -4.2, -2.15)), rf(0.34 * sh), cfg.tip(0.08 * sh)),
            0.05 * sh,
        ));
        det.push(add(
            Cone(j(v(sx * 0.4 * mh, -3.95, -1.05)), j(v(sx * 0.38 * mh, -3.8, -0.1)), rf(0.3 * sh), cfg.tip(0.08 * sh)),
            0.05 * sh,
        ));
    }
    // saucer eyes: set wide, the sockets carved by surface_details, the eyeballs added after it
    info.eyes = [-1.0, 1.0].map(|sx| (ps(v(sx * 0.3 * w, -0.9, 0.3)), h_r * v(sx * 0.78 * w, -1.0, 0.28).unit())).to_vec();
    let mut f = Field::from_ops(&ops, cfg.vox(0.14), 2.6);

    // fur: coarse and shaggy all over, the hackles standing up along the nape and withers
    let part = |a: V3, b: V3, t: f64| a + (b - a) * t;
    let low = |j: &[V3; 4], t: f64, r: f64| (part(j[1], j[2], t), j[3], r);
    let lower = [low(&fore[0], 0.5, 1.9), low(&fore[1], 0.5, 1.9), low(&hind[0], 0.55, 1.8), low(&hind[1], 0.55, 1.8)];
    let up = |j: &[V3; 4], i: usize, t: f64, r: f64| (j[i], part(j[1], j[2], t), r);
    let upper = [up(&fore[0], 0, 0.4, 2.4), up(&fore[1], 0, 0.4, 2.4), up(&hind[0], 1, 0.45, 2.3), up(&hind[1], 1, 0.45, 2.3)];
    let fa = cfg.pick(1.0, 0.8); // FDM: shallower lock tiers
    let fur = |caps: &[(V3, V3, f64)], flow: V3, width: f64, length: f64, amp: f64, seed: u64| {
        LockFur::plain(caps, flow, width, length, amp * fa, SEED + seed)
    };
    let pair = |f: &dyn Fn(f64) -> (V3, V3, f64)| [f(-1.0), f(1.0)];
    let (muzzle0, muzzle1) = info.muzzle;
    let feathering = [
        &fore.map(|j| (part(j[1], j[2], 0.05), part(j[1], j[2], 0.55), 1.5))[..],
        &pair(&|sx| (v(sx * 3.0, 13.0, g + 17.0), v(sx * 3.5, 10.2, g + 11.0), 1.9)),
    ]
    .concat();
    let regions = [
        // muzzle: short
        fur(&[(muzzle0, muzzle1, 1.9)], h_r * v(0.0, 1.0, 0.3), 0.34, 0.55, 0.05, 0),
        fur(&[(hc, info.skull, 3.0), (info.brow, muzzle0, 1.9)], h_r * v(0.0, 1.0, 0.2), 0.42, 0.85, 0.1, 1),
        // hackles: standing up
        fur(&[(neck0 + v(0.0, 0.0, 3.0), l(0.0, -4.0, g + 26.0), 2.8)], v(0.0, 0.45, 0.89), 0.7, 2.0, 0.46, 13),
        fur(&[(neck0, neck1, 5.4)], v(0.0, 0.7, -0.7), 0.9, 2.4, 0.42, 2), // shaggy ruff
        fur(&[(l(0.0, -11.0, g + 20.6), l(0.0, -10.2, g + 15.6), 3.3)], v(0.0, 0.25, -0.97), 0.85, 2.3, 0.38, 3), // chest bib
        // cheek tufts
        fur(
            &pair(&|sx| (hc + h_r * (v(sx * 1.25, 0.3, -0.9) * sh), hc + h_r * (v(sx * 1.35, 1.3, -1.05) * sh), 1.7)),
            h_r * v(0.0, 1.0, -0.3).unit(),
            0.65,
            1.7,
            0.3,
            10,
        ),
        fur(&feathering, v(0.0, 0.25, -1.0), 0.75, 2.2, 0.34, 11), // feathering and breeches
        fur(&[(l(0.0, -2.0, g + 25.0), l(0.0, 9.0, g + 23.4), 3.4)], v(0.0, 0.6, -0.8), 0.82, 2.0, 0.32, 9), // shaggy saddle
        // flanks hang down
        fur(&pair(&|sx| (l(sx * 4.3, -3.0, g + 18.6), l(sx * 3.7, 5.0, g + 19.0), 3.0)), v(0.0, 0.3, -0.95), 0.8, 2.1, 0.34, 12),
        fur(&upper, v(0.0, 0.3, -1.0), 0.62, 1.5, 0.22, 5),
        fur(&lower, v(0.0, 0.15, -1.0), 0.4, 0.7, 0.07, 6),
        fur(&pair(&|sx| (v(sx * 3.0, 10.0, g + 18.6), v(sx * 3.6, 7.8, g + 12.2), 3.2)), v(0.0, 0.45, -0.9), 0.7, 1.7, 0.26, 7),
        // tail: locks hang down
        fur(&[(tail[0], tail[2], 2.8), (tail[2], tail[4], 2.4)], v(0.1, 0.2, -0.95), 0.75, 1.9, 0.32, 8),
    ];
    let quiet = [(muzzle1, info.nose, 1.4), (info.jaw.0, info.jaw.1, 1.6), (muzzle0, muzzle1, 0.9)];
    fur_pass(&mut f, &regions, &fur(&[], v(0.0, 0.9, -0.4), 0.76, 1.8, 0.26, 9), &quiet, 1.3);
    f.apply_each(&det);
    let (cr0, cr1) = (cfg.pick(0.34, 0.45), cfg.pick(0.1, 0.22));
    for (a, b) in claws {
        f.add(Cone(a, b, rf(cr0), cfg.tip(cr1)), 0.1);
    }
    surface_details(&mut f, &info);
    // the saucer eyes: big domed eyeballs standing well proud of the sockets, a heavy lid rim round each
    for (o, d) in info.eyes.iter().copied() {
        if let Some(p) = f.surface_point(o, d, 40.0) {
            let n = d.unit();
            f.add(Sphere(p - n * 0.06 * sh, 0.5 * sh), 0.06);
            f.add(Ring(p - n * 0.06 * sh, n, 0.49 * sh, rf(0.1 * sh)), 0.08);
        }
    }
    f.apply_each(&wolf::ear_ops(cfg, hc, h_r, sh));
    f.floor(h - 0.6);
    let head_top = f.surface_point(hc, UP, 40.0).ok_or("no surface at the head")?[2] - h;
    let m_body = f.to_solid()?;

    // ground: the fallen gravestone, the leaning headstone, the dropped lantern, loose stones
    let s_r = rot(0.0, 0.0, SLAB_ROT);
    let sc = v(SLAB_C[0], SLAB_C[1], h + LIFT - SLAB_E[2]);
    let mut gops = vec![add(Displace(Cuboid(sc, SLAB_E, 0.35, s_r), weather(Noise3::new(2.2, SEED + 1)), 0.12), 0.0)];
    // the headstone behind on the left: a round-headed slab, leaning back and aside, turf at its foot
    let foot = v(-14.4, 11.8, h);
    let hr = rot(-9.0, 7.0, 24.0);
    let hb0 = foot - v(0.0, 0.0, 0.4);
    let (hsw, hst, hsh) = (3.1, 0.9, 6.4); // half width, half thickness, height of the straight part
    let shaft = Cuboid(hb0 + hr * v(0.0, 0.0, hsh * 0.5), v(hsw, hst, hsh * 0.5), 0.2, hr);
    gops.push(add(Displace(shaft, weather(Noise3::new(1.8, SEED + 2)), 0.1), 0.0));
    let round = Ellipsoid(hb0 + hr * v(0.0, 0.0, hsh), v(hsw, hst, hsw * 0.62), hr);
    gops.push(add(Displace(round, weather(Noise3::new(1.8, SEED + 3)), 0.1), 0.15));
    let turf = Ellipsoid(foot - v(0.0, 0.0, 0.1), v(3.9, 2.4, 0.9), M3::ID);
    gops.push(add(Displace(turf, crag(Noise3::new(1.6, SEED + 4)), 0.4), 0.6));
    // the lantern, dropped on its side at the front right, its axis (local Z) lying along the ground
    let lc = v(12.8, -12.6, h + 1.15);
    let l_r = rot(0.0, 90.0, -35.0);
    let ax = l_r * UP;
    let lw = 1.05;
    gops.push(add(Cuboid(lc, v(lw, lw, 1.55), 0.12, l_r), 0.0)); // the body
    gops.push(add(Cuboid(lc - ax * 1.6, v(lw + 0.22, lw + 0.22, 0.22), 0.08, l_r), 0.05)); // base plate
    gops.push(add(Cone(lc + ax * 1.5, lc + ax * 2.6, lw + 0.25, 0.32), 0.08)); // pyramid roof
    gops.push(add(Ring(lc + ax * 3.05, l_r * v(0.0, 1.0, 0.0), 0.5, rf(0.2)), 0.05)); // carrying ring
    for (x, y, e) in [
        (16.4, 6.0, v(1.5, 1.2, 1.0)),
        (-16.8, -6.4, v(1.3, 1.1, 0.9)),
        (9.0, 17.6, v(1.2, 1.0, 0.8)),
        (-6.4, 19.4, v(1.0, 0.8, 0.7)),
    ] {
        let seed = ((x * 7.0 + y) as i64).unsigned_abs() + 3;
        gops.push(add(Displace(Ellipsoid(v(x, y, h - 0.3), e, M3::ID), crag(Noise3::new(1.5, seed)), 0.5), 0.3));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.1), 0.8);
    // carving on the slab top: a cross at the head end, worn lines of lettering, and the crack across it
    let (gw, gd) = (cfg.pick(0.22, 0.38), cfg.pick(0.18, 0.14));
    let on_slab = |x: f64, y: f64| SLAB_C + s_r * v(x, y, 0.0) + v(0.0, 0.0, h + LIFT);
    // the cross, its head toward the hound's right; then the lines, between the paws and under the head
    for (x0, y0, x1, y1) in [
        (-5.2, -1.8, -5.2, 1.8),
        (-6.2, 0.5, -4.2, 0.5),
        (-2.6, 1.9, 0.8, 1.9),
        (-2.8, 0.9, 1.6, 0.9),
        (-2.4, -0.1, 0.2, -0.1),
        (-2.7, -1.1, 1.0, -1.1),
        (-2.2, -2.1, -0.4, -2.1),
    ] {
        let up = v(0.0, 0.0, gw - gd);
        ground.sub(Cone(on_slab(x0, y0) + up, on_slab(x1, y1) + up, gw, gw), 0.04);
    }
    let crack = [(2.6, -3.9), (3.2, -2.0), (2.7, -0.4), (3.6, 1.2), (3.1, 2.6), (3.8, 3.9)]
        .map(|(x, y)| on_slab(x, y) + v(0.0, 0.0, gw * 0.9 - gd));
    for w in crack.windows(2) {
        ground.sub(Cone(w[0], w[1], gw * 0.9, gw * 0.9), 0.03);
    }
    // incised cross on the headstone's face, toward the hound
    let sunk = hr * v(0.0, -1.0, 0.0) * (gw - gd);
    let fc = hb0 + hr * v(0.0, -hst, hsh * 0.78);
    for (a, b) in [(v(0.0, 0.0, -1.9), v(0.0, 0.0, 1.6)), (v(-1.1, 0.0, 0.5), v(1.1, 0.0, 0.5))] {
        ground.sub(Cone(fc + hr * a - sunk, fc + hr * b - sunk, gw, gw), 0.04);
    }
    // lantern panes: shallow windows in its four side faces
    for d in [v(1.0, 0.0, 0.0), v(-1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, -1.0, 0.0)] {
        let half = |x: f64| if x == 0.0 { 0.62 } else { 0.25 };
        ground.sub(Cuboid(lc + l_r * d * lw, v(half(d[0]), half(d[1]), 1.05), 0.08, l_r), 0.04);
    }
    ground.floor(h - 0.7);
    let base = textured_base(DIAM, Style::Flagstone, SEED, cfg)?;
    // the largest piece: drop any crumb that does not touch the figure or the base
    figure(largest(base.union(&ground.to_solid()?).union(&m_body)), &[("head_top", head_top)])
}
