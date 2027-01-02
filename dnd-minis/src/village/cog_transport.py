"""Clockwork Artificer Town (#1603), batch 6: transport, on the kits `kits::cog`, `kits::cog_house` and `kits::cog_works` in
dnd-models/.

  cog_airship_dock          Airship Dock (#1619, 3x3): deck on brick piers and girders, cargo lift, ticket booth, mooring mast that
                            carries the airship by its keel.
  cog_tram_station          Tram Station (#1620, 3x2): platform with benches, clock and signal, canopy of iron and glass, a car on
                            the rails.
  cog_raised_rail           Raised Rail (#1621, 3x1): straight module of the viaduct for the tram, two arches 38 high, ladder and
                            lamp; a joint takes two clips.
  cog_raised_rail_curve     Raised Rail, Curve (#1621, 3x3): quarter turn of the viaduct, radius 63.5; joins the straight module on
                            both ends.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def airship_dock():
    """Airship Dock (#1619), 3x3. Pieces: base, deck, airship."""
    return rustmodel.pieces("cog_airship_dock")


airship_dock.open_view = (("airship",), ("airship", "deck"))


def tram_station():
    """Tram Station (#1620), 3x2. Pieces: station, canopy, tram.

    Detail pass (#2861): the tram is late, because a giant snail crawls along the rails in front of it. Of the passenger on the
    bench only the skeleton is left; it still looks at its pocket watch, and a pigeon broods in a nest on its skull. A mouse
    with a bag has changed to the snail and waves from its shell."""
    return rustmodel.pieces("cog_tram_station")


tram_station.open_view = (("canopy",), ("canopy", "tram"))


def raised_rail():
    """Raised Rail (#1621), 3x1. Pieces: straight, clip."""
    return rustmodel.pieces("cog_raised_rail")


def raised_rail_curve():
    """Raised Rail, Curve (#1621), 3x3. Piece: curve."""
    return rustmodel.pieces("cog_raised_rail_curve")


COG_TRANSPORT = {
    "cog_airship_dock": ("Airship Dock", (3, 3), airship_dock),
    "cog_tram_station": ("Tram Station", (3, 2), tram_station),
    "cog_raised_rail": ("Raised Rail", (3, 1), raised_rail),
    "cog_raised_rail_curve": ("Raised Rail, Curve", (3, 3), raised_rail_curve),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/cog_transport.py",
#  "items": [
#   {"id": "village:cog_airship_dock", "name": "Airship Dock", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "airship_dock",
#    "tags": {
#     "environment": ["laboratory", "urban"],
#     "set": ["clockwork"]}},
#   {"id": "village:cog_raised_rail", "name": "Raised Rail", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "raised_rail",
#    "tags": {
#     "environment": ["laboratory", "urban"],
#     "set": ["clockwork"]}},
#   {"id": "village:cog_raised_rail_curve", "name": "Raised Rail, Curve", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "raised_rail_curve",
#    "tags": {
#     "environment": ["laboratory", "urban"],
#     "set": ["clockwork"]}},
#   {"id": "village:cog_tram_station", "name": "Tram Station", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "tram_station",
#    "tags": {
#     "environment": ["laboratory", "urban"],
#     "set": ["clockwork"]}}
#  ]}
# ///
