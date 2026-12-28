//! Ferry Landing (2x1): a landing stage of planks on a log crib pier, built out from a mud bank
//! at the west end of a water base, and a flat ferry raft (separate print) floating beside it. A
//! rope winch post (capstan with a three-turn drum, crossing bars and a pawl) on the stage hauls a
//! rope that runs east over the water to a tall post at the far end; the raft's two guide posts end
//! in open forks that ride the rope, so the raft lifts straight off. The stage also has a bell post,
//! mooring bollards at its front corners, a barrel and a crate. The raft is five half-sunk logs under
//! a plank deck, with a side rail, a punting pole, a rope coil and a small crate. Pieces: base, raft.
use crate::geom::{linspace, v};
use crate::kits::swamp::{WATER, barrel, coil, crate_box, footing, frog, handrail, lily_pad, reeds, round_pile, water_plate};
use crate::kits::village::{G, arange, bx, cone, cyl, cyl_x, cyl_y, diff, rod, sphere, union};
use crate::kits::village_props::{plank_platform, stilts_lashing, walks_rope};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 312;
    let mut rng = Rng::new(seed);
    let (hx, hy) = (G - 0.05, G / 2.0 - 0.05);
    // stage crib x and half-depth
    let (sx0, sx1, sy) = (-G, -7.0, 9.0);
    let z_p = 5.0;
    let rope_y = 6.2;
    let x_far = 23.3;
    // base
    let plate = water_plate(cfg, 2.0, 1.0, &mut rng, &[], Some([-19.0, 0.0, 8.0, 11.0]), &[]);
    let crib_ = crib(cfg, sx0, sx1, -sy, sy, 0.6, z_p);
    let (stage, z_deck) =
        plank_platform(cfg, sx1 - sx0 + 0.6, 2.0 * sy + 0.8, z_p, &mut rng, &[], &[], 3.0, (sx0 + sx1 + 0.6) / 2.0, 0.0);
    let (cap_x, cap_y) = (-13.5, rope_y - 2.2 - cfg.r_haft(0.5));
    let (cap, z_rope) = capstan(cfg, cap_x, cap_y, z_deck - 0.1, 8.5, 2.2);
    let mut bollards = Vec::new();
    for yy in [-sy + 1.4, sy - 1.4] {
        bollards.push(cyl(sx1 - 1.6, yy, z_deck - 0.1, 1.2, 3.6, cfg.seg(20)));
        bollards.push(cone(sx1 - 1.6, yy, z_deck + 3.4, 1.2, 1.6, 0.6, cfg.seg(20)));
        bollards.push(cyl(sx1 - 1.6, yy, z_deck + 3.9, 1.6, 0.8, cfg.seg(20)));
    }
    let bell = bell_post(cfg, -23.5, -7.6, z_deck, 15.0);
    let stage_props = vec![barrel(cfg, -22.0, 5.5, z_deck - 0.1, 2.0, 4.4), crate_box(cfg, -18.5, 7.2, z_deck - 0.1, 3.4, 12.0)];
    // far post and the rope
    let far = vec![
        round_pile(cfg, x_far, rope_y, 0.6, z_rope + 3.0, 1.7, &mut rng, false),
        footing(cfg, x_far, rope_y, WATER, 1.7, &mut rng, "mud"),
        stilts_lashing(cfg, x_far, rope_y, z_rope - 1.0, 1.7, 2),
        cone(x_far, rope_y, z_rope + 2.9, 1.7, 0.9, 0.8, cfg.seg(24)),
    ];
    let stay = rod(v(x_far - 1.0, rope_y - 0.5, z_rope - 2.0), v(x_far - 0.5, -hy + 3.0, 0.6), cfg.r_haft(0.6), cfg.seg(12));
    let sag = 0.9;
    let (rope_a, rope_b) = (v(cap_x, rope_y, z_rope), v(x_far, rope_y, z_rope));
    let rope = walks_rope(cfg, rope_a.0, rope_b.0, sag, cfg.r_haft(0.5), 2.5);
    let deco = vec![
        reeds(cfg, 21.5, -9.0, 6, &mut rng, 2.4, 1.4, [6.0, 9.0]),
        reeds(cfg, -6.8, 10.9, 4, &mut rng, 2.4, 1.0, [5.0, 8.0]),
        lily_pad(cfg, 22.0, 0.5, 1.6, &mut rng),
        lily_pad(cfg, -6.8, -10.8, 1.5, &mut rng),
    ];
    // raft area: a flat pad of slack water level with the ripple tops, so the raft sits flat
    let zw = WATER + cfg.fdm_min(0.25, 0.45);
    let (rx0, rx1, ry) = (-4.0, 19.0, 9.0);
    // detail pass: a waiting bench and a rope coil on the stage, a frog on the far post and one on a lily
    // pad, a turtle basking on a half-sunk log in the open water
    let zlp = WATER + cfg.fdm_min(0.6, 1.1) - 0.05;
    // half-sunk log
    let mut extras = vec![
        stage_bench(cfg, -20.0, -13.0, -6.6, z_deck),
        coil(cfg, -10.6, -3.4, z_deck - 0.1, 2.8, 3),
        frog(cfg, x_far, rope_y, z_rope + 3.65, -60.0, cfg.pick(0.8, 1.0)),
        frog(cfg, 22.0, 0.5, zlp, 200.0, cfg.pick(0.75, 1.0)),
        cyl_y(21.6, WATER - 0.2, 1.3, -7.6, -0.8, cfg.seg(20)),
        turtle(cfg, 21.6, -4.4, WATER + 0.85, 170.0),
    ];
    // resin only: the frogs and the turtle sampled thin in FDM and pushed it over 1%
    if cfg.fdm {
        extras = [extras[..2].to_vec(), vec![extras[4].clone()]].concat();
    }
    let base = union(&[vec![plate, crib_, stage, cap, bell, stay, rope], bollards, stage_props, far, deco, extras].concat());
    let base = union(&[base.clone(), bx(rx0 - 0.8, rx1 + 0.8, -ry - 0.8, ry + 0.8, WATER - 0.1, zw)]);
    let base = &base ^ &bx(-hx, hx, -hy, hy, -1.0, 100.0);
    // raft: five logs cut flat at the water line, plank deck, guide forks, rail and props
    let lr = 1.8;
    let mut logs = Vec::new();
    for yy in linspace(-ry + lr, ry - lr, 5) {
        let mut lg = cyl_x(yy, zw + 0.9, lr, rx0 + rng.uniform(0.0, 0.8), rx1 - rng.uniform(0.0, 0.8), cfg.seg(24));
        if !cfg.fdm {
            let xc = rng.uniform(rx0 + 4.0, rx1 - 4.0);
            lg = diff(
                &lg,
                &[&cyl_x(yy, zw + 0.9, lr + 1.0, xc - 0.17, xc + 0.17, cfg.seg(24))
                    - &cyl_x(yy, zw + 0.9, lr - 0.3, xc - 1.0, xc + 1.0, cfg.seg(24))],
            );
        }
        logs.push(lg);
    }
    let raft = &union(&logs) ^ &bx(rx0 - 1.0, rx1 + 1.0, -ry - 1.0, ry + 1.0, zw, 50.0);
    let (zd0, zd1) = (zw + 2.2, zw + 3.4);
    let mut deck = bx(rx0 + 1.2, rx1 - 1.2, -ry + 0.3, ry - 0.3, zd0, zd1);
    if !cfg.fdm {
        deck = diff(
            &deck,
            &arange(rx0 + 4.0, rx1 - 1.5, 2.8)
                .into_iter()
                .map(|x| bx(x - 0.17, x + 0.17, -ry, ry, zd1 - 0.3, zd1 + 1.0))
                .collect::<Vec<_>>(),
        );
    }
    let binders = [rx0 + 2.2, rx1 - 2.2].into_iter().map(|x| cyl_y(x, zd1 + 0.2, 0.9, -ry, ry, cfg.seg(16))).collect::<Vec<_>>();
    let mut parts = [vec![raft.clone(), deck], binders].concat();
    // guide forks under the rope: post, a cross block and two prongs with 0.4 mm clearance round the rope
    let rrope = cfg.r_haft(0.5);
    let pr = cfg.r_haft(0.55);
    for gx in [rx0 + 3.6, rx1 - 3.6] {
        let t = (gx - rope_a[0]) / (rope_b[0] - rope_a[0]);
        let zr = z_rope - sag * 4.0 * t * (1.0 - t);
        // notch bottom (top of the cross block)
        let zb = zr - rrope - 0.6;
        let off = rrope + 0.4 + pr;
        parts.push(cyl(gx, rope_y, zd1 - 0.1, cfg.r_haft(0.9), zb - 1.0 - zd1 + 0.2, cfg.seg(16)));
        parts.push(bx(gx - 0.8, gx + 0.8, rope_y - off - pr, rope_y + off + pr, zb - 1.3, zb));
        for s in [-1.0, 1.0] {
            parts.push(cyl(gx, rope_y + s * off, zb - 0.1, pr, zr + 1.6 - zb, cfg.seg(12)));
        }
        parts.push(stilts_lashing(cfg, gx, rope_y, zd1 + 1.0, cfg.r_haft(0.9), 1));
    }
    parts.push(handrail(cfg, &[[rx0 + 1.4, -ry + 1.0], [rx1 - 1.4, -ry + 1.0]], zd1, 6.0, 0.7, 0.55, 8.0, false));
    parts.push(rod(v(rx0 + 2.0, -1.5, zd1 + 0.5), v(rx1 - 1.0, -3.0, zd1 + 0.5), cfg.r_haft(0.55), cfg.seg(12)));
    parts.push(coil(cfg, rx1 - 4.2, 2.8, zd1 - 0.1, 2.8, 3));
    parts.push(crate_box(cfg, rx0 + 4.0, 2.4, zd1 - 0.1, 3.0, -8.0));
    let raft = union(&parts);
    Ok(Built { pieces: vec![("base", base), ("raft", raft)], info: Vec::new() })
}

