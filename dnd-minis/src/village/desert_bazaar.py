"""Desert Oasis Town (#272): Bazaar Stall Row (#275, `desert_bazaar_stalls`, 3x1), Covered Bazaar
(#276, `desert_bazaar_arcade`, 3x2) and Caravanserai (#277, `desert_caravanserai`, 4x4).

Shared desert vocabulary (village/desert_kit.py):
rounded-corner mud-brick walls (smooth plaster with patches where it has fallen away to show the
coursed bricks), protruding palm-trunk beams, pointed arches with raised frames, lattice screens,
wind-rippled sand plates, flat walkable roof lids with crenellated parapets, and small domes.
The shared helpers live in village/desert_kit.py (#466).

Roof lids locate on a vertical-sided lip that runs round the top of the wall ring (inner face flush
with the inner wall face) and a matching groove with a 45-degree peaked roof in the lid underside, so
every lid prints flat on its underside without supports.

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def desert_bazaar_stalls():
    """Bazaar Stall Row (3x1). Pieces: three interchangeable stall segments (rugs, pots, spices), each on
    its own 1x1 sand plate with identical plain party walls so they butt together in any order (or repeat),
    and a flat roof lid for each."""
    return rustmodel.pieces("desert_bazaar_stalls")


desert_bazaar_stalls.open_view = (("roof_rugs", "roof_pots", "roof_spices"),)


def desert_bazaar_arcade():
    """Covered Bazaar (3x2). Pieces: base (sand plate, walls, arcades with six shops, paved street,
    entrances, goods) and roof (flat terraces with parapets and domes, pointed vault with light openings)."""
    return rustmodel.pieces("desert_bazaar_arcade")


desert_bazaar_arcade.open_view = (("roof",),)


def desert_caravanserai():
    """Caravanserai (4x4). Pieces: base (walls, corner towers, gate with pishtaq, rooms, courtyard with
    well) and four removable roof sections (front, back, left, right)."""
    return rustmodel.pieces("desert_caravanserai")


desert_caravanserai.open_view = (("roof_front", "roof_back", "roof_left", "roof_right"),)

DESERT_BAZAAR = {
    "desert_bazaar_stalls": ("Bazaar Stall Row", (3, 1), desert_bazaar_stalls),
    "desert_bazaar_arcade": ("Covered Bazaar", (3, 2), desert_bazaar_arcade),
    "desert_caravanserai": ("Caravanserai", (4, 4), desert_caravanserai),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/desert_bazaar.py",
#  "items": [
#   {"id": "village:desert_bazaar_arcade", "name": "Covered Bazaar", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/desert_bazaar_arcade.jpg", "function": "desert_bazaar_arcade",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}},
#   {"id": "village:desert_bazaar_stalls", "name": "Bazaar Stall Row", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/desert_bazaar_stalls.jpg", "function": "desert_bazaar_stalls",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}},
#   {"id": "village:desert_caravanserai", "name": "Caravanserai", "kind": "building", "grid_w": 4, "grid_h": 4, "preview": "dnd-minis/previews/village/desert_caravanserai.jpg", "function": "desert_caravanserai",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}}
#  ]}
# ///
