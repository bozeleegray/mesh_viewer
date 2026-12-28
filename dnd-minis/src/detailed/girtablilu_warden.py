"""Girtablilu Warden, Large, 50 mm base: the scorpion-man of Mesopotamian myth, who with his mate guards
the gate of Mount Mashu, where the sun goes in and out; in the Epic of Gilgamesh their glance is death. On the
Babylonian boundary stones he is an archer. Here he mounts the threshold of the gate at full draw, the sting
arched over his cap, with the last man who would not turn back lying under him.

Detail pass (modelled from scratch; it was the townsfolk body on a ball-jointed scorpion with a plain box behind it):
- Scorpion: one swept body (`Plated`) of lapped, granular tergites with three keels over a pleated side membrane;
  legs of keeled podomeres that radiate, the front pair up on the rocks; a square-sectioned keeled tail with
  membrane rings, a pear-shaped vesicle and a hooked sting.
- Archer: a muscled torso turned side-on to the shot, the string drawn to the cheek; a recurved composite bow
  with bound limbs; a quiver on a baldric; armlets, rosette wristlets, and a belt over a kilt of tufted fleece.
- Head: joined brows, wide lidded eyes, hooked nose, a square-cut beard in tiers of ringlets, hair rolled at the
  nape, earrings, and the tall cap of divinity with four pairs of bull's horns.
- Base (rocky): threshold rocks, a boundary stone with the star, moon and sun over lines of cuneiform, a
  bronze-banded cedar gatepost, and the skeleton of an intruder with his shield and an arrow standing in it.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Girtablilu Warden", "diam": 50.0, "size": "L", "height": 30.0, "color": (150, 118, 80)}
TAGS = {"category": "monster", "race": "scorpion-man", "creature_type": "monstrosity", "role": "guardian",
        "weapons": ["bow", "sting"], "gear": ["horned cap", "belt", "arm bands", "quiver", "boundary stone"], "armor": "none",
        "features": ["scorpion body", "beard", "sting", "horned cap", "segmented tail", "fleece kilt"],
        "pose": "mounting a rock at full draw, tail arched to strike"}
INFO = {}


def build():
    return rustmodel.build("girtablilu_warden", INFO)  # dnd-models/src/models/girtablilu_warden.rs


def measure_height(m):
    """Crown of the head above the base top (cap excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/girtablilu_warden.py",
#  "items": [
#   {"id": "detail:girtablilu_warden", "name": "Girtablilu Warden", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/girtablilu_warden.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["desert", "mountain"],
#     "features": ["beard", "fleece kilt", "horned cap", "scorpion body", "segmented tail", "sting"],
#     "gear": ["arm bands", "belt", "boundary stone", "horned cap", "quiver"],
#     "origin": ["mesopotamian"],
#     "pose": ["mounting a rock at full draw, tail arched to strike"],
#     "race": ["scorpion-man"],
#     "role": ["guardian"],
#     "weapons": ["bow", "sting"]}}
#  ]}
# ///
