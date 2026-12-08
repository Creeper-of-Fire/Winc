# 替换 D:\Tools\Winc\winc.exe 为新编译的版本。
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

# 备份。
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$bak = "D:\Tools\Winc-backup-$stamp"
New-Item -ItemType Directory -Force -Path $bak | Out-Null
Copy-Item "$dst\winc.exe" $bak -Force
Write-Host "已备份旧文件到 $bak"

# 替换。
Copy-Item "$src\winc.exe" "$dst\winc.exe" -Force

# 校验哈希。
$a = (Get-FileHash "$src\winc.exe" -Algorithm SHA256).Hash
$b = (Get-FileHash "$dst\winc.exe" -Algorithm SHA256).Hash
if ($a -ne $b) {
    throw "哈希不一致：源 $a，部署 $b"
}
Write-Host "winc.exe 已替换，哈希一致：$a" -ForegroundColor Green

# 重新启动，验证能起来。
$proc = Start-Process -FilePath "$dst\winc.exe" -ArgumentList '--launcher' -WorkingDirectory $dst -PassThru
Start-Sleep -Seconds 4
if ($proc.HasExited) {
    throw "winc 启动后立刻退出，退出码 $($proc.ExitCode)"
}
Write-Host "winc 已启动，PID $($proc.Id)，内存 $([math]::Round($proc.WorkingSet64 / 1MB, 1)) MB" -ForegroundColor Green
