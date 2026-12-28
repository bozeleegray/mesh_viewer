"""Merfolk Wavebender (Breaker), Medium, 25 mm base: a merfolk mystic reared up on her coiled tail on a reef, calling the sea.
Her right hand is flung up and a breaker rises behind her at the gesture, curling over in foam claws; her left arm is
thrust out, palm first, and a waterspout twists up under it, ready to throw an enemy back.

A second pose beside `merfolk_wavebender.py` (ribbon of water). Sculpted from scratch, not a variant of the Merfolk (`merfolk.py`), who is a warrior with a trident:
- Tail: a scaled tail that drops from the hips, coils once round the reef and lifts a forked, rayed fluke at the
  front; overlapping scales in staggered rows, a rayed dorsal fin, and a pair of fins at the hips.
- Body: scallop-shell top with ribs, pearl necklace, girdle of kelp cord, shells and pearls, armlets, webbed fins on the forearms.
- Head: level stare under stern brows, rayed fin ears, a crown of branching coral with a pearl, and wet locks that the
  wind carries back to her left.
- Water: the breaker is a row of strands over a sheet, each with its own crest, so the grooves follow the flow; the
  waterspout is five strands wound round a swaying core. Both stand on the base and carry themselves.

Base: a rock in a running swell, foam round it, with barnacles, a starfish and a spiral shell.

Engraved HP 97 (2024 Monster Manual Merfolk Wavebender, Medium, CR 6).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Merfolk Wavebender (Breaker)", "diam": 25.0, "size": "M", "height": 24.0, "color": (92, 146, 158)}
TAGS = {"category": "monster", "race": "merfolk", "creature_type": "elemental", "role": "caster",
        "weapons": ["water magic"], "gear": ["coral crown", "pearl necklace", "shell top", "armlets"], "armor": "none",
        "features": ["fish tail", "scales", "fin ears", "forearm fins", "fluke", "long hair", "breaking wave", "waterspout"],
        "pose": "reared on a coiled tail, one hand raising a wave, the other thrust out over a waterspout"}
INFO = {}


def build():
    return rustmodel.build("merfolk_wavebender_breaker", INFO)  # dnd-models/src/models/merfolk_wavebender_breaker.rs


def measure_height(m):
    """Top of the head above the base top (crown, hand and wave excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/merfolk_wavebender_breaker.py",
#  "items": [
#   {"id": "detail:merfolk_wavebender_breaker", "name": "Merfolk Wavebender (Breaker)", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/merfolk_wavebender_breaker.jpg", "hp": 97, "armor_class": 14, "challenge": 6.0, "stat_block": "Merfolk Wavebender (Monster Manual 2024)", "engraved": "HP 97",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["cold"],
#     "environment": ["coast", "water"],
#     "features": ["breaking wave", "fin ears", "fish tail", "fluke", "forearm fins", "long hair", "scales", "waterspout"],
#     "gear": ["armlets", "coral crown", "pearl necklace", "shell top"],
#     "pose": ["reared on a coiled tail, one hand raising a wave, the other thrust out over a waterspout"],
#     "race": ["merfolk"],
#     "resistance": ["cold"],
#     "role": ["caster"],
#     "weapons": ["water magic"]}}
#  ]}
# ///
