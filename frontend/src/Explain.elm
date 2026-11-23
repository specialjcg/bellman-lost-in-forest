module Explain exposing (view)

{-| The "understand the problem" tab: the story, the rigid-wire idea and
where research stands, with three drawings.
-}

import Figure
import Html exposing (Html, div, h2, li, p, section, strong, text, ul)
import Html.Attributes as Attributes


view : List ( Float, Float ) -> Html msg
view outline =
    div [ Attributes.class "explain" ]
        [ story
        , straightFails outline
        , wireIdea
        , gibbsPath outline
        , research
        , tabsGuide
        ]


story : Html msg
story =
    section []
        [ h2 [] [ text "1. L'histoire" ]
        , p [] [ text "Tu es perdu dans une forêt dont tu as la carte : un triangle très pointu, base de 1 km, deux longs côtés de 2,88 km (angles 80°, 80°, 20°)." ]
        , p [] [ text "Mais tu ne sais pas où tu es sur la carte, ni dans quelle direction tu regardes. Pas de soleil, pas de boussole." ]
        , p [] [ text "Tu choisis un plan de marche fixé d'avance (« 1 km tout droit, tourner de 120°, encore 1 km »), et tu le suis à l'aveugle. Dès que tu touches la lisière, tu es sauvé." ]
        , p [] [ strong [] [ text "Question : quel est le plan le plus court qui te sauve à coup sûr, où que tu sois et quelle que soit ta direction ?" ] ]
        ]


straightFails : List ( Float, Float ) -> Html msg
straightFails outline =
    section []
        [ h2 [] [ text "2. Pourquoi « tout droit » ne marche pas" ]
        , div [ Attributes.class "explain-row" ]
            [ figureWithCaption outline Figure.straightAlong "2,5 km tout droit, dans le sens de la longueur : toujours dans la forêt. Piégé."
            , div []
                [ p [] [ text "La forêt fait 2,84 km de haut. Partir tout droit dans le mauvais sens, c'est rester dedans tant qu'on n'a pas parcouru toute la longueur." ]
                , p [] [ text "Un virage aide : la forêt est étroite (1 km au plus). Si la première partie part dans la longueur, la seconde part en travers et touche un bord." ]
                ]
            ]
        ]


wireIdea : Html msg
wireIdea =
    section []
        [ h2 [] [ text "3. L'idée clé : le plan est un fil de fer" ]
        , p [] [ text "Dessine ton plan sur la carte : c'est une forme rigide, un fil de fer. Ne connaître ni ta position ni ta direction revient à dire que ce fil peut être posé n'importe où dans la forêt, tourné dans n'importe quel sens." ]
        , p [] [ text "Si on peut poser le fil entièrement à l'intérieur, sans toucher la lisière, alors il existe un départ où tu marches tout le plan sans sortir." ]
        , p [ Attributes.class "explain-key" ] [ text "Un plan te sauve toujours  ⇔  son fil de fer ne rentre nulle part dans la forêt." ]
        , p [] [ text "Le problème devient : trouver le fil le plus court qu'on ne peut pas faire rentrer dans le triangle." ]
        ]


gibbsPath : List ( Float, Float ) -> Html msg
gibbsPath outline =
    section []
        [ h2 [] [ text "4. Le plan de Gibbs : longueur 2" ]
        , div [ Attributes.class "explain-row" ]
            [ figureWithCaption outline Figure.gibbsWedged "Le V de Gibbs, pointe en haut, ses bouts sur les deux coins de la base : il touche la lisière, il ne rentre pas."
            , figureWithCaption outline Figure.gibbsShrunk "Le même V raccourci de 10 % : il rentre. Ce départ-là piège le randonneur."
            , div []
                [ p [] [ text "Plan : 1 km, virage de 120°, 1 km. Le fil est un V à 60° dont les branches font 1." ]
                , p [] [ text "Son écartement vaut exactement la largeur de la base : on ne peut le poser qu'en touchant les deux coins. Il remplit la forêt « au millimètre »." ]
                , p [] [ text "Plus court d'un cheveu, il glisse à l'intérieur. Personne n'a trouvé d'autre forme plus courte qui ne rentre pas." ]
                ]
            ]
        ]


research : Html msg
research =
    section []
        [ h2 [] [ text "5. Où en est la recherche" ]
        , ul []
            [ li [] [ text "Borne supérieure : 2, le plan de Gibbs. Conjecture : c'est l'optimum." ]
            , li [] [ text "Borne inférieure (ce programme) : tout fil plus court que 1,26 rentre forcément quelque part. Prouvé par un calcul certifié (branch and bound + optimisation conique)." ]
            , li [] [ text "Entre 1,26 et 2 : on ne sait pas. Pour prouver Gibbs, il faudrait montrer que tout fil plus court que 2 rentre." ]
            , li [] [ text "Pour d'autres formes (disque, carré, bande, triangle équilatéral, gnomon d'or), la réponse est connue. Le triangle 80-80-20 reste ouvert." ]
            ]
        ]


tabsGuide : Html msg
tabsGuide =
    section []
        [ h2 [] [ text "Les autres onglets" ]
        , ul []
            [ li [] [ strong [] [ text "Jeu : " ], text "dessine un fil plus court que 2 qui ne rentre nulle part. « Montrer la pire situation » montre où ton fil rentre." ]
            , li [] [ strong [] [ text "Explorer un chemin : " ], text "pose un plan à la main (position, direction) et vois s'il sort." ]
            , li [] [ strong [] [ text "Espace des placements : " ], text "chaque point (x, y, θ) est une façon de poser le fil ; rouge = il rentre (piégé), bleu = il sort." ]
            ]
        ]


figureWithCaption : List ( Float, Float ) -> Figure.Figure -> String -> Html msg
figureWithCaption outline figure caption =
    div [ Attributes.class "explain-figure" ]
        [ Figure.view outline figure
        , p [] [ text caption ]
        ]
