use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;

use go65_assemble::hostfile::TempDir;
use go65_display::Image;
use go65_movie::*;
use go65_sound::{Output, RATE};

const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const BLACK: [u8; 4] = [0, 0, 0, 255];

fn fill(height: usize, color: [u8; 4]) -> Image {
    Image {
        width: WIDTH,
        height,
        rgba: color.repeat(WIDTH * height),
    }
}

/// The color of the middle pixel of each frame.
fn middle(frames: &[u8]) -> String {
    let (frames, rest) = frames.as_chunks::<FRAME_BYTES>();
    assert!(
        rest.is_empty(),
        "{} bytes more than whole frames",
        rest.len()
    );
    let at = (HEIGHT / 2 * WIDTH + WIDTH / 2) * 4;
    let color = |frame: &[u8; FRAME_BYTES]| match &frame[at..at + 4] {
        [255, ..] => 'r',
        [_, _, 255, _] => 'b',
        _ => '.',
    };
    frames.iter().map(color).collect()
}

#[test]
fn frames_follow_the_samples() {
    assert_eq!(SAMPLES_PER_FRAME, 735);
    let mut out = Vec::new();
    let mut frames = Frames::new(&mut out);
    frames.advance(0).unwrap();
    // The first frame starts with the first sample.
    frames.advance(1).unwrap();
    frames.show(&fill(HEIGHT, RED));
    // The new picture waits for the next frame.
    frames.advance(734).unwrap();
    frames.advance(1).unwrap();
    frames.advance(734).unwrap();
    // The picture is held.
    frames.advance(735 * 2).unwrap();
    // Only the last picture shown counts.
    frames.show(&fill(HEIGHT, RED));
    frames.show(&fill(HEIGHT, BLUE));
    frames.advance(1).unwrap();
    assert_eq!(middle(&out), ".rrrb");
}

#[test]
fn a_frame_comes_with_its_first_sample() {
    for (samples, want) in [(0, ""), (1, "."), (735, "."), (736, ".."), (1470, "..")] {
        let mut out = Vec::new();
        Frames::new(&mut out).advance(samples).unwrap();
        assert_eq!(middle(&out), want, "{samples} samples");
    }
}

#[test]
fn the_end_fills_the_frame_and_adds_the_last_picture() {
    let mut out = Vec::new();
    let mut frames = Frames::new(&mut out);
    frames.advance(700).unwrap();
    frames.show(&fill(HEIGHT, RED));
    // Two frames of picture need two frames of samples.
    assert_eq!(frames.finish().unwrap(), 35 + 735);
    assert_eq!(middle(&out), ".r");
    let mut out = Vec::new();
    assert_eq!(Frames::new(&mut out).finish().unwrap(), 735);
    assert_eq!(middle(&out), ".");
}

#[test]
fn a_text_picture_is_centered() {
    let mut out = Vec::new();
    let mut frames = Frames::new(&mut out);
    frames.show(&fill(400, BLUE)); // must not show through the bars
    frames.show(&fill(384, RED));
    frames.advance(1).unwrap();
    for (y, color) in [
        (0, BLACK),
        (7, BLACK),
        (8, RED),
        (391, RED),
        (392, BLACK),
        (399, BLACK),
    ] {
        let row = &out[y * WIDTH * 4..][..WIDTH * 4];
        assert!(row == color.repeat(WIDTH), "row {y} starts {:?}", &row[..8]);
    }
}

/// The script that is ffmpeg, and where it logs.
struct Fake(TempDir);

impl Fake {
    fn new(fail: &str) -> Self {
        let log = TempDir::new("go65-ffmpeg-").unwrap();
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/ffmpeg.sh");
        symlink(script, log.path().join("ffmpeg")).unwrap();
        fs::write(log.path().join("fail"), fail).unwrap();
        Fake(log)
    }

    fn ffmpeg(&self) -> PathBuf {
        self.0.path().join("ffmpeg")
    }

    fn read(&self, name: &str) -> Vec<u8> {
        fs::read(self.0.path().join(name)).unwrap()
    }
}

/// Makes a movie of 1000 samples with a red screen.
fn record(fake: &Fake, path: &Path) -> Result<(), String> {
    let mut recorder = Recorder::with_ffmpeg(&fake.ffmpeg(), path).unwrap();
    recorder.show(&fill(HEIGHT, RED));
    recorder.write_samples(&[0; 1000]).unwrap();
    recorder.finish()
}

#[track_caller]
fn only_files(dir: &TempDir, want: &[&str]) {
    let entries = fs::read_dir(dir.path()).unwrap();
    let names: Vec<_> = entries.map(|e| e.unwrap().file_name()).collect();
    assert_eq!(names, want);
}

