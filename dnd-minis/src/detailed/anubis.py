"""Anubis, Medium, 25 mm base: the jackal-headed god of the dead of Egyptian myth, embalmer and guardian of
tombs, at work on a mummy. He bends over the lion bier for the Opening of the Mouth, the ritual adze at the
dead man's lips and a hand on his chest, and the rite is working: an arm has burst out of the wrappings and
taken the god by the forearm.

Detail pass: sculpted from scratch. He was a smooth mannequin in a statue's stride with a bare, round head.
- Body: a spine that bends (`Bend`), chest, belly, flanks, shoulder blades and a spine furrow; modelled arms,
  legs and jointed hands.
- Head: a long jackal's muzzle with a lip line, nostrils, whisker pits and eyes ringed with kohl, and tall
  cupped ears standing out of a striped three-part wig.
- Dress: a broad collar of bead rows, a pleated kilt with a sash and the bull's tail of a god, arm bands.
- Bier: two lions carry it, with maned heads, forelegs and hocked hind legs on drums, tails curled over the foot.
- Mummy: overlapping bandages, cross straps, a heart scarab, a sunken face with its mouth open.

Base (flagstone): the embalmer's hall. The four sons of Horus wait as canopic jars under the bier; behind
stand rolls of linen, an unguent jar and his own image, a jackal lying on a chest.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. Heights are above the floor; the figure
is lifted onto the base at the end. The mummy lies along x with its head at -x.
"""
from detailkit import rustmodel

META = {"name": "Anubis", "diam": 25.0, "size": "M", "height": 30.0, "color": (104, 100, 108)}
TAGS = {"category": "monster", "race": "anubis", "creature_type": "celestial", "role": "guardian of the dead",
        "weapons": ["ritual adze"], "gear": ["lion bier", "canopic jars", "kilt", "broad collar", "arm bands", "jackal shrine"], "armor": "none",
        "features": ["jackal head", "tall ears", "striped wig", "mummy", "black"],
        "pose": "bending over a mummy on a lion bier, adze at its lips, its hand gripping his forearm"}
INFO = {}


def build():
    return rustmodel.build("anubis", INFO)  # dnd-models/src/models/anubis.rs


def measure_height(m):
    """Top of the skull above the base top (ears excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/anubis.py",
#  "items": [
#   {"id": "detail:anubis", "name": "Anubis", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/anubis.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["temple", "tomb"],
#     "features": ["black", "jackal head", "mummy", "striped wig", "tall ears"],
#     "gear": ["arm bands", "broad collar", "canopic jars", "jackal shrine", "kilt", "lion bier"],
#     "origin": ["egyptian"],
#     "pose": ["bending over a mummy on a lion bier, adze at its lips, its hand gripping his forearm"],
#     "race": ["anubis"],
#     "role": ["guardian of the dead"],
#     "weapons": ["ritual adze"]}}
#  ]}
# ///
