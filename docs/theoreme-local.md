# Théorème local autour du chemin de Gibbs

2026-12-06 · en cours · chemins à deux segments : esquisse de preuve ; chemins à plusieurs sommets : test numérique ;
courbes quelconques : ouvert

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

| rotation | position du triangle SCE dans la forêt | valeur de coin | côté le long d'un bord |
|---|---|---|---|
| 0° | SC sur la base | a | SC |
| 240° | CE sur la base | b | CE |
| 120° | ES sur la base | c | ES |
| 20° | S dans un coin de la base, C sur le grand côté d'en face, E sur le grand côté adjacent | a·cos(70° − Ŝ) / cos 10° | ES |
| 340° | C dans un coin, S en face, E sur le côté adjacent | a·cos(70° − Ĉ) / cos 10° | CE |
| 260° | C dans un coin, E en face, S sur le côté adjacent | b·cos(70° − Ĉ) / cos 10° | SC |
| 220° | E dans un coin, C en face, S sur le côté adjacent | b·cos(70° − Ê) / cos 10° | ES |
| 100° | S dans un coin, E en face, C sur le côté adjacent | c·cos(70° − Ŝ) / cos 10° | SC |
| 140° | E dans un coin, S en face, C sur le côté adjacent | c·cos(70° − Ê) / cos 10° | CE |

Raison, pour les positions « coin » : un segment de longueur a issu d'un coin de la base, à l'angle φ de la base,
tient dans la forêt agrandie du facteur a·cos(φ − 10°) / cos 10°. Le troisième sommet, posé sur le grand côté
adjacent (à 80° de la base), fixe φ = 80° − angle au coin.

Vérifié en flottant sur 200 triangles tirés à ±0,02 autour de Gibbs : écart maximal 10⁻¹⁵. Le domaine exact de
validité des formules n'est pas déterminé.

## Multiplicateurs au premier ordre

Sur l'espace des formes (6 coordonnées modulo déplacements, dimension 3), ∇(a + b) = Σ y_i ∇m_i avec y ≥ 0 :

- y = 1 sur 0° et 240° : c'est a ≥ 1 et b ≥ 1 ;
- sans aucune position « sur la base » : y = 2/3 sur 20° et 220°, y = 1/3 sur 260° et 340° ;
- sur les trois positions où la corde ES longe un bord : y = √3 / (√3 + tan 10°) ≈ 0,9076 sur 20° et 220°,
  y = 2 tan 10° / (√3 + tan 10°) ≈ 0,1848 sur 120°. Ces trois gradients sont indépendants : pour ce jeu, les
  multiplicateurs sont uniques.

Les multiplicateurs ne sont pas uniques : pour un chemin à deux segments, chacun de ces trois jeux de rotations
force la longueur 2 au premier ordre. Dès que les côtés peuvent se courber, les deux premiers tombent et seul le
troisième résiste au test numérique : voir « Côtés courbés ».

## Minimum pointu

Toute direction qui garde ≥ 1, au premier ordre, les 6 valeurs de coin des positions « coin » allonge le chemin
d'au moins 0,2558 par unité de déplacement (norme euclidienne des 6 coordonnées, modulo déplacements). Donc
L − 2 ≥ 0,2558·‖δ‖ − O(‖δ‖²) : minimum strict d'ordre 1, pas une cuvette. Même borne en ne gardant que les trois
valeurs de coin de la corde (20°, 120°, 220°).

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

Statut : esquisse faite à la main, à relire puis à formaliser en Lean. Elle ne vaut que pour deux segments droits :
elle s'appuie sur 260° et 340°, que des côtés bosselés relâchent.

## Côtés courbés

Dans chacune des 9 positions serrées, un côté du triangle SCE longe un bord de la forêt (dernière colonne du
tableau) : SC à 0°, 100° et 260° ; CE à 240°, 140° et 340° ; la corde ES à 120°, 20° et 220°.

Une bosse vers l'extérieur sur un côté du chemin dépasse ce bord : elle relâche les trois contraintes de ce côté,
et aucune autre. Bosse de 0,01 au milieu de SC : longueur +0,0002, valeurs de coin +0,0033 à 0°, 100° et 260°.
Bosse de 0,05 : +0,0050 et +0,0126. La corde ES ne fait pas partie du chemin : aucune bosse ne relâche 20°, 120°
ni 220°.

