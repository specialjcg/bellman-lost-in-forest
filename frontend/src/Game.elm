module Game exposing
    ( Attempt
    , Judgement
    , beatsGibbs
    , gibbsLength
    , judgementDecoder
    , recordAttempt
    , scoreboardSize
    )

{-| Rules of the game: escape from every situation with a plan shorter than
Gibbs' one.
-}

import Cloud exposing (Sample)
import Json.Decode as Decode exposing (Decoder)


gibbsLength : Float
gibbsLength =
    2


scoreboardSize : Int
scoreboardSize =
    8


type alias Judgement =
    { length : Float
    , trappedCount : Int
    , placementCount : Int
    , worst : Maybe Sample
    }


judgementDecoder : Decoder Judgement
judgementDecoder =
    Decode.map4 Judgement
        (Decode.field "length" Decode.float)
        (Decode.field "trappedCount" Decode.int)
        (Decode.field "placementCount" Decode.int)
        (Decode.field "worst" (Decode.nullable Cloud.sampleDecoder))


type alias Attempt =
    { plan : List ( Float, Float )
    , judgement : Judgement
    }


{-| A plan escaping every tested situation while shorter than Gibbs'.
-}
beatsGibbs : Judgement -> Bool
beatsGibbs judgement =
    judgement.trappedCount == 0 && judgement.length < gibbsLength - lengthTolerance


{-| Rounding slack: Gibbs' path itself must not count as beating Gibbs.
-}
lengthTolerance : Float
lengthTolerance =
    1.0e-9


{-| Adds an attempt: winning plans first, shortest first, then losing plans,
least trapped first. A plan already listed is replaced; the board is capped.
-}
recordAttempt : Attempt -> List Attempt -> List Attempt
recordAttempt attempt board =
    (attempt :: List.filter (\listed -> listed.plan /= attempt.plan) board)
        |> List.sortBy rank
        |> List.take scoreboardSize


{-| Escaping plans rank by length; trapped ones come after, by trap count.
-}
rank : Attempt -> ( Int, Float )
rank { judgement } =
    if judgement.trappedCount == 0 then
        ( 0, judgement.length )

    else
        ( 1, toFloat judgement.trappedCount )
