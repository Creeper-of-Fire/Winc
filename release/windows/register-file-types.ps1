#Requires -Version 5.1
<#
.SYNOPSIS
    为便携版 winc 注册文件类型、文档图标与「打开方式」。

.DESCRIPTION
    只写当前用户的注册表（HKCU），不需要管理员权限。注册表里记录的路径取脚本所在的目录，
    所以 winc 可以放在任意位置；移动目录之后需要重新运行一次。

    默认只做两件事，不改变任何类型的默认程序，双击行为不变：
      1. 为每个类型注册 winc.<类型>，带 winc 自己的文档图标和打开命令；
      2. 把 Winc 列入这些类型的「打开方式」列表。

    图标要生效，需要该类型的默认程序是 winc.<类型>。两种办法：
      - 手动：右键文件 → 打开方式 → 选择其他应用 → Winc → 勾选「始终使用此应用」；
      - 自动：给脚本加 -TakeOver，由脚本把默认程序改成 winc。原有关联会备份，可用 -Restore 撤销。

.PARAMETER TakeOver
    把类型的默认程序设为 winc，图标立即生效。接管后双击这些文件会用 winc 打开，
    例如 .py 不再直接运行。建议配合 -Types 只接管常用类型。

.PARAMETER Types
    只处理这些扩展名（不带点，不区分大小写），例如 -Types json,md,py。省略时处理全部类型。

.PARAMETER Restore
    撤销 -TakeOver 改动的默认关联，并删除 winc 注册的类型与「打开方式」条目。

.PARAMETER ContextMenu
    额外注册右键菜单：文件的「用 Winc 打开」，以及文件夹和文件夹空白处的「在 Winc 中打开」。

.EXAMPLE
    powershell -ExecutionPolicy Bypass -File .\register-file-types.ps1
    只注册，不改默认程序。

.EXAMPLE
    powershell -ExecutionPolicy Bypass -File .\register-file-types.ps1 -TakeOver -Types json,md,py,rs
    注册并接管这几个类型，图标立即生效。

.EXAMPLE
    powershell -ExecutionPolicy Bypass -File .\register-file-types.ps1 -Restore
    还原默认关联并移除注册。
#>

[CmdletBinding()]
param(
    [switch]$TakeOver,
    [string[]]$Types,
    [switch]$Restore,
    [switch]$ContextMenu
)

$ErrorActionPreference = 'Stop'

# 注册表里记录的是脚本所在目录的绝对路径，winc 移动后要重新运行。
$root = $PSScriptRoot
if (-not $root) { $root = (Get-Location).Path }
$exe = Join-Path $root 'winc.exe'
$iconDir = Join-Path $root 'icons'
$backupFile = Join-Path $root 'file-types-backup.json'

if (-not (Test-Path -LiteralPath $exe)) { throw "找不到 winc.exe：$exe" }
if (-not (Test-Path -LiteralPath $iconDir)) { throw "找不到 icons 目录：$iconDir" }

