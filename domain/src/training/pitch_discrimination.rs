use serde::{Deserialize, Serialize};

use crate::tuning::TuningSystem;
use crate::types::{DetunedMIDINote, DirectedInterval, Frequency, MIDINote};

/// A pitch discrimination trial: a reference note and a detuned target note a
/// directed interval away.
///
/// The trial carries its `interval` so frequency derivation never re-derives it
/// from the MIDI-note distance. Playback is reference-relative (Story 87.1): the
/// reference tone sounds equal-tempered and the target is placed a pure interval
/// above/below it, so the in-tune point never depends on the reference note's
/// position relative to A.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PitchDiscriminationTrial {
    reference_note: MIDINote,
    target_note: DetunedMIDINote,
    interval: DirectedInterval,
}

impl PitchDiscriminationTrial {
    pub fn new(
        reference_note: MIDINote,
        target_note: DetunedMIDINote,
        interval: DirectedInterval,
    ) -> Self {
        debug_assert_eq!(
            reference_note.transposed(interval).ok(),
            Some(target_note.note),
            "target_note is not reference_note transposed by interval"
        );
        Self {
            reference_note,
            target_note,
            interval,
        }
    }

    pub fn reference_note(&self) -> MIDINote {
        self.reference_note
    }

    pub fn target_note(&self) -> DetunedMIDINote {
        self.target_note
    }

    pub fn interval(&self) -> DirectedInterval {
        self.interval
    }

    /// The reference tone sounds equal-tempered in every tuning system — only
    /// the interval to the target is judged (Story 87.1).
    pub fn reference_frequency(&self, reference_pitch: Frequency) -> Frequency {
        TuningSystem::EqualTemperament.frequency_for_note(self.reference_note, reference_pitch)
    }

    /// In-tune point = the directed interval's size in `tuning_system` reckoned
    /// from the reference note; the target's cent offset detunes on top.
    pub fn target_frequency(
        &self,
        tuning_system: TuningSystem,
        reference_pitch: Frequency,
    ) -> Frequency {
        tuning_system.frequency_for_interval(
            self.interval,
            self.target_note.offset,
            self.reference_note,
            reference_pitch,
        )
    }

    /// Whether the target is tuned sharp (higher) relative to the correct interval.
    ///
    /// Only considers the microtonal detuning offset, not the interval itself.
    /// The user's task is to judge whether the target note is sharp or flat
    /// compared to where the interval should place it.
    pub fn is_target_higher(&self) -> bool {
        self.target_note.offset.raw_value > 0.0
    }

    /// Whether the user's answer (higher/lower) is correct.
    pub fn is_correct(&self, user_answered_higher: bool) -> bool {
        user_answered_higher == self.is_target_higher()
    }
}

/// A completed pitch discrimination trial with the user's answer and metadata.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompletedPitchDiscriminationTrial {
    pitch_discrimination_trial: PitchDiscriminationTrial,
    user_answered_higher: bool,
    tuning_system: TuningSystem,
    timestamp: String,
}

impl CompletedPitchDiscriminationTrial {
    pub fn new(
        pitch_discrimination_trial: PitchDiscriminationTrial,
        user_answered_higher: bool,
        tuning_system: TuningSystem,
        timestamp: String,
    ) -> Self {
        Self {
            pitch_discrimination_trial,
            user_answered_higher,
            tuning_system,
            timestamp,
        }
    }

    pub fn pitch_discrimination_trial(&self) -> &PitchDiscriminationTrial {
        &self.pitch_discrimination_trial
    }

    pub fn user_answered_higher(&self) -> bool {
        self.user_answered_higher
    }

    pub fn tuning_system(&self) -> TuningSystem {
        self.tuning_system
    }

    pub fn timestamp(&self) -> &str {
        &self.timestamp
    }

