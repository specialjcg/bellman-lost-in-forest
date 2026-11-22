module GameTests exposing (suite)

import Expect
import Game exposing (Attempt)
import Test exposing (Test, describe, test)


attempt : List ( Float, Float ) -> Float -> Int -> Attempt
attempt plan length trappedCount =
    { plan = plan
    , judgement = { length = length, trappedCount = trappedCount, placementCount = 100, worst = Nothing }
    }


lengths : List Attempt -> List Float
lengths =
    List.map (.judgement >> .length)


suite : Test
suite =
    describe "Game"
        [ describe "beatsGibbs"
            [ test "a shorter plan escaping everywhere wins" <|
                \_ -> Game.beatsGibbs (attempt [] 1.9 0).judgement |> Expect.equal True
            , test "Gibbs' own length does not beat Gibbs" <|
                \_ -> Game.beatsGibbs (attempt [] 2 0).judgement |> Expect.equal False
            , test "a short plan trapped somewhere loses" <|
                \_ -> Game.beatsGibbs (attempt [] 1.2 3).judgement |> Expect.equal False
            ]
        , describe "recordAttempt"
            [ test "lists winning plans before losing ones, shortest first" <|
                \_ ->
                    []
                        |> Game.recordAttempt (attempt [ ( 1, 0 ) ] 1 5)
                        |> Game.recordAttempt (attempt [ ( 2, 0 ) ] 2.5 0)
                        |> Game.recordAttempt (attempt [ ( 3, 0 ) ] 2.1 0)
                        |> lengths
                        |> Expect.equal [ 2.1, 2.5, 1 ]
            , test "orders losing plans by how often they are trapped" <|
                \_ ->
                    []
                        |> Game.recordAttempt (attempt [ ( 1, 0 ) ] 1 9)
                        |> Game.recordAttempt (attempt [ ( 2, 0 ) ] 1.5 2)
                        |> lengths
                        |> Expect.equal [ 1.5, 1 ]
            , test "replaces a plan already on the board" <|
                \_ ->
                    []
                        |> Game.recordAttempt (attempt [ ( 1, 0 ) ] 1 9)
                        |> Game.recordAttempt (attempt [ ( 1, 0 ) ] 1 9)
                        |> List.length
                        |> Expect.equal 1
            , test "keeps at most the board size" <|
                \_ ->
                    List.range 1 20
                        |> List.foldl (\index -> Game.recordAttempt (attempt [ ( toFloat index, 0 ) ] (toFloat index) 0)) []
                        |> List.length
                        |> Expect.equal Game.scoreboardSize
            ]
        ]
