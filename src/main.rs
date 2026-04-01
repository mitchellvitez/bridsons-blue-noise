use bevy::{
    input::{
        gestures::PinchGesture,
        mouse::{MouseScrollUnit, MouseWheel},
    },
    prelude::*,
    window::WindowResolution,
};
use rand::prelude::*;
use std::f32::consts::TAU;

const WIDTH: f32 = 1600.0;
const HEIGHT: f32 = 900.0;
const RADIUS: f32 = 10.0;
const K_CANDIDATES: usize = 30;
const POINT_RADIUS: f32 = 1.0;
const ZOOM_SENSITIVITY_PINCH: f32 = 1.0;
const ZOOM_SENSITIVITY_SCROLL: f32 = 0.01;
const ZOOM_MIN: f32 = 0.2;
const DEFAULT_ZOOM: f32 = 1.33;
const ZOOM_MAX: f32 = 8.0;

#[derive(Resource)]
struct BlueNoisePoints(Vec<Vec2>);

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Bridson's blue noise algorithm".into(),
                fit_canvas_to_parent: true,
                canvas: Some("#bevy-canvas".to_string()),
                resolution: WindowResolution::new(1600, 900),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.05, 0.05, 0.1)))
        .insert_resource(BlueNoisePoints(bridson()))
        .add_systems(Startup, setup)
        .add_systems(Update, (draw, handle_zoom, handle_keyboard))
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scale: DEFAULT_ZOOM,
            ..OrthographicProjection::default_2d()
        }),
    ));
    commands.spawn((
        Text::new(
            "Bridson's blue noise algorithm\n".to_owned()
                + "Pinch or scroll mouse wheel to zoom\n"
                + "R to regenerate points",
        ),
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(16.0),
            left: Val::Px(16.0),
            ..default()
        },
    ));
}

fn draw(
    mut gizmos: Gizmos,
    points: Res<BlueNoisePoints>,
    query: Query<&Projection, With<Camera2d>>,
) {
    let Ok(Projection::Orthographic(ortho)) = query.single() else {
        return;
    };

    let offset = Vec2::new(WIDTH * 0.5, HEIGHT * 0.5);
    let scaled_radius = POINT_RADIUS * ortho.scale;
    let fill = Color::srgb(0.184, 0.674, 0.929);
    // let fill = Color::WHITE;
    let segments = 12_usize;

    for &point in &points.0 {
        let center = point - offset;
        for i in 0..segments {
            let a0 = (i as f32 / segments as f32) * TAU;
            let a1 = ((i + 1) as f32 / segments as f32) * TAU;
            let v0 = center + Vec2::new(a0.cos(), a0.sin()) * scaled_radius;
            let v1 = center + Vec2::new(a1.cos(), a1.sin()) * scaled_radius;
            gizmos.line_2d(center, v0, fill);
            gizmos.line_2d(v0, v1, fill);
            gizmos.line_2d(v1, center, fill);
        }
    }
}

fn handle_zoom(
    mut pinch: MessageReader<PinchGesture>,
    mut scroll: MessageReader<MouseWheel>,
    mut query: Query<&mut Projection, With<Camera2d>>,
) {
    let Ok(projection) = query.single_mut() else { return };
    let Projection::Orthographic(ortho) = projection.into_inner() else {
        return;
    };

    for event in pinch.read() {
        ortho.scale *= 1.0 - event.0 * ZOOM_SENSITIVITY_PINCH;
    }
    for event in scroll.read() {
        let delta = match event.unit {
            MouseScrollUnit::Line => event.y * 20.0,
            MouseScrollUnit::Pixel => event.y,
        };
        ortho.scale *= 1.0 - delta * ZOOM_SENSITIVITY_SCROLL;
    }

    ortho.scale = ortho.scale.clamp(ZOOM_MIN, ZOOM_MAX);
}

fn handle_keyboard(keys: Res<ButtonInput<KeyCode>>, mut points: ResMut<BlueNoisePoints>) {
    if keys.just_pressed(KeyCode::KeyR) {
        points.0 = bridson();
    }
}

// white noise generator, for comparison
/* fn white() -> Vec<Vec2> {
    let mut rng = thread_rng();
    let mut points: Vec<Vec2> = Vec::new();
    for _ in 0..9050 { // approximately same number of points as bridson
        let point = Vec2::new(rng.gen_range(0.0..WIDTH), rng.gen_range(0.0..HEIGHT));
        points.push(point);
    }
    return points;
} */

fn bridson() -> Vec<Vec2> {
    let cell = RADIUS / (2.0_f32).sqrt();
    let grid_width = (WIDTH / cell).ceil() as usize;
    let grid_height = (HEIGHT / cell).ceil() as usize;

    let mut grid: Vec<Option<usize>> = vec![None; grid_width * grid_height];
    let mut samples: Vec<Vec2> = Vec::new();
    let mut active: Vec<usize> = Vec::new();

    let insert = |point: Vec2,
                  grid: &mut Vec<Option<usize>>,
                  samples: &mut Vec<Vec2>,
                  active: &mut Vec<usize>| {
        let index = samples.len();
        samples.push(point);
        active.push(index);
        let col = (point.x / cell) as usize;
        let row = (point.y / cell) as usize;
        grid[row * grid_width + col] = Some(index);
    };

    let is_valid = |point: Vec2, grid: &Vec<Option<usize>>, samples: &Vec<Vec2>| -> bool {
        let Vec2 { x, y } = point;
        if !(0.0..WIDTH).contains(&x) || !(0.0..HEIGHT).contains(&y) {
            return false;
        }
        let col = (x / cell) as usize;
        let row = (y / cell) as usize;
        let col_min = col.saturating_sub(2);
        let col_max = (col + 2).min(grid_width - 1);
        let row_min = row.saturating_sub(2);
        let row_max = (row + 2).min(grid_height - 1);

        for r in row_min..=row_max {
            for c in col_min..=col_max {
                if let Some(i) = grid[r * grid_width + c]
                    && (x - samples[i].x).powi(2) + (y - samples[i].y).powi(2) < RADIUS * RADIUS
                {
                    return false;
                }
            }
        }
        true
    };

    let mut rng = thread_rng();
    let initial_point = Vec2::new(rng.gen_range(0.0..WIDTH), rng.gen_range(0.0..HEIGHT));
    insert(initial_point, &mut grid, &mut samples, &mut active);

    while !active.is_empty() {
        let active_index = rng.gen_range(0..active.len());
        let sample = samples[active[active_index]];
        let mut placed = false;

        for _ in 0..K_CANDIDATES {
            let angle: f32 = rng.gen_range(0.0..TAU);
            let dist: f32 = rng.gen_range(RADIUS..2.0 * RADIUS);
            let point = Vec2::new(sample.x + dist * angle.cos(), sample.y + dist * angle.sin());
            if is_valid(point, &grid, &samples) {
                insert(point, &mut grid, &mut samples, &mut active);
                placed = true;
                break;
            }
        }

        if !placed {
            active.swap_remove(active_index);
        }
    }

    println!("points count = {}", samples.len());
    samples
}
