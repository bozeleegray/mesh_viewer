//! Mushroom House (1x1). Pieces: base, cap.
//!
//! Detail pass (#2777): a fat caterpillar with a napkin round its neck lies on the cap and eats the roof; three bites are missing
//! from the rim and it holds the fourth. The owner, a gnome in nightshirt and nightcap, stands in the doorway and offers it a
//! lettuce on a hay fork instead. A small caterpillar has started on the toadstools beside the house.
use crate::geom::{linspace, rot, v, V3};
use crate::kits::folk::{curve, grip, hoop, spline, two_bone, Gown, Local};
use crate::kits::forest::{small_plate, small_toadstool, SMALL_HP};
use crate::kits::larva;
use crate::kits::village::{bx, cone, cyl, cyl_y, cylinder, diff, hull, revolve, rod, section, solid, sphere, union, CLEAR};
use crate::kits::village_props::ladder;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Field, Op, Sphere};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// moss plate height (top surface)
const PH: f64 = 2.0;
/// stalk mouth = cap seat
const Z_TOP: f64 = 40.0;
/// radius of the cap at its rim, and of the flat ring it sits on
const RC: f64 = 12.45;
const R_SEAT: f64 = 9.6;
/// where the dome of the cap begins, and how high it is
const Z_DOME: f64 = Z_TOP + RC - R_SEAT + 0.8;
const DOME: f64 = 11.5;
/// the toadstool the small caterpillar is on
const SNACK: [f64; 2] = [-9.8, -9.4];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(331);
    let z_top = Z_TOP;
    // hollow radius
    let r_in = 7.0;
    let r_out = |z: f64| -> f64 { 9.6 + 1.6 * (-(z - PH) / 3.0).exp() };
    let zs = linspace(PH - 0.3, z_top, 20).collect::<Vec<_>>();
    let outer = revolve(
        &section(
            &[vec![[0.0, zs[0]]], zs.iter().copied().map(|z| [r_out(z), z]).collect::<Vec<_>>(), vec![[0.0, z_top]]].concat(),
        ),
        cfg.seg(72),
    );
    let hollow = cyl(0.0, 0.0, PH, r_in, z_top, cfg.seg(64));
    let stalk = &outer - &hollow;
    // round-topped front door (width 11, 31 tall) with a raised frame, two round windows
    let (dw, dh) = (11.0, 31.0);
    let arch = |w: f64, h: f64, z0: f64, y0: f64, y1: f64| -> Manifold {
        let r = w / 2.0;
        union(&[bx(-r, r, y0, y1, z0, z0 + h - r), cyl_y(0.0, z0 + h - r, r, y0, y1, cfg.seg(40))])
    };
    let grown = &revolve(
        &section(
            &[vec![[0.0, PH]], zs[1..].iter().copied().map(|z| [r_out(z) + 1.0, z]).collect::<Vec<_>>(), vec![[0.0, z_top]]]
                .concat(),
        ),
        cfg.seg(72),
    ) - &cyl(0.0, 0.0, PH - 1.0, r_in + 0.01, 60.0, cfg.seg(64));
    let frame = &arch(dw + 4.0, dh + 2.0, PH, -20.0, 0.0) ^ &grown;
    // door and window cuts splay radially, so the jambs meet the curved stalk square-on (no thin wedges)
    let rs = r_out(PH + 15.0);
    let door_cut =
        hull(&[arch(dw * 5.0 / rs, dh + 0.5, PH - 0.5, -5.01, -5.0), arch(dw * 16.0 / rs, dh + 0.5, PH - 0.5, -16.0, -15.99)]);
    let ray_cone = |r: f64, zw: f64, a: f64| -> Manifold {
        cylinder(16.0, 0.05, r * 16.0 / rs, cfg.seg(32)).rotate(90.0, 0.0, 0.0).translate(0.0, 0.0, zw).rotate(0.0, 0.0, a)
    };
    let (mut wins, mut win_cuts) = (Vec::new(), Vec::new());
    // left and right sides, a little forward of center
    for a in [75.0, -75.0] {
        let zw = PH + 21.0;
        let ring = &ray_cone(3.9, zw, a) ^ &grown;
        let cut = ray_cone(2.7, zw, a);
        let bar = &bx(-0.45, 0.45, -20.0, 0.0, zw - 3.6, zw + 3.6).rotate(0.0, 0.0, a)
            ^ &(&cyl(0.0, 0.0, PH, r_out(zw) - 0.3, 40.0, cfg.seg(64)) - &cyl(0.0, 0.0, PH, r_in + 0.3, 40.0, cfg.seg(64)));
        wins.push(ring);
        win_cuts.push(cut);
        // cross mullion left after the cut
        wins.push(bar);
    }
    let stalk = diff(
        &union(&[vec![stalk, frame], wins[0..].iter().step_by(2).cloned().map(|w| w).collect::<Vec<_>>()].concat()),
        &[vec![door_cut], win_cuts].concat(),
    );
    let stalk = union(&[vec![stalk], wins[1..].iter().step_by(2).cloned().collect::<Vec<_>>()].concat());
    // furnishings: stool and bedroll on the floor
    // 45-degree seat underside
    let stool = union(&[
        cone(2.6, 2.4, PH + 3.0, 0.8, 2.0, 1.2, cfg.seg(24)),
        cyl(2.6, 2.4, PH + 4.2, 2.0, 0.7, cfg.seg(24)),
        cyl(2.6, 2.4, PH - 0.1, cfg.r_haft(0.8), 3.3, cfg.seg(12)),
    ]);
    let bed = sphere(1.0, cfg.seg(24)).scale(4.2, 2.2, 1.3).rotate(0.0, 0.0, 20.0).translate(-1.8, 3.8, PH + 0.6);
    // a round rug, a sleeping loft over the back half on a 45-degree conical bracket with a ladder and a
    // chest, two bracket-fungus shelves with jars and a book, a glow-mushroom lamp by the wall
    let rt = cfg.pick(0.5, 0.8);
    let mut rug = cyl(0.6, 1.2, PH - 0.1, 4.2, rt + 0.1, cfg.seg(40));
    if !cfg.fdm {
        rug = diff(&rug, &[&cyl(0.6, 1.2, PH + rt - 0.25, 3.6, 1.0, cfg.seg(40)) - &cyl(0.6, 1.2, PH, 3.2, 2.0, cfg.seg(40))]);
    }
    let zl = PH + 27.0;
    let half = bx(-r_in - 1.0, r_in + 1.0, 0.5, r_in + 1.0, zl - 9.0, zl + 0.01);
    let loft = &union(&[
        cyl(0.0, 0.0, zl - 1.4, r_in + 0.3, 1.4, cfg.seg(64)),
        cone(0.0, 0.0, zl - 7.4, 0.6, r_in + 0.3, 6.01, cfg.seg(64)),
    ]) ^ &half;
    // chest
    let loft_items = vec![bx(-4.0, 0.0, 2.6, 5.4, zl - 0.01, zl + 2.4), hull_lid(-4.0, 0.0, 2.6, 5.4, zl + 2.39)];
    let lad = ladder(cfg, [3.6, -4.0, PH - 0.1], [3.6, 0.7, zl], 3.0, 7, 0.55, 0.45, 2.0);
    let shelves = [[180.0, PH + 11.0], [130.0, PH + 17.0]]
        .into_iter()
        .map(|[a, zz]| fungus_shelf(cfg, a, zz, r_in, 3.2))
        .collect::<Vec<_>>();
    let sh_items = vec![
        jar_small(cfg, wall_pt(180.0, r_in - 1.4, -0.9)[0], wall_pt(180.0, r_in - 1.4, -0.9)[1], PH + 11.0),
        jar_small(cfg, wall_pt(180.0, r_in - 1.4, 0.9)[0], wall_pt(180.0, r_in - 1.4, 0.9)[1], PH + 11.0),
        bx(-0.8, 0.8, -0.6, 0.6, 0.0, 1.0).rotate(0.0, 0.0, 40.0).translate(
            wall_pt(130.0, r_in - 1.3, 0.0)[0],
            wall_pt(130.0, r_in - 1.3, 0.0)[1],
            PH + 16.99,
        ),
    ];
    let lamp = small_toadstool(cfg, wall_pt(250.0, r_in - 1.6, 0.0)[0], wall_pt(250.0, r_in - 1.6, 0.0)[1], PH - 0.2, 3.4, 1.4);
    // stepping stones and a little cluster of toadstools
    let stones = [[-0.5, -11.0, 1.6], [2.6, -11.6, 1.2]]
        .into_iter()
        .map(|[x, y, r]| cone(x, y, PH - 0.4, r, r - 0.4, 0.9, cfg.seg(16)))
        .collect::<Vec<_>>();
    let shrooms = vec![
        nibbled(cfg),
        small_toadstool(cfg, -11.0, -7.4, PH - 0.2, 1.8, 1.2),
        small_toadstool(cfg, 10.1, -9.0, PH - 0.2, 2.4, 1.5),
        small_toadstool(cfg, 9.6, 10.0, PH - 0.2, 3.4, 2.0),
        small_toadstool(cfg, -10.0, 9.8, PH - 0.2, 2.2, 1.4),
    ];
    let plate = small_plate(cfg, &mut rng, &[[0.0, 0.0, 11.5], [0.0, -11.3, 2.6]]);
    // the owner and the small caterpillar; they draw no random numbers, so everything else stays as it was
    let visitors = vec![sculpted(cfg, &gnome(cfg)), fork(cfg), sculpted(cfg, &lettuce(cfg)), sculpted(cfg, &small_one(cfg))];
    let base =
        &union(&[vec![plate, stalk, stool, bed, rug, loft, lad, lamp], loft_items, shelves, sh_items, stones, shrooms, visitors].concat())
            ^ &bx(-SMALL_HP, SMALL_HP, -SMALL_HP, SMALL_HP, -1.0, 200.0);
    // cap: plug, seat disc, 45-degree gill skirt, domed top with raised spots
    let (rc, r_seat) = (RC, R_SEAT);
    let z_rim = z_top + (rc - r_seat);
    let plug = cyl(0.0, 0.0, z_top - 2.0, r_in - CLEAR, 2.05, cfg.seg(64));
    let cap = cap_body(cfg);
    // gills: radial ribs standing 0.6 mm proud of the 45-degree skirt
    let gr = cfg.r_haft(0.45);
    let out = (0.6 - gr) / 2.0_f64.sqrt();
    let mut gills: Vec<Manifold> = Vec::new();
    for k in 0..36 {
        let a = 2.0 * PI * k as f64 / 36.0;
        let (ra, za, rb, zb) = (r_seat + 0.5 + out, z_top + 0.5 - out, rc - 0.4 + out, z_rim - 0.4 - out);
        gills.push(rod(v(ra * a.cos(), ra * a.sin(), za), v(rb * a.cos(), rb * a.sin(), zb), gr, cfg.seg(12)));
    }
    let mut spots: Vec<Manifold> = Vec::new();
    for k in 0..11 {
        let t = if k != 0 { rng.uniform(0.25, 1.25) } else { 1.5 };
        let a = rng.uniform(0.0, 2.0 * PI);
        let r_s = if k != 0 { rng.uniform(1.1, 2.0) } else { 1.8 };
        let rr = rc * t.cos();
        let z = z_rim + 0.8 + 11.5 * t.sin();
        spots.push(
            ({
                let q = if k != 0 { [0.0, (PI / 2.0 - t).to_degrees(), a.to_degrees()] } else { [0.0, 0.0, 0.0] };
                sphere(r_s, cfg.seg(20)).scale(1.0, 1.0, 0.45).rotate(q[0], q[1], q[2])
            })
            .translate(rr * a.cos() * 0.985, rr * a.sin() * 0.985, z - 0.1),
        );
    }
    let cap = diff(&union(&[vec![cap, plug], spots, gills].concat()), &bites(cfg));
    let cap = &union(&[cap, sculpted(cfg, &caterpillar(cfg))]) ^ &bx(-SMALL_HP, SMALL_HP, -SMALL_HP, SMALL_HP, 0.0, 200.0);
    Ok(Built { pieces: vec![("base", base), ("cap", cap)], info: Vec::new() })
}

