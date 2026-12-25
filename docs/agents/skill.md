# The skill

A short guide that teaches your agent to write and run tests. It's part of bitti, so it always matches the version you have.

```sh
bitti skill
```

This prints it. Many agents need no more than that. Tell yours to run `bitti skill` before it writes a test.

## Install it

To have your agent find it by itself, save it where the agent looks for skills:

```sh
mkdir -p .agents/skills/bitti
bitti skill > .agents/skills/bitti/SKILL.md
```

| Agent | Folder in your project |
|---|---|
| Codex, Gemini CLI, Cline, Kilo and others | `.agents/skills/bitti` |
| Claude Code | `.claude/skills/bitti` |
| Continue | `.continue/skills/bitti` |

Save it again after you update bitti.

## What's in it

[SKILL.md](../../skills/bitti/SKILL.md) is one page: how a test looks, every kind of step and check, how to read a failure, and how to repair it. It asks the agent to check a file with `bitti lint` before it runs it.
