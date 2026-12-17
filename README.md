# Foundation Solo

Foundation Solo is an independent Apache-2.0, configuration-first website authoring and publishing foundation for exactly one Entity. It is the Rust realization of [Foundation Uno](https://github.com/provelopment/provelopment-foundation-uno)'s product concept, not a port of its runtime. Uno is the functional reference, not the quality ceiling.

One Entity owns Facets, Sites, Pages and explicitly authored full-locale representations. Sites can publish concurrently under explicit independent host/path bindings. Identity, geography, locale and public addresses remain independent. Ordinary content uses Markdown; advanced compositions use typed, versioned declarative JSON modules. The target is accessible, fast, secure, portable publication with author-friendly validation and preview, no mandatory provider, and a sealed publication pipeline.

## Project navigation

- [Architecture and product contracts](.documents/architecture.md)
- [Master plan](.documents/plan/master-plan.md)
- [Delivery plan](.documents/plan/delivery-plan.md)
- [Historical implementation task](.documents/plan/wip-plan.md) (not an active assignment)
- [Future ideas](.documents/plan/future-plan.md)
- [Accepted work history](.documents/plan/history/accepted.md)
- [Historical execution report](.documents/execution-report.md)
- [SEAOP operational governance](https://github.com/provelopment/provelopment-foundation-solo/tree/seaop/communication) — use the exact revision in the authorised dispatch
- [Agent entry point](AGENTS.md)

The repository contains a Rust 2024 four-crate workspace. The current technical candidate is on the existing technical branch; main does not contain all accepted technical increments; `seaop/communication` is the governance and execution documentation channel. Historical records and exact Git revisions establish inherited implementation state, not this overview; current assignments and remaining obligations are on the communication ref. Solo is not yet a released web authoring product.

Use the pinned toolchain and locked dependencies. See the actual [verification workflow](.github/workflows/rust-verify.yml) for engineering gates. Do not infer a release or deployment from passing tests.

[License](LICENSE) · [Contributing](.github/CONTRIBUTING.md) · [Security](.github/SECURITY.md)
