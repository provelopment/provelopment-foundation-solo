# Foundation Solo — DRAFT proposed Execution Plan (S10 MCA first pass)

**Status:** DRAFT proposal for challenge and EP decomposition; not authorised development and not the canonical [Execution Plan](../../execution-plan.md). Owner: EP after challenge. This first pass reconciles remaining obligations against the observed baseline `solo-wo-118-avif-v4-r01@9a5a38be61f8f9e0bcf7045ee32babf52f00422e` and the accepted evidence pinned in `.docs/execution-report.md`. Master: [draft plan](plan.md). Every EX step requires EP decomposition, REV readiness, an authorised stream/workspace/ref and independent REV review at its exact revision; integration and joins require combined verification.

## 1. Reconciliation of current plan rows and R03–R13 to evidence

| Current row | Observed state at baseline | Draft replacement |
|---|---|---|
| P01 planning | This first pass; challenge pending | M0-01, M0-02 |
| P02 physical mapping/no overwrite; independent candidate framing | Not independently closed; residual in delivery plan | M1-02 |
| P03 Platform catalogue/source/root; revision/root/pin; exact approved catalogue/no refs | Partial (catalogue, Platform read, R119 reload proofs accepted); residuals open | M1-03 |
| P04 Entity namespace/body mutation/presence; acquisition causes/counters/lookup; native directory descendants/residue | Partial; native/host evidence gaps open | M1-04, M1-09 |
| P05 parser hygiene; typed public locations; pure CommonMark/admitted GFM C1 | Partial (Comrak renderer and corpora present; typed locations and hygiene open) | M1-05 |
| P06 governed media/graphic delivery and public projection | Partial; R119 remaining (sealed-boundary geometry, public-safe projection) | M1-06 |
| P07 strict JSON/Markdown selection, schema assistance, diagnostics, safe links, preview | Markdown profile partial; JSON modules absent; no preview/validate command | M3-01, M3-04, M2-01 |
| P08 22 modules and trusted extension lifecycle; Uno 17-family parity | Not implemented (registry/renderer absent; `page_projection` refuses JSON) | M3-01, M3-02 |
| P09 tokens/shell/branding/navigation/theme/dictionaries/RTL/a11y/starter | Not implemented | M3-03 |
| P10 discovery, canonical/alternate/sitemap/robots, SEO, structured data, social previews | Foundations partial (visibility/ledger); outputs absent; alias/entry discovery residual | M1-07, M4-01 |
| P11 owned media, derivatives, captions, consent-gated video, galleries | Inspection/delivery partial; presentation absent | M4-02 |
| P12 public facts, safe links/mailto, SIMPLE contact, replay protection, optional providers | Not implemented (contract settled in charter §6B) | M4-03 |
| P13 portable install, activation, upgrade/rollback/recovery, Uno migration | Not implemented | M5-01, M5-02, M5-03 |
| P14 docs and browser/a11y/perf/security/licensing/distribution evidence | CI gates and architecture checks exist; product assurance absent | M6-01 to M6-04 |
| P15 independent acceptance and release decision | Not authorised, not started | M7-01 to M7-03 |
| New | Baseline/advisory re-proof; address-space/discovery completion; N102; host-evidence matrix; first real vertical slice; join gates | M1-01, M1-07, M1-08, M1-09, M2-01, J1–J6 |

R03–R13 mapping: R03.C→M1-06; R04.A–C→M1-05/M1-07; R04.D→M2-01; R05→M3-01/M3-04; R06→M3-02/M3-03; R07→M1-07/M4-01/M4-02; R08–R09→M4-03; R10→M5-01..M5-03; R11→M6-01..M6-03; R12→M6-04/M7-01; R13→M7-02/M7-03. No accepted obligation is dropped or reopened.

## 2. Planning closure (no implementation authority)

- **M0-01 Independent MCA challenge and canonical finalisation** — Actor: MCA (successor SOLO-MCA-02); pred. none (gate G0). Outcome: independently challenge evidence and drafts; finalise `.docs/plan.md`, `.docs/execution-plan.md` and evidenced bounded corrections to `project.md`/`architecture.md`; retire drafts only after their content is pinned and consumed; commission EP and REV readiness. Acceptance: finalised plans contain remaining obligations only, acyclic DAG, explicit Owner-reserved decisions; drafts referenced by exact SHA before retirement.
- **M0-02 EP decomposition and REV readiness** — Actor: EP → REV; pred. M0-01. Outcome: bounded EX orders (one scope per stream/checkout/ref, allocated local workspace and report slot); REV records readiness. Acceptance: every EX step below decomposed with measurable acceptance and predecessors.

