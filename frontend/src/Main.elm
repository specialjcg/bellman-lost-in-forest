port module Main exposing (main)

{-| Placement space `(x, y, θ)` of the 80-80-20 forest, coloured by the escape
margin of a path.
-}

import Browser
import Browser.Events
import Cloud exposing (Sample)
import Color
import Forest
import ForestScene
import Html exposing (Html, button, div, input, label, span, text)
import Html.Attributes as Attributes
import Html.Events as Events
import Json.Decode as Decode exposing (Decoder)
import Json.Encode as Encode
import Scene


port callBackend : { cmd : String, payload : Encode.Value } -> Cmd msg


port backendReply : (Decode.Value -> msg) -> Sub msg


viewportSize : { width : Int, height : Int }
viewportSize =
    { width = 980, height = 800 }


tightCount : Int
tightCount =
    40


type ActiveView
    = ForestView
    | PlacementView


type alias Model =
    { activeView : ActiveView
    , forestCamera : Scene.Camera
    , trees : List ( Float, Float )
    , placement : Forest.Placement
    , margin : Maybe Float
    , isMarginPending : Bool
    , isSpinning : Bool
    , samples : List Sample
    , tight : List Sample
    , outline : List ( Float, Float )
    , entities : Scene.Entities
    , camera : Scene.Camera
    , isDragging : Bool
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
    | EscapingToggled Bool
    | WaypointsChanged String
    | PositionsChanged String
    | AnglesChanged String
    | ReloadRequested
    | ViewSelected ActiveView
    | PlacementXChanged String
    | PlacementYChanged String
    | PlacementThetaChanged String
    | TightPicked Sample
    | SpinToggled Bool
    | Spun Float


main : Program () Model Msg
main =
    Browser.element { init = init, update = update, view = view, subscriptions = subscriptions }


init : () -> ( Model, Cmd Msg )
init _ =
    let
        model =
            { activeView = ForestView
            , forestCamera = { azimuthDegrees = -90, elevationDegrees = 55, distance = 5.5 }
            , trees = []
            , placement = { x = 0, y = 0.42, theta = 0 }
            , margin = Nothing
            , isMarginPending = False
            , isSpinning = False
            , samples = []
            , tight = []
            , outline = []
            , entities = []
            , camera = { azimuthDegrees = -60, elevationDegrees = 25, distance = 9 }
            , isDragging = False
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
        , requestMargin model
        ]
    )


{-| Waypoints typed by the user, Gibbs' path when blank or unreadable.
-}
pathWaypoints : Model -> List ( Float, Float )
pathWaypoints model =
    case Cloud.parseWaypoints model.waypointsText of
        Just [] ->
            Forest.gibbsWaypoints

        Just waypoints ->
            waypoints

        Nothing ->
            Forest.gibbsWaypoints


requestMargin : Model -> Cmd Msg
requestMargin model =
    callBackend
        { cmd = "escape_margin"
        , payload =
            Encode.object
                [ ( "waypoints", encodeWaypoints (pathWaypoints model) )
                , ( "x", Encode.float model.placement.x )
                , ( "y", Encode.float model.placement.y )
                , ( "theta", Encode.float model.placement.theta )
                ]
        }


movePlacement : (Forest.Placement -> Forest.Placement) -> Model -> ( Model, Cmd Msg )
movePlacement change model =
    let
        moved =
            { model | placement = change model.placement }
    in
    if model.isMarginPending then
        ( moved, Cmd.none )

    else
        ( { moved | isMarginPending = True }, requestMargin moved )


withFloat : String -> (Float -> Forest.Placement -> Forest.Placement) -> Model -> ( Model, Cmd Msg )
withFloat textValue change model =
    case String.toFloat textValue of
        Just value ->
            movePlacement (change value) model

        Nothing ->
            ( model, Cmd.none )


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


encodeWaypoints : List ( Float, Float ) -> Encode.Value
encodeWaypoints waypoints =
    if List.isEmpty waypoints then
        Encode.null

    else
        Encode.list (\( x, y ) -> Encode.list Encode.float [ x, y ]) waypoints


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


