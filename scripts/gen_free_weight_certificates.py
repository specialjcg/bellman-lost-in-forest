"""Exact certificates for the chord theorem with free weights (docs/zone-lointaine.md).

At the three rotations laying a chord along an edge (20, 120, 220 degrees), escape gives three inequalities on
the support values in the chord frame. Weighted by y20, y120, y220 >= 0, their sum reads
    (y20 + y120 + y220) cos 10 <= sum over the six contacts of <vector, contact>,
with, writing s = sin 10, c = cos 10 and A = y20 + y220 + 2 s y120:
    chord start  split * A * up              chord end  (1 - split) * A * up
    190 degrees  (2 s y20 + y120) * dir190    350 degrees  (2 s y220 + y120) * dir350
    290 degrees  y20 * dir290                 250 degrees  y220 * dir250
(directions as in lean/BellmanForest/Chord/FiveSupports.lean). The split is free because both chord ends have
the same height. The vectors sum to zero; summation by parts bounds the right side by R * length, R the largest
norm of a partial sum in the order the path meets the contacts. So the length is at least 2 as soon as every
partial sum has norm <= c * (y20 + y120 + y220) / 2.

For each order where the support at 250 or 290 degrees comes strictly between the chord ends (the 360 orders of
lemma 1, `good_of_between`; `--all-orders` for all 720), this script optimises the weights and the split in floating point, rounds them to
rationals, then checks the five partial sums exactly: s and c are enclosed in rational intervals (s is the root
of 8 s^3 - 6 s + 1 in (0, 7/40), from sin 30 = 1/2; c^2 = 1 - s^2) and the partial sums are bounded by interval
arithmetic on Fractions. Orders whose best value is 1 (the chord theorem's, with irrational weights) are listed
apart: they are `chord_bound`'s, up to swapping the chord ends and reversing the path. Only one certificate per
orbit of the eight symmetries (swap the chord ends, mirror, reverse; `Entry.orbit` in
lean/BellmanForest/Chord/Symmetry.lean) is kept: Lean derives the others.

Needs numpy. From the repository root:
  python3 scripts/gen_free_weight_certificates.py
  python3 scripts/gen_free_weight_certificates.py --output free_weight_certificates.json
  python3 scripts/gen_free_weight_certificates.py --lean lean/BellmanForest/Chord/FreeWeightTable.lean
"""
import argparse
import itertools
import json
import math
from fractions import Fraction

import numpy as np

LABELS = ("S", "P190", "P250", "P290", "E", "P350")
GRID_STEP = 0.05
REFINE_STEPS = (0.02, 0.005, 0.001)
TIGHT_ABOVE = 0.999
GOOD_BELOW = 1.0
WEIGHT_DENOMINATOR = 200
SPLIT_DENOMINATOR = 200
SINE_DENOMINATOR = 10 ** 6

SIN_TEN = math.sin(math.radians(10))
COS_TEN = math.cos(math.radians(10))


def float_vectors(leg_first, leg_second, split):
    """Vectors of the six contacts, divided by c (y120 = 2 - y20 - y220), as arrays over the candidates."""
    base = 2.0 - leg_first - leg_second
    chord = leg_first + leg_second + 2 * SIN_TEN * base
    double_cos = 2 * COS_TEN ** 2 - 1
    double_sin = 2 * SIN_TEN * COS_TEN

    def scaled(weight, direction):
        return np.stack([weight * direction[0], weight * direction[1]], axis=-1) / COS_TEN

    return {
        "S": scaled(split * chord, (0.0, 1.0)),
        "E": scaled((1 - split) * chord, (0.0, 1.0)),
        "P190": scaled(2 * SIN_TEN * leg_first + base, (-COS_TEN, -SIN_TEN)),
        "P350": scaled(2 * SIN_TEN * leg_second + base, (COS_TEN, -SIN_TEN)),
        "P290": scaled(leg_first, (double_sin, -double_cos)),
        "P250": scaled(leg_second, (-double_sin, -double_cos)),
    }


