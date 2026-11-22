module Cloud exposing
    ( Sample
    , classCount
    , classOf
    , isTrapped
    , parseWaypoints
    , sampleDecoder
    , thetaAxisLength
    , toScene
    )

{-| Pure helpers for the placement cloud: decoding, colour classes, 3D mapping.
-}

import Json.Decode as Decode exposing (Decoder)


type alias Sample =
    { x : Float
    , y : Float
    , theta : Float
    , margin : Float
    }


sampleDecoder : Decoder Sample
sampleDecoder =
    Decode.map4 Sample
        (Decode.field "x" Decode.float)
        (Decode.field "y" Decode.float)
        (Decode.field "theta" Decode.float)
        (Decode.field "margin" Decode.float)


{-| Height given to the full turn on the vertical axis, close to the forest
height (≈ 2.84) so that the three axes have comparable lengths.
-}
thetaAxisLength : Float
thetaAxisLength =
    3


toScene : Sample -> ( Float, Float, Float )
toScene sample =
    ( sample.x, sample.y, sample.theta / (2 * pi) * thetaAxisLength )


classCount : Int
classCount =
    8


{-| Classes 0–3: trapped, deepest first. Classes 4–7: escaping, tightest first.
-}
classOf : Float -> Int
classOf margin =
    let
        depth =
            -margin
    in
    if depth > 0.3 then
        0

    else if depth > 0.15 then
        1

    else if depth > 0.05 then
        2

    else if depth > 0 then
        3

    else if margin < 0.02 then
        4

    else if margin < 0.1 then
        5

    else if margin < 0.3 then
        6

    else
        7


isTrapped : Int -> Bool
isTrapped class =
    class < 4


{-| `"x,y;x,y"` into waypoints; blank text means Gibbs' path (`Just []`),
malformed text `Nothing`.
-}
parseWaypoints : String -> Maybe (List ( Float, Float ))
parseWaypoints text =
    if String.isEmpty (String.trim text) then
        Just []

    else
        text
            |> String.split ";"
            |> List.map parsePair
            |> combine


parsePair : String -> Maybe ( Float, Float )
parsePair pair =
    case String.split "," pair of
        [ xText, yText ] ->
            Maybe.map2 Tuple.pair
                (String.toFloat (String.trim xText))
                (String.toFloat (String.trim yText))

        _ ->
            Nothing


combine : List (Maybe a) -> Maybe (List a)
combine =
    List.foldr (Maybe.map2 (::)) (Just [])
