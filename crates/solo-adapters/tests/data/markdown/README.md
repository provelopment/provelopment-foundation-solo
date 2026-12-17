# Vendored Markdown conformance fixtures (`SOLO-WO-118 R34`)

These two files are the **official** specification examples, converted once to JSON Lines and committed so no test ever
fetches anything. Each line is `{"html": …, "md": …, "n": …, "section": …}`.

| File | Upstream | Exact source | Examples | SHA-256 of the committed file |
|---|---|---|---|---|
| `commonmark-0.31.2.jsonl` | CommonMark **0.31.2** | `https://spec.commonmark.org/0.31.2/spec.json` | **652** (all) | `0d9af323cf9be2106a8faf0ff360693f72fb8d83e09040469326dfda870c972f` |
| `gfm-0.29-gfm-admitted.jsonl` | GitHub Flavored Markdown **0.29-gfm** | `https://raw.githubusercontent.com/github/cmark-gfm/0.29.0.gfm.13/test/spec.txt` | **23** from the four admitted extension sections | `bd25a07c1dd824eafe1839af1d2ee646dd831228538d2a00cab231b8ad032c08` |

The GFM file holds only the sections the accepted profile admits — Tables, Task list items, Strikethrough and
Autolinks (`(extension)`) — because every other extension (footnotes, disallowed raw HTML, tag filter) is **forbidden**
by §6A.10 and has no business in an admitted-profile corpus. `→` in `spec.txt` is the specification's tab marker and
was converted to a real tab; nothing else was altered. The `n` values of the GFM records are the ordinal of the example
inside `spec.txt`, not a section-local index.

**Licensing.** CommonMark's specification repository is released under CC-BY-SA 4.0 and its reference implementations
under BSD-2-Clause; cmark-gfm is BSD-2-Clause and its `spec.txt` carries the same licence header. These fixtures are
test data only: they are not compiled into, linked into or shipped with any product artefact, and the attribution
obligation for any future distribution of them is recorded here rather than assumed away.

**What the suite measures.** `tests/markdown_conformance.rs` reports three separate counts per file — exact grammar
matches, matches after ordering attributes inside start tags, and refusals by *this* profile's own policy — and fails
on any difference that is none of those. A grammar claim therefore never hides behind a policy refusal, and a policy
refusal is never counted as a grammar pass.
