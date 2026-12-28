"""Konaki-jiji, Small, 25 mm base: the old man who cries like a baby, from the folklore of Tokushima. A creature with the
body of an infant and the wrinkled face of an old man lies crying by a mountain path; whoever picks it up finds it growing
heavier and heavier, until it is a boulder that crushes them.

Second detail pass, sculpted from scratch. The first figure sat small and alone in the middle of its base; this one shows
the moment the trap closes:
- Konaki-jiji: astride the back of the traveller who took pity on it, one fat arm locked round his throat and the other
  fist in his topknot. A huge bald head with knitted brows, squeezed-shut eyes streaming tears, a bulbous nose, jowls, long
  lobes and a straggling beard bawls over the man's head. It wears a bib (mostly hidden by its arms), tied in a bow at the back.
- The weight: from the feet up it is turning to stone; cracked blocks of rock climb its legs and back to the belly.
- The traveller: driven down on one knee and one hand, jaw clenched, the free hand clutching at the air. Short kimono
  with a sash, tight leggings, wrapped gaiters, straw sandals and a knotted headband.
- Base: a mountain path burst into tilted slabs under the load, with his staff snapped in two, his sedge hat, his gourd
  and his cloth bundle where they fell.
In FDM the fingers and locks are fewer and thicker, and the finest wrinkles, plaiting and cracks are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, both face -Y, x > 0 is their left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Konaki-jiji", "diam": 25.0, "size": "S", "height": 19.2, "color": (206, 170, 150)}
TAGS = {"category": "monster", "race": "konaki-jiji", "creature_type": "fey", "role": "trickster",
        "weapons": [], "gear": ["bib", "furoshiki bundle", "sedge hat", "gourd", "broken staff"], "armor": "none",
        "features": ["infant body", "old man's face", "crying", "grows heavy", "turning to stone", "baby fat creases",
                     "sagging jowls", "crushed traveller"],
        "pose": "clinging to the back of a traveller, wailing, crushing him to his knees as it turns to stone"}
INFO = {}


def build():
    return rustmodel.build("konaki_jiji", INFO)  # dnd-models/src/models/konaki_jiji.rs


def measure_height(m):
    """Crown of Konaki-jiji's bald head above the base top (its tuft excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/konaki_jiji.py",
#  "items": [
#   {"id": "detail:konaki_jiji", "name": "Konaki-jiji", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 19.2, "preview": "dnd-minis/previews/detail/konaki_jiji.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["mountain"],
#     "features": ["baby fat creases", "crushed traveller", "crying", "grows heavy", "infant body", "old man's face", "sagging jowls", "turning to stone"],
#     "gear": ["bib", "broken staff", "furoshiki bundle", "gourd", "sedge hat"],
#     "origin": ["japanese"],
#     "pose": ["clinging to the back of a traveller, wailing, crushing him to his knees as it turns to stone"],
#     "race": ["konaki-jiji"],
#     "role": ["trickster"]}}
#  ]}
# ///
