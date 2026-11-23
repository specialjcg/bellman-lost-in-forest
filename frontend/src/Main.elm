port module Main exposing (main)

{-| Three tabs: the explanation, the simulation where the computer tries
to lay the drawn plan, as a rigid wire, strictly inside the forest, and the
proof that every plan shorter than a target stays trapped somewhere.
-}

import Axis3d
import Browser
import Browser.Events
import Camera3d
import Explain
import Forest
import ForestScene
import Html exposing (Html, button, div, h3, p, strong, text)
import Html.Attributes as Attributes
import Html.Events as Events
import Json.Decode as Decode exposing (Decoder)
import Json.Encode as Encode
import Length
import LowerBound
import LowerBoundView
import Plane3d
import Point2d
import Point3d
import Rectangle2d
import Simulation exposing (Phase(..), Verdict(..))


port callBackend : { cmd : String, payload : Encode.Value } -> Cmd msg


port backendReply : (Decode.Value -> msg) -> Sub msg


viewportSize : { width : Int, height : Int }
viewportSize =
    { width = 980, height = 800 }


{-| Pointer travel (pixels) below which a press counts as a click, not a drag.
-}
clickTolerance : Float
clickTolerance =
    4


{-| Where the hiker stands while the plan is drawn.
-}
drawingPlacement : Forest.Placement
drawingPlacement =
    { x = 0, y = 0.42, theta = 0 }


straightWaypoints : List ( Float, Float )
straightWaypoints =
    [ ( 2.5, 0 ) ]


type ActiveView
    = ExplainView
    | SimulationView
    | LowerBoundView


type ProofState
    = NoProof
    | Proving
    | Browsing LowerBound.Browse


type Replay
    = Idle
    | Searching
    | Playing { search : Simulation.Search, elapsed : Float }


type alias Model =
    { activeView : ActiveView
    , camera : ForestScene.Camera
    , outline : List ( Float, Float )
    , trees : List ( Float, Float )
    , plan : List ( Float, Float )
    , placement : Forest.Placement
    , replay : Replay
    , proofTarget : Float
    , proof : ProofState
    , isDragging : Bool
    , dragTravel : Float
    , error : Maybe String
    }


type Msg
    = GotReply Decode.Value
    | ViewSelected ActiveView
    | DragStarted
    | DragStopped
    | Dragged Float Float
    | Zoomed Float
    | ViewportClicked Float Float
    | PlanLoaded (List ( Float, Float ))
    | LastPointRemoved
    | SearchRequested
    | ReplayRequested
    | Ticked Float
    | ProofTargetChosen Float
    | ProofRequested
    | ProofPlayToggled
    | ProofNodeChosen Int
    | ProofTicked Float


main : Program () Model Msg
main =
    Browser.element { init = init, update = update, view = view, subscriptions = subscriptions }


init : () -> ( Model, Cmd Msg )
init _ =
    ( { activeView = SimulationView
      , camera = { azimuthDegrees = -90, elevationDegrees = 55, distance = 5.5 }
      , outline = []
      , trees = []
      , plan = Forest.gibbsWaypoints
      , placement = drawingPlacement
      , replay = Idle
      , proofTarget = 0.8
      , proof = NoProof
      , isDragging = False
      , dragTravel = 0
      , error = Nothing
      }
    , callBackend { cmd = "forest_outline", payload = Encode.object [] }
    )



-- UPDATE


{-| Targets offered for the proof: beyond, the tree grows too large to replay.
-}
proofTargets : List Float
proofTargets =
    [ 0.5, 0.7, 0.8, 0.9 ]