def largest_partial(order, candidates):
    vectors = float_vectors(candidates[:, 0], candidates[:, 1], candidates[:, 2])
    partial = np.zeros((len(candidates), 2))
    largest = np.zeros(len(candidates))
    for label in order[:-1]:
        partial = partial + vectors[label]
        largest = np.maximum(largest, np.linalg.norm(partial, axis=1))
    feasible = (candidates[:, 0] >= 0) & (candidates[:, 1] >= 0) & (candidates[:, 0] + candidates[:, 1] <= 2)
    feasible &= (candidates[:, 2] >= 0) & (candidates[:, 2] <= 1)
    return np.where(feasible, largest, np.inf)


def grid_candidates():
    weights = np.arange(0.0, 2.0 + 1e-9, GRID_STEP)
    splits = np.arange(0.0, 1.0 + 1e-9, GRID_STEP)
    return np.array([
        (leg_first, leg_second, split)
        for leg_first in weights for leg_second in weights if leg_first + leg_second <= 2 + 1e-9
        for split in splits
    ])


def best_parameters(order, grid):
    values = largest_partial(order, grid)
    best = grid[int(np.argmin(values))]
    offsets = np.array(list(itertools.product((-1, 0, 1), repeat=3)), dtype=float)
    for step in REFINE_STEPS:
        for _ in range(200):
            neighbours = np.clip(best + step * offsets, [0, 0, 0], [2, 2, 1])
            values = largest_partial(order, neighbours)
            index = int(np.argmin(values))
            if np.allclose(neighbours[index], best):
                break
            best = neighbours[index]
    return float(largest_partial(order, best[None, :])[0]), best


class Interval:
    def __init__(self, low, high=None):
        self.low = Fraction(low)
        self.high = Fraction(low if high is None else high)

    def __add__(self, other):
        other = other if isinstance(other, Interval) else Interval(other)
        return Interval(self.low + other.low, self.high + other.high)

    __radd__ = __add__

    def __neg__(self):
        return Interval(-self.high, -self.low)

    def __sub__(self, other):
        return self + (-(other if isinstance(other, Interval) else Interval(other)))

    def __mul__(self, other):
        other = other if isinstance(other, Interval) else Interval(other)
        products = [self.low * other.low, self.low * other.high, self.high * other.low, self.high * other.high]
        return Interval(min(products), max(products))

    __rmul__ = __mul__

    def magnitude(self):
        return max(abs(self.low), abs(self.high))


def sine_bracket():
    """Rational s_low < sin 10 < s_high: 8 s^3 - 6 s + 1 decreases on (0, 7/40) and vanishes at sin 10."""
    cubic = lambda value: 8 * value ** 3 - 6 * value + 1
    low = Fraction(math.floor(SIN_TEN * SINE_DENOMINATOR) - 1, SINE_DENOMINATOR)
    high = low + Fraction(3, SINE_DENOMINATOR)
    assert 0 < low < high < Fraction(7, 40)
    assert cubic(low) > 0 > cubic(high)
    return low, high


def cosine_bracket(sine_low, sine_high):
    """Rational c_low < cos 10 < c_high from c^2 = 1 - s^2 and c > 0."""
    low = Fraction(math.floor(COS_TEN * SINE_DENOMINATOR) - 1, SINE_DENOMINATOR)
    high = low + Fraction(3, SINE_DENOMINATOR)
    assert 0 < low and low ** 2 < 1 - sine_high ** 2 and 1 - sine_low ** 2 < high ** 2
    return low, high


