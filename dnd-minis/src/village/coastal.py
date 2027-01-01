"""Coastal Fishing Village (#251): Fisherman's Cottage (#252), Net Loft (#253) and Smokehouse (#261).
Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Base plate, rubble walls, nets, floats, lobster pots, log pile and hung fish come from kits::coast (dnd-models/);
wall shells, openings and gable roofs from vkit.py; the louvred cowl from brewhouse.py.
Units mm, Z up, front = -Y."""

from detailkit import rustmodel


# ------------------------------------------------------------------ Fisherman's Cottage (#252)
def coast_cottage():
    """Fisherman's cottage, 2x2. Low whitewashed rubble-stone walls with a stone-dressed door and two
    small windows, set back on a shingle plot. A net with cork floats hangs on pegs on the east gable
    wall; three lobster pots, a rope coil and a glass float lie by the door. Inside: flagged floor, a
    hearth with a pot hanger on the west wall, a table with a bench and a box bed. A seal has gone to bed
    there, on her back under the blanket, a herring under her flippers and her tail over the foot board; only the bones
    of the supper are left on the table. The fisherman sits outside on his lobster pots in nightshirt and nightcap, one
    foot bare, chin on his fist and his pillow in his lap; her pup has his slipper. Two pieces: cottage and a removable
    45-degree slate gable roof with a stone chimney stack."""
    return rustmodel.pieces("coast_cottage")


coast_cottage.open_view = (("roof",),)
coast_cottage.open_el = 75.0


# ------------------------------------------------------------------ Net Loft (#253)
def coast_net_loft():
    """Net loft, 2x1. A tall, narrow tarred clapboard store on a shingle plot. In the end wall towards the yard: a
    ground-floor doorway and, above it, a loft hatch with both doors open and a bracketed hoist arm over it. The last
    net was hoisted up with the catch still in it, and the catch is leaving: fish tails stick out of the sling on the
    hook, an octopus makes off across the front wall with a crab, one arm still round the corner at the ring of the
    hatch door and another feeling its way in at the window. More crabs cross the yard towards the sea; the gull on the
    ridge has seen them. On the walls: a net with floats and a boathook, two oars, glass floats, a coil of rope, a patch
    of new boards. Inside, nets hang from two cross poles below the roof over a mender's bench, a cask and a coil of
    rope. In the yard: a net drying between two posts, torn at one place, a tar barrel with its brush and a heap of net.
    Two pieces: loft and a removable 50-degree tarred-shingle gable roof."""
    return rustmodel.pieces("coast_net_loft")


coast_net_loft.open_view = (("roof",),)
coast_net_loft.open_el = 75.0


# ------------------------------------------------------------------ Smokehouse (#261)
def coast_smokehouse():
    """Fish smokehouse, 2x1. Whitewashed rubble walls with a door and one smoke slot. On the front wall: a rail of
    kippers, the last of them picked to the bones. Inside: a smoulder trench of oak chips on the floor, two tiers of
    tenter rods across the room hung with split fish (one place is empty), a basket of chips and a rake. In the yard on
    the west end: a stacked log pile, a chopping block with an axe, split billets and a brine tub. Two pieces: smokehouse
    and a removable 45-degree slate gable roof with a fish board on the west gable and two louvred smoke vents on the
    ridge. A gull stands on the east vent with the missing kipper; the cat has come up the roof ladder and stalks it."""
    return rustmodel.pieces("coast_smokehouse")


coast_smokehouse.open_view = (("roof",),)
coast_smokehouse.open_el = 75.0

COASTAL = {"coast_cottage": ("Fisherman's Cottage", (2, 2), coast_cottage),
           "coast_net_loft": ("Net Loft", (2, 1), coast_net_loft),
           "coast_smokehouse": ("Smokehouse", (2, 1), coast_smokehouse)}

# /// mesh_viewer
# {"path": "dnd-minis/src/village/coastal.py",
#  "items": [
#   {"id": "village:coast_cottage", "name": "Fisherman's Cottage", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "coast_cottage",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}},
#   {"id": "village:coast_net_loft", "name": "Net Loft", "kind": "building", "grid_w": 2, "grid_h": 1, "function": "coast_net_loft",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}},
#   {"id": "village:coast_smokehouse", "name": "Smokehouse", "kind": "building", "grid_w": 2, "grid_h": 1, "function": "coast_smokehouse",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}}
#  ]}
# ///