## 3. M1 — Publication authority closure (R03–R04 residuals)

- **M1-01 Baseline verification and advisory re-proof** — EX → REV; pred. M0-02. Run the exact baseline (or first authorised successor revision) through the full locked two-host workflow including cargo-deny against the current RustSec DB; record current host results and any new advisories. Acceptance: all mandatory gates green or a blocking remediation identified; advisory state with run ids recorded. Tests: rust-verify workflow (ubuntu-24.04, windows-2025, avif-oracle), cargo-deny. Risk: new advisory on a pinned crate (R3).
- **M1-02 Publication artefact physical store and candidate framing** — EX; pred. M1-01. Complete physical mapping/no-overwrite and independent candidate framing (preferred/nondefault/twin roots). Acceptance: exact authority and distinct refusal controls for every mapping/framing case; no overwrite; negatives refused. Tests: governed_v2_package, publication_artefact store cases, hosted two-host runs.
- **M1-03 Platform retention and revision pinning** — EX; pred. M1-01 (parallel M1-02; EP confirms disjoint writes). Complete retained Platform catalogue/source/root, opening/closing revision/root/pin, exact approved catalogue/no refs; prove binding and mismatch refusal. Tests: platform_asset_*, governed delivery fixtures.
- **M1-04 Entity acquisition, namespace and native directory closure** — EX; pred. M1-01 (parallel M1-02/03 where files are disjoint). Complete Entity namespace/body mutation/presence, acquisition causes/counters/lookup, native directory descendant authority/residue. Acceptance: bounded failures, exact counters/lookup, no unauthorised effects or residue. Tests: candidate_seal, entity_acquisition, source_set_*, native host cases.
- **M1-05 Parser hygiene, typed public locations and Markdown/GFM C1** — EX; pred. M1-01. Complete bounded parser hygiene, typed public locations, pure CommonMark/admitted GFM C1 evidence. Acceptance: typed output and refusal for malformed/unsafe input; corpora pass; no ad-hoc parser. Tests: markdown_conformance, unicode_conformance, route literals.
- **M1-06 Governed media and public projection closure** — EX; pred. M1-01, M1-02. Complete remaining governed media/graphic delivery and public projection: sealed-boundary exact geometry (r42_01), public-safe output without internal provenance, approved-output correspondence after reload. Acceptance: independently expected source/output facts at the sealed boundary; no private fact publicly retrievable. Tests: governed_graphic_delivery, page_delivery_preparation, governed_v2_package.
- **M1-07 Site address-space and discovery completion** — EX; pred. M1-01. Complete same-host disjoint non-root Site bindings, alias and locale-spelling corrections, locale status/cache/`Vary`/body bytes, exact Site-base location/status, unlisted alias refusal; alias/entry exclusion from inventory and discovery; unlisted reachability only via its canonical address. Acceptance: HTTP-level and inventory evidence per case; exact refusals. Tests: site_addressing, route_ledger, request_resolution, discovery fixtures.
- **M1-08 N102 Windows gate diagnosis** — EX (bounded investigation); pred. M1-01. Root-cause the intermittent Windows isolation-canary failure; fix it or record deterministic evidence and a decision. Acceptance: Windows gate deterministic across documented repeats, or a documented blocking decision. Risk: unresolved cause delays M6.
- **M1-09 Native filesystem and host-evidence matrix** — EX; pred. M1-01. Define mandatory native behaviours (store adoption, no-follow, `/proc` descendants, reparse points, reflink/Btrfs if claimed) and the host evidencing each; close gaps needed for lifecycle. Acceptance: matrix with exact run evidence per behaviour; unverifiable items recorded, not claimed.
- **J1 Join gate — publication authority closure verified** — REV; pred. M1-02, M1-03, M1-04, M1-05, M1-06, M1-07, M1-08, M1-09. Combined verification of all M1 evidence on one revision; accepted residual list empty; two-host and oracle gates green.

## 4. M2 — First real usable local vertical slice (R04.D)