Conséquences :

- Le jeu de 4 rotations (20°, 220°, 260°, 340°) ne certifie que les chemins à deux segments. Contre-exemple : un V
  de côtés 1 et d'angle 58°, avec une bosse de 0,025 au milieu de chaque côté. Fermer le V garde 20° et 220° mais
  viole 260° et 340° (cos 12° / cos 10° ≈ 0,993) ; les deux bosses les remontent à 1,0025. Longueur 2,0025 : réduit,
  ce chemin sort autour des 4 rotations avec une longueur 1,9974. Il ne sort pas à toutes les rotations : sa corde
  vaut 0,970, et il lui faudrait une longueur 2,065.
- Les 6 positions « coin » ensemble tombent aussi : V de 59,8° avec deux bosses de 0,01, longueur 1,9998.
- Le jeu (0°, 240°) tombe de la même façon : chaque bosse relâche l'une de ses deux contraintes.
- Seules candidates pour un certificat valable au-delà de deux segments : 20°, 120° et 220°.

Correction : la première version de cette note affirmait qu'une bosse ne relâchait que les positions « sur la
base ». C'est faux, le test ci-dessous l'a montré.

## Test numérique sur des chemins à plusieurs sommets

`scripts/multi_vertex_test.py`. Rapport d'un chemin pour un jeu de rotations : sa longueur divisée par sa plus
petite valeur de coin sur ce jeu, soit la longueur de sa copie réduite jusqu'à sortir tout juste autour de ces
rotations. Un jeu ne peut certifier la conjecture locale que si aucun chemin proche de Gibbs n'a un rapport
inférieur à 2.

Les minima sur les fenêtres sont exacts : entre deux rotations où un appui change de sommet, λ est une sinusoïde
positive, donc concave ; son minimum est atteint à l'une de ces rotations ou au bord de la fenêtre.

Chemins à 10 sommets (2 par extrémité, 2 au coin, 2 par côté), chaque sommet déplacé d'au plus 0,05 ; 12 descentes
aléatoires de 3 000 essais par jeu :

| contraintes gardées | meilleur rapport trouvé |
|---|---|
| 20°, 120°, 220° (corde ES le long d'un bord) | 2,000025 |
| 20°, 220°, 260°, 340° | 1,997849 |
| les 6 positions « coin » | 1,999662 |
| toutes les rotations | 2,000020 |

Crochets (un sommet ajouté avant S à 0,01 ou 0,03, puis son miroir après E) : un crochet seul allonge toujours ;
deux crochets ne font pas mieux que prolonger les deux côtés, ce qui laisse le rapport à 2.

Limites : indication numérique, pas une preuve. 10 sommets, rayon 0,05, descente aléatoire grossière : elle
retrouve seule les deux contre-exemples (gains de 2·10⁻³ et 3·10⁻⁴), mais ne revient à 2 qu'à 2·10⁻⁵ près ; un
gain plus petit lui échapperait. Essai ponctuel hors script, 10 à 15 sommets, 20 descentes de 6 000 essais par
cas : rien sous 2 pour les trois rotations de la corde (meilleur rapport 2,00006).

## Ce qui manque

1. Preuve pour les trois rotations de la corde (20°, 120°, 220°), d'abord sur les chemins à deux segments, où les
   contraintes sont c ≥ 1, a·cos(70° − Ŝ) ≥ cos 10° et b·cos(70° − Ê) ≥ cos 10°.
2. Courbes quelconques proches de Gibbs : trois amas de points de contact près de S, C et E au lieu de trois
   sommets, et des côtés bosselés. À montrer : s'étaler dans un amas coûte plus de longueur que le gain sur les
   trois valeurs de coin de la corde. Outil pressenti : rotations d'égalité (appui atteint dans deux amas à la
   fois) et sommation par parties avec des sommes partielles de norme ≤ 1, comme dans les feuilles de l'arbre.
3. Rayon explicite du voisinage, puis énoncé Lean.
4. Zone lointaine : arbre de preuve restreint aux chemins hors du voisinage.

## Reproduire

- `python3 scripts/local_certificate.py` (numpy, flottant) : formes closes, multiplicateurs, croissance.
- `python3 scripts/multi_vertex_test.py` (numpy, flottant, environ 30 s) : bosses, contre-exemples, crochets,
  descentes.