/// Rope winch post (capstan) standing on a deck at z: a collar, a vertical drum wound with three
/// turns of rope, a head pierced by two crossing capstan bars, and a pawl post with its pawl
/// resting on the collar. Returns (capstan, z of the top rope turn).
fn capstan(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64, r: f64) -> (Manifold, f64) {
    let sg = cfg.seg(40);
    let rr = cfg.r_haft(0.5);
    let mut parts = vec![cone(x, y, z - 0.5, r + 1.0, r + 0.6, 1.7, sg), cyl(x, y, z, r, h, sg)];
    let mut zw = Vec::new();
    for k in 0..3 {
        let zc = z + 3.2 + k as f64 * (2.0 * rr + 0.1);
        zw.push(zc);
        parts
            .push(&cyl(x, y, zc - rr, r + 2.0 * rr - 0.1, 2.0 * rr, sg) - &cyl(x, y, zc - rr - 1.0, r - 0.2, 2.0 * rr + 2.0, sg));
    }
    let zh = z + h;
    // 45-degree flare under the head
    parts.push(cone(x, y, zh - 0.1, r, r + 0.7, 0.8, sg));
    parts.push(cyl(x, y, zh + 0.7, r + 0.7, 2.2, sg));
    let br = cfg.r_haft(0.6);
    let bl = 5.5;
    for a in [20.0_f64, 110.0] {
        let (c, s) = (a.to_radians().cos(), a.to_radians().sin());
        parts.push(rod(v(x - bl * c, y - bl * s, zh + 1.8), v(x + bl * c, y + bl * s, zh + 1.8), br, cfg.seg(16)));
    }
    parts.push(sphere(1.0, cfg.seg(16)).scale(1.0, 1.0, 0.5).translate(x, y, zh + 2.9));
    // pawl post and pawl
    let (px, py) = (x - r - 3.0, y - 1.0);
    parts.push(cyl(px, py, z - 0.1, cfg.r_haft(0.8), 3.6, cfg.seg(16)));
    parts.push(rod(v(px, py, z + 2.6), v(x - r * 0.75, y - 0.4, z + 1.4), cfg.r_haft(0.5), cfg.seg(12)));
    (union(&parts), zw[zw.len() - 1])
}

