"""Bone Naga, Large, 50 mm base (#1107): the skeleton of a great naga, raised to go on guarding a serpent
temple that has long since fallen in, rearing over its last intruder with its jaws gaping.

Body: one chain of 83 vertebrae along a resampled spline (`body_path`): the tail tip, one and a half
turns of coil lying on the floor, and a reared S-curve neck. Each vertebra has a waisted body, wing-like
transverse processes and a raked neural spine, and carries a pair of ribs (`rib_curve`): half-hoops that
come round to the floor on the coil, so the ribs stand on their tips, close to a narrow basket on the reared
part and open out flat behind the head into a skeletal cobra's hood, webbed with dried, torn skin. More
scraps of hide hang between a few ribs of the coil. A seamless core runs through the whole column, so the
skeleton is one body.

Skull (`skull`): a long-snouted serpent skull with hooded brow ridges running back into a crown of spurs,
deep orbits with a point of light in each, nostrils, cheek arches, long hinged jaws dropped wide open,
hooked fangs and rows of small back-curved teeth. A corroded collar with a broken chain hangs on the neck: the
binding that made the naga a servant.

Base (flagstone): inside the coil, the relic it guards: an urn with a serpent on the lid, on a stepped round dais
with a skull and burnt-down candles. Outside it, a broken stele carved with a coiled serpent, two more candle
stubs and the skull of the last intruder.

No SRD stat block; size and type (Large undead) from the published monster listings, see the README entry.

Conventions: millimetres, Z up, the naga faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Bone Naga", "diam": 50.0, "size": "L", "height": 38.0, "color": (206, 196, 168)}
TAGS = {"category": "monster", "race": "naga", "creature_type": "undead", "role": "guardian",
        "weapons": ["bite", "spells"], "gear": ["binding collar", "chain", "stele", "candles"], "armor": "none",
        "features": ["bones", "serpent body", "ribs", "skeletal hood", "fangs", "coils"], "pose": "rearing from its coils, jaws open"}
INFO = {}


def build():
    return rustmodel.build("bone_naga", INFO)  # dnd-models/src/models/bone_naga.rs


def measure_height(m):
    """Top of the skull above the base top (spurs excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bone_naga.py",
#  "items": [
#   {"id": "detail:bone_naga", "name": "Bone Naga", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 38.0, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["ruins", "temple", "tomb"],
#     "features": ["bones", "coils", "fangs", "ribs", "serpent body", "skeletal hood"],
#     "gear": ["binding collar", "candles", "chain", "stele"],
#     "pose": ["rearing from its coils, jaws open"],
#     "race": ["naga"],
#     "role": ["guardian"],
#     "weapons": ["bite", "spells"]}}
#  ]}
# ///
