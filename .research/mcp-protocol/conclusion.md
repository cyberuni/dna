# Which revisions of MCP should DNA speak?

**Last updated:** December 2026

## Question

What must a server on standard input and output do so that agent programs of every current MCP revision can use it?

## Verdict

Speak both kinds of revision from one process. It takes five methods, and a rule for each older revision.

| Revision | How a client opens | What the server must do |
| --- | --- | --- |
| 2026-07-28 | It may send `server/discover`, or go straight to a request. Each request names its revision in `_meta`. | Answer `server/discover`. Refuse a revision it does not speak with error -32022 and the list of those it does. Put `resultType` in results. |
| 2025-11-25, 2025-06-18 | `initialize`, then the notification `notifications/initialized` | Answer with the same revision when it speaks it, else with its own latest one. |
| 2025-03-26 | The same | The same, and accept several messages sent as one batch. |
| 2024-11-05 | The same | The same as 2025-11-25. |

- One message stands on one line. Nothing else may be written to standard output.
- A refusal by a tool is a result with `isError: true`, so the model can correct itself. An unknown tool is a protocol error.
- `structuredContent` came with 2025-06-18. Sending the same JSON as text too keeps older clients working.
- The server ends when its input closes.

## Confidence

High for what the specification asks. Medium for clients in use: DNA was tried with one real client, Claude Code with a small model, on
2026-12-22. The revision it chose was not recorded.

## Strongest evidence

The specification itself, read on 2026-12-22:

- [Versioning and compatibility, 2026-07-28](https://modelcontextprotocol.io/specification/2026-07-28/basic/versioning), with the
  table of old and new clients and servers
- [Discovery](https://modelcontextprotocol.io/specification/2026-07-28/server/discover) and
  [standard input and output](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/stdio), 2026-07-28
- [Lifecycle, 2025-11-25](https://modelcontextprotocol.io/specification/2025-11-25/basic/lifecycle), and the same page of
  [2025-06-18](https://modelcontextprotocol.io/specification/2025-06-18/basic/lifecycle),
  [2025-03-26](https://modelcontextprotocol.io/specification/2025-03-26/basic/lifecycle) and
  [2024-11-05](https://modelcontextprotocol.io/specification/2024-11-05/basic/lifecycle)
- [Batching in 2025-03-26](https://modelcontextprotocol.io/specification/2025-03-26/basic/index), and
  [its removal in 2025-06-18](https://modelcontextprotocol.io/specification/2025-06-18/changelog)

## Not covered

MCP over the network, tasks, subscriptions, prompts and resources. DNA offers none of them.

## Check again

When a new revision appears, or when an agent program in use fails to connect.
