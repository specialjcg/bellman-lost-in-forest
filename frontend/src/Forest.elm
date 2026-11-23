module Forest exposing
    ( Placement
    , formatWaypoints
    , gibbsWaypoints
    , insideDepth
    , pathLength
    , placePath
    , splitAtExit
    , toPathFrame
    , treePositions
    )

{-| Pure geometry of the forest view: tree layout and the hiker's path.
-}


type alias Placement =
    { x : Float
    , y : Float
    , theta : Float
    }


{-| Gibbs' conjectured optimum: two unit sides of an equilateral triangle.
-}
gibbsWaypoints : List ( Float, Float )
gibbsWaypoints =
    [ ( 1, 0 ), ( 0.5, sqrt 3 / 2 ) ]


{-| Distance from the point to the nearest edge, positive inside a
counterclockwise outline, negative outside.
-}
insideDepth : List ( Float, Float ) -> ( Float, Float ) -> Float
insideDepth outline point =
    edges outline
        |> List.map (\edge -> edgeDistance edge point)
        |> List.minimum
        |> Maybe.withDefault 0


edges : List ( Float, Float ) -> List ( ( Float, Float ), ( Float, Float ) )
edges outline =
    List.map2 Tuple.pair outline (List.drop 1 outline ++ List.take 1 outline)


{-| Signed distance to the edge's line, positive on the inner (left) side.
-}
edgeDistance : ( ( Float, Float ), ( Float, Float ) ) -> ( Float, Float ) -> Float
edgeDistance ( ( fromX, fromY ), ( toX, toY ) ) ( x, y ) =
    let
        ( directionX, directionY ) =
            ( toX - fromX, toY - fromY )

        length =
            sqrt (directionX * directionX + directionY * directionY)
    in
    ((x - fromX) * -directionY + (y - fromY) * directionX) / length


{-| Trees on a staggered grid, slightly jittered, kept away from the edges.
-}
treePositions : List ( Float, Float ) -> List ( Float, Float )
treePositions outline =
    let
        xs =
            List.map Tuple.first outline

        ys =
            List.map Tuple.second outline

        ( minX, maxX ) =
            ( List.minimum xs |> Maybe.withDefault 0, List.maximum xs |> Maybe.withDefault 0 )

        ( minY, maxY ) =
            ( List.minimum ys |> Maybe.withDefault 0, List.maximum ys |> Maybe.withDefault 0 )

        rowStep =
            treeSpacing * sqrt 3 / 2

        rowCount =
            ceiling ((maxY - minY) / rowStep)

        columnCount =
            ceiling ((maxX - minX) / treeSpacing) + 1

        tree row column =
            let
                stagger =
                    if modBy 2 row == 0 then
                        0

                    else
                        treeSpacing / 2
            in
            ( minX + toFloat column * treeSpacing + stagger + treeJitter * (noise row column - 0.5)
            , minY + toFloat row * rowStep + treeJitter * (noise column row - 0.5)
            )
    in
    List.range 0 rowCount
        |> List.concatMap (\row -> List.map (tree row) (List.range 0 columnCount))
        |> List.filter (\position -> insideDepth outline position >= treeEdgeClearance)


treeSpacing : Float
treeSpacing =
    0.14


treeJitter : Float
treeJitter =
    0.05


treeEdgeClearance : Float
treeEdgeClearance =
    0.04


{-| Deterministic pseudo-random value in [0, 1) for a grid cell.
-}
noise : Int -> Int -> Float
noise first second =
    let
        value =
            sin (toFloat first * 12.9898 + toFloat second * 78.233) * 43758.5453
    in
    value - toFloat (floor value)


{-| The path in forest coordinates, start included: the hiker stands at
`(x, y)` and the path frame is turned by `theta`.
-}
placePath : Placement -> List ( Float, Float ) -> List ( Float, Float )
placePath placement waypoints =
    let
        ( sine, cosine ) =
            ( sin placement.theta, cos placement.theta )

        place ( x, y ) =
            ( placement.x + cosine * x - sine * y, placement.y + sine * x + cosine * y )
    in
    List.map place (( 0, 0 ) :: waypoints)


{-| The part of the path inside the forest and the part after it leaves
(which starts at the exit point). Never leaving gives an empty second part.
-}
splitAtExit : List ( Float, Float ) -> List ( Float, Float ) -> ( List ( Float, Float ), List ( Float, Float ) )
splitAtExit outline points =
    splitFrom outline [] points


splitFrom : List ( Float, Float ) -> List ( Float, Float ) -> List ( Float, Float ) -> ( List ( Float, Float ), List ( Float, Float ) )
splitFrom outline walked remaining =
    case remaining of
        from :: to :: rest ->
            case exitPoint outline from to of
                Just exit ->
                    ( List.reverse (exit :: from :: walked), exit :: to :: rest )

                Nothing ->
                    splitFrom outline (from :: walked) (to :: rest)

        _ ->
            ( List.reverse walked ++ remaining, [] )


{-| First point of the segment on the boundary, when it leaves the forest.
Each edge distance is linear along the segment, so the crossing is exact.
-}
exitPoint : List ( Float, Float ) -> ( Float, Float ) -> ( Float, Float ) -> Maybe ( Float, Float )
exitPoint outline (( fromX, fromY ) as from) (( toX, toY ) as to) =
    edges outline
        |> List.filterMap
            (\edge ->
                let
                    ( startDistance, endDistance ) =
                        ( edgeDistance edge from, edgeDistance edge to )
                in
                if endDistance < 0 && startDistance >= 0 then
                    Just (startDistance / (startDistance - endDistance))

                else
                    Nothing
            )
        |> List.minimum
        |> Maybe.map (\fraction -> ( fromX + fraction * (toX - fromX), fromY + fraction * (toY - fromY) ))


{-| Length of the path from the origin through the waypoints.
-}
pathLength : List ( Float, Float ) -> Float
pathLength waypoints =
    let
        points =
            ( 0, 0 ) :: waypoints
    in
    List.map2 distance points (List.drop 1 points)
        |> List.sum


distance : ( Float, Float ) -> ( Float, Float ) -> Float
distance ( fromX, fromY ) ( toX, toY ) =
    sqrt ((toX - fromX) ^ 2 + (toY - fromY) ^ 2)


{-| Inverse of [`placePath`](#placePath) for one point: a forest point seen
from the hiker's frame.
-}
toPathFrame : Placement -> ( Float, Float ) -> ( Float, Float )
toPathFrame placement ( x, y ) =
    let
        ( shiftedX, shiftedY ) =
            ( x - placement.x, y - placement.y )

        ( sine, cosine ) =
            ( sin placement.theta, cos placement.theta )
    in
    ( cosine * shiftedX + sine * shiftedY, -sine * shiftedX + cosine * shiftedY )


{-| Waypoints as the `x,y;x,y` text of the path field, three decimals.
-}
formatWaypoints : List ( Float, Float ) -> String
formatWaypoints waypoints =
    let
        rounded value =
            String.fromFloat (toFloat (round (value * 1000)) / 1000)
    in
    waypoints
        |> List.map (\( x, y ) -> rounded x ++ "," ++ rounded y)
        |> String.join ";"
