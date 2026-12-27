"""Royal Capital (#209): Royal Palace Keep (`capital_palace`, #210).

The royal keep of the capital, 4x4 squares (101.6 x 101.6 mm). Front = -Y. Seven prints:

    base           - a flagstone plate carrying a chamfered podium and the ground storey: a 68 mm
                     square ashlar hall, open at the top, with four round corner towers on battered
                     feet with string courses and blind arched windows. A six-step grand stair with
                     sloping balustrades, newel posts and ball finials climbs to a round-arched
                     entrance with an eleven-piece voussoir ring and keystone, flanked by two
                     engaged columns; eight arched windows with sills pierce the walls; the royal
                     crest (heater shield with a tower and a diamond in relief, under a crown)
                     is carved proud above the door. Inside, the throne room: a flagstone floor,
                     a carpet runner, a three-step dais with a throne (pointed back, ball finial,
                     armrests) and six columns with flared capitals.
    upper          - the removable upper storey: an ashlar shell on a flagstone floor slab with a
                     locating lip (cut back round the towers), four tower segments with blind
                     windows and slits, eight arched windows with sills, a balcony door opening on
                     a balcony with a balustrade on a 45-degree corbel wedge, and two hanging
                     banners (rod, bracket pins, swallowtail plate with a tower emblem). Inside, the
                     royal apartment: a canopy bed and chest, a fireplace, a wardrobe, a writing desk
                     and chair, a round table with two chairs and a bordered rug.
    roof           - the removable hip roof: 45-degree eave flare and fascia, slate courses with
                     45-degree steps, a lead top with roll seams, four gabled dormers with mullioned
                     windows, and a central octagonal spire with a ball and a swallowtail flag.
                     A lip drops into the upper storey; the roof is cut back round the towers.
    tower_roof_fl, - four removable conical slate roofs (capital_kit.conical_roof) with finials that
    tower_roof_fr,   plug into the bores in the tops of the upper tower segments.
    tower_roof_bl,
    tower_roof_br

Frame: x across, y deep (front -Y), z up; everything stays inside 101.6 x 101.6 mm."""
from detailkit import rustmodel


def palace():
    return rustmodel.pieces("capital_palace")


palace.open_view = (("roof", "tower_roof_fl", "tower_roof_fr", "tower_roof_bl", "tower_roof_br"),
                    ("upper", "roof", "tower_roof_fl", "tower_roof_fr", "tower_roof_bl", "tower_roof_br"))
palace.open_el = 60.0

CAPITAL_PALACE = {"capital_palace": ("Royal Palace Keep", (4, 4), palace)}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/capital_palace.py",
#  "items": [
#   {"id": "village:capital_palace", "name": "Royal Palace Keep", "kind": "building", "grid_w": 4, "grid_h": 4, "preview": "dnd-minis/previews/village/capital_palace.jpg", "function": "palace",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}}
#  ]}
# ///
