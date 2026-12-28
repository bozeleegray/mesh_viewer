"""Hippocampus, Large, 50 mm base: the sea-horse of Greek myth, a horse in front and a great fish behind. It
bursts up through the crest of a breaking wave with both forelegs striking, neighing, its webbed crest raised,
while its scaled tail sweeps round the base through the surf and lifts a broad forked fluke beside it.

Built here (detail pass):
- Body: one swept form from the poll to the tail tip (`Sweep`): every voxel is given its place along the spine,
  round the section and out from it, so horse and fish are a single skin with no seam. Overlapping scales grow
  out of the hide behind the shoulder and shrink with the tail; the belly carries transverse plates.
- Fins: webbed membranes on raked rays with scalloped edges. The mane crest and the tail's dorsal fin are keyed
  to the sweep; the fluke, cheek, fetlock and hip fins are cupped fans (`fan`).
- Head: open jaws with teeth and tongue, flared nostrils, lidded eyes, facial crests, cupped ears.
- Forelegs: separate shoulder, forearm and cannon masses, knees and hooves with a coronet and a flat sole.
- Sea: a swell that heaps up into a breaking wave under the chest, with a ragged lip of foam spilling off its crest.
- Props: a barnacled amphora adrift in the surf, and a rock with a starfish.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Hippocampus", "diam": 50.0, "size": "L", "height": 33.0, "color": (70, 120, 130)}
TAGS = {"category": "monster", "race": "hippocampus", "creature_type": "beast", "role": "steed",
        "weapons": ["hooves", "bite"], "gear": [], "armor": "none",
        "features": ["fish tail", "webbed fin crest", "scales", "waves", "forked fluke", "amphora", "starfish"],
        "pose": "rearing out of a breaking wave, forelegs striking, tail swept round the base"}
INFO = {}


def build():
    return rustmodel.build("hippocampus", INFO)  # dnd-models/src/models/hippocampus.rs


def measure_height(m):
    """Top of the poll above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hippocampus.py",
#  "items": [
#   {"id": "detail:hippocampus", "name": "Hippocampus", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.0, "preview": "dnd-minis/previews/detail/hippocampus.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "environment": ["water"],
#     "features": ["amphora", "fish tail", "forked fluke", "scales", "starfish", "waves", "webbed fin crest"],
#     "origin": ["greek", "roman"],
#     "pose": ["rearing out of a breaking wave, forelegs striking, tail swept round the base"],
#     "race": ["hippocampus"],
#     "role": ["steed"],
#     "weapons": ["bite", "hooves"]}}
#  ]}
# ///
