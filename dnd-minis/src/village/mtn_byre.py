"""Mountain Stone Town Goat Byre (#179, set #167): a dry-stone byre built into a hillside.
Builder returns {piece_name: Manifold} in assembled position and is registered in buildings.BUILDINGS."""
from detailkit import rustmodel


def goat_byre():
    """Dry-stone goat byre dug into a hillside. The rocky slope rises 11 mm from front to back; the
    side walls stand on a stepped foundation (3 mm risers, 3.2 mm proud) that climbs with it, and the back wall is half buried.
    The gable front has a man-height plank door (open) and a low arched goat door beside it under a
    carved lintel (a stable-style half door: lower leaf shut, upper leaf open inward), with an outside
    hay rack on the west wall and a stone water trough. The slope is gravelled, with a turf bank along
    the buried back wall and a goat among the rocks. Inside: a cobbled floor, a hay rack with a
    manger along the back wall, a wattle-hurdle pen partition with a plank gate, a goat in the pen,
    a milking stool and pail. The east gable has a plank hay-loft hatch. Two pieces: byre (with the hillside) and a removable
    45-degree slate roof with dry-stone gables and ridge stones."""
    return rustmodel.pieces("mtn_goat_byre")


goat_byre.open_view = (("roof",),)

MTN_BYRE = {
    "mtn_goat_byre": ("Goat Byre", (2, 2), goat_byre),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_byre.py",
#  "items": [
#   {"id": "village:mtn_goat_byre", "name": "Goat Byre", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/mtn_goat_byre.jpg", "function": "goat_byre",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///
