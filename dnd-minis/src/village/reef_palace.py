"""Sunken Reef Town (#1561), batch 2: palace and treasury, on the kit `kits::reef_growth` in dnd-models/.

  reef_pearl_vault  Pearl Vault (#1567, 2x2): a treasury in a giant clam on its folded shell; the upper shell, whose teeth lock into the edge of the
                      lower one, lifts off.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def vault():
    """Pearl Vault (#1567), 2x2. Pieces: vault, shell."""
    return rustmodel.pieces("reef_pearl_vault")


vault.open_view = (("shell",),)


REEF_PALACE = {
    "reef_pearl_vault": ("Pearl Vault", (2, 2), vault),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/reef_palace.py",
#  "items": [
#   {"id": "village:reef_pearl_vault", "name": "Pearl Vault", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "vault",
#    "tags": {
#     "environment": ["plane-of-water", "water"],
#     "set": ["underwater"]}}
#  ]}
# ///
