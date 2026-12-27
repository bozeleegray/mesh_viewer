"""Ubagabi, Small, 25 mm base: the old woman's fire of Japanese (Kawachi) folklore, the ghost of an old woman who stole
lamp oil from the Hiraoka shrine, who now flies at night as a fireball with her wrinkled face in the flames. A
fireball with an old woman's anguished face flares up from beside the shrine's stone lantern on a twisting trail of
flame, the oil jar she stole tipped over on the worn shrine steps, a villager fleeing from it.

Built directly as one signed-distance field in the 25 mm frame: two worn shrine steps (rounded, weathered slabs
with dished treads, chipped nosings and slab joints) carrying an offering box (saisen-bako) and the tipped oil jar,
and a stone lantern (toro) with a firebox and roof. The fireball is drawn back into a flickering comet's plume ringed
with broad-rooted, fast-tapering tongues of flame that swirl round it as they stream back; it rises on a twisting
flame trail (a flickering core wrapped in three spiralling strands, licks peeling off it and flames licking up where
it meets the flagstones). The old woman's face: an anguished brow with omega-shaped forehead furrows and frown
lines, eyes squeezed shut in sunken sockets with bags and crow's feet, deep nasolabial folds and cheek wrinkles,
sagging jowls, a hooked nose, a lipped mouth wrenched wide open and a dropped chin; wisps of hair stream back into
the flames. A frightened villager (about 7 mm tall, in scale with the lantern) runs off towards the front, arms
flung up, looking back over his shoulder, his paper lantern dropped behind him.

FDM: the field grows by 0.2 mm before the base clip; the face's wrinkles, eye sockets and mouth are cut after the
growth so they survive it.

Base (flagstone): a shrine precinct.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Ubagabi", "diam": 25.0, "size": "S", "height": 14.0, "color": (210, 120, 60)}
TAGS = {"category": "monster", "race": "ubagabi", "creature_type": "undead", "role": "fire ghost",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["fireball", "old woman's face", "flame trail", "shrine lantern", "shrine steps", "offering box",
                     "stolen oil", "fleeing villager", "dropped paper lantern"],
        "pose": "flaring up beside a stone lantern"}
INFO = {}


def build():
    return rustmodel.build("ubagabi", INFO)  # dnd-models/src/models/ubagabi.rs


def measure_height(m):
    """Top of the fireball's flames above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ubagabi.py",
#  "items": [
#   {"id": "detail:ubagabi", "name": "Ubagabi", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 14.0, "preview": "dnd-minis/previews/detail/ubagabi.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["temple"],
#     "features": ["dropped paper lantern", "fireball", "flame trail", "fleeing villager", "offering box", "old woman's face", "shrine lantern", "shrine steps", "stolen oil"],
#     "origin": ["japanese"],
#     "pose": ["flaring up beside a stone lantern"],
#     "race": ["ubagabi"],
#     "role": ["fire ghost"]}}
#  ]}
# ///
