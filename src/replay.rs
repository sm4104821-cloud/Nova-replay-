//! Replay data primitives. These are independent of Horizon callbacks so they
//! can be unit-tested before wiring recording and playback into the game.

/// Maximum samples kept in one in-memory recording (about 5 minutes at 20 TPS).
pub const MAX_SAMPLES: usize = 6_000;
/// File format version for future local recording files.
pub const FORMAT_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraSample {
    pub tick: u64,
    pub position: [f64; 3],
    pub yaw: f32,
    pub pitch: f32,
}

impl CameraSample {
    pub fn is_valid(self) -> bool {
        self.position.iter().all(|v| v.is_finite())
            && self.yaw.is_finite()
            && self.pitch.is_finite()
    }
}

/// A bounded recording buffer. Oldest samples are discarded when full.
#[derive(Default, Debug)]
pub struct Recording {
    samples: Vec<CameraSample>,
}

impl Recording {
    pub fn new() -> Self {
        Self { samples: Vec::with_capacity(MAX_SAMPLES) }
    }

    /// Adds a finite sample with a strictly increasing tick.
    pub fn push(&mut self, sample: CameraSample) -> bool {
        if !sample.is_valid()
            || self.samples.last().is_some_and(|last| sample.tick <= last.tick)
        {
            return false;
        }
        if self.samples.len() == MAX_SAMPLES {
            self.samples.remove(0);
        }
        self.samples.push(sample);
        true
    }

    pub fn clear(&mut self) {
        self.samples.clear();
    }

    pub fn len(&self) -> usize {
        self.samples.len()
    }

    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }

    pub fn samples(&self) -> &[CameraSample] {
        &self.samples
    }

    /// Serializes this recording to the versioned plain-text .nrep format.
    pub fn to_text(&self) -> String {
        let mut out = format!("NOVA_REPLAY {}\n", FORMAT_VERSION);
        for s in &self.samples {
            out.push_str(&format!(
                "{} {:.6} {:.6} {:.6} {:.4} {:.4}\n",
                s.tick, s.position[0], s.position[1], s.position[2], s.yaw, s.pitch
            ));
        }
        out
    }

    /// Loads a recording, rejecting unknown versions, malformed rows and
    /// recordings that exceed the configured sample limit.
    pub fn from_text(text: &str) -> Result<Self, &'static str> {
        let mut lines = text.lines();
        let header = lines.next().ok_or("missing header")?;
        if header != format!("NOVA_REPLAY {}", FORMAT_VERSION) {
            return Err("unsupported recording format");
        }
        let mut recording = Self::new();
        for line in lines {
            if line.trim().is_empty() {
                continue;
            }
            if recording.len() == MAX_SAMPLES {
                return Err("recording exceeds sample limit");
            }
            let values: Vec<&str> = line.split_whitespace().collect();
            if values.len() != 6 {
                return Err("invalid sample row");
            }
            let tick = values[0].parse::<u64>().map_err(|_| "invalid tick")?;
            let x = values[1].parse::<f64>().map_err(|_| "invalid x")?;
            let y = values[2].parse::<f64>().map_err(|_| "invalid y")?;
            let z = values[3].parse::<f64>().map_err(|_| "invalid z")?;
            let yaw = values[4].parse::<f32>().map_err(|_| "invalid yaw")?;
            let pitch = values[5].parse::<f32>().map_err(|_| "invalid pitch")?;
            if !recording.push(CameraSample { tick, position: [x, y, z], yaw, pitch }) {
                return Err("invalid or unordered camera sample");
            }
        }
        Ok(recording)
    }

    /// Interpolates a camera pose with smoothstep easing between adjacent samples.
    /// This reduces abrupt starts and stops for cinematic playback.
    pub fn sample_cinematic_at(&self, tick: f64) -> Option<CameraSample> {
        if self.samples.is_empty() || !tick.is_finite() {
            return None;
        }
        if tick <= self.samples[0].tick as f64 || tick >= self.samples.last()?.tick as f64 {
            return self.sample_at(tick);
        }
        let upper = self.samples.partition_point(|s| (s.tick as f64) < tick);
        let a = self.samples[upper - 1];
        let b = self.samples[upper];
        let span = (b.tick - a.tick) as f64;
        let progress = (tick - a.tick as f64) / span;
        let eased = smoothstep(progress) as f32;
        let mut yaw_delta = (b.yaw - a.yaw) % 360.0;
        if yaw_delta > 180.0 { yaw_delta -= 360.0; }
        if yaw_delta < -180.0 { yaw_delta += 360.0; }

        Some(CameraSample {
            tick: tick.floor().max(0.0) as u64,
            position: [
                lerp_f64(a.position[0], b.position[0], f64::from(eased)),
                lerp_f64(a.position[1], b.position[1], f64::from(eased)),
                lerp_f64(a.position[2], b.position[2], f64::from(eased)),
            ],
            yaw: a.yaw + yaw_delta * eased,
            pitch: lerp(a.pitch, b.pitch, eased),
        })
    }

    /// Interpolates a camera pose at a fractional tick.
    pub fn sample_at(&self, tick: f64) -> Option<CameraSample> {
        if self.samples.is_empty() || !tick.is_finite() {
            return None;
        }
        if tick <= self.samples[0].tick as f64 {
            return Some(self.samples[0]);
        }
        let last = *self.samples.last()?;
        if tick >= last.tick as f64 {
            return Some(last);
        }

        let upper = self.samples.partition_point(|s| (s.tick as f64) < tick);
        let a = self.samples[upper - 1];
        let b = self.samples[upper];
        let span = (b.tick - a.tick) as f64;
        let t = ((tick - a.tick as f64) / span) as f32;
        let mut yaw_delta = (b.yaw - a.yaw) % 360.0;
        if yaw_delta > 180.0 { yaw_delta -= 360.0; }
        if yaw_delta < -180.0 { yaw_delta += 360.0; }

        Some(CameraSample {
            tick: tick.floor().max(0.0) as u64,
            position: [
                lerp_f64(a.position[0], b.position[0], f64::from(t)),
                lerp_f64(a.position[1], b.position[1], f64::from(t)),
                lerp_f64(a.position[2], b.position[2], f64::from(t)),
            ],
            yaw: a.yaw + yaw_delta * t,
            pitch: lerp(a.pitch, b.pitch, t),
        })
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn lerp_f64(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}



/// Standalone free-camera pose math. Input sampling and applying this pose
/// through Horizon's camera hook are intentionally kept in the integration layer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FreeCamera {
    pub position: [f64; 3],
    pub yaw: f32,
    pub pitch: f32,
    speed: f64,
}

