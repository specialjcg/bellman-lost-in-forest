module Scene exposing (Camera, Entities, WorldCoordinates, build, classColor, view)

{-| elm-3d-scene rendering of the placement space.

Meshes are built once per data change ([`build`](#build)) and kept in the
model: rebuilding WebGL buffers on every drag frame would stall the view.

-}

import Angle
import Camera3d
import Cloud exposing (Sample)
import Color exposing (Color)
import Html exposing (Html)
import Length exposing (Meters)
import LineSegment3d
import Pixels
import Point3d exposing (Point3d)
import Scene3d exposing (Entity)
import Scene3d.Material as Material
import Scene3d.Mesh as Mesh


type WorldCoordinates
    = WorldCoordinates


type alias Entities =
    List (Entity WorldCoordinates)


type alias Camera =
    { azimuthDegrees : Float
    , elevationDegrees : Float
    , distance : Float
    }


classColor : Int -> Color
classColor class =
    case class of
        0 ->
            Color.rgb255 140 20 30

        1 ->
            Color.rgb255 200 40 45

        2 ->
            Color.rgb255 235 90 70

        3 ->
            Color.rgb255 250 150 120

        4 ->
            Color.rgb255 120 200 255

        5 ->
            Color.rgb255 80 150 230

        6 ->
            Color.rgb255 60 100 190

        _ ->
            Color.rgb255 50 70 130


tightColor : Color
tightColor =
    Color.rgb255 242 201 76


outlineColor : Color
outlineColor =
    Color.rgb255 160 168 180


toPoint : Sample -> Point3d Meters WorldCoordinates
toPoint sample =
    let
        ( x, y, z ) =
            Cloud.toScene sample
    in
    Point3d.meters x y z


build :
    { samples : List Sample, tight : List Sample, outline : List ( Float, Float ), showEscaping : Bool }
    -> Entities
build { samples, tight, outline, showEscaping } =
    let
        classified =
            List.map (\sample -> ( Cloud.classOf sample.margin, sample )) samples

        isShown class =
            showEscaping || Cloud.isTrapped class

        classEntity class =
            classified
                |> List.filter (\( sampleClass, _ ) -> sampleClass == class)
                |> List.map (Tuple.second >> toPoint)
                |> Mesh.points { radius = Pixels.float 2 }
                |> Scene3d.mesh (Material.color (classColor class))

        tightEntities =
            List.map (toPoint >> Scene3d.point { radius = Pixels.float 6 } (Material.color tightColor)) tight
    in
    (List.range 0 (Cloud.classCount - 1)
        |> List.filter isShown
        |> List.map classEntity
    )
        ++ tightEntities
        ++ prism outline


{-| The forest outline at θ = 0 and θ = 2π, joined by vertical edges.
-}
prism : List ( Float, Float ) -> Entities
prism outline =
    let
        corner height ( x, y ) =
            Point3d.meters x y height

        closed =
            List.map2 Tuple.pair outline (List.drop 1 outline ++ List.take 1 outline)

        ring height =
            List.map (\( from, to ) -> LineSegment3d.from (corner height from) (corner height to)) closed

        pillars =
            List.map (\vertex -> LineSegment3d.from (corner 0 vertex) (corner Cloud.thetaAxisLength vertex)) outline
    in
    (ring 0 ++ ring Cloud.thetaAxisLength ++ pillars)
        |> List.map (Scene3d.lineSegment (Material.color outlineColor))


view : { width : Int, height : Int } -> Camera -> Entities -> Html msg
view size camera entities =
    let
        focalPoint =
            Point3d.meters 0 1.2 (Cloud.thetaAxisLength / 2)

        sceneCamera =
            Camera3d.orbitZ
                { focalPoint = focalPoint
                , azimuth = Angle.degrees camera.azimuthDegrees
                , elevation = Angle.degrees camera.elevationDegrees
                , distance = Length.meters camera.distance
                , projection = Camera3d.Perspective
                , fov = Camera3d.angle (Angle.degrees 35)
                }
    in
    Scene3d.unlit
        { dimensions = ( Pixels.int size.width, Pixels.int size.height )
        , camera = sceneCamera
        , clipDepth = Length.meters 0.05
        , background = Scene3d.backgroundColor (Color.rgb255 20 24 31)
        , entities = entities
        }
