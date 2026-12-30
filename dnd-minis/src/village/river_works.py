"""River Trading Post (#1518), batch 6: works, on the set kit `kits::river` in dnd-models/.

  river_crane  Treadwheel Crane (#1536, 2x2): wharf on a log crib with a walking wheel that takes a 25 mm base, and a
               jib that turns as a separate piece, with a pig in its cargo net.

The geometry is in dnd-models/src/models/. Builders return {piece_name: Manifold} in assembled position and are
registered in buildings.BUILDINGS."""
from detailkit import rustmodel


def crane():
    """Treadwheel Crane (#1536), 2x2. Pieces: crane (with river and wharf), jib."""
    return rustmodel.pieces("river_crane")


RIVER_WORKS = {
    "river_crane": ("Treadwheel Crane", (2, 2), crane),
}

crane.open_view = (("jib",),)


# /// mesh_viewer
# {"path": "dnd-minis/src/village/river_works.py",
#  "items": [
#   {"id": "village:river_crane", "name": "Treadwheel Crane", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "crane",
#    "tags": {
#     "environment": ["grassland", "water"],
#     "set": ["river"]}}
#  ]}
# ///
