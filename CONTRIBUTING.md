# Contributing to XenoLib

Use [rustup](https://rustup.rs) so Cargo picks up the
[pinned toolchain](rust-toolchain.toml). Run commands from the repository root.

## Choose where to test

| Change | Test location |
| --- | --- |
| A crate's public behavior | The crate's `tests/` directory |
| Internal behavior | Unit tests beside the implementation |
| Record shapes | [Schema checks](crates/xenolib-model/tests/schemas.rs) |
| Wire formats or signatures | [Known answers](test/fixtures) and the crate that reads them |
| Behavior in an application | [XenoNet](https://github.com/willctl/xenonet) or [Xenolith](https://github.com/willctl/xenolith) |

Use synthetic records and test keys. Keep identifiers, signed bytes and
storage formats stable. If a fixture changes, explain why and check it
independently of the implementation that produced it.

## Run the checks

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked --no-fail-fast --features xenolib-os/follow
cargo doc --workspace --locked --no-deps
```

The [CI workflow](.github/workflows/ci.yml) lists the versions for
`cargo deny --locked check` and the Kani checks for `xenolib-id`.

<details>
<summary>Update a generated schema</summary>

Run `cargo test --locked -p xenolib-model --test schemas` to see which
records differ. If the type change is intentional, regenerate the files
from the workspace root in a POSIX shell.

```sh
XENONET_SCHEMAS_WRITE=1 cargo test --locked -p xenolib-model --test schemas
git diff -- schemas
cargo test --locked -p xenolib-model --test schemas
```

Check for untracked files with `git status --short`. Review the compatibility
of added and removed fields with readers in both applications.

</details>

## Update applications

When shipping a crate change, pin both applications to the same full Git
revision. Update XenoNet's fuzz manifest too. Commit each application's
manifest and lockfile changes together. Run integration tests in XenoNet
and application and installer tests in Xenolith.

[Report a vulnerability privately](SECURITY.md)
