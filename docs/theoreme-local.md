# Théorème local autour du chemin de Gibbs

2026-12-06 · en cours · chemins à deux segments : preuve à la main pour les trois rotations de la corde, contrôlée
numériquement, à relire ; chemins à plusieurs sommets : test numérique et piste ; courbes quelconques : ouvert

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
validité n'est déterminé que pour les trois positions de la corde (20°, 120°, 220°) : voir « Trois rotations de la
corde ».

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

## Trois rotations de la corde : esquisse de preuve

Rotations de la corde d'un chemin S → C → E : les trois rotations qui posent la corde ES le long d'un bord de la
forêt, le triangle SCE du côté de la forêt. Pour Gibbs : 120° (base), 20° et 220° (grands côtés). Elles suivent le
chemin : ni fenêtre, ni minimum à chercher.

- λ₂₀, λ₁₂₀, λ₂₂₀ : échelles du chemin à ces trois rotations.
- m₂₀ = a·cos(70° − Ŝ) / cos 10°, m₁₂₀ = c, m₂₂₀ = b·cos(70° − Ê) / cos 10° : les trois formes closes.
- y₂₀ = y₂₂₀ = √3 / (√3 + tan 10°), y₁₂₀ = 2 tan 10° / (√3 + tan 10°) : multiplicateurs de la corde, positifs, de
  somme 2.

### Lemme : les trois inégalités forcent la longueur 2

Pour tout triangle SCE, avec H la hauteur de C sur la corde :

    y₂₀·m₂₀ + y₁₂₀·m₁₂₀ + y₂₂₀·m₂₂₀ = a·cos(Ŝ − 60°) + b·cos(Ê − 60°) = c/2 + √3·H.

Donc c ≥ 1, a·cos(70° − Ŝ) ≥ cos 10° et b·cos(70° − Ê) ≥ cos 10°, c'est-à-dire m_i ≥ 1, entraînent

    a + b ≥ a·cos(Ŝ − 60°) + b·cos(Ê − 60°) = Σ y_i m_i ≥ Σ y_i = 2.

Égalité : Ŝ = Ê = 60° et m_i = 1 pour les trois, c'est Gibbs. Aucune hypothèse sur les angles.

Preuve de l'identité, avec x = Ŝ − 60°, z = Ê − 60° et t = tan 10° :

- m₂₀ = a·cos(10° − x) / cos 10° = a·(cos x + t·sin x), et de même m₂₂₀ = b·(cos z + t·sin z) ;
- c = a·cos Ŝ + b·cos Ê (projection du chemin sur la corde) = a·(cos x − √3·sin x)/2 + b·(cos z − √3·sin z)/2 ;
- avec un poids y sur les deux coins et y′ sur la corde,
  Σ y_i m_i = (y + y′/2)·(a·cos x + b·cos z) + (y·t − y′·√3/2)·(a·sin x + b·sin z) ;
- les multiplicateurs sont la solution de y + y′/2 = 1 et y·t = y′·√3/2 : le second terme disparaît ;
- a·cos(Ŝ − 60°) + b·cos(Ê − 60°) = (a·cos Ŝ + b·cos Ê)/2 + (√3/2)·(a·sin Ŝ + b·sin Ê) = c/2 + √3·H.

Lecture : a·cos(Ŝ − 60°) est la projection de SC sur la direction à 60° de la corde, celle du côté de Gibbs. Les
multiplicateurs recollent les normales des trois bords en deux vecteurs unité, les directions des deux côtés de
Gibbs dans le repère de la corde, et la preuve est l'inégalité de Cauchy–Schwarz sur chaque côté. C'est le
mécanisme des feuilles de l'arbre, des sommes partielles de norme ≤ 1, avec des rotations qui suivent la corde.

### Domaine de validité des trois formes closes

Échelles exactes aux rotations de la corde, pour tout triangle, avec sin₊ u = max(sin u, 0) et t = tan 10° :

    λ₂₀  = m₂₀  + 2t·a·sin₊(Ŝ − 80°) + b·sin₊(20° − Ê) / cos 10°
    λ₁₂₀ = m₁₂₀ + [a·sin₊(Ŝ − 80°) + b·sin₊(Ê − 80°)] / cos 10°
    λ₂₂₀ = m₂₂₀ + 2t·b·sin₊(Ê − 80°) + a·sin₊(20° − Ŝ) / cos 10°

Raison : l'appui sur un bord est le plus avancé des trois sommets, et la forme close suppose que c'est le sommet
de Gibbs.

