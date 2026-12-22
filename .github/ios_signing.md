未签名的 iOS 安装包，需要自行签名后才能安装，支持 iOS 16 及以上。

**签名要求**

- 需要付费的 Apple 开发者账号。VPN 依赖 Network Extension 权限，免费 Apple ID 无法使用。
- 主 App 和扩展 `PlugIns/PacketTunnel.appex` 都要签名，各用各的描述文件。
- 扩展的 Bundle ID 必须是主 App 的 Bundle ID 加 `.tunnel`，例如 `com.example.flclash` 和 `com.example.flclash.tunnel`。
- 两个描述文件都要开启 Network Extensions（Packet Tunnel），并加入同一个 App Group。App Group 的名字可以自定，每个描述文件只加这一个。

The IPA is unsigned. Sign it with a paid Apple developer account: the app and `PlugIns/PacketTunnel.appex` each need a
profile with Network Extensions (Packet Tunnel) and the same single App Group, and the extension's bundle ID must be the
app's plus `.tunnel`.
