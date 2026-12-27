"""Forest Treetop Village (#314): Library Tree (#328, `forest_library_tree`, 2x2).

A giant hollow tree turned into a library. Base: moss plate and a flared bark trunk with a round-topped
front door in a raised living-wood frame under a carved plaque (an open-book relief), a hanging lantern
beside the door, a ground-floor bore lined with curved bookshelves full of books (every seventh book
leaning, gaps between runs), a reading nook with a window seat, cushion and a stack of books at the round
window, buttress roots, toadstools, rocks, and a crate with books; outside a spiral stair of ten treads on
45-degree fins climbs the trunk with a rope rail to a landing at the upper door. Upper: separate print,
the second floor with a plank floor and a stepped lip that seats on the base along a 45-degree joint, an
upper door with a woven mat, two nook windows with seats and cushions (an open book on one), more
shelves and books and a wall-hugging interior stair. Crown: separate print, a plug and a 45-degree seat
under a domed canopy shingled with rows of leaves, a rounded knot with a curled sprout on top and two leafy
branch stubs, one with a hanging lantern. Pieces seat on one another along 45-degree cones, so they print in
assembled orientation without supports under the joints.

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


# ------------------------------------------------------------------ Library Tree (#328)
def forest_library_tree():
    """Library Tree (2x2). Pieces: base, upper, crown."""
    return rustmodel.pieces("forest_library_tree")


forest_library_tree.open_view = (("crown",), ("crown", "upper"))
forest_library_tree.open_el = 60.0

FOREST_LIBRARY = {
    "forest_library_tree": ("Library Tree", (2, 2), forest_library_tree),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/forest_library.py",
#  "items": [
#   {"id": "village:forest_library_tree", "name": "Library Tree", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/forest_library_tree.jpg", "function": "forest_library_tree",
#    "tags": {
#     "environment": ["forest"],
#     "set": ["forest"]}}
#  ]}
# ///
