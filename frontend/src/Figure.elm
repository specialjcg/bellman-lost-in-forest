module Figure exposing (Figure, gibbsShrunk, gibbsWedged, placedPoints, straightAlong, view)

{-| Small top-down drawings of a path laid as a rigid wire in the forest.
-}

import Forest exposing (Placement)
import Html exposing (Html)
import Svg exposing (Svg)
import Svg.Attributes as Attributes


type alias Figure =
    { placement : Placement
    , waypoints : List ( Float, Float )
    , isTrapped : Bool
    }


{-| Gibbs' path point up, its two ends on the base corners: it touches the
edge, so it is never strictly inside.
-}
gibbsWedged : Figure
gibbsWedged =
    { placement = { x = 0, y = sqrt 3 / 2, theta = 4 * pi / 3 }
    , waypoints = Forest.gibbsWaypoints
    , isTrapped = False
    }


shrinkFactor : Float
shrinkFactor =
    0.9


{-| Gibbs' path shrunk by 10 %, lifted off the base: it fits inside.
-}
gibbsShrunk : Figure
gibbsShrunk =
    { placement = { x = 0, y = shrinkFactor * sqrt 3 / 2 + 0.05, theta = 4 * pi / 3 }
    , waypoints = List.map (\( x, y ) -> ( shrinkFactor * x, shrinkFactor * y )) Forest.gibbsWaypoints
    , isTrapped = True
    }


{-| 2.5 straight ahead, pointing along the forest: still inside.
-}
straightAlong : Figure
straightAlong =
    { placement = { x = 0, y = 0.15, theta = pi / 2 }
    , waypoints = [ ( 2.5, 0 ) ]
    , isTrapped = True
    }


placedPoints : Figure -> List ( Float, Float )
placedPoints figure =
    Forest.placePath figure.placement figure.waypoints


{-| SVG flips y downward: draw forest point (x, y) at (x, -y).
-}
pointsAttribute : List ( Float, Float ) -> Svg.Attribute msg
pointsAttribute points =
    points
        |> List.map (\( x, y ) -> String.fromFloat x ++ "," ++ String.fromFloat -y)
        |> String.join " "
        |> Attributes.points


pathColor : Figure -> String
pathColor figure =
    if figure.isTrapped then
        "#e04040"

    else
        "#78e65a"


view : List ( Float, Float ) -> Figure -> Html msg
view outline figure =
    let
        points =
            placedPoints figure

        start =
            List.head points |> Maybe.withDefault ( 0, 0 )
    in
    Svg.svg
        [ Attributes.viewBox "-0.7 -3.0 1.4 3.15"
        , Attributes.width "150"
        , Attributes.height "340"
        ]
        [ Svg.polygon [ pointsAttribute outline, Attributes.fill "#3d5a2a", Attributes.stroke "#a0a8b4", Attributes.strokeWidth "0.015" ] []
        , Svg.polyline
            [ pointsAttribute points
            , Attributes.fill "none"
            , Attributes.stroke (pathColor figure)
            , Attributes.strokeWidth "0.035"
            , Attributes.strokeLinejoin "round"
            , Attributes.strokeLinecap "round"
            ]
            []
        , Svg.circle
            [ Attributes.cx (String.fromFloat (Tuple.first start))
            , Attributes.cy (String.fromFloat -(Tuple.second start))
            , Attributes.r "0.05"
            , Attributes.fill "#f2c94c"
            ]
            []
        ]
