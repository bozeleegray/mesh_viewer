"""Kappa, Small, 25 mm base: the river imp of Japanese folklore in the crouch of a sumo wrestler on a boulder in its
stream, one webbed palm planted on the rock, a bitten cucumber in the other fist, daring the next traveller to a bout.

Detail pass: sculpted from scratch, no longer the human kit with a ball for a shell.
- Shell: a turtle's carapace (`_shell`): five vertebral and eight costal scutes with growth rings and a keel, a flared
  rim of marginal scutes, waterweed caught under its lower edge; a plated plastron on the belly.
- Head: a broad hooked beak, parted, with a tongue; heavy-lidded eyes with slit pupils; on the crown the sara, the
  dish whose water is its strength, brim-full; a ragged fringe of wet hair round it.
- Limbs: frog's thighs, knobbly knees and elbows, webbed and clawed hands and feet (`_paw`, `_fist`), warty skin.

Base: a boulder in a stream whose ripples part round it (`_River`); a cucumber floating by, an ayu trout breaking the
surface, reeds, and on the bank a basket of cucumbers left by villagers to keep their children safe.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Kappa", "diam": 25.0, "size": "S", "height": 15.0, "color": (96, 128, 96)}
TAGS = {"category": "monster", "race": "kappa", "creature_type": "monstrosity", "role": "trickster",
        "weapons": ["claws", "beak"], "gear": ["cucumber"], "armor": "none",
        "features": ["turtle shell", "beak", "head dish", "webbed hands", "webbed feet", "river", "cucumber basket"],
        "pose": "sumo crouch on a boulder, a palm planted"}
INFO = {}


def build():
    return rustmodel.build("kappa", INFO)  # dnd-models/src/models/kappa.rs


def measure_height(m):
    """Lip of the head dish above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kappa.py",
#  "items": [
#   {"id": "detail:kappa", "name": "Kappa", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/kappa.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["water"],
#     "features": ["beak", "cucumber basket", "head dish", "river", "turtle shell", "webbed feet", "webbed hands"],
#     "gear": ["cucumber"],
#     "origin": ["japanese"],
#     "pose": ["sumo crouch on a boulder, a palm planted"],
#     "race": ["kappa"],
#     "role": ["trickster"],
#     "weapons": ["beak", "claws"]}}
#  ]}
# ///
