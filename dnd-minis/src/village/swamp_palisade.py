"""Swamp Stilt Village (#293): Spiked Palisade Gate (#309). The builder returns {piece_name: Manifold} in
assembled position and is registered in buildings.BUILDINGS.

The gate is three one-square modules. The middle square (base + deck) is the gate on stilts: a
boardwalk deck at the swamp_walks.py height runs through it front to back, WALK_W wide and ending 0.15 mm
short of the tile edges, so boardwalk modules join it in front and behind. The two outer squares are
palisade segments (palisade_w, palisade_e), each on its own water plate: a run of sharpened stakes on the
tile's centre line that stops short of both tile edges, so segments can be repeated end to end on either
side of the gate. Units mm, Z up, front = -Y (outside), inside = +Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.vkit import G, D, U, box, cyl, cyl_x, rod
from village.vkit_fit import make_room
from village.stilts import cross_brace, footing, lashing, round_pile
from village.palisade import _log
from village.swamp import WATER, lily_pad, reeds, water_plate
from village.swamp_walks import EDGE, PR, WALK_W, Z_P, _deck, deck_h
from village.swamp_witch import _skull

STAKE_R = 1.45                  # under 1.5 mm: palisade._log cuts no bark groove, which leaves slivers where stakes overlap
GP_X, GP_R = 10.8, 1.7          # gatepost centre (x) and top radius
HX = G / 2 - 0.05               # half-width of one tile's crop


def _impaled_skull(x, y, z_tip, s=1.0, rot=0.0):
    """Skull (no candle) pushed down onto a stake whose point is at z_tip, the point inside the cranium."""
    sk, _ = _skull(s, candle=False)
    k = s * fdm_pick(1.0, 1.25)
    return sk.rotate((0, 0, rot)).translate((x, y, z_tip - 3.2 * k))


def _hanging_skull(x, y, z_top, L=2.5, s=0.8, rot=0.0):
    """Skull hung by a cord L mm long from z_top (a rail or crossbar)."""
    sk, _ = _skull(s, candle=False)
    k = s * fdm_pick(1.0, 1.25)
    zc = z_top - L
    cord = rod((x, y, z_top + 0.3), (x, y, zc - 0.5), config.r_haft(0.4))
    return U([cord, sk.rotate((0, 0, rot)).translate((x, y, zc - 4.5 * k))])


def _spike(x, y, h, r, tilt, rng):
    """Sharpened stake driven into the water bed at (x, y), leaning `tilt` degrees out towards -Y."""
    st = _log(0, 0, -0.6, h, r, rng, point=True, vary=False, tip=fdm_min(0.6, 0.9), tl=2.6)
    return st.rotate((tilt, 0, 0)).translate((x, y, 0.6))


def _segment(seed, skulls):
    """One palisade segment on a 1x1 water plate centred at the origin: nine sharpened stakes on y = 0
    with mud heaped at their feet, two lashed rails on the inside, a raking prop, three sharpened
    spikes leaning out over the water in front, and skull warnings (skulls = list of 'stake' (impaled on
    the k-th stake), 'rail' (hung from the upper rail) and 'spike' (on the middle spike))."""
    rng = np.random.default_rng(seed)
    plate = water_plate(1, 1, rng, bank=None)
    xs = np.linspace(-10.4, 10.4, 9)
    parts = [plate]
    tips = []
    for k, x in enumerate(xs):
        h = float(rng.uniform(27.0, 32.0))
        r = STAKE_R + float(rng.uniform(-0.1, 0.04))
        lean = (float(rng.uniform(-2.5, 2.5)), float(rng.uniform(-2.0, 2.0)))
        st = _log(0, 0, -0.6, h, r, rng, point=True, vary=False).rotate((lean[0], lean[1], 0)).translate((x, 0, 0.6))
        parts.append(st)
        tip_h = h - 0.6 + 2.4 * r
        a, b = math.radians(lean[0]), math.radians(lean[1])
        tips.append((x + tip_h * math.sin(b), -tip_h * math.sin(a), 0.6 + tip_h * math.cos(a) * math.cos(b)))
    # mud heaped along the foot of the stakes
    for x in np.linspace(-10.0, 10.0, 6):
        parts.append(Manifold.sphere(1.0, config.seg(24)).scale((2.6, 2.8, 1.5)).translate((x, 0.0, WATER - 0.3)))
    # lashed rails on the inside (+Y), ending short of the tile edges
    yr = STAKE_R + 0.7
    rr = config.r_haft(0.9)
    for zr in (9.0, 21.0):
        parts.append(cyl_x(yr, zr, rr, -11.6, 11.6, config.seg(16)))
        for x in xs[1::3]:
            parts.append(rod((x, yr - 0.4, zr - 1.3), (x, yr - 0.4, zr + 1.3), rr + 0.35))
    # raking prop on the inside
    parts.append(rod((-4.0, 10.0, 0.6), (-4.0, yr, 19.5), config.r_haft(0.95)))
    parts.append(footing(-4.0, 10.0, WATER, 1.0, rng))
    # spikes leaning out over the water in front
    spikes = [(-7.5, -4.5, 10.0, 32.0), (0.5, -5.0, 11.0, 28.0), (8.0, -4.2, 9.5, 34.0)]
    for x, y, h, t in spikes:
        parts.append(_spike(x, y, h, 1.2, t, rng))
        parts.append(footing(x, y, WATER, 1.2, rng))
    for kind in skulls:
        if kind.startswith("stake"):
            k = int(kind[5:])
            tx, ty, tz = tips[k]
            parts.append(_impaled_skull(tx, ty, tz, s=0.95, rot=float(rng.uniform(-20, 20))))
        elif kind.startswith("rail"):
            x = float(kind[4:])
            parts.append(_hanging_skull(x, yr + 0.1, 21.0 - 0.8, L=2.0, s=0.8, rot=float(rng.uniform(-15, 15))))
        elif kind == "spike":
            x, y, h, t = spikes[1]
            L = h - 0.6 + 2.4 * 1.2
            tz = 0.6 + L * math.cos(math.radians(t))
            ty = y - L * math.sin(math.radians(t))
            sk, _ = _skull(0.8, candle=False)
            # skull pushed onto the spike along its axis, tilted with it
            k = 0.8 * fdm_pick(1.0, 1.25)
            parts.append(sk.translate((0, 0, -3.0 * k)).rotate((t, 0, 0)).translate((x, ty, tz)))
    parts += [reeds(-9.0, -10.0, 4, rng, spread=1.0, h=(5.0, 8.0)), reeds(9.5, 8.5, 4, rng, spread=1.0, h=(5.0, 8.0)),
              lily_pad(-3.5, -10.5, 1.6, rng), lily_pad(4.5, 9.5, 1.5, rng)]
    return U(parts) ^ box(-HX, HX, -HX, HX, 0, 100)


@make_room(("deck", "base"), reach=1.0)
def palisade_gate(seed=309):
    """Spiked Palisade Gate (3x1): a gate on stilts in a sharpened-stake palisade. Middle square: a
    boardwalk deck (separate print, on the pins of four braced log piles) passes between two tall
    lashed gateposts that rise from the water, sharpened, each crowned with an impaled skull; a lintel
    log tied across them carries three more skulls, with knee braces on the inside. On the deck stands
    the double gate of pointed vertical logs with battens and a diagonal brace: the west leaf closed,
    the east leaf swung open into the village. Either side, a palisade segment (separate print, its
    own water plate): a run of sharpened stakes with mud at their feet, two lashed rails and a raking
    prop on the inside, three spikes leaning out over the water in front, and skull warnings impaled
    on stakes, on a spike and hung from the rail. Pieces: base, deck, palisade_w, palisade_e."""
    rng = np.random.default_rng(seed)
    hw = WALK_W / 2
    pile_xy = [(x, y) for y in (-7.0, 7.0) for x in (-6.5, 6.5)]
    top = Z_P + deck_h()

    # ---- middle square: water, piles, gateposts, lintel
    # FDM: no ripple rings round the piles; on this small, tall piece their 1.1 mm ridges are too large
    # a share of the sampled surface
    plate = water_plate(1, 1, rng, piles=[] if config.FDM else [(x, y, PR) for x, y in pile_xy])
    piles = [round_pile(x, y, 0.6, Z_P, PR, rng) for x, y in pile_xy]
    feet = [footing(x, y, WATER, PR, rng) for x, y in pile_xy]
    braces = [cross_brace((-6.5, y), (6.5, y), 3.6, Z_P - fdm_pick(1.2, 1.6), PR) for y in (-7.0, 7.0)]
    z_lin = top + 35.0                  # lintel axis: the opening is 33.4 mm clear above the deck
    gh = z_lin + 7.0                    # gatepost sawn height before the point
    posts, deco = [], []
    for s in (-1, 1):
        x = s * GP_X
        posts.append(round_pile(x, 0.0, 0.6, gh, GP_R, rng, pin=False))
        posts.append(cyl(x, 0.0, gh - 0.05, GP_R, 2.4 * GP_R, config.seg(24), r2=config.r_feature(fdm_min(0.55, 0.7))))
        posts.append(footing(x, 0.0, WATER, GP_R * 1.08, rng))
        for zl in (top + 4.0, z_lin - 3.2):
            posts.append(lashing(x, 0.0, zl, GP_R * 1.05, turns=2))
        posts.append(_impaled_skull(x, 0.0, gh + 2.4 * GP_R, s=1.0, rot=-12.0 * s))
        # knee brace on the inside from post to lintel
        posts.append(rod((x, 1.0, z_lin - 9.0), (x - s * 5.5, 1.0, z_lin - 0.4), config.r_haft(0.8)))
    lr = 1.6
    posts.append(cyl_x(0.0, z_lin, lr, -GP_X - 1.0, GP_X + 1.0, config.seg(24)))
    posts.append(cyl_x(0.0, z_lin, lr * 0.9, -GP_X + 0.9, GP_X - 0.9, config.seg(24)).translate((0, 1.0, 0)))
    for x, rot in ((-5.5, 15.0), (0.0, 0.0), (5.5, -15.0)):
        sk, _ = _skull(fdm_pick(0.75, 0.9), candle=False)
        posts.append(sk.rotate((0, 0, rot)).translate((x, 0.9, z_lin + lr - 0.8)))
    deco += [reeds(11.0, -10.5, 3, rng, spread=0.6, h=(5.0, 7.0)), reeds(-10.6, 10.2, 3, rng, spread=0.5, h=(5.0, 7.0))]
    base = U([plate] + piles + feet + braces + posts + deco) ^ box(-HX, HX, -HX, HX, -1, 120)

    # ---- deck with the gate leaves; notched round the gateposts
    deck, top = _deck([(-hw, hw, -EDGE, EDGE, "y", {"x0", "x1", "y0", "y1"})], rng, sockets=pile_xy)
    deck = D(deck, [cyl(s * GP_X, 0.0, Z_P - 1, GP_R * 1.08 + 0.45, 10, config.seg(32)) for s in (-1, 1)])
    zl0 = top - 0.1
    x_in = GP_X - GP_R * 1.08 - 0.45     # inner face of the gatepost notch
    leaves = [_leaf(-x_in, -0.15, zl0, rng)]
    east = _leaf(0.15, x_in, zl0, rng)
    leaves.append(east.translate((-x_in, 0, 0)).rotate((0, 0, -78)).translate((x_in - 0.6, 0.8, 0)))
    deck = U([deck] + leaves)

    return {"base": base, "deck": deck,
            "palisade_w": _segment(seed + 1, ["stake2", "stake6", "rail-6.0", "spike"]).translate((-G, 0, 0)),
            "palisade_e": _segment(seed + 2, ["stake3", "stake7", "rail4.5", "spike"]).translate((G, 0, 0))}


def _leaf(x0, x1, z0, rng):
    """Gate leaf at y = 0 standing on z0: a row of vertical logs flattened to a 1.4 mm (FDM 1.6 mm) slab,
    sharpened at the top, with two battens and a diagonal brace on the inside (+Y)."""
    th = fdm_min(1.4, 1.6) / 2
    h = 27.5
    n = max(4, int(round((x1 - x0) / 2.0)))
    xs = np.linspace(x0 + 1.0, x1 - 1.0, n)
    cols = []
    for x in xs:
        hh = h + float(rng.uniform(-0.6, 0.6))
        cols.append(cyl(x, 0, z0, 1.0, hh, config.seg(16)))
        cols.append(cyl(x, 0, z0 + hh - 0.05, 1.0, 2.2, config.seg(16), r2=config.r_feature(fdm_min(0.35, 0.55))))
    body = U(cols) ^ box(x0, x1, -th, th, z0, z0 + h + 3)
    yb0, yb1 = th - 0.1, th + fdm_pick(0.8, 1.0)
    bat = [box(x0, x1, yb0, yb1, z0 + zz, z0 + zz + 2.0) for zz in (4.0, 22.0)]
    brace = Manifold.batch_hull([box(x0, x0 + 1.6, yb0, yb1, z0 + 5.6, z0 + 7.2),
                                 box(x1 - 1.6, x1, yb0, yb1, z0 + 20.4, z0 + 22.0)])
    return U([body] + bat + [brace])


SWAMP_PALISADE = {
    "swamp_palisade_gate": ("Spiked Palisade Gate", (3, 1), palisade_gate),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/swamp_palisade.py",
#  "items": [
#   {"id": "village:swamp_palisade_gate", "name": "Spiked Palisade Gate", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/swamp_palisade_gate.jpg", "function": "palisade_gate",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}}
#  ]}
# ///
