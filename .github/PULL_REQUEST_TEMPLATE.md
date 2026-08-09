<!-- Thanks for contributing. Keep this short; the diff says most of it. -->

## What this changes

<!-- One or two sentences. Link the issue if there is one. -->

## Why

<!-- The problem it solves. -->

## Checklist

- [ ] `cargo test --manifest-path src-tauri/Cargo.toml` passes
- [ ] `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` is clean
- [ ] `cargo fmt --manifest-path src-tauri/Cargo.toml --check` is clean
- [ ] `npm run typecheck` passes
- [ ] If this touches deletion, file selection, or `actions.rs`: **a test demonstrates the safe behaviour**
- [ ] If this adds UI strings: every locale in `src/i18n/` has them
