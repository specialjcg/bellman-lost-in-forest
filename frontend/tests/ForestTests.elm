module ForestTests exposing (suite)

import Expect exposing (FloatingPointTolerance(..))
import Forest
import Test exposing (Test, describe, test)


square : List ( Float, Float )
square =
    [ ( 0, 0 ), ( 2, 0 ), ( 2, 2 ), ( 0, 2 ) ]


forest : List ( Float, Float )
forest =
    [ ( -0.5, 0 ), ( 0.5, 0 ), ( 0, 0.5 * tan (degrees 80) ) ]


closeTo : ( Float, Float ) -> ( Float, Float ) -> Expect.Expectation
closeTo ( expectedX, expectedY ) ( actualX, actualY ) =
    Expect.all
        [ \_ -> actualX |> Expect.within (Absolute 1.0e-9) expectedX
        , \_ -> actualY |> Expect.within (Absolute 1.0e-9) expectedY
        ]
        ()


suite : Test
suite =
    describe "Forest"
        [ describe "insideDepth"
            [ test "is the distance to the nearest edge inside" <|
                \_ -> Forest.insideDepth square ( 0.5, 1 ) |> Expect.within (Absolute 1.0e-12) 0.5
            , test "is negative outside" <|
                \_ -> Forest.insideDepth square ( 1, -0.25 ) |> Expect.within (Absolute 1.0e-12) -0.25
            ]
        , describe "treePositions"
            [ test "plants a real forest" <|
                \_ -> List.length (Forest.treePositions forest) |> Expect.greaterThan 40
            , test "keeps every tree away from the edges" <|
                \_ ->
                    Forest.treePositions forest
                        |> List.all (\tree -> Forest.insideDepth forest tree >= 0.04)
                        |> Expect.equal True
            ]
        , describe "placePath"
            [ test "starts at the hiker" <|
                \_ ->
                    Forest.placePath { x = 0.1, y = 0.7, theta = 1 } [ ( 1, 0 ) ]
                        |> List.head
                        |> Maybe.withDefault ( 99, 99 )
                        |> closeTo ( 0.1, 0.7 )
            , test "turns the path frame by theta" <|
                \_ ->
                    Forest.placePath { x = 0.1, y = 0.7, theta = pi / 2 } [ ( 1, 0 ) ]
                        |> List.drop 1
                        |> List.head
                        |> Maybe.withDefault ( 99, 99 )
                        |> closeTo ( 0.1, 1.7 )
            ]
        , describe "splitAtExit"
            [ test "cuts the path where it crosses the edge" <|
                \_ ->
                    Forest.splitAtExit square [ ( 1, 1 ), ( 3, 1 ), ( 3, 3 ) ]
                        |> Expect.equal ( [ ( 1, 1 ), ( 2, 1 ) ], [ ( 2, 1 ), ( 3, 1 ), ( 3, 3 ) ] )
            , test "keeps a path that never leaves entirely inside" <|
                \_ ->
                    Forest.splitAtExit square [ ( 1, 1 ), ( 1.5, 1 ) ]
                        |> Expect.equal ( [ ( 1, 1 ), ( 1.5, 1 ) ], [] )
            ]
        ]
