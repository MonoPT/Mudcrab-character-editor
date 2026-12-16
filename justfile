build:
    cargo build --locked --workspace

fmt:
    cargo fmt --all

check:
    python3 scripts/check.py
