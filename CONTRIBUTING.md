# Contributing

Thanks for your interest in tokenfire. Issues and pull requests are welcome.

## Development

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt
```

Try your changes without touching any gist:

```sh
cargo run -p tokenfire -- sync --dry-run --out /tmp/tokenfire-preview
```

## Badge designs

The badge themes are first drawn in Python (`design/badges/generate.py`, standard library only) and then ported to Rust. The Rust renderer is tested against SVGs exported from the Python reference:

```sh
python3 -B design/badges/export_golden.py   # writes crates/tokenfire-core/tests/golden/
cargo test -p tokenfire-core --test golden_scene --test golden_themes
```

If you change a drawing, change the Python reference first, export the goldens again, then update the Rust code until the tests pass.

Mascot sprites live in `design/sprites/` (`tochi.json`, `burnie.json`). Copies used by the CLI are in `crates/tokenfire-core/assets/`.

## Pull requests

- Keep each pull request focused on one change.
- Add or update tests for behavior changes.
- Never commit real usage data, tokens or gist IDs.

## License

By contributing, you agree that your contributions are dual licensed under the MIT and Apache-2.0 licenses, as described in the README.
