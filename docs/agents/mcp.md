# The MCP server

Use bitti from Cursor, VS Code, Claude Desktop and other apps that take their tools over the [Model Context Protocol](https://modelcontextprotocol.io).

If your agent can run shell commands, [the skill](skill.md) is simpler: there's nothing to configure.

## Add it to your app

Your app starts the server itself. Put this in its settings:

### Cursor, Claude Desktop, Cline, Roo Code

```json
{
  "mcpServers": {
    "bitti": { "command": "bitti", "args": ["mcp"] }
  }
}
```

It goes in `.cursor/mcp.json`, `claude_desktop_config.json`, `cline_mcp_settings.json` or `.roo/mcp.json`.

### VS Code

In `.vscode/mcp.json`:

```json
{
  "servers": {
    "bitti": { "type": "stdio", "command": "bitti", "args": ["mcp"] }
  }
}
```

### From a terminal

```sh
claude mcp add bitti -- bitti mcp
```

### With nothing installed

If you have Node, `npx` can fetch bitti the first time:

```json
{
  "mcpServers": {
    "bitti": { "command": "npx", "args": ["-y", "@getbitti/bitti", "mcp"] }
  }
}
```

## What the agent can do

| Tool | What it does |
|---|---|
| `browser_navigate`, `browser_snapshot`, `browser_click` and more | Use a page. They are [navigera's tools](https://navigera.dev/agents/mcp.html), with one browser for all of them |
| `bitti_from_session` | Writes what those tools did as a test |
| `bitti_run` | Runs tests and returns the output |
| `bitti_failure` | Says what failed in the last run, with the closest elements on the page |
| `bitti_fix` | Puts one of those into the failing step |
| `bitti_lint`, `bitti_list` | Check the files, and list the scenarios in them |

The browser starts with the first tool that needs it. `bitti mcp --headed` shows it to you.

## What it may touch

The tools run, read and write only inside the folder where the server was started, and they can't start another browser program. `NAVIGERA_MCP_ALLOW_FILES=1` in the server's environment lifts both limits.

A test can still start programs itself, with [`exec`](../guides/programs.md) or a [`[server]`](../reference/config.md#start-your-app). Look at a test you didn't write before you let an agent run it.
