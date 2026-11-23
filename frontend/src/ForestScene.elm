module ForestScene exposing (Camera, WorldCoordinates, camera, view)

{-| The 80-80-20 forest seen from above: ground, trees, the hiker and the
path, orange while inside the forest and green once out.
-}

import Angle
import Camera3d
import Color exposing (Color)
import Cone3d
import Cylinder3d
import Direction3d
import Forest exposing (Placement)
import Html exposing (Html)
import Length exposing (Meters)
import Pixels
import Point3d exposing (Point3d)
import Scene3d exposing (Entity)
import Scene3d.Material as Material
import Sphere3d
import Triangle3d


type WorldCoordinates
    = WorldCoordinates


{-| Orbit around the forest, in degrees and meters.
-}
type alias Camera =
    { azimuthDegrees : Float
    , elevationDegrees : Float
    , distance : Float
    }


type alias Entities =
    List (Entity WorldCoordinates)


groundColor : Color
groundColor =
    Color.rgb255 92 120 60


meadowColor : Color
meadowColor =
    Color.rgb255 170 190 120


trunkColor : Color
trunkColor =
    Color.rgb255 110 75 45


crownColor : Color
crownColor =
    Color.rgb255 30 95 45


insideColor : Color
insideColor =
    Color.rgb255 245 140 40


outsideColor : Color
outsideColor =
    Color.rgb255 120 230 90


hikerColor : Color
hikerColor =
    Color.rgb255 220 40 40


pathRadius : Float
pathRadius =
    0.014


pathHeight : Float
pathHeight =
    0.012


at : Float -> ( Float, Float ) -> Point3d Meters WorldCoordinates
at height ( x, y ) =
    Point3d.meters x y height


ground : List ( Float, Float ) -> Entities
ground outline =
    let
        meadowCorner ( x, y ) =
            Point3d.meters x y -0.002

        meadow =
            Scene3d.quad (Material.matte meadowColor)
                (meadowCorner ( -2.5, -1.5 ))
                (meadowCorner ( 2.5, -1.5 ))
                (meadowCorner ( 2.5, 4.5 ))
                (meadowCorner ( -2.5, 4.5 ))
    in
    case outline of
        [ first, second, third ] ->
            [ meadow
            , Scene3d.facet (Material.matte groundColor) (Triangle3d.from (at 0 first) (at 0 second) (at 0 third))
            ]

        _ ->
            [ meadow ]


tree : ( Float, Float ) -> Entities
tree position =
    [ Scene3d.cylinder (Material.matte trunkColor)
        (Cylinder3d.startingAt (at 0 position) Direction3d.positiveZ { radius = Length.meters 0.012, length = Length.meters 0.07 })
    , Scene3d.cone (Material.matte crownColor)
        (Cone3d.startingAt (at 0.05 position) Direction3d.positiveZ { radius = Length.meters 0.055, length = Length.meters 0.17 })
    ]


segments : Color -> List ( Float, Float ) -> Entities
segments color points =
    List.map2 Tuple.pair points (List.drop 1 points)
        |> List.filterMap
            (\( from, to ) ->
                Cylinder3d.from (at pathHeight from) (at pathHeight to) (Length.meters pathRadius)
                    |> Maybe.map (Scene3d.cylinder (Material.matte color))
            )


marker : Color -> Float -> ( Float, Float ) -> Entity WorldCoordinates
marker color radius position =
    Scene3d.sphere (Material.matte color) (Sphere3d.atPoint (at radius position) (Length.meters radius))


path : List ( Float, Float ) -> Placement -> List ( Float, Float ) -> Entities
path outline placement waypoints =
    let
        placed =
            Forest.placePath placement waypoints

        ( inside, outside ) =
            Forest.splitAtExit outline placed

        exitMarker =
            List.head outside
                |> Maybe.map (marker outsideColor 0.03)
                |> Maybe.map List.singleton
                |> Maybe.withDefault []
    in
    segments insideColor inside
        ++ segments outsideColor outside
        ++ exitMarker
        ++ [ marker hikerColor 0.04 ( placement.x, placement.y ) ]


camera : Camera -> Camera3d.Camera3d Meters WorldCoordinates
camera orbit =
    Camera3d.orbitZ
        { focalPoint = Point3d.meters 0 1.3 0
        , azimuth = Angle.degrees orbit.azimuthDegrees
        , elevation = Angle.degrees orbit.elevationDegrees
        , distance = Length.meters orbit.distance
        , projection = Camera3d.Perspective
        , fov = Camera3d.angle (Angle.degrees 35)
        }


view :
    { width : Int, height : Int }
    -> Camera
    -> { outline : List ( Float, Float ), trees : List ( Float, Float ), placement : Placement, waypoints : List ( Float, Float ) }
    -> Html msg
view size orbit content =
    Scene3d.sunny
        { upDirection = Direction3d.positiveZ
        , sunlightDirection = Direction3d.xyZ (Angle.degrees -60) (Angle.degrees -55)
        , shadows = False
        , dimensions = ( Pixels.int size.width, Pixels.int size.height )
        , camera = camera orbit
        , clipDepth = Length.meters 0.05
        , background = Scene3d.backgroundColor (Color.rgb255 150 190 230)
        , entities =
            ground content.outline
                ++ List.concatMap tree content.trees
                ++ path content.outline content.placement content.waypoints
        }
