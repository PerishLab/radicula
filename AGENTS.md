# Radicula

工作开始时及交付或关闭 Issue 前，均须阅读规范的 [PerishLab 交付治理](https://github.com/PerishLab/.github/blob/main/GOVERNANCE.md)。该文件拥有组织级 Issue、拉取请求、验收、版本与发布政策；本文件只保留本仓章程与硬约束，禁止复写组织法源。

## Question

封域合法边界是「单一被探索能力问题 ↔ 单一落地产品」，而非按「无 CLI 的纯库产物形态」聚拢杂物。`PerishLab/radicula#92` 已废止「纯库聚合仓」反模式，并将本仓裁决为 `[过渡冻结]` 遗产维护态：在下游存量 Rust 控制面仍消费本仓产物的过渡期内，仅维持现存公开库契约，不再承接新的能力问题或 `.sx` 生产。此前由本仓以聚合形态承担的多概念成本，按单概念唯一主权拆入各自封域。

## Responsibility

本仓处于 `[过渡冻结]` 遗产维护态，仅维持现存 `crates/*` 与 `packages/*`，供 `plumb`、`concord`、`hanlin` 等存量 Rust 控制面消费。无 umbrella 库、CLI、API 或应用程序；仓库规模仅覆盖现存库所需。

核心对象：

- **公开 Rust 库**：`crates/*` 中各自独立、公开职责正交的可发布 crate。
- **公开 JavaScript 库**：必要时的 `packages/*` 发布单元。
- **封闭根工作区**：全仓共享的 Cargo 虚拟工作区与统一依赖解析，由根级清单与 `plumb.toml` 声明。

## Invariants

- 本仓是 PerishLab 库依赖图中的封闭根工作区（closed root workspace）。内部库仅允许构成 DAG，且公开职责正交。
- 严禁直接或通过第三方包触达其他 PerishLab 产品库。
- Cargo 清单为真实依赖边的唯一权威；Plumb 在交付前校验全部分支（normal / build / dev / proc-macro / optional / platform 及生成代码）的完整闭包。内部成环拒绝；未限定的闭包证据保持 `unknown`。禁止添加冗余边列表、合并无关分组，或关闭根检查以放行边。
- 技术分组只描述能力，不授予依赖例外。
- 执行已发布域 CLI 做检查与分发，处于库依赖图之外。本 Rust 契约不主张未支持的语言或目标覆盖。
- 全仓共享唯一版本号与单一发布协议。

## Non-goals

- 严禁新增公共库概念，或把本仓重新当作多概念纯库聚合仓。
- 严禁迁入或新建任何 `.sx`（Simplex）源码或 Lemma。
- 不提供 CLI、API 或应用程序。
- 不引入独立子包版本或额外发布协议。
- 不为「看起来完整」而创建空工作区、占位包或产品脚手架。

## Authorities

- 决策、进展与验收记入本仓 GitHub Issue / PR 时间线；架构存续裁决见 `PerishLab/radicula#92`，本章程升级见 `PerishLab/radicula#95`。
- 依赖边与闭包以 Cargo 清单为唯一权威，由 Plumb 在交付前校验。
- 仓库形状、发布声明与座位以根级 `plumb.toml` 为收敛入口；Ectropy 边界与授权记在其中。
- 组织级 Issue、验收、版本与发布政策以 [GOVERNANCE.md](https://github.com/PerishLab/.github/blob/main/GOVERNANCE.md) 为准；封域骨架以 [governance/bailiwick.md](https://github.com/PerishLab/.github/blob/main/governance/bailiwick.md) 为准。
- `--help`、源码与测试回答调用与行为细节；本文件不复写这些表面。

### Gaps

新能力问题与 `.sx` Lemma 不在本仓孵化；`Conduit` / `Store` / `Consensus` 等概念的唯一主权落位由 `PerishLab/radicula#93`、`#94` 与 `PerishLab/plumb#840` 等承接议题推进。本 Charter 只陈述当前过渡冻结事实。

## Verification

- 仓库基线与每次变更须通过：`plumb doctor .`、`plumb guard`、`cargo fmt --all --check`、`cargo clippy --locked --workspace --all-targets -- -D warnings`、`cargo test --locked --workspace`、`ectropy .`。
- 依赖与根闭包证据以 Plumb 交付前校验为准；内部成环或未限定闭包不得当作通过。

## Exit

**Retire（退役）**：当下游存量 Rust 控制面完成换血或剥离、不再消费本仓产物时，整仓冻结归档。