#[test]
fn it_encodes_and_then_adds_the_sound() {
    let fake = Fake::new("");
    let dir = TempDir::new("go65-movie-").unwrap();
    let path = dir.path().join("a.mp4");
    record(&fake, &path).unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"movie");
    only_files(&dir, &["a.mp4"]);
    assert_eq!(middle(&fake.read("frames")), "rrr");
    assert_eq!(fake.read("video.mp4"), b"video");
    assert_eq!(fake.read("sound.wav").len(), 44 + 2 * 3 * SAMPLES_PER_FRAME);
    let args = String::from_utf8(fake.read("encode.args")).unwrap();
    for want in [
        "\n640x400\n",
        "=1280:800:",
        "neighbor",
        "\nlibx264\n",
        "\nyuv420p\n",
        "\n60\n",
    ] {
        assert!(args.contains(want), "encode args lack {want:?}: {args}");
    }
}

#[test]
fn a_failure_of_the_encoder_keeps_the_old_file() {
    for step in ["encode", "mux"] {
        let fake = Fake::new(step);
        let dir = TempDir::new("go65-movie-").unwrap();
        let path = dir.path().join("a.mp4");
        fs::write(&path, "old").unwrap();
        let err = record(&fake, &path).unwrap_err();
        assert_eq!(err, "ffmpeg: Unknown encoder 'libx264'", "{step}");
        fs::write(fake.0.path().join("silent"), "").unwrap();
        let err = record(&fake, &path).unwrap_err();
        assert_eq!(err, "ffmpeg: exit status 1", "{step}");
        assert_eq!(fs::read(&path).unwrap(), b"old");
        only_files(&dir, &["a.mp4"]);
    }
}

#[test]
fn what_cannot_be_recorded_leaves_nothing() {
    let fake = Fake::new("");
    let dir = TempDir::new("go65-movie-").unwrap();
    let create = |ffmpeg: &Path, path: &Path| Recorder::with_ffmpeg(ffmpeg, path).err().unwrap();
    let none = dir.path().join("none");
    let err = create(&fake.ffmpeg(), &none.join("a.mp4"));
    assert_eq!(
        err,
        format!("stat {}: no such file or directory", none.display())
    );
    fs::write(&none, "").unwrap();
    let err = create(&fake.ffmpeg(), &none.join("a.mp4"));
    assert!(
        err.starts_with("mkdir ") && err.contains("/none/.go65-video-"),
        "{err}"
    );
    fs::remove_file(none).unwrap();
    let err = create(&fake.ffmpeg(), dir.path());
    assert_eq!(err, format!("{} is a directory", dir.path().display()));
    let gone = dir.path().join("gone");
    let err = create(&gone, &dir.path().join("a.mp4"));
    assert_eq!(
        err,
        format!("fork/exec {}: no such file or directory", gone.display())
    );
    only_files(&dir, &[]);
}

#[test]
fn ffmpeg_is_looked_for_in_the_path() {
    let fake = Fake::new("");
    let log = fake.0.path();
    // Neither a directory nor a file that cannot be run is a program.
    let (dirs, files) = (log.join("dirs"), log.join("files"));
    fs::create_dir_all(dirs.join("ffmpeg")).unwrap();
    fs::create_dir(&files).unwrap();
    fs::write(files.join("ffmpeg"), "").unwrap();
    let path = std::env::join_paths([&dirs, &files, log]).unwrap();
    assert_eq!(find_ffmpeg(Some(path)).unwrap(), fake.ffmpeg());
    let none = "needs ffmpeg: exec: \"ffmpeg\": executable file not found in $PATH";
    assert_eq!(find_ffmpeg(Some(dirs.into())).unwrap_err(), none);
    assert_eq!(find_ffmpeg(None).unwrap_err(), none);
}

#[test]
fn a_recording_that_is_dropped_leaves_nothing() {
    let dir = TempDir::new("go65-movie-").unwrap();
    let recorder = Recorder::with_ffmpeg(&Fake::new("").ffmpeg(), &dir.path().join("a.mp4"));
    drop(recorder.unwrap());
    only_files(&dir, &[]);
}

/// The real encoder, where there is one. CI has none (ADR 0117).
#[test]
fn the_real_ffmpeg_makes_a_movie() {
    let dir = TempDir::new("go65-movie-").unwrap();
    let path = dir.path().join("a.mp4");
    let entries = "stream=codec_name,width,height,r_frame_rate,nb_read_frames";
    let mut probe = Command::new("ffprobe");
    probe.args([
        "-v",
        "error",
        "-count_frames",
        "-of",
        "csv=p=0",
        "-show_entries",
        entries,
    ]);
    if probe.output().is_err() || find_ffmpeg(std::env::var_os("PATH")).is_err() {
        return;
    }
    let mut recorder = Recorder::create(&path).unwrap();
    recorder.show(&fill(384, RED));
    recorder.write_samples(&vec![0; 2 * RATE as usize]).unwrap();
    recorder.finish().unwrap();
    let got = String::from_utf8(probe.arg(&path).output().unwrap().stdout).unwrap();
    assert!(
        got.contains("h264,1280,800,60/1,121\n") && got.contains("aac"),
        "{got}"
    );
}
