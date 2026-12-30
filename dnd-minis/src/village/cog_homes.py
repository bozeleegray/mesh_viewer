"""Clockwork Artificer Town (#1603), batch 1: homes, on the set kit `kits::cog` in dnd-models/.

  cog_tinker_house   Tinker's House (#1604, 2x2): a small brick house covered in home-made machines. A treadle at the door drives
                     five gears up the front to the chimney and the weathercock; a hen that has taken to him nests on the lift-off
                     copper roof, and inside the tinker builds the two of them clockwork chicks.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def tinker_house():
    """Tinker's House (#1604), 2x2. Pieces: house, roof."""
    return rustmodel.pieces("cog_tinker_house")


tinker_house.open_view = (("roof",),)


COG_HOMES = {
    "cog_tinker_house": ("Tinker's House", (2, 2), tinker_house),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/cog_homes.py",
#  "items": [
#   {"id": "village:cog_tinker_house", "name": "Tinker's House", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "tinker_house",
#    "tags": {
#     "environment": ["laboratory", "urban"],
#     "set": ["clockwork"]}}
#  ]}
# ///