# 类型与文档图标的对应关系，与 release/windows/installer.nsi 的 ForEachFileType 一致。
$fileTypes = @(
    @{ T = 'ASD'; I = 'code' }, @{ T = 'ASH'; I = 'script' }, @{ T = 'ASTRO'; I = 'markup' },
    @{ T = 'ATOM'; I = 'markup' }, @{ T = 'AXAML'; I = 'markup' }, @{ T = 'BASH'; I = 'script' },
    @{ T = 'BB'; I = 'code' }, @{ T = 'BZL'; I = 'python' }, @{ T = 'C'; I = 'c' },
    @{ T = 'CC'; I = 'c' }, @{ T = 'CFG'; I = 'config' }, @{ T = 'CJ'; I = 'code' },
    @{ T = 'CJS'; I = 'javascript' }, @{ T = 'CL'; I = 'code' }, @{ T = 'CLJ'; I = 'code' },
    @{ T = 'CLJC'; I = 'code' }, @{ T = 'CLJS'; I = 'code' }, @{ T = 'CLS'; I = 'markup' },
    @{ T = 'CMAKE'; I = 'code' }, @{ T = 'CODE-WORKSPACE'; I = 'project' }, @{ T = 'CONF'; I = 'config' },
    @{ T = 'CPP'; I = 'c' }, @{ T = 'CPPM'; I = 'c' }, @{ T = 'CS'; I = 'code' },
    @{ T = 'CSPROJ'; I = 'markup' }, @{ T = 'CSS'; I = 'style' }, @{ T = 'CSV'; I = 'table' },
    @{ T = 'CSX'; I = 'code' }, @{ T = 'CTS'; I = 'typescript' }, @{ T = 'CU'; I = 'c' },
    @{ T = 'CUH'; I = 'c' }, @{ T = 'CXX'; I = 'c' }, @{ T = 'DART'; I = 'code' },
    @{ T = 'DESKTOP'; I = 'config' }, @{ T = 'DIFF'; I = 'text' }, @{ T = 'DOCKERFILE'; I = 'config' },
    @{ T = 'DTS'; I = 'code' }, @{ T = 'DTSI'; I = 'code' }, @{ T = 'DTX'; I = 'markup' },
    @{ T = 'EDN'; I = 'code' }, @{ T = 'ENV'; I = 'config' }, @{ T = 'EPUB'; I = 'text' },
    @{ T = 'ERL'; I = 'code' }, @{ T = 'ESCRIPT'; I = 'code' }, @{ T = 'ETS'; I = 'code' },
    @{ T = 'EX'; I = 'code' }, @{ T = 'EXS'; I = 'code' }, @{ T = 'FISH'; I = 'script' },
    @{ T = 'FS'; I = 'code' }, @{ T = 'FSI'; I = 'code' }, @{ T = 'FSPROJ'; I = 'markup' },
    @{ T = 'FSX'; I = 'code' }, @{ T = 'GD'; I = 'code' }, @{ T = 'GEMSPEC'; I = 'code' },
    @{ T = 'GEOJSON'; I = 'json' }, @{ T = 'GO'; I = 'go' }, @{ T = 'GODOT'; I = 'config' },
    @{ T = 'GQL'; I = 'code' }, @{ T = 'GRADLE'; I = 'code' }, @{ T = 'GRAPHQL'; I = 'code' },
    @{ T = 'GRAPHQLS'; I = 'code' }, @{ T = 'GROOVY'; I = 'code' }, @{ T = 'H'; I = 'c' },
    @{ T = 'HCL'; I = 'code' }, @{ T = 'HH'; I = 'c' }, @{ T = 'HPP'; I = 'c' },
    @{ T = 'HRL'; I = 'code' }, @{ T = 'HS'; I = 'code' }, @{ T = 'HSC'; I = 'code' },
    @{ T = 'HTM'; I = 'markup' }, @{ T = 'HTML'; I = 'markup' }, @{ T = 'HTTP'; I = 'code' },
    @{ T = 'HXX'; I = 'c' }, @{ T = 'INF'; I = 'config' }, @{ T = 'INI'; I = 'config' },
    @{ T = 'INL'; I = 'c' }, @{ T = 'INO'; I = 'c' }, @{ T = 'IPP'; I = 'c' },
    @{ T = 'IPR'; I = 'project' }, @{ T = 'IXX'; I = 'c' }, @{ T = 'JAI'; I = 'code' },
    @{ T = 'JAVA'; I = 'code' }, @{ T = 'JBUILDER'; I = 'code' }, @{ T = 'JL'; I = 'code' },
    @{ T = 'JS'; I = 'javascript' }, @{ T = 'JSON'; I = 'json' }, @{ T = 'JSON5'; I = 'json' },
    @{ T = 'JSONC'; I = 'json' }, @{ T = 'JSONL'; I = 'json' }, @{ T = 'JSX'; I = 'javascript' },
    @{ T = 'KML'; I = 'markup' }, @{ T = 'KSH'; I = 'script' }, @{ T = 'KT'; I = 'code' },
    @{ T = 'KTS'; I = 'code' }, @{ T = 'LESS'; I = 'style' }, @{ T = 'LIQUID'; I = 'markup' },
    @{ T = 'LISP'; I = 'code' }, @{ T = 'LOG'; I = 'text' }, @{ T = 'LSP'; I = 'code' },
    @{ T = 'LTX'; I = 'markup' }, @{ T = 'LUA'; I = 'code' }, @{ T = 'LUAU'; I = 'code' },
    @{ T = 'M'; I = 'code' }, @{ T = 'MAK'; I = 'script' }, @{ T = 'MARKDOWN'; I = 'markdown' },
    @{ T = 'MD'; I = 'markdown' }, @{ T = 'MDOWN'; I = 'markdown' }, @{ T = 'MERMAID'; I = 'code' },
    @{ T = 'MJS'; I = 'javascript' }, @{ T = 'MK'; I = 'script' }, @{ T = 'MKD'; I = 'markdown' },
    @{ T = 'MKDN'; I = 'markdown' }, @{ T = 'ML'; I = 'code' }, @{ T = 'MLI'; I = 'code' },
    @{ T = 'MLL'; I = 'code' }, @{ T = 'MLY'; I = 'code' }, @{ T = 'MM'; I = 'code' },
    @{ T = 'MMD'; I = 'code' }, @{ T = 'MTS'; I = 'typescript' }, @{ T = 'NDJSON'; I = 'json' },
    @{ T = 'NIX'; I = 'code' }, @{ T = 'NJK'; I = 'markup' }, @{ T = 'NOMAD'; I = 'code' },
    @{ T = 'NU'; I = 'script' }, @{ T = 'NUNJUCKS'; I = 'markup' }, @{ T = 'NUSPEC'; I = 'markup' },
    @{ T = 'PATCH'; I = 'text' }, @{ T = 'PDF'; I = 'text' }, @{ T = 'PHP'; I = 'code' },
    @{ T = 'PHP3'; I = 'code' }, @{ T = 'PHP4'; I = 'code' }, @{ T = 'PHP5'; I = 'code' },
    @{ T = 'PHP8'; I = 'code' }, @{ T = 'PHPS'; I = 'code' }, @{ T = 'PHTML'; I = 'code' },
    @{ T = 'PL'; I = 'code' }, @{ T = 'PLIST'; I = 'markup' }, @{ T = 'PM'; I = 'code' },
    @{ T = 'POD'; I = 'code' }, @{ T = 'PODSPEC'; I = 'code' }, @{ T = 'PROPERTIES'; I = 'config' },
    @{ T = 'PROPS'; I = 'markup' }, @{ T = 'PROTO'; I = 'code' }, @{ T = 'PS1'; I = 'script' },
    @{ T = 'PSD1'; I = 'script' }, @{ T = 'PSGI'; I = 'code' }, @{ T = 'PSM1'; I = 'script' },
    @{ T = 'PY'; I = 'python' }, @{ T = 'PYI'; I = 'python' }, @{ T = 'R'; I = 'code' },
    @{ T = 'RAKE'; I = 'code' }, @{ T = 'RB'; I = 'code' }, @{ T = 'RBI'; I = 'code' },
    @{ T = 'REST'; I = 'code' }, @{ T = 'RESX'; I = 'markup' }, @{ T = 'ROCKSPEC'; I = 'code' },
    @{ T = 'RPROFILE'; I = 'code' }, @{ T = 'RS'; I = 'rust' }, @{ T = 'RSS'; I = 'markup' },
    @{ T = 'SASS'; I = 'style' }, @{ T = 'SC'; I = 'code' }, @{ T = 'SCALA'; I = 'code' },
    @{ T = 'SCSS'; I = 'style' }, @{ T = 'SERVICE'; I = 'config' }, @{ T = 'SH'; I = 'script' },
    @{ T = 'SQL'; I = 'code' }, @{ T = 'STAR'; I = 'python' }, @{ T = 'STORYBOARD'; I = 'markup' },
    @{ T = 'STY'; I = 'markup' }, @{ T = 'SUBLIME-PROJECT'; I = 'project' }, @{ T = 'SV'; I = 'code' },
    @{ T = 'SVELTE'; I = 'markup' }, @{ T = 'SVG'; I = 'markup' }, @{ T = 'SVH'; I = 'code' },
    @{ T = 'SWIFT'; I = 'code' }, @{ T = 'T'; I = 'code' }, @{ T = 'TAB'; I = 'table' },
    @{ T = 'TARGETS'; I = 'markup' }, @{ T = 'TEX'; I = 'markup' }, @{ T = 'TF'; I = 'code' },
    @{ T = 'TFTEST'; I = 'code' }, @{ T = 'TFVARS'; I = 'code' }, @{ T = 'TOML'; I = 'config' },
    @{ T = 'TPP'; I = 'c' }, @{ T = 'TRES'; I = 'config' }, @{ T = 'TS'; I = 'typescript' },
    @{ T = 'TSCN'; I = 'config' }, @{ T = 'TSV'; I = 'table' }, @{ T = 'TSX'; I = 'typescript' },
    @{ T = 'TXT'; I = 'text' }, @{ T = 'TYP'; I = 'code' }, @{ T = 'V'; I = 'code' },
    @{ T = 'VBPROJ'; I = 'markup' }, @{ T = 'VCXPROJ'; I = 'markup' }, @{ T = 'VH'; I = 'code' },
    @{ T = 'VUE'; I = 'markup' }, @{ T = 'WEBMANIFEST'; I = 'json' }, @{ T = 'WINC-PROJECT'; I = 'project' },
    @{ T = 'WSDL'; I = 'markup' }, @{ T = 'WXML'; I = 'markup' }, @{ T = 'WXS'; I = 'code' },
    @{ T = 'WXSS'; I = 'style' }, @{ T = 'XAML'; I = 'markup' }, @{ T = 'XCSCHEME'; I = 'markup' },
    @{ T = 'XHTML'; I = 'markup' }, @{ T = 'XIB'; I = 'markup' }, @{ T = 'XML'; I = 'markup' },
    @{ T = 'XSD'; I = 'markup' }, @{ T = 'XSL'; I = 'markup' }, @{ T = 'XSLT'; I = 'markup' },
    @{ T = 'YAML'; I = 'config' }, @{ T = 'YML'; I = 'config' }, @{ T = 'ZIG'; I = 'code' },
    @{ T = 'ZON'; I = 'code' }, @{ T = 'ZSH'; I = 'script' }
)