update : Msg -> Model -> ( Model, Cmd Msg )
update msg model =
    case msg of
        GotReply value ->
            ( applyReply value model, Cmd.none )

        ViewSelected activeView ->
            ( { model | activeView = activeView }, Cmd.none )

        DragStarted ->
            ( { model | isDragging = True, dragTravel = 0 }, Cmd.none )

        DragStopped ->
            ( { model | isDragging = False }, Cmd.none )

        Dragged movementX movementY ->
            ( { model
                | camera = orbit movementX movementY model.camera
                , dragTravel = model.dragTravel + abs movementX + abs movementY
              }
            , Cmd.none
            )

        Zoomed deltaY ->
            ( { model | camera = zoom deltaY model.camera }, Cmd.none )

        ViewportClicked offsetX offsetY ->
            if model.dragTravel < clickTolerance && model.replay /= Searching then
                ( addPlanPoint offsetX offsetY model, Cmd.none )

            else
                ( model, Cmd.none )

        PlanLoaded plan ->
            ( changePlan plan model, Cmd.none )

        LastPointRemoved ->
            ( changePlan (List.take (List.length model.plan - 1) model.plan) model, Cmd.none )

        SearchRequested ->
            if List.isEmpty model.plan then
                ( model, Cmd.none )

            else
                ( { model | replay = Searching, error = Nothing }
                , callBackend
                    { cmd = "fit_search"
                    , payload = Encode.object [ ( "waypoints", Encode.list encodePoint model.plan ) ]
                    }
                )

        ReplayRequested ->
            case model.replay of
                Playing playing ->
                    ( showFrame { model | replay = Playing { playing | elapsed = 0 } }, Cmd.none )

                _ ->
                    ( model, Cmd.none )

        Ticked milliseconds ->
            case model.replay of
                Playing playing ->
                    ( showFrame { model | replay = Playing { playing | elapsed = playing.elapsed + milliseconds } }, Cmd.none )

                _ ->
                    ( model, Cmd.none )

        ProofTargetChosen target ->
            ( { model | proofTarget = target }, Cmd.none )

        ProofRequested ->
            ( { model | proof = Proving, error = Nothing }
            , callBackend
                { cmd = "lower_bound_proof"
                , payload = Encode.object [ ( "target", Encode.float model.proofTarget ) ]
                }
            )

        ProofPlayToggled ->
            ( mapBrowse LowerBound.togglePlay model, Cmd.none )

        ProofNodeChosen index ->
            ( mapBrowse (LowerBound.goTo index) model, Cmd.none )

        ProofTicked milliseconds ->
            ( mapBrowse (LowerBound.advance milliseconds) model, Cmd.none )


mapBrowse : (LowerBound.Browse -> LowerBound.Browse) -> Model -> Model
mapBrowse change model =
    case model.proof of
        Browsing browse ->
            { model | proof = Browsing (change browse) }

        _ ->
            model


{-| A new plan cancels the last search: the hiker goes back to the drawing spot.
-}
changePlan : List ( Float, Float ) -> Model -> Model
changePlan plan model =
    { model | plan = plan, placement = drawingPlacement, replay = Idle }


showFrame : Model -> Model
showFrame model =
    case model.replay of
        Playing { search, elapsed } ->
            case Simulation.frameAt elapsed search of
                Just shown ->
                    { model | placement = shown.placement }

                Nothing ->
                    model

        _ ->
            model


{-| Turns a click on the forest into a plan point, seen from the hiker.
-}
addPlanPoint : Float -> Float -> Model -> Model
addPlanPoint offsetX offsetY model =
    let
        screen =
            Rectangle2d.from
                (Point2d.pixels 0 (toFloat viewportSize.height))
                (Point2d.pixels (toFloat viewportSize.width) 0)

        ray =
            Camera3d.ray (ForestScene.camera model.camera) screen (Point2d.pixels offsetX offsetY)
    in
    case Axis3d.intersectionWithPlane Plane3d.xy ray of
        Just groundPoint ->
            let
                { x, y } =
                    Point3d.toRecord Length.inMeters groundPoint

                drawn =
                    changePlan model.plan model
            in
            changePlan (model.plan ++ [ Forest.toPathFrame drawn.placement ( x, y ) ]) drawn

        Nothing ->
            model


orbit : Float -> Float -> ForestScene.Camera -> ForestScene.Camera
orbit movementX movementY camera =
    { camera
        | azimuthDegrees = camera.azimuthDegrees - movementX * 0.4
        , elevationDegrees = clamp -85 85 (camera.elevationDegrees + movementY * 0.4)
    }


zoom : Float -> ForestScene.Camera -> ForestScene.Camera
zoom deltaY camera =
    { camera | distance = clamp 2 30 (camera.distance * (1 + deltaY * 0.001)) }


encodePoint : ( Float, Float ) -> Encode.Value
encodePoint ( x, y ) =
    Encode.list Encode.float [ x, y ]



-- REPLIES


type Reply
    = Outline (List ( Float, Float ))
    | SearchDone Simulation.Search
    | ProofDone LowerBound.Proof
    | Failure String


applyReply : Decode.Value -> Model -> Model
applyReply value model =
    case Decode.decodeValue replyDecoder value of
        Ok (Outline outline) ->
            { model | outline = outline, trees = Forest.treePositions outline }

        Ok (SearchDone search) ->
            showFrame { model | replay = Playing { search = search, elapsed = 0 } }

        Ok (ProofDone proof) ->
            { model | proof = Browsing (LowerBound.start proof) }

        Ok (Failure error) ->
            { model | error = Just error, replay = Idle, proof = NoProof }

        Err error ->
            { model | error = Just (Decode.errorToString error), replay = Idle, proof = NoProof }


