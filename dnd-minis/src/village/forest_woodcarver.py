"""Forest Treetop Village (#314): Woodcarver's Workshop (#325, `forest_woodcarver`, 2x2).

A living-tree workshop open to the front. Four barked corner trunks (the two front ones with buttress
roots) carry a plank back wall, a left wall with a round window (ring frame and cross mullion) and a low
right wall that leaves the bench in view; a wall-top ring beam and a front lintel carved with nine leaf
scrolls seat the roof. Inside, a plank floor, a tool rack on the back wall (four chisels, a mallet and a
saw hanging from a batten) between three carved panels (leaf, spiral, owl face), a workbench with a
half-carved figure, a mallet and curled shavings, a shaving pile on the floor and a chopping stump with a
hand axe. In the yard: a stack of three barked logs with end-grain rings and chocks, a carved sign post
with stacked knobs and an acorn finial, and toadstools on the moss plate. The leaf-shingled gable roof is a
separate piece that locates on the wall tops.

Detail pass: a spring-pole lathe, a carved owl on the low wall and a sawhorse with a log being sawn.
Two printed pieces: workshop (plate, building and yard) and roof. Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def forest_woodcarver():
    """Woodcarver's Workshop (2x2). Pieces: workshop (plate, building, yard), roof."""
    return rustmodel.pieces("forest_woodcarver")


forest_woodcarver.open_view = (("roof",),)
FOREST_WOODCARVER = {
    "forest_woodcarver": ("Woodcarver's Workshop", (2, 2), forest_woodcarver),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/forest_woodcarver.py",
#  "items": [
#   {"id": "village:forest_woodcarver", "name": "Woodcarver's Workshop", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/forest_woodcarver.jpg", "function": "forest_woodcarver",
#    "tags": {
#     "environment": ["forest"],
#     "set": ["forest"]}}
#  ]}
# ///
