"""Merfolk Wavebender, Medium, 25 mm base: a merfolk sea-mage risen out of the swell on her own tail, drawing one long
ribbon of water out of the sea. It climbs past her lowered left palm, sweeps round behind her shoulders and breaks over
her raised right hand in a crest of foam claws.

Body: an analytic torso (elliptical sections along height) running into a scaled tail (`_scaled_tube`: overlapping
scales in arc length and angle round a curved axis) that dives into the swell and lifts a rayed fluke behind her right
side. She wears a bodice of the same scales with a scalloped neckline, a belt of pearls with a shell clasp, a
necklace, and a crown of branching coral. Fins: ears, forearms, hips. Head, hands and hair cap from the Rusalka's kit.

Base: open sea with ripple rings round everything that breaks the surface, a reef rock with coral, a starfish and a
scallop, and a leaping fish.

No SRD stat block, so the base is engraved with the name only. The sculpt is original.

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side; z = 0 is the base top until the end of `build`.
"""
from detailkit import rustmodel

META = {"name": "Merfolk Wavebender", "diam": 25.0, "size": "M", "height": 26.0, "color": (70, 138, 150)}
TAGS = {"category": "monster", "race": "merfolk", "creature_type": "elemental", "role": "caster",
        "weapons": ["water ribbon"], "gear": ["coral crown", "pearl belt", "shell necklace", "scale bodice"], "armor": "none",
        "features": ["fish tail", "fluke", "fin ears", "forearm fins", "scales", "long hair", "water magic"],
        "pose": "risen from the swell, sweeping a ribbon of water round her and over her raised hand"}
INFO = {}


def build():
    return rustmodel.build("merfolk_wavebender", INFO)  # dnd-models/src/models/merfolk_wavebender.rs


def measure_height(m):
    """Top of the skull above the base top (crown and water excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/merfolk_wavebender.py",
#  "items": [
#   {"id": "detail:merfolk_wavebender", "name": "Merfolk Wavebender", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/merfolk_wavebender.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "environment": ["coast", "water"],
#     "features": ["fin ears", "fish tail", "fluke", "forearm fins", "long hair", "scales", "water magic"],
#     "gear": ["coral crown", "pearl belt", "scale bodice", "shell necklace"],
#     "pose": ["risen from the swell, sweeping a ribbon of water round her and over her raised hand"],
#     "race": ["merfolk"],
#     "role": ["caster"],
#     "weapons": ["water ribbon"]}}
#  ]}
# ///
