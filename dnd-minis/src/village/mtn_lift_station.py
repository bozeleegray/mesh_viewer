"""Mountain Stone Town (#167): Rope Lift Station (#183), key `mtn_lift_station`.

A dry-stone winch house at the top of a cliff cable lift on a 2x2 plate. A flagged loading
platform runs out to a rough rock lip (the drop). A big spoked rope wheel on a timber A-frame
gantry stands in front of the house; the rope runs from a winding drum inside, through the front
window slot, over the wheel groove and down to an iron hook that carries a wicker basket. Inside,
a band brake with a lever and counterweight on the drum, a peg rail with spare sheave blocks and a
rope coil on the back wall, and sacks waiting by the front wall.
Three prints: `base` (plate, platform, house, drum, gantry, wheel, rope, props), `roof`
(removable slab roof) and `basket` (separate wicker basket hanging on the hook).

Detail pass (#2834): a yeti who is afraid of heights sits on the crate, a hand over his eyes, and holds on to the
bollard; a marmot in a conductor's cap beckons from the basket, a marmot pup rides on the yeti's head.

Builders return {piece_name: Manifold} in assembled position (vkit conventions: mm, Z up, front -Y).
"""
from detailkit import rustmodel


# ------------------------------------------------------------------ builder
def lift_station():
    """Rope Lift Station (#183), 2x2: dry-stone winch house with a drum and crank, a large spoked
    rope wheel on a timber A-frame gantry, rope and iron hook, flagged loading platform at a rock
    lip, coils, crate and bollard; removable slab roof; separate hanging wicker basket."""
    return rustmodel.pieces("mtn_lift_station")


lift_station.open_view = (("roof",),)

MTN_LIFT_STATION = {
    "mtn_lift_station": ("Rope Lift Station", (2, 2), lift_station),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_lift_station.py",
#  "items": [
#   {"id": "village:mtn_lift_station", "name": "Rope Lift Station", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "lift_station",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///
