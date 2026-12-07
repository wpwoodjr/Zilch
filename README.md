# Zilch
Zilch editor developed at the Institute for Cancer Research in early 1980's

`main` is for the redevelopment of Zilch in Rust: an editor core with a terminal front end first and a web front end later. See [architecture-plan.md](architecture-plan.md) for the design and milestones.

## Building

Needs Rust (latest stable, via [rustup](https://rustup.rs)).

```
cargo build --release
target/release/zilch FILE
cargo test
```

Milestone M0 so far: view a file, move and scroll (`j k h l n y b g t e m wt ^J ^K`, the arrows, Home, End, Page Up and Page Down, digits for a repeat count), paste, write it back with `^T`, and exit with Return. `zilch --help` lists the keys.

If you use tmux, set `set -sg escape-time 10` so Esc isn't delayed.

## The original

The original VAX/VMS source is kept on these branches:

| Branch | Contents |
|---|---|
| `window-last` | Latest original version (copyright up to 1988) |
| `window-bug` | Earlier 1986 snapshot, with in-progress `_NEW` drafts |
| `window-old` | Earliest 1986 snapshot |

See [initial-assessment.md](initial-assessment.md) for how the three versions differ.

## Licence

The new code is licensed under either of [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), at your option. The original source on the `window-*` branches is under Apache 2.0.
