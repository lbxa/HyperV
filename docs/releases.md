# HyperV releases

Download the archive for Ubuntu 24.04 x86-64 (`x86_64-unknown-linux-gnu`)
or Apple Silicon (`aarch64-apple-darwin`) from
[GitHub Releases](https://github.com/lbxa/HyperV/releases). Download
`SHA256SUMS` alongside it. On Linux, run `sha256sum -c --ignore-missing SHA256SUMS`.
On macOS, compare `shasum -a 256 <archive>` with the matching entry.

Extract the archive and run these commands from inside its directory.

```sh
bash scripts/install-foundry.sh
./hyperv-core --local
```

The script downloads pinned Foundry tools and checks their SHA-256 digest.
Local mode starts a disposable Anvil chain. Use local accounts or testnet
funds only. The service holds signing keys and sees votes before reveal.

For Python 3.12 or later, download the matching wheel and install it with
`python -m pip install ./hyperv_api-*.whl` in a directory with just that wheel.
Use `CoreClient` with the running service. To have `LocalEngine` start it,
pass the extracted directory as `core_engine_dir` and the absolute path to
its `hyperv-core` executable as `binary`.