$classes = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Software\Classes', $true)
if ($null -eq $classes) { throw '无法打开 HKCU\Software\Classes' }
$fileExts = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey(
    'Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts', $true)
$appPaths = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey(
    'Software\Microsoft\Windows\CurrentVersion\App Paths', $true)

function Set-RegValue {
    param([string]$Path, [string]$Name, [string]$Value)
    $key = $classes.CreateSubKey($Path)
    if ([string]::IsNullOrEmpty($Name)) {
        $key.SetValue('', $Value, [Microsoft.Win32.RegistryValueKind]::String)
    } else {
        $key.SetValue($Name, $Value, [Microsoft.Win32.RegistryValueKind]::String)
    }
    $key.Close()
}

function Get-RegValue {
    param([string]$Path, [string]$Name)
    $key = $classes.OpenSubKey($Path)
    if ($null -eq $key) { return $null }
    try { return $key.GetValue($Name) } finally { $key.Close() }
}

function Remove-RegKey {
    param([string]$Path)
    if ($null -ne $classes.OpenSubKey($Path)) { $classes.DeleteSubKeyTree($Path, $false) }
}

# 键里既没有值也没有子键时删除它，与安装器的 /ifempty 一样，不留空键。
function Remove-EmptyKey {
    param([string]$Path)
    $key = $classes.OpenSubKey($Path)
    if ($null -eq $key) { return }
    $empty = ($key.GetValueNames().Count -eq 0 -and $key.GetSubKeyNames().Count -eq 0)
    $key.Close()
    if ($empty) { $classes.DeleteSubKey($Path, $false) }
}

