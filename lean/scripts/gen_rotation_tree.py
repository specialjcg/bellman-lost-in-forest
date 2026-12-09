"""Turn a rotation certificate from `bellman-cli rotation-bound --exact --out` into Lean.

Rotations are renumbered in order of first use. Headings become Pythagorean
triples `(a, b, c)`, contact vectors the integers `C = c · 2K · conj(u) ℓ n`
of `Heading.contact`, and the multipliers of a leaf natural numbers `ν_θ`
over a radius `R`: every suffix sum of `ν_θ C` along the leaf has norm at most
`R`, and `target · R ≤ Σ_θ ν_θ 2c_θH`. Every leaf is re-checked here exactly as
Lean's `checkLeaf` will, before being written.

A large tree is split so no kernel run holds all of it: subtrees of at most
`limit` nodes hanging below the top are cut, packed into part files of about
`limit` nodes each, checked separately and assumed by the top.

Usage:
  python3 gen_rotation_tree.py tree.json name > BellmanForest/Trees/Name.lean
  python3 gen_rotation_tree.py tree.json name --split limit BellmanForest/Trees/Name
    writes Name/Base.lean, Name/PartK.lean and Name/Bound.lean
  --verify-orders recomputes the child orders the certificate records (cubic
    in the order length per node): the kernel recomputes them anyway, this only
    reports a mismatch before the Lean build instead of during it.
"""

import json
import math
import os
import sys
from fractions import Fraction

GIBBS_HEIGHT = Fraction(2835640909, 1000000000)
EDGE_COUNT = 3


def rational(value):
    if value.denominator == 1:
        return f"({value.numerator} : ℚ)"
    return f"({value.numerator} / {value.denominator} : ℚ)"


def real_literal(value):
    if value.denominator == 1:
        return f"({value.numerator} : ℝ)"
    return f"(({value.numerator} : ℝ) / {value.denominator})"


def insertions(item, visits):
    """Lean's `insertions`: `item` at every position, front first."""
    return [tuple(visits[:position]) + (item,) + tuple(visits[position:])
            for position in range(len(visits) + 1)]


def root_visits(rotation):
    """Lean's `rootVisits`."""
    return [((rotation, 1), (rotation, 0), (rotation, 2)),
            ((rotation, 0), (rotation, 2), (rotation, 1)),
            ((rotation, 0), (rotation, 1), (rotation, 2))]


def heading_of(direction):
    x, y = (Fraction(value) for value in direction)
    scale = math.lcm(x.denominator, y.denominator)
    heading = (int(x * scale), int(y * scale), scale)
    a, b, c = heading
    if c <= 0 or a * a + b * b != c * c:
        sys.exit(f"direction {direction} is not a unit Pythagorean vector")
    return heading


def edge_vector(height_num, height_den, edge):
    return [(0, -2 * height_den), (2 * height_num, height_den), (-2 * height_num, height_den)][edge]


def contact(heading, height_num, height_den, edge):
    """Lean's `Heading.contact`."""
    a, b, _ = heading
    wx, wy = edge_vector(height_num, height_den, edge)
    return (a * wx + b * wy, a * wy - b * wx)


def upper_half(vector):
    x, y = vector
    return y > 0 or (y == 0 and x > 0)


def cross(left, right):
    return left[0] * right[1] - left[1] * right[0]


def angle_lt(left, right):
    """Lean's `angleLt`."""
    return ((upper_half(left) and not upper_half(right))
            or (upper_half(left) == upper_half(right) and cross(left, right) > 0))


def turns_before(base, left, right):
    """Lean's `turnsBefore`."""
    def relative(vector):
        return (base[0] * vector[0] + base[1] * vector[1], cross(base, vector))
    return angle_lt(relative(left), relative(right))


def widen_arc(directions, low, high, direction):
    """Lean's `widenArc`."""
    if not turns_before(low, high, direction):
        return (low, high)
    if all(not (turns_before(low, high, other) and turns_before(low, other, direction))
           for other in directions):
        return (low, direction)
    if all(not (turns_before(direction, direction, other) and turns_before(direction, other, low))
           for other in directions):
        return (direction, high)
    return None


def deque_ordered(directions):
    """Lean's `dequeOrdered` on the contact directions of a visit order."""
    arc = None
    for direction in reversed(directions):
        arc = (direction, direction) if arc is None else widen_arc(directions, *arc, direction)
        if arc is None:
            return False
    return True