/// Rounded chest lid: a hull of the chest top and a narrower ridge.
fn hull_lid(x0: f64, x1: f64, y0: f64, y1: f64, z: f64) -> Manifold {
    hull(&[bx(x0, x1, y0, y1, z, z + 0.01), bx(x0, x1, y0 + 0.6, y1 - 0.6, z + 0.9, z + 0.91)])
}

/// Bracket-fungus shelf growing from the inner stalk wall at polar angle a: a half-disc top at z
/// with a 45-degree conical underside, trimmed to the hollow.
fn fungus_shelf(cfg: &Cfg, a: f64, z: f64, r_in: f64, r: f64) -> Manifold {
    let (cx, cy) = (r_in * a.to_radians().cos(), r_in * a.to_radians().sin());
    let body =
        union(&[cyl(cx, cy, z - 1.0, r, 1.0, cfg.seg(32)), cone(cx, cy, z - 1.0 - r + 0.4, 0.4, r, r - 0.4 + 0.01, cfg.seg(32))]);
    &body ^ &cyl(0.0, 0.0, z - 10.0, r_in + 0.6, 20.0, cfg.seg(64))
}

/// Point at polar angle a (degrees from +x) and radius r, moved t mm along the tangent.
fn wall_pt(a: f64, r: f64, t: f64) -> [f64; 2] {
    let ar = a.to_radians();
    [r * ar.cos() - t * ar.sin(), r * ar.sin() + t * ar.cos()]
}

