"""Infernal Citadel (#229), batch 7, on the set kit (`kits::infernal` in dnd-models/): terrain outside the walls.

  hell_lava_bridge  Chain Bridge over Lava (#248, 3x1). `base`: lava tile with a stepped basalt abutment at each end;
                    `deck`: iron deck with grates between two horned pylons, hung on two chains. The deck is flat
                    underneath, drops over four pins and has 20.2 mm clear between the railings.
  hell_ash_hovels   Ash-Waste Hovels (#249, 2x2). `base`: two huts of slag, bone and scrap, ash drifts, hearth, bedding,
                    begging bowl and broken chains; `roof_scrap`, `roof_slag`: lift off, hollow at more than 45 degrees.
  hell_fire_pit     Lava Pool and Vents (#250, 2x2). One piece: crusted flow, a fire vent, a steam vent and two
                    clusters of basalt columns; the level top of the large one takes a 25 mm base. Detail pass (#2464):
                    an imp sells cold water to the hands in the lava. It takes a coin from one and pours for the other,
                    just past its fingers. A keg with ice and a salamander at its tap fill the small cluster.

`crust_tile` gives every lava tile the same edge: the crust plates along the edge repeat with each grid square and are
symmetric about its middle, so cracks and heights run on from tile to tile, whichever way the tiles are turned.

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def lava_bridge():
    """Chain Bridge over Lava (#248), 3x1. See the module docstring."""
    return rustmodel.pieces("hell_lava_bridge")


lava_bridge.open_view = (("deck",), ())


def fire_pit():
    """Lava Pool and Vents (#250), 2x2. See the module docstring."""
    return rustmodel.pieces("hell_fire_pit")


fire_pit.open_view = ((),)


def ash_hovels():
    """Ash-Waste Hovels (#249), 2x2. See the module docstring."""
    return rustmodel.pieces("hell_ash_hovels")


ash_hovels.open_view = (("roof_scrap", "roof_slag"), ())
ash_hovels.open_el = 62.0


HELL_TERRAIN = {
    "hell_lava_bridge": ("Chain Bridge over Lava", (3, 1), lava_bridge),
    "hell_ash_hovels": ("Ash-Waste Hovels", (2, 2), ash_hovels),
    "hell_fire_pit": ("Lava Pool and Vents", (2, 2), fire_pit),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/hell_terrain.py",
#  "items": [
#   {"id": "village:hell_ash_hovels", "name": "Ash-Waste Hovels", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "ash_hovels",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}},
#   {"id": "village:hell_fire_pit", "name": "Lava Pool and Vents", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "fire_pit",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}},
#   {"id": "village:hell_lava_bridge", "name": "Chain Bridge over Lava", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "lava_bridge",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}}
#  ]}
# ///
