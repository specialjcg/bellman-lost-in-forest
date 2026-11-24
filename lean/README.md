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
- **Prouvé** : bornes inférieures `4/5 ≤ bellmanConstant` (`tree080_bound`) et
  `1 ≤ bellmanConstant` (`tree100_bound`), par des arbres de preuve vérifiés
  dans le noyau (`decide +kernel`, axiomes standard seulement).
  `11/10 ≤ bellmanConstant` (`Trees/Tree110.lean`) se vérifie à part, hors du
  build par défaut : ~6 min et ~18 Go de RAM.
  `63/50 ≤ bellmanConstant` (`tree126_bound`, `Trees/Tree126/`) se vérifie
  aussi à part, découpé en 52 fichiers de ≤ 5 000 nœuds : ≤ 8 Go par fichier.
  - `Certificate.lean` : des multiplicateurs λ ≥ 0 dont les sommes de suffixes
    restent dans le disque unité prouvent qu'atteindre des demi-plans dans
    l'ordre coûte au moins Σ λ·c (une récurrence de quelques lignes). Tout est
    entier : le noyau calcule environ 6 fois plus vite sur ℤ que sur ℚ.
  - `ProofTree.lean` : forêt rétrécie à une hauteur rationnelle h' ≤ tan 80°/2,
    poses rationnelles (directions pythagoriciennes), demi-plans de sortie
    stockés en entiers et comparés une seule fois aux demi-plans exacts. Un
    nœud fermé porte un certificat ; un nœud ouvert branche sur une pose et
    porte un enfant par insertion de cette pose (position × bord). La
    vérification visite chaque nœud une fois. Un gros arbre se découpe :
    le haut marque des sous-arbres `cut`, chacun prouvé à part (`Tree.Sound`)
    puis supposé par le haut (`Tree.sound_of_checkNode`).
  - `Trees/` : générés par
    `bellman-cli certificate --target X --out t.json` puis
    `python3 scripts/gen_proof_tree.py t.json treeXXX > BellmanForest/Trees/TreeXXX.lean`,
    ou découpé : `... t.json tree126 --split 5000 BellmanForest/Trees/Tree126`
    puis `lake build BellmanForest.Trees.Tree126.Bound` (lake lance un fichier
    par cœur : sur 32 Go, construire les parties deux par deux).

| Borne | Nœuds | Recherche (Rust) | Vérification (Lean) |
|---|---|---|---|
| 0,8 | 130 | 0,6 s | 9 s |
| 0,9 | 274 | 0,8 s | 10 s |
| 1,0 | 5 761 | 9 s | 70 s |
| 1,1 | 22 282 | 38 s | 335 s (découpé : 180 s, 6 Go/fichier) |
| 1,26 | 202 789 | 258 s | découpé : 32 min (2 parties en parallèle), ≤ 7,5 Go/fichier |

- `sorry` restant : `gibbs_conjecture` — le problème ouvert.

```bash
lake exe cache get && lake build
```