- **M2-01 CLI and delivery adapter vertical slice** — EX; pred. J1. Implement the §6A.15 `validate`, `seal`, `activate`, `preview` commands in solo-cli/adapters with the conditionally selected Axum 0.8.9/Tokio 1.53.2 and Maud 0.27.0 adapters (outer layers only), an optional static-export mode, over the sealed artefact, verified reload, resolver and page projection; no mutable content reads at serving; no listener deployment. Acceptance: real HTTP request matrix (base with/without prefix, Site bindings, locales, visibility, unknown path, canonical), real Page/media responses, static output checked; starter installation usable end to end; browser evidence for the starter Page; C1–C4 proof items demonstrated and marked. Tests: HTTP integration against the real binary, browser smoke, architecture graph check. Risk: toolchain proof gates (R5).
- **J2 Join gate — first usable local slice verified** — REV; pred. M2-01. Combined HTTP/browser evidence at the exact revision; accepted increment recorded.

## 5. M3 — Authoring, 22-module library and accessible presentation (R05–R06)

- **M3-01 Typed JSON module pipeline, registry and generated schemas** — EX; pred. J2. Implement the 22 registered `1.0.0` module contracts, one validation/rendering authority shared with Markdown, generated JSON Schema and contract artifacts (`check-contracts`), strict JSON-first source selection, safe links and JSON Page rendering; diagnostics naming exact authored paths/fields. Acceptance: all 22 modules validate/render; unknown/invalid refused; generated artifacts byte-identical on check; JSON and Markdown parity of visibility behavior. Tests: module registry contract suites, schema generation checks, source selection.
- **M3-02 Module rendering, progressive enhancement and Uno parity benchmark** — EX; pred. M3-01. Render all 22 modules (Maud pre-render plus minimal versioned TypeScript controllers, no-JS behaviour, reduced motion, keyboard); trusted extension lifecycle; Uno 17-family parity benchmark. Acceptance: per-module positive/negative and keyboard/accessibility automated evidence; unknown contract versions inert/refused; browser evidence. Tests: Playwright Chromium/Firefox/WebKit, module cases.
- **M3-03 Design system, shell, navigation, localisation and accessibility** — EX; pred. J2 (parallel M3-01/02 on disjoint files; EP serialises shared templates). Tokens/presets, responsive shell, branding/header/footer, navigation and language switching, theme/width preferences, dictionaries, RTL, starter, accessibility baseline. Acceptance: responsive/keyboard/screen-reader manual and automated evidence; true same-Page language switching; starter within performance budget. Tests: browser/accessibility suites.
- **M3-04 Author diagnostics and guided preview/refresh** — EX; pred. M3-01, M3-03. Actionable diagnostics, safe link/selection refusal UX, deterministic source precedence surfaced in `validate`/`preview`; refresh workflow. Acceptance: every refusal names path/field; no silent fallback; preview equals published result.
- **J3 Join gate — authoring, module library and presentation verified** — REV; pred. M3-02, M3-03, M3-04. Combined verification; 22-module and accessibility evidence accepted.

## 6. M4 — Public discovery and website functionality (R07–R09)

- **M4-01 Public discovery, SEO, structured data and social previews** — EX; pred. J3 (and J1). Canonical/title/description/language, Open Graph/structured data, sitemap/robots/`hreflang`/`x-default`, public-only inventory, unlisted `noindex`/nofollow, alias exclusion. Acceptance: crawler and browser evidence for every locale/visibility class; no fictional translations or locations. Tests: discovery/SEO suites.
- **M4-02 Governed media presentation and consent-gated video** — EX; pred. J3 and decision D-Video. Responsive derivatives, captions, accessible galleries/carousels, consent-gated external video (no provider connection before consent). Acceptance: confinement, consent, accessibility and no-layout-shift evidence; provider grammar/privacy contract implemented exactly.
- **M4-03 Contact, links and optional integrations** — EX; pred. J3. `mailto:` safety, SIMPLE contact (`interaction.contact`) with delivery port/adapter, replay protection, truthful seven outcomes, privacy/retention; static booking/maps/directions links; analytics OFF by default with optional privacy-respecting mode; provider OFF/fault proof. Acceptance: happy path, invalid, abuse/rate, provider OFF/failure tests and browser proof; no delivery claim beyond truth. Tests: F01–F17-derived cases.
- **J4 Join gate — website functionality verified** — REV; pred. M4-01, M4-02, M4-03. Combined crawler/browser/refusal evidence.

