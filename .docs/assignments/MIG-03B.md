# Assignment MIG-03B r1 — draft, local paths pending

- Role: EX; authority: pending REV readiness. Objective: establish local migration and verification readiness without changing product source. Separate approved checkout(s), actual Windows and Linux paths supplied by Owner before dispatch. Do not guess.
- Repo https://github.com/provelopment/provelopment-foundation-solo; base accepted `f936b1adbe62bb5fb223c43418327857b56cf73a`, pending candidate `70624006f402aaab38773d6bfad72769fb3575bd`. Pin exact candidate under approved local isolation. Inspect local branch/status, preserve uncommitted work. Retrieve SEAOP documents locally once published.
- Criteria: identify actual Windows/Linux pinned Rust environments, linker, Btrfs/reflink fixtures, native harness, AVIF oracle and security prerequisites; execute applicable local checks with exact revision and results; check current advisories against exact lockfile. Record limitations and N102 evidence if reproducible; no weakening. Maintain `.temp/` and working dirs: remove only confirmed unused/redundant artifacts, preserve evidence, mounts, active resources, Owner work and other streams. Report remaining blockers.
- Scope: local inspection, approved local verification and safe cleanup; no source/config changes, branch merge, dependency upgrade or deployment; applicable free hosted checks require explicitly authorised scope and trigger safety. Publish report through local Git only on confirmed safe ref; route to REV. No actual dispatch until MIG-02 readiness and workspace allocation.

- Apply G08 public/no-deployment policy: local checks preferred; free hosted CI may provide unavailable host/fixture evidence once deployment/cost safety is confirmed. Record actual limitations; do not claim hosted proof as local.

- Model route: qualified Ollama Cloud coding/tool-use model (DeepSeek V4.1 Flash; GLM-5.3 Flash alternative); escalate bounded blockers to higher actor with precise evidence.
