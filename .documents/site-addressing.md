# Concurrent Site addressing — architecture contract

One Entity may concurrently publish every authored Site, independently of Facet/Site identity, location or locale. Each Site has exactly one canonical HTTP(S) base and zero or more explicit migration aliases. This supersedes the old single Entity base model. Use a versioned strict manifest transition, not a second serving authority.

## Authored model

Next manifest schema: 2.0.0. Replace root `base` with `siteBindings`, an array of closed objects:
- `facetId`, `siteId`: exact qualified Site within the manifest's one Entity.
- `canonical`: absolute origin plus optional path prefix.
- `aliases`: optional array of equivalent absolute base addresses, up to eight.
- `landing`: optional Site-local Page ID, eligible for public locale selection only.

Optional root `defaultSite`: closed object with facetId and siteId; must reference a bound Site. It is an operator/entry preference, not a publication selector, fallback for unknown hosts or an implicit new address. A Site without landing returns not-found at its base root. Every authored Site has exactly one binding, no duplicates or omitted Sites. No order-dependent selection.

Example (address portion only):
```json
{
  "siteBindings": [
    {"facetId":"main","siteId":"corporate","canonical":"https://example.org/corporate","landing":"home"},
    {"facetId":"main","siteId":"services","canonical":"https://example.org/services"},
    {"facetId":"regional","siteId":"main","canonical":"https://example.de","aliases":["https://old.example.de"]}
  ],
  "defaultSite":{"facetId":"main","siteId":"corporate"}
}
```

The remaining manifest, exact contract versions, source selection and EFS grammar are unchanged except as necessary for this version. A 1.0.0 single-Site manifest can be explicitly migrated deterministically, preserving identity and address; a multi-Site legacy manifest requires explicit bindings rather than guessed allocation. Do not silently accept v1 as v2, or maintain two independent parsers/serving policies. Existing v1 preflight tests remain evidence and must not be weakened; the implementation may stage the schema transition separately.

## Address validation and ownership

- Parse and normalize with the approved URL/IDNA policy (see archived charter §6.2J, §6A.7); use a vetted pinned implementation and real conformance evidence, not handwritten IDNA. DNS A-label comparison, normalized scheme/host/effective port, strict host syntax, no credentials, query, fragment, ambiguous separators, encoded traversal or unsafe prefixes. HTTPS is preferred for public use; HTTP remains explicitly supported for compatible local/declared delivery. No network lookup during validation. Refuse ambiguous browser-interpreted numeric hosts (including abbreviated, integer, octal, hexadecimal and malformed numeric IPv4 forms); permit canonical dotted-decimal IPv4 and bracketed IPv6. Check normalized IDNA output as well as authored input against browser host interpretation, so distinct validated origin identities cannot collapse in ordinary browser navigation.
- Canonical prefix is empty or a slash-separated validated path without a trailing slash. Prefix routing is exact segment-boundary matching. Reuse the pinned Unicode route grammar and full-fold NFC comparison for collision safety; canonical prefix spelling follows the approved base profile. Reject reserved namespaces. Normalize equivalent default ports and host spellings before comparing.
- Across all canonical and alias bindings on one normalized authority, reject identical or ancestor/descendant prefixes, including case-fold/NFC equivalents and the root prefix overlapping another prefix. Sibling disjoint prefixes are allowed, different authorities may reuse paths. This conservative first-release rule prevents ambiguous ownership without priority rules. Validate aliases in the same global index, regardless of declaration order. Do not treat an alias as a separate publisher.
- The complete route ledger later scopes every Page, locale, entry and alias claim to the bound Site, applies the prefix once, and checks collisions across the final address space including reserved product endpoints. Same Page IDs and local route strings in different disjoint Sites are legal.
- Request resolution must trust only validated configured bindings and the adapter's verified authority, never arbitrary forwarded headers. Unknown authority or out-of-scope path refuses; no default-Site fallback. Stable alias redirects resolve an actual public target only, never advertise unlisted content. Canonical URLs, assets, alternates, sitemap, SEO and preference scope derive from the resolved Site, never the request Host. No cross-Site locale fallback. Actual DNS/TLS/provider setup remains separate.

## Evidence

Prove single Site, disjoint same-host Sites, different hosts, duplicate Site IDs under different Facets, explicit default/no default, config-only rebinding without EFS changes, aliases, unsafe addresses, normalized collisions, nested/root overlaps, missing/foreign/duplicate bindings, declaration-order independence and migration refusal. Bind validated results to the exact manifest snapshot digest, not merely Entity identity. The v2 address, visibility and Unicode route-literal passes must share one immutable parsed source and cannot be mixed across revisions; no serving or publication authority until later integrated validation. Preserve N134 and all existing security/architecture gates.
