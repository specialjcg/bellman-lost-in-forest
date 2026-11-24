"""Turn a proof tree exported by `bellman-cli certificate --out` into Lean.

Only the placements a node branches on are kept, renumbered in order of
first use. Each branching node becomes its own definition, emitted before
its parents, so no Lean term grows beyond one node and its closed children.

The kernel checks integers much faster than rationals: exit half-planes are
scaled to integer coefficients once per placement, and multipliers become
natural numbers over a common scale. Every certificate is re-checked here in
exact arithmetic, as Lean will, before being written.

A large tree is split so no kernel run holds all of it: subtrees of at
most `limit` nodes hanging below the top are cut, packed into part files of
about `limit` nodes each, checked separately and assumed by the top.

Usage:
  python3 gen_proof_tree.py tree.json name > BellmanForest/Trees/Name.lean
  python3 gen_proof_tree.py tree.json name --split limit BellmanForest/Trees/Name
    writes Name/Base.lean, Name/PartK.lean and Name/Bound.lean
"""

import json
import math
import os
import sys
from fractions import Fraction

GIBBS_HEIGHT = Fraction(2835640909, 1000000000)
EDGE_COUNT = 3
# Decimal digits of precision kept by the multipliers beyond the plane scales.
MULTIPLIER_DIGITS = 18


def rational(value):
    value = Fraction(value)
    if value.denominator == 1:
        return f"({value.numerator} : ℚ)"
    return f"({value.numerator} / {value.denominator} : ℚ)"


def real_literal(value):
    if value.denominator == 1:
        return f"({value.numerator} : ℝ)"
    return f"(({value.numerator} : ℝ) / {value.denominator})"


def children_of(visits, placement):
    for position in range(len(visits) + 1):
        for edge in range(EDGE_COUNT):
            child = list(visits)
            child.insert(position, (placement, edge))
            yield tuple(child)


def exit_planes(height, placement):
    """Exit half-planes `(nx, ny, offset)` in the path frame, as Lean's `exitPlane`."""
    px, py = (Fraction(value) for value in placement["start"])
    ux, uy = (Fraction(value) for value in placement["direction"])
    world = [(Fraction(0), Fraction(-1), Fraction(0)),
             (2 * height, Fraction(1), height),
             (-2 * height, Fraction(1), height)]
    return [(ux * nx + uy * ny, ux * ny - uy * nx, offset - (nx * px + ny * py))
            for nx, ny, offset in world]


def scaled(plane):
    """Positive factor and integer plane it turns `plane` into."""
    factor = math.lcm(*(value.denominator for value in plane))
    return factor, tuple(int(value * factor) for value in plane)


def certificate_value(scale, planes, multipliers):
    """Lean's `certFold`: the value `Σ m·c`, or None when infeasible."""
    sx = sy = value = 0
    for (nx, ny, offset), multiplier in zip(reversed(planes), reversed(multipliers)):
        sx += multiplier * nx
        sy += multiplier * ny
        if sx * sx + sy * sy > scale * scale:
            return None
        value += multiplier * offset
    return value


