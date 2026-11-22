# Bellman — état de l'art (2026-11-22)

Sources lues par sous-agents web ; chiffres non revérifiés à la main.

## Résolu
- Diamètre optimal : disque, secteur ≥ 60°, rhombe 60°, polygones réguliers > 3 côtés (Finch & Wetzel 2004 ; Ward le donne comme conjecture pour pentagone/hexagone — sources contradictoires).
- Bande largeur 1 : Zalgaller ≈ 2.278292. Rectangle 1×a : Zalgaller si diamètre ≥ 2.2783, sinon diamètre (Wikipedia) → rectangles ~tous réglés.
- Triangle équilatéral : zigzag de Besicovitch, preuve 2006 ; optimal pour une « gamme » d'isocèles.
- Isocèle rectangle : √2 (claim 2608.01393).
- Gnomon d'or (36-36-108, côtés 1) : C = 1.282676025459…, Temerev arXiv 2607.24483, certificats Lean 4, github.com/atemerev/gnomon.

## Méthodes
- Deng 2412.10686 : discrétisation rotations×translations → TSP/chemin hamiltonien, MTZ, Mathematica NMinimize.
- 2606.13987 : réduction TSPN prouvée ; discrétisation emboîtée ⇒ L_m ≤ L* (borne inf.) et OPT(m) ≥ L* (borne sup.), convergence.
- 2608.01393 : condition par fonction d'appui h : F(t)=sinβ·h(t+π+α)+sinα·h(t+π−β)+sin(α+β)·h(t) ≥ sinα·sinβ ; triangles résultats en figures seulement.
- 2609.32931 : variante min-diamètre, MISOCP exact pour polygones.

## Ouvert
- Isocèles base < 45° hors gnomon et équilatéral-gamme ; scalènes (30-60-90…) : aucun chiffre publié.
- 80-80-20 : conjecture Gibbs = deux segments unité à 60°, longueur 2 (github.com/PhilipGibbs/Bellman).