/// Small lidded jar standing on z.
fn jar_small(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let r = cfg.pick(0.7, 0.8);
    union(&[
        cyl(x, y, z - 0.05, r, 1.4, cfg.seg(16)),
        cyl(x, y, z + 1.3, r * 0.6, 0.5, cfg.seg(12)),
        sphere(r * 0.5, cfg.seg(12)).translate(x, y, z + 1.9),
    ])
}

/// The cap without plug, gills and spots: seat ring, gill skirt, dome.
fn cap_body(cfg: &Cfg) -> Manifold {
    let z_rim = Z_DOME - 0.8;
    let t_dome = linspace(0.0, PI / 2.0, 14).collect::<Vec<_>>();
    let dome = t_dome.iter().copied().map(|t| [RC * t.cos(), Z_DOME + DOME * t.sin()]).collect::<Vec<_>>();
    let prof = [
        vec![[0.0, Z_TOP], [R_SEAT, Z_TOP], [RC, z_rim], [RC, Z_DOME]],
        dome[1..dome.len() - 1].to_vec(),
        vec![[0.0, z_rim + 12.3]],
    ]
    .concat();
    revolve(&section(&prof), cfg.seg(96))
}

// ---------------------------------------------------------------- the caterpillar and the lettuce

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// Outward direction of the dome at an angle round the cap and one up from its rim, both in degrees.
fn cap_normal(around: f64, up: f64) -> V3 {
    let ((sa, ca), (st, ct)) = (around.to_radians().sin_cos(), up.to_radians().sin_cos());
    v(ct * ca / RC, ct * sa / RC, st / DOME).unit()
}