replyDecoder : Decoder Reply
replyDecoder =
    Decode.field "ok" Decode.bool
        |> Decode.andThen
            (\isOk ->
                if isOk then
                    Decode.field "cmd" Decode.string |> Decode.andThen successDecoder

                else
                    Decode.map Failure (Decode.field "error" Decode.string)
            )


successDecoder : String -> Decoder Reply
successDecoder cmd =
    case cmd of
        "forest_outline" ->
            Decode.map Outline (Decode.field "data" (Decode.list vertexDecoder))

        "fit_search" ->
            Decode.map SearchDone (Decode.field "data" Simulation.searchDecoder)

        "lower_bound_proof" ->
            Decode.map ProofDone (Decode.field "data" LowerBound.proofDecoder)

        unknown ->
            Decode.fail ("commande inconnue " ++ unknown)


vertexDecoder : Decoder ( Float, Float )
vertexDecoder =
    Decode.map2 Tuple.pair (Decode.index 0 Decode.float) (Decode.index 1 Decode.float)



-- SUBSCRIPTIONS


subscriptions : Model -> Sub Msg
subscriptions model =
    Sub.batch
        [ backendReply GotReply
        , case model.replay of
            Playing { search, elapsed } ->
                if Simulation.isOver elapsed search then
                    Sub.none

                else
                    Browser.Events.onAnimationFrameDelta Ticked

            _ ->
                Sub.none
        , case model.proof of
            Browsing browse ->
                if browse.isPlaying then
                    Browser.Events.onAnimationFrameDelta ProofTicked

                else
                    Sub.none

            _ ->
                Sub.none
        , if model.isDragging then
            Sub.batch
                [ Browser.Events.onMouseMove
                    (Decode.map2 Dragged
                        (Decode.field "movementX" Decode.float)
                        (Decode.field "movementY" Decode.float)
                    )
                , Browser.Events.onMouseUp (Decode.succeed DragStopped)
                ]

          else
            Sub.none
        ]



-- VIEW


view : Model -> Html Msg
view model =
    div []
        [ viewTabs model.activeView
        , case model.activeView of
            ExplainView ->
                Explain.view model.outline

            SimulationView ->
                viewSimulation model

            LowerBoundView ->
                viewLowerBound model
        ]


viewTabs : ActiveView -> Html Msg
viewTabs activeView =
    let
        tab target caption =
            button
                [ Attributes.classList [ ( "tab", True ), ( "active", activeView == target ) ]
                , Events.onClick (ViewSelected target)
                ]
                [ text caption ]
    in
    div [ Attributes.class "tabs" ]
        [ tab ExplainView "Comprendre le problème"
        , tab SimulationView "Simulation : le fil rentre-t-il ?"
        , tab LowerBoundView "Borne inférieure : la preuve"
        ]


viewSimulation : Model -> Html Msg
viewSimulation model =
    div [ Attributes.class "layout" ]
        [ div [ Attributes.class "panel" ] (viewPlanSection model ++ viewSearchSection model)
        , div
            [ Attributes.class "viewport drawing"
            , Events.onMouseDown DragStarted
            , Events.on "click"
                (Decode.map2 ViewportClicked
                    (Decode.field "offsetX" Decode.float)
                    (Decode.field "offsetY" Decode.float)
                )
            , Events.preventDefaultOn "wheel"
                (Decode.map (\deltaY -> ( Zoomed deltaY, True )) (Decode.field "deltaY" Decode.float))
            ]
            [ ForestScene.view viewportSize
                model.camera
                { outline = model.outline
                , trees = model.trees
                , placement = model.placement
                , waypoints = model.plan
                }
            ]
        ]


viewPlanSection : Model -> List (Html Msg)
viewPlanSection model =
    [ h3 [] [ text "1. Ton plan de marche" ]
    , p [] [ text "Clique dans la forêt : chaque clic ajoute un point au plan, vu depuis le randonneur (boule rouge). Glisser fait tourner la vue, la molette zoome." ]
    , button [ Events.onClick (PlanLoaded Forest.gibbsWaypoints) ] [ text "Plan de Gibbs (longueur 2)" ]
    , button [ Attributes.class "secondary", Events.onClick (PlanLoaded straightWaypoints) ] [ text "Tout droit 2,5" ]
    , button [ Attributes.class "secondary", Events.onClick LastPointRemoved, Attributes.disabled (List.isEmpty model.plan) ] [ text "Retirer le dernier point" ]
    , button [ Attributes.class "secondary", Events.onClick (PlanLoaded []) ] [ text "Effacer" ]
    , p [] [ text ("Longueur du plan : " ++ rounded (Forest.pathLength model.plan)) ]
    , p [ Attributes.class "legend" ] [ text "Orange : chemin dans la forêt. Vert : après la sortie. Tout orange : le randonneur ne sort jamais." ]
    ]


