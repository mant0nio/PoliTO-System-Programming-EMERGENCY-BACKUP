use crate::sound;
use enigo::Enigo;
use enigo::Mouse;
use std::thread;
use std::time::{Duration, Instant};

const DELTA: i32 = 200;

pub fn detect_mouse_starting_point(enigo: &mut Enigo) -> Option<usize> {
    let (x, y) = match enigo.location() {
        Ok(location) => location,
        Err(e) => {
            println!("Failed to get the current mouse location: {:?}", e);
            return None;
        }
    };

    // Check if the mouse is in the starting corner
    let top_left = (0, 0);

    if (x - top_left.0).abs() <= DELTA && (y - top_left.1).abs() <= DELTA {
        Some(0)
    } else {
        None
    }
}

pub fn detect_mouse_gesture_rect(enigo: &mut Enigo) -> bool {
    println!("Draw a rectangle with the mouse to start the backup...");

    let screen_width = enigo.main_display().unwrap().0;
    let screen_height = enigo.main_display().unwrap().1;

    // Define the edges of the rectangle
    let top_left = (0, 0);
    let top_right = (screen_width, 0);
    let bottom_right = (screen_width, screen_height);
    let bottom_left = (0, screen_height);
    let mut corners_visited = [false; 4];
    let mut current_corner = 0;

    let start_time = Instant::now();
    while start_time.elapsed() < Duration::from_secs(5) {
        let (x, y) = match enigo.location() {
            Ok(location) => location,
            Err(e) => {
                println!("Failed to get the current mouse location: {:?}", e);
                return false;
            }
        };

        match current_corner {
            0 if !corners_visited[0]
                && (x - top_left.0).abs() <= DELTA
                && (y - top_left.1).abs() <= DELTA =>
                {
                    corners_visited[0] = true;
                    current_corner += 1;
                    println!("Top left corner visited");
                    sound::play_sound();
                }
            1 if !corners_visited[1] && (x - top_right.0).abs() <= DELTA && y.abs() <= DELTA => {
                corners_visited[1] = true;
                current_corner += 1;
                println!("Top right corner visited");
                sound::play_sound();
            }
            2 if !corners_visited[2]
                && (x - bottom_right.0).abs() <= DELTA
                && (y - bottom_right.1).abs() <= DELTA =>
                {
                    corners_visited[2] = true;
                    current_corner += 1;
                    println!("Bottom right corner visited");
                    sound::play_sound();
                }
            3 if !corners_visited[3]
                && (x - bottom_left.0).abs() <= DELTA
                && (y - bottom_left.1).abs() <= DELTA =>
                {
                    corners_visited[3] = true;
                    current_corner += 1;
                    println!("Bottom left corner visited");
                    sound::play_sound();
                }
            4 => return true,

            _ => {}
        }

        thread::sleep(Duration::from_millis(50));
    }

    false
}

pub fn detect_mouse_gesture_cross(enigo: &mut Enigo) -> bool {
    println!("Draw a cross with the mouse to start the backup...");

    let screen_width = enigo.main_display().unwrap().0;
    let screen_height = enigo.main_display().unwrap().1;

    // Define the center and the four points of the cross
    let center = (screen_width / 2, screen_height / 2);
    let top = (screen_width / 2, 0);
    let bottom = (screen_width / 2, screen_height);
    let left = (0, screen_height / 2);
    let right = (screen_width, screen_height / 2);

    let mut points_visited = [false; 5];
    let mut current_point = 0;
    let start_time = Instant::now();
    while start_time.elapsed() < Duration::from_secs(5) {
        let (x, y) = match enigo.location() {
            Ok(location) => location,
            Err(e) => {
                println!("Failed to get the current mouse location: {:?}", e);
                return false;
            }
        };

        match current_point {
            0 if !points_visited[0]
                && (x - center.0).abs() <= DELTA
                && (y - center.1).abs() <= DELTA =>
                {
                    points_visited[0] = true;
                    current_point += 1;
                    println!("Center point visited");
                    sound::play_sound();
                }
            1 if !points_visited[1] && (x - top.0).abs() <= DELTA && y.abs() <= DELTA => {
                points_visited[1] = true;
                current_point += 1;
                println!("Top point visited");
                sound::play_sound();
            }
            2 if !points_visited[2]
                && (x - bottom.0).abs() <= DELTA
                && (y - bottom.1).abs() <= DELTA =>
                {
                    points_visited[2] = true;
                    current_point += 1;
                    println!("Bottom point visited");
                    sound::play_sound();
                }
            3 if !points_visited[3]
                && (x - left.0).abs() <= DELTA
                && (y - left.1).abs() <= DELTA =>
                {
                    points_visited[3] = true;
                    current_point += 1;
                    println!("Left point visited");
                    sound::play_sound();
                }
            4 if !points_visited[4]
                && (x - right.0).abs() <= DELTA
                && (y - right.1).abs() <= DELTA =>
                {
                    points_visited[4] = true;
                    current_point += 1;
                    println!("Right point visited");
                    sound::play_sound();
                }
            5 => return true,

            _ => {}
        }

        thread::sleep(Duration::from_millis(50));
    }

    false
} 