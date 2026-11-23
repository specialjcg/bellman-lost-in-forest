port module Main exposing (main)

{-| Bellman's lost hiker in the 80-80-20 forest: a game (draw a plan that
always escapes, shorter than Gibbs'), a free explorer, and the placement space.
-}

import Axis3d
import Browser
import Browser.Events
import Camera3d
import Cloud exposing (Sample)
import Color
import Explain
import Forest
import ForestScene
import Game
import Html exposing (Html, button, div, input, label, p, span, text)
import Html.Attributes as Attributes
import Html.Events as Events
import Json.Decode as Decode exposing (Decoder)
import Json.Encode as Encode
import Length
import Plane3d
import Point2d
import Point3d
import Rectangle2d
import Scene


port callBackend : { cmd : String, payload : Encode.Value } -> Cmd msg


port backendReply : (Decode.Value -> msg) -> Sub msg


viewportSize : { width : Int, height : Int }
viewportSize =
    { width = 980, height = 800 }


tightCount : Int
tightCount =
    40


{-| Pointer travel (pixels) below which a press counts as a click, not a drag.
-}
clickTolerance : Float
clickTolerance =
    4


type ActiveView
    = GameView
    | ExplainView
    | ExploreView
    | PlacementView


type alias Model =
    { activeView : ActiveView
    , forestCamera : Scene.Camera
    , trees : List ( Float, Float )
    , placement : Forest.Placement
    , margin : Maybe Float
    , isMarginPending : Bool
    , isSpinning : Bool
    , plan : List ( Float, Float )
    , judgement : Maybe Game.Judgement
    , isJudging : Bool
    , scoreboard : List Game.Attempt
    , samples : List Sample
    , tight : List Sample
    , outline : List ( Float, Float )
    , entities : Scene.Entities
    , camera : Scene.Camera
    , isDragging : Bool
    , dragTravel : Float
    , showEscaping : Bool
    , waypointsText : String
    , positions : Int
    , angles : Int
    , status : String
    }


type Msg
    = GotReply Decode.Value
    | DragStarted
    | DragStopped
    | Dragged Float Float
    | Zoomed Float
    | ViewportClicked Float Float
    | ViewSelected ActiveView
    | EscapingToggled Bool
    | WaypointsChanged String
    | PositionsChanged String
    | AnglesChanged String
    | ReloadRequested
    | PlacementXChanged String
    | PlacementYChanged String
    | PlacementThetaChanged String
    | TightPicked Sample
    | SpinToggled Bool
    | Spun Float
    | LastPointRemoved
    | PlanCleared
    | GibbsPlanLoaded
    | JudgeRequested
    | WorstShown Sample
    | AttemptReloaded Game.Attempt


main : Program () Model Msg
main =
    Browser.element { init = init, update = update, view = view, subscriptions = subscriptions }


init : () -> ( Model, Cmd Msg )
init _ =
    let
        model =
            { activeView = GameView
            , forestCamera = { azimuthDegrees = -90, elevationDegrees = 55, distance = 5.5 }
            , trees = []
            , placement = { x = 0, y = 0.42, theta = 0 }
            , margin = Nothing
            , isMarginPending = False
            , isSpinning = False
            , plan = []
            , judgement = Nothing
            , isJudging = False
            , scoreboard = []
            , samples = []
            , tight = []
            , outline = []
            , entities = []
            , camera = { azimuthDegrees = -60, elevationDegrees = 25, distance = 9 }
            , isDragging = False
            , dragTravel = 0
            , showEscaping = False
            , waypointsText = ""
            , positions = 24
            , angles = 120
            , status = "Chargement…"
            }
    in
    ( model
    , Cmd.batch
        [ callBackend { cmd = "forest_outline", payload = Encode.object [] }
        , callBackend { cmd = "gibbs_tight", payload = Encode.object [ ( "count", Encode.int tightCount ) ] }
        , requestCloud model
        ]
    )



-- PATHS


