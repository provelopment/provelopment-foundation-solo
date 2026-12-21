# M1-08 evidence — verbatim command transcript (Actor-operated executions)

Actor: EX. Workspace: alias `solo-ex-m1-08` (private root disclosed only in the Owner return).
All commands were executed by this Actor in this run. Timestamps are UTC and shown where captured.

## A. Entry validation (read-only)

```
git rev-parse --show-toplevel; git remote -v; git status --short --branch; git rev-parse HEAD
```
→ permanent checkout `00.foundation-solo` on `seaop/communication`, HEAD `b0541a2a`, **behind origin by 19**,
5 uncommitted deletions of another actor's records. Not used for work (D-1).

```
git --no-pager log --oneline -3; git --no-pager ls-files .docs; Get-ChildItem -Recurse -File .docs
Get-ChildItem '<private workspace parent>' -Directory | Select-Object -ExpandProperty Name
git cat-file -t cbfc2ffe1162bb8c079b7e5c1478e08b9f079975; git cat-file -t 6ba6d6b5447624e006340540ff59856074e23fe5
git --no-pager branch -a --no-color
```
→ no `solo-ex-m1-08` checkout existed; base commit and tree objects present in the permanent clone
(used only to confirm identity; no work performed there).

```
git ls-remote --heads https://github.com/provelopment/provelopment-foundation-solo.git
```
→ `seaop/communication = 2cfb20a3ac8027a7483b82a2ddc9bc51db17feb8`;
`refs/heads/solo-wo-118-avif-v4-r01 = cbfc2ffe…`; **no** `refs/heads/solo-wo-m1-08-r01`.

## B. Workspace creation and revision materialisation

```
git -c core.autocrlf=false -c core.longpaths=true clone https://github.com/provelopment/provelopment-foundation-solo.git "<private alias root>"
git config core.autocrlf false
git config core.longpaths true
git -c core.longpaths=true checkout -q -B comm 2cfb20a3ac8027a7483b82a2ddc9bc51db17feb8
git status --porcelain
git -c core.longpaths=true checkout -q -B m1-08-verify cbfc2ffe1162bb8c079b7e5c1478e08b9f079975
git rev-parse HEAD; git rev-parse 'HEAD^{tree}'; git rev-parse HEAD^
```

## C. Manifest / inventory verification

```powershell
$m = Get-Content '.seaop/manifest.json' -Raw | ConvertFrom-Json
foreach ($f in $m.files) { (Get-FileHash -LiteralPath $f.path -Algorithm SHA256).Hash.ToLower() -eq $f.sha256 }
# inventory: Get-ChildItem .seaop -Recurse -File  vs  $m.files.path  (Compare-Object)
```
→ 32 entries, **32/32 SHA-256 match**; inventory exact (31 `.seaop` files + `AGENTS.md`).

## D. Host capability

```
cargo --version        # cargo 1.99.1 (5f94df478 2026-08-27)
rustc -vV              # rustc 1.99.1 (58cf8f9c3 2026-10-13), x86_64-pc-windows-msvc, LLVM 23.1.1
(Get-CimInstance Win32_OperatingSystem).Caption/.Version/.BuildNumber
Get-Process cargo,rustc,link            # none → host idle, host-load rule satisfied at entry
Test-Path 'C:\Program Files (x86)\Microsoft Visual Studio\Installer\vswhere.exe'   # False
Get-ChildItem '…\Microsoft Visual Studio' -Recurse -Filter link.exe                  # none
Test-Path 'C:\Program Files (x86)\Windows Kits\10'                                   # False
```

## E. Native canary attempt (blocked)

```powershell
$env:PATH="$env:USERPROFILE\.cargo\bin;$env:PATH"
$env:TEMP="$ws\.temp\m1-08-ex-r1\tmp"; $env:TMP=$env:TEMP    # G05 scratch redirection
Start-Process cargo.exe -ArgumentList 'test','-p','solo-cli','--test','media_worker_host_smoke','--locked','--no-run' `
  -WorkingDirectory $ws -RedirectStandardOutput .temp\…\build-1.out -RedirectStandardError .temp\…\build-1.err -PassThru
```
→ PID 34392, ended within 25 s, exit non-zero: `error: linker link.exe not found` (10 build scripts).
Raw output preserved: `.docs/reports/S12/ex-m1-08/evidence/native-build-linker-failure.log.txt`.

## F. Route validation and matrix repetitions (R1)

```
gh auth status                                    # account provelopment; scopes include 'workflow'
gh run list --workflow=rust-verify.yml --limit 6  # no in-flight run before first dispatch
git show cbfc2ffe:.github/workflows/rust-verify.yml   # trigger/permissions/step order/N102 steps
gh workflow run rust-verify.yml --ref solo-wo-118-avif-v4-r01     # repetition 1 @ 2026-12-21T06:26:17Z
gh workflow run rust-verify.yml --ref solo-wo-118-avif-v4-r01     # repetition 2 @ 2026-12-21T06:36:55Z
gh run view <run> --json jobs --jq '…'                            # status/step outcomes
gh run view <run> --job <job> --log                               # raw step logs (after job completion)
```

## G. Evidence extraction

```powershell
gh run view 50742898482 --job 156582012300 --log | Out-File .temp\m1-08-ex-r1\logs\run1-windows-full.log
Get-Content … | Select-String -Pattern 'n102|N102'  → evidence\run-50742898482-windows-n102-raw.log.txt
```

## H. Publication

```
git checkout -q -B seaop/communication origin/seaop/communication
git add .docs/reports/S12/ex-m1-08 .docs/state/streams/S12.yaml
git commit -m 'EX: M1-08 …'
git push origin seaop/communication        # fast-forward only, no force
git rev-parse HEAD; git ls-remote --heads origin seaop/communication
```
