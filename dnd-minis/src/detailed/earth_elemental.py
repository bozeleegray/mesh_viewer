"""Earth Elemental (new monster, #661), Large, 50 mm base. A hulking giant of living rock surging
up out of the ground: the body rises from the waist out of a heaving mound of broken earth and
boulders, hunched forward with massive shoulders. Every part is built of cragged boulders laid in
strata, joined by deep crevices. A small head sits low between the shoulders under a slab brow,
with gem eyes in deep sockets and a cracked slit mouth. The right arm is raised high, the fist a
great clenched boulder; the left arm hammers down, its fist driven into the ground, which cracks
and throws up shards round it. Clusters of hexagonal crystals grow from the shoulders and the back.
Base: rocky with rubble and the broken ground. Engraved HP 126 (SRD 5.1 Earth Elemental).

Detail pass: the arms are a few large, angular slabs (`slab`: rounded boxes with cragged faces, each
twisted on its axis, with a thinner plate split off one face) stopping short of the joints, and
smaller set-back joint stones leave clear clefts at the shoulder, elbow and wrist; a deeper slab brow
and a slab jaw thrust forward, with bigger faceted gem eyes; strata partings traced round the trunk
where the boulders meet; a stronger impact: a bowl sunk into the ground round the planted fist, a
taller rim of tilted clods and larger shards thrown further out."""
from detailkit.bases import base_dims
from detailkit import rustmodel

META = {"name": "Earth Elemental", "diam": 50.0, "size": "L", "height": 44.0, "color": (150, 138, 122)}
TAGS = {"category": "monster", "race": "earth elemental", "creature_type": "elemental", "role": "brute",
        "weapons": ["fists"], "gear": [], "armor": "none",
        "features": ["rock body", "crystals", "gem eyes", "no legs"], "pose": "smashing"}


def build():
    return rustmodel.build("earth_elemental")  # dnd-models/src/models/earth_elemental.rs


def measure_height(m):
    return float(m.bounding_box()[5] - base_dims(META["diam"])[1])


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/earth_elemental.py",
#  "items": [
#   {"id": "detail:earth_elemental", "name": "Earth Elemental", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.0, "preview": "dnd-minis/previews/detail/earth_elemental.jpg", "hp": 126, "armor_class": 17, "challenge": 5.0, "stat_block": "Earth Elemental (SRD 5.1)", "engraved": "HP 126",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["bludgeoning"],
#     "environment": ["laboratory", "plane-of-earth", "underdark"],
#     "features": ["crystals", "gem eyes", "no legs", "rock body"],
#     "immunity": ["poison"],
#     "pose": ["smashing"],
#     "race": ["earth elemental"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["brute"],
#     "vulnerability": ["thunder"],
#     "weapons": ["fists"]}}
#  ]}
# ///
