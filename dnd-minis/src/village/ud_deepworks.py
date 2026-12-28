"""Underdark Cavern City (#99), batch 4: Magma Forge (#108), Ore Lift and Crusher (#109), Deep-Dwarf Barracks (#110).

The deep-dwarf building tradition of the set: squat battered walls of great stone slabs, strapped and riveted.
Units mm, Z up, front = -Y."""
from manifold3d import Manifold

from detailkit import rustmodel
from village.ud_kit import turn


# ------------------------------------------------------------------ used by the jungle, infernal and eth kits
def hull(pts):
    return Manifold.hull_points([tuple(map(float, p)) for p in pts])


def frustum(a, z0, b, z1):
    """Hull of rectangle a = (x0, x1, y0, y1) at z0 and rectangle b at z1."""
    return hull([(x, y, z0) for x in a[:2] for y in a[2:]] + [(x, y, z1) for x in b[:2] for y in b[2:]])


def inset(r, g):
    return (r[0] + g, r[1] - g, r[2] + g, r[3] - g)


def on_side(m, side, r):
    """Place a face-local solid (u along the face, outward -Y, face plane y = 0) on a side of rectangle r."""
    x0, x1, y0, y1 = r
    xc, yc = (x0 + x1) / 2, (y0 + y1) / 2
    return {"front": lambda: turn(m, xc, y0, 0), "right": lambda: turn(m, x1, yc, 90), "back": lambda: turn(m, xc, y1, 180), "left": lambda: turn(m, x0, yc, -90)}[side]()


def side_len(side, r):
    return r[1] - r[0] if side in ("front", "back") else r[3] - r[2]


def lava_forge():
    """Magma Forge (#108), 3x2. Pieces: base, roof."""
    return rustmodel.pieces("ud_lava_forge")


lava_forge.open_view = (("roof",),)


def ore_works():
    """Ore Lift and Crusher (#109), 2x2. One piece: open hoist and stamp mill between two riveted slab walls."""
    return rustmodel.pieces("ud_ore_works")


def deep_barracks():
    """Deep-Dwarf Barracks (#110), 3x2. Pieces: base, roof."""
    return rustmodel.pieces("ud_deep_barracks")


deep_barracks.open_view = (("roof",),)

UD_DEEPWORKS = {
    "ud_lava_forge": ("Magma Forge", (3, 2), lava_forge),
    "ud_ore_works": ("Ore Lift and Crusher", (2, 2), ore_works),
    "ud_deep_barracks": ("Deep-Dwarf Barracks", (3, 2), deep_barracks),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/ud_deepworks.py",
#  "items": [
#   {"id": "village:ud_deep_barracks", "name": "Deep-Dwarf Barracks", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "deep_barracks",
#    "tags": {
#     "environment": ["underdark", "urban"],
#     "set": ["underdark"]}},
#   {"id": "village:ud_lava_forge", "name": "Magma Forge", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "lava_forge",
#    "tags": {
#     "environment": ["underdark", "urban"],
#     "set": ["underdark"]}},
#   {"id": "village:ud_ore_works", "name": "Ore Lift and Crusher", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "ore_works",
#    "tags": {
#     "environment": ["underdark", "urban"],
#     "set": ["underdark"]}}
#  ]}
# ///
