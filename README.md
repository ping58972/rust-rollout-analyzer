# Robotics Rollout Analyzer

A Rust CLI that compares get-up experiment logs and reports episode success, time to stand, and joint torque saturation.

## Measured results

Across six synthetic episodes, the 50 N·m fixture showed 1/3 successes and four knee saturation events in failed episodes. The 80 N·m fixture showed 3/3 successes.

In the 50 N·m fixture, the knee hit or exceeded the torque limit in 4 of 6 knee samples from unsuccessful episodes. The hip did so in 2 of 6. The 80 N·m fixture averaged 1.67 seconds to stand, compared with 2.00 seconds for the single low-limit success.

![Measured results from the reproducible run](docs/results.png)

The raw outputs are available as [`results.json`](docs/results.json).

## Demo

[Watch the 15-second silent demo](docs/demo.mp4). The video uses the recorded results and shows how to run the project.

```bash
git clone https://github.com/ping58972/rust-rollout-analyzer.git
cd rust-rollout-analyzer
cargo run --locked --release -- fixtures/low.csv fixtures/high.csv
```

## Design

![Flow through the project's main components](docs/architecture.png)

The CSV header is `episode,time_s,stood,joint,torque_nm,limit_nm`. Episode IDs are local to each input file. The tool reports an episode with no observed stand as unsuccessful. Truncated and completed failed episodes can be distinguished upstream by checking that the intended capture window is present. The public fixtures are deliberately constructed examples and their success rates describe those fixtures.

## Skills demonstrated

| Skill | How the project applies it | Evidence |
| --- | --- | --- |
| Typed CLI and I/O | Clap collects one or more input paths. The library accepts any Rust Read source, uses csv and Serde to deserialize typed rows, and emits structured JSON with serde_json. | [`src/main.rs`](src/main.rs) |
| Streaming aggregation | A BTreeMap keeps one set of accumulators per episode and joint. Repeated samples at the same time are allowed. Episode and joint state determines output memory use. | [`src/lib.rs`](src/lib.rs) |
| Robotics metrics | A sample saturates if abs(torque_nm) ≥ limit_nm. A successful episode has a standing observation. Time to stand is the first standing timestamp minus the first observed timestamp. The average includes only successful episodes. | [`src/lib.rs`](src/lib.rs) |
| Validation | Tests cover signed saturation, interleaved episodes, missing values, non-finite inputs, nonpositive limits, regressing timestamps, and absent standing observations. | [`src/lib.rs`](src/lib.rs) |

**Stack** · Rust · Clap · Serde · CSV · Robotics Telemetry · Streaming Aggregation · Cargo · rustfmt · Clippy · Git

## Verification

```bash
cargo fmt --all -- --check
cargo test --all-targets --locked
cargo clippy --all-targets --locked -- -D warnings
```

3 Rust tests passed locally with Rust 1.101.0 on macOS 26.7.3 (Apple M4). The demo output and [machine-readable skills and evidence index](docs/evidence.json) are available in the repository.

## Project context

This portfolio prototype was developed with AI assistance. The source, tests, public demo inputs, and captured output document the implementation.
