# Staadium

Idiomatic, memory-safe Rust port of Bentley Systems' [`openstaadpy`](https://github.com/BentleySystems/openstaadpy) automation wrapper for `STAAD.Pro`'s `OpenSTAAD` Windows COM API.

## Crate Architecture

- `staadium` — Public facade crate to add to downstream Rust projects. Re-exports `staadium-core` and wires the Windows COM backend automatically on Windows targets.
- `staadium-core` — `#![forbid(unsafe_code)]` domain types, `thiserror` error hierarchy, `ComTransport`/`ComObject` abstraction seam, `MockTransport`, and safe `OpenSTAAD` wrappers.
- `staadium-com` — Isolated `unsafe` Windows `IDispatch`, `VARIANT`, `SAFEARRAY`, and thread-pinned STA `CoInitializeEx` backend using `windows`.

## Quick Start

Add `staadium` as a path or git dependency in your project's `Cargo.toml`:

```toml
[dependencies]
staadium = { path = "/path/to/staadium/crates/staadium" }
# Optional: enable `serde` derives on domain structs or `mock` for unit tests:
# staadium = { path = "...", features = ["serde", "mock"] }
```

Connect to an open `STAAD.Pro` session on Windows and inspect geometry, loads, properties, supports, and analysis results:

```rust,no_run
use staadium::{CoordinateSystem, MemberEnd, Result};

fn main() -> Result<()> {
    let staad = staadium::connect()?;
    println!("STAAD.Pro {}", staad.application_version()?);

    let geom = staad.geometry()?;
    for beam in geom.beam_ids()? {
        let inc = geom.beam_nodes(beam)?;
        println!("Beam {beam}: {} -> {}", inc.start, inc.end);
    }

    let load = staad.load()?;
    for env in load.envelope_ids()? {
        let cases = load.envelope_load_cases(env)?;
        println!("Envelope {env}: {cases:?}");
    }

    let out = staad.output()?;
    if out.are_results_available()? {
        if let Some(first_beam) = geom.beam_ids()?.first().copied() {
            if let Some(first_case) = load.primary_load_case_numbers()?.first().copied() {
                let forces = out.member_end_forces(
                    first_beam,
                    MemberEnd::Start,
                    first_case,
                    CoordinateSystem::Local,
                )?;
                println!("Beam {first_beam} Fx={}, Mz={}", forces.fx, forces.mz);
            }
        }
    }
    Ok(())
}
```

## Development & Cross-Compilation (WSL + Nix)

Run host tests and strict lints on Linux/WSL:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

Cross-compile and verify the Windows COM backend via `flake.nix`:

```bash
nix develop --command cargo xwin clippy --workspace --all-targets --all-features --target x86_64-pc-windows-msvc -- -D warnings
nix develop --command cargo xwin build --examples --target x86_64-pc-windows-msvc
```

Run a read-only live smoke test from WSL against a running Windows `STAAD.Pro` session (redirect stdin `< /dev/null` for non-interactive shells):

```bash
./target/x86_64-pc-windows-msvc/debug/examples/smoke_geometry.exe < /dev/null
./target/x86_64-pc-windows-msvc/debug/examples/smoke_load.exe < /dev/null
./target/x86_64-pc-windows-msvc/debug/examples/smoke_output.exe < /dev/null
./target/x86_64-pc-windows-msvc/debug/examples/smoke_model.exe < /dev/null
```

## Upstream Baseline, Parity & Bug Fixes

- **Tracked upstream snapshot:** [`BentleySystems/openstaadpy`](https://github.com/BentleySystems/openstaadpy) `main` / tag `26.0.1.14` (`233a74351e4903c0e0fc01bd1ef6ad11b584b87a`, committed `2026-09-29`).
- **Module & method parity:** Tracked in [UPSTREAM_PARITY.md](UPSTREAM_PARITY.md) along with instructions for diffing future upstream releases.
- **Confirmed upstream bugs:** Logged in [UPSTREAM_BUGS.md](UPSTREAM_BUGS.md) and fixed in Staadium (e.g. `GetEnvelopeIDs` and `GetLoadListfromLoadEnvelope` returning the filled `SAFEARRAY`s instead of the status integer).
