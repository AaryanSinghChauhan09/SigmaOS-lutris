# SigmaOS-lutris

**Lutris game launcher management for SigmaOS**

Part of the [SigmaOS](https://github.com/AaryanSinghChauhan09/Sigma) modular operating system ecosystem.

## Usage

```sh
usage: sigmaos-lutris <command> [args]
commands:
  add <slug> <name> <runner> <install-dir>
  remove <slug>
  playtime <slug> <minutes>
  list
  get <slug>
```

## Development

```bash
cargo test
cargo build --release
```

## License

GPL-3.0-or-later

## See Also

Related SigmaOS **app-environment** repositories:

- [SigmaOS-crossover](../SigmaOS-crossover/README.md) — CrossOver application compatibility bottle manager for SigmaOS
- [SigmaOS-proton](../SigmaOS-proton/README.md) — Proton/Steam Play integration for SigmaOS
- [SigmaOS-raven](../SigmaOS-raven/README.md) — Raven sandboxed application environment for SigmaOS
- [SigmaOS-virtualbox](../SigmaOS-virtualbox/README.md) — VirtualBox VM lifecycle management for SigmaOS
- [SigmaOS-winboat](../SigmaOS-winboat/README.md) — WinBoat Windows application container runtime for SigmaOS
