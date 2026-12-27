"""Royal Capital (#209): shared kit for the capital pieces.

  ashlar_face       dressed-limestone ashlar on one flat face (vkit.stone_texture with tight joints
                    and long, regular blocks), placed with mtn_gatehouse.face_xf.
  round_ashlar      ashlar course and joint grooves (0.25 mm) cut round a cylindrical tower.
  conical_roof      removable slate cone for a round tower: 45-degree eave underside, slate courses,
                    a lead finial with a ball and spike, and a locating plug that drops into the
                    tower's open top.
  round_parapet     crenellated ring parapet for a round tower top.
  walk_socket       half dog-bone socket in a wall-walk top at a segment end; two sockets of abutting
                    pieces take one `dogbone` clip, which locks wall segments, wall towers and the
                    gatehouse together on the grid.
  dogbone           the separate clip itself.

Common heights: plate top ZG = 2.0, wall-walk top Z_WALK = 40.0. Units mm, Z up, front = -Y."""
from village.vkit import G
STONE = (184, 172, 152)
