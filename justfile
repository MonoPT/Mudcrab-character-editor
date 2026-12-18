packages := "-p mudcrab-tri -p mudcrab-character -p mudcrab-character-bevy -p mudcrab-tri-nif"

build:
    cargo build --locked {{packages}}

fmt:
    cargo fmt --all

check:
    uv run --no-project --python ">=3.11" scripts/check.py

check-mudcrab:
    cargo test --locked {{packages}}
