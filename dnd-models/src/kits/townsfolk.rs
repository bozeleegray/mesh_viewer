//! What the working people of a village share: patches and folds of cloth, baskets, herbs, mushrooms, tousled hair, and lines
//! drawn on a surface. From `detailed/folk.py`, `tailor.py`, `ferryman.py`, `cultist.py`, `goblin.py`, `goblin_boss.py` and
//! `wizard_mentor.py`.
use crate::geom::{basis, frame, linspace, modulo, rot, v, M3, V3};
use crate::kits::folk::Union;
use crate::kits::fur::{weight, Cap, Coat, FurRegion};
use crate::kits::human::Swept;
use crate::kits::pose::Joints;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, ops_bounds, rod, smax, smin, sub, Cone, Ellipsoid, Field, Func, Local, Op, Prim, Ring, Sphere, Tube};
use crate::Cfg;
use std::f64::consts::PI;

/// Box round lists of parts and single parts.
pub fn bounds(ops: &[&[Op]], parts: &[&dyn Prim]) -> (V3, V3) {
    let boxes = ops.iter().filter(|o| o.iter().any(|q| !q.cut)).map(|o| ops_bounds(o)).chain(parts.iter().map(|p| p.bbox()));
    boxes.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).expect("no parts")
}

/// Parts applied one after the other, each to a box grown by `pad` beyond its own.
pub fn apply_padded(f: &mut Field, ops: &[Op], pad: f64) {
    struct Grown<'a>(&'a dyn Prim, f64);
    impl Prim for Grown<'_> {
        fn bbox(&self) -> (V3, V3) {
            let (lo, hi) = self.0.bbox();
            (lo - V3::splat(self.1), hi + V3::splat(self.1))
        }
        fn at(&self, p: V3) -> f64 {
            self.0.at(p)
        }
    }
    for o in ops {
        let g = Grown(&o.prim, pad);
        if o.cut {
            f.sub(g, o.k);
        } else {
            f.add(g, o.k);
        }
    }
}

/// Cones through a line of points. radii: one for all points, or one per point.
pub fn tube_ops(pts: &[V3], radii: &[f64], k: f64) -> Vec<Op> {
    let r = |i: usize| radii[i.min(radii.len() - 1)];
    (1..pts.len()).map(|i| add(Cone(pts[i - 1], pts[i], r(i - 1), r(i)), k)).collect()
}

/// A fold laid on the current surface: rays from interior centers along dirs give the surface points; a tapering groove
/// (`cut`) or ridge from r0 to r1 runs through them. Returns the points.
pub fn fold_path(
    f: &mut Field,
    centers: &[V3],
    dirs: &[V3],
    r0: f64,
    r1: f64,
    k: f64,
    cut: bool,
    out: f64,
    t_max: f64,
    gap: f64,
) -> Vec<V3> {
    let pts: Vec<V3> = centers.iter().zip(dirs).filter_map(|(&c, &d)| f.surface_point(c, d, t_max)).collect();
    let last = (pts.len().max(2) - 1) as f64;
    let r = |i: usize| r0 + (r1 - r0) * i as f64 / last;
    // the axis of the tube sits above the surface, so the groove is wide and shallow (about 0.4 r deep)
    let lift = |i: usize| pts[i] + f.normal(pts[i]) * (out + 0.6 * r(i));
    let near = (1..pts.len()).filter(|&i| (pts[i] - pts[i - 1]).len() < gap);
    let cones: Vec<Box<dyn Prim>> = near.map(|i| Box::new(Cone(lift(i - 1), lift(i), r(i - 1), r(i))) as Box<dyn Prim>).collect();
    if !cones.is_empty() {
        let fold = Union(cones, 0.0); // one part: no beads where the segments meet
        if cut {
            f.sub(fold, k);
        } else {
            f.add(fold, k);
        }
    }
    pts
}

