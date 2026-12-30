"""Ethereal Mist Village (#1496), batch 7: outskirts.

  eth_drifting_isle   Drifting Isle (#1516, 2x2): a crag of rock with a level top, 37.5 mm above the table, on a flared column of mist;
                      a bent tree and a wayside shrine stand in the rear corners, clear of a 50 mm base.

  eth_phase_ruin      Phase-Spider Ruin (#1517, 2x2): the same roofless cottage twice, moved by 3.9 mm along both axes, once in
                      stone and once as an echo of mist; webs across the gap, eggs, a wrapped traveler, room for a 50 mm base.

The geometry is in dnd-models/src/models/. Builders return {piece_name: Manifold} in assembled position and are
registered in buildings.BUILDINGS."""
from detailkit import rustmodel


def drifting_isle():
    """Drifting Isle (#1516), 2x2. One piece."""
    return rustmodel.pieces("eth_drifting_isle")


def phase_ruin():
    """Phase-Spider Ruin (#1517), 2x2. One piece."""
    return rustmodel.pieces("eth_phase_ruin")


phase_ruin.open_view = ((),)                # nothing lifts off: two high views into the ruin


ETH_OUTSKIRTS = {
    "eth_drifting_isle": ("Drifting Isle", (2, 2), drifting_isle),
    "eth_phase_ruin": ("Phase-Spider Ruin", (2, 2), phase_ruin),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/eth_outskirts.py",
#  "items": [
#   {"id": "village:eth_drifting_isle", "name": "Drifting Isle", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "drifting_isle",
#    "tags": {
#     "environment": ["astral-plane", "ethereal-plane"],
#     "set": ["ethereal"]}},
#   {"id": "village:eth_phase_ruin", "name": "Phase-Spider Ruin", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "phase_ruin",
#    "tags": {
#     "environment": ["astral-plane", "ethereal-plane", "ruins"],
#     "set": ["ethereal"]}}
#  ]}
# ///
