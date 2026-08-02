use serde::{Deserialize, Serialize};

use crate::tuning::TuningSystem;
use crate::types::{Cents, DirectedInterval, Frequency, MIDINote};

/// A pitch matching challenge: user adjusts pitch to match reference.
///
/// The trial carries its `interval` so frequency derivation never re-derives it
/// from the MIDI-note distance. Playback is reference-relative (Story 87.1): the
/// reference tone sounds equal-tempered and the in-tune target is placed a pure
/// interval above/below it, so the target never depends on the reference note's
/// position relative to A.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PitchMatchingTrial {
    reference_note: MIDINote,
    target_note: MIDINote,
    initial_cent_offset: f64,
    interval: DirectedInterval,
}

impl PitchMatchingTrial {
    pub fn new(
        reference_note: MIDINote,
        target_note: MIDINote,
        initial_cent_offset: f64,
        interval: DirectedInterval,
    ) -> Self {
        debug_assert_eq!(
            reference_note.transposed(interval).ok(),
            Some(target_note),
            "target_note is not reference_note transposed by interval"
        );
        Self {
            reference_note,
            target_note,
            initial_cent_offset,
            interval,
        }
    }

    pub fn reference_note(&self) -> MIDINote {
        self.reference_note
    }

    pub fn target_note(&self) -> MIDINote {
        self.target_note
    }

    pub fn initial_cent_offset(&self) -> f64 {
        self.initial_cent_offset
    }

    pub fn interval(&self) -> DirectedInterval {
        self.interval
    }

    /// The reference tone sounds equal-tempered in every tuning system — only
    /// the interval to the in-tune target is judged (Story 87.1).
    pub fn reference_frequency(&self, reference_pitch: Frequency) -> Frequency {
        TuningSystem::EqualTemperament.frequency_for_note(self.reference_note, reference_pitch)
    }

    /// The in-tune target: the directed interval's size in `tuning_system`
    /// reckoned from the reference note. Slider math and evaluation are relative
    /// to this frequency.
    pub fn in_tune_target_frequency(
        &self,
        tuning_system: TuningSystem,
        reference_pitch: Frequency,
    ) -> Frequency {
        tuning_system.frequency_for_interval(
            self.interval,
            Cents::new(0.0),
            self.reference_note,
            reference_pitch,
        )
    }
}

/// A completed pitch matching attempt with the user's error and metadata.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompletedPitchMatchingTrial {
    reference_note: MIDINote,
    target_note: MIDINote,
    initial_cent_offset: f64,
    user_cent_error: f64,
    tuning_system: TuningSystem,
    timestamp: String,
}

impl CompletedPitchMatchingTrial {
    pub fn new(
        reference_note: MIDINote,
        target_note: MIDINote,
        initial_cent_offset: f64,
        user_cent_error: f64,
        tuning_system: TuningSystem,
        timestamp: String,
    ) -> Self {
        Self {
            reference_note,
            target_note,
            initial_cent_offset,
            user_cent_error,
            tuning_system,
            timestamp,
        }
    }

    pub fn reference_note(&self) -> MIDINote {
        self.reference_note
    }

    pub fn target_note(&self) -> MIDINote {
        self.target_note
    }

    pub fn initial_cent_offset(&self) -> f64 {
        self.initial_cent_offset
    }

    pub fn user_cent_error(&self) -> f64 {
        self.user_cent_error
    }

    pub fn tuning_system(&self) -> TuningSystem {
        self.tuning_system
    }

