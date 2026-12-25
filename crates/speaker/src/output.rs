//! The host's default output.

use std::any::Any;
use std::thread;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, Stream, StreamConfig, default_host};
use go65_sound::RATE;

use crate::{Converter, Feed};

/// The output still has to play what it took last.
const REST: Duration = Duration::from_millis(200);

/// How many samples are taken from the queue at once: 6 ms.
const BLOCK: usize = 256;

struct Playing {
    _stream: Stream,
}

impl Drop for Playing {
    fn drop(&mut self) {
        thread::sleep(REST);
    }
}

/// Plays the feed with the rate and the channels that the output has.
pub fn open(feed: Feed) -> Result<Box<dyn Any>, String> {
    let device = default_host().default_output_device();
    let device = device.ok_or("there is no output device")?;
    let config = device.default_output_config();
    let config = config.map_err(|err| err.to_string())?;
    let stream = match config.sample_format() {
        SampleFormat::F32 => play::<f32>(&device, config.config(), feed),
        SampleFormat::I16 => play::<i16>(&device, config.config(), feed),
        SampleFormat::I32 => play::<i32>(&device, config.config(), feed),
        SampleFormat::U8 => play::<u8>(&device, config.config(), feed),
        format => return Err(format!("the output takes {format} samples")),
    };
    let stream = stream.map_err(|err| err.to_string())?;
    Ok(Box::new(Playing { _stream: stream }))
}

fn play<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: StreamConfig,
    feed: Feed,
) -> Result<Stream, cpal::Error> {
    let channels = usize::from(config.channels).max(1);
    let mut converter = Converter::new(RATE, config.sample_rate);
    let mut block = [0; BLOCK];
    let mut at = BLOCK;
    let mut read = move || {
        if at == BLOCK {
            feed.read(&mut block);
            at = 0;
        }
        at += 1;
        block[at - 1]
    };
    let stream = device.build_output_stream(
        config,
        move |out: &mut [T], _: &_| {
            for frame in out.chunks_mut(channels) {
                frame.fill(T::from_sample_(converter.next(&mut read)));
            }
        },
        // An output that is gone takes no samples, which the speaker sees.
        |_| {},
        None,
    )?;
    stream.play()?;
    Ok(stream)
}
