//! The body that Tiny dragons share (`_head_ops` and the first half of `build` in `detailed/faerie_dragon.py` and
//! `detailed/pseudodragon.py`): perched with the forefeet up on a stone, neck raised, tail curling round the base.
use crate::bases::base_dims;
use crate::geom::{interp, linspace, rot, v, M3, V3};
use crate::kits::common::{arange, grain};
use crate::kits::dragon::{scale_pass, Trunk};
use crate::kits::limbs::FlatCone;
use crate::kits::monster::imp;
use crate::kits::monster::kobold::catmull;
use crate::kits::monster::num::{arclen, gradient};
use crate::kits::place::frame;
use crate::kits::wing::{bend_out, spline_tube, Segment};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, cuts, sub, Cone, Displace, Ellipsoid, Field, Op, Sphere, Tube};
use crate::Cfg;
use std::f64::consts::PI;
use std::sync::Arc;

/// Short-snouted dragon head at hc looking along hf. Returns (body, cut, late, eyes, quiet): `body` is
/// the skull mass (scaled with the hide), `cut` the eye sockets, nostrils and lip line, `late` eyes,
/// fangs, horns, frills and crest; `quiet` capsules where the scale texture fades out.
#[allow(clippy::type_complexity)]
fn head_ops(cfg: &Cfg, hc: V3, hf: V3, hu: V3) -> (Vec<Op>, Vec<Op>, Vec<Op>, Vec<[V3; 2]>, Vec<(V3, V3, f64)>) {
    let hs = hf.cross(hu).unit();
    let hs = if hs[0] > 0.0 { hs } else { -hs };
    let pp = |q: V3| hc + hs * q[0] + hf * q[1] + hu * q[2];
    let mm = M3([hs, hf, hu]);
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r, mm);
    let t_fin = cfg.pick(0.66, 1.15);
    let (mut body, mut cut, mut late) = (Vec::new(), Vec::new(), Vec::new());
    body.push(add(ee(v(0.0, -0.2, 0.15), v(1.25, 1.3, 1.08)), 0.0)); // rounded cranium
    body.push(add(ee(v(0.0, 1.3, -0.25), v(0.82, 1.3, 0.66)), 0.55)); // muzzle
    body.push(add(ee(v(0.0, 2.35, -0.25), v(0.56, 0.48, 0.46)), 0.3)); // snout tip
    body.push(add(ee(v(0.0, 1.1, -0.72), v(0.74, 1.3, 0.4)), 0.3)); // lower jaw
    body.push(add(ee(v(0.0, -0.5, -0.75), v(0.8, 0.9, 0.7)), 0.5)); // throat
    body.push(add(Cone(pp(v(0.0, 2.3, 0.15)), pp(v(0.0, 0.2, 0.95)), 0.26, 0.4), 0.3)); // nasal ridge
    for sx in [-1.0, 1.0] {
        body.push(add(ee(v(sx * 0.62, 0.55, 0.62), v(0.46, 0.72, 0.3)), 0.3)); // brow ridge
        body.push(add(ee(v(sx * 0.85, 0.15, -0.35), v(0.5, 0.78, 0.55)), 0.4)); // cheek / jaw muscle
    }
    // big eyes under the brow, looking forward and out
    let mut eyes = Vec::new();
    for sx in [-1.0, 1.0] {
        let ec = pp(v(sx * 0.8, 0.62, 0.22));
        cut.push(add(Ellipsoid(ec + hs * sx * 0.1, v(0.42, 0.5, 0.38), mm), 0.08));
        late.push(add(Sphere(ec, cfg.pick(0.44, 0.56)), 0.04));
        eyes.push([ec, (hs * sx * 0.75 + hf * 0.6 + hu * 0.1).unit()]);
    }
    // nostrils on top of the snout tip
    for sx in [-1.0, 1.0] {
        cut.push(add(Sphere(pp(v(sx * 0.24, 2.62, 0.1)), cfg.pick(0.1, 0.17)), 0.03));
    }
    // closed mouth: a lip line from the snout round to a smiling corner under each cheek
    for sx in [-1.0, 1.0] {
        let lip = vec![
            pp(v(0.0, 2.78, -0.42)),
            pp(v(sx * 0.38, 2.45, -0.46)),
            pp(v(sx * 0.7, 1.4, -0.5)),
            pp(v(sx * 0.86, 0.35, -0.42)),
            pp(v(sx * 0.86, 0.05, -0.25)),
        ];
        cut.push(add(Tube::new(&catmull(&lip, 3), &vec![cfg.pick(0.06, 0.16); 13], false), 0.02));
    }
    // two small fangs over the lower lip
    for sx in [-1.0, 1.0] {
        let a = pp(v(sx * 0.4, 2.05, -0.42));
        late.push(add(Cone(a, a - hu * cfg.pick(0.42, 0.5) + hf * 0.04, cfg.pick(0.24, 0.36), cfg.tip(0.12)), 0.04));
    }
    // horns swept back from the top of the skull, with growth rings
    for sx in [-1.0, 1.0] {
        let (p0, p1, p2) = (pp(v(sx * 0.55, -0.35, 0.95)), pp(v(sx * 0.82, -1.45, 1.45)), pp(v(sx * 0.98, -2.75, 1.25)));
        let ctrl =
            linspace(0.0, 1.0, 5).map(|u| p0 * (1.0 - u).powi(2) + p1 * (2.0 * (1.0 - u) * u) + p2 * (u * u)).collect::<Vec<_>>();
        let (rb, tr) = (cfg.pick(0.4, 0.56), cfg.tip(0.17));
        let (nr, amp) = (cfg.pick(6.0, 3.0), cfg.pick(0.09, 0.05));
        let hr = |u: f64| {
            let base = tr + (rb - tr) * (1.0 - u.powi(2)).powf(0.7);
            base * (1.0 + amp * (0.5 + 0.5 * (2.0 * PI * nr * u).cos()) * (1.0 - u / 0.75).max(0.0))
        };
        let (tb, _) = spline_tube(&ctrl, hr, 16);
        late.push(add(tb, 0.1));
    }
    // fan frill behind each cheek: three webbed spines splaying back and out
    for sx in [-1.0, 1.0] {
        for j in 0..3 {
            let a = pp(v(sx * 0.95, -0.55, -0.35 + 0.33 * j as f64));
            let b = a + hs * sx * (0.55 + 0.1 * j as f64) - hf * (1.15 + 0.15 * j as f64) + hu * (-0.45 + 0.42 * j as f64);
            late.push(add(FlatCone::new(a, b, 0.5, cfg.pick(0.28, 0.32), t_fin, hu - hf * 0.3).rounded(0.3 * t_fin), 0.12));
            late.push(add(Cone(a, b + (b - a).unit() * 0.1, cfg.pick(0.2, 0.4), cfg.tip(0.14)), 0.05));
            // fin ray
        }
    }
    // short crest down the midline of the skull
    for j in 0..3 {
        let a = pp(v(0.0, -0.35 - 0.5 * j as f64, 1.05 - 0.12 * j as f64));
        let b = a + hu * (0.5 - 0.08 * j as f64) - hf * 0.45;
        late.push(add(FlatCone::new(a, b, 0.36, cfg.pick(0.18, 0.3), t_fin, hf).rounded(0.3 * t_fin), 0.08));
    }
    let quiet =
        vec![(pp(v(-0.8, 0.62, 0.22)), pp(v(0.8, 0.62, 0.22)), 0.45), (pp(v(0.0, 2.6, -0.45)), pp(v(0.0, 0.2, -0.45)), 0.5)];
    (body, cut, late, eyes, quiet)
}

