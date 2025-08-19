use bevy::prelude::*;
use bevy_prototype_debug_lines::*;

/// Tamaño del cubo principal
const SIZE: f32 = 3.0;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Rubik Wireframe".to_string(),
                resolution: (800., 600.).into(),
                present_mode: bevy::window::PresentMode::AutoNoVsync,
                ..default()
            }),
            ..default()
        }))
        .add_plugins(DebugLinesPlugin::with_depth_test(true))
        .add_systems(Startup, setup)
        .add_systems(Update, draw_wireframe)
        .run();
}

fn setup(mut commands: Commands) {
    // Cámara 3D
    commands.spawn(Camera3dBundle {
        transform: Transform::from_xyz(5.0, 5.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
        camera: Camera {
            hdr: false,
            ..Default::default()
        },
        ..default()
    });

    // Luz
    commands.spawn(DirectionalLightBundle {
        transform: Transform::from_xyz(4.0, 8.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
        ..default()
    });
}

/// Dibuja las líneas del cubo como wireframe
fn draw_wireframe(mut lines: ResMut<DebugLines>, time: Res<Time>) {
    let _t = time.elapsed_seconds().sin() * 0.5;

    let half = SIZE / 2.0;

    // Coordenadas de los 8 vértices del cubo
    let vertices = [
        Vec3::new(-half, -half, -half),
        Vec3::new(half, -half, -half),
        Vec3::new(half, half, -half),
        Vec3::new(-half, half, -half),
        Vec3::new(-half, -half, half),
        Vec3::new(half, -half, half),
        Vec3::new(half, half, half),
        Vec3::new(-half, half, half),
    ];

    let edges = [
        (0, 1),
        (1, 2),
        (2, 3),
        (3, 0), // base abajo
        (4, 5),
        (5, 6),
        (6, 7),
        (7, 4), // base arriba
        (0, 4),
        (1, 5),
        (2, 6),
        (3, 7), // verticales
    ];

    // Dibuja las líneas
    for (a, b) in edges {
        lines.line_colored(
            vertices[a],
            vertices[b],
            0.0,
            Color::rgba(0.0, 1.0, 0.5, 1.0),
        );
    }
}
