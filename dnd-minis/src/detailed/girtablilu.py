"""Girtablilu (Scorpion-man), Large, 50 mm base: the scorpion-man of Mesopotamian myth, guardian of the
mountain gate of the sun. In the Epic of Gilgamesh the scorpion-men keep the gate of Mount Mashu, where the sun
goes in and out; on seals and boundary stones they are bearded archers with a scorpion's tail. Here the
guardian has climbed the rocks before its gate and draws on whoever is coming up the road, the sting poised
over its horned cap.

Detail pass (modelled from scratch; it was tube legs, a bare bow and a blank box for a gate):
- Torso: a muscular archer turned side-on to his target, a full draw with the elbow high; crossed straps with a
  rosette, a quiver with a tassel, arm rings, rosette wristlets, a studded belt and a two-tiered fringed kilt.
- Head: joined brows, large rimmed eyes, a curled moustache and a long squared beard of ringlet rows and
  waves; long hair ending in curls; earrings; the cap of divinity with three pairs of bull's horns.
- Scorpion: seven overlapping back plates with beaded keels over a soft belly, a keeled, five-segment tail
  with a granular bulb and a hooked sting, two big toothed pincers, and eight jointed, keeled, clawed legs.
- Base: a terraced crag; the broken pier of the gate in coursed brick with a stepped battlement and a
  recessed niche; the sun god's disc (a four-pointed star and wavy rays) propped among the rocks behind; the skull,
  broken spear and shield of an earlier traveller.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Girtablilu", "diam": 50.0, "size": "L", "height": 30.0, "color": (150, 118, 80)}
TAGS = {"category": "monster", "race": "scorpion-man", "creature_type": "monstrosity", "role": "guardian",
        "weapons": ["bow", "sting", "pincers"], "gear": ["horned cap", "belt", "arm bands", "quiver"], "armor": "none",
        "features": ["scorpion body", "beard", "sting", "horned cap", "segmented tail", "eight legs", "pincers",
                     "ruined gate", "sun disc"],
        "pose": "drawing a bow from a crag, tail arched to strike"}
INFO = {}


def build():
    return rustmodel.build("girtablilu", INFO)  # dnd-models/src/models/girtablilu.rs


def measure_height(m):
    """Crown of the head above the base top (cap and horns excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/girtablilu.py",
#  "items": [
#   {"id": "detail:girtablilu", "name": "Girtablilu", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/girtablilu.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["desert", "mountain"],
#     "features": ["beard", "eight legs", "horned cap", "pincers", "ruined gate", "scorpion body", "segmented tail", "sting", "sun disc"],
#     "gear": ["arm bands", "belt", "horned cap", "quiver"],
#     "origin": ["mesopotamian"],
#     "pose": ["drawing a bow from a crag, tail arched to strike"],
#     "race": ["scorpion-man"],
#     "role": ["guardian"],
#     "weapons": ["bow", "pincers", "sting"]}}
#  ]}
# ///
