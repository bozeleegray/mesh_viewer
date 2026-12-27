//! Shellycoat, Small, 25 mm base: the bogle of the burns and rivers of Scottish folklore, known also on the
//! Northumbrian side of the Border, a stream spirit that wears a coat of shells that clatter as it moves. It
//! was said to cry out from the water like a drowning man, so that travellers searched the bank in the dark
//! and wandered off the road after it, and then it laughed at them. Here it stands knee-deep in a burn,
//! hunched under its coat of shells, one hand cupped to its mouth to call and the other beckoning.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, v, M3, UP, V3};
use crate::kits::common::{crust, largest};
use crate::kits::pose::{arm, leg, torso, Pose, Sides};
use crate::kits::talons::hand;
use crate::kits::undead::{even, relief, spline, taper};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Cone, Displace, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

/// Scallop or cockle shell at c: a domed fan in the plane (u, w) with outward normal n. The hinge is at the top (-w), the
/// lip at +w; half-width a, half-length b, half-thickness t, a dome, `ribs` radial ribs raised `rib` fanning from the
/// hinge, two small ears at the hinge.
#[allow(clippy::too_many_arguments)]
fn scallop(c: V3, [u, w, n]: [V3; 3], a: f64, b: f64, t: f64, dome: f64, ribs: f64, rib: f64) -> impl Prim {
    let r = a.min(b);
    let shell = move |p: V3| {
        let q = p - c;
        let (uu, vv, ww) = (q.dot(u), q.dot(w), q.dot(n));
        let wid = a * (0.55 + 0.45 * (vv + b) / (1.3 * b)).clamp(0.5, 1.0);
        let edge = ((uu / wid).hypot(vv / b) - 1.0) * r * 0.8;
        let wc = ww - dome * (1.0 - (uu / a).powi(2) - (vv / b).powi(2)).clamp(0.0, 1.0);
        let phi = uu.atan2(vv + b * 1.05);
        let fall = ((vv + b) / (0.6 * b)).clamp(0.0, 1.0);
        let outer = wc - t - rib * fall * (0.5 + 0.5 * (phi * ribs).cos());
        let plate = edge.max(outer).max(-wc - t - 0.6);
        let ear = (uu.abs() - a * 0.5).max((vv + b * 0.8).abs() - b * 0.3).max((ww - dome * 0.1).abs() - t);
        plate.min(ear)
    };
    let m = V3::splat(a.max(b) + t + dome + rib + 0.3);
    Func(shell, c - m, c + m)
}

/// Outward normal of the field at p, by central differences over e.
fn gradient(f: &Field, p: V3, e: f64) -> Option<V3> {
    let g = V3(M3::ID.0.map(|d| f.sample(p + d * e) - f.sample(p - d * e)));
    (g.len() > 1e-9).then(|| g.unit())
}

