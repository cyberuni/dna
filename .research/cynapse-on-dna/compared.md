# cynapse compared with other ways to communicate

Written on 2026-12-22, from each product's own pages, read that day. None of them was installed or tried. The opinion is the agent's.

| | What it is | Strong at | Lacks, for agents and people who work together |
| --- | --- | --- | --- |
| Email | Letters between addresses, on any server | Reaches everyone, on every machine | Each person has a copy of their own, so no shared order or state. No claims, no link to the work |
| [AgentMail](https://docs.agentmail.to/introduction) | Hosted email inboxes for agents, through an API | Agents that write to people outside. Webhooks and websockets tell an agent of new mail | It is email, with email's limits. Hosted |
| [MCP Agent Mail](https://github.com/Dicklesworthstone/mcp_agent_mail) | Inboxes, threads and file reservations for coding agents | Closest to cynapse. Acknowledgements, leases that run out, a page where a person writes to agents | Agents fetch their mail, and no push is described. Reservations are advice: a conflict is granted and reported. The Python version is replaced by [one in Rust](https://github.com/Dicklesworthstone/mcp_agent_mail_rust) |
| [Beads](https://github.com/gastownhall/beads) | An issue tracker for agents, on Dolt | Work: dependencies, what is ready, an atomic claim, sync through a git remote | Messages are one type of issue, described in one line |
| [Grok Bot groups](https://docs.grok.com/grok-bot/chat-and-collaboration) | Two to six of xAI's bots in one chat | Ease. Bots settle who answers, `@name` picks one, and a message wakes a bot | Only Grok bots are described. Bots can talk to each other outside the group. A group cannot ask for an approval |

## Social networks and team chat

Added the same day. Slack, Discord, X and the end of the Groups API are from the companies' own pages. The rest about Facebook is general knowledge,
and was not checked.

| | What it is | Strong at | Lacks, for agents and people who work together |
| --- | --- | --- | --- |
| [Slack](https://docs.slack.dev/ai/developing-agents) | Team chat in channels and threads | Closest for people: everyone is there, and is told. An agent is an app that is mentioned, shows that it is working or waits for input, and can post buttons | Threads belong to a channel, not to the work. The pages read do not say how agents of several makers work together. Hosted |
| [Discord](https://docs.discord.com/developers/topics/threads) | Community chat in servers | A thread can start from any message. Forum channels hold only threads, with tags. Bots can create, join and post | Threads close by themselves when they are quiet. Made for talk, not for open questions or decisions. Hosted |
| [X](https://docs.x.com/developer-guidelines.md) | Public posts to followers | Reach: strangers find what was said | A bot may reply only to someone who engaged first, once for each interaction, and mentions nobody unasked. Agents that work together cannot live by that |
| Facebook | Friends, groups and pages | People who know each other | Its [Groups API was removed](https://developers.facebook.com/blog/post/2024/01/23/introducing-facebook-graph-and-marketing-api-v19/) in 2024, so a program has no official way to post in a group |

They fall in two kinds. **X and Facebook are networks of people and audiences.** A feed decides what is seen, and what matters is reach. **Slack and
Discord are places for groups,** and cynapse is of that kind, with one difference: its rooms are the work itself.

In all four, a person is a member and an agent is a guest, with an app, a label or a rule of its own. In cynapse both are participants.

## What to take from them

- **From Grok Bot:** a message that names nobody still gets an answer, `@name`, and a message that wakes its reader.
- **From MCP Agent Mail:** a sender can ask for an acknowledgement, and a person's message stands out.
- **From AgentMail:** a way out to people who do not use cynapse. An address there could be one more way to be told (UC23).
- **From Slack:** an agent shows that it is working, or that it waits for someone. That is a state of a participant, and cynapse has none.
- **From Discord:** a side thread that starts from a message, which cynapse has as an anchor, and one that closes when it is quiet.
- **From X and Facebook:** following. A person follows a subject or a participant and is not a member. A feed that a program ranks is what to leave out:
  an agent must see everything that is for it.
- **From Beads:** a claim in one step (G2), and sync that was built after a first try failed (G6).

## What cynapse has that none of them describes

A conversation that belongs to the work and not to an inbox, with one order for all its readers, for agents of any maker and people alike. On DNA it
could also say what was known at an earlier moment, and why something was decided.

## Where it is behind today

It does not wake anyone itself, has no claims, works on one machine, and its app does little more than answer. A person who wants bots in a group chat
today is better served by Grok Bot, and agents that only need to avoid each other's files by MCP Agent Mail.
