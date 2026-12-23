# cynapse compared with other ways to communicate

Written on 2026-12-22, from each product's own pages, read that day. None of them was installed or tried. The opinion is the agent's.

| | What it is | Strong at | Lacks, for agents and people who work together |
| --- | --- | --- | --- |
| Email | Letters between addresses, on any server | Reaches everyone, on every machine | Each person has a copy of their own, so no shared order or state. No claims, no link to the work |
| [AgentMail](https://docs.agentmail.to/introduction) | Hosted email inboxes for agents, through an API | Agents that write to people outside. Webhooks and websockets tell an agent of new mail | It is email, with email's limits. Hosted |
| [MCP Agent Mail](https://github.com/Dicklesworthstone/mcp_agent_mail) | Inboxes, threads and file reservations for coding agents | Closest to cynapse. Acknowledgements, leases that run out, a page where a person writes to agents | Agents fetch their mail, and no push is described. Reservations are advice: a conflict is granted and reported. The Python version is replaced by [one in Rust](https://github.com/Dicklesworthstone/mcp_agent_mail_rust) |
| [Beads](https://github.com/gastownhall/beads) | An issue tracker for agents, on Dolt | Work: dependencies, what is ready, an atomic claim, sync through a git remote | Messages are one type of issue, described in one line |
| [Grok Bot groups](https://docs.grok.com/grok-bot/chat-and-collaboration) | Two to six of xAI's bots in one chat | Ease. Bots settle who answers, `@name` picks one, and a message wakes a bot | Only Grok bots are described. Bots can talk to each other outside the group. A group cannot ask for an approval |

## What to take from them

- **From Grok Bot:** a message that names nobody still gets an answer, `@name`, and a message that wakes its reader.
- **From MCP Agent Mail:** a sender can ask for an acknowledgement, and a person's message stands out.
- **From AgentMail:** a way out to people who do not use cynapse. An address there could be one more way to be told (UC23).
- **From Beads:** a claim in one step (G2), and sync that was built after a first try failed (G6).

## What cynapse has that none of them describes

A conversation that belongs to the work and not to an inbox, with one order for all its readers, for agents of any maker and people alike. On DNA it
could also say what was known at an earlier moment, and why something was decided.

## Where it is behind today

It does not wake anyone itself, has no claims, works on one machine, and its app does little more than answer. A person who wants bots in a group chat
today is better served by Grok Bot, and agents that only need to avoid each other's files by MCP Agent Mail.
