"""Draft of a Rust model from a Python figure, statement by statement: same primitives, numbers and order. Used by `port.py draft`.

A code has a type: F number, I count or index, B truth value, V point, M rotation, P part, OP part with its blend, R random
numbers, N noise, C3 function of a point, Fn local function, ('L', t) list of t, ('T', [t, ...]) tuple. What cannot be translated
raises `No`, and the statement goes into the draft as a comment that starts with TODO."""
import ast
import io
import itertools
import re
import tokenize

KW = {'in', 'as', 'fn', 'let', 'type', 'move', 'ref', 'box', 'loop', 'match', 'use', 'mod', 'where', 'v', 'add', 'sub', 'rot', 'cfg'}
F, I, B, V, M, OP = 'F', 'I', 'B', 'V', 'M', 'OP'
SIGS, TOP, CALLS, KITS, ALIAS, comments = {}, {}, {}, {}, {}, {}  # of the file being translated: signatures given, functions done, calls by name, imported helpers, other names of config functions
RT = {'LV': '&[V3]', 'F': 'f64', 'I': 'usize', 'V': 'V3', '*V': 'V3', 'M': 'M3', 'Field': '&mut Field', 'OPS': '&mut Vec<Op>', 'N': '&Noise3', 'cfg': '&Cfg', 'LF': '&[f64]', 'S': '&str', 'B': 'bool', 'SEED': 'u64'}


def set_anew(fn, m, since):
    """Whether the name read at `m` always gets a new value between line `since` and there."""
    up = getattr(fn, "_up", None)
    if up is None: up = fn._up = {c: q for q in ast.walk(fn) for c in ast.iter_child_nodes(q)}
    at = m
    while at is not fn:
        inner, at = at, up[at]
        if isinstance(at, (ast.For, ast.comprehension)) and inner is not at.iter and at.target.lineno >= since and any(isinstance(q, ast.Name) and q.id == m.id for q in ast.walk(at.target)): return True
        if isinstance(at, (ast.ListComp, ast.GeneratorExp, ast.SetComp, ast.DictComp)) and any(q.id == m.id for g in at.generators for q in ast.walk(g.target) if isinstance(q, ast.Name)) and not any(m in ast.walk(g.iter) for g in at.generators[:1]): return True
        if isinstance(at, (ast.Lambda, ast.FunctionDef)) and at.lineno >= since and any(q.arg == m.id for q in at.args.args) and m not in [n for d in at.args.defaults for n in ast.walk(d)]: return True
        for body in (getattr(at, k, None) for k in ("body", "orelse")):
            if not isinstance(body, list) or inner not in body: continue
            for q in body[:body.index(inner)]:  # in the same block, before it: a plain assignment
                if isinstance(q, ast.Assign) and q.lineno >= since and any(isinstance(n, ast.Name) and isinstance(n.ctx, ast.Store) and n.id == m.id for g in q.targets for n in ast.walk(g)) and not any(isinstance(n, ast.Name) and n.id == m.id for n in ast.walk(q.value)): return True
    return False


class No(Exception):
    """There is no translation."""


L = lambda t: ('L', t)  # 'J' joints of a pose, 'PO' a pose, 'SD' a point per side, 'O' a point or None
isL = lambda t: isinstance(t, tuple) and t[0] == 'L'
LOOP = -1  # in place of the number of a variable: the variable of a loop that was not translated
isT = lambda t: isinstance(t, tuple) and t[0] == 'T'


KIT = {  # helpers of other files that Rust has: (module, name): (function, [parameter, type, default], what it returns)
    ('canine', '_basis'): ('basis', [['axis', V], ['hint', V]], M),
    ('canine', '_smoothstep'): ('smoothstep', [['e0', F], ['e1', F], ['x', F]], F),
    ('canine', 'FlatCone'): ('FlatCone::new', [['base', V], ['tip', V], ['r0', F], ['r1', F], ['t', F], ['side', V]], 'P'),
    ('sdf', 'frame'): ('frame', [['direction', V], ['up', V, 'UP']], ('T', [V, V, V])),
    ('parts', 'bezier_tube_ops'): ('bezier_tube_ops', [['p0', V], ['p1', V], ['p2', V], ['r0', F], ['r1', F], ['n', I, '12'], ['k', F, '0.05']], L(OP)),
    ('parts', 'bone_ops'): ('bone_ops', [['cfg', 'cfg'], ['a', V], ['b', V], ['r', F, '0.45'], ['knob', F, '0.85']], L(OP)),
    ('folk', 'mushroom_ops'): ('mushroom', [['cfg', 'cfg'], ['base', V], ['up', V], ['s', F, '1.0']], L(OP)),
    ('young_dragon', 'limb_tube'): ('limb', [['joints', 'LV'], ['radii', 'LF'], ['n_per', I, '6']], 'P'),
    ('young_dragon', 'catmull'): ('spline', [['pts', 'LV'], ['n_per', I, '6']], L(V)),
    ('young_dragon', 'arclen'): ('arclen', [['P', 'LV']], L(F)),
    ('young_dragon', 'claw_ops'): ('claw', [['cfg', 'cfg'], ['a', V], ['d', V], ['down', V], ['L', F], ['r0', F]], L(OP)),
    ('undead', 'tube_chunks'): ('tube_chunks', [['Q', 'LV'], ['rs', 'LF'], ['n', I, '24'], ['exact', B, 'false']], L('P')),
    ('undead', 'skull_ops'): ('skull_ops', [['cfg', 'cfg'], ['c', V], ['R', M], ['s', F, '1.0'], ['jaw_open', F, '10.0'], ['teeth', B, 'true']], ('T', [L(OP), 'info'])),
    ('undead', 'ribcage_ops'): ('ribcage_ops', [['cfg', 'cfg'], ['c', V], ['R', M], ['s', F, '1.1'], ['r', F, '0.34'], ['droop', F, '0.0']], L(OP)),
    ('canine', 'capsule_weight'): ('capsule_weight', [['X', V], ['caps', 'ANY']], F),
    ('magma_mephit', 'crust_fn'): ('crust', [['seed', 'SEED'], ['amp', F, '0.12'], ['crack', F, '0.14'], ['cell', F, '1.1']], 'C3'),
    ('candy', 'frosting'): ('frosting', [['H', F], ['R_top', F], ['seed', 'SEED'], ['height', F, '0.6'], ['swirl', F, '1.0']], OP),
    ('candy', 'gumdrop'): ('gumdrop', [['c', V], ['r', F], ['seed', 'SEED', '0']], OP),
    ('candy', 'sprinkle_ops'): ('sprinkles', [['cfg', 'cfg'], ['H', F], ['R_top', F], ['n', I], ['seed', 'SEED'], ['avoid', 'ANY', '&[]'], ['height', F, '0.6']], L(OP)),
    ('candy', 'wrapped_ops'): ('wrapped', [['cfg', 'cfg'], ['c', V], ['ax', V], ['r', F]], L(OP)),
}
J = ['J', 'J']
KIT.update({  # human.py, elemental.py
    ('human', 'solve_pose'): ('Pose::solve', [['pose', 'PO']], 'J'),
    ('human', 'torso_ops'): ('torso', [J, ['belly', F, '0.0'], ['chest_mul', F, '1.0']], L(OP)),
    ('human', 'arm_ops'): ('arm', [J, ['sx', F], ['sleeve', F, '1.15'], ['bare_forearm', B, 'false']], L(OP)),
    ('human', 'leg_ops'): ('leg', [J, ['sx', F], ['trouser', F, '1.08']], L(OP)),
    ('human', 'head_ops'): ('head', [['cfg', 'cfg'], J, ['ears', B, 'true'], ['hair', B, 'true'], ['jaw', F, '1.0'], ['masked', B, 'false']], ('T', [L(OP), L(OP)])),
    ('human', 'fist_ops'): ('fist', [['cfg', 'cfg'], ['c', V], ['axis', V], ['back', V], ['s', F, '1.0'], ['rh', 'skip']], ('T', [L(OP), L(OP)])),
    ('human', 'open_hand_ops'): ('open_hand', [['cfg', 'cfg'], ['c', V], ['fwd', V], ['palm', V], ['s', F, '1.0'], ['spread', F, '1.0']], L(OP)),
    ('ghoul', '_hand'): ('hand', [['cfg', 'cfg'], ['ops', 'into'], ['wrist', V], ['fwd', V], ['palm_n', V], ['s', F, '1.0'], ['spread', F, '12.0'], ['curl', F, '22.0'], ['talon', F, '1.0']], L(OP)),
    ('vine_blight', '_leaf'): ('leaf', [['cfg', 'cfg'], ['ops', 'into'], ['c', V], ['nrm', V], ['ax', V], ['size', F]], L(OP)),
    ('flameskull', 'lick'): ('lick', [['cfg', 'cfg'], ['ops', 'OPS'], ['p0', V], ['d0', V], ['length', F], ['r0', F], ['rng', 'R'], ['curl', V, 'v(0.0, 1.0, 0.3)'], ['fork', B, 'true'], ['n', I, '9']], '()'),
    ('bandit_captain', 'scimitar_ops'): ('scimitar', [['cfg', 'cfg'], ['c', V], ['ax', V], ['flat', V], ['length', F], ['s', F]], L(OP)),
    ('human_fighter', 'shield'): ('shield', [['cfg', 'cfg'], ['f', 'Field'], ['c', V], ['nrm', V], ['up_hint', V], ['seed', 'SEED']], '()'),
    ('dwarf', 'dwarf_face_ops'): ('dwarf_face_ops', [['cfg', 'cfg'], J, ['P', 'skip']], L(OP)),
    ('dwarf', 'wide_belt'): ('wide_belt', [['cfg', 'cfg'], ['f', 'Field'], J], '()'),
    ('bandit_kit', 'head_ops'): ('head_ops', [['cfg', 'cfg'], J, ['masked', B, 'false'], ['hair', B, 'true'], ['jaw', F, '1.0'], ['age', F, '0.0'], ['ears', B, 'true']], ('T', [L(OP), L(OP)])),
    ('parts', 'skull_ops'): ('crate::kits::monster::parts::skull_ops', [['cfg', 'cfg'], ['c', V], ['yaw', F, '0.0'], ['pitch', F, '0.0'], ['roll', F, '0.0'], ['scale', F, '1.0'], ['jaw', B, 'false'], ['decay_seed', 'skip', 'None']], L(OP)),
    ('elemental', 'catmull'): ('catmull', [['pts', 'LV'], ['n', I, '8']], L(V)),
    ('elemental', 'tube_ops'): ('tube_ops', [['pts', 'LV'], ['r0', F], ['r1', F], ['n', I, '8'], ['k', F, '0.1'], ['ease', F, '1.0'], ['op', 'skip']], L(OP)),
    ('elemental', 'rock'): ('rock', [['c', V], ['radii', V], ['R', M, 'M3::ID'], ['seed', 'SEED', '1'], ['amp', F, '0.6'], ['cell', F, '1.5']], 'P'),
    ('elemental', 'Octa'): ('octa', [['c', V], ['r', F], ['R', M, 'M3::ID']], 'P'),
    ('elemental', '_seg_frame'): ('seg_frame', [['a', V], ['b', V], ['hint', V]], M),
    ('elemental', 'blade_ops'): ('blade_ops', [['cfg', 'cfg'], ['root', V], ['direction', V], ['length', F], ['w0', F], ['sway', V], ['face', V], ['k', F, '0.35'], ['n', I, '6'], ['flat', F, '0.45']], L(OP)),
})
JOINTS = {**dict.fromkeys(('s', 'hs'), F), **dict.fromkeys(('Rp', 'Rc', 'Rh'), M), **dict.fromkeys(('pelvis', 'chest', 'neck', 'head', 'crown'), V)}  # the others are pairs
KIT.update({(m, '_limb'): ('limb', [['pts', 'LV'], ['rs', 'LF'], ['n', I, n]], 'P') for n, ms in
            (('5', ('darkmantle', 'giant_centipede', 'giant_snake', 'stirge', 'twig_blight', 'lamassu', 'nemean_lion', 'xiezhi')),
             ('6', ('apep', 'nekomata', 'sobek', 'thunderbird', 'dragon_turtle', 'gray_ooze'))) for m in ms})
KIT.update({(m, 'lerp'): ('lerp', [['a', V], ['b', V], ['t', F]], V) for m in ('boar', 'dire_wolf', 'giant_bat', 'owlbear', 'rat', 'wolf', 'biped')})


def is_op(n):
    """("add", part, blend)"""
    return isinstance(n, ast.Tuple) and len(n.elts) == 3 and isinstance(n.elts[0], ast.Constant) and n.elts[0].value in ('add', 'sub')


def read_comments(src):
    comments.clear()
    for t in tokenize.generate_tokens(io.StringIO(src).readline):
        if t.type == tokenize.COMMENT:
            own = src.splitlines()[t.start[0]-1].strip().startswith('#')
            comments[t.start[0]] = (own, t.string.lstrip('# ').replace('noqa: E731', '').strip())

CONSTS = {}  # constants of the module: type by name


def is_point(fn):
    """The function only makes an array of its arguments: V = lambda *a: np.array(a, float)."""
    b = fn.body[-1].value if isinstance(fn.body, list) and isinstance(fn.body[-1], ast.Return) else fn.body
    p = fn.args.vararg or (fn.args.args[0] if len(fn.args.args) == 1 else None)
    return bool(p) and isinstance(b, ast.Call) and re.fullmatch(rf'np\.(as)?array\({p.arg}(, float)?\)', ast.unparse(b)) is not None