/// A mussel shell hanging along d: a long, slightly curved, keeled ellipsoid.
fn mussel(cfg: &Cfg, f: &mut Field, c: V3, d: V3) {
    let l = 1.4;
    let side = d.cross(v(0.3, 0.7, 0.2)).unit();
    let nn = d.cross(side);
    let radii = v(cfg.pick(0.42, 0.6) * l / 1.6, l / 2.0, cfg.pick(0.4, 0.55) * l / 1.6);
    f.add(Ellipsoid(c, radii, M3([side, d, nn])), 0.06);
    let keel = (c - d * l * 0.35 + nn * 0.12, c + d * l * 0.35 + nn * 0.18);
    f.add(Cone(keel.0, keel.1, cfg.r_feature(0.14), cfg.r_feature(0.12)), 0.06);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 1707;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let h1 = cfg.vox(fp(0.105, 0.105));
    // water surface
    let w = h + 1.0;
    let zs = |z: f64| h + z;
    let mut rng = Rng::new(SEED);
    let nz = Arc::new(Noise3::new(0.7, SEED));
    let ss = 0.74;
    let js = Pose {
        scale: ss,
        pelvis: v(0.4, 1.4, zs(9.0)),
        pelvis_rot: v(14.0, 0.0, -12.0),
        chest_rot: v(24.0, 0.0, -6.0),
        head_rot: v(-30.0, 0.0, 4.0),
        span_mul: 0.86,
        head_scale: 1.12,
        arm_mul: 1.3,
        leg_mul: 1.05,
        ankle: Sides(v(-1.8, 2.2, zs(1.0)), v(2.4, 0.0, zs(1.0))),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        knee_pole: Sides(v(-0.6, -1.0, 0.3), v(0.7, -1.0, 0.3)),
        hand: Sides(v(-2.6, -4.6, zs(15.0)), v(5.6, -5.4, zs(9.4))),
        elbow_pole: Sides(v(-1.0, 0.2, -0.8), v(1.0, 0.4, -0.5)),
        ..Pose::default()
    }
    .solve();
    let (s, rc, rp) = (js.s, js.rc, js.rp);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, zs(21.0)), h1);
    let mut ops = torso(&js, -0.4, 0.86);
    for sx in [-1.0, 1.0] {
        ops.extend(arm(&js, sx, 0.78, true));
        ops.extend(leg(&js, sx, 0.7));
    }
    f.apply_ops(&ops);
    let skin = Noise3::new(1.1, SEED + 1);
    f.ripple(0.35, |p| 0.035 * skin.at(p));
    let (chest, pel) = (js.chest, js.pelvis);
    let (upc, fwd_c) = (rc * UP, rc * v(0.0, -1.0, 0.0));
    let pc = |q: V3| chest + rc * (q * s);

    // thin, ribbed chest showing where the coat is open
    for z in [-1.6, -0.8, 0.0] {
        for sg in [-1.0, 1.0] {
            let arc = linspace(0.25, 1.0, 4)
                .map(|t: f64| pc(v(sg * t.sin() * 2.5, -t.cos() * 1.85, z - 0.25 * t.sin().abs())))
                .collect::<Vec<_>>();
            f.sub(even(&arc, 0.18 * s), 0.08);
        }
    }

    // head: long gaunt face, drooping nose, big eyes, mouth open to call
    let (cs, rh, hs) = (js.head, js.rh, js.hs);
    let ps = |q: V3| cs + rh * (q * hs);
    let e = |q: V3, r: V3| Ellipsoid(ps(q), r * hs, rh);
    let (up_h, fwd_h) = (rh * UP, rh * v(0.0, -1.0, 0.0));

    // the coat: a hooded cape over the back and shoulders, falling past the knees, open at the front
    let hem_z = zs(4.6);
    let mut cape = Vec::<Op>::new();
    // shoulders and back
    cape.push(add(Ellipsoid(pc(v(0.0, 1.3, 0.3)), v(3.3, 2.2, 2.7) * s, rc), 0.4));
    for sx in [-1.0, 1.0] {
        // shoulder capes
        cape.push(add(Ellipsoid(js.sh[sx] + upc * 0.2 * s - fwd_c * 0.3 * s, v(1.5, 1.4, 1.2) * s, rc), 0.5));
    }
    let hood_c = ps(v(0.0, 0.5, 0.6));
    // hood
    cape.push(add(Ellipsoid(hood_c, v(2.45, 2.55, 2.45) * hs, rh), 0.5));
    // hood point drooping back
    cape.push(add(Cone(ps(v(0.0, 1.8, 1.9)), ps(v(0.4, 3.2, 2.6)), 0.9 * hs, rf(0.35)), 0.4));
    let back = rp * v(0.0, 1.0, 0.0);
    // the skirts of the coat, flaring to the hem round the back and sides
    for j in 0..9 {
        let a = (-160.0 + 140.0 * j as f64 / 8.0).to_radians();
        let d = rp * v(a.cos(), -a.sin() * 0.9, 0.0);
        let top = pel + d * 1.6 * s + v(0.0, 0.0, 2.6);
        let bot = v(pel[0], pel[1], hem_z) + d * (2.9 + 0.3 * rng.unit()) + v(0.0, 0.0, rng.uniform(-0.3, 0.3));
        cape.push(add(Cone(top, bot, 1.3, 0.95), 0.6));
    }
    // back fill
    cape.push(add(Ellipsoid(pc(v(0.0, 1.2, -2.2)), v(3.0, 1.9, 3.2) * s, rc), 0.6));
    f.apply_each(&cape);
    // open face of the hood
    f.sub(e(v(0.0, -1.5, -0.4), v(1.75, 1.7, 2.1)), 0.2);
    // thin neck
    f.add(Cone(js.neck - upc * 0.4, cs - up_h * 0.8 * hs, 0.9 * s, 0.85 * s), 0.3);
    // cranium
    f.add(e(v(0.0, 0.3, 0.4), v(1.85, 2.0, 1.9)), 0.2);
    // long jaw
    f.add(e(v(0.0, -1.0, -1.3), v(1.3, 1.25, 1.35)), 0.45);
    // pointed chin
    f.add(e(v(0.0, -1.5, -2.35), v(0.5, 0.55, 0.45)), 0.3);
    // heavy brow
    f.add(e(v(0.0, -1.9, 0.55), v(1.35, 0.45, 0.32)), 0.2);
    let nose = [ps(v(0.0, -2.1, 0.3)), ps(v(0.0, -3.0, -0.2)), ps(v(0.0, -3.5, -0.9)), ps(v(0.0, -3.4, -1.35))];
    // long drooping nose
    f.add(Tube::new(&nose, &[0.42 * hs, 0.38 * hs, 0.36 * hs, 0.32 * hs], false), 0.15);
    f.add(Sphere(ps(v(0.0, -3.35, -1.3)), 0.4 * hs), 0.1);
    for sx in [-1.0, 1.0] {
        // eye sockets
        f.sub(Sphere(ps(v(sx * 0.75, -2.05, 0.05)), 0.5 * hs), 0.08);
        // large round eyes
        f.add(Sphere(ps(v(sx * 0.75, -1.85, 0.05)), 0.42 * hs), 0.04);
        // pupils
        f.sub(Sphere(ps(v(sx * 0.78, -2.25, 0.08)), rf(0.13 * hs)), 0.02);
        // hollow cheeks
        f.sub(Sphere(ps(v(sx * 1.25, -1.6, -1.0)), 0.48 * hs), 0.2);
        // pointed ears
        f.add(Cone(ps(v(sx * 1.6, 0.1, 0.1)), ps(v(sx * 3.0, 0.9, 0.8)), 0.55 * hs, rf(0.2)), 0.15);
    }
    // mouth open wide, calling
    f.sub(e(v(0.0, -2.05, -1.75), v(0.62, 0.6, 0.55)), 0.1);
    // a few peg teeth
    for sx in [-0.4, 0.0, 0.4] {
        let b = ps(v(sx, -2.25, -1.3));
        f.add(Cone(b, b - up_h * 0.3 * hs, rf(0.12 * hs), rf(0.08)), 0.03);
    }

    // shells over the coat: rows from the hem up, lips proud like scales
    let t_sh = fp(0.48, 0.68);
    let rib = fp(0.1, 0.14);
    let mut shells = Vec::new();
    let (axis_lo, axis_hi) = (v(pel[0], pel[1], hem_z + 0.4), pc(v(0.0, 0.3, 2.0)));
    let rows = 9;
    for i in 0..rows {
        let tt = i as f64 / (rows as f64 - 1.0);
        let ctr = axis_lo + (axis_hi - axis_lo) * tt;
        let n_ang = 15 - (4.0 * tt) as usize;
        for j in 0..n_ang {
            let a = (-195.0 + 210.0 * (j as f64 + 0.5 * (i % 2) as f64) / (n_ang as f64 - 0.5)).to_radians()
                + rng.uniform(-0.08, 0.08);
            let d = rp * v(a.cos(), -a.sin(), 0.0);
            // leave the front opening bare
            if d.dot(back) < -0.55 {
                continue;
            }
            let p = f.surface_point(ctr, d + v(0.0, 0.0, 0.15), 8.0);
            let Some(p) = p else { continue };
            shells.push((p, 1.0 - 0.25 * tt));
        }
    }
    // the hood: two rings round its back and crown
    for j in 0..22 {
        let a = TAU * (j % 12) as f64 / 12.0 + (if j >= 12 { 0.26 } else { 0.0 });
        let lift = if j < 12 { 0.2 } else { 1.1 };
        let d = rh * v(a.cos(), 0.7 + a.sin() * 0.5, lift + 0.3 * a.sin());
        let p = f.surface_point(hood_c, d, 6.0);
        if let Some(p) = p {
            if (p - hood_c).unit().dot(fwd_h) < 0.1 {
                shells.push((p, 0.75));
            }
        }
    }
    for sx in [-1.0, 1.0] {
        for t in [0.15, 0.45] {
            let q = js.sh[sx] + (js.elbow[sx] - js.sh[sx]) * t;
            for a in [0.0_f64, 2.1, 4.2] {
                let d = (js.elbow[sx] - js.sh[sx]).cross(v(a.cos(), a.sin(), 0.3)).unit();
                let p = f.surface_point(q, d, 4.0);
                if let Some(p) = p {
                    shells.push((p, 0.62));
                }
            }
        }
    }
    let mut sh_ops = Vec::new();
    for (p, sc) in shells.iter().copied() {
        let Some(nrm) = gradient(&f, p, 0.12) else { continue };
        let mut down = v(0.0, 0.0, -1.0) + nrm * nrm[2];
        if down.len() < 0.2 {
            down = nrm.cross(v(1.0, 0.0, 0.0));
        }
        let down = down.unit();
        let th = 24.0_f64.to_radians();
        let vs = down * th.cos() + nrm * th.sin();
        let n2 = nrm * th.cos() - down * th.sin();
        let u = vs.cross(n2).unit();
        let a2 = rng.uniform(1.0, 1.25) * sc;
        let kind = rng.unit();
        // scallop or cockle
        let ribs = if kind < 0.6 { 7.0 } else { 9.0 };
        let c = p + n2 * (t_sh * 0.5) + vs * 0.15;
        sh_ops.push(add(scallop(c, [u, vs, n2], a2, a2 * 0.95, t_sh, fp(0.3, 0.25) * sc, fp(ribs, 6.0), rib), 0.04));
    }
    f.apply_ops(&sh_ops);
    // limpets on the crown of the hood
    for q in [v(0.0, 0.2, 2.35), v(0.9, 0.7, 2.0), v(-0.9, 0.9, 2.0), v(0.2, 1.4, 1.95)] {
        let p = f.surface_point(hood_c, ps(q) - hood_c, 6.0);
        if let Some(p) = p {
            if let Some(nrm) = gradient(&f, p, 0.12) {
                f.add(Cone(p - nrm * 0.1, p + nrm * 0.45, 0.7, rf(0.22)), 0.08);
            }
        }
    }

    // river-weed hair hanging from under the hood
    for j in 0..7 {
        let a = (-50.0 + 100.0 * j as f64 / 6.0).to_radians();
        let r0 = ps(v(a.sin() * 1.7, -0.4 + a.sin().abs() * 0.6, 1.0));
        let dn = -up_h * (2.4 + rng.uniform(0.0, 1.2)) + rh * v(a.sin() * 0.6, 0.3, 0.0);
        let qs = spline(&[r0, r0 + dn * 0.5 + fwd_h * 0.15, r0 + dn], 3);
        f.add(Displace(taper(&qs, fp(0.3, 0.5), rf(fp(0.2, 0.42))), relief(&nz, 0.04, V3::splat(3.0)), 0.05), 0.12);
    }

    // strings of mussels hanging from the hem and the elbows
    let mut hangs = Vec::new();
    for j in 0..6 {
        let a = (-170.0 + 160.0 * j as f64 / 5.0).to_radians();
        let d = rp * v(a.cos(), -a.sin() * 0.9, 0.0);
        let p = f.surface_point(v(pel[0], pel[1], hem_z + 0.6), d, 6.0);
        if let Some(p) = p {
            hangs.push((p - d * 0.2, d, 1));
        }
    }
    for sx in [-1.0, 1.0] {
        let el = js.elbow[sx];
        hangs.push((el + v(0.0, 0.3, -0.5), v(sx * 0.4, 0.3, 0.0), 2));
    }
    let r_cord = cfg.r_haft(fp(0.25, 0.5));
    for (p0, d, n) in hangs {
        let d = d.unit();
        let p1 = p0 + d * 0.6 + v(0.0, 0.0, -1.0);
        f.add(Cone(p0, p1, r_cord, r_cord), 0.05);
        for m in 0..n {
            let side = if m % 2 == 1 { 1.0 } else { -1.0 };
            let c = p0 + (p1 - p0) * (0.45 + 0.55 * m as f64) + d * 0.35 * side;
            mussel(cfg, &mut f, c, (p1 - p0 + d * 0.6 * side).unit());
        }
    }

    // hands: right cupped beside its open mouth, left held out low, beckoning
    for (sx, palm, curl, spread) in [(-1.0, v(0.8, -0.2, 0.2), 48.0, 6.0), (1.0, v(0.0, 0.2, 1.0), 62.0, 12.0)] {
        f.apply_each(&hand(cfg, js.wrist[sx], js.hand[sx] - js.elbow[sx], palm, 0.66, spread, curl, 0.7));
    }
    // thin feet under the water
    for sx in [-1.0, 1.0] {
        let (an, tf) = (js.ankle[sx], js.toe[sx]);
        f.add(Ellipsoid(an + tf * 0.8 - v(0.0, 0.0, 0.4), v(0.7, 1.4, 0.5), M3::ID), 0.3);
    }
    let head_top = f.surface_point(hood_c, UP, 8.0).ok_or("no hood")?[2] - h;

    // clip to the base
    f.floor(h - 0.6);
    f.within(r_top - 0.3);
    let m_fig = largest(f.to_solid()?);

    // the burn: a rippled stream across the base, banks, stones, rushes and the dropped lantern
    let mut gops = Vec::new();
    let water = Noise3::new(0.9, SEED + 9);
    let stone = crust(SEED + 2, 0.15, 0.06, 1.2);
    let burn = move |p: V3| {
        // the burn's centre line, running across the base
        let yc = 1.2 + 0.18 * p[0];
        let hw = 5.4 + 0.6 * (p[0] * 0.35).sin();
        let top = w + 0.08 * water.at(p) + 0.06 * (p[0] * 2.2 + p[1] * 1.4).sin();
        ((p[1] - yc).abs() - hw).max((p[2] - top).max(h - 0.4 - p[2]))
    };

    gops.push(add(Func(burn, v(-r_top, -r_top, h - 0.5), v(r_top, r_top, w + 0.4)), 0.4));
    // ripple rings round the legs, the wake trailing downstream (+x)
    for sx in [-1.0, 1.0] {
        let an = js.ankle[sx];
        for (j, rr) in [1.4, 2.1].into_iter().enumerate() {
            gops.push(add(Ring(v(an[0] + 0.3 * j as f64, an[1], w + 0.1), UP, rr, rf(0.2)), 0.04));
        }
    }
    // ripples running downstream
    for j in 0..3 {
        gops.push(add(
            Ring(v(5.5 + 1.2 * j as f64, 2.4, w + 0.1), v(0.2, 0.0, 1.0).unit(), 0.9 + 0.4 * j as f64, rf(0.18)),
            0.03,
        ));
    }
    // far bank (+y): rushes and a mossy boulder; near bank (-y): pebbles and the lantern
    gops.push(add(Displace(Ellipsoid(v(-6.8, 8.4, h + 0.9), v(2.4, 1.8, 1.7), M3::ID), stone.clone(), 0.25), 0.3));
    for c in [(-3.2, 9.6), (-1.6, 10.0), (4.6, 9.0), (6.2, 8.2), (2.8, 10.2)] {
        let b = v(c.0, c.1, h);
        for _ in 0..3 {
            let tip = b + v(rng.uniform(-0.8, 0.8), rng.uniform(-0.4, 0.8), rng.uniform(3.5, 5.5));
            gops.push(add(Cone(b, tip, fp(0.3, 0.5), rf(0.2)), 0.05));
        }
    }
    // stepping stone
    gops.push(add(Displace(Ellipsoid(v(-6.8, 0.6, w - 0.2), v(1.8, 1.4, 0.55), M3::ID), stone.clone(), 0.15), 0.2));
    for (c, r) in [((3.4, -8.8), 0.7), ((-2.0, -9.6), 0.55), ((7.6, -5.4), 0.8), ((-8.6, -4.0), 0.75), ((0.6, -10.4), 0.5)] {
        gops.push(add(Displace(Ellipsoid(v(c.0, c.1, h + 0.2), v(r * 1.2, r, r * 0.7), M3::ID), stone.clone(), 0.1), 0.15));
    }
    // the dropped lantern, lying on its side on the near bank
    let lc = v(-4.6, -7.4, h + 1.1);
    let la = v(1.0, 0.35, 0.0).unit();
    // body
    gops.push(add(Cone(lc - la * 1.2, lc + la * 1.0, 1.05, 1.05), 0.05));
    // base
    gops.push(add(Cone(lc - la * 1.6, lc - la * 1.1, 1.25, 1.25), 0.05));
    // cap
    gops.push(add(Cone(lc + la * 1.0, lc + la * 2.2, 1.2, 0.35), 0.05));
    // frame bars round the glass
    for a in 0..4 {
        let ang = PI / 4.0 + a as f64 * PI / 2.0;
        let side = la.cross(UP).unit();
        let up = side.cross(la);
        let off = (side * ang.cos() + up * ang.sin()) * 1.1;
        gops.push(add(Cone(lc - la * 1.2 + off, lc + la * 1.0 + off, rf(0.24), rf(0.24)), 0.03));
    }
    // bail
    gops.push(add(Ring(lc + la * 2.5, la.cross(UP).unit(), 0.7, cfg.r_haft(fp(0.2, 0.5))), 0.03));
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(h - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(DIAM, Style::Rocky, SEED, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
