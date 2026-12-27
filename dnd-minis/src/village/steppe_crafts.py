"""Steppe Nomad Camp (#162), batch 4: the horn-bow maker's tent, the field forge and the mare's milk
dairy and the felt-making yard, built on the set kit (village/steppe_kit.py).

  steppe_bowyer       Horn-Bow Maker (#177, 2x2): a felt tent set back in one corner; inside, two bows
                      lashed onto curved wooden forms, a glue pot with a brush on a hearth, a stock
                      rack with wood staves, horns and hanks of sinew, and two finished bows on the
                      wall; outside, a coiled straw target with arrows, a stack of split staves, a
                      hewing stump with an adze and a heap of horns. Pieces: base, roof.
  steppe_field_forge  Field Forge (#178, 2x1): a clay hearth with a pair of skin bellows, an anvil on a
                      stump, lamellar armor and a helmet on a stand, a quenching tub, charcoal and two
                      spears, inside a felt wind screen on poles. One piece.
  steppe_dairy_tent   Mare's Milk Dairy (#179, 2x2): a felt tent with curd-drying boards on its roof;
                      inside, a leather milk skin with a paddle hung in a frame, a churn, jars, a ladle
                      rack, a low table and a cauldron on the hearth; outside, a milking stand with a
                      stool and a bucket, a foal line and two storage jars. Pieces: base, roof.
  steppe_felt_yard    Felt-Making Yard (#180, 2x2): fleece laid out on a reed mat with two beating sticks and a
                      sprinkling jug; a felt roll lashed round its pole, drag ropes run out to a toggle bar;
                      a cauldron of dye over a fire with a felt half lifted out, two cold dye pots; a stack
                      of finished felts with a cloud scroll; a patterned felt drying on a frame. One piece.

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config, rustmodel
from detailkit.config import fdm_min, fdm_pick
from village.arctic_kit import flat_rod, stitch_seam
from village.desert_kit import jar, lip_gap
from village.forest_grove import PH, _coil_target
from village.steppe_horses import _bucket, _clip, _lashing, _ring, _rope, _tub
from village.steppe_kit import (GP, bow, bowl, cloud_scroll, eagle_relief, felt_roof, felt_rug, frame, grass_plate,
                                hearth_ring, horse_relief, low_table, pot_tripod, roof_profile, tent_wall)
from village.steppe_tents import _tether
from village.swamp_works import _stump_anvil
from village.vkit import G, T, U, box, cyl, cyl_x, rod
from village.vkit_fit import make_room


# ------------------------------------------------------------------ shared parts
def _on(fr, m):
    """Place a local solid (x = u, y = v, z = n) on the face frame fr."""
    o, u, v, n = fr
    return m.transform(np.column_stack([u, v, n, o]))


def _loft(sections, sg=40):
    """Solid through elliptical sections [(z, a, b)], hulled pair by pair."""
    disc = [cyl(0, 0, 0, 1.0, 0.02, config.seg(sg)).scale((a, b, 1)).translate((0, 0, z)) for z, a, b in sections]
    return U([Manifold.batch_hull([p, q]) for p, q in zip(disc[:-1], disc[1:])])


def _tent(rng, cx, cy, inside, R=18.4, hw=33.5, dw=12.0, dh=30.2):
    """Round felt tent with its centre at (cx, cy) and `inside` (parts about the tent centre). Returns
    (solid, keep-out for the ground, ri, zt)."""
    wall, _ = tent_wall(R, hw, dw, dh, rng, seams=6)
    keep = (cyl(cx, cy, -1, R + 1.0, 60, config.seg(64))
            + box(cx - dw / 2 - 2.5, cx + dw / 2 + 2.5, cy - R - 2.2, cy, -1, 60))
    return U([wall] + inside).translate((cx, cy, 0)), keep, R - T, GP + hw


# ================================================================== #177 Horn-Bow Maker
def _bow_form(x, y, z, ang, L=12.6):
    """Bow drying in a curved form: a board on two feet whose top edge has the bow's reflexed curve, the
    bow (belly, bent limbs, upturned tips) laid along it and held by five pegged clamps."""
    def top(s):
        return z + 5.5 + 1.9 * math.cos(math.pi * abs(s) / (0.72 * L / 2))
    ss = np.linspace(-L / 2, L / 2, 33)
    w = fdm_pick(1.1, 1.2)                               # half-width of the form board
    poly = [(-L / 2, z + 1.4), (L / 2, z + 1.4)] + [(s, top(s)) for s in ss[::-1]]
    board = Manifold.extrude(CrossSection([poly]), 2 * w).rotate((90, 0, 0)).translate((0, w, 0))
    if not config.FDM:                                   # peg holes through the board
        board = board - U([Manifold.cylinder(6, 0.55, 0.55, 14).rotate((90, 0, 0)).translate((s, 3, z + 3.6)) for s in (-1.8, 0, 1.8)])
    parts = [board] + [box(s - 0.9, s + 0.9, -2.6, 2.6, z - 0.1, z + 1.7) for s in (-L / 2 + 1.4, L / 2 - 1.4)]
    hh, hw = fdm_pick(0.5, 0.6), fdm_pick(0.7, 0.8)
    pts = [np.array([s, 0, top(s) + hh * 0.7]) for s in ss]
    for p, q in zip(pts[:-1], pts[1:]):
        d = q - p
        parts.append(flat_rod(p, q, hw, hh, (-d[2], 0, d[0])))
    for sx, e in ((-1, pts[0]), (1, pts[-1])):           # stiff tips with a string nock
        tip = e + np.array([sx * 1.0, 0, 1.6])
        parts += [rod(e, tip, fdm_pick(0.5, 0.6), 10), Manifold.sphere(fdm_pick(0.62, 0.75), 10).translate(tuple(tip))]
    for s in (-5.0, -2.6, 0.0, 2.6, 5.0):                # clamps: a bar over the bow, pegged on both sides
        zc = top(s)
        parts.append(box(s - 0.5, s + 0.5, -w - 0.7, w + 0.7, zc + 0.1, zc + 1.5))
        for sy in (-1, 1):
            parts.append(cyl(s, sy * (w + 0.35), zc - 1.9, 0.5, 4.0, 10))
    return U(parts).rotate((0, 0, ang)).translate((x, y, 0))


def _horn(R, r0, sweep=165.0, ridges=True):
    """Curved horn lying on z = 0: a tapered arc of radius R, r0 thick at the butt, ridged toward the butt."""
    n = 14
    r1 = fdm_pick(0.35, 0.52)
    sph = []
    for i in range(n + 1):
        f = i / n
        a = math.radians(sweep * f)
        r = r0 + (r1 - r0) * f
        if ridges and i % 2 == 0 and 0 < f < 0.65:
            r *= 1.16
        rr = R * (1 - 0.25 * f)
        sph.append(Manifold.sphere(r, 12).translate((rr * math.cos(a), rr * math.sin(a), r0 * 0.8 + 0.5 * f)))
    return U([Manifold.batch_hull([p, q]) for p, q in zip(sph[:-1], sph[1:])]) ^ box(-3 * R, 3 * R, -3 * R, 3 * R, -0.15, 9)


def _sinew(x, y, z, L, rng):
    """Hank of sinew hung over a rail: a knot, a binding and a brush of strands."""
    sr = fdm_pick(0.4, 0.55)
    parts = [_ring(1.0, sr, "x").translate((x, y, z)), cyl(x, y, z - 2.6, 0.85, 1.0, 12),
             cyl(x, y, z - 1.8, 0.65, 1.35, 12)]   # runs up into the rail, not just touching its underside
    for k in range(6):
        a = 2 * math.pi * k / 6
        parts.append(rod((x + 0.4 * math.cos(a), y + 0.4 * math.sin(a), z - 2.0),
                         (x + 0.85 * math.cos(a), y + 0.7 * math.sin(a), z - L + rng.uniform(-0.5, 0.6)), sr, 8))
    parts.append(cyl(x, y, z - L + 1.0, 0.75, L - 3.0, 10, r2=0.5))
    return U(parts)


def _stock_rack(y, z, rng):
    """Stock rack across the tent: two posts, a low shelf with wood staves, a shelf with horns and a top
    rail with hanks of sinew."""
    X, D = 8.4, 1.7
    pr = config.r_haft(0.75)
    parts = []
    for sx in (-1, 1):
        parts += [cyl(sx * X, y, z - 0.2, pr, 22.4, 14), Manifold.sphere(1.1, 14).translate((sx * X, y, z + 22.4)),
                  box(sx * X - 0.8, sx * X + 0.8, y - D - 0.8, y + D, z - 0.1, z + 1.0)]
    parts.append(cyl_x(y, z + 20.6, config.r_haft(0.6), -X, X, 14))
    st = fdm_pick(0.9, 1.2)
    for zs in (z + 3.0, z + 8.6):
        parts.append(box(-X - 0.6, X + 0.6, y - D, y + D, zs, zs + st))
        for sx in (-1, 1):                               # brackets at 45 degrees under the shelf ends
            parts.append(Manifold.batch_hull([box(sx * X - 0.5, sx * X + 0.5, y - D, y + D, zs, zs + 0.1),
                                              box(sx * X - 0.5, sx * X + 0.5, y - 0.2, y + 0.2, zs - 1.6, zs - 1.5)]))
    zs = z + 3.0 + st                                    # split staves with square section
    for k, (dy, dz, L) in enumerate(((-1.0, 0, 13.6), (0.05, 0, 12.6), (1.1, 0, 14.0), (-0.45, 0.95, 12.8), (0.55, 0.95, 13.4))):
        x0 = -L / 2 + rng.uniform(-0.6, 0.6)
        parts.append(box(x0, x0 + L, y + dy - 0.5, y + dy + 0.5, zs + dz - 0.1, zs + dz + 0.95))
    zs = z + 8.6 + st
    for xh, a in ((-5.6, 20.0), (-1.4, -10.0), (2.6, 15.0), (6.2, -5.0)):
        parts.append(_horn(2.0, 0.8).rotate((0, 0, a)).translate((xh, y - 0.9, zs)))
    for xh, L in ((-6.0, 6.6), (-3.0, 7.4), (0.0, 6.2), (3.0, 7.2), (6.0, 6.8)):
        parts.append(_sinew(xh, y, z + 20.6, L, rng))
    return U(parts)


def _glue_hearth(x, y, z, rng):
    """Hearth with a glue pot on three trivet stones, its rim lipped, a brush standing in it and a drip."""
    parts = [hearth_ring(x, y, z, 2.7, rng)]
    for a in (30.0, 150.0, 270.0):
        parts.append(Manifold.sphere(0.8, 12).translate((x + 1.2 * math.cos(math.radians(a)), y + 1.2 * math.sin(math.radians(a)), z + 0.7)))
    zp = z + 1.1
    # starts 0.2 mm into the embers: at their exact height the pot would only touch them along a line
    pot = _loft([(-0.2, 1.05, 1.05), (1.2, 1.9, 1.9), (2.3, 1.75, 1.75), (3.0, 1.35, 1.35), (3.5, 1.65, 1.65), (4.0, 1.7, 1.7)], 28)
    if not config.FDM:
        pot = pot - cyl(0, 0, 3.3, 1.05, 2, 20)
    parts.append(pot.translate((x, y, zp)))
    for sx in (-1, 1):                                   # lug handles
        parts.append(_ring(0.75, fdm_pick(0.36, 0.52), "y").translate((x + sx * 1.9, y, zp + 2.0)))
    parts.append(rod((x + 0.2, y, zp + 3.0), (x + 1.6, y + 1.0, zp + 8.0), config.r_haft(0.45), 10))        # brush
    parts.append(Manifold.sphere(fdm_pick(0.6, 0.7), 10).translate((x + 1.6, y + 1.0, zp + 8.0)))
    parts.append(Manifold.sphere(1.0, 10).scale((0.45, 0.4, 1.0)).translate((x - 0.5, y - 1.6, zp + 2.8)))   # drip
    return U(parts)


def _wall_bow(a, ri, zc, L=12.0):
    """Finished strung bow hung upright on the lattice at angle a (degrees)."""
    c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
    r = ri - fdm_pick(0.95, 1.2)
    return bow((c * r, s * r, zc), (0, 0, 1), (-s * 1.0, c * 1.0, 0), L=L)


def _stave_stack(x, y, z, rng, L=15.0):
    """Split bow staves seasoning on two bolsters, stacked in three layers along Y with cut end faces."""
    parts = [box(x - 3.4, x + 3.4, y + s * L * 0.3 - 0.8, y + s * L * 0.3 + 0.8, z - 0.2, z + 1.4) for s in (-1, 1)]
    for j, n in enumerate((4, 3, 2)):
        for k in range(n):
            xs = x + (k - (n - 1) / 2) * 1.5
            tri = CrossSection([[(-0.85, 0), (0.85, 0), (0.7, 0.9), (0.0, 1.35), (-0.7, 0.9)]])
            Lk = L + rng.uniform(-1.6, 1.0)
            m = Manifold.extrude(tri, Lk).translate((0, 0, -Lk / 2)).rotate((90, 0, 0))
            parts.append(m.translate((xs, y + rng.uniform(-0.6, 0.6), z + 1.3 + j * 1.1)))
    tie = fdm_pick(0.4, 0.55)
    for s in (-1, 1):                                    # binding cords
        yy = y + s * L * 0.3
        parts.append(_rope([(x - 3.2, yy, z + 1.3), (x - 2.9, yy, z + 2.5), (x - 1.2, yy, z + 4.8), (x + 1.2, yy, z + 4.8), (x + 2.9, yy, z + 2.5), (x + 3.2, yy, z + 1.3)], tie))
    return U(parts)


def _hewing_stump(x, y, z, rng):
    """Stump with an adze bitten into its top, a half-hewn stave leaning on it and chips round its foot."""
    parts = [cyl(x, y, z - 0.2, 2.7, 4.8, config.seg(28), r2=2.4)]
    if not config.FDM:
        parts[0] = parts[0] - U([(cyl(x, y, z + 4.35, r + 0.14, 1, 24) - cyl(x, y, z + 4, r - 0.14, 2, 24)) for r in (0.8, 1.5)])
    zt = z + 4.6
    hr = config.r_haft(0.5)
    parts += [rod((x + 0.2, y, zt + 2.0), (x - 4.2, y - 0.8, zt + 4.4), hr, 10),
              Manifold.batch_hull([box(x - 0.4, x + 0.8, y - 0.7, y + 0.7, zt + 1.4, zt + 2.8),
                                   box(x + 0.5, x + 0.5 + fdm_pick(0.6, 1.1), y - 1.0, y + 1.0, zt - 0.4, zt - 0.3)])]
    parts.append(rod((x + 1.0, y + 4.2, z - 0.1), (x + 0.4, y + 1.6, zt + 4.0), 0.75, 6))
    for _ in range(9):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(3.2, 4.4)
        cw = fdm_pick(0.45, 0.6)
        parts.append(box(-0.8, 0.8, -cw, cw, -0.2, fdm_min(0.45, 0.7)).rotate((0, 0, rng.uniform(0, 180))).translate((x + r * math.cos(a), y + r * math.sin(a), z)))
    return U(parts)


@make_room(("base", "roof"))
def bowyer(seed=177):
    rng = np.random.default_rng(seed)
    hp = G
    cx, cy = -5.0, 5.0
    z = GP
    ri = 18.4 - T
    inside = [_bow_form(-9.6, -0.5, z, 90.0), _bow_form(9.6, -0.5, z, 90.0),
              _glue_hearth(0, 0.6, z, rng), _stock_rack(12.0, z, rng),
              felt_rug(-4.0, 4.0, -12.6, -5.2, z),
              _wall_bow(20.0, ri, z + 20.0), _wall_bow(160.0, ri, z + 20.0)]
    tent, keep, ri, zt = _tent(rng, cx, cy, inside)
    target = _coil_target(18.2, -14.6, -90.0, rng).translate((0, 0, GP - PH))
    horns = [_horn(2.9, 1.0).rotate((0, 0, a)).translate((-21.6 + dx, -20.6 + dy, GP + dz))
             for a, dx, dy, dz in ((-20.0, 0.4, -0.6, 0), (150.0, 0.6, 3.4, 0), (60.0, 0.4, 1.0, 1.2))]
    outside = [target, _stave_stack(20.4, 13.4, GP, rng), _hewing_stump(-14.6, -20.4, GP, rng)] + horns
    keep = U([keep, box(11.0, 25.4, -22.5, -4.0, -1, 40), box(16.0, 24.8, 4.6, 22.4, -1, 40),
              box(-25.4, -9.6, -25.4, -15.0, -1, 40)])
    plate = grass_plate(hp, hp, rng, keep, tufts=14, stones=3, trampled=[(-4.4, -19.6, 4.6, 2.6)],
                        prints=[(1.4, -23.4, 9.8, -16.8)])
    base = _clip(U([plate, tent] + outside), hp, hp)
    prof = roof_profile(ri, zt, 5.0, (55.0, 45.0))
    roof, _, _ = felt_roof(ri, ri + T, zt, prof, t=2.0, eave=1.4, ropes=8, poles=20, scrolls=8)
    return {"base": base, "roof": _clip(roof.translate((cx, cy, 0)), hp, hp)}


# ================================================================== #178 Field Forge
def _screen(nodes, z, H, rng):
    """Felt wind screen on poles through the plan points `nodes`: one felt panel per bay, its top edge
    sagging between the poles, with a foot hem, a stitched seam, a top rope and a motif on both faces."""
    th = fdm_pick(1.3, 1.6)
    rr = fdm_pick(0.5, 0.65)
    motifs = ("cloud", "eagle", "horse", "horse", "eagle", "cloud")
    parts = []
    for x, y in nodes:
        parts += [cyl(x, y, z - 0.6, 1.0, H + 3.2, 16), Manifold.sphere(1.25, 16).scale((1, 1, 0.9)).translate((x, y, z + H + 3.0)),
                  Manifold.sphere(1.0, 20).scale((2.0, 2.0, 0.8)).translate((x, y, z - 0.1)),
                  _lashing(x, y, z + H - 0.3, 1.0), _lashing(x, y, z + H * 0.5, 1.0)]
    for k, (a, b) in enumerate(zip(nodes[:-1], nodes[1:])):
        L = math.dist(a, b)
        u = ((b[0] - a[0]) / L, (b[1] - a[1]) / L, 0.0)
        fr = frame((a[0], a[1], z), u, (0, 0, 1))
        sg = [(t * L, H - 1.8 * 4 * t * (1 - t)) for t in np.linspace(0, 1, 13)]
        cloth = Manifold.extrude(CrossSection([[(0, -0.3), (L, -0.3)] + sg[::-1]]), th).translate((0, 0, -th / 2))
        hem = box(0, L, -0.3, 1.6, -th / 2 - 0.45, th / 2 + 0.45)
        parts += [_on(fr, cloth), _on(fr, hem), _rope([fr[0] + fr[1] * s + np.array([0, 0, h]) for s, h in sg], rr + 0.25)]
        for sgn in (-1, 1):
            o = fr[0] + fr[1] * (L / 2) + fr[3] * (sgn * th / 2)
            f2 = frame(o + np.array([0, 0, H * 0.58]), np.asarray(fr[1]) * sgn, (0, 0, 1))
            m = motifs[k % len(motifs)]
            wd = L - 3.0
            parts.append(cloud_scroll(f2, wd) if m == "cloud" else (eagle_relief if m == "eagle" else horse_relief)(f2, wd))
            q = fr[0] + fr[3] * (sgn * th / 2) + np.array([0, 0, H * 0.24])
            parts.append(stitch_seam(q + fr[1] * 1.6, q + fr[1] * (L - 1.6), fdm_pick(0.45, 0.6), 4, normal=fr[3] * sgn))
    return U(parts)


def _clay_hearth(x, y, z, rng):
    """Clay hearth: a round block with an arched ash door, a bowl of coals, a raised clay back and
    finger-smoothed bands."""
    H = 5.6
    parts = [_loft([(-0.1, 5.4, 4.9), (0.8, 5.4, 4.9), (H - 0.8, 4.7, 4.3), (H, 5.0, 4.6)], 44)]
    back = _loft([(H - 0.3, 5.0, 4.6), (H + 4.6, 4.3, 3.9)], 44) - _loft([(H - 0.5, 3.6, 3.3), (H + 5, 3.0, 2.7)], 44)
    cut = Manifold.batch_hull([box(-9, 9, -9, -0.4, H - 1, H + 0.0), box(-9, 9, -9, 2.0, H + 5, H + 5.1)])
    parts.append(back - cut)
    m = U(parts) - Manifold.sphere(1.0, 36).scale((3.5, 3.1, 2.0)).translate((0, -0.2, H + 0.05))
    door = Manifold.extrude(CrossSection([[(-1.4, 0.6), (1.4, 0.6), (1.4, 1.9), (0, 3.3), (-1.4, 1.9)]]), 3.0).rotate((90, 0, 0))
    m = m - door.translate((0, -3.2, 0))
    if not config.FDM:                                   # drying cracks in the clay
        cuts = []
        for a in (-50.0, 200.0, -20.0, 160.0, 235.0):
            aa, zz = math.radians(a), rng.uniform(1.0, 2.0)
            for _ in range(4):
                a2, z2 = aa + rng.uniform(-0.14, 0.14), zz + rng.uniform(0.6, 1.0)
                p, q = [(5.25 * math.cos(t) * (1 - 0.02 * w), 4.75 * math.sin(t) * (1 - 0.02 * w), w) for t, w in ((aa, zz), (a2, z2))]
                cuts.append(rod(p, q, 0.2, 6))
                aa, zz = a2, z2
        m = m - U(cuts)
    parts = [m, Manifold.sphere(1.0, 14).scale((1.3, 1.2, 0.8)).translate((0, -4.6, 0.1))]                 # ash spilling out
    for _ in range(16):
        a, r = rng.uniform(0, 2 * math.pi), 2.2 * math.sqrt(rng.uniform(0, 1))
        parts.append(Manifold.sphere(rng.uniform(0.65, 0.9), 8).rotate(tuple(rng.uniform(0, 90, 3))).translate((r * math.cos(a), -0.2 + r * 0.9 * math.sin(a), H - 1.4)))
    bt = fdm_pick(0.38, 0.6)                             # blade heating in the coals
    parts.append(Manifold.batch_hull([box(-0.8, 0.8, -8.4, -8.3, -bt, bt), box(-0.8, 0.8, -1.0, -0.9, -bt, bt)]).rotate((0, 0, -28)).translate((0, 0, H + 0.35)))
    return U(parts).translate((x, y, z))


def _skin_bellows(x0, x1, y, z):
    """Pair of goatskin bellows on a plank, nozzles to -X (at x0): one bag full, one pressed flat, both
    pleated, with a slatted wooden mouth and a hand strap at the +X end."""
    parts = [box(x0 + 1.0, x1 + 1.0, y - 3.9, y + 3.9, z - 0.2, z + 1.0)]
    s = Manifold.sphere(1.0, config.seg(24))
    for sy, kz in ((-1, 1.0), (1, 0.62)):
        yc = y + sy * 1.95
        L = x1 - x0
        secs = [(0.22, 0.7), (0.36, 1.35), (0.55, 1.85), (0.75, 1.95), (0.94, 1.6)]
        zc = z + 0.9 + 1.75 * kz
        balls = [s.scale((0.7, r, r * kz)).translate((x0 + f * L, yc, zc)) for f, r in secs]
        parts += [Manifold.batch_hull([p, q]) for p, q in zip(balls[:-1], balls[1:])]
        for f in np.linspace(0.4, 0.86, 5):              # pleats
            r = np.interp(f, [a for a, _ in secs], [b for _, b in secs]) + 0.28
            parts.append(s.scale((fdm_pick(0.42, 0.6), r, r * kz)).translate((x0 + f * L, yc, zc)))
        parts.append(rod((x0 + 0.24 * L, yc, zc), (x0 - 1.4, y + sy * 0.5, z + 2.6), 0.75, 14))             # nozzle
        parts.append(cyl(0, 0, -0.45, 1.05, 0.9, 16).rotate((0, 90, 0)).translate((x0 + 0.24 * L, yc, zc)))   # binding
        st = fdm_pick(0.8, 1.1)
        for dx in (0.0, st + 0.5):                       # wooden slats of the mouth
            parts.append(box(x1 - 0.4 + dx, x1 - 0.4 + dx + st, yc - 1.6, yc + 1.6, z + 0.8, zc + 1.95 * kz))
        parts.append(box(x1 - 0.4, x1 + 0.1 + 2 * st, yc - 1.0, yc + 1.0, z + 0.8, zc + 1.2 * kz))
        parts.append(_ring(1.0, fdm_pick(0.4, 0.55), "x").translate((x1 + st * 0.5, yc, zc + 1.95 * kz + 0.2)))   # hand strap
    parts.append(Manifold.batch_hull([Manifold.sphere(1.5, 16).translate((x0 - 1.0, y, z + 2.4)), Manifold.sphere(1.1, 16).translate((x0 + 0.4, y, z + 2.4)),
                                      box(x0 - 2.0, x0 + 0.8, y - 1.6, y + 1.6, z - 0.1, z)]))                # clay tuyere
    return U(parts)


def _lamellae(z0, z1, prof, n_rows):
    """Rows of overlapping lamellar plates round an elliptical body prof [(z, a, b)] from z0 up to z1."""
    zs, aa, bb = zip(*prof)
    hrow = (z1 - z0) / n_rows
    th = fdm_pick(0.7, 1.1)
    parts = []
    for j in range(n_rows):
        zm = z0 + (j + 0.5) * hrow
        a, b = np.interp(zm, zs, aa), np.interp(zm, zs, bb)
        per = math.pi * (3 * (a + b) - math.sqrt((3 * a + b) * (a + 3 * b)))
        n = int(per / fdm_pick(1.45, 2.3))
        w = per / n * 1.12
        t = np.linspace(0, 2 * math.pi, 721)              # equal steps along the ellipse
        arc = np.concatenate([[0], np.cumsum(np.hypot(np.diff(a * np.cos(t)), np.diff(b * np.sin(t))))])
        for k in range(n):
            tt = np.interp((k + 0.5 * (j % 2)) / n * arc[-1], arc, t)
            yaw = math.degrees(math.atan2(math.sin(tt) / b, math.cos(tt) / a))
            pl = box(-th / 2, th / 2, -w / 2, w / 2, -hrow * 0.56, hrow * 0.56).rotate((0, -11.0, 9.0))
            parts.append(pl.rotate((0, 0, yaw)).translate((a * math.cos(tt), b * math.sin(tt), zm)))
    return parts


def _armor_stand(x, y, z, ang):
    """Lamellar armor on a stand: crossed feet, a pole flaring into the wooden body form, a coat of
    lamellar rows with a belt and a chest disc, shoulder guards on the crossbar, and a spiked helmet with
    a lamellar neck guard and a horsehair plume."""
    parts = [box(-4.6, 4.6, -0.8, 0.8, -0.2, 1.1), box(-0.8, 0.8, -4.0, 4.0, -0.2, 1.1), cyl(0, 0, 0, 1.0, 21.0, 16)]
    prof = [(1.6, 1.0, 1.0), (5.6, 4.7, 3.5), (9.9, 2.8, 2.1), (14.2, 4.3, 2.8), (16.6, 4.3, 2.3), (18.0, 1.6, 1.5), (19.0, 1.4, 1.4)]
    parts.append(_loft(prof))
    parts += _lamellae(5.6, 16.6, prof, fdm_pick(7, 5))
    belt = _loft([(9.3, 3.7, 3.0), (10.5, 3.7, 3.0)])
    parts += [belt, box(-0.9, 0.9, -3.5, -2.5, 9.1, 10.7)]
    d = cyl(0, 0, 0, 1.6, 1.0, 28)
    if not config.FDM:
        d = d - (cyl(0, 0, 0.75, 1.15, 1, 24) - cyl(0, 0, 0, 0.8, 3, 24))
    parts.append(d.rotate((90, 0, 0)).translate((0, -2.8, 14.0)))
    parts.append(cyl_x(0, 16.4, 0.75, -5.9, 5.9, 14))
    th = fdm_pick(0.7, 1.1)
    for sx in (-1, 1):                                   # shoulder guards: three rows of plates on a backing
        g = [box(-0.5, 0.5, -2.2, 2.2, -5.2, 0.3)]
        n = fdm_pick(3, 2)
        for j in range(3):
            for k in range(n):
                yk = (k - (n - 1) / 2) * 4.4 / n
                g.append(box(-0.3, th, yk - 2.2 / n + 0.14, yk + 2.2 / n - 0.14, -0.95, 0.95).rotate((0, 7.0, 0)).translate((0.45, 0, -4.3 + j * 1.8)))
        g = U(g + [Manifold.sphere(1.0, 14).scale((0.9, 2.2, 0.8)).translate((0, 0, 0.3))])
        if sx < 0:
            g = g.mirror((1, 0, 0))
        parts.append(g.rotate((0, -14.0 * sx, 0)).translate((sx * 5.5, 0, 16.6)))
    # helmet, its plume standing up from the spike
    zh = 19.6
    neck = [(18.2, 2.5, 2.7), (20.2, 2.1, 2.3)]
    parts += [_loft([(17.4, 1.5, 1.4)] + neck)] + _lamellae(18.2, 20.0, neck, 1)
    parts.append(_loft([(zh, 2.5, 2.7), (zh + 1.0, 2.75, 2.95), (zh + 1.7, 2.6, 2.8), (zh + 2.8, 2.35, 2.5), (zh + 3.9, 1.6, 1.7), (zh + 4.7, 0.7, 0.7), (zh + 6.4, 0.55, 0.55)], 32))
    for k in range(8):                                   # riveted ribs
        a = 2 * math.pi * k / 8
        rr = fdm_pick(0.32, 0.5)
        pts = [(r * math.cos(a), r * 1.07 * math.sin(a), h) for h, r in ((zh + 1.2, 2.7), (zh + 2.8, 2.36), (zh + 3.9, 1.62), (zh + 4.7, 0.75))]
        parts += [rod(p, q, rr, 8) for p, q in zip(pts[:-1], pts[1:])]
    parts.append(Manifold.sphere(0.85, 12).translate((0, 0, zh + 6.0)))
    for k in range(9):                                   # plume
        a = 2 * math.pi * k / 9
        parts.append(rod((0.2 * math.cos(a), 0.2 * math.sin(a), zh + 5.8), (1.0 * math.cos(a), 1.0 * math.sin(a), zh + 8.8 - 0.5 * (k % 2)), fdm_pick(0.4, 0.55), 8))
    return U(parts).rotate((0, 0, ang)).translate((x, y, z))


def _spear(foot, top):
    """Spear leaning from foot to top, with a leaf-shaped blade and a collar."""
    foot, top = np.asarray(foot, float), np.asarray(top, float)
    d = (top - foot) / np.linalg.norm(top - foot)
    fr = frame(top, (1, 0, 0), np.cross(d, (1, 0, 0)))
    fr = fr if np.dot(fr[3], d) > 0 else frame(top, (-1, 0, 0), np.cross(d, (1, 0, 0)))
    k = fdm_pick(0.5, 0.75)
    blade = _loft([(-0.4, 0.5, k), (1.2, 1.1, k), (4.2, 0.45, fdm_pick(0.35, 0.5))], 16)
    return U([rod(foot, top, config.r_haft(0.5), 12), _on(fr, blade), rod(top - d * 1.0, top - d * 0.1, 0.8, 12)])


def _charcoal(x, y, z, rng):
    """Basket of charcoal with lumps spilled at its foot."""
    b = cyl(x, y, z - 0.2, 2.2, 3.4, config.seg(28), r2=2.8)
    parts = [b] + [Manifold.revolve(CrossSection.circle(fdm_pick(0.35, 0.5), 8).translate((2.2 + 0.6 * h / 3.2, 0)), 28).translate((x, y, z + h)) for h in fdm_pick((0.5, 1.4, 2.3, 3.2), (0.6, 1.9, 3.2))]
    n = fdm_pick(15, 9)                                  # lumps in the basket, then seven spilled
    for k in range(n + 7):
        a = rng.uniform(0, 2 * math.pi)
        r = 2.1 * math.sqrt(rng.uniform(0, 1)) if k < n else rng.uniform(3.0, 4.0)
        zz = z + 3.2 + 0.5 * (1 - r / 2.1) if k < n else z + 0.2
        sz = rng.uniform(*fdm_pick((0.65, 0.85), (0.9, 1.1))) if k < n else fdm_pick(0.8, 1.0)
        tilt = 40 if k < n else 15
        parts.append(box(-sz, sz, -sz * 0.7, sz * 0.7, -sz * 0.7, sz * 0.7).rotate(tuple(rng.uniform(-tilt, tilt, 3))).translate((x + r * math.cos(a), y + r * math.sin(a), zz)))
    return U(parts)


def field_forge(seed=178):
    rng = np.random.default_rng(seed)
    hx, hy = G, G / 2
    z = GP
    H = 21.0
    nodes = [(-23.6, 0.4), (-20.0, 10.2), (-10.0, 10.2), (0.0, 10.2), (10.0, 10.2), (20.0, 10.2), (23.6, 0.4)]
    parts = [_screen(nodes, z, H, rng), _clay_hearth(-12.6, 2.6, z, rng), _skin_bellows(-6.0, 4.4, 3.4, z),
             _stump_anvil(0.6, -6.4, z - 0.35, rot=0.0, s=1.3), _armor_stand(14.2, 1.4, z, 0.0),
             _tub(9.0, -8.2, z, rng, r=2.5, h=3.8), _charcoal(-20.0, -7.8, z, rng),
             _spear((5.6, 6.4, z - 0.1), (4.8, 8.8, z + H + 1.0)), _spear((8.6, 6.4, z - 0.1), (8.4, 8.8, z + H + 0.4))]
    tr = config.r_haft(0.45)                             # tongs on the ground before the hearth
    zt = z - 0.3 + tr * 0.7                              # they lie in the trampled patch, 0.3 mm down
    parts += [rod((-12.8, -8.8, zt), (-7.0, -8.0, zt), tr, 10), rod((-12.6, -7.6, zt), (-7.2, -9.2, zt), tr, 10)]
    work = U(parts)
    keep = work + box(-15.0, 13.0, -12.7, 8.0, -1, 30)
    plate = grass_plate(hx, hy, rng, keep, tufts=9, stones=2, trampled=[(-5.0, -7.4, 8.6, 4.2)],
                        prints=[(14.0, -10.0, 22.6, -5.6)])
    return {"base": _clip(plate + work, hx, hy)}


# ================================================================== #179 Mare's Milk Dairy
def _milk_skin(x, y, z, ang):
    """Leather milk skin hung in a frame by two ropes and a neck thong: a stitched, wide-bottomed hide bag with a cloud
    scroll on its front (-Y before rotation), the paddle standing out of its neck."""
    X, H = 5.2, 17.0
    pr = config.r_haft(0.8)
    parts = []
    for sx in (-1, 1):
        parts += [cyl(sx * X, 0, z - 0.2, pr, H + 1.2, 14), box(sx * X - 0.8, sx * X + 0.8, -2.8, 2.8, z - 0.1, z + 1.0),
                  _lashing(sx * X, 0, z + H - 1.0, pr)]
        for sy in (-1, 1):                               # foot braces
            parts.append(rod((sx * X, sy * 2.4, z + 0.6), (sx * X, 0, z + 5.0), config.r_haft(0.5), 10))
    parts.append(cyl_x(1.6, z + H - 1.0, config.r_haft(0.7), -X - 1.4, X + 1.4, 14))
    parts += [rod((sx * X, 0, z + H - 1.0), (sx * X, 1.6, z + H - 1.0), config.r_haft(0.7), 10) for sx in (-1, 1)]
    zb = z + 1.4
    bag = _loft([(0, 1.6, 1.0), (0.7, 3.2, 1.9), (2.4, 3.8, 2.3), (5.0, 3.3, 2.0), (8.0, 2.0, 1.4), (9.4, 1.2, 1.1), (10.6, 1.6, 1.4), (11.0, 1.6, 1.4)])
    parts.append(bag.translate((0, 0, zb)))
    parts.append(cyl(0, 0, zb + 9.0, fdm_pick(1.5, 1.6), 0.8, 20))                                          # neck binding
    parts.append(cyl(0, 0, z - 0.1, 1.5, 1.8, 18, r2=1.3))                                                  # block under the bag
    sr = fdm_pick(0.4, 0.55)
    for sx in (-1, 1):                                   # side seams and hanging ropes from the shoulders
        side = [(3.8, 2.4), (3.3, 5.0), (2.0, 8.0)]
        parts += [rod((sx * a, 0, zb + h), (sx * a2, 0, zb + h2), sr + 0.1, 8) for (a, h), (a2, h2) in zip(side[:-1], side[1:])]
        parts.append(_rope([(sx * 2.3, 0, zb + 7.4), (sx * 3.0, 0.8, z + 12.6), (sx * 3.4, 1.6, z + H - 1.0)], sr + 0.05))
        parts.append(_ring(pr + 0.2, sr, "x").translate((sx * 3.4, 1.6, z + H - 1.0)))
    parts.append(cloud_scroll(frame((0, -2.12, zb + 3.4), (1, 0, 0), (0, 0.10, 1)), 5.0, turns=fdm_pick(1.0, 0.7)))
    parts += [rod((0, 0, zb + 9.0), (0.5, -2.2, z + 21.0), config.r_haft(0.6), 12), Manifold.sphere(1.0, 14).translate((0.5, -2.2, z + 21.0))]   # paddle
    return U(parts).rotate((0, 0, ang)).translate((x, y, 0))


def _churn(x, y, z, r=2.3, h=8.4):
    """Tall staved churn with three hoops, a lid and a dasher."""
    sg = config.seg(36)
    body = cyl(x, y, z - 0.2, r, h + 0.2, sg, r2=r * 0.72)
    if not config.FDM:
        body = body - U([rod((x + r * math.cos(a), y + r * math.sin(a), z + 0.3), (x + 0.72 * r * math.cos(a), y + 0.72 * r * math.sin(a), z + h - 0.3), 0.16, 6)
                         for a in np.linspace(0, 2 * math.pi, 12, endpoint=False)])
    hb = fdm_pick(0.35, 0.5)
    parts = [body]
    for f in (0.08, 0.45, 0.82):
        rr = r * (1 - 0.28 * f) + hb
        parts.append(cyl(x, y, z + f * h, rr, fdm_pick(0.8, 1.2), sg))
    parts += [cyl(x, y, z + h - 0.1, r * 0.72 + 0.35, 1.0, sg), cyl(x, y, z + h, 0.95, 1.7, 16),
              rod((x, y, z + h), (x + 0.5, y - 0.3, z + h + 6.0), config.r_haft(0.55), 12),
              rod((x - 1.0, y - 0.3, z + h + 6.0), (x + 2.0, y - 0.3, z + h + 6.0), config.r_haft(0.55), 10)]
    return U(parts)


def _ladle(L, r=1.15):
    """Ladle hanging along -Z from the origin: a hooked handle and a round bowl opening to -Y."""
    hr = config.r_haft(0.4)
    b = Manifold.sphere(r, 18).scale((1, 0.85, 1))
    if not config.FDM:
        b = b - Manifold.sphere(r * 0.62, 14).translate((0, -r * 0.75, 0))
    return U([rod((0, 0, 0.2), (0, 0, -L), hr, 10), b.translate((0, -0.2, -L - r * 0.6))])


def _ladle_rack(y, z, X=6.2):
    """Rail between two posts at the back wall with four ladles and a strainer hanging from it."""
    pr = config.r_haft(0.7)
    parts = [cyl_x(y, z + 17.0, config.r_haft(0.65), -X - 0.8, X + 0.8, 14)]
    for sx in (-1, 1):
        parts += [cyl(sx * X, y, z - 0.2, pr, 18.6, 14), Manifold.sphere(1.05, 12).translate((sx * X, y, z + 18.4))]
    hk = fdm_pick(0.4, 0.55)
    for xl, L in ((-4.4, 5.2), (-1.8, 6.6), (0.8, 5.6)):
        parts += [_ladle(L).translate((xl, y - 0.9, z + 16.6)), _ring(0.95, hk, "x").translate((xl, y, z + 17.0))]
    s = cyl(0, 0, 0, 1.5, fdm_pick(0.8, 1.1), 24)        # skimmer: a flat perforated disc
    if not config.FDM:
        s = s - U([cyl(dx, dy, -1, 0.25, 3, 8) for dx, dy in ((0, 0), (0.75, 0), (-0.75, 0), (0, 0.75), (0, -0.75))])
    parts += [s.rotate((90, 0, 0)).translate((3.6, y - 0.5, z + 9.6)), rod((3.6, y - 0.9, z + 16.8), (3.6, y - 0.9, z + 10.4), config.r_haft(0.4), 10),
              _ring(0.95, hk, "x").translate((3.6, y, z + 17.0))]
    return U(parts)


def _milking_stand(x, y, z, rng):
    """Milking stand along X: a planked platform on legs with a neck yoke and a feed box at the -X end."""
    L, W, H = 11.0, 6.4, 3.0
    bt = fdm_pick(1.0, 1.2)
    top = box(-L / 2, L / 2, -W / 2, W / 2, z + H - bt, z + H)
    if not config.FDM:
        top = top - U([box(-L, L, yy - 0.15, yy + 0.15, z + H - 0.3, z + H + 1) for yy in (-1.6, 0, 1.6)])
    parts = [top]
    for sx in (-1, 1):
        parts.append(box(sx * (L / 2 - 1.2) - 0.7, sx * (L / 2 - 1.2) + 0.7, -W / 2 + 0.3, W / 2 - 0.3, z - 0.2, z + H - 0.2))
    xp = -L / 2 + 0.8
    for sy in (-1, 1):                                   # yoke: outer posts, inner neck bars, rails
        parts += [cyl(xp, sy * (W / 2 - 0.7), z - 0.2, 0.8, 12.6, 14), Manifold.sphere(0.95, 12).translate((xp, sy * (W / 2 - 0.7), z + 12.4)),
                  cyl(xp, sy * 1.1, z + H - 0.2, config.r_haft(0.5), 8.4, 12)]
    for zz in (z + H + 1.6, z + 11.0):
        parts.append(box(xp - 0.55, xp + 0.55, -W / 2 + 0.5, W / 2 - 0.5, zz - 0.55, zz + 0.55))
    fb = box(xp - 3.0, xp - 0.3, -2.4, 2.4, z - 0.2, z + 4.6) - box(xp - 3.0 + fdm_pick(0.7, 1.1), xp - 0.3 - fdm_pick(0.7, 1.1), -1.7, 1.7, z + 3.6, z + 6)
    parts.append(fb)
    for _ in range(7):
        parts.append(Manifold.sphere(fdm_pick(0.45, 0.6), 8).translate((xp - 1.65 + rng.uniform(-0.4, 0.4), rng.uniform(-1.3, 1.3), z + 3.75)))
    parts.append(box(L / 2 - 0.1, L / 2 + 1.8, -2.0, 2.0, z - 0.2, z + 1.5))                                 # step
    return U(parts).translate((x, y, 0))


def _stool(x, y, z, r=1.8, h=3.0):
    lr = config.r_haft(0.5)
    parts = [cyl(x, y, z + h - fdm_pick(0.9, 1.1), r, fdm_pick(0.9, 1.1), 24)]
    for a in (90.0, 210.0, 330.0):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        parts.append(rod((x + c * r * 0.6, y + s * r * 0.6, z + h - 0.4), (x + c * r, y + s * r, z - 0.2), lr, 10))
    return U(parts)


def _roof_frame(prof, R, zt, t, eave, i, a):
    """Frame on the outer face of a kit felt roof at profile point i and angle a (degrees): u level round
    the roof, v up the slope. Repeats the shell offset of steppe_kit.felt_roof."""
    re = R + eave
    th0 = math.atan2(prof[1][1] - prof[0][1], prof[0][0] - prof[1][0])
    led = lip_gap() + 0.9
    t = max(t, math.cos(th0) * (1.0 + (re - prof[0][0] + led) * math.tan(th0)))
    (r0, z0), (r1, z1) = prof[i], prof[i + 1]
    d = np.array([r1 - r0, z1 - z0]) / math.hypot(r1 - r0, z1 - z0)
    r, z = r0 - led + d[1] * t, z0 - d[0] * t
    c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
    return frame((c * r, s * r, z), (-s, c, 0), (c * d[0], s * d[0], d[1]))


def _curd_board(W, L, rng):
    """Curd-drying board on the roof slope (local x level, y up the slope, z out): a planked tray let into
    the felt, side and foot rims, rows of pressed curd cakes, and lashings to the ropes."""
    b0, b1 = -1.7, fdm_pick(1.0, 1.1)
    tray = box(-W / 2, W / 2, -L / 2, L / 2, b0, b1)
    if not config.FDM:
        tray = tray - U([box(xx - 0.14, xx + 0.14, -L, L, b1 - 0.3, b1 + 1) for xx in (-W / 6, W / 6)])
    rw = fdm_pick(0.7, 1.1)
    rims = [box(-W / 2, W / 2, -L / 2, -L / 2 + rw, b0, b1 + 1.0), box(-W / 2, W / 2, L / 2 - rw, L / 2, b0, b1 + 0.7)]
    rims += [box(sx * (W / 2 - rw / 2) - rw / 2, sx * (W / 2 - rw / 2) + rw / 2, -L / 2, L / 2, b0, b1 + 0.7) for sx in (-1, 1)]
    parts = [tray] + rims
    nx, ny = fdm_pick((3, 4), (2, 3))
    px, py = (W - 2 * rw) / nx, (L - 2 * rw) / ny
    for i in range(nx):
        for j in range(ny):
            c = Manifold.sphere(1.0, 14).scale((px * 0.41, py * 0.41, 0.95))
            parts.append(c.rotate((0, 0, rng.uniform(-8, 8))).translate(((i - (nx - 1) / 2) * px, (j - (ny - 1) / 2) * py, b1)))
    rr = fdm_pick(0.42, 0.55)
    for sx in (-1, 1):                                   # lashings up the slope
        parts.append(rod((sx * (W / 2 - 0.8), L / 2 - 0.4, b1 + 0.2), (sx * (W / 2 - 1.6), L / 2 + 3.6, -0.1), rr, 8))
        parts.append(Manifold.sphere(rr * 1.7, 10).translate((sx * (W / 2 - 0.8), L / 2 - 0.4, b1 + 0.6)))
    return U(parts)


@make_room(("base", "roof"))
def dairy_tent(seed=179):
    rng = np.random.default_rng(seed)
    hp = G
    cx, cy = 5.0, 5.0
    z = GP
    zt_ = z + 2.8
    inside = [hearth_ring(0, 0, z, 2.6, rng), pot_tripod(0, 0, z, 8.0, pot_r=2.0),
              _milk_skin(-9.4, 1.0, z, 90.0), _churn(9.8, 3.4, z), _ladle_rack(13.0, z),
              low_table(0, 9.6, z, 9.0, 4.0), jar(-3.0, 9.8, zt_, 1.1, 3.4), jar(-0.4, 10.0, zt_, 0.9, 2.8),
              bowl(2.0, 9.2, zt_), bowl(3.4, 10.4, zt_, 0.8, 0.7),
              jar(9.0, 9.0, z, 2.0, 6.4), jar(-9.0, 9.6, z, 1.9, 5.8), jar(-5.6, 12.2, z, 1.4, 4.4),
              _bucket(9.6, -2.6, z), _stool(10.2, -7.4, z, 1.7, 3.0),
              felt_rug(-4.0, 4.0, -12.6, -5.0, z)]
    tent, keep, ri, zt = _tent(rng, cx, cy, inside)
    foal = _tether(-12.0, 12.0, 0.0, rng).rotate((0, 0, 90)).translate((-20.4, 8.6, 0))
    outside = [_milking_stand(-15.6, -19.6, GP, rng), _stool(-13.6, -13.4, GP), _bucket(-18.4, -13.6, GP), foal,
               jar(19.4, -20.0, GP, 2.4, 7.0, handle=True), jar(15.0, -21.2, GP, 1.9, 5.4)]
    keep = U([keep, box(-25.4, -7.6, -24.0, -10.6, -1, 40), box(-22.6, -18.0, -5.0, 22.4, -1, 40), box(12.6, 23.4, -24.0, -17.2, -1, 40)])
    plate = grass_plate(hp, hp, rng, keep, tufts=14, stones=3, trampled=[(5.0, -19.4, 5.0, 2.6), (-17.2, -8.6, 3.4, 1.6)],
                        prints=[(-16.4, 11.0, -11.6, 22.6)])
    base = _clip(U([plate, tent] + outside), hp, hp)
    prof = roof_profile(ri, zt, 5.0, (52.0, 45.0))
    R, t, eave = ri + T, 2.0, 1.4
    roof, _, _ = felt_roof(ri, R, zt, prof, t=t, eave=eave, ropes=8, poles=20, scrolls=0)
    adds = []
    for k in range(8):
        a = 45.0 * k + 22.5
        if k % 2:                                        # boards on four bays, scrolls on the other four
            adds.append(_on(_roof_frame(prof, R, zt, t, eave, 9, a), _curd_board(7.4, 9.0, rng).rotate((-5.0, 0, 0)).translate((0, 0, 0.2))))
        else:
            adds.append(cloud_scroll(_roof_frame(prof, R, zt, t, eave, 5, a), 6.0))
    roof = U([roof] + adds)
    return {"base": base, "roof": _clip(roof.translate((cx, cy, 0)), hp, hp)}


# ================================================================== #180 Felt-Making Yard
def felt_yard():
    return rustmodel.pieces("steppe_felt_yard")


STEPPE_CRAFTS = {
    "steppe_felt_yard": ("Felt-Making Yard", (2, 2), felt_yard),
    "steppe_bowyer": ("Horn-Bow Maker", (2, 2), bowyer),
    "steppe_field_forge": ("Field Forge", (2, 1), field_forge),
    "steppe_dairy_tent": ("Mare's Milk Dairy", (2, 2), dairy_tent),
}

bowyer.open_view = dairy_tent.open_view = (("roof",),)
field_forge.open_view = felt_yard.open_view = ((),)
bowyer.open_el = dairy_tent.open_el = 74.0
field_forge.open_el = 45.0
felt_yard.open_el = 50.0


# /// mesh_viewer
# {"path": "dnd-minis/src/village/steppe_crafts.py",
#  "items": [
#   {"id": "village:steppe_bowyer", "name": "Horn-Bow Maker", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/steppe_bowyer.jpg", "function": "bowyer",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}},
#   {"id": "village:steppe_dairy_tent", "name": "Mare's Milk Dairy", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/steppe_dairy_tent.jpg", "function": "dairy_tent",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}},
#   {"id": "village:steppe_felt_yard", "name": "Felt-Making Yard", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/steppe_felt_yard.jpg", "function": "felt_yard",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}},
#   {"id": "village:steppe_field_forge", "name": "Field Forge", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/steppe_field_forge.jpg", "function": "field_forge",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}}
#  ]}
# ///
