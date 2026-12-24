# Changelog

按版本维护中英文更新日志。发布前将未发布内容归入实际版本；更新弹窗只展示该版本、该语言的内容。
Maintain both languages for each version. Move unreleased changes into the actual version before publishing.

## [Unreleased]

## [0.2.73] - 2026-12-24

### 中文

- **运行配置里的 `component:strata-dsv41` 形状引擎引用现在能识别了（#320）**：上游 Strata 0.2.39+ 的 DeepSeek-V4.1-Flash-1214 形状引擎 `strata-dsv41` 之前不在已知形状列表里，配置会被判成「运行配置引用了未知组件 strata-dsv41」。现在与其它形状引擎一样可识别（含 `component:strata-dsv41/<程序>` 形式）。
- **更新失败/取消/回滚后不再让活动配置绑到已被删掉的运行环境上（#319）**：清理/遗留判定现在会保护已登记配置引用和 `strataSelectedRuntime` 选中的运行环境，切换和删除时同步更新 `strataSelectedRuntime` 与 `automaticRuntimeInstallation`；失败或取消的新装不再抹掉上一次有效的自动安装记录；回滚不再把配置绑回已不存在的运行环境目录；启动和服务启动时会把陈旧绑定自动校正到本机可用的运行环境（优先自动安装记录，其次配置的 `cwd`，再次最新的可用版本；绑定仍有效时绝不切换），找不到可用运行环境时给出清晰的中英双语 `STARTUP_RUNTIME_MISSING` 错误而不是原始的文件缺失报错。
- Mac 引擎仍固定 0.1.47。

### English

- **`component:strata-dsv41` shape engine references in run configs are now recognised (#320)**: the upstream Strata 0.2.39+ DeepSeek-V4.1-Flash-1214 shape engine `strata-dsv41` was missing from the known shapes list, so configs were rejected as an unknown component. It now resolves like the other shape engines, including the `component:strata-dsv41/<program>` form.
- **A failed, cancelled or rolled-back update no longer leaves the active profile bound to a deleted runtime folder (#319)**: cleanup and leftover detection now protect runtimes referenced by registered profiles and the one selected in `strataSelectedRuntime`, and switch/delete keep `strataSelectedRuntime` and `automaticRuntimeInstallation` in sync; a failed or cancelled new install no longer erases the last valid automatic installation record; rollback refuses to rebind a profile to a removed runtime folder; and at startup/service start a stale binding is reconciled to a valid installed runtime (preferring the automatic installation record, then the config `cwd`, then the newest valid version; a binding that still exists is never switched). When no valid runtime exists the error is a clear bilingual `STARTUP_RUNTIME_MISSING` instead of a raw file-missing failure.
- The Mac engine stays pinned at 0.1.47.

## [0.2.72] - 2026-12-23

### 中文

- **更新运行环境后，已安装的 strata-q4-lite 形状引擎会真正跟着更新（#311）**：v0.2.70 加上的自动更新只读了 `components/engine/BUILD.json`，而 Manager 托管的运行环境把 BUILD.json 放在 `engine/BUILD.json`（以及 `engine_cuda12/`、`engine_hip/`、`engine-sycl/` 等），导致运行环境版本被判成未知，签名清单里带 `min_runtime` 的新版形状引擎包被过滤掉，自动更新静默跳过。现在按运行环境实际的 BUILD.json 位置读取版本，任一已登记运行环境版本无法确定时保守视为未知。
- **NemoChonk 与 Muse-Glimmer 的运行配置不再被判为未知组件（#312）**：setup 生成的配置里 `exe` 是 `component:strata-nemochonk` / `component:strata-glimmer`（Ling-3.2-Air 也是同理），而组件解析此前只认 `strata-q4-lite`。现在所有已知形状引擎组件（含 `<组件>/<程序>` 形式）都能识别；Nemochonk 与 Muse-Glimmer 这类非 BPE 分词器架构也不再被要求 `vocab.json`、`merges.txt`、`token_type.json` 三个文件。
- **英文/非中文界面里残留的中文提示改为双语（#313）**：路径不可用错误、已安装运行环境的保护原因、启动阶段日志现在统一显示为「中文 / English」；纯文本错误里的内部 `runtime_operation:` 前缀不再暴露到界面。
- Mac 引擎仍固定 0.1.47。

### English

- **An installed strata-q4-lite shape engine now really updates after a runtime update (#311)**: the automatic refresh added in v0.2.70 only read `components/engine/BUILD.json`, while Manager's managed runtimes keep BUILD.json at `engine/BUILD.json` (or `engine_cuda12/`, `engine_hip/`, `engine-sycl/`), so the runtime version came out unknown, the signed feed's `min_runtime` gate dropped the newer shape engine package, and the refresh silently did nothing. The version is now read from the runtime's real BUILD.json locations; if any registered runtime's version cannot be determined, the gate is treated as unknown (conservative).
- **NemoChonk and Muse-Glimmer run configs are no longer reported as unknown components (#312)**: setup writes `"exe": "component:strata-nemochonk"` / `component:strata-glimmer` (and the same for Ling-3.2-Air), while component resolution only knew `strata-q4-lite`. Every known shape engine component (including `<component>/<program>` forms) is now recognised, and the non-BPE tokenizer archs NemoChonk and Muse-Glimmer are no longer required to have `vocab.json`, `merges.txt` and `token_type.json`.
- **Remaining Chinese-only runtime messages are bilingual in non-Chinese UI (#313)**: path-unavailable errors, installed-runtime protection reasons and startup phase log lines now read `中文 / English`, and the internal `runtime_operation:` prefix is no longer exposed on plain-text errors.
- The Mac engine stays pinned at 0.1.47.

## [0.2.71] - 2026-12-22

### 中文

- **新增官方目录模型 NemoChonk-Nano-95B-A7B 与 Meta Muse-Glimmer 1.5 30B（#307、#310）**：补充 `nemochonk` 系列（需 Strata 0.2.35 及以上）与 `glimmer` 系列（12 个官方构建及 DFlash-2 草稿模型，需 Strata 0.2.38 及以上）。
- **修复应用升级后旧版 `strata-supervisor` 仍在运行时更新引擎失败与 CUDA 无法识别的问题**：升级前的资产匹配改为本地解析，并在执行运行环境更新前先升级驻留的旧版 supervisor，避免误报「引擎在所选运行环境目录之外」或「无法识别当前 CUDA/HIP 引擎」。
- **修复 Benchmark 排行榜连接、只读提示与 Qwen4 破限版归类**：客户端启用系统代理（`system-proxy`）并对排行榜瞬时读取失败自动重试，官方榜失败时展示错误码与重试按钮；未内置上传密钥的本地构建会明确提示只读原因；`qwen4` / 破限版（如 `huihui-qwen4-35b-a3b-iq4xs`）正确归类到 Qwen4 系列。同时后端 `services/arena` 为公共只读接口增加边缘缓存、D1 瞬时错误重试、异常回退旧缓存及 upsert 聚合，修复偶发 HTTP 500。
- **补全多语言迁移并消除英文界面与运行错误中的中文残留（#296、#309）**：将服务管理、API 用量与目录文案迁移至 11 种界面语言并补齐 8 种语言缺失词条，同时全面清理英文界面和运行错误提示中残留的中文文案。
- **模型摘要参数识别与文档范围微调**：本地模型摘要现在正确识别 `--max-ctx` 与 `--ctx`，GFX906 手动更新提示标注明确限定至 v0.2.68。
- Mac 引擎仍固定 0.1.47。

### English

- **Added NemoChonk-Nano-95B-A7B and Meta Muse-Glimmer 1.5 30B to the official catalog (#307, #310)**: added the `nemochonk` family (Strata 0.2.35+) and the `glimmer` family (12 official builds plus the DFlash-2 draft model, Strata 0.2.38+).
- **Fixed runtime updates and CUDA/HIP auto-matching when an older `strata-supervisor` stays running after an app upgrade**: update package resolution now runs locally and stale running supervisors are upgraded before starting a runtime update, preventing false "engine outside runtime directory" or unrecognized CUDA/HIP errors.
- **Improved Benchmark Arena connectivity, read-only guidance, and Qwen4 abliterated classification**: the desktop client now respects the OS system proxy (`system-proxy`), retries transient leaderboard reads, surfaces error codes and a retry button on the Official board, explains read-only mode when built without the upload key, and classifies Qwen4 / abliterated models (e.g. `huihui-qwen4-35b-a3b-iq4xs`) under `qwen4`. On the server side (`services/arena`), public reads now use edge caching, transient D1 retry, stale-on-error fallback, and upsert-based aggregation to eliminate intermittent HTTP 500 responses.
- **Completed 11-language migration and eliminated remaining Chinese leaks in English UI and runtime errors (#296, #309)**: migrated Service Manager, API Usage, and catalog copy to all 11 languages, synced missing locale keys across 8 locales, and localized remaining Chinese strings in English UI and runtime error messages.
- **Model summary flag parsing and docs refinement**: local model summaries now recognize `--max-ctx` and `--ctx`, and the GFX906 manual-update note is explicitly scoped through v0.2.68.
- The Mac engine stays pinned at 0.1.47.

## [0.2.70] - 2026-12-21

### 中文

- **更新运行环境后，已安装的 strata-q4-lite 形状引擎会一起更新（#303）**：之前更新 Strata 运行时只更新主引擎，装在用户组件目录里的 `strata-q4-lite` 形状引擎会留在旧版本（例如升到 0.2.34 后仍停在 0.1.83），模型卡显示旧版本号而更新页却显示已是最新。现在运行时更新成功后，如果本机已装过该形状引擎且签名清单里有更新版本，会自动启动形状引擎更新任务（没装过的不动，永不降级，形状引擎更新失败也不影响运行时更新）。
- **意大利语补全（#285、#289）**：意大利语译文做了措辞修订并补齐 6 个缺失的界面词条，macOS 图片支持提示也有了意大利语，Windows 安装器的语言列表加入意大利语（系统区域 1040 会匹配到意大利语）。
- **应用更新对话框改用多语言资源（#298）**：对话框和更新来源摘要不再只分中英文，11 种界面语言都会显示对应文案；中英文显示保持不变。
- Mac 引擎仍固定 0.1.47。

### English

- **An installed strata-q4-lite shape engine now updates together with the runtime (#303)**: updating the Strata runtime used to update only the main engine, leaving the `strata-q4-lite` shape engine in the user components folder on its old version (e.g. still 0.1.83 after updating to 0.2.34), so the model card showed the old version while the updates page said up to date. After a successful runtime update, if the shape engine is installed and the signed feed has a newer version, Manager now starts the shape engine update task automatically (nothing happens when it was never installed, versions never go down, and a failed shape engine update never affects the runtime update).
- **Italian completion (#285, #289)**: Italian wording was revised and 6 missing interface strings were added, the macOS picture-support notice is now in Italian too, and the Windows installer language list includes Italian (system locale 1040 maps to Italian).
- **The app update dialog now uses the shared localization resources (#298)**: the dialog and the update source summary are no longer Chinese/English only; all 11 interface languages show their own text, while the Chinese and English output is unchanged.
- The Mac engine stays pinned at 0.1.47.

## [0.2.69] - 2026-12-18

### 中文

- **引擎更新不再因官方 HIP 包里的 `kpack/` 目录被拒（#295）**：官方 HIP 引擎包（如 `strata-engine-0.1.83-linux-x86_64-hip-halo`）会带上登记在签名清单里的 `kpack/blas_lib_gfx1151.kpack`，而更新时的引擎文件白名单里没有 `kpack/`，解包到该文件就报「引擎包含未识别的运行文件」并中止，这类 AMD 机器上引擎更新永远失败。现在 `kpack/` 与 `kernels/`、`rocm/` 等目录同类放行，q4-lite 与 DSV4.1 引擎包共用这条检查，也一并修好。
- **用官方 `strata update` 升级后，界面显示的版本不再停留在旧值（#300）**：`strata update` 把新版 Control 装进 `<components>/control/<版本>/` 并写 `active.json`，不动旧的 terminal 文件夹，所以界面仍读旧文件夹里的版本号，出现「Release v0.2.30 · engine 0.1.83」这种引擎对、版本错的情况，更新检查也一直提示有新版。现在会读 `active.json` 指向的 Control（缺失或格式不对时退到最新的 control 子目录），取它与旧文件夹版本里较新的那个，和上游「只在 Control 更新时交接」的规则一致，固定旧版的用户不会被降级。
- Mac 引擎仍固定 0.1.47。

### English

- **Engine updates no longer fail on the `kpack/` folder of official HIP packages (#295)**: official HIP engine packages (such as `strata-engine-0.1.83-linux-x86_64-hip-halo`) ship `kpack/blas_lib_gfx1151.kpack`, listed in the signed manifest, while the engine file allow-list used during an update had no `kpack/` entry, so extraction stopped with "the engine contains an unrecognised runtime file" and updates failed on those AMD machines for good. `kpack/` is now allowed like `kernels/`, `rocm/` and the other folder prefixes, and the q4-lite and DSV4.1 packages share that check, so they are fixed too.
- **The release shown after an official `strata update` no longer stays stale (#300)**: `strata update` installs the newer Control into `<components>/control/<version>/` and writes `active.json`, without touching the old terminal folder, so the app kept reading the release from that folder and showed something like "Release v0.2.30 · engine 0.1.83", with the engine right and the release wrong, and kept offering an update to an installation that was current. The app now reads the Control that `active.json` points at (falling back to the newest control subfolder when the pointer is missing or malformed) and takes whichever of that and the folder's own release is newer, which matches upstream's "hand over only to a newer Control" rule and never downgrades an installation pinned to an older release.
- The Mac engine stays pinned at 0.1.47.

## [0.2.68] - 2026-12-16

### 中文

- **修复社区 Qwen4 的 .strata 模型准备后缺少运行时 Tokenizer（#290）**：之前下载社区 `.strata` 模型时只备了 Hugging Face 的 `tokenizer.json` 一件，而上游把它转成运行时 tokenizer 需要四件（`tokenizer.json`、`tokenizer_config.json`、`chat_template.jinja`、`generation_config.json`）；上游 setup 在 `--gguf-dir` 模式下不会下载，找不到只警告仍写配置，于是这类模型显示“准备完成”却无法启动。现在下载清单会把四件官方文件都备齐（社区仓库缺哪件就从官方补哪件，均按官方的大小与 SHA-256 校验），并放到上游会去找的位置；准备结束前还会检查运行时 tokenizer 确实生成了，缺件就明确报错并点名缺哪件，不再把失败标成完成。
- **Qwen4 配置的自动登记能认出 `--max-ctx` 与 `--vision`（#291）**：之前自动登记只认 `--max-context` 和 `--ctx`，而 q4-lite 形状引擎写的是 `--max-ctx`，也只把顶层 `vision` 对象当作图片能力、不认 参数里的 `--vision <路径>`，结果与用户选择一致的配置也被判成“待你选择”。现在三种上下文参数按“恰好一个”的规则统一识别（重复或混写仍视为不可靠），图片能力按“顶层 `vision` 对象 或 `--vision <路径>`”判定，`--vision off` 这类开关词仍算关闭，并补上了 `--vision` 指向的图片文件存在性与非空校验。
- Mac 引擎仍固定 0.1.47。

### English

- **Community Qwen4 `.strata` models no longer lose their runtime tokenizer (#290)**: downloading one used to fetch only the Hugging Face `tokenizer.json`, while upstream needs all four files (`tokenizer.json`, `tokenizer_config.json`, `chat_template.jinja`, `generation_config.json`) to convert the runtime tokenizer. Under `--gguf-dir` upstream does not download them and only warns, still writing a config, so the model reported "ready" but could not start. The download list now fetches all four official files (keeping a matching one from the community repo and completing the rest from the official source, each checked against the official size and SHA-256) and places them where upstream looks, and the preparation step now verifies the runtime tokenizer was actually built, naming what is missing instead of reporting success.
- **Auto-registration now reads `--max-ctx` and `--vision` in Qwen4 configs (#291)**: registration only knew `--max-context` and `--ctx`, while the q4-lite shape engine writes `--max-ctx`, and picture support was judged only from a top-level `vision` object, not the `--vision <path>` argument, so a config matching the user's choice was still reported as awaiting a choice. All three context arguments now share the same single-and-unique rule (duplicates or mixes stay unreliable), picture support is judged from either shape, `--vision off` and similar switch words still read as off, and the file that `--vision` points at is now checked for existence and non-emptiness.
- The Mac engine stays pinned at 0.1.47.

## [0.2.67] - 2026-12-14

### 中文

- **修复 Control/Terminal 运行环境使用共享组件/shape 引擎具体路径时更新报错**：当运行环境目录（如上游 `terminal/`）无本地 `engine/` 目录、且配置中的 `exe` 指向共享组件目录（如 `%LOCALAPPDATA%\Strata\components\shapes\q4_lite\engine\...` 或 `components\engine\...`）的具体可执行文件路径时，更新前自动匹配更新包现在会从关联配置和已安装的组件/shape 引擎识别 CUDA/HIP 类型，不再误报「无法识别当前 CUDA/HIP 引擎，请手动选择更新包」；执行更新和版本切换时也会保留共享组件目录中的引擎不被覆盖，不再误报「引擎在所选运行环境目录之外」（普通外部运行环境引擎仍保持原有保护）。同时 `resolve_runtime_zip_asset` 不再在错误提示前暴露内部 `runtime_operation:` 前缀。
- Mac 引擎仍固定 0.1.47。

### English

- **Fixed runtime updates when a Control/Terminal runtime uses a concrete component/shape engine path**: when a runtime folder (such as an upstream `terminal/` directory) has no local `engine/` folder and its configuration points `exe` to an installed package inside the shared components directory (e.g. `components/shapes/q4_lite/engine/...` or `components/engine/...`), automatic package matching now detects the CUDA/HIP variant from the associated profile and installed component/shape engines instead of failing with "The installed CUDA/HIP engine is not recognised; choose the update package". Runtime updates and version switches now preserve those shared component/shape engines in place instead of failing with "engine outside the selected runtime directory" (ordinary external runtime engines remain guarded). `resolve_runtime_zip_asset` also strips the internal `runtime_operation:` prefix from user-facing messages.
- The Mac engine stays pinned at 0.1.47.

## [0.2.66] - 2026-12-14

### 中文

- **新增意大利语界面（#285）**：设置里的界面语言多了「Italiano」，全部 776 条界面文案都有意大利语版本，引导页、聊天渲染、Arena 排行、调优、API 用量、视觉支持等按语言分列的文案也一并补齐，这些页面不会再有英文夹在意大利语界面里。#285 的作者愿意帮忙校对，译文目前还没经过意大利母语者审过，后续有修正会跟进。还有两处暂时仍显示英文：macOS 版本提示弹窗，以及 Windows 安装器的语言列表，这两项留作单独的后续改动。
- Mac 引擎仍固定 0.1.47。

### English

- **Italian interface language added (#285)**: the interface language setting now offers "Italiano" with all 776 interface strings translated, and the per-language tables (onboarding, chat rendering, arena leaderboard, tuning, API usage, vision notices) are filled in too, so those screens no longer fall back to English inside an Italian UI. The author of #285 offered to review it: the translation has not yet been checked by a native speaker, and we will follow up with corrections. Two places still show English for now: the macOS-version notice dialog and the Windows installer's language list; both are separate follow-ups.
- The Mac engine stays pinned at 0.1.47.

## [0.2.65] - 2026-12-13

### 中文

- **修复局域网暴露的本地 Strata 服务无法连接或托管**：在后台所有权核验中允许本机已分配的局域网 IP（不再仅限 loopback），在启动参数监听校验中支持通配监听（`0.0.0.0` / `::`）匹配已核验的同地址族局域网地址；支持对已导入配置但当前未由后台托管的孤立运行实例安全进入接管流程（不再被误判为 `RUNNING_OWNER_UNVERIFIED` 拦截），导入运行中服务时保留原 `--host` 监听设置，并将检测到的真实 `detectedBaseUrl` 用于运行中服务健康探测与接口地址展示。
- **社区模型自动发现与一键安装扩展到全部 Strata 兼容模型**：不再局限于「社区 · 无审查」，标签更新为「社区模型」，并自动发现与一键安装更多 Strata 兼容的社区版本（微调、量化、`.strata` 打包及去审查版），覆盖 Qwen4-35B-A3B（`Compact` / `Balanced` / `Ultra` `.strata` 档位、Unsloth UD 与 GSQ-RCO GGUF，支持仅上传第 1 分片的仓库自动配对同仓库 `ngram/` 或官方固定提交的 Q8_0 PLE 分片并在本地硬链接复用）、Ornith-1.5-35B-A3B（`Q4_K_M` / `Q5_K_M` / `Q6_K` / `Q8_0`）、Qwen3.6-35B-A3B、Gyro（`TQ1_0` / `TQ2_0`）与 Qwen3.8-Flash-Next（GSQ-RCO / Swift / Unsloth UD）。同时过滤纯 PLE 表仓库误报，仅对去审查/越狱类仓库标注去拒答风险；原底部独立的 OrcaRouter 导入区收纳进社区模型详情页，支持从桌面选择目录/文件完成导入。
- **修复 Windows 外部服务托管权限误报与服务状态模型名显示**：在 Windows 上接管已有 Strata 实例时，若目标进程拒绝 `PROCESS_SET_QUOTA` 权限，现在会回退到基于 `PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE | PROCESS_TERMINATE` 的已核验进程树安全终止，并在进程完整性级别更高时给出清晰的管理员权限提示。右上角服务状态弹窗在连接外部运行中服务时，优先展示实际提供服务的模型名称，而不是已停止的本地配置名。
- **下载模型页面排版优化并移除实验性标签**：修复左侧模型列表滚动重叠与右侧 Qwen4 `ShapeEnginePanel` 宽度被挤压导致的竖排错位，整理顶部「在线下载 / 使用已有模型」切换与精简界面文字，并移除 Qwen4-35B-A3B 与 Ling-3.2-Air 的「实验性」标签。
- Mac 引擎仍固定 0.1.47。

### English

- **Fixed connecting to and taking over LAN-exposed local Strata services**: backend owner verification now accepts assigned local LAN IPs (instead of restricting to loopback only), argument listen-address validation allows wildcard listeners (`0.0.0.0` / `::`) to match verified same-family local LAN URLs, orphaned Manager-imported services whose backend holds no active ownership can enter safe takeover without being blocked by `RUNNING_OWNER_UNVERIFIED`, `--host` is preserved when importing a running service, and `detectedBaseUrl` is used for observed service health checks and displayed API URLs.
- **Community discovery and one-click setup now cover all Strata-compatible community models**: renamed "Community · uncensored" to "Community" and expanded discovery and installation across fine-tunes, quantizations, `.strata` packages, and uncensored builds supported by Strata — including Qwen4-35B-A3B (`Compact` / `Balanced` / `Ultra` `.strata` tiers, Unsloth UD, and GSQ-RCO GGUFs, automatically pairing shard-1-only repos with repo-local `ngram/` or the pinned official Q8_0 PLE shard via hard-link reuse when available), Ornith-1.5-35B-A3B (`Q4_K_M` / `Q5_K_M` / `Q6_K` / `Q8_0`), Qwen3.6-35B-A3B, Gyro (`TQ1_0` / `TQ2_0`), and Qwen3.8-Flash-Next (GSQ-RCO / Swift / Unsloth UD). PLE-only repositories are filtered out, non-uncensored builds no longer show the refusal-removal warning, and the OrcaRouter import flow now lives inside its Community detail view rather than a separate bottom section.
- **Fixed Windows external service takeover permission failures and live model name display**: taking over a verified external Strata instance on Windows now falls back from `PROCESS_SET_QUOTA` to `PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE | PROCESS_TERMINATE` when quota access is denied, and reports a clear elevation message if the target process runs at a higher integrity level. The top-right service status popover now prioritizes the live served model name for running external services instead of showing a stopped profile name.
- **Polished Model Download layout and removed experimental labels**: fixed left-pane list flex-shrink overlap and right-pane width squeezing on Qwen4's `ShapeEnginePanel`, tidied the top Online / Existing toggle and copy density, and removed the "Experimental" tags from Qwen4-35B-A3B and Ling-3.2-Air.
- The Mac engine stays pinned at 0.1.47.

## [0.2.62] - 2026-12-10

### 中文

- **切换运行时会丢掉 `component:` 形式的引擎引用（#280）**：以前从 Windows 切到 WSL、Mac、Linux 这类运行环境时，切换逻辑会把配置里 `exe = "component:strata-q4-lite"` 当成一个普通文件路径，和源码目录拼在一起后算出空路径，于是直接报「引擎与源码共用根目录，无法确定目标引擎目录」，Qwen4 这类用形状引擎的工作区根本切不过去。现在在停止任何东西之前就先判断这个引用，能解析的组件引用原样保留（包括 `lib_dirs` 和组件里自己的 `vision.exe`），普通路径的行为一点没变。这个 bug 从很早的版本就存在，不是最近改坏的。
- **草稿设置能认出 Qwen4，并说明引擎实际跑的是什么**：`qwen4-35b-a3b-*` 以前能打开草稿区，却永远没有 DFlash2 选项、也没有自定义 pack 入口，还会误报「没有 MTP 草稿层」（Qwen4 的 MTP 走单独的 `qwen4_mtp` 键，不在启动参数里）。现在按上游的规则识别 Qwen4（含 `component:strata-q4-lite` 和 `arch=qwen4exp_q4_lite` 两种写法），DFlash2 选项只在可能满足上游门槛时出现（NVIDIA 算力 7.5 以上；AMD、Apple、Intel 不显示并说明原因），选 Auto、MTP 或 DFlash2 时会顺手清掉 `mtp:false` 和 `qwen4_mtp_mode:"off"`，避免上游 #8954 那个组合。并发提示也只在手动选 DFlash2 且确实开了回环或分层并发时才出现。草稿区的长说明全部收进一个可以用键盘聚焦的 ⓘ 悬停按钮，常显只留短状态和真警告。
- **Qwen4 目录新增 GSQ-RCO 的 IQ2_S、IQ3_XXS、IQ3_S 三档**：来自上游 v0.2.29 的 Qwen4 目录，仓库 `ISTA-DASLab/Qwen4-35B-A3B-GSQ-RCO-GGUF`。三档带共用的 PLE 分片和 mmproj，完整下载分别是 36.05 GB、38.20 GB、39.28 GB，不是主模型文件单独的大小。门槛是 Manager 0.2.62 起、引擎 0.1.76 或更新、上游 app 0.2.29 或更新；后端只支持 NVIDIA 和 AMD，只有 Intel Arc 的环境里这三档会置灰并注明原因。没有任何性能或质量结论，上游自己标的估算值也原样注明是估算。
- Mac 引擎仍固定 0.1.47。

### English

- **Switching a runtime dropped `component:` engine references (#280)**: when you switched from Windows to a WSL, Mac or Linux runtime, the switch logic treated `exe = "component:strata-q4-lite"` as a plain file path, joined it to the source folder, ended up with an empty path, and stopped with "the engine shares the source root, cannot determine the target engine directory". Qwen4 workspaces, which run on a shape engine, could not be switched at all. The reference is now resolved before anything is stopped, component references are kept as they are (including `lib_dirs` and the component's own `vision.exe`), and plain paths behave exactly as before. The bug has been there since much earlier versions; it was not a recent regression.
- **The drafting controls now recognise Qwen4 and say what the engine actually runs**: `qwen4-35b-a3b-*` used to open the drafting section but never offered DFlash2 or a custom pack, and it falsely reported "no MTP draft layer" because Qwen4 keeps MTP in its own `qwen4_mtp` key rather than in the launch arguments. Qwen4 is now recognised the way upstream does it (including `component:strata-q4-lite` and `arch=qwen4exp_q4_lite`), DFlash2 is offered only when the upstream threshold can be met (NVIDIA compute capability 7.5 or newer; AMD, Apple and Intel see why it is not offered), and choosing Auto, MTP or DFlash2 also clears `mtp:false` and `qwen4_mtp_mode:"off"` so the upstream #8954 combination cannot be built. The concurrency hint only appears when DFlash2 is picked by hand and loop or tier concurrency is actually on. All long notes in the drafting section now live behind a keyboard-focusable ⓘ hover button, and only the short state and real warnings stay visible.
- **Three GSQ-RCO tiers in the Qwen4 catalog: IQ2_S, IQ3_XXS and IQ3_S**: taken from the upstream v0.2.29 Qwen4 catalog, repository `ISTA-DASLab/Qwen4-35B-A3B-GSQ-RCO-GGUF`. All three include a shared PLE shard and mmproj, so the full download is 36.05 GB, 38.20 GB and 39.28 GB respectively rather than the main model files alone. The gate is Manager 0.2.62 or newer, engine 0.1.76 or newer, and upstream app 0.2.29 or newer; the backends are NVIDIA and AMD only, and on an Intel Arc only setup the three tiers are greyed out with the reason. There is no performance or quality claim, and the one figure upstream marks as an estimate is labelled as an upstream estimate.
- The Mac engine stays pinned at 0.1.47.

## [0.2.61] - 2026-12-09

### 中文

- **Qwen4 的下载门槛改为看 shape 引擎（#273）**：之前判断 Qwen4 能不能装，比的是主引擎版本，结果主引擎够新、真正跑模型要的 `strata-q4-lite` 却没装时，按钮看着能点、装完跑不起来。现在改成看已安装的 `strata-q4-lite` 版本（需要 0.1.74 或更新）：没装或版本过低时，按钮禁用并写明原因，说明当前装的是哪个版本、需要哪个版本。非 shape 引擎的模型（CUDA、HIP 等）判断逻辑完全没变。
- **监控支持整机功率，并新增 CPU 与内存卡片**：功耗卡现在能显示整机功率（GPU 加 CPU），CPU 卡也显示 CPU 功耗，另外新增了内存占用卡。整机功率必须同时拿到 GPU 和 CPU 的功耗才算数：只有 GPU 功耗时，功耗卡会明确写「整机功率不可用」并给出原因，绝不拿 GPU 的瓦数冒充整机，也不去估算 CPU 功耗。Linux 上 CPU 功耗读 RAPL 能量计数器，内核限制成仅 root 可读时、以及 Windows 和 macOS 上没有免提权接口时，都明确标为不可用，而 CPU 占用和内存占用在所有平台都照常显示。悬浮监控和任务栏监控新增可选的「整机功率」指标，默认不选中。
- **可以直接在 Manager 里下载并安装 strata-q4-lite 形状引擎（#276）**：以前 Qwen4 要的这套引擎只能去上游 Strata 应用里装，现在 Manager 会从上游签名 feed 取包，先校验签名清单和每个文件的 SHA-256，通过后才装到用户组件目录的 `components/shapes/q4_lite/engine/...` 下；装完即被只读解析识别，同一版本重复装会跳过，任何一步失败都不留半截目录。这个引擎包是按显卡区分的：严格按平台、后端和芯片匹配，签名里写明最低运行时版本的包还会校验本机 Strata 版本（不够就提示先更新）；找不到能确定适合本机显卡的包时，面板会明确引导去上游安装，不会硬塞一个和本机显卡不匹配的包。
- **完整引擎参数列表按参数名固定行（#260）**：以前每输入一个字符就写一次参数，参数会被挪到列表末尾，正在编辑的那一行跟着跳动，值也可能写进相邻的参数。现在每个参数始终占自己那一行，编辑时值和焦点都不会串到别的参数上。参数之间的排序仍可能变化（这是上游合并参数时的行为），但按参数名总能找到同一个参数；写入方式和持久化格式都没改，上游重新生成参数时手改的值不会被冲掉。
- Mac 引擎仍固定 0.1.47。

### English

- **Qwen4 now gates on the shape engine, not the main engine (#273)**: the install check used to compare the main engine version, so when the main engine was new enough but the `strata-q4-lite` engine the model actually runs on was missing, the button looked usable and the model failed after install. It now checks the installed `strata-q4-lite` version (0.1.74 or newer). When it is missing or too old, the button is disabled with a readable reason that names the installed and required versions. Models that do not use a shape engine (CUDA, HIP, and so on) keep their previous logic.
- **Monitoring now covers whole-machine power, plus new CPU and memory cards**: the power card shows whole-machine power (GPU plus CPU), the CPU card shows CPU power, and there is a new memory card. Whole-machine power is reported only when both GPU and CPU power are available: when only GPU power is known, the card explicitly says whole-machine power is unavailable and why, and never passes GPU-only watts off as the whole machine or estimates CPU power. On Linux CPU power is read from the RAPL energy counters; when the kernel restricts them to root, or on Windows and macOS which have no unprivileged interface, CPU power is clearly marked unavailable, while CPU and memory usage keep working on every platform. The floating and taskbar monitors gain an optional whole-machine power metric that is not selected by default.
- **Download and install the strata-q4-lite shape engine directly in Manager (#276)**: the engine Qwen4 needs used to be installable only from the upstream Strata app. Manager now fetches the package from the upstream signed feed, verifies the signed manifest and every file's SHA-256, and only then installs it into the user components folder at `components/shapes/q4_lite/engine/...`. It is ready for read-only resolution right after install, re-installing the same version is skipped, and a failure at any step leaves no partial folder. The package is per-GPU: matching is strict on platform, backend and chip, packages whose signed metadata names a minimum runtime also check the local Strata version and ask you to update when it is too old, and when no package can be safely matched to this GPU the panel points you to the upstream install instead of forcing a mismatched package.
- **The full engine argument list keeps every argument on its own row (#260)**: each keystroke used to write the value back, which moved the argument to the end of the list, made the row you were editing jump, and could write a value into a neighbouring argument. Every argument now stays on its own row, and neither the value nor the focus crosses over while editing. The order between arguments can still change (that is how upstream merges them), but the same argument is always found by name, and neither how values are written nor the saved format changed, so values you edit by hand are not overwritten when upstream regenerates its arguments.
- The Mac engine stays pinned at 0.1.47.

## [0.2.60] - 2026-12-08

### 中文

- **模型下载页「下载并准备」被禁用时，现在会说明原因**：之前按钮变灰时，底部只覆盖「没有桌面后端」「正在忙」「上游版本不足」「引擎版本不足」几种情况，磁盘空间不够、磁盘检查还没完成或失败、公共配置读取失败或还没读完、没选运行环境、上下文不合法等原因都只显示同一句提示，看起来就是按钮全灰、点了没反应、也不报错。现在每个禁用原因都给出一条中英文提示，按最该先处理的顺序排列，并带上具体数值。
- **「使用已有模型」和「一键加入」不可用时会说明原因**：这两个按钮被禁用时不再毫无动静，而是会写明是哪一项条件没满足。
- **磁盘预检的原因改为结构化数据**：空间不足、读取失败、没有挂载、只读、目录不可读等原因现在会带上卷、可用空间、需要空间和错误码一起返回，由界面按语言拼装文案，英文界面不再出现中文后缀。旧的返回仍可用。
- Mac 引擎仍固定 0.1.47。

### English

- **The model download page now explains why 「下载并准备」 is disabled**: when the button went grey, the footer only covered the missing desktop backend, a busy state, and an upstream or engine version that is too old. Insufficient disk space, a disk check that had not finished or had failed, the shared configuration failing to load or still loading, no runtime selected, and an invalid context all showed the same message, so the button simply looked grey and did nothing without saying why. Every reason now has its own Chinese and English message, ordered by what to fix first, with the actual numbers.
- **「使用已有模型」 and 「一键加入」 now say why they are unavailable**: instead of staying silent when disabled, they name the condition that is not met.
- **Disk preflight reasons are now structured data**: insufficient space, a read failure, no mount, a read-only volume, and an unreadable directory now come back with the volume, free space, required space and error code, and the interface builds the wording per language, so the English interface no longer shows a Chinese suffix. The previous payload still works.
- The Mac engine stays pinned at 0.1.47.


## [0.2.59] - 2026-12-05

### 中文

- **Manager 现在能只读解析已安装的 shape 引擎组件（#267）**：上游 Qwen4 这类模型写出的运行配置里，`exe` 是 `component:strata-q4-lite` 这样的组件引用，之前 Manager 会直接拒绝。现在能在已安装的引擎目录里找到并解析它。要注意这里只做解析，不会下载也不会安装任何引擎，安装仍由上游 Strata 完成；在真机上用 Manager 启动这类模型的完整流程尚未验证。
- **模型下载页新增 Ling-3.2-Air（实验性）**：提供单个量化版本 SQ-96，下载约 87.84 GB（模型 86.85 GB 加 MTP 0.99 GB），磁盘峰值约需 133 GB，需要上游 Strata 0.2.25 或更新版本，低于时卡片保留但下载按钮禁用；不支持图像。Mac 上隐藏该模型，因为 Manager 的 Mac 流程固定引擎 0.1.47，而上游建议统一内存不少于 120 GiB。标注为实验性：安装由上游 Strata 完成，Manager 内的完整安装与启动尚未在真机上验证。
- Mac 引擎仍固定 0.1.47。

### English

- **Manager can now read installed shape engine components (#267)**: for models such as upstream Qwen4, the runtime configuration holds a component reference like `component:strata-q4-lite` in `exe`, which Manager used to reject outright. It can now find and resolve that component in the installed engine folders. This is read-only resolution: Manager downloads and installs no engine, upstream Strata still does the installation, and starting such a model through Manager has not been verified on a real machine.
- **The model download page now lists Ling-3.2-Air (experimental)**: it has a single SQ-96 quantization of about 87.84 GB to download (86.85 GB model plus 0.99 GB MTP) and needs about 133 GB of disk at peak. It needs upstream Strata 0.2.25 or newer, and when upstream is older the card stays but the download button is disabled. Images are not supported. It is hidden on Mac because Manager's Mac flow pins engine 0.1.47 and upstream recommends at least 120 GiB of unified memory. It is marked experimental: upstream Strata performs the installation, and the full install and start flow inside Manager has not been verified on a real machine.
- The Mac engine stays pinned at 0.1.47.

## [0.2.58] - 2026-12-05

### 中文

- **DFlash2 支持使用你自己的 pack 文件（#261）**：投机解码栏现在有「使用自己的 DFlash2 pack 文件」入口，可以从本地选择 `.pack` 文件，导入前会校验 `DF2P` 魔数、版本号、索引与张量边界以及文件大小，通过后写入配置并启用 DFlash2 草稿，需要上游 Strata 0.2.26 或更新版本。要注意这是草稿文件，不保证与你所选的主模型兼容，Manager 不内置任何第三方下载地址，请自行下载后从面板导入。
- **模型下载页新增 Qwen4-35B-A3B（实验性）**：上游从 0.2.26 起正式发布 Qwen4-35B-A3B，下载页现在能看到它，提供六个量化档位，最低 24.28 GB 起，适合 Ultra 档内存；Mac 上隐藏该模型，上游低于 0.2.26 时卡片保留但下载按钮禁用。标注为实验性：安装由上游 Strata 完成，Manager 内启动整个安装流程尚未在真机上验证，暂不支持由 Manager 启动该模型。
- Mac 引擎仍固定 0.1.47。

### English

- **DFlash2 now accepts your own pack file (#261)**: the drafting section has a 「使用自己的 DFlash2 pack 文件」 entry that takes a `.pack` file from your computer. Before importing, the file is checked for the `DF2P` magic, version, index and tensor bounds and size; a valid pack is written to the configuration and turns on the DFlash2 draft. This needs upstream Strata 0.2.26 or newer. The pack is a draft file: it is not guaranteed to work with the main model you pick, no third-party download address is built in, and you download a pack yourself and import it from the panel.
- **The model download page now lists Qwen4-35B-A3B (experimental)**: upstream releases Qwen4-35B-A3B from 0.2.26 on, and the download page now shows it with six quantization sizes from 24.28 GB up, aimed at the Ultra memory tier. It is hidden on Mac, and when upstream is older than 0.2.26 the card stays but the download button is disabled. It is marked experimental: upstream Strata performs the installation, Manager has not verified the whole install and start flow on a real machine, and Manager does not start this model for now.
- The Mac engine stays pinned at 0.1.47.

## [0.2.57] - 2026-12-04

### 中文

- **修复保存配置时写入不完整的 `vision` 段，导致启动读图报 `KeyError: 'exe'`（#259）**：上游读图服务要求 `vision` 段同时有 `exe`、`model`、`mmproj` 三个字段，但之前只改视觉 GPU、线程数这类参数时，Manager 也会把只含这些参数的 `vision` 段存进配置，之后启动就会崩溃，只能手改 `config.json`。现在保存配置前会检查 `vision` 段：三个字段缺任何一个，都会中英文提示缺了哪几项，并引导到「启用图像支持」补全，不会写入。已经存坏的旧配置仍然可以打开，方便你自行修复；Mac 引擎仍固定 0.1.47。

### English

- **Fix saving an incomplete `vision` section that made the picture reader fail with `KeyError: 'exe'` (#259)**: the upstream picture reader needs `exe`, `model` and `mmproj` in the `vision` section, but changing only vision parameters such as the vision GPU or thread count could save a `vision` section holding just those parameters, and the next start crashed, leaving `config.json` to be fixed by hand. The `vision` section is now checked before saving: if any of the three fields is missing, the message names the missing ones in Chinese and English, points to 「启用图像支持」 to complete them, and nothing is written. A configuration that was already saved in a broken state can still be opened so you can fix it yourself; the Mac engine stays pinned at 0.1.47.

## [0.2.56] - 2026-12-01

### 中文

- **修复本地导入无法识别 Gyro 的 TQ1_0 / TQ2_0 模型（#253）**：agentionai 发布的 Qwen3.8-Flash-Next-Gyro-S（TQ1_0）和 Gyro-M（TQ2_0）是上游正式支持的量化，但「导入本地模型」只认 Q/IQ/BF16 等文件名，导入时提示「无法从文件名识别量化版本」。现在会识别 TQ 量化并归到 Gyro 家族，官方文件名按核对过的体积（58.5 GB / 92.0 GB）直接使用，改过名的副本（如 `-abliterated-`）走改名安装、不会混用官方包；Mac 引擎仍固定 0.1.47。

### English

- **Fix local import not recognizing Gyro's TQ1_0 / TQ2_0 models (#253)**: agentionai's Qwen3.8-Flash-Next-Gyro-S (TQ1_0) and Gyro-M (TQ2_0) are quantizations upstream supports, but 「导入本地模型」 only accepted Q/IQ/BF16 names and stopped with 「无法从文件名识别量化版本」. TQ quantizations are now recognized and mapped to the gyro family, the official file names use the verified sizes (58.5 GB / 92.0 GB), and renamed copies (e.g. `-abliterated-`) get their own renamed install instead of sharing the official pack; the Mac engine stays pinned at 0.1.47.

## [0.2.55] - 2026-11-29

### 中文

- **修复无头 Server 版聊天发不出请求（#251，来自 PR #252）**：无头 Strata Manager Server 在浏览器里一发送消息就报 `transformCallback` 错误，会话完全发不出请求。原因是服务器模式下仍走了只有桌面壳才有的 Tauri 通道。现在只有真实桌面应用走 Tauri 通道，服务器模式改用已有的非流式 `strata_request`，会话可以正常发送和收到回复，用量、耗时、结束原因和工具调用都保留，点取消也会真正中止请求。
- **修复本机测试在 macOS 上失败，并保留升级延后原因**：本机后台、配置和路径相关测试改用物理路径，修掉 macOS 上 `/var` 符号链接导致的 4 项测试失败。所有权校验没通过时，延后后台升级的原因现在会显示在界面状态里，不再被丢掉；后台升级仍只延后，不会关停任何正在运行的服务。
- **改进稳定性测试，减少偶发失败**：修好观察器测试在较慢 CI 机器上的偶发失败。观察器内部的版本号检查改为等数据真正写入后再断言，超时从 3 秒放宽到 15 秒，检查标准不变。

### English

- **Fix the headless Server build failing to send chat requests (#251, from PR #252)**: in the headless Strata Manager Server, sending a message in the browser failed immediately with a `transformCallback` error and no request went out, because server mode still used the Tauri channel that only the desktop shell has. Now only the real desktop app uses the Tauri channel; server mode uses the existing non-streaming `strata_request`, so conversations send and receive normally, with usage, timings, finish reason and tool calls preserved, and cancel really aborts the request.
- **Fix local tests on macOS and keep the deferred-upgrade reason**: the local supervisor, configuration and path tests now use physical paths, fixing four test failures on macOS caused by the `/var` symlink. When the ownership check fails, the reason the background upgrade was deferred now shows in the UI status instead of being dropped; the background upgrade is still only deferred and never stops anything that is running.
- **Improve stability tests to reduce intermittent failures**: fix an observer test that failed intermittently on slower CI machines. The observer's internal revision checks now wait for the data to actually be written before asserting, and the timeout is raised from 3 to 15 seconds; the assertions themselves are unchanged.

## [0.2.54] - 2026-11-27

### 中文

- **修复 Strata 桌面版运行环境的引擎版本显示为未知（#241，来自 PR #248）**：Strata 桌面版（0.2.x）的 Control 运行目录里不含引擎，引擎装在 `%LOCALAPPDATA%\Strata\components\engine\<版本>-<平台>-<后端>\` 下。Manager 原先只在运行目录里查找 `engine*/BUILD.json`，找不到就把引擎版本当成未知，因此即使本机引擎已是 0.1.60，NVFP4 模型也会被「此模型需要引擎 0.1.44 或更新」拦住，图像支持也显示不可用。现在运行目录里找不到引擎时，会按上游规则从组件引擎目录取版本（优先使用 Manager 装在旁边的引擎，其次是回滚固定的版本，否则取本平台最新的包），读图组件也从同一位置识别。运行目录里自带的引擎仍然优先；没有组件引擎时版本仍显示未知。Mac 引擎仍固定 0.1.47。

### English

- **Fix the engine version showing as unknown for Strata desktop runtimes (#241, from PR #248)**: the Strata desktop app (0.2.x) installs a Control runtime folder that contains no engine; the engine lives in `%LOCALAPPDATA%\Strata\components\engine\<version>-<platform>-<backend>\`. Manager only looked for `engine*/BUILD.json` inside the runtime folder and treated the engine version as unknown when none was found, so NVFP4 models were blocked with "This model needs engine 0.1.44 or newer" even with engine 0.1.60 installed, and image support showed as unavailable. When the runtime folder has no engine, Manager now reads the version from the component engine folder using the upstream rules (the engine Manager installed beside it first, then the rollback pin, otherwise the newest package for this platform), and finds the image reader in the same place. An engine inside the runtime folder still takes precedence; without a component engine the version stays unknown. The Mac engine pin remains 0.1.47.

## [0.2.53] - 2026-11-26

### 中文

- **修复更新到上游 Strata v0.2.16+ 失败（#243）**：上游 v0.2.16 起把源码拆成 `terminal/`（`setup.py`、`serve/`、`requirements.txt` 等）和 `engine/`（`CMakeLists.txt`、`src/` 等）两个目录。Manager 原先要求这些文件直接位于源码根目录，因此在「版本控制」页更新到 v0.2.16 及以后时报「官方ZIP缺少必要程序文件，未修改当前安装」，0.2.16+ 的 git 克隆或手动添加的目录也不会被识别为运行环境。现在会识别新目录结构：官方源码 ZIP 按 `terminal/`、`engine/` 内容安装到与旧版本相同的目录结构；0.2.16+ 的检出目录使用其中的 `terminal/` 作为运行目录，与上游启动脚本一致。≤0.2.15 的旧结构不受影响；新结构缺少必要文件时仍拒绝安装且不修改当前安装。Mac 引擎仍固定 0.1.47。

### English

- **Fix updating to upstream Strata v0.2.16 and later (#243)**: starting with v0.2.16, upstream splits its source into `terminal/` (`setup.py`, `serve/`, `requirements.txt`, and so on) and `engine/` (`CMakeLists.txt`, `src/`, and so on). Manager expected those files at the source root, so updating to v0.2.16 or later from the Versions page failed with the error "官方ZIP缺少必要程序文件，未修改当前安装" (official ZIP is missing required program files; current installation unchanged), and 0.2.16+ git clones or manually added folders were not recognized as runtimes. Manager now understands the new layout: the official source ZIP is installed from `terminal/` and `engine/` into the same directory structure as older versions, and a 0.2.16+ checkout runs from its `terminal/` folder, matching the upstream launch scripts. The ≤0.2.15 layout is unchanged; a split-layout archive missing required files is still rejected without touching the current installation. The Mac engine pin remains 0.1.47.

## [0.2.52] - 2026-11-18

### 中文

- **任务栏监控稳定性与整机 CPU 占用（#239）**：UI Automation 检查超过 3 秒或首次遇到自动隐藏任务栏时，不再整进程退出。偏好仍开启时按 2/4/8/15/30 秒退避最多自动重挂 8 次，然后暂停并给出可见提示；设置中提供「重新挂载」。设置关闭、右键关闭、快捷键隐藏、切到桌面浮条或退出应用不会自动重启。意外关闭任务栏窗口不再把偏好写成关闭。设置开关跟随已保存偏好，失败后仍显示「已开启」。任务栏可选手动加入整机 CPU 占用（约 1 秒采样，不依赖官方服务、模型或 GPU）；第一帧无有效差分显示为未知，之后的 0% 为真实空闲；服务停止时桌面浮条也继续显示该 CPU。已保存的显示项和默认宽度不会被强行加入 CPU。Mac 引擎仍固定 0.1.47。

### English

- **More stable taskbar monitor and optional whole-machine CPU (#239)**: a UI Automation inspect that stalls for more than three seconds, or a first attach to a hidden auto-hide taskbar, no longer exits the host process. While the preference stays on, the monitor remounts with 2/4/8/15/30-second backoff up to eight times, then pauses with a visible notice and a Remount control in Settings. Turning it off in Settings, closing it from the menu, hiding it with the shortcut, switching to the desktop strip, or quitting the app does not remount. An unexpected close of the taskbar window no longer saves the preference as off. The Settings switch follows the saved preference and stays Enabled after a failure. The taskbar can optionally show whole-machine CPU (sampled about once a second, independent of the official service, a loaded model, or a GPU). The first frame without a valid interval is unknown; a later 0% is shown as 0. The desktop strip keeps the same CPU source when the service is stopped. Existing saved item lists and the default width are not changed to include CPU. The Mac engine pin remains 0.1.47.

## [0.2.51] - 2026-11-17

### 中文

- **官方同版本源码下载改为空闲超时并可换源（#237）**：Windows 首次环境安装，以及走官方 Release 安装或更新时的同提交源码 ZIP，原先只直连 GitHub，整次请求 5 分钟超时，慢速或中途断流会失败且已下载部分不会保留；环境页的「下载来源」也不作用于这一步。现在按连续 60 秒无数据超时（不再按总时长掐断），保留部分文件并最多重试；失败后按已保存或自动测速的来源切换 gh-proxy.org、ghproxy.net 和官方 GitHub。服务端不支持断点续传而返回 200 时从头下载；下完后仍用 ZIP 顶层目录核验。首次安装会读取环境页已保存的下载来源。Mac 引擎仍固定 0.1.47。

### English

- **Download the official same-revision source archive with an idle timeout and source fallback (#237)**: first-time Windows runtime installation, and official-release installs or updates, previously fetched the same-commit source ZIP from GitHub only, with a 5-minute whole-request timeout. Slow or interrupted transfers failed, discarded the partial file, and ignored the saved download-source setting. Downloads now use a 60-second idle timeout instead of a total-duration cap, keep partial files, and retry; on failure they switch among gh-proxy.org, ghproxy.net, and official GitHub using the saved or automatic route. If a host ignores Range and returns HTTP 200, the file is downloaded from the start. The archive is still accepted only after the top-level directory matches this release. First installs also honor the Environment page's saved download source. The Mac engine pin remains 0.1.47.

## [0.2.50] - 2026-11-17

### 中文

- **支持已验签 feed 中的跨 Release 官方下载地址（#235）**：官方 v0.2.15 起，Windows/Linux 普通引擎 0.1.60 和 dsv41/SYCL 0.1.59 通过绝对 URL 指向旧发布页。原先把绝对 URL 当文件名、只在当前 Release 查找，导致新装和升级无法生成下载计划。现在已验签 feed 中的相对文件名仍按当前 tag 解析；绝对地址仅接受官方 `Niko1221/Strata` GitHub Release 下载路径，并从对应旧 tag 校验 SHA256 和大小后下载。不绕过 DeepSeek 在新版官方源码中的退役。Mac 引擎仍固定 0.1.47。

### English

- **Resolve official cross-release download URLs in a verified feed (#235)**: starting with official v0.2.15, Windows/Linux regular engines 0.1.60 and dsv41/SYCL 0.1.59 are published as absolute URLs on older release pages. Manager previously treated those URLs as filenames and only searched the current release, so new installs and upgrades could not build a download plan. Relative filenames in a verified feed still resolve on the current tag; absolute URLs are accepted only for official `Niko1221/Strata` GitHub Release download paths, and downloads still require matching SHA256 and size on that older tag. This does not bypass DeepSeek retirement in newer official source. The Mac engine pin remains 0.1.47.

## [0.2.49] - 2026-11-16

### 中文

- **并发对比允许安全切换同端口受管配置（#232）**：修复同端口配置切换时，先检查目标端口绑定而直接触发 `STARTUP_PORT_IN_USE` 的问题。现在会先确认替换绑定兼容并校验当前进程树归属，安全排空、卸载并停止旧服务后再等待原受管监听退出并启动新配置（失败时自动回滚恢复原模型），仍会严格拦截外部监听进程。
- **完整参数配置支持 `--draft` 等参数及自动补全（#229）**：在完整引擎参数列表注册 `--draft`、`--draft-model` 和 `--draft-conf`（1 个参数值），合并引擎 `--help` 标志参与参数名称自动补全，并在已有 `--draft` 参数行中提供 `dflash2` 候选值补全。

### English

- **Allow safe same-port switching during concurrency comparison (#232)**: fixed `STARTUP_PORT_IN_USE` errors when switching between managed configurations that share the same listening port. Preflight now validates replacement bind compatibility and held-process ownership before draining, unloading, and stopping the previous service, waiting for retired managed listeners to exit before starting the candidate with rollback protection, while still blocking foreign listeners.
- **Support and autocomplete `--draft` arguments in full parameter configuration (#229)**: registered `--draft`, `--draft-model`, and `--draft-conf` as 1-operand engine flags, merged engine `--help` flags into argument-name autocomplete in the full engine argument list, and offered `dflash2` operand suggestions on existing `--draft` rows.

## [0.2.48] - 2026-11-16

### 中文

- **识别 prefill 无法复制专家，并单独对待 Windows 0xC0000409**：启动失败日志出现 `could not copy experts` 时，诊断为已确认的 prefill 专家复制中止，可临时在该模型运行配置的 env 设置 `STRATA_PF_SMALL=0`；Manager 不自动写入，也不保证一定能恢复。仅有 Windows 状态 `0xC0000409`（堆栈缓冲区溢出 / 快速失败中止）时，原因尚未确定，不能据此认定是同一问题，也不把该变量当成修复。
- **复制当前服务密钥**：接入 API 对话框可复制当前托管服务正在使用的密钥，默认不明文显示。仅当本应用托管的服务正在运行、配置仍与该次启动一致、且恰好一把密钥时才允许复制；服务未运行或配置在启动后已更改时不提供密钥，避免把可能无效的配置密钥当成当前服务密钥。不读 client vault，也不造、轮换或改写密钥。

### English

- **Recognize a prefill expert-copy abort, and treat a bare Windows 0xC0000409 separately**: when the startup log contains `could not copy experts`, the diagnostic is a confirmed prefill abort. You may temporarily set `STRATA_PF_SMALL=0` in that model's run-config env; Manager does not write the variable and does not guarantee a recovery. A bare Windows status `0xC0000409` (stack buffer overrun / fail-fast abort) has more than one cause, so it is not treated as the same bug and that variable is not offered as a fix.
- **Copy the current service key**: the Connect API dialog can copy the key the hosted service is using, without displaying it. Copy is allowed only when this app is hosting a running service, the current configuration still matches that start, and there is exactly one key. If the service is not running, or the configuration changed after start, no key is returned, so a possibly stale config key is not presented as the current service key. The client vault is not read, and no key is minted, rotated, or written.

## [0.2.47] - 2026-11-13

### 中文

- **添加引擎参数不再重复（#226）**：配置里已有自定义参数（`user_args`）时，在完整引擎参数列表点一次「添加参数」会把同一项写两遍。现在一次只加一条；已经在列表里的单次参数改为就地更新（按钮显示「改第 N 项」，并高亮该行），`--control-vector` 等可重复参数和未知参数仍会追加。
- **准备模型时说清楚和现有设置差在哪（#225）**：「我的模型」里已有同一模型，而这次准备的型号、权重文件、上下文或图片理解不同时，原先提示「已有受管快照的型号、权重路径、上下文或图片能力不同」。现在任务显示为「待你选择」而不是「已完成」，逐项写出现在和这次的值（例如上下文现在 160K、这次 128K），按钮为「继续用现在的设置」「去改设置」「重新检测」。

### English

- **Adding an engine argument no longer writes it twice (#226)**: when the config already had custom arguments (`user_args`), one click on "Add argument" in the full engine argument list wrote the same option twice. It now adds one copy. A single-use option that is already in the list is updated in place (the button reads "Update item N" and the row is highlighted); repeatable options such as `--control-vector` and unknown options are still appended.
- **Model preparation says what differs from the current settings (#225)**: when "My models" already has the same model and this preparation differs in model name, weight files, context or image input, the task used to say only that the managed snapshot differed. The task now shows "Needs your choice" instead of "Completed", lists each difference with the current and prepared values (for example context 160K now, 128K this time), and offers Keep current settings, Change settings and Detect again.

## [0.2.46] - 2026-11-11

### 中文

- **启动子进程时设置 `GGML_NO_BACKTRACE=1`**：对齐上游 38ad0bc。ggml 异常路径可能拉起 gdb/lldb，把调试器报错写进引擎日志和读图进程的 READY 管道。现在经 `serve.server` 启动服务、运行 `setup.py` 任务、读取引擎 `--help`、以及升级试启动 `--version` 时，只在子进程环境设置该变量（已有值不覆盖；设置了 `STRATA_BACKTRACE` 时不设）。不改变 Manager 自身进程环境。

### English

- **Set `GGML_NO_BACKTRACE=1` on engine child processes**: matches upstream 38ad0bc. ggml's abort path may fork gdb/lldb and write debugger errors into the engine log and the picture reader's READY pipe. Starting a service through `serve.server`, running `setup.py` tasks, reading engine `--help`, and the upgrade trial `--version` now set the variable in the child environment only (an existing value is left alone; `STRATA_BACKTRACE` leaves it unset). Manager's own process environment is unchanged.

## [0.2.45] - 2026-11-10

### 中文

- **解包官方 tar.gz 时读取全部 gzip 成员**：上游 feed 在多线程打包时可能生成拼接的多成员 gzip（尚未默认）。原先只用 `GzDecoder`，只会读到第一个成员，后续文件会解包失败。现已改为 `MultiGzDecoder`，单成员包行为不变。
- **引擎包没有 strata-vision 时不提供图像输入**：如官方 0.1.59 SYCL 包（上游 #5716）不含读图组件。安装、模型准备和图像设置中不再默认开启或允许打开「图像输入」，并简短说明当前包只能处理文字。不拒收此类引擎包；带视觉二进制的包不受影响。

### English

- **Read every gzip member when extracting official tar.gz packages**: an upstream feed may emit concatenated multi-member gzip when packing with multiple threads (not the default yet). `GzDecoder` only read the first member, so later files failed to extract. Extraction now uses `MultiGzDecoder`; single-member packages behave as before.
- **Do not offer image input when the engine package has no strata-vision**: official 0.1.59 SYCL packages (upstream #5716) ship without a picture reader. Setup, model preparation, and image settings no longer default-enable or allow turning on image input, and a short note explains that only text is supported. Such packages are still accepted; packages that include a vision binary are unchanged.

## [0.2.44] - 2026-11-10

### 中文

- **上游 0.2.13 适配（W4A / W8A / W1B）**：`--spec` 说明改为「DFlash2 多数显卡默认 6；Strix Halo 与 ≥48 GB 的 RTX PRO（Blackwell）默认 8，引擎还会按显卡压窗口」；纯 Intel 显卡且「显卡类型」为自动识别时，安装自动带上 `--backend sycl`，并把上游「no NVIDIA GPU found」映射为中英文提示（可选手动选 Intel）；运行配置若引用未来的 `component:strata-q4-*` 形状引擎，给出友好说明并指向上游 Strata 应用或官方终端工具，不解析、不安装，也不宣称已支持或上游已发布。

### English

- **Upstream 0.2.13 adaptations (W4A / W8A / W1B)**: the `--spec` hint now states that DFlash2 defaults to 6 on most GPUs and to 8 on Strix Halo and RTX PRO (Blackwell) with 48 GB or more VRAM, and that the engine may clamp the window; on pure-Intel hosts with GPU type Automatic, setup passes `--backend sycl` and maps upstream "no NVIDIA GPU found" to a bilingual tip (Intel can still be chosen by hand); run configs that name a future `component:strata-q4-*` shape engine get a friendly explanation pointing at the upstream Strata app or official terminal tools, without resolving, installing, or claiming support or that upstream has shipped it.

## [0.2.43] - 2026-11-09

### 中文

- **统一参数有效值与 `user_args` 覆盖同步**：上游 `serve/server.py` 启动时将 `user_args` 合并到 `args` 之上。现在高级设置表、并发与控制向量按合并后的有效值读取展示；手动修改启动参数、应用快速校准、一键提速或调优重启候选时，同步更新或清除 `user_args` 里的同名覆盖项并按上游语义刷新 `args_written`，同时完整保留未知参数、模型路径、重复参数和多值选项。手设 `--spec` / `--draft-conf` 会同步记录到 `user_args`，使 DFlash2 推测解码也能识别手动窗口与置信度设置。
- **接入 Strata 0.2.12 `drafting plan` 与 DFlash2 并发规则**：状态检查接入 `strata.py drafting plan --config ... --output jsonl`（未启全卡 split 时带 `--no-split`），并在文件名回退检测中补充 `q4_0-selq4.pack` 与两份 0.2.12 微调包（`strata1.q4_0-selq4.pack` 0.34 GB、`strata1.q4_0-bf16sel.pack` 0.52 GB）。已有旧版 stock pack 但可获取微调更新时会保留「更新微调版 DFlash2」入口，下载确认弹窗按实际计划展示来源（Strata 签名更新源或 Hugging Face）与体积。并发提示对齐引擎 0.1.57+ 规则：CUDA/HIP/SYCL 手选 DFlash2 支持保留多并发槽，Auto 与 Metal 多并发仍改用 MTP，`--pipeline-windows` 仍阻挡 DFlash2。
- **会话快照 `invalid K/V extent` 报错说明**：当未加载 MTP（如仅启用 DFlash2）导致保存会话快照返回 HTTP 500 `conversation snapshot: invalid K/V extent`（上游 #5153）时，明确提示本次快照未保存成功并建议在「预测（投机解码）」中改用 MTP 重启后再试，不禁用保存按钮；同时记录本次保存失败并在点击「恢复会话」前给出提醒。
- **引擎回退与版本切换补充模型兼容性与保留规则说明**：在自动清理开关旁说明仅保留当前版本 + 1 个旧版本（运行中或被配置引用的版本受保护，多次更新后不保证更早版本长期保留）；在启动故障回退卡、已安装版本切换弹窗与降级确认弹窗中，按配置与 `MODEL_CATALOG` 检查当前模型最低引擎版本（如 Unsloth Dynamic v3.1 需引擎 0.1.57+），仅在目标旧版本不兼容时显示提醒；并在升级后重新校准提示中补充可到「运行环境」切换或回退版本的指引。
- **识别 Windows 智能应用控制拦截（WinError 4551）**：当 Windows 11 智能应用控制或应用程序控制策略拦截 `strata-vision.exe` 或主引擎（上游 #5619）时，启动诊断给出专用说明，并提示到「Windows 安全中心 › 应用和浏览器控制」关闭智能应用控制，或等待已签名版本；不误导去做引擎回退。

### English

- **Unified effective engine arguments and `user_args` synchronization**: upstream `serve/server.py` merges `user_args` over `args` at every start. Advanced settings, concurrency, and control vectors now read effective values across `user_args`; manual edits, quick calibration, speed fixes, and restart tuning candidates synchronize or clear conflicting flags in `user_args` and refresh `args_written` while preserving unknown flags, model paths, repeated options, and multi-value options. Hand-set `--spec` / `--draft-conf` values are recorded in `user_args` so DFlash2 honours them as well.
- **Strata 0.2.12 `drafting plan` integration and DFlash2 concurrency rules**: DFlash2 status now queries `strata.py drafting plan --config ... --output jsonl` (with `--no-split` unless all-cards split is configured) and recognizes `q4_0-selq4.pack` plus both 0.2.12 tuned packs (`strata1.q4_0-selq4.pack` 0.34 GB and `strata1.q4_0-bf16sel.pack` 0.52 GB) in the filename fallback. When a stock pack is on disk and a tuned update applies, an "Update to tuned DFlash2" action stays available, and the confirmation dialog displays the plan's actual source (Strata signed update feed or Hugging Face) and size. Concurrency hints follow engine 0.1.57+: explicitly choosing DFlash2 on CUDA/HIP/SYCL keeps concurrent request slots, while Auto and Metal still switch to MTP for multiple requests and `--pipeline-windows` still blocks DFlash2.
- **Friendly explanation for session snapshot `invalid K/V extent` errors**: when saving a session snapshot without MTP loaded (such as DFlash2-only runs) returns HTTP 500 `conversation snapshot: invalid K/V extent` (upstream #5153), Manager explains that the snapshot was not saved and suggests switching Drafting to MTP and restarting, without disabling the Save button, and warns before restoring that the last save did not succeed.
- **Engine rollback compatibility and retention notes**: the automatic cleanup setting now notes that only the current version + 1 previous version are kept (protecting running or referenced versions, without guaranteeing earlier versions permanently across multiple updates); the crash rollback card, installed-runtime switch dialog, and downgrade dialog check the model's `minEngine` from the configuration and `MODEL_CATALOG` (such as engine 0.1.57+ for Unsloth Dynamic v3.1) and warn only when the target older engine is incompatible; and the recalibration notice points to Runtime environment for switching or rolling back versions if a newer engine is slower.
- **Recognize Windows Smart App Control blocks (WinError 4551)**: when Windows 11 Smart App Control or an application control policy blocks `strata-vision.exe` or the main engine (upstream #5619), startup diagnostics show a dedicated explanation and point to Windows Security › App & browser control to turn Smart App Control off, or wait for a signed build, without suggesting an engine rollback.

## [0.2.42] - 2026-11-08

### 中文

- **官方 NVFP4 三个包（#214）**：目录新增 Qwen3.8-Flash-Next (NVFP4)，含 NVFP4、NVFP4-NVIDIA（各 128 GB，引擎 0.1.44+）和 NVFP4-QAD（102.2 GB，引擎 0.1.45+）。NVFP4-QAD 安装时会在本机转换一次（约 20–40 分钟，另需约 110 GB 和 PyTorch），磁盘检查已把这部分算进去。只在 NVIDIA 显卡上提供；AMD、Intel 和 Mac 上灰显并说明原因，强行安装也会在下载前被拒绝。「使用已有模型」和「发现已下载模型」能认出 `<数据目录>/models/<owner>--<repo>` 下的 NVFP4 包（含已转换的 QAD），用 `--data-dir` 原地安装。
- **上游 0.2 应用的运行配置可以导入了（#214）**：放在 `%LOCALAPPDATA%\Strata\install`（或上游设置记住的数据目录）里的 `strata-*.json` 能被发现，但导入时会报「配置不属于所选安装，也不是已识别的本机运行配置」。现在后台会在导入时自己重新查找一遍，确认这份配置确实属于所选安装后才放行；界面传来的其它路径仍会被拒绝。

### English

- **The three official NVFP4 packs (#214)**: the catalog adds Qwen3.8-Flash-Next (NVFP4) with NVFP4 and NVFP4-NVIDIA (128 GB each, engine 0.1.44+) and NVFP4-QAD (102.2 GB, engine 0.1.45+). NVFP4-QAD is converted once on this PC during install (about 20–40 minutes, about 110 GB more disk and PyTorch), and the disk check counts it. Offered on NVIDIA cards only; on AMD, Intel and Mac it is greyed out with the reason, and a forced install is refused before anything downloads. "Use an existing model" and "found downloaded models" recognize NVFP4 packs under `<data folder>/models/<owner>--<repo>` (a converted QAD too) and install them in place with `--data-dir`.
- **Run configs from the upstream 0.2 app import (#214)**: a `strata-*.json` in `%LOCALAPPDATA%\Strata\install` (or a data folder the upstream settings remember) was discovered but failed to import with "the config does not belong to the selected install". The backend now finds it again itself at import and accepts it only for the install it belongs to; any other path from the UI is still refused.

## [0.2.41] - 2026-11-05

### 中文

- **适配 Strata 0.2.11 的 Unsloth Dynamic v3.1 七个量化集**：目录新增 UD-IQ1_M、UD-Q2_0、UD-IQ2_XS、UD-Q2_K_XL、UD-IQ3_XXS、UD-Q3_K_XL、UD-IQ4_XS-v31（需引擎 0.1.57）。UD-IQ4_XS-v31 与旧的三片 UD-IQ4_XS 分开；Hub 文件名仍是 UD-IQ4_XS，靠四片区分。同组末片（约 28.8 GB 的 n-gram 表）已下载时按内容复用，下载前硬链接并写 `.done`，不重复占盘。
- **Qwen3.6 并发槽位按自身公式估算**：不再套用 Flash-Next 的每槽显存；改用上游 `own_path_parallel_slot_gb`（128K 约 5.56 GiB/槽，见上游 #5239），避免推荐过多并行。
- **Qwen3.6 不再写入 `--vram-reserve-mib`**：该架构目前忽略此参数，上游 #5216 合入后会直接拒绝；调优页与一键提速也不再显示或建议它。

### English

- **Unsloth Dynamic v3.1 sets for Strata 0.2.11**: the catalog adds UD-IQ1_M, UD-Q2_0, UD-IQ2_XS, UD-Q2_K_XL, UD-IQ3_XXS, UD-Q3_K_XL, and UD-IQ4_XS-v31 (engine 0.1.57+). UD-IQ4_XS-v31 is distinct from the old three-shard UD-IQ4_XS; Hub file names stay UD-IQ4_XS and are told apart by the four-shard layout. When a sibling set already has the shared ~28.8 GB n-gram table, that last shard is reused (hard-linked with `.done` before setup) so it is not downloaded again.
- **Qwen3.6 concurrency uses its own per-slot VRAM**: the Flash-Next slot formula is no longer applied; `own_path_parallel_slot_gb` is used instead (~5.56 GiB/slot at 128K, upstream #5239), so fewer slots are recommended.
- **Qwen3.6 no longer writes `--vram-reserve-mib`**: that architecture ignores the flag today, and upstream #5216 will refuse it; the tuning page and one-click speed-up no longer show or suggest it.

## [0.2.40] - 2026-11-04

### 中文

- **当前运行环境已是最新时不再弹「确认更新 Strata」**：电脑上同时有新旧两个运行环境（例如 Manager 安装的 v0.2.10 和旧的 `D:\AI\Strata` v0.2.2）时，自动检查会找到任意一个旧版本来提示更新，弹窗里的「本机」显示的是旧目录，而 Strata 页上选中的运行环境已显示「已是最新版本」。现在自动提示和 Strata 页都只看「运行环境」里选中的那一个：它已是最新就不再提示；切换到别的运行环境后，按新选中的那个判断。默认选中哪个也统一了：先用上次在 Strata 页手动选的（会保存，重启 Manager 后仍有效；目录已不存在就忽略），其次是「当前使用」的，再次是本机可用的里版本最新的，最后才是第一个可用的。因此重启后不会再因为列表里排在前面的旧目录弹出更新。

### English

- **No more "Confirm Strata update" when the selected runtime is already current**: with an older and a newer runtime on the same computer (for example Manager's v0.2.10 and an old `D:\AI\Strata` at v0.2.2), the automatic check picked whichever folder was older, so the dialog showed the old folder as Installed while the Strata page said the selected runtime was up to date. The automatic prompt and the Strata page now both follow the runtime selected under Runtime: once it is current nothing is offered, and choosing another runtime makes the check follow that one. The default choice is now the same everywhere: the runtime you last picked on the Strata page (saved, so it survives a restart; ignored if the folder is gone), then the one marked In use, then the newest ready runtime, then the first ready one. An old folder listed first no longer brings the prompt back after a restart.

## [0.2.39] - 2026-11-04

### 中文

- **自动识别官方 0.2 桌面应用和 Terminal 已下载的模型**：以前只扫描含 setup.py 的解压目录，用官方应用下载的模型显示「尚未发现本机模型」，有人删掉重下。现在每次扫描都会读取 `%LOCALAPPDATA%\Strata\install` 里的运行配置（顺着 cwd 找到 Control 目录）、`%LOCALAPPDATA%\Programs\Strata\control`、`%ProgramFiles%\Strata\control`、`components\control\*`、`terminal\current`，以及 `app-settings.json` 和 Terminal `settings.json` 记录的目录，不用再手动添加。「导入配置」改为先在所选 strata-*.json 所在文件夹里查找，不再只查当前运行环境，所以能导入官方应用的配置了。「尚未发现本机模型」和删除模型的确认框都会提示：已下载的模型不用删，在「下载模型 → 使用已有模型」选择模型所在文件夹（官方应用默认在 `文档\Strata\Models`）就能用。
- **「发现 N 个已下载模型 · 一键加入」**：自动扫描官方应用、Terminal 和 Manager 的模型文件夹（默认 文档\Strata\Models、~/.strata/models、设置里的数据目录），把还没配置的 GGUF 列成卡片，点一下就进入「使用已有模型」并填好文件夹，不用重新下载。下载页把「在线下载」和「使用已有模型」并排成两张卡片，不再藏在折叠区；目录里本机已有的量化版本标「本机已有」，按钮变成「直接使用」。「我的模型」为空时也会显示这张卡片。

### English

- **Models downloaded with the official 0.2 desktop app or Terminal are found automatically**: only unpacked folders with setup.py were scanned before, so models from the official app showed "No local models found" and some people deleted and downloaded them again. Every scan now reads the run configs in `%LOCALAPPDATA%\Strata\install` (following `cwd` to the Control folder), `%LOCALAPPDATA%\Programs\Strata\control`, `%ProgramFiles%\Strata\control`, `components\control\*`, `terminal\current`, and the folders `app-settings.json` and the Terminal's `settings.json` remember, with no folder to add. Import configuration now looks in the chosen strata-*.json's own folder first instead of only the current runtime, so the official app's configs import. "No local models found" and the delete-model confirmation now say that downloaded models do not need to be deleted: choose their folder under Download models → Use an existing model (the official app uses `Documents\Strata\Models` by default).
- **"Found N downloaded models · Add in one click"**: the model folders of the official app, Terminal and Manager (Documents\Strata\Models by default, ~/.strata/models, the data folder in their settings) are scanned, and GGUF sets not configured yet are listed on a card; one click opens "Use an existing model" with the folder filled in, with no new download. The Download page shows "Download online" and "Use an existing model" as two cards side by side instead of a collapsed section; catalog quantizations already on this computer are marked "On this computer" and their button becomes "Use directly". The card also appears when My models is empty.

## [0.2.38] - 2026-11-04

### 中文

- **Qwen3.8 可手动「下载 DFlash2」，带确认和进度**：上游启动时从不下载 DFlash2 预测器，未下载时“自动”实际用 MTP。现在「预测（投机解码）」在 Qwen3.8 上显示「下载 DFlash2」：确认框写明来源 incoai/Qwen3.8-Flash-Next-DFlash2（Apache-2.0）、下载约 1.2 GB、打包后约占 0.52 GB 磁盘、运行时约多用 0.72–0.89 GB 显存；下载时显示进度，可取消，失败会显示原因。原先「首次下载约 1.2 GB」的说法不对，已改正。Unsloth 量化的 Qwen3.8-Flash-Next（如 `qwen3.8-flash-next-unsloth-ud-q4_k_xl`）也可选 DFlash2。
- **模型页显示实际在用的预测器**：受管服务的「详情」里新增「实际预测」，读取已核验的引擎命令行（DFlash2 / MTP / 关）；与配置不同时注明配置值，例如「MTP（配置为自动）」。
- **CPU 不支持 AVX2 时拦下引擎更新，可「只更新代码」**：官方预编译引擎需要 AVX2；在不支持的 CPU 上更新弹窗会拦下引擎更新，并提供「只更新代码」：只替换同一版本的源码，保留当前引擎。
- **只有 Intel 显卡的 Windows 明确提示「没有匹配的官方引擎」**：官方 Windows 引擎只有 NVIDIA（CUDA）和 AMD（HIP）版本；以前会默认选 CUDA 13 包，现在说明没有匹配的引擎，需要时可手动选择更新包。
- **改名的本地模型副本不再运行同尺寸的已装模型**（上游 #5052）：上游 setup.py 只按大小找已有的 pack，改了名的 GGUF（如微调版）会运行同量化的官方模型。现在改名副本放到自己的数据目录 `<数据目录>/local/<名称>-<量化>`，配置名为 `strata-local-<名称>-<量化>.json`，并恢复该尺寸的官方配置。
- **专家会溢出到 SSD 时，智能体和多人场景推荐单路并发**：多路并发会让专家缓存放不进内存和显存时，推荐一次处理一个请求（原因：会溢出到 SSD）；已保存的多路配置会提示，并可一键修正。

### English

- **Download DFlash2 for Qwen3.8 by hand, with a confirmation and progress**: upstream never downloads the DFlash2 drafter on a start, and until it is downloaded Auto actually runs MTP. Drafting (speculative decoding) on Qwen3.8 now offers "Download DFlash2". The confirmation names the source incoai/Qwen3.8-Flash-Next-DFlash2 (Apache-2.0): about 1.2 GB to download, about 0.52 GB on disk after packing and about 0.72–0.89 GB more VRAM. Progress shows while it downloads, it can be cancelled, and a failure shows why. The wrong "about 1.2 GB on first start" wording is fixed. Unsloth quantizations of Qwen3.8-Flash-Next (such as `qwen3.8-flash-next-unsloth-ud-q4_k_xl`) can choose DFlash2 too.
- **The Models page shows the drafter in use**: managed services get "Drafter in use" under Details, read from the verified engine command line (DFlash2 / MTP / Off); when it differs from the configuration it says so, e.g. "MTP (configured as Auto)".
- **Engine updates are stopped on CPUs without AVX2, with "Update code only"**: the official prebuilt engines need AVX2. On such a CPU the update dialog stops the engine update and offers "Update code only", which replaces the source of the same release and keeps the current engine.
- **Windows PCs with only Intel graphics are told "No matching official engine"**: the official Windows engines are NVIDIA (CUDA) and AMD (HIP) only. A CUDA 13 package was picked by default before; now the dialog says no engine matches, and a package can still be chosen by hand.
- **A renamed local model copy no longer runs the installed model of its size** (upstream #5052): upstream setup.py finds an existing pack by size alone, so a renamed GGUF (a fine-tune, say) ran the official model of the same quantization. A renamed copy now gets its own data folder `<data>/local/<name>-<quant>` and config `strata-local-<name>-<quant>.json`, and the official config of that size is restored.
- **Agents and several users get one slot when more would spill experts to the SSD**: when several slots would push the expert cache out of RAM and VRAM, one request at a time is recommended (reason: spills to the SSD); a saved multi-slot configuration gets a warning and a one-click fix.

## [0.2.37] - 2026-11-03

### 中文

- **适配 Strata 0.2.10（引擎 0.1.56）的 Linux 拆分引擎**：允许安装包根目录下的 `strata-split-<N>` 可执行文件（可带后缀），其它新文件仍会被拦下。
- **引擎 0.1.56 起可选 DFlash2 预测**：「预测（投机解码）」多了 DFlash2；同时处理 2 个以上请求时会说明 DFlash2 一次只服务一个请求、将改用 MTP。0.2.9 的并发默认值不变。
- **更新完成后提示 DeepSeek 引擎可更新**：Strata 更新完成而本机 DeepSeek 引擎低于最新版本时，显示「DeepSeek 引擎可更新」和「去更新」，在模型页重新准备 DeepSeek-V4.1-Flash 即可更新。
- **CUDA 12 用户可改用 CUDA 13 的提示**：NVIDIA 驱动 ≥580.65 而当前是 CUDA 12 包时，更新弹窗说明已支持 CUDA 13（首次启动约 1 分钟，CUDA 12 约 5 分钟）；更新仍保留 CUDA 12，不会自动切换。
- **引擎崩溃时可回退到上一版引擎**：启动失败卡片在引擎崩溃或异常退出时提供「回退到」本机已安装的上一版（如引擎 0.1.55），无需下载；本机没有旧版时可去选择其他引擎版本。

### English

- **Linux split engines of Strata 0.2.10 (engine 0.1.56)**: `strata-split-<N>` executables (optionally suffixed) at the package root are allowed; other new files are still rejected.
- **DFlash2 drafting on engine 0.1.56+**: Drafting (speculative decoding) offers DFlash2; with 2 or more concurrent requests it says DFlash2 serves one request at a time and MTP runs instead. The 0.2.9 concurrency defaults are unchanged.
- **DeepSeek engine update notice after an update**: when a Strata update completes and the local DeepSeek engine is older than the latest, "DeepSeek engine update available" and "Update" appear; preparing DeepSeek-V4.1-Flash again on the Models page updates it.
- **CUDA 13 hint for CUDA 12 users**: with an NVIDIA driver ≥580.65 on a CUDA 12 package, the update dialog says CUDA 13 is supported (first start about 1 min vs about 5 min on CUDA 12); updates keep CUDA 12 and never switch automatically.
- **Fall back to the previous engine after a crash**: when the engine crashes or exits abnormally, the startup failure card offers "Fall back to" the previous installed version (such as engine 0.1.55) without downloading; with no older local copy it opens the engine version list.

## [0.2.36] - 2026-11-03

### 中文

- **修复 Windows AMD 显卡更新引擎时默认选中旧版安装包（#194）**：下载设置里保存过旧版本的具体安装包（如 `strata-engine-0.1.47-windows-x86_64-hip-rdna3.tar.gz`）时，更新弹窗直接沿用这个名字，新版本里没有这个文件，下拉框显示旧包、确认按钮不可用。现在会换成目标版本的同类包，并提示已更换；目标版本没有同类包时改为自动匹配并说明原因。
- **切回旧引擎时共享聊天设置不再被清空**：上游 v0.2.9 及更早的引擎只要在 `.shared-settings.json` 里遇到一个不认识的设置项，就会在启动时清空全部共享聊天设置（上游 #4934）。复制 `.shared-settings.json` 到这类引擎时只保留它认识的 8 项（推理强度、温度、top_p、top_k、seed、最大输出、思考预算、速度投影）；能接受新设置项的引擎和无法解析的文件保持原样。
- **Intel Arc 独显不再被认成 AMD**：Intel 独显旁边有不受支持的 AMD 核显时，引擎更新以前会报 AMD 的错误。现在识别 Intel 独显并忽略这块核显，直接说明引擎更新暂不提供 Intel（SYCL）包、可在安装页选 Intel（SYCL）后端重装。
- **后端选「自动」时也提示 Windows AMD 仅支持单卡**：此前只有手动选 HIP 才显示。现在 Windows 上选了多张 AMD 显卡时同样提示。
- **「12 GB N 卡提速」改名「小显存（≤12 GB）N 卡提速」，并写明可能轻微降低准确度**；默认仍关闭。
- **官网、README 与下载指南把 macOS（Apple Silicon）列为正式支持平台**：去掉「实验」标注，写明已签名并经 Apple 公证，以及当前限制：引擎使用上游预编译 Metal 包，上游 #4634 修复前固定 0.1.47；Mac 不支持 DeepSeek-V4.1-Flash；不提供 Intel Mac 版。
- **DeepSeek V4.1 Flash 适配 Strata 0.2.9**（上游 #4814）：磁盘检查和「使用已有模型」认得 0.2.9 的 6 分片 ISTA 布局（与旧的 4 分片布局都按上游固定大小核对，已有的文件就地使用、不重复计入下载）。新增 Unsloth 1-bit 版本 UD-IQ1_S（约 241 GB）和 UD-IQ1_M（约 258 GB），只在 Strata 0.2.9 及以上显示、只能手动选择、不会被自动推荐；已有 ISTA 版本时可复用其 Engram，少下载约 111 GB。说明里写明上游 61 题测试成绩（UD-IQ1_S、UD-IQ1_M 各 53，ISTA 2.25 为 56），以及尚未在 Windows 和 Strix Halo 上测过。DeepSeek 不用 MTP 文件，「使用已有模型」不再要求选择。Ryzen AI Max（Strix Halo）在 Linux 上暂无 DeepSeek 引擎包，下载页和引擎选择会直接说明，建议在 Windows 上运行 DeepSeek 或在 Linux 上使用 Qwen。
- **适配引擎 0.1.55 的并发默认值**（上游 #4841）：引擎 0.1.55 起，只在 Linux + NVIDIA（CUDA）、同时处理 ≥2 个请求时自己打开 `STRATA_BATCH_ATTN_ROWS` / `STRATA_BATCH_GDN_GROUPS`（DeepSeek 与 AMD/HIP、Intel/SYCL、Vulkan、Metal 除外）。在这类机器上检测到引擎 ≥0.1.55 时，并发卡片和并发对比不再提供、也不再写入这两个开关，改为说明由引擎决定；配置里已有的值仍会生效（设为 0 可关闭），并保留开关方便去掉。Windows、AMD 等上游不自动开启的平台继续保留这两个开关和实验对比，并说明引擎在这里不会自动开启。
- **引擎升级后提示重新校准**（上游 #4841）：上次「一键提速」校准是在旧版引擎上测的时，调优页会提示新引擎的默认值可能已变，可一键重新校准，也可选择「以后再说」（按本次校准和引擎版本记住）。
- **多 GPU 默认用全部显卡的说明**（上游 #4841）：GPU 选择为「自动」且本机实际检测到 2 张以上独立显卡时（单卡、独显加核显都不显示），说明 Strata 0.2.9 起的默认行为：DeepSeek 在 Linux 上用全部 AMD 显卡、Intel Arc 多卡默认铺满、与独显同在的核显不参与；Windows 上 AMD 仍只用一张，Qwen 多张 AMD 卡仍需指定；`strata launch --gpu N` 会被记住。GPU 选择不再在未检测到显卡时显示模拟的两张卡。

### English

- **Fixed engine updates on Windows AMD defaulting to an old package (#194)**: when download settings had saved a specific package from an older release (such as `strata-engine-0.1.47-windows-x86_64-hip-rdna3.tar.gz`), the update dialog reused that name, which the new release does not have, so the list showed the old package and Confirm stayed disabled. It now switches to the same kind of package in the target release and says so; if the target has none, it falls back to automatic matching and explains why.
- **Shared chat settings are no longer wiped when switching back to an older engine**: upstream engines up to v0.2.9 drop all shared chat settings at startup when `.shared-settings.json` has a single key they do not know (upstream #4934). When `.shared-settings.json` is copied to such an engine, only the 8 keys it knows are kept (reasoning effort, temperature, top_p, top_k, seed, max tokens, reasoning budget, speed projection). Engines that accept new keys, and files that cannot be parsed, are left unchanged.
- **Intel Arc discrete GPUs are no longer treated as AMD**: with an unsupported AMD iGPU beside an Intel discrete GPU, engine updates reported an AMD error. The Intel GPU is now recognised, the iGPU is ignored, and the message says engine updates do not offer the Intel (SYCL) package yet and that you can reinstall with the Intel (SYCL) backend on the setup page.
- **The Windows AMD single-GPU notice also shows with the Automatic backend**: it used to appear only when HIP was chosen. It now also shows on Windows when several AMD GPUs are selected.
- **"Faster on 12 GB NVIDIA" is renamed "Faster on small-VRAM NVIDIA (≤12 GB)" and notes that accuracy may drop slightly**; it stays off by default.
- **The website, README and download guide list macOS (Apple Silicon) as a supported platform**: the "experimental" label is gone. They say the DMG is signed and notarized by Apple and list the current limits: the engine is the upstream prebuilt Metal package, pinned to 0.1.47 until upstream #4634 is fixed; DeepSeek-V4.1-Flash is not available on Mac; there is no Intel Mac build.
- **DeepSeek V4.1 Flash support for Strata 0.2.9** (upstream #4814): the disk check and "Use existing model" now recognise 0.2.9's six-shard ISTA layout next to the old four-shard one, check both against upstream's pinned sizes, and use files already on disk instead of counting them as downloads. The Unsloth 1-bit sets UD-IQ1_S (about 241 GB) and UD-IQ1_M (about 258 GB) are offered on Strata 0.2.9 and later only, as manual choices that are never recommended automatically; with an ISTA set already present their Engram is reused, saving about 111 GB. Their notes give upstream's 61-task results (53 for UD-IQ1_S and UD-IQ1_M, 56 for ISTA 2.25) and say they are untested on Windows and Strix Halo. DeepSeek uses no MTP file, so "Use existing model" no longer asks for one. Ryzen AI Max (Strix Halo) has no DeepSeek engine package on Linux yet; the download page and engine selection now say so and suggest running DeepSeek on Windows or Qwen on Linux.
- **Engine 0.1.55 parallel defaults** (upstream #4841): from engine 0.1.55 the engine turns on `STRATA_BATCH_ATTN_ROWS` / `STRATA_BATCH_GDN_GROUPS` itself only on Linux + NVIDIA (CUDA) when serving 2 or more requests at once (not for DeepSeek, nor with AMD/HIP, Intel/SYCL, Vulkan or Metal). On such machines with engine 0.1.55 or newer, the concurrency card and the concurrency comparison no longer offer or write these two switches and explain that the engine decides; a value already in the config still applies (0 turns it off) and keeps its switch so it can be removed. Windows, AMD and other platforms where upstream does not turn them on keep both switches and the experimental comparison, with a note that the engine leaves them off there.
- **Recalibrate prompt after an engine upgrade** (upstream #4841): when the last Speed Boost calibration was measured on an older engine, the tuning page says the new engine's defaults may have changed and offers a one-click recalibration, or "Not now" (remembered per calibration and engine version).
- **Multi-GPU all-cards default explained** (upstream #4841): with GPU selection on Automatic and 2 or more discrete cards actually detected on this machine (nothing for one card or a dGPU plus iGPU), the selector explains the Strata 0.2.9 defaults: DeepSeek uses every AMD card on Linux, Intel Arc fills all cards, an iGPU beside a dGPU is left out; AMD on Windows still uses one card and Qwen on several AMD cards still needs them named; `strata launch --gpu N` is remembered. The GPU selector no longer shows two simulated cards when none are detected.

## [0.2.35] - 2026-11-01

### 中文

- **`strata update` 清理旧组件后仍能正常启动**（上游 #4899）：新版 `strata update` 只保留最近两个组件目录，配置里指向已删除的 `components/control/<版本>` 的路径（工作目录、模型/MTP 等参数路径、视觉组件路径和安装目录）会失效。现在发现和启动时会把这些路径改到仍包含该文件的最新同级版本目录，启动前写回配置，并在日志里记一条说明；找不到对应文件的路径保持不变。
- **「使用已有模型」保留图像支持**（上游 #4926）：此前用已有模型重新生成配置时一律关闭图像支持，原来能看图的配置会变成只能文本。现在沿用当前配置的图像设置；没有当前配置时按模型是否支持图像决定。面板里多了一个「图像支持」开关，可手动改；只支持文本的模型显示「此模型只支持文本」。
- **第三方 GGUF 需要 BF16 时给出准确提示**（上游 #4900）：日志出现「requires BF16」「--compat-bf16」或「hc tensor not BF16」时，以前被归为「转换失败」或「磁盘不足」。现在单独提示「第三方 GGUF 与引擎不兼容」，建议用「导入 OrcaRouter 去审查模型」，或用 `--compat-bf16` 重新转换；并说明重试或清理磁盘没有用。

### English

- **Starts still work after `strata update` prunes old components** (upstream #4899): `strata update` now keeps only the two newest component folders, so paths in a config that point into a removed `components/control/<version>` folder (working directory, model/MTP flag paths, vision paths and the install root) broke. Discovery and start now move such paths to the newest sibling folder that still has the file, write the config back before the start and log a note. Paths with no matching file are left unchanged.
- **"Use existing model" keeps image support** (upstream #4926): regenerating a config from existing files always turned image support off, so a config that could read images became text only. It now keeps the current configuration's image setting, and without one follows whether the model supports images. The panel has an "Image support" switch to change it; text-only models show "This model is text only".
- **Clear guidance when a third-party GGUF needs BF16** (upstream #4900): logs with "requires BF16", "--compat-bf16" or "hc tensor not BF16" were reported as a conversion or disk failure. They now get their own result, "This third-party GGUF does not fit the engine", suggesting the OrcaRouter uncensored model import or converting again with `--compat-bf16`, and noting that retrying or freeing disk space won't help.

## [0.2.34] - 2026-11-01

### 中文

- **「显存不够没加载上」能认出来了，并可一键修复**：此前引擎在加载模型时因显存或 Windows 虚拟内存不够退出，诊断只显示「引擎崩溃」或「未知原因」。现在诊断会读取本次启动的引擎日志末尾（最多 64 KB、只看最近一次启动），认出上游的显存不足（`cudaMalloc failed`、`out of memory`、「N MiB of M MiB VRAM free」等）和 Windows 提交内存不足（`commit left`、`paging file is too small`、WinError 1455），分别给出「显存不够」和「Windows 虚拟内存不够」的结论，并附上对应日志行作为证据。显存不够时，卡片上多一个按钮「保留显存提到 1536 MiB 并重启」（已不低于 1536 时提到 2048），写入 `--vram-reserve-mib` 后自动重启；同时说明界面上的「空闲显存」是引擎自己占满显存后读到的，不是别的程序占用。虚拟内存不够时，提示把虚拟内存设为「系统管理的大小」并重启电脑。

### English

- **"Out of VRAM while loading" is now recognised, with a one-click fix**: when the engine exited while loading the model because VRAM or Windows virtual memory ran out, the diagnosis only said the engine crashed or the cause was unknown. It now reads the end of this start's engine log (at most 64 KB, latest start only), recognises upstream VRAM shortages (`cudaMalloc failed`, `out of memory`, "N MiB of M MiB VRAM free", …) and Windows commit shortages (`commit left`, `paging file is too small`, WinError 1455), reports "Out of VRAM" or "Windows ran out of virtual memory", and shows the matching log lines as evidence. For a VRAM shortage the card adds "Reserve 1536 MiB of VRAM and restart" (2048 if the reserve is already 1536 or more), which writes `--vram-reserve-mib` and restarts; it also explains that the free-VRAM figure is read after the engine filled VRAM itself, not taken by other programs. For a commit shortage it suggests setting virtual memory to "System managed size" and restarting the PC.

## [0.2.33] - 2026-10-31

### 中文

- **下载模型时 Step 4 不再「卡住」**：这一步上游脚本要从 GitHub 下载 llama.cpp 源码包（约 38MB），国内直连很慢，而且脚本用回车原地刷新进度、Manager 以前只按换行读取，界面一直不动。现在进入这一步前，Manager 先按「下载来源」把这个包下好，核对 SHA-256 后放到脚本认的位置，脚本直接跳过下载；下载时显示字节进度、速度和当前来源。提前下载失败时显示黄色提示，交给上游脚本自己从 GitHub 下。setup 输出也改为按回车分行，进度能正常刷新。
- **下载来源默认「自动（测速选最快）」**：gh-proxy.org、ghproxy.net 和 GitHub 一起测速，从最快的开始，失败按顺序换下一个，GitHub 兜底。没改过来源的用户自动用上新默认，手动选过的保持不变，「恢复默认」回到自动；引擎下载、应用更新和 Step 4 共用这套设置。在「应用更新」里手动选「官方」后只走 GitHub。
- **Intel 显卡（SYCL）引擎 0.1.54「显存放不下」一键修复**（上游 #4731）：0.1.54 按注意力批量 128 分配显存、却只按 32 预算，单卡首个请求可能报 `do not fit`。「一键提速 → 体检」在 SYCL + 引擎 0.1.54 且日志出现 `do not fit` 时显示提示卡，一键把 `env.STRATA_ATTN_BATCH` 设为 32（另存新版本并切换）；已设置时显示「恢复默认」一键删除。CUDA、HIP 等其他后端不显示。
- **12 GB N 卡提速开关**（上游 #4735，0.2.8 起默认关闭）：Qwen + CUDA + 不超过 13 GiB 的独立 NVIDIA 显卡时，体检里多一个开关；打开写 `env.STRATA_ROUTE_PRIOR=1.5`，关闭删除该项（旧版写的 `0` 视为关闭）。说明代价：长对话可能重复文字。只手动开关，不进入自动校准。文案覆盖全部 10 种界面语言。

### English

- **Step 4 of model download no longer looks stuck**: upstream setup downloads the llama.cpp source zip (about 38 MB) from GitHub here, which is slow on some networks, and its in-place carriage-return progress was never shown because Manager only split output on newlines. Manager now downloads that zip through the download source first, verifies its SHA-256 and places it where setup expects it, so setup skips the download; the step shows bytes, speed and the current source. If the pre-download fails, a yellow note explains that setup will download it from GitHub itself. Setup output is now also split on carriage returns so progress updates.
- **Download source now defaults to "Automatic (fastest)"**: gh-proxy.org, ghproxy.net and GitHub are speed-tested, the fastest is tried first and the rest follow in order, with GitHub last. Users who never changed the source get the new default, explicit choices are kept, and "Restore default" returns to automatic. Engine downloads, app updates and Step 4 share this setting. Choosing "Official" for app updates now uses GitHub only.
- **One-click fix for "do not fit" on Intel GPUs (SYCL) with engine 0.1.54** (upstream #4731): 0.1.54 allocates the prompt attention for a batch of 128 but budgets 32, so a single card can fail its first request with `do not fit`. On SYCL + engine 0.1.54 with `do not fit` in the log, Speed-up → Health check shows a card that sets `env.STRATA_ATTN_BATCH` to 32 (saved as a new version and switched to); once set, "Restore default" removes it. Other backends (CUDA, HIP, …) never show it.
- **"Faster on 12 GB NVIDIA" switch** (upstream #4735, off by default since 0.2.8): for Qwen + CUDA + a discrete NVIDIA card of 13 GiB or less, the health check has a switch; on writes `env.STRATA_ROUTE_PRIOR=1.5`, off removes it (an older `0` reads as off). It states the cost: long chats may repeat text. Manual only, never an auto-calibration candidate. All 10 interface languages.

## [0.2.32] - 2026-10-31

### 中文

- **Windows 上引擎不再继承低读盘优先级**：从编辑器、AI 编程助手终端等低优先级程序里启动 Manager 时，后台和它拉起的引擎会照搬低 I/O 优先级（CPU 也可能是「低于正常」），上游 #4733 实测读模型慢约 15 倍、生成速度掉 14%。现在后台启动时把自己的 I/O 优先级恢复为正常、CPU 优先级从「低/低于正常」恢复为正常，每个引擎和服务在挂起启动时也再设一次；用户自己调高的优先级不动。设置失败只记日志，不影响启动。macOS、Linux 不变。
- **导入已有模型时不再把认不出的新模型当成 Qwen3.8**：此前文件名认不出的 GGUF 只要量化名对得上，就会被猜成 Qwen3.8-Flash-Next 系列并标为「可安装」，例如即将发布的 DeepSeek-V4.1-Flash-1017 GGUF 和 Qwen 4 Next。现在文件名须和社区模型列表用同样的规则（GSQ-RCO 系列要带 `GSQ-RCO`，Qwen3.8 系列要带 `Flash-Next`，Qwen3.6 要带 `35B-A3B`），并再核对第一个分片 GGUF 头里的模型架构；认不出或架构不符的标为不可安装，提示「需等上游支持」。官方文件名和已支持的系列不受影响。
- **引擎试启动失败时保留报错的末尾**：此前只取最后一行的前 300 个字，长路径会把真正的错误挤掉。现在保留输出末尾 1000 个字（多行），按字符截断。

### English

- **Engines on Windows no longer inherit a low disk priority**: when Manager was started from a low-priority program such as an editor or an AI coding-agent terminal, the background service and every engine it started kept a low I/O priority (and sometimes a below-normal CPU class); upstream #4733 measured model reads about 15 times slower and generation 14% slower. The background service now restores its own I/O priority to normal and a low or below-normal CPU class to normal at start, and sets the same on each engine and service while it is still suspended; a higher priority set by the user is kept. A failure is only logged and never stops a start. macOS and Linux are unchanged.
- **Importing existing models no longer treats unrecognised new models as Qwen3.8**: any GGUF whose name was not recognised but carried a supported quantization was guessed into a Qwen3.8-Flash-Next family and marked installable, for example the coming DeepSeek-V4.1-Flash-1017 GGUF and Qwen 4 Next. The name must now follow the community model list's rules (`GSQ-RCO` for the GSQ-RCO families, `Flash-Next` for Qwen3.8, `35B-A3B` for Qwen3.6), and the model architecture in the first shard's GGUF header is checked too. Anything unrecognised or with another architecture is not installable and says it needs upstream support first. Official file names and supported families are unaffected.
- **A failed engine trial start keeps the end of the error**: only the first 300 characters of the last line were kept, so a long path could push the real error out. The last 1000 characters of the output (several lines) are kept now, cut on a character boundary.

## [0.2.31] - 2026-10-30

### 中文

- **DeepSeek-V4.1-Flash 的图像开关按 `--vision on|off` 识别**：上游 v0.2.8 起每个 DeepSeek 配置都写有 `--vision on` 或 `--vision off`，此前 Manager 只要看到 `--vision` 就当作开了图像，Arena 测速上传会把关着图像的 DeepSeek 跑分也标成「图像开」。现在 DeepSeek 只有明确写 `on` 才算开，`off` 或缺值都算关；Qwen 的不带值 `--vision` 不变。DeepSeek 留给其他应用的显存 `--reserve-mib` 也计入测速分组。
- **「启用图像支持」对 DeepSeek 只显示一个开关**：DeepSeek 引擎自带读图，不需要另选视觉引擎、模型和投影文件。此前点「启用图像」会给 DeepSeek 写 Qwen 式的 `vision` 段并追加不带值的 `--vision`，DeepSeek 引擎会把下一个参数当成它的值，或直接报「缺少参数值」。现在打开开关只写 `--vision on`，关闭写 `--vision off`，其他参数不动；Qwen 配置的对话框不变。
- **macOS 27 以下不再能启用图像输入，并直接说明原因**：上游 Metal 引擎包里的读图组件 `strata-vision` 按 macOS 27 构建（Mach-O 最低系统 27.0），更早的系统无法启动它。现在「启用图像支持」窗口会读取读图组件的最低系统要求并与本机对比；不满足时显示「图像输入需要 macOS 27+」提示（本机版本 → 需要版本），保存按钮停用，保存前的文件检查也会拒绝。只读文件头，不会启动任何程序。文字对话不受影响；换用支持本机系统的读图组件后会自动恢复。DeepSeek 的图像开关也按其引擎做同样检查：系统不满足时不能打开，已打开的仍可关闭。提示覆盖全部 10 种界面语言。
- **Mac/Linux 上图像引擎的默认路径不再带 `.exe`**：主引擎不是 `.exe` 时，默认填 `strata-vision`（与主引擎同一文件夹）；Windows 不变。
- **按 Strata 0.2.8 收紧几处判断**：
  - 加载等待上限取配置 `engine_ready_s` 与 30 分钟中较长者（DeepSeek 配置为 3600 秒），不再在大模型加载到一半时判超时。
  - AMD HIP 引擎每个批处理窗口 16 槽，并发上限与提示随之改为 16；CUDA、SYCL、Metal 仍为 8。
  - `tool_call_recovery` 只接受 true / false，与 Strata 一致，保存时即报错，不再等到启动失败。
  - Intel Arc（SYCL）运行时优先读 `engine-sycl/BUILD.json` 的引擎版本；BUILD.json 里不是版本号的值不再显示或参与比较。
  - 没有官方引擎包的平台不再误按 Windows x86_64 选包，改为提示此平台没有可安装的官方引擎包。
  - 没有合适 DeepSeek 引擎包时，提示写明 NVIDIA 需 Ampere sm_86 或更新的显卡。
- **「应用更新」里也能选下载来源**：此前 Manager 自身更新跟随的下载来源只能在「环境」页引擎区的「下载设置与测试」里改，不好找。现在「公共设置 → 应用更新」多了一个「下载来源」下拉框（官方 GitHub、gh-proxy.org、ghproxy.net、自定义），和引擎下载共用同一份设置，两边改一处即同步。自定义地址须为 HTTPS、包含 `{url}`、不含账号密码或 `#` 片段；只用 `{version}`/`{asset}` 的模板仅适用于引擎，界面会直接说明。引擎选了本地包时下拉框显示「本地包（仅引擎）」，应用更新照旧自动选来源。覆盖全部 10 种界面语言。

### English

- **DeepSeek-V4.1-Flash image input is read from `--vision on|off`**: since upstream v0.2.8 every DeepSeek config carries `--vision on` or `--vision off`. Manager counted any `--vision` as images on, so Arena uploads marked DeepSeek runs with images off as images on. For DeepSeek only an explicit `on` counts now; `off` or a missing value is off. Qwen's bare `--vision` switch is unchanged. DeepSeek's `--reserve-mib` (memory left for other apps) is now part of the benchmark group.
- **"Enable image support" shows one switch for DeepSeek**: the DeepSeek engine reads images itself, so there is no vision engine, model or projector to choose. Before, enabling images wrote a Qwen-style `vision` section and a bare `--vision` into a DeepSeek config; the engine then took the next option as its value or refused to start with a missing value. The switch now writes only `--vision on` or `--vision off` and leaves every other argument alone. The Qwen dialog is unchanged.
- **Image input can no longer be enabled below macOS 27, and the dialog says why**: the image reader `strata-vision` in the upstream Metal engine package is built for macOS 27 (Mach-O minimum 27.0) so older systems cannot start it. The Enable image support dialog now reads the reader's minimum macOS and compares it with this Mac. When it is too old the dialog shows "Image input needs macOS 27+" (this Mac → needed), save is disabled, and the pre-save file check refuses it too. Only the file header is read; nothing is started. Text chat is unaffected, and choosing a reader built for this macOS lifts the block. The DeepSeek image switch gets the same check against its engine: it cannot be turned on when the system is too old, and one already on can still be turned off. The notice covers all 10 interface languages.
- **The default image engine path on Mac/Linux no longer ends in `.exe`**: when the main engine is not an `.exe`, the default is `strata-vision` in the same folder; Windows is unchanged.
- **Tighter checks to match Strata 0.2.8**:
  - The load wait now lasts the longer of the config's `engine_ready_s` and 30 minutes (DeepSeek configs set 3600 s), so a large model is no longer timed out halfway through loading.
  - AMD HIP engines run 16 slots per batching window, so the concurrency cap and its hint now say 16; CUDA, SYCL and Metal stay at 8.
  - `tool_call_recovery` accepts only true or false, as Strata does, and saving reports the error instead of a failed start.
  - Intel Arc (SYCL) runtimes read the engine version from `engine-sycl/BUILD.json` first; a BUILD.json value that is not a version is no longer shown or compared.
  - Platforms with no official engine package no longer fall back to picking the Windows x86_64 package; they are told no official engine package installs here.
  - When no DeepSeek engine package fits, the message says NVIDIA needs an Ampere sm_86 or newer card.
- **Pick the download source from App updates too**: the source Manager's own updates follow could only be changed under Environment → engine → "Download settings and test". Settings → App updates now has a "Download source" menu (Official GitHub, gh-proxy.org, ghproxy.net, Custom) that shares the engine setting, so a change in either place shows in both. A custom address must be HTTPS, contain `{url}` and carry no credentials or `#` fragment; templates using only `{version}`/`{asset}` apply to engines only, and the menu says so. When the engine uses a local package, the menu shows "Local package (engine only)" and app updates keep choosing a source automatically. Available in all 10 interface languages.

## [0.2.30] - 2026-10-29

### 中文

- **修复 DeepSeek-V4.1-Flash 配置被一键提速、校准结果或重启候选写入 Qwen 专用参数**：体检的「显存余量」「长上下文」修复会写 `--vram-reserve-mib` / `--expert-cache` / `--kv-resident`，套用校准结果会写 `--pcie-frac` / `--spec-min-p` / `--prefill-pipe`，场景复验的重启候选会写 `--pool-workers` / `--vram-reserve-mib` / `--prefill` / `--adapt-*`。这些都是 Qwen 引擎的参数，DeepSeek 的独立引擎（strata-dsv41）不认识，遇到未知参数会停止启动。现在当前配置是 DeepSeek 时：体检只显示一行「引擎：使用独立引擎，检查和修复不适用」；一键提速、套用校准、完整场景实测都显示不可用并说明原因；写入前会检查参数，凡不在 DeepSeek 引擎参数表里的一律拒绝，后台的重启候选和应用调优也同样拦截。功能本身没有删除，Qwen 配置不受影响；DeepSeek 的运行选项仍在启动设置里调整。
- **监控浮条反复点击打开不再越变越大**：每次从托盘、任务栏或快捷键重新打开浮条时，程序都会读回窗口尺寸，但读回的是包含边框的外框尺寸（Windows 无边框窗口有一圈看不见的缩放边框/阴影），再按内容区尺寸写回。于是每点一次就多出一圈边框，150% 缩放下约宽 +22、高 +13 像素，直到最大尺寸。现在改为读回内容区尺寸，并用同一个屏幕缩放比换算；摆放位置时把边框计入，靠右下边缘的浮条也不会漂移。

### English

- **DeepSeek-V4.1-Flash configs no longer get Qwen-only flags from one-click speed-up, calibration results or restart candidates**: the health-check fixes wrote `--vram-reserve-mib` / `--expert-cache` / `--kv-resident`, applying a calibration wrote `--pcie-frac` / `--spec-min-p` / `--prefill-pipe`, and scenario restart candidates wrote `--pool-workers` / `--vram-reserve-mib` / `--prefill` / `--adapt-*`. These are Qwen engine options. DeepSeek's own engine (strata-dsv41) does not know them and stops on an unknown option. For a DeepSeek config, the health check now shows one row: the engine is separate, so the checks and fixes do not apply. One-click speed-up, applying a calibration and full scenario tests show as unavailable with the reason. Every write first checks the flags and refuses anything outside the DeepSeek engine's option table; the background restart candidates and tuning apply refuse them too. Nothing was removed and Qwen configs behave as before; DeepSeek run options stay in the startup settings.
- **Monitor strip no longer grows each time it is reopened**: reopening the strip from the tray, taskbar or hotkey read the window size back as the outer size (Windows keeps an invisible resize border/shadow around undecorated windows) and applied it as the inner size, so every click added the border, about +22×13 px at 150% scaling, up to the maximum size. Reopening now reads the inner size and converts it with a single work-area scale, and placement accounts for the border so a strip docked near the bottom-right edge no longer drifts.

## [0.2.29] - 2026-10-29

### 中文

- **按显卡型号校正 NVIDIA 速度估算：32 GB 改为区间，RTX 5090 / 3060 / 4060 Ti 用各自实测**：此前只按显存分档，同档显卡的显存带宽差别很大。改动如下：
  - 改装 RTX 4080 SUPER 32 GB 跑 IQ3_S 从「≥ 85 tok/s」改为「85–104」。依据是排行榜实测 84.9–97.9 和上游社区实测 85.3–103.9；用户本机实测中位数约 95。
  - RTX 5090（桌面版）用上游社区实测：IQ3_S 127–171、IQ3_XXS 172–181、IQ2_XS 165–179。此前显示「≥ 85」，明显低估。
  - RTX 3060 12 GB 用上游社区实测：IQ3_S 18–21、IQ3_XXS 24–27、Q2_0 37–45、IQ2_XS 38–46。此前套用 RTX 5070 的表，IQ3_S 显示 46–53，高估一倍多。
  - RTX 4060 Ti 16 GB 用上游社区实测：IQ3_S 30–35、Q2_0 48–56；IQ2_XS / IQ3_XXS 没有实测，按本卡 IQ3_S 显示「≥ 30」（见下一条）。此前显示「≥ 46」/「≥ 76」。
  - 24 GB（RTX 4090 表）和其它 12 / 16 GB 显卡（RTX 5070 表）与现有实测相符，没有改动。
- **修正大显存显卡上 Q2_0 / IQ2_XS 显示得比 IQ3 还慢**：v0.2.28 在 32 GB NVIDIA 上显示 Q2_0「≥ 76」、IQ2_XS「≥ 63」，低于 IQ3_S「85–104」和 IQ3_XXS「≥ 108」。原因不是这两个量化真的更慢：24 / 32 GB 档没有它们的实测，估算退回到 12 GB RTX 5070 的表，只当下限显示。上游 MODELS.md 写明 Q2_0 最快，所有同一台机器上的对比（RTX 5070、RTX 3060、RTX 3090、RTX 4070 Ti SUPER、RX 9070 XT）里，更小的量化都不比更大的慢。现在某一档没有这个量化的实测时，改用同档最近的更大量化实测作下限，并在说明里注明是推断。只在本机显存不低于该参考时推断。改动如下：
  - 24 / 32 GB NVIDIA：Q2_0、IQ2_XS 从「≥ 76」「≥ 63」改为「≥ 108」，依据是 RTX 4090 的 IQ3_XXS 实测。上游另有 RTX 4090 跑 IQ2_XS 的 116–154、24 GB 笔记本 RTX 5090 跑 Q2_0 的 135–138，都在这个下限之上。
  - RTX 5090（桌面版）：Q2_0 从「≥ 76」改为「≥ 165」，依据是本卡 IQ2_XS 实测。IQ2_XS 165–179 略低于 IQ3_XXS 172–181，是因为前者用的是较早的引擎 0.1.29，说明中已注明。
  - AMD 32 GB：新增 R9700 跑 IQ2_XS 的上游社区实测 88–100（引擎 0.1.38）。Q2_0 改为「≥ 88」，此前为「≥ 48」；IQ3_XXS 改为「≥ 75」，此前为「≥ 49」。
  - AMD 16 GB：新增 RX 9070 XT 跑 IQ3_S 的上游社区实测 45–46（引擎 0.1.35），此前借用 RTX 5070 的 46–53。IQ3_XXS 改为「≥ 45」，此前为 49–62。
  - 20 GB 以下、RTX 3060、12 / 16 GB NVIDIA 不变。这些档的数字都是实测，或者参考卡显存比本机大，不做推断。
- **修复更新完 Strata 后仍弹出「确认更新 Strata」、本机显示旧版本、甚至再下载一次**：更新任务替换完文件后，安装列表仍沿用更新过程中缓存的旧结果（最多 10 秒），自动更新提示据此认为本机还是旧版本（如 Release v0.2.2 · 引擎 0.1.47），又弹出更新到 v0.2.7 的确认框；此时确认会把已安装的版本重新下载安装一遍。现在更新任务结束时先清掉这份缓存；任何任务结束后，自动提示会先重新读取本机版本再判断；确认框里的「本机」跟随当前安装状态，本机已是最新时自动关闭；点「确认更新」前也会重新核对，已是最新就不再下载。选择指定版本和本地安装包仍可重装同一版本。
- **新增「官方基准」测试，按上游 `tools/strata_bench.py` 的跑法测速并与官方数字对比**：Benchmark 页新增「官方基准」页签，请求参数、预热、对话 / 4K / 16K / 32K 预填充 / 智能体各项和跳过规则都与上游脚本（提交 46c152a1）一致，指标取引擎返回的首字时间、预填充和解码速度的中位数。结果与维护者公布的同硬件、同模型、同量化数字（Strix Halo 的 Qwen IQ3_S 与 DeepSeek 2.00 bpw、RTX PRO 5000 的 NVFP4-QAD，均附来源）并排显示差异；没有对应配置时注明「官方暂无此配置数据」。原有测试不变。
- **排行榜默认按官方基准排名**：已同意上传的用户，跑完官方基准后会像上下文测速一样自动上传（附签名运行证据，只比较同模型同量化，数据保留 12 个月）。应用内排行榜和官网 /leaderboard 默认按对话解码速度排名，可切换 4K / 16K / 32K 预填充、智能体解码和机器数；维护者公布的数字以「官方」行附来源列在榜上，不参与排名。原来的 8K 解码排行改名「上下文测速」，保留为可切换视图，筛选、排序和推荐都不变；旧链接仍打开原排行。服务器尚未支持时，应用继续显示原排行，上传留在队列里稍后重试。

### English

- **NVIDIA speed estimates now check the card model: 32 GB shows a range, and the RTX 5090 / 3060 / 4060 Ti use their own measurements**: the estimate only looked at VRAM, but memory bandwidth differs a lot within one VRAM tier. Changes:
  - A modified RTX 4080 SUPER 32 GB on IQ3_S now shows "85–104" instead of "≥ 85 tok/s". This follows leaderboard runs of 84.9–97.9 and an upstream community run of 85.3–103.9; one user's own requests have a median of about 95.
  - The desktop RTX 5090 uses upstream community runs: IQ3_S 127–171, IQ3_XXS 172–181 and IQ2_XS 165–179. It previously showed "≥ 85", well below what it measures.
  - The RTX 3060 12 GB uses an upstream community run: IQ3_S 18–21, IQ3_XXS 24–27, Q2_0 37–45 and IQ2_XS 38–46. It used the RTX 5070 table before, so IQ3_S showed 46–53, more than twice the measurement.
  - The RTX 4060 Ti 16 GB uses an upstream community run: IQ3_S 30–35 and Q2_0 48–56. IQ2_XS and IQ3_XXS were not measured on it, so they show "≥ 30" from its own IQ3_S run (see the next entry). It previously showed "≥ 46" and "≥ 76".
  - 24 GB cards (RTX 4090 table) and other 12 / 16 GB cards (RTX 5070 table) match the existing measurements and are unchanged.
- **Q2_0 / IQ2_XS no longer look slower than IQ3 on big-VRAM cards**: v0.2.28 showed Q2_0 "≥ 76" and IQ2_XS "≥ 63" on a 32 GB NVIDIA card, below IQ3_S "85–104" and IQ3_XXS "≥ 108". These sizes are not actually slower. The 24 / 32 GB tiers have no run of them, so the estimate fell back to the 12 GB RTX 5070 table and showed it as a lower bound. Upstream MODELS.md lists Q2_0 as the fastest, and in every comparison on one machine (RTX 5070, RTX 3060, RTX 3090, RTX 4070 Ti SUPER, RX 9070 XT) a smaller size is not slower than a bigger one. When a tier has no run of a size, the nearest bigger size measured on that tier is now its lower bound, and the note says it is inferred. This only happens when the machine has at least the reference card's VRAM. Changes:
  - 24 / 32 GB NVIDIA: Q2_0 and IQ2_XS now show "≥ 108" instead of "≥ 76" and "≥ 63", from the RTX 4090 IQ3_XXS runs. Upstream also has an RTX 4090 at 116–154 on IQ2_XS and a 24 GB laptop RTX 5090 at 135–138 on Q2_0, both above this bound.
  - Desktop RTX 5090: Q2_0 now shows "≥ 165" instead of "≥ 76", from its own IQ2_XS run. IQ2_XS at 165–179 is slightly below IQ3_XXS at 172–181 because it was measured on the older engine 0.1.29; the note says so.
  - AMD 32 GB: adds an upstream community R9700 run on IQ2_XS at 88–100 (engine 0.1.38). Q2_0 now shows "≥ 88" (was "≥ 48") and IQ3_XXS "≥ 75" (was "≥ 49").
  - AMD 16 GB: adds an upstream community RX 9070 XT run on IQ3_S at 45–46 (engine 0.1.35), replacing the RTX 5070's 46–53. IQ3_XXS now shows "≥ 45" (was 49–62).
  - Cards under 20 GB, the RTX 3060 and 12 / 16 GB NVIDIA cards are unchanged. Their figures are measurements, or the reference card has more VRAM than the machine, so nothing is inferred.
- **Fixed the "Update Strata" confirmation reappearing after an update, with the old version as installed, and downloading the same release again**: after the update task replaced the files, the installation list still returned the result cached during the update (up to 10 seconds), so the automatic prompt saw the old version (e.g. Release v0.2.2 · engine 0.1.47) and offered v0.2.7 again; confirming it reinstalled the release already there. The update task now drops that cache when it ends; after any task the automatic prompt re-reads the installed version before deciding; the confirmation shows the folder as it is now and closes once it is current; and confirming re-checks first, so an up-to-date folder is not downloaded again. A chosen version or a local package can still reinstall the same release.
- **New "Official benchmark" test that runs upstream `tools/strata_bench.py`'s method and compares with the published numbers**: the Benchmark page gets an "Official benchmark" tab. Request settings, warm-up, the chat / 4K / 16K / 32K prefill / agent items and the skip rules follow the upstream script (commit 46c152a1), and the figures are the medians of the engine's first-token time, prefill and decode speed. Results sit next to the numbers the maintainers published for the same hardware, model and quantization (Strix Halo with Qwen IQ3_S and DeepSeek 2.00 bpw, RTX PRO 5000 with NVFP4-QAD, each with its source), with the difference; without a matching setup it says the maintainers have no numbers for it. Existing tests are unchanged.
- **The leaderboard now ranks by the official benchmark by default**: if you agreed to share results, an official run uploads after it finishes, like a context run (with signed run evidence, compared only within the same model and quantization, kept for 12 months). The in-app leaderboard and the website's /leaderboard rank by chat decode speed by default and can switch to 4K / 16K / 32K prefill, agent decode or machine count. The maintainers' published numbers appear as "Official" rows with their source and are not ranked. The old 8K decode ranking is now "Context runs", kept as a switchable view with its filters, sorting and recommendations; old links still open it. Until the server supports official runs, the app keeps showing the old ranking and keeps the upload queued for a later retry.

## [0.2.28] - 2026-10-28

### 中文

- **修正大显存 NVIDIA 显卡的速度估算，以及 64 GB 电脑上 IQ3_XXS / IQ3_S 被误标「偏紧」**：此前 NVIDIA 电脑无论显存多大，都套用 RTX 5070 12 GB 的实测表，显存更大时只显示一个下限，32 GB 显存跑 IQ3_S 时显示「≥ 46 tok/s」，实际约 85–100 tok/s。显存越大，能缓存在显卡上的专家越多，速度差距很大。现在 24 GB 显卡改用 RTX 4090 24 GB 的上游社区实测：IQ3_S 76–102、IQ3_XXS 108–128。32 GB 显卡的 IQ3_S 改用排行榜上 32 GB 版 RTX 4080 SUPER + 64 GB 内存的实测，显示「≥ 85」，作为下限，因为 RTX 5090 实测为 127–170。没有大显存实测的量化（Q2_0、IQ2_XS、Coder）照旧显示 RTX 5070 的下限；12 GB、16 GB 显卡、AMD 和 Mac 的估算不变。内存适配在 Windows / Linux 上改为与安装器（setup.py --check）一致：参考 RAM 本身已含系统余量（IQ3_S 专家约 50 GB，参考 62 GB），所以内存达到参考值即「适合」，不再额外留 20% 余量；低于参考值 8 GB 以内显示「偏紧」。Mac 和已保存配置的判断不变。显存读数仍来自 nvidia-smi 的实测值，不按显卡型号查表。
- **Strix Halo（Ryzen AI Max）上的 DeepSeek-V4.1-Flash 资源评估按统一内存计算**：此前评估只认 8GB 以上的独立显卡，Windows 上的 Radeon 8060S / 8050S / 8040S 读不到显存，所以总是提示「没有可用显卡」，内存判断也只看 Windows 能看到的那部分内存。现在按上游 Strata 0.2.7 的 `dsv41_fit.py` 统一内存估算：识别到 gfx1151 核显时，从注册表读取 BIOS 划给显卡的内存（`HardwareInformation.qwMemorySize`），与系统内存合成一个内存池，扣除 6.16GB 稠密权重和 12GB 预留后，能放下的专家常驻、其余从 SSD 读取；评估结果相应给出「可以运行」「专家部分从 SSD 读取」或「内存偏少、会很慢」，并附上内存池、常驻和流式读取的专家大小。读不到划分大小时只按 Windows 可见的内存保守估算。独立显卡电脑的评估不变。
- **修复 macOS 上接管外部 Strata 安装时无法识别「正在运行的管理进程」**：接管前会检查有没有官方的 `setup.py` 或 MCP（`strata_mcp.py`）还在该目录里运行，这个检查此前直接读 `/proc`，Mac 上没有 `/proc`，所以一律报「此平台无法核验完整管理进程清单，禁止恢复本应用管理」，导致 Mac 上无法接管。现在 Mac 通过系统进程表读取命令行、可执行文件和工作目录，判定规则与 Linux 一致：其它账号或系统进程看不到参数就跳过；一旦参数显示它在跑管理脚本却读不出可执行文件，仍然拒绝接管。Windows 和 Linux 的行为不变。
- **支持 Strata 0.2.7 新增的 Windows Ryzen AI Max（Strix Halo / Radeon 8060S，gfx1151）DeepSeek-V4.1 引擎包**：0.2.7 的签名 feed 新增 `strata-dsv41-0.1.52-windows-x86_64-hip-rdna3`，此前 Manager 只认 Windows CUDA 13、Linux CUDA 13 和 Linux HIP RX 9000 三种 DeepSeek 引擎包，会把它过滤掉，这类机器显示“没有本平台可用的 DeepSeek 引擎包”。现在它会被列出，并按显卡（gfx1151）自动选中。
- **DeepSeek 引擎升级前的试启动带上包内运行库目录**：这个 Windows HIP 包把 hipBLAS / rocBLAS 放在 `rocm/bin`（由包内 BUILD.json 的 `lib_dirs` 声明），`strata-dsv41.exe` 启动就要加载 `hipblas.dll`。和上游 0.2.7 一样，Manager 试启动新版本（`--version`）时会先把包目录和这些目录加到库搜索路径（Windows 的 `PATH`、Linux 的 `LD_LIBRARY_PATH`）最前面，并在包目录下运行；否则以后升级这个包时会误判“新的 DeepSeek 引擎无法启动”，一直停在旧版本。只接受包内已存在的相对目录。
- **修复 macOS 上服务健康状态一直显示「未知」**：健康检查要先确认正在监听健康端口的进程就是 Manager 启动的那个服务，这一步此前读取 Linux 专有的 `/proc/net/tcp`，Mac 上永远读不到，健康状态因此始终是「未知」，依赖它的恢复与预加载判断也不会生效。现在 Mac 通过系统的 libproc 接口逐个读取本账户进程的句柄表（与 `lsof` 相同的方式），找出能接收健康请求的所有监听 socket，并要求它们都由该服务进程自己持有（子进程继承的同一 socket 允许）；端口上有其它进程自己的监听 socket、或服务进程的句柄表读不到时，仍按「未知」处理，不会误判为健康。Linux 和 Windows 的行为不变。
- **Mac 上选择 DeepSeek-V4.1-Flash 时直接说明不支持，不再先要求装编译器**：Strata 在 Mac 上的安装器（`metal/setup_mac.py`）只提供 Qwen、Unsloth 和 Gyro，上游也没有 Mac 版 DeepSeek 引擎。此前从 Manager 或其它入口在 Mac 上开始安装 DeepSeek，会先进入源码编译前的编译器检查，通过后又被安装器的参数检查拒绝。现在开始安装前就读取该运行环境安装器实际支持的系列，不支持的直接报「暂不支持 Mac」，不编译、不下载。安装器读不到时不做判断；Windows 和 Linux 不受影响。
- **DeepSeek-V4.1-Flash 可选 8K 以上上下文（需 Strata 0.2.7+）**：跟随上游 0.2.7（`dsv41_context.py`），下载页的启动预设提供 8K、32K、64K、128K、256K、512K、1M，默认仍是 8K；超过 256K 标为「未测试」并提示首次回复可能要很多分钟。页面同时估算上下文缓存占用的显存和因此改从内存读取的专家数（按上游 RTX 5070 实测：1M 约 1 GB、挤出 136 个专家）。准备前 Manager 会核对：上下文须在 1024–1M 之间、不支持图像；若此前已打包过同一档，还会读取模型包 `ds4.txt` 的 `max_position_embeddings`，超过即拒绝，不启动任何任务。资源预估对这些大小不再显示「未知」，超过 256K 时附上未测试提示。Strata 0.2.5 / 0.2.6 的安装器只在 8K 下验证过，仍固定 8K；运行配置里的 DeepSeek 选项改为显示安装时选定的上下文。

### English

- **Fixed speed estimates for NVIDIA cards with a lot of VRAM, and IQ3_XXS / IQ3_S marked "tight" on a 64 GB PC**: every NVIDIA PC used the RTX 5070 12 GB table whatever its VRAM, and a bigger card only got a lower bound, so IQ3_S on 32 GB of VRAM showed "≥ 46 tok/s" against about 85–100 measured. More VRAM caches more experts on the card, and the difference is large. A 24 GB card now uses the upstream RTX 4090 24 GB community runs (IQ3_S 76–102, IQ3_XXS 108–128). IQ3_S on a 32 GB card uses the leaderboard runs of a 32 GB RTX 4080 SUPER with 64 GB RAM and shows "≥ 85" as a lower bound, because an RTX 5090 measured 127–170. Sizes without a big-card run (Q2_0, IQ2_XS, the Coder) keep the RTX 5070 lower bound. Estimates for 12 GB and 16 GB cards, AMD and Mac are unchanged. On Windows and Linux the memory fit now matches setup.py --check: the RAM guidance already includes headroom for the system (IQ3_S: about 50 GB of experts, 62 GB guidance), so reaching it is "fits" with no extra 20% margin, and up to 8 GB below it is "tight". Mac and saved-config fits are unchanged. VRAM is still read from nvidia-smi on the machine, never looked up by card model.
- **DeepSeek-V4.1-Flash resource estimates on Strix Halo (Ryzen AI Max) count unified memory**: the estimate only recognised discrete cards of 8 GB or more, and Windows reports no graphics memory for a Radeon 8060S / 8050S / 8040S, so it always said there was no usable card and judged memory by the part Windows sees. It now follows upstream Strata 0.2.7's `dsv41_fit.py` unified-memory plan: for a gfx1151 APU it reads the BIOS carve-out from the registry (`HardwareInformation.qwMemorySize`), counts it with the system RAM as one pool, keeps 6.16 GB for the dense weights and 12 GB in reserve, and keeps as many experts resident as fit, the rest read from the SSD. The result says whether the set fits, streams part of its experts from the SSD, or has too little memory and will be slow, and reports the pool, resident and streamed expert sizes. When the carve-out cannot be read only the RAM Windows sees is counted. Estimates on PCs with discrete cards are unchanged.
- **Fixed macOS not recognising a running management process before taking over an external Strata install**: before taking over, Manager checks that no official `setup.py` or MCP (`strata_mcp.py`) is still running from the folder. That check read `/proc` directly, which a Mac does not have, so it always failed with "this platform cannot verify the full list of management processes" and a Mac could not take over. A Mac now reads the command line, executable and working directory from the system process table and applies the same rules as Linux: another account's or system processes that expose no arguments are skipped, and a process whose arguments show a management script but whose executable cannot be read still blocks the takeover. Windows and Linux behave as before.
- **Supports the Windows DeepSeek-V4.1 engine package for Ryzen AI Max (Strix Halo / Radeon 8060S, gfx1151) that Strata 0.2.7 adds**: the 0.2.7 signed feed lists `strata-dsv41-0.1.52-windows-x86_64-hip-rdna3`. Manager only knew the Windows CUDA 13, Linux CUDA 13 and Linux HIP RX 9000 DeepSeek packages and filtered it out, so these PCs were told the feed had no DeepSeek engine for their platform. It is now listed and picked by the GPU target (gfx1151).
- **The DeepSeek engine's start check before an update gets the package's library folders**: this Windows HIP package keeps hipBLAS / rocBLAS in `rocm/bin` (named by `lib_dirs` in its BUILD.json), and `strata-dsv41.exe` loads `hipblas.dll` as it starts. As upstream 0.2.7 does, Manager now puts the package folder and those folders first on the library path (`PATH` on Windows, `LD_LIBRARY_PATH` on Linux) and runs the check from the package folder when it tries a new version (`--version`). Without this, a later update of the package would fail with "The new DeepSeek engine did not start" and stay on the old version. Only relative folders that exist inside the package are used.
- **Fixed service health always showing "Unknown" on macOS**: before probing, the health check confirms that the process listening on the health port is the service Manager started. That step read Linux's `/proc/net/tcp`, which does not exist on a Mac, so health stayed "Unknown" and the recovery and preload decisions built on it never applied. A Mac now reads each of this account's processes' descriptor tables through the system libproc interface (the way `lsof` does), finds every listening socket that could answer the probe, and requires all of them to be held by the service process itself (a child sharing the same inherited socket is fine). Another process with a listening socket of its own on the port, or a service process whose table cannot be read, still gives "Unknown" rather than a false "Healthy". Linux and Windows are unchanged.
- **Choosing DeepSeek-V4.1-Flash on a Mac now says it is not supported instead of asking for a compiler first**: Strata's Mac installer (`metal/setup_mac.py`) offers only Qwen, Unsloth and Gyro, and upstream ships no Mac DeepSeek engine. Starting a DeepSeek setup on a Mac (from the Manager or another entry point) used to run the compiler check for a source build and then stop at the installer's own argument check. The setup now reads which families this runtime's Mac installer offers before anything starts and refuses the others with "does not run on a Mac", with nothing compiled or downloaded. When the installer cannot be read nothing is decided; Windows and Linux are unaffected.
- **DeepSeek-V4.1-Flash can use more than 8K of context (Strata 0.2.7+)**: following upstream 0.2.7 (`dsv41_context.py`), the download page's startup preset offers 8K, 32K, 64K, 128K, 256K, 512K and 1M, still defaulting to 8K; past 256K is marked "not tested" with a note that the first reply can take many minutes. The page also estimates the graphics memory the context cache takes and how many experts are then read from RAM instead (from upstream's RTX 5070 measurement: 1M took about 1 GB and 136 experts). Before setup Manager checks that the context is 1024 to 1M and text only, and when a pack for that set already exists it reads `max_position_embeddings` from the pack's `ds4.txt` and refuses anything larger, before any task starts. The resource estimate no longer reports these sizes as unknown and adds the not-tested note past 256K. Strata 0.2.5 and 0.2.6 setup was checked at 8K only, so those stay at 8K; the DeepSeek run options now show the context chosen at install.

## [0.2.27] - 2026-10-27

### 中文

- **修复 Mac 上装完模型后显示「模型引擎文件不完整」、模型无法登记（0.2.26 回归）**：0.2.26 起 Mac 上的 Strata 安装走免编译的控制模式，运行配置里的引擎写成 `component:strata-engine`，而不是文件路径。安装完成后的校验仍把它当成路径去找文件，找不到就判定「模型引擎文件不完整」，模型文件已经下好却不会登记。现在这个校验按组件引用解析，使用 Manager 装在运行环境 `engine` 目录里的预制引擎；找不到引擎包时，错误会说明原因并提示在设置里「更新引擎」。旧版留下的半编译目录（`build-metal`）不影响判断。
- **修复 macOS 上安装后「此平台无法读取本机进程，不能安全自动启动」**：Mac 没有 `/proc`，读取本机进程清单的代码在 Mac 上总是失败，导致模型准备完成后的登记、检测和自动启动都被拦下。现在 Mac 通过系统进程表读取 Strata 服务的命令行；Windows 和 Linux 的行为不变。
- **修复升级运行环境时“检测到其它程序仍在运行此目录，未替换文件”却不说是谁**：此前停掉 Manager 自己的服务后只检查一次，只要还有任何 Strata 服务进程引用该目录就直接失败，既不等进程退出，也不告诉你是哪个进程。现在会先等待最多约 12 秒让刚停止的进程退出再判断；仍有占用时，报错会列出进程名、PID 和配置文件，并区分“本应用管理的服务”（去「服务」页停止）与“其它程序启动的”（关闭对应窗口或应用，或在任务管理器「详细信息」页按 PID 结束）。判断范围、失败后的回滚行为不变，Manager 不会擅自结束不属于它的进程。

### English

- **Fixed a Mac showing "engine files incomplete" after preparing a model, so the model was never registered (a 0.2.26 regression)**: since 0.2.26 a Mac installs Strata through the no-compile control mode, which writes the run config's engine as `component:strata-engine` instead of a file path. The check after setup still looked for that text as a file, found nothing and reported "engine files incomplete" even though the model files were downloaded. The check now resolves the component reference to the prebuilt engine Manager installed in the runtime's `engine` folder; when no engine package is found the error says why and points to "Update engine" in Settings. A leftover `build-metal` folder from an older failed source build no longer matters.
- **Fixed "this platform cannot read local processes" after setup on macOS**: a Mac has no `/proc`, so the code that lists local processes always failed there and blocked registration, detection and automatic start once the model was prepared. A Mac now reads Strata servers' command lines from the system process table; Windows and Linux behave as before.
- **Fixed the runtime upgrade refusing with "Other programs are still running from this folder" without saying which**: after stopping its own services the upgrade checked once and failed as soon as any Strata server process still referenced the folder, without waiting for it to exit or naming it. It now waits up to about 12 seconds for just-stopped processes to leave before deciding. If something still holds the folder, the error lists the process name, PID and config file and separates services this app manages (stop them on the Services page) from programs started elsewhere (close that window or app, or end the PID in Task Manager → Details). What is checked and the rollback on failure are unchanged, and the Manager never ends processes it does not own.

## [0.2.26] - 2026-10-27

### 中文

- **修复 Mac 上装 Strata 时仍要在本机编译、因缺少命令行工具而失败**：Manager 早已把预制的 Metal 引擎装进运行环境，但之前在 Mac 上仍以普通模式运行上游 `setup.py`，它会忽略预制引擎，用 metal-cpp / cmake / clang 从源码再编一遍（首次 5–15 分钟），没装 Xcode 命令行工具或工具链损坏时就报「invalid active developer path」「C compiler identification is unknown」等错误（小红书用户反馈）。现在 Mac 上安装官方模型、社区模型和导入模型都改用上游的「应用控制」模式运行 `setup.py`：只下载模型、写配置，不编译，也不需要命令行工具；配置里的引擎写作 `component:strata-engine`，Manager 在运行环境里自动指给上游服务它自己装的那份预制引擎（含升级引擎后的自动更新）。Windows 和 Linux 的安装流程不变。
- **仍需编译的路径多了预检和更清楚的失败说明**：上游的控制模式目前只覆盖 Qwen / Gyro 的 Q2_0、IQ3_XXS、IQ3_S、Gyro-S、Gyro-M；其余（如 Unsloth 的 UD 量化、DeepSeek V4.1 等）、旧版 Strata、没有预制引擎的运行环境在 Mac 上仍会编译。这类安装会先运行 `xcrun --find clang` 和 `clang --version`，不可用时直接提示 `xcode-select --install`，不再下载几十 GB 后才失败；编译失败时，诊断会附上 `build.log` 的最后 30 行，并针对 `invalid active developer path`、`xcrun`、`C compiler identification is unknown`、`missing Metal Toolchain`、metal-cpp、磁盘已满等给出对应处理建议。中途失败、留有 `build-metal/` 的运行环境重试时会继续，不会重新下载。
- **导入安装识别 Mac 控制模式的配置**：「导入 Orca」等导入流程现在能读懂 `component:strata-engine`，不会因为找不到引擎而被拦住。

### English

- **Fixed Strata installs on a Mac still compiling the engine locally and failing without the command line tools**: Manager already installs the prebuilt Metal engine into the runtime, but on a Mac it still ran the upstream `setup.py` in its normal mode, which ignores that engine and builds it again from source with metal-cpp / cmake / clang (5–15 minutes the first time). Without the Xcode command line tools, or with a broken toolchain, that failed with "invalid active developer path", "C compiler identification is unknown" and similar (reported by a Xiaohongshu user). Installing official models, community models and imported models on a Mac now runs `setup.py` in upstream's app-controlled mode: it only downloads the model and writes the configuration, compiles nothing and needs no command line tools. The configuration names the engine `component:strata-engine`, and Manager points the upstream server at the prebuilt engine it keeps in the runtime (including after engine upgrades). Installs on Windows and Linux are unchanged.
- **Paths that still compile now get a preflight and a clearer failure message**: upstream's control mode covers only Qwen / Gyro with Q2_0, IQ3_XXS, IQ3_S, Gyro-S and Gyro-M, so other models (such as Unsloth UD quants and DeepSeek V4.1), older Strata releases and runtimes without the prebuilt engine still compile on a Mac. Those installs first run `xcrun --find clang` and `clang --version` and, if they fail, tell you to run `xcode-select --install` instead of failing after tens of GB of downloads. When a build fails, the diagnostics add the last 30 lines of `build.log` plus advice for `invalid active developer path`, `xcrun`, `C compiler identification is unknown`, `missing Metal Toolchain`, metal-cpp and a full disk. A runtime left half-built with `build-metal/` resumes on retry without downloading again.
- **Imports understand the Mac's control-mode configuration**: Orca and other import flows now read `component:strata-engine` instead of being blocked for lack of an engine.

## [0.2.25] - 2026-10-26

### 中文

- **修复引擎日志文件被占用或无权限时启动失败**：旧版 Strata（如 v0.2.1.x）在 Windows 上打不开 `engine.log` 会直接报 `PermissionError: [Errno 13]` 退出。现在每次启动引擎前（导入的和受管的安装都包括），Manager 会先用追加方式试着打开日志文件并立刻关闭；打不开就改用同目录下新的 `engine-<时间>.log`，同目录也写不进时改用 Manager 自己的日志目录或系统临时目录，把新路径写进配置后照常启动，并在日志里提示「原日志文件被占用或无权限，已改写到 …」。查看日志、启动诊断和导出诊断都读实际在用的文件；每个目录只保留最近 3 个替换日志。
- **启动诊断能识别「日志文件被占用或无权限」**：引擎输出里出现针对 `.log` 文件的 `PermissionError` / `Errno 13` 时，诊断会直接给出原因和处理步骤：结束残留的 python / strata 进程、删除日志文件或取消只读、检查文件夹权限、临时退出 360 / 火绒等安全软件或加入白名单；Strata 版本较旧时建议升级。自动恢复遇到这类错误不再盲目重试 3 次：先换一个新日志文件重试一次，仍失败就停下并提示。

### English

- **Fixed engine start failing when its log file is in use or not writable**: Older Strata releases (such as v0.2.1.x) exit with `PermissionError: [Errno 13]` on Windows when they cannot open `engine.log`. Before every engine start (imported and managed installs alike), Manager now opens the log file for appending and closes it right away. If that fails it switches to a new `engine-<time>.log` in the same folder, or to Manager's own log folder or the system temp folder when that folder is not writable either, writes the new path into the configuration, starts as usual and notes "The original log file is in use or not writable; logging to … instead" in the log. Viewing logs, startup diagnostics and diagnostic exports all read the file actually in use, and only the 3 newest replacement logs are kept per folder.
- **Startup diagnostics recognize "Log file in use or not writable"**: When the engine reports `PermissionError` / `Errno 13` for a `.log` file, the diagnostic names the cause with the steps to fix it: end leftover python / strata processes, delete the log file or clear Read-only, check the folder permissions, and temporarily quit or allow security software such as 360 or Huorong; it also suggests upgrading an old Strata. Automatic recovery no longer retries such failures three times blindly: it retries once with a new log file and then stops with a notice.

## [0.2.24] - 2026-10-26

### 中文

- **Strata 升级默认改为快速校验，升级后不用再等模型重新加载**：更新、切换已安装版本和自动更新现在只检查新版服务能否正常响应（健康检查），不再先加载模型、发送短请求，检查不通过照常自动恢复原版本。更新前已加载的模型会在切换完成后在后台重新加载，不会拖住更新，只加载一次（之前更新前没加载模型时也会先加载、验收后再卸载，白白多加载一次）；后台加载失败只在日志里提示，不会回滚，可以手动加载，或在「已安装版本」切回原版本。需要更稳妥时，可在「下载设置与测试」里打开「升级后加载模型完整验收」（默认关闭），升级会和以前一样先加载模型并发送短请求，任一失败都会回滚。
- **监控的显示快捷键改为自定义，默认不设置**：「桌面监控 → 监控浮条」里点「录制」后按下想要的组合键即可，可随时更改或清除，保存后立即生效。组合键需包含 `Ctrl`、`Alt` 或 `Win`（`F13`–`F24` 可单独使用）；微信 / QQ 截图（`Alt+A`、`Ctrl+Alt+A`）、`Alt+F4`、输入法切换等常用快捷键会直接提示换一个；被其他程序占用时显示注册失败原因。新安装和升级用户都不再有默认快捷键：以前默认的 `Ctrl+Alt+M` 不再自动注册，之前手动选过的组合会保留。
- **「监控浮条」设置更紧凑**：快捷键并入浮条设置；布局、文字行数和字号排成一行；每个指标的勾选、配色和排序收进一行；显示选项改为三列，整页高度明显减少。
- **修复「桌面监控」页滚动后顶部标题栏和页签消失**：从托盘或浮条菜单打开「设置 / 任务栏颜色」跳转时，整个窗口会被带着滚动，标题栏被推出屏幕；现在只有内容区滚动，标题栏和页签始终可见。
- **修复监控浮条自己弹出来**：任务栏监控在开机恢复、资源管理器重启、显示器变化或睡眠唤醒后启动失败、首帧超时、辅助进程崩溃或断开时，以前会自动改为打开桌面浮条，关掉后下次又会出现。现在这些情况只停止任务栏监控并显示原因，不再打开浮条；浮条只在你点「打开监控浮条」、在任务栏监控菜单里选「切换到桌面浮条」或按自己设置的快捷键时出现，关掉后保持关闭。非 Windows 系统请求任务栏监控时直接提示不支持，也不会改开浮条。

### English

- **Strata upgrades now use a quick check by default, so you no longer wait for the model to load again**: updates, switching installed versions and automatic updates now only check that the new service responds (a health check) instead of loading the model and sending a short request first. A failed check still restores the previous version automatically. A model that was loaded before the upgrade reloads in the background after the switch, without holding up the update, and it loads only once. Before, a model that was not loaded was loaded for the check and then unloaded, which wasted a load. If the background load fails, the log shows a warning and nothing rolls back: load the model by hand, or switch back under "Installed versions". For extra safety, turn on "Full model acceptance after upgrades" in "Download settings and test" (off by default): upgrades then load the model and send a short request before switching, as before, and roll back if either fails.
- **The monitor show/hide shortcut is now user-defined, and off by default**: In Desktop monitor → Monitor strip, click Record and press the combination you want. You can change or clear it at any time, and it takes effect immediately. A combination must include `Ctrl`, `Alt` or `Win` (`F13`–`F24` can be used alone). Common shortcuts such as WeChat / QQ screenshots (`Alt+A`, `Ctrl+Alt+A`), `Alt+F4` and input-method switching are rejected with a hint, and a combination taken by another app shows why it could not be registered. New and upgraded installs have no default shortcut: the old default `Ctrl+Alt+M` is no longer registered automatically, while a combination you picked yourself is kept.
- **More compact Monitor strip settings**: The shortcut now lives in the strip settings, layout, text rows and font size share one row, each metric's checkbox, color and order fit on one line, and display options use three columns, so the page is much shorter.
- **Fixed the title bar and tabs disappearing on Desktop monitor after scrolling**: Opening Settings / Taskbar colors from the tray or strip menu could scroll the whole window and push the title bar off screen. Now only the content area scrolls, and the title bar and tabs stay visible.
- **Fixed the monitor strip appearing on its own**: When the taskbar monitor failed to start, missed its first frame, or its helper crashed or disconnected (for example when it was restored at sign-in, after an Explorer restart, a display change or sleep/wake), the app used to open the desktop strip instead, and it came back after you closed it. These failures now only stop the taskbar monitor and show the reason. The strip appears only when you click Open floating monitor, choose Switch to desktop strip in the taskbar monitor menu, or press your own shortcut, and it stays closed once you close it. On non-Windows systems a taskbar monitor request now reports that it is not supported instead of opening the strip.

## [0.2.23] - 2026-10-26

### 中文

- **「API 使用统计」优先展示关键指标，并新增 GPU 耗电量统计**：页面顶部新增关键指标行，显示缓存命中率、专家缓存、预计节省时间、首字延迟（TTFT）和实时 GPU 功耗。新增「本时段耗电」：按引擎已有的逐秒 GPU 功耗读数累计（不额外轮询），显示 Wh、每千 Token 耗电和覆盖率（这段时间有多少有功耗读数）；趋势新增「耗电」页签，没有读数的时段断开显示，不当成 0；请求明细和导出的 CSV 新增「耗电（估算）」，并发请求按时间分摊。数据保留 90 天。支持 NVIDIA、Linux AMD 和 Windows AMD，macOS 暂不支持。
- **新增 DeepSeek-V4.1-Flash 模型（需要 Strata 0.2.5 及以上）**：「下载模型」里可以选择 1.75 / 2.00 / 2.25 bpw 三个版本，下载约 239 / 257 / 274 GB。按上游 `dsv41_fit` 的规则标出「推荐」：内存低于 40 GiB，或磁盘只够放 1.75 bpw 时推荐 1.75，否则推荐 2.00；2.25 质量最好但只能手动选择。选择后会显示磁盘空间（含 6 GB 余量，1 GB = 10⁹ 字节）和内存（GiB）是否够放下全部专家，模型列表卡片与详情用同一套「适合 / 偏紧 / 超出」判断，并提醒需要 8 GB 以上的 NVIDIA 或 AMD 显卡。这个模型固定 8K 上下文、不支持图片，准备时会一并安装 DeepSeek 专用引擎；Strata 版本低于 0.2.5 或在 Mac 上时不显示。
- **DeepSeek-V4.1-Flash 的运行设置**：「配置」页提供「速度」（默认 / 快速 / 完整质量，对应 `--experts 5/6`，引擎 0.1.50 起可用，保持默认时不写参数）和「加载方式」（默认 / 自动 / 尽量复制进内存 / 始终从模型文件读取，对应引擎默认或 `--mmap-experts auto/off/on`，总是带值写入）。DeepSeek 配置不显示也不写入 Qwen 引擎的启动参数（例如开关式的 `--mmap-experts`），重复或缺值的参数会在保存前提示。这个模型不支持一键调优和校准，性能测试会把速度档记入测试条件。
- **监控不再把核显算进 GPU 合计**：带独显的电脑（例如 RTX 5070 笔记本 + Radeon 核显、7900 XTX + Ryzen 核显、独显 + Intel UHD/Iris）上，悬浮监控、任务栏监控和概览「全部」的显存、功耗、利用率合计、显卡数量和显卡名称现在只统计独显，规则与官方 Strata 0.2.6 的默认显卡集合一致；核显仍在概览的逐卡列表里显示，并标注「核显 · 不计入合计」。只有核显（APU）或统一内存的电脑照常显示。NVIDIA 独显已存在但引擎尚未上报时，也不会再把 AMD 核显并入合计；没有 nvidia-smi 时的 Windows 显卡列表同样会去掉独显旁边的核显。
- **GPU 角色推荐与官方 0.2.6 对齐**：8GB 及以下的卡只有在同时有更大的卡时才默认设为关闭（不足 4GB 的卡仍默认关闭）；显卡角色编辑器能识别更多核显（Radeon 760M/780M/890M、8060S、Intel Arc 核显等）。
- **修复 Pascal 显卡（GTX 10 系列，sm_61）旁边有 Ryzen 核显时运行环境选错**：现在会选择 CUDA 12 版本，不会因为核显误选 AMD 版本。
- **启动参数新增「预测（投机解码）：自动 / MTP / 关」**：引擎 0.1.48 及以上写入配置的 `drafting`（自动、MTP、关）；0.1.46–0.1.47 只能关闭，选「关」写入 `"mtp": false`，选「自动」或「MTP」不写任何字段；低于 0.1.46 的引擎不支持切换，选项锁定并说明原因。识别不到引擎版本时，「关」会同时写 `drafting` 与 `mtp`。配置里的 `mtp` 如果是草稿模型路径，不会被覆盖。DFlash2 只在引擎报告支持时才显示。
- **调参可以比较「MTP 开 / 关」**：手动重启候选里新增「比较预测（MTP 开 / 关）」，候选会切换 MTP 并在重启后按引擎公布的 drafting / mtp 或命令行里的 `--mtp` 核对，未生效则恢复原配置。没有 MTP 草稿层（`--mtp`）的配置会在重启前直接拒绝该候选。
- **基准对比能识别「只差 MTP」**：基准身份新增 drafting（请求值 / MTP 开关 / 实际生效值）、去掉草稿参数后的启动哈希和 GPU 角色；两份报告只在预测方式上不同时，对比面板标为「预测（投机解码）」差异，仍可直接比较。旧报告不受影响。
- **Benchmark Arena 上传可附带赛道与关键参数（可选）**：新增 `extensions`（赛道 默认 / 自定义、drafting / MTP、GPU 角色、专家放置方式），全部是枚举值，不含任何路径或文本；只有服务器 `/v1/health` 声明支持时才会发送，旧服务器照常接收不带该字段的上传。

### English

- **API usage now leads with the key numbers and tracks GPU energy**: a highlights row at the top shows the cache hit rate, expert cache, estimated time saved, time to first token (TTFT) and live GPU power. A new "Energy this period" card adds up the engine's existing per-second GPU power readings (no extra polling) and shows Wh, Wh per 1K tokens and coverage (how much of the period has power readings). Trends gain an "Energy" tab where periods without readings are left as gaps instead of zero, and the request details and CSV export gain "Energy (estimated)", with concurrent requests sharing the time they overlap. Data is kept for 90 days. Supported on NVIDIA, Linux AMD and Windows AMD; not yet on macOS.
- **Added DeepSeek-V4.1-Flash (needs Strata 0.2.5 or later)**: "Download model" offers the 1.75 / 2.00 / 2.25 bpw sets, about 239 / 257 / 274 GB. "Recommended" follows upstream `dsv41_fit`: 1.75 when RAM is below 40 GiB or the disk only fits 1.75, otherwise 2.00; 2.25 has the best quality but is manual only. The selection shows the disk space needed (including 6 GB of headroom, 1 GB = 10⁹ bytes), whether RAM (GiB) holds every expert (the catalog card and the details share one fits / tight / over judgment), and that an NVIDIA or AMD card with 8 GB or more is needed. The model runs at a fixed 8K context without images, and preparing it also installs the DeepSeek engine. It is hidden for Strata older than 0.2.5 and on a Mac.
- **Run settings for DeepSeek-V4.1-Flash**: the Configuration page offers Speed (Default / Fast / Full quality, `--experts 5/6`, from engine 0.1.50; Default writes no flag) and Load mode (Default / Auto / Copy into RAM where possible / Always read from the model files: the engine default or `--mmap-experts auto/off/on`, always written with a value). DeepSeek configs neither show nor write Qwen engine options (such as the switch-style `--mmap-experts`), and duplicate or valueless options are flagged before saving. Tuning and calibration are not available for this model, and benchmarks record the speed setting as part of the test conditions.
- **Monitoring no longer counts integrated GPUs in the GPU totals**: on computers with a discrete card (for example an RTX 5070 laptop with Radeon graphics, a 7900 XTX with Ryzen graphics, or a discrete card with Intel UHD/Iris), the floating monitor, taskbar monitor and Overview "All" now total memory, power and utilization, and report the card count and name, from the discrete card only, matching the default GPU set of official Strata 0.2.6. The integrated GPU still appears in the Overview per-card list, marked "Integrated · not in totals". Computers with only an integrated GPU (APUs) or unified memory are shown as before. An AMD integrated GPU is no longer merged in when an NVIDIA card is present but the engine has not reported yet, and the Windows adapter list used without nvidia-smi also drops an integrated GPU beside a discrete card.
- **GPU role suggestions match official 0.2.6**: a card of 8 GB or less is only set to Off by default when a bigger card is present (cards under 4 GB are still Off by default), and the GPU roles editor recognizes more integrated GPUs (Radeon 760M/780M/890M, 8060S, Intel Arc integrated graphics and more).
- **Fixed the wrong runtime being picked for Pascal cards (GTX 10 series, sm_61) beside a Ryzen integrated GPU**: the CUDA 12 build is now chosen instead of the AMD build.
- **New startup option "Drafting (speculative decoding): Auto / MTP / Off"**: engines 0.1.48 and later get `drafting` (auto, mtp, off) in the configuration; on 0.1.46–0.1.47 drafting can only be turned off, so Off writes `"mtp": false` and Auto or MTP write nothing; engines older than 0.1.46 cannot switch it, so the option is locked with an explanation. When the engine version is unknown, Off writes both `drafting` and `mtp`. An `mtp` value that is a draft-model path is never overwritten. DFlash2 is shown only when the engine reports it.
- **Tuning can compare MTP on / off**: manual restart candidates gain "Compare drafting (MTP on / off)". The candidate switches MTP and, after the restart, is checked against the engine's published drafting / mtp or the `--mtp` flag on its command line; if it did not take effect the original configuration is restored. A configuration without an MTP draft layer (`--mtp`) refuses this candidate before any restart.
- **Benchmark comparison recognizes "only MTP differs"**: the benchmark identity now records drafting (requested / MTP switch / effective), a startup hash without the drafting flags, and GPU roles. When two reports differ only in drafting, the comparison panel labels it "Drafting (speculative decoding)" and still allows the comparison. Older reports are unaffected.
- **Benchmark Arena uploads can carry a track and key parameters (optional)**: a new `extensions` block (track default / custom, drafting / MTP, GPU roles, expert placement) made of enum values only, never paths or text. It is sent only when the server's `/v1/health` advertises support; older servers keep receiving uploads without it.

## [0.2.22] - 2026-10-25

### 中文

- **修复「更新到新版本」「切换到此版本」报「候选存在尚未结束的观察器请求记录，不能自动维护」，用户不用再手动删文件或重试**：引擎被强制结束（任务管理器结束进程、断电、崩溃）时，使用情况记录里会遗留「进行中的请求」，服务停止后没有人清理，于是每次更新和切换都被拒绝。现在确认服务已停止后，会自动清理超过 2 分钟的残留记录（只清理该服务的记录，不动使用统计与历史），任务日志里写明清理了多少条；如果残留记录还不到 2 分钟，更新或切换会自动等待它过期（最多约 2.5 分钟，期间任务状态显示「正在自动等待，无需操作」，可随时取消），不占用其它操作。等待期间服务被重新启动会安全中止；等满仍有新记录才会失败，并用大白话提示关闭其它正在使用 Strata 的程序。

### English

- **Fixed "Update to the new version" and "Switch to this version" failing with "the candidate has unfinished observer request records and cannot be maintained automatically"; users no longer need to delete files or retry by hand**: when the engine is killed (End task, power loss, crash), the usage journal keeps "in-flight request" rows that nothing clears once the service is stopped, so every update and switch was refused. Once the service is confirmed stopped, leftover rows older than 2 minutes are now cleared automatically (only that service's rows; usage statistics and history are untouched) and the task log says how many were cleared. If the leftovers are still younger than 2 minutes, the update or switch now waits for them to expire on its own (up to about 2.5 minutes; the task status says it is waiting automatically and nothing needs to be done, it can be cancelled at any time, and it does not block other operations). If the service is started during the wait the task aborts safely; only if new rows keep appearing after the full wait does it fail, with a plain-language message asking to close other programs that use Strata.

## [0.2.21] - 2026-10-25

### 中文

- **修复手动删除模型文件后，配置无法移除、点击重试一直校验**：删除配置现在会同时归档 Strata 目录里的原始 JSON 和应用内的私有副本，并移除对应登记，扫描后不会再出现；配置文件或部分模型分片已被手动删除时，也可以直接移除登记，不再卡在「文件不存在」。
- **修复「更新到新版本」「切换到此版本」报错 `failed to persist temporary file（os error 183）`**：同一个运行环境下如果有两份保存的配置同名（官方应用 0.2 都叫 `strata-<量化>.json`），切换时会把它们的迁移副本写进同一个文件夹，第二份撞上第一份、报「文件已存在」，整个切换回滚。现在每份配置的迁移副本放在各自的文件夹里，遇到上次尝试遗留的同名文件会原子替换，报错也会写明是哪个文件。
- **模型分片校验失败时，任务卡片新增「删除坏分片并重试」**：在「使用已有模型」里选的文件夹按你自己的文件处理，Strata 不会自动删除，分片一旦损坏，直接重试会一直校验失败。现在这类失败的任务卡片会出现「删除坏分片并重试」按钮，点开会先显示将要删除的完整文件路径；确认后只删除这个分片和它同名的 `.done`、`.part` 临时文件，然后重新开始准备。只能删除该任务所用模型文件夹里、日志里点名的那个分片，不会删除其他文件。
- **修复 Windows 中文系统上下载报错出现乱码**：Windows 上 Python 会按系统代码页（中文系统是 GBK）输出本地化的系统错误，比如 `[WinError 10060]` 后面那句「由于连接方在一段时间后没有正确答复……」，之前按 UTF-8 解码，显示成一串问号和乱码。现在先按 UTF-8 读，不是合法 UTF-8 时再按系统代码页解码，任务消息和日志里都能正常显示。
- **无法连接 Hugging Face 时，新增「改用国内源 ModelScope 重试」**：国内网络访问不了 huggingface.co（`cannot reach huggingface.co`、`WinError 10060`）时，首次使用向导的下载页和任务卡片会出现这个按钮，一键用 ModelScope 重新下载，已完成的文件会保留。只对这一次重试生效，不会改动你保存的默认下载来源。

### English

- **Fixed a configuration that could not be removed after its model files were deleted by hand, with Retry stuck on verifying**: Delete configuration now archives both the original JSON in the Strata folder and the app's private copy and removes the matching registration, so a scan does not list it again. A configuration file or some model shards that were already deleted by hand no longer block removing the registration.
- **Fixed "Update to the new version" and "Switch to this version" failing with `failed to persist temporary file (os error 183)`**: when a runtime had two saved configurations with the same file name (the official app 0.2 names them `strata-<quant>.json`), their migrated copies were written into one folder and the second collided with the first ("file already exists"), rolling the whole switch back. Each configuration's migrated copy now has its own folder, a leftover from an earlier attempt is replaced atomically, and the error names the file.
- **A "Delete bad shard and retry" button on the task card when a model shard fails its check**: a folder chosen under "Use existing model" is treated as your own files and Strata never deletes from it, so once a shard is damaged, retrying fails the same way every time. A task that failed this way now shows a "Delete bad shard and retry" button; it first shows the full path of the file to be deleted, and after you confirm it deletes only that shard and its matching `.done` and `.part` leftovers, then starts the preparation again. Only the shard named in that task's log, inside the task's own model folder, can be deleted; no other file is touched.
- **Fixed garbled text in download errors on Chinese Windows**: on Windows, Python prints localized system errors in the system code page (GBK on Chinese systems), such as the sentence after `[WinError 10060]`, and the app decoded it as UTF-8, which showed a string of replacement characters. The app now reads UTF-8 first and falls back to the system code page when the text is not valid UTF-8, so task messages and logs read correctly.
- **A "Retry from ModelScope" button when Hugging Face cannot be reached**: when the network cannot reach huggingface.co (`cannot reach huggingface.co`, `WinError 10060`), the first-run guide's download page and the task card show this button, which restarts the download from ModelScope in one click and keeps the files already completed. It applies to that one retry only and does not change your saved default download source.

## [0.2.20] - 2026-10-24

### 中文

- **支持 Strata 官方应用 0.2 版生成的引擎组件配置（`component:strata-engine`），不再误报「引擎文件不存在」**：官方应用 0.2 起，配置里的引擎不再写文件路径，而是写成 `"exe": "component:strata-engine"`，表示使用应用安装在 `%LOCALAPPDATA%\Strata\components` 里的引擎组件。之前启动器把这串字符当成文件路径去找，于是报「引擎文件不存在」。现在按上游规则到组件目录里找对应版本的引擎（回滚时固定的版本优先），启动前检查、配置扫描和调参后重启都能正确识别。
- **修复 Win+Shift+S 截图时任务栏监控变成桌面浮条**：系统截图（Win+Shift+S、PrintScreen 截图）打开后会盖住整个屏幕。任务栏监控在这段时间里重新检查位置时，会把截图遮罩误当成挡住任务栏的窗口，或者读到截图期间暂时变化的任务栏，于是判定挂载失败，退回并弹出桌面浮条。现在检测到前台是截图遮罩时，任务栏监控保持原样，暂停检查，截图结束约 1.5 秒后再重新测量；挂载时撞上截图遮罩也只会稍后重试，不再退回浮条。截图遮罩按进程名加窗口特征识别（置顶或铺满屏幕），不看窗口标题：Windows 自带的 `ScreenClippingHost.exe`（Win10）、`SnippingTool.exe`（Win11 截图工具）、`ScreenSketch.exe`（截图和草图），以及置顶且铺满屏幕的微信、QQ、TIM、Snipaste、PixPin、ShareX 截图遮罩。普通的截图工具窗口、聊天窗口和游戏、视频等真正的全屏程序不受影响。
- **修复模型分片校验失败后重试一直失败**：Strata 自己下载到模型目录的分片，之前在重新准备时会被当成「你自己的文件」交给上游安装器（`--gguf-dir`），上游对这种文件校验不通过时既不删除也不修复，所以分片损坏（大小对、内容不对）后每次重试都报「文件校验未通过 … does not match the published file」。现在 Strata 自己的模型目录按正常下载处理：校验不通过时只重新下载损坏的部分或这个分片，重试即可恢复。
- **自选模型文件夹校验失败时提示先删文件再重试**：在「使用已有模型」里选的文件夹仍按你自己的文件处理，Strata 不会删除里面的文件。这种情况下之前提示「重试会重新下载该文件」并不对，现在会说明这个分片和官方发布的文件不一致，请先删除它（和同名的 `.done` 文件）再重试，会重新下载。
- **修复任务卡片报错时标题和说明被挤成一列**：模型准备失败、红色报错较长时，任务卡片左边的标题和说明会被挤成每行一个字。现在报错和按钮放到说明下方，和文字左对齐，窄窗口下占满整行。

### English

- **Supports engine component configs written by the official Strata app 0.2 (`component:strata-engine`); no more false "engine file not found"**: since the official app 0.2, configs no longer give the engine as a file path but as `"exe": "component:strata-engine"`, meaning the engine component the app installed under `%LOCALAPPDATA%\Strata\components`. The launcher used to treat that string as a file path and reported the engine file as missing. It now finds the matching engine in the components folder following upstream's rules (a version pinned for rollback wins), in the pre-launch check, config scanning and restarts after tuning.
- **Fixed Win+Shift+S turning the taskbar monitor into the desktop strip**: the built-in screenshot overlay (Win+Shift+S, PrintScreen snipping) covers the whole screen. If the taskbar monitor re-checked its position meanwhile, it mistook the overlay for a window covering the taskbar, or read the taskbar while it was briefly changed under the overlay, treated the attachment as failed and fell back to the desktop strip. Now, while a screenshot overlay is in front, the taskbar monitor stays as it is and pauses its checks, measuring again about 1.5 seconds after the snip ends; an attachment that runs into the overlay is retried later instead of falling back. Overlays are recognised by process name plus window traits (topmost or covering the monitor), never by title: Windows' own `ScreenClippingHost.exe` (Windows 10), `SnippingTool.exe` (Windows 11 Snipping Tool) and `ScreenSketch.exe` (Snip & Sketch), plus topmost fullscreen overlays from WeChat, QQ, TIM, Snipaste, PixPin and ShareX. Normal Snipping Tool and chat windows, and real fullscreen programs such as games and video players, are not affected.
- **Fixed retries failing forever after a model shard fails its checksum**: shards Strata downloaded into its own models folder were handed to the upstream installer as your own files (`--gguf-dir`) when preparing again. Upstream never deletes or repairs such a file when it fails its check, so a damaged shard (right size, wrong content) failed every retry with "does not match the published file". Strata's own models folder is now treated as a normal download: a shard that fails its check has its damaged parts, or the whole shard, downloaded again, so retrying recovers.
- **Checksum failures in a folder you chose now say to delete the file first**: a folder picked in 「使用已有模型」 is still treated as your own files, and Strata never deletes them. The old advice "retrying downloads the file again" was wrong there; the message now says the shard differs from the published file and asks you to delete it (and its `.done` file) before retrying, which downloads it again.
- **Fixed task cards squeezing the title and description into one column on errors**: when model preparation failed with a long red error, the task card's title and description were squeezed to one character per line. The error and buttons now sit below the description, aligned with the text, and take the full width in narrow windows.

## [0.2.18] - 2026-10-23

### 中文

- **修复 Python 依赖变化的版本无法更新**：从 v0.2.2 更新到 v0.2.3 时（v0.2.3 升级了 certifi 并新增 truststore），之前会直接报错「此Release改变了Python依赖……请先准备新的独立运行环境后再迁移」，然后停住。现在会自动在 Manager 的运行环境位置（或你在存储位置里选的引擎目录）准备一个新的独立运行环境：私有 Python、固定版本依赖、引擎包签名和 SHA256 校验、引擎试启动，全部通过后迁移配置和共享设置，等正在执行的请求结束再切换，并做健康检查。切换失败会自动恢复原运行环境。准备期间当前服务继续运行。原目录（包括你自己安装的目录）里的文件不会被修改，旧版本会保留下来用于回退。任务卡片按「第 1/3 步」「第 2/3 步」「第 3/3 步」显示进度。
- **版本号分开显示 Release 和引擎**：从 0.2 起，Strata 的 Release（例如 v0.2.3）和它带的引擎版本（0.1.48）是两个号。之前 Strata 页面把本机的引擎版本 0.1.47 放在最新 Release 0.2.3 旁边，看起来像差了很多版，比较新旧时也拿引擎号去比 Release 号。现在统一显示为「本机 Release v0.2.2 · 引擎 0.1.47」「最新 Release v0.2.3 · 引擎 0.1.48」，只拿 Release 和 Release、引擎和引擎比较；「安装指定版本」列表、更新确认、新手引导、本机服务和诊断信息也用同样的写法。以前固定版本时如果记下的是引擎号（例如 0.1.47），现在按对应的 Release 理解。
- **已安装版本：查看、删除、一键清理和切换**：Strata 页面新增常驻的「已安装版本」列表，按当前使用、新到旧排列，每项显示 Release 和引擎版本、目录、占用空间、安装和上次使用时间，并标出「当前使用」「可回退」「被 N 个配置引用」「自行安装」等。每项可以「删除」或「切换到此版本」。「一键清理」先列出要删除的版本和下载残留、失败的安装，以及共可释放多少空间，确认后才删除，只保留当前版本和一个可回退版本。当前使用或正在运行的版本、你自己安装的目录、模型和共享数据永远不会被删；被配置引用的版本只有在你确认一起删除这些配置后才会删除。「切换到此版本」直接使用本机已有的副本，不用重新下载，失败会自动恢复当前版本，切走的版本保留下来，随时可以切回。「安装指定版本」列表里本机已安装的版本标为「已安装·无需下载」，选中后同样直接切换。新增设置「更新成功后自动清理旧版本」，默认开启：更新或切换成功后自动删除更早的版本，只保留当前版本和上一个版本。
- **运行配置新增「无审查模式」开关**：放在「常用并发与启动参数」下方，默认关闭。主界面只有一个开关、一句说明（减少模型拒答，使用模型包自带的官方向量，保存并重启模型后生效）和状态标签（「已就绪」，或「需引擎 0.1.44+」「Mac 版暂不支持」「未找到向量」等简短原因）；开启后多一行提示「模型会回答更多原本拒绝的问题，请自行把关内容。」。技术上它按上游 setup 的写法加载 Strata 随附的控制向量（`data/experimental-speed-projection/…gguf`，强度 1.0、第 4–44 层、`--cvec-mode project`、`--cvec-dir per-layer`），关闭时删掉这些参数。路径按配置 `cwd` 推出，并读取 GGUF 文件头确认它是控制向量；文件缺失、格式不对、引擎 `--help` 没有该参数（需要 Strata 引擎 0.1.44 及以上）或在 Mac 上时，开关不可用并写明原因。所有技术项放在「高级设置」对话框里（技术名称「控制向量（Control Vector）」）：路径（可复制）、改用其他 GGUF 文件 / 恢复随附向量、强度滑块、逐层条形图（可拖动两端或输入起止层）、模式和方向、恢复上游预设、上游对随附向量的说明（拒答方向投影，会减少拒答、移除一项安全行为，不是提速选项，只适用于原版 Qwen3.8-Flash-Next），以及按请求关闭的字段 `"experimental_speed_projection": false`；改过预设或换了文件时，按钮旁显示「已自定义」。不下载任何向量。接入 API 的「代码调用」里也写明了这个字段。
- **修复「使用已有模型」把完整的 Unsloth 模型判为不完整**：Unsloth 用 gguf-split 切分的模型，第 1 个分片只放元数据，大约 10 MB（例如 UD-Q6_K_XL 的 00001 是 10,946,624 字节，和上游 setup.py 记录的官方大小一致）。之前按「小于 64 MB 就是没下完」判断，结果把下载完整的模型标成「文件过小 · 不可用」。现在和上游安装器一样，读取每个分片的 GGUF 文件头，按里面的张量目录算出这个文件应有的长度，只有实际比它短（或者文件头本身被截断）时才算不完整，提示会写明实际多少字节、应有多少字节、缺多少。分片头里记录的序号或总数和文件名对不上时会单独提示；同目录有 `.part`、`.incomplete` 或 Hugging Face `--local-dir` 的未完成下载时也会点名。
- **选择 Hugging Face 仓库目录也能找到模型**：整个仓库下载下来时每个量化在单独的子目录里（如 `UD-Q4_K_XL/`），Hugging Face 缓存目录（`models--组织--名称`）里还多了 `snapshots/<版本>/`。以前选这些目录会提示「没有找到 GGUF 模型文件」。现在会往下找三层（跳过 `.cache` 和 `blobs`）：只有一个量化目录时直接使用，缓存里有多个版本时用 `refs/main` 指向的那个，符号链接照常读取；有多个量化目录时会列出来请你选。
- **任务栏监控可选单行或两行**：任务栏监控新增「文字行数」（自动／单行／两行）。单行时去掉小标题并限制字号，较矮的任务栏上也能并排放下多项指标；自动会按任务栏高度选择。
- **显示／隐藏监控的全局快捷键**：默认 `Ctrl+Alt+M`，也可以改成 `Ctrl+Alt+K`、`Ctrl+Shift+M` 或关闭。按下后显示或隐藏当前使用的监控（开了任务栏监控就是任务栏监控，否则是桌面浮条），不改保存的设置。没有用 `Alt+A`，因为它是微信截图键（`Ctrl+Alt+A` 是 QQ 截图键），会互相抢占。
- **任务失败时说清楚原因**：任务卡片以前只显示「命令退出码 Some(1)」。现在会读取任务日志最后几行有用的内容（上游的 `[X]` 错误行和提示），显示中文标题、原因和建议，退出码也改为普通数字。
- **Strata 引擎更新优先走国内镜像**：检查更新时的版本信息、标签、版本列表和引擎安装包默认先从镜像（`gh-proxy.org`）读取，失败时自动改用 GitHub；在下载来源里明确选择官方 GitHub 时仍直连 GitHub。无论从哪里下载，都按签名清单、SHA256 和文件大小校验，旧版本的摘要只信任 GitHub 上读到的。检查更新失败时，更新面板不再同时显示「已是最新版本」。
- **Windows 新安装默认开启任务栏监控**：第一次安装并选好语言后，任务栏通知区左侧会直接显示圆环和生成／预填充速度等读数，不用再去设置里找。可以在「桌面监控」设置里关闭，或右键选「切换为桌面浮条」改用浮条。已经保存过设置的升级用户保持原来的选择，macOS 和 Linux 不变。
- **修复 Windows 上因无法打开某个 Python 进程而拒绝自动启动**：只要电脑上有一个 `python.exe` / `pythonw.exe` 属于其他账户（例如以 LocalSystem 运行的服务启动的 Python），Manager 打开它时会被系统拒绝访问，之前整个检测就此中止，提示「无法打开 Python 进程核验身份，请检查进程权限；未自动启动」，自己的 Strata 服务也不会启动。现在拒绝访问的进程会被跳过，检测继续核验其余 Python，能正常找到并启动或接管 Strata 服务。其他读取失败仍会停止自动操作；被跳过的进程如果之后变得可以打开，会重新完整检测一次，不会漏掉正在运行的 Strata 服务。外部 MCP 客户端检测也按同样规则跳过此类进程。
- **浮条布局合并为「条形」和「详细面板」**：原来的「紧凑单行」「清晰双行」和「文字行数」三项设置互相重叠，现在只保留两种布局。条形的单行或两行在「文字行数」里单独选（默认两行，外观和以前一样），右键菜单也能切换；单行放不下时仍会自动改为两行，设置里会提示。详细面板保持网格，文字行数不可选。旧设置自动迁移：清晰双行 → 条形 + 两行（外观不变），紧凑单行 → 条形 + 单行（现在是真正的一行，不再 4+2 换行），详细面板不变。任务栏监控的「自动／单行／两行」不受影响。

### English

- **Fixed updates to releases that change Python dependencies**: updating from v0.2.2 to v0.2.3 (which bumps certifi and adds truststore) used to stop with "This release changed Python dependencies… prepare a new independent runtime first". Manager now prepares a new independent runtime by itself, in its runtimes folder (or the engine folder chosen in Storage). The new runtime gets a private Python, pinned dependencies, signed and SHA-256-checked engine packages and an engine trial start. Once all of that passes, configurations and shared settings are migrated, in-flight requests finish, and the service switches over and is health-checked. A failed switch restores the previous runtime automatically, and the current service keeps running while the new one is prepared. Files in the original folder, including a folder you installed yourself, are never changed, and the old version stays installed so you can roll back. The task card shows progress as step 1/3, 2/3 and 3/3.
- **Release and engine versions shown separately**: since 0.2 a Strata release (for example v0.2.3) and the engine it ships (0.1.48) have different numbers. The Strata page used to put the local engine 0.1.47 next to the latest release 0.2.3, and compared the engine number with the release number. It now reads "Installed release v0.2.2 · engine 0.1.47" and "Latest release v0.2.3 · engine 0.1.48", and compares release with release and engine with engine. The version list, update confirmation, onboarding, local services and diagnostics use the same wording. A pin saved as an engine number (such as 0.1.47) is read as the release that shipped it.
- **Installed versions: view, delete, clean up and switch**: the Strata page has an always-visible Installed versions list, current first and then newest, showing each release and engine version, folder, disk use, install and last-used times, with labels such as In use, Rollback, Used by N configurations and Installed by you. Each entry can be deleted or switched to. Clean up lists the versions, partial downloads and failed installs it would delete and the space freed, and deletes only after you confirm, keeping the current version and one to roll back to. The version in use or running, folders you installed yourself, models and shared data are never deleted; a version used by configurations is deleted only after you confirm deleting those configurations too. Switch to this version uses the copy already on this computer without downloading, restores the current version automatically if it fails, and keeps the version you switched from so you can switch back. In Install a specific version, versions already installed are marked Installed · no download and switch the same way. A new setting, Clean up old versions after a successful update, is on by default: after an update or switch succeeds, older versions are removed and only the current and previous versions are kept.
- **Uncensored mode switch in Runtime configuration**: below the common batch and startup parameters, off by default. The main view has just the switch, one line (fewer refusals, using the official vector that ships with the model pack; applies after saving and restarting the model) and a status chip (Ready, or a short reason such as Needs engine 0.1.44+, Not on Mac yet or Vector not found); when on, one more line reads "The model will answer more questions it would have declined; review what it writes." Technically it loads the control vector shipped with Strata the way upstream setup does (`data/experimental-speed-projection/…gguf`, strength 1.0, layers 4–44, `--cvec-mode project`, `--cvec-dir per-layer`); off removes those arguments. The path comes from the configuration's `cwd` and the GGUF header is read to confirm it is a control vector; the switch is disabled with the reason when the file is missing or wrong, when the engine's `--help` lacks the flag (Strata engine 0.1.44+), or on a Mac. Every technical item is in the **Advanced settings** dialog (technical name: control vector): the path with a copy button, another GGUF / back to the bundled vector, a strength slider, a per-layer bar strip (drag either end or type the first and last layer), mode and direction, restoring the upstream preset, upstream's description of the bundled vector (a refusal-direction projection that reduces refusals and removes a safety behaviour, not a speed option, only for the original Qwen3.8-Flash-Next) and the per-request field `"experimental_speed_projection": false`; **Customized** appears next to the button when the preset or file was changed. Nothing is downloaded. The API dialog's Code tab mentions the field too.
- **Fixed 「使用已有模型」 calling complete Unsloth models incomplete**: Unsloth's gguf-split puts only metadata in shard 1, about 10 MB (UD-Q6_K_XL 00001 is 10,946,624 bytes, the size upstream setup.py pins). A 64 MB floor marked such downloads "too small · unusable". Like the upstream installer, each shard's GGUF header is now read and its tensor directory gives the length the file must have; a shard is incomplete only when it is shorter (or its header is cut), and the message gives the bytes found, needed and missing. `split.no`/`split.count` that disagree with the file name are reported, and `.part`, `.incomplete` or Hugging Face `--local-dir` download leftovers are named.
- **Hugging Face repository folders are found**: a whole repository keeps each quantization in its own folder (`UD-Q4_K_XL/`), and the hub cache (`models--Org--Name`) adds `snapshots/<revision>/`. Choosing these folders used to say no GGUF was found. The scan now looks up to three levels down (skipping `.cache` and `blobs`), uses the folder when there is only one (refs/main's revision in the hub cache, symlinks followed), and lists the quantization folders when there are several.
- **Taskbar monitor in one row or two**: the taskbar monitor has a new Text rows setting (Auto / One row / Two rows). One row drops the captions and caps the text size so several metrics fit on a short taskbar; Auto picks by taskbar height.
- **Global shortcut to show or hide the monitor**: `Ctrl+Alt+M` by default, or `Ctrl+Alt+K`, `Ctrl+Shift+M` or off. It shows or hides the monitor you use (the taskbar monitor if it is on, otherwise the desktop strip) without changing saved settings. `Alt+A` is not used because it is WeChat's screenshot key (`Ctrl+Alt+A` is QQ's), and the two would conflict.
- **Readable task failures**: task cards used to say only "command exit code Some(1)". They now read the last meaningful lines of the task log (upstream `[X]` error lines and hints) and show a title, the cause and advice, with a plain exit code.
- **Strata engine updates use the China mirror first**: release info, tags, version lists and engine archives are read from the mirror (`gh-proxy.org`) first and fall back to GitHub; choosing official GitHub as the download source still goes straight to GitHub. Whatever the source, downloads are checked against the signed feed, SHA-256 and size, and legacy digests are only trusted when read from GitHub. When the update check fails, the update panel no longer also says "Already up to date".
- **Taskbar monitor on by default for new Windows installs**: after a fresh install and the language step, the ring and generation/prefill speed readings appear next to the notification area straight away, without digging through settings. Turn it off in Desktop monitor settings, or choose "Switch to desktop strip" from its context menu to use the strip. Upgrades with saved settings keep their choice, and macOS and Linux are unchanged.
- **Fixed Windows refusing to start because one Python process could not be opened**: if any `python.exe` / `pythonw.exe` belonged to another account (for example a Python started by a service running as LocalSystem), Windows denied Manager access to it and the whole check stopped with "Cannot open the Python process to verify it; check process permissions. Not started automatically", so your own Strata service did not start either. Processes that deny access are now skipped and the check goes on with the other Python processes, so Strata is found and started or taken over as usual. Other read failures still stop automatic actions, and if a skipped process later becomes readable the check runs again in full, so a running Strata service is never missed. The external MCP client check skips such processes the same way.
- **Floating monitor layouts merged into Strip and Panel**: the old Compact, Two rows and Text rows settings overlapped, so there are now only two layouts. For the strip, Text rows picks one row or two (two by default, which looks the same as before), also from the context menu; if one row does not fit, it still falls back to two rows with a short note in settings. The panel stays a grid and Text rows is disabled for it. Old settings migrate automatically: Two rows → strip + two rows (unchanged look), Compact → strip + one row (now a true single row, no 4+2 wrap), Panel unchanged. The taskbar monitor's Auto / One row / Two rows setting is unchanged.

## [0.2.16] - 2026-10-22

### 中文

- **修复 Windows AMD 显卡监控一直没有读数（#127）**：0.2.15 把 ADLX 读数移到独立小进程后，模型能正常启动了，但监控页、总览和浮条上的 AMD GPU 负载、显存、温度、功耗仍是空的。原因是 Manager 用的 `adlx` crate（crates.io 上的 `0.0.0-alpha.1`）有一个引用计数错误：每次把显卡对象转换成新接口（`cast`）都会多释放一次引用。Manager 以前每次采样都做这个转换，第一次采样后显卡对象就被提前释放，下一次读数时小进程崩溃，5 分钟后才重试，所以几乎看不到读数。上游已修复但未发布。现在转换时先多持有一份引用，每次会话只转换一次；显卡名称、显存总量和 PCIe 只在开始时读一次，其余各项分别读取，某一项读不到不影响其他项，也不再用 `IsSupported*` 判断是否读取（例如 RX 7900 XTX 报告不支持功耗，实际能读到整卡功耗）。显卡名称优先显示「AMD Radeon RX 7900 XTX」而不是板卡代号，并识别 PCIe 5.0。这个修复还没有在 Windows AMD 真机上验证过。
- **更新应用时不再停止 Strata 服务，更新弹窗可以关掉**：以前只要有模型服务在处理请求，应用更新就提示「当前有任务正在进行，结束后可确认更新」。其实应用更新本来就不会停掉后台和引擎，重启后的新版会接着管理正在运行的模型。现在应用更新不再要求服务空闲，确认文字也会说明模型服务和本地 API 会继续运行、重启后重新接管；Strata 运行环境更新会重启引擎，仍要求请求处理完。下载和安装过程中可以点右上角关闭，或点「在后台继续」，更新在后台继续；标题栏的版本标记会显示「下载中 42%」「安装中」「待安装」，点击可重新打开弹窗。还没有在 Windows、macOS、Linux 的真实安装包上做过带模型的更新验收。
- **点右上角关闭默认最小化到托盘**：一些从 0.1.0 测试版一路升级上来的 Windows 电脑，点关闭按钮会弹出「退出 Strata Manager？」，而不是缩到托盘。原因是早期测试版把「关闭时最小化到托盘」保存成了关闭，之后的版本一直沿用这个旧值。现在会一次性把这类旧设置改回最小化到托盘；之前明确选过「直接退出、不再提示」的不受影响，迁移之后也始终尊重你自己的选择。退出弹窗新增「最小化到托盘」按钮，勾选「不再提示」时会记住这个选择。
- **聊天里的 HTML 预览**：一是修复点「预览」后一秒左右又跳回代码的问题（模型运行时界面每秒刷新，代码块被整个重建，选择丢失）。二是 HTML 代码块默认收起，只显示一行标题（语言、页面标题、行数、复制和「预览」），点击才展开代码；回答还在生成时「预览」不可用。三是预览改为在聊天右侧打开面板，可以拖动左边缘调整宽度（宽度会记住）、重新运行、全屏、另存为 HTML；窗口较窄时改为浮层抽屉，按 Esc 关闭。四是预览可以联网：允许通过 `https:` / `wss:` 加载外部脚本、样式、字体、图片，以及访问 API；`http:`、本机服务（包括本地 Strata API）和应用内部接口仍被拦截，预览依旧运行在沙箱里，碰不到应用和你的文件。五是新增「在浏览器中打开」按钮，把页面另存为临时文件后用系统浏览器打开（在浏览器里不再受应用沙箱限制）。
- **公共设置页改为两栏布局**：宽窗口下「外观」「运行行为」在左，「本机后台」「开始使用指南」在右，两栏高度大致相同，不再一侧空着；窗口窄于 1240 像素时仍是一栏。行高、卡片标题和下拉框宽度也统一了。

### English

- **Fixed empty AMD GPU monitoring on Windows (#127)**: after 0.2.15 moved the ADLX readings into a separate helper process, models started normally, but AMD GPU load, VRAM, temperature and power stayed empty on the monitor, overview and floating bar. The cause is a reference-counting bug in the `adlx` crate Manager uses (`0.0.0-alpha.1` on crates.io): every conversion of the GPU object to another interface (`cast`) releases one reference too many. Manager did that conversion on every sample, so the GPU object was freed after the first sample, the helper crashed on the next reading and only retried after 5 minutes, which left the readings almost always empty. Upstream fixed this but never published the fix. Manager now holds an extra reference for the conversion and converts once per session. The card name, total VRAM and PCIe are read once at the start; every other value is read on its own, so one missing value does not hide the rest, and `IsSupported*` flags no longer decide what is read (an RX 7900 XTX reports power as unsupported but does give total board power). The card name now prefers "AMD Radeon RX 7900 XTX" over the board code, and PCIe 5.0 is recognised. This fix has not been verified on real Windows AMD hardware yet.
- **App updates no longer stop Strata services, and the update dialog can be closed**: while any model service was handling requests, the app update used to say "a task is in progress; you can confirm the update when it finishes". App updates never stopped the background process or the engine, and the new version takes over the running model after the restart. App updates no longer wait for services to be idle, and the confirmation text says model services and the local API keep running and are managed again after the restart. Strata runtime updates restart the engine, so they still wait for requests to finish. During download and install you can close the dialog with the close button or "Continue in background", and the update keeps running; the version badge in the title bar shows "Downloading 42%", "Installing" or "Ready to install" and reopens the dialog. An update with a loaded model has not been tested with real installers on Windows, macOS or Linux yet.
- **The close button minimizes to the tray by default**: on some Windows computers upgraded all the way from the 0.1.0 betas, the close button opened "Quit Strata Manager?" instead of minimizing to the tray, because the early betas saved "minimize to tray on close" as off and later versions kept that old value. That old setting is now switched back to minimizing to the tray once; if you had chosen to quit without asking, it is left alone, and your own choice is always respected after this. The quit dialog has a new "Minimize to tray" button, remembered when "Don't ask again" is ticked.
- **HTML previews in chat**: First, clicking Preview no longer jumps back to the code after about a second (while a model runs the window refreshes every second, and the code block was rebuilt and lost the choice). Second, HTML code blocks start collapsed to a single header row (language, page title, line count, copy and Preview) and expand on click; Preview is unavailable while the answer is still streaming. Third, the preview opens in a panel to the right of the chat: drag its left edge to resize (the width is remembered), rerun, go full screen or save as HTML; in narrow windows it becomes an overlay drawer that Esc closes. Fourth, previews can use the network: external scripts, styles, fonts, images and API calls over `https:` / `wss:` are allowed, while `http:`, local services (including the local Strata API) and the app's internal interfaces stay blocked, and the preview still runs in a sandbox with no access to the app or your files. Fifth, a new "Open in browser" button saves the page to a temporary file and opens it in your default browser, where the app's sandbox no longer applies.
- **Two-column shared settings page**: in wide windows, Appearance and Behavior are on the left and Local background and Getting started on the right, at about the same height, instead of one column with empty space beside it. Below 1240 pixels wide it stays one column. Row heights, card titles and dropdown widths are consistent now.

## [0.2.15] - 2026-10-22

### 中文

- **修复 Windows AMD 显卡上启动模型几秒后报「读取后台消息失败: unexpected end of file」（#124、#127）**：0.2.12 加入的 AMD 显卡监控会在后台进程里直接加载 AMD 驱动的 ADLX 库（`amdadlx64.dll`）。模型启动几秒后第一次读取监控数据时，如果这个库出错，后台进程会整个退出，正在加载的引擎也被一起结束，界面上只剩这条报错，启动诊断也是空的。现在 ADLX 改到一个独立的小进程里读取，后台和无头 Server 只接收它每秒输出的一行读数。这个小进程出错时，只是暂时没有 AMD 显卡读数，5 分钟后再重试，不会影响后台和模型启动。如果仍有问题，可以设置环境变量 `STRATA_MANAGER_AMD_TELEMETRY=0`，完全关闭 AMD 读数。这个修复还没有在 Windows AMD 真机上验证过。
- **内置的两个 GitHub 代理改为按域名显示（#126）**：更新 Strata 和 Manager 时，下载来源里的「GH Proxy」和「GHProxy」只差一个空格，看起来像重复项，其实是两个不同的代理。现在直接显示为 `gh-proxy.org` 和 `ghproxy.net`。已经选好的下载来源不受影响。
- **CI 提速（不影响应用）**：Windows 和 Linux 的原生测试从每个平台 3 个分片增加到 5 个，并按实测耗时分配，各分片跑测试的时间基本一致（新增 `scripts/native-test-timings.mjs`，可以用最新一次 CI 重新生成耗时表）。Linux 的系统依赖改为从缓存安装，不再受 Ubuntu 软件源快慢影响；缓存装不上时自动改回联网安装。

### English

- **Fixed "failed to read background message: unexpected end of file" a few seconds after starting a model on Windows with AMD graphics (#124, #127)**: the AMD GPU monitoring added in 0.2.12 loaded AMD's ADLX driver library (`amdadlx64.dll`) straight into the background process. When that library failed on the first monitoring read, a few seconds after a model started, the whole background process exited and took the loading engine with it, leaving only this error and an empty startup diagnostic. ADLX now runs in a separate small helper process, and the background process and the headless server only read the one line of readings it prints each second. If the helper fails, AMD GPU readings are missing for a while and retried after 5 minutes; the background process and the model start are not affected. If problems remain, set the environment variable `STRATA_MANAGER_AMD_TELEMETRY=0` to turn AMD readings off completely. This fix has not been verified on real Windows AMD hardware yet.
- **The two built-in GitHub proxies are labelled by host name (#126)**: when updating Strata or Manager, the download sources "GH Proxy" and "GHProxy" differed only by a space and looked like duplicates, although they are two different proxies. They now show as `gh-proxy.org` and `ghproxy.net`. A download source you already chose is not affected.
- **Faster CI (no app changes)**: Windows and Linux native tests now run in 5 shards per platform instead of 3, balanced by measured test times so every shard spends about the same time testing (the new `scripts/native-test-timings.mjs` regenerates the timing table from the latest CI run). Linux system dependencies are installed from a cache, so a slow Ubuntu mirror no longer slows the jobs down; if the cache cannot be installed, the job falls back to installing online.

## [0.2.14] - 2026-10-22

### 中文

- **兼容上游 Strata 0.2.2**：一是 0.2.2 新增的 RX 6000 引擎包（Linux `hip-rx6000`、Windows `hip-rdna2`，gfx1030/gfx1031）以前不在 Manager 的包列表里，RX 6800/6900/6950、RX 6700/6750 和 PRO W6800 只能看到「没有官方引擎包」。现在会按显卡自动选这个包，下拉框里显示为「AMD HIP · RX 6000（上游未经实机测试）」：上游只编译了这个包，还没有在真实的 RX 6000 显卡上跑过。二是用量统计和请求记录在 0.2.2 上会整体停用：0.2.2 的 `Service.run` 多了 `declared_only` 参数，observer 的签名检查不通过。现在 observer 接受这个签名并把参数原样转给上游，0.2.1 和 0.2.2 的 `server.py` 也已审核并加入白名单；CI 新增 Windows/Linux 两个 Strata 0.2.2 observer 任务，发版门禁要求它们全部通过。三是 0.2.2 起 Terminal 的 `settings.json` 和上游桌面 App 的 `app-settings.json` 共用一个模型目录，以较晚选择的为准（`data_dir_at`）。Manager 改模型目录时没有更新这个时间，旧时间会让上游把目录改回去。现在 Manager 会写入当前时间，上游 App 的设置文件存在时也一并更新，读取时取两者中较新、且目录确实存在的那个。另外用 v0.2.2 全部 12 个引擎包的真实文件清单测试了白名单，11 个 Windows/Linux 包都能解包，并通过签名清单校验。
- **使用统计不再因上游给核心函数加可选参数而整体停用**：Manager 的请求统计会检查上游 `serve/server.py` 里几个核心函数（如 `Service.run`、`begin_request`、HTTP 处理器的 `_json` / `_capture`）的参数，以前要求逐字一致，上游只是在末尾加一个带默认值的参数（像 0.2.2 的 `declared_only=False`）也会让未审核过的源码停用统计。现在只要原有的必填参数名称、顺序和“必填/可选”都没变，末尾新增的参数都有默认值（或是 `*args` / `**kwargs`），就照常统计，包装层会把这些多出来的参数原样转交上游；删掉、改名、调换必填参数，或新增必填参数，仍会停用统计、不影响推理。另修正调优的一个小问题：“异步专家切换”候选原本只看启动参数里有没有 `--layer-split` 来判断多卡，配置文件顶层写了 `layer_split`、`"gpu": [0, 1]` 或多张卡的 `gpu_roles` 时漏判，现在统一按同一个多卡判断拒绝这个候选。
- **Mac 上的 Metal 引擎更新到 0.1.47（上游 Strata v0.2.2）**：Manager 原来固定安装 v0.2.0-beta 的 Metal 引擎 0.1.45.3，低于上游 0.2.2 要求的最低引擎版本 0.1.46。现在改装 v0.2.2 的 `strata-engine-0.1.47-macos-arm64-metal.tar.gz`（5,133,090 字节，固定 SHA256）。这个包新增了图片识别程序 `strata-vision` 和 `metal/data`、`metal/engine-msl` 目录，都已加入白名单。解包后，Manager 会用包内签名清单 `engine-component.json` 逐个核对文件的 SHA256 和大小：清单的摘要必须与签名 feed 一致、签名必须有效，清单之外的文件或改动过一个字节都会被拒绝，并清掉解包出来的文件。以前由 Manager 安装的旧版 Metal 引擎，在下次安装或修复运行环境时会自动换成新版；你自己选的引擎目录和源码构建（`build-metal`）不会被替换。
- **Windows 首次安装按 NVIDIA 显卡选 CUDA 包**：以前 Windows 上还没装引擎、又检测到 NVIDIA 显卡时，一律装 CUDA 13。但 CUDA 13 包不支持 Pascal/Volta（GTX 10 系列、Titan V 等，计算能力低于 7.5），也要求驱动 580.65 以上，这些电脑装上后引擎根本启动不了。现在 Manager 用 `nvidia-smi` 读驱动版本和计算能力，按签名 feed 里每个 CUDA 包的架构列表和最低驱动版本来选：GTX 1080 或驱动在 576.02 到 580.65 之间时装 CUDA 12；驱动比两个包的要求都旧时，会提示先更新驱动，或者在「官方更新包」里手动选。同时有 AMD 核显也不影响选择。`nvidia-smi` 读不出计算能力，或者什么显卡都没检测到时，仍然用 CUDA 13。
- **新装的运行环境改用上游 Strata v0.2.2 源码**：以前「一键安装」新建的运行环境固定在上游 2026-10-08 的一个提交（fb58e0d，Control 0.1.41），比 v0.2.2 落后两千多个提交，新装环境里的 `setup.py` 和 `serve/server.py` 都是旧版。现在固定到 v0.2.2（011c9e6，codeload ZIP 32,149,291 字节，SHA256 `0c3139c3…`）。新环境装在新目录 `strata-011c9e600a93`，以前准备的运行环境原样保留，仍可以用「运行环境更新」升级。核对过的兼容点：Manager 传给 `setup.py` 的参数和取值在 v0.2.2 里都还在；v0.2.2 固定的 Python 包是旧版的子集（cmake/ninja 移到只在本机编译时安装的单独文件）；`server.py` 已通过 observer 审核。请求诊断（临时记录请求内容）也加入了 v0.2.2 的源码 hash，以前只对 0.1.41/0.1.42 开放。CI 里原生测试和桌面任务用的上游参考代码同步换成 v0.2.2，并补装上游固定版本的 `regex`（0.2 起 `server.py` 需要它）。
- **显卡角色（主卡 / 辅助 / 关闭，跟进上游 Strata 0.2.2）**：「模型 → 运行配置 → 内存与显卡」新增显卡角色编辑，每张卡选择主卡（运行每次回答的最后一段）、辅助（分担模型）或关闭。保存方式与上游应用一致：写入 `gpu_roles`，同时写 `gpu`（主卡在最后）和 `gpu_order: "as_given"`，供旧版本和监控读取；全部关闭时写 `gpu: []` 和 `gpu_none: true`。如果 `gpu` 被手动改过、与角色不一致，上游以 `gpu` 为准、忽略 `gpu_roles`，界面会提示这一点。全部关闭时：CUDA / HIP / SYCL 引擎会直接拒绝启动，界面显示错误；Metal/CPU 只提示会只用 CPU、速度变慢。启动因此失败时，启动诊断不再是笼统的「引擎退出」，而是指向显卡角色。资源评估、并发建议和加速评估改为按 `gpu_roles` 实际打开的卡计算。安装器的「下载与显卡设置」里指定多张卡后可选主卡，以 `setup.py --gpu-roles` 传给安装器；运行环境的 setup.py 不支持这个参数（早于 0.2.2）时会提前报错，不会启动安装。角色规则移植自上游 `apps/host/src/lib/gpu-roles.ts`（MIT），并用上游的测试向量做了回归测试。
- **明确不使用 API 密钥（`"api_key": "none"`）**：「设置 → API 与外部助手 → 局域网共享与服务端鉴权」新增「明确不使用密钥」，写入上游 0.2.2 的 `"api_key": "none"`。选了这一项后，局域网监听不再强制要求设置密钥（上游的决定：网络上推荐设密钥，但不强制），界面会提示风险，并说明更早的版本会把 none 当成一个名为 none 的密钥。导入配置时，`"none"` 不会再被当成客户端密钥存进系统凭据库。
- **CPU 专家线程使用的逻辑处理器（`pool_cores`，进阶、默认关闭）**：「处理器」分类新增可选字段，例如 `0,2,4,6` 或 `2-14:2`，校验规则与上游 `serve/server.py` 相同。需要 Strata 0.2.2（引擎 0.1.47）及以上；留空保持默认分配。

### English

- **Upstream Strata 0.2.2 compatibility**: First, 0.2.2 adds RX 6000 engine packages (Linux `hip-rx6000`, Windows `hip-rdna2`, gfx1030/gfx1031) that Manager did not list, so RX 6800/6900/6950, RX 6700/6750 and PRO W6800 owners only saw "no official engine package". They are now picked from the GPU automatically and labelled "AMD HIP · RX 6000 (untested by upstream on a real card)": upstream built them but has not run them on a real RX 6000. Second, usage statistics and request records switched off entirely on 0.2.2, because `Service.run` gained a `declared_only` parameter and failed the observer's signature check. The observer now accepts that signature and passes the keyword through; the 0.2.1 and 0.2.2 `server.py` sources are reviewed and allow-listed, and CI adds Windows/Linux Strata 0.2.2 observer jobs that the release gate requires. Third, from 0.2.2 the Terminal's `settings.json` and the upstream desktop app's `app-settings.json` share one models folder, and the later choice (`data_dir_at`) wins. Manager did not update that time when you changed the folder, so an older timestamp could make upstream switch it back. Manager now writes the current time, updates the app's settings file too when it exists, and reads whichever of the two is newer and still exists. The allowlist is also tested against the real file lists of all 12 v0.2.2 engine packages; all 11 Windows/Linux packages unpack and pass the signed-manifest check.
- **Usage stats no longer switch off when upstream adds an optional parameter to a core function**: Manager's request stats check the parameters of a few core functions in upstream `serve/server.py` (such as `Service.run`, `begin_request`, and the HTTP handler's `_json` / `_capture`). They used to require an exact match, so an unreviewed source that only appended a parameter with a default (like 0.2.2's `declared_only=False`) turned the stats off. Now, as long as the existing required parameters keep their names, order and required/optional split, and every new trailing parameter has a default (or is `*args` / `**kwargs`), stats keep working and the wrappers pass the extra arguments through to upstream untouched. Removing, renaming or reordering a required parameter, or adding a new required one, still turns the stats off without affecting inference. Also fixed a small tuning gap: the "async expert swaps" candidate only looked for `--layer-split` in the start arguments to spot a multi-card setup, and missed a top-level `layer_split`, `"gpu": [0, 1]` or a multi-card `gpu_roles`; it now uses the same multi-card check everywhere and declines the candidate.
- **The Mac Metal engine moves to 0.1.47 (upstream Strata v0.2.2)**: Manager used to install the v0.2.0-beta Metal engine 0.1.45.3, which is below the minimum engine 0.1.46 that upstream 0.2.2 requires. It now installs v0.2.2's `strata-engine-0.1.47-macos-arm64-metal.tar.gz` (5,133,090 bytes, pinned SHA256). That package adds the `strata-vision` picture reader and the `metal/data` and `metal/engine-msl` folders, all of which are allowed now. After unpacking, Manager checks each file's SHA256 and size against the package's signed manifest `engine-component.json`: the manifest must match the digest in the signed feed and carry a valid signature, and any file outside the manifest or a single changed byte is refused and the unpacked files are removed. A Metal engine that Manager installed earlier is replaced with the new one the next time you install or repair the runtime; engine folders you chose yourself and source builds (`build-metal`) are never replaced.
- **Windows first installs pick the CUDA package from the NVIDIA card**: when Windows had no engine yet and an NVIDIA GPU was found, Manager always installed CUDA 13. The CUDA 13 package does not support Pascal/Volta (GTX 10 series, Titan V and others below compute capability 7.5) and needs driver 580.65 or newer, so on those computers the engine could not start. Manager now reads the driver version and compute capability with `nvidia-smi` and picks by each CUDA package's architecture list and minimum driver from the signed feed: a GTX 1080, or a driver between 576.02 and 580.65, gets CUDA 12. When the driver is too old for both packages, you are asked to update it or choose a package under "Official update package". An AMD iGPU alongside does not change the choice. If `nvidia-smi` cannot report the compute capability, or no GPU is detected, CUDA 13 is still used.
- **New runtimes use the upstream Strata v0.2.2 source**: a runtime created by one-click install used to be pinned to an upstream commit from 2026-10-08 (fb58e0d, Control 0.1.41), more than two thousand commits behind v0.2.2, so its `setup.py` and `serve/server.py` were old. The pin is now v0.2.2 (011c9e6; codeload ZIP 32,149,291 bytes, SHA256 `0c3139c3…`). New runtimes go to a new folder, `strata-011c9e600a93`; runtimes prepared earlier stay as they are and can still be upgraded with the runtime update. Compatibility checks: every flag and value Manager passes to `setup.py` still exists in v0.2.2; v0.2.2's pinned Python packages are a subset of the old ones (cmake/ninja moved to a separate file installed only for local builds); `server.py` passes the observer review. Request diagnostics (temporary request recording) also accept the v0.2.2 source hash; before, they were only enabled for 0.1.41/0.1.42. In CI, the upstream reference checkout used by the native tests and desktop jobs is now v0.2.2 too, and they also install upstream's pinned `regex`, which `server.py` needs from 0.2 on.
- **GPU roles (Main / Helper / Off, following upstream Strata 0.2.2)**: Models → Runtime configuration → Memory and GPUs now has a GPU roles editor. Each card is Main (runs the last stage of every answer), Helper (holds a share of the model) or Off. Saving works like the upstream app: it writes `gpu_roles`, plus `gpu` (Main last) and `gpu_order: "as_given"` for older versions and monitoring. When every card is Off it writes `gpu: []` and `gpu_none: true`. If `gpu` was edited by hand and no longer matches the roles, upstream uses `gpu` and ignores `gpu_roles`, and the editor says so. When every card is Off, the CUDA / HIP / SYCL engines refuse to start and the editor shows an error; for Metal/CPU it only warns that Strata runs on the CPU and is slower. A start that fails for this reason now gets a startup diagnostic that points to GPU roles instead of a generic "engine exited". Resource, concurrency and speed assessments now count the cards that `gpu_roles` actually turns on. In the installer's "Download and GPU settings", choosing several cards lets you pick the Main card, which is passed to setup as `setup.py --gpu-roles`. If the runtime's setup.py does not support that option (older than 0.2.2), the app reports it up front instead of starting setup. The role rules are ported from upstream `apps/host/src/lib/gpu-roles.ts` (MIT) and regression-tested against upstream's test vectors.
- **Serve without an API key on purpose (`"api_key": "none"`)**: Settings → API & external assistants → LAN sharing and server authentication has a new "Serve without a key" option, which writes upstream 0.2.2's `"api_key": "none"`. With it, LAN listening no longer insists on a key (upstream's decision: a key is recommended on a network, never required). The panel explains the risk and notes that older versions treat none as a key named none. Importing a config no longer saves `"none"` as the client key in the system credential store.
- **Logical processors for CPU expert workers (`pool_cores`, advanced, off by default)**: the CPU category has a new optional field, for example `0,2,4,6` or `2-14:2`, validated with the same rules as upstream `serve/server.py`. It needs Strata 0.2.2 (engine 0.1.47) or newer; leave it empty for the default placement.

## [0.2.13] - 2026-10-22

### 中文

- **Mac 上「剩余空间未知」（用户反馈，macOS 27）**：在 Mac 上，「开始使用 → 检查运行环境」里的「新引擎安装位置」和「模型文件」两行总是显示「剩余空间未知」，存储位置页和安装前的磁盘检查也读不到剩余空间。原因是：macOS 的系统卷「/」是只读的，用户文件夹实际在可写的「数据」卷上，但以前按挂载列表找目录所在磁盘时只匹配到「/」，于是判断为「目标磁盘为只读」。现在 macOS 和 Linux 直接向目录所在的文件系统查询剩余空间和是否只读（`statvfs`，macOS 另用 `statfs` 取真实挂载点）；目录还不存在时按最近的已存在上级目录计算。Windows 不变。
- **Mac / Linux 首次使用卡在「安装 Strata」（用户反馈，macOS · M5 Pro）**：点「开始安装」后日志显示「Strata 源码与私有 Python 环境已就绪：下一步准备模型」，页面却仍停在第 2 步、提示「检测到 Strata 文件但运行依赖未就绪」，再点安装也一样，步骤条也点不到「选择模型」。原因是 Mac 和 Linux 的安装只创建了私有 Python 环境、检查了 pip，没有安装 Strata 的 Python 依赖；而检测运行环境时要求 `regex`、`jinja2` 能导入，于是安装任务说「已就绪」，检测却一直判为「需要修复」。现在安装会在私有环境里按源码自带的固定版本 `requirements.txt` 安装依赖（只用官方 PyPI 的预编译包，不改系统或 Homebrew 的 Python），装完再检查一次，仍缺就明确报错，不会再假装成功。已经装过的用户不用重装，再点一次「开始安装」就会补装依赖并进入下一步。安装结束后会立即重新检测，不用等下一次轮询；如果运行环境仍需修复，页面会直接显示具体原因（例如缺了哪些依赖）。Windows 的安装流程原本就会安装依赖，不受影响。
- **启动配置可以设置“默认实验投影”（用户反馈 #104）**：聊天页早就有按会话开关实验投影，但模型启动配置的“默认采样”里没有对应选项，只能手改 JSON。现在“运行配置 → 默认采样”新增“默认实验投影”，可选开启、关闭或使用默认设置：开启和关闭分别写入 JSON 的 `true` / `false`，使用默认设置会删除 `sampling.experimental_speed_projection`，不强制开或关。原来没有这一项或值为 `null` 的配置显示为“使用默认设置”，只打开页面不会改写文件；`"false"`、`0`、`1` 这类非布尔值在图形界面和 JSON 保存时都会被拒绝（Strata 遇到这类值会拒绝启动）。保存时只改这一项，其他采样参数、未知字段和启动参数保持原样。优先级不变：请求里的值优先，其次是共享采样设置，最后才是启动配置里的默认值；Manager 聊天仍按会话开关显式发送。这个选项需要引擎已经加载实验投影控制向量才会起作用，Manager 不会帮你加载或下载向量；保存后重启模型生效。
- **Windows AMD 显卡装不上 AMD 引擎（用户反馈 #103，RX 9070 XT）**：这台电脑只有 AMD 显卡（RX 9070 XT，gfx1201，外加一块 gfx1036 核显），却卡在三个地方。一是首次安装运行环境时，Windows 上没有已装引擎就一律选 CUDA 13 引擎包，装上的引擎在这台电脑上根本启动不了。现在 Windows 会读系统显卡列表（`Win32_VideoController`），按显卡型号判断 AMD 架构：只有 AMD 显卡时安装对应的 HIP 包（RX 9000 / R9700 选 RX 9070 包，RX 7000 / Strix Halo 选 RDNA3 包）；有 NVIDIA 显卡或什么都没检测到时仍然用 CUDA 13。Linux 和 Windows 选包时都会忽略没有官方引擎包的核显，不再因为多一块核显就要求手动选择。二是官方 HIP 引擎包下载并校验通过后，解包时报「引擎包含未识别的运行文件：tuning/gfx1201-hipblaslt-100500.txt」。这是包里自带的 hipBLASLt 调优表，Manager 的文件白名单漏了 `tuning/` 目录；现在已加入，每个文件仍要和签名清单逐一核对。三是准备模型时上游 `setup.py` 只认 `BUILD.json` 里 `source` 为 `prebuilt` 的 HIP 引擎，官方 0.2 包写的是别的值，于是安装器去下载早已不再发布的 `strata-windows-x64-hip.zip`，返回 404。这一处的根因在上游安装器；Manager 现在会在 Windows 上准备模型前，先核对 `engine/` 里的官方 HIP 引擎（签名清单有效、`BUILD.json` 与清单摘要一致），确认无误后把 `source` 标为 `prebuilt`，原值另存一份，安装器就会直接用它。另外修复了桌面端「复制诊断信息」和「修复 Python 依赖」报 `Command … not found` 的问题：这两个命令后台早就有，桌面端漏注册了。
- **AMD 显卡也能看到 GPU 读数（用户反馈 #86，RX 7900 XTX）**：引擎的硬件采样只读 NVIDIA，AMD 显卡上 GPU 负载、显存、温度、功耗、PCIe 一直显示「–」。现在服务跑在本机、引擎又没给出任何 GPU 读数时，管理器会自己从 AMD 驱动读数补上：Windows 用 Adrenalin 驱动自带的 ADLX（`System32\amdadlx64.dll`），Linux 读内核 amdgpu 的 sysfs，不需要额外安装。监控页、总览、浮条和任务栏监控都会显示 GPU 负载、显存、温度和热点温度、功耗、核心与显存频率、风扇转速；驱动没给的项显示「–」并注明「AMD 驱动未提供此项」。引擎已有的读数一律不改，NVIDIA 机器显示不变。「关于」页会写明 GPU 读数来自 AMD 驱动。
- **「选择模型」列表更清楚，并加入标注清楚的社区（无审查）版本（用户反馈）**：引导页第 3 步和「下载模型」页的模型列表改版。模型名不再折成三行：每行只有两行文字，第一行是名称和量化，第二行是标签、内存需求和下载大小。原来的「尚无实测」换成按本机硬件给出的「估算」生成速度，悬停可看依据；详情里再给出首字延迟（4K 提示词）和内存/显存需求，并写明参考的是哪台机器的公开实测、是否为外推。估算全部取自 Strata 上游文档（MAC.md、MODELS.md、QWEN36.md，固定在提交 9de04cd）里同一模型和量化的实测，或由这些实测按量化比例外推，不是本机实测。48 GB 这类内存放不下整个模型的 Mac 会直接说明：引擎会把专家从 SSD 流式读取，能运行、不会失败，只是更慢（上游实测 M4 32 GB 的 Q2_0 为 13.5–14.1 tok/s，M1 Max 34 GB 为 7.9 tok/s），并附 MAC.md 链接。
- 列表顶部新增「官方 / 社区 · 无审查」切换，默认仍是官方，推荐也只来自官方。社区页内置三个条目：SC117 的 Qwen3.8-Flash-Next GSQ-RCO abliterated（Q2_0 / IQ2_XS / IQ3_XXS / IQ3_S，固定版本，每个分片都有字节数和 SHA-256）、alesha-pro 的去拒答控制向量版、OrcaRouter IQ3_XXS。社区条目都有「社区」标记、来源仓库链接（指向固定的提交）和风险提示：去掉了安全拒答、MTP 草稿头没有做 abliteration、作为智能体长期运行时可能又开始拒答。SC117 和 alesha-pro 可以一键下载：走现有的任务流程，先按固定版本下载并逐个核对大小和 SHA-256，再用官方安装程序的 `--gguf-dir` 打包；安装放在单独的 `community/` 数据目录，生成 `strata-community-…json` 配置，不会覆盖同尺寸的官方配置，也不会改动已记住的数据目录。图像功能使用官方、经过 SHA-256 校验的图像投影文件。OrcaRouter 仍走原来的 ORCA 导入流程。
- **社区版复用已下载的官方分片，下载前写明额外占用**：社区文件如果和官方 ISTA-DASLab 分片逐字节相同（alesha-pro 的全部分片，以及各版本共用的 n-gram 第 2 分片），且本机已经下载过官方版，会先确认大小和 SHA-256 一致（读取官方的校验记录，或重新计算），再用硬链接复用，不再下载，也不额外占用磁盘；跨磁盘无法硬链接时改为本地复制并重新校验；对不上就照常下载。官方文件只读、不改动。社区版仍装在独立的数据目录，下载前的详情里会写明预计额外占用：模型文件 + 独立打包（2 GB，Q2_0 为 40 GB）+ MTP 草稿层最多 8 GB（已有则复用），并单独列出可复用的官方分片。
- **Mac 上不能用的条目会变灰并写明原因**：Swift、Coder、Qwen3.6 在 Mac 上变灰（Metal 引擎不支持），官方 Unsloth 也变灰（应用驱动的上游 Mac 安装器只接受 `--family qwen` 的 Q2_0 / IQ3_XXS / IQ3_S，Unsloth 多分片文件目前要用 `./setup.sh` 重新打包，见 MAC.md），都不再出现在推荐里。OrcaRouter 在 Mac 上不可用：Metal 引擎没有 IQ3_XXS 的 gemv 内核，附上游 PR 链接。alesha-pro 在 Mac 上显示「去拒答向量在 Mac 引擎未移植，等同官方版」。Mac 安装程序不接受的量化（例如 IQ2_XS）也会单独标出。
- **自动发现社区模型**：社区页会通过 Hugging Face API 搜索 Strata 能直接运行的 GGUF：量化必须在支持列表里，文件布局和系列必须是 Strata 支持的（GSQ-RCO 双分片或 Unsloth UD），分片齐全、都有 SHA-256，并排除剪枝或蒸馏版本；在 Mac 上只保留 Qwen 和 Unsloth 系列。结果缓存 24 小时，可以手动刷新；离线或请求失败时显示上次的缓存或内置条目，不影响页面。发现的条目标为「社区 · 未验证」，同样可以一键下载（固定到发现时的提交并核对 SHA-256）。桌面端只允许三种只读的 Hugging Face API 请求。
- **应用更新可以走 GitHub 镜像，失败自动回退官方源**：以前应用更新只从 `github.com` 下载，国内网络下检查和下载都很慢，甚至失败。现在应用更新沿用引擎下载的来源设置：选了 GH Proxy、GHProxy 或自定义 `{url}` 镜像时，先走该镜像，失败再回退官方 GitHub；没有指定镜像（官方、本地 ZIP 或无效模板）时，先对官方和内置镜像各做一次 3 秒测速，按速度排序，官方没测赢就排在最后。检查、下载或验签任一步失败都会自动换下一个来源，最后落到官方 GitHub。镜像只用来传输：更新清单里的安装包地址必须仍是官方 GitHub Release 地址，安装包照常用内置公钥验证签名，镜像只接受不带账号密码、不带片段的 HTTPS 地址。更新页会显示实际使用的来源和回退顺序。镜像回答「没有更新」而官方 GitHub 连不上时，会显示「已是最新版本」，不再报错。
- **聊天里的数学公式会排版显示（跟进上游 Strata #3268）**：以前回答里的 LaTeX 公式显示成一串 `$...$` 原文。现在行内公式 `$...$`、`\(...\)` 和独立公式 `$$...$$`、`\[...\]` 都用 KaTeX 排版。KaTeX 和它的字体随应用打包，不联网；只有回答里出现公式时才加载，没有公式的对话不受影响。金额不会被当成公式（「花费 $5 和 $10」保持原文），`\$` 是普通美元符号，代码块和行内代码里的内容也不会被识别；还没写完的公式（例如正在流式输出）先按原文显示。KaTeX 的 `trust` 保持关闭，公式里不能插入链接或图片。
- **可以设置思考长度上限（跟进上游 Strata #2141）**：生成设置里「思考」下面新增「思考长度上限」，填一个 token 数，模型想到上限时会收尾思考并直接作答；留空表示不限，和以前一样。请求里同时带上 Strata 的 `reasoning_budget_tokens` 和 llama-server 的 `thinking_budget_tokens`；思考关闭时不发送。这个上限只用于本应用的聊天请求，不会写进服务的共享默认参数。
- **对话里可以直接预览模型写的 HTML**：回答里的 ```` ```html ```` 代码块多了「代码 / 预览」切换，默认显示代码，点「预览」后才运行；回答还在生成时不能预览。预览在沙箱里运行：页面里的脚本可以执行，但不能联网、不能访问应用页面、Tauri 接口、本地存储或你的文件，也不能弹窗、提交表单或跳转主窗口。桌面版通过独立的 `strata-preview` 协议加载页面，并附带禁止所有网络请求的 CSP。预览可以重新运行、全屏查看，也可以另存为 `.html` 文件。

### English

- **"Free space unknown" on a Mac (user report, macOS 27)**: on a Mac, the "New engine location" and "Model files" rows under Get started → Check environment always said "Free space unknown", and the Storage location page and the pre-install disk check could not read free space either. macOS keeps its system volume "/" read-only and user folders live on the writable Data volume, but the app matched the folder against the mount list, found only "/", and decided the disk was read-only. macOS and Linux now ask the folder's own file system for free space and the read-only flag (`statvfs`, plus `statfs` for the real mount point on macOS); a folder that does not exist yet is measured on its nearest existing parent. Windows is unchanged.
- **First run on Mac / Linux got stuck at "Install Strata" (user report, macOS · M5 Pro)**: after "Start install" the log said "Strata source and private Python environment are ready; next, prepare a model", yet the guide stayed on step 2 saying "Strata files were found but runtime dependencies are not ready". Installing again did the same, and the step list would not move on to "Choose a model". On Mac and Linux the installer only created the private Python environment and checked pip; it never installed Strata's Python packages, while runtime detection requires `regex` and `jinja2` to import. So the task reported "ready" and detection kept saying "needs repair". Installation now installs the source's pinned `requirements.txt` into the private environment (pre-built wheels from the official PyPI only; the system and Homebrew Python are not touched), checks again afterwards, and reports a clear error instead of succeeding when something is still missing. Existing installs do not need a reinstall: pressing "Start install" once more adds the missing packages and moves on. Readiness is re-read as soon as the install finishes instead of on the next poll, and if the runtime still needs repair the guide shows the exact reason (for example which packages are missing). Windows installation already installed the packages and is unchanged.
- **Set a default experimental speed projection in the startup configuration (user request #104)**: Chat has long had a per-chat experimental projection switch, but a model's startup configuration had no matching entry under Default sampling, so it had to be edited in JSON. **Runtime configuration → Default sampling** now has **Default experimental speed projection** with On, Off and Use default. On and Off write JSON `true` / `false`; Use default removes `sampling.experimental_speed_projection` instead of forcing either. A configuration without the entry, or with `null`, shows Use default, and just opening the page does not rewrite the file. Values that are not booleans, such as `"false"`, `0` or `1`, are refused in both the graphical editor and JSON saves (Strata refuses to start with them). Saving changes only this entry and keeps other sampling settings, unknown fields and startup arguments as they were. The order of precedence is unchanged: the request's own value first, then the shared sampling settings, then the startup configuration default; Manager chat keeps sending its per-chat switch. The setting only takes effect when the engine has already loaded an experimental projection control vector, and Manager does not load or download one; restart the model after saving.
- **Windows AMD GPUs could not get the AMD engine (user report #103, RX 9070 XT)**: on a computer with only AMD graphics (an RX 9070 XT, gfx1201, plus a gfx1036 iGPU) the engine step failed three ways. First, a new runtime on Windows always got the CUDA 13 package when no engine was installed yet, and that engine cannot start there. Windows now reads the system's GPU list (`Win32_VideoController`) and maps the card name to its AMD architecture: with only AMD GPUs it installs the matching HIP package (RX 9000 / R9700: the RX 9070 package; RX 7000 / Strix Halo: the RDNA3 package); with an NVIDIA GPU, or when nothing is detected, it still uses CUDA 13. On both Linux and Windows an integrated GPU that no official package supports is ignored instead of forcing a manual choice. Second, the official HIP package downloaded and verified, then failed to unpack with "unknown runtime file: tuning/gfx1201-hipblaslt-100500.txt". That is the package's own hipBLASLt tuning table, and Manager's file allowlist was missing the `tuning/` folder; it is allowed now, and every file is still checked against the signed manifest. Third, upstream `setup.py` only reuses a HIP engine whose `BUILD.json` says `source: prebuilt`. The official 0.2 packages say something else, so the installer tried to download the retired `strata-windows-x64-hip.zip` and got a 404. The cause is in the upstream installer. Before model preparation on Windows, Manager now checks the official HIP engine in `engine/` (valid signed manifest, `BUILD.json` matching its listed digest), marks `source` as `prebuilt`, keeps the original value alongside, and the installer then uses it. Also fixed: **Copy diagnostics** and **Repair Python dependencies** failed on the desktop with `Command … not found`. The background service has had both for a long time, but the desktop app never registered them.
- **AMD GPUs now show GPU readings (user report #86, RX 7900 XTX)**: the engine's hardware sampling only reads NVIDIA, so GPU load, VRAM, temperature, power and PCIe always showed "–" on AMD cards. When the service runs on this computer and the engine reports no GPU readings at all, the manager now reads them from the AMD driver: ADLX from the Adrenalin driver (`System32\amdadlx64.dll`) on Windows, and the kernel amdgpu sysfs on Linux, with nothing extra to install. The Monitor page, Overview, the floating strip and the taskbar monitor show GPU load, VRAM, temperature and hotspot, power, core and memory clocks and fan speed; anything the driver does not provide shows "–" with "Not provided by the AMD driver". Readings the engine already reports are never changed, and NVIDIA machines look the same as before. The About page says the GPU readings come from the AMD driver.
- **A clearer "Choose a model" list, with clearly labelled community (uncensored) builds (user report)**: the model list in step 3 of the guide and on Download models is redesigned. Model names no longer wrap onto three lines: each row has two lines, the name and quantization first, then tags, memory need and download size. "Not measured yet" is replaced by an **estimated** generation speed for this machine, with its basis on hover; the details add the time to first token (4K prompt) and the memory/VRAM need, and name the reference machine and whether a figure is extrapolated. Every estimate comes from upstream Strata's own measurements of the same model and quantization (MAC.md, MODELS.md, QWEN36.md, pinned at commit 9de04cd), or is extrapolated from them by quantization size. Nothing is measured on this machine. A Mac whose memory cannot hold the whole model, such as 48 GB, now says so plainly: the engine streams the experts from the SSD, so it runs and does not fail, it is just slower (upstream measured 13.5–14.1 tok/s for Q2_0 on an M4 32 GB and 7.9 tok/s on an M1 Max 34 GB). A link to MAC.md is shown.
- A new **Official / Community · uncensored** switch sits above the list. Official stays the default, and recommendations still come only from official models. The community view ships three entries:
  - SC117's Qwen3.8-Flash-Next GSQ-RCO abliterated (Q2_0 / IQ2_XS / IQ3_XXS / IQ3_S, pinned revision, size and SHA-256 for every shard)
  - alesha-pro's refusal-direction control vector build
  - OrcaRouter IQ3_XXS

  Each community entry carries a "Community" badge, a link to its source repository at the pinned commit, and the risks: safety refusals are removed, the MTP draft head is not abliterated, and long-running agents may start refusing again. SC117 and alesha-pro download with one click through the existing task flow. The files are fetched at the pinned revision and each one is checked for size and SHA-256, then packed by the official installer with `--gguf-dir`. The install goes into its own `community/` data folder and gets a `strata-community-…json` configuration. It never overwrites the official configuration of the same size or the remembered data folder. Images use the official, SHA-256-checked projector. OrcaRouter keeps the existing ORCA import flow.
- **Community builds reuse official shards you already downloaded, and show the extra disk first**: a community file that is byte-identical to an official ISTA-DASLab shard (all of alesha-pro's shards, and the n-gram shard 2 every size shares) is taken from an official download already on this PC. Its size and SHA-256 are confirmed first (from the official verification mark, or by hashing it), then it is hard-linked, so there is no download and no extra disk. Across drives, where a hard link is impossible, it is copied locally and verified again; if nothing matches, the download runs as before. The official file is only read. Community builds still use their own data folder, and the details now state the estimated extra disk before you download: model files + a separate pack (2 GB, 40 GB for Q2_0) + the MTP draft layer up to 8 GB (reused when present), with reusable official shards listed separately.
- **Entries a Mac cannot run are greyed out with the reason**: Swift, Coder and Qwen3.6 are greyed out on Mac because the Metal engine does not run them. Official Unsloth is greyed out too: the upstream Mac installer the app drives takes only `--family qwen` at Q2_0 / IQ3_XXS / IQ3_S, and Unsloth's many-shard files need the `./setup.sh` repack for now (MAC.md). None of them is recommended there. OrcaRouter is unavailable on Mac because the Metal engine has no IQ3_XXS gemv kernel; the upstream PR is linked. alesha-pro on Mac says "the refusal-direction vector is not ported to the Mac engine, so it equals the official build". Quantizations the Mac installer does not accept (such as IQ2_XS) are marked too.
- **Automatic community discovery**: the community view uses the Hugging Face API to find GGUFs that Strata can run directly. To qualify, a build must:
  - use a quantization from the supported list
  - use a layout and family Strata supports (GSQ-RCO two-shard sets or Unsloth UD)
  - have complete, SHA-256-hashed shards
  - not be pruned or distilled

  On Mac only the Qwen and Unsloth families are kept. Results are cached for 24 hours and can be refreshed by hand. When offline, or when a request fails, the last cache or the built-in entries are shown and the page keeps working. Discovered entries are labelled "Community · unverified" and download with one click as well, pinned to the commit seen at discovery and checked against SHA-256. The desktop app allows only three read-only Hugging Face API request shapes.
- **App updates can use a GitHub mirror and fall back to the official source**: app updates used to come only from `github.com`, which is slow or fails on some networks in China. They now follow the engine download source setting: with GH Proxy, GHProxy or a custom `{url}` mirror selected, that mirror goes first and official GitHub is the fallback; with no mirror selected (official, a local ZIP or an invalid template), the official source and the built-in mirrors get one 3-second speed test each and are tried fastest first, with official GitHub last unless it won. A failed check, download or signature check moves on to the next source, ending at official GitHub. Mirrors only carry the bytes: the manifest must still point at the official GitHub release asset, the package is verified with the built-in public key as before, and a mirror must be HTTPS without credentials or a fragment. The update page shows the source in use and the fallback order. If a mirror reports no update and official GitHub cannot be reached, the app reports that it is up to date instead of showing an error.
- **Math in chat answers is typeset (following upstream Strata #3268)**: LaTeX in answers used to show as raw `$...$`. Inline `$...$` and `\(...\)` and display `$$...$$` and `\[...\]` are now drawn with KaTeX. KaTeX and its fonts ship with the app, need no network, and load only when an answer contains a formula, so chats without math are unaffected. Money is not mistaken for math ("costs $5 and $10" stays text), `\$` is a plain dollar sign, and code blocks and inline code are never searched; an unfinished formula (for example while streaming) shows as its source. KaTeX's `trust` stays off, so formulas cannot insert links or images.
- **Thinking budget (following upstream Strata #2141)**: Generation settings have a new **Thinking budget** under Thinking. Enter a number of tokens and the model wraps up its thinking at that point and answers; leave it blank for no limit, as before. Requests carry both Strata's `reasoning_budget_tokens` and llama-server's `thinking_budget_tokens`; nothing is sent while thinking is off. The budget applies to this app's chat requests only and is never saved as a shared service default.
- **Preview HTML from an answer in the chat**: ```` ```html ```` blocks in answers get a **Code / Preview** switch. Code is the default and nothing runs until you choose Preview, which is unavailable while the answer is still being written. The preview is sandboxed: its scripts run, but cannot reach the network, the app page, Tauri commands, local storage or your files, and cannot open popups, submit forms or navigate the main window. The desktop app loads the page from a separate `strata-preview` scheme with a CSP that blocks every network request. A preview can be run again, viewed full screen, or saved as an `.html` file.

## [0.2.12] - 2026-10-21

### 中文

- **macOS 安装包使用 Developer ID 签名并经 Apple 公证**：以前 Mac 上的 DMG 只有临时签名、没有公证，第一次打开会被 Gatekeeper 拦下，要右键打开或用 `xattr` 去掉隔离。现在 CI 用 Developer ID Application 证书、以硬化运行时签名应用和后台 `strata-supervisor`，用 App Store Connect API key 公证 `.app` 并 staple 公证票据，再把 DMG 换成装有这个已 staple 应用的版本，并用 Developer ID 签名（DMG 本身不单独公证，省下一次几十分钟的等待）。上传前用 `codesign`、`stapler validate` 和 `spctl` 检查；runner 联网出错（如 NSURLErrorDomain -1009）时每项重试 3 次、间隔 30 秒，仍连不上只给警告，而签名身份不对或 Apple 返回 Invalid/Rejected 一律失败。下载后双击 DMG、拖进「应用程序」即可直接打开。应用内更新照旧：Tauri 更新签名不受影响，更新包里的 `.app` 同样已签名和公证。从临时签名的旧版升级后，macOS 会把它当作签名身份不同的应用：第一次读取保存在钥匙串里的凭据时可能弹窗询问，选「始终允许」即可。没有证书的 fork 和外部 PR 构建仍回退为临时签名；本仓库可发布的构建缺少证书或公证凭据时直接失败。
- **Apple 公证慢时，先发 Windows/Linux，Mac 稍后自动补发（默认开启）**：CI 只把应用提交一次给 Apple 公证，最多等 30 分钟（可用仓库变量 `MACOS_NOTARIZATION_TIMEOUT` 调整）。按时通过就和平常一样五个安装包一起发布。还没通过时，这次发版先发 Windows、Linux 和 Server 包，`latest.json` 暂时不含 Mac，Release 说明会注明 Mac 正在公证。新的 `macos-notarize-followup.yml` 每 30 分钟查询一次，Apple 通过后给应用 staple 票据，把 CI 的 DMG 换成装有已 staple 应用的版本并重新用 Developer ID 签名，校验、加更新签名后，把 DMG 和 `.app.tar.gz` 补传到同一个 Release，再把 Mac 加进 `latest.json`。未公证的 Mac 包永远不会发布。补发完成前，Mac 上检查更新会提示找不到本平台的更新，不会安装任何东西。要关闭，把仓库变量 `MACOS_RELEASE_MODE` 设为 `include`、`MACOS_NOTARIZATION` 设为 `wait`。
- **PR 不再提交 Apple 公证**：PR 的检查（包括 `release/*` 和 `full-ci` PR）只签名、不再把应用提交给 Apple；推到 main 时只有改了版本号、还没发版的提交才公证，版本号没变就只签名。发版用的构建照常签名、公证并 staple；只签名的构建永远不会作为 Mac 安装包发布，发版时会在 tag 上重新构建并公证。

### English

- **macOS packages are signed with a Developer ID and notarized by Apple**: the Mac DMG used to be ad-hoc signed and un-notarized, so Gatekeeper blocked the first launch and you had to open it from the context menu or remove quarantine with `xattr`. CI now signs the app and the `strata-supervisor` background process with a Developer ID Application certificate and the hardened runtime, notarizes the `.app` with an App Store Connect API key and staples the ticket. It then rebuilds the DMG around the stapled app and signs the DMG with the Developer ID; the DMG itself is not notarized separately, which saves another wait that can take tens of minutes. Before uploading, CI checks everything with `codesign`, `stapler validate` and `spctl`. Runner network errors (such as NSURLErrorDomain -1009) are retried 3 times, 30 seconds apart, and only warn if Apple is still unreachable. A wrong signing identity or an Invalid/Rejected result from Apple always fails. Open the DMG, drag the app to Applications and open it normally. In-app updates work as before: the Tauri update signature is unaffected, and the `.app` inside the update archive is signed and notarized too. After upgrading from an ad-hoc signed build, macOS treats the app as a different signing identity, so the first read of credentials saved in the Keychain may ask for permission; choose "Always Allow". Fork and external PR builds without the certificate still fall back to ad-hoc signing; release-capable builds in this repository fail if the certificate or notarization credentials are missing.
- **When Apple notarization is slow, Windows/Linux ship first and macOS follows automatically (on by default)**: CI submits the app to Apple once and waits up to 30 minutes (adjust with the repository variable `MACOS_NOTARIZATION_TIMEOUT`). If Apple accepts in time, all five installers are published together as usual. If not, the release publishes Windows, Linux and the server packages first, leaves macOS out of `latest.json` for now, and its notes say macOS is being notarized. The new `macos-notarize-followup.yml` checks every 30 minutes. Once Apple accepts, it staples the app, rebuilds the CI DMG around it and signs the DMG with the Developer ID again. After verifying and update-signing both files, it adds the DMG and `.app.tar.gz` to the same release, then adds macOS to `latest.json`. Un-notarized macOS packages are never published. Until the follow-up finishes, update checks on a Mac report that no update exists for this platform and install nothing. To turn this off, set the repository variables `MACOS_RELEASE_MODE` to `include` and `MACOS_NOTARIZATION` to `wait`.
- **Pull requests no longer submit to Apple notarization**: PR checks, including `release/*` and `full-ci` PRs, sign the app but no longer submit it to Apple. A push to main is notarized only when it bumps to a version that has not been released yet; otherwise it is signed only. Release builds are still signed, notarized and stapled. A signed-only build is never published as the Mac package: the release rebuilds and notarizes on the tag instead.

## [0.2.11] - 2026-10-20

### 中文

- **苹果芯片 Mac 能识别显卡了（用户反馈，M5 Pro）**：以前在 Mac 上只用 `nvidia-smi` 找显卡，Apple 芯片的 GPU 永远找不到，环境检查一直提示「未检测到显卡，生成会很慢」，运行环境页和「我的模型」也显示「未实测」。现在 macOS 上会读 `system_profiler SPDisplaysDataType` 和 IOKit 的 `IOAccelerator`（不需要管理员权限），显示芯片名、GPU 核数和 Metal 版本，例如「Apple M5 Pro · Metal 4 · 20 核 GPU」。按厂商识别，不维护芯片型号列表，以后的 M6、Ultra 等新芯片也能认出。Apple 芯片的 GPU 和系统共用统一内存，所以显示为「统一内存 48 GB（与系统共用），GPU 最多可用约 36 GB」；其中 GPU 可用量读 Metal 的 `recommendedMaxWorkingSetSize`（与 Strata 引擎相同），读不到时按 macOS 默认比例估算。模型推荐和「是否放得下」只按内存计算，不会把统一内存再当作显存加一次。服务运行时，总览的 GPU 卡片把「显存」改称「GPU 可用」，PCIe 链路改为「片上 · 统一内存」。Intel Mac 现在也会显示显卡名称，提示仍是「不是 NVIDIA 显卡」；没有 Metal 的虚拟机显卡会提示可能很慢。诊断信息里也会写出 GPU 核数、Metal 版本和统一内存。
- **macOS 一键安装 Python（用户反馈）**：在 Mac 上，引导页会提示「需要 Python 3.10+（含 venv）」，自动安装也会因为同样的原因失败。原因是 macOS 自带的 `/usr/bin/python3` 一直是 3.9，而 Strata 需要 3.10 或更高版本。以前 Windows 会自动下载 Python，Mac 和 Linux 却只能自己装。现在，在出现这条提示的地方（引导页「检查运行环境」和「安装 Strata」、Strata 页的安装卡片）会多出「一键安装 Python」：把官方 python-build-standalone 构建的 CPython 3.12.15（和 Strata 上游 `setup.sh` 用的是同一个构建）装到应用目录，安装时显示下载进度，可以取消，装好后显示「已就绪」，之后再安装 Strata 会自动用它。整个过程不需要管理员权限，不修改 PATH，也不碰系统或 Homebrew 的 Python。下载可以选择 GitHub 或 GitHub 代理（GH Proxy / GHProxy；如果引擎包已经选了代理，这里会默认沿用），但不论从哪里下载，都要和官方发布的字节数、SHA-256 完全一致才会解包。解包时会逐个检查文件：路径不能越界，链接只能指向包内，权限位会去掉特殊位。支持 Apple 芯片和 Intel Mac，以及 glibc 的 Linux（x86_64 / aarch64）；Windows 仍使用原来的 python.org 私有安装。
- **macOS 使用原生窗口按钮和菜单（用户反馈）**：在 Mac 上，窗口右上角一直显示 Windows 风格的「最小化 / 最大化 / 关闭」三个按钮。现在 Mac 上改为系统原生的红黄绿三个按钮，位于左上角，与标题栏垂直居中；右上角那组按钮在 Mac 上不再显示。左侧品牌区和侧栏会给它们留出位置，侧栏收起时也不会被挡住；进入全屏后系统会隐藏这三个按钮，标题栏恢复原来的布局。标题栏仍可拖动窗口，双击标题栏会缩放窗口。同时新增中文 / 英文的原生菜单栏：「编辑」菜单让 Cmd+C / Cmd+V / Cmd+X / Cmd+Z / Cmd+A 在输入框里正常工作；Cmd+Q 退出界面（与托盘菜单里的「退出」相同，后台服务保持运行），Cmd+W 关闭窗口（按「关闭窗口时」设置隐藏到菜单栏图标或弹出确认），Cmd+M 最小化，Cmd+H 隐藏；窗口隐藏后点 Dock 图标会重新打开。Windows 和 Linux 的标题栏不变。
- **可以选择 Strata 版本，包括降级，并可固定版本（用户反馈）**：以前只能更新到最新版本。现在 Strata 页新增“安装指定版本”：列出上游所有版本（标出当前、最新和预发布，本平台没有安装包的不可选），选中后按升级、降级或重新安装确认。安装走与更新相同的流程：0.2 起的版本验证签名更新清单并要求清单版本与所选版本一致，旧版 ZIP 按 GitHub 的 SHA256 校验，之后试启动，失败自动恢复原版本；只有明确选择了版本时才允许降级。降级前会提示旧引擎可能不支持新模型或参数。勾选“固定在 {版本}，不再提示更新”后，比它新的版本不再弹出更新提示，仍可手动选择任何版本。旧后台不认识“安装指定版本”时会直接报错，不会改装最新版本。
- **浮条「收起到系统托盘」改为「收起到任务栏监控」，删除「托盘监控」图标（用户反馈）**：以前在浮条右键选「收起到系统托盘」，会在通知区多出第二个图标——「托盘监控」，用像素小字显示当前速度，右键菜单里还有「关闭托盘监控」；设置页「更多设置」里的「普通托盘图标」开关控制的也是它。现在这个图标连同它的代码、开关和文字全部删除。Windows 上浮条右键菜单改为「收起到任务栏监控」：浮条隐藏，由任务栏监控在任务栏上接着显示实时读数，并记住到下次启动；要换回浮条，在任务栏监控右键选「切换为桌面浮条」。其他系统没有任务栏监控，菜单里不再出现这一项。系统托盘只保留一个普通应用图标，不显示读数。以前打开过「普通托盘图标」的设置会在升级后自动移除，不会自动打开任务栏监控；需要时在「任务栏监控」设置里打开即可。
- **引擎和模型可以放到其他磁盘（用户反馈：「只能放 C 盘」）**：以前模型保存位置只能看、不能改（「模型下载配置」里的「选择其他目录」其实是换一个 Strata 运行环境），引擎固定装在 C 盘的应用数据目录下，首次向导里也只写着「应用数据目录」。现在 Strata 页新增「存储位置」，首次向导的「检查环境」和「下载模型」页顶部也都能直接更改：显示当前路径、已用大小和所在磁盘剩余空间，用系统文件夹选择器选任意磁盘，并先检查目录可写、路径不超过 120 个字符、不是符号链接。更改模型位置时可以选「把已有模型移动过去」：先复制到新位置并逐字节核对 SHA-256，再改写模型配置里的路径、写入 Strata 的 `data_dir`，最后才删除旧文件；同盘直接移动文件夹。复制、核对或改写任一步失败或被取消，配置和设置都会还原，旧文件保留不动。移动有进度条，可以取消，期间不能启动模型。也可以选「只让新下载使用新位置」。「新引擎安装位置」只影响之后安装的引擎，已装好的引擎不搬动。没改过的用户默认位置不变。「模型下载配置」里原来的按钮改名为「选择其他 Strata 目录」，并新增「更改保存位置…」。

### English

- **Apple Silicon Macs now show their GPU (user report, M5 Pro)**: the app only looked for GPUs with `nvidia-smi`, so a Mac's Apple GPU was never found. The environment check always warned "No GPU detected; generation will be slow", and the Environment and My models pages showed "Not measured". On macOS the app now reads `system_profiler SPDisplaysDataType` and IOKit's `IOAccelerator` (no admin rights needed) and shows the chip, GPU core count and Metal version, for example "Apple M5 Pro · Metal 4 · 20-core GPU". Detection goes by vendor rather than a list of chip names, so later chips (M6, Ultra and so on) are recognized too. Apple GPUs share unified memory with the system, so the app shows "Shares 48 GB unified memory with the system; the GPU can use about 36 GB". The GPU share comes from Metal's `recommendedMaxWorkingSetSize`, the same figure the Strata engine uses, and is estimated from the macOS default ratio when Metal can't be asked. Model recommendations and fit estimates count memory once and never add unified memory again as VRAM. While the service runs, the Overview GPU card says "GPU budget" instead of "VRAM" and "On-chip · unified memory" instead of a PCIe link. Intel Macs now show their GPU names and still get the "Not an NVIDIA GPU" note; a virtual machine's GPU without Metal gets a "may be slow" warning. Support diagnostics list GPU cores, Metal version and unified memory.
- **One-click Python on macOS (user report)**: on a Mac the guide said "Python 3.10+ with venv is required", and automatic installation failed for the same reason. macOS still ships Python 3.9 as `/usr/bin/python3`, while Strata needs 3.10 or newer. Windows already downloaded Python automatically, but Mac and Linux users had to install it themselves. Wherever that message appears (the guide's environment check and Strata install step, and the install card on the Strata page) there is now "Install Python". It puts CPython 3.12.15 from the official python-build-standalone build (the same build upstream Strata's `setup.sh` uses) into the app folder, shows download progress, can be cancelled, and reports when it is ready; the next Strata installation uses it automatically. It needs no administrator rights, leaves PATH alone and never touches the system or Homebrew Python. You can download from GitHub or a GitHub proxy (GH Proxy / GHProxy; an engine package proxy you already chose is used by default). Whatever the source, the file must match the official byte count and SHA-256 exactly before it is unpacked. Unpacking checks every entry: paths must stay inside, links may only point within the package, and special permission bits are removed. Apple silicon and Intel Macs are supported, as is glibc Linux (x86_64 / aarch64); Windows keeps its existing private python.org install.
- **macOS uses native window buttons and menus (user report)**: on a Mac the window still showed Windows-style minimize / maximize / close buttons in the top-right corner. Macs now get the system's red, yellow and green buttons in the top-left corner, vertically centred in the header, and the custom buttons are gone there. The brand area and the sidebar leave room for them, including when the sidebar is collapsed; in full screen macOS hides the buttons and the header returns to its usual layout. The header still drags the window, and double-clicking it zooms. A native menu bar (Chinese or English) is added too: the Edit menu makes Cmd+C / Cmd+V / Cmd+X / Cmd+Z / Cmd+A work in text fields; Cmd+Q quits the interface (like "Quit" in the tray menu, background services keep running), Cmd+W closes the window (hiding it to the menu bar icon or asking first, per the close setting), Cmd+M minimizes and Cmd+H hides; clicking the Dock icon brings a hidden window back. The Windows and Linux title bar is unchanged.
- **Choose a Strata version, including a downgrade, and pin it (user request)**: updates used to go to the latest release only. The Strata page now has **Install a specific version**: it lists every upstream release (marked current, latest and pre-release; versions without a package for this platform cannot be chosen) and confirms the choice as an upgrade, downgrade or reinstall. Installation uses the same path as updates: from 0.2 on the signed update feed is verified and its version must equal the chosen one, legacy ZIPs are checked against GitHub's SHA256, then the engine gets a trial start and the previous version is restored if it fails; a downgrade is allowed only for an explicitly chosen version. Before a downgrade the dialog warns that an older engine may not support newer models or options. With **Stay on {version} and stop update prompts** checked, newer releases no longer prompt for an update, and any version can still be chosen by hand. An older backend that does not know "install a chosen version" reports an error instead of installing the latest release.
- **The strip's "Move to system tray" is now "Move to taskbar monitor", and the "tray monitor" icon is gone (user report)**: choosing "Move to system tray" in the strip's menu used to add a second notification-area icon, the tray monitor, which drew the current speed in tiny pixel digits and had a "Close tray monitor" item; the "Standard tray icon" switch under "More settings" controlled the same icon. That icon is removed together with its code, switch and text. On Windows the strip's menu now offers "Move to taskbar monitor": the strip hides, the taskbar monitor carries on showing the live readings on the taskbar, and this is remembered for the next launch; choose "Switch to desktop strip" in the taskbar monitor's menu to go back. Other systems have no taskbar monitor and no longer show the entry. The system tray keeps a single plain app icon with no readings. An old "Standard tray icon" setting is dropped on upgrade and does not turn the taskbar monitor on by itself; switch it on under "Taskbar monitor" if you want it.
- **Engines and models can go on another drive (user report: "they can only go on C:")**: the model location used to be read-only (the "Choose another folder" button in Model download settings actually picked another Strata runtime), engines were always installed in the app data folder on C:, and the first-run guide only said "App data directory". The Strata page now has **Storage locations**, and the first-run guide's environment check and the top of Download models can change it too: each shows the current path, the space used and the free space on its drive, opens the system folder picker for any drive, and first checks that the folder is writable, at most 120 characters and not a link. When changing the model location you can choose "Move my existing models there": files are copied to the new folder and verified with SHA-256, the paths in model configurations are rewritten and Strata's `data_dir` is saved, and only then are the old files deleted; on the same drive the folders are moved in place. If copying, verifying or rewriting fails or is cancelled, configurations and the setting are restored and the old files stay. The move shows progress, can be cancelled, and blocks model starts while it runs. "Use the new location for new downloads only" is also offered. **New engine install location** applies to engines installed from now on; installed engines are not moved. Defaults are unchanged for anyone who does not change them. In Model download settings the old button is renamed "Choose another Strata folder", and a "Change location…" button is added.

## [0.2.10] - 2026-10-20

### 中文

- **一键提速支持 Strata 0.2.0（用户反馈，RTX 4080 Super）**：在 Strata 0.2.0（引擎 0.1.45.3）上打开「参数调优 → 一键提速」，会显示「测量没有完成：服务观察器版本、心跳或持久化状态不完整，保留当前服务」。原因是 0.2.0 给服务端的 `_json` 新增了 `retry_after` 参数，统计观察器的结构检查不认识这个签名，于是整体停用。观察器一停，一键提速、完整场景验收和运行中原地更新都没法安全地暂停请求，API 使用统计也会中断。现在观察器会把 `retry_after` 原样转发给上游，并已把 0.2.0 的 `serve/server.py` 和 `serve/mcp.py` 加入审核清单。上游 MockEngine 的 36 项 HTTP 合同测试全部通过，没有跳过；0.1.43.1 和 0.1.44.1 也重新跑过。已在用 0.2.0 的服务更新 Manager 后需要重启一次。
- **一键提速失败提示说清原因和做法**：观察器检查失败时，不再只显示一句笼统的报错，而是分别说明是哪种情况（版本不在兼容列表、观察器没有运行、心跳超时、数据库写不进去、观察器没有接管服务）以及该怎么做（更新 Manager、重启模型服务、检查磁盘空间），中英文等 10 种语言都已翻译。
- **打开页面不再把以前的失败当成当前报错**：打开页面之前就已失败的测量，改为灰色的「上次测量（时间）没有完成」，附上原因，可以点「不再显示」关掉。只有本次打开页面后发生的失败才显示为红色报错。旧版本留下的那条笼统报错会改成解释：常见原因是旧版 Manager 还不兼容这个 Strata 版本。
- **任务栏监控：生成与预填充上下叠放，更窄**：同时选中「生成速度」和「预填充速度」时，两项合成一列，上行是生成（星形小图标），下行是预填充（箭头小图标），各自保持原来的颜色，不再占两列、也不再显示「生成 / 预填充」文字标签。默认布局在 100% 缩放下从 134 px 缩到 87 px（150% 下从 199 px 缩到 131 px）。只选其中一项时保持原来「数字在上、标签在下」的样式。两个速度本来就不会同时有数值：生成只在生成中显示，预填充只在读取提示词时显示，另一行显示「—」。
- **任务栏监控：新增「上下文」圆环**：「圆环显示」新增「上下文」选项（设置页和任务栏右键菜单都有）：显示当前请求（空闲时为上一次请求）的输入加输出 Token 占模型最大上下文的比例，数据与概览页的「上下文」仪表相同；读不到时圆环留空。圆环用新的青色，深浅色任务栏上对比度都不低于 4.5:1，也可以在「颜色」里自定义。
- **任务栏监控：字体更细**：数字、单位和圆环中的数字由粗体改为常规字重，标签保持常规字重，看起来更接近系统时钟。
- **任务栏监控：右键菜单清晰、悬停有高亮、子菜单悬停即展开**：右键菜单一直是系统原生菜单，但宿主进程没有声明 DPI 感知，菜单在 125% / 150% 缩放下被系统按位图拉伸，看起来发虚；菜单的所属窗口又是不可激活的工具窗口，无法成为前台窗口，导致悬停没有高亮、子菜单要点击才打开。现在菜单在按显示器 DPI 感知（Per-Monitor V2）的独立隐藏窗口里创建和弹出，弹出前先切到前台，关闭后按系统要求发送 `WM_NULL`，因此文字清晰、悬停高亮、子菜单悬停展开、点外面即关闭，深浅色跟随任务栏。菜单内容不变（含新的「上下文占用」圆环选项）。

### English

- **One-click speed-up works with Strata 0.2.0 (user report, RTX 4080 Super)**: on Strata 0.2.0 (engine 0.1.45.3), "Tuning → One-click speed-up" showed "The measurement did not finish: 服务观察器版本、心跳或持久化状态不完整，保留当前服务". The cause: 0.2.0 adds a `retry_after` parameter to the server's `_json`, the usage observer's structural check did not recognize that signature, and the observer turned itself off. With the observer off, one-click speed-up, scenario verification and in-place updates of a running service cannot safely pause requests, and API usage statistics stop. The observer now passes `retry_after` through to upstream unchanged, and the 0.2.0 `serve/server.py` and `serve/mcp.py` are on the reviewed list. All 36 upstream MockEngine HTTP contract tests pass with no skips; 0.1.43.1 and 0.1.44.1 were re-run too. A service already running 0.2.0 needs one restart after updating Manager.
- **Speed-up failures say what is wrong and what to do**: when the observer check fails, you no longer get one vague message. It says which case applies (version not on the compatibility list, observer not running, no heartbeat, database not writable, observer not attached) and what to do (update Manager, restart the model service, check disk space), in all 10 interface languages.
- **Old failures are no longer shown as current errors**: a measurement that failed before the page was opened now appears as a grey "The last measurement (time) did not finish" with the reason, and can be dismissed. Only failures from this visit are red. The vague message left by older versions is replaced by an explanation: usually an older Manager did not support that Strata version yet.
- **Taskbar monitor: generation and prefill stack, narrower**: with both "Generation speed" and "Prefill speed" selected, they now share one column: generation on top (spark icon) and prefill below (arrow icon), each in its own colour, without the "Gen / Prefill" captions. The default layout shrinks from 134 px to 87 px at 100 % scaling (199 px to 131 px at 150 %). With only one of them selected the number-over-label column stays as before. The two speeds never have values at the same time anyway: generation shows while generating, prefill while reading the prompt, and the other line shows "—".
- **Taskbar monitor: new "Context" ring**: "Ring shows" gains a "Context" option (in Settings and in the taskbar right-click menu). It shows the input plus output tokens of the current request (the last one when idle) as a share of the model's maximum context, from the same data as the overview "Context" gauge; the ring stays empty when unknown. It uses a new teal with at least 4.5:1 contrast on light and dark taskbars and can be customised under "Colors".
- **Taskbar monitor: lighter text**: numbers, units and the ring value now use the regular weight instead of bold; labels stay regular, closer to the system clock.
- **Taskbar monitor: crisp right-click menu with hover highlight and hover-open submenus**: the menu was always the native Windows menu, but the host process declared no DPI awareness, so at 125 % / 150 % Windows bitmap-stretched it and it looked blurry; and its owner was a non-activatable tool window that could not become the foreground window, so items did not highlight on hover and submenus opened only on click. The menu is now created and tracked from a separate hidden, per-monitor-v2 DPI-aware owner window that is brought to the foreground first, with the documented `WM_NULL` afterwards: crisp text, hover highlight, submenus open on hover, an outside click closes it, and light/dark follows the taskbar. The items are unchanged (including the new "Context usage" ring option).

## [0.2.9] - 2026-10-20

### 中文

- **Linux 官方预编译引擎**：Linux x86_64（桌面版与无头 Server）现在也能从签名 feed 安装和更新官方引擎包：CUDA 13、CUDA 12、AMD HIP RX 9000 / R9700、AMD HIP RX 7000、AMD HIP Strix Halo。校验与 Windows 完全相同：feed Ed25519 签名、渠道、有效期和序号，整包 SHA256，安全解包，再按包内签名清单 `engine-component.json` 逐个核对文件。「自动匹配」会先看已安装引擎的 `BUILD.json`（兼容 Linux 包没有 `backend`、只有 `variant` 如 `halo` 的写法），没有引擎时按检测到的显卡选包：NVIDIA 读取驱动版本和计算能力（`nvidia-smi`，退而读 `/proc/driver/nvidia/version`），优先 CUDA 13，驱动低于 feed 要求时改选 CUDA 12 或提示升级驱动；AMD 读取 `gfx` 架构（KFD 拓扑，退而用 `rocminfo`）。同时检测到 NVIDIA 与 AMD、未检测到显卡或有多个包都合适时，不猜测，提示在「官方更新包」中手动选择，并在界面上显示匹配理由。解包后保留可执行权限；Linux 的 `.venv` 缺少新版依赖时会自动补装。源码安装方式不变；首次安装仍走源码方式，之后的版本更新使用官方预编译引擎。
- **试启动与自动回滚**：安装或更新引擎后，先用新引擎试启动（`strata --version`，加载包内库目录），再重启服务并做健康检查；任一步未通过都会自动恢复原来的引擎和程序文件，模型和配置不受影响，并重启原服务。原版本在试启动通过前一直保留。Strata 页面会显示「新引擎试启动未通过，已自动回滚」、恢复到的版本和具体原因；更新确认窗口会提前说明这一机制。
- **概览：模型名称统一、加载时不再满屏报错（小红书用户反馈，2× RTX 2080 Ti）**：
  - 上方启动卡和下方运行卡现在都显示你选中的模型名。配置里的 `model_name`（客户端调用 API 时填写的名称）作为「API 模型名」小字显示在旁边。以前下方大标题用的是 `model_name`，看起来像启动了另一个模型。
  - 修复启动日志里混进上一次运行记录的问题。上游以追加方式写引擎日志，Manager 之前会把文件末尾的旧内容（上次的请求统计，如 `missed experts skipped`、`prompt … tokens`）当成本次启动输出显示。现在只显示本次启动之后写入的内容。
  - 冷启动期间，接口还没打开或引擎忙时偶尔失败的轮询不再显示成红色报错：启动进行中、进程启动后 2 分钟内、以及 `/health` 报告模型仍在加载时，状态和指标的连接失败会被隐藏；超过这段时间仍然失败才提示。
  - 启动卡里的「引擎输出」默认收起，只在标题行显示最新一行；展开后注明这是加载进度和统计，不是报错。真正的错误行（Traceback、`…Error:`、显存不足、fatal 等）标红，并自动展开。
  - 运行卡新增「启动参数」按钮，直接打开当前模型的启动参数页（上下文长度、显卡分配、完整引擎参数列表、完整 JSON 编辑，保存前自动备份，可「保存并重启当前模型」）。
- **Strata 引擎下载与更新进度改为易读格式**：以前进度显示原始字节数（如 `1320702444 / 2254857830 字节`），现在显示为 `下载进度：1.23 GiB / 2.10 GiB（58%）· 12.4 MiB/s`，带百分比和下载速度。断点续传、重试、SHA256 校验通过、本地引擎包读取、官方同版本源码下载等提示也都改用 KiB / MiB / GiB。更新弹窗「包信息」里的精确字节数保持不变。

### English

- **Linux prebuilt engines**: Linux x86_64 (desktop and the headless Server) can now install and update the official engine packages from the signed feed: CUDA 13, CUDA 12, AMD HIP RX 9000 / R9700, AMD HIP RX 7000 and AMD HIP Strix Halo. Verification matches Windows exactly: the feed's Ed25519 signature, channel, expiry and sequence, the package SHA256, safe extraction, then every file against the signed `engine-component.json` manifest. Automatic matching reads the installed engine's `BUILD.json` first (including Linux builds that carry `variant`, such as `halo`, instead of `backend`). Without an engine it picks by the detected GPU: for NVIDIA it reads the driver and compute capability (`nvidia-smi`, falling back to `/proc/driver/nvidia/version`), prefers CUDA 13, and switches to CUDA 12 or asks for a driver update when the driver is older than the feed requires; for AMD it reads the `gfx` target (KFD topology, falling back to `rocminfo`). When both vendors or no GPU are found, or several packages fit, it does not guess: it asks you to choose under "Official update package" and shows why. Executable permissions survive extraction, and a Linux `.venv` missing new requirements is completed automatically. The source install is unchanged; first installs still build from source, and later version updates use the official prebuilt engine.
- **Trial start and automatic rollback**: after an engine install or update, Manager first trial-starts the new engine (`strata --version` with the package's library folders), then restarts services and checks their health. If any step fails, the previous engine and program files are restored automatically, models and settings stay untouched, and the previous services restart. The previous version is kept until the trial passes. The Strata page shows "The new engine failed its trial start and was rolled back", the restored version and the exact reason; the update confirmation explains this in advance.
- **Overview: one model name, no wall of errors while loading (Xiaohongshu feedback, 2× RTX 2080 Ti)**:
  - The startup card and the running card now both show the model you picked. The configuration's `model_name` (the name clients send to the API) appears next to it as a small "API model name" detail. The running card used to put `model_name` in the headline, which looked like a different model had started.
  - Fixed old runs leaking into the startup log. Upstream appends to the engine log, and Manager showed the end of the file, including the previous run's per-request statistics (`missed experts skipped`, `prompt … tokens`), as this start's output. Only lines written after this start are shown now.
  - During a cold start, polls that fail because the API port is not open yet or the engine is busy are no longer shown as red errors. Health and metrics failures are hidden while a start is pending, for 2 minutes after the process starts, and (metrics) while `/health` reports the model is still loading; failures that last longer are shown.
  - The startup card's "Engine output" is collapsed by default with only the latest line in its header; expanded, it notes that these are load progress and statistics, not errors. Real error lines (Traceback, `…Error:`, out of memory, fatal) are red and expand the panel automatically.
  - The running card has a new "Startup parameters" button that opens the current model's startup parameters (context length, GPU split, the full engine argument list and the full JSON editor; saves are backed up, and "Save and restart current model" applies them).
- **Readable Strata engine download and update progress**: progress used to show raw byte counts (e.g. `1320702444 / 2254857830 字节`). It now reads like `下载进度：1.23 GiB / 2.10 GiB（58%）· 12.4 MiB/s`, with percent and download speed. Resume, retry, SHA256-verified, local engine package and same-version source download messages also use KiB / MiB / GiB. Exact byte counts under "Package details" in the update dialog are unchanged.

## [0.2.8] - 2026-10-19

### 中文

- **支持 Strata 0.2.0**：上游 0.2.0 不再发布 `strata-windows-x64*.zip`，改为签名 feed（`strata-feed.json`）加按显卡分开的 `strata-engine-<版本>-windows-x86_64-<类型>.tar.gz` 引擎包。Manager 现在会识别 `v0.2.0-beta` 这类预发布版本号，校验 feed 的 Ed25519 签名、渠道、有效期和序号（不接受回放旧 feed），只提供 feed 与 GitHub 发布资产在长度和 SHA256 上都一致的 Windows 包：CUDA 13、CUDA 12、AMD HIP RX 9000 / R9700、AMD HIP RX 7000 / Strix Halo。下载后先核对整包 SHA256，再安全解包 tar.gz（只接受普通文件，拒绝链接、路径穿越和大小写冲突），最后用包内签名清单 `engine-component.json` 逐个核对文件和 SHA256，多一个或少一个文件都不安装。同版本源码会带上 0.2.0 服务启动所需的 `strata_control`；依赖只减少时（0.2.0 移除了 cmake / ninja）可原地更新。0.2.0 的 CUDA 包已自带 cuBLAS，新安装不再额外下载 CUDA 运行库。旧版多显卡 HIP 引擎需在更新时手动选择对应的 AMD 包。本地文件可选 `.tar.gz` 或旧版 `.zip`；旧版 ZIP 发布的安装与更新不变。尚未在真实 NVIDIA / AMD 硬件上做完整安装验收。

### English

- **Supports Strata 0.2.0**: upstream 0.2.0 no longer publishes `strata-windows-x64*.zip`; it ships a signed feed (`strata-feed.json`) and per-GPU `strata-engine-<version>-windows-x86_64-<type>.tar.gz` engine packages. Manager now accepts pre-release versions such as `v0.2.0-beta`, verifies the feed's Ed25519 signature, channel, expiry and sequence (an older feed cannot be replayed), and offers only Windows packages whose size and SHA256 agree between the feed and the GitHub release assets: CUDA 13, CUDA 12, AMD HIP RX 9000 / R9700 and AMD HIP RX 7000 / Strix Halo. After download it checks the package SHA256, extracts the tar.gz safely (regular files only; links, path traversal and case collisions are refused) and then checks every file and its SHA256 against the signed `engine-component.json` manifest inside the package; one extra or missing file stops the install. The same-version source now keeps `strata_control`, which the 0.2.0 server needs; an update whose Python requirements only shrink (0.2.0 dropped cmake / ninja) is applied in place. 0.2.0 CUDA packages bundle cuBLAS, so new installs no longer download the CUDA runtime wheels. An older multi-GPU HIP engine asks you to choose the matching AMD package. Local files can be `.tar.gz` or legacy `.zip`; installing and updating from earlier ZIP releases is unchanged. A full install on real NVIDIA / AMD hardware has not been validated yet.

## [0.2.7] - 2026-10-19

### 中文

- **无头 Server 实验版（#6 P0/P1）**：新增 `strata-manager-server`（axum），默认 `127.0.0.1:8787`，首次运行生成 Bearer 令牌；`POST /api/v1/rpc` 对接 `RuntimeState::dispatch`，可托管同一套 Web 前端。浏览器侧增加 server 传输与令牌门禁；文件选择改为服务器路径输入；隐藏托盘、悬浮监控与桌面自动更新器。附 systemd unit、`scripts/package-server.sh` 与 `docs/SERVER.md`。CI 增加 server crate 测试与 Linux 打包产物；发布资产在原 11 项之外增加 `Strata.Manager.Server_<ver>_amd64.tar.gz` / `.deb`（共 13 项，仍无 `SHA256SUMS`，Server 包不进 updater）。
- **macOS Metal 引擎预制包（#53 第二期 a）**：在 Apple Silicon 上可下载并校验上游 `strata-engine-*-macos-arm64-metal.tar.gz`（钉死 v0.2.0-beta 资产名与 SHA256，应用内校验，不附带 SHA256SUMS），解包到 `engine/`；也支持选用本地 `.tar.gz` 或已有 Strata/`engine`、`build-metal` 目录。Mac 上不提供 Windows/Linux 引擎包；模型目录隐藏上游未在 Metal 验收的 Qwen3.6 / Swift / Coder；默认 `--spec 2`，不开放 PC `--calibrate` 与 `--parallel`。`./setup.sh` 源码构建仍为手动提示，真机推理验收待进行。
- **任务栏监控（Windows，#71）**：「监控设置 → 任务栏监控（Windows）」新增开关，默认关闭。开启后在主屏任务栏通知区左侧嵌入一个小部件：圆环显示 GPU 负载（可改为显存占用或不显示），旁边每项指标一列：上方是加粗数值和小号单位（如「21.3 t/s」），下方是灰色短标签（生成、预填充、GPU、显存、温度）。每项指标有自己的颜色（生成绿、预填充蓝、GPU 橙、显存紫），GPU 温度按数值变色（低于 60℃ 绿、60–80℃ 琥珀、高于 80℃ 红）；深浅两套配色在 Win11 浅色和深色任务栏上的对比度都不低于 4.5:1。圆环用所选指标的颜色，右下角小圆点表示服务状态。数字紧凑显示（3.2k，100 以上不带小数），每列宽度固定，数值变化时不会左右跳动；默认内容在 100% 缩放下宽 134 px。「颜色」区可为生成、预填充、GPU、显存、温度分别设置自定义颜色（色块 + 8 个在深浅任务栏上都清晰的预设色 + 自定义取色，可一键恢复默认）；自定义颜色在深浅两种任务栏上都使用，对比度不足时给出提示，自定义温度颜色会取代按温度变色；服务状态圆点颜色不可改。任务栏右键菜单新增「自定义颜色…」，直接打开设置页的颜色区。还可加入 GPU 负载、显存、GPU 温度、服务状态，宽度随所选内容变化。小部件由独立的原生 Win32 辅助进程绘制（不使用 WebView），每秒最多刷新一次，数值不变时不重绘；文字颜色跟随任务栏深浅色，按 DPI 缩放；任务栏自动隐藏、全屏应用、通知区变宽和 Explorer 重启时会跟随或重新挂载，放不下时回到桌面浮条并说明原因。左键打开 Strata Manager，不抢焦点、不出现在 Alt-Tab；右键菜单可「打开 Strata Manager」、在「自定义内容」中勾选显示项和圆环指标，或「关闭任务栏监控」，与设置页同步。仅支持横向的主屏任务栏。
- **托盘图标恢复为普通应用图标**：撤回此前在托盘图标上绘制读数的实验方案，实时读数改由任务栏监控提供。

### English

- **Headless Server experiment (#6 P0/P1)**: adds `strata-manager-server` (axum), default bind `127.0.0.1:8787`, first-run Bearer token; `POST /api/v1/rpc` maps onto `RuntimeState::dispatch` and can serve the existing Web UI. Browser gains a server transport and token gate; file picks become server path inputs; tray, floating monitor and desktop updater are hidden. Includes systemd unit, `scripts/package-server.sh` and `docs/SERVER.md`. CI tests and packages the server on Linux; releases add `Strata.Manager.Server_<ver>_amd64.tar.gz` / `.deb` (13 assets total, still no `SHA256SUMS`; server packages are updater-independent).
- **macOS Metal prebuilt engine (#53 phase 2a)**: on Apple Silicon, Manager can download and verify the upstream `strata-engine-*-macos-arm64-metal.tar.gz` (pinned v0.2.0-beta asset name and SHA256; in-app checks only, no SHA256SUMS files), extract into `engine/`, or use a local `.tar.gz` / existing Strata `engine` or `build-metal` directory. Windows/Linux engine packages are never offered on Mac; the catalog hides Qwen3.6 / Swift / Coder (not measured on Metal upstream); defaults use `--spec 2` and omit PC `--calibrate` / `--parallel`. `./setup.sh` remains a manual hint; real-device inference validation is still pending.
- **Taskbar monitor (Windows, #71)**: Monitor settings → "Taskbar monitor (Windows)" adds an on/off switch, off by default. When on, a small widget sits left of the notification area on the primary taskbar: a ring shows GPU load (or VRAM usage, or no ring), followed by one column per metric: a bold value with a small unit on top (e.g. "21.3 t/s") and a short grey label below (Gen, Prefill, GPU, VRAM, Temp). Each metric has its own colour (generation green, prefill blue, GPU orange, VRAM violet), and GPU temperature changes colour with the reading (green below 60 ℃, amber 60–80 ℃, red above 80 ℃); the light and dark palettes keep at least 4.5:1 contrast on Win11 light and dark taskbars. The ring uses the selected metric's colour, and a small dot at its lower right shows the service state. Numbers are compact (3.2k, no decimals above 100) and every column has a fixed width, so values never shift sideways; the default set is 134 px wide at 100 % scaling. A "Colors" section lets you override the colour of generation, prefill, GPU, VRAM and temperature (swatch, eight presets that stay readable on both light and dark taskbars, a custom picker, and reset to default); a custom colour is used on both taskbar themes, low contrast is flagged, and a custom temperature colour replaces the graded scheme, while the service-state dot keeps its fixed colours. The right-click menu adds "Customize colors…", which opens that section in the app. GPU load, VRAM, GPU temperature and service status can be added, and the width follows the selection. It is drawn by a separate native Win32 helper process (no WebView), refreshes at most once per second and skips repaints when nothing changed; text follows the taskbar's light/dark colour and DPI scaling; it follows or re-attaches on auto-hide, fullscreen apps, notification-area width changes and Explorer restarts, and falls back to the desktop strip with a reason when there is no room. Left-click opens Strata Manager without stealing focus or appearing in Alt-Tab; the right-click menu offers "Open Strata Manager", a "Customize" submenu for items and the ring metric, and "Close taskbar monitor", all in sync with the settings page. Horizontal primary taskbars only.
- **Tray icon is the plain app icon again**: the experimental readings drawn into the tray icon were withdrawn; live readings now come from the taskbar monitor.

## [0.2.6] - 2026-10-19

### 中文

- **通过「模型 - 添加目录」加入的 Strata 能正常启动（#78）**：启动、依赖检测、一键修复、向导和 MCP 自检统一使用同一个解释器选择规则，和目录自己的 run-*.bat 一致（启动脚本指定的 Python、目录内 `.venv`、嵌入式 Python），并带上脚本设置的 PATH / PYTHONPATH，清掉系统的 PYTHONHOME；目录有自带环境时绝不改用系统 Python。配置里的引擎 exe 不存在时，扫描和启动前就会提示，不再等到加载模型时才报 WinError 2。加载失败不再只显示 `error sending request for url (.../load)`，而是按进程状态和引擎日志分成「引擎在加载模型时崩溃」「Python 环境不对」和仍在加载三种情况，原始错误保留在启动日志和诊断依据里；Windows 中文系统下的报错也不再乱码。
- **发布不再附带 `SHA256SUMS`**：从下一个版本起，GitHub 发布页只提供安装包、对应的 `.sig` 更新签名和 `latest.json`，共 11 项资产。应用内更新仍按 `latest.json` 与 `.sig` 验签；应用内对模型和引擎 ZIP 的大小与 SHA256 校验不变。已发布版本的资产保持原样。
- **「使用已有模型」面板整理**：向导与下载模型页的本地 GGUF 面板统一左对齐与间距节奏；路径放入输入框；量化行改为名称/说明在左、体积与状态点在右；状态用中性文字 + 小圆点，仅问题用色；MTP 与等效命令默认折叠；长说明收成一行。
- **使用已有模型（#75）**：向导「选择模型」一步和「下载模型」页新增「使用已有模型」。选择存放 GGUF 的文件夹或其中一个分片后，Manager 按模型与量化版本分组，检查分片是否齐全、可读、GGUF 文件头和大小，再以官方安装器的 `--gguf-dir` 原地使用这些文件，不再下载模型权重；可选择已有的 MTP 草稿层（上游 setup.py 没有 `--mtp` 安装参数，因此映射为 `--data-dir`），并显示等效的 `START-HERE.bat` 命令。文件名与官方发布名不同但量化受支持时给出提示而不再拒绝；OrcaRouter 去审查 IQ3_XXS 走 ORCA.md 兼容流程；引擎不支持的量化会说明原因。已检测到但尚未登记的 Strata 运行环境现在也可直接用于准备模型，不再显示“请先选择 Strata 运行环境”。

### English

- **Strata folders added with Models → Add folder start correctly (#78)**: starting, the dependency check, one-click repair, the wizard and the MCP self-check now share one interpreter rule that matches the folder's own run-*.bat (the launcher's Python, the folder's `.venv`, or an embedded Python), keep the PATH / PYTHONPATH the script sets and drop the host PYTHONHOME; a folder with its own environment never falls back to the system Python. A configured engine exe that does not exist is reported at scan time and before starting, instead of as WinError 2 while loading. A failed load no longer shows just `error sending request for url (.../load)`: it is classified from the process state and engine log as "engine crashed while loading", "wrong Python environment" or still loading, with the raw error kept in the startup log and diagnostic evidence; Windows error text on Chinese systems is no longer garbled.
- **Releases no longer include `SHA256SUMS`**: starting with the next version, GitHub releases provide the installers, their `.sig` updater signatures and `latest.json`, 11 assets in total. In-app updates still verify `latest.json` and `.sig`; the in-app size and SHA256 checks for model and engine ZIPs are unchanged. Assets of published releases stay as they are.
- **Existing-model panel polish**: the local-GGUF panel in the guide and on Download models now shares one left edge and spacing rhythm; the chosen path sits in a field; each quantization row keeps the name on the left and size + a quiet status dot on the right (color only for problems); MTP and the equivalent command collapse by default; long help text is shortened to one line.
- **Use an existing model (#75)**: the guide's model step and the Download models page now offer "Use an existing model". Choose the folder with your GGUF files (or one shard); Manager groups them by model and quantization, checks that every shard is present and readable with a valid GGUF header and size, and has the official installer use them in place with `--gguf-dir`, without downloading the weights again. An existing MTP draft layer can be chosen (upstream setup.py has no `--mtp` setup flag, so it maps to `--data-dir`), and the equivalent `START-HERE.bat` command is shown. Renamed files with a supported quantization get a warning instead of being refused; OrcaRouter Uncensored IQ3_XXS uses the ORCA.md compatibility workflow; quantizations the engine cannot run are explained. A detected Strata runtime that is not registered yet can now be used to prepare models directly instead of showing "Choose a Strata runtime first".

## [0.2.5] - 2026-10-19

### 中文

- **跳过向导后仍可使用本地安装包（#74）**：Strata 页面新增「使用已下载的安装包」入口。未安装时可选择本机已下载的 Strata 源码 ZIP 和（Windows）引擎 ZIP 安装，校验与安装流程与向导完全相同；运行环境需要补齐时同样可用；已安装时可通过「使用本地安装包」用官方引擎 ZIP 更新或重装当前版本，安装前按官方 SHA256 校验。

### English

- **Local packages after skipping the guide (#74)**: the Strata page now offers "Use downloaded packages". Without a runtime you can install from an already-downloaded Strata source ZIP and (on Windows) engine ZIP with the same validation and installation as the guide; this also works when the runtime needs repair. With a runtime installed, "Install from local package" updates or reinstalls the engine from an official engine ZIP, verified against the official SHA256 first.

## [0.2.4] - 2026-10-19

### 中文

- **多显卡显示（#69）**：总览按「2× 显卡型号」显示同型号多卡，并逐卡列出显存、负载和温度；运行环境卡片不再只显示首张卡加「+1」。PCIe 链路注明来自 GPU 0。
- **大模型加载不再误报失败（#70）**：冷加载超过 `/load` 请求超时（5 分钟）但引擎仍在加载时，继续等待模型就绪（最长 30 分钟，进程退出才判失败），总览显示「模型加载中（已 N 秒）」；启动失败记录在模型加载中或已就绪后自动隐藏，且不再把原始 JSON 显示给用户。

### English

- **Multiple GPUs (#69)**: the overview names identical cards as "2× model" with per-card VRAM, load and temperature; the environment strip no longer shows only the first card plus "+1". The PCIe link is labelled as GPU 0's.
- **Slow model loads are no longer reported as failures (#70)**: when a cold load outlasts the 5-minute `/load` request timeout while the engine is still loading, startup keeps waiting for readiness (up to 30 minutes; only a process exit fails it) and the overview shows "Loading the model (N s so far)". Stale startup failures are hidden while the model loads or once it is ready, and raw JSON is never shown.

## [0.2.3] - 2026-10-19

### 中文

- **本地 / ZIP 引擎安装报「系统找不到指定的路径」（#65）**：修复 v0.2.2 的回归——引擎解包目录已缩短为 `e`，但读取 `BUILD.json` 仍使用旧的 `engine` 目录，导致 HIP 等 ZIP 安装与更新在解包后立即报 os error 3。解包、读取与替换现统一使用同一目录。
- **虚拟显示器被识别为显卡（#66）**：Windows 未检测到 NVIDIA 显卡时，不再把 Meta Virtual Monitor、Parsec、远程桌面、Microsoft 基本显示适配器等软件/虚拟显示设备列为 GPU。

### English

- **Local / ZIP engine install fails with "path not found" (#65)**: fixes a v0.2.2 regression where the engine was extracted into the shortened `e` directory but `BUILD.json` was still read from the old `engine` directory, so HIP and other ZIP installs/updates failed with os error 3 right after extraction. Extraction, reading and replacement now share one directory.
- **Virtual displays detected as GPUs (#66)**: on Windows without an NVIDIA GPU, software/virtual display adapters such as Meta Virtual Monitor, Parsec, Remote Desktop and Microsoft Basic Display are no longer listed as GPUs.

## [0.2.2] - 2026-10-19

### 中文

- **本地 Strata 源码包识别（#63）**：从 GitHub Release 下载的 `Strata-<版本>.zip` / `Strata-v<版本>.zip`（顶层目录不再仅限 `Strata-<commit>/`）可直接作为本地安装包通过校验。
- **HIP / 深层引擎 ZIP 解包（#62）**：引擎解包改为直接写入并缩短工作目录，Windows 使用长路径前缀；避免 tempfile + MoveFileEx 在深层 `rocm/...` 路径上报「系统找不到指定的路径」。路径过长时给出中文提示。

### English

- **Local Strata source archives (#63)**: GitHub Release `Strata-<version>.zip` / `Strata-v<version>.zip` trees are accepted as local install archives (not only `Strata-<commit>/` folder names).
- **HIP / deep engine ZIP extract (#62)**: engine unpack writes files directly with a shorter work directory and Windows long-path prefixes, avoiding tempfile + MoveFileEx “path not found” on deep `rocm/...` trees; overlong paths get a clear Chinese hint.

## [0.2.1] - 2026-10-19

### 中文

- **Python 依赖误报修复**：扫描时优先使用 Strata 启动脚本（`run-*.bat` / `run-*.sh`）里的私有 Python，冷启动探测等待放宽到约 20 秒，超时也不再偷偷换到系统解释器，避免 bat 能跑而 Manager 误标「需要修复」。
- **内存需求文案**：模型「运行约需 X GB」改为峰值参考，并标明显存卸载后可更低；有 NVIDIA 显卡时，内存单独不够只警告为「偏紧」，**不阻挡「启用配置」**。
- **顶栏 CTA**：本机已扫到模型但尚未启用服务时，顶栏由「尚未配置服务」改为「已发现模型，点启用」，并可一键跳到「我的模型」。
- **显存容量**：服务未运行时，若 `nvidia-smi` 已给出容量，不再长期显示「未实测」，改为展示已知显存容量。
- **一键修复运行环境**：缺 regex / jinja2 时，向 Strata 启动脚本使用的同一私有 Python 执行 `pip install`（不另造解释器）。
- **一键复制诊断信息**：打包引擎版本、安装目录、Python 路径、缺失模块、近期日志摘要与本机 OS/GPU/RAM 到剪贴板，便于发给支持。

### English

- **Python dependency false “needs repair”**: discovery prefers the private Python named by Strata launchers (`run-*.bat` / `run-*.sh`), allows ~20s for cold Windows probes, and no longer silently switches interpreters on timeout — so a working bat install is not flagged for repair.
- **Memory need copy**: the “needs about X GB” line is now an official *peak* figure and notes GPU offload can lower host RAM; with an NVIDIA GPU, short system RAM alone warns as tight and **does not block Enable configuration**.
- **Title-bar CTA**: when models are discovered but no service profile is enabled, the pill says “Models found — tap to enable” and jumps to My models.
- **VRAM capacity**: when the service is stopped but `nvidia-smi` already reported capacity, the UI shows that capacity instead of lingering “Not measured”.
- **One-click repair runtime**: missing regex / jinja2 are installed into the same private Python the Strata launchers use — no second interpreter.
- **One-click copy diagnostics**: engine version, install dir, Python path, missing modules, a short recent-log snippet, and OS/GPU/RAM as plain text for support.

## [0.2.0] - 2026-10-19

### 中文

- **一键提速（参数调优第一期）**：调优页默认「一键提速」，按通用场景测速并扫描可提速参数，显示前后对比；结果另存为新配置，可回退。场景验收收进高级；短请求诊断入口已去掉；修复快速校准把 PCIe 专家比例写死从而关掉自动的问题。
- **排行榜**：修复切换排序后一直显示「暂时连不上排行榜」——请求参数白名单补上排序与搜索；真正断网才显示连不上，其它错误显示具体原因；重试时恢复默认筛选与排序。
- **移除模型配置页的「资源适配建议」**；首次安装向导与下载页的精简资源预估保留。
- **Qwen3.6-35B-A3B**：模型目录与安装流程支持引擎 0.1.45 的三档量化（UD-Q4_K_XL / UD-Q6_K_XL / Q8_0）；引擎过低时下载页禁用并提示。
- **OrcaRouter 去审查模型**：下载模型页可导入官方兼容的 IQ3_XXS（自动下载分片或选本地），后台兼容打包后出现在「我的模型」，标明社区兼容、仅文本。
- **Unsloth 更高量化**：在原有档位外增加 UD-Q5_K_XL、UD-Q6_K_XL、Q8_0（内存需求更高）。
- **首次安装**：支持选择已下载的本地 Strata / 引擎安装包并跳过下载。
- **复制为新配置**：已登记配置的副本会自动登记，可在配置列表中选用。
- **发布验签**：补上 `darwin-aarch64` 与 DMG 资产校验，使含 Mac 实验包的 Release 能通过门禁并公开。
- **macOS 第一期（实验）**：CI 在 `macos-15` / `aarch64-apple-darwin` 打出未公证 DMG 与 updater 用 `.app.tar.gz`（临时签名）。文档与官网标明实验包、Gatekeeper 限制，以及 **DMG alone 不含 Metal 引擎**（引擎仍待后续 `./setup.sh`）。不提供 Intel 包。关联 #53。

### English

- **One-click speed boost (Tuning phase 1)**: Tuning defaults to one-click speedup for a general workload, compares before/after, and saves a new configuration you can roll back. Scenario checks move under Advanced; the short-request diagnostics entry is removed; quick calibration no longer pins PCIe expert share and disables auto.
- **Leaderboard**: fixing sort switches that stuck on “leaderboard unavailable” — allowlist now includes sort and search; only real network failures show unavailable; other errors show a concrete reason; retry resets filters and sort.
- **Removed the Resource fit advice panel** from model configuration; the compact estimate on onboarding and download remains.
- **Qwen3.6-35B-A3B**: catalog and install flow support engine 0.1.45 quants (UD-Q4_K_XL / UD-Q6_K_XL / Q8_0); downloads disable with a hint when the engine is too old.
- **OrcaRouter uncensored**: Download models can import the official-compatible IQ3_XXS (fetch shards or pick local files), run compat packaging in the background, and list the result under My models as community-compatible, text-only.
- **Higher Unsloth quants**: adds UD-Q5_K_XL, UD-Q6_K_XL and Q8_0 (higher memory needs).
- **First-time install**: choose an already-downloaded local Strata / engine archive and skip the download.
- **Copy as new configuration**: copies of registered configurations are registered automatically and selectable in the list.
- **Release verification**: allow `darwin-aarch64` and DMG assets so a release that includes the experimental Mac packages can pass the gate and publish.
- **macOS phase 1 (experimental)**: CI on `macos-15` / `aarch64-apple-darwin` produces an un-notarized DMG and updater `.app.tar.gz` (ad-hoc signing). Docs and the website mark the package experimental, note Gatekeeper limits, and state that the **DMG alone does not include a Metal engine** (engine setup remains a later `./setup.sh` phase). No Intel package. See #53.

## [0.1.13] - 2026-10-18

### 中文

- **并发支持**：运行配置页新增“并发”卡片，按显存、内存和显卡数量给出建议：16 GB 单卡推荐会话缓存，32 GB 推荐同时处理 4 个请求，多卡按层切分；一键应用时会同时设置所需的配套参数。会检查 `parallel` 与 `--batch` 冲突（可一键修复）、`--batch-groups` 无法整除（拒绝保存），超过 262K 上下文时提示并发与长上下文冲突。新增 `--trim-stage-weights`；`STRATA_BATCH_ATTN_ROWS` 等实验性环境开关只在高级区域显示，并标明“实验性”。
- **并发阶梯测试**：场景测试页可按 1 → N 个同时请求逐级测试，实时显示每级的总吞吐和单请求速度，结束后给出推荐并发数。结果只保存在本机，不上传排行榜。
- **槽位监控**：始终显示全部列，新增生效槽数、总速度、排队数和每个槽位的速度趋势；监控页和状态栏会合计多路生成的速度。
- **调优页并发对比**（可选）：把候选并发设置另存为新的配置版本，依次切换并跑阶梯测试，结束后恢复原配置，用表格和图表对比结果。切换配置时不会中断测试；在快速校准时，如果并发大于 1 会给出提示。
- **1M 上下文**：上下文预设新增 384K 和 1M。超过 262,144 时，运行配置页自动写入 `--rope-scaling yarn` 和对应倍数（1M 为 4），改回 262K 以内时自动移除；手动设置的值不会被改动，倍数不对时给出提示并提供“改为官方设置”。页面会常显“实验性”说明，以及 KV 缓存和 RoPE 表的占用；资源预估改为计入 YaRN 倍数和 RoPE 表，不再显示“未知”。
- **参数调优改版**：可以实时看到步骤、轮次、正在测的参数、tok/s、进度和预计剩余时间，并可取消。新增“快速校准”（默认模式，对应官方 `tools/calibrate.py`）：依次测预填充分块、PCIe 专家比例和 MTP 草稿阈值，只临时覆盖请求参数，不改配置、不重启，只有提升超过 3% 才推荐。结果默认另存为新配置版本，覆盖当前配置需要确认，并保留 `.bak`；日志随报告保存。运行配置新增 `--prefill-pipe`。
- **场景测试页改版**：先选场景、开始测试，再看实时进度和分场景结果。运行时显示当前请求、首 token 时间、已用时间与预计剩余，以及逐请求散点图。结果包含 5 项关键指标（含 P50/P95/P99）、分场景柱状图和表格，请求样本带输出片段。去掉全部折叠区，原有选项和导出功能保留。
- **排行榜筛选与排序**：应用内与官网的排行榜可按显存、内存、上下文、KV、并发、显卡数和专家缓存筛选，并可按 8K 解码、128K 解码、预填充或机器数排序；官网的筛选结果写入链接，可以分享。
- Benchmark 页移除顶部的“当前服务能力”面板；服务能力核验仍在“API 与外部助手”页。
- 官网和 README 更新了产品介绍，新增开始使用引导、排行榜和旧版本配置清理的截图，并重截了日常体验截图。

### English

- **Concurrency**: Runtime configuration adds a Concurrency card that recommends settings from VRAM, memory and GPU count: conversation cache on a single 16 GB card, 4 requests at once on 32 GB, and a layer split across multiple GPUs. Applying a recommendation also sets the companion parameters it needs. The card flags a `parallel` / `--batch` conflict (with a one-click fix), refuses to save a `--batch-groups` value that does not divide evenly, and notes the conflict between concurrency and contexts past 262K. Adds `--trim-stage-weights`; experimental environment switches such as `STRATA_BATCH_ATTN_ROWS` appear only under Advanced and are labeled Experimental.
- **Concurrency ladder**: the scenario benchmark can step from 1 to N concurrent requests, showing total throughput and per-request speed live for each step, then recommend a concurrency. Results stay on this machine and are not uploaded to the leaderboard.
- **Slot monitor**: always shows every column, and adds active slots, total speed, waiting requests and a per-slot speed trend. Monitoring and the status bar add up speed across generating streams.
- **Concurrency comparison in Tuning** (optional): saves candidate concurrency settings as new configuration versions, switches through them running the ladder, restores the original configuration, and compares results in a table and chart. Switching configurations does not interrupt the run, and quick calibration shows a note when concurrency is above 1.
- **1M context**: context presets add 384K and 1M. Past 262,144, Runtime configuration writes `--rope-scaling yarn` and the matching factor (4 for 1M), and removes them when you go back to 262K or less. Manual values are left alone; a wrong factor shows a note with “Use official settings”. An Experimental note stays visible with the KV cache and RoPE table sizes, and resource estimates now include the YaRN factor and RoPE table instead of showing Unknown.
- **Tuning redesign**: live step, round, parameter under test, tok/s, progress and time remaining, with cancel. New quick calibration (the default, matching upstream `tools/calibrate.py`) measures prefill pipe, PCIe expert share and MTP draft threshold by overriding request parameters only. It changes no configuration and needs no restart, and recommends a value only when it is more than 3% faster. Results are saved as a new configuration version by default; overwriting the current configuration needs confirmation and keeps a `.bak`. The log is saved with the report. Runtime configuration adds `--prefill-pipe`.
- **Scenario benchmark redesign**: choosing scenarios, starting, live progress and per-scenario results now come first. A run shows the current request, time to first token, elapsed and remaining time, and a per-request scatter chart. Results show five key metrics (including P50/P95/P99), a per-scenario bar chart and table, and output excerpts in the request samples. No folded sections; every existing option and export is kept.
- **Leaderboard filters and sorting**: the in-app and website leaderboards filter by VRAM, memory, context, KV, concurrency, GPU count and expert cache, and sort by 8K decode, 128K decode, prefill or machine count. Website filters are kept in the link so you can share them.
- Removed the Current service capabilities panel from the top of Benchmark; capability checks remain on the API & assistants page.
- The website and README have an updated product introduction, new screenshots of the getting-started guide, leaderboard and old-version configuration cleanup, and recaptured daily-experience screenshots.

## [0.1.12] - 2026-10-17

### 中文

- **Benchmark 排行榜**：在应用内的排行榜页预览将要上传的内容并同意后，每次测试完成会匿名上传结果，可随时关闭、撤回并删除已上传数据。排行榜按“同模型 + 同量化”分组对比，组内展示硬件与启动参数，并为本机推荐参数和模型、标注可信度；公开排行榜位于 strata-manager.cosfoc.com/leaderboard。上传数据带每台机器的签名与运行证据，异常结果会被剔除；应用内的排行榜数据只经后台读取，界面本身不直接联网。
- **首次使用引导**：新增“开始使用”页，把检查环境、安装 Strata、选择模型、下载、启动并加载、第一次聊天串成 6 步；进度会保存，已完成的步骤按真实状态自动识别并跳过。选模型时按本机显存和内存推荐“模型 + 量化”，并参考排行榜的公开速度数据（只读）。也可以直接连接本机已运行的服务。总览页会显示未完成引导的续接入口，完成后可在设置中重新打开。
- **运行配置页改版**：去掉顶部的资源估算区块，页头只保留标题和常用操作，资源适配建议收成一行提示（可展开查看依据）；主编辑区为“启动参数”，文件名、复制和删除放在卡片标题行；有未保存改动时底部保存栏会提示。“返回我的模型”并入面包屑。
- **多版本 Strata 配置管理**：多个 Strata 版本共用同一份 `Strata-data` 权重时，各版本的配置不再混在一起。每份配置标注“Strata 0.1.xx”并按版本从新到旧排列；默认只显示当前版本，其他版本收进“其他版本 · N”，可用“显示全部版本”开关查看全部；内容相同的配置合并为一行并标注“另有 N 个版本相同”（只影响显示）。新增“清理旧版本配置”：按版本列出旧版本目录中的配置，勾选后移入回收区并记录原路径，可以恢复；正在使用的、当前版本的配置以及模型切片、mtp 等共享文件永远不会列出。
- **接入 API 弹窗精简**：说明文字更短，验证细节（token 上限、限时、不执行 MCP、图片测试用图、不保存结果）收进帮助提示；验证结果改为逐步清单，带状态图标和耗时，失败原因显示在对应步骤下，后续步骤标“已跳过”，整体结果为一行状态，能力信息显示为标签。
- **API 使用统计页改版**：顶部一行显示请求、成功率、失败、输入 Token、输出 Token、生成速度六项关键指标；原来的六张小图合成一张主趋势图，用标签切换；新增请求结果环形图，调用来源表增加成功率与占比。原本折叠的调用来源、实时资源、请求明细与导出、统计说明、高级诊断改为直接显示，统计说明改为标签页；时间范围改为分段切换。
- **官网迁到 Cloudflare**：官网与 Benchmark 排行榜现位于 strata-manager.cosfoc.com，`main` 更新后自动部署；旧的 github.io 地址与更新日志等旧链接会跳转到新域名。
- **修复**：Windows 上打开运行配置页时不再弹出“找不到 cublas64_13.dll”系统错误框。读取引擎参数列表时会套用与启动服务相同的运行库路径和环境变量；仍缺少运行库时只在页面内显示一行提示，参数照常可编辑；后台进程遇到缺失 DLL 时直接以错误码退出，不再弹出需要点击的系统对话框。
- **修复**：总览页显存条与内存条的色块和图例颜色保持一致；高占用改由大号数字颜色和 85% 阈值线提示。
- 移除运行环境页的“用官方脚本更新 Strata”；更新 Strata 继续使用版本检查与更新包（官方 GitHub、镜像或本地 ZIP）。

### English

- **Benchmark leaderboard**: after previewing what will be uploaded on the in-app Leaderboard page and agreeing, each finished test uploads its result anonymously; you can turn this off, withdraw, and delete uploaded data at any time. Results are compared within the same model and quantization, showing hardware and launch parameters per group, with parameter and model recommendations for this machine and a confidence label. The public leaderboard is at strata-manager.cosfoc.com/leaderboard. Uploads carry a per-machine signature and run evidence, and outliers are removed; the app reads leaderboard data only through its background process and the interface never connects to the network directly.
- **Getting started guide**: a new Getting started page links checking the environment, installing Strata, choosing a model, downloading, starting and loading, and the first chat into six steps. Progress is saved, and steps that are already done are detected from real state and skipped. Model choice recommends a model and quantization for this machine's VRAM and memory, using public leaderboard speed data (read-only). You can also connect to a service already running on this machine. Overview shows a resume entry while the guide is unfinished, and Settings can reopen it later.
- **Runtime configuration redesign**: the resource estimate block at the top is gone; the header keeps the title and common actions, and resource advice becomes a one-line hint that expands to show its basis. The main editor is “Launch parameters”, with file name, copy and delete on the card title row, and the bottom save bar flags unsaved changes. “Back to My models” moves into the breadcrumb.
- **Multi-version Strata configurations**: when several Strata versions share one `Strata-data` weight folder, their configurations no longer pile up together. Each configuration is labeled “Strata 0.1.xx” and sorted newest first; only the current version is shown by default, other versions fold into “Other versions · N”, and a “Show all versions” toggle shows everything. Identical configurations collapse into one row marked “Same in N other versions” (display only). New “Clean up old version configurations” lists configurations in older version folders by version; selected files move to a recovery folder with their original paths recorded so they can be restored. Configurations in use, the current version's configurations, and shared files such as model shards and mtp are never listed.
- **Simpler Connect API dialog**: shorter copy, with verification details (token cap, time limit, no MCP execution, test image, nothing saved) moved into a help tooltip; results are now a step checklist with status icons and timings, failure reasons under the step, later steps marked Skipped, a one-line overall result and capability chips.
- **API usage redesign**: a top row shows six key metrics: requests, success rate, failures, input tokens, output tokens and generation speed. The six small charts become one main trend chart with tabs; a request outcome ring chart is added, and the caller table adds success rate and share. Callers, live resources, request details and export, statistics notes and advanced diagnostics are shown directly instead of folded, with notes as tabs; the time range is a segmented switch.
- **Website on Cloudflare**: the website and the Benchmark leaderboard now live at strata-manager.cosfoc.com and deploy automatically from `main`; old github.io addresses and changelog links redirect to the new domain.
- **Fix**: opening Runtime configuration on Windows no longer shows a “cublas64_13.dll was not found” system error. Reading the engine's parameter list now uses the same library paths and environment as starting the service; if a library is still missing, the page shows a one-line note and parameters stay editable, and background processes exit with an error code instead of a system dialog that waits for a click.
- **Fix**: VRAM and memory bar segments on Overview now match their legend colors; high usage is shown by the large figure's color and the 85% threshold line.
- Removed “Update Strata with the official script” from the runtime page; updating Strata continues through the version check and release packages (official GitHub, mirrors or a local ZIP).

## [0.1.11] - 2026-10-17

### 中文

- **总览改版**：一屏查看服务状态与控制、显存和内存占用图、最近生成速度与趋势、今日 API 请求，异常（服务停止、显存吃紧、排队、失败）在顶部先提示。
- **模型与系统页面统一改版**：我的模型、下载模型、运行配置、Strata 运行环境、参数调优、任务与日志、Benchmark、公共设置、API 与外部助手、显存与会话、应用更新、关于共 12 页采用同一套克制的视觉语言；原有功能和操作全部保留。
- **下载模型实时更新**：下载进度、已下载、上次失败和“适合这台电脑”的判断在列表行内原地刷新，无需手动重载；量化表新增本机内存对照列；目录条目变化时标记“新 / 已更新”。
- **资源估算**：我的模型显示本机显存与内存容量，每份配置显示运行所需内存；运行配置页按目录量化参考值估算资源，无法计算时明确显示“未实测”。
- 任务与日志新增 24 小时时间线（点击定位到任务日志）；运行环境页新增设备与 PCIe 信息；Benchmark 新增档位轴；参数调优新增候选收益点图；API 页以接入地址为焦点并可一键复制；应用更新页突出当前版本与更新状态，并提供更新日志链接；关于页新增项目信息卡与许可摘要。

### English

- **Overview redesign**: one screen for service status and controls, a VRAM and memory map, recent generation speed and trend, and today's API requests; problems (stopped service, tight VRAM, queueing, failures) are surfaced first.
- **Consistent redesign of model and system pages**: My models, Download models, Runtime configuration, Strata runtime, Tuning, Tasks & logs, Benchmark, Settings, API & assistants, VRAM & sessions, App updates and About now share one restrained visual language; every existing feature and action is kept.
- **Live model catalog**: download progress, downloaded and last-failed states and the “fits this machine” verdict update in place without reloading; the quantization table compares against this machine's memory; changed catalog entries are marked New / Updated.
- **Resource estimates**: My models shows VRAM and memory capacity and the memory each configuration needs; Runtime configuration estimates resources from catalog guidance and says “Not measured” when it cannot.
- Tasks & logs adds a 24-hour timeline that jumps to a task's logs; the runtime page shows devices and PCIe link; Benchmark adds a tier axis; Tuning plots candidate gains; the API page centers the endpoint with one-click copy; App updates leads with the current version and status and links to the changelog; About adds a project card and license summary.

## [0.1.10] - 2026-10-15

### 中文

- **修复 #9**：添加官方模型数据目录（`Strata-data` / `--data-dir`）时不再静默跳过；会通过官方 `settings.json`、同级安装目录，以及目录内的 `strata-*.json` 解析到安装根并列出模型。若仍找不到可启动配置，空状态会提示改为添加安装目录或使用「导入配置」。
- **修复 #9（续）**：引擎有效性优先读 `strata-*.json` 的 `exe` 路径，不再只认 `engine/`；支持 `engine-cuda12/`、自行解压的 `engine_cuda12/` 等目录。配置仍写 `engine/` 但二进制只在 `engine_cuda12/` 时也会回退匹配；运行环境版本与更新检测、视觉引擎默认路径同样跟随配置中的引擎目录。

### English

- **Fix #9**: adding an official model data directory (`Strata-data` / `--data-dir`) is no longer silently skipped. Discovery resolves the install root via official `settings.json`, sibling installs, and `strata-*.json` under the folder. If nothing runnable is found, the empty state explains adding the install directory or using Import configuration.
- **Fix #9 (follow-up)**: engine validity prefers the run-config `exe` path instead of only `engine/`. Supports `engine-cuda12/`, self-extracted `engine_cuda12/`, and similar folders. If the config still says `engine/` but the binary only lives under `engine_cuda12/`, discovery falls back. Runtime version / update detection and the default vision-engine path follow the config engine directory as well.

## [0.1.9] - 2026-10-14

### 中文

- **上游升级兼容自动化**：观察器改为“已审查哈希快速通道 + 结构能力检测”，未审查的新版 Strata 结构兼容时自动完整统计（标注未审查），缺少可选能力时逐项降级，核心契约变化时关闭并改用公开 `/health` `/status` `/metrics` 监控；新增 0.1.44.1 已审查哈希。
- 已审查清单统一到 `apps/supervisor/resources/observer_compat.json`，Python 运行时、Release ZIP 更新与测试共用；未审查源码不再阻止运行环境更新。
- Linux MCP stdio 守护同样改为“已审查哈希 + 结构检测”，哈希统一来自 `observer_compat.json`；结构不兼容时给出明确拒绝原因（HTTP MCP 不受影响）。
- 启动设置快捷表单读取已安装引擎的 `--help`，未列出的参数自动禁用并提示（已保存值不变）。
- 运行环境页新增“用官方脚本更新 Strata”：调用安装目录内官方 `update.sh` / `UPDATE.bat` 并实时显示输出；有已修改的跟踪文件时拒绝执行，绝不强制。
- 观察器兼容上游 Strata **0.1.44**（保留既有已审阅哈希；CI / 发版复用门禁同步）。
- 模型下载设置：多卡图形选择器，以及仅生成命令的官方 `--calibrate` 入口（不执行真实校准）。
- API 接入向导增加 **Cursor** 与 **Codex** 示例。
- 启动设置增加常用并发 / batch / 空闲卸载 / 弹性显存快捷表单。
- 总览空状态与右上角状态艺术动画、浏览器假数据预览（`?mockData=1`）。
- 同源 CI 复用失败时输出具体证据原因，避免静默 `missing`。
- 资源评估安装器规则锚点跟随至 Strata 0.1.44。
- 修复发版复用同源 CI 时，Actions 刚完成的任务短暂缺少 `steps` 会被误判为不可复用、进而重复调度 CI 或直接失败的问题；证据不足时给出明确错误，不再返回假的 `missing`。

### English

- **Upgrade compatibility automation**: the observer now uses reviewed hashes as a fast path plus structural capability detection. An unreviewed but compatible Strata is fully observed (labelled unreviewed), missing optional capabilities degrade individually, and a changed core contract disables it in favour of the public `/health` `/status` `/metrics` channel. Adds the reviewed 0.1.44.1 hash.
- The reviewed list lives in `apps/supervisor/resources/observer_compat.json`, shared by the Python runtime, release ZIP updates and tests; an unreviewed source no longer blocks runtime updates.
- The Linux MCP stdio guard uses the same reviewed-hash-or-structural rule from `observer_compat.json`, refusing incompatible sources with a clear reason (HTTP MCP unaffected).
- The startup quick form reads the installed engine's `--help` and disables unlisted flags with a hint (saved values are kept).
- The environment page adds "Update Strata with the official script": runs the installation's own `update.sh` / `UPDATE.bat` with streamed output, and refuses (never forces) when tracked files were changed.
- Observer compatibility for upstream Strata **0.1.44** (keeps prior reviewed hashes; CI / release-reuse gates updated).
- Model download settings: graphical multi-GPU selector and a copy-only official `--calibrate` entry (does not run real calibration).
- API connection wizard examples for **Cursor** and **Codex**.
- Startup settings quick form for concurrency / batch / idle unload / elastic VRAM.
- Overview empty-state polish, status-driven art animations, and browser mock data (`?mockData=1`).
- Same-source CI reuse reports evidence failures instead of a silent `missing`.
- Resource-assessment setup-rule anchor follows Strata 0.1.44.
- Fix release same-source CI reuse treating briefly empty Actions job `steps` as non-reusable evidence, which could re-dispatch CI or fail the release; surface real evidence failures instead of a false `missing` status.

## [0.1.8] - 2026-10-14

### 中文

- Windows 检测运行中服务，显示实际模型加载状态、当前模型、配置、PID、引擎版本与 OpenAI API Base URL；优先连接已有 Manager 后台，仅在确认没有后台所有者时允许托管普通外部实例。空闲后台遇到唯一明确的运行候选时自动连接；自动托管还要求模型健康、已加载且空闲，多候选保留手动选择。停止的模型不因发现或监控而启动。Linux 的外部进程身份核验与接管不在此版本支持范围。
- 同一运行环境使用跨进程托管锁，阻止另一后台重复启动或接管；升级副本也核验原运行目录的所有者，确认进程树停止后才释放托管锁，冲突时保留现有服务并返回可读诊断。
- 界面跟随 Windows 系统语言，首次启动可确认选择，并提供简体中文、繁体中文、英文、日文、韩文、德文、法文、西班牙文、葡萄牙文与俄文十种随包语言资源。手动选择优先，未支持语言回退英文；部分高级工具和原始服务日志仍显示英文。Windows 安装器提供对应语言选择。
- 桌面监控默认关闭，以开关控制显示；默认清晰双行，可选三种布局、8–36px 字号，从十一项指标中选择一至八项并排序。支持逐项默认色、自定义颜色与恢复，标签、单位、采样时间和折线可独立切换；标签默认开启，状态文字和贴边吸附默认关闭。
- 浮条按指标分配稳定列宽，指标间距缩至 2px；隐藏标签时移除标签行。修复贴边后拖动无法拉离、放大越出工作区、隐藏窗口继续采样，以及连续偏好事件覆盖刚修改指标的问题。浮条仅显示数据，操作集中在原生右键／托盘菜单；移除任务栏模式入口，旧偏好迁回桌面浮条，任务栏宿主仅为内部实验。
- 空闲释放模型内存后的再次请求显示实际自动载入阶段与已用时间；成功和异常退出清除载入标记，读取／生成开始前不沿用历史吞吐。信号来自随包 observer 对已核验上游接口的包装，不修改上游源码。
- 设置拆为公共设置、桌面监控、聊天默认、API 与外部助手、显存与会话、应用更新、关于等工作区；恢复圆角分段 Tab，保留白色选择环线并移除外层光晕，窄窗口支持滚动与键盘切换。
- 总览加入装饰性本地算力插图、资源环形图和请求／生成趋势；图表来自已有采样与统计，缺失值保留未知，空闲状态的历史吞吐标为最近生成，不当作实时速度。
- 同步 README、官网与使用说明，重新采集六十二张中英文实际界面／组件截图，并更新三份封面文件。配图使用隔离示例数据，非真实性能测量；历史版本日志保留原图。真实 GPU 自动载入、长时稳定性、用户设备升级与完整原生窗口交互仍需独立验收。

### English

- On Windows, detect running services and show their confirmed loaded state, current model, configuration, PID, engine version and OpenAI API Base URL. Reconnect to an existing Manager backend first; ownership of a plain external instance is allowed only after confirming no backend owner. An idle backend automatically connects to one unambiguous running candidate. Automatic takeover additionally requires a healthy, loaded, idle model; multiple candidates remain available for manual selection. Discovery and monitoring never start a stopped model. External-process identity verification and takeover on Linux are outside this release's support scope.
- Use an inter-process runtime lease to prevent a second backend from starting or taking ownership of the same installation. Upgraded copies also verify the original runtime owner. Release the lease only after the process tree is confirmed stopped; conflicts preserve the existing service and return a readable diagnostic.
- Follow the Windows system language, confirm language at first launch, and bundle ten language resources: Simplified Chinese, Traditional Chinese, English, Japanese, Korean, German, French, Spanish, Portuguese and Russian. Manual choices take precedence and unsupported languages fall back to English. Some advanced tools and original service logs remain in English. The Windows installer offers corresponding language choices.
- Desktop monitoring defaults off and uses a visibility switch. The default two-row view supports three layouts, 8–36px text and one to eight ordered metrics from eleven. Each metric has a default color, hexadecimal override and reset. Labels, units, sample time and graphs are independent; labels default on, while status text and edge snapping default off.
- Assign stable metric widths with 2px spacing and remove the label row when labels are hidden. Fix edge dragging, off-screen growth, hidden sampling and consecutive preference events overwriting changes. The strip displays data, with actions in native context/tray menus. Remove the taskbar-mode entry and migrate older preferences to desktop monitoring; the native taskbar host remains an internal experiment.
- Show the actual automatic-loading phase and elapsed time when a request reloads an idle-released model. Clear loading markers on success and failure, and suppress historical throughput until prefill or generation begins. The bundled observer wraps verified upstream interfaces without changing upstream source.
- Split settings into shared settings, desktop monitoring, chat defaults, API and assistants, VRAM and sessions, application updates and About. Restore rounded workspace tabs and retain white selection borders without an outer halo. Narrow windows keep scrolling and keyboard navigation.
- Add decorative local-compute artwork, resource rings and request/generation trends to Overview. Charts use existing telemetry and statistics, missing values remain unknown, and idle historical throughput is labelled as the last generation rather than a live rate.
- Refresh the README, website and guides, recapture sixty-two bilingual interface/component screenshots and update three cover files. Isolated examples are not performance measurements; historical release illustrations retain their original bytes. Real GPU reloads, prolonged stability, upgrades on user devices and complete native-window interactions still require separate acceptance.

## [0.1.7] - 2026-10-13

### 中文

- 模型下载分为目录与详情，下载来源、目录和显卡默认值集中在公共下载配置中，模型详情保留量化与启动预设，按当前选择显示资源评估与未知项；建议保留手动设置，评估不构成容量保证。
- 启动失败保留阶段、耗时、原因与脱敏证据；聊天区分等待、思考、工具及正文阶段，分别记录 TTFT、首正文和总耗时，并区分本地操作与服务实际返回的请求／响应 ID。
- 服务能力统一显示可用、不支持、未核验及需要重启；聊天、API 与 Benchmark 使用相同证据规则，保存配置不代替当前服务证据。
- API 接入新增显式的文本、工具结构与图片验证，每次限制 256 token／60 秒；工具验证不执行 MCP。局域网配置先预览再保存，保留多密钥与备份，重启独立执行。
- Benchmark 报告保留模型／引擎／启动配置身份与首正文时间，兼容历史记录；历史和升级前基线展示条件差异，未知条件或弱身份不产生直接提速结论。默认导出省略测试正文与错误响应。
- API 使用统计加入实时负载、趋势图和均值／分位数；帮助提示统一支持键盘、禁用控件和弹窗。开发 EXE 嵌入前端并使用独立默认数据目录。
- 单选与复选控件统一使用白色亮环、对比描边和键盘焦点，保留原生单选／多选语义；下载、MCP、导出与启动参数使用共享组件。
- 截图为隔离示例，完整原生窗口、真实 GPU／长时和跨设备 LAN 仍待验收，见 [验收记录](https://github.com/hongfaqiu/strata-manager/blob/v0.1.7/docs/VERIFICATION.md)。

#### 界面示例

以下截图来自版本号更新前的实际组件，捕获源码为 `e4b8fa651eb0c021b6f8979b5f8affd847a8dbb2`，界面标记为 0.1.6。示例数据不代表真实推理或 0.1.7 安装包验收；出处见 [截图说明与捕获记录](https://github.com/hongfaqiu/strata-manager/blob/v0.1.7/docs/screenshots/README.md)。

[![模型下载详情与资源评估](docs/screenshots/changelog/0.1.7/model-download-detail.zh.webp)](docs/screenshots/changelog/0.1.7/model-download-detail.zh.webp)

[![API 在线验证](docs/screenshots/changelog/0.1.7/api-verification.zh.webp)](docs/screenshots/changelog/0.1.7/api-verification.zh.webp)

[![历史 Benchmark 条件对照](docs/screenshots/changelog/0.1.7/history-comparison.zh.webp)](docs/screenshots/changelog/0.1.7/history-comparison.zh.webp)

### English

- Split model downloads into a catalog and details. Shared download settings hold the source, location and GPU defaults; model details retain quantization and startup presets, with resource assessment for the current selection. Suggestions preserve manual settings, unknown values remain explicit, and assessment does not guarantee capacity.
- Retain startup failure stages, timing, reasons and sanitized evidence. Chat separates waiting, reasoning, tools and answer generation, records TTFT, first-answer timing and total duration, and distinguishes local operations from actual service request/response IDs.
- Use shared evidence rules for available, unsupported, unverified and restart-required capabilities across chat, API and Benchmark. Saved configuration does not establish current service support.
- Add explicit text, tool-structure and image API checks, bounded to 256 tokens and 60 seconds. Tool checks never execute MCP. LAN settings use preview and save, preserve multiple keys and backups, and keep restarting separate.
- Retain model/engine/startup identity and first-answer timing in compatible benchmark reports. Historical and pre-upgrade baseline comparisons show condition differences; unknown conditions or weak identity do not produce direct speedup claims. Exports omit test bodies and error responses by default.
- Add live API load, trends, means and percentiles. Unified hints support keyboard focus, disabled controls and dialogs. Development executables embed the frontend and use a separate default data directory.
- Unify radio buttons and checkboxes with white selection rings, contrast borders and keyboard focus while retaining native selection semantics. Downloads, MCP, exports and startup options use shared controls.
- Screenshots contain isolated examples; complete native window flows, real GPU/prolonged stability and cross-device LAN acceptance remain outstanding. See the [verification record](https://github.com/hongfaqiu/strata-manager/blob/v0.1.7/docs/VERIFICATION.md).

#### Interface examples

These screenshots show the actual components before the version bump, captured from source `e4b8fa651eb0c021b6f8979b5f8affd847a8dbb2` with a 0.1.6 UI marker. Demonstration data does not establish real inference or 0.1.7 installer acceptance. See the [screenshot scope and capture records](https://github.com/hongfaqiu/strata-manager/blob/v0.1.7/docs/screenshots/README.md).

[![Model download details and resource assessment](docs/screenshots/changelog/0.1.7/model-download-detail.en.webp)](docs/screenshots/changelog/0.1.7/model-download-detail.en.webp)

[![API verification](docs/screenshots/changelog/0.1.7/api-verification.en.webp)](docs/screenshots/changelog/0.1.7/api-verification.en.webp)

[![Historical benchmark condition comparison](docs/screenshots/changelog/0.1.7/history-comparison.en.webp)](docs/screenshots/changelog/0.1.7/history-comparison.en.webp)

## [0.1.6] - 2026-10-12

### 中文

- 运行配置支持自定义 API 端口与监听地址，可开放局域网访问或绑定本机指定 IP。运行中保存保留现有连接，重启后更新地址；新端口被占用时保留原服务，停止状态下保存不会启动服务。
- 新增 NVIDIA GPU 功耗上限和显卡编号设置，启动时校验驱动支持范围并应用。停止受管服务后恢复原值；其他程序已修改功耗上限时保留其修改。留空沿用显卡原有设置。
- 精简网络与功耗卡片，把详细说明移到问号帮助，只保留字段、API 地址预览与生效提示。
- 修复多个页面 Tab 和分段切换区域过宽的问题，按钮与容器按内容占宽，窄窗口下保留全部选项及键盘切换。
- 修复调优候选服务崩溃时的恢复竞态，确认原受管进程退出后恢复配置与服务，避免继续等待已关闭的 API。

### English

- Configure API ports and listen addresses, including LAN access and binding to a specific local IP. Saving a running configuration retains its live connection until restart; a conflicting new port leaves the old service running. Saving a stopped configuration never starts it.
- Add NVIDIA GPU power-limit and GPU-index settings, validated against the driver before startup. Stopping a managed service restores the previous limit while preserving later changes from other programs. Empty limits keep the existing GPU setting.
- Simplify network and power cards, moving details into help dialogs and keeping fields, an API address preview and an apply reminder visible.
- Fix oversized tabs and segmented controls across multiple pages. Size buttons and containers to their content while keeping all options and keyboard navigation available in narrow windows.
- Fix a recovery race when a tuning candidate crashes: verify that the owned process exited before restoring the original configuration and service instead of waiting for its closed API.

## [0.1.5] - 2026-10-12

### 中文

- 新增上下文档位 Benchmark，按核验的模型容量生成可选档位：预置 8K–1M 档位，并补充模型的实际上下文上限。逐档串行测试，预留输出与模板余量，跳过超出服务容量的档位。报告记录实际输入／输出 Token、输入处理与生成速度、首 Token 延迟、总耗时和资源采样，支持历史记录及 JSON／CSV 导出；分词不可用时标明估算。
- Benchmark 移到独立菜单，分为“上下文档位”和“场景测试”。场景测试固定一次发送一个请求，保留七种场景、预热、输入模式、实时进度与分场景结果。
- 按已加载服务或本机配置核验上下文上限，统一主题色勾选框与开始按钮；结果图表沿用监控页面风格，支持复制结果图片和导出 PNG。
- 监控浮条改为紧凑的小字堆叠布局，仅显示监控数据；主窗口与工作区跳转、复制 API 地址、刷新／暂停采样、置顶、收起与关闭等操作集中到原生右键菜单。设置中可调整默认置顶、采样时间显示和系统托盘监控，自动保存并恢复默认。
- 新增独立系统托盘监控，显示状态与速度，点击图标恢复浮条。右键菜单提供快速测速入口，由主窗口串行执行短回复和连续生成两个场景；模型未就绪或应用忙碌时不执行测试。只读采样仍不启动服务，测速会发送推理请求。
- 更新日志加入功能截图，桌面日志支持离线显示随应用打包的图片；官网递归发布截图资源，并支持点击查看原图。
- 介绍页与官网默认宣传图改用完整总览及展开的服务状态弹层；截图保持原比例，放大预览适配屏幕，操作按钮移至图外，避免裁剪或遮挡。

#### 新界面截图

以下为 0.1.5 界面的隔离演示截图。图中数值仅用于界面展示，非性能实测；原生右键菜单与真实窗口操作需独立验收。点击图片可查看原图。

##### 串行上下文档位 Benchmark

[![串行上下文档位 Benchmark](docs/screenshots/changelog/0.1.5/benchmark.zh.webp)](docs/screenshots/changelog/0.1.5/benchmark.zh.webp)

##### Benchmark 结果图表与图片导出

[![Benchmark 结果图表与图片导出](docs/screenshots/changelog/0.1.5/benchmark-report.zh.webp)](docs/screenshots/changelog/0.1.5/benchmark-report.zh.webp)

此报告为隔离演示数据，用于展示图表、复制与导出入口，非真实性能测量。

##### 串行场景测试

[![串行场景测试](docs/screenshots/changelog/0.1.5/scenario-benchmark.zh.webp)](docs/screenshots/changelog/0.1.5/scenario-benchmark.zh.webp)

##### 紧凑监控浮条

[![紧凑监控浮条](docs/screenshots/changelog/0.1.5/floating-monitor.zh.webp)](docs/screenshots/changelog/0.1.5/floating-monitor.zh.webp)

##### 监控浮条配置

[![监控浮条配置](docs/screenshots/changelog/0.1.5/floating-monitor-settings.zh.webp)](docs/screenshots/changelog/0.1.5/floating-monitor-settings.zh.webp)

##### 总览接入 API 指引

[![总览接入 API 指引](docs/screenshots/changelog/0.1.5/overview-api-guide.zh.webp)](docs/screenshots/changelog/0.1.5/overview-api-guide.zh.webp)

##### 公共聊天默认值

[![公共聊天默认值](docs/screenshots/changelog/0.1.5/common-chat-settings.zh.webp)](docs/screenshots/changelog/0.1.5/common-chat-settings.zh.webp)

##### API 与外部助手

[![API 与外部助手](docs/screenshots/changelog/0.1.5/connections.zh.webp)](docs/screenshots/changelog/0.1.5/connections.zh.webp)

##### 下载来源与网络测试

[![下载来源与网络测试](docs/screenshots/changelog/0.1.5/runtime-download.zh.webp)](docs/screenshots/changelog/0.1.5/runtime-download.zh.webp)

##### 服务状态与实时指标

[![服务状态与实时指标](docs/screenshots/changelog/0.1.5/service-status.zh.webp)](docs/screenshots/changelog/0.1.5/service-status.zh.webp)

##### 应用版本与图文更新日志

[![应用版本与图文更新日志](docs/screenshots/changelog/0.1.5/app-updates.zh.webp)](docs/screenshots/changelog/0.1.5/app-updates.zh.webp)

### English

- Add serial context-tier benchmarks with selectable tiers based on verified model capacity: presets from 8K to 1M plus the model's exact context limit. Reserve output/template headroom and skip tiers beyond service capacity. Reports include actual input/output tokens, prefill/decode rates, TTFT, wall time and resource samples, with history and JSON/CSV export; mark estimates when tokenization is unavailable.
- Move Benchmark to its own navigation entry with Context tiers and Scenario suite tabs. Scenario tests send one request at a time and retain seven scenarios, warmup, input modes, live progress and per-scenario results.
- Verify context limits against the loaded service or local configuration, unify themed checkboxes/start buttons, and match report charts to the monitoring workspace. Support copying report images and exporting PNG files.
- Compact the floating monitor into small stacked metrics. Move window/workspace navigation, API address copying, sampling refresh/pause, pinning, hiding and closing to the native context menu. Settings cover default pinning, sample-time visibility and system-tray monitoring, with automatic saving and restoring defaults.
- Add independent system-tray monitoring for status and speed; clicking its icon restores the monitor. Context menus provide a quick speed test. The main window runs short-response and decode scenarios serially, requiring a ready, idle model. Read-only sampling never starts services; the speed test sends inference requests.
- Add feature screenshots to the changelog, offline display of bundled images in desktop release notes, and recursive screenshot publication with links to the original images on the website.
- Use the complete Overview with its service-status popover open as the default introduction and website preview. Preserve image proportions, fit enlarged previews within the viewport, and place controls outside images to avoid cropping or obstruction.

#### New interface screenshots

These isolated demonstration screenshots show the 0.1.5 interface. Displayed values illustrate the interface, rather than measured performance. Native context menus and real window operations require separate acceptance checks. Click an image to open the original.

##### Serial context-tier Benchmark

[![Serial context-tier Benchmark](docs/screenshots/changelog/0.1.5/benchmark.en.webp)](docs/screenshots/changelog/0.1.5/benchmark.en.webp)

##### Benchmark report charts and image export

[![Benchmark report charts and image export](docs/screenshots/changelog/0.1.5/benchmark-report.en.webp)](docs/screenshots/changelog/0.1.5/benchmark-report.en.webp)

This report uses isolated demonstration data to show the charts, copy and export controls. It is not a real performance measurement.

##### Serial scenario tests

[![Serial scenario tests](docs/screenshots/changelog/0.1.5/scenario-benchmark.en.webp)](docs/screenshots/changelog/0.1.5/scenario-benchmark.en.webp)

##### Compact floating monitor

[![Compact floating monitor](docs/screenshots/changelog/0.1.5/floating-monitor.en.webp)](docs/screenshots/changelog/0.1.5/floating-monitor.en.webp)

##### Floating-monitor settings

[![Floating-monitor settings](docs/screenshots/changelog/0.1.5/floating-monitor-settings.en.webp)](docs/screenshots/changelog/0.1.5/floating-monitor-settings.en.webp)

##### API integration from Overview

[![API integration from Overview](docs/screenshots/changelog/0.1.5/overview-api-guide.en.webp)](docs/screenshots/changelog/0.1.5/overview-api-guide.en.webp)

##### Common chat defaults

[![Common chat defaults](docs/screenshots/changelog/0.1.5/common-chat-settings.en.webp)](docs/screenshots/changelog/0.1.5/common-chat-settings.en.webp)

##### API and external assistants

[![API and external assistants](docs/screenshots/changelog/0.1.5/connections.en.webp)](docs/screenshots/changelog/0.1.5/connections.en.webp)

##### Download sources and network test

[![Download sources and network test](docs/screenshots/changelog/0.1.5/runtime-download.en.webp)](docs/screenshots/changelog/0.1.5/runtime-download.en.webp)

##### Service status and live metrics

[![Service status and live metrics](docs/screenshots/changelog/0.1.5/service-status.en.webp)](docs/screenshots/changelog/0.1.5/service-status.en.webp)

##### App version and illustrated release notes

[![App version and illustrated release notes](docs/screenshots/changelog/0.1.5/app-updates.en.webp)](docs/screenshots/changelog/0.1.5/app-updates.en.webp)

## [0.1.4] - 2026-10-12

### 中文

- 新增 Benchmark 工作区，提供七类场景套件、固定并发和逐级升压；支持提示词与输出长度、预热、重复输入缓存、停止测试、历史报告和 JSON / CSV 导出。
- 公共设置集中管理八项聊天默认值、API 与外部助手以及显存/会话工具；新模型默认继承，旧模型保留专用值，可按模型切换继承，公共修改从下一次请求生效。修复仅编辑高级参数时覆盖原专用值的问题。
- 分别记录首 Token 延迟、请求耗时、P50/P95、输入/输出 Token、输入处理与生成速度和缓存命中，并协调聊天、调优、服务启停与更新操作。
- 收紧调优和 Benchmark 页面，将常用参数与开始按钮放在首屏；右上角服务状态显示速度/GPU 趋势、显存/内存占用和上下文进度，并保留服务控制与工作区跳转，移除最近调优卡片。底部状态栏集中显示速度、运行与排队请求、CPU/GPU 负载、温度和功耗；空闲速度标明“最近生成”，采集失败不显示旧实时指标，进程变化后重新核验并采样。
- 新增可手动打开的桌面监控浮条，支持拖动、调整大小、置顶和返回主窗口，关闭浮条不影响主应用；只读采样不启动或恢复后台与模型服务。
- 监控浮条只允许读取监控和显示主窗口，拒绝其他应用命令；状态查询失败时不再用旧进程数据授权操作，断联恢复后等待新的成功指标采样，正常后台刷新保留有效数据显示。
- 停止服务后立即应用已核验的停止结果，切换为“未启动”及启动按钮；后台路径核验导致升级暂缓时继续兼容的状态查询，显式停止不触发后台升级或重启。
- 菜单按“日常使用、模型与服务、应用”分组排序，将设置放在菜单最后；应用更新卡片自适应可用宽度，日志在窄窗口中正常换行。
- 修复调优 Agent 工具契约、最终 JSON 格式、旧任务恢复和 Windows 端口释放竞态；更新与恢复等待原受管进程释放端口，继续拒绝外部监听占用。
- 修复 Windows 安装包路径及应用父进程核验，改善更新元数据复用；兼容已审阅 Strata 0.1.43 的 API 使用统计，保留引擎核验、配置保护与回滚检查。
- Strata 下载默认使用官方 GitHub，新增 GH Proxy、GHProxy、自定义 HTTPS 模板/固定地址和本地 ZIP；各来源按当前 CUDA12/CUDA13/HIP 引擎自动匹配官方包。保存来源后可测试可用性与续传，已是最新版本时仍可测试且不停止服务。网络测试最多读取 64 KiB，安装继续完整长度与 SHA256 校验；中断后保留断点，网络故障最多三次尝试，连续 60 秒无响应才重试。
- 外部助手默认通过独立后台管理当前档案，提供可复制的 MCP 配置、连接检查和受控工具；独立接管仍为可选模式，断开助手后服务继续运行，停止后保持未启动。通过本应用后台模式生成的 Codex MCP 配置使用 600 秒调用超时，以容纳模型冷加载。
- 左上角统一软件 Logo 与当前版本，点击进入独立应用更新页；发现新版本时显示标签，更新页支持离线查看当前版本的中英文日志。
- 总览服务卡片新增“接入 API”，提供代码调用、Cherry Studio、OpenCode 和 Claude Code 指引，按当前服务地址及模型名生成可复制配置。
- 调整启动和下载设置的布局，并修复 Linux 本机扫描被无关或权限受限的 Python 进程打断的问题。
- 重截 0.1.4 双语工作区、公共设置、连接、更新与监控截图，同步产品封面、官网功能说明和文档中心；新增系统说明并更新接口约定，官网更新日志从本文件生成。
- 发布优先复用同一源码提交的完整 CI 安装包；Windows 与 Linux 各三个独立原生测试 runner 和安装包编译并行，要求同一 attempt 全部八个 job 成功并汇总核验完整覆盖。缩小 Rust 依赖缓存，保留原测试超时、安装启动、版本签名、实际资产验签与校验和门禁。
- Windows 实机完成 MCP 启停、断开后继续运行、停止不自动恢复、模型恢复和推理检查；配置文件哈希保持一致。Benchmark、调优和下载流程完成隔离浏览器检查，Benchmark 和调优界面另经安装后桌面交互验收。真实 GPU Benchmark 测量、完整调优、GPU 长时压测、Linux 系统 DEB 安装及客户端跨版本自动更新仍需独立验收。


#### 功能截图

以下为 0.1.4 发布时的界面截图，使用隔离演示数据；图中数值仅用于展示界面。点击图片可查看原图。

##### Benchmark 场景与压力测试

[![Benchmark 场景与压力测试](docs/screenshots/changelog/0.1.4/benchmark.zh.webp)](docs/screenshots/changelog/0.1.4/benchmark.zh.webp)

##### 公共聊天默认值

[![公共聊天默认值](docs/screenshots/changelog/0.1.4/common-chat-settings.zh.webp)](docs/screenshots/changelog/0.1.4/common-chat-settings.zh.webp)

##### API 与外部助手

[![API 与外部助手](docs/screenshots/changelog/0.1.4/connections.zh.webp)](docs/screenshots/changelog/0.1.4/connections.zh.webp)

##### 显存与会话工具

[![显存与会话工具](docs/screenshots/changelog/0.1.4/runtime-tools.zh.webp)](docs/screenshots/changelog/0.1.4/runtime-tools.zh.webp)

##### Strata 下载来源与网络测试

[![Strata 下载来源与网络测试](docs/screenshots/changelog/0.1.4/runtime-download-settings.zh.webp)](docs/screenshots/changelog/0.1.4/runtime-download-settings.zh.webp)

##### 服务状态与实时监控

[![服务状态与实时监控](docs/screenshots/changelog/0.1.4/service-status.zh.webp)](docs/screenshots/changelog/0.1.4/service-status.zh.webp)

##### 桌面监控浮条

[![桌面监控浮条](docs/screenshots/changelog/0.1.4/floating-monitor.zh.webp)](docs/screenshots/changelog/0.1.4/floating-monitor.zh.webp)

##### 版本与应用更新

[![版本与应用更新](docs/screenshots/changelog/0.1.4/app-updates.zh.webp)](docs/screenshots/changelog/0.1.4/app-updates.zh.webp)


### English

- Add a Benchmark workspace with seven scenario suites, fixed concurrency and ramp-up stress tests, configurable prompt/output lengths, warmup, repeated-input cache tests, cancellation, report history and JSON / CSV export.
- Centralize eight common chat defaults, API/external-assistant connections and VRAM/session tools in Settings. New models inherit by default; existing models retain their own values, with per-model inheritance controls and changes taking effect on the next request. Preserve previous model-specific values when only advanced options are edited.
- Record time to first token, request duration, P50/P95, input/output tokens, input-processing and generation rates, and cache hits separately; coordinate chat, tuning, service controls and updates while a test runs.
- Compact Tuning and Benchmark so common parameters and start actions fit on the first screen. Show speed/GPU trends, VRAM/RAM usage and context progress in the service-status panel, retaining service controls and workspace links and removing recent tuning. Show throughput, running/queued requests, CPU/GPU load, temperature and power in the bottom status bar. Label idle throughput as the last generation, hide stale live values during collection failures, and recheck health and metrics after a process changes.
- Add an optional floating desktop monitor with drag, resize, keep-on-top and return-to-main controls. Closing it preserves the main application; read-only sampling never starts or restores the background or model service.
- Restrict the monitor window to sampling and showing the main window, rejecting other application commands. Failed status checks no longer authorize operations with cached process data; reconnections wait for fresh metrics while normal background refresh retains valid readings.
- Apply verified stop results immediately and replace stop controls with a not-started state and start actions. Continue compatible status queries when background path checks defer an upgrade; explicit stop never upgrades or restarts the background.
- Group navigation by Daily use, Models & services and Application, placing Settings last. Let the App updates card fill the available width and wrap release notes in narrow windows.
- Fix tuning Agent tool contracts, final JSON output, interrupted-task recovery and Windows port-release races. Updates and recovery wait for the original managed processes to release their ports while continuing to reject external listeners.
- Fix Windows package-path and application-parent identity checks and improve update-metadata reuse. Add API usage compatibility for the reviewed Strata 0.1.43 source, retaining engine validation, configuration protection and rollback checks.
- Keep official GitHub as the default runtime source and add GH Proxy, GHProxy, custom HTTPS templates/fixed URLs and local ZIPs. All sources match the official package to the current CUDA12/CUDA13/HIP engine. Saved sources can be tested for availability and resumption even when current, without stopping services. Network tests read at most 64 KiB; installation still validates full length and SHA256. Interrupted downloads retain partial data, with up to three attempts and retries after 60 seconds without a response.
- Let external assistants manage the current profile through the independent background by default, with copyable MCP configuration, connection checks and controlled tools. Independent handoff remains optional; disconnecting preserves running services and stopped services stay stopped. Codex MCP configurations generated for this background-managed mode use a 600-second call timeout for cold model loading.
- Use the application logo and current version in the top-left corner, linking to a dedicated App updates page. Mark available updates and provide offline bilingual notes for the installed version.
- Add an API integration entry to the Overview service card with code, Cherry Studio, OpenCode and Claude Code guides and copyable configuration based on the current service address and model name.
- Refine startup/download settings and fix Linux local scans being interrupted by unrelated or permission-restricted Python processes.
- Recapture bilingual 0.1.4 workspaces, common settings, connections, updates and monitors; refresh product covers, website features and documentation. Add system explanations, update interface contracts and generate website release notes from this file.
- Reuse installers only from complete CI for the exact source commit. Three independent native runners on each of Windows and Linux run alongside installer builds; all eight jobs from one attempt must succeed with complete aggregate coverage. Reduce Rust dependency caches while retaining original test deadlines, installation/startup, signed-version, actual-asset signature and checksum gates.
- Windows hardware checks covered MCP start/stop, continued operation after disconnect, stopped-service preservation, model restoration and inference; configuration hashes remained unchanged. Benchmark, tuning and download flows passed isolated browser checks, with additional installed-desktop interaction checks for the Benchmark and Tuning interfaces. Real GPU Benchmark measurements, full tuning, sustained GPU stress, Linux system-level DEB installation and client cross-version automatic updates still require separate validation.


#### Feature screenshots

These screenshots show the interface at the 0.1.4 release, using isolated demonstration data. Displayed values illustrate the interface. Click an image to open the original.

##### Benchmark scenarios and stress tests

[![Benchmark scenarios and stress tests](docs/screenshots/changelog/0.1.4/benchmark.en.webp)](docs/screenshots/changelog/0.1.4/benchmark.en.webp)

##### Common chat defaults

[![Common chat defaults](docs/screenshots/changelog/0.1.4/common-chat-settings.en.webp)](docs/screenshots/changelog/0.1.4/common-chat-settings.en.webp)

##### API and external assistants

[![API and external assistants](docs/screenshots/changelog/0.1.4/connections.en.webp)](docs/screenshots/changelog/0.1.4/connections.en.webp)

##### VRAM and session tools

[![VRAM and session tools](docs/screenshots/changelog/0.1.4/runtime-tools.en.webp)](docs/screenshots/changelog/0.1.4/runtime-tools.en.webp)

##### Strata download sources and network test

[![Strata download sources and network test](docs/screenshots/changelog/0.1.4/runtime-download-settings.en.webp)](docs/screenshots/changelog/0.1.4/runtime-download-settings.en.webp)

##### Service status and live monitoring

[![Service status and live monitoring](docs/screenshots/changelog/0.1.4/service-status.en.webp)](docs/screenshots/changelog/0.1.4/service-status.en.webp)

##### Floating desktop monitor

[![Floating desktop monitor](docs/screenshots/changelog/0.1.4/floating-monitor.en.webp)](docs/screenshots/changelog/0.1.4/floating-monitor.en.webp)

##### Version and app updates

[![Version and app updates](docs/screenshots/changelog/0.1.4/app-updates.en.webp)](docs/screenshots/changelog/0.1.4/app-updates.en.webp)


## [0.1.3] - 2026-10-12

### 中文

- 聊天加入 JSON / JSON Schema、长文复用和高级生成参数，发送前按当前引擎核验支持情况。
- 新增模型文件检查、下载来源与显卡选择；支持 Swift IQ3_S 格式。
- 新增会话保存/恢复、逐槽位监控、输入处理速度，以及按引擎能力提供的显存调整。
- 接入官方 MCP 连接检查和安装目录管理交接，加入专家适应策略调优候选。
- 移除逐项“详情”和重复小字，常用操作直接显示；启动设置改为分类选择，帮助集中到标题入口。
- 修复 Windows 路径映射造成的开机启动误判，保留外来启动项与文件校验保护。
- Windows 中文聊天、JSON、长文缓存、会话存取、双并发和管理交接已实机验证；低 RAM 常驻模式不支持在线显存调整。完整长时间调优、新模型下载及跨登录自启动未包含在本轮实测中。

### English

- Add JSON / JSON Schema responses, document reuse and advanced generation controls with fresh engine capability checks before sending.
- Add model-file inspection and download-source/GPU choices, including the Swift IQ3_S format.
- Add engine session save/restore, per-slot monitoring, input-processing rates and capability-gated VRAM resizing.
- Integrate official MCP connection checks, installation management handoff and adaptive expert tuning candidates.
- Remove repeated disclosure rows and explanatory text, show common controls directly and group startup settings by category.
- Correct Windows startup checks for mapped paths while retaining foreign-registration and staged-file protections.
- Windows chat, structured output, document caching, session storage, parallel requests and handoff were tested on real hardware. Online VRAM resizing is unsupported in resident low-RAM mode; full tuning, new model downloads and Windows login-cycle startup were not tested in this pass.

## [0.1.2] - 2026-10-11

### 中文

- 在 CI 与签名发布中串行运行完整的 Linux 原生测试，避免多个隔离后台同时冷启动；补充启动失败的子进程与 IPC 诊断，保留原有断言、时间限制和发布门禁。
- 调优报告成功完成后保留其完成时间，避免后台成功回调再次改写已完成的报告。
- 现有 Windows 运行环境更新时保留配置，并恢复更新前正在运行的服务。
- 改善 Windows 本机检测，避免已退出的临时 Python 进程干扰扫描；更新前再次核验实际服务、安装目录和监听归属。
- 受支持运行时增加 5/15/30 分钟临时请求正文诊断，仅在 RAM 保留，关闭或到期清空；用户已有 `api_monitor` 配置单独管理。
- 核验登录自启动注册项的后台程序、完整哈希及数据目录，损坏或同名外部项显示可行动诊断，不自动认领。
- 保存窗口位置、尺寸和最大化状态，恢复时按显示器工作区与 DPI 夹紧，并处理最大化跨屏移动。
- 明确官方引擎 ZIP 更新只支持匹配的 Windows x64 包；Linux 保留版本和发布日志查看。
- 官网优先展示已公开稳定版，仅在没有稳定版时明确回退预览版；缺失或来源不符的安装资产不启用下载。
- 修复安装重新检测、API 使用统计和请求诊断的自动刷新闪烁。
- API 使用统计作为常用入口，请求正文查看移至可选的高级诊断。
- 精简 API 统计和总览的说明文字，统计口径与采集信息默认折叠。
- 合并总览的当前服务与服务控制卡片，启停操作放在右侧，并区分按钮颜色。
- 总览快捷入口统一布局并区分颜色，移除重复的受管与进程归属信息；精简模型页入口和工具栏。
- 移除模型使用向导与重复说明，将监控入口上移，底部状态栏改为动态 Token 速度与请求负载。
- 总览未启用模型时提供“最近启用”或选择模型入口，停止状态显示“未启动”；移除卡片内的参数对比和运行环境卡片的重复模型入口。
- “任务与日志”成为独立菜单，集中查看准备、下载、更新任务与日志；参数比较继续在调优页进行。
- 重新打开应用连接已有后台，不因保存过模型选择而启动服务。冷启动和旧档案交接保留停止状态；应用升级只恢复升级前实际运行且通过核验的受管服务及其模型加载状态。
- 登录自启动只启动后台，模型服务手动启用；“运行期间保持模型就绪”仅在启用服务后保持加载，不在打开应用或登录时自动启用模型。
- 应用和 Strata 更新先展示当前语言的版本日志，经用户确认后执行。
- 区分图像支持与后台检查状态，提供图像服务快捷配置和文件检查。
- 按实际主模型归并本机模型，在配置下拉列表展示运行状态、参数和真实时间记录。
- 统一图形与 JSON 配置编辑，支持保存、复制新配置和带恢复副本的删除。
- 配置页通过浮动入口展示当前模型的全部配置，hover 显示操作并支持删除 JSON；保护未保存编辑，标明下一次请求生效或保存后重启生效。
- 支持预览模型文件和空间占用后删除，保护运行中的模型与仍被其他配置引用的文件。

### English

- Run the complete Linux native tests serially in CI and signed releases to avoid simultaneous isolated background cold starts, and retain child-process and IPC startup diagnostics without weakening assertions, deadlines or release gates.
- Preserve a successfully completed tuning report's completion time instead of rewriting it in the background success callback.
- Preserve configurations and restore the previously running service when updating an existing Windows runtime.
- Improve Windows local detection so exited temporary Python processes do not disrupt scans, and recheck the actual service, installation directory and listener ownership before an update.
- Add 5/15/30-minute temporary request-body diagnostics on supported runtimes, retaining bodies only in RAM and clearing them on disable or expiry; existing user `api_monitor` settings remain separately managed.
- Validate login-startup registration against the background binary, full hash and data directory, with actionable diagnostics for damaged or foreign entries instead of claiming them.
- Save window position, size and maximized state, clamp restoration to monitor work areas and DPI, and track maximized moves between displays.
- Limit official engine ZIP updates to matching Windows x64 packages; retain Linux version and release-note browsing.
- Prefer published stable releases on the website, explicitly fall back to previews only when no stable exists, and disable missing or foreign download assets.
- Fix flickering during installation detection, API usage refresh and request diagnostics.
- Keep API usage in the main navigation and move request body inspection into optional diagnostics.
- Simplify overview and API usage text; collapse statistical definitions and collection details by default.
- Merge the overview service and control cards, placing service actions on the right with distinct colors.
- Align and color the overview shortcuts, remove redundant managed-service and ownership labels, and simplify model navigation and its toolbar.
- Remove the model guide and redundant text, move monitoring above tuning, and show live token throughput and request load in the status bar.
- Offer a recently enabled model or model selection when Overview has no enabled service, show stopped services as Not started, and remove parameter comparisons and duplicate model links from the cards.
- Give Tasks & logs its own menu for preparation, download and update tasks and logs; keep parameter comparisons in Tuning.
- Reconnect to an existing background when reopening the app without starting services from a saved selection. Cold startup and legacy handoff preserve stopped services; app upgrades restore only verified services that were actually running before the upgrade, with their previous model-loading state.
- Start only the background at sign-in and enable model services manually. Keep the running model ready applies after enabling a service; it does not enable models when opening the app or signing in.
- Show localized release notes and require confirmation before app or Strata updates.
- Clarify image support and background checks, and add vision setup with file validation.
- Group local entries by main-model assets, with configuration details, running state and recorded timestamps in the selector.
- Share configuration files between graphical and JSON editors, with save, copy and recoverable deletion.
- Show the current model's complete configuration list from a floating entry, reveal actions on hover and support JSON deletion; protect unsaved edits and distinguish next-request changes from settings that require a restart.
- Preview model files and disk usage before deletion, protecting running models and files referenced by other configurations.

## [0.1.1] - Unpublished

### 中文

- 源码 `33190cf6294ae11787f40b0f5fd6dc29e072cee3` 的 [main CI 38100739579](https://github.com/hongfaqiu/strata-manager/actions/runs/38100739579)两平台通过；[签名 Release 38102509861](https://github.com/hongfaqiu/strata-manager/actions/runs/38102509861)的 Windows 构建与安装门禁成功，但 Linux 的三个隔离后台生命周期测试均在首次 IPC 就绪检查约 5.2 秒后失败，publish 跳过，此版本未公开。
- 保留不可移动的 `v0.1.1` 标签与失败记录。旧夹具未记录子进程退出状态或 stderr，实际启动失败原因尚未确定；debug 后台在发布 IPC 前计算自身完整哈希，并发启动的资源竞争仅为待验证假设。修复使用新候选 0.1.2。

### English

- Both platforms passed [main CI 38100739579](https://github.com/hongfaqiu/strata-manager/actions/runs/38100739579) for source `33190cf6294ae11787f40b0f5fd6dc29e072cee3`. Windows build and installation gates passed in [signed Release 38102509861](https://github.com/hongfaqiu/strata-manager/actions/runs/38102509861), but all three isolated Linux background lifecycle tests failed at their initial IPC readiness check after about 5.2 seconds. Publish was skipped; this version was not published.
- Keep the immutable `v0.1.1` tag and failure records. The previous fixture did not record child exit status or stderr, so the actual startup failure remains unknown. Concurrent resource contention while debug backgrounds hash their complete executables before publishing IPC is an unverified hypothesis. Continue fixes in candidate 0.1.2.

## [0.1.0] - Unpublished

### 中文

- 此候选未公开发布。保留原版本标签和失败记录；公开版本与安装包请查看后续发布记录。

### English

- This candidate was not published. Its tag and failed workflow records are retained; see subsequent releases for public versions and installers.

## [0.1.0-beta.2] - 2026-10-10 (UTC)

### 中文

- 发布 Windows x64 NSIS、Linux x64 AppImage 和 DEB，以及三份 Tauri 更新签名、latest.json 和 SHA256SUMS，共八项公开资产。
- [签名发布流水线](https://github.com/hongfaqiu/strata-manager/actions/runs/38080808731)的 Windows、Linux 与发布任务均成功，对应源码 `0db2fea5128144fe2fe00cca992bd5139c831508`。发布门禁核验资产、更新元数据和真实签名，预览版不覆盖稳定更新通道。
- [beta.2 发布页](https://github.com/hongfaqiu/strata-manager/releases/tag/v0.1.0-beta.2)记录此版本；该历史结果不证明后续 0.1.0 候选已通过，也不代表真实 GPU、登录自启动或客户端跨版本更新已验收。

### English

- Publish Windows x64 NSIS, Linux x64 AppImage and DEB, three Tauri update signatures, latest.json and SHA256SUMS: eight public assets.
- Windows, Linux and publish jobs all passed in the [signed release workflow](https://github.com/hongfaqiu/strata-manager/actions/runs/38080808731), for source `0db2fea5128144fe2fe00cca992bd5139c831508`. Release guards validate assets, updater metadata and actual signatures; this preview does not replace the stable update channel.
- The [beta.2 release page](https://github.com/hongfaqiu/strata-manager/releases/tag/v0.1.0-beta.2) records that version. Its historical result does not establish a passing 0.1.0 candidate, real GPU use, login startup or client cross-version updater acceptance.

## [0.1.0-beta.1] - 2026-10-11

### 中文

- 首个公开预览版，提供 Windows x64 安装包及 Linux x64 AppImage、DEB。
- 集中管理本机模型、聊天、后台服务、API 使用统计与参数调优。
- 支持中文和英文、浅色和深色主题。
- 模型权重和 Strata 运行时独立安装；预览版不替换稳定更新通道。

### English

- First public preview with Windows x64 installer and Linux x64 AppImage and DEB packages.
- Manage local models, chat, background services, API usage and tuning in one workspace.
- Support Chinese and English, plus light and dark themes.
- Model weights and the Strata runtime are installed separately. This preview does not replace the stable update channel.