def snake(name):
    return re.sub(r'(?<=[a-z0-9])([A-Z])', r'_\1', name.strip('_')).lower()


def signature(name, fn):
    """[parameter, type, default] of a helper: as given, or read off its body and the calls of it."""
    if name in SIGS: return [q.split(':') for q in SIGS[name].split(',')]
    if fn.args.vararg: return [[fn.args.vararg.arg, '*V']]
    ar, body = fn.args.args, fn.body if isinstance(fn.body, list) else [fn.body]
    nodes = [n for b in body for n in ast.walk(b)]
    called = {n.func.id for n in nodes if isinstance(n, ast.Call) and isinstance(n.func, ast.Name)}
    fields = {n.func.value.id for n in nodes if isinstance(n, ast.Call) and isinstance(n.func, ast.Attribute) and n.func.attr in ('add', 'sub', 'apply') and isinstance(n.func.value, ast.Name)}
    lists = {n.func.value.id for n in nodes if isinstance(n, ast.Call) and isinstance(n.func, ast.Attribute) and n.func.attr in ('append', 'extend') and isinstance(n.func.value, ast.Name) and re.search(r'ops$', n.func.value.id)}
    counts = {q.id for n in nodes if isinstance(n, ast.Call) and ast.unparse(n.func) == 'range' for q in ast.walk(n) if isinstance(q, ast.Name)}
    dotted = {  # used as a point
        q.id for n in nodes if isinstance(n, ast.BinOp) and isinstance(n.op, ast.MatMult) and isinstance(n.right, ast.Name) for q in [n.right]}
    dotted |= {n.args[0].id for n in nodes if isinstance(n, ast.Call) and ast.unparse(n.func) in ('np.asarray', 'np.array', '_n') and n.args and isinstance(n.args[0], ast.Name)}
    out = []
    for i, p in enumerate(ar):
        d = i - len(ar) + len(fn.args.defaults); d = fn.args.defaults[d] if d >= 0 else None
        given = [c.args[i] if i < len(c.args) else next((k.value for k in c.keywords if k.arg == p.arg), None) for c in CALLS.get(name, [])]
        given = [g for g in given if g is not None]
        point = lambda g: isinstance(g, (ast.Tuple, ast.List)) and len(g.elts) == 3 or isinstance(g, ast.Call) and ast.unparse(g.func) in ('np.array', '_n', 'np.cross')
        number = lambda g: isinstance(g, ast.UnaryOp) and number(g.operand) or isinstance(g, ast.Constant) and isinstance(g.value, (int, float)) or isinstance(g, ast.Call) and re.match(r'math\.|config\.|rf$|fp$|_tip$|abs$', ast.unparse(g.func))
        if isinstance(d, ast.Constant) and d.value is None and any(isinstance(n, ast.IfExp) and ast.unparse(n.test) == f'{p.arg} is None' and ast.unparse(n.orelse).endswith('@ ' + p.arg) for n in nodes):
            out.append([p.arg, M, 'M3::ID']); continue
        if p.arg == 'rf': out.append([p.arg, 'skip']); ALIAS['rf'] = 'config.r_feature'; continue
        if any(isinstance(g, ast.Constant) and isinstance(g.value, bool) for g in given + [d]): t = B
        elif any(isinstance(g, ast.Constant) and isinstance(g.value, str) for g in given + [d]): t = 'S'
        elif p.arg in fields: t = 'Field'
        elif p.arg in lists: t = 'OPS'
        elif p.arg in called: t = 'N'
        elif p.arg in counts: t = I
        elif p.arg in dotted or any(map(point, given)): t = V
        elif any(map(number, given)) or isinstance(d, ast.Constant): t = F
        elif re.fullmatch(r'[RM][a-z]?|rot|mat', p.arg): t = M
        elif p.arg in ('i', 'j'): t = I
        else: t = V if re.fullmatch(r'[a-dpqovun]|[pqc][0-9a-z]|pos|center|top|tip|base|ax|axis|dir|out|up', p.arg) else F
        if isinstance(d, ast.Constant) and d.value is None and any(isinstance(n, ast.IfExp) and ast.unparse(n.test) == f'{p.arg} is None' and isinstance(n.orelse, ast.BinOp) and isinstance(n.orelse.op, ast.MatMult) for n in nodes): out.append([p.arg, M, 'M3::ID']); continue
        if t in (B, 'S') and isinstance(d, ast.Constant): out.append([p.arg, t, s_lit(d.value)]); continue
        if d is not None and not (t in (F, I) and isinstance(d, ast.Constant) and isinstance(d.value, (int, float))): d = None
        out.append([p.arg, t] + ([] if d is None else [str(d.value) if t == I else num(d.value)]))
    if isinstance(fn, ast.FunctionDef) and fn.col_offset == 0 and re.search(r'\bconfig\.|\b_tip\(|\brf\(', ast.unparse(fn)): out.insert(0, ['cfg', 'cfg'])
    return out


def s_lit(x): return f'"{x}"' if isinstance(x, str) else str(x).lower()
def num(x):
    s = repr(float(x)).replace('e-0', 'e-').replace('e+0', 'e')
    return s
def P(c, p, need): return f'({c})' if p < need else c

class Captures(ast.NodeTransformer):
    """lambda X, Y, Z, c=c, m=mat: ... only fixes the values of c and mat; a Rust closure does that by itself."""
    def visit_Lambda(self, n):
        self.generic_visit(n)
        k = len(n.args.args) - len(n.args.defaults)
        if k < 3 or not n.args.defaults or not all(isinstance(d, ast.Name) for d in n.args.defaults): return n
        names = {a.arg: d.id for a, d in zip(n.args.args[k:], n.args.defaults)}
        for q in ast.walk(n.body):
            if isinstance(q, ast.Name): q.id = names.get(q.id, q.id)
        n.args.args, n.args.defaults = n.args.args[:k], []
        return n