/// Limb profile, thickened in FDM mode so the slim limbs of a Tiny creature stay above 1 mm.
fn pf(cfg: &Cfg, prof: &[[f64; 4]]) -> Vec<[f64; 4]> {
    let k = cfg.pick(1.0, 1.3);
    prof.iter().map(|&[t, w, d, o]| [t, w * k, d * k, o]).collect()
}

fn limb(cfg: &Cfg, a: V3, b: V3, front: V3, prof: &[[f64; 4]]) -> Segment {
    Segment::new(a, b, front, &pf(cfg, prof), cfg.pick(0.28, 0.5))
}

/// Sturdier metatarsus over the Imp foot's: a dragon's instep, thick enough to print at this scale.
fn instep(cfg: &Cfg, ops: &mut Vec<Op>, hock: V3, ball: V3, fwd: V3) {
    let f = v(fwd[0], fwd[1], 0.0).unit();
    let ax = (ball - hock).unit();
    let top = (-f + v(0.0, 0.0, 0.4)).perp(ax);
    ops.push(add(
        limb(
            cfg,
            hock,
            ball,
            top,
            &[[0.0, 0.46, 0.44, -0.03], [0.4, 0.42, 0.4, 0.0], [0.85, 0.5, 0.38, 0.0], [1.0, 0.55, 0.38, 0.0]],
        ),
        0.15,
    ));
}

