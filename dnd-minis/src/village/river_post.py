"""River Trading Post (#1518), batch 1: the wharf, on the set kit `kits::river` in dnd-models/.

  river_wharf   Wharf Segments (#1521, 3x1): straight, stair and outer corner, one square each, on log cribs filled with
                stone; the river runs along +X in front of them. The deck lies 16 mm high, as on the Stone Quay and the
                Wooden Dock. Dog-bone clips (kits::village_join) in the deck join the modules in any order.

The geometry is in dnd-models/src/models/. Builders return {piece_name: Manifold} in assembled position and are
registered in buildings.BUILDINGS."""
from detailkit import rustmodel


def wharf():
    """Wharf Segments (#1521), 3x1. Pieces: straight, stair, corner, clip, clip_2 (the same clip in the second joint)."""
    return rustmodel.pieces("river_wharf")


RIVER_POST = {
    "river_wharf": ("Wharf Segments", (3, 1), wharf),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/river_post.py",
#  "items": [
#   {"id": "village:river_wharf", "name": "Wharf Segments", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "wharf",
#    "tags": {
#     "environment": ["grassland", "water"],
#     "set": ["river"]}}
#  ]}
# ///
