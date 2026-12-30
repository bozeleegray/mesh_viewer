"""Feywild Court (#1582), batch 2: the two courts and the dance, on the set kit `kits::fey` in dnd-models/.

  fey_summer_hall    Hall of the Summer Queen (#1586, 3x3): a round hall of pointed arches between eight stems with giant blossoms;
                     lift-off dome of petals, honey lamps, room for a 50 mm base, a throne grown from a rose with a fox on it.
  fey_winter_throne  Winter King's Throne (#1587, 3x2): an open court under a vault of bare branches; a throne of ice and antler,
                     a frost star in the floor, three frozen petitioners and a snowman.
  fey_revel_ring     Revel Ring (#1588, 3x3): toadstools of four sizes round a worn dance floor, a stump with a harp and drums,
                     worn-out shoes and the skeleton of a guest who danced too long.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def summer_hall():
    """Hall of the Summer Queen (#1586), 3x3. Pieces: hall, dome."""
    return rustmodel.pieces("fey_summer_hall")


summer_hall.open_view = (("dome",),)


def winter_throne():
    """Winter King's Throne (#1587), 3x2. Piece: court."""
    return rustmodel.pieces("fey_winter_throne")


def revel_ring():
    """Revel Ring (#1588), 3x3. Piece: ring."""
    return rustmodel.pieces("fey_revel_ring")


FEY_COURT = {
    "fey_summer_hall": ("Hall of the Summer Queen", (3, 3), summer_hall),
    "fey_winter_throne": ("Winter King's Throne", (3, 2), winter_throne),
    "fey_revel_ring": ("Revel Ring", (3, 3), revel_ring),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/fey_court.py",
#  "items": [
#   {"id": "village:fey_revel_ring", "name": "Revel Ring", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "revel_ring",
#    "tags": {
#     "environment": ["feywild"],
#     "set": ["feywild"]}},
#   {"id": "village:fey_summer_hall", "name": "Hall of the Summer Queen", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "summer_hall",
#    "tags": {
#     "environment": ["feywild"],
#     "set": ["feywild"]}},
#   {"id": "village:fey_winter_throne", "name": "Winter King's Throne", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "winter_throne",
#    "tags": {
#     "environment": ["feywild"],
#     "set": ["feywild"]}}
#  ]}
# ///
