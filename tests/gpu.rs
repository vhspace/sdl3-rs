use sdl3::gpu::{Device, ShaderFormat};
use sdl3::{Sdl, VideoSubsystem};

fn open_device() -> Option<(Sdl, VideoSubsystem, Device)> {
    let sdl_context = match sdl3::init() {
        Ok(ctx) => ctx,
        Err(err) => {
            eprintln!("Skipping gpu test: failed to init SDL: {err}");
            return None;
        }
    };
    let video_subsystem = match sdl_context.video() {
        Ok(video) => video,
        Err(err) => {
            eprintln!("Skipping gpu test: no video device available: {err}");
            return None;
        }
    };

    let formats =
        ShaderFormat::SPIRV | ShaderFormat::DXIL | ShaderFormat::DXBC | ShaderFormat::METALLIB;
    // Debug mode makes SDL assert if a pass is still in progress on submit, but
    // it isn't available everywhere.
    match Device::new(&video_subsystem, formats, true)
        .or_else(|_| Device::new(&video_subsystem, formats, false))
    {
        Ok(device) => Some((sdl_context, video_subsystem, device)),
        Err(err) => {
            eprintln!("Skipping gpu test: no GPU device available: {err}");
            None
        }
    }
}

/// `Device::new` takes a `VideoSubsystem` because SDL refuses to create a GPU
/// device without one. The device holds on to the subsystem, so dropping the
/// caller's handles first must not shut video down underneath it.
#[test]
fn device_keeps_video_subsystem_alive() {
    let Some((_sdl_context, video_subsystem, device)) = open_device() else {
        return;
    };

    drop(video_subsystem);
    assert!(device.acquire_command_buffer().is_ok());

    passes_do_not_overlap(&device);
}

// SDL is initialized once per process, so this shares the test above.
fn passes_do_not_overlap(device: &Device) {
    let command_buffer = device.acquire_command_buffer().unwrap();

    let copy_pass = device.begin_copy_pass(&command_buffer).unwrap();
    assert!(device.begin_copy_pass(&command_buffer).is_err());
    assert!(device
        .begin_compute_pass(&command_buffer, &[], &[])
        .is_err());
    device.end_copy_pass(copy_pass);

    // Dropping a pass ends it too.
    drop(device.begin_copy_pass(&command_buffer).unwrap());

    // A leaked pass still has to end before the command buffer is submitted.
    std::mem::forget(device.begin_copy_pass(&command_buffer).unwrap());
    assert!(device.begin_copy_pass(&command_buffer).is_err());
    command_buffer.submit().unwrap();
}