/// Sewn patch on a garment, at an angle and a height: a raised piece of cloth with big stitches over its edge.
pub fn patch(cfg: &Cfg, f: &mut Field, garment: &Swept, deg: f64, z: f64, w: f64, h: f64, turn: f64, k: f64) {
    let (Some(q), n) = garment.on(f, deg, z, 6.0) else { return };
    let (a, b, c) = frame(n, crate::geom::UP);
    let l = Local { c: q, r: M3([a, b, c]) * rot(0.0, 0.0, turn), s: 1.0 };
    let rise = cfg.pick(0.2, 0.28);
    f.map_box(q - V3::splat(2.6), q + V3::splat(2.6), |p, d| {
        let g = l.r.inv(p - q);
        d.min(smax(d - rise, (g[0].abs() - w).max(g[1].abs() - h).max(g[2].abs() - 1.4), 0.08))
    });
    if cfg.fdm {
        return;
    }
    for i in 0..5 {
        let t = -0.8 + 0.4 * i as f64;
        let (x, y) = (t * w, t * h);
        for (a, b) in [
            ((x, h - 0.25), (x, h + 0.28)),
            ((x, -h + 0.25), (x, -h - 0.28)),
            ((w - 0.25, y), (w + 0.28, y)),
            ((-w + 0.25, y), (-w - 0.28, y)),
        ] {
            let on = |(x, y): (f64, f64)| f.surface_point(l.p(v(x, y, -1.0)), n, 2.6);
            if let (Some(a), Some(b)) = (on(a), on(b)) {
                f.add(rod(a, b, 0.13), k);
            }
        }
    }
}

/// Woven basket: an open shell from radius r_bot at the bottom to r_top at the rim (height along axis from c, the bottom
/// center), over-under weave, a rolled rim and an arched handle across the `side` direction. Returns the parts and the
/// center of the rim.
pub fn basket_ops(
    cfg: &Cfg,
    c: V3,
    axis: V3,
    side: V3,
    r_top: f64,
    r_bot: f64,
    height: f64,
    t: f64,
    handle: bool,
) -> (Vec<Op>, V3) {
    let ax = axis.unit();
    let m = basis(ax, side);
    let t = cfg.fdm_min(t, 1.05);
    let weave = move |p: V3| {
        let q = m.inv(p - c);
        let (r, th) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let rw = r_bot + (r_top - r_bot) * (q[2] / height).clamp(0.0, 1.0);
        // rows of weavers that pass over and under the stakes, alternating per row
        let (row, stake) = (q[2] / 0.55, th * (14.0 / PI));
        let par = row.floor() + stake.floor();
        let over = 0.5 + 0.5 * (PI * modulo(stake, 1.0) * 2.0 + PI * modulo(par, 2.0)).cos();
        let outer = r - rw - (0.09 * (PI * modulo(row, 1.0)).sin().max(0.0).powf(0.6) * over - 0.04);
        let (wall, floor) = (outer.max(rw - t - r), outer.max((q[2] - t / 2.0).abs() - t / 2.0));
        wall.min(floor).max(-q[2]).max(q[2] - height)
    };
    let wide = r_top.max(r_bot) + 0.4;
    let (e, mid) = (m.extent(v(wide, wide, height)) + V3::splat(0.3), c + ax * height / 2.0);
    let top = c + ax * height;
    let mut ops = vec![
        add(Func(weave, mid - e, mid + e), 0.0),
        add(Ring(top, ax, r_top - t * 0.45, cfg.r_feature(t * 0.62)), 0.1), // rolled rim
        add(Ring(c + ax * t * 0.6, ax, r_bot - t * 0.3, cfg.r_feature(t * 0.45)), 0.08), // foot ring
    ];
    if handle {
        let arch = |a: f64| top + m.0[1] * a.cos() * (r_top - 0.3) + ax * a.sin() * r_top * 1.1;
        ops.extend(tube_ops(&linspace(0.0, PI, 13).map(arch).collect::<Vec<_>>(), &[cfg.r_haft(0.4)], 0.08));
        for (i, a) in linspace(0.2, PI - 0.2, 11).enumerate() {
            let s = if i % 2 == 1 { 0.22 } else { -0.22 }; // twisted wrap
            ops.push(add(Sphere(arch(a) + m.0[0] * s, cfg.r_feature(0.3)), 0.05));
        }
    }
    (ops, top)
}

