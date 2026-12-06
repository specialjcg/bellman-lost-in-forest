# Théorème local autour du chemin de Gibbs

2026-12-06 · en cours · chemins à deux segments : esquisse de preuve ; courbes quelconques : ouvert

But : montrer qu'aucun chemin proche du chemin de Gibbs et plus court que 2 ne sort de la forêt à toutes les
rotations. C'est la moitié « locale » de `gibbs_conjecture` ; l'autre moitié, les chemins loin de Gibbs, relèverait
de l'arbre de preuve. Pourquoi une grille finie de rotations ne suffit pas : voir « Plafond d'une grille » dans le
[README](../README.md).

## Cadre

- Forêt : base 1, angles 80°-80°-20°.
- Chemin S → C → E, deux segments. a = |SC|, b = |CE|, c = |ES| ; Ŝ, Ĉ, Ê sont les angles du triangle SCE.
  Gibbs : a = b = c = 1, angles de 60°.
- Échelle λ(θ) = `Σ_e ℓ_e h(R₋θ n_e) / (2·aire)` : le chemin sort à la rotation θ ⇔ λ(θ) ≥ 1.
- Valeur de coin m_i : minimum de λ sur une fenêtre autour de la i-ème rotation serrée de Gibbs. Sortir à toutes
  les rotations de la fenêtre ⇔ m_i ≥ 1. La rotation du minimum bouge avec le chemin : c'est ce qu'une grille
  fixe ne voit pas.

## Formes closes des 9 valeurs de coin

| rotation | position du triangle SCE dans la forêt | valeur de coin |
|---|---|---|
| 0° | SC sur la base | a |
| 240° | CE sur la base | b |
| 120° | ES sur la base | c |
| 20° | S dans un coin de la base, C sur le grand côté d'en face, E sur le grand côté adjacent | a·cos(70° − Ŝ) / cos 10° |
| 340° | C dans un coin, S en face, E sur le côté adjacent | a·cos(70° − Ĉ) / cos 10° |
| 260° | C dans un coin, E en face, S sur le côté adjacent | b·cos(70° − Ĉ) / cos 10° |
| 220° | E dans un coin, C en face, S sur le côté adjacent | b·cos(70° − Ê) / cos 10° |
| 100° | S dans un coin, E en face, C sur le côté adjacent | c·cos(70° − Ŝ) / cos 10° |
| 140° | E dans un coin, S en face, C sur le côté adjacent | c·cos(70° − Ê) / cos 10° |

Raison, pour les positions « coin » : un segment de longueur a issu d'un coin de la base, à l'angle φ de la base,
tient dans la forêt agrandie du facteur a·cos(φ − 10°) / cos 10°. Le troisième sommet, posé sur le grand côté
adjacent (à 80° de la base), fixe φ = 80° − angle au coin.

Vérifié en flottant sur 200 triangles tirés à ±0,02 autour de Gibbs : écart maximal 10⁻¹⁵. Le domaine exact de
validité des formules n'est pas déterminé.

## Multiplicateurs au premier ordre

Sur l'espace des formes (6 coordonnées modulo déplacements, dimension 3), ∇(a + b) = Σ y_i ∇m_i avec y ≥ 0 :

- y = 1 sur 0° et 240° : c'est a ≥ 1 et b ≥ 1 ;
- sans aucune position « sur la base » : y = 2/3 sur 20° et 220°, y = 1/3 sur 260° et 340°.

Les multiplicateurs ne sont pas uniques. Le README en annonçait sur les 9 rotations serrées : 4 suffisent.

## Minimum pointu

Toute direction qui garde ≥ 1, au premier ordre, les 6 valeurs de coin des positions « coin » allonge le chemin
d'au moins 0,2558 par unité de déplacement (norme euclidienne des 6 coordonnées, modulo déplacements). Donc
L − 2 ≥ 0,2558·‖δ‖ − O(‖δ‖²) : minimum strict d'ordre 1, pas une cuvette.

## Chemins à deux segments : esquisse de preuve

Hypothèses : angles du triangle SCE inférieurs à 70°, formes closes valides, m ≥ 1 aux rotations 20°, 340°, 260°
et 220°.

Notations : x = Ŝ − 60°, y = Ĉ − 60°, z = Ê − 60°, donc x + y + z = 0 ; f(t) = cos 10° / cos(10° − t).
f est convexe, décroissante pour t < 10°, et f(0) = 1. Les quatre contraintes s'écrivent

    a ≥ f(x),  a ≥ f(y),  b ≥ f(y),  b ≥ f(z).

- y ≤ 0 : a ≥ f(y) ≥ 1 et b ≥ f(y) ≥ 1.
- y > 0, x ≤ 0 et z ≤ 0 : a ≥ f(x) ≥ 1 et b ≥ f(z) ≥ 1.
- y > 0 et x > 0, donc z = −s avec s = x + y : a ≥ f(min(x, y)) ≥ f(s/2) et b ≥ f(−s). Par Jensen,
  (2/3)·f(s/2) + (1/3)·f(−s) ≥ f(0) = 1, d'où f(s/2) + f(−s) ≥ 3/2 + f(−s)/2 ≥ 2.
- y > 0 et z > 0 : symétrique.

Donc a + b ≥ 2, avec égalité seulement pour Gibbs. Les poids 2/3 et 1/3 de Jensen sont les multiplicateurs.

Statut : esquisse faite à la main, à relire puis à formaliser en Lean.

## Côtés courbés

Aux quatre rotations utiles, les contacts sont les trois sommets. Une petite bosse vers l'extérieur sur un côté
n'atteint aucune des trois droites d'appui : elle n'assouplit que les positions « sur la base », de poids nul, et
coûte de la longueur. Argument géométrique, pas encore vérifié numériquement.

## Ce qui manque

1. Courbes quelconques proches de Gibbs : trois amas de points de contact près de S, C et E au lieu de trois
   sommets. À montrer : s'étaler dans un amas coûte plus de longueur que le gain sur les valeurs de coin. Outil
   pressenti : rotations d'égalité (appui atteint dans deux amas à la fois) et sommation par parties avec des
   sommes partielles de norme ≤ 1, comme dans les feuilles de l'arbre.
2. Avant la preuve, un test numérique : chemins à plusieurs sommets par coin et côtés bosselés.
3. Rayon explicite du voisinage, puis énoncé Lean.
4. Zone lointaine : arbre de preuve restreint aux chemins hors du voisinage.

## Reproduire

`python3 scripts/local_certificate.py` (numpy, flottant) : formes closes, multiplicateurs, croissance.
