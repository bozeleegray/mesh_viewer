"""Clockwork Artificer Town (#1603), batch 3: works, on the kits `kits::cog`, `kits::cog_house` and `kits::cog_works` in
dnd-models/.

  cog_foundry               Brass Foundry (#1610, 3x2): furnace outside against the right end with its two chimneys; in the hall a
                            crucible hangs tilted in its gantry and pours a gear; saw-tooth roof with lights.
  cog_automaton_works       Automaton Works (#1611, 3x2): clockwork soldiers in four stages on a belt, a trunk on the overhead
                            rail, a soldier at the winding machine.
  cog_alchemy_lab           Alchemist's Laboratory (#1612, 2x2): still with a coiled condenser, fume hood over a bench, shelves of
                            flasks, a scorched crater before the door, three odd chimneys.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def foundry():
    """Brass Foundry (#1610), 3x2. Pieces: works, roof."""
    return rustmodel.pieces("cog_foundry")


foundry.open_view = (("roof",),)


def automaton_works():
    """Automaton Works (#1611), 3x2. Pieces: works, roof."""
    return rustmodel.pieces("cog_automaton_works")


automaton_works.open_view = (("roof",),)


def alchemy_lab():
    """Alchemist's Laboratory (#1612), 2x2. Pieces: house, roof."""
    return rustmodel.pieces("cog_alchemy_lab")


alchemy_lab.open_view = (("roof",),)


COG_INDUSTRY = {
    "cog_foundry": ("Brass Foundry", (3, 2), foundry),
    "cog_automaton_works": ("Automaton Works", (3, 2), automaton_works),
    "cog_alchemy_lab": ("Alchemist's Laboratory", (2, 2), alchemy_lab),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/cog_industry.py",
#  "items": [
#   {"id": "village:cog_alchemy_lab", "name": "Alchemist's Laboratory", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "alchemy_lab",
#    "tags": {
#     "environment": ["laboratory", "urban"],
#     "set": ["clockwork"]}},
#   {"id": "village:cog_automaton_works", "name": "Automaton Works", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "automaton_works",
#    "tags": {
#     "environment": ["laboratory", "urban"],
#     "set": ["clockwork"]}},
#   {"id": "village:cog_foundry", "name": "Brass Foundry", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "foundry",
#    "tags": {
#     "environment": ["laboratory", "urban"],
#     "set": ["clockwork"]}}
#  ]}
# ///