# 用户在资源管理器里选定的默认程序优先于类型默认值，接管时必须先记下再删掉。
function Get-UserChoice {
    param([string]$Extension)
    if ($null -eq $fileExts) { return $null }
    $key = $fileExts.OpenSubKey('.' + $Extension + '\UserChoice')
    if ($null -eq $key) { return $null }
    try { return $key.GetValue('ProgId') } finally { $key.Close() }
}

function Remove-UserChoice {
    param([string]$Extension)
    if ($null -eq $fileExts) { return $false }
    $key = $fileExts.OpenSubKey('.' + $Extension, $true)
    if ($null -eq $key) { return $false }
    try {
        if ($null -eq $key.OpenSubKey('UserChoice')) { return $false }
        $key.DeleteSubKeyTree('UserChoice')
        return $true
    } finally { $key.Close() }
}

# 让资源管理器重新读取关联与图标。
function Update-Shell {
    # 同一会话里再次调用时类型已经存在，重复定义会报错。
    if ($null -eq ('WincShell' -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class WincShell {
    [DllImport("shell32.dll")]
    public static extern void SHChangeNotify(int eventId, uint flags, IntPtr item1, IntPtr item2);
}
'@
    }
    [WincShell]::SHChangeNotify(0x08000000, 0, [IntPtr]::Zero, [IntPtr]::Zero)
}

$selected = $fileTypes
if ($Types) {
    $wanted = @($Types | ForEach-Object { $_.Trim().TrimStart('.').ToUpperInvariant() })
    $selected = @($fileTypes | Where-Object { $wanted -contains $_.T })
    $known = @($fileTypes | ForEach-Object { $_.T })
    $unknown = @($wanted | Where-Object { $known -notcontains $_ })
    if ($unknown.Count -gt 0) {
        Write-Host "以下扩展名不在支持列表中，已跳过：$($unknown -join ', ')" -ForegroundColor Yellow
    }
    if ($selected.Count -eq 0) { throw '没有可处理的类型' }
}

if ($Restore) {
    $restored = 0
    if (Test-Path -LiteralPath $backupFile) {
        $backup = Get-Content -LiteralPath $backupFile -Raw | ConvertFrom-Json
        foreach ($entry in $backup) {
            $path = '.' + $entry.Extension
            $key = $classes.CreateSubKey($path)
            if ([string]::IsNullOrEmpty($entry.Default)) {
                $key.DeleteValue('', $false)
            } else {
                $key.SetValue('', $entry.Default, [Microsoft.Win32.RegistryValueKind]::String)
            }
            $key.Close()
            Remove-UserChoice $entry.Extension | Out-Null
            $restored++
        }
        Remove-Item -LiteralPath $backupFile -Force
    }

    foreach ($type in $fileTypes) {
        Remove-RegKey ('winc.' + $type.T)
        $ext = $classes.OpenSubKey('.' + $type.T + '\OpenWithProgids', $true)
        if ($null -ne $ext) {
            $ext.DeleteValue('winc.' + $type.T, $false)
            $ext.Close()
        }
        Remove-EmptyKey ('.' + $type.T + '\OpenWithProgids')
        Remove-EmptyKey ('.' + $type.T)
    }
    Remove-RegKey 'Applications\winc.exe'
    Remove-RegKey 'winc'
    if ($null -ne $appPaths) { $appPaths.DeleteSubKeyTree('winc.exe', $false) }
    # .winc-project 只有在仍然指向 winc 时才撤销，别的程序接管后不动它。
    if ((Get-RegValue '.winc-project' '') -eq 'winc.WINC-PROJECT') {
        $key = $classes.CreateSubKey('.winc-project')
        $key.DeleteValue('', $false)
        $key.Close()
        Remove-EmptyKey '.winc-project'
    }
    foreach ($verb in @('*', 'Directory', 'Directory\Background')) {
        Remove-RegKey ($verb + '\shell\winc')
    }
    Update-Shell
    Write-Host "已还原 $restored 个类型的默认关联，并移除 winc 的注册信息。" -ForegroundColor Green
    Write-Host '注：资源管理器里手动选定的默认程序无法原样恢复，需要时请重新选择一次。'
    return
}

# 默认程序与用户选择只在接管前记录一次，重复接管不覆盖最初的备份。
if ($TakeOver) {
    $backup = @()
    if (Test-Path -LiteralPath $backupFile) {
        $backup = @(Get-Content -LiteralPath $backupFile -Raw | ConvertFrom-Json)
    }
    $recorded = @($backup | ForEach-Object { $_.Extension })
    foreach ($type in $selected) {
        if ($recorded -contains $type.T) { continue }
        $backup += [pscustomobject]@{
            Extension  = $type.T
            Default    = (Get-RegValue ('.' + $type.T) '')
            UserChoice = (Get-UserChoice $type.T)
        }
    }
    $backup | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath $backupFile -Encoding UTF8
}

$command = '"' + $exe + '" "%1"'
foreach ($type in $selected) {
    $progid = 'winc.' + $type.T
    Set-RegValue $progid '' ($type.T + ' File')
    Set-RegValue ($progid + '\DefaultIcon') '' (Join-Path $iconDir ($type.I + '.ico'))
    Set-RegValue ($progid + '\shell\open\command') '' $command
    Set-RegValue ('.' + $type.T + '\OpenWithProgids') $progid ''
    Set-RegValue 'Applications\winc.exe\SupportedTypes' ('.' + $type.T) ''
}
Write-Host "已注册 $($selected.Count) 个文件类型。" -ForegroundColor Green

Set-RegValue 'Applications\winc.exe' '' 'Winc'
Set-RegValue 'Applications\winc.exe' 'FriendlyAppName' 'Winc'
Set-RegValue 'Applications\winc.exe\DefaultIcon' '' (Join-Path $iconDir 'file.ico')
Set-RegValue 'Applications\winc.exe\shell\open\command' '' $command

# .winc-project 是 winc 自己的项目文件，没有别的程序认领，直接设为默认。
Set-RegValue '.winc-project' '' 'winc.WINC-PROJECT'

# winc://file/<绝对路径>[:行[:列]] 用 winc 打开文件或目录。
Set-RegValue 'winc' '' 'URL:Winc'
Set-RegValue 'winc' 'URL Protocol' ''
Set-RegValue 'winc\DefaultIcon' '' ($exe + ',0')
Set-RegValue 'winc\shell\open\command' '' ('"' + $exe + '" "%1"')

# 运行对话框与地址栏可以直接输入 winc。
if ($null -ne $appPaths) {
    $key = $appPaths.CreateSubKey('winc.exe')
    $key.SetValue('', $exe, [Microsoft.Win32.RegistryValueKind]::String)
    $key.Close()
}

if ($ContextMenu) {
    Set-RegValue '*\shell\winc' '' '用 Winc 打开'
    Set-RegValue '*\shell\winc' 'Icon' ($exe + ',0')
    Set-RegValue '*\shell\winc\command' '' $command
    foreach ($verb in @('Directory', 'Directory\Background')) {
        Set-RegValue ($verb + '\shell\winc') '' '在 Winc 中打开'
        Set-RegValue ($verb + '\shell\winc') 'Icon' ($exe + ',0')
        Set-RegValue ($verb + '\shell\winc\command') '' ('"' + $exe + '" "%V"')
    }
    Write-Host '已注册右键菜单。' -ForegroundColor Green
}

if ($TakeOver) {
    $taken = 0
    foreach ($type in $selected) {
        Set-RegValue ('.' + $type.T) '' ('winc.' + $type.T)
        if (Remove-UserChoice $type.T) { $taken++ }
    }
    Write-Host "已把 $($selected.Count) 个类型的默认程序设为 winc，图标现在生效。" -ForegroundColor Green
    if ($taken -gt 0) {
        Write-Host "其中 $taken 个类型原本有手动选定的默认程序，已重置（备份在 file-types-backup.json）。"
    }
    Write-Host '如果图标没有立刻变化，重启资源管理器或稍等片刻。'
}

Update-Shell