class Fn:
    def __init__(s, tree, names=()):
        s.env, s.map, s.taken = [{}], {}, set(KW) | set(names)
        s.out, s.muts, s.nid, s.needs = [], set(), 0, set()
        s.stored = {q.id for n in ast.walk(tree) if is_op(n) for q in ast.walk(n) if isinstance(q, ast.Name)}  # names in parts that go into a list: the part must own them
        s.tree, s.base, s.ends, s.loops, s.tails = tree, 0, [], [], {}  # `base`: where the innermost function starts in `env`
        s.xyz, s.own = None, ''  # names of a closure's coordinates; `move ` where its result outlives the function
        s.pushed = {n.func.value.id for n in ast.walk(tree) if isinstance(n, ast.Call) and isinstance(n.func, ast.Attribute) and n.func.attr == 'append' and isinstance(n.func.value, ast.Name)}
        s.pushed |= {n.target.id for n in ast.walk(tree) if isinstance(n, ast.AugAssign) and isinstance(n.target, ast.Name)}
        allnames = {n.id for n in ast.walk(tree) if isinstance(n, ast.Name)} | {a.arg for n in ast.walk(tree) if isinstance(n, ast.arg) for a in [n]}
        for n in sorted(allnames, key=lambda n: (n not in ('H', 'R_top'), n != n.lower() or n.endswith('_'), n)):
            r = re.sub(r'(?<=[a-z0-9])([A-Z])', r'_\1', n).lower().strip('_') or 'u'
            if r in s.taken or r in s.map.values():
                r0 = r
                for c in (r0 + 's', r0 + '1', r0 + '2', r0 + '3', r0 + '4'):
                    if c not in s.taken and c not in s.map.values() and c not in allnames: r = c; break
            s.map[n] = r
    def look(s, n):
        for e in reversed(s.env):
            if n in e: return e[n]
        if n in CONSTS: return CONSTS[n], 0
        raise No('name ' + n)
    def decl(s, n, t):
        if s.xyz: s.xyz.pop(n, None)
        s.nid += 1; s.env[-1][n] = (t, s.nid); return f'@{s.nid}@{s.map[n]}'
    # ---- expressions: (code, type, prec)
    def lit(s, n):
        if isinstance(n, ast.Constant) and isinstance(n.value, (int, float)) and not isinstance(n.value, bool): return n.value
        if isinstance(n, ast.UnaryOp) and isinstance(n.op, ast.USub):
            x = s.lit(n.operand); return None if x is None else -x
    def f(s, n, need=0):
        c, p = s.fl(n); return P(c, p, need)
    def fl(s, n):  # as float
        x = s.lit(n)
        if x is not None: return num(x), 80 if x < 0 else 100
        if isinstance(n, ast.BinOp) and isinstance(n.op, (ast.Add, ast.Sub, ast.Mult)) and s.e(n)[1] == I:
            o, pr = {ast.Add: ('+', 60), ast.Sub: ('-', 60), ast.Mult: ('*', 70)}[type(n.op)]
            return f'{s.f(n.left, pr)} {o} {s.f(n.right, pr + 1)}', pr
        if isinstance(n, ast.IfExp):
            return f'if {s.cond(n.test)} {{ {s.f(n.body)} }} else {{ {s.f(n.orelse)} }}', 0
        c, t, p = s.e(n)
        if t == I: return f'{P(c, p, 80)} as f64', 75
        if t == F: return c, p
        raise No(f'float wanted: {ast.unparse(n)} is {t}')
    def recv(s, n):  # receiver of a float method
        x = s.lit(n)
        if x is not None: return f'{num(x)}_f64' if x >= 0 else f'({num(x)}_f64)'
        for q in ast.walk(n):
            if isinstance(q, ast.Name) and not (s.xyz and q.id in s.xyz) and any(q.id in e and e[q.id][0] == F for e in s.env): s.needs.add(s.look(q.id)[1])
        if isinstance(n, ast.IfExp) and s.lit(n.body) is not None: return '(' + re.sub(r'(\d)( \})', r'\1_f64\2', s.f(n), count=1) + ')'
        return s.f(n, 90)
    def i(s, n, need=0):
        c, t, p = s.e(n)
        if t == F and s.lit(n) is not None and float(s.lit(n)).is_integer(): return str(int(s.lit(n)))
        if t != I: raise No('int wanted: ' + ast.unparse(n))
        return P(c, p, need)
    def vec(s, n, need=0):
        c, p = s.ve(n); return P(c, p, need)
    def ve(s, n):
        if isinstance(n, (ast.Tuple, ast.List)) and len(n.elts) == 3:
            x = [s.lit(e) for e in n.elts]
            if x == [0, 0, 1]: return 'UP', 100
            if None not in x and x[0] == x[1] == x[2]: return f'V3::splat({num(x[0])})', 100
            return f'v({", ".join(s.f(e) for e in n.elts)})', 100
        if isinstance(n, (ast.Tuple, ast.List)) and len(n.elts) == 2:
            return f'v({", ".join(s.f(e) for e in n.elts)}, 0.0)', 100
        c, t, p = s.e(n)
        if t == V: return c, p
        if t in (F, I): return f'V3::splat({s.f(n)})', 100
        raise No(f'vec wanted: {ast.unparse(n)} is {t}')
    def mat(s, n): 
        c, t, p = s.e(n)
        if t != M: raise No('mat wanted')
        return c
    def cond(s, n):
        c, t, p = s.e(n)
        return f'{P(c, p, 45)} != 0' if t == I else c
    def pts(s, n):  # a slice of points
        if isinstance(n, ast.List): return f'&[{", ".join(s.vec(e) for e in n.elts)}]'
        c, t, p = s.e(n)
        if not isL(t): raise No('points wanted')
        return '&' + P(c, p, 80)
    def rads(s, n):
        if isinstance(n, ast.List): return f'&[{", ".join(s.f(e) for e in n.elts)}]'
        c, t, p = s.e(n)
        return '&' + P(c, p, 80)
    memo, depth = {}, 0
    def e(s, n):  # every caller asks for code and type separately: without the memo, deep expressions take exponential time
        key = id(n), s.nid, len(s.env), id(s.env[-1]) if s.env else 0, tuple(s.xyz.items()) if s.xyz else None
        if not s.depth: s.memo = {}
        if key not in s.memo:
            s.depth += 1
            try: s.memo[key] = n, s.e_new(n), None
            except No as x: s.memo[key] = n, None, x
            finally: s.depth -= 1
        _, r, x = s.memo[key]
        if x: raise x
        return r
    def e_new(s, n):
        x = s.lit(n)
        if x is not None: return (num(x), F, 80 if x < 0 else 100) if isinstance(x, float) or x < 0 else (str(x), I, 100)
        return getattr(s, 'e_' + type(n).__name__, s.bad)(n)
    def bad(s, n): raise No(type(n).__name__ + ' ' + ast.unparse(n)[:60])
    def e_Constant(s, n):
        if isinstance(n.value, bool): return str(n.value).lower(), B, 100
        if isinstance(n.value, str): return '"' + n.value + '"', 'S', 100
        s.bad(n)
    def e_Name(s, n):
        if s.xyz and n.id in s.xyz: return f'{s.xyz["pt"]}[{s.xyz[n.id]}]', F, 100
        t = s.look(n.id)[0]
        if n.id in CONSTS and not any(n.id in e for e in s.env): return n.id, t, 100
        return ('&' if t == 'P' else '') + s.map[n.id], t, 100
    def e_Attribute(s, n):
        c = ast.unparse(n)
        if c in ('math.pi', 'np.pi'): return 'PI', F, 100
        if n.attr in ('c', 's', 'R') and isinstance(n.value, ast.Name) and s.look(n.value.id)[0] == 'LO': return f'{s.map[n.value.id]}.{n.attr.lower()}', {'c': V, 's': F, 'R': M}[n.attr], 100
        if n.attr == 'ops': return s.e(n.value)
        if c == 'config.FDM': return 'cfg.fdm', B, 100
        s.bad(n)
    def e_UnaryOp(s, n):
        if isinstance(n.op, ast.Not): return f'!{P(s.cond(n.operand), s.e(n.operand)[2], 80)}', B, 80
        c, t, p = s.e(n.operand)
        if t == I: return f'-{s.f(n.operand, 80)}', F, 80
        return f'-{P(c, p, 80)}', t, 80
    def e_BoolOp(s, n):
        o, pr = ('&&', 30) if isinstance(n.op, ast.And) else ('||', 20)
        return f' {o} '.join(P(s.cond(v), s.e(v)[2], pr) for v in n.values), B, pr
    def e_Compare(s, n):
        xs = [n.left] + n.comparators; out = []
        for a, o, b in zip(xs, n.ops, xs[1:]):
            if isinstance(o, (ast.Is, ast.IsNot)) and isinstance(b, ast.Constant) and b.value is None and s.e(a)[1] == 'O':
                out.append(f'{s.e(a)[0]}.is_{"none" if isinstance(o, ast.Is) else "some"}()'); continue
            if isinstance(o, ast.In) and isinstance(b, ast.Tuple):
                out.append(f'[{", ".join(s.i(q) for q in b.elts)}].contains(&{s.i(a)})'); continue
            op = {'Lt': '<', 'Gt': '>', 'LtE': '<=', 'GtE': '>=', 'Eq': '==', 'NotEq': '!='}.get(type(o).__name__)
            if not op: s.bad(n)
            if s.e(a)[1] == s.e(b)[1] == 'S': out.append(f'{s.e(a)[0]} {op} {s.e(b)[0]}'); continue
            ii = s.e(a)[1] == s.e(b)[1] == I
            g = s.i if ii else s.f
            l = g(a, 61); l = f'({l})' if ' as ' in l and op == '<' and not l.startswith('(') else l
            out.append(f'{l} {op} {g(b, 61)}')
        return ' && '.join(out), B, 40 if len(out) == 1 else 30
    def e_IfExp(s, n):
        if re.fullmatch(r'\w+ is None', ast.unparse(n.test)) and s.look(n.test.left.id)[0] == M: return s.e(n.orelse)  # no rotation is M3::ID
        if isinstance(n.body, ast.Tuple) and isinstance(n.orelse, ast.Tuple) and not (len(n.body.elts) == 3 and s.elt_t(n.body.elts[0]) in (F, I)):
            a, b = s.e_seq(n.body), s.e_seq(n.orelse)
            if a[1] == b[1]: return f'if {s.cond(n.test)} {{ vec!{a[0]} }} else {{ vec!{b[0]} }}', a[1], 0
        q = n.test
        if isinstance(q, ast.Compare) and isinstance(q.ops[0], ast.Is) and isinstance(q.left, ast.Name) and s.look(q.left.id)[0] == M: return s.e(n.orelse)  # a rotation whose default is none
        if isinstance(q, ast.Compare) and isinstance(q.ops[0], ast.IsNot) and isinstance(q.left, ast.Name) and s.look(q.left.id)[0] == 'O':
            c = s.map[q.left.id]
            s.env.append({q.left.id: (V, 0)})
            try: a, t = (s.vec(n.body), V) if isinstance(n.body, ast.Tuple) or s.e(n.body)[1] == V else (s.f(n.body), F)
            finally: s.env.pop()
            return f'{c}.map_or({s.vec(n.orelse) if t == V else s.f(n.orelse)}, |{c}| {a})', t, 100
        a, b = s.e(n.body)[1] if not isinstance(n.body, ast.Tuple) else V, s.e(n.orelse)[1] if not isinstance(n.orelse, ast.Tuple) else V
        g, t = (s.vec, V) if V in (a, b) else (s.i, I) if a == b == I else (s.f, F) if {a, b} <= {F, I} else (lambda m: s.e(m)[0], a)
        return f'if {s.cond(n.test)} {{ {g(n.body)} }} else {{ {g(n.orelse)} }}', t, 0
    def e_BinOp(s, n):
        op = type(n.op).__name__
        if op == 'Mult' and isinstance(n.left, ast.List) and len(n.left.elts) == 1:
            c, t = (s.vec(n.left.elts[0]), V) if isinstance(n.left.elts[0], ast.Tuple) or s.e(n.left.elts[0])[1] == V else (s.f(n.left.elts[0]), F)
            m = s.i(n.right); k = s.lit(n.right)
            return (f'[{c}; {m}]' if k else f'vec![{c}; {m}]'), L(t), 100
        def parts(m):
            if isinstance(m, ast.BinOp) and isinstance(m.op, ast.Add): return parts(m.left) + parts(m.right)
            return [m]
        if op == 'Add':
            ps = parts(n)
            if any(isinstance(q, ast.List) or isinstance(q, ast.BinOp) and isinstance(q.op, ast.Mult) and isinstance(q.left, ast.List) or isinstance(q, ast.Name) and isL(s.look(q.id)[0]) for q in ps):
                out, ty = [], None
                for q in ps:
                    if isinstance(q, ast.List) and all(s.lit(e) is not None or s.e(e)[1] in (F, I) for e in q.elts): c, t, p = f'[{", ".join(s.f(e) for e in q.elts)}]', L(F), 100
                    else: c, t, p = s.e(q)
                    if not isL(t) or t[1] == OP: raise No('list sum')
                    ty = t; out.append('&' + P(c, p, 80) + ('[..]' if not out else ''))
                return f'[{", ".join(out)}].concat()', ty, 100
        tu = lambda m: V if isinstance(m, (ast.Tuple, ast.List)) and len(m.elts) == 3 else s.e(m)[1]
        a, b = tu(n.left), tu(n.right)
        if op == 'MatMult':
            if a == M: return (f'{P(s.mat(n.left), s.e(n.left)[2], 70)} * {s.vec(n.right, 71)}', V, 70) if b == V else (f'{s.mat(n.left)} * {P(s.mat(n.right), s.e(n.right)[2], 71)}', M, 70)
            return f'{s.vec(n.left, 90)}.dot({s.vec(n.right)})', F, 100
        if V in (a, b):
            if op in ('Add', 'Sub'):
                o = '+' if op == 'Add' else '-'
                return f'{s.vec(n.left, 60)} {o} {s.vec(n.right, 61)}', V, 60
            if op == 'Mult':
                if a == b: return f'{s.vec(n.left, 90)}.zip({s.vec(n.right)}, |a, b| a * b)', V, 100
                if a == V: return f'{s.vec(n.left, 70)} * {s.f(n.right, 71)}', V, 70
                return f'{s.vec(n.right, 70)} * {s.f(n.left, 71)}', V, 70
            if op == 'Div' and a == b: return f'{s.vec(n.left, 90)}.zip({s.vec(n.right)}, |a, b| a / b)', V, 100
            if op == 'Div' and b != V: return f'{s.vec(n.left, 70)} / {s.f(n.right, 71)}', V, 70
            s.bad(n)
        if op == 'Pow':
            x = s.lit(n.right)
            if isinstance(x, int): return f'{s.recv(n.left)}.powi({x})', F, 100
            return f'{s.recv(n.left)}.powf({s.f(n.right)})', F, 100
        if op == 'FloorDiv' and a == b == I: return f'{s.i(n.left, 70)} / {s.i(n.right, 71)}', I, 70
        if op == 'Mod':
            if a == b == I: return f'{s.i(n.left, 70)} % {s.i(n.right, 71)}', I, 70
            return f'modulo({s.f(n.left)}, {s.f(n.right)})', F, 100
        o, pr = {'Add': ('+', 60), 'Sub': ('-', 60), 'Mult': ('*', 70), 'Div': ('/', 70)}[op]
        if a == b == I and op != 'Div': return f'{s.i(n.left, pr)} {o} {s.i(n.right, pr + 1)}', I, pr
        if op == 'Mult' and s.lit(n.left) == 2 and ast.unparse(n.right) in ('math.pi', 'np.pi'): return 'TAU', F, 100
        return f'{s.f(n.left, pr)} {o} {s.f(n.right, pr + 1)}', F, pr
    def e_Subscript(s, n):
        if ast.unparse(n) == "META['diam']": return 'DIAM', F, 100
        c, t, p = s.e(n.value); k = n.slice
        if t == 'J' and isinstance(k, ast.Tuple): return f'{c}.{k.elts[0].value}[{s.f(k.elts[1])}]', V, 100
        if t == 'J' and k.value in JOINTS: return f'{c}.{k.value.lower()}', JOINTS[k.value], 100
        if t == M and isinstance(k, ast.Tuple) and all(s.lit(q) is not None for q in k.elts): return f'{c}.0[{s.lit(k.elts[1])}][{s.lit(k.elts[0])}]', F, 100
        if t == 'SD': return f'{c}[{s.f(k)}]', V, 100
        if t == M and isinstance(k, ast.Tuple) and len(k.elts) == 2 and isinstance(k.elts[0], ast.Slice) and s.lit(k.elts[1]) is not None: return f'{c}.0[{k.elts[1].value}]', V, 100
        c = P(c, p, 90)
        if isinstance(k, ast.Slice):
            ln = lambda q, d: d if q is None else (f'{c}.len() - {-s.lit(q)}' if (s.lit(q) or 0) < 0 else s.i(q))
            r = f'{ln(k.lower, "")}..{ln(k.upper, "")}'
            it = f'{c}' if r == '..' else f'{c}[{r}]'
            if k.step is not None:
                return f'{it}.iter().step_by({s.i(k.step)}).copied().collect::<Vec<_>>()', t, 100
            return f'{it}.to_vec()', t, 100
        if t == V: return f'{c}[{s.i(k)}]', F, 100
        if isT(t): return f'{c}.{s.i(k)}', t[1][s.lit(k)], 100
        if isL(t):
            x = s.lit(k)
            if x is not None and x < 0: return f'{c}[{c}.len() - {-x}]', t[1], 100
            return f'{c}[{s.i(k)}]', t[1], 100
        s.bad(n)
    def seq_t(s, elts):  # common type of elements
        ts = [s.elt_t(e) for e in elts]
        if V in ts and all(t == V or isT(t) and len(t[1]) == 3 for t in ts): return V
        if all(isT(t) for t in ts):
            return ('T', [s.join([t[1][i] for t in ts]) for i in range(len(ts[0][1]))])
        return s.join(ts)
    def join(s, ts):
        if len(set(map(str, ts))) == 1: return ts[0]
        if set(ts) <= {F, I}: return F
        raise No(f'mixed list {ts}')
    def elt_t(s, e, depth=0):
        if isinstance(e, (ast.Tuple, ast.List)) and not is_op(e):
            if len(e.elts) == 3 and depth > 0: return V
            return ('T', [s.elt_t(q, depth + 1) for q in e.elts])
        return s.e(e)[1]
    def as_t(s, e, t):
        if t == F: return s.f(e)
        if t == I: return s.i(e)
        if t == V: return s.vec(e)
        if isT(t): return '(' + ', '.join(s.as_t(q, u) for q, u in zip(e.elts, t[1])) + ')'
        return s.e(e)[0]
    def e_Dict(s, n):
        ks = [s.lit(k) if s.lit(k) is not None else k.value for k in n.keys]
        if sorted(ks, key=str) == [-1, 1]:
            q = dict(zip(ks, map(s.vec, n.values))); return f'Sides({q[-1]}, {q[1]})', 'SD', 100
        if 'pelvis' not in ks: s.bad(n)
        return 'Pose { ' + ''.join(f'{k}: {s.e(q)[0] if isinstance(q, (ast.Dict, ast.Name)) and s.e(q)[1] == "SD" else s.vec(q) if isinstance(q, ast.Tuple) or s.e(q)[1] == V else s.f(q)}, ' for k, q in zip(ks, n.values)) + '..Pose::default() }', 'PO', 100
    def e_List(s, n): return s.e_seq(n)
    def e_Tuple(s, n):
        if is_op(n):
            own, s.own = s.own, 'move '
            try: c, t, _ = s.e(n.elts[1])
            finally: s.own = own
            if t != 'P': raise No('part wanted')
            return f'{n.elts[0].value}({c.lstrip("&")}, {s.f(n.elts[2])})', OP, 100
        return s.e_seq(n)
    def e_seq(s, n, single=False):
        t = s.seq_t(n.elts)
        if isT(t) and single and all(isinstance(e, (ast.Tuple, ast.List)) and len(e.elts) == 3 for e in n.elts): t = V
        c = f'[{", ".join(s.as_t(e, t) for e in n.elts)}]'
        return c, L(t), 100
    # ---- iteration: (code of an iterator, element type)
    def it(s, n, target=None):
        if isinstance(n, (ast.Tuple, ast.List)):
            c, t, p = s.e_seq(n, isinstance(target, ast.Name)); return c, t[1]
        if isinstance(n, ast.IfExp):
            a, b = s.it(n.body, target), (None, None) if isinstance(n.orelse, ast.Tuple) and not n.orelse.elts else s.it(n.orelse, target)
            return None, (n, a, b)
        if isinstance(n, ast.Call):
            c = ast.unparse(n.func); a = n.args
            if c == 'range':
                a_, b_ = (None, a[0]) if len(a) == 1 else a[:2]
                r = f'{s.i(a_, 61) if a_ is not None else 0}..{s.i(b_, 61)}'
                return (f'({r}).step_by({s.i(a[2])})' if len(a) == 3 else r), I
            if c == 'enumerate':
                q, t = s.it(a[0], target.elts[1] if isinstance(target, ast.Tuple) else None)
                q = f'({q})' if '..' in q[:8] else q
                return f'{q}{"" if re.match(r"(linspace|arange)", q) or "iter()" in q else ".into_iter()"}.enumerate()', ('T', [I, t])
            if c == 'zip' and len(a) == 2:
                (x, t), (y, u) = s.it(a[0]), s.it(a[1])
                if x is None or y is None: raise No('conditional zip')
                x = f'({x})' if re.match(r'[\w ()]+\.\.', x) else x
                return f'{x}{".into_iter()" if x.startswith("[") else ""}.zip({y})', ('T', [t, u])
            if c in ('np.radians', 'np.deg2rad') and isinstance(a[0], (ast.Tuple, ast.List)): return f'[{", ".join(s.f(q) for q in a[0].elts)}].map(f64::to_radians)', F
            if c == 'np.linspace' and any(k.arg == 'endpoint' for k in n.keywords): m = s.i(a[2]); return f'linspace({s.f(a[0])}, {s.f(a[1])}, {m} + 1).take({m})', F
            if c == 'np.linspace': return f'linspace({s.f(a[0])}, {s.f(a[1])}, {s.i(a[2])})', F
            if c == 'np.arange' and len(a) == 3: return f'arange({", ".join(s.f(q) for q in a)})', F
        c, t, p = s.e(n)
        if t == L('P') or t == L(OP): return f'{c}.into_iter()', t[1]
        if isL(t): return re.sub(r'\.collect::<Vec<_>>\(\)$', '', c) if c.endswith('.collect::<Vec<_>>()') else f'{c}.iter().copied()', t[1]
        s.bad(n)
    def bind(s, tgt, t):  # pattern for a loop or let
        if isinstance(tgt, ast.Name): return s.decl(tgt.id, t)
        if t == V: return 'V3([' + ', '.join(s.bind(q, F) for q in tgt.elts) + '])'
        return '(' + ', '.join(s.bind(q, u) for q, u in zip(tgt.elts, t[1])) + ')'
    def e_ListComp(s, n):
        g, = n.generators
        c, t = s.it(g.iter, g.target)
        if c is None: s.bad(n)
        s.env.append({}); pat = s.bind(g.target, t)
        if g.ifs:
            c = c + '.into_iter()' if c.startswith('[') else f'({c})' if re.match(r'[\w /]+\.\.', c) else c
            c += f'.filter(|&{pat}| {" && ".join(s.cond(q) for q in g.ifs)})'
        if isinstance(n.elt, (ast.Tuple, ast.List)) and len(n.elt.elts) == 3 and not is_op(n.elt): body, bt = s.vec(n.elt), V
        else: body, bt, _ = s.e(n.elt)
        if bt == I: body, bt = s.f(n.elt), F
        s.env.pop()
        if t == F and isinstance(g.target, ast.Name): pat += ': f64'
        if c.startswith('['): return f'{c}.map(|{pat}| {body})', L(bt), 100
        c = f'({c})' if re.match(r'[\w /]+\.\.', c) else c
        return f'{c}.map(|{pat}| {body}).collect::<Vec<_>>()', L(bt), 100
    e_GeneratorExp = e_ListComp
    # ---- closures on X, Y, Z
    def closure(s, args, body, names):
        ids = {n.id for q in body for n in ast.walk(q) if isinstance(n, ast.Name)}
        used_r = {s.map.get(x, x) for x in ids}
        pt = next(c for c in ('p', 'q', 'u', 'pt') if c not in used_r)
        old, base = s.xyz, s.base; s.xyz = dict(zip(names, range(3)), pt=pt)
        try:
            if len(body) == 1 and not isinstance(body[0], ast.stmt): return f'{s.own}|{pt}: V3| {s.f(body[0])}'
            keep, s.out = s.out, []
            s.env.append({}); s.base = len(s.env) - 1; s.ends.append(body[-1].end_lineno)
            for q in body[:-1]: s.stmt(q)
            s.ends.pop()
            if not isinstance(body[-1], ast.Return): raise No('closure without return')
            r = s.f(body[-1].value); inner, s.out = s.out, keep
            s.env.pop()
            return f'{s.own}|{pt}: V3| {{\n' + '\n'.join(inner) + f'\n{r}\n}}'
        finally: s.xyz, s.base = old, base
    def func_arg(s, n):
        if isinstance(n, ast.Lambda): return s.closure(None, [n.body], [a.arg for a in n.args.args][:3])
        return s.map[n.id] + '.clone()' if s.own else '&' + s.map[n.id]
    # ---- calls
    def e_Call(s, n):
        c = ast.unparse(n.func); a = n.args; kw = {k.arg: k.value for k in n.keywords}
        f = s.f; c = ALIAS.get(c, c)
        if c in KITS and not any(c in e for e in s.env):
            fn, sig, ret = KITS[c]
            if fn == 'tube_ops' and (o := kw.pop('op', None)): return f'cuts({s.e(ast.Call(n.func, a, [k for k in n.keywords if k.arg != "op"]))[0]})', L(OP), 100
            if fn == 'FlatCone::new' and 'rr' in kw:
                rr = f(kw.pop('rr')); return f'{fn}({s.args(sig, a, kw)}).rounded({rr})', ret, 100
            if fn == 'limb' and 'swell' in kw:
                q = kw.pop('swell'); return f'limb_swell({s.args(sig, a, kw)}, &{s.e_seq(q)[0]})', ret, 100
            if len(a) > len([q for q in sig if q[1] != 'cfg']) or set(kw) - {q[0] for q in sig}: raise No('more arguments than the Rust ' + fn)
            if fn == 'lerp': return f'{s.vec(a[0], 90)}.lerp({s.vec(a[1])}, {f(a[2])})', V, 100
            return f'{fn}({s.args(sig, a, kw)})', ret, 100
        if c == 'OpList': return 'Vec::<Op>::new()', L(OP), 100
        if c == 'Local': return f'Local {{ c: {s.vec(a[0])}, r: {s.mat(a[1])}, s: {f(a[2]) if len(a) > 2 else "1.0"} }}', 'LO', 100
        if isinstance(n.func, ast.Call): return f'{s.prim(n.func)[0]}.at({s.scaled(a)})', F, 100
        m = {'math.sin': 'sin', 'np.sin': 'sin', 'math.cos': 'cos', 'np.cos': 'cos', 'math.tan': 'tan', 'math.sqrt': 'sqrt', 'np.sqrt': 'sqrt', 'abs': 'abs', 'np.abs': 'abs',
             'np.tanh': 'tanh', 'math.exp': 'exp', 'np.exp': 'exp', 'math.radians': 'to_radians', 'np.radians': 'to_radians', 'math.degrees': 'to_degrees', 'np.floor': 'floor', 'math.asin': 'asin', 'math.acos': 'acos'}
        if c in ('np.abs', 'abs') and s.e(a[0])[1] == V: return f'{s.vec(a[0], 90)}.max(-{s.vec(a[0], 90)})', V, 100
        if c in m: return f'{s.recv(a[0])}.{m[c]}()', F, 100
        m = {'np.maximum': 'max', 'np.minimum': 'min', 'math.atan2': 'atan2', 'np.arctan2': 'atan2', 'math.hypot': 'hypot', 'np.hypot': 'hypot', 'math.copysign': 'copysign'}
        if c in m: return f'{s.recv(a[0])}.{m[c]}({f(a[1])})', F, 100
        if c in ('any', 'all') and len(a) == 1 and isinstance(a[0], (ast.GeneratorExp, ast.ListComp)):
            g, = a[0].generators; q, t = s.it(g.iter, g.target)
            if q is None or g.ifs: s.bad(n)
            s.env.append({}); pat = s.bind(g.target, t); body = s.cond(a[0].elt); s.env.pop()
            q = q + '.into_iter()' if q.startswith('[') else f'({q})' if re.match(r'[\w /]+\.\.', q) else q
            return f'{q}.{c}(|{pat}| {body})', B, 100
        if c == 'np.searchsorted': return f'{s.e(a[0])[0]}.partition_point(|&a| a < {f(a[1])})', I, 100
        if c == 'np.interp' and len(a) == 3:
            rad = lambda q: '&[' + ', '.join(f(e) for e in q.elts) + ']' if isinstance(q, ast.Tuple) else s.rads(q)
            if isinstance(a[0], ast.Call) and ast.unparse(a[0].func) == 'np.linspace' or isL(s.e(a[0])[1]):
                q, _ = s.it(a[0]); return f'{q}.map(|u: f64| interp(u, {rad(a[1])}, {rad(a[2])})).collect::<Vec<_>>()', L(F), 100
            return f'interp({f(a[0])}, {rad(a[1])}, {rad(a[2])})', F, 100
        if c == 'np.gradient' and isL(s.e(a[0])[1]): return f'gradient({s.pts(a[0])})', L(V), 100
        if c == 'np.where': return f'if {s.cond(a[0])} {{ {f(a[1])} }} else {{ {f(a[2])} }}', F, 0
        if c in ('np.maximum.reduce', 'np.minimum.reduce'):
            m = c[3:6]; return s.recv(a[0].elts[0]) + ''.join(f'.{m}({f(q)})' for q in a[0].elts[1:]), F, 100
        if c in ('max', 'min') and len(a) == 1 and isinstance(a[0], ast.GeneratorExp):
            q = re.sub(r'\.collect::<Vec<_>>\(\)$', '', s.e(a[0])[0])
            return f'{q}.fold({"f64::MIN, f64::max" if c == "max" else "f64::MAX, f64::min"})', F, 100
        if c in ('max', 'min') and len(a) == 1 and isL(s.e(a[0])[1]):
            return f'{s.e(a[0])[0]}.iter().copied().fold({"f64::MIN, f64::max" if c == "max" else "f64::MAX, f64::min"})', F, 100
        if c in ('max', 'min') and len(a) > 1:
            if all(s.e(q)[1] == I for q in a):
                if c == 'max' and s.lit(a[1]) == 0 and isinstance(a[0], ast.BinOp) and isinstance(a[0].op, ast.Sub):
                    return f'{s.i(a[0].left, 90)}.saturating_sub({s.i(a[0].right)})', I, 100
                return f'{s.i(a[0], 90)}.{c}({s.i(a[1])})', I, 100
            r = s.recv(a[0])
            for q in a[1:]: r += f'.{c}({f(q)})'
            return r, F, 100
        if c in ('np.clip',):
            none = lambda q: isinstance(q, ast.Constant) and q.value is None
            if none(a[2]): return f'{s.recv(a[0])}.max({f(a[1])})', F, 100
            if none(a[1]): return f'{s.recv(a[0])}.min({f(a[2])})', F, 100
            return f'{s.recv(a[0])}.clamp({f(a[1])}, {f(a[2])})', F, 100
        if c == 'point' and len(a) == 3: q, p = s.ve(ast.Tuple(a, ast.Load())); return q, V, p
        if c in ('np.array', 'np.asarray', 'point'):
            if isinstance(a[0], ast.Name) and isL(s.look(a[0].id)[0]): return s.map[a[0].id] + '.clone()', s.look(a[0].id)[0], 100
            q, p = s.ve(a[0]); return q, V, p
        if c == '_n': return f'{s.vec(a[0], 90)}.unit()', V, 100
        if c == 'np.cross': return f'{s.vec(a[0], 90)}.cross({s.vec(a[1])})', V, 100
        if c == 'np.dot': return f'{s.vec(a[0], 90)}.dot({s.vec(a[1])})', F, 100
        if c == 'np.linalg.norm' and not kw: return f'{s.vec(a[0], 90)}.len()', F, 100
        if c in ('np.stack', 'np.column_stack'): return f'M3([{", ".join(s.vec(q) for q in a[0].elts)}])', M, 100
        if c == 'np.zeros': return 'V3::splat(0.0)', V, 100
        if c == 'float':
            q, p = s.fl(a[0]); return q, F, p
        if c == 'int':
            q, p = s.fl(a[0]); return f'{P(q, p, 80)} as usize', I, 75
        if c == 'len': return f'{P(s.e(a[0])[0], s.e(a[0])[2], 90)}.len()', I, 100
        if c == 'tuple' or c == 'list': return s.e(a[0])
        if c == 'config.fdm_pick':
            if isinstance(a[0], ast.Tuple): return f'cfg.choose({s.vec(a[0])}, {s.vec(a[1])})', V, 100
            if s.e(a[0])[1] == s.e(a[1])[1] == I: return f'cfg.choose({s.i(a[0])}, {s.i(a[1])})', I, 100
            return f'fp({f(a[0])}, {f(a[1])})', F, 100
        if c == 'config.r_feature': return f'rf({f(a[0])})', F, 100
        if c in ('config.r_haft', 'config.vox', 'config.fdm_min'): return f'cfg.{c[7:]}({", ".join(f(q) for q in a)})', F, 100
        if c == '_tip': return f'cfg.tip({f(a[0])})', F, 100
        if c == 'rot_matrix': return f'rot({", ".join([f(q) for q in a] + ["0.0"] * (3 - len(a)))})', M, 100
        if c == 'spline':
            nn = s.i(a[1]) if len(a) > 1 else s.i(kw['n_per']) if kw else '6'
            return f'spline({s.pts(a[0])}, {nn})', L(V), 100
        if c == 'np.linspace': q, t = s.it(n); return f'{q}.collect::<Vec<_>>()', L(F), 100
        if c == 'np.random.default_rng': return f'Rng::new({s.seed(a[0])})', 'R', 100
        if c in ('field_from_ops', 'Field'):
            pad = a[2] if len(a) > 2 else kw.get('pad')
            if c == 'Field': return f'Field::new({s.vec(a[0])}, {s.vec(a[1])}, {f(a[2])})', 'Field', 100
            return f'Field::from_ops(&{s.map[a[0].id]}, {f(a[1])}, {f(pad) if pad is not None else "1.0"})', 'Field', 100
        if c == 'Noise2': return f'Noise2::new({f(a[0])}, {s.seed(a[1])})', 'N2', 100
        if c == 'Noise3': return f'Noise3::new({f(a[0])}, {s.seed(a[1])})', 'N', 100
        if c in ('smax', 'smin'): return f'{c}({", ".join(f(q) for q in a)})', F, 100
        if isinstance(n.func, ast.Attribute) and isinstance(n.func.value, ast.Name):
            o, meth = n.func.value.id, n.func.attr
            if meth == 'surface_point' and s.look(o)[0] == 'Field':
                far = a[2] if len(a) > 2 else kw.get('t_max'); return f'{s.map[o]}.surface_point({s.vec(a[0])}, {s.vec(a[1])}, {f(far) if far is not None else "40.0"})', 'O', 100
            if meth == 'tolist': return s.e(n.func.value)
            t = s.look(o)[0]
            if t == 'Field' and meth == 'surface_point':
                m = kw.get('t_max') or (a[2] if len(a) > 2 else ast.Constant(40.0))
                return f'{s.map[o]}.surface_point({s.vec(a[0])}, {s.vec(a[1])}, {f(m)})', 'O', 100
            if t == 'LO':
                l, R = s.map[o], kw.get('R', a[3 if meth == 'box' else 2] if len(a) > (3 if meth == 'box' else 2) and meth in ('box', 'ell') else None)
                if meth == 'p': return f'{l}.p({s.vec(a[0])})', V, 100
                if meth == 'sphere': return f'{l}.sphere({s.vec(a[0])}, {f(a[1])})', 'P', 100
                if meth == 'ell': return (f'{l}.ball({s.vec(a[0])}, {s.vec(a[1])})' if R is None else f'{l}.ell({s.vec(a[0])}, {s.vec(a[1])}, {s.mat(R)})'), 'P', 100
                if meth == 'cone': return f'{l}.cone({s.vec(a[0])}, {s.vec(a[1])}, {f(a[2])}, {f(a[3] if len(a) > 3 else a[2])})', 'P', 100
                if meth == 'box': return f'{l}.cuboid({s.vec(a[0])}, {s.vec(a[1])}, {f(a[2]) if len(a) > 2 else "0.0"}, {"M3::ID" if R is None else s.mat(R)})', 'P', 100
            if t == 'R':
                s.muts.add(s.look(o)[1]); r = s.map[o]
                if meth == 'uniform':
                    if not a: return f'{r}.unit()', F, 100
                    if len(a) == 2: return f'{r}.uniform({f(a[0])}, {f(a[1])})', F, 100
                    if s.lit(a[2]) == 3: return f'V3(std::array::from_fn(|_| {r}.uniform({f(a[0])}, {f(a[1])})))', V, 100
                    return f'{r}.uniforms({f(a[0])}, {f(a[1])}, {s.i(a[2])})', L(F), 100
                if meth == 'random': return f'{r}.unit()', F, 100
                if meth == 'normal' and 'size' in kw and s.lit(kw['size']) == 3: return f'{r}.normal3({f(a[0]) if a else "0.0"}, {f(a[1]) if len(a) > 1 else "1.0"})', V, 100
                if meth == 'normal': return (f'{r}.normal3({f(a[0])}, {f(a[1])})', V, 100) if len(a) == 3 else (f'{r}.normal({f(a[0])}, {f(a[1])})', F, 100)
                if meth == 'choice' and len(a) == 1 and isinstance(a[0], (ast.List, ast.Tuple)) and all(s.lit(q) is not None for q in a[0].elts): return f'{r}.choice(&[{", ".join(map(f, a[0].elts))}])', F, 100
                if meth == 'integers' and len(a) == 2: return f'{r}.integers({s.i(a[0])}, {s.i(a[1])}) as usize', I, 75
            s.bad(n)
        if isinstance(n.func, ast.Attribute) and n.func.attr == 'tolist': return s.e(n.func.value)
        if isinstance(n.func, ast.Name):
            nm = n.func.id
            if nm in TOP and not any(nm in e for e in s.env):
                sig, ret = TOP[nm]
                return f'{snake(nm)}({s.args(sig, a, kw)})', ret, 100
            try: t = s.look(nm)[0]
            except No: t = None
            if t == 'N': return f'{s.map[nm]}.at({s.scaled(a)})', F, 100
            if t == 'N2': return f'{s.map[nm]}.at({f(a[0])}, {f(a[1])})', F, 100
            if t == 'C3': return f'{s.map[nm]}({s.scaled(a)})', F, 100
            if t == 'P': return f'{s.map[nm]}.at({s.scaled(a)})', F, 100
            if isinstance(t, tuple) and t[0] == 'Fn':
                return f'{s.map[nm]}({s.args(t[3], a, kw)})', t[2], 100
        return s.prim(n)
    def args(s, sig, a, kw):
        out = []
        i = -1
        for q in sig:
            if q[1] == 'cfg': out.append('cfg'); continue
            if q[1] == '*V': out.append(s.vec(a[0].value if len(a) == 1 and isinstance(a[0], ast.Starred) else ast.Tuple(a, ast.Load()))); continue
            if a and any(isinstance(x, ast.Starred) for x in a): raise No('starred')
            i += 1; x = a[i] if i < len(a) else kw.get(q[0])
            if q == ['decay_seed', 'skip', 'None']: out.append(f'Some({s.seed(x)})' if x is not None else 'None'); continue
            if q[1] in ('skip', 'into'): continue
            if x is None:
                if len(q) < 3: raise No('argument ' + q[0])
                out.append(q[2]); continue
            out.append({'Field': lambda x: '&mut ' + s.map[x.id], 'OPS': lambda x: '&mut ' + s.map[x.id], 'R': lambda x: '&mut ' + s.map[x.id], 'J': lambda x: '&' + s.map[x.id], 'PO': lambda x: '&' + s.e(x)[0], 'F': s.f, 'I': s.i, 'V': s.vec, 'M': s.mat, 'LV': s.pts, 'LF': s.rads, 'N': lambda x: '&' + s.map[x.id], 'B': lambda x: str(bool(x.value)).lower() if isinstance(x, ast.Constant) else s.cond(x), 'SEED': s.seed,
                        'S': lambda x: s.e(x)[0], 'ANY': lambda x: '&' + s.e(x)[0]}[q[1]](x))
            if q[1] in ('Field', 'OPS', 'R'): s.muts.add(s.look(x.id)[1])
        return ', '.join(out)
    def local(s, name, sig, body):  # a local lambda or def with typed parameters
        s.env.append({}); ps = []; base, s.base = s.base, len(s.env) - 1
        for q in sig:
            if q[1] == 'skip': continue
            if q[1] != 'cfg': ps.append((s.decl(q[0], {'LV': L(V), 'LF': L(F), '*V': V, 'OPS': L(OP)}.get(q[1], q[1])), q))
        keep, s.out = s.out, []
        if isinstance(body, list):
            ret = body[-1] if isinstance(body[-1], ast.Return) and body[-1].value is not None else None
            s.stmts(body[:-1] if ret else body)
            c, t = s.value(ret.value) if ret else ('', '()')
        else: c, t = s.value(body)
        inner, s.out = s.out, keep; s.env.pop(); s.base = base
        ts = ', '.join(f'{d}: {RT[q[1]]}' for d, q in ps)
        s.put(f'let {s.decl(name, ("Fn", None, t, sig))} = |{ts}| ' + ('{\n' + '\n'.join(inner) + f'\n{c}\n}}' if inner else c) + ';')
    def seed(s, n):
        if isinstance(n, ast.Name) and n.id == 'seed': return 'SEED'
        return ast.unparse(n).replace('seed', 'SEED')
    def scaled(s, a):  # nz(X * 2, Y * 2, Z * 2)
        k = []
        for i, q in enumerate(a):
            if s.xyz and isinstance(q, ast.Name) and s.xyz.get(q.id) == i: k.append(None)
            elif s.xyz and isinstance(q, ast.BinOp) and isinstance(q.op, ast.Mult) and isinstance(q.left, ast.Name) and s.xyz.get(q.left.id) == i: k.append(s.f(q.right, 71))
            else: k = None; break
        if k and len(set(k)) == 1: return s.xyz['pt'] if k[0] is None else f'{s.xyz["pt"]} * {k[0]}'
        return f'v({", ".join(s.f(q) for q in a)})'
    def prim(s, n):
        c = ast.unparse(n.func); a = n.args; kw = {k.arg: k.value for k in n.keywords if k.arg}; f, vec = s.f, s.vec
        for k in n.keywords:
            if k.arg is None: kw.update({q.arg: q.value for q in s.dicts[k.value.id].keywords})
        if c == '_CappedCone': return f'capped_cone({vec(a[0])}, {vec(a[1])}, {", ".join(f(q) for q in a[2:])})', 'P', 100
        if len(a) == 2 and isinstance(a[1], ast.Starred):
            b = s.e(a[1].value.func.value)[0].lstrip('&'); return f'Func({s.func_arg(a[0])}, {b}.bbox().0, {b}.bbox().1)', 'P', 100
        R = lambda i: s.mat(a[i]) if len(a) > i else s.mat(kw['R']) if 'R' in kw else 'M3::ID'
        if c == 'Sphere': r = f'Sphere({vec(a[0])}, {f(a[1])})'
        elif c == 'Ellipsoid': r = f'Ellipsoid({vec(a[0])}, {vec(a[1])}, {R(2)})'
        elif c == 'Box': r = f'Cuboid({vec(a[0])}, {vec(a[1])}, {f(a[2]) if len(a) > 2 else "0.0"}, {R(3)})'
        elif c == 'Cone':
            if len(a) == 3: r = f'rod({vec(a[0])}, {vec(a[1])}, {f(a[2])})'
            else: r = f'Cone({vec(a[0])}, {vec(a[1])}, {f(a[2])}, {f(a[3])})'
        elif c == 'Torus':
            x = s.vec(a[1], 90)
            x = x if x.endswith('.unit()') or x == 'UP' or re.fullmatch(r'v\((0\.0|1\.0), (0\.0|1\.0), (0\.0|1\.0)\)', x) else x + '.unit()'
            r = f'Ring({vec(a[0])}, {x}, {f(a[2])}, {f(a[3])})'
        elif c == 'Tube':
            q, w = a[0], a[1]
            while isinstance(w, ast.Call) and isinstance(w.func, ast.Attribute) and w.func.attr == 'tolist': w = w.func.value
            if isinstance(w, ast.BinOp) and isinstance(w.op, ast.Mult) and isinstance(w.left, ast.List) and len(w.left.elts) == 1: r = f'even({s.pts(q)}, {f(w.left.elts[0])})'
            elif isinstance(w, ast.Call) and ast.unparse(w.func) == 'np.linspace' and not kw.get('exact'): r = f'taper({s.pts(q)}, {f(w.args[0])}, {f(w.args[1])})'
            elif isinstance(w, ast.List) and len({ast.unparse(e) for e in w.elts}) == 1: r = f'even({s.pts(q)}, {f(w.elts[0])})'
            else: r = f'Tube::new({s.pts(q)}, {s.rads(w)}, {"true" if kw.get("exact") else "false"})'
        elif c == 'Displace': r = f'Displace({s.e(a[0])[0]}, {s.func_arg(a[1])}, {f(a[2])})'
        elif c == 'Func': r = f'Func({s.func_arg(a[0])}, {vec(a[1])}, {vec(a[2])})'
        elif c == '_FlatEllipse': r = f'flat_ellipse({", ".join([vec(q) for q in a[:4]] + [f(q) for q in a[4:]])})'
        elif c == 'Dress':
            g = lambda k, d: f(kw[k]) if k in kw else d
            fo = f'({f(kw["folds"].elts[0])}, {f(kw["folds"].elts[1])})' if 'folds' in kw else '(0.25, 10.0)'
            r = (f'Dress {{ c: {vec(a[0])}, rx: {f(a[1])}, ry: {f(a[2])}, z_top: {f(a[3])}, z_bot: {f(a[4])}, flare: {g("flare", "0.3")}, folds: {fo}, '
                 f'hem_amp: {g("hem_amp", "0.25")}, bead: {g("bead", "0.25")}, back_bulge: {g("back_bulge", "0.0")} }}')
            if set(kw) & {'ragged', 'hollow', 'yaw'}:
                r = f'Gown::new({r}, {g("ragged", "0.0")}, {s.seed(kw["seed"]) if "seed" in kw else 0}, {g("yaw", "0.0")}, ({g("hollow", "0.0")}, {g("hollow_h", "0.0")}))'
        else: raise No('call ' + c)
        return r, 'P', 100
    # ---- statements
    def put(s, c): s.out.append(c)
    def stmts(s, b):
        b = list(b)
        s.ends.append(max((getattr(q, 'end_lineno', 0) for q in b), default=0))
        while b:
            q = b.pop(0); name = q.targets[0].id if isinstance(q, ast.Assign) and isinstance(q.targets[0], ast.Name) else None
            nxt = b[0] if b else None
            if name and isinstance(q.value, ast.Call) and isinstance(nxt, ast.If) and not nxt.orelse and ast.unparse(nxt.test) in (f'{name} is None', f'{name} is not None'):
                try: c, t, _ = s.e(q.value)
                except (No, AttributeError, TypeError, IndexError, KeyError, ValueError): t = None
                if t == 'O':
                    s.comment(q); b.pop(0)
                    if ' not ' in ast.unparse(nxt.test):
                        s.env.append({}); s.put(f'if let Some({s.decl(name, V)}) = {c} {{'); s.stmts(nxt.body); s.put('}'); s.env.pop()
                    else:
                        d = s.decl(name, V); s.put(f'let Some({d}) = {c} else {{'); s.block(nxt.body); s.put('};')
                    continue
            s.stmt(q)
        s.ends.pop()
    def block(s, b): s.env.append({}); s.stmts(b); s.env.pop()
    def comment(s, n):
        a = getattr(s, 'last', 0); e = n.lineno if isinstance(n, (ast.For, ast.If, ast.While, ast.FunctionDef)) else n.end_lineno
        for i in range(a + 1, e + 1):
            if i in comments and comments[i][1]:
                own, c = comments[i]
                sec = own and c.startswith('----')
                s.put(('\n' if sec else '') + '// ' + c.lstrip('- '))
        s.last = max(a, e)
    def stmt(s, n):
        s.comment(n); mark = len(s.out); depth = len(s.env); out = s.out; state = s.base, s.ends[:], s.loops[:], dict(s.tails)
        try:
            if not (getattr(s, 'ending', False) and s.end(n)): getattr(s, 's_' + type(n).__name__, s.sbad)(n)
        except (No, AttributeError, TypeError, IndexError, KeyError, ValueError, StopIteration, SyntaxError) as x:
            s.base, s.ends, s.loops, s.tails = state
            s.out = out; del s.out[mark:]; del s.env[depth:]  # a nested function writes to a list of its own
            s.put('/* TODO ' + type(x).__name__ + ' ' + str(x) + '\n' + ast.unparse(n) + ' */')
            loop = {e.id for q in ast.walk(n) if isinstance(q, (ast.For, ast.comprehension)) for e in ast.walk(q.target) if isinstance(e, ast.Name)}
            for q in ast.walk(n):
                if isinstance(q, ast.Name) and isinstance(q.ctx, ast.Store): s.env[-1].setdefault(q.id, (F, LOOP if q.id in loop else 0))
    def sbad(s, n): raise No(type(n).__name__)
    def s_Global(s, n): pass
    def s_Return(s, n):
        if n.value is None: s.put('return;'); return
        raise No('return')
    def s_Continue(s, n): s.put('continue;')
    def s_Break(s, n): s.put('break;')
    def s_Expr(s, n):
        v = n.value
        if isinstance(v, ast.Constant): return
        if isinstance(v, ast.Call) and isinstance(v.func, ast.Attribute) and isinstance(v.func.value, ast.Name):
            o, m = v.func.value.id, v.func.attr; t, i = s.look(o)
            if t == 'Field' and m == 'apply_ops':
                if isinstance(v.args[0], ast.BinOp):
                    for q in s.terms(v.args[0]): s.s_Expr(ast.Expr(ast.Call(v.func, [q], [])))
                    return
                c, ty, _ = s.e(v.args[0])
                if ty != L(OP): raise No('list of parts wanted')
                s.muts.add(i); s.put(f'{s.map[o]}.apply_ops(&{c});'); return
            if t == L(OP) and m in ('add', 'sub'):
                k = {q.arg: q.value for q in v.keywords}.get('k') or (v.args[1] if len(v.args) > 1 else ast.Constant(0.0))
                s.muts.add(i); s.put(f'{s.map[o]}.push({s.e(ast.Tuple([ast.Constant(m), v.args[0], k], ast.Load()))[0]});'); return
            if m == 'extend' and isL(t): s.extend(o, v.args[0]); return
            if t == 'Field' and m in ('add', 'sub'):
                k = {q.arg: q.value for q in v.keywords}.get('k') or (v.args[1] if len(v.args) > 1 else None)
                s.muts.add(i)
                s.put(f'{s.map[o]}.{m}({s.e(v.args[0])[0]}, {s.f(k) if k is not None else "0.0"});'); return
            if m == 'append' and isL(t):
                a = v.args[0]
                if t[1] == '?':
                    et = OP if is_op(a) else V if isinstance(a, ast.Tuple) and len(a.elts) == 3 else s.elt_t(a) if isinstance(a, ast.Tuple) else s.e(a)[1]
                    for e in reversed(s.env):
                        if o in e: e[o] = (L(et), i); break
                    t = L(et)
                s.muts.add(i); s.put(f'{s.map[o]}.push({s.as_t(a, t[1])});'); return
        if isinstance(v, ast.Call) and isinstance(v.func, ast.Name):
            known = v.func.id in KITS and KITS[v.func.id][2] == '()' or v.func.id in TOP or any(v.func.id in e for e in s.env)
            if known: s.put(s.e(v)[0] + ';'); return
            if v.func.id in KITS and KITS[v.func.id][1][1:2] == [['ops', 'into']]:
                o = v.args[0].id; s.muts.add(s.look(o)[1]); s.put(f'{s.map[o]}.extend({s.e(v)[0]});'); return
        raise No('expr')
    def terms(s, n):
        return s.terms(n.left) + s.terms(n.right) if isinstance(n, ast.BinOp) and isinstance(n.op, ast.Add) else [n]
    def extend(s, name, n):
        if isinstance(n, ast.BinOp) and isinstance(n.op, ast.Add): s.extend(name, n.left); s.extend(name, n.right); return
        c, t, _ = s.e(n); old, i = s.look(name)
        if not isL(t): raise No('list wanted')
        if old[1] == '?': next(e for e in reversed(s.env) if name in e)[name] = (t, i)
        elif old != t: raise No('mixed list')
        s.muts.add(i); s.put(f'{s.map[name]}.extend({re.sub(chr(92) + ".collect::<Vec<_>>" + chr(92) + "(" + chr(92) + ")$", "", c)});')
    def s_AugAssign(s, n):
        if isinstance(n.op, ast.Add) and isinstance(n.target, ast.Name) and isL(s.look(n.target.id)[0]): s.extend(n.target.id, n.value); return
        m = re.fullmatch(r'(\w+) /= np\.linalg\.norm\(\1, axis=1\)\[:, None\]', ast.unparse(n))
        if m and s.look(m[1])[0] == L(V): q = s.map[m[1]]; s.put(f'let {s.decl(m[1], L(V))} = {q}.into_iter().map(V3::unit).collect::<Vec<_>>();'); return
        o = {ast.Add: '+', ast.Sub: '-', ast.Mult: '*', ast.Div: '/'}[type(n.op)]
        r = n.target
        while not isinstance(r, ast.Name): r = r.value
        t, i = s.look(r.id); s.muts.add(i)
        c, ty, _ = s.e(n.target)
        if ty == V: s.put(f'{c} = {s.vec(ast.BinOp(n.target, n.op, n.value))};')
        else: s.put(f'{c} {o}= {s.i(n.value) if ty == I else s.f(n.value)};')
    def value(s, n, name=None):
        """code, type of an assigned value"""
        if isinstance(n, ast.List) and n.elts and name in s.pushed:
            c, t, _ = s.e(n); return 'vec!' + c, t
        if is_op(n): return s.e(n)[:2]
        if isinstance(n, ast.List) and not n.elts: return 'Vec::new()', L('?')
        if isinstance(n, ast.Tuple) and len(n.elts) == 3 and all(s.e(e)[1] in (F, I) for e in n.elts): return s.vec(n), V
        c, t, _ = s.e(n)
        if t == I and isinstance(n, ast.IfExp) is False: pass
        return c, t
    def live(s, name, line):
        """Whether the value set at `line` is read after the block at hand, or in the next round of a loop."""
        for q in ast.walk(s.tree):
            if isinstance(q, ast.AugAssign): q = q.target
            elif not (isinstance(q, ast.Name) and isinstance(q.ctx, ast.Load)): continue
            if not isinstance(q, ast.Name) or q.id != name: continue
            if q.lineno > s.ends[-1] and not set_anew(s.tree, q, s.ends[-1] + 1): return True
            if any(a <= q.lineno <= line and not set_anew(s.tree, q, a) for a in s.loops): return True
        return False
    def outer(s, name, t, line):
        """The variable of an enclosing block that Python updates here, as (type, id). None: a `let` does."""
        for i in range(len(s.env) - 1, s.base - 1, -1):
            if name in s.env[i]: break
            if name in s.tails.get(i, ()): return None
        else: return None
        if i == len(s.env) - 1 or s.env[i][name][1] == LOOP or not s.live(name, line): return None
        o, kind = s.env[i][name], lambda t: 'list' if isL(t) else 'tuple' if isT(t) else F if t == I else 'S' if t == 'S3' else V if t == 'O' else t
        if '?' not in (o[0], t) and kind(o[0]) != kind(t): raise No(f'{name} gets a value of another type and is read after this block')
        s.muts.add(o[1]); return o
    def assign(s, name, c, t, n):
        o = s.outer(name, t, n.end_lineno)
        if o is None: s.put(f'let {s.decl(name, t)} = {c};'); return
        if o[0] == F and t == I: c = c + '.0' if re.fullmatch(r'-?\d+', c) else f'({c}) as f64'
        if o[0] == 'O' and t == V: c = f'Some({c})'
        s.put(f'{s.map[name]} = {c};')
    def assign_all(s, names, types, c, n, wrap='({})'):
        """`a, b = c`: names of an enclosing block are updated, the others declared."""
        old = [s.outer(q, t, n.end_lineno) for q, t in zip(names, types)]
        if all(old): s.put(f'{wrap.format(", ".join(s.map[q] for q in names))} = {c};'); return
        pats = [s.map[q] + '_new' if o else s.decl(q, t) for q, t, o in zip(names, types, old)]
        s.put(f'let {wrap.format(", ".join(pats))} = {c};')
        for q, o in zip(names, old):
            if o: s.put(f'{s.map[q]} = {s.map[q]}_new;')
    def s_Assign(s, n):
        t, = n.targets; src = ast.unparse(n)
        if re.fullmatch(r'[\w, ()]+ = \w+\.grid\(\)(\[2\])?', src): return  # cuts of the grid: `floor`, `within`
        m = re.fullmatch(r'(\w+)\.d\[\1\.d == 0\] = .*', src)
        if m: s.muts.add(s.look(m[1])[1]); s.put(f'{s.map[m[1]]}.map(|_, d| if d == 0.0 {{ 1e-4 }} else {{ d }});'); return
        m = re.fullmatch(r'(\w+)\.d = np\.maximum\(\1\.d, (.*?) - np\.broadcast_to\(_?Z\w*, \1\.d\.shape\)\)\.astype\(np\.float32\)', src)
        if m: s.muts.add(s.look(m[1])[1]); s.put(f'{s.map[m[1]]}.floor({s.f(ast.parse(m[2]).body[0].value)});'); return
        m = re.fullmatch(r'(\w+)\.d = np\.maximum\(\1\.d, (?:np\.broadcast_to\()?np\.(?:sqrt|hypot)\([^-]*\) - (.*)\)\.astype\(np\.float32\)', src)
        if m: s.muts.add(s.look(m[1])[1]); s.put(f'{s.map[m[1]]}.within({s.f(ast.parse(m[2]).body[0].value)});'); return
        m = re.fullmatch(r"base, _\w* = textured_base\((?:META\['diam'\]|D), '(\w+)', seed=(.*)\)", src)
        if m: s.put(f'let {s.decl("base", "S3")} = textured_base(DIAM, Style::{m[1].capitalize()}, {m[2].replace("seed", "SEED")}, cfg)?;'); return
        m = re.fullmatch(r'(\w+) = (\w+)\.to_manifold\(\)', src)
        if m and s.look(m[2])[0] == 'Field': s.put(f'let {s.decl(m[1], "S3")} = {s.map[m[2]]}.to_solid()?;'); return
        if re.fullmatch(r'(X, Y, Z) = np\.broadcast_arrays\(\1\)', src): return
        if isinstance(t, ast.Name) and re.fullmatch(r'np\.array|config\.(fdm_pick|r_feature|r_haft|fdm_min|vox)', ast.unparse(n.value)):
            ALIAS[t.id] = ast.unparse(n.value); return
        if isinstance(n.value, ast.Call) and ast.unparse(n.value.func) == 'np.broadcast_arrays': n = ast.copy_location(ast.Assign(n.targets, ast.Tuple(n.value.args, ast.Load())), n)
        if isinstance(t, ast.Name):
            if isinstance(n.value, ast.Lambda) and is_point(n.value): ALIAS[t.id] = 'point'; return
            if isinstance(n.value, ast.Lambda):
                ar = [a.arg for a in n.value.args.args]
                if t.id not in SIGS and len(ar) == 3 and ar[0] in ('X', 'x'):
                    keep = len(s.out), len(s.env)
                    try: c = ('move ' if t.id in s.stored and not s.own else '') + s.closure(None, [n.value.body], ar); s.put(f'let {s.decl(t.id, "C3")} = {c};'); return
                    except No: del s.out[keep[0]:]; del s.env[keep[1]:]
                s.local(t.id, signature(t.id, n.value), n.value.body); return
            if isinstance(n.value, ast.Call) and ast.unparse(n.value.func) == 'dict' and n.value.args and n.value.args[0].id == 'DWARF':
                c = s.e(ast.Dict([ast.Constant(q.arg) for q in n.value.keywords], [q.value for q in n.value.keywords]))[0]
                s.put(f'let {s.decl(t.id, "PO")} = {c.replace("Pose::default()", "dwarf()")};'); return
            if isinstance(n.value, ast.Call) and ast.unparse(n.value.func) == 'dict': s.__dict__.setdefault('dicts', {})[t.id] = n.value; return
            if t.id == 'HEAD_TOP' : s.head = True
            if isinstance(n.value, ast.Call) and ast.unparse(n.value.func) == 'Field':
                a = n.value.args; d = s.decl(t.id, 'Field')
                s.put(f'let {d} = Field::new({s.vec(a[0])}, {s.vec(a[1])}, {s.f(a[2])});'); return
            c, ty = s.value(n.value, t.id)
            s.assign(t.id, c, ty, n); return
        if isinstance(t, ast.Tuple) and len(t.elts) == 3 and isinstance(n.value, ast.Call) and KITS.get(ast.unparse(n.value.func), [0])[0] in ('head', 'head_ops'):  # its third result places points on the head
            c, ty, _ = s.e(n.value); s.put(f'let ({s.decl(t.elts[0].id, L(OP))}, {s.decl(t.elts[1].id, L(OP))}) = {c};')
            j = s.map[n.value.args[0].id]; s.put(f'let {s.decl(t.elts[2].id, ("Fn", None, V, [["q", V]]))} = |q: V3| {j}.on_head(q);'); return
        if isinstance(t, ast.Tuple):
            if 'base_dims' in src: 
                for q, u in zip(t.elts, (F, F, F)): s.decl(q.id, u)
                s.put('let (_, h, r_top) = base_dims(DIAM);'); return
            if isinstance(n.value, ast.Tuple) and re.search(r'config\.[a-z]\w+(?!\w*\()|OpList', src):
                for a, b in zip(t.elts, n.value.elts): s.s_Assign(ast.copy_location(ast.Assign([a], b), n))
                return
            if isinstance(n.value, ast.Tuple):
                vals = [s.value(q) for q in n.value.elts]
                s.assign_all([q.id for q in t.elts], [ty for _, ty in vals], f'({", ".join(c for c, _ in vals)})', n); return
            c, ty, _ = s.e(n.value)
            if (ty == V or isT(ty)) and all(isinstance(q, ast.Name) for q in t.elts):
                s.assign_all([q.id for q in t.elts], [F] * 3 if ty == V else ty[1], c, n, 'V3([{}])' if ty == V else '({})'); return
            if ty == V or isT(ty): s.put(f'let {s.bind(t, ty)} = {c};'); return
        if isinstance(t, ast.Subscript) and isinstance(t.value, ast.Name) and s.look(t.value.id)[0] == 'PO':
            s.muts.add(s.look(t.value.id)[1]); s.put(f'{s.map[t.value.id]}.{t.slice.value} = {s.vec(n.value)};'); return
            if isL(ty): s.put(f'let [{", ".join(s.bind(q, ty[1]) for q in t.elts)}] = {c};'); return
        if isinstance(t, ast.Subscript) and isinstance(t.value, ast.Name):
            c, ty, _ = s.e(t); s.muts.add(s.look(t.value.id)[1]); s.put(f'{c} = {s.f(n.value)};'); return
        raise No('assign')
    def s_FunctionDef(s, n):
        ar = [a.arg for a in n.args.args]
        if n.name in SIGS or len(ar) != 3 or ar[0] not in ('X', 'x'): s.local(n.name, signature(n.name, n), n.body); s.last = n.end_lineno; return
        c = s.closure(None, n.body if isinstance(n.body[-1], ast.Return) else [], ar)
        s.last = n.end_lineno
        d = s.decl(n.name, 'C3'); s.put(f'let {d} = {c};\n')
    def s_For(s, n):
        b = n.body[0]  # for op, q, k in ops: f.apply(q, op, k)
        if len(n.body) == 1 and isinstance(n.target, ast.Tuple) and len(n.target.elts) == 3 and isinstance(b, ast.Expr) and isinstance(b.value, ast.Call):
            o, q, k = map(ast.unparse, n.target.elts)
            m = re.fullmatch(r'(\w+)\.apply\(%s, %s, (?:k=)?%s\)' % tuple(map(re.escape, (q, o, k))), ast.unparse(b))
            if m:
                ft, i = s.look(m[1])
                if isinstance(n.iter, ast.Call) and ast.unparse(n.iter.func) == 'sum' and s.e(n.iter.args[0])[1] == ('T', [L(OP), L(OP)]):
                    s.muts.add(i); s.put(f'let (body, det) = {s.e(n.iter.args[0])[0]};\n{s.map[m[1]]}.apply_each(&body);\n{s.map[m[1]]}.apply_each(&det);'); return
                if isinstance(n.iter, ast.BinOp):
                    for q in s.terms(n.iter): s.s_For(ast.For(n.target, q, n.body, []))
                    return
                c, t, _ = s.e(n.iter)
                if t != L(OP) or ft != 'Field': raise No('list of parts wanted')
                s.muts.add(i); s.put(f'{s.map[m[1]]}.apply_each(&{c});'); return
        it = n.iter
        if isinstance(it, ast.Call) and isinstance(it.func, ast.Attribute) and it.func.attr == 'items' and s.e(it.func.value)[1] == 'SD':
            c, t = f'{s.e(it.func.value)[0]}.both()', ('T', [F, V])
        else: c, t = s.it(n.iter, n.target)
        if c is None:  # range(..) if not config.FDM else ()
            node, a, b = t
            empty = lambda q: isinstance(q, (ast.Tuple, ast.List)) and not q.elts
            if empty(node.orelse):
                s.put(f'if {s.cond(node.test)} {{'); s.s_For(ast.For(n.target, node.body, n.body, [])); s.put('}'); return
            if isinstance(node.body, ast.Tuple) and a[1] == b[1]:
                c = f'if {s.cond(node.test)} {{ vec!{a[0]} }} else {{ vec!{b[0]} }}'; t = a[1]
            elif a[1] == b[1] and node.orelse.__class__ is ast.Call: c = f'(if {s.cond(node.test)} {{ {a[0]} }} else {{ {b[0]} }})'; t = a[1]
            else: raise No('conditional iterable')
        s.env.append({}); pat = s.bind(n.target, t)
        at = len(s.out); s.put(''); s.loops.append(n.body[0].lineno); s.stmts(n.body); s.loops.pop(); s.put('}'); s.env.pop()
        body = '\n'.join(s.out[at + 1:]); ids = re.findall(r'@(\d+)@(\w+)', pat)
        for i, q in ids:
            if not re.search(rf'(?<![\w@])(?<![^.]\.){q}\b', body): pat = pat.replace(f'@{i}@{q}', '_')
        if c.endswith('.enumerate()') and pat.startswith('(_, '):  # the count is not used
            c = c[:-12]; pat = pat[4:-1]; ids = ids[1:]
            if c.startswith('['): c = re.sub(r'\.into_iter\(\)$', '', c)
        elif c.endswith('.enumerate()') and ids: ids = ids[1:]
        if c.startswith('['):
            m = re.match(r'\[\(([^\[\]]*?)\)(?=[,\]]| *\()', c); g = [i for i, (k, q) in enumerate(ids) if int(k) in s.needs]
            if g and c[1] != '(' and len(ids) == 1: c = re.sub(r'^\[(-?[\d.e-]+)', r'[\1_f64', c)
            elif g and c[1] == '(':
                d, k, o = 0, 0, '['; j = 1
                while True:
                    ch = c[j]; d += ch in '(['; d -= ch in ')]'
                    if d == 0 or (d == 1 and ch == ','):
                        if k in g and re.search(r'[\d.]$', o): o += '_f64'
                        k += 1
                    o += ch; j += 1
                    if d == 0: break
                c = o + c[j:]
        s.out[at] = f'for {pat} in {c} {{'

    def s_While(s, n): s.put(f'while {s.cond(n.test)} {{'); s.loops.append(n.lineno); s.block(n.body); s.loops.pop(); s.put('}')
    def names(s, b): return {q.targets[0].id for q in b if isinstance(q, ast.Assign) and isinstance(q.targets[0], ast.Name)}
    def tail(s, n, both):
        ty = {}
        def go(n):
            s.put(f'if {s.cond(n.test)} {{')
            for b in (n.body, n.orelse):
                if b is n.orelse:
                    if len(b) == 1 and isinstance(b[0], ast.If): s.put('} else '); go(b[0]); return
                    s.put('} else {')
                s.env.append({}); s.tails[len(s.env) - 1] = both; s.stmts(b); del s.tails[len(s.env) - 1]
                for q in both: ty[q] = s.look(q)[0]
                r = ', '.join(s.map[q] for q in both); s.put(r if len(both) == 1 else f'({r})')
                s.env.pop()
            s.put('}')
        mark = len(s.out); go(n)
        pats = ', '.join(s.decl(q, ty[q]) for q in both)
        s.out[mark] = f'let {pats if len(both) == 1 else "(" + pats + ")"} = ' + s.out[mark]; s.put(';')
    def some(s, n):  # `if q is None: continue`, `if q is not None: ...`
        q = n.test
        if not (isinstance(q, ast.Compare) and len(q.ops) == 1 and isinstance(q.left, ast.Name) and isinstance(q.comparators[0], ast.Constant) and q.comparators[0].value is None and s.look(q.left.id)[0] == 'O'): return False
        name = q.left.id; c = s.map[name]
        if isinstance(q.ops[0], ast.Is):
            if n.orelse or not isinstance(n.body[-1], (ast.Continue, ast.Break, ast.Return)): return False
            mark = len(s.out); s.block(n.body); inner = '\n'.join(s.out[mark:]); del s.out[mark:]
            s.put(f'let Some({s.decl(name, V)}) = {c} else {{\n{inner}\n}};'); return True
        s.env.append({}); s.put(f'if let Some({s.decl(name, V)}) = {c} {{'); s.stmts(n.body); s.env.pop()
        if n.orelse: s.put('} else {'); s.block(n.orelse)
        s.put('}'); return True
    def s_If(s, n):
        if s.some(n): return
        def common(n):
            a = s.names(n.body)
            if not n.orelse: return set()
            b = common(n.orelse[0]) if len(n.orelse) == 1 and isinstance(n.orelse[0], ast.If) else s.names(n.orelse)
            return a & b
        both = sorted(q for q in common(n) if not any(q in e for e in s.env[s.base:-1]))  # the others are updated in place
        if both: s.tail(n, both); return
        s.put(f'if {s.cond(n.test)} {{')
        for b in (n.body, n.orelse):
            if b is n.orelse:
                if not b: break
                s.put('} else {')
            s.block(b)
        s.put('}')
    def end(s, n):
        """A statement of the end of build(): clipping, crumbs, base, union. False if it is none of those."""
        src = ast.unparse(n)
        if isinstance(n, ast.Global) or re.match(r'[\w, ()]+ = (\(np\.broadcast_to\(g, f\.d\.shape\) for g in )?\w+\.grid\(\)', src) or re.match(r'(\w+)\.d\[\1\.d == 0', src): return True
        m = re.fullmatch(r'(\w+)\.d = np\.maximum\(\1\.d, (.*)\)\.astype\(np\.float32\)', src)
        if m and s.look(m[1])[0] == 'Field':
            e = n.value.func.value.args[1]
            if isinstance(e, ast.BinOp) and isinstance(e.op, ast.Sub):
                s.muts.add(s.look(m[1])[1])
                if re.fullmatch(r'(np\.broadcast_to\()?(Zg?|\w+\.grid\(\)\[2\])(, \w+\.d\.shape\))?', ast.unparse(e.right)): s.put(f'{s.map[m[1]]}.floor({s.f(e.left)});'); return True
                if re.fullmatch(r'np\.sqrt\([^*]*X[^*]*\*\* 2 \+ [^*]*Y[^*]*\*\* 2\)|np\.hypot\(X\w?, Y\w?\)', ast.unparse(e.left)): s.put(f'{s.map[m[1]]}.within({s.f(e.right)});'); return True
        m = re.fullmatch(r'(\w+)\.d ([-+])= (.*)', src)
        if m: s.muts.add(s.look(m[1])[1]); s.put(f'let by = {s.f(n.value)};\n{s.map[m[1]]}.map(|_, d| d {m[2]} by);'); return True
        m = re.fullmatch(r'parts = (\w+)\.decompose\(\)', src)
        if m: s.crumbs = m[1]; return True
        if isinstance(n, ast.If) and src.startswith('if len(parts) > 1'):
            m = s.crumbs; s.put(f'let {s.decl(m, "S")} = {"largest" if "max(parts" in src else "whole"}({s.map[m]});'); return True
        if isinstance(n, ast.Assign) and re.match(r'base, _ = textured_base\(', src):
            s.put(f'let {s.decl("base", "S")} = textured_base(DIAM, Style::{n.value.args[1].value.capitalize()}, SEED, cfg)?;'); return True
        if isinstance(n, ast.Assign) and isinstance(n.targets[0], ast.Name) and ('to_manifold()' in src or src.startswith('base = base - ')):
            c = s.solid(n.value); s.put(f'let {s.decl(n.targets[0].id, "S")} = {c};'); return True
        if isinstance(n, ast.Return):
            c = [s.solid(q) for q in s.terms(n.value)]
            top = '("head_top", head_top)' if any('HEAD_TOP' in e for e in s.env) or any('head_top' in q for q in s.out) else ''
            s.put(f'figure(Manifold::batch_union(&[{", ".join(c)}]), &[{top}])'); return True
        return False
    def solid(s, n):
        if isinstance(n, ast.Name) and s.look(n.id)[0] == 'SEED': return s.map[n.id]
        if isinstance(n, ast.BinOp) and isinstance(n.op, ast.Sub): return f'{s.solid(n.left)}.difference(&{s.solid(n.right)})'
        if isinstance(n, ast.Call) and isinstance(n.func, ast.Attribute) and n.func.attr == 'to_manifold': return f'{s.e(n.func.value)[0]}.to_solid()?'
        m = re.fullmatch(r'max\((\w+)\.to_manifold\(\)\.decompose\(\), key=.*volume\(\)\)', ast.unparse(n))
        if m: return f'largest({s.map[m[1]]}.to_solid()?)'
        raise No('solid wanted')
    def text(s):
        t = '\n'.join(s.out)
        t = re.sub(r'@\d+@(\w+: &mut )', r'\1', t)
        return re.sub(r'@(\d+)@', lambda m: 'mut ' if int(m[1]) in s.muts else '', t)



