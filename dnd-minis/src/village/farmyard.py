"""Rustic Town Coop and Pigsty (#163, set #146). A 2x1 farmyard on a packed-earth base. The west half is a
low fieldstone pigsty: a walled pen with a hollowed log trough set in a notch in the front wall, a mud
wallow, a pig, and a stone pig house in the north-west corner (low door with a lintel, mono-pitch plank
roof). The east half is a chicken coop on four legs with a pop-hole, a cleated ramp, a row of nest boxes
under a sloped lid on the east wall and a removable plank-walled gable roof (the lid piece, with a locating
lip that drops inside the coop walls), inside a wattle fence run with a plank gate standing open and three
hens. Detail pass: two piglets, a rooster on the sty wall, a pitchfork, a water dish, a feed trough and grain in
the run, perches and straw in the coop. Builder returns {piece_name: Manifold} in assembled position and is registered in
buildings.BUILDINGS."""
from detailkit import rustmodel


def farmyard():
    """Farmyard, 2x1. West half a fieldstone pigsty with pig house, trough and pig; east half a legged
    chicken coop with ramp, nest boxes and a wattle run. Two pieces: yard and lid (the coop roof)."""
    return rustmodel.pieces("rustic_farmyard")


farmyard.open_view = (("lid",),)


FARMYARD = {
    "rustic_farmyard": ("Coop and Pigsty", (2, 1), farmyard),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/farmyard.py",
#  "items": [
#   {"id": "village:rustic_farmyard", "name": "Coop and Pigsty", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/rustic_farmyard.jpg", "function": "farmyard",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///
