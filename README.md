# Bellman — perdu en forêt (1955)

[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.25033906.svg)](https://doi.org/10.5281/zenodo.25033906)

Randonneur perdu dans une forêt de forme et dimensions connues, sans connaître position ni orientation :
trouver le chemin le plus court garantissant la sortie (pire cas).

État de l'art détaillé : [docs/etat-de-l-art.md](docs/etat-de-l-art.md).
Liens : [[moser-worm]] (problème dual).

## Cible : triangle isocèle 80-80-20 (base = 1)

- Conjecture de Gibbs : deux segments unité à 60° (deux côtés d'un triangle équilatéral), **L = 2**. Prouvée en Lean
  (`bellmanConstant_eq_two`, `lean/BellmanForest/Gibbs.lean`), axiomes standard seulement ; pas de relecture par un
  mathématicien.
- Objectif : borne inférieure certifiée L_m → 2 (ou chemin < 2).

## Résultats

Prouvés en Lean 4 + Mathlib, axiomes standard seulement (détail : [lean/README.md](lean/README.md)) :

| Énoncé | Moyen |
|---|---|
| `bellmanConstant ≤ 2` | le chemin de Gibbs sort toujours (aucun triangle équilatéral unité ne tient dans la forêt) |
| `1969/1000 = 1,969 ≤ bellmanConstant` | arbre de preuve sur les 18 multiples de 20° (`grid20_bound`), à 0,0007 de 2 cos 10° |
| `79/40 = 1,975 ≤ bellmanConstant` | arbre de preuve sur les 36 multiples de 10° (`grid10_bound`) ; fichiers Lean hors dépôt (2,6 Go), régénérables |

Bornes antérieures (1,882 sur 30°, 1,783 sur 40°, 8/5, 3/2, 63/50, …) : impliquées par `grid20_bound`,
leurs arbres restent dans l'historique git. `grid20_bound` reste dans le dépôt : `grid10_bound` est trop lourd
pour git (5 734 fichiers) et pour le build courant.

Prouvé aussi, axiomes standard seulement : `chord_bound` (`lean/BellmanForest/Chord/`). Un chemin qui sort et
rencontre les six contacts d'une de ses cordes dans un ordre admissible a une longueur ≥ 2. Pas d'arbre : formule
à cinq appuis et sommation par parties. Corollaire prouvé : un chemin à deux segments qui sort a une longueur ≥ 2
(`two_segment_bound`). Corde à poids libres (`good_chord_bound`) : les poids des trois rotations et le partage de
la corde libres, les 360 ordres où l'appui à 250° ou 290° tombe entre les bouts de la corde forcent la longueur 2
(328 par certificats rationnels : 42 vérifiés par le noyau, `scripts/gen_free_weight_certificates.py`, les autres
images par trois symétries, échange des bouts, miroir, renversement, `Chord/Symmetry.lean` ; 32 par `chord_bound`). 72 autres ordres ont aussi des poids (432 bons sur 720, option `--all-orders`), inutiles à la preuve.

Prouvé : `bellmanConstant_eq_two : bellmanConstant = 2` (`lean/BellmanForest/Gibbs.lean`). Argument de rotation de
`docs/zone-lointaine.md`, mené directement sur les temps d'appui du chemin continu, sans polygone ni position
générale : une direction a deux temps d'appui encadrant un temps d'appui à ±160° (fermés en l'angle, connexité de ℝ,
neuf pas de 160° font quatre tours) ; ce sont les deux bouts d'une corde et son appui à 250° ou 290°, donc un bon
ordre (lemme 1, vérifié par le noyau sur les 720 ordres), et `good_chord_bound` conclut. L'ancien énoncé
ouvert `gibbs_conjecture` est retiré de `Basic.lean`.

Bornes exactes des grilles de rotations (flottant) : 40° → 1,78332, 30° → 1,88205, 20° → 1,96962 = 2 cos 10°,
10° → entre 1,97595 (atteint) et 1,97714 (plafond).

Plafond d'une grille de pas g (g divise 20°) : `2 cos 10° / cos(10° − g/2)`, soit 20° → 1,96962, 10° → 1,97714,
5° → 1,98661, 2° → 1,99417, 1° → 1,99700 (`python3 scripts/grid_ceiling.py`, flottant). Témoin : le chemin de
Gibbs réduit du facteur `cos 10° / cos(10° − g/2)` et tourné de g/2 sort encore à toutes les rotations de la
grille. Entre ses rotations serrées 0° et 20°, son rapport `Σ_e ℓ_e h(R₋θ n_e) / (2·aire)` vaut
`cos(θ − 10°) / cos 10°`, au plus 1,0154 : une copie à peine réduite passe entre les rotations testées.

- Aucune famille finie de rotations n'atteint 2 : tourner le chemin de Gibbs pour qu'aucune rotation de la famille
  ne tombe sur ses 9 rotations serrées, puis le réduire.
- Écart à 2 linéaire en g (≈ g · tan 10°) : hors de portée de l'arbre de preuve.
- Raffiner autour des 9 rotations serrées ne change rien tant que l'orientation du chemin reste libre.
- `grid10_bound` est à 0,0021 du plafond de sa grille : inutile de pousser la grille 10°.
- La conjecture demandera un argument local autour du chemin de Gibbs, avec la rotation traitée en continu.

Analyse locale (numérique, `gibbs-local`) : le chemin de Gibbs est critique au premier ordre, avec des
multiplicateurs sur ses 9 rotations serrées (0°, 20°, 100°, 120°, 140°, 220°, 240°, 260°, 340°). Aucune
perturbation échantillonnée ne le raccourcit, et 2 400 descentes à région de confiance parties de perturbations
jusqu'à 0,1, avec 1 à 4 morceaux par côté, reviennent toutes à 2 à 10⁻¹² près. Côtés droits : retour sur une
rotation de Gibbs ou de son miroir. Côtés courbés : croissance quadratique. Minimum local strict à rotation près :
preuve à la main plus bas, pas en Lean.

Chemins à deux segments ([docs/theoreme-local.md](docs/theoreme-local.md), `scripts/local_certificate.py`) : les 9
valeurs de coin ont une forme close ; 4 rotations (20°, 220°, 260°, 340°, poids 2/3, 2/3, 1/3, 1/3) forcent la
longueur 2, sans les positions « sur la base » ; minimum pointu (croissance ≥ 0,2558). Esquisse de preuve par
Jensen. Les 3 rotations où la corde longe un bord (20°, 120°, 220°) suffisent aussi, pour tout chemin à deux
segments et sans voisinage : leurs multiplicateurs changent les trois formes closes en
a·cos(Ŝ − 60°) + b·cos(Ê − 60°), d'où longueur ≥ Σ y_i λ_i, donc ≥ 2 pour un chemin qui sort (preuve à la main,
contrôlée sur une grille de 1° ; prouvé en Lean, `two_segment_bound`).

Chemins à plusieurs sommets (`scripts/multi_vertex_test.py`, numérique) : une bosse sur un côté du chemin relâche
les 3 rotations où ce côté longe un bord de la forêt. Les 4 rotations ci-dessus ne certifient donc que les chemins
à deux segments : un V de 58° avec une bosse de 0,025 sur chaque côté sort autour d'elles avec une longueur 1,9974.
Seules résistent au test les 3 rotations où la corde joignant les deux bouts du chemin longe un bord (20°, 120°,
220°, poids 0,9076, 0,1848, 0,9076) : aucun chemin à 10 sommets trouvé sous 2.

Courbes proches de Gibbs ([docs/theoreme-local.md](docs/theoreme-local.md)) : ces 3 rotations, prises sur la corde
de la courbe, ne font intervenir que 5 valeurs d'appui, et une sommation par parties donne longueur ≥ Σ y_i λ_i
dès que la courbe rencontre ses contacts dans l'ordre S, C, E, donc longueur ≥ 2 si elle sort. Cet ordre est forcé
à distance de Fréchet ≤ 0,05 d'un chemin de Gibbs : c'est la moitié locale de la conjecture, prouvée à la main,
contrôlée par descentes. Le théorème de la corde (`chord_bound`) et l'ordre forcé (`gibbs_neighbourhood_bound`, rayon ≤ 1/20 pour un
paramétrage commun donné) sont prouvés en Lean. Seconde lecture faite, aucune erreur trouvée ; pas de relecture par un
mathématicien. La zone lointaine est traitée par l'argument de rotation (ci-dessus).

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
- `scripts/grid_ceiling.py` : plafond d'une grille de rotations, vérifié contre sa forme close.
- `scripts/local_certificate.py` : analyse locale des chemins à deux segments (formes closes, multiplicateurs,
  trois rotations de la corde).
- `scripts/multi_vertex_test.py` : test des certificats locaux sur des chemins à plusieurs sommets (certificat de
  la corde, bosses, crochets, descentes).

```bash
cargo run --release -p bellman-cli -- atom-bound --bitonic --symmetric --atoms-step 20
cargo run --release -p bellman-cli -- rotation-bound --exact --bitonic --atoms-step 20 --target 1.969 --out t.json
cargo run --release -p bellman-cli -- rotation-bound --exact --bitonic --atoms-step 10 --target 1.975 \
  --node-budget 30000000 --out grid10.json
cargo run --release -p bellman-cli -- gibbs-local --pieces 3 --descents 200
```
