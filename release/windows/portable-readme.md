# Winc 便携版（自定义构建）

Winc 是一个用 Rust 写的原生代码编辑器，界面在 CPU 上渲染。这份是自定义构建：
基于上游 [DEEIX-AI/Winc](https://github.com/DEEIX-AI/Winc) 的 `846c0e4f`，加上了常驻活动栏、
Git 面板开关等界面改动。

## 怎么用

1. 解压到任意目录。不要放在 `Program Files` 下，那里写配置需要管理员权限。
2. 双击 `winc.exe` 启动，也可以运行 `bin\winc.cmd`。

程序以便携模式运行：配置、最近打开的目录、未保存内容的备份都写在同目录的 `data` 文件夹里，
不会写到你的用户目录。删掉 `data` 文件夹后，winc 会改回写用户目录。

## 文件图标

压缩包里的 `icons` 文件夹是 winc 的文件类型图标（json、markdown、python、rust 等）。
图标靠 Windows 注册表生效，光解压不会显示。运行一次注册脚本即可，不需要管理员权限：

    powershell -ExecutionPolicy Bypass -File .\register-file-types.ps1

这一步把 Winc 加进这些文件的「打开方式」列表，**不改默认程序**，双击行为不变。
想立刻看到图标，把常用类型的默认程序交给 winc：

    powershell -ExecutionPolicy Bypass -File .\register-file-types.ps1 -TakeOver -Types json,md,py,rs,toml,yaml

原来的默认程序会备份到 `file-types-backup.json`，随时可以撤销：

    powershell -ExecutionPolicy Bypass -File .\register-file-types.ps1 -Restore

加上 `-ContextMenu` 会注册右键菜单「用 Winc 打开」和「在 Winc 中打开」。

注意：接管之后，双击这些文件会用 winc 打开，例如 `.py` 不再直接运行。
移动 winc 目录之后需要重新运行一次脚本，因为注册表里记的是绝对路径。

## 已知情况

- 没有做代码签名。Windows 可能弹出 SmartScreen 提示，点「更多信息」→「仍要运行」。
- 没有自动更新。换版本时重新下载压缩包，解压覆盖即可，记得保留 `data` 文件夹。
- 远程主机（SSH）功能附带的服务进程来自上游构建，位于压缩包根目录的 `winc-server-*`。