class Emitter:
    def __init__(self, tree, name, cut_limit=None):
        self.name = name
        self.cut_limit = cut_limit
        self.nodes = {tuple(map(tuple, node["visits"])): node for node in tree["nodes"]}
        self.sizes = {}
        self.target = Fraction(tree["target"])
        self.exits = [[scaled(plane) for plane in exit_planes(GIBBS_HEIGHT, placement)]
                      for placement in tree["placements"]]
        largest_factor = max(factor for exits in self.exits for factor, _ in exits)
        self.scale = 10 ** (len(str(largest_factor)) + MULTIPLIER_DIGITS)
        self.renumber = {}
        self.definitions = []
        self.definition_count = 0
        # Cut subtrees, in order: (visits, size, definitions, term).
        self.cuts = []

    def integer_multipliers(self, visits, multipliers):
        planes = []
        integers = []
        for (placement, edge), multiplier in zip(visits, multipliers):
            factor, plane = self.exits[placement][edge]
            planes.append(plane)
            integers.append(Fraction(multiplier) * self.scale // factor)
        value = certificate_value(self.scale, planes, integers)
        if value is None or self.target.numerator * self.scale > self.target.denominator * value:
            sys.exit(f"certificate of {visits} fails after scaling")
        return integers

    def placement_index(self, placement):
        return self.renumber.setdefault(placement, len(self.renumber))

    def size(self, visits):
        """Nodes in the subtree of `visits`."""
        if visits not in self.sizes:
            node = self.nodes[visits]
            self.sizes[visits] = 1 + sum(
                self.size(child) for child in children_of(visits, node["branch"])
            ) if "branch" in node else 1
        return self.sizes[visits]

    def is_cut(self, visits):
        return (self.cut_limit is not None and "branch" in self.nodes[visits]
                and self.size(visits) <= self.cut_limit)

    def lean_visits(self, visits):
        """Visits with placements renumbered, as a Lean list."""
        pairs = ", ".join(f"({self.renumber[placement]}, {edge})" for placement, edge in visits)
        return f"[{pairs}]"

    def term(self, visits, top=True):
        """Lean term of the node of `visits`, emitting definitions as needed.

        Below the top, a small enough branching subtree is cut: its
        definitions go aside and the top only holds `.cut`."""
        node = self.nodes[visits]
        if "branch" not in node:
            integers = self.integer_multipliers(visits, node["multipliers"])
            return ".closed [" + ", ".join(str(value) for value in integers) + "]"
        if top and visits and self.is_cut(visits):
            outer = self.definitions
            self.definitions = []
            term = self.term(visits, top=False)
            self.cuts.append((visits, self.size(visits), self.definitions, term))
            self.definitions = outer
            return ".cut"
        placement = node["branch"]
        index = self.placement_index(placement)
        children = [self.term(child, top) for child in children_of(visits, placement)]
        definition = f"{self.name}Node{self.definition_count}"
        self.definition_count += 1
        body = ",\n    ".join(children)
        self.definitions.append(
            f"noncomputable def {definition} : Node := .branch {index} [\n    {body}]"
        )
        return definition


def header(imports, comment):
    return [*(f"import {module}" for module in imports), "",
            f"/-! Generated by `scripts/gen_proof_tree.py`: {comment} -/", "",
            "-- Checked by the kernel only: no executable code, no linting needed.",
            "set_option linter.all false", "", "namespace BellmanForest", ""]


def tree_definition(tree, emitter, name, root):
    target = Fraction(tree["target"])
    used = sorted(emitter.renumber, key=emitter.renumber.get)
    lines = [
        f"noncomputable def {name} : Tree where",
        "  height := gibbsHeight",
        f"  target := {rational(target)}",
        "  placements := [",
    ]
    for index, placement_index in enumerate(used):
        placement = tree["placements"][placement_index]
        fields = ", ".join(rational(value) for value in placement["start"] + placement["direction"])
        separator = "," if index + 1 < len(used) else ""
        lines.append(f"    ⟨{fields}⟩{separator}")
    lines.append("  ]")
    lines.append("  exits := [")
    for index, placement_index in enumerate(used):
        planes = ", ".join(f"({factor}, ⟨{nx}, {ny}, {offset}⟩)"
                           for factor, (nx, ny, offset) in emitter.exits[placement_index])
        separator = "," if index + 1 < len(used) else ""
        lines.append(f"    [{planes}]{separator}")
    lines += [
        "  ]",
        f"  scale := {emitter.scale}",
        f"  root := {root}",
        "",
    ]
    return lines


def bound_theorem(tree, name, have):
    target = Fraction(tree["target"])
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


def single_file(path, name):
    tree = load(path)
    emitter = Emitter(tree, name)
    root = emitter.term(())
    lines = header(["BellmanForest.ProofTree"],
                   f"lower bound {float(Fraction(tree['target']))},\n"
                   f"{len(tree['nodes'])} nodes, {len(emitter.renumber)} placements.")
    for definition in emitter.definitions:
        lines += [definition, ""]
    lines += tree_definition(tree, emitter, name, root)
    lines += [f"theorem {name}_checked : {name}.check = true := by decide +kernel", ""]
    lines += bound_theorem(
        tree, name, f"{name}.target_le_bellmanConstant {name}_checked gibbsHeight_le")
    print("\n".join(lines))


def pack(cuts, limit):
    """Consecutive cuts grouped into parts of about `limit` nodes."""
    parts = [[]]
    for cut in cuts:
        if parts[-1] and sum(size for _, size, _, _ in parts[-1]) + cut[1] > limit:
            parts.append([])
        parts[-1].append(cut)
    return parts


def write(path, lines):
    with open(path, "w") as target:
        target.write("\n".join(lines))


def split_files(path, name, limit, directory):
    tree = load(path)
    emitter = Emitter(tree, name, cut_limit=limit)
    root = emitter.term(())
    parts = pack(emitter.cuts, limit)
    module = directory.rstrip("/").replace("/", ".")
    os.makedirs(directory, exist_ok=True)
    target = float(Fraction(tree["target"]))

    base = header(["BellmanForest.ProofTree"],
                  f"lower bound {target}, top of the tree.\n"
                  f"{len(tree['nodes'])} nodes in all, {len(emitter.renumber)} placements, "
                  f"{len(emitter.cuts)} cut subtrees in {len(parts)} parts.")
    for number, part in enumerate(parts):
        visits = ",\n    ".join(emitter.lean_visits(cut[0]) for cut in part)
        base += [f"def {name}Cuts{number} : List (List (ℕ × ℕ)) := [\n    {visits}]", ""]
    nested = " ++ (".join(f"{name}Cuts{number}" for number in range(len(parts)))
    nested += ")" * (len(parts) - 1)
    base += [f"def {name}Cuts : List (List (ℕ × ℕ)) := {nested}", ""]
    for definition in emitter.definitions:
        base += [definition, ""]
    base += tree_definition(tree, emitter, name, root)
    base += [
        f"theorem {name}_context : {name}.checkContext = true := by decide +kernel", "",
        f"theorem {name}_top : {name}.checkNode {name}Cuts [] {name}.root = true := by",
        "  decide +kernel", "", "end BellmanForest", "",
    ]
    write(os.path.join(directory, "Base.lean"), base)

    for number, part in enumerate(parts):
        lines = header([f"{module}.Base"],
                       f"lower bound {target}, part {number}: {len(part)} subtrees, "
                       f"{sum(cut[1] for cut in part)} nodes.")
        for _, _, definitions, _ in part:
            for definition in definitions:
                lines += [definition, ""]
        terms = ",\n    ".join(cut[3] for cut in part)
        lines += [
            f"noncomputable def {name}Nodes{number} : List Node := [\n    {terms}]", "",
            f"theorem {name}_part{number} : {name}.checkCuts {name}Cuts{number} "
            f"{name}Nodes{number} = true := by",
            "  decide +kernel", "",
            f"theorem {name}_part{number}_sound : ∀ visits ∈ {name}Cuts{number}, "
            f"{name}.Sound visits :=",
            f"  {name}.sound_of_checkCuts {name}_context gibbsHeight_le _ _ {name}_part{number}",
            "", "end BellmanForest", "",
        ]
        write(os.path.join(directory, f"Part{number}.lean"), lines)

    lines = header([f"{module}.Part{number}" for number in range(len(parts))],
                   f"lower bound {target}, assembled from its parts.")
    sound = f"{name}_part{len(parts) - 1}_sound"
    for number in reversed(range(len(parts) - 1)):
        sound = f"List.forall_mem_append.mpr ⟨{name}_part{number}_sound,\n    {sound}⟩"
    lines += [
        f"theorem {name}_cuts_sound : ∀ visits ∈ {name}Cuts, {name}.Sound visits := by",
        f"  unfold {name}Cuts",
        f"  exact {sound}", "",
    ]
    lines += bound_theorem(
        tree, name,
        f"{name}.target_le_of_sound ({name}.sound_of_checkNode {name}_context gibbsHeight_le\n"
        f"    {name}_cuts_sound {name}_top)")
    write(os.path.join(directory, "Bound.lean"), lines)
    print(f"{len(emitter.cuts)} cuts, {len(parts)} parts, top "
          f"{len(tree['nodes']) - sum(cut[1] for cut in emitter.cuts)} nodes", file=sys.stderr)


if __name__ == "__main__":
    if len(sys.argv) == 6 and sys.argv[3] == "--split":
        split_files(sys.argv[1], sys.argv[2], int(sys.argv[4]), sys.argv[5])
    else:
        single_file(sys.argv[1], sys.argv[2])
