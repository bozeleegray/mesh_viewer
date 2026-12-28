"""Rustic Town Village Hall (#158, set #146). A half-timber meeting hall on a fieldstone plinth with a gabled
entrance porch (stone step, two posts with knee braces, a shingled 45-degree porch roof) and a notice board
with pinned papers beside the door. Inside: a long trestle table with two benches and a head chair, tankards,
a candlestick, scrolls and a ledger on the table, and a stone fireplace breast with logs on the east wall,
under a removable 50-degree shingle roof. Detail pass (#1740): banners, a mantel shelf with candlesticks and a
jug, a log basket and fire irons, a record chest, a back-wall bench under a framed charter and a sconce, a peg rail
with cloaks and a satchel, and outside a bench and a summons bell. Builder returns {piece_name: Manifold} in assembled position and is
registered in buildings.BUILDINGS."""
from detailkit import rustmodel


def village_hall():
    """Village hall, 3x2. Half-timber body (66 x 32) with a gabled entrance porch and a notice board on the
    front, a long table with benches and a stone hearth inside, and a removable 50-degree shingle roof.
    Two pieces: hall and roof."""
    return rustmodel.pieces("rustic_village_hall")


village_hall.open_view = (("roof",),)
village_hall.open_el = 78.0   # the 50 mm walls hide the floor from the default 55-degree interior camera

VILLAGE_HALL = {"rustic_village_hall": ("Village Hall", (3, 2), village_hall)}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/village_hall.py",
#  "items": [
#   {"id": "village:rustic_village_hall", "name": "Village Hall", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/rustic_village_hall.jpg", "function": "village_hall",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///
