# Bellman — perdu en forêt (1955)

Randonneur perdu dans une forêt de forme et dimensions connues, sans connaître position ni orientation :
trouver le chemin le plus court garantissant la sortie (pire cas).

État de l'art détaillé : [docs/etat-de-l-art.md](docs/etat-de-l-art.md).
Liens : [[moser-worm]] (problème dual).

## Cible : triangle isocèle 80-80-20 (base = 1)

- Conjecture de Gibbs : deux segments unité à 60° (deux côtés d'un triangle équilatéral), **L = 2**. Non prouvée.
- Objectif : borne inférieure certifiée L_m → 2 (ou chemin < 2).

## Résultats

Prouvés en Lean 4 + Mathlib, axiomes standard seulement (détail : [lean/README.md](lean/README.md)) :

| Énoncé | Moyen |
|---|---|
| `bellmanConstant ≤ 2` | le chemin de Gibbs sort toujours (aucun triangle équilatéral unité ne tient dans la forêt) |
| `1969/1000 = 1,969 ≤ bellmanConstant` | arbre de preuve sur les 18 multiples de 20° (`grid20_bound`), à 0,0007 de 2 cos 10° |
| `941/500 = 1,882 ≤ bellmanConstant` | arbre de preuve sur les 12 multiples de 30° (`grid30_bound`) |
| `1783/1000 ≤ bellmanConstant` | grille de 40° (`grid40_bound`) |
| `8/5`, `3/2`, `63/50`, … | arbres antérieurs |

Ouvert : `gibbs_conjecture : bellmanConstant = 2`.

Bornes exactes des grilles de rotations (flottant) : 40° → 1,78332, 30° → 1,88205, 20° → 1,96962 = 2 cos 10°,
10° → ≥ 1,97595. Une famille finie de rotations ne semble pas pouvoir atteindre 2 : la conjecture demandera un
argument local autour du chemin de Gibbs.

Analyse locale (numérique, `gibbs-local`) : le chemin de Gibbs est critique au premier ordre, avec des
multiplicateurs sur ses 9 rotations serrées (0°, 20°, 100°, 120°, 140°, 220°, 240°, 260°, 340°). Aucune
perturbation échantillonnée ne le raccourcit, et 2 400 descentes à région de confiance parties de perturbations
jusqu'à 0,1, avec 1 à 4 morceaux par côté, reviennent toutes à 2 à 10⁻¹² près. Côtés droits : retour sur une
rotation de Gibbs ou de son miroir. Côtés courbés : croissance quadratique. Minimum local strict à rotation près,
non prouvé.

## Méthode

1. Rotation θ fixée : sortir de toutes les translations ⇔ `Σ_e ℓ_e h(R₋θ n_e) ≥ 2·aire`
   (fonction d'appui du chemin) ; trois points de contact par rotation, les translations disparaissent.
2. Famille finie de rotations (relaxation) ; ordre de visite des contacts fixé → multiplicateurs dont les sommes
   de suffixes restent dans un disque : borne inférieure sur la longueur.
3. Branch & bound sur les ordres, restreints aux ordres en deque (lemme A.2, prouvé) ; certificat rationnel
   (rotations pythagoriciennes, forêt légèrement réduite) puis vérification par le noyau Lean.

## Structure

- `crates/bellman-core` : géométrie, pire cas exact d'un chemin, recherche de bornes et certificats exacts,
  analyse locale.
- `crates/bellman-cli` : commandes ci-dessous.
- `lean/` : énoncé formel, arbres de preuve générés (`scripts/gen_rotation_tree.py`).

```bash
cargo run --release -p bellman-cli -- atom-bound --bitonic --symmetric --atoms-step 20
cargo run --release -p bellman-cli -- rotation-bound --exact --bitonic --atoms-step 30 --target 1.882 --out t.json
cargo run --release -p bellman-cli -- gibbs-local --pieces 3 --descents 200
```
