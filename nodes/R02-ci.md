# R02 — ci

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | R01, X05 | none | S |

**Owns:** `.github/`, the GitHub Actions workflow `.github/workflows/ci.yml`: the test, feature-build and lint jobs every push to `main` and every pull request runs.

## Purpose
`.github/workflows/ci.yml` (workflow `CI`) runs on a push to `main` and on every pull request, with
`CARGO_TERM_COLOR: always` and `RUSTFLAGS: -D warnings` for all jobs, so a compiler warning fails CI.
- **test**, named `test (stable)` and `test (1.75)` (a matrix of the two toolchains, `fail-fast: false`, 20-minute
  timeout, `ubuntu-latest`): installs the toolchain (`--profile minimal`) and `xvfb` and `x11-utils` (for `xprop`),
  then runs the graph's gate `cargo test --all-features` with `PROTOLITH_REQUIRE_XVFB=1` (a missing Xvfb fails the
  end-to-end tests instead of skipping them), then a stress loop: ten runs of
  `cargo test --test xvfb -q -- --test-threads=16`, stopping at the first failure.
- **features**: `cargo build --no-default-features` alone and with each of `x11`, `x11-dns`, `fbdev`, `canvas`,
  `bmp`, `font`, `font-terminus-16` and `ui`, on the runner's default toolchain.
- **lint**: adds `rustfmt` and `clippy`, then `cargo fmt --check`, `cargo clippy --all-targets --all-features`
  (warnings denied by the workflow's `RUSTFLAGS`) and `cargo doc --no-deps` with `RUSTDOCFLAGS: -D warnings`.

AGENTS.md's pre-commit list is the same set of commands, run locally.

## Tests
No test runs the workflow; it is the place the gate and CI's other checks run. A node's CI evidence (AGENTS.md,
"CI evidence") is this workflow's `test` job output.

## Changes
none: imported

## Gate
- **R02-AC-1** — CI runs on every push to `main` and every pull request, and denies warnings in every job (`RUSTFLAGS: -D warnings`). *Verify:* unpinned: no test runs the workflow.
- **R02-AC-2** — The `test` job runs `PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features` on stable and on 1.75 with Xvfb and `xprop` installed, then ten parallel runs (`--test-threads=16`) of the `xvfb` tests. *Verify:* unpinned: no test runs the workflow.
- **R02-AC-3** — The `features` job builds the crate with no default features, alone and with each of `x11`, `x11-dns`, `fbdev`, `canvas`, `bmp`, `font`, `font-terminus-16` and `ui`. *Verify:* unpinned: no test runs the workflow.
- **R02-AC-4** — The `lint` job checks formatting (`cargo fmt --check`), clippy over all targets and features, and rustdoc with warnings denied. *Verify:* unpinned: no test runs the workflow.

## Risks
- The `features` and `lint` jobs install no toolchain of their own: they use whatever stable Rust the runner
  image carries, so a new clippy or rustc lint on the image can turn them red with no change here.
- The stress loop uses `-q`, which prints no per-test `... FAILED` line the graph's `fail_pattern` reads; only the
  gate step's output is the node's gate evidence.
- `CARGO_TERM_COLOR: always` puts colour escape codes into the job log; AGENTS.md ("CI's output") says to strip
  them, and a fetched log's timestamp prefix, before matching `fail_pattern`.
