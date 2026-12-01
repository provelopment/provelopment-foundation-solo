# Foundation Solo — agent entry point

GitHub main is the canonical documentation channel. Read [README](README.md), [architecture](.documents/architecture.md), [current work](.documents/plan/wip-plan.md) and [latest execution report](.documents/execution-report.md).

The Owner sets product direction. The Master Chief Architect (MCA) maintains documentation, plans and independently accepts work. The implementation agent (IA) implements the current wip-plan, verifies it and replaces the execution report. An Owner execution prompt starts the run; no separate work-order activation or IA SOP is required.

Before working, fetch origin and synchronize the canonical documentation from main into the actual Solo checkout, including removals. Preserve uncommitted Owner work and existing technical branches; do not reset or merge unrelated source. Confirm repository, branch and starting revision. If synchronization would overwrite unrelated work, report the conflict.

Implement the assigned outcome with sound engineering judgment; keep changes focused, verify actual results, preserve security and architecture gates, and report blockers. Do not self-accept or silently expand product scope. Push verified work on the assigned branch and replace .documents/execution-report.md on main. Documentation-only commits are excluded by CI path filters; never skip technical CI. No release, live deployment, destructive Git operation, provider activation or unrelated repository write without Owner authorization.

MCA procedure: [.documents/mca-sop.md](.documents/mca-sop.md).
