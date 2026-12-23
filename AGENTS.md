# AGENTS.md — SigmaOS-lutris

## SigmaOS Development Guidelines

- All code must pass `cargo clippy -D warnings`
- Tests follow AAA pattern (Arrange/Act/Assert)
- No hardcoded credentials — use environment variables
- `#![forbid(unsafe_code)]` required
- Commit style: feat/fix/chore/docs prefix

## Component

Category: app-environment

## Repository Skill

- Read `.agents/skills/sigmaos-lutris-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md` (domain-specific rules).
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
