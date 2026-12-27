"""Royal Capital (#209): Cathedral (`capital_cathedral`, #213).

A Gothic cathedral built in modules, 4x6 squares (101.6 x 152.4 mm). Front (west) = -Y. Five prints:

    west_front - the west module (plate y -76.2..-47): two 26 mm square ashlar towers 112 mm tall
                 (hollow, open at the top for the spires) with string courses, lancets with
                 tracery mullions, paired louvred belfry openings, a corbelled top cornice and four
                 corner pinnacles each; between them the facade screen (8 mm thick) with the
                 central portal (a 12 x 31 mm doorway through the screen into the nave under a
                 three-order pointed arch with colonnettes, a lintel and a carved tympanum: a
                 mandorla with a cross between two roundels, all under a steep gablet), a blind
                 arcade gallery, a 18 mm rose window (twelve spokes, an inner ring and a hub,
                 pierced through), and the west gable with an oculus and a cross finial. Each tower
                 has a blind side portal of the same design with a closed plank door. Behind the
                 screen, the first bay of the nave (flagstone floor) between the tower walls.
    nave       - the nave module (plate y -47..76.2): a six-bay nave 40 mm wide, 72 mm tall, with
                 pointed arcades into two lean-to aisles (lead roofs with roll seams at 45 degrees),
                 clerestory lancets, ashlar faces and vaulting shafts inside; five stepped buttress
                 piers with pinnacles on each side, each carrying a flying buttress (a 45-degree
                 strut) over the aisle roof to the clerestory wall; a round apse with five tall
                 lancets and four radial buttresses. Inside: flagstones, 26 pews either side of a
                 central aisle, a pulpit on a column, and a three-step sanctuary with the altar
                 (mensa, cross, two candlesticks).
    nave_roof  - the removable steep (50-degree) slate roof over the nave and the first bay, a
                 half-cone apse roof with stepped slate courses, and a small octagonal fleche on the
                 ridge; a locating lip and a half-ring plug drop inside the walls. The roof spans
                 both modules, so it also locks them in line.
    spire_l,   - removable octagonal spires (stepped slate courses, 45-degree base chamfer, a ball
    spire_r      and a cross) with square plugs into the tower tops.

Frame: x across, y along the nave (west -Y), z up, mm; everything stays inside 101.6 x 152.4 mm."""
from detailkit import rustmodel


def cathedral():
    """Cathedral (#213), 4x6. See the module docstring."""
    return rustmodel.pieces("capital_cathedral")


cathedral.open_view = (("nave_roof", "spire_l", "spire_r"), ("west_front", "nave_roof", "spire_l", "spire_r"))
cathedral.open_el = 60.0

CAPITAL_CATHEDRAL = {"capital_cathedral": ("Cathedral", (4, 6), cathedral)}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/capital_cathedral.py",
#  "items": [
#   {"id": "village:capital_cathedral", "name": "Cathedral", "kind": "building", "grid_w": 4, "grid_h": 6, "preview": "dnd-minis/previews/village/capital_cathedral.jpg", "function": "cathedral",
#    "tags": {
#     "environment": ["temple", "urban"],
#     "set": ["capital"]}}
#  ]}
# ///
