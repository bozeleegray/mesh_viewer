"""Swamp Stilt Village (#293): modular boardwalk (#296), rope bridge (#297) and fishing platform (#299).

Boardwalk modules share one deck height so they join edge to edge on the grid: the piles stop at
Z_P and the walking surface is Z_P + deck_h(). Every module's walkway is WALK_W wide and centred on the
middle of its grid row or column, and a walkway that leaves a tile runs to 0.15 mm short of the tile
edge. Rope-rail posts stand on a 12.7 mm (half-square) pitch offset by a quarter square from the tile
edges, so the post rhythm continues across joins. The rope bridge's end landings meet that same deck
height at the tile edges, so a bridge joins boardwalk segments directly.

Builders return {piece_name: Manifold} in assembled position and are registered in
buildings.BUILDINGS through swamp.SWAMP. Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config, rustmodel
from detailkit.config import fdm_min, fdm_pick
from village.vkit import CLEAR, G, D, U, box, cyl, rod
from village.vkit_terrain import engrave_key
from village.stilts import PIN_H, SOCKET_EXTRA, pin_r

Z_P = 8.0               # boardwalk pile tops (deck underside)
WALK_W = 19.0           # walkway width
PR = 1.7                # boardwalk pile radius
EDGE = G / 2 - 0.15     # walkway end, measured from the tile centre line, on a 1-square tile
PLANK = 2.8             # plank pitch


def deck_h():
    """Deck thickness (stringer band + planks): 4.2 mm resin, 4.6 mm FDM, as in stilts.plank_platform.
    The pin sockets need it: socket plus 45-degree cone tops out 1.0 mm below the deck surface."""
    return fdm_pick(4.2, 4.6)


# ------------------------------------------------------------------ rope and rails
def _rope(a, b, sag, r, step=2.5):
    """Rope from a to b (3D points) hanging in a parabola `sag` mm below the chord at mid-span."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    n = max(4, int(math.ceil(np.linalg.norm(b - a) / step)))
    pts = [a + (b - a) * t - np.array([0.0, 0.0, sag * 4 * t * (1 - t)]) for t in np.linspace(0, 1, n + 1)]
    s = config.seg(12)
    parts = [rod(p, q, r, s) for p, q in zip(pts[:-1], pts[1:])]
    parts += [Manifold.sphere(r, s).translate(tuple(p)) for p in pts[1:-1]]
    return U(parts)


# ------------------------------------------------------------------ boardwalk deck
def _deck(rects, rng, z=Z_P, sockets=()):
    """Plank deck made of rectangles [(x0, x1, y0, y1, travel, open_sides), ...] from z to z + deck_h().
    travel ('x' or 'y') is the walking direction; planks run across it, with seams 0.34 mm wide and
    0.3 mm deep on a PLANK pitch. open_sides ({'x0', 'x1', 'y0', 'y1'}) are the rectangle sides on the
    deck's outer edge: seams run out through them, and (resin) plank ends there fall short of the edge
    by up to 0.6 mm. A side not listed joins another rectangle; a seam marks the join. sockets: pile
    positions (x, y) whose locating pins the deck receives. The underside is flat, so the deck prints in
    its assembled orientation without supports. Returns (deck, top_z)."""
    top = z + deck_h()
    gw = 0.34
    slab = U([box(x0, x1, y0, y1, z, top) for (x0, x1, y0, y1, _, _) in rects])
    cuts = []
    for (x0, x1, y0, y1, tr, op) in rects:
        ex = (x0 - (1 if "x0" in op else 0), x1 + (1 if "x1" in op else 0))
        ey = (y0 - (1 if "y0" in op else 0), y1 + (1 if "y1" in op else 0))
        if tr == "y":       # planks along X, seams at y steps
            lo, hi = y0, y1
            seams = list(np.arange(lo + PLANK, hi - 0.5 * PLANK, PLANK))
            joins = [v for v, s in ((y0, "y0"), (y1, "y1")) if s not in op]
            for v in seams + joins:
                cuts.append(box(ex[0], ex[1], v - gw / 2, v + gw / 2, top - 0.3, top + 1))
            ends = [(s, v) for s, v in (("x0", x0), ("x1", x1)) if s in op]
        else:               # planks along Y, seams at x steps
            lo, hi = x0, x1
            seams = list(np.arange(lo + PLANK, hi - 0.5 * PLANK, PLANK))
            joins = [v for v, s in ((x0, "x0"), (x1, "x1")) if s not in op]
            for v in seams + joins:
                cuts.append(box(v - gw / 2, v + gw / 2, ey[0], ey[1], top - 0.3, top + 1))
            ends = [(s, v) for s, v in (("y0", y0), ("y1", y1)) if s in op]
        if config.FDM:
            continue
        edges = [lo] + seams + [hi]
        for a, b in zip(edges[:-1], edges[1:]):     # ragged plank ends on the outer sides
            for s, v in ends:
                dd = float(rng.uniform(0.0, 0.6))
                if dd < 0.15:
                    continue
                sgn = -1 if s.endswith("0") else 1
                c0, c1 = sorted((v - sgn * dd, v + sgn * 1.0))
                if tr == "y":
                    cuts.append(box(c0, c1, a, b, top - 1.2, top + 1))
                else:
                    cuts.append(box(a, b, c0, c1, top - 1.2, top + 1))
    for sx, sy in sockets:
        rs = pin_r() + CLEAR
        hs = PIN_H + SOCKET_EXTRA
        cuts.append(cyl(sx, sy, z - 0.5, rs, hs + 0.5, config.seg(24)))
        cuts.append(cyl(sx, sy, z + hs - 0.01, rs, rs, config.seg(24), r2=0.05))
    return D(slab, cuts), top


