"""Swamp Stilt Village (#293): Punt Dock (#300). The builder returns {piece_name: Manifold} in assembled
position and is registered in buildings.BUILDINGS.

The dock deck is three separate one-square modules (deck_w, deck_m, deck_e). Each seats on the locating
pins of its own four log piles and ends 0.15 mm short of its tile edges, so the modules can be printed,
swapped or repeated and still butt edge to edge. The deck stands at the boardwalk height of
swamp_walks.py (pile tops at Z_P, walking surface Z_P + deck_h()), so the dock is level with the
boardwalk modules it is set beside. The deck runs along the back half of the strip; the front half is
open water where the two punts are moored. Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.vkit import G, D, U, box, cyl, rod
from village.vkit_fit import make_room
from village.stilts import lashing
from village.swamp import WATER, _jar, lily_pad, reeds
from village.swamp_walks import EDGE, _basket, _coil, _deck, _rope, _walk_base
from village.swamp_water import _barrel, _crate

Y0, Y1 = -0.6, G / 2 - 0.15        # dock deck front and back edges
PILE_DX, PILE_YS = 7.5, (2.4, 8.4)  # module piles: x offsets from the tile centre, y rows


def dock_punt(x, y, z, L=24.0, W=8.0, rot=0.0):
    """Flat-bottomed punt like swamp.punt but with a wall that holds the print minimum in FDM too: raked
    ends, two thwarts, two ribs and a punting pole lying inside along the hull (forked foot at the bow,
    knob at the stern). Floats with its bottom at height z, centred on (x, y), long axis along X then
    rotated rot degrees about Z."""
    wt = fdm_pick(1.3, 1.6)
    h = 4.0
    rake = 3.4
    lo = box(-(L / 2 - rake), L / 2 - rake, -(W / 2 - 0.8), W / 2 - 0.8, 0, 0.01)
    hi = box(-L / 2, L / 2, -W / 2, W / 2, h - 0.01, h)
    hull = Manifold.batch_hull([lo, hi])
    # the inner hull is the outer hull shrunk by the wall along every face normal: the raked ends are
    # 41 degrees off horizontal, so their normal inset is wt / sin(41) along X
    ie = wt / math.sin(math.atan(h / rake))
    lo_i = box(-(L / 2 - rake - ie + rake * wt / h), L / 2 - rake - ie + rake * wt / h,
               -(W / 2 - 0.8 - wt), W / 2 - 0.8 - wt, wt, wt + 0.01)
    hi_i = box(-(L / 2 - ie), L / 2 - ie, -(W / 2 - wt), W / 2 - wt, h + 0.5, h + 0.51)
    boat = hull - Manifold.batch_hull([lo_i, hi_i])
    # rounded gunwale rail along the top outer edge: the raked sides meet the rim at an acute edge,
    # which samples thin; a round rail over it keeps the rim edge at least a rail diameter thick
    rg = fdm_pick(0.75, 0.85)
    cs = [(sx * (L / 2 - 0.35), sy * (W / 2 - 0.35), h - 0.4) for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    rail = [rod(a, b, rg) for a, b in zip(cs, cs[1:] + cs[:1])] + [Manifold.sphere(rg, config.seg(16)).translate(c) for c in cs]
    boat = U([boat] + rail) ^ box(-L, L, -W, W, -1, h + rg - 0.4 - 0.1)
    thw = fdm_pick(1.0, 1.2)
    parts = [boat]
    for xt in (-L * 0.22, L * 0.22):
        parts.append(box(xt - thw, xt + thw, -W / 2 + 0.3, W / 2 - 0.3, h - 1.1, h - 0.2))
    for xr in (-L * 0.1, L * 0.36):
        parts.append(box(xr - 0.45, xr + 0.45, -W / 2 + 0.3, W / 2 - 0.3, wt - 0.1, wt + 0.45))
    pr = config.r_haft(0.6)
    za = wt + pr - 0.1
    pa, pb = (-L / 2 + 3.2, -1.4, za + 0.3), (L / 2 - 2.0, 1.2, za + 1.4)
    parts.append(rod(pa, pb, pr))
    parts.append(Manifold.sphere(pr + 0.35, config.seg(16)).translate(pb))
    for dy in (-0.9, 0.9):     # forked foot (keeps the pole from sinking into the mud)
        parts.append(rod(pa, (pa[0] - 1.8, pa[1] + dy, pa[2] - 0.2), pr * 0.9))
    return U(parts).rotate((0, 0, rot)).translate((x, y, z))


def _bollard(x, y, z, r=1.4, h=4.2):
    """Short log bollard on the deck with a rope lashing and a domed top."""
    return U([cyl(x, y, z - 0.1, r, h + 0.1, config.seg(20)),
              Manifold.sphere(r, config.seg(20)).scale((1, 1, 0.5)).translate((x, y, z + h)),
              lashing(x, y, z + h * 0.45, r, turns=2)])


def _mooring_post(x, y, z_top, rng):
    """Mooring post standing in the water from the plate to z_top: a log with a lashed collar, a domed
    top and an iron ring stub on the water side."""
    r = 1.5
    post = cyl(x, y, 0.6, r * 1.06, z_top - 0.6, config.seg(24), r2=r)
    cap = Manifold.sphere(r, config.seg(24)).scale((1, 1, 0.55)).translate((x, y, z_top))
    return U([post, cap, lashing(x, y, z_top - 4.0, r, turns=2)])


@make_room(("deck_w", "base"), ("deck_m", "base"), ("deck_e", "base"), reach=1.0)
def punt_dock(seed=300):
    """Punt Dock (3x1): a plank dock for flat-bottomed boats on twelve log piles along the back half of
    a water strip. The deck is three removable one-square modules at boardwalk height, each on the pins
    of its own four piles, with planks laid across the walk. In the open water at the front two punts
    (raked ends, thwarts, ribs and a punting pole lying in each) are tied by sagging ropes to three
    lashed mooring posts; a second punting pole stands upright in the mud beside each punt. On the
    deck: two lashed bollards, a coiled rope, a basket of fish (a big jar in FDM builds, where the
    1.3 mm basket rim samples thin), a crate, a barrel, a jar and a spare pole.
    Reeds and lily pads in the water. Pieces: base, deck_w, deck_m, deck_e."""
    rng = np.random.default_rng(seed)
    xcs = (-G, 0.0, G)
    pile_xy = [(xc + s * PILE_DX, y) for xc in xcs for s in (-1, 1) for y in PILE_YS]
    braces = [((xc - PILE_DX, y), (xc + PILE_DX, y)) for xc in xcs for y in PILE_YS]
    deco = [reeds(-34.5, -10.0, 5, rng, spread=1.1, h=(6.0, 9.5)), reeds(35.0, -2.5, 4, rng, spread=1.0, h=(6.0, 9.0)),
            reeds(-35.0, 10.5, 4, rng, spread=1.0, h=(5.0, 7.5)),
            lily_pad(-2.0, -10.8, 1.6, rng), lily_pad(33.0, -10.5, 1.8, rng), lily_pad(-35.5, -4.0, 1.5, rng)]
    base = _walk_base(3, 1, pile_xy, rng, braces=braces, deco=deco)
    # ---- punts, mooring posts, ropes and upright poles (base print)
    zp = WATER - 0.9
    pa = dock_punt(-19.5, -6.6, zp, L=24.0, W=8.0, rot=2.0)
    pb = dock_punt(17.5, -6.8, zp, L=22.0, W=8.0, rot=-3.0)
    top = 8.0 + fdm_pick(4.2, 4.6)
    zt = top + 4.0
    posts_xy = [(-35.2, -3.4), (-4.2, -3.4), (33.6, -3.6)]
    posts = [_mooring_post(x, y, zt, rng) for x, y in posts_xy]
    rr = config.r_haft(0.55)
    z_gw = zp + 4.0          # gunwale height
    ends = [(-30.8, -6.8), (-8.4, -6.3), (6.9, -6.2), (28.0, -7.6)]
    knots = [Manifold.sphere(0.95, config.seg(16)).translate((x, y, z_gw + 0.2)) for x, y in ends]
    ropes = knots + [_rope((-35.2, -4.5, zt - 3.4), (-30.8, -6.8, z_gw + 0.2), 1.2, rr),
             _rope((-4.2, -4.5, zt - 3.4), (-8.4, -6.3, z_gw + 0.2), 1.2, rr),
             _rope((-3.1, -4.4, zt - 3.4), (6.9, -6.2, z_gw + 0.2), 2.0, rr),
             _rope((33.6, -4.7, zt - 3.4), (28.0, -7.6, z_gw + 0.2), 1.0, rr)]
    pr = config.r_haft(0.55)
    poles = [rod((-34.0, -10.6, 0.6), (-33.0, -8.9, 27.0), pr), rod((31.2, -10.9, 0.6), (30.4, -9.4, 25.0), pr)]
    poles += [Manifold.sphere(pr + 0.25, config.seg(16)).translate(q) for q in ((-33.0, -8.9, 27.0), (30.4, -9.4, 25.0))]
    hx, hy = 1.5 * G - 0.05, G / 2 - 0.05
    base = U([base, pa, pb] + posts + ropes + poles) ^ box(-hx, hx, -hy, hy, -1, 100)

    # ---- deck modules
    hx_m = G / 2 - 0.15
    out = {"base": base}
    for name, xc in zip(("deck_w", "deck_m", "deck_e"), xcs):
        socks = [(x, y) for x, y in pile_xy if abs(x - xc) < G / 2]
        deck, top = _deck([(xc - hx_m, xc + hx_m, Y0, Y1, "x", {"x0", "x1", "y0", "y1"})], rng, sockets=socks)
        out[name] = [deck]
    zd = top - 0.1
    out["deck_w"] += [_bollard(-G - 8.0, 1.2, zd), _coil(-G + 2.5, 6.5, zd, 3.2),
                      rod((-G - 10.5, 10.6, zd + 0.5), (-G + 9.5, 11.4, zd + 0.5), config.r_haft(0.55))]
    out["deck_m"] += [_basket(-3.5, 7.0, zd, 2.4, 3.0, 3.4, fish=3, rng=rng) if not config.FDM else _jar(-3.5, 7.0, zd, 2.2, 5.2),
                      _crate(4.5, 6.6, zd, 5.0, rot=8.0),
                      _jar(0.8, 10.4, zd, 1.6, 4.4)]
    out["deck_e"] += [_bollard(G + 8.0, 1.2, zd), _barrel(G - 4.0, 7.5, zd, 2.2, 4.6),
                      _coil(G + 4.5, 8.2, zd, 2.6, turns=2)]
    for name in ("deck_w", "deck_m", "deck_e"):
        out[name] = U(out[name])
    return out


SWAMP_DOCK = {
    "swamp_punt_dock": ("Punt Dock", (3, 1), punt_dock),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/swamp_dock.py",
#  "items": [
#   {"id": "village:swamp_punt_dock", "name": "Punt Dock", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/swamp_punt_dock.jpg", "function": "punt_dock",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}}
#  ]}
# ///
