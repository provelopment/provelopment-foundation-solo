---
name: model-allocation
description: Allocate qualified Ollama Cloud and premium models by risk, capability and total cost.
---
# Model allocation — Ollama Cloud first

- Owner authorises Ollama Cloud inference for routine work; ChatGPT/Gemini are selective high-impact resources. Cloud inference does not change role permissions: EX executes in its assigned local project and publishes via local Git only; higher roles write authorised GitHub documentation only. Protect private data, secrets and credentials; confirm approved provider disclosure and account entitlement. No silent fallback or unapproved overage.
- Select by demonstrated task fit, risk, tool reliability, context, independence and cost per accepted outcome. Record exact provider/model/tag (pin revision where supported), account usage/concurrency limits, tool access and qualification evidence. Local hardware limits apply to execution tools/checkouts, not hosted inference. Do not assume unlimited cloud credits or account access.

## Initial routes (catalogue checked 2026-12-16; qualify before production)
| Model | Suggested work | Standard USD input/output per million tokens |
|---|---|---|
| deepseek-v4.1-flash:1214-cloud | Primary EX/EP, MCA first pass | 0.30 / 1.20 |
| glm-5.3-flash:cloud | Routine EX, documentation, independent REV | 0.15 / 0.50 |
| gpt-oss:120b-cloud | Independent EP/REV/AUD reasoning alternative | 0.15 / 0.60 |
| deepseek-v4-pro:cloud | Difficult diagnosis/design | 1.32 / 3.96 |
| glm-5.4:cloud | Complex implementation and agentic work | 1.40 / 4.40 |
| kimi-k3.1-pro:cloud | Large-context investigation; selective | 2.00 / 10.00 |
Rates are catalogue snapshots, not account quotes; confirm current prices, cached/off-peak rates, credits and concurrency. Sources: https://ollama.com/search?c=cloud ; https://ollama.com/pricing ; https://ollama.com/library/deepseek-v4.1-flash . No model is yet SEAOP-qualified by this table alone.

## Hybrid high-impact assignments
- MCA/AUD may be split into first-pass and challenge/refinement invocations of the same role. MCA first pass: qualified Ollama Cloud (default DeepSeek Flash); AUD first pass: qualified independent model from a different family where practical. Publish concise draft with source SHAs, evidence, unresolved decisions/findings, confidence limits and proposed gate. Mark draft; do not grant progression.
- Owner dispatches ChatGPT OR Gemini for high-impact architecture or critical audit challenge/refinement. Reviewer independently derives criteria and checks actual source/evidence before relying on first pass; explicitly confirm, amend or reject claims. Preserve draft in Git history; publish refined authoritative report and decision under role authority. Both premium providers only when residual risk justifies a second opinion. Independence from implementation and prior acceptance remains mandatory; the draft author cannot approve its own engineering work. Audit first-pass and premium refinement do not replace REV or Owner gates.
- Routine EP/EX/REV/AUD: qualified economical Ollama Cloud. Escalate to another qualified Ollama model or premium when capability/risk warrants; no mandatory cheap retry when unsafe. Give failing criteria, relevant diff/evidence, precise question and bounded scope. Higher role proposes solution/snippets in docs; EX alone implements. Return routine work to Ollama Cloud.
- Qualify on bounded representative assignments: accuracy, tool calls, scope, tests, report quality, seeded defect detection and refusal of unauthorised writes. Track actual input/output/cache tokens or credits where available, elapsed time, first-pass acceptance and rework; compare cost per accepted outcome. Never invent usage. Requalify on material model/tag change.
- Load pinned mandatory instructions and relevant context only. No unnecessary copied logs or repeated whole-repo reviews; never omit acceptance-critical evidence. Handoff identifies phase, model route, pinned draft/evidence, decision required and next actor. Owner controls paid usage and provider substitutions.