/// Point `out` mm above the dome.
fn on_cap(around: f64, up: f64, out: f64) -> V3 {
    let ((sa, ca), (st, ct)) = (around.to_radians().sin_cos(), up.to_radians().sin_cos());
    v(RC * ct * ca, RC * ct * sa, Z_DOME + DOME * st) + cap_normal(around, up) * out
}

/// What is missing from the rim, in front. The bites end outside the seat ring.
fn bites(cfg: &Cfg) -> Vec<Manifold> {
    [(-100.0f64, 1.9), (-82.0, 2.2), (-64.0, 2.0)]
        .into_iter()
        .map(|(a, r)| {
            let (s, c) = a.to_radians().sin_cos();
            cyl(12.6 * c, 12.6 * s, Z_TOP - 1.0, r, 20.0, cfg.seg(32))
        })
        .collect()
}

/// The head of the caterpillar at the front right corner. It looks to the front and down at its food.
fn eater() -> Local {
    Local::new(v(9.5, -8.6, 48.9), rot(0.0, 0.0, -22.0) * rot(18.0, 0.0, 0.0), 1.0)
}

/// It lies across the top of the cap, its tail at the back.
fn caterpillar(cfg: &Cfg) -> Vec<Op> {
    let r = 2.3;
    // (around, up, height of the middle of the body above the cap)
    let way = [
        (120.0, 28.0, 0.4),
        (135.0, 50.0, 1.3),
        (100.0, 74.0, 1.8),
        (-20.0, 76.0, 1.8),
        (-36.0, 52.0, 1.6),
        (-38.0, 33.0, 1.4),
    ];
    let line = way.map(|(a, t, out)| on_cap(a, t, out));
    let mut o = larva::body(cfg, &line, r, v(0.0, 0.0, -1.0));
    // horn on the tail, tufts of bristles along the back
    let thin = cfg.r_feature(0.3);
    let (tail, n) = (on_cap(127.0, 38.0, 1.2), cap_normal(127.0, 38.0));
    o.push(add(Cone(tail, tail + n * 2.2 + v(0.0, 0.0, 0.9), 0.6, thin), 0.2));
    if !cfg.fdm {
        for (a, t, out) in [(118.0, 63.0, 1.5), (60.0, 81.0, 1.8), (-29.0, 66.0, 1.7), (-36.0, 47.0, 1.5)] {
            let (c, n) = (on_cap(a, t, out), cap_normal(a, t));
            let side = n.cross(v(0.3, -1.0, 0.0)).unit();
            for d in [-0.5, 0.0, 0.5] {
                let u = (n + side * d).unit();
                o.push(add(Cone(c + u * 1.6, c + u * 3.1, 0.42, thin), 0.12));
            }
        }
    }

    let h = eater();
    let neck = line[5];
    o.extend([
        add(Cone(neck, h.c, 1.45, 1.5), 0.3),
        add(h.ell([0.0, 0.0, 0.0], [2.05, 2.0, 2.05]), 0.3),
        add(h.ell([0.0, -1.1, -1.0], [1.3, 0.9, 0.85]), 0.3),
    ]);
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([1.2 * s, -1.05, -0.55], 0.98), 0.15)); // a full cheek
        o.push(add(h.sphere([0.78 * s, -1.6, 0.6], 0.66), 0.04));
        // lid, half shut with pleasure
        let lid = [[0.12 * s, -2.05, 0.85], [0.75 * s, -2.3, 0.98], [1.38 * s, -1.85, 0.78]];
        o.push(add(h.tube(&lid, &[cfg.r_feature(0.26); 3]), 0.06));
        if !cfg.fdm {
            o.push(sub(h.sphere([0.72 * s, -2.27, 0.42], 0.17), 0.02));
        }
        // feelers
        let feeler = cfg.r_haft(0.45);
        o.push(add(h.tube(&[[0.6 * s, -0.5, 1.7], [0.95 * s, -0.9, 2.7], [1.35 * s, -0.9, 3.5]], &[feeler; 3]), 0.12));
        o.push(add(h.sphere([1.35 * s, -0.9, 3.6], 0.65), 0.05));
    }
    o.push(sub(h.tube(&[[-1.0, -2.05, -0.75], [0.0, -2.15, -1.1], [1.0, -2.05, -0.75]], &[cfg.pick(0.16, 0.24); 3]), 0.04));

    // the napkin: round the neck, knotted behind, its cloth under the chin and on the edge of the cap
    let along = (h.c - neck).unit();
    let c = h.c - along * 1.6;
    o.push(add(hoop(c, along, 1.6, 0.5), 0.1));
    o.push(add(h.ell([0.0, -0.5, -2.6], [1.9, cfg.pick(0.45, 0.55), 1.7]), 0.1));
    let out = cap_normal(-38.0, 33.0).perp(along);
    let knot = c + out * 1.95;
    o.push(add(Sphere(knot, 0.7), 0.08));
    let side = along.cross(out);
    for s in [-1.0, 1.0] {
        let end = knot + side * (1.2 * s) + v(0.0, 0.0, 1.1);
        o.push(add(Cone(knot, end, cfg.r_feature(0.35), 0.62), 0.1));
    }

    // the fourth bite, a lump of the cap with a spot on it, between its front feet
    let lump = [-0.3, -2.5, -2.2];
    o.push(add(h.ell(lump, [1.75, 1.45, 1.35]), 0.06));
    o.push(add(h.ell([lump[0] - 0.6, lump[1] - 1.25, lump[2] - 0.1], [0.6, 0.35, 0.55]), 0.03));
    o.push(sub(h.sphere([lump[0] + 1.2, lump[1] - 0.6, lump[2] + 1.45], 0.8), 0.04));
    for s in [-1.0, 1.0] {
        let foot = cfg.r_haft(0.45);
        for (y, z) in [(0.2, -1.7), (0.7, -2.5)] {
            let hold = [lump[0] + 1.6 * s, lump[1] + 0.5 * (y - 0.5), lump[2] + 0.8 * (z + 2.1)];
            o.push(add(h.cone([1.2 * s, y, z], hold, 0.6, foot), 0.12));
        }
    }
    o
}

