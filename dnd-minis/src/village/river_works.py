"""River Trading Post (#1518), batch 6: works, on the set kit `kits::river` in dnd-models/.

  river_sawmill  River Sawmill (#1535, 3x2): saw floor on a log crib with a water wheel as a separate piece, a sash saw, a
                 half-cut log on its carriage and a log ramp out of the river; room for a 25 mm base beyond the log.
  river_crane  Treadwheel Crane (#1536, 2x2): wharf on a log crib with a walking wheel that takes a 25 mm base, and a
               jib that turns as a separate piece, with a pig in its cargo net.
  river_fish_weir  Fish Weir (#1537, 2x2): woven fences in a V across the side channel with a trap basket at the point, a
               plank walk out to it, a drying hut of wattle whose thatched roof lifts off, and a heron with a fish too wide for it; a bear sits
               in front of the trap and gets the fish, the fisherman looks into an empty basket (#2841).

The geometry is in dnd-models/src/models/. Builders return {piece_name: Manifold} in assembled position and are
registered in buildings.BUILDINGS."""
from detailkit import rustmodel


def crane():
    """Treadwheel Crane (#1536), 2x2. Pieces: crane (with river and wharf), jib."""
    return rustmodel.pieces("river_crane")


def sawmill():
    """River Sawmill (#1535), 3x2. Pieces: mill (with river and ramp), wheel, roof."""
    return rustmodel.pieces("river_sawmill")


def fish_weir():
    """Fish Weir (#1537), 2x2. Pieces: weir (with river, bank and hut), roof."""
    return rustmodel.pieces("river_fish_weir")


RIVER_WORKS = {
    "river_sawmill": ("River Sawmill", (3, 2), sawmill),
    "river_crane": ("Treadwheel Crane", (2, 2), crane),
    "river_fish_weir": ("Fish Weir", (2, 2), fish_weir),
}

crane.open_view = (("jib",),)
sawmill.open_view = (("roof",), ("roof", "wheel"))
fish_weir.open_view = (("roof",),)


# /// mesh_viewer
# {"path": "dnd-minis/src/village/river_works.py",
#  "items": [
#   {"id": "village:river_crane", "name": "Treadwheel Crane", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "crane",
#    "tags": {
#     "environment": ["grassland", "water"],
#     "set": ["river"]}},
#   {"id": "village:river_fish_weir", "name": "Fish Weir", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "fish_weir",
#    "tags": {
#     "environment": ["grassland", "water"],
#     "set": ["river"]}},
#   {"id": "village:river_sawmill", "name": "River Sawmill", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "sawmill",
#    "tags": {
#     "environment": ["grassland", "water"],
#     "set": ["river"]}}
#  ]}
# ///