/// Mushroom: a stem with a skirt ring and a domed cap with gills underneath.
pub fn mushroom_ops(cfg: &Cfg, base: V3, up: V3, s: f64, cap: f64, stem: f64) -> Vec<Op> {
    let (u, m) = (up.unit(), basis(up.unit(), v(1.0, 0.0, 0.0)));
    let (top, rf) = (base + u * stem * s, |r: f64| cfg.r_feature(r * s));
    vec![
        add(Cone(base, top, rf(0.32), rf(0.26)), 0.05),
        add(Ellipsoid(top + u * 0.12 * s, v(cap, cap, (0.48 * cap).max(0.42)) * s, m), 0.1),
        sub(Ellipsoid(top - u * 0.32 * s, v(cap * 0.62, cap * 0.62, 0.16 * cap) * s, m), 0.05),
        add(rod(top - u * 0.35 * s, top + u * 0.05 * s, rf(0.26)), 0.05),
    ]
}

/// Dried herbs hanging from `top` along `down`: stems tied with a twine band, fanning out to leafy heads.
pub fn herb_bundle_ops(
    cfg: &Cfg,
    top: V3,
    down: V3,
    s: f64,
    n: usize,
    length: f64,
    seed: u64,
    spread: f64,
    leaves: bool,
) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let d = down.unit();
    let u = d.cross(v(0.3, 0.7, 0.2)).unit();
    let (w, rf) = (d.cross(u), |r: f64| cfg.r_feature(r * s));
    let leaf = |axis: V3, o: V3| {
        let m = basis(axis, o);
        M3([m.0[1], m.0[0], m.0[2]])
    };
    let mut ops = vec![
        add(Cone(top - d * 0.2 * s, top + d * 0.55 * s, rf(0.42), rf(0.38)), 0.06), // tie
        add(Ring(top + d * 0.3 * s, d, 0.38 * s, rf(0.14)), 0.04),                  // twine wrap
    ];
    for i in 0..n {
        let a = 2.0 * PI * i as f64 / n as f64 + rng.uniform(-0.3, 0.3);
        let o = u * a.cos() + w * a.sin();
        let end = top + d * length * s * rng.uniform(0.85, 1.05) + o * spread * s;
        ops.push(add(Cone(top + d * 0.3 * s + o * 0.15 * s, end, rf(0.17), rf(0.15)), 0.05));
        if leaves {
            ops.push(add(Ellipsoid(end - d * 0.2 * s, v(0.42, 0.3, 0.68) * s, leaf(d, o)), 0.08));
            ops.push(add(Ellipsoid(top.lerp(end, 0.6) + o * 0.25 * s, v(0.32, 0.26, 0.5) * s, leaf((d + o).unit(), o)), 0.08));
        }
    }
    ops
}

/// Tousled hair: n tapered clumps rooted on the cranium (local head frame; `place` gives the world, s is the head scale),
/// each flowing away from the crown whorl, falling under gravity and lifting at the tip, over a cap.
pub fn hair_clumps(
    cfg: &Cfg,
    place: &dyn Fn(V3) -> V3,
    s: f64,
    rng: &mut Rng,
    n: usize,
    whorl: V3,
    fringe: bool,
    length: (f64, f64),
    r0: f64,
    lift: f64,
    cranium: (V3, V3),
) -> Vec<Op> {
    let (cc, cr) = cranium;
    let cap = Ellipsoid(place(cc + v(0.0, 0.18, 0.18)), cr * 1.04 * s, M3::ID);
    let mut ops = vec![add(cap, 0.25 * s)];
    for (pts, radii) in hair_strands(cfg, place, s, rng, n, whorl, fringe, length, r0, lift, cranium) {
        ops.extend(tube_ops(&pts, &radii, cfg.pick(0.12 * s, 0.3)));
    }
    ops
}

