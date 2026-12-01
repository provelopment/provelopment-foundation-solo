# Unicode 18.0.0 conformance data — vendored, version-pinned

These are the **official, unmodified** Unicode Character Database files for **Unicode 18.0.0**,
vendored so the conformance corpus runs hermetically and offline on both hosts. Nothing here is
regenerated, trimmed, reformatted or re-encoded: each file is byte-identical to the upstream
artifact, and the test suite asserts the recorded SHA-256 of every file it reads.

| File | Upstream URL | Bytes | SHA-256 |
|---|---|---|---|
| `NormalizationTest.txt` | `https://www.unicode.org/Public/18.0.0/ucd/NormalizationTest.txt` | 2 863 708 | `25a50d816764b04abfb4a646d3eb2b2a803284c3873d9a06757b94fe4513dde3` |
| `CaseFolding.txt` | `https://www.unicode.org/Public/18.0.0/ucd/CaseFolding.txt` | 88 776 | `a004797658a457bec4dc11683e39f69249ea3b595b752dbea6721c4c9f587b0d` |
| `SpecialCasing.txt` | `https://www.unicode.org/Public/18.0.0/ucd/SpecialCasing.txt` | 17 422 | `8538dea57c184f1ef3783885ea79677b10f6efa06423717157e63712f14d1ad2` |
| `UnicodeData.txt` | `https://www.unicode.org/Public/18.0.0/ucd/UnicodeData.txt` | 2 243 593 | `0736451de439ae7baf1425136617da495e09ee5afbe6e394374db7009ea08950` |
| `ReadMe.txt` | `https://www.unicode.org/Public/18.0.0/ucd/ReadMe.txt` | 729 | `b0ea442f29dee90584aacd3665a6e1ce87ffc917a4d31f34e1916d2d6f7f9205` |
| `DerivedCoreProperties.txt` | `https://www.unicode.org/Public/18.0.0/ucd/DerivedCoreProperties.txt` | 1 159 889 | `09c928886a178fcafd93c29e4bd59073a058e5a100b716d425cb563ab50f68c9` |
| `confusables.txt` | `https://www.unicode.org/Public/security/latest/confusables.txt` | 763 128 | `6ed3ee967c9dfdf6677d563c9985182fbc50a2efb7d6059cd57b2e2ce18f5b92` |

Version provenance, independently of the production crates:

* `NormalizationTest.txt`, `CaseFolding.txt` and `SpecialCasing.txt` each carry their own
  `-18.0.0.txt` header, which the suite asserts.
* `UnicodeData.txt` carries no version header at all, so its version is established by the UCD
  `ReadMe.txt` from the same release directory, which states *"final data files for version 18.0.0"*.
  That file is vendored and hash-pinned here for exactly that reason.
* The five digests are the pin: a substituted, older or edited file cannot pass the suite.
* `confusables.txt` is the UTS #39 security data, not part of the UCD. UTS #39 is published as a living
  document, so there is no `Public/security/18.0.0/` directory (it returns HTTP 404); the release is
  stated by the file's own `# Version: 18.0.0` header, which the suite asserts, and pinned by its digest.
  It is not regenerated: the committed skeleton table is re-derived from this file by the same test, so
  the table and the file cannot drift apart.
* `DerivedCoreProperties.txt` carries the `Default_Ignorable_Code_Point` property that UTS #39 §4 step 2
  of `internalSkeleton` removes. It is vendored so that step is proven against the standard's own data
  rather than against the property crate that implements it.

License and terms of use: <https://www.unicode.org/terms_of_use.html> —
Copyright © 2026 Unicode®, Inc. Unicode and the Unicode Logo are registered trademarks of
Unicode, Inc. in the U.S. and other countries. Redistribution of unmodified Unicode data files is
permitted under the Unicode Terms of Use; the files are included unmodified and are used here only
as conformance reference data.