viewSearchSection : Model -> List (Html Msg)
viewSearchSection model =
    [ h3 [] [ text "2. L'ordinateur cherche à le faire rentrer" ]
    , p [] [ text "Il pose ton plan comme un fil de fer rigide, à toutes les positions et dans toutes les directions, et cherche une pose où il tient entièrement dans la forêt." ]
    , button
        [ Events.onClick SearchRequested
        , Attributes.disabled (List.isEmpty model.plan || model.replay == Searching)
        ]
        [ text "Lancer la recherche" ]
    ]
        ++ viewReplay model
        ++ (model.error |> Maybe.map (\error -> [ p [ Attributes.class "error" ] [ text ("Erreur : " ++ error) ] ]) |> Maybe.withDefault [])


viewReplay : Model -> List (Html Msg)
viewReplay model =
    case model.replay of
        Idle ->
            []

        Searching ->
            [ p [] [ text "Calcul…" ] ]

        Playing { search, elapsed } ->
            let
                current =
                    Simulation.frameAt elapsed search
            in
            if Simulation.isOver elapsed search then
                [ viewVerdict search
                , button [ Attributes.class "secondary", Events.onClick ReplayRequested ] [ text "Rejouer la recherche" ]
                ]

            else
                current
                    |> Maybe.map (\shown -> [ p [] [ text (phaseCaption shown.phase) ], p [] [ text (marginCaption shown.margin) ] ])
                    |> Maybe.withDefault []


phaseCaption : Phase -> String
phaseCaption phase =
    case phase of
        Scan ->
            "Étape 1/2 : essai de poses dans toute la forêt…"

        Refine ->
            "Étape 2/2 : la pose la plus serrée est poussée plus profond…"


marginCaption : Float -> String
marginCaption margin =
    if margin < 0 then
        "Marge " ++ rounded margin ++ " : le fil est entièrement dedans."

    else
        "Marge +" ++ rounded margin ++ " : le fil dépasse encore de la forêt."


viewVerdict : Simulation.Search -> Html Msg
viewVerdict search =
    let
        ( headline, detail ) =
            case Simulation.verdict search of
                Fits ->
                    ( "Le fil rentre : plan raté."
                    , "Si le randonneur part de cette pose, il marche tout le plan sans jamais sortir. Il faut un plan qui ne tienne nulle part."
                    )

                NeverFits ->
                    ( "Le fil ne rentre nulle part : plan sûr."
                    , "Au mieux, il touche la lisière. Longueur " ++ rounded search.length ++ " : pas plus court que Gibbs (2)."
                    )

                BeatsGibbs ->
                    ( "Plan sûr et plus court que 2 !"
                    , "Aucune pose trouvée ne le fait rentrer. Ce serait une découverte : vérifie avec un calcul plus fin avant d'y croire."
                    )
    in
    div [ Attributes.class "verdict" ]
        [ p [] [ strong [] [ text headline ] ]
        , p [] [ text detail ]
        ]


rounded : Float -> String
rounded value =
    String.fromFloat (toFloat (round (value * 1000)) / 1000)



-- LOWER BOUND


viewLowerBound : Model -> Html Msg
viewLowerBound model =
    div [ Attributes.class "layout" ]
        [ div [ Attributes.class "panel" ] (viewProofIntro model ++ viewProofControls model)
        , div [ Attributes.class "viewport proof" ]
            [ case model.proof of
                Browsing browse ->
                    LowerBound.current browse
                        |> Maybe.map LowerBoundView.view
                        |> Maybe.withDefault (text "")

                Proving ->
                    p [] [ text "Construction et vérification exacte de la preuve…" ]

                NoProof ->
                    p [] [ text "Choisis une longueur et lance la preuve." ]
            ]
        ]


