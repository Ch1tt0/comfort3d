use avian3d::prelude::*;
use bevy::{
    camera::Exposure,
    color::palettes::css::*,
    pbr::AtmosphereSettings,
    post_process::bloom::Bloom,
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};
use bevy_ahoy::prelude::*;
use bevy_enhanced_input::prelude::*;

#[derive(Component, Clone, Default)]
pub struct PlayerInput;

#[derive(InputAction)]
#[action_output(bool)]
struct CaptureCursor;

#[derive(InputAction)]
#[action_output(bool)]
struct ReleaseCursor;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((EnhancedInputPlugin, AhoyPlugins::default()));
        app.add_input_context::<PlayerInput>();
        app.add_systems(Startup, (spawn_player, spawn_ui));
        app.add_observer(capture_cursor);
        app.add_observer(release_cursor);
        app.add_observer(tweak_camera);
    }
}

fn spawn_ui(mut commands: Commands) {
    commands.spawn((
        Node {
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            Node {
                width: px(5),
                height: px(5),
                ..default()
            },
            BackgroundColor(WHITE.into()),
        )],
    ));
}

fn spawn_player(mut commands: Commands) {
    // Spawn the player entity
    let player = commands
        .spawn_scene(bsn! {
            CharacterController
            Collider::cylinder(0.7, 1.8)
            Transform::from_xyz(0.0, 20.0, 0.0)
            PlayerInput
            Actions<PlayerInput> [
              Action::<Movement>::new()
              DeadZone
              Bindings [
                {preset::cardinal::wasd_keys()}
                --
                {preset::axial::left_stick()}
              ]
              --
              Action<Jump>::new()
              Bindings [
                Binding(KeyCode::Space)
              ]
              --
              Action<Crouch>::new()
              Bindings [
                Binding(KeyCode::ControlLeft)
              ]
              --
              Action::<CaptureCursor>::new()
              Bindings [
                   Binding(MouseButton::Left)
              ]
              --
              Action::<ReleaseCursor>::new()
              Bindings [
                  Binding(KeyCode::Escape)
              ]
              --
              Action::<RotateCamera>::new()
              Bindings [
                Binding::mouse_motion()
                ~Scale::splat(0.07)
              ]
            ]
        })
        .id();

    // Spawn the player camera
    commands.spawn((
        Camera3d::default(),
        // Enable the optional builtin camera controller
        CharacterControllerCameraOf::new(player),
    ));
}

fn tweak_camera(insert: On<Insert<Camera3d>>, mut commands: Commands, assets: Res<AssetServer>) {
    commands.entity(insert.entity).insert((
        EnvironmentMapLight {
            diffuse_map: assets.load("environment_maps/voortrekker_interior_1k_diffuse.ktx2"),
            specular_map: assets.load("environment_maps/voortrekker_interior_1k_specular.ktx2"),
            intensity: 600.0,
            ..default()
        },
        Projection::Perspective(PerspectiveProjection {
            fov: 70.0_f32.to_radians(),
            ..default()
        }),
        Exposure { ev100: 9.0 },
        Bloom::default(),
        AtmosphereSettings::default(),
    ));
}

fn grab_cursor(cursor_options: &mut CursorOptions, grab: bool) {
    cursor_options.grab_mode = if grab {
        CursorGrabMode::Confined
    } else {
        CursorGrabMode::None
    };
    cursor_options.visible = !grab;
}

fn capture_cursor(
    _on: On<Complete<CaptureCursor>>,
    mut cursor_options: Single<&mut CursorOptions>,
) {
    grab_cursor(&mut cursor_options, true);
}

fn release_cursor(
    _on: On<Complete<ReleaseCursor>>,
    mut cursor_options: Single<&mut CursorOptions>,
) {
    grab_cursor(&mut cursor_options, false);
}