class Emitter:
    def __init__(self, tree, name, cut_limit=None, verify_orders=False):
        self.name = name
        self.cut_limit = cut_limit
        self.verify_orders = verify_orders
        self.nodes = tree["nodes"]
        self.target = Fraction(tree["target"])
        height = Fraction(tree["height"])
        self.height_num, self.height_den = height.numerator, height.denominator
        self.headings = [heading_of(direction) for direction in tree["directions"]]
        self.pruning = tree.get("bitonic", False)
        self.sizes = {}
        self.renumber = {}
        self.definitions = []
        self.definition_count = 0
        # Cut subtrees, in order: (used, visits, size, definitions, term).
        self.cuts = []

    def index(self, rotation):
        return self.renumber.setdefault(rotation, len(self.renumber))

    def size(self, node_id):
        if node_id not in self.sizes:
            node = self.nodes[node_id]
            self.sizes[node_id] = 1 + sum(
                self.size(child) for child in node["children"]) if "branch" in node else 1
        return self.sizes[node_id]

    def leaf(self, used, visits, multipliers):
        """Lean's `.leaf radius multipliers`, re-checked as `checkLeaf`."""
        two_k = 2 * self.height_den
        per_unit = {rotation: Fraction(value) / (two_k * self.headings[rotation][2])
                    for rotation, value in multipliers}
        common = math.lcm(*(value.denominator for value in per_unit.values())) if per_unit else 1
        weights = {rotation: int(value * common) for rotation, value in per_unit.items()}
        sx = sy = largest = 0
        for rotation, edge in reversed(visits):
            weight = weights.get(rotation, 0)
            cx, cy = contact(self.headings[rotation], self.height_num, self.height_den, edge)
            sx += weight * cx
            sy += weight * cy
            largest = max(largest, sx * sx + sy * sy)
        radius = math.isqrt(largest)
        if radius * radius < largest:
            radius += 1
        value = sum(weights.get(rotation, 0) * 2 * self.headings[rotation][2] * self.height_num
                    for rotation in used)
        if radius <= 0 or self.target.numerator * radius > self.target.denominator * value:
            sys.exit(f"leaf {visits} fails after scaling")
        pairs = ", ".join(f"({self.index(rotation)}, {weight})"
                          for rotation, weight in sorted(weights.items()) if weight > 0)
        return f".leaf {radius} [{pairs}]"

    def lean_used(self, used):
        return "[" + ", ".join(str(self.renumber[rotation]) for rotation in used) + "]"

    def lean_visits(self, visits):
        pairs = ", ".join(f"({self.renumber[rotation]}, {edge})" for rotation, edge in visits)
        return f"[{pairs}]"

    def term(self, node_id, used, visits, top=True):
        """Lean term of `node_id`, met as `visits` over `used`, emitting definitions."""
        node = self.nodes[node_id]
        if "branch" not in node:
            return self.leaf(used, visits, node["multipliers"])
        if top and self.cut_limit is not None and self.size(node_id) <= self.cut_limit:
            outer = self.definitions
            self.definitions = []
            term = self.term(node_id, used, visits, top=False)
            self.cuts.append((used, visits, self.size(node_id), self.definitions, term))
            self.definitions = outer
            return ".cut"
        rotation = node["branch"]
        if rotation in used:
            sys.exit(f"rotation {rotation} repeated below {visits}")
        index = self.index(rotation)
        kept = self.kept_child_visits(node, visits, rotation)
        if len(kept) != len(node["children"]):
            sys.exit(f"node {node_id} has {len(node['children'])} children, {len(kept)} kept")
        children = [self.term(child, (rotation, *used), child_visit, top)
                    for child, child_visit in zip(node["children"], kept)]
        return self.definition(index, children)

    def kept_child_visits(self, node, visits, rotation):
        """Lean's `childOrders`: edge 0, then 1, then 2 inserted, a pruning tree
        keeping deque orders after each insertion. Orders the certificate lists
        must agree, or Lean would reject the tree."""
        recorded = [self.nodes[child].get("visits") for child in node["children"]]
        listed = None
        if all(child_visit is not None for child_visit in recorded):
            listed = [tuple(tuple(contact) for contact in child_visit) for child_visit in recorded]
            if not self.verify_orders:
                return listed
        orders = [tuple(visits)]
        for edge in range(3):
            orders = [order for previous in orders for order in insertions((rotation, edge), previous)
                      if self.is_kept(order)]
        if listed is not None and listed != orders:
            sys.exit(f"recorded child orders below {visits} differ from Lean's")
        return orders

    def is_kept(self, visits):
        """Whether Lean's `childOrders` keeps `visits`."""
        if not self.pruning:
            return True
        directions = [contact(self.headings[rotation], self.height_num, self.height_den, edge)
                      for rotation, edge in visits]
        return deque_ordered(directions)

    def definition(self, index, children):
        name = f"{self.name}Node{self.definition_count}"
        self.definition_count += 1
        body = ",\n    ".join(children)
        self.definitions.append(
            f"noncomputable def {name} : RotationNode := .branch {index} [\n    {body}]")
        return name

    def root(self):
        node = self.nodes[0]
        rotation = node["branch"]
        index = self.index(rotation)
        if len(node["children"]) != 3:
            sys.exit("the root must have three children")
        children = [self.term(child, (rotation,), visits)
                    for child, visits in zip(node["children"], root_visits(rotation))]
        return self.definition(index, children)


