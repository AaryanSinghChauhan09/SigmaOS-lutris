# AGENTS.md — SigmaOS-lutris

## SigmaOS Development Guidelines

- All code must pass `cargo clippy -D warnings`
- Tests follow AAA pattern (Arrange/Act/Assert)
- No hardcoded credentials — use environment variables
- `#![forbid(unsafe_code)]` required
- Commit style: feat/fix/chore/docs prefix

## Component

Category: app-environment
