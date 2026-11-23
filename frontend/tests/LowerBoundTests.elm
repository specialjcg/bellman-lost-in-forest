module LowerBoundTests exposing (suite)

import Expect
import Json.Decode as Decode
import LowerBound
import Test exposing (Test, describe, test)


node : Float -> LowerBound.NodeView
node bound =
    { forests = []
    , waypoints = []
    , directions = []
    , bound = bound
    , isClosed = False
    , trapped = Nothing
    }


proof : LowerBound.Proof
proof =
    { target = 0.5
    , placementsUsed = 1
    , placementCount = 10
    , nodes = [ node 0, node 0.3, node 0.6 ]
    }


boundShown : LowerBound.Browse -> Maybe Float
boundShown browse =
    LowerBound.current browse |> Maybe.map .bound


suite : Test
suite =
    describe "LowerBound"
        [ test "decodes the backend proof" <|
            \_ ->
                Decode.decodeString LowerBound.proofDecoder
                    """{"target":0.5,"placementsUsed":1,"placementCount":10,"nodes":[{"forests":[{"outline":[[0,0],[1,0],[0,1]],"edge":2}],"waypoints":[[0.5,0]],"directions":[[1,0]],"bound":0.5,"isClosed":true,"trapped":null}]}"""
                    |> Expect.equal
                        (Ok
                            { proof
                                | nodes =
                                    [ { forests = [ { outline = [ ( 0, 0 ), ( 1, 0 ), ( 0, 1 ) ], edge = 2 } ]
                                      , waypoints = [ ( 0.5, 0 ) ]
                                      , directions = [ ( 1, 0 ) ]
                                      , bound = 0.5
                                      , isClosed = True
                                      , trapped = Nothing
                                      }
                                    ]
                            }
                        )
        , test "browsing starts on the root" <|
            \_ -> LowerBound.start proof |> boundShown |> Expect.equal (Just 0)
        , test "playing moves on once a step has lasted" <|
            \_ ->
                LowerBound.start proof
                    |> LowerBound.advance LowerBound.stepDuration
                    |> boundShown
                    |> Expect.equal (Just 0.3)
        , test "playing waits before a step is over" <|
            \_ ->
                LowerBound.start proof
                    |> LowerBound.advance (LowerBound.stepDuration / 2)
                    |> boundShown
                    |> Expect.equal (Just 0)
        , test "playing stops on the last node" <|
            \_ ->
                LowerBound.start proof
                    |> LowerBound.advance (10 * LowerBound.stepDuration)
                    |> LowerBound.advance (10 * LowerBound.stepDuration)
                    |> LowerBound.advance (10 * LowerBound.stepDuration)
                    |> LowerBound.advance (10 * LowerBound.stepDuration)
                    |> Expect.all
                        [ boundShown >> Expect.equal (Just 0.6)
                        , .isPlaying >> Expect.equal False
                        ]
        , test "a paused browse does not move" <|
            \_ ->
                LowerBound.start proof
                    |> LowerBound.togglePlay
                    |> LowerBound.advance (3 * LowerBound.stepDuration)
                    |> boundShown
                    |> Expect.equal (Just 0)
        , test "jumping past the end lands on the last node and pauses" <|
            \_ ->
                LowerBound.start proof
                    |> LowerBound.goTo 99
                    |> Expect.all
                        [ boundShown >> Expect.equal (Just 0.6)
                        , .isPlaying >> Expect.equal False
                        ]
        , test "jumping before the start lands on the root" <|
            \_ -> LowerBound.start proof |> LowerBound.goTo -3 |> boundShown |> Expect.equal (Just 0)
        ]
