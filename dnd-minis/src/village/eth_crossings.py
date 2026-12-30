"""Ethereal Mist Village (#1496), batch 6: crossings.

  eth_mist_bridge   Mist Bridge (#1513, 3x1): two flights of stone steps whose upper courses break up toward a span of mist
               16 mm above the table; star-topped newel posts, railings of stone and of twisted mist, 20 mm of deck between
               them. A socket in each landing (kits::village_join) takes the clip that joins it to the next bridge.

  eth_sky_dock      Astral Dock (#1514, 3x2): a stone deck on nine crystal stalks, 27 mm clear above the ground, with a stair along
               its rear edge and posts with star lanterns; a skiff with a crescent prow and a sail of mist lifts out of its cradle.

  eth_portal        Veil Gate (#1515, 2x1): a freestanding pointed arch 37 mm high in the clear, steps in front and behind, marks on
               both faces, a broken shoulder; the swirling veil is an insert that slides in from behind.

The geometry is in dnd-models/src/models/. Builders return {piece_name: Manifold} in assembled position and are
registered in buildings.BUILDINGS."""
from detailkit import rustmodel


def mist_bridge():
    """Mist Bridge (#1513), 3x1. Pieces: bridge, clip."""
    return rustmodel.pieces("eth_mist_bridge")


def sky_dock():
    """Astral Dock (#1514), 3x2. Pieces: pier, skiff."""
    return rustmodel.pieces("eth_sky_dock")


sky_dock.open_view = (("skiff",),)


def portal():
    """Veil Gate (#1515), 2x1. Pieces: gate, veil."""
    return rustmodel.pieces("eth_portal")


portal.open_view = (("veil",),)


ETH_CROSSINGS = {
    "eth_mist_bridge": ("Mist Bridge", (3, 1), mist_bridge),
    "eth_sky_dock": ("Astral Dock", (3, 2), sky_dock),
    "eth_portal": ("Veil Gate", (2, 1), portal),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/eth_crossings.py",
#  "items": [
#   {"id": "village:eth_mist_bridge", "name": "Mist Bridge", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "mist_bridge",
#    "tags": {
#     "environment": ["astral-plane", "ethereal-plane"],
#     "set": ["ethereal"]}},
#   {"id": "village:eth_portal", "name": "Veil Gate", "kind": "building", "grid_w": 2, "grid_h": 1, "function": "portal",
#    "tags": {
#     "environment": ["astral-plane", "ethereal-plane"],
#     "set": ["ethereal"]}},
#   {"id": "village:eth_sky_dock", "name": "Astral Dock", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "sky_dock",
#    "tags": {
#     "environment": ["astral-plane", "ethereal-plane"],
#     "set": ["ethereal"]}}
#  ]}
# ///
