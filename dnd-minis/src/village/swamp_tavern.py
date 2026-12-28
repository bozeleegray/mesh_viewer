"""Swamp Stilt Village (#293): Leaning Tavern (#311). The builder returns {piece_name: Manifold} in assembled
position and is registered in buildings.BUILDINGS.

The lean follows the Crooked Witch's Hut (swamp_witch.py): the wattle walls are sheared about the hut floor
(here towards the back-left), their top is cut to a plane tilted along the lean plus a little more slump,
and the roof is built straight and tilted as one rigid piece onto that plane, so its locating lip stays
parallel to the leaning walls. The roof is patched: plank and hide patches lie on the thatch.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def swamp_tavern():
    """Leaning Tavern (3x2): a ramshackle wattle tavern on twelve braced log piles, its walls leaning over
    towards the back-left and its patched reed-thatch roof slumped further to the left. The plank
    platform (separate print) carries the tavern and a front veranda: two lantern posts with hanging
    lanterns, a signpost with a hanging tavern sign, a barrel table with tankards and stools, a crate, a
    barrel, sacks and side handrails. Inside: a plank bar counter along the right end with tankards and
    bottles on it, two barrels and a shelf cabinet of bottles and jars behind it, three tables with
    tankards and log stools, and a beam under the eaves (leaning with the walls) hung with two lanterns
    over the tables. The roof lifts off; plank and hide patches lie on both slopes. A pole ladder
    climbs from the water and a punt is moored at the front. Detail pass: firewood stacked under the
    right front window, a string of drying fish from the left lantern post, two wicker crab pots in the
    water by the punt and a frog on a lily pad. Pieces: base, tavern, roof."""
    return rustmodel.pieces("swamp_tavern")


swamp_tavern.open_view = (("roof",),)
swamp_tavern.open_el = 70.0


SWAMP_TAVERN = {
    "swamp_tavern": ("Leaning Tavern", (3, 2), swamp_tavern),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/swamp_tavern.py",
#  "items": [
#   {"id": "village:swamp_tavern", "name": "Leaning Tavern", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/swamp_tavern.jpg", "function": "swamp_tavern",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}}
#  ]}
# ///
