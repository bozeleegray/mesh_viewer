"""Mapinguari, Large, 50 mm base: the giant one-eyed beast of Amazonian folklore, a shaggy, ground-sloth-like
monster with huge hooked claws, a single great eye, a gaping fanged mouth in its belly and backward-turned feet.
It has reared up beside a rubber tree that somebody was tapping: one hand is hooked round the trunk, the other is
raised to strike, and the belly roars.

Detail pass (modelled from scratch; it was the shared human figure under lumpy noise, with stick fingers):
- Body: a ground sloth's, very broad in the hips, pot-bellied, propped on a thick tail.
- Belly mouth: an upright maw with swollen lips, two staggered rows of fangs, a ribbed gullet and a long tongue
  hanging out over the lower lip; bare, creased skin round it.
- Head: small and low, one great lidded eye under a single brow, short wrinkled snout, bared teeth, round ears.
- Hands: three fingers each, with a sloth's long hooked claws. Feet: turned backward, heels to the front.
- Coat: overlapping matted locks combed down the back, arms, flanks, legs and tail; mane and beard.
- Base (earth): the tapped rubber tree, snapped off above the hand, with buttress roots, slanting tapping cuts, a
  latex cup, claw furrows and a liana; mud with the beast's back-to-front tracks; the tapper's straw hat and
  machete; ribbed leaves and a bromeliad.

Folklore creature (no SRD statistics).

FDM: surfaces grow by 0.2 mm, lock tips, claws and teeth are blunter, and the tapping
cuts are fewer and wider apart.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Mapinguari", "diam": 50.0, "size": "L", "height": 37.0, "color": (128, 92, 62)}
TAGS = {"category": "monster", "race": "mapinguari", "creature_type": "monstrosity", "role": "brute",
        "weapons": ["claws", "bite"], "gear": ["straw hat", "machete", "latex cup"], "armor": "none",
        "features": ["one eye", "belly mouth", "shaggy hair", "huge claws", "backward feet", "long tongue", "tail",
                     "rubber tree"],
        "pose": "reared up, one hand hooked round a tree, the other raised to strike"}
INFO = {}


def build():
    return rustmodel.build("mapinguari", INFO)  # dnd-models/src/models/mapinguari.rs


def measure_height(m):
    """Top of the head above the base top; the raised claws and the tree are higher."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mapinguari.py",
#  "items": [
#   {"id": "detail:mapinguari", "name": "Mapinguari", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 37.0, "preview": "dnd-minis/previews/detail/mapinguari.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["jungle"],
#     "features": ["backward feet", "belly mouth", "huge claws", "long tongue", "one eye", "rubber tree", "shaggy hair", "tail"],
#     "gear": ["latex cup", "machete", "straw hat"],
#     "origin": ["latin american"],
#     "pose": ["reared up, one hand hooked round a tree, the other raised to strike"],
#     "race": ["mapinguari"],
#     "region": ["amazonian"],
#     "role": ["brute"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