/// Center lines and radii of the strands of `hair_clumps`.
pub fn hair_strands(
    cfg: &Cfg,
    place: &dyn Fn(V3) -> V3,
    s: f64,
    rng: &mut Rng,
    n: usize,
    whorl: V3,
    fringe: bool,
    length: (f64, f64),
    r0: f64,
    lift: f64,
    cranium: (V3, V3),
) -> Vec<(Vec<V3>, Vec<f64>)> {
    let (cc, cr) = cranium;
    let over = |q: V3| q.zip(cr, |a, b| a / b);
    let mut strands = Vec::new();
    let mut made = 0;
    for _ in 0..20 * n {
        if made == n {
            break;
        }
        let u = rng.normal3(0.0, 1.0);
        let u = u / u.len();
        let face = u[1] < -0.55 && u[2] < 0.35;
        let ears = u[0].abs() > 0.82 && u[2] < 0.2;
        if u[2] < -0.15 || u[1] < -0.45 && u[2] < 0.55 && !fringe || face || ears {
            continue;
        }
        let root = cc + u.zip(cr, |a, b| a * b);
        let nrm = over(u).unit();
        let mut dir = (root - whorl).perp(nrm);
        if dir.len() < 1e-3 {
            dir = v(0.0, 1.0, 0.0);
        }
        dir = (dir.unit() + v(0.0, 0.0, -0.2) + rng.normal3(0.0, 0.3)).perp(nrm).unit();
        let mut l = rng.uniform(length.0, length.1);
        if u[1] < -0.3 && u[2] < 0.75 && !fringe {
            continue;
        }
        if u[1] < -0.3 && u[2] > 0.2 {
            l *= 0.75; // fringe: shorter, swept to one side
            dir = (dir + v(0.5, -0.2, -0.3)).unit();
        }
        // the strand stays on the scalp and lifts toward the tip
        let strand = |t: f64| {
            let q = root + dir * l * t - cc;
            place(cc + q / over(q).len().max(1e-6) * (1.02 + lift * t * t))
        };
        let radii: Vec<f64> = linspace(0.0, 1.0, 5).map(|t| cfg.r_feature(r0 * s * (1.0 - 0.55 * t))).collect();
        strands.push((linspace(0.0, 1.0, 5).map(strand).collect(), radii));
        made += 1;
    }
    strands
}

/// Fur clumps (ridged noise grooves) on the surface near the capsules, fading out elsewhere.
pub fn fur_region_pass(
    f: &mut Field,
    caps: &[Cap],
    flow: V3,
    seed: u64,
    cell: f64,
    stretch: f64,
    amp: f64,
    band: f64,
    quiet: &[Cap],
) {
    let fur = FurRegion::new(caps, flow, cell, stretch, amp, seed);
    f.ripple(band, |p| {
        let w = weight(p, caps) * if quiet.is_empty() { 1.0 } else { 1.0 - weight(p, quiet) };
        if w > 1e-3 {
            w * fur.value(p)
        } else {
            0.0
        }
    });
}

/// Noise relief on the surface where `on` is true.
pub fn texture(f: &mut Field, on: impl Fn(V3) -> bool + Sync, amp: f64, cell: f64, seed: u64, stretch: V3, band: f64) {
    let n = Noise3::new(cell, seed);
    f.ripple(band, |p| if on(p) { amp * n.at(p.zip(stretch, |a, b| a * b)) } else { 0.0 });
}

/// Surface points hit by the rays (origin, direction), pushed out by `out` along the normal.
pub fn surface_path(f: &Field, rays: &[(V3, V3)], t_max: f64, out: f64) -> Vec<V3> {
    let hit = |&(o, d): &(V3, V3)| f.surface_point(o, d.unit(), t_max);
    rays.iter().filter_map(hit).map(|q| if out == 0.0 { q } else { q + f.normal(q) * out }).collect()
}

/// Engraved line through surface points.
pub fn groove_line(f: &mut Field, pts: &[V3], r: f64, k: f64, sink: f64, max_gap: f64) {
    let q: Vec<V3> = pts.iter().map(|&p| p - f.normal(p) * sink).collect();
    for w in q.windows(2).filter(|w| (w[1] - w[0]).len() < max_gap) {
        f.sub(rod(w[0], w[1], r), k);
    }
}

