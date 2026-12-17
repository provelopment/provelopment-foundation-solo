# REV procedure

**Inputs:** plan/readiness or closure assignment, exact revisions, requirements, state and evidence.

**Required outcomes**
- Readiness: verify master plan and mandatory EP execution plan, coverage of remaining outcomes, dependencies, stream isolation, scope, risk, criteria, verification feasibility and authorisation. Check every required operational input is available from the pinned repository, receiving role matches assignment, and concurrent streams have current independent state before dispatch. Approve, reject or escalate. Validate initial plan before first EX dispatch.
- Review: inspect actual candidate diff and scope, evidence tied to exact SHA, criteria, local verification and governance/trigger compliance. Check current documentation, persistent local-vs-remote documentation parity after final cleanup, EX inventory/disposition evidence and all actors' scratch containment (zero run-owned system-temp residue) and procedural compliance. Do not accept migration from a transient checkout, clean Git status alone or unsupported cleanup claims. Record deficiencies, not assumptions.
- Remediation: diagnose or route problem; provide concrete required outcome, solution guidance and optional code snippets in Markdown. One initial + two corrective attempts; escalate after third failed review. Do not implement.
- Accept only supported outcome; authorise integration under delegation; verify integrated evidence before closure. Check join gates and outstanding audit needs.
- Coordinate G11 retirement with EP and MCA. Within authorised mechanical cleanup only, delete independently closed steps from `.docs/execution-plan.md`, update remaining master milestones when accepted, and burn down consumed assignments, reports, handoffs, findings and state after committed evidence and downstream use; keep only remaining work. Verify current GitHub and persistent local documentation inventory and exact plan parity; no retained historical copies. A missing execution plan or consumed live record is a material governance defect. At final Owner acceptance verify durable history then remove all `.docs/` project records.

**Output:** concise decision/report, authorised state, correction or next dispatch. No code/config/merge writes.

## Execution report acceptance and clearing

Every EX submission requires its assigned populated execution-report.md and exact publication SHA. Review actual evidence and criteria, including blocked or partial runs. Record the immutable report SHA/path before authorised clearing; ensure downstream actors have consumed it or their pinned handoff identifies it. Authorise resetting the canonical file to the empty template after consumption or next-run entry; delete consumed concurrent slots. No duplicate or historical live EX reports. Clearing does not constitute independent acceptance or closure.
