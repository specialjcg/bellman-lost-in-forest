# Bellman — perdu en forêt (1955)

Randonneur perdu dans une forêt de forme et dimensions connues, sans connaître position ni orientation :
trouver le chemin le plus court garantissant la sortie (pire cas).

État de l'art détaillé : [docs/etat-de-l-art.md](docs/etat-de-l-art.md).
Liens : [[moser-worm]] (problème dual).

## Cible : triangle isocèle 80-80-20 (base = 1)

- Conjecture de Gibbs : deux segments unité à 60° (deux côtés d'un triangle équilatéral), **L = 2**. Non prouvée.
- Objectif : borne inférieure certifiée L_m → 2 (ou chemin < 2).

## Méthode

1. Ensemble fini de placements (rotation × point de départ) → tout chemin de sortie doit quitter chaque placement.
2. Sortir d'un placement = atteindre un des 3 demi-plans extérieurs. Ordre de visite + choix d'arête fixés → problème convexe.
3. Branch & bound sur ordre × arête → borne inférieure (TSP avec voisinages, Deng 2024, arXiv 2606.13987).
4. Borne supérieure : recherche de chemin paramétré (polyligne puis arcs).

## Structure

- `crates/bellman-core` : géométrie pure, chemins, test de sortie par placement.
- `crates/bellman-cli` : `check` — teste un chemin sur une grille de placements (rayon).

```bash
cargo run --release -p bellman-cli -- check
cargo run --release -p bellman-cli -- check --waypoints "1.9,0" --positions 60 --angles 720
```