{-| The path shown and measured in the current tab: the drawn plan in the
game, the typed path (Gibbs' when blank) elsewhere.
-}
activeWaypoints : Model -> List ( Float, Float )
activeWaypoints model =
    case model.activeView of
        GameView ->
            model.plan

        _ ->
            typedWaypoints model


typedWaypoints : Model -> List ( Float, Float )
typedWaypoints model =
    case Cloud.parseWaypoints model.waypointsText of
        Just [] ->
            Forest.gibbsWaypoints

        Just waypoints ->
            waypoints

        Nothing ->
            Forest.gibbsWaypoints


encodeWaypoints : List ( Float, Float ) -> Encode.Value
encodeWaypoints waypoints =
    if List.isEmpty waypoints then
        Encode.null

    else
        Encode.list (\( x, y ) -> Encode.list Encode.float [ x, y ]) waypoints



-- BACKEND REQUESTS


requestCloud : Model -> Cmd Msg
requestCloud model =
    case Cloud.parseWaypoints model.waypointsText of
        Just waypoints ->
            callBackend
                { cmd = "placement_cloud"
                , payload =
                    Encode.object
                        [ ( "waypoints", encodeWaypoints waypoints )
                        , ( "positions", Encode.int model.positions )
                        , ( "angles", Encode.int model.angles )
                        ]
                }

        Nothing ->
            Cmd.none


{-| Asks for the escape margin of the current placement; skipped while the
game plan is empty (nothing to measure yet).
-}
requestMargin : Model -> ( Model, Cmd Msg )
requestMargin model =
    let
        waypoints =
            activeWaypoints model
    in
    if List.isEmpty waypoints then
        ( { model | margin = Nothing }, Cmd.none )

    else if model.isMarginPending then
        ( model, Cmd.none )

    else
        ( { model | isMarginPending = True }
        , callBackend
            { cmd = "escape_margin"
            , payload =
                Encode.object
                    [ ( "waypoints", encodeWaypoints waypoints )
                    , ( "x", Encode.float model.placement.x )
                    , ( "y", Encode.float model.placement.y )
                    , ( "theta", Encode.float model.placement.theta )
                    ]
            }
        )


requestJudgement : Model -> ( Model, Cmd Msg )
requestJudgement model =
    if List.isEmpty model.plan then
        ( model, Cmd.none )

    else
        ( { model | isJudging = True }
        , callBackend { cmd = "judge_path", payload = Encode.object [ ( "waypoints", encodeWaypoints model.plan ) ] }
        )



-- UPDATE


update : Msg -> Model -> ( Model, Cmd Msg )
update msg model =
    case msg of
        GotReply value ->
            applyReply value model

        DragStarted ->
            ( { model | isDragging = True, dragTravel = 0 }, Cmd.none )

        DragStopped ->
            ( { model | isDragging = False }, Cmd.none )

        Dragged movementX movementY ->
            ( updateCamera (orbit movementX movementY) { model | dragTravel = model.dragTravel + abs movementX + abs movementY }
            , Cmd.none
            )

        Zoomed deltaY ->
            ( updateCamera (zoom deltaY) model, Cmd.none )

        ViewportClicked offsetX offsetY ->
            if model.activeView == GameView && model.dragTravel < clickTolerance then
                addPlanPoint offsetX offsetY model

            else
                ( model, Cmd.none )

        ViewSelected activeView ->
            requestMargin { model | activeView = activeView, margin = Nothing, isSpinning = False }

        EscapingToggled isShown ->
            ( rebuild { model | showEscaping = isShown }, Cmd.none )

        WaypointsChanged textValue ->
            ( { model | waypointsText = textValue }, Cmd.none )

        PositionsChanged textValue ->
            ( { model | positions = String.toInt textValue |> Maybe.withDefault model.positions }, Cmd.none )

        AnglesChanged textValue ->
            ( { model | angles = String.toInt textValue |> Maybe.withDefault model.angles }, Cmd.none )

        ReloadRequested ->
            case Cloud.parseWaypoints model.waypointsText of
                Just _ ->
                    let
                        ( measured, marginCmd ) =
                            requestMargin { model | status = "Calcul…" }
                    in
                    ( measured, Cmd.batch [ requestCloud model, marginCmd ] )

                Nothing ->
                    ( { model | status = "Chemin illisible : format x,y;x,y" }, Cmd.none )

        PlacementXChanged textValue ->
            withFloat textValue (\value placement -> { placement | x = value }) model

        PlacementYChanged textValue ->
            withFloat textValue (\value placement -> { placement | y = value }) model

        PlacementThetaChanged textValue ->
            withFloat textValue (\value placement -> { placement | theta = value }) model

        TightPicked sample ->
            movePlacement (\_ -> { x = sample.x, y = sample.y, theta = sample.theta }) { model | isSpinning = False }

        SpinToggled isSpinning ->
            ( { model | isSpinning = isSpinning }, Cmd.none )

        Spun milliseconds ->
            movePlacement
                (\placement -> { placement | theta = wrapTurn (placement.theta + milliseconds * spinSpeed) })
                model

        LastPointRemoved ->
            changePlan (List.take (List.length model.plan - 1) model.plan) model

        PlanCleared ->
            changePlan [] model

        GibbsPlanLoaded ->
            changePlan Forest.gibbsWaypoints model

        JudgeRequested ->
            requestJudgement model

        WorstShown sample ->
            movePlacement (\_ -> { x = sample.x, y = sample.y, theta = sample.theta }) { model | isSpinning = False }

        AttemptReloaded attempt ->
            changePlan attempt.plan model
                |> Tuple.mapFirst (\reloaded -> { reloaded | judgement = Just attempt.judgement })


{-| Turns a click on the forest view into a plan point, seen from the hiker.
-}
addPlanPoint : Float -> Float -> Model -> ( Model, Cmd Msg )
addPlanPoint offsetX offsetY model =
    let
        screen =
            Rectangle2d.from
                (Point2d.pixels 0 (toFloat viewportSize.height))
                (Point2d.pixels (toFloat viewportSize.width) 0)

        ray =
            Camera3d.ray (ForestScene.camera model.forestCamera) screen (Point2d.pixels offsetX offsetY)
    in
    case Axis3d.intersectionWithPlane Plane3d.xy ray of
        Just groundPoint ->
            let
                { x, y } =
                    Point3d.toRecord Length.inMeters groundPoint
            in
            changePlan (model.plan ++ [ Forest.toPathFrame model.placement ( x, y ) ]) model

        Nothing ->
            ( model, Cmd.none )


changePlan : List ( Float, Float ) -> Model -> ( Model, Cmd Msg )
changePlan plan model =
    requestMargin { model | plan = plan, judgement = Nothing, margin = Nothing, isMarginPending = False }


movePlacement : (Forest.Placement -> Forest.Placement) -> Model -> ( Model, Cmd Msg )
movePlacement change model =
    requestMargin { model | placement = change model.placement }


withFloat : String -> (Float -> Forest.Placement -> Forest.Placement) -> Model -> ( Model, Cmd Msg )
withFloat textValue change model =
    case String.toFloat textValue of
        Just value ->
            movePlacement (change value) model

        Nothing ->
            ( model, Cmd.none )


rebuild : Model -> Model
rebuild model =
    { model
        | entities =
            Scene.build
                { samples = model.samples
                , tight = model.tight
                , outline = model.outline
                , showEscaping = model.showEscaping
                }
    }


{-| Radians per millisecond of the automatic rotation: one turn in 20 s.
-}
spinSpeed : Float
spinSpeed =
    2 * pi / 20000


wrapTurn : Float -> Float
wrapTurn angle =
    angle - 2 * pi * toFloat (floor (angle / (2 * pi)))


updateCamera : (Scene.Camera -> Scene.Camera) -> Model -> Model
updateCamera change model =
    case model.activeView of
        PlacementView ->
            { model | camera = change model.camera }

        _ ->
            { model | forestCamera = change model.forestCamera }


orbit : Float -> Float -> Scene.Camera -> Scene.Camera
orbit movementX movementY camera =
    { camera
        | azimuthDegrees = camera.azimuthDegrees - movementX * 0.4
        , elevationDegrees = clamp -85 85 (camera.elevationDegrees + movementY * 0.4)
    }


zoom : Float -> Scene.Camera -> Scene.Camera
zoom deltaY camera =
    { camera | distance = clamp 2 30 (camera.distance * (1 + deltaY * 0.001)) }



-- REPLIES


type Reply
    = Outline (List ( Float, Float ))
    | Tight (List Sample)
    | CloudSamples (List Sample)
    | Margin Float
    | Judged Game.Judgement
    | Failure String


applyReply : Decode.Value -> Model -> ( Model, Cmd Msg )
applyReply value model =
    case Decode.decodeValue replyDecoder value of
        Ok (Outline outline) ->
            ( rebuild { model | outline = outline, trees = Forest.treePositions outline }, Cmd.none )

        Ok (Tight tight) ->
            ( rebuild { model | tight = tight }, Cmd.none )

        Ok (CloudSamples samples) ->
            ( rebuild { model | samples = samples, status = summary samples }, Cmd.none )

        Ok (Margin margin) ->
            ( { model | margin = Just margin, isMarginPending = False }, Cmd.none )

        Ok (Judged judgement) ->
            ( { model
                | judgement = Just judgement
                , isJudging = False
                , scoreboard = Game.recordAttempt { plan = model.plan, judgement = judgement } model.scoreboard
              }
            , Cmd.none
            )

        Ok (Failure error) ->
            ( { model | status = "Erreur : " ++ error, isMarginPending = False, isJudging = False }, Cmd.none )

        Err error ->
            ( { model | status = "Réponse illisible : " ++ Decode.errorToString error }, Cmd.none )


summary : List Sample -> String
summary samples =
    let
        trappedCount =
            List.length (List.filter (\sample -> sample.margin < 0) samples)
    in
    String.fromInt (List.length samples)
        ++ " placements\n"
        ++ String.fromInt trappedCount
        ++ " où le chemin reste piégé"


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
    let
        data =
            Decode.field "data"
    in
    case cmd of
        "forest_outline" ->
            Decode.map Outline (data (Decode.list vertexDecoder))

        "gibbs_tight" ->
            Decode.map Tight (data (Decode.list Cloud.sampleDecoder))

        "placement_cloud" ->
            Decode.map CloudSamples (data (Decode.list Cloud.sampleDecoder))

        "escape_margin" ->
            Decode.map Margin (data Decode.float)

        "judge_path" ->
            Decode.map Judged (data Game.judgementDecoder)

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
        , if model.isSpinning && model.activeView /= PlacementView then
            Browser.Events.onAnimationFrameDelta Spun

          else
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

            _ ->
                viewWorkspace model
        ]


