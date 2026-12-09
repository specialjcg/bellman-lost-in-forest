"""Far zone, step 5: exact enumeration of the combinatorial types of hulls with k corners.

Hull with k edges, outward normals nu_0 = 0 < nu_1 < ... < nu_{k-1} < 360 degrees, every exterior angle (gap
between consecutive normals, cyclically) below 180 degrees: these are exactly the normal sequences of convex
k-gons. Corner j sits between edges j - 1 and j, its normal cone is [nu_{j-1}, nu_j]; edge i joins corners i and
i + 1. The contacts of edge i are its two corners (chord ends) and the corners whose cones contain
nu_i + 100, + 160, + 200, + 260 degrees (P190, P250, P290, P350 in the chord frame). So whether a visiting order
of the corners has a good chord only depends on where these shifted normals fall among the normals.

Every hyperplane where that changes reads nu_j - nu_i = constant multiple of 20 degrees. In units of 20 degrees
they belong to the arrangement nu_j - nu_i in Z, whose open cells (alcoves) are fixed by the integer parts of the
nu_j and the order of their fractional parts. One point per alcove: nu_j in (1/k) Z with fractional parts
1/k, ..., (k-1)/k in some order. On a cell boundary a support is tied between two corners and the choices of
contacts contain those of each neighbouring cell, so a boundary point has a good chord as soon as one neighbouring
alcove has; checking every alcove covers every hull. At these points no shifted normal equals a normal: contacts are
unique and all arithmetic is in integers.

Goodness of an order of six contacts comes from far_zone_free_weights.good_orders (floating point, but the margin
is wide: good orders have M* <= 1 exactly or <= 0.9639, bad ones M* >= 1.0077).

From the repository root:
  python3 scripts/far_zone_exact_types.py --corners 3 4 5
  python3 scripts/far_zone_exact_types.py --corners 6 --workers 6
"""
import argparse
import functools
import itertools
import math
import multiprocessing

import numpy as np

import far_zone_free_weights as free
import far_zone_search as search

TURN_UNITS = 18
SHIFTS_UNITS = (5, 8, 10, 13)
HALF_TURN_UNITS = 9
VALIDATION_POLYGONS = 300
VALIDATION_VISITS = 40


def alcove_normals(corner_count, residues):
    # Integer normals in units of 20 / corner_count degrees: nu_j = corner_count * floor_j + residue_j.
    full_turn, half_turn = TURN_UNITS * corner_count, HALF_TURN_UNITS * corner_count
    for floors in itertools.combinations_with_replacement(range(TURN_UNITS), corner_count - 1):
        normals = [0] + [corner_count * floor + residue for floor, residue in zip(floors, residues)]
        gaps = [after - before for before, after in zip(normals, normals[1:] + [full_turn])]
        if min(gaps) > 0 and max(gaps) < half_turn:
            yield tuple(normals)


def types_for_residues(task):
    corner_count, residues = task
    alcoves, types = 0, set()
    for normals in alcove_normals(corner_count, residues):
        alcoves += 1
        types.add(canonical(edge_contacts(normals)))
    return alcoves, types


def edge_contacts(normals):
    corner_count = len(normals)
    full_turn = TURN_UNITS * corner_count
    sorted_normals = np.array(normals)
    contacts = []
    for edge, normal in enumerate(normals):
        supports = []
        for shift in SHIFTS_UNITS:
            heading = (normal + shift * corner_count) % full_turn
            supports.append(int(np.searchsorted(sorted_normals, heading)) % corner_count)
        contacts.append((edge, (edge + 1) % corner_count, *supports))
    return tuple(contacts)


def canonical(contacts):
    # Same type up to relabelling the corners cyclically: rotate so that the tuple is smallest.
    corner_count = len(contacts)
    rotations = []
    for offset in range(corner_count):
        rotated = [tuple((corner - offset) % corner_count for corner in contacts[(edge + offset) % corner_count]) for edge in range(corner_count)]
        rotations.append(tuple(rotated))
    return min(rotations)


