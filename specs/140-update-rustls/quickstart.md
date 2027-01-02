# Reproduce S140

Use the reviewed base `053f396` for both sides of the comparison. In
PowerShell 7, the following check must fail before the update and pass
afterward. It compares the entire file with the expected two substitutions.

```powershell
$base = (git show 053f396:Cargo.lock) -join "`n"
$expected = $base.Replace("name = `"rustls`"`nversion = `"0.23.45`"", "name = `"rustls`"`nversion = `"0.23.49`"")
$expected = $expected.Replace('0d41d731c7d2f962d1ccc364cec258de3c0e93b38c2fb3ba97ac74513048d634', '4f50569e424c72a5b49c9f321ca3ecde65f8eb362d4e4c97d651575eb6bec11f')
if ($LASTEXITCODE -ne 0 -or $expected -ceq $base -or [IO.File]::ReadAllText("$PWD/Cargo.lock") -cne "$expected`n") { throw 'Unexpected lockfile' }
```

To reproduce the update on the base, run
`cargo update --package rustls --precise 0.23.49`. Inspect the complete
diff. If Cargo also changes the `tempfile` reference to `getrandom 0.3.4`,
restore that line to the base value `getrandom 0.4.3`. On the candidate,
run the comparison above and the following checks.

```text
cargo tree --locked --target x86_64-pc-windows-msvc -e normal -i rustls
cargo tree --locked --target x86_64-unknown-linux-gnu -e normal -i rustls
cargo test --locked --lib beacon::api_check::tests
cargo test --locked --test catalog_pipeline
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all --locked
cargo build --release --locked --bin eso-weave
```

Confirm one path through `ureq`, dependency review and both hosted release
builds. Check the four default-branch alerts after owner merge.