def quote(text, why):
    return f'/* TODO {why}\n{text.replace("*/", "* /")}\n*/'


def closures(t):
    c = 'let fp = |resin, fdm| cfg.pick(resin, fdm);\n' if re.search(r'\bfp\(', t) else ''
    return c + ('let rf = |r| cfg.r_feature(r);\n' if re.search(r'\brf\(', t) else '')


def helper(fn):
    """A function beside build()."""
    sig = signature(fn.name, fn)
    s = Fn(fn, [snake(k) for k in TOP]); s.last = fn.lineno; s.own = 'move '
    for q in sig:
        if q[1] not in ('cfg', 'skip'): s.decl(q[0], {'LV': L(V), 'LF': L(F), '*V': V, 'OPS': L(OP)}.get(q[1], q[1]))
    params, kinds = dict(s.env[0]), {q[0]: q[1] for q in sig}
    end = fn.body[-1] if isinstance(fn.body[-1], ast.Return) and fn.body[-1].value is not None else None
    s.stmts(fn.body[:-1] if end else fn.body)
    ret, last = '()', ''
    if end:
        try: last, ret = s.value(end.value)
        except (No, AttributeError, TypeError, IndexError, KeyError, ValueError, StopIteration, SyntaxError) as x: last = quote(ast.unparse(end), x) + '\ntodo!()'
        if isinstance(end.value, ast.Name) and last in s.map.values(): last = last.lstrip('&')
    t = s.text(); TOP[fn.name] = (sig, ret)
    rust = lambda t: f'Vec<{rust(t[1])}>' if isL(t) else {F: 'f64', I: 'usize', V: 'V3', M: 'M3', OP: 'Op', B: 'bool', 'P': 'impl Prim'}.get(t if isinstance(t, str) else '', 'TODO')
    mut = lambda q: 'mut ' if q in params and params[q][1] in s.muts and not RT[kinds[q]].startswith('&mut') else ''
    ps = ', '.join(f'{mut(q[0])}{"cfg" if q[1] == "cfg" else s.map.get(q[0], snake(q[0]))}: {RT[q[1]]}' for q in sig if q[1] != 'skip')
    doc = ast.get_docstring(fn) or 'TODO: what it makes.'
    return '\n'.join('/// ' + x.strip() for x in doc.splitlines()) + f'\nfn {snake(fn.name)}({ps}){"" if ret == "()" else " -> " + rust(ret)} {{\n{closures(t + last)}{t}\n{last}\n}}\n'


