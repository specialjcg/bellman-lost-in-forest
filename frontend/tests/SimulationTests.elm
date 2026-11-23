module SimulationTests exposing (suite)

import Expect
import Json.Decode as Decode
import Simulation exposing (Phase(..), Verdict(..))
import Test exposing (Test, describe, test)


frame : Float -> Phase -> Simulation.Frame
frame margin phase =
    { placement = { x = 0, y = 1, theta = 0 }, margin = margin, phase = phase }


search : Float -> Float -> Simulation.Search
search length bestMargin =
    { length = length
    , frames = [ frame 0.3 Scan, frame 0.2 Refine, frame bestMargin Refine ]
    , bestMargin = bestMargin
    }


suite : Test
suite =
    describe "Simulation"
        [ test "decodes the backend search" <|
            \_ ->
                Decode.decodeString Simulation.searchDecoder
                    """{"length":2,"bestMargin":0.1,"frames":[{"x":0.1,"y":0.5,"theta":1,"margin":0.1,"phase":"refine"}]}"""
                    |> Expect.equal (Ok { length = 2, bestMargin = 0.1, frames = [ { placement = { x = 0.1, y = 0.5, theta = 1 }, margin = 0.1, phase = Refine } ] })
        , test "a path that fits somewhere traps the hiker" <|
            \_ -> Simulation.verdict (search 1.5 -0.1) |> Expect.equal Fits
        , test "Gibbs' length that never fits only ties" <|
            \_ -> Simulation.verdict (search 2 0) |> Expect.equal NeverFits
        , test "a shorter path that never fits beats Gibbs" <|
            \_ -> Simulation.verdict (search 1.9 0.01) |> Expect.equal BeatsGibbs
        , test "replay starts on the first frame" <|
            \_ -> Simulation.frameAt 0 (search 2 0) |> Maybe.map .margin |> Expect.equal (Just 0.3)
        , test "replay stays on the last frame once over" <|
            \_ -> Simulation.frameAt 1.0e6 (search 2 -0.4) |> Maybe.map .margin |> Expect.equal (Just -0.4)
        , test "replay is over after every frame was shown" <|
            \_ -> Simulation.isOver (3 * Simulation.frameDuration) (search 2 0) |> Expect.equal True
        , test "replay is running before the last frame" <|
            \_ -> Simulation.isOver Simulation.frameDuration (search 2 0) |> Expect.equal False
        ]
