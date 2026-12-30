"""Clockwork Artificer Town (#1603), batch 2: public buildings, on the kits `kits::cog` and `kits::cog_house` in dnd-models/.

  cog_clock_hall     Great Clock Hall (#1607, 3x3): council chamber on the ground floor, on its roof the clock tower with two dials
                     26.8 across; walkways run past the great wheels behind them.
  cog_academy        Artificers' Academy (#1608, 3x2): lecture room with tiered benches, laboratory with three test stands, the
                     founder in stone with a gear for a halo, skylights in the lift-off roof.
  cog_orrery         Orrery Observatory (#1609, 2x2): the orrery on its star floor, above it the telescope on a geared mount below a
                     slotted copper dome.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def clock_hall():
    """Great Clock Hall (#1607), 3x3. Pieces: hall, roof, tower, spire."""
    return rustmodel.pieces("cog_clock_hall")


clock_hall.open_view = (("spire",), ("spire", "tower", "roof"))


def academy():
    """Artificers' Academy (#1608), 3x2. Pieces: school, roof."""
    return rustmodel.pieces("cog_academy")


academy.open_view = (("roof",),)


def orrery():
    """Orrery Observatory (#1609), 2x2. Pieces: house, gallery, dome."""
    return rustmodel.pieces("cog_orrery")


orrery.open_view = (("dome",), ("dome", "gallery"))


COG_CIVIC = {
    "cog_clock_hall": ("Great Clock Hall", (3, 3), clock_hall),
    "cog_academy": ("Artificers' Academy", (3, 2), academy),
    "cog_orrery": ("Orrery Observatory", (2, 2), orrery),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/cog_civic.py",
#  "items": [
#   {"id": "village:cog_academy", "name": "Artificers' Academy", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "academy",
#    "tags": {
#     "environment": ["laboratory", "urban"],
#     "set": ["clockwork"]}},
#   {"id": "village:cog_clock_hall", "name": "Great Clock Hall", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "clock_hall",
#    "tags": {
#     "environment": ["laboratory", "urban"],
#     "set": ["clockwork"]}},
#   {"id": "village:cog_orrery", "name": "Orrery Observatory", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "orrery",
#    "tags": {
#     "environment": ["laboratory", "urban"],
#     "set": ["clockwork"]}}
#  ]}
# ///
