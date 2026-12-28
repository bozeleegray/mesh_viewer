"""Pixiu, Medium, 25 mm base: the winged guardian beast of Chinese legend, with the head of a Chinese dragon on
the body of a lion, protruding eyes, sharp teeth, deer-like antlers (one on the male, the tianlu, who goes
out into the world to search for gold; two on the female, the bixie) and a split tail hanging low over its
rear. It has a voracious appetite for gold, silver and jewels alone, and brings its master money in its mouth.
Stone pixiu guarded the tombs of Han emperors. This is a tianlu guarding a tomb hoard, in the pose of the
Han tomb statues: chest thrust out, haunches low, neck arched and head raised, a cash coin in its jaws, one
forepaw planted on a silver ingot on top of a heap of coins.

- Body: deep chest with throat plates, slim loin, low haunches, a ridge of spines from the crown of the neck
  to the rump, scales over the flanks and thighs (resin and FDM) and raised curls on shoulder and hip.
- Head: a large dragon's head with a long snout, flared nostrils, curled brows, protruding eyes, fangs and
  rows of teeth, whiskers, a beard, a mane of separate curled locks and one branching antler.
- Wings: rooted at the shoulders and swept up and back, three rows of feathers under a curled leading edge.
- Tail: hangs behind the haunches and splits into two curled tufts that rest on the floor.
- Ground: flagstones of the tomb, a heap of cash coins and ingots, a stack and scatter of coins and a jade
  bi disc.

FDM: thicker feathers and spines; no square holes cut through the coins.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Pixiu", "diam": 25.0, "size": "M", "height": 15.0, "color": (190, 160, 96)}
TAGS = {"category": "monster", "race": "pixiu", "creature_type": "celestial", "role": "guardian",
        "weapons": ["bite", "claws"], "gear": ["coin"], "armor": "none",
        "features": ["dragon head", "single antler", "wings", "protruding eyes", "fangs", "forked tail", "gold"],
        "pose": "chest out, head raised, paw on a silver ingot, coin in its jaws"}
INFO = {}


def build():
    return rustmodel.build("pixiu", INFO)  # dnd-models/src/models/pixiu.rs


def measure_height(m):
    """Top of the shoulders above the base top (wings, head and antler excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/pixiu.py",
#  "items": [
#   {"id": "detail:pixiu", "name": "Pixiu", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/pixiu.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["tomb"],
#     "features": ["dragon head", "fangs", "forked tail", "gold", "protruding eyes", "single antler", "wings"],
#     "gear": ["coin"],
#     "origin": ["chinese"],
#     "pose": ["chest out, head raised, paw on a silver ingot, coin in its jaws"],
#     "race": ["pixiu"],
#     "role": ["guardian"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