def builder(fn, src):
    """build(): everything up to the first statement that cuts the grid, then the usual end, or the original one as far as it can be translated."""
    cut = next((i for i, q in enumerate(fn.body) if '.grid()' in ast.unparse(q) or 'textured_base' in ast.unparse(q) or isinstance(q, ast.Return)), len(fn.body))
    fn = Captures().visit(fn)
    s = Fn(fn, [snake(k) for k in TOP]); s.last = fn.lineno
    s.stmts(fn.body[:cut])
    tail = '\n'.join(ast.unparse(q) for q in fn.body[cut:])
    style = re.search(r"textured_base\((?:META\['diam'\]|D), '(\w+)'", tail)
    plain = style and 'H - 0.6' in tail and 'R_top - 0.3' in tail and 'decompose()' in tail and tail.count('to_manifold') == 1 and s.env[0].get('f', (0,))[0] == 'Field'
    if not plain: s.ending = True; s.stmts(fn.body[cut:])
    t = s.text()
    for q in re.findall(r'let (?:mut )?(\w+) = (?:Rng|Noise3)::new', t):
        if len(re.findall(rf'\b{q}\b', t)) == 1: t = re.sub(rf'let (?:mut )?{q} = .*\n', '', t)
    t = re.sub(r'let ds = DIAM;\n', '', t) if len(re.findall(r'\bds\b', t)) == 1 else t
    if plain: end = f'figure(on_base(cfg, f, DIAM, Style::{style[1].capitalize()}, SEED)?, &[("head_top", head_top)])'
    else: end = ''
    if 'head_top' not in t: end = end.replace('&[("head_top", head_top)]', '&[]')
    diam = re.search(r'"diam": ([\d.]+)', src); seed = fn.args.defaults[0] if fn.args.defaults else None
    head = f'const DIAM: f64 = {float(diam[1]) if diam else "TODO"};\n'
    if isinstance(seed, ast.Constant): head += f'const SEED: u64 = {seed.value};\n'
    return f'pub fn build(cfg: &Cfg) -> Result<Built> {{\n{head}{closures(t)}{t}\n{end}\n}}'


