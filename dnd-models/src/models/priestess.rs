//! Village Priestess (#43), Medium, 25 mm base: a priestess standing still with her weight on her left leg,
//! head bowed a little over an open holy book that she holds out in both hands at the height of her waist.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::Style;
use crate::bases::base_dims;
use crate::bases::textured_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::V3;
use crate::geom::basis;
use crate::geom::linspace;
use crate::geom::v;
use crate::kits::bandit;
use crate::kits::biped;
use crate::kits::common;
use crate::kits::garb;
use crate::kits::garb::Dress;
use crate::kits::garb::Gown;
use crate::kits::human;
use crate::kits::place::Union;
use crate::kits::pose;
use crate::kits::pose::Joints;
use crate::kits::pose::Pose;
use crate::kits::pose::Sides;
use crate::kits::prims::Diff;
use crate::kits::prims::Disc;
use crate::kits::prims::Plane;
use crate::kits::prims::Plate;
use crate::kits::townsfolk;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Local;
use crate::sdf::Op;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::add;
use crate::sdf::sub;
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const CROWN: f64 = 30.2;
/// local y of the wimple's face opening (head frame, before head scale)
const OPEN_Y: f64 = -2.2;
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    crown: f64,
}

/// Open book centre and frame: columns = across the spread, up the page (away from her), normal.
fn book_frame(j: &Joints) -> (V3, M3) {
    let (s, rc) = (j.s, j.rc);
    let c = j.chest + rc * (v(0.0, -5.4, -4.3) * s);
    let nrm = (rc * v(0.0, -0.55, 1.0)).unit(); // tilted forward: she shows the open pages
    let ux = (rc * v(1.0, 0.0, 0.0)).unit();
    let uy = nrm.cross(ux);
    (c, M3([ux, uy, nrm]))
}

