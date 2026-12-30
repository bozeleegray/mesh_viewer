"""River Trading Post (#1518), batch 5: board and lodging, on the set kit `kits::river` in dnd-models/.

  river_inn  Boatmen's Inn (#1532, 3x2): log common room with bar, hearth and stair behind a porch on crib piers over the river;
             clapboarded upper floor with a guest's room and a dormitory, a ship's paddle as its sign, and a guest in the river.

The geometry is in dnd-models/src/models/. Builders return {piece_name: Manifold} in assembled position and are
registered in buildings.BUILDINGS."""
from detailkit import rustmodel


def inn():
    """Boatmen's Inn (#1532), 3x2. Pieces: ground (with river and porch), upper, roof."""
    return rustmodel.pieces("river_inn")


RIVER_LODGING = {
    "river_inn": ("Boatmen's Inn", (3, 2), inn),
}

inn.open_view = (("roof",), ("roof", "upper"))


# /// mesh_viewer
# {"path": "dnd-minis/src/village/river_lodging.py",
#  "items": [
#   {"id": "village:river_inn", "name": "Boatmen's Inn", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "inn",
#    "tags": {
#     "environment": ["grassland", "water"],
#     "set": ["river"]}}
#  ]}
# ///