impl FreeCamera {
    pub fn new(position: [f64; 3], yaw: f32, pitch: f32) -> Option<Self> {
        if !position.iter().all(|v| v.is_finite()) || !yaw.is_finite() || !pitch.is_finite() {
            return None;
        }
        Some(Self { position, yaw, pitch: pitch.clamp(-89.9, 89.9), speed: 1.0 })
    }

    pub fn set_speed(&mut self, speed: f64) -> bool {
        if !speed.is_finite() || !(0.05..=20.0).contains(&speed) {
            return false;
        }
        self.speed = speed;
        true
    }

    pub fn speed(&self) -> f64 {
        self.speed
    }

    pub fn look(&mut self, yaw_delta: f32, pitch_delta: f32) -> bool {
        if !yaw_delta.is_finite() || !pitch_delta.is_finite() {
            return false;
        }
        self.yaw = (self.yaw + yaw_delta).rem_euclid(360.0);
        self.pitch = (self.pitch + pitch_delta).clamp(-89.9, 89.9);
        true
    }

    /// Moves along local forward/right/up axes using normalized input.
    pub fn move_local(&mut self, forward: f64, right: f64, up: f64, elapsed_seconds: f64) -> bool {
        if ![forward, right, up, elapsed_seconds].iter().all(|v| v.is_finite())
            || elapsed_seconds < 0.0
        {
            return false;
        }
        let magnitude = (forward * forward + right * right + up * up).sqrt();
        if magnitude == 0.0 {
            return true;
        }
        let scale = self.speed * elapsed_seconds / magnitude.max(1.0);
        let yaw = f64::from(self.yaw).to_radians();
        let dx = -yaw.sin() * forward + yaw.cos() * right;
        let dz = yaw.cos() * forward + yaw.sin() * right;
        self.position[0] += dx * scale;
        self.position[1] += up * scale;
        self.position[2] += dz * scale;
        true
    }