fn pose(h: f64) -> (Pose, f64) {
    let s: f64 = 1.0;
    let g = h - 0.15;
    let za = g + 1.35 * s;
    let mut p = Pose {
        scale: s,
        pelvis: v(0.0, 0.6, 0.0),
        pelvis_rot: v(0.0, 0.0, 5.0),
        chest_rot: v(3.0, 0.0, -5.0),
        head_rot: v(13.0, 0.0, 3.0),
        head_scale: 1.12,
        ankle: Sides(v(-1.6, 0.0, za), v(1.5, 0.4, za)),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        hand: Sides(v(-2.8, -4.0, h + 16.0), v(2.8, -4.0, h + 16.0)),
        elbow_pole: Sides(v(-0.6, 0.6, -1.0), v(0.6, 0.6, -1.0)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(0.0, 0.6, h + CROWN - (j0.crown[2] - j0.pelvis[2]));
    let j0 = p.solve();
    let (c, b) = book_frame(&j0);
    for sx in [-1.0, 1.0] {
        p.hand[sx] = c + b * v(sx * 2.55, 1.1, -0.75);
    }
    (p, g)
}

/// Over the naturalistic head: softly lowered upper lids, light cheek fullness, smile corners.
fn natural_face_ops(j: &Joints, p: &dyn Fn(V3) -> V3) -> Vec<Op> {
    let (s, rr) = (j.hs, j.rh);
    let e = |q: V3, r: V3| Ellipsoid(p(q), r * s, rr);
    let mut ops = vec![add(e(v(0.0, -1.85, 0.32), v(1.3, 0.4, 0.45)), 0.45)]; // smooth, feminine brow (no ridge)
    for sx in [-1.0, 1.0] {
        ops.push(add(e(v(sx * 0.62, -2.03, 0.12), v(0.38, 0.17, 0.14)), 0.05)); // lowered upper lid
        ops.push(add(Sphere(p(v(sx * 0.95, -1.62, -0.7)), 0.38 * s), 0.35)); // light cheek fullness
        ops.push(sub(Sphere(p(v(sx * 0.55, -2.22, -1.38)), 0.07 * s), 0.03)); // smile corner
    }
    ops
}

/// Gentle face: soft jaw, cheeks, full lips, a half smile, lowered lids. Returns ops.
fn face_ops(j: &Joints, p: &dyn Fn(V3) -> V3) -> Vec<Op> {
    let (s, rr) = (j.hs, j.rh);
    let e = |q: V3, r: V3| Ellipsoid(p(q), r * s, rr);
    // smooth forehead over the brow ridge
    // straight nose
    // full lips
    let mut ops = vec![
        add(e(v(0.0, -1.85, 0.3), v(1.4, 0.45, 0.55)), 0.5),
        add(Cone(p(v(0.0, -2.18, 0.1)), p(v(0.0, -2.55, -0.68)), 0.2 * s, 0.27 * s), 0.18),
        add(e(v(0.0, -2.12, -1.48), v(0.5, 0.24, 0.22)), 0.1),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(Sphere(p(v(sx * 0.95, -1.75, -0.75)), 0.5 * s), 0.4)); // soft cheeks
        ops.push(add(e(v(sx * 0.6, -2.02, 0.05), v(0.36, 0.2, 0.22)), 0.06)); // lowered lids over the eyes
    }
    let pts = linspace(-0.4, 0.4, 7).map(|x| p(v(x, -2.33 + 0.12 * x * x, -1.5 + 0.05 * x * x))).collect::<Vec<_>>();
    ops.extend(
        pts[..pts.len() - 1]
            .iter()
            .copied()
            .zip(pts[1..].iter().copied())
            .map(|(a, b)| sub(Cone(a, b, 0.055 * s, 0.055 * s), 0.03)),
    ); // mouth line
    ops
}

/// Wimple shell round the head, chin and throat, opened for the face; the veil down the back.
fn wimple_parts(jj: &Joints) -> (Vec<Op>, (V3, V3)) {
    let (s, rr) = (jj.hs, jj.rh);
    let p = |q: V3| jj.head + rr * (q * s);
    let e = |q: V3, r: V3| Ellipsoid(p(q), r * s, rr);
    // under the chin
    // onto the throat and shoulders
    let shell = Union(
        vec![
            Box::new(e(v(0.0, 0.3, 0.3), v(2.3, 2.55, 2.55))),
            Box::new(e(v(0.0, -0.6, -2.0), v(2.05, 1.95, 1.75))),
            Box::new(e(v(0.0, 0.2, -3.5), v(2.6, 2.4, 1.3))),
        ],
        0.7 * s,
    );
    let n_cut = (rr * v(0.0, -1.0, 0.18)).unit();
    let o_cut = p(v(0.0, OPEN_Y, 0.0));
    let cavity = e(v(0.0, -1.75, -0.45), v(1.45, 1.0, 1.82)); // the face oval, closing snugly under the chin
    let w = Diff(Diff(shell, Plane(o_cut, (-n_cut).unit()), 0.1 * s), cavity, 0.25 * s);
    let ops = vec![add(w, 0.2)];
    (ops, (o_cut, -n_cut))
}

/// Veil from the crown down the back to the shoulder blades: a soft slab with folds and a curved hem.
fn veil_ops(j: &Joints) -> Vec<Op> {
    let (s, r, rc) = (j.hs, j.rh, j.rc);
    let p = |q: V3| j.head + r * (q * s);
    let top = p(v(0.0, 0.9, 1.8));
    let mut ops = vec![add(Ellipsoid(p(v(0.0, 0.5, 0.9)), v(2.5, 2.6, 2.1) * s, r), 0.4)]; // over the crown
    let hem_z = j.chest[2] - 0.6 * s;
    for x in linspace(-2.3, 2.3, 7) {
        // tubular folds
        let a = top + r * v(x * 0.55, 0.6, 0.0) * s;
        let mut b = j.chest + rc * (v(x * 1.15, 2.6 - 0.12 * x * x, 0.0) * s);
        b[2] = hem_z + 0.25 * x * x;
        ops.push(add(Cone(a, b, 0.75 * s, 0.6 * s), 0.6));
    }
    ops
}

/// Rolled hem round the wimple's face opening (formerly hooded_stranger.hood_hem, whose signature
/// changed in that figure's realism pass): in the cut plane, find the band of hood material around the
/// opening along rays from its centre and lay a tube over the middle of the band.
fn wimple_hem(cfg: &Cfg, f: &mut Field, j: &Joints, plane: (V3, V3)) {
    let (s, r) = (j.hs, j.rh);
    let (o, n) = plane;
    let u = r * v(1.0, 0.0, 0.0);
    let vv = n.cross(u).unit();
    let c = o + n * 0.06 + vv * (-0.7 * s);
    let mut ring: Vec<(V3, f64)> = Vec::new();
    for a in linspace(0.0, 360.0, 41).collect::<Vec<_>>()[..linspace(0.0, 360.0, 41).collect::<Vec<_>>().len() - 1]
        .iter()
        .copied()
        .map(|t| t.to_radians())
    {
        let d = u * a.sin() + vv * a.cos();
        // the first run of samples inside the cloth
        let ts = common::arange(0.3, 6.0, f.h * 0.5).collect::<Vec<_>>();
        let inside = |t: &f64| f.sample(c + d * *t) < 0.0;
        let Some(i0) = ts.iter().position(inside) else { continue };
        let (t_in, t_out) = (ts[i0], *ts[i0..].iter().take_while(|t| inside(t)).last().expect("at least one"));
        let t_out = t_out.min(t_in + 1.6);
        ring.push((c + d * (t_in + t_out) / 2.0 - n * 0.04, cfg.pick(0.34, 0.62).max((t_out - t_in) / 2.0 + 0.1)));
    }
    for ((a, ra), (b, rb)) in
        ring.iter().copied().zip(ring.iter().copied().cycle().skip(1))
    {
        if (b - a).len() < 2.5 {
            f.add(Cone(a, b, ra, rb), 0.15);
        }
    }
}

/// Open book at c, frame B (across, up the page, normal).
fn open_book(cfg: &Cfg, f: &mut Field, c: V3, b: M3) -> Result<()> {
    let l = Local { c, r: b, s: 1.0 };
    let bt = cfg.pick(0.65, 0.6); // resin 0.65: the 0.45 mm board lip round the page block measured thin (#382)
    let (ww, hh) = (3.1, 2.2); // each page's width, half height
    for sx in [-1.0, 1.0] {
        let a = 12.0_f64.to_radians(); // each half rises toward the gutter
        let ra = M3([v(a.cos(), 0.0, sx * a.sin()), v(0.0, 1.0, 0.0), v(-sx * a.sin(), 0.0, a.cos())]);
        f.add(l.cuboid(v(sx * (ww / 2.0 + 0.05), 0.0, -0.25), v(ww / 2.0 + 0.12, hh + 0.12, bt / 2.0), 0.08, ra), 0.0); // board
        f.add(l.cuboid(v(sx * (ww / 2.0), 0.0, 0.12), v(ww / 2.0 - 0.05, hh - 0.02, 0.36), 0.12, ra), 0.05); // page block
        // pages bowing up toward the gutter
        f.add(l.cone(v(sx * 0.55, -hh + 0.1, 0.42), v(sx * 0.55, hh - 0.1, 0.42), 0.42, 0.42), 0.25);
        if !cfg.fdm {
            // page-edge lines on the fore-edge and the head and tail
            for z in [-0.02, 0.18, 0.36] {
                f.sub(l.cone(v(sx * (ww - 0.02), -hh + 0.3, z), v(sx * (ww - 0.02), hh - 0.3, z), 0.045, 0.045), 0.02);
            }
            // text: rows of short dashes on each page
            let nz = b * (ra * v(0.0, 0.0, 1.0));
            for row in linspace(-1.6, 1.6, 9) {
                let mut x0: f64 = 0.75;
                while x0 < ww - 0.45 {
                    let ln = 0.35 + 0.35 * ((row * 7.0 + x0 * 13.0) as usize % 3) as f64 / 2.0;
                    let x1 = (x0 + ln).min(ww - 0.4);
                    let pa = l.p(v(sx * x0, row, 0.0));
                    let pb = l.p(v(sx * x1, row, 0.0));
                    let qa = f.surface_point(pa - nz * 0.4, nz, 2.0).ok_or("no surface here")?;
                    let qb = f.surface_point(pb - nz * 0.4, nz, 2.0).ok_or("no surface here")?;
                    f.sub(Cone(qa - nz * 0.02, qb - nz * 0.02, 0.05, 0.05), 0.02);
                    x0 = x1 + 0.22;
                }
            }
        }
    }
    f.add(l.cone(v(0.0, -hh - 0.1, -0.35), v(0.0, hh + 0.1, -0.35), 0.45, 0.45), 0.1); // spine under the gutter
    // ribbon from the gutter hanging over the near edge
    let (w, t) = (cfg.fdm_min(0.5, 1.0), cfg.pick(0.6, 0.75));
    let pts =
        vec![l.p(v(0.1, -1.0, 0.5)), l.p(v(0.25, -hh - 0.1, 0.35)), l.p(v(0.35, -hh - 0.6, -1.0)), l.p(v(0.2, -hh - 0.7, -2.5))];
    for (aa, bb) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
        let m = basis(bb - aa, b.0[1]);
        f.add(Cuboid(aa.lerp(bb, 0.5), v(w / 2.0, t / 2.0, (bb - aa).len() / 2.0 + 0.1), 0.1, m), 0.06);
    }
    Ok(())
}

