#!/bin/sh
# The plugin's MCP server: `quiet mcp --app` (integrations/codex/PANEL.md). Codex starts it with a
# bare PATH, so the `quiet` command is looked for where Quiet installs it: QUIET_BIN, PATH,
# ~/.local/bin (设置 › 连接 Agent), then inside the app.
for q in "$QUIET_BIN" "$(command -v quiet 2>/dev/null)" "$HOME/.local/bin/quiet" /Applications/Quiet.app/Contents/MacOS/quiet "$HOME/Applications/Quiet.app/Contents/MacOS/quiet"; do
  if [ -n "$q" ] && [ -x "$q" ]; then
    # The oldest quiet this plugin's tools work with: an older one says so (stderr) and runs anyway.
    need=0.2.13; have=$("$q" version 2>/dev/null | sed -n '1s/^quiet //p')
    [ -n "$have" ] && [ "$(printf '%s\n%s\n' "$need" "$have" | sort -t. -k1,1n -k2,2n -k3,3n | head -1)" != "$need" ] &&
      echo "quiet $have is older than this plugin needs ($need): update Quiet from https://quiet.md (quiet updates with it)." >&2
    exec "$q" mcp --app "$@"
  fi
done
echo "quiet: command not found. Install it in Quiet: 设置 › 连接 Agent, or set QUIET_BIN." >&2
exit 127
