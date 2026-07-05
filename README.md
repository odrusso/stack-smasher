# stack-smasher

`stack-smasher` is a `no_std` Rust firmware workspace for a dual-deployment model rocketry flight computer with tracking and radio telemetry.

The repo is split so flight logic stays target-agnostic and fast to test, while STM32/Embassy startup and peripheral ownership stay isolated in the firmware crate.

## Layout

- `crates/stack-smasher-core`: pure `no_std` flight logic, telemetry frames, and static boundary traits.
- `firmware/stm32`: Embassy STM32 executable glue. This crate is built with an explicit STM32 chip feature.
- `.cargo/config.toml`: host and STM32 command aliases.
- `.github/workflows/ci.yml`: host-first CI plus a sample STM32 compile check.

## Commands

Run the developer loop on the host:

```sh
cargo host-check
cargo host-test
cargo host-clippy
```

Check the current STM32 sample target:

```sh
cargo stm32-check
```

Flash/run the sample H562 target with `probe-rs`:

```sh
cargo stm32-run-h562zi
```

The STM32 crate currently uses `stm32h562zi` as a sample chip feature only. Add or switch chip features in `firmware/stm32/Cargo.toml` once the MCU choice is final.