def boardwalk_straight():
    """Boardwalk, straight (1x3): a plank walkway running along Y on six log piles in a water base. The
    deck (separate print) seats on locating pins on the pile tops; rope handrails on both sides. A duck leads
    three ducklings along the deck and looks back to count them. The last in line hatched from the wrong egg: a
    baby crocodile with a piece of shell on its head and a fourth duckling on its back. The nest they came from
    stands behind it, its mother watches from the water, and a frog sits on a rail post. FDM builds have no wing
    feathers and no slit pupils, and thicker bills, feet and eggshells. Pieces: base, deck."""
    return rustmodel.pieces("swamp_boardwalk")


def boardwalk_corner():
    """Boardwalk, corner (1x1): a square landing on four piles with exits to the south (-Y) and east
    (+X); rope handrail round the two closed sides. Pieces: base, deck."""
    return rustmodel.pieces("swamp_boardwalk_corner")


def boardwalk_t():
    """Boardwalk, T junction (1x1): a square landing on four piles with exits to the west, east and
    south; rope handrail along the closed north side. Pieces: base, deck."""
    return rustmodel.pieces("swamp_boardwalk_t")


def boardwalk_ramp():
    """Boardwalk, ramp (1x2): a plank ramp climbing along +Y from a mud bank at the water's edge to the
    boardwalk deck height at the north tile edge. The planks lie on a packed-earth embankment that ends
    in a crib of stacked logs, so the whole module is one print with no overhangs under the deck.
    The planks rise in shallow steps that give footing; rope handrails on both sides. Pieces: ramp."""
    return rustmodel.pieces("swamp_boardwalk_ramp")


# ------------------------------------------------------------------ Rope Bridge (#297)
def rope_bridge():
    """Rope Bridge (3x1): a sagging plank span between two pile-borne landings, running along X. Each
    landing stands on two braced piles and carries a pair of tall anchor posts; two foot ropes hang
    between the landings and carry the loose planks, and two hand ropes hang from the anchor-post tops,
    tied down to the foot ropes by suspender cords. The landings stop 0.15 mm short of the tile ends at
    boardwalk deck height, so boardwalk segments butt straight onto them. One print. Pieces: bridge.
    Detail pass (#2455): right of way. Two billy goats have met in the middle, forehead to forehead, and neither gives
    way. A kid behind them eats the hand rope. A crocodile waits below with its mouth open, a frog watches."""
    pieces = rustmodel.pieces("swamp_rope_bridge")
    pieces["bridge"] = engrave_key(pieces["bridge"], "swamp_rope_bridge", 3 * G, G)
    return pieces


# ------------------------------------------------------------------ Fishing Platform (#299)
def _trap(x, y, z, L, r_mouth, r_tail, heading=None):
    """Wicker fish trap: a long cone with wicker hoops and lengthwise ribs, tied off at the narrow end.
    heading=None: standing on its mouth with its base at z (solid). heading (degrees): lying with its
    axis along that plan direction at height z, mouth at (x, y), with the entrance funnel open."""
    s = config.seg(24)
    body = cyl(0, 0, 0, r_mouth, L, s, r2=r_tail)
    tie = cyl(0, 0, L - 0.1, r_tail * 0.55, 1.3, config.seg(12))
    bh = fdm_min(0.6, 1.6)
    rings = []
    for zz in np.linspace(0.5, L - 1.6, 4):
        rr = r_mouth + (r_tail - r_mouth) * zz / L
        rings.append(cyl(0, 0, zz, rr + 0.3, bh, s, r2=rr + 0.3 + (r_tail - r_mouth) * bh / L))
    ribs = []
    for k in range(0 if config.FDM else 8):   # FDM: hoops only (ribs this fine leave thin lips)
        a = 2 * math.pi * (k + 0.5) / 8
        c, sn = math.cos(a), math.sin(a)
        ribs.append(rod((r_mouth * c, r_mouth * sn, 0.0), ((r_tail + 0.05) * c, (r_tail + 0.05) * sn, L - 0.3),
                        config.r_haft(0.3), config.seg(8)))
    m = U([body, tie] + rings + ribs)
    if heading is None:
        return m.translate((x, y, z))
    wall = fdm_pick(0.8, 1.2)
    m = D(m, [cyl(0, 0, -0.5, r_mouth - wall, L * 0.45 + 0.5, s, r2=0.7)])
    return m.rotate((0, 90, 0)).rotate((0, 0, heading)).translate((x, y, z))