    pub fn timestamp(&self) -> &str {
        &self.timestamp
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{Direction, Interval};

    /// Coherent directed interval between two notes — for building test trials.
    fn di(reference: MIDINote, target: MIDINote) -> DirectedInterval {
        DirectedInterval::between(reference, target).unwrap()
    }

    fn trial(reference: u8, target: u8, initial_cent_offset: f64) -> PitchMatchingTrial {
        let reference = MIDINote::new(reference);
        let target = MIDINote::new(target);
        PitchMatchingTrial::new(
            reference,
            target,
            initial_cent_offset,
            di(reference, target),
        )
    }

    /// Signed cent distance from `b` up to `a`.
    fn cents_between(a: Frequency, b: Frequency) -> f64 {
        Cents::PER_OCTAVE * (a.raw_value() / b.raw_value()).log2()
    }

    #[test]
    fn test_pitch_matching_challenge_new() {
        let challenge = trial(60, 67, 15.0);
        assert_eq!(challenge.reference_note().raw_value(), 60);
        assert_eq!(challenge.target_note().raw_value(), 67);
        assert_eq!(challenge.initial_cent_offset(), 15.0);
        assert_eq!(
            challenge.interval(),
            DirectedInterval::new(Interval::PerfectFifth, Direction::Up)
        );
    }

    #[test]
    fn test_pitch_matching_challenge_negative_offset() {
        let challenge = trial(69, 69, -18.5);
        assert_eq!(challenge.initial_cent_offset(), -18.5);
    }

    #[test]
    fn test_completed_pitch_matching_new() {
        let completed = CompletedPitchMatchingTrial::new(
            MIDINote::new(60),
            MIDINote::new(67),
            15.0,
            3.2,
            TuningSystem::EqualTemperament,
            "2026-03-03T14:00:00Z".to_string(),
        );
        assert_eq!(completed.reference_note().raw_value(), 60);
        assert_eq!(completed.target_note().raw_value(), 67);
        assert_eq!(completed.initial_cent_offset(), 15.0);
        assert_eq!(completed.user_cent_error(), 3.2);
        assert_eq!(completed.tuning_system(), TuningSystem::EqualTemperament);
        assert_eq!(completed.timestamp(), "2026-03-03T14:00:00Z");
    }

    #[test]
    fn test_completed_pitch_matching_negative_error() {
        let completed = CompletedPitchMatchingTrial::new(
            MIDINote::new(60),
            MIDINote::new(60),
            10.0,
            -5.0,
            TuningSystem::JustIntonation,
            "2026-03-03T14:00:00Z".to_string(),
        );
        assert_eq!(completed.user_cent_error(), -5.0);
    }

    #[test]
    fn test_pitch_matching_challenge_serde_roundtrip() {
        let challenge = trial(60, 67, 15.0);
        let json = serde_json::to_string(&challenge).unwrap();
        let parsed: PitchMatchingTrial = serde_json::from_str(&json).unwrap();
        assert_eq!(challenge, parsed);
    }

    #[test]
    fn test_completed_pitch_matching_serde_roundtrip() {
        let completed = CompletedPitchMatchingTrial::new(
            MIDINote::new(60),
            MIDINote::new(67),
            15.0,
            3.2,
            TuningSystem::EqualTemperament,
            "2026-03-03T14:00:00Z".to_string(),
        );
        let json = serde_json::to_string(&completed).unwrap();
        let parsed: CompletedPitchMatchingTrial = serde_json::from_str(&json).unwrap();
        assert_eq!(completed, parsed);
    }

    // --- Reference-relative frequency (Story 87.1 port) ---

    #[test]
    fn test_reference_frequency_is_always_equal_tempered() {
        // C#4 (MIDI 61) is the "worst root" the old A-rooted path detuned by +41c.
        let t = trial(61, 65, 0.0);
        let expected = TuningSystem::EqualTemperament
            .frequency_for_note(MIDINote::new(61), Frequency::CONCERT_440);
        assert_eq!(t.reference_frequency(Frequency::CONCERT_440), expected);
    }

    #[test]
    fn test_ji_in_tune_target_is_pure_interval_from_worst_root() {
        // The in-tune target sits a pure 5/4 major third (386.314c) above the
        // equal-tempered reference — not the old A-rooted 32/25 (+41c).
        let t = trial(61, 65, 0.0);
        let reference = t.reference_frequency(Frequency::CONCERT_440);
        let target =
            t.in_tune_target_frequency(TuningSystem::JustIntonation, Frequency::CONCERT_440);
        assert!((cents_between(target, reference) - 386.314).abs() < 0.001);
    }

    #[test]
    fn test_ji_in_tune_target_is_root_invariant() {
        let from_cs = trial(61, 65, 0.0); // C#4 → F4
        let from_g = trial(67, 71, 0.0); // G4 → B4
        let rel_cs = cents_between(
            from_cs.in_tune_target_frequency(TuningSystem::JustIntonation, Frequency::CONCERT_440),
            from_cs.reference_frequency(Frequency::CONCERT_440),
        );
        let rel_g = cents_between(
            from_g.in_tune_target_frequency(TuningSystem::JustIntonation, Frequency::CONCERT_440),
            from_g.reference_frequency(Frequency::CONCERT_440),
        );
        assert!((rel_cs - rel_g).abs() < 1e-9);
        assert!((rel_cs - 386.314).abs() < 0.001);
    }
}
