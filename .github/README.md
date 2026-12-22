<div align="center">

<img src="../assets/images/icon.png" alt="FlClash" width="88">

# FlClash for iOS

[FlClash](https://github.com/concord-net/FlClash) 有 Android、Windows、macOS 和 Linux 版，唯独没有 iOS。<br>
这个 fork 只做一件事：把缺的那一块补上。

**简体中文** · [English](#english) · [上游 README](../README_zh_CN.md)

[![iOS build](https://github.com/Arispex/FlClash/actions/workflows/ios.yaml/badge.svg?branch=ios)](https://github.com/Arispex/FlClash/actions/workflows/ios.yaml)
[![iOS 16+](https://img.shields.io/badge/iOS-16%2B-000000?style=flat-square&logo=apple&logoColor=white)](#安装)
[![Upstream](https://img.shields.io/badge/upstream-concord--net%2FFlClash-F44847?style=flat-square&logo=github)](https://github.com/concord-net/FlClash)
[![License](https://img.shields.io/badge/license-GPL--3.0-blue?style=flat-square)](../LICENSE)

</div>

> [!NOTE]
> 这是个人维护的非官方版本，与上游团队无关。
> 要用 Android 或桌面版，请直接去[上游下载](https://github.com/concord-net/FlClash/releases/latest)，这里不提供。

## 谁负责什么

| 上游 | 这里 |
| --- | --- |
| 界面、功能、Concord 内核 | 让它们在 iOS 上跑起来 |
| Android、Windows、macOS、Linux | iPhone |
| 新功能和通用问题的修复 | 定期同步，不另起炉灶 |

`main` 是上游的镜像，一个字不改；所有 iOS 的工作都在 `ios` 分支上：

```mermaid
gitGraph
   commit id: "上游"
   branch ios
   commit id: "VPN 扩展"
   commit id: "系统标签栏"
   checkout main
   commit id: "上游更新"
   checkout ios
   merge main id: "同步"
   commit id: "继续适配"
```

## 为 iOS 做了什么

- **系统 VPN**：Concord 内核运行在 Packet Tunnel 扩展里，由 iOS 管理。退出 App，代理照常工作。
- **系统标签栏**：导航栏换成 iOS 原生的，位置由系统决定。
- **其余保持原样**：配置、代理组、规则、连接、日志，都是上游的那一套。

在 iPhone Duo 上，标签栏会跟着姿势走：

<p align="center">
  <img src="assets/duo-tab-bar.svg" alt="iPhone Duo 合上或横向展开时，标签栏在侧边；竖向展开时，标签栏在底部" width="92%">
</p>

## 安装

这里只提供**未签名的 IPA**，需要自己签名。

1. 登录 GitHub，打开[最近成功的构建](https://github.com/Arispex/FlClash/actions/workflows/ios.yaml?query=branch%3Aios+is%3Asuccess)，点进最新一次，在页面底部的 Artifacts 下载并解压。
2. 按[签名要求](ios_signing.md)签名并安装。

> [!IMPORTANT]
> 必须有**付费的 Apple 开发者账号**。VPN 所需的 Network Extension 权限不对免费 Apple ID 开放，免费账号签名后无法使用代理。

## 目前的限制

- iPad 还没有测试过。
- 暂不支持用 `clash://` 等链接导入配置，请在 App 内添加。
- 暂不支持按需连接。
- iOS 只给 VPN 扩展 50 MB 内存，特别大的规则集可能导致连接中断。

## 自己构建

需要一台装有 Xcode 27 的 Mac，以及 Flutter、Go 和 Rust，版本见[上游说明](../README_zh_CN.md#从源码构建)。

```bash
git clone --recursive https://github.com/Arispex/FlClash.git
cd FlClash
flutter pub get
make package-ios METHOD=unsigned
```

产物在 `dist/`。想参与维护，或者让 AI 帮忙合并上游，先读[维护文档](../.agents/ios-fork.md)。

## 遇到问题

只在 iOS 上出现的问题与上游无关，请不要去上游反馈。
在官方的 Android 或桌面版上也能复现的，再去[上游提 Issue](https://github.com/concord-net/FlClash/issues)。

## 致谢

这个 App 的绝大部分来自 [FlClash](https://github.com/concord-net/FlClash) 和 [Concord](https://github.com/concord-net/concord) 的作者们。觉得好用，请先给上游点一颗 Star。

与上游一样，以 [GPL-3.0](../LICENSE) 协议发布。

---

## English

An unofficial fork that adds the one platform [FlClash](https://github.com/concord-net/FlClash) does not cover: iOS.
Everything else is synced from upstream. `main` mirrors it untouched, and the iOS work lives on `ios`.

- The Concord core runs in a Packet Tunnel extension, so the proxy keeps working after you quit the app.
- Navigation uses the system tab bar, which iOS places by itself, iPhone Duo included.
- Builds are **unsigned IPAs**, kept as artifacts of the
  [latest successful runs](https://github.com/Arispex/FlClash/actions/workflows/ios.yaml?query=branch%3Aios+is%3Asuccess).
  Signing takes a **paid Apple developer account**; see the [requirements](ios_signing.md).
- Not there yet: iPad testing, importing a profile from a link, and on-demand connection.

For Android and desktop, use the [upstream releases](https://github.com/concord-net/FlClash/releases/latest). Please do
not report iOS-only problems upstream.
