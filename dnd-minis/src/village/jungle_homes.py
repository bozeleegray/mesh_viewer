"""Jungle Temple City (#120), batch 3: Thatched Pole House (#127), Clan Longhouse (#128), Canopy Shelter (#129).

The pole-and-thatch register of the set, built on the kit's palm_thatch, pole_daub_wall and rring helpers and on the
stilt kit (piles with locating pins, plank platforms with sockets). Roofs locate on a wall-top kerb and keep
narrowing at 45 degrees above it, so they print upright without supports. Units mm, Z up, front = -Y."""
from detailkit import rustmodel
from detailkit.config import fdm_pick
from village.jungle_kit import hull, rring
from village.stilts import lashing
from village.vkit import U, cyl, cyl_x


def _slab(cx, cy, ax, ay, d, z0, z1):
    return hull(rring(cx, cy, ax, ay, d, z0) + rring(cx, cy, ax, ay, d, z1))


def _door_cut(x, y, w, h, y0, y1):
    """Door through a front wall (wall between y0 and y1): upright jambs and a 45-degree peaked head, apex at h."""
    a = w / 2
    zj = h - a
    return hull([(x + s * q, yy, z) for s in (-1, 1) for yy in (y0, y1) for q, z in ((a, -1.0), (a, zj), (0.01, h))])


def _door_frame(x, y_face, w, h, z0, p=0.9):
    """Pole door frame on a wall face at y_face (outward -Y): two jamb poles and a lintel pole over the peak's foot,
    lashed at the joints."""
    r = fdm_pick(0.85, 0.95)
    a = w / 2 + r
    zl = z0 + h - w / 2
    yf = y_face - p + r
    m = [cyl(x + s * a, yf, z0 - 0.2, r, h - w / 2 + 1.8, 14) for s in (-1, 1)]
    m.append(cyl_x(yf, zl + 0.2, r, x - a - 1.6, x + a + 1.6, 14))
    m += [lashing(x + s * a, yf, zl - 1.6, r, 1) for s in (-1, 1)]
    return U(m)


def pole_house():
    """Thatched Pole House (#127), 2x2. Pieces: base (plate, platform, walls, hearth, hammocks), roof.

    Detail pass (#2770): ants carry off a sleeping anteater, its young one rides along."""
    return rustmodel.pieces("jungle_thatch_house")


pole_house.open_view = (("roof",),)


def longhouse():
    """Clan Longhouse (#128), 3x2. Pieces: base (plate, piles, ladders), house (plank platform, walls, four family
    bays with hearths, front gallery), roof (with carved, upswept ridge ends)."""
    return rustmodel.pieces("jungle_long_house")


longhouse.open_view = (("roof",), ("roof", "house"))


def canopy_shelter():
    """Canopy Shelter (#129), 1x1. Pieces: tree (plate, buttressed trunk, knee braces, rung ladder, lianas, orchids),
    deck (plank platform, corner posts, rails, bedding), roof (square leaf thatch)."""
    return rustmodel.pieces("jungle_tree_shelter")


canopy_shelter.open_view = (("roof",), ("roof", "deck"))


JUNGLE_HOMES = {
    "jungle_thatch_house": ("Thatched Pole House", (2, 2), pole_house),
    "jungle_long_house": ("Clan Longhouse", (3, 2), longhouse),
    "jungle_tree_shelter": ("Canopy Shelter", (1, 1), canopy_shelter),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jungle_homes.py",
#  "items": [
#   {"id": "village:jungle_long_house", "name": "Clan Longhouse", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "longhouse",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}},
#   {"id": "village:jungle_thatch_house", "name": "Thatched Pole House", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "pole_house",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}},
#   {"id": "village:jungle_tree_shelter", "name": "Canopy Shelter", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "canopy_shelter",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}}
#  ]}
# ///