/// What the wings, the tail's tip and the ground are added to.
pub struct Perched {
    pub f: Field,
    pub chest: V3,
    pub pelvis: V3,
    /// End of the tail and the way it points.
    pub tail: (V3, V3),
    /// The stone under the forefeet, for `Field::apply_ops`.
    pub stone: Vec<Op>,
    /// Coarse noise of the stone, for the pebbles.
    pub n2: Arc<Noise3>,
}

/// The dragon without wings and the tail's tip.
pub fn perched(cfg: &Cfg, seed: u64) -> Perched {
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.08);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 18.0), h);
    let n1 = Arc::new(Noise3::new(0.22, seed + 1));
    let n2 = Arc::new(Noise3::new(1.6, seed + 2));
    let n4 = Arc::new(Noise3::new(0.7, seed + 4));
    let tt = hh; // ground
    let up = v(0.0, 0.0, 1.0);
    let skin = {
        let (n1, n4) = (n1.clone(), n4);
        Arc::new(move |p: V3| 0.02 * n1.at(p) + 0.025 * n4.at(p)) // fine hide undulation under the scales
    };
    let hide = || {
        let skin = skin.clone();
        move |p: V3| skin(p)
    };
    // stone under the forefeet
    let rk_c = v(0.2, -4.5, tt + 0.75);
    let stone =
        vec![add(Displace(Ellipsoid(rk_c, v(2.9, 2.1, 1.35), rot(0.0, 0.0, 12.0)), grain([(0.22, &n2), (0.06, &n1)]), 0.3), 0.0)];
    // spine: back of the skull to the stinger
    let gz = cfg.pick(0.45, 0.82); // height of the grounded tail's axis
    let hc = v(0.3, -5.0, tt + 10.3);
    let hf = v(0.18, -1.0, -0.22).unit();
    let hu0 = v(0.3, 0.1, 1.0);
    let hu = (hu0 - hf * hu0.dot(hf)).unit();
    let ctrl = vec![
        hc - hf * 0.9 - hu * 0.25,
        v(0.05, -3.5, tt + 8.5),
        v(0.0, -2.9, tt + 6.8),
        v(0.0, -1.3, tt + 5.3),
        v(0.0, 0.8, tt + 4.5),
        v(0.0, 2.8, tt + 4.0),
        v(0.0, 4.6, tt + 2.8),
        v(0.3, 6.6, tt + 1.05),
        v(-1.5, 8.6, tt + gz + 0.05),
        v(-5.0, 8.9, tt + gz),
        v(-7.9, 6.3, tt + gz),
        v(-8.9, 2.4, tt + gz + 0.05),
        v(-8.5, -1.4, tt + 1.3),
        v(-7.4, -4.1, tt + 2.6),
    ];
    let rk = vec![0.82, 0.86, 1.02, 1.32, 1.28, 1.2, 0.98, 0.8, 0.7, 0.62, 0.55, 0.49, 0.44, 0.4];
    let rmin = cfg.pick(0.36, 0.64);
    let n_per = 8;
    let psp = catmull(&ctrl, n_per);
    let knots: Vec<f64> = (0..ctrl.len()).map(|i| i as f64).collect();
    let rsp: Vec<f64> =
        (0..psp.len()).map(|i| (interp(i as f64 / n_per as f64, &knots, &rk) * cfg.pick(1.0, 1.15)).max(rmin)).collect();
    let s_arc = arclen(&psp);
    let tsp = gradient(&psp).into_iter().map(|t| t.unit()).collect::<Vec<_>>();
    let mut dors = Vec::new();
    for (_, t) in psp.iter().copied().zip(tsp.iter().copied()) {
        let d = up - t * up.dot(t);
        dors.push(if d.len() > 1e-06 { d.unit() } else { v(0.0, 1.0, 0.0).unit() });
    }
    let mut ops = Vec::new();
    ops.push(add(Displace(Tube::new(&psp, &rsp, false), hide(), 0.04), 0.0));
    let chest = v(0.0, -1.3, tt + 5.0);
    let belly = v(0.0, 0.9, tt + 4.35);
    let pelvis = v(0.0, 2.9, tt + 3.95);
    ops.push(add(Ellipsoid(chest, v(1.7, 1.55, 1.65), rot(-25.0, 0.0, 0.0)), 0.8));
    ops.push(add(Ellipsoid(belly, v(1.55, 1.7, 1.42), M3::ID), 0.8));
    ops.push(add(Ellipsoid(pelvis, v(1.5, 1.4, 1.3), rot(20.0, 0.0, 0.0)), 0.8));
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(chest + v(sx * 1.15, -0.15, -0.35), v(0.65, 0.95, 0.9), M3::ID), 0.5)); // shoulders
                                                                                                       // shoulder blades
        ops.push(add(Ellipsoid(chest + v(sx * 0.75, 0.6, 1.1), v(0.6, 0.9, 0.4), rot(-20.0, 0.0, 0.0)), 0.4));
        ops.push(add(Ellipsoid(pelvis + v(sx * 1.15, -0.1, -0.45), v(0.8, 1.25, 1.05), M3::ID), 0.55));
        // haunches
    }
    let toe = cfg.pick(0.42, 0.5);
    // hind legs: crouched, feet flat on the ground
    for sx in [-1.0, 1.0] {
        let hip = pelvis + v(sx * 1.25, 0.0, -0.4);
        let knee = v(sx * 2.35, 1.0, tt + 2.35);
        let hock = v(sx * 2.15, 3.5, tt + 1.05);
        let ball = v(sx * 2.3, 1.75, tt + 0.42);
        let ok = bend_out(hip, knee, hock);
        let (th, sh_d) = ((knee - hip).unit(), (hock - knee).unit());
        ops.push(add(
            Displace(
                limb(
                    cfg,
                    hip,
                    knee,
                    ok,
                    &[
                        [0.0, 1.0, 0.98, -0.05],
                        [0.3, 0.9, 0.92, 0.1],
                        [0.7, 0.62, 0.62, 0.05],
                        [0.92, 0.46, 0.44, 0.0],
                        [1.0, 0.5, 0.46, -0.03],
                    ],
                ),
                hide(),
                0.04,
            ),
            0.4,
        ));
        // kneecap
        ops.push(add(Ellipsoid(knee + ok * 0.3 - th * 0.08, v(0.3, 0.22, 0.34), frame((th - sh_d).unit(), ok)), 0.12));
        let fs = ok.perp(sh_d);
        ops.push(add(
            Displace(
                limb(
                    cfg,
                    knee,
                    hock,
                    fs,
                    &[
                        [0.0, 0.5, 0.48, 0.0],
                        [0.2, 0.47, 0.58, -0.15],
                        [0.5, 0.38, 0.42, -0.08],
                        [0.85, 0.36, 0.36, 0.0],
                        [1.0, 0.39, 0.37, 0.0],
                    ],
                ),
                hide(),
                0.04,
            ),
            0.25,
        ));
        let oh = bend_out(knee, hock, ball);
        ops.push(add(Ellipsoid(hock + oh * 0.3, v(0.26, 0.26, 0.34), frame(oh, sh_d)), 0.12)); // heel point
        imp::foot(cfg, &mut ops, hock, ball, v(sx * 0.25, -1.0, 0.0), tt, toe);
        instep(cfg, &mut ops, hock, ball, v(sx * 0.25, -1.0, 0.0));
    }
    // forelegs: elbows tucked back, feet on the stone
    let t_rk = tt + 2.12;
    for sx in [-1.0, 1.0] {
        let sh = chest + v(sx * 1.2, -0.25, -0.4);
        let el = v(sx * 1.95, -0.55, tt + 3.2);
        let wr = v(sx * 1.55, -3.05, tt + 2.95);
        let ball = v(sx * 1.5, -4.15, tt + 2.28);
        let out = bend_out(sh, el, wr);
        let fd = (wr - el).unit();
        ops.push(add(
            Displace(
                limb(
                    cfg,
                    sh,
                    el,
                    -out,
                    &[[0.0, 0.66, 0.7, 0.0], [0.3, 0.56, 0.6, 0.05], [0.7, 0.42, 0.44, 0.03], [1.0, 0.4, 0.38, 0.0]],
                ),
                hide(),
                0.04,
            ),
            0.3,
        ));
        ops.push(add(
            Displace(
                limb(
                    cfg,
                    el,
                    wr,
                    -out,
                    &[[0.0, 0.44, 0.42, 0.0], [0.25, 0.5, 0.47, 0.05], [0.6, 0.41, 0.39, 0.02], [1.0, 0.39, 0.37, 0.0]],
                ),
                hide(),
                0.04,
            ),
            0.2,
        ));
        let oc = out.perp(fd);
        // olecranon
        ops.push(add(Ellipsoid(el + oc * 0.22, v(0.24, 0.22, 0.3), frame((fd + (sh - el).unit()).unit(), oc)), 0.1));
        imp::foot(cfg, &mut ops, wr, ball, v(sx * 0.15, -1.0, 0.0), t_rk, toe);
        instep(cfg, &mut ops, wr, ball, v(sx * 0.15, -1.0, 0.0));
    }
    // head and neck
    let (hbody, hcut, hlate, eyes, quiet) = head_ops(cfg, hc, hf, hu);
    ops.extend(hbody.into_iter().map(|o| Op { prim: Box::new(Box::new(Displace(o.prim, hide(), 0.04))), ..o }));
    f.apply_ops(&ops);
    f.apply_ops(&cuts(hcut));
    // scales and belly plates (at half pitch)
    if !cfg.fdm {
        // relief below a 0.4 mm nozzle's resolution; in FDM it only notches the slim limbs
        let s: Vec<f64> = s_arc.iter().map(|s| s * 2.0).collect();
        scale_pass(&mut f, &Trunk { p: &psp, r: &rsp, s: &s, t: &tsp, back: &dors }, &quiet, 0.5, seed);
    }
    // crisp head details, slit pupils
    f.apply_ops(&hlate);
    if !cfg.fdm {
        for [ec, d] in eyes.iter().copied() {
            let p = ec + d * 0.43; // resin eye radius 0.44
            f.apply_ops(&vec![sub(Cone(p - hu * 0.22, p + hu * 0.22, 0.06, 0.06), 0.02)]);
        }
    }
    // dorsal fins: neck, back and tail
    let t_fin = cfg.pick(0.66, 1.15);
    let mut fins = Vec::new();
    let s_end = s_arc[s_arc.len() - 1];
    for sv in arange(1.2, s_end * 0.34, 0.95) {
        let i = s_arc.partition_point(|s| *s < sv);
        let (p, t, d, rr) = (psp[i], tsp[i], dors[i], rsp[i]);
        let q = p + d * (rr * 0.65);
        let q2 = q + d * 3.0;
        let vals: Vec<f64> = linspace(0.0, 1.0, 60).map(|u| f.sample(q + (q2 - q) * u)).collect();
        let Some(j) = vals.windows(2).position(|w| w[0] < 0.0 && w[1] >= 0.0) else { continue };
        let hit = q + d * 3.0 * (j as f64 / 59.0);
        let ll = interp(sv / s_end, &[0.0, 0.15, 0.27, 0.34], &[0.6, 0.85, 0.9, 0.6]) * cfg.pick(1.0, 0.8);
        let base = hit - d * 0.25;
        let tip = base + d * ll * 0.85 + t * ll * 1.15; // swept well back, like a shark's dorsal
        fins.push(add(FlatCone::new(base, tip, 0.5 * ll + 0.32, cfg.pick(0.15, 0.3), t_fin, t).rounded(0.3 * t_fin), 0.12));
    }
    f.apply_ops(&fins);
    let end = psp[psp.len() - 1];
    let tail = (end, (end - psp[psp.len() - 4]).unit());
    Perched { f, chest, pelvis, tail, stone, n2 }
}

