module Simulation exposing
    ( Frame
    , Phase(..)
    , Search
    , Verdict(..)
    , frameAt
    , frameDuration
    , isOver
    , searchDecoder
    , verdict
    )

{-| Replay of the backend search for a placement where the path fits
strictly inside the forest.
-}

import Forest exposing (Placement)
import Json.Decode as Decode exposing (Decoder)


type Phase
    = Scan
    | Refine


{-| A placement shown during the replay; a negative margin means the whole
path is inside there.
-}
type alias Frame =
    { placement : Placement
    , margin : Float
    , phase : Phase
    }


type alias Search =
    { length : Float
    , frames : List Frame
    , bestMargin : Float
    }


type Verdict
    = Fits
    | NeverFits
    | BeatsGibbs


gibbsLength : Float
gibbsLength =
    2


{-| Below this, a length counts as strictly shorter than Gibbs' path.
-}
lengthTolerance : Float
lengthTolerance =
    1.0e-9


verdict : Search -> Verdict
verdict search =
    if search.bestMargin < 0 then
        Fits

    else if search.length < gibbsLength - lengthTolerance then
        BeatsGibbs

    else
        NeverFits


{-| Milliseconds each frame stays on screen.
-}
frameDuration : Float
frameDuration =
    40


{-| Frame on screen `elapsed` milliseconds into the replay, the last one
once it is over.
-}
frameAt : Float -> Search -> Maybe Frame
frameAt elapsed search =
    let
        index =
            min (floor (elapsed / frameDuration)) (List.length search.frames - 1)
    in
    List.head (List.drop index search.frames)


isOver : Float -> Search -> Bool
isOver elapsed search =
    elapsed >= toFloat (List.length search.frames) * frameDuration


searchDecoder : Decoder Search
searchDecoder =
    Decode.map3 Search
        (Decode.field "length" Decode.float)
        (Decode.field "frames" (Decode.list frameDecoder))
        (Decode.field "bestMargin" Decode.float)


frameDecoder : Decoder Frame
frameDecoder =
    Decode.map3 Frame
        (Decode.map3 Placement
            (Decode.field "x" Decode.float)
            (Decode.field "y" Decode.float)
            (Decode.field "theta" Decode.float)
        )
        (Decode.field "margin" Decode.float)
        (Decode.field "phase" phaseDecoder)


phaseDecoder : Decoder Phase
phaseDecoder =
    Decode.string
        |> Decode.andThen
            (\name ->
                case name of
                    "scan" ->
                        Decode.succeed Scan

                    "refine" ->
                        Decode.succeed Refine

                    unknown ->
                        Decode.fail ("phase inconnue " ++ unknown)
            )
