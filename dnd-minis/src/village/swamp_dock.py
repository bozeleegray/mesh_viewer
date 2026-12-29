"""Swamp Stilt Village (#293): Punt Dock (#300). The builder returns {piece_name: Manifold} in assembled
position and is registered in buildings.BUILDINGS.

The dock deck is three separate one-square modules (deck_w, deck_m, deck_e). Each seats on the locating
pins of its own four log piles and ends 0.15 mm short of its tile edges, so the modules can be printed,
swapped or repeated and still butt edge to edge. The deck stands at the boardwalk height of
swamp_walks.py (pile tops at Z_P, walking surface Z_P + deck_h()), so the dock is level with the
boardwalk modules it is set beside. The deck runs along the back half of the strip; the front half is
open water where the two punts are moored. Units mm, Z up, front = -Y."""
import math

from manifold3d import Manifold

from detailkit import config, rustmodel
from detailkit.config import fdm_pick
from village.vkit import U, box, cyl, rod
from village.stilts import lashing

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


def punt_dock():
    """Punt Dock (3x1): a plank dock for flat-bottomed boats on twelve log piles along the back half of
    a water strip. The deck is three removable one-square modules at boardwalk height, each on the pins
    of its own four piles, with planks laid across the walk. In the open water at the front two punts
    (raked ends, thwarts, ribs and a punting pole lying in each) are tied by sagging ropes to three
    lashed mooring posts; a second punting pole stands upright in the mud beside each punt. An otter in
    a straw boater runs the ferry: one paw on the pole of the west punt, a finger of the other at its
    lips. Its passenger, a frog with a hand over its mouth, hides under a lily leaf from the heron that
    bends down from the dock (part of deck_w). The otter's two pups sleep on a bed of reeds in the east
    punt, paw in paw. On the deck: two lashed bollards, a coiled rope, a basket of fish (a big jar in FDM builds, where the
    1.3 mm basket rim samples thin), a crate, a barrel, a jar and a spare pole.
    Reeds and lily pads in the water. Pieces: base, deck_w, deck_m, deck_e."""
    return rustmodel.pieces("swamp_punt_dock")


SWAMP_DOCK = {
    "swamp_punt_dock": ("Punt Dock", (3, 1), punt_dock),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/swamp_dock.py",
#  "items": [
#   {"id": "village:swamp_punt_dock", "name": "Punt Dock", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "punt_dock",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}}
#  ]}
# ///