viewProofIntro : Model -> List (Html Msg)
viewProofIntro model =
    let
        targetButton target =
            button
                [ Attributes.classList [ ( "secondary", target /= model.proofTarget ) ]
                , Events.onClick (ProofTargetChosen target)
                , Attributes.disabled (model.proof == Proving)
                ]
                [ text (String.fromFloat target) ]
    in
    [ h3 [] [ text "Prouver qu'un plan court échoue" ]
    , p [] [ text "Vu du randonneur (point rouge, regard vers la droite), chaque forêt possible est posée autour de lui. Un plan sûr doit sortir de toutes." ]
    , p [] [ text "L'ordinateur choisit quelques forêts et un ordre de sortie. Pour chaque ordre, il calcule le plus court chemin (jaune) qui franchit les bords numérotés dans l'ordre, et un certificat (flèches blanches, longueur ≤ 1) qui prouve qu'aucun chemin plus court n'y arrive." ]
    , p [] [ text "Si le chemin reste coincé dans une autre forêt (rouge), on la rajoute à toutes les places possibles de l'ordre : chaque cas devient un nœud. Quand tous les cas sont fermés, aucun plan plus court que la cible ne sort de partout." ]
    , p [] [ text "Longueur à prouver :" ]
    , div [] (List.map targetButton proofTargets)
    , button [ Events.onClick ProofRequested, Attributes.disabled (model.proof == Proving) ] [ text "Construire la preuve" ]
    ]
        ++ (model.error |> Maybe.map (\error -> [ p [ Attributes.class "error" ] [ text ("Erreur : " ++ error) ] ]) |> Maybe.withDefault [])


viewProofControls : Model -> List (Html Msg)
viewProofControls model =
    case model.proof of
        Browsing browse ->
            let
                count =
                    List.length browse.proof.nodes

                closedCount =
                    List.length (List.filter .isClosed browse.proof.nodes)
            in
            [ div [ Attributes.class "verdict" ]
                [ p [] [ strong [] [ text ("Prouvé et vérifié en arithmétique exacte : tout plan sûr mesure au moins " ++ String.fromFloat browse.proof.target ++ ".") ] ]
                , p [] [ text (String.fromInt count ++ " nœuds, dont " ++ String.fromInt closedCount ++ " fermés ; " ++ String.fromInt browse.proof.placementsUsed ++ " forêts utilisées sur " ++ String.fromInt browse.proof.placementCount ++ ".") ]
                ]
            , div []
                [ button [ Attributes.class "secondary", Events.onClick (ProofNodeChosen 0) ] [ text "⏮" ]
                , button [ Attributes.class "secondary", Events.onClick (ProofNodeChosen (browse.index - 1)) ] [ text "◀" ]
                , button [ Events.onClick ProofPlayToggled ]
                    [ text
                        (if browse.isPlaying then
                            "Pause"

                         else
                            "Lecture"
                        )
                    ]
                , button [ Attributes.class "secondary", Events.onClick (ProofNodeChosen (browse.index + 1)) ] [ text "▶" ]
                , button [ Attributes.class "secondary", Events.onClick (ProofNodeChosen (count - 1)) ] [ text "⏭" ]
                ]
            , Html.input
                [ Attributes.type_ "range"
                , Attributes.min "0"
                , Attributes.max (String.fromInt (count - 1))
                , Attributes.value (String.fromInt browse.index)
                , Attributes.class "proof-slider"
                , Events.onInput (String.toInt >> Maybe.withDefault 0 >> ProofNodeChosen)
                ]
                []
            , p [] [ text ("Nœud " ++ String.fromInt (browse.index + 1) ++ " / " ++ String.fromInt count) ]
            ]
                ++ (LowerBound.current browse |> Maybe.map (viewNodeCaption browse.proof.target) |> Maybe.withDefault [])

        _ ->
            []


viewNodeCaption : Float -> LowerBound.NodeView -> List (Html Msg)
viewNodeCaption target node =
    let
        visitCount =
            List.length node.forests
    in
    [ p [] [ text (String.fromInt visitCount ++ " forêt(s) à quitter dans l'ordre. Plus court chemin : " ++ rounded (Forest.pathLength node.waypoints) ++ ". Certificat : ≥ " ++ rounded node.bound ++ ".") ]
    , p []
        [ text
            (if node.isClosed then
                "Fermé : le certificat atteint " ++ String.fromFloat target ++ ", tout chemin qui sort de ces forêts dans cet ordre est au moins aussi long."

             else
                "Ouvert : le chemin jaune reste dans la forêt rouge. On l'insère à chacune des " ++ String.fromInt (visitCount + 1) ++ " places, par chacun des 3 bords : " ++ String.fromInt (3 * (visitCount + 1)) ++ " nouveaux nœuds."
            )
        ]
    ]
