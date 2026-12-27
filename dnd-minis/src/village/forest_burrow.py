"""Forest Treetop Village (#314): Hillside Burrow Home (#324, `forest_burrow_home`, 2x2).

A hobbit-style home dug into a grassy hill. Base: a moss plate carries the lower hill as a 2.4 mm shell
whose flat front facade holds a round plank door (recessed leaf with vertical plank grooves, two iron
straps and a round knob) in a raised stone frame with a keystone, flanked by fitted facade stones along
the foot and up both edges. Two round flank windows have raised rings and cross mullions. The hill is
dotted with grass tufts and little flower clusters. Inside stand a stone hearth with an arched firebox,
embers and a chamfered mantel shelf, a pedestal round table, two stools, a bed with a pillow and a hooped
barrel. In the front yard are a stepping-stone path, a cabbage patch with leaf rosettes, a hooped water
barrel, toadstools and moss. Hilltop: a separate solid grassy cap with a tufted dome and a stacked stone
chimney (stone courses, cap slab and flue); a locating plug drops into the hollow below with a
0.3 mm clearance, so lifting the cap off reveals the furnished interior.

Detail pass: picket fence, lantern post, woodpile with chopping block, a hearth pot, a braided rug and a crock
shelf. Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def forest_burrow_home():
    """Hillside Burrow Home (2x2). Pieces: base, hilltop."""
    return rustmodel.pieces("forest_burrow_home")


forest_burrow_home.open_view = (("hilltop",),)   # renders an extra "interior" sheet with the hilltop removed
FOREST_BURROW = {
    "forest_burrow_home": ("Hillside Burrow Home", (2, 2), forest_burrow_home),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/forest_burrow.py",
#  "items": [
#   {"id": "village:forest_burrow_home", "name": "Hillside Burrow Home", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/forest_burrow_home.jpg", "function": "forest_burrow_home",
#    "tags": {
#     "environment": ["forest"],
#     "set": ["forest"]}}
#  ]}
# ///
