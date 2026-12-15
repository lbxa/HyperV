# HyperV skills

These workflows come from the Veracity service in `collusion-bench` and
`macro-epistemics`. Each works from a standalone HyperV checkout.

- [Test-driven development](tdd/SKILL.md) covers service, client and contract regressions.
- [Quality assurance](quality-assurance/SKILL.md) maps protocol changes to the tests that exercise them.
- [Verification](verify/SKILL.md) covers focused checks and the full test suite.
- [Context7](context7-mcp/SKILL.md) covers dependency and tool documentation.

The Codex roles in [`.codex/agents`](../../.codex/agents/) are read-only.
They inherit the caller's model. The [environment](../../.codex/environments/environment.toml)
provides setup and verification commands. The [Stop hook](../../.codex/hooks.json)
allows 30 seconds for fast checks. If they fail, it asks for one repair pass.
Report any remaining failure.
