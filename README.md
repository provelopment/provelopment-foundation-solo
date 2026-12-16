# Foundation Solo

Foundation Solo is an independent Apache-2.0, configuration-first website authoring and publishing foundation for exactly one Entity. It is the Rust realization of [Foundation Uno](https://github.com/provelopment/provelopment-foundation-uno)'s product concept, not a port of its runtime. Uno is the functional reference, not the quality ceiling.

One Entity owns Facets, Sites, Pages and explicitly authored full-locale representations. Sites can publish concurrently under explicit independent host/path bindings. Identity, geography, locale and public addresses remain independent. Ordinary content uses Markdown; advanced compositions use typed, versioned declarative JSON modules. The target is accessible, fast, secure, portable publication with author-friendly validation and preview, no mandatory provider, and a sealed publication pipeline.

## Project navigation

- [Agent entry point](AGENTS.md)
- [SEAOP framework](.seaop/BOOTSTRAP.md)
- [Project definition](.docs/project.md)
- [Architecture and product contracts](.docs/architecture.md)
- [Remaining plan and current assignments](.docs/plan.md)

The repository contains a Rust 2024 four-crate workspace. The current technical candidate is on the existing technical branch; the authoritative operational documentation is on `seaop/communication`. Main is preserved as the legacy baseline and does not contain all accepted technical increments. The current plan and exact Git revisions establish implementation state, not this overview. Solo is not yet a released web authoring product.

Use the pinned toolchain and locked dependencies. See the actual [verification workflow](.github/workflows/rust-verify.yml) for engineering gates. Do not infer a release or deployment from passing tests.

[License](LICENSE) · [Contributing](.github/CONTRIBUTING.md) · [Security](.github/SECURITY.md)
