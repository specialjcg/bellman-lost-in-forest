"""Far zone, step 6: looking for a reduction in the number of hull corners, by contracting a hull edge.

Contracting the hull edge (deleted, kept) removes the normal between the two corners: the cone of `deleted` joins the
cone of `kept`, every contact `deleted` becomes `kept`, the edge disappears, the corner keeps the visit rank of `kept`.
It is a valid hull while the joined cone stays below 180 degrees. If every edge of a hull is bad (no good order of its
six contacts), the contraction keeps every edge bad as soon as each edge containing `deleted` stays bad after the
substitution: these edges form the window of the contraction. So a rule that always picks a contraction with

    window all bad  =>  images all bad

turns a hull with k corners and no good chord into one with k - 1 corners and no good chord, and the exact
enumeration up to 7 corners (far_zone_exact_types.py) would prove the conjecture for every k.

Rule tested: among the hull-adjacent pairs, take those whose visit ranks are closest, in either direction. With rank
gap 1 the substitution keeps the relative order of every window edge (only a tie between the two corners can
appear), the other gaps rely on the good orders. The rule holds for every type up to 6 corners and on stressed hulls
of 8 to 20 corners, but fails on 24 of 1 512 000 sampled pairs at 7 corners (--corners 7 --type-sample 600): some
contraction still works there, the choice rule is what is missing.

From the repository root:
  python3 scripts/far_zone_contraction.py --corners 4 5 6 --workers 4
  python3 scripts/far_zone_contraction.py --corners --stress-corners 8 12 16 --polygons 150 --workers 4
"""
import argparse
import collections
import dataclasses
import itertools
import math
import multiprocessing

import numpy as np

import far_zone_exact_types as exact
import far_zone_free_weights as free

STRESS_STEPS = 3000
TYPE_SEED = 7


@dataclasses.dataclass(frozen=True)
class Contraction:
    deleted: int
    kept: int
    window: tuple
    images: tuple


def contractions(normals, contacts):
    corner_count = len(normals)
    full_turn = exact.TURN_UNITS * corner_count
    widths = [(normals[corner] - normals[corner - 1]) % full_turn for corner in range(corner_count)]
    found = []
    for edge in range(corner_count):
        first, second = edge, (edge + 1) % corner_count
        if widths[first] + widths[second] >= full_turn // 2:
            continue
        for deleted, kept in ((first, second), (second, first)):
            window = tuple(index for index in range(corner_count) if index != edge and deleted in contacts[index])
            images = tuple(tuple(kept if corner == deleted else corner for corner in contacts[index]) for index in window)
            found.append(Contraction(deleted, kept, window, images))
    return found


def is_good(contact, rank):
    return exact.contacts_are_good(tuple(int(rank[corner]) for corner in contact))


def keeps_all_bad(contraction, rank, good_edges):
    if any(good_edges[index] for index in contraction.window):
        return True
    return not any(is_good(image, rank) for image in contraction.images)


def closest_rank_rule(candidates, rank, good_edges):
    # None when the hull has no valid contraction, else whether one of the closest-rank contractions keeps all bad.
    if not candidates:
        return None
    gaps = [abs(int(rank[candidate.deleted]) - int(rank[candidate.kept])) for candidate in candidates]
    closest = min(gaps)
    return any(keeps_all_bad(candidate, rank, good_edges) for candidate, gap in zip(candidates, gaps) if gap == closest)


def record(stats, candidates, rank, contacts):
    good_edges = [is_good(contact, rank) for contact in contacts]
    outcome = closest_rank_rule(candidates, rank, good_edges)
    stats["pairs"] += 1
    if outcome is None:
        stats["no valid contraction"] += 1
    elif not outcome:
        stats["closest-rank rule fails"] += 1
    stats["windows all bad"] += sum(not any(good_edges[index] for index in candidate.window) for candidate in candidates)


def check_type(task):
    normals, corner_count = task
    contacts = exact.edge_contacts(normals)
    candidates = contractions(normals, contacts)
    stats = collections.Counter()
    for visit in itertools.permutations(range(corner_count)):
        if visit[0] > visit[-1]:
            continue
        rank = np.empty(corner_count, dtype=int)
        rank[list(visit)] = np.arange(corner_count)
        record(stats, candidates, rank, contacts)
    return stats


def type_representatives(corner_count):
    found = {}
    for residues in itertools.permutations(range(1, corner_count)):
        for normals in exact.alcove_normals(corner_count, residues):
            found.setdefault(exact.canonical(exact.edge_contacts(normals)), normals)
    return list(found.values())


def random_alcove(corner_count, generator):
    # A random hull, moved to the representative point of its alcove (normals in units of 20 / corner_count degrees).
    while True:
        heading_units = np.concatenate([[0.0], np.sort(generator.uniform(0, exact.TURN_UNITS, corner_count - 1))])
        gaps = np.diff(np.concatenate([heading_units, [float(exact.TURN_UNITS)]]))
        if gaps.max() < exact.HALF_TURN_UNITS and gaps.min() > 0:
            break
    residues = np.argsort(np.argsort(heading_units[1:] % 1)) + 1
    return (0, *(int(corner_count * math.floor(value) + residue) for value, residue in zip(heading_units[1:], residues)))


def count_good(contacts, rank):
    return sum(is_good(contact, rank) for contact in contacts)


def stressed_pair(task):
    # Hill-climb the visiting order down to as few good edges as possible, then apply the rule there.
    corner_count, seed = task
    generator = np.random.default_rng(seed)
    normals = random_alcove(corner_count, generator)
    contacts = exact.edge_contacts(normals)
    rank = generator.permutation(corner_count)
    score = count_good(contacts, rank)
    for step in range(STRESS_STEPS):
        first, second = generator.choice(corner_count, 2, replace=False)
        trial = rank.copy()
        trial[first], trial[second] = trial[second], trial[first]
        value = count_good(contacts, trial)
        if value <= score:
            rank, score = trial, value
    stats = collections.Counter()
    stats[f"good edges left {score}"] += 1
    record(stats, contractions(normals, contacts), rank, contacts)
    return stats


def report(label, stats):
    print(f"{label}: " + ", ".join(f"{key} {value}" for key, value in sorted(stats.items())), flush=True)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--corners", type=int, nargs="*", default=(4, 5, 6))
    parser.add_argument("--stress-corners", type=int, nargs="*", default=())
    parser.add_argument("--polygons", type=int, default=150)
    parser.add_argument("--type-sample", type=int, default=0, help="check only this many random types (0: all)")
    parser.add_argument("--workers", type=int, default=1)
    arguments = parser.parse_args()
    good = free.good_orders()
    with multiprocessing.Pool(arguments.workers, initializer=free.set_good_orders, initargs=(good,)) as pool:
        for corner_count in arguments.corners:
            representatives = type_representatives(corner_count)
            if arguments.type_sample:
                np.random.default_rng(TYPE_SEED).shuffle(representatives)
                representatives = representatives[:arguments.type_sample]
            stats = collections.Counter()
            for part in pool.imap_unordered(check_type, [(normals, corner_count) for normals in representatives], chunksize=8):
                stats.update(part)
            report(f"{corner_count} corners, {len(representatives)} types, every visiting order", stats)
        for corner_count in arguments.stress_corners:
            stats = collections.Counter()
            tasks = [(corner_count, [corner_count, 99, index]) for index in range(arguments.polygons)]
            for part in pool.imap_unordered(stressed_pair, tasks):
                stats.update(part)
            report(f"{corner_count} corners, {arguments.polygons} stressed hulls", stats)


if __name__ == "__main__":
    main()
