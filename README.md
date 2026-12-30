# ![XenoLib](docs/xenolib.svg)

XenoLib contains the Rust crates shared by [XenoNet](https://github.com/willctl/xenonet)
and [Xenolith](https://github.com/willctl/xenolith). Both applications use them
to identify devices, check permissions and exchange signed records.

[Crates](#choose-a-crate) · [Example](#use-a-crate) · [Tests](#verify-a-change) · [Security](SECURITY.md)

## Choose a crate

| Task | Crate |
| --- | --- |
| Sign records or track logical time | [xenolib-id](crates/xenolib-id/src/lib.rs) |
| Store keys and check for user presence | [xenolib-keys](crates/xenolib-keys/src/lib.rs) |
| Check what a caller may do | [xenolib-authz](crates/xenolib-authz/src/lib.rs) |
| Read signed feeds and track membership | [xenolib-log](crates/xenolib-log/src/lib.rs) |
| Connect peers and route messages | [xenolib-net](crates/xenolib-net/src/lib.rs) |
| Work with typed records and [JSON schemas](schemas) | [xenolib-model](crates/xenolib-model/src/lib.rs) |
| Format text, dates, URLs and JSON | [xenolib-text](crates/xenolib-text/src/lib.rs) |
| Manage files, locks and processes | [xenolib-os](crates/xenolib-os/src/lib.rs) |
| Run Claude Code or Codex | [xenolib-harness](crates/xenolib-harness/src/lib.rs) |

## Use a crate

Add the Git dependency from the directory containing your `Cargo.toml`.
Use one revision for every XenoLib crate in the same application.

```sh
repo=https://github.com/willctl/xenolib.git
rev=$(git ls-remote "$repo" refs/heads/main | cut -f1)
cargo add xenolib-text --git "$repo" --rev "$rev"
```

For example, [`url::form`](crates/xenolib-text/src/url.rs) encodes spaces
and literal plus signs differently.

```rust
use xenolib_text::url::form;

fn main() {
    let query = form(&[("topic", "C++ notes"), ("page", "2")]);
    assert_eq!(query, "topic=C%2B%2B+notes&page=2");
}
```

<details>
<summary>Which revision does my application use?</summary>

Read the `rev` field in the [XenoNet manifest](https://github.com/willctl/xenonet/blob/main/Cargo.toml)
or the [Xenolith manifest](https://github.com/willctl/xenolith/blob/main/rust/Cargo.toml).
Use that value in place of the lookup above when reproducing a build.
Commit the application manifest and lockfile together.

</details>

## Verify a change

Run the workspace tests. The [contributor guide](CONTRIBUTING.md)
covers schema changes, protocol fixtures and checks in both applications.

```sh
cargo test --workspace --locked --features xenolib-os/follow
```

[Protocol fixtures](test/fixtures) · [Generated schemas](schemas) · [MIT license](LICENSE)
