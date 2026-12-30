"""Island Fortress (#1540), batch 7: dungeon and outlying post, on the set kits `kits::isle`, `kits::isle_yard` and `kits::isle_life`
in dnd-models/.

  isle_tidal_dungeon  Tidal Dungeon (#1559, 3x2): four cells with barred doors on a flooded corridor, water stairs, weed at head height; the
                      gate of the sluice slides in its slot beside a winch. The guard room above lifts off with its floor.
  isle_sea_stack      Outlying Sea Stack (#1560, 1x1): rock pillar undercut by the waves, iron rungs in a cleft, a stone hut and room for a
                      25 mm base on top, nests on ledges. The gull on the roof wears the sentry's hat.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def tidal_dungeon():
    """Tidal Dungeon (#1559), 3x2. Pieces: cells, gate, guardroom."""
    return rustmodel.pieces("isle_tidal_dungeon")


def sea_stack():
    """Outlying Sea Stack (#1560), 1x1. Piece: stack."""
    return rustmodel.pieces("isle_sea_stack")


tidal_dungeon.open_view = (("guardroom",),)
tidal_dungeon.open_el = 60.0


ISLE_DEPTHS = {
    "isle_tidal_dungeon": ("Tidal Dungeon", (3, 2), tidal_dungeon),
    "isle_sea_stack": ("Outlying Sea Stack", (1, 1), sea_stack),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/isle_depths.py",
#  "items": [
#   {"id": "village:isle_sea_stack", "name": "Outlying Sea Stack", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "sea_stack",
#    "tags": {
#     "environment": ["coast", "water"],
#     "set": ["island"]}},
#   {"id": "village:isle_tidal_dungeon", "name": "Tidal Dungeon", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "tidal_dungeon",
#    "tags": {
#     "environment": ["coast", "water"],
#     "set": ["island"]}}
#  ]}
# ///
