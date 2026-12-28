"""Draft of a Rust model from a Python figure whose types are known from running it (`tracetypes.py`). Used by `port.py draft`.

Every expression has a type from the run, so points, numbers, lists, parts and grids need no guessing. KIT lists the shared
helpers that Rust has: add a line when you port one. A figure's own functions, classes derived from `Func` and state kept in
globals (`State`) are translated. What cannot be translated becomes a `todo!()` below a TODO comment with the Python code.

A parameter is written `name:TYPE=default`. TYPE: F number, I count, U seed, B, S, V point, M rotation, LV and LF slices of points and
numbers, f and mf field (read, changed), J joints, R random numbers, mo list of parts to add to, OF, OV optional, D3 function
of a point that returns one, Fl flow of a fur, P part, X as it comes. `cfg` stands for itself."""
import ast
import io
import re
import tokenize

import tracetypes
from tracetypes import join, spot

BASE = {"F": "f64", "I": "usize", "J1": "i32", "U": "u64", "B": "bool", "S": "&'static str", "V": "V3", "M": "M3", "G": "f64", "GB": "bool", "GV": "V3", "OP": "Op",
        "Field": "Field", "Local": "Local", "R": "Rng", "N2": "Noise2", "N3": "Noise3", "Pchip": "Pchip", "Solid": "Manifold", "J": "Joints", "P": "Box<dyn Prim>", "BP": "Box<dyn Prim>",
        "PO": "Pose", "?": "_", "N": "()", "OpList": "Vec<Op>", "D3": "&dyn Fn(V3) -> V3", "Fn": "&dyn Fn(V3) -> V3"}
COPY = {"F", "I", "J1", "U", "B", "S", "V", "M", "G", "GB", "GV", "Local", "N"}
A_ = "axis:V"
KIT = {  # (module, name): (path below crate::, parameters in the order of Rust); a third item: result type where it differs
    ("bandit_kit", "grip_ops"): ("kits::human::grip_ops", "cfg c:V axis:V out:V rh:F s:F=1.0 thumb_end:F=1.0 a1:F=245.0 nails:B=true"),
    ("bandit_kit", "head_ops"): ("kits::bandit::head_ops", "cfg J:J masked:B=false hair:hair=true jaw:F=1.0 age:F=0.0 ears:B=true", "P"),
    ("bandit_kit", "arm_ops"): ("kits::bandit::arm_ops", "J:J sx:F sleeve:F=1.15 bare_forearm:B=false"),
    ("bandit_kit", "leg_ops"): ("kits::bandit::leg_ops", "J:J sx:F trouser:F=1.06"),
    ("bandit_kit", "ear_ops"): ("kits::bandit::ear_ops", "cfg P:D3 R:M s:F sx:F"),
    ("bandit_kit", "open_hand_ops"): ("kits::figure::open_hand_ops", "cfg c:V fwd:V palm:V s:F=1.0 curl:F=0.35 spread:F=0.12"),
    ("biped", "grad"): ("kits::human::grad", "f:f p:V"),
    ("biped", "rope_ops"): ("kits::parts::rope", "pts:LV r:F"),
    ("biped", "strap"): ("kits::biped::strap", "cfg f:mf pts_n:X width:F thick:F k:F=0.08 closed:B=false rivets:I=0 rivet_r:F=0.28"),
    ("biped", "tube"): ("kits::biped::tube", "f:mf pts:LV r:radii k:F=0.08 op:cut=false"),
    ("biped", "boot_ops"): ("kits::figure::boot_ops", "ankle:V fwd:XY s:F=1.0 ground:F"),
    ("cultist", "fold_path"): ("kits::townsfolk::fold_path", "f:mf centres:LV dirs:LV r0:F r1:F k:F op:cut=true out:F=0.0 t_max:F=6.0 gap:F=1.6"),
    ("ferryman", "patch"): ("kits::townsfolk::patch", "cfg f:mf G:ref deg:F z:F w:F h:F turn:F k:F=0.05"),
    ("ferryman", "ragged"): ("kits::townsfolk::ragged", "cfg z0:F seed:U amp:F=0.5 n:F=9.0 tears:X=&[]"),
    ("ferryman", "frog_ops"): ("kits::townsfolk::frog_ops", "cfg L:ref eyes:I=2 warts:I=0 puff:F=0.0 seed:U=5"),
    ("ghoul", "_frame"): ("geom::basis", "z:V y:V"),
    ("bandit_kit", "torso_extra_ops"): ("kits::bandit::torso_extra_ops", "J:J"),
    ("arms", "first_hit"): ("kits::fur::first_hit", "f:f o:V d:V t_max:F=8.0"),
    ("arms", "halberd"): ("kits::arms::halberd", "cfg f:mf B:V ax:V blade_dir:V length:F rs:F"),
    ("arms", "rivet_grid"): ("kits::arms::rivet_grid", "f:mf pts_dirs:X r:F=0.17 t_max:F=8.0 sink:F=0.04"),
    ("arms", "longsword"): ("kits::arms::longsword", "cfg f:mf tip:V ax:V flat:V blade:F grip:F t:OF=None te:OF=None"),
    ("bandit_dagger", "hood_ops"): ("kits::bandit::hood_ops", "cfg J:J"),
    ("elf_wizard", "face_ops"): ("kits::elf::face_ops", "cfg J:J P:skip"),
    ("goblin_boss", "mail_pass"): ("kits::townsfolk::mail_pass", "f:mf inside:W seed:skip pitch:F=0.5 amp:F=0.075 band:F=0.35"),
    ("goblin_scimitar", "foot_ops"): ("kits::goblin::foot_ops", "cfg A:V fwd:V ground:F side:F heel_lift:F=0.0 s:F=1.0 shin:V=UP"),
    ("goblin_scimitar", "grip_hand_ops"): ("kits::goblin::grip_hand_ops", "cfg c:V axis:V out:V rh:F thumb_end:F=1.0 a1:F=250.0"),
    ("tailor", "band_panel"): ("kits::townsfolk::band_panel", "f:mf pts:LV w:F t:F k:F=0.08"),
    ("tailor", "shell_panel"): ("kits::townsfolk::shell_panel", "f:mf t:F region:C3 lo:V hi:V k:F=0.06 taper:C3=|_|1.0"),
    ("wizard_mentor", "moustache_ops"): ("kits::townsfolk::moustache_ops", "cfg J:J P:D3"),
    ("wizard_mentor", "old_face"): ("kits::townsfolk::old_face", "cfg J:J P:D3"),
    ("folk", "apron_ops"): ("kits::garb::apron_ops", "dress:ref x_half:F z_top:F z_bot:F front_y:F t:F=0.32 k:F=0.06", "OP"),
    ("folk", "arrow_ops"): ("kits::garb::arrow_ops", "cfg nock:V d:V length:F s:F=1.0 crude:B=true seed:U=0 head:B=true fletch:B=true"),
    ("folk", "quiver_ops"): ("kits::garb::quiver_ops", "cfg bottom:V top:V r:F=1.0 n_arrows:I=6 s:F=1.0 seed:U=0"),
    ("folk", "rabbit_ops"): ("kits::garb::rabbit_ops", "cfg tie:V down:V face:V s:F=1.0 seed:skip"),
    ("folk", "bare_foot_ops"): ("kits::human::bare_foot_ops", "cfg ankle:V fwd:V ground:F s:F=1.0 toe_spread:F=1.0"),
    ("folk", "cloth_noise"): ("kits::garb::cloth_noise", "f:mf J:skip seed:U amp:F=0.05 cell:F=1.4 keep_clear:Lclear=&[]"),
    ("folk", "tube_ops"): ("kits::townsfolk::tube_ops", "pts:LV r:radii k:F=0.05"),
    ("folk", "basket_ops"): ("kits::townsfolk::basket_ops", "cfg c:V axis:V side:V r_top:F r_bot:F height:F t:F=0.5 handle:B=true seed:skip"),
    ("folk", "mushroom_ops"): ("kits::townsfolk::mushroom_ops", "cfg base:V up:V s:F=1.0 cap:F=0.9 stem:F=1.0"),
    ("folk", "herb_bundle_ops"): ("kits::townsfolk::herb_bundle_ops", "cfg top:V down:V s:F=1.0 n:I=6 length:F=2.6 seed:U=0 spread:F=0.45 leaves:B=true"),
    ("folk", "hair_clumps"): ("kits::townsfolk::hair_clumps", "cfg P:D3 s:F rng:R n:I=46 whorl:V=v(0.35,0.7,2.2) fringe:B=true length:X=(1.3,2.1) r0:F=0.36 lift:F=0.25 cranium:X=(v(0.0,0.2,0.1),v(1.95,2.25,2.25))"),
    ("folk", "fur_region_pass"): ("kits::townsfolk::fur_region_pass", "f:mf caps:Lcaps flow:Fl seed:U cell:F=0.42 stretch:F=3.2 amp:F=0.12 band:F=0.6 quiet:Lcaps=&[]"),
    ("goblin", "texture"): ("kits::townsfolk::texture", "f:mf where:W amp:F cell:F seed:U stretch:V=v(1.0,1.0,1.0) band:F=0.35"),
    ("human", "solve_pose"): ("", "pose:X"),
    ("human", "torso_ops"): ("kits::pose::torso", "J:J belly:F=0.0 chest_mul:F=1.0"),
    ("human", "arm_ops"): ("kits::pose::arm", "J:J sx:F sleeve:F=1.15 bare_forearm:B=false"),
    ("human", "leg_ops"): ("kits::pose::leg", "J:J sx:F trouser:F=1.08"),
    ("human", "boot_ops"): ("kits::pose::boot_ops", "J:J sx:F cuff:B=true top:F=0.42 ground:F"),
    ("human", "head_ops"): ("kits::pose::head", "cfg J:J ears:B=true hair:hair=true jaw:F=1.0 masked:B=false", "P"),
    ("human", "fist_ops"): ("kits::pose::fist", "cfg c:V axis:V back:V s:F=1.0 rh:skip"),
    ("human", "open_hand_ops"): ("kits::pose::open_hand", "cfg c:V fwd:V palm:V s:F=1.0 spread:F=1.0"),
    ("human", "surface_ring"): ("kits::pose::surface_ring", "f:f center:V axis:V ref:V n:I=36 out:F=0.0 t_max:F=12.0 arc:arc=None"),
    ("human", "add_strap"): ("kits::pose::add_strap", "f:mf pts:LV center:V width:F thick:F closed:B=true k:F=0.12 max_gap:F=2.5"),
    ("human", "add_ring"): ("kits::pose::add_ring", "f:mf pts:LV r:F closed:B=true k:F=0.2"),
    ("human", "sleeve_folds"): ("kits::pose::sleeve_folds", "f:mf a:V b:V r:F n:I=3 s:F=1.0 side:V=UP"),
    ("human", "grip_wrap"): ("kits::pose::grip_wrap", "f:mf c:V axis:V length:F rh:F turns:F=4.0 s:F=1.0"),
    ("human", "two_bone"): ("kits::place::two_bone", "root:V target:V l1:F l2:F pole:V"),
    ("octopus", "finish"): ("kits::place::finish", "cfg f:own diam:F", "Result"),
    ("canine", "_smoothstep"): ("geom::smoothstep", "e0:F e1:F x:F"),
    **{(m, "cord"): ("kits::monster::loft::cord", "pts:LV rs:LF") for m in ("loft", "tsuchigumo")},
    ("loft", "lock"): ("kits::monster::loft::lock", "cfg p0:V d0:V L:F w:F side:V bend:V t:F=0.34 n:I=11 wob:F=0.1"),
    ("loft", "muscle"): ("kits::monster::loft::muscle", "a:V b:V ra:F rb:F k0:F=0.5"),
    ("loft", "no_specks"): ("mesh::no_specks", "m:ref n:I=60", "Result"),
    **{(m, "_limb"): ("kits::limbs::limb", "pts:LV rs:LF n:I=6") for m in ("rusalka", "thunderbird", "sobek", "apep")},
    **{(m, "_limb"): ("kits::limbs::limb", "pts:LV rs:LF n:I=5") for m in ("nemean_lion", "giant_centipede", "giant_snake")},
    ("mushhushshu", "scale_height"): ("kits::monster::mushhushshu::scale_height", "t:F th:F n_round:F belly:F"),
    ("death_knight", "_finger"): ("kits::plate::finger", "P:LV r:F"),
    ("death_knight", "rim"): ("kits::plate::rim", "t:F t0:F w:F h:F"),
    ("death_knight", "lap"): ("kits::plate::lap", "fr:F"),
    ("biped", "rays_points"): ("kits::biped::rays_points", "f:f rays:X off:F=0.0 t_max:F=15.0"),
    ("biped", "grip_ops"): ("kits::biped::grip_ops", "cfg c:V axis:V out:V rh:F s:F=1.0 n_fingers:I=4 spacing:OF=None"),
    ("krampus", "_along"): ("kits::limbs::along", "d:V"),
    ("krampus", "_seg"): ("kits::limbs::seg", "a:V b:V r:F"),
    ("young_dragon", "catmull"): ("kits::undead::spline", "pts:LV n_per:I=6"),
    ("young_dragon", "arclen"): ("kits::common::arclen", "p:LV"),
    ("unicorn", "_curve"): ("kits::undead::spline", "pts:LV n:I=5"),
    ("gray_ooze", "_curve"): ("kits::undead::spline", "pts:LV n:I=6"),
    ("figkit", "feather"): ("kits::loft::vane", "p0:V p1:V w:F side:V th:F sag:F=0.0 nrm:V=V3::default() tip:F=0.55 n:I=10"),
    ("thunderbird", "_grad"): ("kits::monster::thunderbird::grad", "f:f p:V e:F=0.35"),
    ("bugbear", "_seg_ell"): ("kits::pose::seg_ell", "a:V b:V t:F radii:V off:V=V3::default() up:V=v(0.0,-1.0,0.0)"),
    ("undead", "ik"): ("kits::monster::undead::ik", "S:V H:V a:F b:F pole:V"),
    ("undead", "spline"): ("kits::undead::spline", "pts:LV n_per:I=6"),
    ("undead", "tube_ops"): ("kits::limbs::chain_even", "pts:LV r:F k:F"),
    ("parts", "bone_ops"): ("kits::parts::bone_ops", "cfg a:V b:V r:F=0.45 knob:F=0.85"),
    ("parts", "skull_ops"): ("kits::parts::small_skull", "cfg c:V yaw:F=0.0 pitch:F=0.0 roll:F=0.0 scale:F=1.0 jaw:B=false decay_seed:OU=None"),
    ("tailor", "surface_path"): ("kits::townsfolk::surface_path", "f:f rays:X t_max:F=8.0 out:F=0.0"),
    ("tailor", "groove_line"): ("kits::townsfolk::groove_line", "f:mf pts:LV r:F=0.07 k:F=0.03 sink:F=0.03 max_gap:F=1.6"),
}
CLS = {  # parts and other classes: (code before the parentheses, parameters)
    "Sphere": ("sdf::Sphere", "c:V r:F"), "Ellipsoid": ("sdf::Ellipsoid", "c:V radii:V R:M=M3::ID"), "Cone": ("sdf::Cone", "a:V b:V ra:F rb:F=ra"), "Box": ("sdf::Cuboid", "c:V e:V r:F=0.0 R:M=M3::ID"),
    "Func": ("sdf::Func", "fn:C3 lo:V hi:V"), "Displace": ("sdf::Displace", "prim:P fn:C3 amp:F"), "Torus": ("sdf::Ring", "c:V n:unit R:F r:F"), "Tube": ("sdf::Tube::new", "Q:LV rs:LF exact:B=false"),
    "Diff": ("kits::prims::Diff", "a:P b:P k:F=0.0"), "Inter": ("kits::prims::Inter", "a:P b:P k:F=0.0"), "Plane": ("kits::prims::Plane", "p:V n:unit"), "Union": ("kits::place::Union", "prims:LP k:F=0.0"),
    "FlatCone": ("kits::limbs::FlatCone::new", "base:V tip:V r0:F r1:F t:F side:V rr:F=0.12"), "Noise2": ("noise::Noise2::new", "cell:F seed:U"), "Noise3": ("noise::Noise3::new", "cell:F seed:U"),
    ("goblin_boss", "Disc"): ("kits::prims::Disc", "c:V n:unit r:F t:F rr:F=0.15"), ("lighthouse_keeper", "Disc"): ("kits::sculpt::disc", "a:V b:V ra:F rb:F=ra ease:F=0.1"),
    ("human", "Skirt"): ("kits::prims::Skirt", "c:V rx:F ry:F z_top:F z_bot:F t:F flare:F=0.25 open0:F=0.35 open1:F=0.9 folds:X=(0.22,9.0) hem_amp:F=0.35 vent:F=0.12 yaw:F=0.0"),
    ("folk", "Dress"): ("kits::garb::Dress", "c:V rx:F ry:F z_top:F z_bot:F flare:F=0.3 folds:X=(0.25,10.0) hem_amp:F=0.25 bead:F=0.25 back_bulge:F=0.0 ragged:F=0.0 seed:U=0 yaw:F=0.0 hollow:F=0.0 hollow_h:F=0.0"),
    ("ferryman", "Swept"): ("kits::human::Swept::new", "rows:rows hem:BF1 folds:BF2 slit:OBF1=None sink:F=0.8 hollow:F=0.0 wall:F=0.9"),
    ("ghoul", "_Seg"): ("kits::ghoul::seg", "cfg a:V b:V front:V prof:rows4 rmin:OF=None"),
    ("thunderbird", "_feather"): ("kits::monster::thunderbird::feather", "cfg p:V d:V nrm:V L:F w:F t:F lift:F=0.0 sweep:F=0.0 barbs:F=0.0 point:F=4.0"),
    ("thunderbird", "_shard"): ("kits::monster::thunderbird::shard", "c:rAR H:F r:F h:F lean:rAR seed:U sides:I=6 slope:F=0.25"),
    ("wulver", "Rock"): ("kits::parts::Boulder::faceted", "c:V rad:V top:F seed:U n:I=13"), ("bean_nighe", "Sleeve"): ("kits::parts::TwistSleeve::new", "a:V b:V ra:F rb:F amp:F pitch:F ph:F"),
    ("undead", "HardUnion"): ("kits::parts::HardUnion", "prims:LP"),
    ("loft", "Loft"): ("kits::monster::loft::Loft::new", "rows:rows6 up:OV n:I=14 cap:F=0.6 blade:X=False strand:F=0.0"),
    ("mushhushshu", "Swept"): ("kits::monster::mushhushshu::Swept::new", "rows:rows6 dorsal:OV"), ("orc_warrior", "ShellCap"): ("kits::outfit::ShellCap", "S:V R:F t:F A:V alpha:F"),
    ("chuul", "Cyl"): ("kits::parts::Drum::new", "a:V b:V ra:F rb:F=ra"),
    ("arms", "Plate"): ("kits::prims::Plate::new", "c:V u:V v:V pts:rT2 t:F te:F=\x00 bevel:F=0.0 edge_mask:X=\x00 rr:F=0.05"),
    "PchipInterpolator": ("kits::human::Pchip::new", "x:oLF y:oLF"), "Field": ("sdf::Field::new", "lo:V hi:V h:F"),
}
NPF = {"sin": "sin", "cos": "cos", "tan": "tan", "exp": "exp", "sqrt": "sqrt", "abs": "abs", "fabs": "abs", "floor": "floor", "ceil": "ceil", "radians": "to_radians", "deg2rad": "to_radians", "degrees": "to_degrees",
       "arcsin": "asin", "arccos": "acos", "asin": "asin", "acos": "acos", "atan": "atan", "arctan": "atan", "tanh": "tanh", "log": "ln", "sign": "signum", "round": "round_ties_even"}
NP2 = {"maximum": "max", "minimum": "min", "hypot": "hypot", "arctan2": "atan2", "atan2": "atan2", "fmax": "max", "fmin": "min"}
KEEP = {"as", "fn", "let", "type", "move", "ref", "box", "loop", "match", "use", "mod", "where", "in", "do", "dyn", "impl", "add", "sub", "rot", "v", "cfg", "st", "basis", "frame", "interp", "linspace",
        "figure", "largest", "arange", "smax", "smin", "modulo", "rod", "crate", "self", "final", "priv", "try", "yield", "virtual", "become", "abstract", "override", "macro", "gen", "static", "const", "enum", "pub", "mut", "trait", "unsafe", "vec"}


class No(Exception):
    """There is no translation."""


def u(n): return ast.unparse(n)
def isL(t): return isinstance(t, tuple) and t[0] in ("L", "A")
def isT(t): return isinstance(t, tuple) and t[0] == "T"
def isO(t): return isinstance(t, tuple) and t[0] == "O"
def flat(t): return "F" if t in ("I", "J1", "G", "U") else t
def copyable(t): return t in COPY or isinstance(t, tuple) and (t[0] == "AR" or t[0] == "T" and all(map(copyable, t[1])) or t[0] == "O" and copyable(t[1]) or t[0] == "D" and pairs(t) and copyable(pairs(t)))


def pairs(t):  # a dict keyed by side
    if t[0] == "D" and t[1] and set(t[1]) <= {-1, 1}:
        r = "?"
        for q in t[1].values(): r = join(r, q)
        return r


def rust(t):
    if isinstance(t, str): return BASE.get(t, "_")
    if t[0] in ("L", "A"): return f"Vec<{rust(t[1]) if t[1] != 'I' else 'f64'}>"
    if t[0] == "T": return "(" + ", ".join(rust("F" if q == "I" else q) for q in t[1]) + ")"
    if t[0] == "AR": return f"[f64; {t[1]}]"
    if t[0] == "O": return f"Option<{rust(t[1])}>"
    if t[0] == "D" and pairs(t): return f"Pair<{rust(pairs(t))}>"
    return "_"


def slice_of(t): return f"&[{rust(t[1]) if t[1] != 'I' else 'f64'}]"


class Fn:
    """What a caller has to know about a translated function."""

    def __init__(self, name, node, mod): self.name, self.node, self.mod, self.params, self.ret, self.cfg, self.st, self.fail, self.extra, self.grid = name, node, mod, [], "?", False, False, False, [], None


