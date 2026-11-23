module LowerBound exposing
    ( Browse
    , NodeView
    , PlacedForest
    , Proof
    , advance
    , current
    , goTo
    , proofDecoder
    , start
    , stepDuration
    , togglePlay
    )

{-| A proof that every plan shorter than a target stays trapped somewhere,
browsed node by node in the hiker's frame.
-}

import Json.Decode as Decode exposing (Decoder)


{-| A forest laid around the hiker; the path must leave it through `edge`
(0 base, 1 right side, 2 left side).
-}
type alias PlacedForest =
    { outline : List ( Float, Float )
    , edge : Int
    }


type alias NodeView =
    { forests : List PlacedForest
    , waypoints : List ( Float, Float )
    , directions : List ( Float, Float )
    , bound : Float
    , isClosed : Bool
    , trapped : Maybe (List ( Float, Float ))
    }


type alias Proof =
    { target : Float
    , placementsUsed : Int
    , placementCount : Int
    , nodes : List NodeView
    }


type alias Browse =
    { proof : Proof
    , index : Int
    , isPlaying : Bool
    , elapsed : Float
    }


{-| Milliseconds each node stays on screen while playing.
-}
stepDuration : Float
stepDuration =
    700


start : Proof -> Browse
start proof =
    { proof = proof, index = 0, isPlaying = True, elapsed = 0 }


lastIndex : Browse -> Int
lastIndex browse =
    List.length browse.proof.nodes - 1


current : Browse -> Maybe NodeView
current browse =
    List.head (List.drop browse.index browse.proof.nodes)


advance : Float -> Browse -> Browse
advance milliseconds browse =
    if not browse.isPlaying then
        browse

    else if browse.index >= lastIndex browse then
        { browse | isPlaying = False, elapsed = 0 }

    else if browse.elapsed + milliseconds >= stepDuration then
        { browse | index = browse.index + 1, elapsed = 0 }

    else
        { browse | elapsed = browse.elapsed + milliseconds }


togglePlay : Browse -> Browse
togglePlay browse =
    { browse | isPlaying = not browse.isPlaying, elapsed = 0 }


goTo : Int -> Browse -> Browse
goTo index browse =
    { browse | index = clamp 0 (lastIndex browse) index, isPlaying = False, elapsed = 0 }


proofDecoder : Decoder Proof
proofDecoder =
    Decode.map4 Proof
        (Decode.field "target" Decode.float)
        (Decode.field "placementsUsed" Decode.int)
        (Decode.field "placementCount" Decode.int)
        (Decode.field "nodes" (Decode.list nodeDecoder))


nodeDecoder : Decoder NodeView
nodeDecoder =
    Decode.map6 NodeView
        (Decode.field "forests" (Decode.list placedForestDecoder))
        (Decode.field "waypoints" (Decode.list pointDecoder))
        (Decode.field "directions" (Decode.list pointDecoder))
        (Decode.field "bound" Decode.float)
        (Decode.field "isClosed" Decode.bool)
        (Decode.field "trapped" (Decode.nullable (Decode.list pointDecoder)))


placedForestDecoder : Decoder PlacedForest
placedForestDecoder =
    Decode.map2 PlacedForest
        (Decode.field "outline" (Decode.list pointDecoder))
        (Decode.field "edge" Decode.int)


pointDecoder : Decoder ( Float, Float )
pointDecoder =
    Decode.map2 Tuple.pair (Decode.index 0 Decode.float) (Decode.index 1 Decode.float)
