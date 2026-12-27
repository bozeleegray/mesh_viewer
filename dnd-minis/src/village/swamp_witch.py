"""Swamp Stilt Village (#293): Crooked Witch's Hut (#298). The builder returns {piece_name: Manifold}
in assembled position and is registered in buildings.BUILDINGS. Water base, reeds, wattle walls and
hearth come from swamp.py; piles, platform, ladder and handrail from the #140 stilt kit (stilts.py);
small shelf props from swamp_water.py.

The lean: the hut walls are sheared about the hut floor, so they tilt over towards the right-front,
and their top is cut to a plane tilted along the lean plus a few degrees more slump to the right. The
roof is built straight and tilted as one rigid piece onto that plane (a shear or warp of the roof
thins the thatch-row lips), so its locating lip runs parallel to the leaning walls.
Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.vkit import G, T, D, U, box, cyl, cyl_x, cyl_y, gable_roof, rod
from village.vkit_fit import make_room
from village.stilts import cross_brace, footing, handrail, ladder, lashing, plank_platform, round_pile
from village.swamp import WATER, _hearth, _jar, _reed_mat, _ridge_bands, _wattle_house, lily_pad, reeds, water_plate
from village.swamp_water import _bottle, _cabinet, _herb_bundle, _mushroom_string, _shelf_load, _toadstool

LEAN_X, LEAN_Y = 0.085, -0.03       # shear: walls drift +X and -Y (towards the front) per mm of height


def _shear(m, kx=LEAN_X, ky=LEAN_Y):
    """Shear about the plane z = 0: (x, y, z) -> (x + kx z, y + ky z, z)."""
    return m.transform(np.array([[1.0, 0.0, kx, 0.0], [0.0, 1.0, ky, 0.0], [0.0, 0.0, 1.0, 0.0]]))


SLUMP = 3.0                         # extra roll of the roof (and wall top) towards +X, degrees


def _seat(m, hw):
    """Place m, built with its seat plane at z = 0 about the origin, onto the top of the sheared
    walls of height hw: tilted so its local Z runs along the lean direction (kx, ky, 1), plus SLUMP
    degrees more roll towards +X, and moved to the sheared wall-top centre (kx hw, ky hw, hw). The
    roof's lip stays parallel to the leaning walls within 3 degrees (0.16 mm over the 3 mm lip,
    inside the 0.3 mm fit clearance)."""
    phi = math.atan(LEAN_X) + math.radians(SLUMP)
    psi = math.asin(-LEAN_Y / math.sqrt(1 + LEAN_X ** 2 + LEAN_Y ** 2))
    ry = np.array([[math.cos(phi), 0, math.sin(phi)], [0, 1, 0], [-math.sin(phi), 0, math.cos(phi)]])
    rx = np.array([[1, 0, 0], [0, math.cos(psi), -math.sin(psi)], [0, math.sin(psi), math.cos(psi)]])
    o = np.array([[LEAN_X * hw], [LEAN_Y * hw], [hw]])
    return m.transform(np.hstack([ry @ rx, o]))


# ------------------------------------------------------------------ props
def _skull(s=1.0, candle=True):
    """Skull lantern resting on z = 0, facing -Y, about 4 s mm wide: a domed cranium, cheek and jaw
    masses, two deep eye sockets, a nose hole and a mouth groove. candle=True: a stub candle with
    a wax drip and a flame on the crown. Returns (skull, top_z)."""
    sg = config.seg(32)
    cran = Manifold.sphere(1.0, sg).scale((2.0, 2.3, 2.0)).translate((0, 0.35, 2.7))
    face = Manifold.sphere(1.0, sg).scale((1.75, 1.4, 1.45)).translate((0, -1.0, 1.9))
    jaw = Manifold.sphere(1.0, sg).scale((1.35, 1.25, 1.0)).translate((0, -1.25, 1.0))
    sk = U([cran, face, jaw]) ^ box(-5, 5, -5, 5, 0.0, 10)
    # FDM: sockets further apart, a smaller nose hole and a lower, shallower mouth, so the bone between them is not a sliver
    er, ex = fdm_pick((0.62, 0.78), (0.58, 0.98))
    cuts = [Manifold.sphere(er, config.seg(20)).scale((1.0, 1.1, 1.0)).translate((sx * ex, -2.25, 2.55)) for sx in (-1, 1)]
    cuts.append(Manifold.sphere(fdm_pick(0.36, 0.4), config.seg(16)).scale((1.0, 1.4, 1.2)).translate((0, -2.35, 1.75)))
    cuts.append(box(-1.05, 1.05, -3.5, fdm_pick(-1.9, -2.1), fdm_pick(1.05, 0.5), fdm_pick(1.37, 0.9)))
    if not config.FDM:  # tooth notches along the upper row
        cuts += [box(x - 0.15, x + 0.15, -3.5, -2.0, 1.3, 1.7) for x in (-0.55, 0.0, 0.55)]
    sk = D(sk, cuts)
    top = 4.7
    parts = [sk]
    if candle:
        cr = fdm_pick(0.7, 0.8)
        parts.append(cyl(0, 0.4, top - 0.3, cr, 2.0, config.seg(20)))
        parts.append(Manifold.sphere(1.0, config.seg(16)).scale((cr + 0.15, cr + 0.15, 0.6)).translate((0, 0.4, top - 0.1)))
        parts.append(Manifold.sphere(0.55, config.seg(16)).scale((0.7, 0.7, 1.0)).translate((cr * 0.7, 0.0, top + 0.9)))
        parts.append(Manifold.sphere(fdm_pick(0.48, 0.55), config.seg(16)).scale((1.0, 1.0, 1.7)).translate((0, 0.4, top + 2.2)))
        top += 3.4
    s *= fdm_pick(1.0, 1.25)          # FDM: a larger skull keeps the socket rims at the 1 mm minimum
    return U(parts).scale((s, s, s)), top * s


def _skull_post(x, y, z0, h, rng, tilt=(0.0, 0.0), s=1.0, rot=0.0, lash=True):
    """Crooked pole from z0 rising h mm, a skull lantern (candle lit) on its top, tilted by
    tilt = (about X, about Y) degrees about the foot. rot: skull yaw."""
    pr = config.r_haft(0.85)
    pole = cyl(0, 0, -0.4, pr, h + 0.9, config.seg(16), r2=pr * 0.9)
    sk, _ = _skull(s)
    parts = [pole, sk.rotate((0, 0, rot)).translate((0, 0, h))]
    if lash:
        parts.append(lashing(0, 0, h - 3.0, pr, turns=1))
    return U(parts).rotate((tilt[0], tilt[1], 0)).translate((x, y, z0))


def _charm(x, y, z_top, rng, L=3.0):
    """Hanging twig charm: a cord dropping L mm from z_top to a lashed cross of two sticks (one
    long upright, one short crossbar, turned to a random yaw), with two bone beads hanging under
    the crossbar ends."""
    rs = config.r_haft(0.45)
    cord = rod((0, 0, 0.3), (0, 0, -L - 0.4), config.r_haft(0.35))
    zc = -L - 1.0
    up = rod((0, 0, zc + 1.2), (0, 0, zc - 4.6), rs)
    bar = rod((-2.0, 0, zc - 0.6), (2.0, 0, zc - 0.6), rs)
    knot = Manifold.sphere(rs + 0.3, config.seg(16)).translate((0, 0, zc - 0.6))
    parts = [cord, up, bar, knot]
    for sx in (-1, 1):
        parts.append(rod((sx * 1.8, 0, zc - 0.6), (sx * 1.8, 0, zc - 2.6), config.r_haft(0.35)))
        parts.append(cyl(sx * 1.8, 0, zc - 4.0, fdm_pick(0.55, 0.65), 1.6, config.seg(16)))
    parts.append(Manifold.sphere(fdm_pick(0.6, 0.7), config.seg(16)).translate((0, 0, zc - 4.8)))
    return U(parts).rotate((0, 0, float(rng.uniform(0, 180)))).translate((x, y, z_top))


def _cauldron(x, y, z, r=4.2, rng=None):
    """Three-legged iron cauldron standing at z: a round-bellied pot with a rolled rim and two lug
    ears, filled to below the rim with brew carrying bubbles, and a paddle leaning in it."""
    sg = config.seg(48)
    wt = fdm_pick(0.8, 1.4)
    legs_h = 2.2
    zc = z + legs_h + r * 0.75            # belly centre
    z_rim = zc + r * 0.55
    z_brew = zc + r * 0.25
    outer = Manifold.sphere(1.0, sg).scale((r, r, r * 0.88)).translate((x, y, zc))
    inner = Manifold.sphere(1.0, sg).scale((r - wt, r - wt, r * 0.88 - wt)).translate((x, y, zc))
    rim_r = math.sqrt(max(r * r * (1 - ((z_rim - zc) / (r * 0.88)) ** 2), 1.0))
    if config.FDM:  # the thicker wall ends the hollow just below the rim: carry the mouth through, or a skin closes the pot (#1308)
        inner += cyl(x, y, z_brew, rim_r - wt + 0.1, z_rim + 1 - z_brew, sg)
    pot = (outer ^ box(x - 2 * r, x + 2 * r, y - 2 * r, y + 2 * r, z, z_rim)) - (inner ^ box(x - 2 * r, x + 2 * r, y - 2 * r, y + 2 * r, z_brew, z_rim + 5))
    rim = cyl(x, y, z_rim - 0.5, rim_r + 0.5, 1.0, sg) - cyl(x, y, z_rim - 1, rim_r - wt + 0.1, 3, sg)
    parts = [pot, rim]
    for a in (90.0, 210.0, 330.0):        # legs
        c, s_ = math.cos(math.radians(a)), math.sin(math.radians(a))
        parts.append(cyl(x + r * 0.55 * c, y + r * 0.55 * s_, z - 0.05, fdm_pick(0.7, 0.8), legs_h + 1.6, config.seg(16), r2=0.95))
    for sx in (-1, 1):                    # lug ears
        parts.append(cyl_x(y, z_rim - 0.9, fdm_pick(0.7, 0.8), x + sx * (rim_r - 0.2), x + sx * (rim_r + 1.2), config.seg(16)) if sx > 0 else
                     cyl_x(y, z_rim - 0.9, fdm_pick(0.7, 0.8), x - rim_r - 1.2, x - rim_r + 0.2, config.seg(16)))
    rng = rng or np.random.default_rng(0)
    for _ in range(4):                    # bubbles on the brew
        a = rng.uniform(0, 2 * math.pi)
        dd = rng.uniform(0.0, (rim_r - wt) * 0.4)
        br = rng.uniform(0.55, 0.85)
        parts.append(Manifold.sphere(br, config.seg(16)).translate((x + dd * math.cos(a), y + dd * math.sin(a), z_brew - br * 0.3)))
    pa, pb = (x - 0.6, y + 0.8, z_brew - 0.2), (x + rim_r + 2.6, y - 1.5, z_rim + 6.5)
    parts.append(rod(pa, pb, config.r_haft(0.55)))
    parts.append(box(-0.6, 0.6, -0.5, 0.5, -1.8, 0.3).translate(pa))
    return U(parts)


# ------------------------------------------------------------------ Crooked Witch's Hut (#298)
def _ell(c, r):
    """Ellipsoid manifold at c with semi-axes r."""
    return Manifold.sphere(1.0, config.seg(20)).scale(tuple(r)).translate(tuple(c))


def _black_cat(x, y, z, rot=0.0, s=1.0):
    """A cat sitting upright on z, facing -Y (rotated by rot degrees): haunches, a narrow chest, a round
    head with two pointed ears, and its tail curled round its front paws."""
    p = [_ell((0, 0.4 * s, 1.3 * s), (1.35 * s, 1.6 * s, 1.35 * s)),         # haunches
         _ell((0, -0.4 * s, 2.6 * s), (0.95 * s, 0.95 * s, 1.5 * s)),        # chest
         _ell((0, -0.7 * s, 4.25 * s), (0.95 * s, 0.9 * s, 0.85 * s)),       # head
         _ell((0, -1.45 * s, 4.05 * s), (0.42 * s, 0.4 * s, 0.32 * s))]      # muzzle
    er = fdm_pick(0.32 * s, 0.5)
    for sx in (-1, 1):
        p.append(Manifold.cylinder(1.0 * s, er * 1.3, fdm_pick(er * 0.3, 0.55), config.seg(12)).rotate((-10, sx * 18, 0))
                 .translate((sx * 0.55 * s, -0.6 * s, 4.8 * s)))                # ears
        p.append(cyl(sx * 0.45 * s, -1.1 * s, 0.0, 0.38 * s, 2.0 * s, config.seg(12)))  # forelegs
    tr = fdm_pick(0.34, 0.5) * s
    pts = [(1.2 * s, 1.2 * s, 0.4 * s), (1.5 * s, -0.3 * s, 0.4 * s), (0.8 * s, -1.6 * s, 0.45 * s), (-0.6 * s, -1.8 * s, 0.45 * s)]
    p += [rod(a, b, tr) for a, b in zip(pts[:-1], pts[1:])] + [Manifold.sphere(tr, config.seg(12)).translate(q) for q in pts]
    return U(p).rotate((0, 0, rot)).translate((x, y, z))


def _crow(s=1.0):
    """A crow perched on z = 0, facing -Y: a plump body, a head with a heavy beak, folded wings and a
    fanned tail, on two short legs."""
    p = [_ell((0, 0.3 * s, 1.6 * s), (0.9 * s, 1.6 * s, 0.95 * s)),
         _ell((0, -1.2 * s, 2.4 * s), (0.65 * s, 0.65 * s, 0.62 * s)),
         Manifold.cylinder(1.0 * s, 0.32 * s, fdm_pick(0.08, 0.3) * s, config.seg(12)).rotate((90, 0, 0)).translate((0, -1.7 * s, 2.3 * s)),  # beak
         _ell((0, 2.0 * s, 1.5 * s), (0.75 * s, 1.1 * s, fdm_pick(0.22, 0.45) * s))]                      # tail
    for sx in (-1, 1):
        p.append(_ell((sx * 0.75 * s, 0.6 * s, 1.75 * s), (0.3 * s, 1.5 * s, 0.6 * s)))                    # folded wing
        p.append(cyl(sx * 0.3 * s, -0.1 * s, -0.2 * s, fdm_pick(0.22, 0.4) * s, 1.2 * s, config.seg(10)))  # leg
    return U(p)


@make_room(("base", "hut"))
def swamp_witch_hut(seed=298):
    """Crooked Witch's Hut (2x2): a wattle hut on six braced log piles in a water base, its walls
    leaning over towards the front-right and its reed-thatch roof slumped further to the right on a
    tilted wall top, with a crooked, elbowed stovepipe under a rain hat. The plank platform carries
    the hut and an open front porch: a big three-legged cauldron of bubbling brew with a paddle over
    a stone-ringed fire, two crooked poles crowned with candle-lit skull lanterns, a gallows post with
    a skull lantern hanging from its arm, and a pole rack on the right hung with twig-and-bone charms
    and herb bundles. Inside: a hearth with a pot, a shelf cabinet of bottles and jars with a skull
    on top, a sleeping mat, and a pole under the eaves hung with charms, herbs and mushrooms. Two
    more skull stakes stand in the water at the front; toadstools grow on a mud bank at the back.
    Detail pass: a rickety table inside the door with an open spell book, a mortar and pestle and a
    candle, and a stool; her broom leaning beside the door; a black cat on the porch; a crow on the ridge.
    The roof lifts off. Pieces: base, hut, roof."""
    rng = np.random.default_rng(seed)
    pw, pd, pcy = 42.0, 40.0, 1.0
    z_p = 14.0
    pr = 2.0
    pile_ys = (-15.0, 17.0)
    pile_xy = [(x, y) for y in pile_ys for x in (-17.0, 0.0, 17.0)]
    joists = (pile_ys[0] - pcy, 0.0, pile_ys[1] - pcy)
    w, d, hw = 24.0, 20.0, 40.0
    hcx, hcy = -3.0, 9.0                    # hut x -15 .. 9 and y -1 .. 19 at the floor

    # ---- base
    plate = water_plate(2, 2, rng, piles=[(x, y, pr) for x, y in pile_xy], bank=(-15.0, 20.5, 9.0, 6.0))
    piles = [round_pile(x, y, 0.6, z_p, pr, rng) for x, y in pile_xy]
    feet = [footing(x, y, WATER, pr, rng) for x, y in pile_xy]
    braces = []
    for y in pile_ys:
        braces.append(cross_brace((-17.0, y), (0.0, y), 5.0, z_p - 3.5, pr))
        braces.append(cross_brace((0.0, y), (17.0, y), 5.0, z_p - 3.5, pr))
    for x in (-17.0, 17.0):
        braces.append(cross_brace((x, pile_ys[0]), (x, pile_ys[1]), 5.0, z_p - 3.5, pr, lash=False))
    y_front = pcy - pd / 2
    lad = ladder((5.0, y_front - 5.0, WATER - 0.5), (5.0, y_front - 1.5, z_p + 4.6), 7.0, rungs=5)
    zb = WATER + 2.0
    shrooms = [_toadstool(-18.5, 20.0, zb, 2.4, 1.5), _toadstool(-14.0, 22.0, zb - 0.4, 1.7, 1.1),
               _toadstool(-10.5, 19.5, zb - 0.5, 2.0, 1.2), _toadstool(-20.5, 23.0, zb - 0.8, 1.4, 0.9)]
    stakes = [_skull_post(-21.5, -21.5, 0.6, 14.0, rng, tilt=(-6.0, -5.0), rot=-15.0),
              _skull_post(21.5, -21.0, 0.6, 11.5, rng, tilt=(5.0, 7.0), rot=20.0)]
    stakes += [footing(-21.5, -21.5, WATER, 0.9, rng), footing(21.5, -21.0, WATER, 0.9, rng)]
    deco = [reeds(22.0, 12.0, 7, rng, spread=1.5), reeds(-22.0, -6.0, 6, rng, spread=1.5, h=(6.0, 9.0)),
            reeds(-4.0, 22.5, 5, rng, spread=1.3, h=(6.0, 9.0)), reeds(14.5, -22.5, 5, rng, spread=1.2, h=(5.0, 8.0)),
            lily_pad(-12.0, -22.0, 2.2, rng), lily_pad(-6.5, 7.0, 2.4, rng), lily_pad(12.0, 22.5, 2.0, rng),
            lily_pad(22.0, -3.5, 1.8, rng)]
    hx_, hy_ = G - 0.05, G - 0.05
    base = U([plate] + piles + feet + braces + [lad] + shrooms + stakes + deco) ^ box(-hx_, hx_, -hy_, hy_, -1, 100)

    # ---- hut on the platform (hut-local frame: floor at z = 0, centred on the hut)
    plat, z_top = plank_platform(pw, pd, z_p, rng, joist_ys=joists, sockets=pile_xy, cx=0.0, cy=pcy)
    door = (1.0, 12.0, 31.0)
    windows = [("left", 1.0, 15.0, 7.0, 7.0), ("right", -2.0, 16.0, 7.0, 7.0), ("back", -4.0, 17.0, 7.0, 6.0)]
    # built 5 mm tall and trimmed to the tilted top below; the texture stops under the eaves, and no
    # rolled door mat (it would hit the slumped front eave)
    walls = _wattle_house(w, d, hw + 5.0, rng, door, windows, tex_top=hw - 4.0, mat=False)
    ix, iy = w / 2 - T, d / 2 - T
    # pole under the eaves, hung with charms, herbs and mushrooms (leans with the walls)
    zp = hw - 6.5
    eaves = [walls, cyl_x(1.5, zp, config.r_haft(0.6), -w / 2 + 1.0, w / 2 - 1.0, config.seg(16))]
    for k, x in enumerate(np.arange(-ix + 2.5, ix - 1.5, 3.4)):
        if k % 3 == 0:
            eaves.append(_charm(x, 1.5, zp, rng, L=2.0))
        elif k % 3 == 1:
            eaves.append(_herb_bundle(x, 1.5, zp, 4.5, rng))
        else:
            eaves.append(_mushroom_string(x, 1.5, zp, n=2))
    leaning = _shear(U(eaves)) ^ _seat(box(-100, 100, -100, 100, -100, 0), hw)
    inner = [_hearth(-5.0, -3.5, 2.8, 8, pot=True)]
    cx0, cx1 = -ix + 0.3, -1.5
    inner.append(_cabinet(cx0, cx1, iy - 3.4, iy - 0.05, -0.1, 17.0, (6.0, 11.5)))
    for zs in (0.0, 5.9, 11.4):
        inner.append(_shelf_load(np.arange(cx0 + 2.2, cx1 - 1.0, 2.6), iy - 1.8, zs, rng))
    sk, _ = _skull(0.8, candle=True)
    inner.append(sk.translate(((cx0 + cx1) / 2 + 1.0, iy - 1.8, 17.0 + fdm_pick(0.8, 1.1) - 0.1)))
    inner.append(_reed_mat(1.0, ix - 0.2, -1.0, iy - 0.2))
    inner.append(Manifold.sphere(1.0, config.seg(24)).scale((2.2, 1.6, 1.0)).translate((5.2, iy - 2.0, 0.9)))
    inner.append(_jar(ix - 1.8, -iy + 1.8, -0.1, 1.4, 3.8))
    # a rickety round table inside the door, with an open spell book, a mortar and pestle and a candle stub,
    # and a three-legged stool
    tx, ty, tz = 2.6, -3.6, 6.0
    ttop = fdm_pick(0.8, 1.1)
    inner.append(cyl(tx, ty, tz - ttop, 2.3, ttop, config.seg(32)))
    for a in (0.4, 2.5, 4.6):
        inner.append(rod((tx + 1.5 * math.cos(a), ty + 1.5 * math.sin(a), -0.1), (tx + 1.2 * math.cos(a), ty + 1.2 * math.sin(a), tz - ttop + 0.1), config.r_haft(0.45)))
    for sx in (-1, 1):  # the book, open, its pages bowed
        inner.append(box(-0.95, 0.95, -0.7, 0.7, fdm_pick(0, -0.4), fdm_pick(0.45, 0.7)).rotate((0, sx * 8, 0)).translate((tx - 0.6 + sx * 0.95, ty - 0.4, tz - 0.05)))
    inner.append(cyl(tx + 1.0, ty + 1.0, tz - 0.05, 0.8, 1.2, config.seg(20), r2=0.95) - (cyl(tx + 1.0, ty + 1.0, tz + 0.5, 0.5, 1.0, config.seg(20)) if not config.FDM else Manifold()))  # mortar (FDM: filled, its wall is under 0.5 mm)
    inner.append(rod((tx + 1.0, ty + 1.0, tz + 0.5), (tx + 1.6, ty + 1.5, tz + 2.6), config.r_haft(0.4)))  # pestle
    inner.append(cyl(tx - 1.4, ty + 1.2, tz - 0.05, fdm_pick(0.55, 0.65), 1.6, config.seg(16)))  # candle stub
    inner.append(Manifold.sphere(fdm_pick(0.5, 0.6), config.seg(12)).scale((1, 1, 1.6)).translate((tx - 1.4, ty + 1.2, tz + 2.2)))  # flame
    sx_, sy_ = tx - 2.6, ty - 2.4
    inner.append(cyl(sx_, sy_, 3.4, 1.4, fdm_pick(0.7, 1.0), config.seg(24)))
    for a in (0.3, 2.4, 4.5):
        inner.append(rod((sx_ + 1.3 * math.cos(a), sy_ + 1.3 * math.sin(a), -0.1), (sx_ + 0.9 * math.cos(a), sy_ + 0.9 * math.sin(a), 3.5), config.r_haft(0.4)))
    hut = U([leaning] + inner).translate((hcx, hcy, z_top))

    # ---- porch dressing (absolute coordinates; deck at z_top)
    porch = []
    fx, fy = -11.5, -11.0
    porch.append(_hearth(fx, fy, 5.0, 11, pot=False).translate((0, 0, z_top)))
    porch.append(_cauldron(fx, fy, z_top + 0.5, 4.2, rng))
    porch.append(_skull_post(-19.0, -17.0, z_top - 0.1, 17.0, rng, tilt=(-4.0, -7.0), rot=-10.0))
    porch.append(_skull_post(19.0, -17.0, z_top - 0.1, 14.0, rng, tilt=(5.0, 4.0), rot=15.0))
    # gallows post: a crooked post with an arm, a skull lantern hanging from it by a cord
    gx, gy = 17.0, -6.0
    gr = config.r_haft(0.95)
    gh = 27.0
    porch.append(cyl(gx, gy, z_top - 0.1, gr, gh + 0.1, config.seg(16), r2=gr * 0.9))
    ax0, ax1 = gx + 1.0, gx - 8.5
    porch.append(rod((ax0, gy, z_top + gh - 1.0), (ax1, gy, z_top + gh - 0.2), config.r_haft(0.7)))
    porch.append(rod((gx, gy, z_top + gh - 6.0), (gx - 4.0, gy, z_top + gh - 1.0), config.r_haft(0.6)))   # knee brace
    porch.append(lashing(gx, gy, z_top + gh - 1.6, gr, turns=1))
    hsk, _ = _skull(0.9, candle=False)
    hx, hz = ax1 + 1.0, z_top + gh - 10.0
    porch.append(rod((hx, gy, z_top + gh - 0.4), (hx, gy, hz + 3.9), config.r_haft(0.4)))
    porch.append(hsk.rotate((0, 0, -20.0)).translate((hx, gy + 0.3, hz)))
    # charm rack on the right: two posts and a cross pole along Y
    rx = 17.5
    ry0, ry1 = 3.0, 19.0
    rh = 22.0
    prr = config.r_haft(0.8)
    for yy in (ry0, ry1):
        porch.append(cyl(rx, yy, z_top - 0.3, prr, rh + 1.5, config.seg(16)))
        porch.append(lashing(rx, yy, z_top + rh - 1.2, prr, turns=1))
    porch.append(cyl_y(rx, z_top + rh, config.r_haft(0.65), ry0 - 1.5, ry1 + 1.5, config.seg(16)))
    for k, yy in enumerate(np.arange(ry0 + 2.4, ry1 - 1.0, 2.8)):
        porch.append(_charm(rx, yy, z_top + rh, rng, L=float(rng.uniform(2.5, 5.0))) if k % 2 == 0 else
                     _herb_bundle(rx, yy, z_top + rh, float(rng.uniform(4.0, 5.5)), rng))
    # by the door: a jar, two bottles and a stool
    porch.append(_jar(-18.5, -3.5, z_top - 0.1, 1.8, 4.6))
    porch += [_bottle(-16.0, -3.0, z_top - 0.1), _bottle(-15.6, -5.2, z_top - 0.1, r=0.85, h=2.6)]
    porch.append(handrail([(-pw / 2 + 0.9, 18.0), (-pw / 2 + 0.9, -1.0)], z_top, h=8.0))
    # her broom leaning against the hut beside the door: a crooked handle and a bound bundle of twigs
    b0, b1 = np.array([-12.6, -4.2, z_top + 3.4]), np.array([-11.0, -1.6, z_top + 19.0])
    porch.append(rod(b0, b1, config.r_haft(0.55)))
    porch.append(cyl(b0[0], b0[1], z_top - 0.1, 1.5, 3.8, config.seg(20), r2=0.75))  # the twig bundle
    porch.append(cyl(b0[0], b0[1], z_top + 2.6, 0.9, 0.6, config.seg(20)))          # its binding
    for a in np.linspace(0, 2 * math.pi, 7)[:-1]:
        porch.append(rod((b0[0] + 1.0 * math.cos(a), b0[1] + 1.0 * math.sin(a), z_top + 1.6),
                         (b0[0] + 1.75 * math.cos(a), b0[1] + 1.75 * math.sin(a), z_top - 0.05), config.r_haft(0.4)))  # splayed twigs
    # a black cat sitting on the porch by the cauldron, watching the ladder
    porch.append(_black_cat(-3.5, -15.5, z_top - 0.05, rot=25.0, s=1.0))
    hut = U([plat, hut] + porch)

    # ---- roof: gable thatch, tilted as one rigid piece onto the slumped wall top
    rng_r = np.random.default_rng(seed + 1)
    pitch = 52.0
    roof, info = gable_roof(w, d, hw, rng_r, pitch=pitch, kind="thatch", gable="plank", oe=3.4, og=2.6)
    r_top = info["ridge_top"]
    roof = U([roof, _ridge_bands(r_top, (-10.0, -3.5, 3.5, 10.0))])
    # crooked stovepipe on the back slope, its foot buried in the thatch slab
    py_, px_ = 4.0, 5.0
    foot = np.array([px_, py_, hw + (d / 2 - py_) * math.tan(math.radians(pitch)) + 1.5])
    sr = fdm_pick(1.1, 1.3)
    k1 = foot + np.array([0.6, 0.4, 6.5])
    k2 = k1 + np.array([-2.2, -0.6, 3.5])
    pipe = [rod(foot, k1, sr), rod(k1, k2, sr), Manifold.sphere(sr, config.seg(20)).translate(tuple(k1)),
            cyl(k1[0], k1[1], k1[2] - 0.5, sr + 0.35, 1.0, config.seg(20)),                # elbow band
            cyl(k2[0], k2[1], k2[2] - 0.2, sr, 1.45, config.seg(24), r2=2.4),            # rain hat: 45-degree
            cyl(k2[0], k2[1], k2[2] + 1.2, 2.4, 0.7, config.seg(24)),                    # underside, band and
            cyl(k2[0], k2[1], k2[2] + 1.85, 2.4, 1.4, config.seg(24), r2=0.6)]           # cone
    roof = U([roof] + pipe + [_crow(fdm_pick(1.0, 1.4)).rotate((0, 0, 70.0)).translate((-7.0, 0.0, r_top + 2.7))])  # a crow perched on the ridge roll
    roof = _seat(roof.translate((0, 0, -hw)), hw).translate((hcx, hcy, z_top))
    return {"base": base, "hut": hut, "roof": roof}


swamp_witch_hut.open_view = (("roof",),)
swamp_witch_hut.open_el = 70.0


SWAMP_WITCH = {
    "swamp_witch_hut": ("Crooked Witch's Hut", (2, 2), swamp_witch_hut),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/swamp_witch.py",
#  "items": [
#   {"id": "village:swamp_witch_hut", "name": "Crooked Witch's Hut", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/swamp_witch_hut.jpg", "function": "swamp_witch_hut",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}}
#  ]}
# ///
