# Quiet in Claude

The same MCP server as the [Codex plugin](../codex/README.md), `quiet mcp --app`: the `quiet` and `quiet_run`
tools (read, search and edit your notes, tables and boards through Quiet's engine), and Quiet itself as an MCP
App (`ui://quiet/panel`) where the host shows MCP Apps.

## Claude Code

You need Quiet with its `quiet` command on your PATH (设置 › Agent › 安装命令行工具 on macOS).

```sh
claude plugin marketplace add s1dashu/quiet-md
claude plugin install quiet@quiet
```

(In a session: `/plugin marketplace add s1dashu/quiet-md`, then `/plugin install quiet@quiet`.) Claude Code
in the terminal has no panel: it uses the tools. For the panel, use the Claude app.

## Claude app (chat)

Add the server to `~/Library/Application Support/Claude/claude_desktop_config.json` and restart Claude:

```json
{ "mcpServers": { "quiet": { "command": "/Users/<you>/.local/bin/quiet", "args": ["mcp", "--app"] } } }
```

A local server's MCP App shows inside the conversation; the side panel needs a remote server and
organization access (Claude's documentation). The first time it opens, `quiet` downloads the matching web
build (about 30 MB, signed) as for Codex.

## Differences from Codex

- `ui/message` drafts (`send: false`) are OpenAI's extension. In a host that does not advertise
  `openai/message`, a draft is not sent (the app no longer drafts: a selection goes into the model
  context, which Claude keeps out of sight).
- The thread / global entrypoints and @-mentions are Codex extensions; Claude ignores them.

## Development

`launch.sh` finds `quiet` (`QUIET_BIN`, PATH, `~/.local/bin`, the app). To try a build, add an `env` to the
server in `plugins/quiet/.mcp.json` before installing from a local checkout (`claude plugin marketplace add
<checkout>`): `QUIET_BIN`, `QUIET_WEB_DIR` or `QUIET_WEB_URL`, `QUIET_MD_HOME`.