/// Where the gnome stands: in the doorway, facing the front.
fn doorstep() -> Local {
    Local::new(v(1.3, -9.8, PH), rot(0.0, 0.0, 0.0), 1.0)
}

/// The middle of the lettuce. It rests against the stalk below the rim of the cap.
const LETTUCE: V3 = v(7.75, -8.5, 35.0);
/// Foot and head of the hay fork.
const FORK: [V3; 2] = [v(3.4, -11.4, PH), v(7.75, -8.95, 32.3)];

fn fork(cfg: &Cfg) -> Manifold {
    let [a, b] = FORK;
    let (r, seg) = (cfg.r_haft(0.5), cfg.seg(20));
    let bar = v(1.2, 0.0, 0.0);
    let mut parts = vec![rod(a, b, r, seg), rod(b - bar, b + bar, r, seg)];
    for s in [-1.0, 0.0, 1.0] {
        let foot = b + bar * s;
        parts.extend([sphere(r, seg).translate(foot[0], foot[1], foot[2]), rod(foot, LETTUCE + bar * (0.8 * s), r, seg)]);
    }
    union(&parts)
}

fn lettuce(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(LETTUCE, rot(0.0, 0.0, 0.0), 1.0);
    let mut o = vec![add(k.ell([0.0, 0.0, 0.1], [1.85, 1.85, 1.95]), 0.0)];
    let leaf = cfg.pick(0.42, 0.55);
    // outer leaves that stand off at the top, with frilled edges
    for i in 0..6 {
        let m = rot(0.0, 0.0, 60.0 * i as f64 + 20.0) * rot(14.0, 0.0, 0.0);
        let q = Local::new(k.c, m, 1.0);
        o.push(add(q.ell([0.0, -1.85, -0.2], [1.35, leaf, 1.75]), 0.08));
        for a in [-60.0f64, -20.0, 20.0, 60.0] {
            let (s, c) = a.to_radians().sin_cos();
            o.push(add(q.sphere([1.2 * s, -1.95, -0.3 + 1.6 * c], leaf), 0.15));
        }
        if !cfg.fdm {
            // vein
            o.push(sub(q.cone([0.0, -2.35, -1.3], [0.0, -2.35, 0.8], 0.14, 0.1), 0.04));
        }
    }
    o
}

