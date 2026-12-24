# 安全策略

FrpTray 会在本机保存 frps Token，并通过 `frpc.exe` 暴露 TCP 端口，请谨慎处理安全问题。

## 报告漏洞

请不要在公开 Issue 中发布 Token、服务器地址、配置或日志内容。请通过 GitHub 仓库的私密漏洞报告功能（Security → Report a vulnerability）联系维护者：

https://github.com/ACGNworld/FrpTray/security/advisories/new

报告中请尽量包含：

- 受影响的版本或提交
- 复现步骤
- 可能的影响
- 你建议的修复方式（如有）

## 不在范围内

- 用户自行填写的公网 frps 服务器配置或弱 Token
- 未限制远端访问来源导致的暴露
- 第三方 frp 二进制本身的问题（请反馈给 https://github.com/fatedier/frp ）
- 已由 Windows Defender 报告的 frp 官方包误报/检测问题
