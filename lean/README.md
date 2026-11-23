# BellmanForest (Lean 4 + Mathlib)

Énoncé formel du problème de la forêt de Bellman pour le triangle 80-80-20.

- `EscapeLength L` : un plan de longueur ≤ L sort toujours.
- `bellmanConstant` : la longueur du plus court.
- **Prouvé** (axiomes standard seulement) : le plan de Gibbs sort toujours,
  donc `bellmanConstant ≤ 2`. Cœur : aucun triangle équilatéral de côté 1 ne
  tient strictement dans la forêt (`no_unit_equilateral_inside`). C'est serré à
  exactement 80° : 10 arcs d'orientation, sur chacun une combinaison des
  contraintes, égalité exacte aux deux bouts (identités en cos 10°, sin 10°,
  √3, certificats générés par `scripts/gen_equilateral_certificates.py`).
- `sorry` restant : `gibbs_conjecture` — le problème ouvert.

```bash
lake exe cache get && lake build
```