def _net(x0, x1, y, z0, z1):
    """Fishing net hanging flat in the XZ plane at y: a cord panel with square meshes."""
    t = fdm_min(0.8, 1.1)
    cord = fdm_pick(0.7, 1.1)
    hole = fdm_pick(1.3, 1.6)
    p = cord + hole
    holes = [box(xa, xa + hole, y - 1, y + 1, za, za + hole)
             for xa in np.arange(x0 + cord, x1 - hole - cord + 1e-6, p)
             for za in np.arange(z0 + cord + 2.0, z1 - hole - cord + 1e-6, p)]
    return D(box(x0, x1, y - t / 2, y + t / 2, z0, z1), holes)


def _coil(x, y, z, r_out, turns=3):
    """Coiled rope on the deck: stacked rings, each a little smaller."""
    rr = fdm_pick(0.55, 0.6)
    parts = []
    for k in range(turns):
        ro = r_out - k * 0.5
        zz = z + k * (2 * rr - 0.25)
        parts.append(cyl(x, y, zz, ro, 2 * rr, config.seg(32)) - cyl(x, y, zz - 1, ro - 2 * rr - 0.2, 2 * rr + 2, config.seg(32)))
    return U(parts)


def _basket(x, y, z, r0, r1, h, fish=0, rng=None):
    """Open wicker basket on the deck, optionally heaped with `fish` small fish."""
    bt = fdm_pick(0.9, 1.3)
    b = cyl(x, y, z, r0, h, config.seg(24), r2=r1) - cyl(x, y, z + 1.0, r0 - bt, h, config.seg(24), r2=r1 - bt)
    parts = [b]
    for k in range(fish):
        a = float(rng.uniform(0, 360))
        fx, fy = x + rng.uniform(-0.6, 0.6), y + rng.uniform(-0.6, 0.6)
        parts.append(Manifold.sphere(1.0, config.seg(16)).scale((r1 * 0.75, fdm_pick(0.75, 0.9), fdm_pick(0.6, 0.9))).rotate((0, 0, a))
                     .translate((fx, fy, z + h - 1.0 + 0.4 * k)))
    return U(parts)


def fishing_platform():
    """Fishing Platform (2x2): a plank platform on six braced log piles over open water. A crocodile broke through the
    stake-and-wattle weir for the fish, and its snout is stuck in the wicker trap: it paws at the trap, while a heron
    stands on its back and pulls the fish out between the withies. The platform (separate print) carries a small A-frame
    reed shelter with a woven back wall and a coil of rope, a basket and a jar inside; a drying rack with a hanging net
    piled on the deck and the fishing pole leaned on it; three upright wicker fish traps; a cutting block with its knife;
    a fish spear; and a pole handrail on the side and back with fish drying on it. An otter is head first in the fish
    basket, another one stands at the edge with a fish in its paws and watches the crocodile. In the water (base print) a
    pole ladder climbs to the open front; a punt is moored alongside, a third otter lying in it with a fish on its belly;
    a mud bank with reeds fills the back corner. FDM builds leave out the punt and its otter. Pieces: base, platform."""
    return rustmodel.pieces("swamp_fishing_platform")


WALKS = {
    "swamp_boardwalk": ("Boardwalk (straight)", (1, 3), boardwalk_straight),
    "swamp_boardwalk_corner": ("Boardwalk (corner)", (1, 1), boardwalk_corner),
    "swamp_boardwalk_t": ("Boardwalk (T junction)", (1, 1), boardwalk_t),
    "swamp_boardwalk_ramp": ("Boardwalk (ramp)", (1, 2), boardwalk_ramp),
    "swamp_rope_bridge": ("Rope Bridge", (3, 1), rope_bridge),
    "swamp_fishing_platform": ("Fishing Platform", (2, 2), fishing_platform),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/swamp_walks.py",
#  "items": [
#   {"id": "village:swamp_boardwalk", "name": "Boardwalk (straight)", "kind": "building", "grid_w": 1, "grid_h": 3, "function": "boardwalk_straight",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}},
#   {"id": "village:swamp_boardwalk_corner", "name": "Boardwalk (corner)", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "boardwalk_corner",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}},
#   {"id": "village:swamp_boardwalk_ramp", "name": "Boardwalk (ramp)", "kind": "building", "grid_w": 1, "grid_h": 2, "function": "boardwalk_ramp",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}},
#   {"id": "village:swamp_boardwalk_t", "name": "Boardwalk (T junction)", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "boardwalk_t",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}},
#   {"id": "village:swamp_fishing_platform", "name": "Fishing Platform", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "fishing_platform",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}},
#   {"id": "village:swamp_rope_bridge", "name": "Rope Bridge", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "rope_bridge",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}}
#  ]}
# ///