viewWorkspace : Model -> Html Msg
viewWorkspace model =
    div [ Attributes.class "layout" ]
        [ case model.activeView of
            PlacementView ->
                viewPlacementPanel model

            GameView ->
                viewGamePanel model

            _ ->
                viewExplorePanel model
        , div
            [ Attributes.classList [ ( "viewport", True ), ( "drawing", model.activeView == GameView ) ]
            , Events.onMouseDown DragStarted
            , Events.on "click"
                (Decode.map2 ViewportClicked
                    (Decode.field "offsetX" Decode.float)
                    (Decode.field "offsetY" Decode.float)
                )
            , Events.preventDefaultOn "wheel"
                (Decode.map (\deltaY -> ( Zoomed deltaY, True )) (Decode.field "deltaY" Decode.float))
            ]
            [ case model.activeView of
                PlacementView ->
                    Scene.view viewportSize model.camera model.entities

                _ ->
                    ForestScene.view viewportSize
                        model.forestCamera
                        { outline = model.outline
                        , trees = model.trees
                        , placement = model.placement
                        , waypoints = activeWaypoints model
                        }
            ]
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
        , tab GameView "Jeu : battre Gibbs"
        , tab ExploreView "Explorer un chemin"
        , tab PlacementView "Espace des placements (x, y, θ)"
        ]