update : Msg -> Model -> ( Model, Cmd Msg )
update msg model =
    case msg of
        GotReply value ->
            ( applyReply value model, Cmd.none )

        DragStarted ->
            ( { model | isDragging = True }, Cmd.none )

        DragStopped ->
            ( { model | isDragging = False }, Cmd.none )

        Dragged movementX movementY ->
            ( updateCamera (orbit movementX movementY) model, Cmd.none )

        Zoomed deltaY ->
            ( updateCamera (zoom deltaY) model, Cmd.none )

        ViewSelected activeView ->
            ( { model | activeView = activeView }, Cmd.none )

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
                    ( { model | status = "Calcul…", isMarginPending = True }
                    , Cmd.batch [ requestCloud model, requestMargin model ]
                    )

                Nothing ->
                    ( { model | status = "Chemin illisible : format x,y;x,y" }, Cmd.none )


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
        ForestView ->
            { model | forestCamera = change model.forestCamera }

        PlacementView ->
            { model | camera = change model.camera }


orbit : Float -> Float -> Scene.Camera -> Scene.Camera
orbit movementX movementY camera =
    { camera
        | azimuthDegrees = camera.azimuthDegrees - movementX * 0.4
        , elevationDegrees = clamp -85 85 (camera.elevationDegrees + movementY * 0.4)
    }


zoom : Float -> Scene.Camera -> Scene.Camera
zoom deltaY camera =
    { camera | distance = clamp 2 30 (camera.distance * (1 + deltaY * 0.001)) }


type Reply
    = Outline (List ( Float, Float ))
    | Tight (List Sample)
    | CloudSamples (List Sample)
    | Margin Float
    | Failure String


applyReply : Decode.Value -> Model -> Model
applyReply value model =
    case Decode.decodeValue replyDecoder value of
        Ok (Outline outline) ->
            rebuild { model | outline = outline, trees = Forest.treePositions outline }

        Ok (Tight tight) ->
            rebuild { model | tight = tight }

        Ok (Margin margin) ->
            { model | margin = Just margin, isMarginPending = False }

        Ok (CloudSamples samples) ->
            rebuild { model | samples = samples, status = summary samples }

        Ok (Failure error) ->
            { model | status = "Erreur : " ++ error, isMarginPending = False }

        Err error ->
            { model | status = "Réponse illisible : " ++ Decode.errorToString error }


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

        unknown ->
            Decode.fail ("commande inconnue " ++ unknown)


vertexDecoder : Decoder ( Float, Float )
vertexDecoder =
    Decode.map2 Tuple.pair (Decode.index 0 Decode.float) (Decode.index 1 Decode.float)


subscriptions : Model -> Sub Msg
subscriptions model =
    Sub.batch
        [ backendReply GotReply
        , if model.isSpinning && model.activeView == ForestView then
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


view : Model -> Html Msg
view model =
    div []
        [ viewTabs model.activeView
        , div [ Attributes.class "layout" ]
            [ case model.activeView of
                ForestView ->
                    viewForestPanel model

                PlacementView ->
                    viewPanel model
            , div
                [ Attributes.class "viewport"
                , Events.onMouseDown DragStarted
                , Events.preventDefaultOn "wheel"
                    (Decode.map (\deltaY -> ( Zoomed deltaY, True )) (Decode.field "deltaY" Decode.float))
                ]
                [ case model.activeView of
                    ForestView ->
                        ForestScene.view viewportSize
                            model.forestCamera
                            { outline = model.outline
                            , trees = model.trees
                            , placement = model.placement
                            , waypoints = pathWaypoints model
                            }

                    PlacementView ->
                        Scene.view viewportSize model.camera model.entities
                ]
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
        [ tab ForestView "Forêt et chemin"
        , tab PlacementView "Espace des placements (x, y, θ)"
        ]


viewForestPanel : Model -> Html Msg
viewForestPanel model =
    let
        slider caption onChange ( low, high ) value =
            label []
                [ text (caption ++ " : " ++ String.fromFloat (toFloat (round (value * 1000)) / 1000))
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
        [ Html.h3 [] [ text "Le randonneur" ]
        , label []
            [ text "Chemin (x,y;x,y) — vide : Gibbs, longueur 2"
            , input [ Attributes.type_ "text", Attributes.value model.waypointsText, Events.onInput WaypointsChanged ] []
            ]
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
                "Il sort ✔ (dépasse le bord de " ++ String.fromFloat (toFloat (round (value * 1000)) / 1000) ++ ")"

            else
                "Piégé ✘ (reste à " ++ String.fromFloat (toFloat (round (-value * 1000)) / 1000) ++ " du bord)"


viewPanel : Model -> Html Msg
viewPanel model =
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
