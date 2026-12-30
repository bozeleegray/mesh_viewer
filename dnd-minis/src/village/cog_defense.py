"""Clockwork Artificer Town (#1603), batch 7: gate and scrapyard, on the kits `kits::cog`, `kits::cog_house` and `kits::cog_works` in
dnd-models/.

  cog_gate                  Cog Gate (#1622, 3x1): round toothed door that rolls aside on a rack, tower with winch and
                            counterweight, joints for capital_curtain_wall.
  cog_scrapyard             Scrapyard (#1623, 2x2): heaps of gears, plates and pipes, a crushed automaton with one lit eye, a nest
                            of wire, a crane that turns on a pin.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def gate():
    """Cog Gate (#1622), 3x1. Pieces: gate, door, tower, roof."""
    return rustmodel.pieces("cog_gate")


gate.open_view = (("roof",), ("roof", "tower"))


def scrapyard():
    """Scrapyard (#1623), 2x2. Pieces: yard, crane."""
    return rustmodel.pieces("cog_scrapyard")


COG_DEFENSE = {
    "cog_gate": ("Cog Gate", (3, 1), gate),
    "cog_scrapyard": ("Scrapyard", (2, 2), scrapyard),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/cog_defense.py",
#  "items": [
#   {"id": "village:cog_gate", "name": "Cog Gate", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "gate",
#    "tags": {
#     "environment": ["laboratory", "urban"],
#     "set": ["clockwork"]}},
#   {"id": "village:cog_scrapyard", "name": "Scrapyard", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "scrapyard",
#    "tags": {
#     "environment": ["laboratory", "urban"],
#     "set": ["clockwork"]}}
#  ]}
# ///
