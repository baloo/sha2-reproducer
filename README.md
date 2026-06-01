# Reproducer for an LLVM bug

```
$ cargo build
    Updating crates.io index
     Locking 23 packages to latest Rust 1.96.0 compatible versions
   Compiling proc-macro2 v1.0.106
   Compiling unicode-ident v1.0.24
   Compiling quote v1.0.45
   Compiling typenum v1.20.1
   Compiling bitflags v2.11.1
   Compiling cfg-if v1.0.4
   Compiling bit_field v0.10.3
   Compiling uguid v2.2.1
   Compiling cpufeatures v0.3.0
   Compiling log v0.4.30
   Compiling ucs2 v0.3.3
   Compiling uefi-raw v0.14.0
   Compiling syn v2.0.117
   Compiling hybrid-array v0.4.12
   Compiling block-buffer v0.12.0
   Compiling crypto-common v0.2.2
   Compiling digest v0.11.3
   Compiling sha2 v0.11.0
rustc-LLVM ERROR: Do not know how to split the result of this operator!


error: could not compile `sha2` (lib)

Caused by:
  process didn't exit successfully: `$HOME/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin/rustc --crate-name sha2 --edition=2024 $HOME/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/sha2-0.11.0/src/lib.rs --error-format=json --json=diagnostic-rendered-ansi,artifacts,future-incompat --diagnostic-width=284 --crate-type lib --emit=dep-info,metadata,link -C embed-bitcode=no -C debuginfo=2 --warn=unexpected_cfgs --check-cfg 'cfg(sha2_backend, values("soft", "riscv-zknh"))' --check-cfg 'cfg(sha2_256_backend, values("aarch64-sha2", "soft", "riscv-zknh", "x86-sha"))' --check-cfg 'cfg(sha2_512_backend, values("aarch64-sha3", "soft", "riscv-zknh", "x86-avx2"))' --check-cfg 'cfg(sha2_backend_soft, values("compact"))' --check-cfg 'cfg(sha2_backend_riscv_zknh, values("compact"))' --check-cfg 'cfg(docsrs,test)' --check-cfg 'cfg(feature, values("alloc", "default", "oid", "zeroize"))' -C metadata=1d4150c92be4750f -C extra-filename=-4bbca2bc0b3a50ef --out-dir $HOME/temp/sha2-reproducer/target/x86_64-unknown-uefi/debug/deps --target x86_64-unknown-uefi -L dependency=$HOME/temp/sha2-reproducer/target/x86_64-unknown-uefi/debug/deps -L dependency=$HOME/temp/sha2-reproducer/target/debug/deps --extern cfg_if=$HOME/temp/sha2-reproducer/target/x86_64-unknown-uefi/debug/deps/libcfg_if-04d88240d8dde01f.rmeta --extern cpufeatures=$HOME/temp/sha2-reproducer/target/x86_64-unknown-uefi/debug/deps/libcpufeatures-bf34ff4ae7dc0b98.rmeta --extern digest=$HOME/temp/sha2-reproducer/target/x86_64-unknown-uefi/debug/deps/libdigest-0d7d2057898ce499.rmeta --cap-lints allow` (exit status: 101)
```