- À 20°, S est dans un coin de la base et la corde longe le grand côté adjacent. Si Ŝ > 80°, C passe sous la
  base, de a·sin(Ŝ − 80°). Si Ê < 20°, E avance plus que C vers le grand côté d'en face, de b·sin(20° − Ê).
- À 120°, la corde est sur la base. Si Ŝ > 80°, C dépasse le grand côté issu de S, de a·sin(Ŝ − 80°) ; de même
  en E.
- À 220°, comme à 20° en échangeant S et E.
- Les poids 2t et 1 / cos 10° sont ℓ_e / (2·aire) pour la base et pour un grand côté.

Donc λ₂₀ = m₂₀ ⇔ Ŝ ≤ 80° et Ê ≥ 20° ; λ₁₂₀ = m₁₂₀ ⇔ Ŝ ≤ 80° et Ê ≤ 80° ; λ₂₂₀ = m₂₂₀ ⇔ Ê ≤ 80° et Ŝ ≥ 20°.
Les trois formes closes sont exactes ensemble quand 20° ≤ Ŝ ≤ 80° et 20° ≤ Ê ≤ 80° : sur ce domaine, sortir aux
trois rotations de la corde équivaut aux trois inégalités, et le lemme conclut. Ailleurs λ_i > m_i pour au moins
une rotation : la sortie ne donne plus les inégalités.

### Hors du domaine

Le résultat tient encore, par les échelles exactes :

    a + b − Σ y_i λ_i = a·φ(Ŝ − 60°) + b·φ(Ê − 60°),
    φ(x) = 1 − cos x − κ·sin₊(x − 20°) − μ·sin₊(−40° − x),

avec κ = 2t·y₂₀ + y₁₂₀ / cos 10° = tan 10°·(1 + √3·cos 10°) / cos 20° ≈ 0,5077 et μ = y₂₀ / cos 10° =
√3 / (2 cos 20°) ≈ 0,9216. φ ≥ 0 sur [−60°, 120°], nul en 0 seulement :

- −40° ≤ x ≤ 20° : φ(x) = 1 − cos x ;
- x > 20° : φ(x) = 1 − [(1 − κ·sin 20°)·cos x + κ·cos 20°·sin x] ≥ 1 − √(1 − 2κ·sin 20° + κ²) ≈ 0,046, positif
  car κ < 2 sin 20° ≈ 0,684 ;
- x < −40° : même calcul avec μ et 40°, φ(x) ≥ 1 − √(1 − 2μ·sin 40° + μ²) ≈ 0,185, positif car
  μ < 2 sin 40° ≈ 1,286.

Théorème (deux segments). Tout chemin S → C → E, S ≠ E, vérifie a + b ≥ y₂₀·λ₂₀ + y₁₂₀·λ₁₂₀ + y₂₂₀·λ₂₂₀. S'il sort
à ses trois rotations de corde, sa longueur est au moins 2, avec égalité pour Gibbs seul. Pas de voisinage à
fixer.

### Seconde preuve du lemme, cas par cas

Sans les poids, par la route de l'esquisse de départ. f(t) = cos 10° / cos(10° − t). Les contraintes de coin
imposent cos(70° − Ŝ) > 0 et cos(70° − Ê) > 0 : x et z sont dans [−60°, 100°[, où f est strictement convexe,
décroissante jusqu'à 10°, avec f(0) = 1. Elles s'écrivent a ≥ f(x) et b ≥ f(z).

- Ĉ ≥ 60°, soit x + z ≤ 0 : par Jensen, a + b ≥ f(x) + f(z) ≥ 2·f((x + z)/2) ≥ 2·f(0) = 2. La corde ne sert pas.
  Égalité : x = z = 0 et a = b = 1.
- Ĉ < 60° : s = 60° − Ĉ = x + z, dans ]0°, 60°[ car Ĉ = 0 mettrait un angle de 180° en S ou en E, ce qu'une
  contrainte de coin interdit ; δ = (z − x)/2, β = 10° − s/2, u = cos δ > 0, q = 2 sin(30° − s/2).
  - Corde, par la loi des sinus : a + b = c·u / sin(30° − s/2) ≥ 2u/q.
  - Coins : a + b ≥ f(s/2 − δ) + f(s/2 + δ) = 4 cos 10°·cos β·u / (cos 2β + cos 2δ), de dénominateur
    2 cos(β + δ)·cos(β − δ) = 2(u² − sin² β) > 0. Cette borne dépasse 2 dès que Q(u) < 0, où
    Q(u) = u² − cos 10°·cos β·u − sin² β.
  - Point clé : 4·Q(q) = (5 − 2 sin 10°)·(1 − cos s) − (3√3 − 2 cos 10°)·sin s, soit
    Q(q) = ½·sin(s/2)·[(5 − 2 sin 10°)·sin(s/2) − (3√3 − 2 cos 10°)·cos(s/2)]. Le crochet croît avec s et vaut
    2 cos 40° − 2 < 0 en s = 60° : Q(q) < 0.
  - Q est convexe, Q(0) = −sin² β ≤ 0 et Q(q) < 0 : Q < 0 sur ]0, q]. Si u ≤ q, les coins donnent a + b > 2 ;
    si u > q, la corde donne a + b > 2.

