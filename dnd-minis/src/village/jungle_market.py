"""Jungle Temple City (#120), batch 4: Plaza Market (#130), Cacao House (#131), Featherworker's Workshop (#132).

  thatch_roof, kerb       palm-thatch hip roof on a rectangle of walls or beams, and the kerb that centers it. The roof
                          is hollow at its own pitch, so it prints upright without supports.
  cane_house              pole-and-cane walls on a jointed stone plinth, with a corbelled door and windows.
  feather, feather_shield, headdress, parrot, comal, pod      goods and furnishings.

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def market():
    """Plaza Market (#130), 3x2. Pieces: plaza (paving, three stalls, marker stone) and three thatch roofs."""
    return rustmodel.pieces("jungle_market")


market.open_view = (("roof_fruit", "roof_feathers", "roof_pottery"),)


def cacao_house():
    """Cacao House (#131), 2x2. Pieces: base (yard with drying racks, cane house) and the thatch roof."""
    return rustmodel.pieces("jungle_cacao_house")


cacao_house.open_view = (("roof",),)
cacao_house.open_el = 64.0


def feather_worker():
    """Featherworker's Workshop (#132), 2x2. Pieces: base (yard with aviary and headdress, workshop) and the roof."""
    return rustmodel.pieces("jungle_feather_worker")


feather_worker.open_view = (("roof",),)
feather_worker.open_el = 70.0


JUNGLE_MARKET = {
    "jungle_market": ("Plaza Market", (3, 2), market),
    "jungle_cacao_house": ("Cacao House", (2, 2), cacao_house),
    "jungle_feather_worker": ("Featherworker's Workshop", (2, 2), feather_worker),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jungle_market.py",
#  "items": [
#   {"id": "village:jungle_cacao_house", "name": "Cacao House", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "cacao_house",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}},
#   {"id": "village:jungle_feather_worker", "name": "Featherworker's Workshop", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "feather_worker",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}},
#   {"id": "village:jungle_market", "name": "Plaza Market", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "market",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}}
#  ]}
# ///
