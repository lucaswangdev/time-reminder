# 起来活动一下（TimeReminder）

一款安静、克制的 macOS 菜单栏久坐提醒应用，采用 Rust + `iced 0.14` 原生构建，无 Dock 图标、低资源占用，支持 **Anthropic 暖羊皮纸日间主题** 与 **暖炭黑夜间主题** 一键切换。

<p align="center">
  <img src="assets/screenshot-light.png" alt="日间模式 · Anthropic 暖羊皮纸主题" width="46%" />
  &nbsp;&nbsp;
  <img src="assets/screenshot-dark.png" alt="夜间模式 · Anthropic 暖炭黑主题" width="46%" />
</p>
<p align="center">
  <sub>左：日间暖羊皮纸主题（#FAF9F5 + #D97757）｜右：夜间暖炭黑主题（#191817 + #D97757）</sub>
</p>

---

## 核心特性

- **科学默认节奏**：出厂默认 **每 30 分钟** 温和提醒起身活动（健康优先档），支持 1–60 分钟自定义。
- **智能空闲与休眠重置**：自动检测系统键鼠空闲时长（默认 5 分钟）与合盖休眠，离开电脑后自动重新计时，不误打扰。
- **无干扰悬浮提醒卡**：到期居中弹出温和提醒卡片，支持「我起来了」重置计时或「N 分钟后再提醒」贪睡延后。
- **Anthropic 双主题**：支持日间暖纸（`#FAF9F5` + `#D97757`）与夜间暖炭（`#191817` + `#D97757`）一键切换并自动持久化。

---

## 为什么默认设为 30 分钟？（健康科学依据）

`TimeReminder` 默认采用 **健康优先档（30 分钟）**，基于以下权威医学临床实验与人体工学研究结论：

| 权威来源 | 核心建议 | 关键研究结论 |
|---|---|---|
| **哥伦比亚大学医学中心（Dr. Keith Diaz，2023 临床实验）** | **每坐 30 分钟，轻度走动 5 分钟** | 在测试了「每 30/60 分钟走动 1/5 分钟」等多种组合后，每 30 分钟走动 5 分钟是唯一同时显著改善血糖与血压的最佳剂量：餐后血糖峰值降低 **58%**，血压明显下降，疲劳感与情绪也有显著改善。 |
| **康奈尔大学人体工学系（Dr. Alan Hedge，「20-8-2 法则」）** | **每 30 分钟一个循环**（坐 20 分钟 + 站 8 分钟 + 走动/拉伸 2 分钟） | 强调「频繁变换姿态」比单纯久站更重要；连续保持同一静态姿势超过 30 分钟就会开始累积肌肉疲劳和下肢循环阻力。 |
| **世界卫生组织（WHO 久坐行为指南）** | **尽可能打断连续久坐**，不设死板分钟数，但核心原则是「Every move counts」 | 明确指出哪怕每天有规律锻炼，长时间连续不间断久坐仍会独立增加心血管与代谢风险；每隔 30–45 分钟起身倒水、走动或远眺即可有效打断风险累积。 |

> **使用建议**：默认 **30 分钟** 为最推荐的健康优先档；若处于深度编码或写作心流场景，可在偏好设置中调整为 **45 分钟**，建议尽量不超过 60 分钟。

---

## 下载安装

### 方式一：直接下载安装包（推荐，无需安装 Rust）

前往 [GitHub Releases](https://github.com/lucaswangdev/time-reminder/releases/latest) 按芯片架构下载对应的 `.dmg` 安装包（约 4.6–4.9 MB）：

- **Apple Silicon（M1 / M2 / M3 / M4）**：`TimeReminder-*-macos-arm64.dmg`
- **Intel Mac**：`TimeReminder-*-macos-x86_64.dmg`

安装步骤：
1. 双击打开 `.dmg`，将 **TimeReminder.app** 拖入 `Applications` 文件夹；
2. 首次打开若 macOS 提示「无法验证开发者」或「已损坏」（因开源免费项目未购买 Apple 开发者公证），在终端执行一次以下命令后即可正常打开：

```bash
xattr -cr /Applications/TimeReminder.app
```

### 方式二：从源码构建

```bash
# 运行单元测试
cargo test --workspace

# 构建当前架构 .app 包（产物：target/release/TimeReminder.app）
bash scripts/bundle.sh

# 打包 .dmg 安装镜像（支持指定架构）
bash scripts/dmg.sh                       # 当前本机架构
bash scripts/dmg.sh aarch64-apple-darwin  # Apple Silicon (arm64)
bash scripts/dmg.sh x86_64-apple-darwin   # Intel (x86_64)
```

---

## 配置文件

用户偏好（提醒间隔、贪睡时长、空闲重置时长、日/夜间主题）以原子写入方式持久化在：

```text
~/Library/Application Support/time-reminder/config.json
```

## License

MIT
