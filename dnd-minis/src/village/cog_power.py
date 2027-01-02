"""Clockwork Artificer Town (#1603), batch 4: power and water, on the kits `kits::cog`, `kits::cog_house` and `kits::cog_works` in
dnd-models/.

  cog_boiler_house          Boiler House (#1613, 2x2): lying boiler with two fire doors, manifold with valves and gauges, coal
                            bunker with a hatch to the street, tall iron stack.
  cog_lightning_tower       Lightning Tower (#1614, 2x2): mast with six copper rings and three bolts, a row of storage jars and a
                            switchboard below.
  cog_water_tower           Water Tower (#1615, 1x1): braced frame, tank with water and a level gauge, conical lid, pump, spout and
                            trough.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def boiler_house():
    """Boiler House (#1613), 2x2. Pieces: house, roof, stack."""
    return rustmodel.pieces("cog_boiler_house")


boiler_house.open_view = (("stack",), ("stack", "roof"))


def lightning_tower():
    """Lightning Tower (#1614), 2x2. Pieces: base, mast. Detail pass (#2864): a ewe on the keeper's stool licks at a storage jar,
    her wool on end; two lambs stick to her, a third is being pulled in at the door, and a crow on the mast sat below the bolt."""
    return rustmodel.pieces("cog_lightning_tower")


lightning_tower.open_view = (("mast",),)


def water_tower():
    """Water Tower (#1615), 1x1. Pieces: frame, tank, lid. Detail pass (#2851): a fish is stuck in the level gauge, a cat on the
    deck pats at it and a kitten begs on the pump; under the lid a catfish fills the tank and wears the collar of the last cat."""
    return rustmodel.pieces("cog_water_tower")


water_tower.open_view = (("lid",),)


COG_POWER = {
    "cog_boiler_house": ("Boiler House", (2, 2), boiler_house),
    "cog_lightning_tower": ("Lightning Tower", (2, 2), lightning_tower),
    "cog_water_tower": ("Water Tower", (1, 1), water_tower),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/cog_power.py",
#  "items": [
#   {"id": "village:cog_boiler_house", "name": "Boiler House", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "boiler_house",
#    "tags": {
#     "environment": ["laboratory", "urban"],
#     "set": ["clockwork"]}},
#   {"id": "village:cog_lightning_tower", "name": "Lightning Tower", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "lightning_tower",
#    "tags": {
#     "environment": ["laboratory", "urban"],
#     "set": ["clockwork"]}},
#   {"id": "village:cog_water_tower", "name": "Water Tower", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "water_tower",
#    "tags": {
#     "environment": ["laboratory", "urban"],
#     "set": ["clockwork"]}}
#  ]}
# ///