rounded : Float -> String
rounded value =
    String.fromFloat (toFloat (round (value * 1000)) / 1000)


viewGamePanel : Model -> Html Msg
viewGamePanel model =
    let
        length =
            Forest.pathLength model.plan
    in
    div [ Attributes.class "panel" ]
        [ Html.h3 [] [ text "Jeu : battre Gibbs" ]
        , p [ Attributes.class "rules" ]
            [ text "Le randonneur (boule rouge) est perdu : il ne sait ni où il est dans la forêt, ni dans quelle direction il regarde. Il suivra ton plan à l'aveugle." ]
        , p [ Attributes.class "rules" ]
            [ text "Clique dans la forêt pour tracer son plan, point par point, depuis la boule rouge. Le plan doit le faire sortir dans toutes les situations possibles. Gibbs y arrive avec un plan de longueur 2 : fais plus court !" ]
        , div [ Attributes.class "length" ]
            [ text ("Longueur de ton plan : " ++ rounded length ++ "  (Gibbs : 2)") ]
        , div [ Attributes.class "tight-buttons" ]
            [ button [ Attributes.class "secondary", Events.onClick LastPointRemoved ] [ text "Annuler le point" ]
            , button [ Attributes.class "secondary", Events.onClick PlanCleared ] [ text "Tout effacer" ]
            ]
        , button [ Attributes.class "secondary", Events.onClick GibbsPlanLoaded ] [ text "Voir le plan de Gibbs" ]
        , button
            [ Events.onClick JudgeRequested, Attributes.disabled (List.isEmpty model.plan || model.isJudging) ]
            [ text
                (if model.isJudging then
                    "Vérification…"

                 else
                    "Vérifier dans toutes les situations"
                )
            ]
        , viewJudgement model.judgement
        , viewHereAndNow model
        , viewScoreboard model.scoreboard
        ]