def exact_vectors(parameters, sine, cosine):
    leg_first, leg_second, split = parameters
    base = 2 - leg_first - leg_second
    chord = leg_first + leg_second + 2 * sine * base
    double_sin = 2 * sine * cosine
    double_cos = 2 * cosine * cosine - 1
    return {
        "S": (Interval(0), split * chord),
        "E": (Interval(0), (1 - split) * chord),
        "P190": ((2 * sine * leg_first + base) * (-cosine), (2 * sine * leg_first + base) * (-sine)),
        "P350": ((2 * sine * leg_second + base) * cosine, (2 * sine * leg_second + base) * (-sine)),
        "P290": (leg_first * double_sin, -(leg_first * double_cos)),
        "P250": (-(leg_second * double_sin), -(leg_second * double_cos)),
    }


def exact_margin(order, parameters, sine, cosine):
    """Smallest (c Y / 2)^2 - |partial|^2 over the five partial sums, Y = 2, bounded below exactly."""
    vectors = exact_vectors(parameters, sine, cosine)
    allowed = (cosine.low) ** 2
    across, upward = Interval(0), Interval(0)
    margins = []
    for label in order[:-1]:
        across = across + vectors[label][0]
        upward = upward + vectors[label][1]
        margins.append(allowed - across.magnitude() ** 2 - upward.magnitude() ** 2)
    return min(margins)


def rational_parameters(best):
    leg_first = Fraction(round(best[0] * WEIGHT_DENOMINATOR), WEIGHT_DENOMINATOR)
    leg_second = Fraction(round(best[1] * WEIGHT_DENOMINATOR), WEIGHT_DENOMINATOR)
    split = Fraction(round(best[2] * SPLIT_DENOMINATOR), SPLIT_DENOMINATOR)
    return leg_first, leg_second, split


SWAP_ENDS = (4, 1, 2, 3, 0, 5)
MIRROR = (4, 5, 3, 2, 0, 1)


def orbit(indices):
    """Images of an order (contact indices) under `Entry.orbit` (lean/BellmanForest/Chord/Symmetry.lean)."""
    images = set()
    for mirrored in (False, True):
        for swapped in (False, True):
            image = tuple(MIRROR[index] for index in indices) if mirrored else tuple(indices)
            image = tuple(SWAP_ENDS[index] for index in image) if swapped else image
            images.update((image, image[::-1]))
    return images


def far_support_between(order):
    """P250 or P290 strictly between the chord ends S and E: the orders the rotation argument needs."""
    ends = sorted((order.index("S"), order.index("E")))
    return any(ends[0] < order.index(label) < ends[1] for label in ("P250", "P290"))


def chord_admissible(order):
    """Admissible for `chord_bound`: {S, 190}, then {250, 290}, then {E, 350}, possibly reversed, ends swapped."""
    blocks = [set(order[:2]), set(order[2:4]), set(order[4:])]
    middle = {"P250", "P290"}
    patterns = [({"S", "P190"}, {"E", "P350"}), ({"E", "P190"}, {"S", "P350"})]
    return blocks[1] == middle and any(
        (blocks[0], blocks[2]) in ((first, last), (last, first)) for first, last in patterns
    )


LEAN_HEADER = """import BellmanForest.Chord.IntervalCheck

/-!
# Free-weight certificates

Generated by `scripts/gen_free_weight_certificates.py --lean`; do not edit.
One entry per orbit of `Entry.orbit` among the orders of the six
contacts{scope}
whose best partial-sum bound is below `1` (`{count}` orbits): the order
(`order position` is the contact met at that position, contacts numbered as
in `directions`), then the weights of the
rotations by 20°, 120°, 220° and the chord start's share. The kernel runs
`Entry.check` on every entry. `tightOrders` lists the `{tight}` orders whose
bound is exactly `1`, those of `chord_bound`.
-/

namespace BellmanForest.Chord

"""


def lean_fin_vector(order):
    return "![" + ", ".join(str(index) for index in order) + "]"