/// Hem height with a ragged edge and tears [(angle, half width, depth)].
pub fn ragged(
    cfg: &Cfg,
    z0: f64,
    seed: u64,
    amp: f64,
    n: f64,
    tears: &[(f64, f64, f64)],
) -> impl Fn(f64) -> f64 + Clone + Send + Sync + 'static {
    let mut rng = Rng::new(seed);
    let ph = rng.uniforms(0.0, 6.28, 4);
    let am = rng.uniforms(0.5, 1.0, 4);
    let tears = if cfg.fdm { vec![] } else { tears.to_vec() };
    move |th| {
        let waves = [2.0, 5.0, n, n + 4.0].iter().enumerate().map(|(i, k)| am[i] * (k * th + ph[i]).sin()).sum::<f64>();
        let torn = |&(a, w, h): &(f64, f64, f64)| h * (1.3 - (modulo(th - a + PI, 2.0 * PI) - PI).abs() / w).clamp(0.0, 1.0);
        z0 + amp * waves / 2.4 + tears.iter().map(torn).sum::<f64>()
    }
}

/// Sitting frog or toad in the frame l (faces -Y, sits on z = 0), about 3 mm long at scale 1.
pub fn frog_ops(cfg: &Cfg, l: &Local, eyes: usize, warts: usize, puff: f64, seed: u64) -> Vec<Op> {
    let rf = |r: f64| cfg.r_feature(r);
    let mut ops = vec![
        add(l.ell(v(0.0, 0.55, 0.95), v(1.15, 1.5, 0.95), rot(-24.0, 0.0, 0.0)), 0.0),
        add(l.ball(v(0.0, -0.75, 1.5), v(1.05, 1.0, 0.72)), 0.3),
        add(l.ball(v(0.0, -0.85, 0.95), v(0.8, 0.75, 0.6) + V3::splat(puff)), 0.25),
    ];
    for sx in [-1.0, 1.0] {
        ops.extend([
            add(l.ell(v(sx * 1.15, 1.05, 0.65), v(0.55, 1.05, 0.62), rot(0.0, 0.0, -sx * 24.0)), 0.2),
            add(l.cone(v(sx * 1.45, 0.35, 0.3), v(sx * 1.75, -0.45, 0.2), rf(0.3), rf(0.3)), 0.12),
            add(l.cone(v(sx * 0.85, -0.45, 0.95), v(sx * 1.15, -0.95, 0.2), rf(0.32), rf(0.32)), 0.15),
            add(l.ball(v(sx * 1.2, -1.2, 0.18), v(rf(0.4), rf(0.45), rf(0.25))), 0.1),
        ]);
    }
    let two = [v(-0.65, -0.6, 2.05), v(0.65, -0.6, 2.05)];
    let (spots, re): (&[V3], f64) = if eyes == 2 { (&two, 0.42) } else { (&[v(0.0, -1.05, 2.2)], 0.68) };
    for &q in spots {
        ops.push(add(l.sphere(q, re.max(rf(0.3) / l.s)), 0.1));
        if !cfg.fdm {
            let d = v(q[0] * 1.2, -1.0, 0.35).unit(); // slit pupil
            let (c, t) = (q + d * (re + 0.03), (v(1.0, 0.0, 0.0) - d * d[0]) * (0.2 * re / 0.42));
            ops.push(sub(l.cone(c - t, c + t, 0.13, 0.13), 0.03));
        }
    }
    if !cfg.fdm {
        let mouth = |a: f64| l.p(v(1.08 * a.sin(), -0.75 - 1.03 * a.cos(), 1.32 + 0.12 * a.sin().abs()));
        ops.push(sub(Tube::new(&linspace(-1.25, 1.25, 11).map(mouth).collect::<Vec<_>>(), &[0.11 * l.s; 11], false), 0.05));
        let mut rng = Rng::new(seed);
        for _ in 0..warts {
            let (a, y) = (rng.uniform(-1.1, 1.1), rng.uniform(-0.1, 1.7));
            let q = v(a.sin() * 1.1, y, 1.05 + 0.8 * a.cos() - 0.33 * (y - 0.5));
            ops.push(add(l.sphere(q, rng.uniform(0.14, 0.27)), 0.08));
        }
    }
    ops
}

