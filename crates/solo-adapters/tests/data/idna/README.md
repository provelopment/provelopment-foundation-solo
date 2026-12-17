# IDNA corpus — vendored, version-pinned

These are **official, unmodified** conformance files for the two host algorithms this profile is judged
against. Nothing here is regenerated, trimmed or reformatted: each file is byte-identical to the upstream
artifact, and `tests/host_conformance.rs` asserts the recorded SHA-256 before it reads a single row.

| File | Upstream | Bytes | SHA-256 |
|---|---|---|---|
| `IdnaTestV2.txt` | `https://www.unicode.org/Public/idna/latest/IdnaTestV2.txt` (header: `Version: 18.0.0`) | 776 565 | `0236b75c5b20dfd857b3b5cf75509887959d6ab00d6c7bda9b7dc3df518c1fde` |
| `toascii.json` | `https://github.com/web-platform-tests/wpt/blob/master/url/resources/toascii.json` | 9 101 | `644eba9d5b593df8095cfa307222f3014542ff9cc02d555f8e5660059d80470f` |
| `urltestdata.json` | `https://github.com/web-platform-tests/wpt/blob/d29e99bec8fbf722fda01122834433e967427c6d/url/resources/urltestdata.json` | 234 507 | `24b83b7d2f1b29d041822c8b055c94f961caa7a284eaf019d0d5e040d7bd4bef` |

The WPT files are pinned to commit **`d29e99bec8fbf722fda01122834433e967427c6d`**
(2026-11-27T01:32:14Z), not to a branch, so the bytes behind the digest can be fetched again exactly.

## What each file is

* **`IdnaTestV2.txt`** is UTS #46's own conformance corpus. The version this project pins is stated by
  the file's header, which the suite asserts, so it is the same Unicode release as the UCD corpus.
  Each row has seven `;`-separated columns: source, `toUnicode`, its status, `toAsciiN`, its status,
  `toAsciiT`, its status. A blank value inherits the way the file's own header says: a blank `toUnicode`
  is the source, a blank `toAsciiN` is `toUnicode`, a blank status is `[]`, and a blank `toAsciiNStatus`
  is `toUnicodeStatus`. `""` is the empty string. Characters are escaped as `\uXXXX` or `\x{XXXX}`.
  Status codes are `Pn` processing, `Vn` validity, `U1` strict LDH, `An` ToASCII, `Bn` bidi, `Cn`
  joiners and `Xn` `toUnicode`-only issues; an `X*` code does not by itself make `toASCII` fail. Two rows
  carry an unpaired surrogate, which no Rust `&str` can hold, so they are recorded with their status
  rather than exercised.

* **`toascii.json`** is the Web Platform Tests corpus for the URL Standard's *domain to ASCII*, which is
  the conversion a browser performs before it hands a host to the network. A case states `input` and
  either `output` or `output: null` (the conversion fails). Three cases are tagged `urlStandardOnly`,
  meaning they apply to the URL Standard's conversion but not to UTS #46 `ToASCII`.

* **`urltestdata.json`** is the URL parser's corpus: 915 cases, most of which exercise userinfo splitting,
  path normalisation, query handling and relative resolution that this boundary does not implement. Only the
  **authority-only** subset applies to a host validator — an absolute `http`/`https` URL with no credentials,
  no query, no fragment, no percent escape in the authority, an empty path and a port that is not itself the
  thing under test — and `tests/host_conformance.rs` counts every excluded family rather than pretending the
  whole file is a host corpus. For the applicable cases the expected `hostname` is compared with the
  validated canonical host, and `failure: true` cases must be refused.

## Why the two files do not agree

They specify different algorithms. The URL Standard's conversion is deliberately more permissive than
UTS #46 on hyphens, empty labels, DNS length and some validation errors, and this profile enables UTS
#46's `STD3`, hyphen and DNS-length checks. Every disagreement is therefore classified per case by
`tests/host_conformance.rs`: a refusal is only called *declared* when relaxing exactly that named rule
makes the same pinned implementation produce the corpus's expected form, and a refusal that UTS #46
itself makes is reported as a profile difference rather than as a Solo rule.

## Redistribution

`IdnaTestV2.txt`: Copyright © 2026 Unicode®, Inc. Unicode and the Unicode Logo are registered trademarks
of Unicode, Inc. in the U.S. and other countries. Redistribution of unmodified Unicode data files is
permitted under the Unicode Terms of Use; the file is included unmodified and is used here only as
conformance reference data.

`toascii.json` and `urltestdata.json`: Web Platform Tests is distributed under the 3-Clause BSD License.
Copyright © the WPT contributors. The files are included unmodified and are used here only as conformance
reference data.

```text
BSD 3-Clause License

Redistribution and use in source and binary forms, with or without modification, are permitted provided
that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this list of conditions and the
   following disclaimer.
2. Redistributions in binary form must reproduce the above copyright notice, this list of conditions and
   the following disclaimer in the documentation and/or other materials provided with the distribution.
3. Neither the name of the copyright holder nor the names of its contributors may be used to endorse or
   promote products derived from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND ANY EXPRESS OR IMPLIED
WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A
PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY
DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO,
PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION)
HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
POSSIBILITY OF SUCH DAMAGE.
```
