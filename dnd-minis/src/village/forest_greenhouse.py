"""Forest Treetop Village (#314): Herb Greenhouse (#326, `forest_greenhouse`, 2x2).

A living-wood glasshouse for a forest gardener. A moss plate carries four bark-textured corner trunks
on buttress roots, tied together by crooked sill and top-rail branches and a flat top ring beam. The
left, right and back walls are lattices of crooked diagonal branches crossing at lashed binding knots,
with leaf sprigs at some knots and a vine climbing each side wall; the front wall is the same lattice
broken by a door framed with two jamb branches under an arched lintel branch. Inside, a stepping-stone
aisle runs between two raised plank planter beds (grooved planks, corner posts, soil with crumbs)
planted with herb clumps, seedlings and bushy herbs. Two small baskets of trailing foliage hang from
brackets on the front corner trunks; a watering can and three toadstools stand by the door. The
removable roof frame is a gable of crooked living branches (ridge pole, paired rafters, purlins, gable
braces) with a leaf cover and vines along the ridge, a seat ring with a locating lip that drops inside
the top ring beam, and three hanging baskets of trailing plants swinging from the ridge.

Two printed pieces: base (plate, walls, beds and plants) and roof (lift off to reach the beds). Branch
and bark forms follow forest_small.py, leaves and moss follow forest_moonwell.py. Units mm, Z up,
front = -Y."""
from detailkit import rustmodel


def forest_greenhouse():
    """Herb Greenhouse (2x2). Pieces: base, roof (removable roof frame)."""
    return rustmodel.pieces("forest_greenhouse")


forest_greenhouse.open_view = (("roof",),)
FOREST_GREENHOUSE = {
    "forest_greenhouse": ("Herb Greenhouse", (2, 2), forest_greenhouse),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/forest_greenhouse.py",
#  "items": [
#   {"id": "village:forest_greenhouse", "name": "Herb Greenhouse", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/forest_greenhouse.jpg", "function": "forest_greenhouse",
#    "tags": {
#     "environment": ["forest"],
#     "set": ["forest"]}}
#  ]}
# ///