viewJudgement : Maybe Game.Judgement -> Html Msg
viewJudgement maybeJudgement =
    case maybeJudgement of
        Nothing ->
            text ""

        Just judgement ->
            case judgement.worst of
                Just worst ->
                    div [ Attributes.class "verdict lost" ]
                        [ div []
                            [ text
                                ("✘ Piégé dans "
                                    ++ String.fromInt judgement.trappedCount
                                    ++ " situations sur "
                                    ++ String.fromInt judgement.placementCount
                                    ++ "."
                                )
                            ]
                        , button [ Attributes.class "secondary", Events.onClick (WorstShown worst) ]
                            [ text "Montrer la pire situation" ]
                        ]

                Nothing ->
                    div [ Attributes.class "verdict won" ]
                        [ text
                            ("✔ Sort dans les "
                                ++ String.fromInt judgement.placementCount
                                ++ " situations testées, longueur "
                                ++ rounded judgement.length
                                ++ ". "
                                ++ (if Game.beatsGibbs judgement then
                                        "Plus court que Gibbs ! À confirmer sur une grille plus fine."

                                    else
                                        "Mais Gibbs fait aussi bien ou mieux (2)."
                                   )
                            )
                        ]


viewHereAndNow : Model -> Html Msg
viewHereAndNow model =
    div []
        [ Html.label [ Attributes.style "flex-direction" "row", Attributes.style "gap" "6px" ]
            [ input [ Attributes.type_ "checkbox", Attributes.checked model.isSpinning, Events.onCheck SpinToggled ] []
            , text "Faire tourner le randonneur"
            ]
        , div [ Attributes.class "status" ] [ text ("Ici : " ++ verdict model.margin) ]
        ]


viewScoreboard : List Game.Attempt -> Html Msg
viewScoreboard board =
    if List.isEmpty board then
        text ""

    else
        div [ Attributes.class "scoreboard" ]
            (div [ Attributes.class "status" ] [ text "Tes essais (clic : recharger)" ]
                :: List.map viewAttempt board
            )


viewAttempt : Game.Attempt -> Html Msg
viewAttempt attempt =
    let
        outcome =
            if attempt.judgement.trappedCount == 0 then
                "✔"

            else
                "✘ " ++ String.fromInt attempt.judgement.trappedCount
    in
    button [ Attributes.class "secondary attempt", Events.onClick (AttemptReloaded attempt) ]
        [ text (outcome ++ "  longueur " ++ rounded attempt.judgement.length) ]


