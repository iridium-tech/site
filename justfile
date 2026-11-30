run: css
    #!/usr/bin/env bash
    tailwindcss -i src/static/css/input.css -o src/static/css/site.css --watch --silent &
    tailwind=$!
    trap 'kill "$tailwind" 2>/dev/null' EXIT INT TERM
    cargo watch -d 0.2 -w src -w content -i src/static/css/site.css \
        -s "rustywind --write --output-css-file src/static/css/site.css src/templates && cargo run --features dev"

format: css
    cargo fmt
    rustywind --write --output-css-file src/static/css/site.css src/templates
    biome format --write src/static/js/dev.js src/static/js/site.js src/static/css/input.css playwright.config.ts e2e

check: css
    cargo fmt --check
    rustywind --check-formatted --output-css-file src/static/css/site.css src/templates
    biome check src/static/js/dev.js src/static/js/site.js playwright.config.ts e2e
    cargo clippy --all-targets --all-features -- -D warnings
    cargo test --all-features

e2e: css
    npm run e2e

[positional-arguments]
icon name *options:
    bash scripts/icon.sh "$@"

hooks:
    prek install

build: css
    rustywind --write --output-css-file src/static/css/site.css src/templates
    cargo build --release

[private]
css:
    tailwindcss -i src/static/css/input.css -o src/static/css/site.css