fn gnome(cfg: &Cfg) -> Vec<Op> {
    let k = doorstep();
    let deep = cfg.pick(0.12, 0.0);
    let shirt = Gown {
        rows: vec![
            [1.2, 2.15, 1.7, 0.0, 0.0],
            [3.0, 1.8, 1.45, 0.0, 0.0],
            [5.0, 1.55, 1.25, 0.0, 0.05],
            [6.4, 1.5, 1.1, 0.0, 0.1],
            [7.2, 0.9, 0.8, 0.0, 0.1],
        ],
        folds: move |a: f64, z: f64| deep * (7.0 * a).cos() * ((4.8 - z) / 3.6).clamp(0.0, 1.0),
        frame: k,
    };
    let mut o = vec![add(shirt, 0.0), add(k.cone([0.0, 0.1, 6.8], [0.0, 0.1, 8.2], 0.8, 0.8), 0.15)];
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([0.8 * s, 0.1, 1.8], [0.88 * s, 0.0, 0.5], 0.62, 0.55), 0.1));
        // slippers with a bobble
        o.push(add(k.ell([0.9 * s, -0.75, 0.4], [0.72, 1.3, 0.55]), 0.1));
        o.push(add(k.sphere([0.9 * s, -1.75, 0.95], 0.42), 0.04));
    }

    // both hands on the fork: the right one low, across the chest, the left one as high as it goes
    let [a, b] = FORK;
    let along = (b - a).unit();
    let rh = cfg.r_haft(0.5) - 0.06;
    for (s, z, out, pole) in [(-1.0, 5.9, v(-0.3, -1.0, 0.0), v(-1.0, -0.6, -0.8)), (1.0, 10.3, v(1.0, -0.3, 0.0), v(1.0, 0.3, -0.6))] {
        let c = a + along * (z / along[2]);
        o.extend(grip(cfg, c, along, out, rh, 0.85, 1.0));
        let shoulder = k.p(1.45 * s, 0.1, 6.3);
        let back = out.perp(along).unit();
        let (elbow, wrist) = two_bone(shoulder, c + back * 0.75 - along * 0.6, 2.7, 2.6, pole);
        o.push(add(Sphere(shoulder, 0.85), 0.25));
        o.push(add(Cone(shoulder, elbow, 0.85, 0.78), 0.2));
        // sleeve to the middle of the forearm
        o.push(add(Cone(elbow, elbow.lerp(wrist, 0.5), 0.78, 0.95), 0.1));
        o.push(add(Cone(elbow, wrist, 0.52, 0.48), 0.05));
        o.push(add(Cone(wrist, c + back * 0.7, 0.48, 0.5), 0.15));
    }

    // head laid back to look up at the guest
    let h = Local::new(k.p(0.0, 0.1, 9.1), rot(0.0, 0.0, 38.0) * rot(-26.0, 0.0, 0.0), 1.0);
    o.extend([
        add(h.ell([0.0, 0.1, 0.1], [1.65, 1.6, 1.7]), 0.1),
        add(h.ell([0.0, -1.7, -0.15], [0.55, 0.62, 0.5]), 0.08), // nose
    ]);
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.85 * s, -1.0, -0.4], 0.6), 0.12));
        o.push(add(h.sphere([0.6 * s, -1.25, 0.42], cfg.pick(0.4, 0.46)), 0.02));
        o.push(add(h.ell([1.7 * s, 0.1, -0.1], [cfg.pick(0.35, 0.5), 0.5, 0.65]), 0.08));
        let brow = cfg.r_feature(0.3);
        o.push(add(h.tube(&[[0.2 * s, -1.5, 1.05], [0.7 * s, -1.4, 1.0], [1.25 * s, -1.0, 0.7]], &[brow; 3]), 0.04));
        if !cfg.fdm {
            o.push(sub(h.sphere([0.6 * s, -1.64, 0.46], 0.14), 0.02));
        }
    }
    // beard; the mouth is open in it, the mustache hangs over it
    let chin = h.p(0.0, -1.0, -1.35);
    let tip = k.p(0.75, -1.75, 5.9);
    o.push(add(h.ell([0.0, -0.85, -1.2], [1.25, 0.85, 0.85]), 0.15));
    o.push(add(Cone(chin, tip, 0.95, cfg.r_feature(0.35)), 0.2));
    o.push(sub(h.ell([0.0, -1.75, -1.15], [0.42, 0.5, 0.36]), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(h.cone([0.2 * s, -1.6, -0.62], [1.2 * s, -1.4, -1.05], 0.36, cfg.r_feature(0.3)), 0.05));
    }
    // nightcap: rolled edge, the end falls over the right shoulder
    o.push(add(hoop(h.p(0.0, 0.25, 0.95), h.dir(0.0, 0.25, 1.0), 1.4, 0.42), 0.05));
    let bobble = k.p(-2.3, 1.7, 8.4);
    let bag = [h.p(0.0, 0.3, 1.0), h.p(-0.2, 0.9, 2.4), k.p(-1.4, 2.0, 11.2), k.p(-2.2, 1.9, 9.9), bobble];
    o.push(add(curve(&bag, &[1.5, 1.2, 0.85, 0.6, 0.5]), 0.08));
    o.push(add(Sphere(bobble, 0.75), 0.05));
    o
}

