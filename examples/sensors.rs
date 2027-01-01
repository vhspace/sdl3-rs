use std::time::{Duration, Instant};

use sdl3::{event::Event, sensor::SensorType};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sdl_context = sdl3::init().unwrap();
    let game_controller_subsystem = sdl_context.gamepad().unwrap();

    let available = game_controller_subsystem.gamepads()?;

    println!("{} joysticks available", available.len());

    // Iterate over all available joysticks and look for game controllers.
    let controller = available
        .into_iter()
        .enumerate()
        .find_map(|(idx, id)| {
            if !game_controller_subsystem.is_gamepad(id) {
                println!("{idx} is not a game controller");
                return None;
            }

            println!("Attempting to open controller {idx}");

            match game_controller_subsystem.open(id) {
                Ok(c) => {
                    // We managed to find and open a game controller,
                    // exit the loop
                    println!("Success: opened \"{:?}\"", c.name());
                    Some(c)
                }
                Err(e) => {
                    println!("failed: {:?}", e);
                    None
                }
            }
        })
        .expect("Couldn't open any controller");

    unsafe {
        if !controller.has_sensor(SensorType::Accelerometer) {
            return Err(
                format!("{:?} doesn't support the accelerometer", controller.name()).into(),
            );
        }
    }
    unsafe {
        if !controller.has_sensor(SensorType::Gyroscope) {
            return Err(format!("{:?} doesn't support the gyroscope", controller.name()).into());
        }
    }

    controller.sensor_set_enabled(SensorType::Accelerometer, true)?;
    controller.sensor_set_enabled(SensorType::Gyroscope, true)?;
    let mut now = Instant::now();
    for event in sdl_context.event_pump().unwrap().wait_iter() {
        if now.elapsed() > Duration::from_secs(1) {
            now = Instant::now();

            let mut gyro_data = [0f32; 3];
            let mut accel_data = [0f32; 3];

            controller.sensor_get_data(SensorType::Gyroscope, &mut gyro_data)?;
            controller.sensor_get_data(SensorType::Accelerometer, &mut accel_data)?;

            println!("gyro: {:?}, accel: {:?}", gyro_data, accel_data);
        }

        if let Event::GamepadSensorUpdated { .. } = event {
            println!("{:?}", event);
        }

        if let Event::Quit { .. } = event {
            break;
        }
    }

    Ok(())
}