/// Log crib pier: a solid core with horizontal log courses on its front, back and right faces,
/// courses alternating between logs along X (front and back) and logs along Y (right end), the
/// log ends running past the corners.
fn crib(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, z1: f64) -> Manifold {
    let r = 1.3;
    let pitch = 2.5;
    let core = bx(x0 + 0.6, x1 - 0.6, y0 + 0.6, y1 - 0.6, z0, z1);
    let mut logs = Vec::new();
    for (k, zc) in arange(z0 + r, z1 + 0.5, pitch).into_iter().enumerate() {
        if k % 2 == 0 {
            for yy in [y0 + r * 0.7, y1 - r * 0.7] {
                logs.push(cyl_x(yy, zc, r, x0 - 1.0, x1 + 1.4, cfg.seg(20)));
            }
        } else {
            logs.push(cyl_y(x1 - r * 0.7, zc, r, y0 - 1.4, y1 + 1.4, cfg.seg(20)));
        }
    }
    &union(&[vec![core], logs].concat()) ^ &bx(x0 - 2.0, x1 + 2.0, y0 - 2.0, y1 + 2.0, z0, z1)
}

/// Post with an arm from which a small bell hangs (to call the ferry), with a pull cord.
fn bell_post(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64) -> Manifold {
    let pr = cfg.r_haft(0.9);
    let mut parts = vec![cyl(x, y, z - 0.1, pr, h + 0.1, cfg.seg(16))];
    let ax = x + 4.5;
    parts.push(rod(v(x - 0.6, y, z + h - 0.8), v(ax + 0.6, y, z + h - 0.8), cfg.r_haft(0.6), cfg.seg(12)));
    parts.push(rod(v(x, y, z + h - 4.0), v(x + 2.6, y, z + h - 0.9), cfg.pick(0.5, 0.65), cfg.seg(16)));
    let zb = z + h - 4.4;
    parts.push(rod(v(ax, y, z + h - 0.8), v(ax, y, zb + 2.4), cfg.r_haft(0.4), cfg.seg(12)));
    let mut bell = cone(ax, y, zb, 1.5, 0.9, 2.2, cfg.seg(24));
    // FDM: a solid bell (the hollow rim samples thin)
    if !cfg.fdm {
        bell = &bell - &cone(ax, y, zb - 0.5, 0.9, 0.5, 2.0, cfg.seg(24));
    }
    parts.push(bell);
    parts.push(sphere(0.6, cfg.seg(12)).translate(ax, y, zb + 2.4));
    // pull cord
    parts.push(rod(v(ax, y, zb + 1.8), v(ax, y, zb - 2.4), cfg.r_haft(0.4), cfg.seg(12)));
    parts.push(sphere(cfg.pick(0.6, 0.75), cfg.seg(12)).translate(ax, y, zb - 2.4));
    union(&parts)
}