/// The toadstool with a bite out of its cap.
fn nibbled(cfg: &Cfg) -> Manifold {
    let [x, y] = SNACK;
    &small_toadstool(cfg, x, y, PH - 0.2, 3.0, 1.8) - &sphere(0.9, cfg.seg(20)).translate(x + 1.35, y - 1.25, 6.5)
}

/// The small caterpillar on it, reared up to see how the big one does it.
fn small_one(cfg: &Cfg) -> Vec<Op> {
    let [x, y] = SNACK;
    let way = spline(
        &[
            v(x - 1.5, y + 1.3, 6.6),
            v(x - 0.7, y + 0.6, 7.8),
            v(x + 0.1, y - 0.2, 7.7),
            v(x + 0.6, y - 0.6, 8.7),
        ],
        4,
    );
    let last = way.len() - 1;
    let mut o: Vec<Op> = Vec::new();
    for (i, &c) in way.iter().enumerate().step_by(2) {
        o.push(add(Sphere(c, 0.62 + 0.2 * (i as f64 / last as f64)), 0.12));
    }
    let h = Local::new(way[last] + v(0.15, -0.15, 0.95), rot(0.0, 0.0, 45.0) * rot(-22.0, 0.0, 0.0), 1.0);
    o.push(add(h.sphere([0.0, 0.0, 0.0], 1.05), 0.1));
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.42 * s, -0.8, 0.25], cfg.pick(0.36, 0.45)), 0.03));
        let feeler = cfg.r_haft(0.4);
        o.push(add(h.cone([0.4 * s, 0.0, 0.8], [0.7 * s, 0.1, 1.7], feeler, feeler), 0.08));
        if !cfg.fdm {
            o.push(sub(h.sphere([0.42 * s, -1.14, 0.3], 0.13), 0.02));
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    fn whole(name: &str, m: &Manifold, cfg: &Cfg) {
        let bodies: Vec<_> = m.decompose().iter().filter(|b| b.volume() > 0.01).map(bounds).collect();
        assert_eq!(bodies.len(), 1, "{name}, fdm {}: {bodies:.1?}", cfg.fdm);
        let b = bounds(m);
        assert!(b[0] > -SMALL_HP && b[1] > -SMALL_HP && b[3] < SMALL_HP && b[4] < SMALL_HP, "{name} over the edge: {b:.2?}, fdm {}", cfg.fdm);
    }

    /// The caterpillar lies on the bitten cap; the gnome has the fork, the fork the lettuce, and the lettuce leans on the
    /// stalk and leaves the cap free to be lifted.
    #[test]
    fn the_guest_is_served() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let cap = diff(&cap_body(cfg), &bites(cfg));
            let guest = sculpted(cfg, &caterpillar(cfg));
            whole("caterpillar", &guest, cfg);
            whole("cap", &union(&[cap.clone(), guest.clone()]), cfg);
            assert!((&guest ^ &cap).volume() > 5.0, "on the cap, fdm {fdm}");
            assert!(bounds(&guest)[2] > Z_TOP + 2.0, "low {:.2?}, fdm {fdm}", bounds(&guest));

            let (owner, tool, salad) = (sculpted(cfg, &gnome(cfg)), fork(cfg), sculpted(cfg, &lettuce(cfg)));
            whole("gnome", &owner, cfg);
            whole("fork", &tool, cfg);
            whole("lettuce", &salad, cfg);
            assert!((&owner ^ &tool).volume() > 0.2, "hands, fdm {fdm}");
            assert!((&tool ^ &salad).volume() > 0.5, "tines, fdm {fdm}");
            let e = bounds(&owner);
            assert!(e[2] < PH && e[2] > PH - 0.6 && e[4] < -6.5, "gnome {e:.2?}, fdm {fdm}");
            let stalk = cyl(0.0, 0.0, PH, 9.6, Z_TOP - PH, 64);
            assert!((&salad ^ &stalk).volume() > 0.05, "lettuce on the stalk, fdm {fdm}");
            assert!((&salad ^ &cap).is_empty() && bounds(&salad)[5] < Z_TOP - 1.0, "lettuce below the cap, fdm {fdm}");

            whole("small caterpillar", &union(&[nibbled(cfg), sculpted(cfg, &small_one(cfg))]), cfg);
        }
    }
}
