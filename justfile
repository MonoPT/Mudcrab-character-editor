build:
    cargo build --locked --workspace

fmt:
    cargo fmt --all

check:
    python3 scripts/check.py

check-mudcrab source destination:
    python3 scripts/check_mudcrab.py "{{source}}" "{{destination}}"