NAMES = {  # what the draft may use, by module
    'crate::bases': ('base_dims', 'textured_base', 'Style'),
    'crate::geom': ('basis', 'frame', 'linspace', 'modulo', 'rot', 'smoothstep', 'v', 'M3', 'UP', 'V3', 'interp'),
    'crate::kits::bands': ('capped_cone',),
    'crate::kits::common': ('arange', 'crust', 'flat_ellipse', 'largest', 'leaf', 'mushroom', 'on_base', 'whole', 'arclen', 'capsule_weight', 'gradient', 'tube_chunks'),
    'crate::kits::garb': ('Dress', 'Gown'),
    'crate::kits::fiend': ('lick',),
    'crate::kits::props': ('shield',),
    'crate::kits::dwarf': ('dwarf', 'dwarf_face_ops', 'wide_belt'),
    'crate::kits::bandit': ('head_ops',),
    'crate::kits::elemental': ('blade_ops', 'catmull', 'octa', 'rock', 'seg_frame', 'tube_ops'),
    'crate::kits::talons': ('hand',),
    'crate::kits::pose': ('arm', 'fist', 'head', 'leg', 'open_hand', 'torso', 'Pose', 'Sides'),
    'crate::kits::undead': ('even', 'spline', 'taper'),
    'crate::noise': ('Noise3', 'Noise2'),
    'crate::rng': ('Rng',),
    'crate::sdf': ('add', 'cuts', 'rod', 'smax', 'smin', 'sub', 'Cone', 'Cuboid', 'Displace', 'Ellipsoid', 'Field', 'Func', 'Local', 'Op', 'Prim', 'Ring', 'Sphere', 'Tube'),
    'crate::kits::limbs': ('limb', 'FlatCone', 'limb_swell'),
    'crate::kits::parts': ('scimitar', 'bezier_tube_ops', 'bone_ops'),
    'crate': ('figure', 'Built', 'Cfg', 'Manifold', 'Result'),
    'std::f64::consts': ('PI', 'TAU'),
    'crate::kits::monster::undead': ('skull_ops',),
    'crate::kits::skeleton': ('ribcage_ops',),
    'crate::kits::candy': ('frosting', 'gumdrop', 'sprinkles', 'wrapped'),
    'crate::kits::true_dragon': ('claw',),
}


