use std::sync::{Arc, Mutex};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

// ==========================
// Public entry point
// ==========================
pub fn start_audio(buffer: Arc<Mutex<Vec<f32>>>) {
    let host = cpal::default_host();

    let device = host
        .default_input_device()
        .expect("No input device available");

    let config = device
        .default_input_config()
        .expect("Failed to get default config");

    match config.sample_format() {
        cpal::SampleFormat::F32 => run_f32(&device, &config.into(), buffer),
        cpal::SampleFormat::I16 => run_i16(&device, &config.into(), buffer),
        cpal::SampleFormat::U16 => run_u16(&device, &config.into(), buffer),

        other => {
            eprintln!("Unsupported sample format: {:?}", other);
        }
    }
}

//
// ==========================
// F32 stream
// ==========================
//
fn run_f32(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    buffer: Arc<Mutex<Vec<f32>>>,
) {
    let channels = config.channels as usize;

    let stream = device
        .build_input_stream(
            config,
            move |data: &[f32], _| {
                let mut buf = buffer.lock().unwrap();

                for frame in data.chunks(channels) {
                    let sample = frame[0];

                    buf.push(sample);

                    if buf.len() > 1024 {
                        buf.remove(0);
                    }
                }
            },
            move |err| eprintln!("audio error: {:?}", err),
            None,
        )
        .unwrap();

    stream.play().unwrap();
    std::mem::forget(stream);
}

//
// ==========================
// I16 stream
// ==========================
//
fn run_i16(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    buffer: Arc<Mutex<Vec<f32>>>,
) {
    let channels = config.channels as usize;

    let stream = device
        .build_input_stream(
            config,
            move |data: &[i16], _| {
                let mut buf = buffer.lock().unwrap();

                for frame in data.chunks(channels) {
                    let sample = frame[0] as f32 / i16::MAX as f32;

                    buf.push(sample);

                    if buf.len() > 1024 {
                        buf.remove(0);
                    }
                }
            },
            move |err| eprintln!("audio error: {:?}", err),
            None,
        )
        .unwrap();

    stream.play().unwrap();
    std::mem::forget(stream);
}

//
// ==========================
// U16 stream
// ==========================
//
fn run_u16(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    buffer: Arc<Mutex<Vec<f32>>>,
) {
    let channels = config.channels as usize;

    let stream = device
        .build_input_stream(
            config,
            move |data: &[u16], _| {
                let mut buf = buffer.lock().unwrap();

                for frame in data.chunks(channels) {
                    // convert unsigned → centered float
                    let sample = (frame[0] as f32 / u16::MAX as f32) * 2.0 - 1.0;

                    buf.push(sample);

                    if buf.len() > 1024 {
                        buf.remove(0);
                    }
                }
            },
            move |err| eprintln!("audio error: {:?}", err),
            None,
        )
        .unwrap();

    stream.play().unwrap();
    std::mem::forget(stream);
}