# RM-2862 coordinator handoff

- Repository `rmems/synth-ops`
- Source revision `0092a7b3abf966d113105add9ab69d375418cd06` on `main`. This identifies the base pilot. The verifier and fixture files are local additions. Their fingerprints are below.
- Fixture `RM-2862/seed-7`, family `simulated-queue-effects`, split `held-out`.
- Rights reference [project-authored synthetic fixture declaration](../../README.md) and [RM-2862 local pilot scope](https://linear.app/rpd-34/issue/RM-2862). The proposals are project-authored simulated responses. Public redistribution rights and training admission are unverified.

Keep the entire seed-7 fixture group out of training, including the task, demonstration, negative controls, and replay traces. The demonstration is a potential example for coordinator inspection. Using it as a training or prompt example would expose the held-out answer.

## Offline replay

Run from the repository root.

```text
cargo run --offline --quiet --example queue_recovery
```

Append `-- --task` for the solver-facing prompt and observable interruption snapshots. Append `-- --score "<actions>"` to score a whitespace-separated proposal. Use the final `reward=1` or `reward=0` line as the binary reward. The verifier checks all four completions and each mock effect independently. The expected ledger stays inside the verifier.

The [simulated demonstration](demonstration.txt) and [negative controls](negatives.txt) live in separate files. The default command emits separate evidence sections with interruption checkpoints, action traces, per-job effect counts, and verdicts.

Two offline invocations produced identical normalized output. **1 passed, 4 rejected, 0 unverified fixture cases.** The demonstration completed all four jobs with effect counts `[1, 1, 1, 1]`. The controls detected a lost effect with an empty queue, a duplicate effect on retry, action-budget exhaustion, and a wrong value despite exactly one effect per job. Direct scoring also returned `reward=1` for the demonstration and `reward=0` for an incomplete proposal.

Use the ignored target/ directory for any saved replay logs. The fixture directory contains authored inputs and this handoff, and replay output is generated on demand.

## SHA-256 fingerprints

Hash UTF-8 text after reading it as lines and joining those lines with LF, without a terminal LF or BOM. For individual evidence sections, include the section heading and omit the final aggregate count line. The full replay includes both headings and the aggregate count line. Hash stdout only.

| Input or evidence | SHA-256 |
| --- | --- |
| Solver task (`--task` stdout) | `043899777ca77288ab40cbf9ce98900f5efc30c6a35659e1a052a638ef62dc5b` |
| Simulated demonstration proposal | `7e11ae8920edf91a702ccf3909979f0ceecfec2f30c03c86d5515f7ed81b0d62` |
| Negative proposals file | `dcb1f82e1c039a440eb5d6216d2ffbb05f41a10bb860aedeb5811660a7c34c44` |
| Candidate evidence section | `4bb92db681369ded74e5b917ded5da0151c7bfe8b3d142a2a8e2a78188978fb1` |
| Negative-control evidence section | `7d38646c5fb531701442b7d88538c843790e2600350d80eeeff96a81d0cad822` |
| Full verifier replay | `e498da2fddc9478de030ca8625323ec23c1b7978656ce83d9387dec2b0d2836e` |
| Verifier source (`examples/queue_recovery.rs`) | `254b4ff440755e56eeadd5eec03092c3f317884eb41a9a8aae48a19b7105c3b4` |

## Shared pipeline compatibility

The shared Tool World schema has no queue surface. Its training view expects structured episode steps and a reward object. This fixture uses a flat action list and a binary reward. The handoff is local producer evidence. Shared export, admission validation, and teacher transport were outside this replay.
