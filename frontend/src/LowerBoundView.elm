module LowerBoundView exposing (view)

{-| Drawing of one proof node in the hiker's frame: the hiker stands at the
centre facing right, each forest is laid around them, the path must cross
the highlighted edges in order.
-}

import Html exposing (Html)
import LowerBound exposing (NodeView, PlacedForest)
import Svg exposing (Svg)
import Svg.Attributes as Attributes


{-| Half the side of the square shown, in forest units.
-}
viewRadius : Float
viewRadius =
    3.1


{-| Distinct colours for the forests, in visiting order.
-}
palette : List String
palette =
    [ "#4cc3ff", "#f2994a", "#bb6bd9", "#6fcf97", "#f2c94c", "#eb5757", "#56ccf2", "#9b51e0" ]


colorAt : Int -> String
colorAt index =
    List.drop (modBy (List.length palette) index) palette
        |> List.head
        |> Maybe.withDefault "#ffffff"


{-| SVG flips y downward: draw hiker-frame point (x, y) at (x, -y).
-}
pointsAttribute : List ( Float, Float ) -> Svg.Attribute msg
pointsAttribute points =
    points
        |> List.map (\( x, y ) -> String.fromFloat x ++ "," ++ String.fromFloat -y)
        |> String.join " "
        |> Attributes.points


viewBox : String
viewBox =
    [ -viewRadius, -viewRadius, 2 * viewRadius, 2 * viewRadius ]
        |> List.map String.fromFloat
        |> String.join " "


view : NodeView -> Html msg
view node =
    Svg.svg
        [ Attributes.viewBox viewBox
        , Attributes.width "760"
        , Attributes.height "760"
        , Attributes.class "proof-drawing"
        ]
        (arrowMarker
            :: unitCircle
            :: List.indexedMap viewForest node.forests
            ++ viewTrapped node.trapped
            ++ viewPath node.waypoints
            ++ viewDirections node.waypoints node.directions
            ++ [ hiker ]
        )


arrowMarker : Svg msg
arrowMarker =
    Svg.defs []
        [ Svg.marker
            [ Attributes.id "arrowhead"
            , Attributes.viewBox "0 0 10 10"
            , Attributes.refX "8"
            , Attributes.refY "5"
            , Attributes.markerWidth "5"
            , Attributes.markerHeight "5"
            , Attributes.orient "auto-start-reverse"
            ]
            [ Svg.path [ Attributes.d "M 0 0 L 10 5 L 0 10 z", Attributes.fill "#e0e6ee" ] [] ]
        ]


{-| Certificate arrows never leave this circle when drawn from the hiker.
-}
unitCircle : Svg msg
unitCircle =
    Svg.circle
        [ Attributes.cx "0"
        , Attributes.cy "0"
        , Attributes.r "1"
        , Attributes.fill "none"
        , Attributes.stroke "#5a6472"
        , Attributes.strokeWidth "0.01"
        , Attributes.strokeDasharray "0.04 0.04"
        ]
        []


edgeEnds : PlacedForest -> Maybe ( ( Float, Float ), ( Float, Float ) )
edgeEnds forest =
    case List.drop forest.edge (forest.outline ++ forest.outline) of
        first :: second :: _ ->
            Just ( first, second )

        _ ->
            Nothing


viewForest : Int -> PlacedForest -> Svg msg
viewForest index forest =
    let
        color =
            colorAt index
    in
    Svg.g []
        (Svg.polygon
            [ pointsAttribute forest.outline
            , Attributes.fill color
            , Attributes.fillOpacity "0.08"
            , Attributes.stroke color
            , Attributes.strokeOpacity "0.5"
            , Attributes.strokeWidth "0.012"
            ]
            []
            :: (edgeEnds forest
                    |> Maybe.map (viewExitEdge color (index + 1))
                    |> Maybe.withDefault []
               )
        )


viewExitEdge : String -> Int -> ( ( Float, Float ), ( Float, Float ) ) -> List (Svg msg)
viewExitEdge color order ( ( startX, startY ), ( endX, endY ) ) =
    [ Svg.line
        [ Attributes.x1 (String.fromFloat startX)
        , Attributes.y1 (String.fromFloat -startY)
        , Attributes.x2 (String.fromFloat endX)
        , Attributes.y2 (String.fromFloat -endY)
        , Attributes.stroke color
        , Attributes.strokeWidth "0.045"
        , Attributes.strokeLinecap "round"
        ]
        []
    , Svg.text_
        [ Attributes.x (String.fromFloat ((startX + endX) / 2))
        , Attributes.y (String.fromFloat -((startY + endY) / 2))
        , Attributes.fill color
        , Attributes.fontSize "0.18"
        , Attributes.textAnchor "middle"
        , Attributes.dominantBaseline "middle"
        , Attributes.class "proof-label"
        ]
        [ Svg.text (String.fromInt order) ]
    ]


viewTrapped : Maybe (List ( Float, Float )) -> List (Svg msg)
viewTrapped trapped =
    case trapped of
        Just outline ->
            [ Svg.polygon
                [ pointsAttribute outline
                , Attributes.fill "#e04040"
                , Attributes.fillOpacity "0.12"
                , Attributes.stroke "#e04040"
                , Attributes.strokeWidth "0.025"
                , Attributes.strokeDasharray "0.08 0.05"
                ]
                []
            ]

        Nothing ->
            []


viewPath : List ( Float, Float ) -> List (Svg msg)
viewPath waypoints =
    Svg.polyline
        [ pointsAttribute (( 0, 0 ) :: waypoints)
        , Attributes.fill "none"
        , Attributes.stroke "#f2c94c"
        , Attributes.strokeWidth "0.03"
        , Attributes.strokeLinejoin "round"
        ]
        []
        :: List.map waypointDot waypoints


waypointDot : ( Float, Float ) -> Svg msg
waypointDot ( x, y ) =
    Svg.circle
        [ Attributes.cx (String.fromFloat x)
        , Attributes.cy (String.fromFloat -y)
        , Attributes.r "0.04"
        , Attributes.fill "#f2c94c"
        ]
        []


{-| Each certificate direction drawn from the start of the step it bounds:
the step is at least as long as its projection on that arrow.
-}
viewDirections : List ( Float, Float ) -> List ( Float, Float ) -> List (Svg msg)
viewDirections waypoints directions =
    List.map2 viewArrow (( 0, 0 ) :: waypoints) directions


viewArrow : ( Float, Float ) -> ( Float, Float ) -> Svg msg
viewArrow ( fromX, fromY ) ( alongX, alongY ) =
    Svg.line
        [ Attributes.x1 (String.fromFloat fromX)
        , Attributes.y1 (String.fromFloat -fromY)
        , Attributes.x2 (String.fromFloat (fromX + alongX))
        , Attributes.y2 (String.fromFloat -(fromY + alongY))
        , Attributes.stroke "#e0e6ee"
        , Attributes.strokeWidth "0.018"
        , Attributes.markerEnd "url(#arrowhead)"
        ]
        []


hiker : Svg msg
hiker =
    Svg.circle
        [ Attributes.cx "0"
        , Attributes.cy "0"
        , Attributes.r "0.07"
        , Attributes.fill "#e04040"
        , Attributes.stroke "#ffffff"
        , Attributes.strokeWidth "0.015"
        ]
        []