/// Sun disc: a disc with a domed boss and twelve rays.
fn sun_symbol(cfg: &Cfg, f: &mut Field, c: V3, nrm: V3, up: V3) -> V3 {
    let nrm = nrm.unit();
    let u = up.cross(nrm).unit();
    let vv = nrm.cross(u);
    let t = cfg.pick(0.5, 0.8);
    f.add(Disc(c, nrm.unit(), 0.8, t / 2.0, 0.15), 0.05);
    f.add(Sphere(c + nrm * t * 0.35, 0.48), 0.06);
    for i in 0..12 {
        let a = 2.0 * PI * i as f64 / 12.0;
        let l = if i % 2 == 0 { 1.45 } else { 1.15 };
        let d = u * a.cos() + vv * a.sin();
        let e = nrm.cross(d);
        f.add(Plate::new(c, d, e, &[(0.6, -0.28), (l, 0.0), (0.6, 0.28)], cfg.pick(0.42, 0.8)).rounded(0.08), 0.04);
    }
    if !cfg.fdm {
        f.add(Ring(c + nrm * t * 0.5, nrm.unit(), 0.68, 0.1), 0.02);
    }
    c + vv * 1.0
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 43;
    let mut st = State::default();
    let dd = DIAM;
    let (_r_b, hh, r_top) = base_dims(dd);
    let h = cfg.vox(0.11);
    let (p, g) = pose(hh);
    let jj = p.solve();
    let s = jj.s;
    let (hs, _rh, rc, rp) = (jj.hs, jj.rh, jj.rc, jj.rp);
    let pel = jj.pelvis;
    let up_c = rc * v(0.0, 0.0, 1.0);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    let mut ops = pose::torso(&jj, 0.2, 0.92);
    // drop the clothed kit's round deltoid balls (they read as padded shoulders on her); the kit arm's
    // deltoid heads and the sloped-shoulder ellipsoid below shape the shoulder instead
    ops.retain(|o| {
        let (lo, hi) = o.prim.bbox();
        [-1.0, 1.0].iter().all(|&sx| ((lo + hi) / 2.0 - jj.sh[sx]).len() > 1e-6)
    });
    ops.extend(bandit::torso_extra_ops(&jj)); // trapezius slopes from the neck to the shoulders
    let pc = |q: V3| jj.chest + rc * (q * s);
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(pc(v(sx * 1.3, -1.35, -0.35)), v(1.15, 0.9, 1.0) * s, rc), 0.7)); // bust
    }
    ops.push(add(Ellipsoid(pc(v(0.0, 0.3, 1.75)), v(4.2, 1.85, 1.25) * s, rc), 1.0)); // sloped shoulders
    for sx in [-1.0, 1.0] {
        ops.extend(bandit::arm_ops(&jj, sx, 0.88, false));
    }
    let (hb, hd): (Vec<Op>, Vec<Op>);
    let pp = |q: V3| jj.on_head(q);
    let face: Vec<Op>;
    if cfg.fdm {
        // FDM: the earlier head; the naturalistic lids and lip cuts fall below 1 mm
        (hb, hd) = pose::head(cfg, &jj, false, true, 0.9, false);
        face = face_ops(&jj, &pp);
    } else {
        (hb, hd) = bandit::head_ops(cfg, &jj, false, true, 0.82, 0.0, false);
        face = natural_face_ops(&jj, &pp);
    }
    let (wimple, plane) = wimple_parts(&jj);
    let veil = veil_ops(&jj);
    let waist = pel + rp * (v(0.0, 0.0, 1.6) * s);
    let under = Gown::new(
        Dress {
            c: v(pel[0], pel[1] - 0.05, 0.0),
            rx: 2.9 * s,
            ry: 2.45 * s,
            z_top: waist[2] + 0.5,
            z_bot: g - 0.15,
            flare: 0.17,
            folds: (0.2, 15.0),
            hem_amp: 0.12,
            bead: 0.28,
            back_bulge: 0.3,
        },
        0.0,
        seed,
        0.0,
        (0.0, 0.0),
    );
    let z_over = hh + 4.3;
    let over = Gown::new(
        Dress {
            c: v(pel[0], pel[1] - 0.05, 0.0),
            rx: 3.15 * s,
            ry: 2.7 * s,
            z_top: waist[2] + 0.8,
            z_bot: z_over,
            flare: 0.2,
            folds: (0.28, 11.0),
            hem_amp: 0.22,
            bead: 0.32,
            back_bulge: 0.45,
        },
        0.0,
        seed + 1,
        0.0,
        (0.0, 0.0),
    );
    let (bc, bb) = book_frame(&jj);
    let (los, his) = townsfolk::bounds(&[&ops, &hb, &hd, &face, &wimple, &veil], &[&under, &over]);
    let (mut lo, mut hi) = ((los) - V3::splat(1.2), (his) + V3::splat(1.2));
    lo[0] = lo[0].min(-r_top);
    lo[1] = lo[1].min(-r_top);
    hi[0] = hi[0].max(r_top);
    hi[1] = hi[1].max(r_top);
    lo[2] = lo[2].max(hh - 1.0);
    let mut f = Field::new(lo, hi, h);
    townsfolk::apply_padded(&mut f, &ops, 2.5);
    f.add(&under, 0.6);
    f.add(&over, 0.5);
    // pointed shoes peeking out under the hem
    for (_sx, V3([x, y, yaw])) in [(1.0, v(1.6, -4.5, 14.0)), (-1.0, v(-1.7, -4.7, -16.0))] {
        let fw = v(yaw.to_radians().sin(), -yaw.to_radians().cos(), 0.0);
        let c0 = v(x, y, hh + 0.5);
        f.add(Ellipsoid(c0, v(0.8, 1.2, 0.55), basis(v(0.0, 0.0, 1.0), fw)), 0.3);
        biped::tube(&mut f, &[c0 + fw * 0.7, c0 + fw * 1.45 + v(0.0, 0.0, 0.05)], &[0.52, cfg.r_feature(0.34)], 0.2, false);
    }
    // bell sleeves with hollow turned cuffs
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (jj.sh[sx], jj.elbow[sx], jj.wrist[sx]);
        let ax = (wr - el).unit();
        let cuff = wr - ax * 0.15;
        f.add(Cone(sh.lerp(el, 0.3), el, 1.08 * s, 1.0 * s), 0.9); // starts below the shoulder: no ball on top
        f.add(Cone(el - ax * 0.4, cuff, 1.05 * s, 1.6 * s), 0.4);
        f.add(Cone(el.lerp(cuff, 0.25) + v(0.0, 0.0, -0.4), cuff + v(0.0, 0.0, -2.1) * s - ax * 0.4, 0.7 * s, 0.85 * s), 0.7); // drape
        f.sub(Cone(cuff - ax * 0.7, cuff + ax * 2.0, cfg.pick(0.85, 0.7) * s, cfg.pick(1.1, 0.9) * s), 0.3);
        f.add(Ring(cuff - ax * 0.15, ax.unit(), 1.5 * s, cfg.r_feature(0.3 * s)), 0.12);
        f.add(Cone(wr - ax * 1.2, wr + ax * 0.55, 0.55 * s, 0.5 * s), 0.15); // slender wrist
    }
    garb::cloth_noise(&mut f, seed, 0.04, 1.4, &[(jj.head, 3.0 * hs), (bc, 3.5)]);
    // embroidered band round the over-robe hem: two cords, a zigzag, lozenges
    let zc = z_over + 0.95;
    let mut rings: Vec<Vec<V3>> = Vec::new();
    for dz in [-0.42, 0.42] {
        let rg =
            pose::surface_ring(&f, v(pel[0], pel[1] - 0.05, zc + dz), v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0), 60, 0.0, 9.0, None);
        for (aa, b) in rg.iter().copied().zip(rg.iter().copied().cycle().skip(1)) {
            if (b - aa).len() < 1.5 {
                f.add(Cone(aa, b, cfg.r_feature(0.17), cfg.r_feature(0.17)), 0.14);
            }
        }
        rings.push(rg);
    }
    let mut zig: Vec<V3> = Vec::new();
    for (i, a) in common::arange(-180.0, 180.0, 7.5).map(|t| t.to_radians()).enumerate() {
        let d = v(a.sin(), -a.cos(), 0.0);
        let q = f
            .surface_point(v(pel[0], pel[1] - 0.05, zc + (if i % 2 != 0 { 0.2 } else { -0.2 })), d, 9.0)
            .ok_or("no surface here")?;
        zig.push(q - d * 0.05);
    }
    if !cfg.fdm {
        for (aa, b) in zig.iter().copied().zip(zig.iter().copied().cycle().skip(1)) {
            if (b - aa).len() < 1.2 {
                f.add(Cone(aa, b, 0.14, 0.14), 0.1);
            }
        }
        for a in common::arange(-180.0, 180.0, 15.0).map(|t| (t + 3.75).to_radians()) {
            let d = v(a.sin(), -a.cos(), 0.0);
            let q = f.surface_point(v(pel[0], pel[1] - 0.05, zc), d, 9.0).ok_or("no surface here")?;
            let nq = human::grad(&f, q);
            let uu = v(0.0, 0.0, 1.0).cross(nq).unit();
            let mut mm = M3([uu, v(0.0, 0.0, 1.0) - nq * nq[2], nq]);
            mm.0[1] = mm.0[1].unit();
            f.add(
                Plate::new(
                    q,
                    (uu + mm.0[1]) / 2.0_f64.sqrt(),
                    (mm.0[1] - uu) / 2.0_f64.sqrt(),
                    &[(-0.2, -0.2), (0.2, -0.2), (0.2, 0.2), (-0.2, 0.2)],
                    0.34,
                )
                .rounded(0.1),
                0.1,
            );
        }
    }
    // girdle: knotted cord, tasselled ends hanging on her right
    let belt = pose::surface_ring(&f, waist, rp * v(0.0, 0.0, 1.0), rp * v(0.0, -1.0, 0.0), 40, 0.12, 12.0, None);
    for (aa, b) in belt.iter().copied().zip(belt.iter().copied().cycle().skip(1)) {
        if (b - aa).len() < 1.5 {
            f.add(Cone(aa, b, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.08);
        }
    }
    let kd = rp * v(-0.5, -1.0, 0.0).unit();
    let kq = f.surface_point(waist, kd, 8.0).ok_or("no surface here")?;
    f.add(Sphere(kq + kd * 0.3, 0.5), 0.1);
    for (j, ox) in [-0.4, 0.3].into_iter().enumerate() {
        let mut pts = vec![kq + kd * 0.3];
        for dz in linspace(1.0, 5.5 - 1.2 * j as f64, 5) {
            let o = waist - v(0.0, 0.0, dz) + rp * v(ox - 0.35, 0.0, 0.0);
            let q2 = f.surface_point(o, kd, 9.0).ok_or("no surface here")?;
            pts.push(q2 + human::grad(&f, q2) * 0.3);
        }
        biped::tube(&mut f, &pts, &[cfg.r_feature(0.28)], 0.08, false);
        let e = pts[pts.len() - 1];
        f.add(Cone(e, e - v(0.0, 0.0, 0.9), 0.38, 0.5), 0.08); // tassel
        if !cfg.fdm {
            for a in (0..6).map(|i| (2.0 * PI) * i as f64 / 6.0) {
                f.sub(
                    Cone(
                        e - v(0.0, 0.0, 0.3) + v(a.cos(), a.sin(), 0.0) * 0.47,
                        e - v(0.0, 0.0, 1.0) + v(a.cos(), a.sin(), 0.0) * 0.55,
                        0.06,
                        0.06,
                    ),
                    0.02,
                );
            }
        }
    }
    // stole: round the back of the neck, over the shoulders, down the front to below the knees
    let (w_st, t_st) = (1.15 * s, cfg.fdm_min(0.5, 0.8));
    for sx in [-1.0, 1.0] {
        let mut pts: Vec<V3> = Vec::new();
        for z in linspace(2.4, -4.3, 14) {
            // down the chest
            let x = sx * (1.05 - 0.05 * z);
            let q = f
                .surface_point(pc(v(x, 0.4, z)), (fwd_c + up_c * 0.0_f64.max((z - 1.6) * 0.5)).unit(), 7.0)
                .ok_or("no surface here")?;
            pts.push(q);
        }
        for z in linspace(waist[2] - 1.0, z_over + 3.0, 12) {
            // down the skirt
            let q = f.surface_point(v(pel[0] + sx * 1.15, pel[1], z), v(0.0, -1.0, 0.0), 9.0).ok_or("no surface here")?;
            pts.push(q);
        }
        let neck_back = jj.neck + rc * (v(sx * 1.05, 1.0, -0.3) * s);
        let pts = {
            let mut all: Vec<V3> = vec![neck_back + up_c * 0.2, jj.sh[sx] * 0.0 + pc(v(sx * 1.45, 0.4, 2.85))];
            all.extend(pts);
            all
        };
        let mut dense: Vec<V3> = Vec::new();
        for (aa, b) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
            let n = 1.max(((b - aa).len() / 0.4) as usize);
            dense.extend(common::arange(0.0, n as f64, 1.0).map(|t| t / n as f64).map(|t| aa.lerp(b, t)));
        }
        dense.push(pts[pts.len() - 1]);
        for (aa, b) in dense[..dense.len() - 1].iter().copied().zip(dense[1..].iter().copied()) {
            let m = aa.lerp(b, 0.5);
            let nq = if f.sample(m) < 0.6 { human::grad(&f, m) } else { fwd_c };
            let mm = basis(b - aa, nq);
            f.add(Cuboid(m + nq * 0.12, v(w_st / 2.0, t_st / 2.0, (b - aa).len() / 2.0 + 0.2), 0.13, mm), 0.14);
        }
        let e = pts[pts.len() - 1];
        let nq = human::grad(&f, e);
        let uu = v(0.0, 0.0, 1.0).cross(nq).unit();
        let mm = M3([uu, v(0.0, 0.0, 1.0), nq]);
        f.add(Cuboid(e + nq * 0.12 - v(0.0, 0.0, 0.4), v(w_st / 2.0 + 0.12, 0.55, t_st / 2.0), 0.1, mm), 0.08); // widened end
        // embroidered cross near the end
        let cc = e + nq * (0.12 + t_st / 2.0) + v(0.0, 0.0, 0.7);
        f.add(Cuboid(cc, v(0.16, 0.5, cfg.fdm_min(0.14, 0.4)), 0.06, mm), 0.08);
        f.add(Cuboid(cc + v(0.0, 0.0, 0.12), v(0.38, 0.16, cfg.fdm_min(0.14, 0.4)), 0.06, mm), 0.08);
        for t in linspace(-0.45, 0.45, 5) {
            // fringe
            let a0 = e + nq * 0.1 + uu * t * w_st - v(0.0, 0.0, 0.9);
            f.add(Cone(a0, a0 - v(0.0, 0.0, 0.75) + nq * 0.05, cfg.r_feature(0.2), cfg.r_feature(0.18)), 0.04);
        }
    }
    // holy symbol on a cord at the breastbone
    let sc = f.surface_point(pc(v(0.0, 0.0, 0.3)), fwd_c, 6.0).ok_or("no surface here")?;
    let nq = human::grad(&f, sc);
    let top = sun_symbol(cfg, &mut f, sc + nq * 0.35, nq, up_c);
    let mut cord: Vec<V3> = Vec::new();
    for a in linspace(-1.0, 1.0, 13) {
        let q = f
            .surface_point(
                pc(v(2.1 * (a * 1.2).sin(), 0.3, 2.6 - 2.2 * (a * PI / 2.0).cos().powf(1.3))),
                (fwd_c + up_c * 0.4).unit(),
                6.0,
            )
            .ok_or("no surface here")?;
        cord.push(q + human::grad(&f, q) * 0.1);
    }
    let mid = cord.len() / 2;
    biped::tube(
        &mut f,
        &{
            let mut all: Vec<V3> = cord[..mid].to_vec();
            all.extend(vec![top]);
            all.extend(cord[mid + 1..].to_vec());
            all
        },
        &[cfg.r_feature(0.15)],
        0.04,
        false,
    );
    // head, face, wimple, veil
    f.apply_each(&veil);
    f.apply_each(&wimple);
    wimple_hem(cfg, &mut f, &jj, plane);
    townsfolk::apply_padded(&mut f, &hb, 0.5);
    townsfolk::apply_padded(&mut f, &hd, 0.5);
    f.apply_each(&face);
    // band across the brow over the wimple
    let band =
        linspace(-1.9, 1.9, 15).map(|a| pp(v(a.sin() * 2.42, -a.cos() * 2.6 + 0.35, 1.25 - 0.25 * a.cos()))).collect::<Vec<_>>();
    for (aa, b) in band[..band.len() - 1].iter().copied().zip(band[1..].iter().copied()) {
        f.add(Cone(aa, b, cfg.r_feature(0.36 * hs), cfg.r_feature(0.36 * hs)), 0.1);
    }
    // the book and her hands under its lower corners, thumbs on the pages
    open_book(cfg, &mut f, bc, bb)?;
    let lb = Local { c: bc, r: bb, s: 1.0 };
    for sx in [-1.0, 1.0] {
        let wr = jj.wrist[sx];
        let palm = lb.p(v(sx * 2.55, 1.1, -0.75));
        f.add(Cone(wr, palm, 0.5 * s, 0.6 * s), 0.25);
        f.add(lb.ball(v(sx * 2.55, 1.0, -0.72), v(0.85, 1.0, 0.36)), 0.2); // palm under the board
        for (_i, y) in [0.45, 0.0, -0.45, -0.85].into_iter().enumerate() {
            // fingers curled round the outer edge
            biped::tube(
                &mut f,
                &[lb.p(v(sx * 2.75, y, -0.75)), lb.p(v(sx * 3.45, y + 0.05, -0.55)), lb.p(v(sx * 3.42, y + 0.1, 0.05))],
                &[cfg.pick(0.25, 0.5)],
                0.08,
                false,
            );
        }
        biped::tube(
            &mut f,
            &[lb.p(v(sx * 2.05, 1.75, -0.45)), lb.p(v(sx * 2.0, 1.95, 0.35)), lb.p(v(sx * 1.85, 1.35, 0.72))],
            &[0.3, 0.27, cfg.pick(0.25, 0.5)],
            0.1,
            false,
        ); // thumb over the page
    }
    veil_hem(cfg, &mut f, &jj)?;
    f.apply_each(&base_props(cfg, hh, seed));
    f.map(|w, dist| dist.max(hh - 0.6 - w[2]));
    let m_body = f.to_solid()?;
    st.crown = jj.crown[2] - hh;
    let base = textured_base(dd, Style::Flagstone, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", st.crown)])
}

