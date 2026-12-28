"""Swamp Stilt Village (#293): Crooked Witch's Hut (#298). The builder returns {piece_name: Manifold}
in assembled position and is registered in buildings.BUILDINGS. The models and their shared parts are in Rust (`dnd-models/`).

The lean: the hut walls are sheared about the hut floor, so they tilt over towards the right-front,
and their top is cut to a plane tilted along the lean plus a few degrees more slump to the right. The
roof is built straight and tilted as one rigid piece onto that plane (a shear or warp of the roof
thins the thatch-row lips), so its locating lip runs parallel to the leaning walls.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def swamp_witch_hut():
    """Crooked Witch's Hut (2x2): a wattle hut on six braced log piles in a water base, its walls
    leaning over towards the front-right and its reed-thatch roof slumped further to the right on a
    tilted wall top, with a crooked, elbowed stovepipe under a rain hat. The plank platform carries
    the hut and an open front porch: a big three-legged cauldron of bubbling brew with a paddle over
    a stone-ringed fire, two crooked poles crowned with candle-lit skull lanterns, a gallows post with
    a skull lantern hanging from its arm, and a pole rack on the right hung with twig-and-bone charms
    and herb bundles. Inside: a hearth with a pot, a shelf cabinet of bottles and jars with a skull
    on top, a sleeping mat, and a pole under the eaves hung with charms, herbs and mushrooms. Two
    more skull stakes stand in the water at the front; toadstools grow on a mud bank at the back.
    Detail pass: a rickety table inside the door with an open spell book, a mortar and pestle and a
    candle, and a stool; her broom leaning beside the door; a black cat on the porch; a crow on the ridge.
    The roof lifts off. Pieces: base, hut, roof."""
    return rustmodel.pieces("swamp_witch_hut")


swamp_witch_hut.open_view = (("roof",),)
swamp_witch_hut.open_el = 70.0


SWAMP_WITCH = {
    "swamp_witch_hut": ("Crooked Witch's Hut", (2, 2), swamp_witch_hut),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/swamp_witch.py",
#  "items": [
#   {"id": "village:swamp_witch_hut", "name": "Crooked Witch's Hut", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/swamp_witch_hut.jpg", "function": "swamp_witch_hut",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}}
#  ]}
# ///
