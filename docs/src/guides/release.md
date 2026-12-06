# Releasing rnim

## Before a release

1. `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` are green.
2. `cargo deny check` passes (advisories, licenses, bans, sources).
3. `cargo bench -p rnim` on the reference machine meets the v1.0 targets:
   startup < 10 ms, 720p30 54-frame render <= 5 s.
4. `cargo run -p rnim --example feature_checklist` reports PASS on every item.
5. Bump the version in `Cargo.toml` (`[workspace.package] version` keeps every
   crate in lockstep) and add a CHANGELOG entry.

## Publishing to crates.io

Publish in dependency order (each crate lists its crates.io dependencies by
version, so the lower layers must be up first):

1. `rnim-core`
2. `rnim-camera`, `rnim-render`
3. `rnim-mobject`
4. `rnim-text`, `rnim-tex`
5. `rnim-scene`
6. `rnim-anim`
7. `rnim-encode`
8. `rnim-cli`
9. `rnim` (the umbrella crate with `rnim::main!` and the prelude)

```
cargo publish -p rnim-core
cargo publish -p rnim-camera && cargo publish -p rnim-render
...
cargo publish -p rnim
```

Each `cargo publish` runs the same checks as `cargo package --list` plus the
registry upload; if a step fails on packaging, fix and retry that crate (the
upper crates are unaffected until they are published).

## After publishing

- Tag the release: `git tag v0.1.0 && git push --tags`.
- GitHub Actions (`.github/workflows/ci.yml`) runs tests, clippy, cargo-deny,
  bench compile, packaging checks, mdBook build and the feature checklist on
  the tag.
- Deploy the mdBook (e.g. via GitHub Pages) from the built `docs/book` output.