    pub fn sample(self, tick: u64) -> CameraSample {
        CameraSample { tick, position: self.position, yaw: self.yaw, pitch: self.pitch }
    }
}

/// Playback state for a recording. This is the deterministic control layer;
/// a Horizon render/tick hook still needs to drive it in-game.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Playback {
    cursor: f64,
    speed: f64,
    playing: bool,
}

impl Default for Playback {
    fn default() -> Self {
        Self { cursor: 0.0, speed: 1.0, playing: false }
    }
}

impl Playback {
    pub fn play(&mut self) {
        self.playing = true;
    }

    pub fn pause(&mut self) {
        self.playing = false;
    }

    pub fn is_playing(&self) -> bool {
        self.playing
    }

    pub fn cursor(&self) -> f64 {
        self.cursor
    }

    /// Playback speed is restricted to a safe, predictable range.
    pub fn set_speed(&mut self, speed: f64) -> bool {
        if !speed.is_finite() || !(0.1..=4.0).contains(&speed) {
            return false;
        }
        self.speed = speed;
        true
    }

    pub fn speed(&self) -> f64 {
        self.speed
    }

    pub fn seek(&mut self, tick: f64, recording: &Recording) -> bool {
        if !tick.is_finite() || recording.is_empty() {
            return false;
        }
        let first = recording.samples()[0].tick as f64;
        let last = recording.samples()[recording.len() - 1].tick as f64;
        self.cursor = tick.clamp(first, last);
        true
    }

    /// Advances playback and samples the path with cinematic easing.
    pub fn advance_cinematic(&mut self, elapsed_ticks: f64, recording: &Recording) -> Option<CameraSample> {
        if recording.is_empty() {
            self.pause();
            return None;
        }
        if self.playing {
            if !elapsed_ticks.is_finite() || elapsed_ticks < 0.0 {
                return recording.sample_cinematic_at(self.cursor);
            }
            self.cursor += elapsed_ticks * self.speed;
            let last = recording.samples()[recording.len() - 1].tick as f64;
            if self.cursor >= last {
                self.cursor = last;
                self.pause();
            }
        }
        recording.sample_cinematic_at(self.cursor)
    }

    /// Advances by elapsed game ticks and stops at the final sample.
    pub fn advance(&mut self, elapsed_ticks: f64, recording: &Recording) -> Option<CameraSample> {
        if recording.is_empty() {
            self.pause();
            return None;
        }
        if self.playing {
            if !elapsed_ticks.is_finite() || elapsed_ticks < 0.0 {
                return recording.sample_at(self.cursor);
            }
            self.cursor += elapsed_ticks * self.speed;
            let last = recording.samples()[recording.len() - 1].tick as f64;
            if self.cursor >= last {
                self.cursor = last;
                self.pause();
            }
        }
        recording.sample_at(self.cursor)
    }
}

