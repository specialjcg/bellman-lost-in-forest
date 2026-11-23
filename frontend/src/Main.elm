port module Main exposing (main)

{-| Two tabs: the explanation, and the simulation where the computer tries
to lay the drawn plan, as a rigid wire, strictly inside the forest.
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
      , isDragging = False
      , dragTravel = 0
      , error = Nothing
      }
    , callBackend { cmd = "forest_outline", payload = Encode.object [] }
    )



-- UPDATE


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
    | Failure String


applyReply : Decode.Value -> Model -> Model
applyReply value model =
    case Decode.decodeValue replyDecoder value of
        Ok (Outline outline) ->
            { model | outline = outline, trees = Forest.treePositions outline }

        Ok (SearchDone search) ->
            showFrame { model | replay = Playing { search = search, elapsed = 0 } }

        Ok (Failure error) ->
            { model | error = Just error, replay = Idle }

        Err error ->
            { model | error = Just (Decode.errorToString error), replay = Idle }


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
