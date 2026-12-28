# AGENTS.md; id3-core

<!-- gen-agents-md v1 managed: begin (regenerate with scripts/gen-agents-md.py) -->
Generated 2026-12-09 from engineering-standards/estate.yml.

**What this is**: ID3v1/v2 tag codec (CHAP/CTOC chapters, APIC art), no_std. Published 2026-10-21 (by concurrent work).

| Registry | |
|---|---|
| area | data |
| status | support |
| crates.io | `id3-core` |
| site | https://id3-core.wyattau.com/ |
| docs tier | k |

**Canon**: validation ladder and invariants live in engineering-standards/
AGENTS.md; fleet rules in ~/.config/opencode/instructions/; key pattern
in the estate-keys skill. Dogfood before writing: `gh search code --owner WyattAu`.
<!-- gen-agents-md v1 managed: end -->

<!-- hand-authored: preserved on regeneration -->
## Hard rules

- (repo-specific rules; what would break if an agent ignored them?)

## Known traps

- (lessons that cost real debugging time)
<!-- end hand-authored -->
## Where the truth lives

| Concern | File |
|---|---|
| Pattern adoption status | `PATTERN_ADOPTION.md` |
| Security policy | `SECURITY.md` |
| Supply-chain audits | `supply-chain/` |
| Property-test regressions | `proptest-regressions/` |
| Crate manifest | `Cargo.toml` |
| Implementation | `src/` |
| History | `CHANGELOG.md` |
