# 把新编译的 winc.exe 和 winc-pty.exe 替换进 D:\Tools\Winc。
# 用法：先关掉正在运行的 winc 窗口，然后执行：
#   pwsh -File D:\Dev\Workspace\small-tools\winc\scripts\deploy-winc.ps1
#
# 脚本会：等 winc 退出 → 备份旧文件 → 复制新文件 → 校验哈希 → 重新启动。

$ErrorActionPreference = 'Stop'

$src = 'D:\Dev\Workspace\small-tools\winc\target\release'
$dst = 'D:\Tools\Winc'

# 等用户关掉正在运行的 winc（最多等 120 秒）。
$deadline = (Get-Date).AddSeconds(120)
while ((Get-Date) -lt $deadline) {
    $running = Get-Process -Name winc -ErrorAction SilentlyContinue
    if (-not $running) { break }
    Write-Host "等待 winc 退出（PID $($running.Id -join ', ')）…"
    Start-Sleep -Seconds 3
}
$running = Get-Process -Name winc -ErrorAction SilentlyContinue
if ($running) {
    throw "winc 仍在运行（PID $($running.Id -join ', ')），请先关掉窗口再试。"
}

# 成套替换的文件：主程序和它的终端辅助进程要一起换，两者之间的协议有版本号
# （`crates/winc-pty/src/protocol.rs` 的 `VERSION`），混用会握手失败。
$files = @('winc.exe', 'winc-pty.exe')

# 备份。
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$bak = "D:\Tools\Winc-backup-$stamp"
New-Item -ItemType Directory -Force -Path $bak | Out-Null
foreach ($name in $files) {
    Copy-Item "$dst\$name" $bak -Force
}
Write-Host "已备份旧文件到 $bak"

# 替换并校验哈希。
foreach ($name in $files) {
    Copy-Item "$src\$name" "$dst\$name" -Force
    $a = (Get-FileHash "$src\$name" -Algorithm SHA256).Hash
    $b = (Get-FileHash "$dst\$name" -Algorithm SHA256).Hash
    if ($a -ne $b) {
        throw "$name 哈希不一致：源 $a，部署 $b"
    }
    Write-Host "$name 已替换，哈希一致：$a" -ForegroundColor Green
}

# 重新启动，验证能起来。
#
# `--launcher` 让 winc 把窗口进程转到后台、命令立即返回（见 `crates/winc-app/src/shell_command.rs`
# 的 `detach`）：启动脚本拿到的这个进程会自己正常退出，所以不能看它是否退出，要按部署目录里的
# exe 找到真正在跑的窗口进程。
Start-Process -FilePath "$dst\winc.exe" -ArgumentList '--launcher' -WorkingDirectory $dst | Out-Null
Start-Sleep -Seconds 4
$live = Get-Process -Name winc -ErrorAction SilentlyContinue |
    Where-Object { $_.Path -eq "$dst\winc.exe" }
if (-not $live) {
    throw "winc 没有起来：启动 4 秒后找不到 $dst\winc.exe 的进程。"
}
$window = $live | Select-Object -First 1
Write-Host "winc 已启动，PID $($window.Id)，内存 $([math]::Round($window.WorkingSet64 / 1MB, 1)) MB" -ForegroundColor Green