/// Basking turtle: a domed shell with scute grooves (resin), a rim, a head on a short neck, four
/// flipper legs and a tail stub. About 4.5 mm long, facing rot degrees from -Y.
fn turtle(cfg: &Cfg, x: f64, y: f64, z: f64, rot: f64) -> Manifold {
    let sg = cfg.seg(24);
    let mut shell = &sphere(1.0, sg).scale(1.6, 2.0, 1.1).translate(0.0, 0.0, 0.5) ^ &bx(-3.0, 3.0, -3.0, 3.0, 0.5, 3.0);
    let rim = sphere(1.0, sg).scale(1.75, 2.15, cfg.pick(0.45, 0.8)).translate(0.0, 0.0, 0.55);
    if !cfg.fdm {
        shell = diff(
            &shell,
            &[
                vec![bx(-0.12, 0.12, -3.0, 3.0, 1.25, 3.0)],
                [-0.8, 0.8].into_iter().map(|yy| bx(-3.0, 3.0, yy - 0.12, yy + 0.12, 1.25, 3.0)).collect::<Vec<_>>(),
            ]
            .concat(),
        );
    }
    let head = sphere(1.0, 16).scale(0.55, 0.75, 0.5).translate(0.0, -2.65, 0.7);
    let neck = rod(v(0.0, -1.6, 0.6), v(0.0, -2.4, 0.7), cfg.pick(0.4, 0.55), 12);
    let legs = [-1.0, 1.0]
        .into_iter()
        .flat_map(|sx| {
            [-1.0, 1.0].into_iter().map(move |sy| {
                sphere(1.0, 12).scale(0.75, cfg.pick(0.45, 0.6), cfg.pick(0.3, 0.55)).rotate(0.0, 0.0, sy * sx * 30.0).translate(
                    sx * 1.7,
                    sy * 1.2,
                    0.35,
                )
            })
        })
        .collect::<Vec<_>>();
    let tail = rod(v(0.0, 1.9, 0.5), v(0.0, 2.6, 0.3), cfg.pick(0.3, 0.5), 8);
    let t = &union(&[vec![shell, rim, head, neck, tail], legs].concat()) ^ &bx(-4.0, 4.0, -4.0, 4.0, 0.0, 5.0);
    let k = cfg.pick(1.0, 1.35);
    t.scale(k, k, k).rotate(0.0, 0.0, rot).translate(x, y, z)
}

/// Waiting bench on the landing stage: a plank seat on two log stumps.
fn stage_bench(cfg: &Cfg, x0: f64, x1: f64, y: f64, z: f64) -> Manifold {
    let mut parts = vec![bx(x0, x1, y - 1.1, y + 1.1, z + 3.0, z + 3.0 + cfg.pick(1.0, 1.4))];
    for x in [x0 + 1.8, x1 - 1.8] {
        parts.push(cyl(x, y, z - 0.1, 1.0, 3.2, cfg.seg(16)));
    }
    union(&parts)
}