def translate(src, sigs=None):
    """The Rust draft of the Python source of a figure. sigs: {helper: 'param:TYPE[:default],...'} where the types guessed for a
    helper are wrong; TYPE is F, I, V, M, LV (points), N, Field, cfg (added first, no argument in Python) or skip."""
    src = src.split('# /// mesh_viewer')[0]
    tree = ast.parse(src)
    for d in (SIGS, TOP, CALLS, KITS, ALIAS, CONSTS): d.clear()
    SIGS.update(sigs or {}); read_comments(src)
    whole = {q.asname or q.name: q.name for n in ast.walk(tree) if isinstance(n, ast.ImportFrom) and n.module == 'detailed' for q in n.names}
    for n in ast.walk(tree):  # `cd.gumdrop` as if gumdrop had been imported from candy
        if isinstance(n, ast.Attribute) and isinstance(n.value, ast.Name) and n.value.id in whole:
            k = KIT.get((whole[n.value.id], n.attr))
            if k: KITS[n.attr] = k
            if k or n.attr in ('V', 'UP'): n.__class__ = ast.Name; n.id = n.attr; del n.value, n.attr
            elif n.attr == 'Ring': n.__class__ = ast.Name; n.id = 'Torus'; del n.value, n.attr
    if whole: CONSTS['UP'] = V; ALIAS['V'] = 'point'
    for n in ast.walk(tree):
        if isinstance(n, ast.Call) and isinstance(n.func, ast.Name): CALLS.setdefault(n.func.id, []).append(n)
        elif isinstance(n, ast.ImportFrom) and n.module:
            for q in n.names:
                k = KIT.get((n.module.split('.')[-1], q.name))
                if k: KITS[q.asname or q.name] = k
                if q.name == 'A' and n.module.startswith('detailed.yokai') or q.name == 'V': ALIAS[q.asname or q.name] = 'point'
                if q.name == 'UP': CONSTS['UP'] = V
        elif isinstance(n, ast.Assign) and isinstance(n.targets[0], ast.Name) and re.fullmatch(r'np\.array|config\.\w+', ast.unparse(n.value)) and n.value.attr != 'FDM':
            ALIAS[n.targets[0].id] = ast.unparse(n.value)
    parts, body, consts = [], '', []
    for q in tree.body:
        if isinstance(q, ast.FunctionDef):
            if q.name == 'build': body = builder(q, src)
            elif is_point(q): ALIAS[q.name] = 'point'
            elif q.name not in ('_n', 'measure_height'): parts.append(helper(q))
        elif isinstance(q, ast.Assign) and isinstance(q.targets[0], ast.Name) and q.targets[0].id not in ('META', 'TAGS', 'HEAD_TOP', 'TOP', 'INFO'):
            name = q.targets[0].id
            if name in ALIAS: continue
            if ast.unparse(q.value) in ('np.array([0, 0, 1.0])', 'np.array([0.0, 0.0, 1.0])') and name == 'UP': CONSTS[name] = V; continue
            if isinstance(q.value, ast.Constant) and isinstance(q.value.value, float) and name.isupper(): CONSTS[name] = F; consts.append(f'const {name}: f64 = {num(q.value.value)};'); continue
            if name.isupper():
                try:
                    c, t = Fn(q).value(q.value)
                    if t in (F, V) or t == L(V) and c.startswith('['):
                        CONSTS[name] = t; consts.append(f'const {name}: {"f64" if t == F else "V3" if t == V else f"[V3; {len(q.value.elts)}]"} = {c};'); continue
                except (No, AttributeError, TypeError, IndexError): pass
            parts.append(quote(ast.unparse(q), 'constant'))
        elif isinstance(q, ast.ClassDef): parts.append(quote(ast.unparse(q), 'class: an `impl Prim`, or a function that returns `Func`'))
    if not body: raise ValueError('no build() in this file')
    code = '\n'.join(consts + parts) + '\n' + body
    bare = re.sub(r'/\*.*?\*/|//[^\n]*|(?<=\.)\w+', '', code, flags=re.S)
    uses = []
    for module, names in NAMES.items():
        w = [n for n in names if re.search(rf'\b{n}\b' + (r'\(' if n in ('v', 'add', 'sub') else ''), bare)]
        if module == 'crate::sdf' and 'Prim' not in w and re.search(r'\.bbox\(\)|\.at\((?!v\(|p\b|q\b)', code) or module == 'crate::sdf' and any(re.search(rf'let {q} = &?(Ellipsoid|Cuboid|Sphere|Cone|Func|Tube)', code) for q in re.findall(r'\b(\w+)\.at\(', code)): w = sorted({*w, 'Prim'})
        if w: uses.append(f'use {module}::{w[0] if len(w) == 1 else "{" + ", ".join(w) + "}"};')
    doc = (ast.get_docstring(tree) or 'TODO').split('\n\n')[0]
    return '\n'.join('//! ' + x for x in doc.splitlines()) + '\n' + '\n'.join(uses) + '\n\n' + code + '\n'
