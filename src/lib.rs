use avian3d::prelude::*;
use bevy::prelude::*;

mod character;
use character::PlayerPlugin;

mod window;
use window::WindowSettingsPlugin;

pub struct AppPlugin;

impl Plugin for AppPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(DefaultPlugins.build().disable::<WindowPlugin>()); // Bevy Default
        app.add_plugins(PhysicsPlugins::default()); // Avian3D
        // app.add_plugins(PhysicsDebugPlugin);

        app.add_plugins(PlayerPlugin);

        app.add_systems(Startup, setup);

        app.add_plugins(WindowSettingsPlugin);
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    fn _setup() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, crate::AppPlugin));
        app.update();
        app
    }

    // Tests here...
}

fn setup(mut commands: Commands) {
    // Environment
    commands.spawn_scene(bsn! {
        WorldAssetRoot("maps/DevMap.glb#Scene0")
        RigidBody::Static
        ColliderConstructorHierarchy::new(ColliderConstructor::ConvexHullFromMesh)
    });

    // Light
    commands.spawn((
        PointLight {
            intensity: 2_000_000.0,
            range: 50.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(0.0, 15.0, 0.0),
    ));
}
