# Editor contributor instructions

Read [setup](docs/development/setup.md), [architecture](docs/architecture/overview.md) and the affected code first. Work within the request. Preserve behavior outside it. Before release, document intentional breaking changes and migrate all affected callers. After release obtain agreement for compatibility breaks. Flag unrelated defects or decisions that alter scope to the user before changing those behaviors. Record explicit user decisions in the task.

## Track every change
Review .agents/tasks/ongoing, blocked and pending. Resume a matching record or create a descriptive Markdown file from [the template](.agents/tasks/template.md) before editing. Move one file between folders. Pending means agreed future work. Ongoing means active. Blocked requires the dependency or question and a next step. Update dates and evidence at milestones and handoffs. Move to completed only after verifying acceptance criteria. Commit the task with its changes.

## Working rules
- Read applicable .agents/skills/<name>/SKILL.md guides. Start with incremental-development and research-first. Use readable-code, maintainable-code, testing and code-review for implementation, documentation for guides and architecture for boundaries. Choose other skills by their descriptions.
- Specialist roles in .codex/agents are optional. Delegate only when authorized. Assign disjoint writes and review combined results.
- Keep upstream changes small and independently testable. Pin evidence to a commit. Keep Bevy and Godot types out of character state. Never commit game data, converted assets, mod files, personal paths or screenshots containing proprietary content.
- Keep prose direct. Maintain topic guides under docs, update inbound links, README and justfile together. Distinguish source findings, proposals and measured results.
- Run just check or its documented equivalents. Inspect the diff, cover errors and state untested configurations explicitly. Reconcile tasks and report remaining risks before delivery. No external PR or release without authorization.