/// Aged features over the naturalistic head: big hooked nose, bags, crow's feet, forehead
/// wrinkles, bushy eyebrows, sideburns and a drooping moustache. Returns ops.
pub fn old_face(cfg: &Cfg, jj: &Joints, p: &dyn Fn(V3) -> V3) -> Vec<Op> {
    let (s, rr) = (jj.hs, jj.rh);
    let e = |q: V3, r: V3| Ellipsoid(p(q), r * s, rr);
    // long nose
    // hooked bridge
    // bulbous tip
    let mut ops = vec![
        add(Cone(p(v(0.0, -2.2, 0.18)), p(v(0.0, -2.78, -0.78)), 0.24 * s, 0.3 * s), 0.14),
        add(Sphere(p(v(0.0, -2.47, -0.22)), 0.23 * s), 0.1),
        add(Sphere(p(v(0.0, -2.78, -0.86)), 0.33 * s), 0.12),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(e(v(sx * 0.3, -2.5, -0.95), v(0.22, 0.22, 0.18)), 0.08)); // nostril wings
        ops.push(add(e(v(sx * 0.62, -2.02, -0.4), v(0.36, 0.14, 0.12)), 0.06)); // bags under the eyes
        for a in [-30.0_f64, 25.0] {
            // crow's feet (the kit adds two more)
            let d = v(sx * a.to_radians().cos(), 0.35, a.to_radians().sin());
            let p0 = v(sx * 1.02, -1.88, -0.02);
            ops.push(sub(Cone(p(p0), p(p0 + d * 0.5), 0.065 * s, 0.065 * s), 0.04));
        }
        // bushy eyebrows: long tufts sweeping out, up and forward from the brow ridge
        for j in 0..7 {
            let x0 = 0.12 + 0.17 * j as f64;
            let b0 = p(v(sx * x0, -2.1, 0.4 + 0.03 * j as f64));
            let b1 =
                p(v(sx * (x0 + 0.55 + 0.07 * j as f64), -2.5 + 0.06 * j as f64, 0.58 + 0.05 * j as f64 + 0.05 * (j % 2) as f64));
            ops.push(add(Cone(b0, b1, cfg.r_feature(0.24 * s), cfg.r_feature(0.1 * s)), 0.06));
        }
        // sideburns from the hair to the beard, in front of the ears
        ops.push(add(e(v(sx * 1.48, -0.75, -1.05), v(0.42, 0.75, 1.05)), 0.3));
    }
    for z in [0.78, 1.0, 1.22] {
        // forehead wrinkles (just under the hat band)
        let pts =
            linspace(-0.8, 0.8, 7).map(|x| p(v(x, -2.0 + 0.2 * x * x, z + 0.05 * (x * 3.2 + z * 4.0).cos()))).collect::<Vec<_>>();
        for (a, b) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
            ops.push(sub(Cone(a, b, 0.065 * s, 0.065 * s), 0.04));
        }
    }
    ops
}

/// Drooping moustache: two locks of hair and the grooves between their strands (body, details).
pub fn moustache_ops(cfg: &Cfg, j: &Joints, pp: &dyn Fn(V3) -> V3) -> (Vec<Op>, Vec<Op>) {
    let s = j.hs;
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    for sx in [-1.0, 1.0] {
        let pts = vec![
            pp(v(sx * 0.08, -2.74, -1.1)),
            pp(v(sx * 0.58, -2.7, -1.32)),
            pp(v(sx * 0.98, -2.48, -1.75)),
            pp(v(sx * 1.1, -2.28, -2.4)),
        ];
        let rr = vec![0.3 * s, 0.31 * s, 0.25 * s, cfg.r_feature(0.14 * s)];
        for i in 0..3 {
            ops.push(add(Cone(pts[i], pts[i + 1], rr[i], rr[i + 1]), 0.1));
        }
        for o in [-0.1, 0.1].into_iter().take(cfg.choose(2, 0)) {
            // strand grooves along each lock
            let g =
                pts[..3].iter().copied().map(|p| p + v(0.0, -0.05, 0.0) + j.rh * v(0.0, -0.2, o * 2.2) * s).collect::<Vec<_>>();
            for (a, b) in g[..g.len() - 1].iter().copied().zip(g[1..].iter().copied()) {
                det.push(sub(Cone(a, b, 0.06 * s, 0.06 * s), 0.03));
            }
        }
    }
    (ops, det)
}