def header(imports, comment):
    return [*(f"import {module}" for module in imports), "",
            f"/-! Generated by `scripts/gen_rotation_tree.py`: {comment} -/", "",
            "-- Checked by the kernel only: no executable code, no linting needed.",
            "set_option linter.all false",
            "-- Heartbeats only bound running time; large leaves need more than the default.",
            "set_option maxHeartbeats 0", "", "namespace BellmanForest", ""]


def tree_definition(emitter, name, root):
    used = sorted(emitter.renumber, key=emitter.renumber.get)
    headings = ",\n    ".join("⟨{}, {}, {}⟩".format(*emitter.headings[rotation])
                              for rotation in used)
    return [
        f"noncomputable def {name} : RotationTree where",
        f"  heightNum := {emitter.height_num}",
        f"  heightDen := {emitter.height_den}",
        f"  target := {rational(emitter.target)}",
        f"  headings := [\n    {headings}]",
        f"  root := {root}",
        *(["  pruning := true"] if emitter.pruning else []),
        "",
        f"theorem {name}_height : (({name}.heightNum : ℝ) / {name}.heightDen) ≤ height := by",
        f"  have below := gibbsHeight_le",
        f"  rw [show {name}.heightNum = 2835640909 from rfl, show {name}.heightDen = 1000000000 "
        "from rfl]",
        "  rw [gibbsHeight] at below",
        "  push_cast at below ⊢",
        "  exact below",
        "",
    ]


def bound_imports(emitter, imports):
    return [*imports, "BellmanForest.Standard.Deque"] if emitter.pruning else imports


def bound_theorem(emitter, name, have, context):
    target = emitter.target
    if emitter.pruning:
        have += f" fun _ =>\n    RotationTree.dequeHypothesis {context} {name}_height"
    return [
        f"theorem {name}_bound : {real_literal(target)} ≤ bellmanConstant := by",
        f"  have bound := {have}",
        f"  rw [show {name}.target = {rational(target)} from rfl,",
        f"    show (({rational(target)} : ℚ) : ℝ) = {real_literal(target)} by norm_num] at bound",
        "  exact bound",
        "",
        f"#print axioms {name}_bound",
        "",
        "end BellmanForest",
        "",
    ]


def load(path):
    with open(path) as source:
        tree = json.load(source)
    if Fraction(tree["height"]) != GIBBS_HEIGHT:
        sys.exit(f"height {tree['height']} differs from gibbsHeight")
    sys.setrecursionlimit(100_000)
    return tree


def single_file(path, name, verify_orders):
    tree = load(path)
    emitter = Emitter(tree, name, verify_orders=verify_orders)
    root = emitter.root()
    lines = header(bound_imports(emitter, ["BellmanForest.RotationTree"]),
                   f"lower bound {float(emitter.target)},\n"
                   f"{len(tree['nodes'])} nodes, {len(emitter.renumber)} rotations.")
    for definition in emitter.definitions:
        lines += [definition, ""]
    lines += tree_definition(emitter, name, root)
    lines += [f"theorem {name}_checked : {name}.check = true := by decide +kernel", ""]
    lines += bound_theorem(
        emitter, name, f"{name}.target_le_bellmanConstant {name}_checked {name}_height",
        f"(RotationTree.checkContext_of_check {name}_checked)")
    print("\n".join(lines))


def pack(cuts, limit):
    """Consecutive cuts grouped into parts of about `limit` nodes."""
    parts = [[]]
    for cut in cuts:
        if parts[-1] and sum(size for _, _, size, _, _ in parts[-1]) + cut[2] > limit:
            parts.append([])
        parts[-1].append(cut)
    return parts


def part_theorems(name, number, first_cut, checked):
    """One kernel check per cut subtree, so the kernel cache of one never holds the next."""
    lines = []
    for offset, (used, visits, term) in enumerate(checked):
        lines += [f"theorem {name}_cut{first_cut + offset} : "
                  f"{name}.collectNode {used} {visits} {term} = some [] := by",
                  "  decide +kernel", ""]
    sound = "List.forall_mem_nil _"
    for offset in reversed(range(len(checked))):
        sound = (f"List.forall_mem_cons.mpr ⟨{name}.collectNode_sound _ _ _\n"
                 f"      {name}_cut{first_cut + offset} (List.forall_mem_nil _),\n    {sound}⟩")
    return lines + [
        f"theorem {name}_part{number}_sound : ∀ pair ∈ {name}Cuts{number}, "
        f"{name}.Sound pair.1 pair.2 := by",
        f"  unfold {name}Cuts{number}",
        f"  exact {sound}",
        "", "end BellmanForest", "",
    ]