Avec p(s) = [cos 10°·cos β + √(cos² 10°·cos² β + 4 sin² β)] / 2, racine positive de Q, le point clé se lit
2 sin(30° − s/2) < p(s) pour 0 < s < 60°, avec égalité en s = 0 : c'est l'inégalité que l'esquisse laissait à
prouver. Elle tient sur tout l'intervalle.

### Statut

- Prouvé à la main, à relire : l'identité et le lemme ; les trois échelles exactes et leur domaine ; φ ≥ 0, donc
  le théorème pour tous les chemins à deux segments ; la seconde preuve.
- Vérifié numériquement, en flottant, par `scripts/local_certificate.py`, sur les 15 931 formes de triangle d'une
  grille de 1° (corde 1) : échelle = forme close + dépassement à 3·10⁻¹⁴ près ; identité à 4·10⁻¹⁴ près ;
  a + b − Σ y_i λ_i ≥ 1,5·10⁻⁴ hors de Gibbs ; plus court chemin vérifiant les trois inégalités : 2 en Gibbs,
  2,0065 au plus près ailleurs. Sur 6 000 valeurs de s entre 0,01° et 60° : p(s) − 2 sin(30° − s/2) ≥ 1,4·10⁻⁴,
  et Q(q) égal à sa forme factorisée à 10⁻¹² près.
- Pas fait : Lean ; chemins à plus de deux segments et courbes quelconques, voir « Ce qui manque ».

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

1. Trois rotations de la corde au-delà de deux segments : chemins à plusieurs sommets, puis courbes quelconques
   proches de Gibbs, avec des côtés bosselés et des appuis étalés en amas près de S, C et E. À montrer : s'étaler
   dans un amas coûte plus de longueur que le gain sur les trois échelles de la corde.
   Piste, calculée à la main et contrôlée par un essai ponctuel hors script :
   - pour toute courbe, Σ y_i λ_i ne dépend que de cinq valeurs d'appui. Dans le repère de la corde (corde à 0°,
     normale sortante à 90°) : κ·[h(190°) + h(350°)] + μ·[h(250°) + h(290°)] + τ·h(90°), avec κ et μ comme dans
     « Hors du domaine » et τ = 2μ + 2t·y₁₂₀ ≈ 1,908 ;
   - si la corde S′E′ est une arête de l'enveloppe convexe, l'appui à 90° se partage par moitié entre S′ et E′ ;
   - sommation par parties : L ≥ Σ y_i λ_i dès que la courbe rencontre S′ et l'appui à 190°, puis les appuis à
     290° et 250°, puis E′ et l'appui à 350°, dans un ordre libre à l'intérieur de chaque paire. Les sommes
     partielles ont alors pour normes 0,954 ou 0,508, puis 1, puis 0,185 ou 0,815, puis 1, puis 0,508 ou 0,954 ;
   - essai : 140 315 chemins aléatoires de 3 à 19 sommets, écarts jusqu'à 0,4, crochets aux bouts compris. Aucune
     violation de L ≥ Σ y_i λ_i sur les 138 399 chemins qui suivent cet ordre, 2 sur les 1 916 autres.

   Reste à rédiger, à montrer que cet ordre est forcé près de Gibbs, et à en faire un contrôle dans
   `scripts/multi_vertex_test.py`.
2. Relecture de la preuve à deux segments, puis Lean : une identité trigonométrique et trois calculs d'appui.
3. Rayon explicite du voisinage pour les courbes, puis énoncé Lean. À deux segments, plus de rayon à chercher : le
   théorème y est global.
4. Zone lointaine : arbre de preuve restreint aux chemins hors du voisinage.

## Reproduire

- `python3 scripts/local_certificate.py` (numpy, flottant, environ 3 s) : formes closes, multiplicateurs,
  croissance, trois rotations de la corde.
- `python3 scripts/multi_vertex_test.py` (numpy, flottant, environ 30 s) : bosses, contre-exemples, crochets,
  descentes.
