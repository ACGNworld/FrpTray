# 贡献指南

感谢愿意改进 FrpTray。提交前请先确认以下事项。

## 开发与测试

环境：Windows x64、.NET Framework 4.8（使用系统自带的 `csc.exe`）、PowerShell 7。

```powershell
# 构建（使用仓库内的 frpc.exe，无需额外下载）
.\build.ps1

# 完整构建并准备测试环境（需要先把官方 frp_0.72.1_windows_amd64.zip 放到根目录并命名为 release.zip）
.\build.ps1 -Full

# 运行测试
.\test.ps1
.\test-job.ps1
```

- 根目录的 `frpc.exe`、`FrpTray.exe` 与 `LICENSE-frp.txt` 被刻意纳入版本控制，以便克隆后直接使用；修改 `FrpTray.cs` 后请运行 `.\build.ps1` 并一并提交更新后的 `FrpTray.exe`。
- 不要提交 `release.zip`、`package/`、`vendor/`、其他 `*.exe`、`*.zip`、`*.bak` 等生成物或二进制文件。
- 不要提交真实的服务器地址、Token、日志或本机的 `%LOCALAPPDATA%\FrpTray` 配置。
- 测试只应使用回环地址和临时目录，不得连接公网服务器。

## 代码风格与许可证

- 保持单文件 `FrpTray.cs` 与现有脚本的简洁风格，避免引入不必要的依赖。
- 新增源文件请在文件头加入 MPL-2.0 声明：

  ```
  This Source Code Form is subject to the terms of the Mozilla Public
  License, v. 2.0. If a copy of the MPL was not distributed with this
  file, You can obtain one at https://mozilla.org/MPL/2.0/.
  ```

- 提交的代码视为按 MPL-2.0 授权。

## 提交 PR

1. 说明修改目的和影响范围。
2. 确认 `.\build.ps1 -Full`、`.\test.ps1`、`.\test-job.ps1` 均通过。
3. 界面文案使用中文；日志或错误信息如需变更请同步更新 README。
4. 涉及安全问题请不要公开提交 Issue，先查看 [SECURITY.md](SECURITY.md)。