/// A weighted, beaded hem along the veil's lower edge and two deeper folds down its back.
fn veil_hem(cfg: &Cfg, f: &mut Field, j: &Joints) -> Result<()> {
    let (s, rc) = (j.s, j.rc);
    let bkd = rc * v(0.0, 1.0, 0.0);
    let hem_z = j.chest[2] - 0.6 * s;
    let mut pts: Vec<V3> = Vec::new();
    for x in linspace(-2.4, 2.4, 13) {
        let mut o = j.chest + rc * (v(x * 1.15, 0.0, 0.0) * s);
        o[2] = hem_z + 0.25 * (x * 1.0).powi(2) * 1.0 + 0.35;
        let q = f.surface_point(o, bkd, 7.0).ok_or("no surface here")?;
        pts.push(q);
    }
    for (a, b) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
        if (b - a).len() < 1.6 {
            f.add(Cone(a, b, cfg.r_feature(0.24), cfg.r_feature(0.24)), 0.08);
        }
    }
    Ok(())
}

/// An iron pricket candlestick with a dripping candle and a small offering bowl.
fn base_props(cfg: &Cfg, h: f64, _seed: u64) -> Vec<Op> {
    let mut ops: Vec<Op> = Vec::new();
    let c = v(-6.4, -4.6, h);
    for a in V3(v(90.0, 210.0, 330.0).0.map(f64::to_radians)).0.into_iter() {
        // three splayed feet
        let d = v(a.cos(), a.sin(), 0.0);
        ops.push(add(Cone(c + v(0.0, 0.0, 0.9), c + d * 1.4 + v(0.0, 0.0, 0.2), 0.32, 0.3), 0.1));
    }
    ops.push(add(Cone(c + v(0.0, 0.0, 0.6), c + v(0.0, 0.0, 3.0), 0.36, 0.3), 0.1)); // stem
    ops.push(add(Sphere(c + v(0.0, 0.0, 1.6), 0.5), 0.1)); // knop
    ops.push(add(Cone(c + v(0.0, 0.0, 2.9), c + v(0.0, 0.0, 3.25), 0.55, 1.05), 0.08)); // drip pan
    ops.push(add(Cone(c + v(0.0, 0.0, 3.2), c + v(0.0, 0.0, 6.2), 0.6, 0.55), 0.06)); // candle
    ops.push(sub(Sphere(c + v(0.0, 0.0, 6.5), 0.42), 0.1)); // shallow melted dip (a cup leaves a thin rim)
    ops.push(add(Cone(c + v(0.0, 0.0, 5.8), c + v(0.0, 0.0, 6.6), 0.3, 0.28), 0.04)); // wick (a stub; a finer one measures thin)
    if !cfg.fdm {
        for (a, ln) in [(0.4_f64, 1.6), (2.3, 0.9), (4.0, 2.2)] {
            // wax drips down the candle
            let d = v(a.cos(), a.sin(), 0.0);
            ops.push(add(Cone(c + d * 0.55 + v(0.0, 0.0, 6.1), c + d * 0.6 + v(0.0, 0.0, 6.1 - ln), 0.28, 0.32), 0.08));
        }
    }
    let b = v(6.6, -4.4, h);
    ops.push(add(Ellipsoid(b + v(0.0, 0.0, 0.55), v(1.35, 1.35, 0.7), M3::ID), 0.2)); // bowl
    ops.push(sub(Ellipsoid(b + v(0.0, 0.0, 1.1), v(0.95, 0.95, 0.55), M3::ID), 0.1)); // hollow
    ops.push(add(Ring(b + v(0.0, 0.0, 1.05), v(0.0, 0.0, 1.0).unit(), 1.1, cfg.r_feature(0.22)), 0.06)); // rim
    for (x, y) in [(-0.25, 0.1), (0.3, -0.15), (0.0, 0.35)] {
        // three loaves/fruit offerings
        ops.push(add(Sphere(b + v(x, y, 1.0), 0.36), 0.06));
    }
    ops
}
