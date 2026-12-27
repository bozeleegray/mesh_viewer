"""Tatzelwurm, Medium, 25 mm base: the "clawed worm" of Alpine folklore rearing from its hole in a scree slope, a
thick, scaly serpent with only two stout clawed forelegs and a hissing cat's head, ears flat and jaws wide.

Detail pass:
- Head: a real cat's skull with a broad muzzle, wrinkled nose, brows drawn down over slit eyes, cheek ruffs, ears
  laid back, and jaws open on long fangs and a curled tongue (it was a smooth ball with a mouse's face).
- Neck and forelegs: shaggy lock fur that thins out into scales over the shoulders; the paws have separate toes and
  hooked claws, one braced on a rock, the other raised to swipe.
- Body: overlapping diamond scales that shrink with the body, belly scutes and a low spiny crest down the back (it
  had a few loose studs).
- Base (rocky): split, tilted slabs of scree that the coils push aside, edelweiss with woolly star petals, and the
  horned skull of a chamois it has eaten.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Tatzelwurm", "diam": 25.0, "size": "M", "height": 15.0, "color": (120, 110, 84)}
TAGS = {"category": "monster", "race": "tatzelwurm", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["bite", "claws"], "gear": [], "armor": "none",
        "features": ["serpent body", "cat head", "forelegs", "scales", "fangs"], "pose": "rearing, hissing, paw raised"}
INFO = {}


def build():
    return rustmodel.build("tatzelwurm", INFO)  # dnd-models/src/models/tatzelwurm.rs


def measure_height(m):
    """Top of the head above the base top (ears excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tatzelwurm.py",
#  "items": [
#   {"id": "detail:tatzelwurm", "name": "Tatzelwurm", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/tatzelwurm.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["mountain"],
#     "features": ["cat head", "fangs", "forelegs", "scales", "serpent body"],
#     "origin": ["germanic"],
#     "pose": ["rearing, hissing, paw raised"],
#     "race": ["tatzelwurm"],
#     "region": ["alpine"],
#     "role": ["ambusher"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
