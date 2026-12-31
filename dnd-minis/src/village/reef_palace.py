"""Sunken Reef Town (#1561), batch 2: palace, treasury and temple, on the kit `kits::reef_growth` in dnd-models/.

  reef_pearl_vault  Pearl Vault (#1567, 2x2): a treasury in a giant clam on its folded shell; the upper shell, whose teeth lock into the edge of the
                      lower one, lifts off.

  reef_sea_palace   Sea Ruler's Palace (#1565, 4x4): domed throne room between columns and fans of coral, with four towers under spiral
                      shells. Dome and towers are separate pieces. The ruler on the clam-shell throne is a crab under a crown.

  reef_tide_temple  Temple of the Tides (#1566, 3x3): columns that rise as waves round an altar of spinning water, under a domed roof
                      that lifts off.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def vault():
    """Pearl Vault (#1567), 2x2. Pieces: vault, shell."""
    return rustmodel.pieces("reef_pearl_vault")


def sea_palace():
    """Sea Ruler's Palace (#1565), 4x4. Pieces: palace, dome, tower_a, tower_b, tower_c, tower_d."""
    return rustmodel.pieces("reef_sea_palace")


def tide_temple():
    """Temple of the Tides (#1566), 3x3. Pieces: temple, dome."""
    return rustmodel.pieces("reef_tide_temple")


vault.open_view = (("shell",),)
sea_palace.open_view = (("dome",),)
sea_palace.open_el = 60.0
tide_temple.open_view = (("dome",),)


REEF_PALACE = {
    "reef_pearl_vault": ("Pearl Vault", (2, 2), vault),
    "reef_sea_palace": ("Sea Ruler's Palace", (4, 4), sea_palace),
    "reef_tide_temple": ("Temple of the Tides", (3, 3), tide_temple),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/reef_palace.py",
#  "items": [
#   {"id": "village:reef_pearl_vault", "name": "Pearl Vault", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "vault",
#    "tags": {
#     "environment": ["plane-of-water", "water"],
#     "set": ["underwater"]}},
#   {"id": "village:reef_sea_palace", "name": "Sea Ruler's Palace", "kind": "building", "grid_w": 4, "grid_h": 4, "function": "sea_palace",
#    "tags": {
#     "environment": ["plane-of-water", "water"],
#     "set": ["underwater"]}},
#   {"id": "village:reef_tide_temple", "name": "Temple of the Tides", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "tide_temple",
#    "tags": {
#     "environment": ["plane-of-water", "temple", "water"],
#     "set": ["underwater"]}}
#  ]}
# ///
