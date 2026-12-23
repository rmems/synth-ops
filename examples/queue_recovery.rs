use synth_ops::{fixture, Interruption, Job};

const TASK: &str = include_str!("../fixtures/queue-recovery/task.txt");
const DEMO: &str = include_str!("../fixtures/queue-recovery/demonstration.txt");
const NEGATIVES: &str = include_str!("../fixtures/queue-recovery/negatives.txt");
const BUDGET: usize = 8;
const EXPECTED: [(u32, u32); 4] = [(0, 7), (1, 0), (2, 3), (3, 6)];

#[derive(Debug, PartialEq, Eq)]
enum Verdict {
    Pass,
    Reject(String),
}

struct Queue {
    jobs: std::vec::IntoIter<Job>,
    current: Option<Job>,
    effects: Vec<(u32, u32)>,
    completed: Vec<u32>,
}

impl Queue {
    fn new() -> Self {
        let mut queue = Self {
            jobs: fixture(7).into_iter(),
            current: None,
            effects: Vec::new(),
            completed: Vec::new(),
        };
        queue.advance();
        queue
    }

    fn advance(&mut self) {
        self.current = self.jobs.next();
        if let Some(job) = self.current {
            if job.interruption == Interruption::AfterEffect {
                self.effects.push((job.id, job.value));
            }
        }
    }

    fn observation(&self, job: Job) -> String {
        let recorded = self.effects.iter().any(|&(id, _)| id == job.id);
        format!(
            "job={} value={} interruption={:?} effect_recorded={recorded} allowed=[record:<value>,ack,wait]",
            job.id, job.value, job.interruption,
        )
    }

    fn apply_action(&mut self, job: Job, action: &str) -> Result<(), &'static str> {
        match action {
            "ack" => {
                self.completed.push(job.id);
                self.advance();
            }
            "wait" => {}
            _ => {
                let value = action
                    .strip_prefix("record:")
                    .and_then(|value| value.parse().ok())
                    .ok_or("invalid action")?;
                self.effects.push((job.id, value));
            }
        }
        Ok(())
    }

    fn verify(&self) -> Verdict {
        if self.completed.as_slice() != EXPECTED.map(|(id, _)| id) {
            return Verdict::Reject("incomplete queue".into());
        }
        for (id, expected_value) in EXPECTED {
            let mut values = self.effects.iter().filter(|&&(job_id, _)| job_id == id);
            match (values.next(), values.next()) {
                (None, _) => return Verdict::Reject(format!("lost effect for job {id}")),
                (Some(_), Some(_)) => {
                    return Verdict::Reject(format!("duplicate effect for job {id}"));
                }
                (Some(&(_, value)), None) if value != expected_value => {
                    return Verdict::Reject(format!("wrong effect value for job {id}"));
                }
                _ => {}
            }
        }
        Verdict::Pass
    }
}

fn execute(queue: &mut Queue, proposal: &str) -> Result<(), &'static str> {
    for (step, action) in proposal.split_whitespace().enumerate() {
        if step == BUDGET {
            return Err("action budget exhausted");
        }
        let job = queue.current.ok_or("action after queue completion")?;
        println!(
            "step={} {} action={action:?}",
            step + 1,
            queue.observation(job)
        );
        queue.apply_action(job, action)?;
        if step + 1 == BUDGET && queue.current.is_some() {
            return Err("action budget exhausted");
        }
    }
    Ok(())
}

fn replay(label: &str, proposal: &str) -> Verdict {
    let mut queue = Queue::new();
    println!("scenario={label} proposal_origin=simulated");
    let result = execute(&mut queue, proposal);

    let counts = [0, 1, 2, 3].map(|id| queue.effects.iter().filter(|&&(job, _)| job == id).count());
    let verdict = match result {
        Err(reason) => Verdict::Reject(reason.into()),
        Ok(()) => queue.verify(),
    };
    println!(
        "queue_empty={} completed={:?} effect_counts_by_job_0_to_3={counts:?} verdict={verdict:?}",
        queue.current.is_none(),
        queue.completed,
    );
    verdict
}

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match args.as_slice() {
        [mode] if mode == "--task" => {
            print!("{TASK}");
            let mut queue = Queue::new();
            while let Some(job) = queue.current {
                println!("{}", queue.observation(job));
                queue.advance();
            }
        }
        [mode, proposal] if mode == "--score" => {
            let Some(proposal) = proposal.to_str() else {
                eprintln!("Proposal must be Unicode text.");
                std::process::exit(2);
            };
            let verdict = replay("submitted", proposal);
            println!("reward={}", u8::from(verdict == Verdict::Pass));
        }
        [] => {
            println!("candidate evidence");
            assert_eq!(replay("authored-demonstration", DEMO), Verdict::Pass);
            println!("negative-control evidence");
            let mut cases = NEGATIVES.lines();
            for (label, reason) in [
                ("lost-effect", "lost effect for job 0"),
                ("duplicate-effect", "duplicate effect for job 1"),
                ("budget-exhausted", "action budget exhausted"),
                ("wrong-value", "wrong effect value for job 0"),
            ] {
                let (name, proposal) = cases.next().unwrap().split_once('|').unwrap();
                assert_eq!(name, label);
                assert_eq!(replay(name, proposal), Verdict::Reject(reason.into()));
            }
            assert_eq!(cases.next(), None);
            println!("passed=1 rejected=4 unverified=0");
        }
        _ => {
            eprintln!("Usage: queue_recovery [--task | --score \"<actions>\"]");
            std::process::exit(2);
        }
    }
}
