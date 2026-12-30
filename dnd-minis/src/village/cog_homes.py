"""Clockwork Artificer Town (#1603), batch 1: homes, on the set kit `kits::cog` in dnd-models/.

  cog_tinker_house   Tinker's House (#1604, 2x2): a small brick house covered in home-made machines. A treadle at the door drives
                     five gears up the front to the chimney and the weathercock; a hen that has taken to him nests on the lift-off
                     copper roof, and inside the tinker builds the two of them clockwork chicks.
  cog_row_flats      Stacked Flats (#1605, 3x1): two homes on the ground, one above and the room of the winding gear round an open
                     shaft; stairs and pipes up the front, three different doors, the lift cage as a loose piece.
  cog_inventor_manor Inventor's Manor (#1606, 3x3): a clockwork doorman greets at the door of the house; a workshop wing with
                     something large under a sheet, and a round conservatory with a glass dome.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def tinker_house():
    """Tinker's House (#1604), 2x2. Pieces: house, roof."""
    return rustmodel.pieces("cog_tinker_house")


tinker_house.open_view = (("roof",),)


def row_flats():
    """Stacked Flats (#1605), 3x1. Pieces: ground, upper, roof, lift."""
    return rustmodel.pieces("cog_row_flats")


row_flats.open_view = (("roof",), ("roof", "upper"))


def inventor_manor():
    """Inventor's Manor (#1606), 3x3. Pieces: house, conservatory, workshop_roof, upper, roof."""
    return rustmodel.pieces("cog_inventor_manor")


inventor_manor.open_view = (("roof",), ("roof", "upper", "workshop_roof", "conservatory"))


COG_HOMES = {
    "cog_tinker_house": ("Tinker's House", (2, 2), tinker_house),
    "cog_row_flats": ("Stacked Flats", (3, 1), row_flats),
    "cog_inventor_manor": ("Inventor's Manor", (3, 3), inventor_manor),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/cog_homes.py",
#  "items": [
#   {"id": "village:cog_inventor_manor", "name": "Inventor's Manor", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "inventor_manor",
#    "tags": {
#     "environment": ["laboratory", "urban"],
#     "set": ["clockwork"]}},
#   {"id": "village:cog_row_flats", "name": "Stacked Flats", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "row_flats",
#    "tags": {
#     "environment": ["laboratory", "urban"],
#     "set": ["clockwork"]}},
#   {"id": "village:cog_tinker_house", "name": "Tinker's House", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "tinker_house",
#    "tags": {
#     "environment": ["laboratory", "urban"],
#     "set": ["clockwork"]}}
#  ]}
# ///