## 7. M5 — Lifecycle, distribution and Uno migration (R10)

- **M5-01 Release artefact, installation, activation, rollback and recovery** — EX; pred. J2 (developed against the slice; final acceptance after J4). Version/compatibility rules; immutable release payload construction/verification; clean-room establishment without editing core; separate authored content/secrets; atomic CAS activation; rollback; recovery; retention of last known good (RG11). Acceptance: establish, update, upgrade, roll back, recover and change authorship without identity change; refuse invalid/mismatched payloads; Windows and Linux evidence.
- **M5-02 Explicit Uno migration** — EX; pred. J3. Out-of-runtime Uno→Solo migration with loss/refusal reporting and authored-content preservation; deterministic 1.0.0→2.0.0 and multi-Site handling without guesswork. Acceptance: round-trip and refusal cases; losses reported.
- **M5-03 Clean-room lifecycle and migration drill** — EX; pred. M5-01, M5-02, J4. Install from the exact product artifact, author, publish, upgrade, rollback, recover, migrate; unauthorised cleanup refused. Acceptance: complete drill evidence on both hosts, combined with M4 capabilities.
- **J5 Join gate — lifecycle and migration verified** — REV; pred. M5-03. Combined verification.

## 8. M6 — Hardening, nonfunctional assurance and documentation (R11–R12)

- **M6-01 Security review and remediation (A1)** — EX/REV; pred. J5. Review all surfaces at the exact candidate; resolve release-blocking findings; supply-chain/licence/SBOM; secret and error-disclosure review. Acceptance: no unresolved release-blocking finding; findings recorded with tested corrections or Owner-accepted risk; `cargo deny` green.
- **M6-02 Accessibility, browser and performance assurance** — EX/REV; pred. J5. WCAG 2.2 AA automated + manual across all 22 modules and flows; CWV lab profile; ≤200 KiB initial CSS+JS; cross-browser/responsive/no-JS. Acceptance: evidence per threshold; missing field data recorded, not invented.
- **M6-03 Resilience, stress and documentation coherence** — EX; pred. J5. Multi-Site/full-locale stress matrices; diagnostics; dead-code removal; documentation coherent with delivered behavior.
- **M6-04 First-adopter documentation and acceptance matrix** — EX; pred. J5 and Owner release-policy decisions D-Release. Installation, authoring, customisation, preview, upgrade/recovery, security/support documentation with only verified commands; product acceptance matrix.
- **J6 Join gate — hardening and documentation complete** — REV/AUD as required; pred. M6-01, M6-02, M6-03, M6-04. No release-blocking defects; exact candidate ready.

## 9. M7 — Independent acceptance and separately authorised release (R12.C, R13)

- **M7-01 Independent product acceptance** — REV/AUD (delegated independent authority); pred. J6. Inspect exact candidate, evidence and disclosures; ACCEPT/REVISE/STOP.
- **M7-02 Owner release authorisation** — Owner; pred. M7-01 (ACCEPT). Reserved decision; no implied deployment.
- **M7-03 Release publication and post-release verification** — EX under separate Owner authority; pred. M7-02. Publish the verified artifact without deploying; independently verify identity, checksums/provenance, notices, retrieval/installability; correct discrepancies only under new authority.

## 10. Decisions required before specific steps

- **D-Video** (MCA/Owner): exact consent-gated external-video provider grammar and privacy contract — before M4-02 video work.
- **D-Release** (Owner): Security Maintainer designation, supported-version policy, attribution/NOTICE, SBOM production — before M6-04 and M7-03.
- **D-Baseline** (Owner, if needed): any integration/promotion to `main` beyond the approved baseline — not required for this plan; `main` remains preserved.
- **D-Dependency** (Owner, if needed): any change to §6A.2 pinned packages triggered by new advisories.

## 11. DAG check and parallelism

Acyclic: M0 → M1 (parallel M1-02..M1-09; M1-06 needs M1-02) → J1 → M2-01 → J2 → {M3-01→M3-02; M3-03; M3-04 after M3-01+M3-03} → J3 → {M4-01, M4-02, M4-03 parallel} → J4; M5-01 after J2, M5-02 after J3, M5-03 after M5-01+M5-02+J4 → J5 → {M6-01..M6-04 parallel} → J6 → M7-01 → M7-02 → M7-03. EP may re-order, split or parallelise further after verifying disjoint writes and allocated streams; no step may weaken a gate.