@functools.cache
def contacts_are_good(ranked_contacts):
    # ranked_contacts: visit rank of (end, other end, P190, P250, P290, P350); both chord labels range over both ends.
    orders = free.good_orders()
    first_end, second_end, *supports = ranked_contacts
    for chord_start in (first_end, second_end):
        for chord_end in (first_end, second_end):
            if any(order in orders for order in free.vertex_orders((chord_start, chord_end, *supports))):
                return True
    return False


def type_failures(contacts):
    corner_count = len(contacts)
    failures = 0
    for visit in itertools.permutations(range(corner_count)):
        if visit[0] > visit[-1]:
            continue
        rank = [0] * corner_count
        for position, corner in enumerate(visit):
            rank[corner] = position
        if not any(contacts_are_good(tuple(rank[corner] for corner in edge)) for edge in contacts):
            failures += 1
    return failures


def check_against_floating(generator):
    # The combinatorial test must agree with far_zone_badness on realised polygons.
    import far_zone_badness
    import far_zone_hull_orders

    agreed = 0
    for sample in range(VALIDATION_POLYGONS):
        corner_count = int(generator.integers(3, 9))
        polygon = far_zone_hull_orders.convex_polygon(corner_count, generator)
        if len(search.hull_chord_axes(polygon)) != corner_count:
            continue
        center = polygon.mean(axis=0)
        polygon = polygon[np.argsort(np.arctan2(*(polygon - center).T[::-1]))]
        edges = np.roll(polygon, -1, axis=0) - polygon
        headings = np.degrees(np.arctan2(edges[:, 1], edges[:, 0])) - 90.0
        start = int(np.argmin(headings % 360))
        polygon, headings = np.roll(polygon, -start, axis=0), np.roll(headings, -start)
        units = (headings - headings[0]) % 360 * corner_count / 20.0
        contacts = edge_contacts([float(value) for value in units])
        for visit_sample in range(VALIDATION_VISITS):
            visit = generator.permutation(corner_count)
            rank = np.empty(corner_count, dtype=int)
            rank[visit] = np.arange(corner_count)
            combinatorial = any(contacts_are_good(tuple(int(rank[corner]) for corner in edge)) for edge in contacts)
            floating = far_zone_badness.badness(polygon[visit]) <= far_zone_badness.GOOD_NORM
            assert combinatorial == floating, (polygon.tolist(), visit.tolist())
            agreed += 1
    print(f"combinatorial test agrees with far_zone_badness on {agreed} realised (polygon, visiting order) pairs")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--corners", type=int, nargs="+", default=(3, 4, 5))
    parser.add_argument("--workers", type=int, default=1)
    parser.add_argument("--skip-validation", action="store_true")
    arguments = parser.parse_args()
    good = free.good_orders()
    if not arguments.skip_validation:
        check_against_floating(np.random.default_rng(search.RANDOM_SEED))
    for corner_count in arguments.corners:
        alcoves, types = 0, set()
        with multiprocessing.Pool(arguments.workers, initializer=free.set_good_orders, initargs=(good,)) as pool:
            tasks = [(corner_count, residues) for residues in itertools.permutations(range(1, corner_count))]
            for part_alcoves, part_types in pool.imap_unordered(types_for_residues, tasks):
                alcoves, types = alcoves + part_alcoves, types | part_types
            failures = list(pool.imap(type_failures, sorted(types), chunksize=16))
        failing = [contacts for contacts, count in zip(sorted(types), failures) if count]
        visits = math.factorial(corner_count) // 2
        print(f"{corner_count} corners: {alcoves} alcoves, {len(types)} contact types up to rotation,"
              f" {len(types) * visits} (type, visiting order) pairs, {sum(failures)} without good chord")
        for contacts in failing[:3]:
            print(f"  failing type {contacts}")


if __name__ == "__main__":
    main()
