"""Royal Capital (#209): Triumphal Arch (`capital_city_arch`, #226).

A monumental city arch, 3x1 squares, one print. The road runs along Y through the central arch
(front = -Y). Dressed limestone throughout:

    - a 27 mm wide, 39.5 mm tall central arch and two 9 x 21.5 mm side arches, each with a proud
      voussoir ring, keystone and impost blocks; transverse ribs under the central vault;
    - four engaged columns on each face (on pedestals, fluted shafts on resin, flared capitals
      with abaci) carrying an entablature: architrave, frieze with triglyph blocks and a cornice
      with a 45-degree bed mould;
    - relief panels (original designs) over the side arches on both faces: a trophy (round shield
      with a boss over two crossed spears and a crested helm) and a laurel wreath with ribbon ends
      round a five-point star; the royal crest (capital_kit.crest) on the central keystone;
    - an attic storey with a moulded tablet on each face carrying an incised inscription
      (front "PAX ET GLORIA", back "REX ET POPVLVS"), framed by pilaster blocks;
    - a flat, paved roof 74 x 22 mm (the attic stands out over the cornice) with low corner plinths, so figures (25 mm bases) can stand
      on it;
    - a flagstone plate with a cobbled road through the central arch.

Frame: x across the road, y along it; everything stays inside 76.2 x 25.4 mm.
"""
from detailkit import rustmodel


def city_arch():
    return rustmodel.pieces("capital_city_arch")


CAPITAL_ARCH = {
    "capital_city_arch": ("Triumphal Arch", (3, 1), city_arch),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/capital_arch.py",
#  "items": [
#   {"id": "village:capital_city_arch", "name": "Triumphal Arch", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/capital_city_arch.jpg", "function": "city_arch",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}}
#  ]}
# ///
