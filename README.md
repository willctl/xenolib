<img src="mark.svg" width="78" align="right" alt="">

# XenoLib

Rust crates for [XenoNet](https://github.com/willctl/xenonet) and
[Xenolith](https://github.com/willctl/xenolith). Both applications use the same
code to identify devices, verify signed histories and exchange records.

## Choose a crate

| Crate | Use it for |
| --- | --- |
| [xenolib-id](crates/xenolib-id) | Keys, signatures and a hybrid logical clock |
| [xenolib-keys](crates/xenolib-keys) | Platform key storage and user presence checks |
| [xenolib-authz](crates/xenolib-authz) | Checking a request against permissions at the receiver |
| [xenolib-log](crates/xenolib-log) | Signed feeds, device rosters and space membership |
| [xenolib-net](crates/xenolib-net) | Envelopes, peer connections and relays |
| [xenolib-model](crates/xenolib-model) | Typed records, IDs and [JSON Schemas](schemas) |
| [xenolib-text](crates/xenolib-text) | JSON, UTF-16, ordering and time formats |
| [xenolib-os](crates/xenolib-os) | Files, locks, processes and platform services |
| [xenolib-harness](crates/xenolib-harness) | Finding Claude Code or Codex and running a single request |

## Use a crate

These packages are Git dependencies. To add one from a shell with Git and Cargo,
resolve the revision once and reuse it for every XenoLib dependency.

```sh
repo=https://github.com/willctl/xenolib.git
rev=$(git ls-remote "$repo" refs/heads/main | cut -f1)
cargo add xenolib-text --git "$repo" --rev "$rev"
```

Commit the manifest and lockfile together. To match an application exactly,
use the revision in its [XenoNet manifest](https://github.com/willctl/xenonet/blob/main/Cargo.toml)
or [Xenolith manifest](https://github.com/willctl/xenolith/blob/main/rust/Cargo.toml).

## Verify a change

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked --features xenolib-os/follow
cargo doc --workspace --no-deps --locked
```

The [known answers](test/fixtures) cover IDs, signed feeds and messages.
The model tests compare the types with the checked-in schemas and the price
tables with provider snapshots in `integrations/`. Review changes to those
files alongside the corresponding XenoNet tests. Protocol names such as
`xenonet-net/2` are part of the signed data.

Earlier history and the design references in the source live in
[XenoNet](https://github.com/willctl/xenonet/tree/07242657f4d104361089b70d3610b86949c68cc4/docs/design).
[MIT license](LICENSE)
