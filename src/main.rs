mod audio;
mod gpu;

use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
use std::sync::{Arc, Mutex};

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;

    // shared audio buffer
    let samples = Arc::new(Mutex::new(vec![0.0f32; 1024]));

    // start microphone input
    audio::start_audio(samples.clone());

    // weak UI handle
    let weak_thread = ui.as_weak();

    // rendering thread
    std::thread::spawn(move || {
        let mut renderer = pollster::block_on(gpu::Renderer::new(800, 400));

        loop {
            std::thread::sleep(std::time::Duration::from_millis(16));

            // copy audio samples
            let data = {
                samples.lock().unwrap().clone()
            };

            // render waveform → RGBA buffer
            let frame = renderer.render_waveform(&data);

            // ✅ send raw pixels (Vec<u8>) only
            let pixels = frame.clone();

            let weak_inner = weak_thread.clone();

            slint::invoke_from_event_loop(move || {
                if let Some(ui) = weak_inner.upgrade() {
                    // ✅ build image on UI thread
                    let buffer = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(
                        &pixels,
                        800,
                        400,
                    );

                    let image = Image::from_rgba8(buffer);

                    ui.set_waveform_image(image);
                }
            })
            .unwrap();
        }
    });

    ui.run()
}