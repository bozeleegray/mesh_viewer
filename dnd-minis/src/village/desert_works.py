"""Desert Oasis Town (#272): Pottery Workshop (#287, `desert_pottery`, 2x2), Dye Pits (#288,
`desert_dye_pits`, 3x2) and Camel Stable (#290, `desert_camel_corral`, 3x2).

Built on the shared desert kit (dnd-models/src/kits/desert.rs, #466, #480) and the rounded adobe shell of
desert_civic.py: `_adobe` (rounded-corner mud-brick shell with coursing and a floor slab), `_door`
(pointed arch with a raised frame band), `_roof_lid` (flat walkable roof lid with a parapet, rain
spouts and the groove for the `rring_lip` locating lip on the wall top) and `_vigas` (palm-trunk beam
ends). Each roofed building is a base piece (plate, walls, interior, yard) and a roof lid that prints
flat on its underside; the groove ceiling has a 45-degree peak, so no lid needs supports.

Module-local pieces:
  _board        plank drying board (grooved on resin)
  _kiln         domed mud-brick kiln: coursed drum, ellipsoid dome with spy holes and a flue collar,
                a pointed firing mouth with a raised frame and coals inside
  _cloth        length of dyed cloth hanging from a line to the ground, pooled at its foot, with
                vertical folds and proud resist-dyed bands
  _bundle       tied fodder bundle lying on its side
  _bale         straw bale with twine grooves (resin)

Units mm, Z up, front = -Y."""
from manifold3d import Manifold

from detailkit import config, rustmodel
from village.vkit import D, box


def _bale(x0, x1, y0, y1, z, h):
    """Straw bale with two twine grooves round it (resin) and a slightly eased top edge."""
    b = Manifold.batch_hull([box(x0, x1, y0, y1, z - 0.1, z + h - 0.5), box(x0 + 0.4, x1 - 0.4, y0 + 0.4, y1 - 0.4, z + h - 0.01, z + h)])
    if config.FDM:
        return b
    cuts = []
    for t in (0.3, 0.7):
        x = x0 + (x1 - x0) * t
        cuts.append(box(x - 0.2, x + 0.2, y0 - 1, y1 + 1, z + 0.5, z + h + 1) - box(x - 1, x + 1, y0 + 0.3, y1 - 0.3, z, z + h - 0.3))
    return D(b, cuts)


def desert_pottery():
    """Pottery Workshop (2x2). Pieces: base (plate, workshop walls and fittings, kiln, yard), roof.
    An ostrich runs about the yard with its head stuck in a jar, the potter on its back pulls at the handles, and one of
    its chicks has put on a bowl."""
    return rustmodel.pieces("desert_pottery")


desert_pottery.open_view = (("roof",),)
desert_pottery.open_el = 80.0


def desert_dye_pits():
    """Dye Pits (3x2). Pieces: base (plate, pit platform, drying lines, shed walls and fittings), roof.
    The dyer dyes sheep whole: one soaks in a pit, one hangs over a line to dry, one hides on the roof, and the ram has
    butted the dyer into a pit."""
    return rustmodel.pieces("desert_dye_pits")


desert_dye_pits.open_view = (("roof",),)
desert_dye_pits.open_el = 80.0


def desert_camel_corral():
    """Camel Stable (3x2). Pieces: base (plate, stable walls and fittings, awning, corral, trough,
    fodder), roof. A camel lies in the corral and eats its driver's turban; he pulls at the other end, and the calf has
    his left slipper."""
    return rustmodel.pieces("desert_camel_corral")


desert_camel_corral.open_view = (("roof",),)
desert_camel_corral.open_el = 80.0


DESERT_WORKS = {
    "desert_pottery": ("Pottery Workshop", (2, 2), desert_pottery),
    "desert_dye_pits": ("Dye Pits", (3, 2), desert_dye_pits),
    "desert_camel_corral": ("Camel Stable", (3, 2), desert_camel_corral),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/desert_works.py",
#  "items": [
#   {"id": "village:desert_camel_corral", "name": "Camel Stable", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "desert_camel_corral",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}},
#   {"id": "village:desert_dye_pits", "name": "Dye Pits", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "desert_dye_pits",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}},
#   {"id": "village:desert_pottery", "name": "Pottery Workshop", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "desert_pottery",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}}
#  ]}
# ///
