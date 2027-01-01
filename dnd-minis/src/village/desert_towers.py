"""Desert Oasis Town (#272): Desert Watchtower (#292, `desert_watchtower`, 1x1) and Dovecote (#283,
`desert_dovecote`, 1x1), built on the shared desert kit (dnd-models/src/kits/desert.rs, #466).

Both towers are battered: their walls lean inwards as they rise, and face details are placed with
desert::batter_xf so they follow the lean. Each is a hollow mud-brick shell on a wind-rippled sand
plate, with a removable roof that locates on a lip round the wall top and prints flat on its
underside (45-degree flare, peaked groove ceiling).

Watchtower: a 20.4 mm square tower tapering to 16.4 mm at 58 mm, rounded adobe corners, palm-trunk
beam ends under the top, putlog holes, arrow slits and patches of bare brick; a 30 mm pointed door at
the back and a pole ladder up the front, tied to the wall, that rises through a well in the platform.
The platform lid corbels out at 45 degrees to the full 25.2 mm square; four stepped corner merlons
stand outside a 25.2 mm clear circle, so one 25 mm base stands on the deck between them.

Watchtower, detail pass (#2858): meerkats have taken over the watch. Three stand on the merlons and look
outward, one of them asleep on its feet. None watches the ladder, where a cobra climbs in and out between
the rungs; only the pup on top of the signal pole has seen it, points and squeaks.

Dovecote: a round tower tapering from 20.8 mm to 16.0 mm diameter at 50 mm on a plinth band, pierced
by five staggered rows of twelve pointed nest holes; rows 1, 3 and 5 sit on 45-degree perching
ledges, rows 2 and 4 have peg perches; a closed plank keeper's door (7 x 12 mm) in a framed pointed
recess. The roof lid flares out at 45 degrees to a crenellated parapet, with a small finialled dome in
the middle; six doves perch on the merlons and two on the roof.

Dovecote, detail pass (#2312): a snake has wound its way up from the front left corner, swallowed a dove,
gone in at one nest hole and come out at the next, and the bulge does not fit through the hole. One dove
uses the bulge as a perch, another one stands on its peg with raised wings in front of the snake's nose,
and three lean over the parapet to watch. In the corners a basket of eggs, a sack of droppings with its
shovel, and a water bowl with a dove in it that has noticed nothing. Bare brick and droppings on the wall.
Under the removable roof stands the ladder that turns round a middle post, from which the keeper reaches
the nests.

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def desert_watchtower():
    return rustmodel.pieces("desert_watchtower")


def desert_dovecote():
    return rustmodel.pieces("desert_dovecote")


DESERT_TOWERS = {
    "desert_watchtower": ("Desert Watchtower", (1, 1), desert_watchtower),
    "desert_dovecote": ("Dovecote", (1, 1), desert_dovecote),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/desert_towers.py",
#  "items": [
#   {"id": "village:desert_dovecote", "name": "Dovecote", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "desert_dovecote",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}},
#   {"id": "village:desert_watchtower", "name": "Desert Watchtower", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "desert_watchtower",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}}
#  ]}
# ///
