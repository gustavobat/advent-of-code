# Justfile for advent-of-code
# Simplified shortcuts for running the CLI and linting.
# Examples:
#   just run --year 2025
#   just run --year 2025 --day 5
#   just list --year 2025
#   just get-input --year 2025 --day 1
#   just get-input --year 2025
#   just submit --year 2026 --day 4 --part 1
#   just run-debug --year 2025
#   just bootstrap --year 2026
#   just lint

# Run solvers in release mode (forwards optinal filters).
run *args:
    cargo run --release --bin cli -- run {{ args }}

# Run solvers in debug mode (forwards optional filters).
run-debug *args:
    cargo run --bin cli -- run {{ args }}

# List solvers available (forwards optional filters).
list *args:
    cargo run --release --bin cli -- list {{ args }}

# Download puzzle inputs (requires AOC_SESSION in .env)
get-input *args:
    cargo run --release --bin cli -- get-input {{ args }}

# Submit an answer (runs the solver when --answer is omitted; asks before sending).
submit *args:
    cargo run --release --bin cli -- submit {{ args }}

# Bootstrap a new year crate with a placeholder for day 1.
bootstrap *args:
    cargo run --release --bin cli -- bootstrap {{ args }}

# Lint: run clippy for all targets, then format with nightly rustfmt.
lint:
    cargo clippy --all-targets --all-features -- -D warnings
    cargo +nightly fmt --all