    /// Whether the user's answer was correct.
    pub fn is_correct(&self) -> bool {
        self.pitch_discrimination_trial
            .is_correct(self.user_answered_higher)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{Cents, Direction, Interval};

    /// Coherent directed interval between two notes — for building test trials.
    fn di(reference: MIDINote, target: MIDINote) -> DirectedInterval {
        DirectedInterval::between(reference, target).unwrap()
    }

    fn detuned(note: u8, offset: f64) -> DetunedMIDINote {
        DetunedMIDINote {
            note: MIDINote::new(note),
            offset: Cents::new(offset),
        }
    }

    fn trial(reference: u8, target: DetunedMIDINote) -> PitchDiscriminationTrial {
        let reference = MIDINote::new(reference);
        PitchDiscriminationTrial::new(reference, target, di(reference, target.note))
    }

    /// Signed cent distance from `b` up to `a`.
    fn cents_between(a: Frequency, b: Frequency) -> f64 {
        Cents::PER_OCTAVE * (a.raw_value() / b.raw_value()).log2()
    }

    #[test]
    fn test_discrimination_trial_is_target_higher_positive_offset() {
        assert!(trial(60, detuned(60, 25.0)).is_target_higher());
    }

    #[test]
    fn test_discrimination_trial_is_target_higher_negative_offset() {
        assert!(!trial(60, detuned(60, -25.0)).is_target_higher());
    }

    #[test]
    fn test_discrimination_trial_is_target_higher_zero_offset() {
        assert!(!trial(60, detuned(60, 0.0)).is_target_higher());
    }

    #[test]
    fn test_is_target_higher_interval_up_with_negative_offset() {
        // Major third up with -50 cent offset → target is flat (not higher)
        assert!(!trial(79, detuned(83, -50.0)).is_target_higher());
    }

    #[test]
    fn test_is_target_higher_interval_down_with_positive_offset() {
        // Perfect fifth down with +50 cent offset → target is sharp (higher)
        assert!(trial(67, detuned(60, 50.0)).is_target_higher());
    }

    #[test]
    fn test_discrimination_trial_is_correct_user_right() {
        let comp = trial(60, detuned(60, 25.0));
        assert!(comp.is_correct(true));
        assert!(!comp.is_correct(false));
    }

    #[test]
    fn test_discrimination_trial_is_correct_user_wrong() {
        let comp = trial(60, detuned(60, -25.0));
        assert!(comp.is_correct(false));
        assert!(!comp.is_correct(true));
    }

    #[test]
    fn test_discrimination_trial_getters() {
        let ref_note = MIDINote::new(60);
        let target = detuned(67, 10.0);
        let comp = trial(60, target);
        assert_eq!(comp.reference_note(), ref_note);
        assert_eq!(comp.target_note(), target);
        assert_eq!(
            comp.interval(),
            DirectedInterval::new(Interval::PerfectFifth, Direction::Up)
        );
    }

    #[test]
    fn test_completed_discrimination_trial_correct() {
        let completed = CompletedPitchDiscriminationTrial::new(
            trial(60, detuned(60, 30.0)),
            true,
            TuningSystem::EqualTemperament,
            "2026-03-03T14:00:00Z".to_string(),
        );
        assert!(completed.is_correct());
    }

    #[test]
    fn test_completed_discrimination_trial_incorrect() {
        let completed = CompletedPitchDiscriminationTrial::new(
            trial(60, detuned(60, 30.0)),
            false,
            TuningSystem::EqualTemperament,
            "2026-03-03T14:00:00Z".to_string(),
        );
        assert!(!completed.is_correct());
    }

    #[test]
    fn test_completed_discrimination_trial_getters() {
        let comp = trial(60, detuned(60, 30.0));
        let completed = CompletedPitchDiscriminationTrial::new(
            comp,
            true,
            TuningSystem::JustIntonation,
            "2026-03-03T14:00:00Z".to_string(),
        );
        assert_eq!(*completed.pitch_discrimination_trial(), comp);
        assert!(completed.user_answered_higher());
        assert_eq!(completed.tuning_system(), TuningSystem::JustIntonation);
        assert_eq!(completed.timestamp(), "2026-03-03T14:00:00Z");
    }

    #[test]
    fn test_discrimination_trial_serde_roundtrip() {
        let comp = trial(60, detuned(67, 25.5));
        let json = serde_json::to_string(&comp).unwrap();
        let parsed: PitchDiscriminationTrial = serde_json::from_str(&json).unwrap();
        assert_eq!(comp, parsed);
    }

    #[test]
    fn test_completed_discrimination_trial_serde_roundtrip() {
        let completed = CompletedPitchDiscriminationTrial::new(
            trial(60, detuned(60, 30.0)),
            true,
            TuningSystem::EqualTemperament,
            "2026-03-03T14:00:00Z".to_string(),
        );
        let json = serde_json::to_string(&completed).unwrap();
        let parsed: CompletedPitchDiscriminationTrial = serde_json::from_str(&json).unwrap();
        assert_eq!(completed, parsed);
    }

    // --- Reference-relative frequency (Story 87.1 port) ---

    /// C#4 (MIDI 61) is the "worst root": the old A-rooted path detuned a major
    /// third from it by +41 cents. Reference-relative playback keeps it pure.
    fn cs4_major_third_up(detune: f64) -> PitchDiscriminationTrial {
        trial(61, detuned(65, detune))
    }

    #[test]
    fn test_reference_frequency_is_always_equal_tempered() {
        let expected = TuningSystem::EqualTemperament
            .frequency_for_note(MIDINote::new(61), Frequency::CONCERT_440);
        assert_eq!(
            cs4_major_third_up(0.0).reference_frequency(Frequency::CONCERT_440),
            expected
        );
    }

    #[test]
    fn test_ji_target_is_pure_interval_from_worst_root() {
        // In-tune (detune 0) JI major third is a pure 5/4 (386.314c) above the
        // equal-tempered reference — not the old A-rooted 32/25 (+41c).
        let t = cs4_major_third_up(0.0);
        let reference = t.reference_frequency(Frequency::CONCERT_440);
        let target = t.target_frequency(TuningSystem::JustIntonation, Frequency::CONCERT_440);
        assert!((cents_between(target, reference) - 386.314).abs() < 0.001);
    }

    #[test]
    fn test_ji_in_tune_relationship_is_root_invariant() {
        // Same directed interval + detune from any reference note ⇒ same
        // reference→target cent relationship.
        let detune = 8.0;
        let from_cs = trial(61, detuned(65, detune)); // C#4 → F4
        let from_g = trial(67, detuned(71, detune)); // G4 → B4
        let rel_cs = cents_between(
            from_cs.target_frequency(TuningSystem::JustIntonation, Frequency::CONCERT_440),
            from_cs.reference_frequency(Frequency::CONCERT_440),
        );
        let rel_g = cents_between(
            from_g.target_frequency(TuningSystem::JustIntonation, Frequency::CONCERT_440),
            from_g.reference_frequency(Frequency::CONCERT_440),
        );
        assert!((rel_cs - rel_g).abs() < 1e-9);
        assert!((rel_cs - (386.314 + detune)).abs() < 0.001);
    }

    #[test]
    fn test_et_target_matches_absolute_conversion() {
        // Equal temperament is root-invariant, so the reference-relative target
        // equals the absolute conversion of the target note.
        let t = cs4_major_third_up(0.0);
        let relative = t.target_frequency(TuningSystem::EqualTemperament, Frequency::CONCERT_440);
        let absolute = TuningSystem::EqualTemperament
            .frequency_for_note(MIDINote::new(65), Frequency::CONCERT_440);
        assert!((relative.raw_value() - absolute.raw_value()).abs() < 1e-9);
    }
}
