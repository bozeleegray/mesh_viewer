//! Snow-Block Dome House (2x2). Pieces: base, dome.
use crate::geom::{linspace, v};
use crate::kits::arctic_village::{ext_y, fur, snow_cap, vault_cs};
use crate::kits::desert::{course_grooves, dome_cavity, lip_gap, ring_lip, xprism};
use crate::kits::village::{arange, at, bx, cyl, cyl_x, diff, hull, make_room, rod, section, sphere, union};
use crate::kits::village_terrain::{SNOW, snow_plate};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::JoinType;
use std::f64::consts::PI;

const G: f64 = 25.4;
const DX: f64 = 0.0;
const DY: f64 = 4.0;
const RO: f64 = 19.0;
const RI: f64 = 16.2;
/// dome eave radius (1 mm overhang so the wall outside the lip groove is >= 2.3 mm)
const RD: f64 = RO + 1.0;
const ZS: f64 = SNOW + 7.0;
/// dome vertical semi-axis
const CZ: f64 = 15.0;
/// tunnel half-widths
const TW_I: f64 = 4.3;
/// tunnel half-widths
const TW_O: f64 = 6.5;
/// outer vault arc centre
const TUN_ZO: f64 = SNOW + 11.4 - TW_O;
/// inner vault arc centre
const TUN_ZI: f64 = SNOW + 9.0 - TW_I;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 189;
    let mut rng = Rng::new(seed);
    let keep = union(&[
        cyl(DX, DY, 0.0, 21.0, 40.0, cfg.seg(64)),
        bx(-8.0, 8.0, -27.0, -10.0, 0.0, 40.0),
        cyl(8.0, -18.0, 0.0, 9.0, 40.0, cfg.seg(48)),
    ]);
    let plate = snow_plate(cfg, G, &mut rng, &keep, 4, 3, None);
    let sg = cfg.seg(128);
    let ring = &cyl(DX, DY, SNOW - 0.3, RO, ZS - SNOW + 0.3, sg) - &cyl(DX, DY, SNOW - 1.0, RI, ZS - SNOW + 3.0, sg);
    let ring = diff(
        &ring,
        &course_grooves(cfg, RO, SNOW - 0.6, ZS, &mut rng, 2.6).into_iter().map(|c| c.translate(DX, DY, 0.0)).collect::<Vec<_>>(),
    );
    let house = union(&[ring, tunnel(cfg)]);
    // doorway through the ring wall (flat-topped, 0.8 mm below the lip) and the full vault outside it
    let icut = ext_y(vault_cs(cfg, TW_I, TUN_ZI, SNOW), -30.0, -9.0);
    let clip = &icut ^ &bx(-10.0, 10.0, -40.0, 0.0, 0.0, ZS - 1.4);
    let outside = &icut - &cyl(DX, DY, 0.0, RO, 40.0, sg);
    let house = diff(&house, &[clip, outside]);
    let lip = ring_lip(cfg, RI, ZS, 0.0, None).translate(DX, DY, 0.0);
    let wb = windbreak(cfg);
    let drifts = [-1.0, 1.0].into_iter().map(|sx| snow_cap(cfg, sx * 7.8, -23.3, SNOW - 0.1, 2.4, 1.6, 1.4)).collect::<Vec<_>>();
    // detail pass
    let yard = vec![sled(cfg, -17.0, -19.6, 8.0), block_stack(cfg, 15.4, 19.6, -40.0)];
    let base = union(&[vec![plate, house, lip, interior(cfg, &mut rng), wb], drifts, yard].concat());
    let base = &base ^ &bx(-G, G, -G, G, 0.0, 200.0);

    let mut pieces = vec![("base", base), ("dome", &dome(cfg) ^ &bx(-G, G, -G, G, 0.0, 200.0))];
    make_room(&mut pieces, "dome", "base", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

fn ellipsoid(cfg: &Cfg, ro: f64, cz: f64) -> Manifold {
    let e = sphere(1.0, cfg.seg(96)).scale(ro, ro, cz).translate(DX, DY, ZS);
    &e ^ &bx(DX - ro - 1.0, DX + ro + 1.0, DY - ro - 1.0, DY + ro + 1.0, ZS, ZS + cz + 1.0)
}

fn tunnel(cfg: &Cfg) -> Manifold {
    let outer = ext_y(vault_cs(cfg, TW_O, TUN_ZO, SNOW - 0.3), -24.0, -12.0);
    // butts against the dome with a gap
    let outer = &outer - &ellipsoid(cfg, RD + 0.4, CZ + 0.4);
    let gw = cfg.pick(0.5, 0.8);
    let d = cfg.pick(0.35, 0.6);
    let ocs = vault_cs(cfg, TW_O, TUN_ZO, SNOW - 0.3);
    let mut cuts = Vec::new();
    let rr = cfg.pick(0.3, 0.45);
    for (k, y) in arange(-24.0 + 3.0, -14.0, 3.0).into_iter().enumerate() {
        let shell = &ocs.offset(1.0, JoinType::Round, 2.0, 0) - &ocs.offset(-d, JoinType::Round, 2.0, 0);
        cuts.push(ext_y(shell, y, y + gw));
        for &a in if k % 2 == 0 { &[22.5_f64, 67.5, 112.5, 157.5][..] } else { &[45.0, 90.0, 135.0] } {
            let px = TW_O * a.to_radians().cos();
            let pz = TUN_ZO + TW_O * a.to_radians().sin();
            cuts.push(rod(v(px, y + gw, pz), v(px, y + 3.0, pz), rr, cfg.seg(8)));
        }
    }
    diff(&outer, &cuts)
}

fn bench(cfg: &Cfg) -> Manifold {
    let poly =
        vec![[DY - 2.0, SNOW - 0.1], [DY + 30.0, SNOW - 0.1], [DY + 30.0, SNOW + 5.0], [DY, SNOW + 5.0], [DY - 2.0, SNOW + 3.0]];
    &xprism(&section(&poly), DX - 25.0, DX + 25.0) ^ &cyl(DX, DY, SNOW - 0.1, RI + 0.2, 5.1, cfg.seg(96))
}

fn interior(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let zb = SNOW + 5.0;
    let mut parts = vec![
        bench(cfg),
        fur(cfg, -9.5, -2.0, 4.5, 12.0, zb, rng),
        fur(cfg, 1.5, 8.5, 5.0, 11.5, zb, rng),
        cyl_x(DY + 12.5, zb + 1.3, 1.4, DX - 4.0, DX + 4.0, cfg.seg(20)),
    ];
    let (lx, ly) = (-6.0, -1.0);
    parts.push(bx(lx - 1.5, lx + 1.5, ly - 1.5, ly + 1.5, SNOW - 0.1, SNOW + 2.0));
    let r = cfg.pick(2.4, 2.6);
    let dish =
        &cyl(lx, ly - 1.5, SNOW + 1.9, r, 1.2, cfg.seg(32)) ^ &bx(lx - 4.0, lx + 4.0, ly - 1.5, ly + 4.0, SNOW, SNOW + 4.0);
    let dish = &dish - &cyl(lx, ly - 0.3, SNOW + 2.6, cfg.pick(0.9, 1.0), 1.0, cfg.seg(24));
    parts.push(dish);
    let (px, py) = (lx + 5.0, ly + 0.5);
    let pot = &cyl(px, py, SNOW - 0.1, 1.8, 2.3, cfg.seg(32)) - &cyl(px, py, SNOW + 1.7, 1.2, 1.0, cfg.seg(24));
    parts.push(pot);
    union(&parts)
}

fn windbreak(cfg: &Cfg) -> Manifold {
    let (cx, cy, r) = (8.0_f64, -18.0_f64, 8.0_f64);
    let mut parts = Vec::new();
    let pitch: f64 = 4.0 / r;
    for k in 0..3 {
        let z0 = SNOW - 0.2 + k as f64 * 2.0;
        for j in 0..4 {
            let a = (-35.0 + pitch.to_degrees() * (j as f64 + 0.5 * (k % 2) as f64)).to_radians();
            if a.to_degrees() > 50.0 {
                continue;
            }
            let (x, y) = (cx + r * a.cos(), cy + r * a.sin());
            let b = bx(-2.1, 2.1, -1.0, 1.0, z0, z0 + 2.2).rotate(0.0, 0.0, a.to_degrees() + 90.0).translate(x, y, 0.0);
            parts.push(b);
            if k == 2 {
                parts.push(snow_cap(cfg, x, y, z0 + 2.2 - 0.1, 1.7, 0.9, 0.5));
            }
        }
    }
    union(&parts)
}

/// Recessed ice pane with a frame of four snow blocks on the front of the dome.
fn skylight(cfg: &Cfg, dome: &Manifold) -> Manifold {
    let h = 6.0;
    let r = RD * (1.0 - (h / CZ).powi(2)).sqrt();
    let (nz, ny) = (h / CZ.powi(2), r / RD.powi(2));
    // surface normal elevation
    let th = nz.atan2(ny).to_degrees();
    let p = v(DX, DY - r, ZS + h);
    let place = |m: &Manifold| at(&m.rotate(-th, 0.0, 0.0), p);
    let (pw, ph) = (6.0, 5.0);
    let tp = cfg.pick(1.2, 1.4);
    let pocket = bx(-pw / 2.0, pw / 2.0, -4.0, 0.8 + tp, -ph / 2.0, ph / 2.0);
    let pane = bx(-pw / 2.0 - 0.3, pw / 2.0 + 0.3, 0.8, 0.8 + tp + 0.4, -ph / 2.0 - 0.3, ph / 2.0 + 0.3);
    let bw = 1.5;
    let frame = vec![
        bx(-pw / 2.0 - bw, -pw / 2.0 + 0.01, -0.6, 2.6, -ph / 2.0 - bw, ph / 2.0 + bw),
        bx(pw / 2.0 - 0.01, pw / 2.0 + bw, -0.6, 2.6, -ph / 2.0 - bw, ph / 2.0 + bw),
        bx(-pw / 2.0, pw / 2.0, -0.6, 2.6, ph / 2.0 - 0.01, ph / 2.0 + bw),
        bx(-pw / 2.0, pw / 2.0, -0.6, 2.6, -ph / 2.0 - bw, -ph / 2.0 + 0.01),
    ];
    let d = diff(dome, &[place(&pocket)]);
    union(&[vec![d, place(&pane)], frame.iter().map(place).collect::<Vec<_>>()].concat())
}

fn helix_cuts(cfg: &Cfg) -> Vec<Manifold> {
    let rr = cfg.pick(0.3, 0.55);
    // groove depth below the surface
    let dep = cfg.pick(0.15, 0.25);
    let pitch = cfg.pick(2.6, 4.0);
    // point on the dome surface (center of a groove cut) at height h above the springing and azimuth t
    let surf = |h: f64, t: f64| {
        let r = RD * (1.0 - (h / CZ).powi(2)).max(0.0).sqrt();
        let mut n = v(r / RD.powi(2) * t.cos(), r / RD.powi(2) * t.sin(), h / CZ.powi(2));
        n = n / n.len();
        v(DX + r * t.cos(), DY + r * t.sin(), ZS + h) + n * (rr - dep)
    };
    let rad = |h: f64| RD * (1.0 - (h / CZ).powi(2)).max(0.0).sqrt();
    let mut pts = Vec::new();
    let dt = 2.0 * PI / 60.0;
    let mut t = 0.0;
    loop {
        let h = pitch * t / (2.0 * PI);
        if h >= CZ || rad(h) < 3.0 {
            break;
        }
        pts.push(surf(h, t));
        t += dt;
    }
    let mut cuts = pts[..pts.len() - 1]
        .iter()
        .copied()
        .zip(pts[1..].iter().copied())
        .map(|(a, b)| rod(a, b, rr, cfg.seg(8)))
        .collect::<Vec<_>>();
    cuts.extend(pts.iter().copied().map(|a| at(&sphere(rr, cfg.seg(8)), a)));
    if cfg.fdm {
        // FDM: course lines only (head joints add thin flanks)
        return cuts;
    }
    let mut k = 0;
    loop {
        let hk = pitch * k as f64;
        if hk + pitch >= CZ || rad(hk + pitch) < 6.5 {
            break;
        }
        let rm = rad(hk + pitch / 2.0);
        let n = ((2.0 * PI * rm / 5.0) as i64).max(3);
        for j in 0..n {
            let a = 2.0 * PI * (j as f64 + 0.5 * (k % 2) as f64) / n as f64;
            cuts.push(rod(surf(hk + 0.35, a), surf(hk + pitch - 0.35, a), rr, cfg.seg(8)));
        }
        k += 1;
    }
    cuts
}

fn dome(cfg: &Cfg) -> Manifold {
    let outer = ellipsoid(cfg, RD, CZ);
    // 45-degree cone cavity (base r 12 at the bed, apex 3 mm under the crown); the annulus from r 12 to the
    // wall is the flat bottom face on the bed, so no ceiling overhangs
    let cav = dome_cavity(cfg, DX, DY, ZS, CZ - 3.0);
    let groove = ring_lip(cfg, RI, ZS, lip_gap(cfg), None).translate(DX, DY, 0.0);
    let d = diff(&outer, &[vec![cav, groove], helix_cuts(cfg)].concat());
    let d = skylight(cfg, &d);
    let key = &sphere(1.0, cfg.seg(96)).scale(RD + 0.3, RD + 0.3, CZ + 0.3).translate(DX, DY, ZS)
        ^ &cyl(DX, DY, ZS + CZ - 2.0, 6.0, 5.0, cfg.seg(48));
    union(&[d, key])
}

/// Small sled on the snow, long axis along X before rotation: two runners curling up at the front,
/// four stanchions, slatted cross bars and a hide bundle lashed on with two cords; a harpoon lies on it.
fn sled(cfg: &Cfg, x: f64, y: f64, rot: f64) -> Manifold {
    let rr = cfg.pick(0.5, 0.6);
    let l = 11.0;
    let mut parts = Vec::new();
    for sy in [-1.0, 1.0] {
        let yy = sy * 2.2;
        parts.push(rod(v(-l / 2.0, yy, SNOW + rr - 0.1), v(l / 2.0 - 1.6, yy, SNOW + rr - 0.1), rr, 12));
        // curled tip
        parts.push(rod(v(l / 2.0 - 1.6, yy, SNOW + rr - 0.1), v(l / 2.0, yy, SNOW + 2.0), rr, 12));
        for xs in [-l / 2.0 + 1.2, -1.2, 1.6, l / 2.0 - 2.6] {
            let sw = cfg.pick(0.4, 0.6);
            parts.push(bx(xs - sw, xs + sw, yy - sw, yy + sw, SNOW + 0.4, SNOW + 2.4));
        }
    }
    let bt = cfg.pick(0.6, 1.0);
    for xs in linspace(-l / 2.0 + 1.0, l / 2.0 - 2.2, 6) {
        parts.push(bx(xs - 0.5, xs + 0.5, -2.7, 2.7, SNOW + 2.3, SNOW + 2.3 + bt));
    }
    let bundle = sphere(1.0, cfg.seg(20)).scale(3.4, 2.0, 1.4).translate(-0.6, 0.0, SNOW + 3.3 + bt);
    for xs in [-2.2, 1.0] {
        let band = sphere(1.0, cfg.seg(20)).scale(3.4, 2.0, 1.4).translate(-0.6, 0.0, SNOW + 3.3 + bt);
        let band = &band.scale(1.0, 1.12, 1.12).translate(0.0, 0.0, -(SNOW + 3.3 + bt) * 0.12)
            ^ &bx(xs - cfg.pick(0.35, 0.6), xs + cfg.pick(0.35, 0.6), -5.0, 5.0, 0.0, 30.0);
        parts.push(band);
    }
    parts.push(bundle);
    // harpoon shaft
    parts.push(rod(v(-l / 2.0 + 0.6, 1.2, SNOW + 2.8 + bt), v(l / 2.0 - 1.0, 1.6, SNOW + 3.0 + bt), cfg.r_haft(0.45), 10));
    parts.push(hull(&[
        sphere(0.5, 10).translate(l / 2.0 - 1.0, 1.6, SNOW + 3.0 + bt),
        sphere(cfg.pick(0.2, 0.4), 8).translate(l / 2.0 + 0.6, 1.7, SNOW + 3.1 + bt),
    ]));
    union(&parts).rotate(0.0, 0.0, rot).translate(x, y, 0.0)
}

/// Spare snow blocks cut and stacked (three, two) with a bone snow knife stuck upright in the snow.
fn block_stack(cfg: &Cfg, x: f64, y: f64, rot: f64) -> Manifold {
    let mut parts = Vec::new();
    let (bw, bd, bh) = (4.0, 2.6, 2.4);
    for (row, n) in [3, 2].into_iter().enumerate() {
        for k in 0..n {
            let xs = (k as f64 - (n - 1) as f64 / 2.0) * (bw + 0.15);
            let z = SNOW - 0.1 + row as f64 * (bh - 0.05);
            let b = bx(xs - bw / 2.0, xs + bw / 2.0, -bd / 2.0, bd / 2.0, z, z + bh);
            parts.push(b);
        }
    }
    let kt = cfg.pick(0.6, 1.0);
    let blade =
        hull(&[bx(4.2, 4.2 + kt, -0.9, 0.9, SNOW - 0.3, SNOW + 0.01), bx(4.2, 4.2 + kt, -0.6, 0.4, SNOW + 5.0, SNOW + 5.01)]);
    let handle = bx(4.0, 4.4 + kt, -0.55, 0.55, SNOW + 5.0, SNOW + 7.6);
    union(&[parts, vec![blade, handle]].concat()).rotate(0.0, 0.0, rot).translate(x, y, 0.0)
}