def write(path, lines):
    with open(path, "w") as target:
        target.write("\n".join(lines))


def balanced(leaves, combine):
    """Joins `leaves` pairwise into a tree of depth log2: a chain as deep as
    the number of parts exceeds Lean's recursion limit."""
    if len(leaves) == 1:
        return leaves[0]
    middle = len(leaves) // 2
    return combine(balanced(leaves[:middle], combine), balanced(leaves[middle:], combine))


def split_files(path, name, limit, directory, verify_orders):
    tree = load(path)
    emitter = Emitter(tree, name, cut_limit=limit, verify_orders=verify_orders)
    root = emitter.root()
    parts = pack(emitter.cuts, limit)
    module = directory.rstrip("/").replace("/", ".")
    os.makedirs(directory, exist_ok=True)
    target = float(emitter.target)
    pair_type = "List (List ℕ × List (ℕ × ℕ))"

    base = header(["BellmanForest.RotationTree"],
                  f"lower bound {target}, top of the tree.\n"
                  f"{len(tree['nodes'])} nodes in all, {len(emitter.renumber)} rotations, "
                  f"{len(emitter.cuts)} cut subtrees in {len(parts)} parts.")
    for number, part in enumerate(parts):
        pairs = ",\n    ".join(f"({emitter.lean_used(cut[0])}, {emitter.lean_visits(cut[1])})"
                               for cut in part)
        base += [f"noncomputable def {name}Cuts{number} : {pair_type} := [\n    {pairs}]", ""]
    # `++` elaborates through `binop%`, which flattens the whole tree before
    # analysing it: past a few thousand parts that exceeds maxRecDepth.
    nested = balanced([f"{name}Cuts{number}" for number in range(len(parts))],
                      lambda left, right: f"(HAppend.hAppend {left} {right})")
    # Only the kernel reads the cuts; compiling the joined tree to executable
    # code exceeds maxRecDepth past a few thousand parts.
    base += [f"noncomputable def {name}Cuts : {pair_type} := {nested}", ""]
    for definition in emitter.definitions:
        base += [definition, ""]
    base += tree_definition(emitter, name, root)
    base += [
        f"theorem {name}_context : {name}.checkContext = true := by decide +kernel", "",
        f"theorem {name}_top : {name}.collectRoot {name}.root = some {name}Cuts := by",
        "  decide +kernel", "", "end BellmanForest", "",
    ]
    write(os.path.join(directory, "Base.lean"), base)

    first_cut = 0
    for number, part in enumerate(parts):
        lines = header([f"{module}.Base"],
                       f"lower bound {target}, part {number}: {len(part)} subtrees, "
                       f"{sum(cut[2] for cut in part)} nodes.")
        for _, _, _, definitions, _ in part:
            for definition in definitions:
                lines += [definition, ""]
        checked = [(emitter.lean_used(cut[0]), emitter.lean_visits(cut[1]), cut[4]) for cut in part]
        lines += part_theorems(name, number, first_cut, checked)
        first_cut += len(part)
        write(os.path.join(directory, f"Part{number}.lean"), lines)

    lines = header(bound_imports(emitter, [f"{module}.Part{number}" for number in range(len(parts))]),
                   f"lower bound {target}, assembled from its parts.")
    sound = balanced([f"{name}_part{number}_sound" for number in range(len(parts))],
                     lambda left, right: f"(List.forall_mem_append.mpr ⟨{left},\n    {right}⟩)")
    lines += [
        f"theorem {name}_cuts_sound : ∀ pair ∈ {name}Cuts, {name}.Sound pair.1 pair.2 := by",
        f"  unfold {name}Cuts",
        f"  exact {sound}", "",
    ]
    lines += bound_theorem(
        emitter, name,
        f"{name}.target_le_of_collectRoot {name}_context {name}_height\n"
        f"    {name}_cuts_sound {name}_top", f"{name}_context")
    write(os.path.join(directory, "Bound.lean"), lines)
    print(f"{len(emitter.cuts)} cuts, {len(parts)} parts, top "
          f"{len(tree['nodes']) - sum(cut[2] for cut in emitter.cuts)} nodes", file=sys.stderr)


if __name__ == "__main__":
    verify = "--verify-orders" in sys.argv
    arguments = [argument for argument in sys.argv if argument != "--verify-orders"]
    if len(arguments) == 6 and arguments[3] == "--split":
        split_files(arguments[1], arguments[2], int(arguments[4]), arguments[5], verify)
    else:
        single_file(arguments[1], arguments[2], verify)