/// Smoothstep easing for cinematic path progress (0..=1).
pub fn smoothstep(progress: f64) -> f64 {
    let t = progress.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pose(tick: u64, x: f64, yaw: f32) -> CameraSample {
        CameraSample { tick, position: [x, 64.0, 0.0], yaw, pitch: 0.0 }
    }

    #[test]
    fn interpolates_position_and_rotation() {
        let mut r = Recording::new();
        assert!(r.push(pose(0, 0.0, 170.0)));
        assert!(r.push(pose(10, 10.0, -170.0)));
        let mid = r.sample_at(5.0).unwrap();
        assert!((mid.position[0] - 5.0).abs() < 0.001);
        assert!((mid.yaw.abs() - 180.0).abs() < 0.001);
    }

    #[test]
    fn cinematic_interpolation_eases_between_samples() {
        let mut r = Recording::new();
        assert!(r.push(pose(0, 0.0, 0.0)));
        assert!(r.push(pose(10, 10.0, 90.0)));
        let linear = r.sample_at(2.5).unwrap();
        let cinematic = r.sample_cinematic_at(2.5).unwrap();
        assert!(cinematic.position[0] < linear.position[0]);
        assert!((cinematic.position[0] - 1.5625).abs() < 0.001);
    }

    #[test]
    fn rejects_non_finite_samples() {
        let mut r = Recording::new();
        assert!(!r.push(pose(0, f64::NAN, 0.0)));
        assert!(r.is_empty());
    }

    #[test]
    fn rejects_duplicate_or_out_of_order_ticks() {
        let mut r = Recording::new();
        assert!(r.push(pose(5, 1.0, 0.0)));
        assert!(!r.push(pose(5, 2.0, 0.0)));
        assert!(!r.push(pose(4, 3.0, 0.0)));
        assert_eq!(r.len(), 1);
    }

    #[test]
    fn clamps_playback_to_recording_ends() {
        let mut r = Recording::new();
        r.push(pose(4, 2.0, 30.0));
        r.push(pose(8, 6.0, 50.0));
        assert_eq!(r.sample_at(-1.0).unwrap(), r.samples()[0]);
        assert_eq!(r.sample_at(99.0).unwrap(), r.samples()[1]);
    }

    #[test]
    fn discards_oldest_sample_at_capacity() {
        let mut r = Recording::new();
        for tick in 0..=(MAX_SAMPLES as u64) {
            assert!(r.push(pose(tick, tick as f64, 0.0)));
        }
        assert_eq!(r.len(), MAX_SAMPLES);
        assert_eq!(r.samples()[0].tick, 1);
    }

    #[test]
    fn text_round_trip_uses_real_line_breaks() {
        let mut r = Recording::new();
        r.push(pose(1, 2.5, 30.0));
        r.push(pose(2, 3.5, 45.0));
        let encoded = r.to_text();
        assert!(encoded.contains('\n'));
        assert!(!encoded.contains("\\n"));
        let decoded = Recording::from_text(&encoded).unwrap();
        assert_eq!(decoded.len(), 2);
        assert_eq!(decoded.samples()[0].tick, 1);
        assert!((decoded.samples()[0].position[0] - 2.5).abs() < 0.000001);
    }

    #[test]
    fn rejects_bad_header_and_unordered_file() {
        assert!(Recording::from_text("OTHER 1\n").is_err());
        assert!(Recording::from_text(
            "NOVA_REPLAY 1\n2 0 0 0 0 0\n1 0 0 0 0 0\n"
        ).is_err());
    }

    #[test]
    fn playback_pause_seek_speed_and_end_stop() {
        let mut r = Recording::new();
        r.push(pose(10, 0.0, 0.0));
        r.push(pose(20, 10.0, 90.0));
        let mut p = Playback::default();
        assert!(p.seek(12.0, &r));
        assert!(p.set_speed(2.0));
        p.play();
        let sample = p.advance(2.0, &r).unwrap();
        assert!((sample.position[0] - 4.0).abs() < 0.001);
        assert!(p.is_playing());
        p.advance(20.0, &r);
        assert!(!p.is_playing());
        assert_eq!(p.cursor(), 20.0);
    }

    #[test]
    fn playback_rejects_invalid_speed_and_empty_seek() {
        let mut p = Playback::default();
        assert!(!p.set_speed(f64::NAN));
        assert!(!p.set_speed(10.0));
        assert!(!p.seek(2.0, &Recording::new()));
    }

    #[test]
    fn smoothstep_is_bounded_and_eased() {
        assert_eq!(smoothstep(-1.0), 0.0);
        assert_eq!(smoothstep(2.0), 1.0);
        assert!((smoothstep(0.5) - 0.5).abs() < 0.0001);
    }

    #[test]
    fn free_camera_moves_and_clamps_pitch() {
        let mut camera = FreeCamera::new([0.0, 64.0, 0.0], 0.0, 0.0).unwrap();
        assert!(camera.set_speed(2.0));
        assert!(camera.move_local(1.0, 0.0, 0.0, 1.0));
        assert!((camera.position[2] - 2.0).abs() < 0.001);
        assert!(camera.look(90.0, 200.0));
        assert_eq!(camera.yaw, 90.0);
        assert_eq!(camera.pitch, 89.9);
        assert!(!camera.move_local(0.0, 0.0, 0.0, f64::NAN));
    }

    #[test]
    fn free_camera_rejects_invalid_pose_and_speed() {
        assert!(FreeCamera::new([f64::NAN, 0.0, 0.0], 0.0, 0.0).is_none());
        let mut camera = FreeCamera::new([0.0; 3], 0.0, 0.0).unwrap();
        assert!(!camera.set_speed(100.0));
    }
}
