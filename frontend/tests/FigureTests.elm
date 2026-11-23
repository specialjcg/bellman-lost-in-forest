module FigureTests exposing (suite)

import Expect exposing (FloatingPointTolerance(..))
import Figure
import Forest
import Test exposing (Test, describe, test)


forest : List ( Float, Float )
forest =
    [ ( -0.5, 0 ), ( 0.5, 0 ), ( 0, 0.5 * tan (degrees 80) ) ]


shallowestDepth : List ( Float, Float ) -> Float
shallowestDepth points =
    points
        |> List.map (Forest.insideDepth forest)
        |> List.minimum
        |> Maybe.withDefault 0


suite : Test
suite =
    describe "Figure"
        [ test "Gibbs' path, wedged on the base corners, only touches the edge" <|
            \_ ->
                shallowestDepth (Figure.placedPoints Figure.gibbsWedged)
                    |> Expect.within (Absolute 1.0e-9) 0
        , test "Gibbs' wedged path keeps its length of 2" <|
            \_ ->
                Forest.pathLength Figure.gibbsWedged.waypoints
                    |> Expect.within (Absolute 1.0e-9) 2
        , test "shrunk Gibbs path fits strictly inside" <|
            \_ ->
                shallowestDepth (Figure.placedPoints Figure.gibbsShrunk)
                    |> Expect.greaterThan 0
        , test "shrunk Gibbs path is shorter than 2" <|
            \_ ->
                Forest.pathLength Figure.gibbsShrunk.waypoints
                    |> Expect.lessThan 2
        , test "long straight walk fits strictly inside along the forest" <|
            \_ ->
                shallowestDepth (Figure.placedPoints Figure.straightAlong)
                    |> Expect.greaterThan 0
        , test "straight walk is longer than Gibbs' path" <|
            \_ ->
                Forest.pathLength Figure.straightAlong.waypoints
                    |> Expect.greaterThan 2
        ]