/// The surface grown by t inside `region` (a signed distance, negative inside); `taper` (0 to 1) scales the thickness, for a
/// feathered edge instead of a step.
pub fn shell_panel(
    f: &mut Field,
    t: f64,
    region: impl Fn(V3) -> f64 + Sync,
    lo: V3,
    hi: V3,
    k: f64,
    taper: impl Fn(V3) -> f64 + Sync,
) {
    let m = V3::splat(1.5 * k);
    f.map_box(lo - m, hi + m, |p, d| smin(d, (d - t * taper(p)).max(region(p)), k));
}

/// A cloth band (towel, sash tail) w wide, grown t out of the surface along the surface points, its ends cut square.
pub fn band_panel(f: &mut Field, pts: &[V3], w: f64, t: f64, k: f64) {
    let n = pts.len();
    let ends = [(pts[0], (pts[0] - pts[1]).unit()), (pts[n - 1], (pts[n - 1] - pts[n - 2]).unit())];
    let region = |p: V3| {
        let near = pts.windows(2).map(|s| {
            let ab = s[1] - s[0];
            let u = ((p - s[0]).dot(ab) / ab.dot(ab).max(1e-9)).clamp(0.0, 1.0);
            (p - s[0] - ab * u).len()
        });
        ends.iter().fold(near.fold(1e3, f64::min) - 0.5 * w, |d, (q, out)| d.max((p - *q).dot(*out)))
    };
    let (lo, hi) = pts.iter().fold((pts[0], pts[0]), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
    let m = V3::splat(w + t + 0.5);
    shell_panel(f, t, region, lo - m, hi + m, k, |_| 1.0);
}

/// Streaks along the segment a-b on the surface within r of it, between the parts t0 and t1 of its length.
pub fn streak_texture(
    f: &mut Field,
    a: V3,
    b: V3,
    r: f64,
    amp: f64,
    seed: u64,
    cell: f64,
    stretch: f64,
    (t0, t1): (f64, f64),
    band: f64,
) {
    let (l, ax) = ((b - a).len(), (b - a).unit());
    let u = ax.cross(v(0.3, 0.5, 0.8)).unit();
    let (w, n) = (ax.cross(u), Noise3::new(cell, seed));
    f.ripple(band, |p| {
        let q = p - a;
        let t = q.dot(ax) / l;
        if t < t0 || t > t1 || q.perp(ax).len() >= r {
            return 0.0;
        }
        amp * n.at(v(q.dot(ax) * stretch, q.dot(u), q.dot(w))) * ((t - t0).min(t1 - t) / 0.08).clamp(0.0, 1.0)
    });
}

/// Rings of mail on the surface where `on` holds: staggered rows, measured along the arc round the Z axis.
pub fn mail_pass(f: &mut Field, on: impl Fn(V3) -> bool + Sync, pitch: f64, amp: f64, band: f64) {
    f.ripple(band, |p| {
        if !on(p) {
            return 0.0;
        }
        let u = p[0].atan2(-p[1]) * 2.6; // arc length at a radius of 2.6 mm
        let row = (p[2] / (pitch * 0.62)).round_ties_even();
        let odd = 0.5 * modulo(row, 2.0);
        let du = u - ((u / pitch - odd).round_ties_even() + odd) * pitch;
        let dv = p[2] - row * pitch * 0.62;
        let ring = (1.0 - (du.hypot(dv * 1.25) - pitch * 0.34).abs() / (pitch * 0.17)).clamp(0.0, 1.0);
        amp * (0.35 - ring)
    });
}