class Tr:
    def __init__(self, src, key, seen, values, only=None):
        self.src, self.key, self.seen, self.values, self.only = src, key, seen, values, only
        self.tree = self.plain(ast.parse(src))
        self.bound(self.tree)
        self.uses, self.scopes, self.todo, self.n = set(), [], 0, 0
        self.notes = {}
        lines = src.split("\n")
        for t in tokenize.generate_tokens(io.StringIO(src).readline):
            if t.type == tokenize.COMMENT:
                c = re.sub(r"\s*noqa.*$", "", t.string.lstrip("#").strip()).strip()
                c = re.sub(r"^-+ *|( *-+)$", "", c)
                if c and not t.string.startswith("# ///"): self.notes[t.start[0]] = (lines[t.start[0] - 1][:t.start[1]].strip() == "", c)
        self.imports = {}
        for n in ast.walk(self.tree):
            if isinstance(n, ast.ImportFrom):
                for a in n.names: self.imports[a.asname or a.name] = (n.module.split(".")[-1], a.name)
        self.imports.update(self.more)
        self.funcs, self.classes, self.consts, self.percfg = {}, {}, {}, set()
        for n in self.tree.body:
            m = re.fullmatch(r"(\w+) = config\.(r_feature|r_haft|fdm_pick|fdm_min|vox)", u(n))
            if m: self.aliases[m[1]] = m[2]
        for n in self.tree.body:
            if isinstance(n, ast.FunctionDef): self.funcs[n.name] = n
            elif isinstance(n, ast.ClassDef): self.classes[n.name] = n
        self.state = self.find_state()
        self.info, self.memo = {}, {}

    def bound(self, tree):
        """Parameters that only fix a variable of a loop (`lambda p, a=a: ...`) are captured in Rust."""
        for n in ast.walk(tree):
            if not isinstance(n, (ast.FunctionDef, ast.Lambda)): continue
            a = n.args
            k = len(a.args) - len(a.defaults)
            keep = [(q, d) for q, d in zip(a.args[k:], a.defaults) if not (isinstance(d, ast.Name) and d.id == q.arg)]
            a.args, a.defaults = a.args[:k] + [q for q, _ in keep], [d for _, d in keep]

    def stars(self, tree):
        """`P = lambda *q: ...` in a function takes one point: `P(x, y, z)` is `P((x, y, z))`. `A = np.asarray` is what it stands for."""
        same = {n.targets[0].id: n.value for n in tree.body if isinstance(n, ast.Assign) and isinstance(n.targets[0], ast.Name) and u(n.value) in ("np.asarray", "np.array")}
        names = set()
        for n in ast.walk(tree):
            if n in tree.body: continue
            f, name = (n.value, n.targets[0]) if isinstance(n, ast.Assign) and isinstance(n.value, ast.Lambda) else (n, n) if isinstance(n, ast.FunctionDef) else (None, None)
            if f is None or not f.args.vararg or f.args.args or f.args.kwonlyargs: continue
            f.args.args, f.args.vararg = [f.args.vararg], None
            names.add(name.id if isinstance(name, ast.Name) else name.name)

        class R(ast.NodeTransformer):
            def visit_Call(self, n):
                self.generic_visit(n)
                if isinstance(n.func, ast.Name) and n.func.id in same: n.func = ast.copy_location(ast.Attribute(ast.Name("np", ast.Load()), same[n.func.id].attr, ast.Load()), n.func)
                if isinstance(n.func, ast.Name) and n.func.id in names and not n.keywords:
                    if len(n.args) == 1 and isinstance(n.args[0], ast.Starred): n.args = [n.args[0].value]
                    elif len(n.args) == 3:
                        q = ast.copy_location(ast.Tuple(n.args, ast.Load()), n)
                        q._t = "V"
                        n.args = [q]
                return n
        R().visit(tree)

    def whole(self, f):
        """`parts = m.decompose()`, with a message when there are several and the largest kept, as `largest(m)`."""
        body = f.body
        for i, n in enumerate(body):
            if not (isinstance(n, ast.Assign) and isinstance(n.targets[0], ast.Name) and ".decompose()" in u(n.value)): continue
            name, val = n.targets[0].id, n.value
            order = isinstance(val, ast.Call) and u(val.func) == "sorted" and "-" in u(val.keywords[0].value) if isinstance(val, ast.Call) and val.keywords else False
            if order: val = val.args[0]
            if not (isinstance(val, ast.Call) and isinstance(val.func, ast.Attribute) and val.func.attr == "decompose"): continue
            solid = val.func.value
            rest = body[i + 1:]
            only = lambda q: isinstance(q, ast.Raise) or isinstance(q, ast.Expr) and u(q).startswith("print(")
            rest = [q for q in rest if not (isinstance(q, ast.If) and f"len({name})" in u(q.test) and all(map(only, q.body)) and not q.orelse)]

            class P(ast.NodeTransformer):
                def visit_IfExp(self, q): return self.it(q) if f"len({name})" in u(q.test) and u(q.body).startswith(f"max({name}") else self.generic_visit(q)
                def visit_Call(self, q): return self.it(q) if u(q).startswith(f"max({name}") else self.generic_visit(q)
                def visit_Subscript(self, q): return self.it(q) if u(q) == f"{name}[0]" and order else self.generic_visit(q)
                def it(self, q):
                    c = ast.copy_location(ast.Name(name, ast.Load()), q); c._t = "Solid"; return c
            new = [P().visit(q) for q in rest]
            if any(f"len({name})" in u(q) or f"{name}[" in u(q) or f"in {name}" in u(q) for q in new): continue
            c = ast.copy_location(ast.Call(ast.Name("LARGEST_", ast.Load()), [solid], []), val); c._t = "Solid"
            n.value = c
            body[i + 1:] = new
            return

    def plain(self, tree):
        """`name = lambda ...` at the top as a function, `module.name` of a helper file as an imported name."""
        mods = {a.asname or a.name: a.name for n in ast.walk(tree) if isinstance(n, ast.ImportFrom) and n.module == "detailed" for a in n.names}
        extra = {}

        class R(ast.NodeTransformer):
            def visit_Attribute(self, n):
                self.generic_visit(n)
                if isinstance(n.value, ast.Name) and n.value.id in mods:
                    extra[n.value.id + "_" + n.attr] = (mods[n.value.id], n.attr)
                    return ast.copy_location(ast.Name(n.value.id + "_" + n.attr, ast.Load()), n)
                return n
        tree = R().visit(tree)
        for f in [q for q in ast.walk(tree) if isinstance(q, ast.FunctionDef)]: self.whole(f)
        self.more, self.points = extra, set()
        self.stars(tree)
        for i, n in enumerate(tree.body):
            if isinstance(n, ast.Assign) and isinstance(n.value, ast.Lambda) and isinstance(n.targets[0], ast.Name):
                l = n.value
                if l.args.vararg: self.points.add(n.targets[0].id); continue
                tree.body[i] = ast.copy_location(ast.FunctionDef(n.targets[0].id, l.args, [ast.copy_location(ast.Return(l.body), l.body)], [], None, None), n)
        return tree

    # ---- names and types
    def use(self, path):
        """Import the path; the code to write for it."""
        parts = path.split("::")
        i = next((i for i, q in enumerate(parts) if q[0].isupper()), len(parts) - 1)
        if parts[0] == "kits" and len(parts) == 3 and not parts[2][0].isupper():  # functions of kits by the name of the kit
            if parts[1] != "townsfolk" or self.key != "townsfolk": self.uses.add("crate::kits::" + parts[1])
            return "::".join(parts[1:])
        self.uses.add("crate::" + "::".join(parts[:i + 1]))
        return "::".join(parts[i:])

    def find_state(self):
        out = {}
        glob = {q for n in ast.walk(self.tree) if isinstance(n, ast.Global) for q in n.names}
        dicts = {n.targets[0].id for n in self.tree.body if isinstance(n, ast.Assign) and isinstance(n.targets[0], ast.Name) and isinstance(n.value, (ast.Dict, ast.List)) and not (n.value.keys if isinstance(n.value, ast.Dict) else n.value.elts)}
        for g in glob | dicts:
            t = "?"
            for f in self.values: t = join(t, tracetypes.kind(f[1].get(g)))
            out[g] = t[1] if isO(t) else t
        return out

    def raw(self, n):
        if hasattr(n, "_t"): return n._t
        return self.seen.get(spot(self.key, n), "?") if getattr(n, "lineno", None) else "?"

    def lookup(self, name):
        for s in reversed(self.scopes):
            if name in s["env"]: return s["env"][name]
        if name in self.aliases and name not in self.funcs: return "alias"

    def ty(self, n):
        if isinstance(n, ast.Name):
            t = self.lookup(n.id)
            if t is not None and t != "?":
                if t in ("X", "Y", "Z"): return "G"
                return t
            if n.id in self.state: return self.state[n.id]
            if n.id in self.consts: return self.consts[n.id]
        if hasattr(n, "_t"): return n._t
        if isinstance(n, ast.Constant):
            v_ = n.value
            return "N" if v_ is None else "B" if isinstance(v_, bool) else "S" if isinstance(v_, str) else "I" if isinstance(v_, int) else "F"
        t = self.raw(n)
        if isinstance(n, (ast.BinOp, ast.UnaryOp, ast.IfExp)) and t == "I": return "I" if self.isint(n) else "F"
        if t == "F" and self.isint(n): return "I"
        if isinstance(n, ast.IfExp) and t == "?": return join(self.ty(n.body), self.ty(n.orelse))
        if isinstance(n, ast.Subscript) and t in ("?", "I"):
            b = self.ty(n.value)
            if isL(b): return b if isinstance(n.slice, ast.Slice) else b[1]
            if isT(b) and isinstance(n.slice, ast.Constant): return b[1][n.slice.value]
        if isinstance(n, ast.Call) and isinstance(n.func, ast.Name) and t in ("I", "?"):
            if n.func.id in ("len", "int"): return "I"
            if t == "I" and n.func.id in ("max", "min") and any(self.ty(a) in ("I", "U") for a in n.args if not isinstance(a, ast.Constant)): return "I"
        if t == "I" and isinstance(n, ast.Call) and u(n.func).endswith((".integers", ".searchsorted")): return "I"
        if t == "I": return "F"
        if isinstance(n, ast.Tuple) and t == "?": return ("T", tuple(map(self.ty, n.elts)))
        if t == "?" and isinstance(n, (ast.Compare,)): return "B"
        if t == "?" and isinstance(n, ast.BinOp):
            a, b = self.ty(n.left), self.ty(n.right)
            if "V" in (a, b) and not isinstance(n.op, ast.MatMult): return "V"
            return join(a, b)
        if t == "?" and isinstance(n, ast.Call):
            f = u(n.func)
            if f.split(".")[-1] in list(NPF) + list(NP2) + ["clip", "where"]: return "F"
            if f == "Local": return "Local"
            if f == "_n": return "V"
            if isinstance(n.func, ast.Name) and (n.func.id in self.classes or n.func.id in CLS or (self.imports.get(n.func.id, ("",))[0], n.func.id) in CLS): return "P"
            if isinstance(n.func, ast.Attribute) and self.ty(n.func.value) == "Local": return "V" if n.func.attr == "p" else "P"
        if t == "?" and isinstance(n, (ast.List, ast.ListComp)):
            return ("L", self.ty(n.elts[0]) if isinstance(n, ast.List) and n.elts else "?")
        return t

    def isint(self, n):
        if isinstance(n, ast.Name): return self.lookup(n.id) in ("I", "J1", "U")
        if isinstance(n, ast.BinOp):
            if isinstance(n.op, (ast.Div, ast.Pow)): return False
            a, b = self.isint(n.left), self.isint(n.right)
            lit = lambda q: isinstance(q, ast.Constant) and isinstance(q.value, int) or isinstance(q, ast.BinOp) and lit(q.left) and lit(q.right)
            return a and b or a and lit(n.right) or b and lit(n.left)
        if isinstance(n, ast.Call) and isinstance(n.func, ast.Name) and n.func.id in ("len", "int"): return True
        if isinstance(n, ast.IfExp):
            lit = lambda q: isinstance(q, ast.Constant) and isinstance(q.value, int)
            a, b = self.isint(n.body), self.isint(n.orelse)
            return a and b or a and lit(n.orelse) or b and lit(n.body)
        return False

    def rn(self, name):
        """Rust name of a local variable."""
        for s in reversed(self.scopes):
            if name in s["names"]: return s["names"][name]
        s = self.scopes[-1]
        low = re.sub(r"__+", "_", name.lower()).strip("_") or "x"
        if not re.match(r"[a-z]", low): low = "x" + low
        taken = {q for s_ in self.scopes for q in s_["names"].values()} | {q for q in s["all"] if q != name and q == q.lower()}
        if name != low and low in taken or low in KEEP:
            low = low * 2 if len(low) < 3 else low + "_"
        while low in {q for s_ in self.scopes for q in s_["names"].values()} | KEEP: low += "2" if not low[-1].isdigit() else "0"
        s["names"][name] = low
        return low

    def push(self, node, env=None, kind_="fn"):
        names = {q.id for q in ast.walk(node) if isinstance(q, ast.Name)} | {q.arg for q in ast.walk(node) if isinstance(q, ast.arg)}
        self.scopes.append({"env": dict(env or {}), "names": {}, "all": names, "node": node, "kind": kind_, "mut": set(), "blocks": [set()], "lazy": [], "pos": None, "dist": None})
        return self.scopes[-1]

    def bind(self, name, t):
        self.scopes[-1]["env"][name] = t
        return self.rn(name)

    def mutate(self, name):
        for s in reversed(self.scopes):
            if name in s["env"]:
                if name in s.get("refs", ()): return
                s["mut"].add(s["names"].get(name, name))
                return

    def fresh(self, options):
        used = {q for s in self.scopes for q in s["names"].values()} | {q for q in self.scopes[-1]["all"]}
        return next((q for q in options.split() if q not in used), options.split()[0] + "0")

    # ---- expressions: (code, precedence)
    def x(self, n, want=None, prec=0):
        c, p = self.e(n, want)
        return f"({c})" if p < prec else c

    def e(self, n, want=None):
        w = {"G": "F", "GV": "V", "GB": "B", "oLF": ("L", "F"), "LV": ("L", "V"), "LF": ("L", "F")}.get(want, want) if isinstance(want, str) or want is None else want
        m = getattr(self, "e_" + type(n).__name__, None)
        if not m: raise No(type(n).__name__)
        r = m(n, w)
        if len(r) == 2: r = (*r, None)
        c, p, have = r
        if have is None: have = self.ty(n)
        return self.fit(c, p, have, w)

    def fit(self, c, p, have, w):
        if w is None or w == have or have == "?": return c, p
        if isO(have) and not isO(w) and have[1] in (w, "?") and not re.search(r"\.unwrap_or\(|^match ", c): return self.wrap(c, p, 90) + '.expect("a point of the surface")', 90
        if have in ("I", "J1", "U") and w == "F":
            if re.fullmatch(r"-?\d+", c): return c + ".0", p
            return (f"({c})" if p < 80 else c) + " as f64", 75
        if w == "BP" and have in ("P", "?"): return (c, p) if c.startswith("Box::new(") else (f"Box::new({c})", 90)
        if w in ("I", "U") and flat(have) == "F":
            if re.fullmatch(r"-?\d+(\.0)?", c): return c.split(".")[0], p
            return (f"({c})" if p < 80 else c) + (" as usize" if w == "I" else " as u64"), 75
        if w == "U" and have == "I": return (f"({c})" if p < 80 else c) + " as u64", 75
        if isO(w) and not isO(have) and have != "N": return f"Some({self.fit(c, p, have, w[1])[0]})", 90
        if w == "V" and isT(have) and len(have[1]) == 3 and re.fullmatch(r"[\w.]+", c): return f"v({c}.0, {c}.1, {c}.2)", 90
        if w == "V" and isL(have): return f"v({c}[0], {c}[1], {c}[2])", 90
        if w == "V" and have in ("F", "I", "G"): return f"V3::splat({c})", 90
        if w == "B":
            if isL(have): return f"!{self.wrap(c, p, 90)}.is_empty()", 80
            if isO(have): return f"{self.wrap(c, p, 90)}.is_some()", 90
            if have == "I": return f"{self.wrap(c, p, 40)} != 0", 30
            if have == "F": return f"{self.wrap(c, p, 40)} != 0.0", 30
        return c, p

    def wrap(self, c, p, need): return f"({c})" if p < need else c

    def recv(self, n, want="F"):
        c, p = self.e(n, want)
        if re.fullmatch(r"-?[\d.]+(e-?\d+)?", c): return f"({c}_f64)" if c[0] == "-" else f"{c}_f64"
        return self.wrap(c, p, 90)

    def e_Constant(self, n, w):
        v_ = n.value
        if v_ is None: return "None", 100, w
        if isinstance(v_, bool): return str(v_).lower(), 100
        if isinstance(v_, str): return '"' + v_.replace('"', '\\"') + '"', 100
        if isinstance(v_, int) and w in ("I", "U", "J1"): return str(v_), 100, w
        if isinstance(v_, int) and w is None: return str(v_), 100, "I"
        if w == "V": return f"V3::splat({float(v_)!r})", 90, "V"
        return repr(float(v_)), 100, "F"

    def e_Name(self, n, w):
        if w in ("P", "BP") and self.lazy(n.id) and self.consts[n.id] == "P": return "&*" + self.const(n.id), 80, w
        if w == "Local" and self.lazy(n.id): return "*" + self.const(n.id), 80, w
        i = n.id
        t = self.lookup(i)
        if t in ("X", "Y", "Z"): return f"{self.pos()}[{'XYZ'.index(t)}]", 90, "F"
        if t is not None and t != "?": return self.rn(i), 100, t
        if t == "?": return self.rn(i), 100, self.raw(n)
        if i in self.state: return self.st() + "." + self.snake(i), 90, self.state[i]
        if i in self.percfg: return f"{self.snake(i)}({'&' if 'self' in self.cfg() else ''}{self.cfg()})", 90, self.consts[i]
        if i in self.consts: return self.const(i), 100, self.consts[i]
        if i in self.funcs: return self.snake(i), 100, "Fn"
        if i in self.imports: return self.imported_value(i)
        raise No(f"name {i}")

    def imported_value(self, i):
        v_ = self.values[0][0].get(i)
        t = tracetypes.kind(v_)
        if t in ("F", "I"): return repr(float(v_)), 100, "F"
        if t == "V": return ("UP", 100, "V") if list(v_) == [0, 0, 1] and not self.use("geom::UP").startswith(" ") else (f"v({', '.join(repr(float(q)) for q in v_)})", 90, "V")
        raise No(f"imported {i}")

    def st(self): return "self.st" if any(s["kind"] == "class" for s in self.scopes) else "st"
    def cfg(self): return "self.cfg" if any(s["kind"] == "method" for s in self.scopes) else "cfg"
    def snake(self, name):
        s = re.sub(r"(?<=[a-z])(?=[A-Z])", "_", name).lower().strip("_")
        if s in KEEP or len(s) == 1: s = {"v": "at", "d": "dir"}.get(s, "f_" + s)
        return s

    def const(self, name): return name.upper().strip("_") if len(name) > 1 or True else name

    def pos(self):
        for s in reversed(self.scopes):
            if s["pos"]: return s["pos"]
        raise No("grid outside of a part")

    def e_Tuple(self, n, w):
        t = w if w is not None else self.ty(n)
        if w is None and isT(t) and len(n.elts) != len(t[1]): t = ("T", tuple(map(self.ty, n.elts)))
        if isO(t): t = t[1]
        if isinstance(t, tuple) and t[0] == "AR" and any(isinstance(q, ast.Starred) for q in n.elts):
            out, lets = [], []
            for q in n.elts:
                if not isinstance(q, ast.Starred): out.append(self.x(q, "F")); continue
                k = self.ty(q.value)
                c = self.x(q.value, None, 90)
                if isT(k): out += [f"{c}.{i}" for i in range(len(k[1]))]; continue
                size = 3 if k == "V" else k[1] if isinstance(k, tuple) and k[0] == "AR" else None
                if size is None: raise No("starred " + str(k))
                if not re.fullmatch(r"[\w.]+", c):
                    name = "qwz"[len(lets)] + "0"
                    lets.append(f"let {name} = {c}; "); c = name
                out += [f"{c}[{i}]" for i in range(size)]
            c = "[" + ", ".join(out) + "]"
            return (f"{{ {''.join(lets)}{c} }}" if lets else c), 100, t
        if t == "V" and len(n.elts) == 3: return "v(" + ", ".join(self.x(q, "F") for q in n.elts) + ")", 90, "V"
        if t == "OP": return self.op(n)
        if isL(t): return self.list_(n.elts, t)
        if isinstance(t, tuple) and t[0] == "AR": return "[" + ", ".join(self.x(q, "F") for q in n.elts) + "]", 100, t
        if isT(t): return "(" + ", ".join(self.x(q, flat(k) if isinstance(q, ast.Constant) and w is None else k if k != "?" else None) for q, k in zip(n.elts, t[1])) + ")", 100, t
        raise No("tuple")

    def op(self, n):
        o, p, k = n.elts
        if isinstance(o, ast.Constant):
            f = self.use("sdf::" + o.value)
            return f"{f}({self.x(p, 'P')}, {self.x(k, 'F')})", 90, "OP"
        self.use("sdf::Op")
        return f"Op {{ cut: {self.x(o)} == \"sub\", prim: Box::new({self.x(p, 'P')}), k: {self.x(k, 'F')} }}", 100, "OP"

    def list_(self, elts, t):
        el = "BP" if t[1] == "P" else "F" if t[1] == "I" else t[1]
        if any(isinstance(q, ast.Starred) for q in elts):
            parts, run = [], []
            for q in elts:
                if isinstance(q, ast.Starred):
                    if run: parts.append(self.list_(run, t)[0]); run = []
                    parts.append(self.x(q.value, t))
                else: run.append(q)
            if run: parts.append(self.list_(run, t)[0])
            return self.concat(parts, t)
        return "vec![" + ", ".join(self.x(q, el if el != "?" else None) for q in elts) + "]", 100, t

    def e_List(self, n, w):
        if w == "V": return self.e_Tuple(n, w)
        t = w if isL(w) else self.ty(n)
        if t == "V": return self.e_Tuple(n, "V")
        if isL(t) and t[1] == "?" and isL(self.ty(n)): t = self.ty(n)
        if isinstance(t, tuple) and t[0] == "AR": return self.e_Tuple(n, t)
        if not isL(t): raise No("list")
        return self.list_(n.elts, t)

    def concat(self, parts, t):
        q = self.fresh("all_ o_ list_").strip("_")
        el = "BP" if t[1] == "P" else t[1]
        return "{ let mut " + q + f": Vec<{rust('F' if el == 'I' else el)}> = {parts[0]}; " + " ".join(f"{q}.extend({c});" for c in parts[1:]) + f" {q} }}", 100, t

    def e_UnaryOp(self, n, w):
        if isinstance(n.op, ast.Not):
            t = self.ty(n.operand)
            if isL(t): return self.x(n.operand, None, 90) + ".is_empty()", 90, "B"
            if isO(t): return self.x(n.operand, None, 90) + ".is_none()", 90, "B"
            return "!" + self.x(n.operand, "B", 80), 80, "B"
        if isinstance(n.op, ast.Invert): return "!" + self.x(n.operand, "B", 80), 80, "B"
        if isinstance(n.op, ast.UAdd): return self.e(n.operand, w)
        t = self.ty(n.operand)
        if isL(t): return self.each(n, t)
        if t in ("I", "U") and w in (None, "I") and not isinstance(n.operand, ast.Constant): return "-(" + self.x(n.operand) + " as f64)", 80, "F"
        k = "F" if flat(t) == "F" else t
        c = self.x(n.operand, None if k in ("?",) else k, 80)
        return "-" + c, 80 if not re.fullmatch(r"[\d.]+", c) else 100, k

    def e_BoolOp(self, n, w):
        p, o = (20, " && ") if isinstance(n.op, ast.And) else (10, " || ")
        return o.join(self.x(q, "B", p + 1) for q in n.values), p, "B"

    def e_Compare(self, n, w):
        if u(n.left) in ("config.QUALITY", "QUALITY") and u(n.comparators[0]) in ("'print'", "'draft'"):
            return ("" if (u(n.comparators[0]) == "'draft'") == isinstance(n.ops[0], ast.Eq) else "!") + self.cfg() + ".draft", 80, "B"
        out, left = [], n.left
        for o, r in zip(n.ops, n.comparators):
            if isinstance(o, (ast.Is, ast.IsNot)) and u(r) == "None":
                t = self.ty(left)
                if not isO(t): out.append("true" if isinstance(o, ast.IsNot) else "false"); left = r; continue
                out.append(self.x(left, None, 90) + (".is_none()" if isinstance(o, ast.Is) else ".is_some()")); left = r; continue
            if isinstance(left, ast.Subscript) and self.ty(left.value) == "OP" and u(left.slice) == "0":
                out.append(("!" if (u(r) == "'add'") == isinstance(o, ast.Eq) else "") + self.x(left.value, None, 90) + ".cut"); left = r; continue
            if isinstance(o, (ast.In, ast.NotIn)):
                t = self.ty(left)
                els = r.elts if isinstance(r, (ast.Tuple, ast.List, ast.Set)) else None
                if els is None: raise No("in")
                c = "[" + ", ".join(self.x(q, t if t in ("I", "S") else "F") for q in els) + f"].contains(&{self.x(left, t if t in ('I', 'S') else 'F', 90)})"
                out.append(("!" if isinstance(o, ast.NotIn) else "") + c); left = r; continue
            if isinstance(o, (ast.Is, ast.IsNot)) and self.ty(left) == "V" == self.ty(r): out.append(f"{self.x(left, 'V', 40)} {'==' if isinstance(o, ast.Is) else '!='} {self.x(r, 'V', 40)}"); left = r; continue
            s = {ast.Lt: "<", ast.LtE: "<=", ast.Gt: ">", ast.GtE: ">=", ast.Eq: "==", ast.NotEq: "!="}[type(o)]
            a, b = self.ty(left), self.ty(r)
            k = "S" if a == "S" else "B" if a == "B" else "I" if (self.isint(left) and (self.isint(r) or isinstance(r, ast.Constant) and isinstance(r.value, int) and r.value >= 0) or self.isint(r) and isinstance(left, ast.Constant)) else "F"
            c = self.x(left, k, 40)
            out.append(f"{'(' + c + ')' if ' as ' in c and s == '<' else c} {s} {self.x(r, k, 40)}"); left = r
        return (out[0], 30 if " " in out[0] else 80) if len(out) == 1 else (" && ".join(out), 20)

    def e_IfExp(self, n, w):
        t = w or self.ty(n)
        if t in ("G", "I") and w is None: t = flat(t) if not self.isint(n) else "I"
        c = n.test
        if isinstance(c, ast.Compare) and isinstance(c.ops[0], (ast.Is, ast.IsNot)) and isinstance(c.left, ast.Name) and isO(self.ty(c.left)):
            some, none = (n.body, n.orelse) if isinstance(c.ops[0], ast.IsNot) else (n.orelse, n.body)
            opt, q = self.lookup(c.left.id), self.rn(c.left.id)
            d = self.x(none, t)
            self.scopes[-1]["env"][c.left.id] = opt[1]
            s = self.x(some, t)
            self.scopes[-1]["env"][c.left.id] = opt
            return f"{q}.unwrap_or({d})" if s == q else f"match {q} {{ Some({q}) => {s}, None => {d} }}", 90, t
        k = self.fixed(c)
        if k is not None: return self.e(n.body if k else n.orelse, w)
        return f"if {self.x(c, 'B')} {{ {self.x(n.body, t)} }} else {{ {self.x(n.orelse, t)} }}", 5, t

    def fixed(self, c):
        """The outcome of a comparison with None that is always the same."""
        if isinstance(c, ast.Compare) and len(c.ops) == 1 and isinstance(c.ops[0], (ast.Is, ast.IsNot)) and u(c.comparators[0]) == "None":
            t = self.ty(c.left)
            if t != "?" and not isO(t) and t != "N": return isinstance(c.ops[0], ast.IsNot)

    def e_BinOp(self, n, w):
        o, a, b = n.op, self.ty(n.left), self.ty(n.right)
        a, b = (q[1] if isO(q) and q[1] == "V" else q for q in (a, b))
        t = self.raw(n)
        if isinstance(o, ast.MatMult): return self.matmul(n, a, b)
        if a in ("V", "GV") and isinstance(n.right, (ast.List, ast.Tuple)) and len(n.right.elts) == 3: b = "V"
        if b in ("V", "GV") and isinstance(n.left, (ast.List, ast.Tuple)) and len(n.left.elts) == 3: a = "V"
        L_, R_ = isL(a), isL(b)
        if isinstance(o, ast.Mult) and (L_ and b in ("I", "F") and a[0] == "L" and not (isL(t) and t[0] == "A") or R_ and a in ("I",) and b[0] == "L" and isinstance(n.right, ast.List)):
            l, k = (n.left, n.right) if L_ else (n.right, n.left)
            if isinstance(l, ast.List) and len(l.elts) == 1: return f"vec![{self.x(l.elts[0], flat(self.ty(l.elts[0])) if self.ty(l.elts[0]) != '?' else None)}; {self.x(k, 'I')}]", 100
            raise No("repeated list")
        if isinstance(o, ast.Add) and (isL(t) and t[0] == "L" or L_ and R_ and "A" not in (a[0], b[0]) and "V" not in (t,)):
            tt = w if isL(w) and w[1] != "?" else join(a, b) if isL(a) and isL(b) else t
            parts, q = [], n
            while isinstance(q, ast.BinOp) and isinstance(q.op, ast.Add) and isL(self.ty(q)): parts.insert(0, q.right); q = q.left
            return self.concat([self.x(q_, tt) for q_ in [q, *parts]], tt)
        if L_ or R_: return self.each(n, t)
        if isinstance(o, ast.Mult) and ("GB" in (a, b) or "B" in (a, b)):
            q = lambda e, k: f"f64::from({self.x(e, 'B')})" if k in ("GB", "B") else self.x(e, "F", 71)
            l = f"f64::from({self.x(n.left, 'B')})" if a in ("GB", "B") else self.x(n.left, "F", 70)
            return f"{l} * {q(n.right, b)}", 70, "F"
        if a in ("GB", "B") and isinstance(o, (ast.BitAnd, ast.BitOr)): return f"{self.x(n.left, 'B', 21)} {'&&' if isinstance(o, ast.BitAnd) else '||'} {self.x(n.right, 'B', 21)}", 20 if isinstance(o, ast.BitAnd) else 10, "B"
        if a == "S": raise No("text")
        if a == "Solid" and isinstance(o, ast.Add): return f"{self.x(n.left, None, 90)}.union(&{self.x(n.right, None, 90)})", 90, "Solid"
        va, vb = a in ("V", "GV"), b in ("V", "GV")
        if isL(a) or isL(b): raise No("list arithmetic")
        lit3 = lambda q: isinstance(q, (ast.Tuple, ast.List)) and len(q.elts) == 3
        va, vb = va or lit3(n.left), vb or lit3(n.right)
        if a == "M" or b == "M":
            m, k = (n.left, n.right) if a == "M" else (n.right, n.left)
            if isinstance(o, ast.Mult) and self.ty(k) in ("F", "I", "G"): return f"M3({self.x(m, None, 90)}.0.map(|c| c * {self.x(k, 'F', 70)}))", 90, "M"
            raise No("matrix arithmetic")
        if va or vb:
            s = {ast.Add: "+", ast.Sub: "-", ast.Mult: "*", ast.Div: "/"}.get(type(o))
            if isinstance(o, ast.Pow): raise No("power of a point")
            if s in ("+", "-"): return f"{self.x(n.left, 'V', 60)} {s} {self.x(n.right, 'V', 61)}", 60, "V"
            if va and vb: return f"{self.x(n.left, 'V', 90)}.zip({self.x(n.right, 'V')}, |a, b| a {s} b)", 90, "V"
            if va: return f"{self.x(n.left, 'V', 70)} {s} {self.x(n.right, 'F', 71)}", 70, "V"
            if s == "/": return f"V3({self.x(n.right, 'V', 90)}.0.map(|a| {self.x(n.left, 'F', 70)} / a))", 90, "V"
            if "rng" in u(n.left) and "rng" in u(n.right): raise No("order of random numbers")
            return f"{self.x(n.right, 'V', 70)} * {self.x(n.left, 'F', 71)}", 70, "V"
        i = self.isint(n) and w != "F" or isinstance(o, (ast.Mod, ast.FloorDiv)) and self.isint(n)
        k = "I" if i else "F"
        if i and w in ("U", None) and "U" in (a, b): k = "U"
        if isinstance(o, ast.Pow):
            if isinstance(n.right, ast.Constant) and float(n.right.value).is_integer(): return f"{self.recv(n.left)}.powi({int(n.right.value)})", 90, "F"
            if isinstance(n.right, ast.Constant) and n.right.value == 0.5: return self.recv(n.left) + ".sqrt()", 90, "F"
            return f"{self.recv(n.left)}.powf({self.x(n.right, 'F')})", 90, "F"
        if isinstance(o, ast.Mod):
            if i: return f"{self.x(n.left, k, 70)} % {self.x(n.right, k, 71)}", 70, k
            return f"{self.use('geom::modulo')}({self.x(n.left, 'F')}, {self.x(n.right, 'F')})", 90, "F"
        if isinstance(o, ast.FloorDiv):
            if i: return f"{self.x(n.left, k, 70)} / {self.x(n.right, k, 71)}", 70, k
            return f"({self.x(n.left, 'F', 70)} / {self.x(n.right, 'F', 71)}).floor()", 90, "F"
        s, p = {ast.Add: ("+", 60), ast.Sub: ("-", 60), ast.Mult: ("*", 70), ast.Div: ("/", 70)}.get(type(o), (None, 0))
        if not s: raise No("operator")
        return f"{self.x(n.left, k, p)} {s} {self.x(n.right, k, p + 1)}", p, k

    def matmul(self, n, a, b):
        if a == "V" and b == "V" or a == "GV" and b == "V": return f"{self.x(n.left, 'V', 90)}.dot({self.x(n.right, 'V')})", 90, "F"
        if isinstance(n.left, ast.Attribute) and n.left.attr == "T" and self.ty(n.left.value) == "M" and (b in ("V", "GV") or isinstance(n.right, (ast.Tuple, ast.List))): return f"{self.x(n.left.value, None, 90)}.inv({self.x(n.right, 'V')})", 90, "V"
        if a == "M" and (b in ("V", "GV") or isinstance(n.right, (ast.Tuple, ast.List))): return f"{self.x(n.left, 'M', 70)} * {self.x(n.right, 'V', 71)}", 70, "V"
        if a == "M" and b == "M": return f"{self.x(n.left, 'M', 70)} * {self.x(n.right, 'M', 71)}", 70, "M"
        if a in ("V", "GV") and b == "M": return f"{self.x(n.right, 'M', 90)}.inv({self.x(n.left, 'V')})", 90, "V"
        if isL(a) and isL(b) and a[1] in ("F", "I"): return f"{self.x(n.left, None, 90)}.iter().zip(&{self.x(n.right, None, 90)}).map(|(a, b)| a * b).sum::<f64>()", 90, "F"
        if isL(a) and a[1] == "V": return self.each(n, self.raw(n))
        raise No("@")

    # an array computed element by element
    ELEM = (ast.BinOp, ast.UnaryOp)

    def leaves(self, n, out):
        """Replace the arrays in an elementwise expression by names of their elements."""
        t = self.ty(n)
        if not isL(t):
            if any(isinstance(q, ast.Call) and isinstance(q.func, ast.Attribute) and self.ty(q.func.value) == "R" for q in ast.walk(n)): raise No("one random number for the whole array")
            return n
        c = None
        if isinstance(n, ast.BinOp) and not isinstance(n.op, ast.MatMult): c = ast.BinOp(self.leaves(n.left, out), n.op, self.leaves(n.right, out))
        elif isinstance(n, ast.BinOp): c = ast.BinOp(self.leaves(n.left, out), n.op, n.right)
        elif isinstance(n, ast.UnaryOp): c = ast.UnaryOp(n.op, self.leaves(n.operand, out))
        elif isinstance(n, ast.Compare): c = ast.Compare(self.leaves(n.left, out), n.ops, [self.leaves(q, out) for q in n.comparators])
        elif isinstance(n, ast.Call):
            f = u(n.func).split(".")
            fn = f[-1]
            if f[0] in ("np", "math") and (fn in NPF or fn in NP2 or fn in ("clip", "where")) or fn in ("smax", "smin") or fn == "interp" and isL(self.ty(n.args[0])) and False: c = ast.Call(n.func, [self.leaves(q, out) for q in n.args], n.keywords)
            elif fn == "interp": c = ast.Call(n.func, [self.leaves(n.args[0], out), *n.args[1:]], n.keywords)
            elif self.ty(n.func) in ("N2", "N3", "Pchip", "Fn") and n.args and all(isL(self.ty(q)) or flat(self.ty(q)) == "F" for q in n.args) and any(isL(self.ty(q)) for q in n.args): c = ast.Call(n.func, [self.leaves(q, out) for q in n.args], n.keywords)
            elif fn in ("array", "asarray") and f[0] == "np" and len(n.args) and not isinstance(n.args[0], (ast.List, ast.Tuple, ast.ListComp)): return self.leaves(n.args[0], out)
            elif fn == "astype": return self.leaves(n.func.value, out)
        if c is None:
            if isinstance(n, (ast.Tuple, ast.List)) and len(n.elts) == 3 and t[1] in ("F", "I"): return n
            k = u(n)
            if k not in out:
                q = f"e{len(out)}_"
                out[k] = (q, n, flat(t[1]) if isinstance(t[1], str) else t[1])
            return ast.copy_location(ast.Name(out[k][0], ast.Load()), n)
        c = ast.copy_location(c, n)
        c._t = "F" if t[1] in ("I", "?") else t[1]
        return c

    def each(self, n, t):
        c, it, _ = self.each_it(n)
        return f"{it}.map({c}).collect::<Vec<_>>()", 90, t if isL(t) else ("A", "F")

    def each_it(self, n):
        out = {}
        e = self.leaves(n, out)
        if not out or isinstance(e, ast.Name) and e.id in [q[0] for q in out.values()]: raise No("array " + u(n)[:40])
        its = [(self.fresh("t w q a b h g m n0") if False else None, *q) for q in out.values()]
        env = {}
        s = self.push(e, None, "map")
        pats, code = [], []
        for i, (_, q, node, t) in enumerate(its):
            code.append(self.iter_(node))
        for i, (_, q, node, t) in enumerate(its):
            s["names"][q] = nm = self.fresh("t w q a b h g m")
            s["env"][q] = t
            pats.append(nm)
        class R(ast.NodeTransformer): pass
        el = self.raw(n)
        want = "V" if isL(el) and el[1] == "V" else "F" if not isL(el) or el[1] in ("F", "I") else None
        body = self.x(e, want)
        self.scopes.pop()
        it, pat = code[0], pats[0]
        for c, q in zip(code[1:], pats[1:]): it, pat = f"{it}.zip({c})", f"({pat}, {q})"
        return f"|{pat}| {body}", it, want

    # an iterator over the elements of a list, by value
    def iter_(self, n, want=None):
        t = self.ty(n)
        el = want or (t[1] if isL(t) else None)
        if isinstance(n, ast.Call):
            f = u(n.func)
            if f == "range": return self.range_(n)
            if f == "enumerate":
                a = self.iter_(n.args[0], want[1][1] if isT(want) else None)
                st = n.args[1:] or [k.value for k in n.keywords]
                return self.wrap(a, 5 if a.startswith("0..") else 90, 90) + (f".zip({self.x(st[0], 'I')}..).map(|(a, i)| (i, a))" if st else ".enumerate()")
            if f == "zip":
                ws = want[1] if isT(want) else [None] * len(n.args)
                its = [self.iter_(q, w_) for q, w_ in zip(n.args, ws)]
                r = self.wrap(its[0], 5 if ".." in its[0] and "(" not in its[0] else 90, 90)
                if r.endswith("\x01"): r = r[:-1] + ".into_iter()"
                for q in its[1:]: r = f"{r}.zip({q})"
                if len(its) > 2: r += ".map(|" + self.nest(list("abcdefgh")[:len(its)]) + "| (" + ", ".join(list("abcdefgh")[:len(its)]) + "))"
                return r
            if f in ("config.fdm_pick", "fp", "pick") and all(isinstance(q, ast.Tuple) for q in n.args):
                el = el or self.common([self.ty(e) for q in n.args for e in q.elts])
                return f"{self.cfg()}.choose({', '.join(self.list_(q.elts, ('L', el))[0] for q in n.args)}).into_iter()"
            if f in ("config.fdm_pick", "fp", "pick") and isinstance(n.args[0], (ast.Tuple, ast.List)): return self.x(n, None, 90) + ".into_iter()"
            if f.endswith((".values", ".items")) and isinstance(n.func.value, ast.Name):
                d = n.func.value
                q = pairs(self.ty(d)) if isinstance(self.ty(d), tuple) else None
                if q: return self.x(d) + (".0.into_iter()" if f.endswith("values") else f".0.into_iter().zip([-1.0, 1.0]).map(|(a, s)| (s, a))")
            if f == "reversed": return self.iter_(n.args[0], want) + ".rev()"
            if f == "np.linspace" and self.ty(n.args[0]) == "V" and self.raw(n) in (("A", "V"), ("L", "V")) and len(n.args) == 3 and not n.keywords:
                self.use("geom::linspace")
                return f"linspace(0.0, 1.0, {self.x(n.args[2], 'I')}).map(|t| {self.x(n.args[0], 'V', 90)}.lerp({self.x(n.args[1], 'V')}, t))"
            if f == "np.linspace":
                self.use("geom::linspace")
                a = self.args(n, "a:F b:F n:I=50 endpoint:X=1")
                if a[3] == "false": return f"(0..{a[2]}).map(|i| {self.num(a[0])} + ({a[1]} - {self.num(a[0])}) * i as f64 / {self.asf(a[2])})" if a[0] not in ("0.0",) else f"(0..{a[2]}).map(|i| {self.paren(a[1])} * i as f64 / {self.asf(a[2])})"
                return f"linspace({a[0]}, {a[1]}, {a[2]})"
            if f == "np.arange":
                a = [self.x(q, "F") for q in n.args]
                if len(a) == 1: a = ["0.0", a[0]]
                return f"{self.use('kits::common::arange')}({', '.join(a + ['1.0'] * (3 - len(a)))})"
            if f in ("list", "np.array", "np.asarray", "tuple") and n.args and not (isinstance(n.args[0], (ast.List, ast.Tuple)) and f != "list"): return self.iter_(n.args[0], want)
            if f == "sorted" and len(n.args) == 1 and not n.keywords:
                return "{ let mut s = " + self.x(n.args[0], ("L", "F")) + "; s.sort_by(f64::total_cmp); s }.into_iter()"
        if isinstance(n, (ast.Tuple, ast.List)) and not any(isinstance(q, ast.Starred) for q in n.elts):
            if el is None and isT(t): el = self.common([self.ty(q) for q in n.elts])
            if el is None and t == "V": el = "F"
            return self.array(n.elts, "BP" if el == "P" else flat(el) if el else None) + "\x01"
        if isinstance(n, ast.Subscript) and isinstance(n.slice, ast.Slice) and isinstance(n.value, (ast.Tuple, ast.List)) and n.slice.lower is None and n.slice.step is None:
            return self.iter_(n.value, want) + f".take({self.x(n.slice.upper, 'I')})"
        if isinstance(n, ast.Subscript) and isinstance(n.slice, ast.Slice) and isL(self.ty(n.value)):
            s, b = n.slice, self.x(n.value, None, 90)
            if s.step is not None:
                k = u(s.step)
                if s.lower is None and s.upper is None: return f"{b}.iter().rev().copied()" + ("" if k == "-1" else f".step_by({k[1:]})") if k[0] == "-" else f"{b}.iter().copied().step_by({self.x(s.step, 'I')})"
                if k[0] != "-": return f"{b}[{self.span(n)}].iter().copied().step_by({self.x(s.step, 'I')})"
                raise No("slice step")
            return f"{b}[{self.span(n)}].iter()" + (".copied()" if copyable(self.ty(n.value)[1]) else "")
        if isinstance(n, (ast.ListComp, ast.GeneratorExp)):
            r = self.comp(n, want, False)
            return r
        if isL(t) and t[0] == "L" and isinstance(n, ast.BinOp) and isinstance(n.op, ast.Add):  # Python lists: one after the other
            return self.wrap(self.iter_(n.left, want), 90, 90).replace("\x01", ".into_iter()") + f".chain({self.iter_(n.right, want)})"
        if isL(t) and (t[0] == "A" or isinstance(n, ast.BinOp)) and isinstance(n, (ast.BinOp, ast.UnaryOp, ast.Call)):
            try:
                c, it, _ = self.each_it(n)
                return f"{it}.map({c})"
            except No: pass
        if isinstance(n, ast.IfExp):
            tt = ("L", el or "F")
            return f"(if {self.x(n.test, 'B')} {{ {self.x(n.body, tt)} }} else {{ {self.x(n.orelse, tt)} }}).into_iter()"
        if t == "V": return self.x(n, None, 90) + ".0.into_iter()"
        if isT(t) and isinstance(n, (ast.Name, ast.Subscript)) and all(self.settle(q) == self.settle(t[1][0]) for q in t[1]): b = self.x(n, None, 90); return "[" + ", ".join(f"{b}.{i}" for i in range(len(t[1]))) + "]\x01"
        if t == "GV" : raise No("grid points")
        if not isL(t): raise No("iterate over " + str(t))
        c, p = self.e(n)
        if t[1] in ("OP", "P") and isinstance(n, ast.Name) and not self.byref(n): return c + ".into_iter()"
        if isinstance(n, (ast.Name, ast.Attribute, ast.Subscript)) or c in self.consts: return c + (".iter().copied()" if copyable(t[1]) else ".iter()")
        return self.wrap(c, p, 90) + ".into_iter()"

    def paren(self, c): return c if re.fullmatch(r"[\w.]+", c) else f"({c})"
    def num(self, c): return c if re.fullmatch(r"[\w.]+", c) else f"({c})"
    def asf(self, c): return c + ".0" if c.isdigit() else (c if re.fullmatch(r"[\w.()]+", c) else f"({c})") + " as f64"

    def nest(self, q):
        r = q[0]
        for a in q[1:]: r = f"({r}, {a})"
        return r

    def common(self, ts):
        r = "?"
        for t in ts: r = join(r, t)
        return "F" if r == "I" else None if r == "?" else r

    def array(self, elts, el):
        return "[" + ", ".join(self.x(q, el) for q in elts) + "]"

    def range_(self, n):
        a = n.args
        if len(a) == 1: return f"0..{self.x(a[0], 'I', 6)}"
        neg = lambda q: isinstance(q, ast.UnaryOp)
        lo, hi = (self.x(q, "I" if not (neg(a[0]) or neg(a[1])) else None, 6) for q in a[:2])
        if len(a) == 3:
            k = self.x(a[2], "I") if not neg(a[2]) else None
            if k is None: raise No("range going down")
            return f"({lo}..{hi}).step_by({k})"
        return f"{lo}..{hi}"

    def span(self, n):
        s, L_ = n.slice, self.x(n.value, None, 90) + ".len()"
        end = lambda q: "" if q is None else f"{L_} - {-ast.literal_eval(q)}" if isinstance(q, ast.UnaryOp) and isinstance(q.operand, ast.Constant) else self.x(q, "I")
        return f"{end(s.lower)}..{end(s.upper)}"

    def pattern(self, tg, t, lit=None):
        if t == "GV": t = "V"
        # binds the names of a loop or an assignment
        if isinstance(tg, ast.Name): return self.bind(tg.id, t if t not in ("G",) else "F") if tg.id != "_" else "_"
        if isinstance(tg, (ast.Tuple, ast.List)):
            k = len(tg.elts)
            if t == "V" or isL(t):
                r = "[" + ", ".join(self.pattern(q, "F" if t == "V" else t[1]) for q in tg.elts) + "]"
                return f"V3({r})" if t == "V" else r
            if t == "M": raise No("rows of a matrix")
            if isinstance(t, tuple) and t[0] == "AR": return "[" + ", ".join(self.pattern(q, "F") for q in tg.elts) + "]"
            if not isT(t): t = ("T", ("?",) * k)
            return "(" + ", ".join(self.pattern(q, a) for q, a in zip(tg.elts, t[1])) + ")"
        if isinstance(tg, ast.Starred): raise No("starred")
        raise No("target")

    def counts(self, name, body):
        """Whether the integer is used as a count or an index in the statements."""
        for s in body:
            for n in ast.walk(s):
                bad = []
                if isinstance(n, ast.Call):
                    f = u(n.func)
                    if f == "range": bad = n.args
                    elif f == "np.linspace": bad = n.args[2:3]
                    elif isinstance(n.func, ast.Name):
                        ps = self.sig_of(n)
                        if ps: bad = [a for a, q in zip(n.args, ps) if q[1] in ("I",)] + [k.value for k in n.keywords for q in ps if q[0] == k.arg and q[1] == "I"]
                elif isinstance(n, ast.Subscript) and not isinstance(n.slice, ast.Slice) and (isL(self.raw(n.value)) or isT(self.raw(n.value)) or isL(self.ty(n.value)) or self.raw(n.value) in ("GV", "G") and self.ty(n.value) != "V"): bad = [n.slice]
                elif isinstance(n, ast.BinOp) and isinstance(n.op, ast.Mult) and isinstance(n.left, ast.List): bad = [n.right]
                if any(isinstance(q, ast.Name) and q.id == name for a in bad for q in ast.walk(a)): return True
        return False

    def sig_of(self, n):
        i = n.func.id
        if i in self.funcs: return [(p, t, d) for p, _, t, d in self.sig(i).params]
        for s in reversed(self.scopes):
            if i in s.get("fns", {}): return [(p, t, d) for p, _, t, d in s["fns"][i].params]
        k = KIT.get(self.imports.get(i))
        if k: return [(q.split(":")[0], q.split(":")[1].split("=")[0], None) for q in k[1].split() if q != "cfg"]

    def itype(self, it, tg, body):
        """Type of the elements of what a loop runs over, with the integers that count told from those that do not."""
        t = None
        if isinstance(it, ast.Call):
            f = u(it.func)
            if f == "range": return "J1" if any(isinstance(q, ast.UnaryOp) for q in it.args) else "I"
            if f == "enumerate": return ("T", ("I", self.itype(it.args[0], tg.elts[1], body) if isinstance(tg, ast.Tuple) else "?"))
            if f == "zip" and isinstance(tg, ast.Tuple): return ("T", tuple(self.itype(a, q, body) for a, q in zip(it.args, tg.elts)))
            if f in ("list", "tuple", "reversed"): return self.itype(it.args[0], tg, body)
        if isinstance(it, ast.Subscript) and isinstance(it.value, (ast.Tuple, ast.List)): return self.itype(it.value, tg, body)
        if isinstance(it, ast.Call) and u(it.func) in ("config.fdm_pick", "fp", "pick") and isinstance(it.args[0], (ast.Tuple, ast.List)): return join(*(self.itype(q, tg, body) if q.elts else "?" for q in it.args[:2]))
        if isinstance(it, ast.Call) and u(it.func).endswith((".values", ".items")) and isinstance(self.ty(it.func.value), tuple) and pairs(self.ty(it.func.value)):
            q = pairs(self.ty(it.func.value))
            return q if u(it.func).endswith("values") else ("T", ("F", q))
        if isinstance(it, (ast.Tuple, ast.List)) and it.elts: t = self.common([self.ty(q) if not isinstance(q, ast.Tuple) else ("T", tuple(map(self.ty, q.elts))) for q in it.elts])
        elif isinstance(it, ast.IfExp): return join(*(self.itype(q, tg, body) if getattr(q, "elts", 1) else "?" for q in (it.body, it.orelse)))
        else:
            t = self.ty(it)
            t = t[1] if isL(t) else "F" if t == "V" else self.common(t[1]) if isT(t) else None
        if t is None: t = "?"
        if isinstance(tg, ast.Tuple) and t == "V" and isinstance(it, (ast.Tuple, ast.List)) and all(isinstance(q, ast.Tuple) for q in it.elts): t = ("T", tuple(self.common([self.ty(q.elts[i]) for q in it.elts]) if False else join(self.ty(it.elts[0].elts[i]), self.ty(it.elts[-1].elts[i])) for i in range(3)))
        ints = isinstance(it, (ast.Tuple, ast.List)) and it.elts

        def fix(t, tg, vals):
            if isinstance(tg, ast.Name):
                if ints and flat(t) == "F" and all(isinstance(q, ast.Constant) and isinstance(q.value, int) for q in vals) and self.counts(tg.id, body): return "I"
                return "F" if t in ("I", "G") else t
            if isinstance(tg, ast.Tuple) and isT(t) and len(t[1]) == len(tg.elts):
                return ("T", tuple(fix(a, q, [w.elts[i] for w in vals if isinstance(w, ast.Tuple) and len(w.elts) > i]) for i, (a, q) in enumerate(zip(t[1], tg.elts))))
            return t
        return fix(t, tg, it.elts if ints else [])

    def suffixed(self, it, pat, body):
        """Give the first number of a literal list its type where a method of it is called."""
        lit = it.endswith("\x01") or "\x01" in it
        if "\x01" not in it: return it
        names = re.findall(r"\w+", pat)
        need = [q for q in names if re.search(rf"(?<![\w.]){q}\.[a-z]", body)]
        i = it.index("\x01")
        if need and re.match(r"\[-?\d[\d.]*[,\]]", it) and "(" not in pat: it = re.sub(r"^\[(-?\d[\d.]*)", r"[\1_f64", it)
        elif need and it.startswith("[("):
            tgt = re.findall(r"\w+|\(|\)", pat)
            depth, k = 0, 0
            top = pat[1:-1].split(", ") if pat.startswith("(") else []
            m = self.close(it, 1)
            els = self.split(it[2:m])
            for j, q in enumerate(top):
                if q in need and j < len(els) and re.fullmatch(r"-?\d[\d.]*", els[j]): els[j] += "_f64"
            it = "[(" + ", ".join(els) + it[m:]
        return it.replace("\x01.", ".into_iter().").replace("\x01", "")

    def close(self, s, i):
        d = 0
        for j in range(i, len(s)):
            d += (s[j] in "([{") - (s[j] in ")]}")
            if d == 0: return j

    def split(self, s):
        out, d, a = [], 0, ""
        for c in s:
            if c == "," and d == 0: out.append(a.strip()); a = ""; continue
            d += (c in "([{") - (c in ")]}"); a += c
        return out + [a.strip()] if a.strip() else out

    def fails(self, n):
        """Whether the expression needs `?`."""
        for q in ast.walk(n):
            if isinstance(q, ast.Call):
                if isinstance(q.func, ast.Attribute) and (q.func.attr == "surface_point" and not isO(self.raw(q)) or q.func.attr == "to_manifold"): return True
                if isinstance(q.func, ast.Name) and (q.func.id == "textured_base" or q.func.id in self.funcs and self.sig(q.func.id).fail or (KIT.get(self.imports.get(q.func.id)) or ("",))[2:] == ("Result",)): return True
        return False

    def comp(self, n, want=None, collect=True):
        g = n.generators
        self.push(n, None, "comp")
        try:
            t = self.raw(n)
            el = want or (t[1] if isL(t) else None)
            if el is None or el == "?" or isinstance(n, ast.GeneratorExp): el = want
            if el == "P": el = "BP"
            if el == "I" and not self.isint(n.elt): el = "F"
            if len(g) == 1 and not self.fails(n) :
                et = self.itype(g[0].iter, g[0].target, [ast.Expr(n.elt), *map(ast.Expr, g[0].ifs)])
                it = self.iter_(g[0].iter, et if et != "?" else None)
                pat = self.pattern(g[0].target, et)
                flat_ = [q.left.id for c in g[0].ifs for q in (c.values if isinstance(c, ast.BoolOp) and isinstance(c.op, ast.And) else [c]) if isinstance(q, ast.Compare) and isinstance(q.ops[0], ast.IsNot) and isinstance(q.left, ast.Name) and isO(self.ty(q.left)) and u(q.comparators[0]) == "None"]
                if flat_ and all(isO(self.lookup(i)) for i in flat_):
                    for i in flat_: self.scopes[-1]["env"][i] = self.lookup(i)[1]
                    more = [q for c in g[0].ifs for q in (c.values if isinstance(c, ast.BoolOp) and isinstance(c.op, ast.And) else [c]) if not (isinstance(q, ast.Compare) and isinstance(q.ops[0], ast.IsNot))]
                    body = self.x(n.elt, el if el not in ("?", None) and not isO(el) else None)
                    if el == "BP": body = f"Box::new({body}) as Box<dyn Prim>"; self.use("sdf::Prim")
                    test = " && ".join(self.x(q, "B", 21) for q in more)
                    it = it.replace("\x01", "")
                    if it.startswith("["): it += ".into_iter()"
                    if re.match(r"[\w.()]+( as f64)?\.\.", it) and not it.startswith("("): it = f"({it})"
                    if pat == body and not test: r = f"{it}.flatten()"
                    else: r = f"{it}.filter_map(|{pat}| {{ " + "".join(f"let {self.rn(i)} = {self.rn(i)}?; " for i in flat_) + (f"({test}).then(|| {body})" if test else f"Some({body})") + " })"
                    return r + (".collect::<Vec<_>>()" if collect else "")
                conds = [self.x(q, "B") for q in g[0].ifs if not (isinstance(q, ast.Compare) and isinstance(q.ops[0], ast.IsNot) and u(q.comparators[0]) == "None")]
                body = self.x(n.elt, el if el != "?" else None)
                if el == "BP": body = body if body.startswith("Box::new(") else f"Box::new({body})"; body += " as Box<dyn Prim>"; self.use("sdf::Prim")
                pat, body = self.mutpat(pat), body
                it = self.suffixed(it, pat, body + " ".join(conds))
                if re.match(r"[\w.()]+( as f64)?\.\.", it) and not it.startswith("("): it = f"({it})"
                if it.startswith("["): it += ".into_iter()"
                if conds: it += f".filter(|{'&' if copyable(et) else ''}{pat}| {' && '.join(conds)})"
                r = it if body == pat else f"{it}.map(|{pat}| {body})"
                return r + (".collect::<Vec<_>>()" if collect else "")
            out = self.fresh("list out pts_ row")
            self.scopes[-1]["names"]["\x02"] = out
            code, end = f"{{ let mut {out} = Vec::new(); ", ""
            heads = []
            for q in g:
                et = self.itype(q.iter, q.target, [ast.Expr(n.elt), *map(ast.Expr, q.ifs), *[ast.Expr(r.iter) for r in g]])
                it = self.iter_(q.iter, et if et != "?" else None)
                heads.append((it, self.pattern(q.target, et), [self.x(c, "B") for c in q.ifs]))
            body = f"{out}.push({self.x(n.elt, el if el != '?' else None)});"
            for it, pat, conds in reversed(heads):
                if conds: body = f"if {' && '.join(conds)} {{ {body} }}"
                body = f"for {self.mutpat(pat)} in {self.suffixed(it, pat, body)} {{ {body} }}"
            return code + body + f" {out} }}" + ("" if collect else ".into_iter()")
        finally: self.scopes.pop()

    def mutpat(self, p): return p

    def e_ListComp(self, n, w):
        t = self.raw(n)
        c = self.comp(n, w[1] if isL(w) and w[1] != "?" else None)
        return c, 90 if c[0] != "{" else 100, t if isL(t) else w if isL(w) else ("L", "?")

    def e_GeneratorExp(self, n, w): raise No("generator")

    def e_Lambda(self, n, w):
        return self.closure(n, [ast.copy_location(ast.Return(n.body), n.body)], w)

    def e_Attribute(self, n, w):
        if n.attr in ("c", "T", "U", "S", "r") and self.ty(n.value) == "P" and isL(self.raw(n)):  # of a Loft
            return self.x(n.value, None, 90) + "." + n.attr.lower(), 90, ("L", "V")
        a, s = n.attr, u(n)
        if s in ("math.pi", "np.pi"): return self.pi("PI"), 100, "F"
        if s in ("math.tau",): return self.pi("TAU"), 100, "F"
        if s == "config.FDM": return self.cfg() + ".fdm", 90, "B"
        if isinstance(n.value, ast.Name) and n.value.id == "self" and any(q["kind"] in ("class", "method") for q in self.scopes):
            t = self.fields.get(a, "?")
            return "self." + self.field(a), 90, t
        t = self.ty(n.value)
        if t == "OpList" and a == "ops": return self.x(n.value), 100, ("L", "OP")
        if t == "Local": return f"{self.x(n.value, None, 90)}.{a.lower()}", 90, {"c": "V", "R": "M", "s": "F"}[a]
        if t == "Field" and a == "d" and any(q["kind"] == "map" and q["dist"] for q in self.scopes) and u(n.value) == self.df: return next(q["dist"] for q in reversed(self.scopes) if q["dist"]), 100, "F"
        if t == "Field": return f"{self.x(n.value, None, 90)}.{a}", 90, {"h": "F", "lo": "V"}.get(a, "?")
        if t == "P" and a in ("zb", "zt", "o0", "o1"): return f"{self.x(n.value, None, 90)}.{ {'zb': 'z_bot', 'zt': 'z_top', 'o0': 'open.0', 'o1': 'open.1'}[a]}", 90, "F"
        if t == "P" and re.fullmatch("[a-z][a-z0-9]*", a) and self.raw(n) in ("V", "F"): return f"{self.x(n.value, None, 90)}.{a}", 90, self.raw(n)
        raise No("attribute " + a)

    def pi(self, c):
        self.uses.add("std::f64::consts::" + c)
        return c

    def e_Subscript(self, n, w):
        c = n.value  # f.sample([p])[0]
        if u(n.slice) == "0" and isinstance(c, ast.Call) and isinstance(c.func, ast.Attribute) and c.func.attr == "sample" and self.ty(c.func.value) == "Field" and isinstance(c.args[0], ast.List) and len(c.args[0].elts) == 1:
            return f"{self.x(c.func.value, None, 90)}.sample({self.x(c.args[0].elts[0], 'V')})", 90, "F"
        s, t, b = n.slice, self.ty(n.value), n.value
        if u(b) == "np.r_":
            m = re.search(r"np\.cumsum\((?:np\.linalg\.norm\(np\.diff\((?:np\.(?:array|asarray)\()?(\w+)\)?, axis=0\), axis=1\)|\[np\.linalg\.norm\(b - a\) for a, b in zip\((\w+)\[:-1\], \2\[1:\]\)\])\)", u(s))
            if m: return f"{self.use('kits::common::arclen')}({self.slice_arg(ast.Name(m[1] or m[2], ast.Load()), 'V')})", 90, ("A", "F")
            ps = s.elts if isinstance(s, ast.Tuple) else [s]
            return self.concat([self.x(q, ("A", "F")) if isL(self.ty(q)) else f"vec![{self.x(q, 'F')}]" for q in ps], ("A", "F"))
        if t == "OP" and isinstance(s, ast.Constant): return self.x(b, None, 90) + {1: ".prim", 2: ".k"}[s.value], 90, "P" if s.value == 1 else "F"
        if t == "PO": return f"{self.x(b, None, 90)}.{s.value.lower()}", 90, "V" if s.value not in ("scale", "head_scale") else "F"
        if isinstance(b, ast.Name) and b.id == "META":
            if s.value == "diam": self.diam = True; return "DIAM", 100, "F"
            return self.lit(self.values[0][0]["META"][s.value], "F"), 100, "F"
        if t == "J":
            keys = s.elts if isinstance(s, ast.Tuple) else [s]
            c = f"{self.x(b, None, 90)}.{keys[0].value.lower()}"
            return c + (f"[{self.x(keys[1], 'F')}]" if len(keys) > 1 else ""), 90, self.raw(n)
        if isinstance(b, ast.Name) and b.id in self.state and isinstance(t, tuple) and t[0] == "D" and not pairs(t): return f"{self.st()}.{self.snake(b.id)}_{self.snake(str(s.value))}" if False else f"{self.st()}.{self.snake(str(s.value))}", 90, t[1].get(getattr(s, "value", None), "?")
        if isinstance(t, tuple) and t[0] == "D" and pairs(t): return f"{self.x(b, None, 90)}[{self.x(s, 'F')}]", 90, pairs(t)
        if t in ("G", "GB", "GV") and self.masky(s): return self.e(b, w) + (t,)
        neg = isinstance(s, ast.UnaryOp) and isinstance(s.op, ast.USub) and isinstance(s.operand, ast.Constant)
        B = self.x(b, None, 90)
        if t == "M":
            if isinstance(s, ast.Tuple):
                i, j = s.elts
                if isinstance(i, ast.Slice) and isinstance(j, ast.List):
                    self.use("geom::M3")
                    return (f"M3([0, 1, 2].map(|i| {B}.0[[{', '.join(str(q.value) for q in j.elts)}][i]]))" if len(B) > 12 else "M3([" + ", ".join(f"{B}.0[{q.value}]" for q in j.elts) + "])"), 90, "M"
                if isinstance(i, ast.Slice): return f"{B}.0[{self.x(j, 'I')}]", 90, "V"
                if not isinstance(j, ast.Slice): return f"{B}.0[{self.x(j, 'I')}][{self.x(i, 'I')}]", 90, "F"
            if not isinstance(s, (ast.Slice, ast.Tuple)): i = self.x(s, "I"); return f"v({B}.0[0][{i}], {B}.0[1][{i}], {B}.0[2][{i}])", 90, "V"
            raise No("part of a matrix")
        if t in ("V", "GV"):
            if isinstance(s, ast.Slice) and u(s) == ":2": return f"[{B}[0], {B}[1]]", 100, ("AR", 2)
            if isinstance(s, ast.Tuple) and self.masky(ast.Tuple(s.elts[:-1])): s = s.elts[-1]
            if isinstance(s, ast.Constant): return f"{B}[{s.value}]", 90, "F"
            if neg: return f"{B}[{3 - s.operand.value}]", 90, "F"
            if not isinstance(s, (ast.Slice, ast.List)): return f"{B}[{self.x(s, 'I')}]", 90, "F"
            if isinstance(s, ast.Slice) and u(s) == "1:": return f"[{B}[1], {B}[2]]", 100, ("AR", 2)
            if isinstance(s, ast.List) and len(s.elts) == 3: return "v(" + ", ".join(f"{B}[{q.value}]" for q in s.elts) + ")", 90, "V"
            raise No("part of a point")
        if isT(t) and not isinstance(s, (ast.Constant, ast.UnaryOp, ast.Slice)) and len({self.settle(q) for q in t[1]}) == 1:
            el = self.settle(t[1][0])
            if isinstance(b, ast.Call) and u(b.func) in ("config.fdm_pick", "fp", "pick"): return f"{self.cfg()}.choose({', '.join(self.x(q, ('L', el)) for q in b.args)})[{self.x(s, 'I')}]", 90, el
            if isinstance(b, ast.Tuple): return f"{self.array(b.elts, el)}[{self.x(s, 'I')}]", 90, el
        if isT(t):
            i = s.value if isinstance(s, ast.Constant) else len(t[1]) - s.operand.value if neg else None
            if i is None: raise No("item of a tuple")
            return f"{B}.{i}", 90, t[1][i]
        if isinstance(t, tuple) and t[0] == "AR": return f"{B}[{self.x(s, 'I') if not neg else t[1] - s.operand.value}]", 90, "F"
        if isL(t):
            if isinstance(s, ast.Tuple):
                i, j = s.elts
                if isinstance(i, ast.Slice) and u(i) == ":" and isinstance(j, ast.Constant) and isT(t[1]): return f"{B}.iter().map(|r| r.{j.value % len(t[1][1])}).collect::<Vec<_>>()", 90, ("A", "F")
                if isinstance(i, ast.Slice) and u(i) == ":" and not isinstance(j, ast.Slice): return f"{B}.iter().map(|r| r[{self.x(j, 'I')}]).collect::<Vec<_>>()", 90, ("A", "F")
                if not isinstance(i, ast.Slice) and not isinstance(j, ast.Slice):
                    i = f"{B}.len() - {i.operand.value}" if isinstance(i, ast.UnaryOp) else self.x(i, "I")
                    return f"{B}[{i}][{self.x(j, 'I')}]", 90, "F"
                raise No("part of a table")
            if isinstance(s, ast.Slice): return self.iter_(n) + ".collect::<Vec<_>>()" if s.step is not None else f"{B}[{self.span(n)}].to_vec()", 90, t
            if neg: return f"{B}[{B}.len() - {s.operand.value}]", 90, t[1]
            for sc in reversed(self.scopes):  # a whole number kept as f64
                if isinstance(s, ast.Name) and s.id in sc["env"] and sc["env"][s.id] == "F": return f"{B}[{self.rn(s.id)} as usize]", 90, t[1]
            return f"{B}[{self.x(s, 'I')}]", 90, t[1]
        raise No("subscript of " + str(t))

    def masky(self, s):
        if isinstance(s, ast.Tuple): return all(self.masky(q) for q in s.elts)
        return isinstance(s, ast.Slice) or isinstance(s, ast.Constant) and s.value is None or u(s) == "..." or self.ty(s) in ("GB",) or u(s) in ("None", "np.newaxis") or isinstance(s, ast.Name) and self.lookup(s.id) == "mask"

    # ---- calls
    def args(self, n, sig, env=None):
        """Code of the arguments in the order of the parameters of a signature."""
        ps = [q for q in sig.split() if q != "cfg"]
        names = [q.split(":")[0] for q in ps]
        given = {}
        for q, a in zip(names, n.args):
            if isinstance(a, ast.Starred): raise No("starred arguments")
            given[q] = a
        if len(n.args) > len(names): raise No("more arguments than parameters")
        for k in n.keywords:
            if k.arg not in names: raise No(f"parameter {k.arg}")
            given[k.arg] = k.value
        out, codes = [], {}
        for q in sig.split():
            if q == "cfg":
                out.append("&" + self.cfg() if "self" in self.cfg() else "cfg"); continue
            nm, rest = q.split(":", 1)
            if rest == "skip": continue
            t, _, d = rest.partition("=")
            if not d and nm not in given and t == "J": raise No("no joints")
            if nm in given and not (u(given[nm]) == "None" and d): c = self.arg(given[nm], t)
            elif not d: raise No(f"no value for {nm}")
            elif d in codes: c = codes[d]
            else:
                c = d.replace(",", ", ")
                for f in ("UP", "M3", "v"):
                    if re.match(rf"[(]*{f}\b", d): self.use("geom::" + f)
            codes[nm] = c
            out.append(c)
        return out

    def arg(self, a, t):
        if t in ("F", "I", "U", "B", "V", "M", "S"):
            if t == "M": self.use("geom::M3")
            return self.x(a, t)
        if t == "Local" and isinstance(a, ast.Name) and self.lazy(a.id): return "*" + self.x(a)
        if t in ("LV", "LF"): return self.slice_arg(a, "V" if t == "LV" else "F")
        if t == "oLF": return self.x(a, ("L", "F"))
        if t == "unit": c = self.x(a, "V", 90); return c if c.endswith(".unit()") or c == "UP" else c + ".unit()"
        if t in ("f", "mf"): return self.field_arg(a, t == "mf")
        if t == "own": return self.x(a)
        if t == "J": c = self.x(a); return c if self.byref(a) else "&" + c
        if t == "ref": c = self.x(a); return c if self.byref(a) else "&" + c
        if t == "R": return self.rng_arg(a)
        if t == "P": return self.prim(a)
        if t == "LP": return self.x(a, ("L", "P"))
        if t == "hair":
            return "false" if u(a) in ("'none'", "None", "False") else "true"
        if t == "cut": return "true" if u(a) == "'sub'" else "false" if u(a) == "'add'" else self.x(a) + ' == "sub"'
        if t == "arc":
            if isinstance(a, ast.Tuple): return "Some((" + ", ".join(self.x(q, "F") for q in a.elts) + "))"
            return self.x(a, ("O", ("T", ("F", "F"))))
        if t == "XY" and isT(self.ty(a)) and isinstance(a, ast.Name): c = self.x(a); return f"[{c}.0, {c}.1]"
        if t == "XY":
            if isinstance(a, (ast.Tuple, ast.List)): return "[" + ", ".join(self.x(q, "F") for q in a.elts[:2]) + "]"
            c = self.x(a, None, 90)
            return c if c[0] == "[" else f"[{c}[0], {c}[1]]"
        if t == "radii":
            ty = self.ty(a)
            return self.slice_arg(a, "F") if isL(ty) or ty == "V" else f"&[{self.x(a, 'F')}]"
        if t in ("D3",):
            c = self.x(a)
            return c if self.byref(a) else "&" + c
        if t in ("C3", "W"): return self.fn_arg(a, 1)
        if t in ("BF1", "BF2", "OBF1", "Fl"):
            if u(a) == "None": return "None"
            c = self.fn_arg(a, 2 if t == "BF2" else 0)
            if t == "Fl": return c
            c = f"Box::new({c})"
            return f"Some({c})" if t[0] == "O" else c
        if t == "Lclear":
            if isinstance(a, (ast.List, ast.Tuple)): return "&[" + ", ".join(self.x(q, ("T", ("V", "F"))) for q in a.elts) + "]"
            return "&" + self.x(a, ("L", ("T", ("V", "F"))))
        if t == "Lcaps": 
            if isinstance(a, (ast.List, ast.Tuple)): return "&[" + ", ".join(self.x(q, ("T", ("V", "V", "F"))) for q in a.elts) + "]"
            return self.slice_arg(a, None)
        if t == "rows":
            c = self.x(a, ("L", ("AR", 5)))
            return "&" + c
        if t == "rows6": return "&" + self.x(a, ("L", ("AR", 6)), 80)
        if t == "OV": return "None" if u(a) == "None" else self.x(a) if isO(self.ty(a)) else f"Some({self.x(a, 'V')})"
        if t == "OF": return f"Some({self.x(a, 'F')})"
        if t == "rows4": return "&[" + ", ".join(self.x(q, ("AR", 4)) for q in a.elts) + "]" if isinstance(a, (ast.List, ast.Tuple)) else "&" + self.x(a, ("L", ("AR", 4)))
        if t == "rAR": return "&" + self.x(a, ("AR", 2))
        if t == "rT2": return "&[" + ", ".join(self.x(q, ("T", ("F", "F"))) for q in a.elts) + "]" if isinstance(a, (ast.List, ast.Tuple)) else "&" + self.x(a, ("L", ("T", ("F", "F"))))
        if t == "OU": return "None" if u(a) == "None" else f"Some({self.x(a, 'U')})"
        if t == "mo":
            if isinstance(a, ast.Name): self.mutate(a.id)
            return self.x(a) if self.byref(a) else "&mut " + self.x(a)
        if isinstance(t, str) and t != "X": return self.x(a, t)
        if t == "X":
            k = self.ty(a)
            if isL(k): return self.slice_arg(a, None)
            return self.x(a, ("T", tuple("F" if q == "I" else q for q in k[1])) if isT(k) else None)
        return self.x(a, t)

    def fn_arg(self, a, kind_):
        if isinstance(a, ast.Lambda): return self.closure(a, [ast.copy_location(ast.Return(a.body), a.body)], None, True)[0]
        t = self.ty(a)
        if t in ("N3",): p = self.fresh("p q"); return f"move |{p}: V3| {self.x(a)}.at({p})"
        if isinstance(a, ast.Name) and a.id in self.funcs:
            s = self.sig(a.id)
            if s.cfg and not s.st and s.grid is not None and len(s.params) == 1: return f"{{ let cfg = *cfg; move |p: V3| {self.snake(a.id)}(&cfg, p) }}"
            if s.cfg or s.st: raise No("function with settings as an argument")
            return self.snake(a.id)
        return self.x(a)

    def byref(self, a):
        """Whether the name is a reference already."""
        if not isinstance(a, ast.Name): return False
        for s in reversed(self.scopes):
            if a.id in s["env"]: return a.id in s.get("refs", ())
        return False

    def field_arg(self, a, mut):
        c = self.x(a)
        if self.byref(a): return c
        if mut and isinstance(a, ast.Name): self.mutate(a.id)
        return ("&mut " if mut else "&") + c

    def rng_arg(self, a):
        if self.byref(a): return self.x(a)
        if isinstance(a, ast.Name): self.mutate(a.id)
        return "&mut " + self.x(a)

    def slice_arg(self, a, el):
        t = self.ty(a)
        if isinstance(a, (ast.List, ast.Tuple)) and not any(isinstance(q, ast.Starred) for q in a.elts):
            el = el or self.common([self.ty(q) for q in a.elts])
            return "&[" + ", ".join(self.x(q, "BP" if el == "P" else el) for q in a.elts) + "]"
        if self.byref(a): return self.x(a)
        if el == "F" and isinstance(a, ast.Call) and u(a.func) == "range": return f"&({self.range_(a)}).map(|i| i as f64).collect::<Vec<_>>()"
        if isinstance(a, ast.Subscript) and isinstance(a.slice, ast.Slice) and a.slice.step is None: return f"&{self.x(a.value, None, 90)}[{self.span(a)}]"
        if t == "V" and el == "F": return f"&{self.x(a, None, 90)}.0"
        return "&" + self.x(a, ("L", el) if el else None, 80)

    def prim(self, a):
        if isinstance(a, ast.Name) and self.uses_of(a.id) > 1 and self.borrow: return ("&" if not self.byref(a) else "") + self.x(a)
        return self.x(a, "P")

    borrow = False
    busy = []

    def uses_of(self, name):
        for s in reversed(self.scopes):
            if name in s["env"]: return sum(isinstance(q, ast.Name) and q.id == name and isinstance(q.ctx, ast.Load) for q in ast.walk(s["node"]))
        return 0

    def put(self, e, i, val):
        """The expression with another one in the place of a name."""
        import copy

        class R(ast.NodeTransformer):
            def visit_Name(self, q): return val if q.id == i else q
        return R().visit(copy.deepcopy(e))

    def part2(self, e, i):
        """Element i of an expression on `[:2]` of points."""
        import copy

        class R(ast.NodeTransformer):
            def visit_Subscript(self, z): return ast.copy_location(ast.Subscript(z.value, ast.Constant(i), z.ctx), z) if u(z.slice) == ":2" else z
        e = R().visit(copy.deepcopy(e))
        for z in ast.walk(e):
            if isinstance(z, (ast.BinOp, ast.Subscript)): z._t = "F"
        return e

    def unstar(self, args):
        out = []
        for a in args:
            if not isinstance(a, ast.Starred): out.append(a); continue
            z = a.value
            if any(isinstance(q, ast.Call) and isinstance(q.func, ast.Attribute) and self.ty(q.func.value) == "R" for q in ast.walk(z)): raise No("random numbers spread over arguments")
            if u(z).startswith("np.broadcast_arrays("): out += z.args; continue
            if isinstance(z, ast.Name) and z.id in self.consts and not self.lookup(z.id): k = len(self.values[0][0][z.id])
            elif ":2]" in u(z): out += [self.part2(z, 0), self.part2(z, 1)]; continue
            elif self.ty(z) in ("V", "GV"): k = 3
            elif isT(self.ty(z)): k = len(self.ty(z)[1])
            elif isinstance(z, ast.ListComp) and isinstance(z.generators[0].iter, ast.Tuple):
                import copy
                for e in z.generators[0].iter.elts:
                    b = copy.deepcopy(z.elt)
                    class R(ast.NodeTransformer):
                        def visit_Name(self, q): return e if q.id == z.generators[0].target.id else q
                    out.append(R().visit(b))
                continue
            else: raise No("starred arguments")
            for i in range(k):
                q = ast.Subscript(z, ast.Constant(i), ast.Load())
                q._t = "F" if not isT(self.ty(z)) else self.ty(z)[1][i]
                out.append(q)
        return out

    def e_Call(self, n, w):
        f = n.func
        if any(isinstance(a, ast.Starred) for a in n.args) and not (u(f) == "np.hypot" and u(n.args[0]).endswith("[:2]")):
            n = ast.copy_location(ast.Call(f, self.unstar(n.args), n.keywords), n)
        if isinstance(f, ast.Name): return self.call_name(n, f.id, w)
        if isinstance(f, ast.Attribute):
            s = u(f)
            if s.startswith("config."): return self.config(n, f.attr, w)
            if re.fullmatch(r"(np|math)(\.\w+)+", s): return self.numpy(n, s.split(".", 1)[1], w)
            return self.method(n, f, w)
        if isinstance(f, (ast.Subscript, ast.Call)): return self.call_value(n, w)
        raise No("call")

    def config(self, n, a, w=None):
        x = [self.x(q, "F") for q in n.args] if a != "fdm_pick" else []
        if a == "fdm_pick":
            ts = [self.ty(q) for q in n.args]
            if self.raw(n) == "I" and all(isinstance(q, ast.Constant) or self.isint(q) for q in n.args): return f"{self.cfg()}.choose({', '.join(self.x(q, 'I') for q in n.args)})", 90, "I"
            if any(isinstance(q, (ast.Tuple, ast.List)) for q in n.args) and self.raw(n) != "V":
                ks = [self.ty(q) for q in n.args]
                if isT(self.raw(n)) and all(isT(k) and len(k[1]) == len(ks[0][1]) for k in ks) and not isT(ks[0][1][0]) and w is not None and isT(w): return f"{self.cfg()}.choose({', '.join(self.x(q, w) for q in n.args)})", 90, w
                el = self.common([self.ty(e) for q in n.args for e in q.elts])
                return f"{self.cfg()}.choose({', '.join(self.x(q, ('L', el)) for q in n.args)})", 90, ("L", el)
            if self.raw(n) not in ("F", "I", "?") or not all(flat(t) == "F" for t in ts): return f"{self.cfg()}.choose({', '.join(self.x(q, self.raw(n)) for q in n.args)})", 90
            return f"{self.cfg()}.pick({', '.join(self.x(q, 'F') for q in n.args)})", 90, "F"
        if a == "fdm_min": x += ["1.1"] * (2 - len(x))
        if a == "seg": return f"{self.cfg()}.seg({self.x(n.args[0], 'I')})", 90, "I"
        return f"{self.cfg()}.{a}({', '.join(x)})", 90, "F"

    def triple(self, a):
        """The point of three coordinates of a grid."""
        if len(a) == 1 and isinstance(a[0], ast.Starred):
            q = a[0].value
            if isinstance(q, ast.Call) and u(q.func) == "np.broadcast_arrays": return self.triple(q.args)
            return self.x(q, "V")
        t = [self.lookup(q.id) if isinstance(q, ast.Name) else None for q in a]
        if t == ["X", "Y", "Z"]: return self.pos()
        return self.v3(a)

    def v3(self, a):
        self.use("geom::v")
        return "v(" + ", ".join(self.x(q, "F") for q in a) + ")"

    def call_value(self, n, w):
        t = self.ty(n.func)
        c = self.x(n.func, None, 90)
        if t == "N3" or t == "P": return f"{c}.at({self.triple(n.args)})", 90, "F"
        if t in ("N2", "Pchip"): return f"{c}.at({', '.join(self.x(q, 'F') for q in n.args)})", 90, "F"
        if t == "Fn": return f"{self.wrap(c, 90 if '.' not in c else 0, 90)}({', '.join(self.x(q, 'V' if self.ty(q) == 'V' else 'F') for q in n.args)})", 90
        raise No("call of " + str(t))

    def call_name(self, n, i, w):
        a = n.args
        for s in reversed(self.scopes):
            if i in s.get("fns", {}): return self.call_fn(n, s["fns"][i], w)
        t = self.lookup(i)
        if t == "alias": return self.config(n, self.aliases[i], w)
        if t is not None and t != "?":
            return self.call_value(n, w)
        if i in self.funcs and i not in ("local", "to_local"): return self.call_fn(n, self.sig(i), w)
        if i in self.classes: return self.new(n, i)
        if i in self.points: return self.v3(a), 90, "V"
        if i in self.consts and self.consts[i] in ("Pchip", "N2", "N3", "P"): return self.call_value(n, w)
        mod, name = self.imports.get(i, ("", i))
        if (mod, name) in CLS or name in CLS and (mod, name) not in KIT: return self.make(n, mod, name)
        if name == "solve_pose": return self.x(a[0], None, 90) + ".solve()", 90, "J"
        if (mod, name) in KIT:
            path, sig, *how = KIT[mod, name]
            c = f"{self.use(path)}({', '.join(self.hoist(self.args(n, sig)))})"
            if how == ["Result"]: c += "?"
            if how == ["OP"]: return f"vec![{c}]", 100, ("L", "OP")
            return c, 90, self.raw(n)
        x = self.x
        if name == "Local":
            self.use("sdf::Local")
            c, r, s = self.args(n, "c:V R:M s:F=1.0")
            return f"Local {{ c: {c}, r: {r}, s: {s} }}".replace("c: c,", "c,").replace("r: r,", "r,").replace("s: s }", "s }"), 100, "Local"
        if name in ("_n", "unit", "norm") and mod: return x(a[0], "V", 90) + ".unit()", 90, "V"
        if name == "_basis": return f"{self.use('geom::basis')}({x(a[0], 'V')}, {x(a[1], 'V')})", 90, "M"
        if name == "rot_matrix": return f"{self.use('geom::rot')}({', '.join(self.args(n, 'rx:F=0.0 ry:F=0.0 rz:F=0.0'))})", 90, "M"
        if name == "frame": return f"{self.use('geom::frame')}({', '.join(self.args(n, 'direction:V up:V=UP'))})", 90, ("T", ("V", "V", "V"))
        if name == "lerp": return f"{x(a[0], 'V', 90)}.lerp({x(a[1], 'V')}, {x(a[2], 'F')})", 90, "V"
        if name == "_tip" and mod == "canine": return f"{self.cfg()}.tip({x(a[0], 'F')})", 90, "F"
        if name == "LARGEST_": return f"{self.use('kits::common::largest')}({x(a[0])})", 90, "Solid"
        if name in ("smax", "smin"): return f"{self.use('sdf::' + name)}({', '.join(x(q, 'F') for q in a)})", 90, "F"
        if name == "base_dims": return f"{self.use('bases::base_dims')}({x(a[0], 'F')})", 90, ("T", ("F", "F", "F"))
        if name == "bevel_base": return f"{self.use('bases::bevel_base')}({x(a[0], 'F')}, cfg)", 90, "Solid"
        if name == "textured_base":
            d, s, k = self.args(n, "diam:F style:S seed:U=1")
            self.use("bases::Style")
            return f"{self.use('bases::textured_base')}({d}, Style::{s.strip(chr(34)).title()}, {k}, cfg)?", 90, "Solid"
        if name == "field_from_ops":
            o, h, p = self.args(n, "ops:X h:F pad:F=0.5")
            return f"{self.use('sdf::Field')}::from_ops({o}, {h}, {p})", 90, "Field"
        if (name in ("_V", "V3", "D", "A3") or name == "V" and self.raw(n) == "V" and mod == "bandit_kit") and mod: return self.v3(a), 90, "V"
        if name == "V" and mod: return f"{self.use('kits::folk::at')}({', '.join(x(q, 'F') for q in a)})", 90, "V"
        if name == "OpList": self.use("sdf::Op"); return "Vec::<Op>::new()", 100, "OpList"
        if name in ("local", "to_local"):
            L_ = x(a[0], None, 90)
            c = self.triple(a[1:])
            return f"{L_}.r.inv(({c} - {L_}.c)" + ")" + (f" / {L_}.s" if name in self.funcs and re.search(r"/ \w+\.s\b", u(self.funcs[name])) else ""), 70, "V"
        if name == "len": return x(a[0], None, 90) + ".len()", 90, "I"
        if name == "float": return self.e(a[0], "F") + ("F",)
        if name == "int": 
            if self.ty(a[0]) == "I": return self.e(a[0], "I") + ("I",)
            return x(a[0], "F", 76) + " as usize", 75, "I"
        if name == "abs":
            t = self.ty(a[0])
            if t in ("I", "J1") and w != "F": return x(a[0], None, 90) + ".abs()", 90, t
            return self.recv(a[0]) + ".abs()", 90, "F"
        if name == "round": return self.recv(a[0]) + ".round_ties_even()", 90, "F"
        if name == "max" and len(n.args) == 2 and self.ty(n) == "I":  # a count cannot go below 0
            for q, z in (n.args, n.args[::-1]):
                if u(z) == "0" and isinstance(q, ast.BinOp) and isinstance(q.op, ast.Sub): return f"{self.x(q.left, 'I', 90)}.saturating_sub({self.x(q.right, 'I')})", 90, "I"
        if name in ("max", "min"): return self.extreme(n, name, w)
        if name == "sum":
            q = a[0]
            t = self.common([self.ty(q.elt)]) if isinstance(q, (ast.GeneratorExp, ast.ListComp)) else (self.ty(q)[1] if isL(self.ty(q)) else "F")
            if t == "V": return f"{self.iter_(q)}.fold(V3::default(), |a, b| a + b)", 90, "V"
            if len(a) > 1: raise No("sum of lists")
            c = self.comp(q, "F", False) if isinstance(q, (ast.GeneratorExp, ast.ListComp)) else self.iter_(q)
            return f"{c}.sum::<f64>()", 90, "F"
        if name in ("any", "all") and isinstance(a[0], (ast.GeneratorExp, ast.ListComp)) and len(a[0].generators) == 1 and not a[0].generators[0].ifs:
            g = a[0].generators[0]
            self.push(a[0], None, "comp")
            et = self.itype(g.iter, g.target, [])
            it = self.iter_(g.iter, et if et != "?" else None)
            pat = self.pattern(g.target, et)
            c = x(a[0].elt, "B")
            self.scopes.pop()
            it = self.suffixed(it, pat, c)
            it = f"({it})" if ".." in it and it[0] in "0123456789" else it
            return f"{it}{'.into_iter()' if it[0] == '[' else ''}.{name}(|{pat}| {c})", 90, "B"
        if name in ("list", "tuple"):
            if self.raw(n) in ("V", "GV") and isinstance(a[0], ast.GeneratorExp) and self.ty(a[0].generators[0].iter) in ("V", "GV"):
                g = a[0].generators[0]
                self.push(a[0], None, "comp"); it = x(g.iter, None, 90); pat = self.pattern(g.target, "F"); body = x(a[0].elt, "F"); self.scopes.pop()
                return f"V3({it}.0.map(|{pat}| {body}))", 90, "V"
            if name == "tuple" and w == "V" or self.raw(n) == "V": return self.e(a[0], "V") + ("V",)
            t = self.ty(a[0])
            if isinstance(a[0], ast.Name) and isL(t): return x(a[0]) + (".to_vec()" if self.byref(a[0]) else ".clone()"), 90, t
            return self.e(a[0], w) + (t,)
        if name in ("zip", "enumerate", "range", "reversed", "sorted"):
            if n in self.busy: raise No("iterate over " + name)  # `iter_` came back here
            self.busy.append(n)
            try: it = self.iter_(n)
            finally: self.busy.pop()
            return self.wrap(it, 5 if name == "range" else 90, 90) + ".collect::<Vec<_>>()", 90
        if name == "sorted_": return self.wrap(self.iter_(n), 5 if name == "range" else 90, 90) + ".collect::<Vec<_>>()", 90
        raise No("call of " + i)

    def hoist(self, a): return a
    def lazy(self, i): return i in self.consts and i not in self.percfg and self.consts[i] in ("P", "Local") and not self.lookup(i)

    def extreme(self, n, name, w):
        a = n.args
        if len(a) == 1 and not n.keywords:
            q = a[0]
            c = self.comp(q, "F", False) if isinstance(q, (ast.GeneratorExp, ast.ListComp)) else self.iter_(q)
            c = c.replace("\x01", ".into_iter()")
            return f"{c}.fold(f64::{'NEG_INFINITY' if name == 'max' else 'INFINITY'}, f64::{name})", 90, "F"
        if n.keywords and len(a) == 1 and isinstance(n.keywords[0].value, ast.Lambda):
            l = n.keywords[0].value
            t = self.ty(a[0])
            it = self.iter_(a[0]).replace("\x01", ".into_iter()")
            self.push(l, None, "comp"); q = self.bind(l.args.args[0].arg, t[1]); c = self.x(l.body, "F", 90); self.scopes.pop()
            key = lambda o: re.sub(rf"(?<![\w.]){q}\b", o, c)
            return f"{it}.{name}_by(|&a, &b| {key('a')}.total_cmp(&{key('b')})).expect(\"a point\")", 90, t[1]
        if n.keywords: raise No(name + " with a key")
        i = w in ("I", None) and any(self.isint(q) for q in a) and all(self.isint(q) or isinstance(q, ast.Constant) and isinstance(q.value, int) for q in a)
        k = "I" if i else "F"
        r = self.recv(a[0], k) if not i else self.x(a[0], k, 90)
        for q in a[1:]: r += f".{name}({self.x(q, k)})"
        return r, 90, k

    def make(self, n, mod, name):
        path, sig = CLS.get((mod, name)) or CLS[name]
        a = self.args(n, sig)
        short = self.use(path)
        t = {"Noise2": "N2", "Noise3": "N3", "PchipInterpolator": "Pchip", "Field": "Field"}.get(name, "P")
        if (mod, name) == ("goblin_boss", "Disc"): a[3] = f"{a[3]} / 2.0" if re.fullmatch(r"[\w.()]+", a[3]) else f"({a[3]}) / 2.0"
        if name == "Plate":
            c = f"{short}({', '.join(a[:5])})"
            if a[5] != "\0":
                if a[7] == "\0": raise No("Plate with an edge")
                c += f".beveled({a[5]}, {a[6]}, &{a[7]})"
            return c + (f".rounded({a[8]})" if a[8] != "0.05" else ""), 90, t
        if name == "Loft" and mod == "loft":
            if a[4] not in ("true", "false", "False"): raise No("Loft that is a blade at times")
            return f"{short}({', '.join(a[:3])})" + (f".cap({a[3]})" if a[3] != "0.6" else "") + (f".blade({a[5]})" if a[4] == "true" else ""), 90, t
        if name == "FlatCone": return f"{short}({', '.join(a[:6])})" + (f".rounded({a[6]})" if a[6] != "0.12" else ""), 90, t
        if name == "Skirt":
            c, rx, ry, z1, z0, t_, fl, o0, o1, folds, hem, vent, yaw = a
            return f"Skirt {{ c: {c}, rx: {rx}, ry: {ry}, z_top: {z1}, z_bot: {z0}, t: {t_}, flare: {fl}, open: ({o0}, {o1}), folds: {folds}, hem_amp: {hem}, vent: {vent}, yaw: {yaw} }}", 100, t
        if name == "Dress":
            ks = "c rx ry z_top z_bot flare folds hem_amp bead back_bulge".split()
            d = "Dress { " + ", ".join(f"{k}: {q}" for k, q in zip(ks, a)) + " }"
            if a[10:] == ["0.0", "0", "0.0", "0.0", "0.0"]: return d, 100, t
            return f"{self.use('kits::garb::Gown')}::new({d}, {a[10]}, {a[11]}, {a[12]}, ({a[13]}, {a[14]}))", 90, t
        return f"{short}({', '.join(a)})", 90, t

    def new(self, n, i):
        s = self.sig(i)
        return self.call_fn(n, s, None, f"{i}::new")[0], 90, "P"

    def call_fn(self, n, s, w, name=None):
        """Call of a function of the figure."""
        given = {p[0]: a for p, a in zip(s.params, n.args)}
        if any(isinstance(a, ast.Starred) for a in n.args): raise No("starred arguments")
        a_ = list(n.args)
        if s.grid is not None:  # X, Y, Z are one point
            given = {}
            names = [q.arg for q in s.node.args.args if q.arg != "self"]
            for q, a in zip(names, a_): given[q] = a
        for k in n.keywords: given[k.arg] = k.value
        out = []
        if s.cfg: out.append("&" + self.cfg() if "self" in self.cfg() else "cfg")
        if s.st: out.append("&mut st" if self.scopes and getattr(self.scopes[0]["node"], "name", "") == "build" else self.st() if self.scopes and any("st" in q.get("refs", ()) for q in self.scopes) else "&mut st")
        for q in s.extra:
            t = self.lookup(q)
            nm = ast.Name(q, ast.Load())
            out.append(self.field_arg(nm, True) if t == "Field" else self.rng_arg(nm))
        for p, _, t, d in s.params:
            if p == "\x03":
                g = [given[q] for q in s.grid]
                out.append(self.triple(g)); continue
            if p in given: out.append(self.arg_as(given[p], t))
            elif d is not None: out.append(self.default(d, t, s))
            else: raise No(f"no value for {p}")
        mm = [i for i, c in enumerate(out) if c.startswith("&mut ")]
        pre = ""
        for i in mm:
            nm = out[i][5:]
            for j, c in enumerate(out):
                if j != i and re.search(rf"(?<![\w.]){re.escape(nm)}\b", c): pre += f"let a{j} = {c}; "; out[j] = f"a{j}"
        c = f"{name or s.name}({', '.join(out)})" + ("?" if s.fail else "")
        return (f"{{ {pre}{c} }}" if pre else c), 90 if not pre else 100, s.ret

    def default(self, d, t, s):
        if isinstance(d, ast.Constant) and d.value is None: return "None"
        if isL(t):
            if not getattr(d, "elts", 1): return "&[]"
        return self.arg_as(d, t)

    def arg_as(self, a, t):
        if t == "Field": return self.field_arg(a, False)
        if t == "mField": return self.field_arg(a, True)
        if t == "R": return self.rng_arg(a)
        if t in ("mo", "OpList"): return self.arg(a, "mo")
        if isL(t): return self.slice_arg(a, "BP" if t[1] == "P" else "F" if t[1] == "I" else t[1])
        if t in ("J", "N2", "N3", "Pchip", "PO"): return self.arg(a, "J")
        if t == "P": c = self.x(a); return c if self.byref(a) else "&" + c
        if t == "Fn": return self.arg(a, "D3")
        return self.x(a, t if t != "?" else None)

    def method(self, n, f, w):
        a, m, x = n.args, f.attr, self.x
        if isinstance(f.value, ast.Call) and u(f.value.func) == "super": raise No("super")
        if isinstance(f.value, ast.Name) and f.value.id == "self" and any(q["kind"] in ("class", "method") for q in self.scopes):
            if m in self.fields: return self.call_value(n, w)
            s = self.sig(self.cls + "." + m)
            return self.call_fn(n, s, w, "self." + self.snake(m))
        t = self.ty(f.value)
        if m in ("mean", "min", "max") and t in (("A", "V"), ("L", "V")) and len(a) + len(n.keywords) == 1:
            c, it = x(f.value, None, 90), self.iter_(f.value)
            if m == "mean": return f"{it}.fold(V3::default(), |a, b| a + b) / {c}.len() as f64", 70, "V"
            return f"{it}.reduce(V3::{m}).expect(\"points\")", 90, "V"
        if m == "astype": return self.e(f.value, w) + (t,)
        if m == "copy": return x(f.value, None, 90) + ("" if copyable(t) else ".clone()"), 90, t
        if t == "Local":
            r = x(f.value, None, 90)
            if m == "p": return f"{r}.p({x(a[0], 'V')})", 90, "V"
            if m == "sphere": return f"{r}.sphere({', '.join(self.args(n, 'q:V r:F'))})", 90, "P"
            if m == "cone": return f"{r}.cone({', '.join(self.args(n, 'a:V b:V ra:F rb:F=ra'))})", 90, "P"
            if m == "box": return f"{r}.cuboid({', '.join(self.args(n, 'q:V e:V r:F=0.0 R:M=M3::ID'))})", 90, "P"
            if m == "ell":
                q = self.args(n, "q:V radii:V R:M=M3::ID")
                return (f"{r}.ball({q[0]}, {q[1]})" if q[2] == "M3::ID" else f"{r}.ell({', '.join(q)})"), 90, "P"
        if t == "Field":
            r = x(f.value, None, 90)
            if m == "surface_point":
                q = self.args(n, "origin:V direction:V t_max:F=40.0")
                c = f"{r}.surface_point({', '.join(q)})"
                if isO(self.raw(n)): return c, 90, ("O", "V")
                return c + '.ok_or("no surface here")?', 90, "V"
            if m == "to_manifold": return f"{r}.to_solid()?", 90, "Solid"
            if m == "sample": raise No("sample")
            if m in ("add", "sub", "apply", "apply_ops", "fill_voids"):
                if isinstance(f.value, ast.Name): self.mutate(f.value.id)
                if m == "fill_voids": return f"{r}.fill_voids()", 90, "N"
                if m == "apply_ops": return f"{r}.apply_ops({self.slice_arg(a[0], 'OP')})", 90, "N"
                old, self.borrow = self.borrow, True
                try:
                    if m == "apply" and len(a) > 1 and not isinstance(a[1], ast.Constant):
                        q = self.args(n, "prim:P op:S k:F=0.0")
                        return f"if {q[1]} == \"add\" {{ {r}.add({q[0]}, {q[2]}) }} else {{ {r}.sub({q[0]}, {q[2]}) }}", 100, "N"
                    if m == "apply":
                        q = self.args(n, "prim:P op:S=\"add\" k:F=0.0")
                        if q[1] in ('"add"', '"sub"'): return f"{r}.{q[1][1:-1]}({q[0]}, {q[2]})", 90, "N"
                        raise No("apply")
                    return f"{r}.{m}({', '.join(self.args(n, 'prim:P k:F=0.0'))})", 90, "N"
                finally: self.borrow = old
        if t == "R":
            r = x(f.value, None, 90)
            if isinstance(f.value, ast.Name): self.mutate(f.value.id)
            sz = [k.value for k in n.keywords if k.arg == "size"]
            a = list(a)
            if m in ("uniform", "random") and len(a) == 3: sz = [a.pop()]
            if m == "random" and a: sz = [a.pop()]
            if m == "normal" and len(a) == 3: sz = [a.pop()]
            q = [x(p, "F") for p in a]
            if m == "random" or m == "uniform" and not q: q, one = ["0.0", "1.0"], True
            else: one = False
            if m in ("uniform", "random"):
                if not sz: return f"{r}.unit()" if one else f"{r}.uniform({', '.join(q)})", 90, "F"
                if u(sz[0]) == "3": return f"V3(std::array::from_fn(|_| {r}.uniform({', '.join(q)})))", 90, "V"
                if isinstance(sz[0], ast.Tuple):
                    if u(sz[0].elts[1]) == "3": return f"(0..{x(sz[0].elts[0], 'I', 6)}).map(|_| V3(std::array::from_fn(|_| {r}.uniform({', '.join(q)})))).collect::<Vec<_>>()", 90
                    return f"(0..{x(sz[0].elts[0], 'I', 6)}).map(|_| -> [f64; {u(sz[0].elts[1])}] {{ std::array::from_fn(|_| {r}.uniform({', '.join(q)})) }}).collect::<Vec<_>>()", 90
                return f"{r}.uniforms({', '.join(q)}, {x(sz[0], 'I')})", 90, ("A", "F")
            if m == "normal":
                q = q or ["0.0", "1.0"]
                if sz and u(sz[0]) == "3": return f"{r}.normal3({', '.join(q)})", 90, "V"
                if not sz: return f"{r}.normal({', '.join(q)})", 90, "F"
            if m == "integers" and not sz:
                q = [x(p, "I") for p in a]
                return f"{r}.integers({', '.join(q if len(q) > 1 else ['0', *q])}) as usize", 75, "I"
            if m == "choice" and len(a) == 1 and not sz: return f"{r}.choice({self.slice_arg(a[0], None)})", 90, self.common([self.ty(a[0])[1]] if isL(self.ty(a[0])) else ["F"])
            raise No("random " + m)
        if isL(t):
            if m in ("append", "extend"): return self.grow(f.value, m, a[0]), 90, "N"
            if m == "sum" and not a: return f"{x(f.value, None, 90)}.iter().sum::<f64>()", 90, "F"
            if m in ("max", "min") and not a: return f"{x(f.value, None, 90)}.iter().copied().fold(f64::{'NEG_INFINITY' if m == 'max' else 'INFINITY'}, f64::{m})", 90, "F"
        if t == "V" and m in ("max", "min"): return f"{x(f.value, None, 90)}.0.into_iter().fold(f64::{'NEG_INFINITY' if m == 'max' else 'INFINITY'}, f64::{m})", 90, "F"
        if t == "OpList" and m in ("add", "sub"):
            if isinstance(f.value, ast.Name): self.mutate(f.value.id)
            return f"{x(f.value, None, 90)}.push({self.use('sdf::' + m)}({', '.join(self.args(n, 'prim:P k:F=0.0'))}))", 90, "N"
        if t == "Solid" and m == "simplify": return f"{x(f.value, None, 90)}.simplify({x(a[0], 'F')})", 90, "Solid"
        if t == "Solid" and m == "translate":
            if len(a) == 3: q = [x(p, "F") for p in a]
            elif isinstance(a[0], (ast.Tuple, ast.List)): q = [x(p, "F") for p in a[0].elts]
            else: raise No("translate by a point")
            return f"{x(f.value, None, 90)}.translate({', '.join(q)})", 90, "Solid"
        if t == "Solid" and m == "volume": return x(f.value, None, 90) + ".volume()", 90, "F"
        if t == "P" and m == "bbox": return x(f.value, None, 90) + ".bbox()", 90, ("T", ("V", "V"))
        if t == "P":
            for c in self.classes.values():
                if any(isinstance(q, ast.FunctionDef) and q.name == m for q in c.body): return self.call_fn(n, self.sig(c.name + "." + m), w, x(f.value, None, 90) + "." + self.snake(m))
            if m == "surf": return f"{x(f.value, None, 90)}.surf({', '.join(self.args(n, 't:F ang:F sx:F=1.0 out:F=0.0'))})", 90, "V"
            if m == "at": return f"{x(f.value, None, 90)}.at_t({x(a[0], 'F')})", 90, ("T", ("V",) * 5)
            if m == "fn": return f"{x(f.value, None, 90)}.at({self.triple(a)})", 90, "F"
            if m == "on": return f"{x(f.value, None, 90)}.on({', '.join(self.args(n, 'f:f deg:F z:F t_max:F=6.5'))})", 90
            if m == "axis": return f"{x(f.value, None, 90)}.axis({x(a[0], 'F')})", 90, "V"
        raise No(f"method {m} of {t}")

    def grow(self, l, m, a):
        t = self.ty(l)
        if isinstance(l, ast.Name): self.mutate(l.id)
        c = self.x(l, None, 90)
        el = t[1] if t[1] != "?" else None
        if m == "append": return f"{c}.push({self.x(a, 'BP' if el == 'P' else 'F' if el == 'I' else el)})"
        if isinstance(a, (ast.List, ast.Tuple)) and not any(isinstance(q, ast.Starred) for q in a.elts):
            return "; ".join(f"{c}.push({self.x(q, 'BP' if el == 'P' else el)})" for q in a.elts)
        if isinstance(a, ast.GeneratorExp) or isinstance(a, ast.ListComp): return f"{c}.extend({self.comp(a, el, False)})"
        return f"{c}.extend({self.iter_(a) if self.byref(a) else self.x(a, t if el else None)})"

    def numpy(self, n, f, w):
        a, x = n.args, self.x
        if len(a) == 1 and isinstance(a[0], ast.Starred) and f == "hypot" and u(a[0].value).endswith("[:2]"):
            return f"{{ let q = {x(a[0].value.value, 'V')}; q[0].hypot(q[1]) }}", 100, "F"
        t = self.raw(n)
        ts = [self.ty(q) for q in a]
        if isL(t) and any(map(isL, ts)) and (f in NPF or f in NP2 or f in ("clip", "where", "interp")) and not (f == "interp" and not isL(ts[0])): return self.each(n, t)
        if f == "sqrt" and isinstance(a[0], ast.Call) and u(a[0]).endswith(" ** 2).sum(-1)"): return f"{x(a[0].func.value.left, 'V', 90)}.len()", 90, "F"
        if f == "stack" and u(n).endswith("], 1)") and len(a[0].elts) == 3 and all(self.ty(q) in ("V", "GV", "?") for q in a[0].elts): self.use("geom::M3"); return "M3([" + ", ".join(x(p, "V") for p in a[0].elts) + "])", 90, "M"
        if f in ("array", "asarray", "stack", "column_stack", "vstack"):
            q = a[0]
            axis = u(a[1]) if len(a) > 1 else next((u(k.value) for k in n.keywords if k.arg == "axis"), "0")
            if t in ("M",) and f in ("stack", "column_stack") and (axis in ("1", "-1") or f == "column_stack"):
                self.use("geom::M3")
                if isinstance(q, (ast.List, ast.Tuple)): return "M3([" + ", ".join(x(p, "V") for p in q.elts) + "])", 90, "M"
                return (self.use("kits::place::frame") + "(" + ", ".join(self.args(q, "direction:V up:V=UP")) + ")", 90, "M") if isinstance(q, ast.Call) and u(q.func) == "frame" else ("M3({ let q = " + x(q) + "; [q.0, q.1, q.2] })", 90, "M")
            if t in ("GV", "V") and isinstance(q, (ast.List, ast.Tuple)) and len(q.elts) == 3: return self.v3(q.elts), 90, "V"
            if t == "V" and isinstance(q, (ast.ListComp, ast.GeneratorExp)):
                g = q.generators[0]
                if isinstance(g.iter, ast.Call) and u(g.iter) == "range(3)" and not g.ifs:
                    self.push(q, None, "comp"); p = self.bind(g.target.id, "I"); c = x(q.elt, "F"); self.scopes.pop()
                    return f"V3(std::array::from_fn(|{p}| {c}))", 90, "V"
            if t == "M" and isinstance(q, (ast.List, ast.Tuple)): return "M3([" + ", ".join(self.v3([r.elts[i] for r in q.elts]) for i in range(3)) + "])", 90, "M"
            if isL(t) and f != "column_stack":
                c = self.e(q, w if isL(w) else t if not (isL(self.ty(q)) and self.ty(q)[1] not in ("?", "I")) or isinstance(q, (ast.List, ast.Tuple)) else None)
                if isinstance(q, ast.Name): c = c[0] + (".to_vec()" if self.byref(q) else ".clone()"), 90
                return c + (t,)
            if f in ("array", "asarray"): return self.e(q, w) + (t,)
            raise No("np." + f)
        if f in NPF:
            if t == "V": return f"V3({x(a[0], 'V', 90)}.0.map(f64::{NPF[f]}))", 90, "V"
            return f"{self.recv(a[0])}.{NPF[f]}()", 90, "F"
        if f in NP2:
            if "V" in ts or "GV" in ts:
                if f not in ("maximum", "minimum"): raise No("np." + f)
                return f"{x(a[0], 'V', 90)}.{NP2[f]}({x(a[1], 'V')})", 90, "V"
            return f"{self.recv(a[0])}.{NP2[f]}({x(a[1], 'F')})", 90, "F"
        if f == "clip":
            lo, hi = u(a[1]), u(a[2])
            if t == "V": return f"V3({x(a[0], 'V', 90)}.0.map(|a| a.clamp({x(a[1], 'F')}, {x(a[2], 'F')})))", 90, "V"
            if hi == "None": return f"{self.recv(a[0])}.max({x(a[1], 'F')})", 90, "F"
            if lo == "None": return f"{self.recv(a[0])}.min({x(a[2], 'F')})", 90, "F"
            return f"{self.recv(a[0])}.clamp({x(a[1], 'F')}, {x(a[2], 'F')})", 90, "F"
        if f == "where":
            k = "V" if t in ("V", "GV") else "B" if t == "GB" else "F"
            return f"if {x(a[0], 'B')} {{ {x(a[1], k)} }} else {{ {x(a[2], k)} }}", 5, k
        m = re.search(r"np\.cumsum\((?:np\.linalg\.norm\(np\.diff\((?:np\.(?:array|asarray)\()?(\w+)\)?, axis=0\), axis=1\)|\[np\.linalg\.norm\(b - a\) for a, b in zip\((\w+)\[:-1\], \2\[1:\]\)\])\)", u(n))
        if m and f in ("concatenate", "append"): return f"{self.use('kits::common::arclen')}({self.slice_arg(ast.Name(m[1] or m[2], ast.Load()), 'V')})", 90, ("A", "F")
        if f == "searchsorted":
            right = any(u(k.value) == "'right'" for k in n.keywords)
            return f"{x(a[0], None, 90)}.partition_point(|&a| a {'<=' if right else '<'} {x(a[1], 'F', 41)})", 90, "I"
        if f == "angle":
            m = re.fullmatch(r"np\.exp\(1j \* (.*)\)", u(a[0]))
            if m: return f"({self.use('geom::modulo')}({x(a[0].args[0].right, 'F', 60)} + {self.pi('PI')}, 2.0 * PI) - PI)", 90, "F"
        if f == "stack" and t in ("G", "GV", "V") and isinstance(a[0], (ast.List, ast.Tuple)) and len(a[0].elts) == 3 and self.ty(a[0].elts[0]) in ("F", "G"): return self.v3(a[0].elts), 90, "V"
        if f == "cross": return f"{x(a[0], 'V', 90)}.cross({x(a[1], 'V')})", 90, "V"
        if f == "dot": return f"{x(a[0], 'V', 90)}.dot({x(a[1], 'V')})", 90, "F"
        if f == "linalg.norm":
            if ts[0] in ("V", "GV"): return x(a[0], "V", 90) + ".len()", 90, "F"
            if isinstance(ts[0], tuple) and ts[0] == ("AR", 2) or isinstance(a[0], ast.Subscript) and u(a[0].slice) == ":2":
                c = x(a[0].value if isinstance(a[0], ast.Subscript) else a[0], None, 90)
                return f"{c}[0].hypot({c}[1])", 90, "F"
            raise No("norm")
        if f == "interp":
            return f"{self.use('geom::interp')}({x(a[0], 'F')}, {self.slice_arg(a[1], 'F')}, {self.slice_arg(a[2], 'F')})", 90, "F"
        if f in ("linspace", "arange") and isL(t) and t[1] == "V": return self.iter_(n) + ".collect::<Vec<_>>()", 90, ("A", "V")
        if f in ("linspace", "arange"): return self.iter_(n) + ".collect::<Vec<_>>()", 90, ("A", "F")
        if f == "zeros" and t == "V" or f == "zeros" and u(a[0]) == "3": return "V3::default()", 90, "V"
        if f == "zeros" or f == "ones" or f == "full":
            if t in ("G", "GV"): return {"zeros": "0.0", "ones": "1.0"}.get(f) or x(a[1], "F"), 100, "F"
            return f"vec![{ {'zeros': '0.0', 'ones': '1.0'}.get(f) or x(a[1], 'F')}; {x(a[0], 'I')}]", 100, t
        if f == "eye": return "M3::ID", 100, "M"
        if f == "diag" and isinstance(a[0], (ast.List, ast.Tuple)):
            q = [x(p, "F") for p in a[0].elts]
            return f"M3([v({q[0]}, 0.0, 0.0), v(0.0, {q[1]}, 0.0), v(0.0, 0.0, {q[2]})])", 90, "M"
        if f in ("broadcast_to", "ascontiguousarray", "float64", "float32"): return self.e(a[0], w) + (ts[0],)
        if f in ("maximum.reduce", "minimum.reduce") or f in ("max", "min") and t in ("G", "F") and isinstance(a[0], (ast.List, ast.Call)) and "stack" in u(a[0]) + "[":
            q = a[0].args[0] if isinstance(a[0], ast.Call) else a[0]
            m = f[:3]
            if isinstance(q, (ast.List, ast.Tuple)):
                r = self.recv(q.elts[0])
                for p in q.elts[1:]: r += f".{m}({x(p, 'F')})"
                return r, 90, "F"
            return f"{self.comp(q, 'F', False)}.fold(f64::{'NEG_INFINITY' if m == 'max' else 'INFINITY'}, f64::{m})", 90, "F"
        if f == "minimum.reduce": raise No(f)
        if f == "random.default_rng": return f"{self.use('rng::Rng')}::new({x(a[0], 'U')})", 90, "R"
        if f in ("mean", "sum", "max", "min") and isL(ts[0]) and len(a) == 1 and not n.keywords:
            c = self.iter_(a[0])
            if f == "sum": return f"{c}.sum::<f64>()", 90, "F"
            if f == "mean": k = x(a[0], None, 90); return f"{c}.sum::<f64>() / {k}.len() as f64", 70, "F"
            return f"{c}.fold(f64::{'NEG_INFINITY' if f == 'max' else 'INFINITY'}, f64::{f})", 90, "F"
        if f in ("min", "max") and ts[0] == "V" and len(a) == 2: return x(a[0], "V"), 0, "V"
        if f == "mean" and isL(ts[0]) and ts[0][1] == "V": k = x(a[0], None, 90); return f"{self.iter_(a[0])}.fold(V3::default(), |a, b| a + b) / {k}.len() as f64", 70, "V"
        if f == "append" and t == "V" and u(a[0]).endswith("[:2]"): c = x(a[0].value, None, 90); return f"v({c}[0], {c}[1], {x(a[1], 'F')})", 90, "V"
        if f == "isnan": return self.recv(a[0]) + ".is_nan()", 90, "B"
        if f in ("concatenate", "append", "hstack") and isL(t) and (f == "append" or isinstance(a[0], (ast.List, ast.Tuple))):
            ps = a[:2] if f == "append" else a[0].elts
            return self.concat([x(q, t) if isL(self.ty(q)) else f"vec![{x(q, t[1])}]" for q in ps], t)
        if f == "mod": return f"{self.use('geom::modulo')}({x(a[0], 'F')}, {x(a[1], 'F')})", 90, "F"
        if f in ("any", "all") and self.masky(a[0]): return x(a[0], "B"), 0, "B"
        raise No("np." + f)

    # ---- closures and grids
    def closure(self, n, body, w, passed=False):
        """A function inside a function, as a value."""
        ps = [q.arg for q in n.args.args]
        s = self.push(n, None, "closure")
        try:
            grid = self.grid_args(ps, n)
            if grid is not None:
                s["pos"] = p = self.fresh("p q w pt")
                s["names"]["\x04"] = p
                for q, k in zip(grid, "XYZ"): s["env"][q] = k
                pars = [f"{p}: V3"]
            else: pars = []
            for q, d in zip(ps, [None] * (len(ps) - len(n.args.defaults)) + n.args.defaults):
                if grid is None or q not in grid:
                    if grid is not None and d is not None: raise No("default value in a function of a point")
                    t = self.arg_type(q, n)
                    nm = self.bind(q, t)
                    pars.append(f"{nm}: {self.par_type(t)}")
                    if t not in COPY: s.setdefault("refs", set()).add(q)
            code = self.block(body)
            if len(body) == 1: code = code.strip().removeprefix("return ").rstrip(";") if isinstance(body[0], ast.Return) else code
            one = len(body) == 1
            if one: code = re.sub(r"[ \t]*// .*$", "", code, flags=re.M)
            free = self.captured(n)
            if "// TODO" in code: raise No(re.search(r"TODO \((.*?)\)\n", code)[1])
        finally: self.scopes.pop()
        mv = passed and not self.borrow or grid is not None and not self.borrow
        c = f"{'move ' if mv else ''}|{', '.join(pars)}| " + (code if one else "{\n" + code + "\n}")
        pre = ""
        if mv:
            if re.search(r"(?<![\w.])cfg\b", code): pre += "let cfg = *cfg; "
            for q in sorted(free):
                t = self.lookup(q)
                if t is not None and not copyable(t) and t not in ("X", "Y", "Z", "alias", "?") and self.uses_of(q) > self.within(q, n) and re.search(rf"\b{self.rn(q)}\b", code):
                    pre += f"let {self.rn(q)} = {self.rn(q)}.{'to_vec' if self.byref(ast.Name(q)) and isL(t) else 'clone'}(); "
        return f"{{ {pre}{c} }}" if pre else c, 0 if not pre else 100, "Fn"

    def within(self, name, n): return sum(isinstance(q, ast.Name) and q.id == name for q in ast.walk(n))
    def captured(self, n):
        own = {q.arg for q in ast.walk(n) if isinstance(q, ast.arg)} | {q.id for q in ast.walk(n) if isinstance(q, ast.Name) and isinstance(q.ctx, ast.Store)}
        return {q.id for q in ast.walk(n) if isinstance(q, ast.Name)} - own

    def grid_args(self, ps, n):
        """Names of three neighboring parameters that are the coordinates of a grid."""
        for i in range(len(ps) - 2):
            q = ps[i:i + 3]
            if [a.upper().strip("_") for a in q] in (["X", "Y", "Z"], ["PX", "PY", "PZ"], ["XX", "YY", "ZZ"]) and any(self.load_type(a, n) in ("G", "GV") for a in q): return q
        return None

    def load_type(self, name, n):
        t = "?"
        for q in ast.walk(n):
            if isinstance(q, ast.Name) and q.id == name and isinstance(q.ctx, ast.Load): t = join(t, self.raw(q))
        return t

    def arg_type(self, name, n):
        t = self.load_type(name, n)
        d = dict(zip([q.arg for q in n.args.args][::-1], n.args.defaults[::-1])).get(name)
        if t == "?" and "seed" in name: return "U"
        if t == "?" and getattr(n, "name", None):  # not used: what the callers give
            i = [q.arg for q in n.args.args].index(name)
            for q in ast.walk(self.tree):
                if isinstance(q, ast.Call) and isinstance(q.func, ast.Name) and q.func.id == n.name:
                    for e in q.args[i:i + 1] + [k.value for k in q.keywords if k.arg == name]:
                        k = self.raw(e) if not isinstance(e, ast.Constant) else self.ty(e)
                        t = join(t, k)
        if t == "?" and d is not None: t = tracetypes.kind(ast.literal_eval(d)) if not any(isinstance(q, (ast.Name, ast.Call)) for q in ast.walk(d)) else "F"
        if isO(t): i = t[1]; return ("O", "F" if i in ("I", "G") else i)
        if t == "F" and "seed" in name and not re.search(rf"\b{name}\b[^\n]*\b(?:default_rng|Noise[23]|Rng)\(|(?:default_rng|Noise[23])\([^\n]*\b{name}\b", u(n)): return "F"  # a phase
        if t == "I" or t == "F" and "seed" in name:
            if "seed" in name: return "U"
            return "I" if self.counts(name, n.body if isinstance(n.body, list) else [ast.Expr(n.body)]) else "F"
        if t == "N": return ("O", "F")
        if isT(t): return ("T", tuple("F" if q in ("I", "G") else q for q in t[1]))
        return {"G": "F", "GV": "V", "GB": "B"}.get(t, t) if isinstance(t, str) else t

    def par_type(self, t):
        if t == "Field": return "&Field"
        if t == "mField": return "&mut Field"
        if t == "R": return "&mut Rng"
        if t in ("mo", "OpList"): return "&mut Vec<Op>"
        if t == "S": return "&str"
        if t in ("J", "N2", "N3", "Pchip", "PO"): return "&" + rust(t)
        if t == "P": return "&dyn Prim"
        if isL(t): return slice_of(("L", "BP") if t[1] == "P" else t)
        return rust(t)

    def mutated(self, name, node, seen=()):
        """Whether the function changes the object that it is given under this name."""
        for q in ast.walk(node):
            if isinstance(q, ast.Call) and isinstance(q.func, ast.Attribute) and isinstance(q.func.value, ast.Name) and q.func.value.id == name and q.func.attr in ("add", "sub", "apply", "apply_ops", "fill_voids", "append", "extend", "clip"): return True
            if isinstance(q, (ast.Assign, ast.AugAssign)):
                for tg in q.targets if isinstance(q, ast.Assign) else [q.target]:
                    b = tg
                    while isinstance(b, (ast.Subscript, ast.Attribute)): b = b.value
                    if isinstance(b, ast.Name) and b.id == name and (b is not tg or isinstance(q, ast.AugAssign)): return True
            if isinstance(q, ast.Call) and isinstance(q.func, ast.Name):
                for i, a in enumerate([*q.args, *[k.value for k in q.keywords]]):
                    if isinstance(a, ast.Name) and a.id == name:
                        k = q.func.id
                        if k in self.funcs and k not in seen and i < len(self.funcs[k].args.args) and self.mutated(self.funcs[k].args.args[i].arg, self.funcs[k], (*seen, k)): return True
                        kit = KIT.get(self.imports.get(k))
                        if kit and i < len(kit[1].split()) and [p for p in kit[1].split() if p != "cfg"][i].split(":")[1].startswith("mf"): return True
        return False

    def sig(self, name):
        """What a caller of a function, or `Class.method`, of the figure has to know."""
        if name in self.info: return self.info[name]
        cls, _, meth = name.partition(".")
        if meth: node = next(q for q in self.classes[cls].body if isinstance(q, ast.FunctionDef) and q.name == meth)
        elif cls in self.classes: node = next(q for q in self.classes[cls].body if isinstance(q, ast.FunctionDef) and q.name == "__init__")
        else: node = self.funcs[cls]
        s = self.info[name] = Fn(self.snake(meth or name), node, self.key)
        s.cls = cls in self.classes
        self.fill(s, node)
        s.cfg = self.reach(node, "cfg", cls if s.cls else None) and not meth
        s.st = self.reach(node, "st") and not s.cls
        s.fail = self.reach(node, "fail") and not s.cls
        return s

    def fill(self, s, node):
        ps = [q.arg for q in node.args.args if q.arg != "self"]
        ds = dict(zip([q.arg for q in node.args.args][::-1], node.args.defaults[::-1]))
        s.grid = self.grid_args(ps, node)
        done = False
        for q in ps:
            if s.grid and q in s.grid:
                if not done: s.params.append(("\x03", "p", "V", None)); done = True
                continue
            t = self.arg_type(q, node)
            if t == "Field" and self.mutated(q, node): t = "mField"
            if isL(t) and self.mutated(q, node): t = "mo"
            s.params.append((q, None, t, ds.get(q)))
        r = "?"
        for q in self.own(node):
            if isinstance(q, ast.Return) and q.value is not None: r = join(r, self.raw(q.value))
        s.ret = self.settle(r)

    def settle(self, t):
        if t in ("I", "G"): return "F"
        if t == "GV": return "V"
        if isT(t): return ("T", tuple(map(self.settle, t[1])))
        if isL(t): return (t[0], self.settle(t[1]))
        if isO(t): return ("O", self.settle(t[1]))
        return t

    def own(self, node):
        """Nodes of a function without those of the functions inside it."""
        todo = list(node.body)
        while todo:
            q = todo.pop(0)
            yield q
            if not isinstance(q, (ast.FunctionDef, ast.Lambda)): todo += [c for c in ast.iter_child_nodes(q) if not isinstance(c, (ast.FunctionDef, ast.Lambda))]

    def reach(self, node, what, cls=None, seen=()):
        """Whether the code uses the settings, the state, or may fail."""
        nodes = [node] if cls is None else [self.classes[cls]]
        for m in nodes:
            for q in ast.walk(m):
                if what == "cfg" and (isinstance(q, ast.Name) and (q.id == "config" or q.id in self.percfg or q.id in self.aliases or q.id in ("rf", "rh", "_tip") and q.id in self.imports)): return True
                if what == "st" and isinstance(q, ast.Name) and q.id in self.state: return True
                if what == "fail" and isinstance(q, ast.Attribute) and (q.attr == "to_manifold"): return True
                if what == "fail" and isinstance(q, ast.Call) and isinstance(q.func, ast.Attribute) and q.func.attr == "surface_point" and not isO(self.raw(q)) and self.raw(q) != "?": return True
                if isinstance(q, ast.Name) and isinstance(q.ctx, ast.Load):
                    k = q.id
                    if k in seen: continue
                    if k in self.funcs and self.funcs[k] is not node and self.reach(self.funcs[k], what, None, (*seen, k)): return True
                    if k in self.classes and self.classes[k] is not m and what == "cfg" and self.reach(self.classes[k], what, None, (*seen, k)): return True
                    if k in self.imports:
                        i = self.imports[k]
                        if what == "cfg" and (i in KIT and KIT[i][1].startswith("cfg") or i[1] in ("textured_base", "bevel_base")): return True
                        if what == "fail" and (i[1] == "textured_base" or KIT.get(i, ())[2:] == ("Result",)): return True
        return False

    # ---- statements
    def block(self, body, fresh=True):
        s = self.scopes[-1]
        if fresh: s["blocks"].append(set())
        out = []
        for i, q in enumerate(body):
            for l in range(self.last + 1, q.lineno if getattr(q, "lineno", None) else 0):
                if l in self.notes and self.notes[l][0] and l >= self.first: out.append("// " + self.notes[l][1])
            if getattr(q, "lineno", None): self.last = max(self.last, q.lineno - 1)
            save = {k: (dict(v_) if isinstance(v_, dict) else set(v_) if isinstance(v_, set) else v_) for k, v_ in s.items() if k in ("env", "names")}
            try:
                r = self.stmt(q, body[i + 1:])
            except (No, KeyError, IndexError, AttributeError, TypeError, ValueError, StopIteration) as e:
                self.todo += 1
                src = ast.get_source_segment(self.src, q) if getattr(q, "lineno", None) else u(q)
                r = f"// TODO ({type(e).__name__ if not isinstance(e, No) else 'no translation'}: {str(e)[:80]})\n" + "\n".join("//   " + k for k in (src or u(q)).split("\n")) 
                for t in ast.walk(q):
                    if isinstance(t, ast.Name) and isinstance(t.ctx, ast.Store) and t.id not in s["env"]: s["env"][t.id] = self.raw_of(t.id)
            tail = []
            if getattr(q, "lineno", None) and not isinstance(q, (ast.For, ast.If, ast.While, ast.FunctionDef, ast.With, ast.Try)):
                tail = [self.notes[l] for l in range(q.lineno, q.end_lineno + 1) if l in self.notes]
                self.last = max(self.last, q.end_lineno)
            if r is None: continue
            if tail and "\n" not in r and len(tail) == 1: r += " // " + tail[0][1]
            elif tail: out += ["// " + t[1] for t in tail]
            out.append(r)
        if fresh: s["blocks"].pop()
        return "\n".join(out)

    def raw_of(self, name):
        for s in reversed(self.scopes):
            t = self.load_type(name, s["node"])
            if t != "?": return "F" if t == "I" else t
        return "?"

    last = first = 0

    def head_note(self, n):
        return f" // {self.notes[n.lineno][1]}" if n.lineno in self.notes and not self.notes[n.lineno][0] else ""

    def stmt(self, q, rest):
        s = self.scopes[-1]
        k = type(q).__name__
        if k in ("Import", "ImportFrom", "Global", "Pass", "Nonlocal", "Delete"): return None
        if k == "Assert": return None
        if k == "Expr":
            if isinstance(q.value, ast.Constant): return "// " + str(q.value.value).replace("\n", "\n// ") if s["kind"] != "fn" else None
            if isinstance(q.value, ast.Call) and u(q.value.func) == "print": return None
            return self.x(q.value) + ";"
        if k == "Return":
            if q.value is None and s.get("fail"): return "return Ok(());" if rest or len(s["blocks"]) > 2 else None
            if q.value is None: return "return;" if rest or len(s["blocks"]) > 2 else None
            c = self.x(q.value, s.get("ret") if s.get("ret") not in ("?", None) else None)
            if s.get("retP"): c = c
            if s.get("fail"): c = f"Ok({c})"
            return f"return {c};" if len(s["blocks"]) > 2 or rest else c
        if k == "Continue": return "continue;"
        if k == "Break": return "break;"
        if k == "FunctionDef": return self.inner(q)
        if k == "Assign": return self.assign(q, rest)
        if k == "AugAssign": return self.augment(q)
        if k == "If": return self.if_(q, rest)
        if k == "For": return self.for_(q)
        if k == "While":
            c = self.x(q.test, "B")
            return f"while {c} {{\n{self.block(q.body)}\n}}"
        raise No(k)

    def inner(self, q):
        """A function defined in a function: a closure with the changed objects as further parameters."""
        s = self.scopes[-1]
        fn = Fn(None, q, self.key)
        self.fill(fn, q)
        if fn.grid is not None and len(fn.params) == 1:
            c = self.closure(q, self.undoc(q), None)[0]
            s["env"][q.name] = "Fn3"
            nm = self.rn(q.name)
            s.setdefault("fns", {})[q.name] = fn
            fn.name = nm
            return f"let {nm} = {c};"
        for c in self.captured(q):
            t = self.lookup(c)
            if t in ("Field", "R") and (self.mutated(c, q) or t == "R") or isL(t) and self.mutated(c, q): fn.extra.append(c)
        fn.name = self.rn(q.name)
        s["env"][q.name] = "Fn"
        s.setdefault("fns", {})[q.name] = fn
        s2 = self.push(q, None, "closure")
        s2["refs"] = set()
        pars = []
        for c in fn.extra:
            t = self.lookup(c)
            s2["env"][c] = t; s2["refs"].add(c)
            pars.append(f"{self.rn(c)}: {self.par_type({'Field': 'mField'}.get(t, 'mo') if t != 'R' else 'R')}")
        for p, _, t, d in fn.params:
            if p == "\x03":
                s2["pos"] = nm = self.fresh("p q w pt"); s2["names"]["\x04"] = nm
                for g, k in zip(fn.grid, "XYZ"): s2["env"][g] = k
                pars.append(f"{nm}: V3"); continue
            pars.append(f"\x05{self.bind(p, {'mField': 'Field'}.get(t, t) if t != 'mo' else ('L', 'OP'))}: {self.par_type(t)}")
            if t not in COPY and not copyable(t): s2["refs"].add(p)
            else: s2.setdefault("values", set()).add(p)
        s2["ret"] = fn.ret if fn.ret != "?" else None
        body = self.muts(self.block(self.undoc(q)))
        head = self.muts(", ".join(pars))
        self.scopes.pop()
        return f"let {fn.name} = |{head}| {{\n{body}\n}};"

    def undoc(self, q): return q.body[1:] if isinstance(q.body[0], ast.Expr) and isinstance(q.body[0].value, ast.Constant) else q.body

    def muts(self, code):
        """Decide between `let` and `let mut`."""
        m = self.scopes[-1]["mut"]
        return re.sub(r"\x05(\w+)", lambda k: ("mut " if k[1] in m else "") + k[1], code)

    def declared(self, name):
        s = self.scopes[-1]
        for i, b in enumerate(reversed(s["blocks"])):
            if name in b: return i
        return len(s["blocks"]) - 1 if name in s.get("values", ()) and len(s["blocks"]) > 2 else None  # a parameter, in a block of the function

    def assign(self, q, rest):
        s = self.scopes[-1]
        if len(q.targets) > 1:
            r = [self.assign(ast.copy_location(ast.Assign([t], q.value if i == 0 else ast.copy_location(ast.Name(q.targets[-1].id, ast.Load()), q.value)), q), rest) for i, t in enumerate(q.targets[::-1])]
            return "\n".join(c for c in r if c)
        tg, val = q.targets[0], q.value
        src = u(val)
        # another name for a function of config
        m = re.fullmatch(r"config\.(r_feature|r_haft|fdm_pick|fdm_min|vox)", src)
        if m and isinstance(tg, ast.Name):
            s["env"][tg.id] = "alias"; self.aliases[tg.id] = m[1]
            return None
        if isinstance(tg, ast.Tuple) and isinstance(val, ast.Tuple) and any(re.fullmatch(r"config\.(r_feature|r_haft|fdm_pick|fdm_min|vox)", u(e)) for e in val.elts):
            return "\n".join(c for a, b in zip(tg.elts, val.elts) if (c := self.assign(ast.copy_location(ast.Assign([a], b), q), rest))) or None
        # grids
        if re.search(r"\.grid\(", src) and isinstance(tg, ast.Tuple):
            for e, c in zip(tg.elts, "XYZ"): s["env"][e.id] = c
            return None
        m = re.fullmatch(r"\w+\.grid\(\)\[(\d)\]", src)
        if m and isinstance(tg, ast.Name): s["env"][tg.id] = "XYZ"[int(m[1])]; return None
        if src.startswith("zip(*[") and ".bbox() for " in src and isinstance(tg, ast.Tuple):
            l = val.args[0].value.generators[0].iter
            parts = s.get("sum", {}).get(l.id) if isinstance(l, ast.Name) else None
            if parts is None: parts = [l]
            lists, single = [], []
            for q in parts:
                if isinstance(q, ast.List):
                    for e in q.elts: single.append(self.x(e.elts[1], None, 80))
                else: lists.append(self.slice_arg(q, "OP"))
            return f"let ({', '.join(chr(5) + self.bind(e.id, 'V') for e in tg.elts)}) = {self.use('kits::townsfolk::bounds')}(&[{', '.join(lists)}], &[{', '.join('&' + q for q in single)}]);"
        if isinstance(tg, ast.Name) and isinstance(val, ast.BinOp) and self.raw(val) == ("L", "OP") and rest and any(f"in {tg.id} if" in u(r_) for r_ in rest[:2]) and not any(isinstance(e, ast.Name) and e.id == tg.id for r_ in rest[2:] for e in ast.walk(r_)):
            ps, z = [], val
            while isinstance(z, ast.BinOp): ps.insert(0, z.right); z = z.left
            s.setdefault("sum", {})[tg.id] = [z, *ps]; s["env"][tg.id] = ("L", "OP")
            return None
        if isinstance(tg, ast.Subscript) and u(tg.slice) == ":2" and self.ty(tg.value) == "V":
            out = []
            for i in (0, 1):
                class R(ast.NodeTransformer):
                    def visit_Subscript(self, e): return ast.copy_location(ast.Subscript(e.value, ast.Constant(i), e.ctx), e) if u(e.slice) == ":2" else e
                import copy
                e = R().visit(copy.deepcopy(val))
                for z in ast.walk(e):
                    if isinstance(z, (ast.BinOp, ast.Call, ast.Subscript)): z._t = "F"
                self.mutate(tg.value.id)
                out.append(f"{self.x(tg.value)}[{i}] = {self.x(e, 'F')};")
            return "\n".join(out)
        if src.startswith("np.broadcast_arrays(") and isinstance(tg, ast.Tuple) and all(isinstance(e, ast.Name) for e in tg.elts) and all(isinstance(e, ast.Name) and self.lookup(e.id) in ("X", "Y", "Z") for e in val.args):
            for e, a in zip(tg.elts, val.args): s["env"][e.id] = self.lookup(a.id)
            return None
        if isinstance(tg, ast.Tuple) and isinstance(val, ast.GeneratorExp) and isinstance(val.generators[0].iter, ast.Tuple) and all(isinstance(e, ast.Name) and self.lookup(e.id) in ("X", "Y", "Z") for e in val.generators[0].iter.elts):
            for e, a in zip(tg.elts, val.generators[0].iter.elts): s["env"][e.id] = self.lookup(a.id)
            return None
        if isinstance(tg, ast.Attribute) and tg.attr == "d" and self.ty(tg.value) == "Field": return self.remap(tg, val, None)
        if isinstance(tg, ast.Subscript) and isinstance(tg.value, ast.Attribute) and tg.value.attr == "d" and self.ty(tg.value.value) == "Field": return self.remap(tg.value, val, tg.slice)
        if isinstance(tg, ast.Name) and s["pos"] is None and not any(z["pos"] for z in self.scopes) and not self.scalar():
            t = self.raw(val)
            if t in ("G", "GB", "GV") or src.startswith("np.nonzero("):
                s["lazy"].append((tg.id, val)); s["env"][tg.id] = t if t in ("G", "GB", "GV") else "mask"
                return None
        if isinstance(tg, ast.Tuple) and s["pos"] is None and not any(z["pos"] for z in self.scopes) and not self.scalar() and self.raw(val) not in ("V",) and isT(self.raw(val)) and all(t in ("G", "GB") for t in self.raw(val)[1]):
            s["lazy"].append((tg, val))
            for e in tg.elts: s["env"][e.id] = "G"
            return None
        if src.startswith("Field(") and re.search(r"\.lo, \w+\.lo \+ \(\w+\.n - 1\)", src):
            self.mutate_new(tg.id)
            return f"let mut {self.bind(tg.id, 'Field')} = {self.x(val.args[0].value)}.like();"
        # largest part
        if re.fullmatch(r"\w+\.decompose\(\)", src) and rest and "max(" + tg.id + ", key" in u(rest[0]):
            o = u(val.func.value); self.skip = rest[0]
            return f"let {self.bind(o, 'Solid')} = {self.use('mesh::largest')}({self.rn(o)});"
        if isinstance(val, ast.Call) and u(val.func) == "dict" and self.raw(val) == "PO" or isinstance(val, ast.Dict) and self.raw(val) == "PO": return self.pose(tg, val)
        if isinstance(val, ast.Dict) and self.raw(val) == "J":
            self.use("kits::pose::Joints")
            return f"let {self.bind(tg.id, 'J')} = Joints {{ " + ", ".join(f"{k.value.lower()}: {self.x(v_)}" for k, v_ in zip(val.keys, val.values)) + ", ..Joints::default() };"
        if isinstance(tg, ast.Name) and tg.id in self.state and self.lookup(tg.id) is None:
            return f"{self.st()}.{self.snake(tg.id)} = {self.x(val, flat(self.state[tg.id]) if isinstance(self.state[tg.id], str) else self.state[tg.id])};"
        if isinstance(tg, ast.Subscript):
            c = self.x(tg)
            b = tg.value
            if isinstance(b, ast.Name): self.mutate(b.id)
            t = self.ty(tg)
            return f"{c} = {self.x(val, 'F' if flat(t) == 'F' else t if t != '?' else None)};"
        if isinstance(tg, ast.Tuple) and isinstance(val, ast.Call) and isinstance(val.func, ast.Name):
            i = self.imports.get(val.func.id)
            if KIT.get(i, ())[2:] == ("P",):  # the third result places points on the head
                a = self.x(val)
                t = self.raw(val)[1]
                r = f"let {self.lhs(ast.Tuple(tg.elts[:2]), ('T', t[:2]))} = {a};"
                if tg.elts[2].id != "_" and self.uses_of_in(tg.elts[2].id, rest): 
                    j = val.args[0]
                    s.setdefault("fns", {}).pop(tg.elts[2].id, None)
                    r += f"\nlet {self.bind(tg.elts[2].id, 'Fn')} = |q: V3| {self.x(j)}.on_head(q);"
                return r
            if val.func.id in ("textured_base",): return f"let {self.bind(tg.elts[0].id, 'Solid')} = {self.x(val)};"
        if isinstance(tg, ast.Tuple) and isinstance(val, ast.GeneratorExp):
            g = val.generators[0]
            if len(val.generators) == 1 and isinstance(g.iter, (ast.Tuple, ast.List)) and len(g.iter.elts) == len(tg.elts):
                et = self.itype(g.iter, g.target, [ast.Expr(val.elt)])
                it = self.iter_(g.iter, et if et != "?" else None)
                self.push(val, None, "comp"); pat = self.pattern(g.target, et); body = self.x(val.elt, flat(self.raw(val.elt)) if self.raw(val.elt) in ("G", "I", "F") else None); self.scopes.pop()
                t = self.raw(val.elt)
                return f"let {self.lhs(tg, ('L', flat(t) if t != 'GV' else 'V'))} = {self.suffixed(it, pat, body)}.map(|{pat}| {body});"
            if isinstance(g.iter, ast.Call) and u(g.iter.func) == "range" and len(g.iter.args) == 1:
                self.push(val, None, "comp"); pat = self.pattern(g.target, "I"); body = self.x(val.elt, "F"); self.scopes.pop()
                return f"let {self.lhs(tg, ('L', 'F'))}: [f64; {len(tg.elts)}] = std::array::from_fn(|{pat}| {body});"
            t = self.ty(g.iter)
            if t in ("V", "GV"):
                self.push(val, None, "comp"); it = self.x(g.iter, None, 90); pat = self.pattern(g.target, "F"); body = self.x(val.elt, "F"); self.scopes.pop()
                return f"let V3({self.lhs(tg, ('L', 'F'))}) = V3({it}.0.map(|{pat}| {body}));"
            if isL(t):
                n = len(tg.elts)
                self.push(val, None, "comp"); it = self.x(g.iter, None, 90); pat = self.pattern(g.target, t[1]); body = self.x(val.elt, "F" if self.raw(val.elt) in ("G", "F", "I") else None); self.scopes.pop()
                return f"let {self.lhs(tg, ('L', 'F'))}: [f64; {n}] = std::array::from_fn(|i| {{ let {pat} = &{it}[i]; {body} }});"
            raise No("generator")
        if isinstance(tg, ast.Attribute): raise No("attribute")
        if isinstance(tg, ast.Tuple) and any(isinstance(e, ast.Subscript) for e in tg.elts) and isinstance(val, ast.Tuple) and not any(isinstance(e, ast.Name) for e in tg.elts):
            ks = [self.ty(e) for e in tg.elts]
            nm = [f"new{i}" for i in range(len(ks))]
            r = f"let ({', '.join(nm)}) = ({', '.join(self.x(e, k if k != '?' else None) for e, k in zip(val.elts, ks))});"
            for e, q in zip(tg.elts, nm):
                if isinstance(e.value, ast.Name): self.mutate(e.value.id)
                r += f"\n{self.x(e)} = {q};"
            return r
        # one object to be shared: keep the joint order of evaluation
        if isinstance(tg, ast.Name) and isinstance(val, ast.Lambda) and self.declared(tg.id) is None:
            return self.inner(ast.copy_location(ast.FunctionDef(name=tg.id, args=val.args, body=[ast.copy_location(ast.Return(val.body), val.body)], decorator_list=[], returns=None), q))
        t = self.ty(val)
        if isinstance(tg, ast.Tuple) and isinstance(val, ast.Call) and u(val.func) == "base_dims": t = ("T", ("F", "F", "F"))
        if isinstance(val, ast.Tuple) and isinstance(tg, ast.Tuple):
            ts = []
            for e, a in zip(tg.elts, val.elts):
                ta = self.ty(a)
                ts.append("I" if isinstance(e, ast.Name) and flat(ta) == "F" and (self.isint(a) or isinstance(a, ast.Constant) and isinstance(a.value, int) and self.counts(e.id, rest)) else flat(ta) if isinstance(ta, str) else ta)
            t = ("T", tuple({"GV": "V", "GB": "B"}.get(q, q) if isinstance(q, str) else q for q in ts))
            if any(isinstance(e, ast.Name) and self.assigned_later(e.id) is not None for e in tg.elts) and not all(isinstance(e, ast.Name) and self.assigned_later(e.id) is None for e in tg.elts):
                pass
            c = "(" + ", ".join(self.x(a, k if k != "?" else None) for a, k in zip(val.elts, t[1])) + ")"
            if s["kind"] == "method" or True:
                return self.let(tg, t, c)
        if isinstance(tg, ast.Name) and t in ("F", "I", "G"):
            if isinstance(val, ast.Constant) or t == "F" and self.raw(val) == "I": t = "U" if "seed" in tg.id else "I" if self.raw(val) == "I" and self.counts(tg.id, rest) else "F"
            else: t = "F" if t == "G" else t
        if t == "GV": t = "V"
        if t == "OpList": pass
        if t == "GB": t = "B"
        if isinstance(tg, ast.Name) and isL(t) and t[1] == "?":  # an empty list: look at its later values
            k = self.load_type(tg.id, s["node"])
            t = k if isL(k) else t
        if isinstance(tg, ast.Name) and isL(t) and t[1] == "I": t = (t[0], "F")
        if isinstance(tg, ast.Tuple) and isinstance(val, (ast.ListComp, ast.GeneratorExp)) and len(val.generators) == 1:
            g = val.generators[0]
            it, ints = g.iter, None
            if isinstance(it, ast.Call) and u(it.func) == "range": ints = list(eval(u(it)))
            elif not isinstance(it, (ast.Tuple, ast.List)): raise No("unpacked list")
            et = self.itype(it, g.target, [ast.Expr(val.elt)]) if ints is None else "I"
            code = str(ints) if ints is not None else self.array(it.elts, et if et != "?" else None)
            k = [self.raw(e) for e in tg.elts]
            el = {"GV": "V", "G": "F", "I": "F"}.get(self.ty(val.elt), self.ty(val.elt)) if isinstance(self.ty(val.elt), str) else self.ty(val.elt)
            if self.fails(val): 
                if isinstance(g.target, ast.Name) and ints is None: return self.let(tg, ("T", (el,) * len(tg.elts)), "(" + ", ".join(self.x(self.put(val.elt, g.target.id, e), el if el != "?" else None) for e in it.elts) + ")")
                raise No("unpacked list")
            self.push(val, None, "comp"); pat = self.pattern(g.target, et); body = self.x(val.elt, el if el != "?" else None); self.scopes.pop()
            for e in tg.elts: self.scopes[-1]["blocks"][-1].add(e.id)
            names = [self.bind(e.id, el) for e in tg.elts]
            return "let [" + ", ".join("\x05" + q for q in names) + f"] = {code}.map(|{pat}| {body});"
        c = self.x(val, t if t not in ("?", "N") else None)
        if isinstance(tg, ast.Name) and re.fullmatch(r"\w+", c) and not copyable(t): c += ".clone()" if not self.byref(val) else ""
        return self.let(tg, t, c)

    def scalar(self):
        """In a function of coordinates (called with whole grids in Python, with one point here)."""
        for z in self.scopes[::-1]:
            if isinstance(z["node"], ast.FunctionDef): return not any(isinstance(q, ast.Attribute) and q.attr in ("grid", "d", "sample") for q in ast.walk(z["node"]))
        return False

    skip = None
    aliases = {}

    def mutate_new(self, name): self.scopes[-1]["blocks"][-1].add(name)

    def uses_of_in(self, name, rest): return any(isinstance(q, ast.Name) and q.id == name for r in rest for q in ast.walk(r))
    def assigned_later(self, name): return self.declared(name)

    def lhs(self, tg, t):
        for e in ast.walk(tg):
            if isinstance(e, ast.Name): self.scopes[-1]["blocks"][-1].add(e.id)
        p = self.pattern(tg, t)
        for e in ast.walk(tg):
            if isinstance(e, ast.Name) and e.id != "_": p = re.sub(rf"(?<![\w\x05]){self.rn(e.id)}\b", "\x05" + self.rn(e.id), p)
        return p

    def let(self, tg, t, c):
        s = self.scopes[-1]
        names = [e.id for e in ast.walk(tg) if isinstance(e, ast.Name) and isinstance(e.ctx, ast.Store)]
        if isinstance(tg, ast.Name) and self.declared(tg.id) and tg.id in s["env"]:  # the same name for something else
            deep = lambda k: "list" if isL(k) else "dict" if isinstance(k, tuple) and k[0] == "D" else "tuple" if isT(k) else deep(k[1]) if isO(k) else flat(k) if isinstance(k, str) else "x"
            if "?" not in (t, s["env"][tg.id]) and deep(t) != deep(s["env"][tg.id]) and "N" not in (t, s["env"][tg.id]): s["env"][tg.id] = t; s["blocks"][-1].add(tg.id); return f"let {self.lhs(tg, t)} = {c};"
        outer = [q for q in names if self.declared(q)]
        if outer:  # assigned to in an inner block
            for q in outer: self.mutate(q)
            if isinstance(tg, ast.Name): return f"{self.rn(tg.id)} = {self.fit(c, 0, t, s['env'][tg.id])[0] if t != s['env'][tg.id] and isinstance(s['env'][tg.id], tuple) and isO(s['env'][tg.id]) else c};"
            if len(outer) == len(names): return f"{self.pattern_plain(tg)} = {c};"
            tmp = {q: self.rn(q) + "_new" for q in outer}
            for q in names:
                if q not in outer: s["blocks"][-1].add(q)
            pat = self.lhs(tg, t)
            for q in outer: pat = re.sub(rf"\x05{self.rn(q)}\b", tmp[q], pat)
            return f"let {pat} = {c};\n" + "\n".join(f"{self.rn(q)} = {tmp[q]};" for q in outer)
        if isinstance(tg, ast.Name) and c == "vec![]": 
            self.use("sdf::Op") if t == ("L", "OP") else None
            return f"let {self.lhs(tg, t)}: {rust(t if t[1] != 'P' else ('L', 'BP'))} = Vec::new();"
        if isinstance(tg, ast.Name) and t == ("L", "P") and c.startswith("vec![Box::new("): self.use("sdf::Prim"); return f"let {self.lhs(tg, t)}: Vec<Box<dyn Prim>> = {c};"
        ann = ": f64" if isinstance(tg, ast.Name) and re.fullmatch(r"-?[\d.]+", c) and t == "F" else ""
        return f"let {self.lhs(tg, t)}{ann} = {c};"

    def pattern_plain(self, tg): return self.rn(tg.id) if isinstance(tg, ast.Name) else "(" + ", ".join(map(self.pattern_plain, tg.elts)) + ")"

    def augment(self, q):
        s = self.scopes[-1]
        tg = q.target
        if isinstance(tg, ast.Attribute) and tg.attr == "d": return self.remap(tg, ast.copy_location(ast.BinOp(tg, q.op, q.value), q), None)
        if isinstance(tg, ast.Subscript) and isinstance(tg.value, ast.Attribute) and tg.value.attr == "d": return self.remap(tg.value, ast.BinOp(tg.value, q.op, q.value), tg.slice)
        t = self.ty(tg)
        if isinstance(tg, ast.Name) and t in ("G", "GB") and any(e[0] == tg.id for e in s["lazy"]):
            s["lazy"].append((tg.id, ast.copy_location(ast.BinOp(ast.copy_location(ast.Name(tg.id, ast.Load()), tg), q.op, q.value), q))); return None
        if isL(t) and isinstance(q.op, ast.Add): return self.grow(tg, "extend", q.value) + ";"
        if isinstance(tg, ast.Name): self.mutate(tg.id)
        elif isinstance(tg, ast.Subscript) and isinstance(tg.value, ast.Name): self.mutate(tg.value.id)
        o = {ast.Add: "+", ast.Sub: "-", ast.Mult: "*", ast.Div: "/"}.get(type(q.op))
        if t == "B" and isinstance(q.op, (ast.BitOr, ast.BitAnd)): return f"{self.x(tg)} {'|' if isinstance(q.op, ast.BitOr) else '&'}= {self.x(q.value, 'B')};"
        if not o or isL(t): raise No("augmented assignment")
        c = self.x(tg)
        if isinstance(tg, ast.Name) and u(q.value).startswith("np.linalg.norm(" + tg.id): return f"{c} = {c}.unit();"
        if t == "V":
            if o == "+": return f"{c} += {self.x(q.value, 'V')};"
            return f"{c} = {c} {o} {self.x(q.value, 'V' if o == '-' else 'F', 71)};"
        if t == "Solid": return f"{c} = {c}.union(&{self.x(q.value)});"
        return f"{c} {o}= {self.x(q.value, 'I' if t == 'I' else 'F')};"

    def remap(self, d, val, mask):
        """`remap_`, with noise made once instead of at every point."""
        c = self.remap_(d, val, mask)
        for i, q in enumerate(dict.fromkeys(re.findall(r"Noise[23]::new\([^()]*\)", c or ""))):
            nm = "noise" + "_" * i
            c = f"let {nm} = {q};\n" + c.replace(q, nm)
        return c

    def remap_(self, d, val, mask):
        """`f.d = expression of the grid`: `Field::map`."""
        s = self.scopes[-1]
        f = d.value
        m = re.fullmatch(r"gaussian_filter\(np\.clip\((\w+)\.d, -1(?:\.0)?, 1(?:\.0)?\), .*", u(val))
        if m and m[1] == u(f):
            self.mutate(m[1])
            c = val if isinstance(val, ast.Call) else val.left
            r = f"{self.x(f)}.map(|_, d| d.clamp(-1.0, 1.0));\n{self.x(f)}.blur({self.x(c.args[1], 'F')});"
            return r + (f"\n{self.x(f)}.map(|_, d| d - {self.x(val.right, 'F', 61)});" if c is not val else "")
        if re.fullmatch(r"\w+\.d(\.copy\(\))?", u(val)): 
            if isinstance(f, ast.Name): self.mutate(f.id)
            return f"{self.x(f)}.d = {u(val).split('.')[0] if False else self.x(val.func.value.value if isinstance(val, ast.Call) else val.value)}.d.clone();"
        if isinstance(f, ast.Name): self.mutate(f.id)
        need, todo = [], [val] + ([mask] if mask is not None else [])
        names = {q.id for e in todo for q in ast.walk(e) if isinstance(q, ast.Name)}
        for tg, e in reversed(s["lazy"]):
            own = {tg} if isinstance(tg, str) else {q.id for q in tg.elts}
            if own & names:
                need.insert(0, (tg, e)); names |= {q.id for q in ast.walk(e) if isinstance(q, ast.Name)}
        z = self.push(ast.Module([ast.Expr(val)], []), None, "map")
        try:
            z["pos"], z["dist"] = self.fresh("p q w pt"), self.fresh("d dist")
            z["names"]["\x04"], z["names"]["\x06"] = z["pos"], z["dist"]
            self.df = u(f)
            out = []
            for tg, e in need:
                if self.ismask(e): continue
                t = {"GB": "B", "GV": "V"}.get(self.raw(e), "F")
                if isinstance(tg, str): c = self.x(e, t); out.append(f"let {self.bind(tg, t)} = {c};")
                else: c = self.x(e); out.append(f"let {self.pattern(tg, ('T', ('F',) * len(tg.elts)))} = {c};")
            body = self.x(val, "F")
            if mask is not None:
                m = mask
                while isinstance(m, ast.Name) and s["env"].get(m.id) == "mask": m = next(e for tg, e in s["lazy"][::-1] if tg == m.id)
                if isinstance(m, ast.Call) and u(m.func) == "np.nonzero": m = m.args[0]
                body = f"if {self.x(m, 'B')} {{ {body} }} else {{ {z['dist']} }}"
        finally: self.scopes.pop()
        c = f"{{ {' '.join(out)} {body} }}" if out else body
        return f"{self.x(f)}.map(|{z['pos']}, {z['dist'] if re.search(r'(?<![.])' + chr(92) + 'b' + z['dist'] + r'\b', c) else '_'}| {c});"

    def ismask(self, e): return u(e).startswith("np.nonzero(")

    def pose(self, tg, val):
        """The dict of a pose: `Pose`."""
        self.use("kits::pose::Pose")
        items = [(k.arg, k.value) for k in val.keywords] if isinstance(val, ast.Call) else [(k.value, v_) for k, v_ in zip(val.keys, val.values)]
        out = []
        for k, e in items:
            k = k.lower()
            if isinstance(e, ast.Dict):
                self.use("kits::pose::Sides")
                d = {ast.literal_eval(a): self.x(b, "V") for a, b in zip(e.keys, e.values)}
                c = f"Sides({d[-1]}, {d[1]})"
            else: c = self.x(e, "V" if self.raw(e) in ("V",) or isinstance(e, (ast.Tuple, ast.List)) else "F")
            out.append(f"{k}: {c}" if c != k else k)
        c = "Pose { " + ", ".join(out) + ", ..Pose::default() }" if out else "Pose::default()"
        return self.let(tg, "PO", c) if tg else c

    def e_DictComp(self, n, w):
        t, g = self.raw(n), n.generators[0]
        if not (isinstance(t, tuple) and t[0] == "D" and pairs(t) and u(g.iter) == "(-1, 1)" and u(n.key) == u(g.target)): raise No("DictComp")
        self.use("geom::Pair")
        self.push(n, None, "comp"); q = self.bind(g.target.id, "F"); c = self.x(n.value, pairs(t)); self.scopes.pop()
        return f"Pair([-1.0, 1.0].map(|{q}: f64| {c}))", 90, t

    def e_Dict(self, n, w):
        if self.raw(n) == "PO": return self.pose(None, n), 100, "PO"
        t = self.raw(n)
        if t[0] == "D" and pairs(t):
            self.use("geom::Pair")
            d = {ast.literal_eval(a): self.x(b, pairs(t)) for a, b in zip(n.keys, n.values)}
            return f"Pair([{d[-1]}, {d[1]}])", 90, t
        if t == "J":
            self.use("kits::pose::Joints")
            return "Joints { " + ", ".join(f"{k.value.lower()}: {self.x(v_)}" for k, v_ in zip(n.keys, n.values)) + ", ..Joints::default() }", 100, "J"
        raise No("dict")

    def if_(self, q, rest):
        s = self.scopes[-1]
        if q is self.skip: return None
        if len(q.body) == 1 and isinstance(q.body[0], ast.Expr) and u(q.body[0]).startswith("print("): return None
        c = q.test
        if u(c) == "__name__ == '__main__'": return None
        isopt = lambda e, k: isinstance(e, ast.Compare) and isinstance(e.ops[0], k) and u(e.comparators[0]) == "None" and isinstance(e.left, ast.Name) and isO(self.ty(e.left))
        dead = lambda e: isinstance(e, ast.Compare) and isinstance(e.ops[0], (ast.Is, ast.IsNot)) and u(e.comparators[0]) == "None" and not isO(self.ty(e.left))
        if isinstance(c, ast.BoolOp):
            k = ast.Is if isinstance(c.op, ast.Or) else ast.IsNot
            ops, other = [e for e in c.values if isopt(e, k)], [e for e in c.values if not isopt(e, k) and not (dead(e) and isinstance(e.ops[0], k))]
            jumps = isinstance(q.body[-1], (ast.Continue, ast.Return, ast.Break))
            if ops and not q.orelse and (k is ast.IsNot or jumps):
                names = [e.left.id for e in ops]
                old = {i: self.lookup(i) for i in names}
                rs = [self.rn(i) for i in names]
                some = f"Some({rs[0]})" if len(rs) == 1 else "(" + ", ".join(f"Some({i})" for i in rs) + ")"
                val = rs[0] if len(rs) == 1 else "(" + ", ".join(rs) + ")"
                if k is ast.Is:
                    b = self.block(q.body)
                    for i in names: s["env"][i] = old[i][1]
                    o = f"\nif {' || '.join(self.x(e, 'B', 11) for e in other)} {{ {b} }}" if other else ""
                    return f"let {some} = {val} else {{ {b} }};{o}"
                pre = self.before(q, rest)
                for i in names: s["env"][i] = old[i][1]
                o = " && ".join(self.x(e, "B", 21) for e in other)
                b = self.block(q.body)
                for i in names: s["env"][i] = old[i]
                return f"{pre}if let {some} = {val} {{\n" + (f"if {o} {{\n{b}\n}}" if o else b) + "\n}"
        opt = c.left if isinstance(c, ast.Compare) and isinstance(c.ops[0], (ast.Is, ast.IsNot)) and isinstance(c.left, ast.Name) and isO(self.ty(c.left)) else None
        if opt is not None:
            t, nm = self.lookup(opt.id), self.rn(opt.id)
            isnone = isinstance(c.ops[0], ast.Is)
            jumps = isinstance(q.body[-1], (ast.Continue, ast.Return, ast.Break))
            if isnone and jumps and not q.orelse:
                b = self.block(q.body)
                s["env"][opt.id] = t[1]
                b = b if b.strip() else "return;"
                return f"let Some({nm}) = {nm} else {{ {b} }};" + self.head_note(q)
            if isnone and len(q.body) == 1 and isinstance(q.body[0], ast.Assign) and u(q.body[0].targets[0]) == opt.id and not q.orelse:
                b = self.x(q.body[0].value, t[1])
                s["env"][opt.id] = t[1]
                return f"let {nm} = {nm}.unwrap_or({b});"
            if not isnone:
                s["env"][opt.id] = t[1]
                pre = self.before(q, rest)
                b = self.block(q.body)
                s["env"][opt.id] = t
                e = f" else {{\n{self.block(q.orelse)}\n}}" if q.orelse else ""
                return f"{pre}if let Some({nm}) = {nm} {{\n{b}\n}}{e}"
        k = self.fixed(c)
        if k is not None: return self.block(q.body if k else q.orelse, False) or None
        pre = self.before(q, rest)
        t = self.x(c, "B")
        note = self.head_note(q)
        self.last = max(self.last, q.lineno)
        r = f"{pre}if {t} {{{note}\n{self.block(q.body)}\n}}"
        if q.orelse:
            r += " else " + (self.if_(q.orelse[0], rest) if len(q.orelse) == 1 and isinstance(q.orelse[0], ast.If) and not self.before(q.orelse[0], rest) else f"{{\n{self.block(q.orelse)}\n}}")
        return r

    def read(self, i, body):
        """Whether the statements read the name before they set it: True, False (never read) or None (set)."""
        def has(e):  # read in an expression, outside of the comprehensions and functions that have such a name of their own
            if e is None: return False
            if isinstance(e, (ast.ListComp, ast.GeneratorExp, ast.DictComp, ast.SetComp)) and any(isinstance(q, ast.Name) and q.id == i for g in e.generators for q in ast.walk(g.target)): return has(e.generators[0].iter)
            if isinstance(e, ast.Lambda) and any(q.arg == i for q in e.args.args): return any(map(has, e.args.defaults))
            if isinstance(e, ast.Name): return e.id == i and isinstance(e.ctx, ast.Load)
            return any(map(has, ast.iter_child_nodes(e)))
        sets = lambda t: any(isinstance(q, ast.Name) and q.id == i and isinstance(q.ctx, ast.Store) for q in ast.walk(t))
        for q in body:
            if isinstance(q, ast.Assign):
                if has(q.value) or any(map(has, q.targets)): return True
                if any(map(sets, q.targets)): return None
            elif isinstance(q, ast.AugAssign):
                if has(q.value) or has(q.target) or sets(q.target): return True
            elif isinstance(q, ast.For):
                if has(q.iter): return True
                if not sets(q.target) and self.read(i, q.body): return True
            elif isinstance(q, ast.If):
                if has(q.test): return True
                k = [self.read(i, q.body), self.read(i, q.orelse)]
                if True in k: return True
                if k == [None, None]: return None
            elif isinstance(q, ast.While):
                if has(q.test) or self.read(i, q.body): return True
            elif isinstance(q, ast.FunctionDef):
                if not any(a.arg == i for a in q.args.args) and self.read(i, q.body): return True
            elif has(q): return True
        return False

    def before(self, q, rest):
        """Names first assigned in the branches and used after them."""
        s = self.scopes[-1]
        later = {i for i in {e.id for r in rest for e in ast.walk(r) if isinstance(e, ast.Name) and isinstance(e.ctx, ast.Load)} if self.read(i, rest)}
        out = []
        for b in ast.walk(q):
            if isinstance(b, ast.Assign):
                for tg in b.targets:
                    for e in ast.walk(tg):
                        if isinstance(e, ast.Name) and isinstance(e.ctx, ast.Store) and e.id in later and self.declared(e.id) is None and e.id not in self.scopes[-1].get("values", ()) and e.id not in self.state and self.raw(b.value) not in ("G", "GB") and e.id not in out: out.append(e.id)
        r = ""
        for i in out:
            t = self.load_type(i, s["node"])
            t = "F" if t in ("I", "G") else t
            r += f"let {self.lhs(ast.Name(i, ast.Store()), t)}: {rust(t)};\n"
        return r

    def for_(self, q):
        s = self.scopes[-1]
        if q.orelse: raise No("for with else")
        b = [e for e in q.body if not re.fullmatch(r"(\w+)\.pad = max\(\1\.pad, [\d.]+\)", u(e))]
        m = re.fullmatch(r"(\w+)\.apply\((\w+), (\w+), (\w+)\)", u(b[0])) if len(b) == 1 else None
        if m and u(q.target) in (f"({m[3]}, {m[2]}, {m[4]})", f"{m[3]}, {m[2]}, {m[4]}"):
            ps, z = [], q.iter
            while isinstance(z, ast.BinOp): ps.insert(0, z.right); z = z.left
            f = b[0].value.func.value
            self.mutate(m[1])
            pad = re.search(r"([\d.]+)\)$", u(q.body[0]))[1] if len(q.body) == 2 else None
            if pad: return "\n".join(f"{self.use('kits::townsfolk::apply_padded')}({self.field_arg(f, True)}, {self.slice_arg(e, 'OP')}, {pad});" for e in [z, *ps])
            return "\n".join(f"{self.x(f)}.apply_each({self.slice_arg(e, 'OP')});" for e in [z, *ps])
        et = self.itype(q.iter, q.target, q.body)
        it = self.iter_(q.iter, et if et != "?" else None)
        s["blocks"].append(set())
        for e in ast.walk(q.target):
            if isinstance(e, ast.Name): s["blocks"][-1].add(e.id)
        s["blocks"].append(set())
        pat = self.pattern(q.target, et)
        names = [(e.id, self.rn(e.id)) for e in ast.walk(q.target) if isinstance(e, ast.Name) and e.id != "_"]
        note = self.head_note(q)
        self.last = max(self.last, q.lineno)
        had = set(s["mut"])
        for _, nm in names: s["mut"].discard(nm)
        body = self.block(q.body, False)
        s["blocks"].pop(); s["blocks"].pop()
        for _, nm in names:
            if nm in s["mut"]: pat = re.sub(rf"\b{nm}\b", "mut " + nm, pat)
            s["mut"].discard(nm)
        s["mut"] |= had
        return f"for {pat} in {self.suffixed(it, pat, body)} {{{note}\n{body}\n}}"

    # ---- the file
    def doc(self, n):
        d = ast.get_docstring(n)
        return "".join(f"/// {l}\n" if l else "///\n" for l in d.split("\n")) if d else ""

    def function(self, name):
        n = self.funcs[name]
        s = self.sig(name)
        self.last = self.first = n.lineno
        z = self.push(n, None, "fn")
        z["refs"] = set()
        z["ret"], z["fail"] = s.ret, s.fail
        build = name == "build"
        pars = []
        if build:
            z["fail"] = True
            pre = ""
            for a, d in zip(n.args.args[::-1], n.args.defaults[::-1]):
                t = self.arg_type(a.arg, n)
                pre = f"let {self.lhs(ast.Name(a.arg, ast.Store()), t)} = {self.x(d, t)};\n" + pre
            if self.state:
                pre += "let mut st = State::default();\n"
                fill = [q for q in self.tree.body if isinstance(q, (ast.For, ast.If, ast.With)) and any(isinstance(e, ast.Name) and e.id in self.state for e in ast.walk(q))]
                if fill: pre += "// TODO fill the state as the module does:\n" + "".join(f"//   {l}\n" for q in fill for l in ast.get_source_segment(self.src, q).split("\n"))
        else:
            pre = ""
            if s.cfg: pars.append("cfg: &Cfg")
            if s.st: pars.append("st: &mut State"); z["refs"].add("st")
            for p, _, t, d in s.params:
                if p == "\x03":
                    z["pos"] = "p"; z["names"]["\x04"] = "p"
                    for q, k in zip(s.grid, "XYZ"): z["env"][q] = k
                    pars.append("p: V3"); continue
                nm = self.bind(p, {"mField": "Field"}.get(t, t) if t != "mo" else self.arg_type(p, n))
                z["blocks"][0].add(p)
                pars.append(f"\x05{nm}: {self.par_type(t)}")
                if not copyable(t): z["refs"].add(p)
                else: z.setdefault("values", set()).add(p)
            z["blocks"].pop(); z["blocks"].append(set())  # parameters are shadowed, not assigned to
        body = self.block(self.undoc(n))
        ret = "Result<Built>" if build else ("impl Prim + 'static" if s.ret == "P" else rust(s.ret) if s.ret not in ("?", "N") else "")
        if s.fail and not build:
            ret = f"Result<{ret or '()'}>"
            if s.ret in ("?", "N"): body += "\nOk(())"
        if build:
            told = self.told()
            m = re.search(r"Ok\((.*)\)\s*$", body, re.S)
            if m and told: body = body[:m.start()] + f"figure({m[1]}, &[{told}])"; self.uses.add("crate::figure")
            elif m: body = body[:m.start()] + f"Ok({m[1]}.into())"
        code = self.muts(", ".join(pars)), self.muts(pre + body)
        self.scopes.pop()
        head = f"pub fn build(cfg: &Cfg)" if build else f"{'pub ' if self.only else ''}fn {s.name}({code[0]})"
        return self.doc(n) * (not build) + f"{head}{' -> ' + ret if ret else ''} {{\n{code[1]}\n}}\n"

    def told(self):
        m = self.funcs.get("measure_height")
        if not m: return ""
        ids = {q.id for q in ast.walk(m) if isinstance(q, ast.Name)} & set(self.state)
        out = []
        for i in sorted(ids):
            t = self.state[i]
            if isinstance(t, tuple) and t[0] == "D":
                for k in sorted(set(re.findall(rf"{i}\[['\"](\w+)", self.src))): out.append(f'("{k}", st.{self.snake(k)})')
            else: out.append(f'("{i.lower()}", st.{self.snake(i)})')
        return ", ".join(out)

    def class_(self, name):
        """A class derived from Func: a struct with `Prim`."""
        n = self.classes[name]
        self.cls = name
        self.last = self.first = n.lineno
        ms = {q.name: q for q in n.body if isinstance(q, ast.FunctionDef)}
        ini = ms.get("__init__")
        if not ini: raise No("class without __init__")
        self.fields = {}
        cfg = self.reach(n, "cfg")
        s = self.sig(name)
        s.cfg = cfg
        z = self.push(ini, None, "class")
        z["refs"] = set()
        pars = ["cfg: &Cfg"] if cfg else []
        for p, _, t, d in s.params:
            pars.append(f"{self.bind(p, {'mField': 'Field'}.get(t, t))}: {self.par_type(t)}")
            if not copyable(t): z["refs"].add(p)
        out, fields, inits, box, dist = [], [], [], None, None
        self.incls = True

        def put(a, val):
            t = self.settle(self.ty(val))
            if t == ("L", "F") and self.raw(val) == ("L", "Pchip"): t = ("L", "Pchip")
            nm = self.field(a)
            c = self.x(val, t if t not in ("?", "N") else None)
            if isinstance(val, ast.Name) and not copyable(t): c += ".to_vec()" if isL(t) else ".clone()"
            if a in self.fields: raise No("field set twice")
            self.fields[a] = t
            fields.append((nm, "f64" if t in ("F", "I") else rust(t)))
            v2 = "f_" + nm if any(nm == q for q in ()) else nm
            out.append(f"let {nm}_ = {c};"); inits.append(f"{nm}: {nm}_")
        # inside `new`, self.x is the variable x_
        old = self.e_Attribute

        def attr(q, w):
            if isinstance(q.value, ast.Name) and q.value.id == "self" and self.scopes[-1]["kind"] in ("class", "comp", "map", "closure") and q.attr in self.fields: return self.field(q.attr) + "_", 100, self.fields[q.attr]
            return old(q, w)
        self.e_Attribute = attr
        ty = self.ty
        self.ty = lambda q: self.fields[q.attr] if isinstance(q, ast.Attribute) and isinstance(q.value, ast.Name) and q.value.id == "self" and q.attr in self.fields else ty(q)
        try:
            for q in self.undoc(ini):
                if isinstance(q, ast.Assign) and all(isinstance(e, ast.Attribute) for t in q.targets for e in (t.elts if isinstance(t, ast.Tuple) else [t])) and u(q.targets[0]) != "self.pad":
                    t = q.targets[0]
                    for a, b in zip(t.elts, q.value.elts) if isinstance(t, ast.Tuple) and isinstance(q.value, ast.Tuple) else [(t, q.value)]: put(a.attr, b)
                elif isinstance(q, ast.Expr) and u(q.value).startswith("super().__init__("):
                    a = q.value.args
                    dist = a[0].attr if isinstance(a[0], ast.Attribute) else None
                    box = [self.x(e, "V") for e in a[1:3]]
                elif u(q).startswith("self.pad"): pad = q.value
                else: out.append(self.stmt(q, []) or "")
            if box: fields += [("lo", "V3"), ("hi", "V3")] ; inits += [f"lo: {box[0]}", f"hi: {box[1]}"]
            if cfg: fields.append(("cfg", "Cfg")); inits.append("cfg: *cfg")
        finally: del self.e_Attribute
        new = self.muts("\n".join(out))
        self.scopes.pop()
        meths = []
        for m, q in ms.items():
            if m in ("__init__", "bbox"): continue
            self.last = self.first = q.lineno
            at = m == dist or m == "__call__"
            sg = self.sig(name + "." + m)
            z = self.push(q, None, "method")
            z["refs"] = set()
            z["ret"], z["fail"] = sg.ret, False
            pars2 = ["&self"]
            for p, _, t, d in sg.params:
                if p == "\x03":
                    z["pos"] = "p"; z["names"]["\x04"] = "p"
                    for g, k in zip(sg.grid, "XYZ"): z["env"][g] = k
                    pars2.append("p: V3"); continue
                pars2.append(f"{self.bind(p, {'mField': 'Field'}.get(t, t))}: {self.par_type(t)}")
                if not copyable(t): z["refs"].add(p)
            b = self.muts(self.block(self.undoc(q)))
            self.scopes.pop()
            nm = "at" if at else sg.name
            code = f"{'' if at else self.doc(q)}{'' if at else 'pub ' if self.only else ''}fn {nm}({', '.join(pars2)}) -> {'f64' if at else rust(sg.ret)} {{\n{b}\n}}"
            meths.append((at, code))
        del self.ty
        self.use("sdf::Prim")
        p = "pub " if self.only else ""
        r = self.doc(n) + f"{p}struct {name} {{\n" + "".join(f"{a}: {t},\n" for a, t in fields) + "}\n\n"
        r += f"impl {name} {{\n{p}fn new({', '.join(pars)}) -> {name} {{\n{new}\n{name} {{ {', '.join(inits)} }}\n}}\n" + "\n".join(c for a, c in meths if not a) + "\n}\n\n"
        r += f"impl Prim for {name} {{\nfn bbox(&self) -> (V3, V3) {{ (self.lo, self.hi) }}\n" + "\n".join(c for a, c in meths if a) + "\n}\n"
        return r

    def field(self, a): return self.snake(a) if len(a) > 1 else {"R": "rr", "L": "ll", "M": "mm"}.get(a, a.lower())

    fields, cls, diam = {}, None, False

    def constants(self):
        """Module constants, by value."""
        out = []
        for n in self.tree.body:
            if not isinstance(n, ast.Assign): continue
            for tg in n.targets:
                for e in tg.elts if isinstance(tg, ast.Tuple) else [tg]:
                    if not isinstance(e, ast.Name) or e.id in ("META", "TAGS") or e.id in self.state: continue
                    i = e.id
                    a, b = (f[0].get(i) for f in self.values)
                    t = tracetypes.kind(a)
                    if t == "I": t = "F"
                    if isT(t) or isL(t): t = self.settle(t)
                    if i in self.aliases or t in ("OP", "Fn", "R", "?"): continue
                    if t in ("P", "N2", "N3", "Pchip", ("L", "Pchip"), "Local"):
                        self.consts[i] = t
                        if self.only and i not in self.only: continue
                        val = n.value
                        if isinstance(tg, ast.Tuple) and isinstance(val, ast.GeneratorExp) and u(val.generators[0].iter).startswith("range("):
                            k, var = ast.literal_eval("list(" + u(val.generators[0].iter) + ")" if False else "0") or list(eval(u(val.generators[0].iter)))[tg.elts.index(e)], val.generators[0].target.id
                            import copy
                            val = copy.deepcopy(val.elt)
                            for z in ast.walk(val):
                                if isinstance(z, ast.Name) and z.id == var: z.__class__ = ast.Constant; z.value = k; z.kind = None; del z.id
                        elif isinstance(tg, ast.Tuple): out.append(f"// TODO: {u(n)}"); self.todo += 1; continue
                        self.push(n, None, "const")
                        try:
                            c = self.x(val)
                            ty = {"P": type(a).__name__ + ("<Box<dyn Prim>, Box<dyn Prim>>" if type(a).__name__ in ("Diff", "Inter") else ""), "N2": "Noise2", "N3": "Noise3", "Pchip": "Pchip", "Local": "Local", ("L", "Pchip"): "Vec<Pchip>"}[t]
                            if re.search(r"(?<![\w.])cfg\b", c): self.percfg.add(i); out.append(f"fn {self.snake(i)}(cfg: &Cfg) -> {ty} {{\n{c}\n}}")
                            else: self.uses.add("std::sync::LazyLock"); out.append(f"static {self.const(i)}: LazyLock<{ty}> = LazyLock::new(|| {c});")
                        except No as x_: out.append(f"// TODO ({x_}): {u(n)}"); self.todo += 1
                        self.scopes.pop()
                        continue
                    if self.only and i not in self.only: self.consts[i] = t; continue
                    if i == "UP" and t == "V": self.consts[i] = t; continue
                    self.consts[i] = t
                    note = self.notes.get(n.lineno)
                    if note and n.end_lineno == n.lineno: out.append("/// " + note[1])
                    if repr(a) != repr(b) and not (isinstance(tg, ast.Name) and copyable(t)): out.append(f"// TODO: {i} depends on the printer: {u(n)}"); self.todo += 1; continue
                    if repr(a) != repr(b): self.percfg.add(i); out.append(f"fn {self.snake(i)}(cfg: &Cfg) -> {rust(t)} {{\ncfg.choose({self.lit(a, t)}, {self.lit(b, t)})\n}}"); continue
                    try: out.append(f"const {self.const(i)}: {self.lit_type(t, a)} = {self.lit(a, t)};")
                    except No: out.append(f"// TODO: {u(n)}"); self.todo += 1
        return "\n".join(out)

    def lit_type(self, t, a):
        if isL(t): return f"[{self.lit_type(t[1], a[0])}; {len(a)}]"
        if isT(t): return "(" + ", ".join(self.lit_type(q, b) for q, b in zip(t[1], a)) + ")"
        return rust(t)

    def lit(self, a, t):
        if t in ("F", "I"): return repr(float(a))
        if t in ("B",): return str(bool(a)).lower()
        if t == "S": return f'"{a}"'
        if isinstance(t, tuple) and t[0] == "D" and pairs(t): self.use("geom::Pair"); return f"Pair([{self.lit(a[-1], pairs(t))}, {self.lit(a[1], pairs(t))}])"
        if t == "V": self.use("geom::v"); return f"v({', '.join(repr(float(q)) for q in a)})"
        if t == "M": self.use("geom::v"); return "M3([" + ", ".join(f"v({', '.join(repr(float(a[i][j])) for i in range(3))})" for j in range(3)) + "])"
        if isL(t): return "[" + ", ".join(self.lit(q, t[1]) for q in a) + "]"
        if isT(t): return "(" + ", ".join(self.lit(q, k) for q, k in zip(a, t[1])) + ")"
        if isinstance(t, tuple) and t[0] == "AR": return "[" + ", ".join(repr(float(q)) for q in a) + "]"
        raise No("constant")

    def state_struct(self):
        if not self.state: return ""
        rows = []
        for k, t in self.state.items():
            if isinstance(t, tuple) and t[0] == "D" and not pairs(t): rows += [(self.snake(str(a)), rust("F" if b == "I" else b)) for a, b in t[1].items()]
            else: rows.append((self.snake(k), rust("F" if t == "I" else t)))
        return "/// What later parts need to know of earlier ones.\n#[derive(Default)]\nstruct State {\n" + "".join(f"{a}: {b},\n" for a, b in rows) + "}\n"

    def file(self):
        out = [self.constants(), self.state_struct()]
        for n in self.tree.body:
            if self.only and getattr(n, "name", None) not in self.only: continue
            if isinstance(n, (ast.FunctionDef, ast.ClassDef)) and n.name not in ("measure_height", "main", "local", "to_local"):
                try: out.append(self.function(n.name) if isinstance(n, ast.FunctionDef) else self.class_(n.name))
                except (No, KeyError, AttributeError, TypeError, IndexError, StopIteration) as e:
                    self.scopes.clear(); self.todo += 1
                    self.__dict__.pop("ty", None); self.__dict__.pop("e_Attribute", None)
                    out.append(f"// TODO ({type(e).__name__}: {e})\n" + "\n".join("//   " + l for l in ast.get_source_segment(self.src, n).split("\n")))
        if self.diam: out.insert(0, f"const DIAM: f64 = {float(self.values[0][0]['META']['diam'])!r};")
        body = "\n".join(q for q in out if q)
        for i, t in self.consts.items():
            if self.lazy(i) and t == "P": body = re.sub(rf"&{self.const(i)}\b", f"&*{self.const(i)}", body)
        for name, path in (("V3", "crate::geom::V3"), ("M3", "crate::geom::M3"), ("v", "crate::geom::v"), ("UP", "crate::geom::UP"), ("Pair", "crate::geom::Pair"), ("Op", "crate::sdf::Op"), ("Prim", "crate::sdf::Prim"), ("Field", "crate::sdf::Field"), ("Local", "crate::sdf::Local"),
                           ("Joints", "crate::kits::pose::Joints"), ("Rng", "crate::rng::Rng"), ("Noise2", "crate::noise::Noise2"), ("Noise3", "crate::noise::Noise3"), ("Pchip", "crate::kits::human::Pchip"), ("Result", "crate::Result"), ("Cfg", "crate::Cfg"), ("Built", "crate::Built"), ("Manifold", "crate::Manifold"), ("Pose", "crate::kits::pose::Pose")):
            plain = re.sub(r"//.*", "", body)
            if re.search(rf"(?<![\w:.]){name}\b" + (r"\(" if name == "v" else ""), plain): self.uses.add(path)
            else: self.uses.discard(path)
        d = ast.get_docstring(self.tree) or ""
        head = "".join(f"//! {l}\n" if l else "//!\n" for l in d.split("\n\n")[0].split("\n")) if not self.only else ""
        body = re.sub("\x01(?=\\s*\\.)", ".into_iter()", body).replace("\x01", "")
        return head + "\n".join(f"use {q};" for q in sorted(self.uses)) + "\n\n" + body


def translate(src, key, seen, values, only=None):
    return Tr(src, key, seen, values, only).file()