/// Toadstools, (place, height, radius of the cap), and pebbles.
pub fn ground(cfg: &Cfg, f: &mut Field, ring: &[([f64; 2], f64, f64)], n2: &Arc<Noise3>, rng: &mut Rng) {
    let up = v(0.0, 0.0, 1.0);
    let tt = base_dims(25.0).1;
    let mut ops = Vec::new();
    for (c, hgt, rc) in ring.iter().copied() {
        let b0 = v(c[0], c[1], tt);
        let top = b0 + v(0.15, 0.1, hgt);
        ops.push(add(Cone(b0, top, cfg.pick(0.34, 0.55), cfg.pick(0.28, 0.5)), 0.12)); // stalk
        ops.push(add(Ellipsoid(top + up * 0.15, v(rc, rc, (rc * 0.62).max(0.55)), M3::ID), 0.15));
        // cap
    }
    for (c, r) in [
        ([-6.0, -7.4], 0.6),
        ([-4.2, -8.6], 0.42),
        ([3.0, 9.4], 0.55),
        ([8.8, -1.0], 0.45),
        ([-3.4, 3.6], 0.5),
        ([2.0, -9.4], 0.4),
    ] {
        ops.push(add(
            Displace(
                Ellipsoid(v(c[0], c[1], tt + 0.15), v(r * 1.2, r, r * 0.7), rot(0.0, 0.0, rng.uniform(0.0, 180.0))),
                grain([(0.05, n2)]),
                0.05,
            ),
            0.15,
        ));
    }
    f.apply_ops(&ops);
    if !cfg.fdm {
        // gills under the toadstool caps
        let mut gills = Vec::new();
        for (c, hgt, rc) in ring.iter().copied() {
            let ctr = v(c[0] + 0.15, c[1] + 0.1, tt + hgt + 0.1);
            for k in 0..10 {
                let a = 2.0 * PI * k as f64 / 10.0;
                let d = v(a.cos(), a.sin(), 0.0);
                gills.push(sub(Cone(ctr + d * rc * 0.4 - up * 0.42, ctr + d * rc * 0.95 - up * 0.22, 0.04, 0.04), 0.02));
            }
        }
        f.apply_ops(&gills);
    }
}