viewExplorePanel : Model -> Html Msg
viewExplorePanel model =
    let
        slider caption onChange ( low, high ) value =
            label []
                [ text (caption ++ " : " ++ rounded value)
                , input
                    [ Attributes.type_ "range"
                    , Attributes.min (String.fromFloat low)
                    , Attributes.max (String.fromFloat high)
                    , Attributes.step "0.005"
                    , Attributes.value (String.fromFloat value)
                    , Events.onInput onChange
                    ]
                    []
                ]

        tightButton index sample =
            button [ Attributes.class "secondary", Events.onClick (TightPicked sample) ]
                [ text ("Serré n°" ++ String.fromInt (index + 1)) ]
    in
    div [ Attributes.class "panel" ]
        [ Html.h3 [] [ text "Explorer un chemin" ]
        , label []
            [ text "Chemin (x,y;x,y) — vide : Gibbs, longueur 2"
            , input [ Attributes.type_ "text", Attributes.value model.waypointsText, Events.onInput WaypointsChanged ] []
            ]
        , button [ Events.onClick ReloadRequested ] [ text "Appliquer" ]
        , slider "Départ x" PlacementXChanged ( -0.5, 0.5 ) model.placement.x
        , slider "Départ y" PlacementYChanged ( 0, 2.84 ) model.placement.y
        , slider "Orientation θ" PlacementThetaChanged ( 0, 2 * pi ) model.placement.theta
        , Html.label [ Attributes.style "flex-direction" "row", Attributes.style "gap" "6px" ]
            [ input [ Attributes.type_ "checkbox", Attributes.checked model.isSpinning, Events.onCheck SpinToggled ] []
            , text "Faire tourner le randonneur"
            ]
        , div [ Attributes.class "status" ] [ text "Placements où Gibbs sort de justesse :" ]
        , div [ Attributes.class "tight-buttons" ] (List.indexedMap tightButton (List.take 6 model.tight))
        , div [ Attributes.class "verdict" ] [ text (verdict model.margin) ]
        , div [ Attributes.class "status" ]
            [ text "Orange : dans la forêt · vert : sorti\nPoint rouge : départ du randonneur\nGlisser : tourner · molette : zoom" ]
        ]


verdict : Maybe Float -> String
verdict margin =
    case margin of
        Nothing ->
            "…"

        Just value ->
            if value >= 0 then
                "il sort ✔ (dépasse le bord de " ++ rounded value ++ ")"

            else
                "piégé ✘ (reste à " ++ rounded -value ++ " du bord)"


viewPlacementPanel : Model -> Html Msg
viewPlacementPanel model =
    div [ Attributes.class "panel" ]
        [ Html.h3 [] [ text "Espace des placements" ]
        , label []
            [ text "Chemin (x,y;x,y) — vide : Gibbs"
            , input [ Attributes.type_ "text", Attributes.value model.waypointsText, Events.onInput WaypointsChanged ] []
            ]
        , label []
            [ text "Subdivision des positions (≤ 60)"
            , input [ Attributes.type_ "number", Attributes.value (String.fromInt model.positions), Events.onInput PositionsChanged ] []
            ]
        , label []
            [ text "Nombre de rotations (≤ 720)"
            , input [ Attributes.type_ "number", Attributes.value (String.fromInt model.angles), Events.onInput AnglesChanged ] []
            ]
        , button [ Events.onClick ReloadRequested ] [ text "Recalculer" ]
        , Html.label [ Attributes.style "flex-direction" "row", Attributes.style "gap" "6px" ]
            [ input [ Attributes.type_ "checkbox", Attributes.checked model.showEscaping, Events.onCheck EscapingToggled ] []
            , text "Afficher les placements où il sort"
            ]
        , viewLegend
        , div [ Attributes.class "status" ] [ text model.status ]
        , div [ Attributes.class "status" ] [ text "Glisser : tourner · molette : zoom\nAxes : x, y du départ ; vertical : rotation θ" ]
        ]


viewLegend : Html Msg
viewLegend =
    let
        entry color caption =
            div [] [ span [ Attributes.class "swatch", Attributes.style "background" (Color.toCssString color) ] [], text caption ]
    in
    div [ Attributes.class "legend" ]
        [ entry (Scene.classColor 0) "piégé, profond (> 0,3)"
        , entry (Scene.classColor 3) "piégé, à peine"
        , entry (Scene.classColor 4) "sort de justesse (< 0,02)"
        , entry (Scene.classColor 7) "sort largement"
        , entry (Color.rgb255 242 201 76) "placements serrés de Gibbs"
        ]
