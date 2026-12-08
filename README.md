# SigmaOS-window-management-library

Compositor / window-manager library

- **Category:** Desktop/UI
- **Engine:** wm_lib
- **Language:** Rust

## Build & Test

```sh
cargo build
cargo test
```

Part of the SigmaOS multi-repository component ecosystem.

## Commands

`sigmaos-window-rules` — Declarative window placement rules.

- `add/remove/list/get/match`
- `path` — print state file location

State persists as JSON under `$XDG_STATE_HOME/sigmaos/`.

## See Also

- [SigmaOS-system](https://github.com/AaryanSinghChauhan09/SigmaOS-system) — Base system orchestration, process supervision, and resource management
