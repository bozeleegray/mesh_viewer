"""Nure-onna, Medium, 25 mm base: the wet woman of Japanese folklore, a serpent with the head and arms of a woman who
haunts the shore, washing her long hair. She holds out a swaddled child to whoever comes by; the bundle turns to stone
in their arms, and while they are pinned under it she drinks their blood with her long tongue.

Detail pass 2 (modelled from scratch; she was a small figure with a face hidden by its tongue and hair like sausages):
- Pose: reared up out of her coils on a shore rock, leaning over the viewer. One hand holds out the bundle; the other
  draws a comb through a wet lock.
- Head: wide eyes with slit pupils, a smile too wide for the face, fangs, and a long forked tongue curling out.
- Hair: parted in the middle and soaked. Every strand is traced as it falls: it slides down the back, clings to the coils,
  runs over their edge and ends in a drip.
- Body: one tapering serpent with lapped scales, belly scutes and a ridge down the back, wound over the rock.
- Dress: a soaked white under-robe with crossed collars, a cord sash, dripping sleeves and a torn hem where the scales begin.
- Base: bedded rock in a swell, kelp, barnacles, a starfish, and the straw hat of the last fisherman who took the child.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. Built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Nure-onna", "diam": 25.0, "size": "M", "height": 24.0, "color": (90, 110, 100)}
TAGS = {"category": "monster", "race": "nure_onna", "creature_type": "monstrosity", "role": "shore serpent",
        "weapons": [], "gear": ["comb", "bundle", "wet robe"], "armor": "none",
        "features": ["serpent body", "woman's head and torso", "long wet hair", "long forked tongue", "fangs", "scale texture",
                     "belly scutes", "shore rock", "kelp", "straw hat"],
        "pose": "reared from her coils on a shore rock, holding out a swaddled bundle, combing her wet hair"}
INFO = {}


def build():
    return rustmodel.build("nure_onna", INFO)  # dnd-models/src/models/nure_onna.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nure_onna.py",
#  "items": [
#   {"id": "detail:nure_onna", "name": "Nure-onna", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/nure_onna.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["coast", "water"],
#     "features": ["belly scutes", "fangs", "kelp", "long forked tongue", "long wet hair", "scale texture", "serpent body", "shore rock", "straw hat", "woman's head and torso"],
#     "gear": ["bundle", "comb", "wet robe"],
#     "origin": ["japanese"],
#     "pose": ["reared from her coils on a shore rock, holding out a swaddled bundle, combing her wet hair"],
#     "race": ["nure_onna"],
#     "role": ["shore serpent"]}}
#  ]}
# ///
