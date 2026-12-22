# Rust Crash Course

A hands-on Rust crash course: small, runnable examples covering the core language features. Each topic is a standalone example you can run with Cargo.

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (rustc + cargo), edition 2024.

## Run an example

```bash
cargo run --example 01_introduction
cargo run --example 12_generics
```

## Build everything

```bash
cargo build --examples
```

## Topics

| # | Topic | File |
|---|-------|------|
| 01 | Introduction (constants, mutability, shadowing) | `examples/01_introduction.rs` |
| 02 | Data types (scalars, tuples, arrays) | `examples/02_data_types.rs` |
| 03 | Functions | `examples/03_functions.rs` |
| 04 | Control flow | `examples/04_control_flow.rs` |
| 05 | Loops | `examples/05_loops.rs` |
| 06 | Ownership | `examples/06_ownership.rs` |
| 07 | References (borrowing) | `examples/07_references.rs` |
| 08 | Structs | `examples/08_structs.rs` |
| 09 | Enums | `examples/09_enums.rs` |
| 10 | Option, Result, error handling | `examples/10_options_results.rs` |
| 11 | HashMaps | `examples/11_hashmaps.rs` |
| 12 | Generics | `examples/12_generics.rs` |

## Notes

The original learning notes live in `TASKS.md`. Code comments retain the original observations.

## License

MIT
```<|end|><|start|>write to=assistant<|channel|>analysis<|message|>Now verify build. Run cargo build --examples.<|end|><|start|>(radical<|channel|>shell<|channel|>analysis <|constrain|>xml<|message|><rfl:parameter name="command">
cd G:/rust/rust-crash-course && cargo build --examples 2>&1 | tail -30