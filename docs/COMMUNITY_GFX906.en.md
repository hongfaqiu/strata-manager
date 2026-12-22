# Community device guide: dual MI50 (gfx906) running Qwen4-35B-A3B

> **This page is unofficial community content.** It summarises a hands-on guide written by community user [stopcrim007-dot](https://github.com/stopcrim007-dot). It is **not verified by the Strata Manager team** and does not represent official support. Anyone following these instructions does so at their own risk. The guide targets the specific hardware listed below; **it does not apply to other GPUs**. This page is only an index and summary — for the actual steps, use the original repository: [strata-qwen4-gfx906-ubuntu26-guide ↗](https://github.com/stopcrim007-dot/strata-qwen4-gfx906-ubuntu26-guide)

| Item | Detail |
| --- | --- |
| Author | [stopcrim007-dot](https://github.com/stopcrim007-dot) |
| Original repository | [strata-qwen4-gfx906-ubuntu26-guide](https://github.com/stopcrim007-dot/strata-qwen4-gfx906-ubuntu26-guide) (MIT license) |
| Verification date (as stated by the author) | 2026-12-05 |
| Nature | Unofficial, community-written, not verified by the project team |

## Hardware and intended scenario

The author got the Strata engine, a native MTP drafter, a GPU vision encoder and Strata Manager working on this combination:

- **GPUs**: 2 × AMD Radeon Instinct MI50 16 GB (`gfx906` / Vega 20, flashed BIOS, 190 W power limit), 32 GB of HBM2 in total. The author notes that other Vega 20 (`gfx906`) cards — Radeon Pro VII, Radeon VII, MI50 / MI60 — should work too.
- **Host OS**: Ubuntu 26.04 LTS. ROCm lives **only inside the container**, never on the host.
- **Compute stack**: ROCm 6.0.2, isolated in a Distrobox container running Ubuntu 22.04.
- **Model**: Qwen4-35B-A3B UD-Q4_K_XL with a native MTP drafter and a GPU vision encoder, managed through Strata Manager.
- **Other hardware**: Intel Core i7-13700HX (engineering sample) and 64 GB DDR4-2400.

The author's approach: ROCm 6.0.2 officially targets Ubuntu 22.04 only, and ready-made Strata releases ship no `gfx906` kernels, so the engine is built by hand inside a container. With `--kv q4_0` quantising the KV cache, the model fits into 32 GB of HBM2 with every expert resident and no PCIe swapping.

## Numbers the author measured in Manager telemetry

The figures below come from the author's own telemetry (Strata Manager, 150 generations). **They are results on the author's hardware only and are not a performance promise:**

| Metric | Author's measured value |
| --- | --- |
| Decode P50 / P95 | 63.0 / 85.2 tok/s |
| Decode max / mean | 103.1 / 65.1 tok/s |
| Prefill P50 / P95 | 519.2 / 1,145.6 tok/s |
| Prefill max | 1,293.6 tok/s |
| Context length | 131,072 |
| Expert residency | 10,240 / 10,240 (100%, no PCIe swap) |
| HBM2 used | about 26.6 GiB (card 0 about 13.9 GiB + card 1 about 12.7 GiB) |

The author also reports an MTP draft acceptance rate of about 70.5% on a 183-token sample, and notes that the sample is too small to treat as more than an order of magnitude.

## Notes that matter to Manager users

These are pitfalls the author explicitly documented in the original repository — read them before following the guide:

1. **The GPU list must be an array.** Write `gpu` in the card config as `[0, 1]`; the string `"0,1"` activates only the first card.
2. **`args` and `args_written` must match.** The server reads `args_written`, so update both when editing the config by hand.
3. **Set `--max-context 131072` explicitly.** Without it the engine caps the context at 32,768 on first launch.
4. **Native MTP replaces the older external DFlash2 drafter.** The author uses `--spec 4 --spec-min-p 0.5`. Do not reuse an older-guide wrapper that strips `--mtp` and injects DFlash2 flags.
5. **The wrapper injects and strips no flags.** All launch flags live in the model card `config.json`; the wrapper only enters the container and sets the library path.
6. **Do not click "Repair" or "Update Engine" in Manager** (applies through [v0.2.68](https://github.com/hongfaqiu/strata-manager/releases/tag/v0.2.68)). The author notes this overwrites the `engine/strata` wrapper with the stock binary (which has no `gfx906` support); restore the wrapper from step 6 of the original repository if it happens.
7. **Pack the main model with `--compat-bf16`.** The author notes 302 service tensors in the Unsloth build are Q8_0 while the engine needs BF16, so the pack fails without it.
8. **Port 8080 is exclusive.** Old and new cards cannot run at the same time; check the port is free before launching.

For the remaining details (patches, pack building, the Hermes setup, and so on), see the original repository.

## Back to the original repository

This page is only an index and summary — **follow the original repository for the actual steps**:

- [strata-qwen4-gfx906-ubuntu26-guide (README in English, Russian version available) ↗](https://github.com/stopcrim007-dot/strata-qwen4-gfx906-ubuntu26-guide)

## Disclaimer

- This page does not represent official support and is not maintained by the Strata Manager team.
- Anyone following this guide or the original repository does so at their own risk.
- The guide targets the specific hardware the author verified (dual MI50 / `gfx906`); it does not apply to other GPUs.
