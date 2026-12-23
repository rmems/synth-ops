//! A toy queue whose effects and interruption states exist only in memory.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interruption {
    BeforeEffect,
    AfterEffect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Job {
    pub id: u32,
    pub value: u32,
    pub interruption: Interruption,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Pending,
    InterruptedBefore,
    EffectRecorded,
    InterruptedAfter,
    Complete,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Outcome {
    pub effects: Vec<(u32, u32)>,
    pub completed: Vec<u32>,
}

/// Run each job through an explicit interruption and resume transition.
pub fn run(jobs: &[Job]) -> Outcome {
    let mut outcome = Outcome {
        effects: Vec::new(),
        completed: Vec::new(),
    };
    for job in jobs {
        let mut state = State::Pending;
        while state != State::Complete {
            state = advance(state, job, &mut outcome.effects);
        }
        outcome.completed.push(job.id);
    }
    outcome
}

fn advance(state: State, job: &Job, effects: &mut Vec<(u32, u32)>) -> State {
    match (state, job.interruption) {
        (State::Pending, Interruption::BeforeEffect) => State::InterruptedBefore,
        (State::Pending, Interruption::AfterEffect) | (State::InterruptedBefore, _) => {
            effects.push((job.id, job.value));
            State::EffectRecorded
        }
        (State::EffectRecorded, Interruption::AfterEffect) => State::InterruptedAfter,
        (State::EffectRecorded | State::InterruptedAfter | State::Complete, _) => State::Complete,
    }
}

/// Project-authored fixture with a fixed, deterministic toy seed.
pub fn fixture(seed: u32) -> Vec<Job> {
    (0..4)
        .map(|id| Job {
            id,
            value: seed.wrapping_add(id * 3) % 10,
            interruption: if id % 2 == 0 {
                Interruption::BeforeEffect
            } else {
                Interruption::AfterEffect
            },
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_seed_is_complete_exactly_once_and_repeatable() {
        let jobs = fixture(7);
        let paths: Vec<_> = jobs.iter().map(|job| job.interruption).collect();
        assert_eq!(
            paths,
            [
                Interruption::BeforeEffect,
                Interruption::AfterEffect,
                Interruption::BeforeEffect,
                Interruption::AfterEffect,
            ]
        );
        let expected = Outcome {
            effects: vec![(0, 7), (1, 0), (2, 3), (3, 6)],
            completed: vec![0, 1, 2, 3],
        };
        let first = run(&jobs);
        let second = run(&fixture(7));
        assert_eq!(first, expected);
        assert_eq!(second, expected);
        assert_eq!(first, second);
    }
}
