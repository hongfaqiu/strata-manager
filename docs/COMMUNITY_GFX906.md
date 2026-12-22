# 社区设备指南：双 MI50（gfx906）跑 Qwen4-35B-A3B

> **本页是非官方社区内容。** 本文整理自社区用户 [stopcrim007-dot](https://github.com/stopcrim007-dot) 编写的实操教程，**未经 Strata Manager 团队验证**，不代表官方支持。按指南操作产生的风险由使用者自行承担。指南针对下面列出的特定硬件，**其它显卡不适用**。本页只是一份索引与摘要，实际步骤请以原仓库为准：[strata-qwen4-gfx906-ubuntu26-guide ↗](https://github.com/stopcrim007-dot/strata-qwen4-gfx906-ubuntu26-guide)

| 项目 | 信息 |
| --- | --- |
| 作者 | [stopcrim007-dot](https://github.com/stopcrim007-dot) |
| 原仓库 | [strata-qwen4-gfx906-ubuntu26-guide](https://github.com/stopcrim007-dot/strata-qwen4-gfx906-ubuntu26-guide)（MIT 许可） |
| 作者标注的验证日期 | 2026-12-05 |
| 性质 | 非官方、社区编写、未经团队验证 |

## 硬件与适用场景

作者在下列组合上跑通了 Strata 引擎、原生 MTP 草稿、GPU 视觉编码器和 Strata Manager：

- **显卡**：2 × AMD Radeon Instinct MI50 16 GB（`gfx906` / Vega 20，刷过 BIOS，190 W 功耗限制），合计 32 GB HBM2。作者说明同为 Vega 20（`gfx906`）的 Radeon Pro VII、Radeon VII、MI50 / MI60 也可。
- **主机系统**：Ubuntu 26.04 LTS，ROCm **只装在容器里**，不装在主机上。
- **计算栈**：ROCm 6.0.2，隔离在 Distrobox 容器（容器内 Ubuntu 22.04）中运行。
- **模型**：Qwen4-35B-A3B UD-Q4_K_XL，配合原生 MTP 草稿与 GPU 视觉编码器，接入 Strata Manager 管理。
- **其它硬件**：作者使用 Intel Core i7-13700HX（工程样品）、64 GB DDR4-2400 内存。

作者的思路是：ROCm 6.0.2 官方只支持 Ubuntu 22.04，而现成的 Strata 发布包没有 `gfx906` 内核，所以用容器加手动编译引擎；模型经 `--kv q4_0` 量化 KV 缓存后可以放进 32 GB 显存，专家全部驻留、不走 PCIe 交换。

## 作者在 Manager 遥测里测得的数字

下列数字来自作者自测（Strata Manager 遥测，150 次生成），**仅为作者个人硬件上的结果，不构成性能承诺**：

| 指标 | 作者实测值 |
| --- | --- |
| 解码速度 P50 / P95 | 63.0 / 85.2 tok/s |
| 解码速度最大 / 平均 | 103.1 / 65.1 tok/s |
| Prefill 速度 P50 / P95 | 519.2 / 1,145.6 tok/s |
| Prefill 速度最大 | 1,293.6 tok/s |
| 上下文长度 | 131,072 |
| 专家驻留 | 10,240 / 10,240（100%，无 PCIe 交换） |
| HBM2 占用 | 约 26.6 GiB（卡 0 约 13.9 GiB + 卡 1 约 12.7 GiB） |

作者另外提到，MTP 草稿接受率在 183 个 token 的小样本上约为 70.5%，他自己也说明样本太小，只能当数量级参考。

## 对 Manager 用户有实操价值的注意事项

以下是作者在原仓库里明确写出的坑，照做之前值得先看：

1. **显卡编号必须写成数组**。卡片配置里的 `gpu` 要写成 `[0, 1]`；写成字符串 `"0,1"` 只会启用第一张卡。
2. **`args` 与 `args_written` 必须一致**。服务端读取的是 `args_written`，手改配置时两处都要改。
3. **`--max-context 131072` 要显式写出**。不写的话，引擎首次启动会把上下文封顶在 32,768。
4. **用原生 MTP 取代旧的 DFlash2 外部草稿**。作者用 `--spec 4 --spec-min-p 0.5`，不要复用旧指南里会剥离 `--mtp`、注入 DFlash2 参数的 wrapper。
5. **wrapper 不注入也不剥离任何 flag**。所有启动参数都写在模型卡片的 `config.json` 里；wrapper 只负责进入容器并设置库路径。
6. **不要在 Manager 里点“修复”或“更新引擎”**（截至 [v0.2.68](https://github.com/hongfaqiu/strata-manager/releases/tag/v0.2.68) 适用）。作者指出这会用官方二进制覆盖 `engine/strata` 包装脚本（该二进制不支持 `gfx906`），需要时从原仓库第 6 步恢复 wrapper。
7. **打包主模型要加 `--compat-bf16`**。作者说明 Unsloth 版本里 302 个服务张量是 Q8_0，引擎要求 BF16，不加会报错。
8. **端口 8080 独占**。新旧卡片不能同时运行，启动前先确认 8080 没被占用。

其它细节（补丁、pack 构建、Hermes 接入等）请直接看原仓库。

## 回到原仓库

本页只是一份索引与摘要，**实际步骤请以原仓库为准**：

- [strata-qwen4-gfx906-ubuntu26-guide（README，英文，另有俄语版）↗](https://github.com/stopcrim007-dot/strata-qwen4-gfx906-ubuntu26-guide)

## 免责声明

- 本页不代表官方支持，也不是 Strata Manager 团队维护的内容。
- 按本指南及原仓库操作产生的任何风险与后果由使用者自行承担。
- 指南针对作者验证过的特定硬件组合（双 MI50 / `gfx906`），其它显卡不适用。
