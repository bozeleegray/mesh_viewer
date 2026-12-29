"""Jungle Temple City (#120), batch 7: Overgrown Lost Temple (#139), Colossal Stone Head (#140).

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def stone_colossus():
    """Colossal Stone Head (#140), 1x1, one piece of solid scenery: a carved head tilted back and to one side, sunk
    to the chin in heaped soil with a clear soil line, cracked, mossy and overgrown, with offering bowls on a low
    stone ledge before the chin. Detail pass (#2450): a monkey on the ledge has its arm up the statue's nostril and wears
    the third bowl as a cap; a macaw sits where a plume has broken off; an agouti eats the fruit out of the bowl."""
    return rustmodel.pieces("jungle_stone_head")


def lost_temple():
    """Overgrown Lost Temple (#139), 3x3. Pieces: base (plate, stepped platform with a stair, vaulted sanctuary with a
    corbelled door; the right half of the roof has fallen in, its blocks lie on the floor and the terrace; cracked idol
    at the back, trapped treasure niche with a pressure slab, a strangler fig grown through the broken back-right corner,
    its roots over the walls and the doorway), roof (the surviving left half of the vault, broken off in steps)."""
    return rustmodel.pieces("jungle_lost_temple")


lost_temple.open_view = (("roof",),)
lost_temple.open_el = 62.0


JUNGLE_RUINS = {"jungle_lost_temple": ("Overgrown Lost Temple", (3, 3), lost_temple),
                "jungle_stone_head": ("Colossal Stone Head", (1, 1), stone_colossus)}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jungle_ruins.py",
#  "items": [
#   {"id": "village:jungle_lost_temple", "name": "Overgrown Lost Temple", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "lost_temple",
#    "tags": {
#     "environment": ["jungle", "temple", "urban"],
#     "set": ["jungle"]}},
#   {"id": "village:jungle_stone_head", "name": "Colossal Stone Head", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "stone_colossus",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}}
#  ]}
# ///
