module CloudTests exposing (suite)

import Cloud
import Expect
import Test exposing (Test, describe, test)


sampleAt : Float -> Cloud.Sample
sampleAt theta =
    { x = 0.25, y = 1.5, theta = theta, margin = 0 }


suite : Test
suite =
    describe "Cloud"
        [ describe "toScene"
            [ test "keeps the start coordinates and puts no rotation at the bottom" <|
                \_ -> Cloud.toScene (sampleAt 0) |> Expect.equal ( 0.25, 1.5, 0 )
            , test "puts a full turn at the top of the axis" <|
                \_ ->
                    let
                        ( _, _, height ) =
                            Cloud.toScene (sampleAt (2 * pi))
                    in
                    height |> Expect.within (Expect.Absolute 1.0e-12) Cloud.thetaAxisLength
            ]
        , describe "classOf"
            [ test "deeply trapped is the first class" <|
                \_ -> Cloud.classOf -0.5 |> Expect.equal 0
            , test "barely trapped is the last trapped class" <|
                \_ -> Cloud.classOf -0.01 |> Expect.equal 3
            , test "exactly on the boundary escapes tightly" <|
                \_ -> Cloud.classOf 0 |> Expect.equal 4
            , test "far beyond the boundary is the last class" <|
                \_ -> Cloud.classOf 1 |> Expect.equal (Cloud.classCount - 1)
            , test "trapped classes are flagged as trapped" <|
                \_ -> Cloud.isTrapped (Cloud.classOf -0.2) |> Expect.equal True
            , test "escaping classes are not trapped" <|
                \_ -> Cloud.isTrapped (Cloud.classOf 0.2) |> Expect.equal False
            ]
        , describe "parseWaypoints"
            [ test "blank text means Gibbs' path" <|
                \_ -> Cloud.parseWaypoints "  " |> Expect.equal (Just [])
            , test "reads semicolon-separated pairs" <|
                \_ -> Cloud.parseWaypoints "1,0; 0.5,0.8" |> Expect.equal (Just [ ( 1, 0 ), ( 0.5, 0.8 ) ])
            , test "rejects a pair without comma" <|
                \_ -> Cloud.parseWaypoints "1;2" |> Expect.equal Nothing
            , test "rejects a non-numeric coordinate" <|
                \_ -> Cloud.parseWaypoints "1,a" |> Expect.equal Nothing
            ]
        ]
