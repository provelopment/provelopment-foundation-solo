# MCA bootstrap — Owner-created repository

Prerequisite: Owner supplies repository URL, objectives, approved SEAOP version, available cloud model capabilities and access. This pilot pack is documentation and non-executable schema data; no source, workflow or deployment code is installed by MCA.

1. Confirm repo identity, CI class (G08), approved ref, runner cost and deployment trigger policy. If empty, use authorised documentation-only initialisation; if unavailable or triggers cannot be verified, stop and ask Owner to resolve. Record the current model capability profile and Ollama Cloud-first allocation policy; no invented model inventory. Establish `seaop/communication` and designated integration target. Do not modify workflow/deployment configuration.
2. Publish AGENTS.md and `.seaop/` reusable documents to communication ref directly. Create only needed `.docs/project.md`, `.docs/architecture.md`, `.docs/plan.md` from templates; populate actual objectives, constraints and strategic outcomes. No empty placeholders in live `.docs/`.
3. Initial project setup may use Owner-authorised Google Drive through ChatGPT/Gemini only. Transfer necessary requirements, decisions and evidence into repository documents, without exposing private data. Check all operational input paths and references using the receiving actor's GitHub-only access; reject external document-store dependencies. After bootstrap no operational actor relies on Drive. Publish planning assignment and EP handoff. Verify remote SHA and paths. Return concise dispatch to Owner. EP elaborates work/dependencies; REV validates initial plan before EX starts.

Live paths: `.docs/state/streams/<stream>.yaml`, `.docs/assignments/<id>.md`, `.docs/reports/<assignment>-<role>.md`, `.docs/handoffs/<id>.md`, `.docs/findings/<id>.md`. Instantiate only when needed. Candidate refs `wo/<stream>/<order>`; separate approved EX local checkouts; coordinate state publication and target integration. No live archive. Final project closure leaves `.docs/` empty; Git history retains all committed records.

EX maintains `.temp/` and its assigned working directories throughout execution; preserve active evidence and other streams.

Pilot limitations: actual credentials, docs-only permissions, class-appropriate trigger configuration, local isolation/materialisation, Windows/Linux evidence and remote readback must be validated for the project. Framework version and schema changes require Owner approval.