def write_lean(path, certified, tight, scope):
    entries = ",\n".join(
        f"  ⟨{lean_fin_vector(entry['order'])}, {entry['y20']}, {entry['y120']}, {entry['y220']}, "
        f"{entry['split']}⟩"
        for entry in certified
    )
    orders = ",\n".join(f"  {lean_fin_vector([LABELS.index(label) for label in order])}" for order in tight)
    with open(path, "w") as handle:
        handle.write(LEAN_HEADER.format(count=len(certified), tight=len(tight), scope=scope))
        handle.write(f"def freeWeightTable : List Entry := [\n{entries}]\n\n")
        handle.write("theorem freeWeightTable_checked : freeWeightTable.all Entry.check = true := by\n")
        handle.write("  decide +kernel\n\n")
        handle.write(f"def tightOrders : List (Fin 6 → Fin 6) := [\n{orders}]\n\n")
        handle.write("end BellmanForest.Chord\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--output", help="write the certificates as JSON")
    parser.add_argument("--lean", help="write the certificates as a Lean file")
    parser.add_argument("--all-orders", action="store_true",
                        help="all 720 orders, not only those with a far support between the chord ends")
    parser.add_argument("--limit", type=int, help="keep only the first certificates (Lean timing tests)")
    arguments = parser.parse_args()

    grid = grid_candidates()
    sine_low, sine_high = sine_bracket()
    cosine_low, cosine_high = cosine_bracket(sine_low, sine_high)
    sine, cosine = Interval(sine_low, sine_high), Interval(cosine_low, cosine_high)

    certified, tight, bad, failed = [], [], [], []
    for order in itertools.permutations(LABELS):
        if not (arguments.all_orders or far_support_between(order)):
            continue
        value, best = best_parameters(order, grid)
        if value > GOOD_BELOW + 1e-6:
            bad.append((value, order))
            continue
        if value > TIGHT_ABOVE:
            tight.append((value, order))
            continue
        indices = tuple(LABELS.index(label) for label in order)
        if indices != min(orbit(indices)):
            continue
        parameters = rational_parameters(best)
        margin = exact_margin(order, parameters, sine, cosine)
        if margin <= 0:
            failed.append((value, order))
            continue
        certified.append({
            "order": [LABELS.index(label) for label in order],
            "labels": list(order),
            "y20": str(parameters[0]),
            "y220": str(parameters[1]),
            "y120": str(2 - parameters[0] - parameters[1]),
            "split": str(parameters[2]),
            "float_bound": value,
            "exact_margin": float(margin),
        })

    tight_admissible = sum(chord_admissible(order) for _, order in tight)
    print(f"sin 10 in [{float(sine_low):.13f}, {float(sine_high):.13f}], cos 10 in [{float(cosine_low):.13f}, "
          f"{float(cosine_high):.13f}]")
    print(f"certified exactly: {len(certified)}; tight (value 1): {len(tight)}, of which admissible for "
          f"chord_bound: {tight_admissible}; bad: {len(bad)}; rounding failed: {len(failed)}")
    if certified:
        worst = max(certified, key=lambda entry: entry["float_bound"])
        print(f"largest bound among certified: {worst['float_bound']:.4f} {' '.join(worst['labels'])}, "
              f"y20 = {worst['y20']}, y120 = {worst['y120']}, y220 = {worst['y220']}, split = {worst['split']}")
        print(f"smallest exact margin (c^2 - |partial|^2): {min(entry['exact_margin'] for entry in certified):.5f}")
    if bad:
        print(f"smallest bound among bad orders: {min(bad)[0]:.4f}")
    if failed:
        print("rounding failed for: " + "; ".join(" ".join(order) for _, order in failed))
    if arguments.limit is not None:
        certified = certified[:arguments.limit]
    if arguments.lean:
        scope = "" if arguments.all_orders else " with a far support between the chord ends"
        write_lean(arguments.lean, certified, [order for _, order in tight], scope)
    if arguments.output:
        with open(arguments.output, "w") as handle:
            json.dump({
                "sine": [str(sine_low), str(sine_high)],
                "cosine": [str(cosine_low), str(cosine_high)],
                "labels": list(LABELS),
                "certificates": certified,
                "tight": [list(order) for _, order in tight],
            }, handle, indent=1)


if __name__ == "__main__":
    main()
