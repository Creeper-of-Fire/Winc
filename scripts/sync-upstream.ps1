<#
.SYNOPSIS
    把 upstream/dev 的更新并进 winc-custom（rebase，不产生 merge commit）。

.DESCRIPTION
    同步上游只走 rebase：在 GitHub 网页上点 merge 会留下合并提交，历史会越来越乱，
    冲突也不好回退。这个脚本把整套流程封起来：

        git fetch upstream
        git checkout winc-custom
        git rebase upstream/dev
        git push --force-with-lease origin winc-custom   （只有加了 -Push 才做）

    遇到冲突时脚本会停下来并说明怎么继续或怎么完全退回，不会自作主张处理。

.EXAMPLE
    pwsh scripts/sync-upstream.ps1
    只在本地 rebase，不推送；推送前可以先看一眼历史。

.EXAMPLE
    pwsh scripts/sync-upstream.ps1 -Push
    rebase 成功后一并推送到 origin/winc-custom。
#>
[CmdletBinding()]
param(
    # rebase 成功后推送到 origin/winc-custom
    [switch]$Push
)

$ErrorActionPreference = 'Stop'

function Invoke-Git {
    param([Parameter(ValueFromRemainingArguments = $true)][string[]]$Args)
    & git @Args
    if ($LASTEXITCODE -ne 0) { throw "git $($Args -join ' ') 失败（退出码 $LASTEXITCODE）" }
}

$repo = & git rev-parse --show-toplevel
if ($LASTEXITCODE -ne 0) { throw '不在 git 仓库里' }
Set-Location $repo

# 远端名对不上就早说：脚本按 origin=自己的 fork、upstream=上游的约定写。
$remotes = & git remote
foreach ($name in 'origin', 'upstream') {
    if ($remotes -notcontains $name) { throw "缺少远端 $name" }
}
$upstreamUrl = (& git remote get-url upstream)
if ($upstreamUrl -notmatch 'DEEIX-AI/Winc') {
    throw "upstream 指向的不是上游仓库（是 $upstreamUrl）"
}

# 已跟踪文件有未提交的改动就不能 rebase：先让使用者自己决定怎么处置，不要替他 stash。
# 未跟踪的文件不影响 rebase，放行；万一和目标分支的文件重名，git 自己会报错。
$dirty = & git status --porcelain --untracked-files=no
if ($dirty) {
    throw "工作区有未提交的改动，先提交或 stash 再同步：`n$($dirty -join "`n")"
}

Write-Host '拉取上游…'
Invoke-Git fetch upstream

$current = & git rev-parse --abbrev-ref HEAD
if ($current -ne 'winc-custom') {
    Invoke-Git checkout winc-custom
}

$before = & git rev-parse --short HEAD
Write-Host "rebase upstream/dev 到 $before 上…"

# rebase 有冲突时 git 自己会停下来，脚本只是把后续该做什么讲清楚。
& git rebase upstream/dev
if ($LASTEXITCODE -ne 0) {
    Write-Host ''
    Write-Host 'rebase 停在冲突上。解决冲突后：' -ForegroundColor Yellow
    Write-Host '  git add <改好的文件>'
    Write-Host '  git rebase --continue'
    Write-Host '想完全退回同步之前的样子：'
    Write-Host '  git rebase --abort'
    exit 1
}

$after = & git rev-parse --short HEAD
Write-Host "rebase 完成：$before -> $after"

if ($Push) {
    Write-Host '推送到 origin/winc-custom…'
    Invoke-Git push --force-with-lease origin winc-custom
    Write-Host '已推送。' -ForegroundColor Green
}
else {
    Write-Host ''
    Write-Host '本地已是最新。确认历史无误后再推送：'
    Write-Host '  git log --oneline upstream/dev..winc-custom'
    Write-Host '  pwsh scripts/sync-upstream.ps1 -Push'
}
