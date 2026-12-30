"""Sunken Reef Town (#1561), batch 6: beasts, on the kit `kits::reef_growth` in dnd-models/.

  reef_seahorse_stable  Sea-Horse Stable (#1577, 3x2): four stalls with coiled posts for tails round a free bay; the roof of shell
                        shingles lifts off.
  reef_arena            Shark Arena (#1578, 3x3): tiers of seats round a floor of sand, a beast gate whose grille lifts out, and the
                        box of the ruler under sea fans.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def seahorse_stable():
    """Sea-Horse Stable (#1577), 3x2. Pieces: stable, roof."""
    return rustmodel.pieces("reef_seahorse_stable")


seahorse_stable.open_view = (("roof",),)


def arena():
    """Shark Arena (#1578), 3x3. Pieces: arena, grille."""
    return rustmodel.pieces("reef_arena")


arena.open_view = (("grille",),)


REEF_BEASTS = {
    "reef_seahorse_stable": ("Sea-Horse Stable", (3, 2), seahorse_stable),
    "reef_arena": ("Shark Arena", (3, 3), arena),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/reef_beasts.py",
#  "items": [
#   {"id": "village:reef_arena", "name": "Shark Arena", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "arena",
#    "tags": {
#     "environment": ["plane-of-water", "water"],
#     "set": ["underwater"]}},
#   {"id": "village:reef_seahorse_stable", "name": "Sea-Horse Stable", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "seahorse_stable",
#    "tags": {
#     "environment": ["plane-of-water", "water"],
#     "set": ["underwater"]}}
#  ]}
# ///
