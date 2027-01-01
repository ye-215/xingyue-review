#Requires -Version 5.1
# 星阅 Windows 真机测试（XY-PLAN-038 WP1 最小闭环）
# 仅使用现有 XINGYUE_DATA_DIR 与 env 变量驱动应用；不引入 --self-test 参数。

[CmdletBinding()]
param(
    [ValidateSet('all', 'startup', 'reader', 'discover-shelf', 'search-switch', 'import-source-cover', 'webview2', 'low-memory', 'external-smoke', 'external-stress')]
    [string]$Scenario = 'all',
    [switch]$KeepData,
    [switch]$NoScreenshots,
    [int]$TimeoutSeconds = 60,
    [switch]$SkipHashCheck,
    [switch]$Perf,
    [int]$Repeat = 5,
    [string]$ExternalCorpusDir = '',
    [int]$DurationSeconds = 0,
    [int]$Concurrency = 0
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$Scenario = $Scenario.ToLowerInvariant()

$script:PackRoot = Split-Path -Parent $PSScriptRoot
$script:StartedAt = Get-Date
$script:RunId = $script:StartedAt.ToString('yyyyMMdd-HHmmss') + '-' + [guid]::NewGuid().ToString('N').Substring(0, 8)
$script:Steps = New-Object System.Collections.ArrayList
$script:Metrics = New-Object System.Collections.ArrayList
$script:ManualItems = @(
    '125%/150% DPI 视觉确认',
    '系统字体回退观感确认',
    '差异截图人工确认（WP3 起）'
)
$script:Result = 'fail'
$script:FailureCategory = $null
$script:ExitCode = 1
$script:DoctorRan = $false
$script:DataDir = $null
$script:ReportDir = $null
$script:TestRoot = $null
$script:AppVersion = 'unknown'
$script:Commit = 'unknown'
$script:Tag = 'unknown'
$script:EffectiveScenario = $Scenario
$script:RepeatCount = 1
$script:PendingScenariosNote = ''
$script:WindowsVersion = 'unknown'
$script:Arch = 'unknown'
$script:ScalePercent = 0
$script:WebView2Runtime = 'missing'

function Write-TextFile {
    param([string]$Path, [string]$Content)
    $parent = Split-Path -Parent $Path
    if ($parent -and -not (Test-Path -LiteralPath $parent)) {
        New-Item -ItemType Directory -Path $parent -Force | Out-Null
    }
    $encoding = New-Object -TypeName System.Text.UTF8Encoding -ArgumentList $false
    [System.IO.File]::WriteAllText($Path, $Content, $encoding)
}

function Read-TextFile {
    param([string]$Path)
    if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) {
        return ''
    }
    $text = Get-Content -LiteralPath $Path -Raw -Encoding UTF8 -ErrorAction SilentlyContinue
    if ($null -eq $text) {
        return ''
    }
    return [string]$text
}

function Protect-Text {
    param([string]$Text)
    if ($null -eq $Text) {
        return ''
    }
    $value = [string]$Text
    $pairs = @(
        @($script:ReportDir, '<report-dir>'),
        @($script:DataDir, '<data-dir>'),
        @($script:TestRoot, '<test-root>'),
        @($script:PackRoot, '<test-pack>'),
        @($env:USERPROFILE, '<user-profile>'),
        @($env:TEMP, '<temp>')
    )
    foreach ($pair in $pairs) {
        $old = [string]$pair[0]
        if ($old -and $old.Length -gt 3) {
            $value = $value.Replace($old, [string]$pair[1])
        }
    }
    return $value
}

function Add-Step {
    param(
        [string]$Name,
        [string]$Result,
        [long]$DurationMs,
        $ErrorCategory = $null,
        [string]$Note = ''
    )
    $entry = [ordered]@{
        name = $Name
        result = $Result
        duration_ms = [long]$DurationMs
        error = $ErrorCategory
    }
    if (-not [string]::IsNullOrWhiteSpace($Note)) {
        $entry['note'] = $Note
    }
    [void]$script:Steps.Add($entry)
}

function Stop-WithFailure {
    param(
        [string]$StepName,
        [string]$Category,
        [string]$Message,
        [long]$DurationMs = 0
    )
    Add-Step -Name $StepName -Result 'fail' -DurationMs $DurationMs -ErrorCategory $Category
    $script:FailureCategory = $Category
    throw $Message
}

function Read-VersionInfo {
    $info = @{}
    $versionPath = Join-Path $script:PackRoot 'VERSION.txt'
    if (Test-Path -LiteralPath $versionPath -PathType Leaf) {
        foreach ($line in (Get-Content -LiteralPath $versionPath -Encoding UTF8)) {
            if ($line -match '^([A-Za-z0-9_-]+)\s+(.+)$') {
                $info[$Matches[1]] = $Matches[2].Trim()
            }
        }
    }
    return $info
}

function Get-WindowsVersion {
    try {
        $os = Get-CimInstance -ClassName Win32_OperatingSystem -ErrorAction Stop
        return ([string]$os.Caption + ' (' + [System.Environment]::OSVersion.VersionString + ')')
    } catch {
        return [System.Environment]::OSVersion.VersionString
    }
}

function Get-Architecture {
    $raw = [string]$env:PROCESSOR_ARCHITECTURE
    $upper = $raw.ToUpperInvariant()
    if ($upper -eq 'AMD64') { return 'x86_64' }
    if ($upper -eq 'ARM64') { return 'arm64' }
    if ($upper -eq 'X86') { return 'x86' }
    if ([string]::IsNullOrWhiteSpace($raw)) { return 'unknown' }
    return $raw.ToLowerInvariant()
}

function Get-ScalePercent {
    try {
        Add-Type -AssemblyName System.Drawing -ErrorAction Stop
        $graphics = [System.Drawing.Graphics]::FromHwnd([IntPtr]::Zero)
        $dpi = $graphics.DpiX
        $graphics.Dispose()
        if ($dpi -gt 0) {
            return [int][Math]::Round(($dpi / 96.0) * 100.0)
        }
    } catch {
    }
    return 0
}

function Get-WebView2RuntimeStatus {
    $keys = @(
        'HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}',
        'HKLM:\SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}',
        'HKCU:\SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'
    )
    foreach ($key in $keys) {
        $item = Get-ItemProperty -Path $key -ErrorAction SilentlyContinue
        if ($null -ne $item) {
            $pv = [string]$item.pv
            if (-not [string]::IsNullOrWhiteSpace($pv) -and $pv -ne '0.0.0.0') {
                return 'present'
            }
        }
    }
    return 'missing'
}

function Test-PackFiles {
    $required = @(
        'xingyue-reader-desktop.exe',
        'xy-doctor.exe',
        'browser-assist\browser-assist.exe',
        'browser-assist\WebView2Loader.dll',
        'run-win-test.cmd',
        'scripts\run-win-test.ps1',
        'VERSION.txt'
    )
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    foreach ($relative in $required) {
        $path = Join-Path $script:PackRoot $relative
        if (-not (Test-Path -LiteralPath $path -PathType Leaf)) {
            Stop-WithFailure -StepName 'pack_files' -Category 'pack_missing' -Message ('缺少测试包文件：' + $relative) -DurationMs $sw.ElapsedMilliseconds
        }
    }
    Add-Step -Name 'pack_files' -Result 'pass' -DurationMs $sw.ElapsedMilliseconds

    $hashSw = [System.Diagnostics.Stopwatch]::StartNew()
    if ($SkipHashCheck) {
        Add-Step -Name 'pack_hash' -Result 'skip' -DurationMs 0 -ErrorCategory 'skipped_by_flag'
        return
    }
    $shaPath = Join-Path $script:PackRoot 'SHA256.txt'
    if (-not (Test-Path -LiteralPath $shaPath -PathType Leaf)) {
        Stop-WithFailure -StepName 'pack_hash' -Category 'sha256_missing' -Message '缺少 SHA256.txt。' -DurationMs $hashSw.ElapsedMilliseconds
    }
    $checked = 0
    foreach ($line in (Get-Content -LiteralPath $shaPath -Encoding UTF8)) {
        if ([string]::IsNullOrWhiteSpace($line)) {
            continue
        }
        if ($line -notmatch '^([0-9A-Fa-f]{64})\s+\*?(.+?)\s*$') {
            Stop-WithFailure -StepName 'pack_hash' -Category 'sha256_format' -Message 'SHA256.txt 行格式无效。' -DurationMs $hashSw.ElapsedMilliseconds
        }
        $expected = $Matches[1].ToLowerInvariant()
        $relative = $Matches[2].Trim().Replace('/', '\')
        if ($relative -match '(^|\\)\.\.(\\|$)') {
            Stop-WithFailure -StepName 'pack_hash' -Category 'sha256_path' -Message 'SHA256.txt 包含越界路径。' -DurationMs $hashSw.ElapsedMilliseconds
        }
        $filePath = Join-Path $script:PackRoot $relative
        if (-not (Test-Path -LiteralPath $filePath -PathType Leaf)) {
            Stop-WithFailure -StepName 'pack_hash' -Category 'sha256_file_missing' -Message ('哈希清单文件缺失：' + $relative) -DurationMs $hashSw.ElapsedMilliseconds
        }
        $actual = (Get-FileHash -LiteralPath $filePath -Algorithm SHA256).Hash.ToLowerInvariant()
        if ($actual -ne $expected) {
            Stop-WithFailure -StepName 'pack_hash' -Category 'sha256_mismatch' -Message ('哈希校验失败：' + $relative) -DurationMs $hashSw.ElapsedMilliseconds
        }
        $checked++
    }
    if ($checked -eq 0) {
        Stop-WithFailure -StepName 'pack_hash' -Category 'sha256_empty' -Message 'SHA256.txt 为空。' -DurationMs $hashSw.ElapsedMilliseconds
    }
    Add-Step -Name 'pack_hash' -Result 'pass' -DurationMs $hashSw.ElapsedMilliseconds -Note ('checked=' + $checked)
}

function Assert-NoExistingInstance {
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $existing = @(Get-Process -Name 'xingyue-reader-desktop' -ErrorAction SilentlyContinue)
    if ($existing.Count -gt 0) {
        Stop-WithFailure -StepName 'no_existing_instance' -Category 'existing_instance' -Message '检测到正在运行的星阅桌面进程，请先关闭后重试。'
    }
    Add-Step -Name 'no_existing_instance' -Result 'pass' -DurationMs $sw.ElapsedMilliseconds
}

function Set-IsolatedEnvironment {
    param([string]$DataPath)
    $env:XINGYUE_DATA_DIR = $DataPath
    foreach ($name in @(
        'XINGYUE_LOW_MEMORY',
        'XINGYUE_DESKTOP_SEED_SAMPLE',
        'XINGYUE_DESKTOP_SEED_SOURCES_DEMO',
        'XINGYUE_DESKTOP_SEED_SUBSCRIPTION_DEMO',
        'XINGYUE_SLICE_DATA_DIR',
        'XINGYUE_DESKTOP_DATA_DIR'
    )) {
        Remove-Item -Path ('Env:' + $name) -ErrorAction SilentlyContinue
    }
}

function Test-ProcessExited {
    param($Process)
    if ($null -eq $Process) {
        return $true
    }
    try {
        $Process.Refresh()
        return [bool]$Process.HasExited
    } catch {
        return $true
    }
}

function Assert-StartupLog {
    param([string]$Prefix, [string]$DataPath)
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $logPath = Join-Path $DataPath 'logs\xingyue.log'
    if (-not (Test-Path -LiteralPath $logPath -PathType Leaf)) {
        Stop-WithFailure -StepName ($Prefix + '_log') -Category 'log_missing' -Message '启动后未找到 logs/xingyue.log。' -DurationMs $sw.ElapsedMilliseconds
    }
    $text = Read-TextFile -Path $logPath
    if ($text -match '星阅阅读切片启动失败|星阅已在运行') {
        Stop-WithFailure -StepName ($Prefix + '_log') -Category 'startup_log_error' -Message '日志记录了启动失败或单实例冲突。' -DurationMs $sw.ElapsedMilliseconds
    }
    Add-Step -Name ($Prefix + '_log') -Result 'pass' -DurationMs $sw.ElapsedMilliseconds
}

function Invoke-StartupOnce {
    param([string]$Prefix, [string]$DataPath)
    Set-IsolatedEnvironment -DataPath $DataPath
    $desktop = Join-Path $script:PackRoot 'xingyue-reader-desktop.exe'
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $proc = $null
    try {
        $proc = Start-Process -FilePath $desktop -WorkingDirectory $script:PackRoot -PassThru
    } catch {
        Stop-WithFailure -StepName ($Prefix + '_process_start') -Category 'process_start_failed' -Message '无法启动桌面进程。' -DurationMs $sw.ElapsedMilliseconds
    }

    $ready = $false
    $readyMs = 0
    $deadline = (Get-Date).AddSeconds([Math]::Max(5, $TimeoutSeconds))
    while ((Get-Date) -lt $deadline) {
        Start-Sleep -Milliseconds 200
        if (Test-ProcessExited -Process $proc) {
            break
        }
        try {
            $handle = $proc.MainWindowHandle
        } catch {
            $handle = [IntPtr]::Zero
        }
        if ($handle -ne [IntPtr]::Zero) {
            $ready = $true
            $readyMs = [long]$sw.ElapsedMilliseconds
            break
        }
    }
    if (-not $ready) {
        $category = 'window_not_ready'
        if (Test-ProcessExited -Process $proc) {
            $category = 'process_exited_before_window'
        } else {
            try { Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue } catch { }
        }
        Stop-WithFailure -StepName ($Prefix + '_process_ready') -Category $category -Message '启动后未等待到主窗口。' -DurationMs $sw.ElapsedMilliseconds
    }
    Add-Step -Name ($Prefix + '_process_ready') -Result 'pass' -DurationMs $readyMs

    $aliveSw = [System.Diagnostics.Stopwatch]::StartNew()
    Start-Sleep -Milliseconds 1000
    if (Test-ProcessExited -Process $proc) {
        Stop-WithFailure -StepName ($Prefix + '_process_alive') -Category 'process_exited_after_window' -Message '主窗口出现后进程提前退出。' -DurationMs $aliveSw.ElapsedMilliseconds
    }
    Add-Step -Name ($Prefix + '_process_alive') -Result 'pass' -DurationMs $aliveSw.ElapsedMilliseconds

    $closeSw = [System.Diagnostics.Stopwatch]::StartNew()
    $requested = $false
    try { $requested = [bool]$proc.CloseMainWindow() } catch { $requested = $false }
    $closeDeadline = (Get-Date).AddSeconds([Math]::Max(5, [Math]::Min($TimeoutSeconds, 30)))
    $closed = $false
    while ((Get-Date) -lt $closeDeadline) {
        Start-Sleep -Milliseconds 200
        if (Test-ProcessExited -Process $proc) {
            $closed = $true
            break
        }
    }
    if (-not $closed) {
        try { Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue } catch { }
        Stop-WithFailure -StepName ($Prefix + '_app_close') -Category 'close_timeout' -Message '关闭主窗口超时。' -DurationMs $closeSw.ElapsedMilliseconds
    }
    $exitCode = 0
    try { $exitCode = [int]$proc.ExitCode } catch { $exitCode = 0 }
    if ($exitCode -ne 0) {
        Stop-WithFailure -StepName ($Prefix + '_app_close') -Category 'unexpected_exit_code' -Message ('进程退出码非零：' + $exitCode) -DurationMs $closeSw.ElapsedMilliseconds
    }
    Add-Step -Name ($Prefix + '_app_close') -Result 'pass' -DurationMs $closeSw.ElapsedMilliseconds -Note ('close_requested=' + $requested)
    Assert-StartupLog -Prefix $Prefix -DataPath $DataPath
    return $readyMs
}

function Invoke-Doctor {
    $script:DoctorRan = $true
    $doctor = Join-Path $script:PackRoot 'xy-doctor.exe'
    if (-not (Test-Path -LiteralPath $doctor -PathType Leaf)) {
        Stop-WithFailure -StepName 'doctor' -Category 'doctor_missing' -Message '缺少 xy-doctor.exe。'
    }
    $doctorDir = Join-Path $script:ReportDir 'doctor'
    if (-not (Test-Path -LiteralPath $doctorDir)) {
        New-Item -ItemType Directory -Path $doctorDir -Force | Out-Null
    }
    foreach ($command in @('env', 'schema', 'migrations', 'cache', 'sources', 'diagnostics')) {
        $outPath = Join-Path $doctorDir ($command + '.txt')
        $sw = [System.Diagnostics.Stopwatch]::StartNew()
        $previousEap = $ErrorActionPreference
        $ErrorActionPreference = 'Continue'
        $output = @()
        $code = 1
        try {
            $doctorArgs = @('--data-dir', $script:DataDir, '--output', $outPath, $command)
            $output = & $doctor @doctorArgs 2>&1
            $code = [int]$LASTEXITCODE
        } catch {
            $code = 1
            $output = @($_ | Out-String)
        } finally {
            $ErrorActionPreference = $previousEap
        }
        $duration = $sw.ElapsedMilliseconds
        if (Test-Path -LiteralPath $outPath -PathType Leaf) {
            $text = Read-TextFile -Path $outPath
            Write-TextFile -Path $outPath -Content (Protect-Text -Text $text)
        }
        if ($code -ne 0 -or -not (Test-Path -LiteralPath $outPath -PathType Leaf)) {
            $detail = ''
            if ($output) {
                $detail = Protect-Text -Text (($output | Out-String).Trim())
                if ($detail.Length -gt 500) {
                    $detail = $detail.Substring(0, 500)
                }
            }
            Add-Step -Name ('doctor_' + $command) -Result 'fail' -DurationMs $duration -ErrorCategory 'doctor_failed' -Note $detail
            if (-not $script:FailureCategory) {
                $script:FailureCategory = 'doctor_failed'
            }
            throw ('xy-doctor 命令失败：' + $command)
        }
        Add-Step -Name ('doctor_' + $command) -Result 'pass' -DurationMs $duration
    }
}

function Copy-LogArtifacts {
    $logsDir = Join-Path $script:ReportDir 'logs'
    if (-not (Test-Path -LiteralPath $logsDir)) {
        New-Item -ItemType Directory -Path $logsDir -Force | Out-Null
    }
    $srcLog = Join-Path $script:DataDir 'logs\xingyue.log'
    $dstLog = Join-Path $logsDir 'xingyue.log'
    if (Test-Path -LiteralPath $srcLog -PathType Leaf) {
        $text = Read-TextFile -Path $srcLog
        Write-TextFile -Path $dstLog -Content (Protect-Text -Text $text)
    } else {
        Write-TextFile -Path $dstLog -Content "# log file not found`n"
    }
    $versionPath = Join-Path $script:PackRoot 'VERSION.txt'
    if (Test-Path -LiteralPath $versionPath -PathType Leaf) {
        $versionsDir = Join-Path $script:ReportDir 'versions'
        if (-not (Test-Path -LiteralPath $versionsDir)) {
            New-Item -ItemType Directory -Path $versionsDir -Force | Out-Null
        }
        Write-TextFile -Path (Join-Path $versionsDir 'VERSION.txt') -Content (Read-TextFile -Path $versionPath)
    }
}

function Write-SystemInfo {
    $lines = @(
        ('run_id: ' + $script:RunId),
        ('scenario: ' + $script:EffectiveScenario),
        ('requested_scenario: ' + $Scenario),
        ('app_version: ' + $script:AppVersion),
        ('commit: ' + $script:Commit),
        ('tag: ' + $script:Tag),
        ('windows_version: ' + $script:WindowsVersion),
        ('arch: ' + $script:Arch),
        ('scale_percent: ' + $script:ScalePercent),
        ('webview2_runtime: ' + $script:WebView2Runtime),
        ('powershell: ' + $PSVersionTable.PSVersion.ToString()),
        'data_dir: <test-root>\data',
        'note: WP1 minimal startup only; no self-test CLI arguments; isolated XINGYUE_DATA_DIR.'
    )
    Write-TextFile -Path (Join-Path $script:ReportDir 'system.txt') -Content (($lines -join "`r`n") + "`r`n")
}

function Write-Summary {
    $lines = New-Object System.Collections.ArrayList
    [void]$lines.Add('XingYue Windows real-machine test (WP1)')
    [void]$lines.Add('result: ' + $script:Result.ToUpperInvariant())
    [void]$lines.Add('scenario: ' + $script:EffectiveScenario)
    [void]$lines.Add('requested_scenario: ' + $Scenario)
    [void]$lines.Add('app_version: ' + $script:AppVersion)
    [void]$lines.Add('commit: ' + $script:Commit)
    [void]$lines.Add('windows_version: ' + $script:WindowsVersion)
    [void]$lines.Add('arch: ' + $script:Arch)
    [void]$lines.Add('scale_percent: ' + $script:ScalePercent)
    [void]$lines.Add('webview2_runtime: ' + $script:WebView2Runtime)
    $duration = [long]((Get-Date) - $script:StartedAt).TotalMilliseconds
    [void]$lines.Add('duration_ms: ' + $duration)
    [void]$lines.Add('steps:')
    foreach ($step in $script:Steps) {
        $errorText = ''
        if ($null -ne $step['error']) {
            $errorText = ' error=' + [string]$step['error']
        }
        $row = '  [{0}] {1} ({2} ms){3}' -f ([string]$step['result']).ToUpperInvariant(), [string]$step['name'], $step['duration_ms'], $errorText
        [void]$lines.Add($row)
    }
    if ($script:Metrics.Count -gt 0) {
        [void]$lines.Add('metrics:')
        foreach ($metric in $script:Metrics) {
            $row = '  {0}: p50={1} p95={2} n={3} unit={4}' -f $metric['name'], $metric['p50'], $metric['p95'], @($metric['samples']).Count, $metric['unit']
            [void]$lines.Add($row)
        }
    }
    if ($script:FailureCategory) {
        [void]$lines.Add('failure_category: ' + $script:FailureCategory)
    }
    if ($script:PendingScenariosNote) {
        [void]$lines.Add('note: ' + $script:PendingScenariosNote)
    }
    [void]$lines.Add('report: report.json')
    Write-TextFile -Path (Join-Path $script:ReportDir 'summary.txt') -Content (($lines -join "`r`n") + "`r`n")
}

function Write-ReportJson {
    $artifacts = New-Object System.Collections.ArrayList
    foreach ($relative in @(
        'report.json',
        'summary.txt',
        'system.txt',
        'logs/xingyue.log',
        'versions/VERSION.txt',
        'doctor/env.txt',
        'doctor/schema.txt',
        'doctor/migrations.txt',
        'doctor/cache.txt',
        'doctor/sources.txt',
        'doctor/diagnostics.txt'
    )) {
        if ($relative -eq 'report.json') {
            [void]$artifacts.Add($relative)
            continue
        }
        $candidate = Join-Path $script:ReportDir ($relative -replace '/', '\')
        if (Test-Path -LiteralPath $candidate -PathType Leaf) {
            [void]$artifacts.Add($relative)
        }
    }
    $duration = [long]((Get-Date) - $script:StartedAt).TotalMilliseconds
    $report = [ordered]@{
        schema_version = 1
        run_id = $script:RunId
        app_version = $script:AppVersion
        commit = $script:Commit
        scenario = $script:EffectiveScenario
        windows_version = $script:WindowsVersion
        arch = $script:Arch
        scale_percent = [int]$script:ScalePercent
        webview2_runtime = $script:WebView2Runtime
        started_at = $script:StartedAt.ToString('o')
        duration_ms = $duration
        result = $script:Result
        repeat = [int]$script:RepeatCount
        performance = [bool]$Perf
        steps = @($script:Steps.ToArray())
        metrics = @($script:Metrics.ToArray())
        artifacts = @($artifacts.ToArray())
        manual_items = @($script:ManualItems)
    }
    if ($script:FailureCategory) {
        $report.Add('failure_category', $script:FailureCategory)
    }
    if ($script:PendingScenariosNote) {
        $report.Add('pending_scenarios_note', $script:PendingScenariosNote)
    }
    $json = $report | ConvertTo-Json -Depth 8
    Write-TextFile -Path (Join-Path $script:ReportDir 'report.json') -Content ($json + "`n")
}

function New-ReportZip {
    $safeVersion = $script:AppVersion -replace '[^A-Za-z0-9._-]', '_'
    if ([string]::IsNullOrWhiteSpace($safeVersion)) {
        $safeVersion = 'unknown'
    }
    $zipName = 'report-' + $safeVersion + '-' + $script:StartedAt.ToString('yyyyMMdd-HHmmss') + '.zip'
    $zipPath = Join-Path $script:TestRoot $zipName
    if (Test-Path -LiteralPath $zipPath) {
        Remove-Item -LiteralPath $zipPath -Force
    }
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    [System.IO.Compression.ZipFile]::CreateFromDirectory(
        $script:ReportDir,
        $zipPath,
        [System.IO.Compression.CompressionLevel]::Optimal,
        $false
    )
    return $zipPath
}

function Get-Percentile {
    param([double[]]$Values, [double]$Percentile)
    if ($null -eq $Values -or $Values.Length -eq 0) {
        return $null
    }
    $sorted = @($Values | Sort-Object)
    $index = [int][Math]::Ceiling($Percentile * $sorted.Count) - 1
    if ($index -lt 0) { $index = 0 }
    if ($index -ge $sorted.Count) { $index = $sorted.Count - 1 }
    return [Math]::Round([double]$sorted[$index], 1)
}

# 初始化隔离目录与运行环境快照
$tempRoot = $env:TEMP
if ([string]::IsNullOrWhiteSpace($tempRoot)) {
    $tempRoot = [System.IO.Path]::GetTempPath()
}
$stamp = $script:StartedAt.ToString('yyyyMMdd-HHmmss')
$script:TestRoot = Join-Path $tempRoot ('xingyue-win-test-' + $stamp)
if (Test-Path -LiteralPath $script:TestRoot) {
    $script:TestRoot = $script:TestRoot + '-' + $script:RunId.Substring($script:RunId.Length - 4)
}
$script:DataDir = Join-Path $script:TestRoot 'data'
$script:ReportDir = Join-Path $script:TestRoot 'report'
New-Item -ItemType Directory -Path $script:ReportDir -Force | Out-Null
New-Item -ItemType Directory -Path (Join-Path $script:ReportDir 'logs') -Force | Out-Null
New-Item -ItemType Directory -Path (Join-Path $script:ReportDir 'doctor') -Force | Out-Null

$versionInfo = Read-VersionInfo
if ($versionInfo.ContainsKey('xingyue-reader-desktop')) {
    $script:AppVersion = [string]$versionInfo['xingyue-reader-desktop']
}
if ($versionInfo.ContainsKey('commit')) {
    $script:Commit = [string]$versionInfo['commit']
}
if ($versionInfo.ContainsKey('tag')) {
    $script:Tag = [string]$versionInfo['tag']
}
$script:WindowsVersion = Get-WindowsVersion
$script:Arch = Get-Architecture
$script:ScalePercent = Get-ScalePercent
$script:WebView2Runtime = Get-WebView2RuntimeStatus

$zipPath = $null
try {
    if ($Scenario -eq 'all') {
        $script:EffectiveScenario = 'startup'
        $script:PendingScenariosNote = 'WP1 测试包仅支持 startup；WP2/WP3 后追加 reader/discover-shelf/search-switch/import-source-cover/webview2/low-memory'
    } elseif ($Scenario -eq 'startup') {
        $script:EffectiveScenario = 'startup'
    } else {
        $script:FailureCategory = 'unsupported_scenario'
        throw ('场景 ' + $Scenario + ' 在 WP1 最小测试包中尚未启用；请使用 -Scenario startup 或 -Scenario all。')
    }

    Test-PackFiles
    Assert-NoExistingInstance

    if ($Perf) {
        $sampleCount = [Math]::Max(1, $Repeat)
        $script:RepeatCount = $sampleCount
        [void](Invoke-StartupOnce -Prefix 'warmup' -DataPath $script:DataDir)
        $samples = New-Object System.Collections.ArrayList
        for ($i = 1; $i -le $sampleCount; $i++) {
            $sampleMs = Invoke-StartupOnce -Prefix ('sample_' + $i) -DataPath $script:DataDir
            [void]$samples.Add([double]$sampleMs)
        }
        $sampleArray = @($samples.ToArray())
        $metric = [ordered]@{
            name = 'startup_to_window'
            unit = 'ms'
            samples = $sampleArray
            p50 = (Get-Percentile -Values $sampleArray -Percentile 0.50)
            p95 = (Get-Percentile -Values $sampleArray -Percentile 0.95)
            note = 'WP1 startup_to_window; 1 warmup + N samples on same isolated data dir (warm starts)'
        }
        [void]$script:Metrics.Add($metric)
    } else {
        $script:RepeatCount = 1
        [void](Invoke-StartupOnce -Prefix 'startup' -DataPath $script:DataDir)
    }

    Invoke-Doctor
    $script:Result = 'pass'
    $script:ExitCode = 0
} catch {
    $script:Result = 'fail'
    if (-not $script:FailureCategory) {
        $script:FailureCategory = 'script_error'
    }
    if ($script:FailureCategory -eq 'unsupported_scenario') {
        $script:ExitCode = 2
    } else {
        $script:ExitCode = 1
    }
    Add-Step -Name 'scenario' -Result 'fail' -DurationMs 0 -ErrorCategory $script:FailureCategory
    Write-Host ('[xingyue] FAIL: ' + (Protect-Text -Text $_.Exception.Message))
} finally {
    if (-not $script:DoctorRan) {
        try {
            Invoke-Doctor
        } catch {
            Write-Host ('[xingyue] doctor collection failed: ' + (Protect-Text -Text $_.Exception.Message))
        }
    }
    try {
        Copy-LogArtifacts
        Write-SystemInfo
        Write-Summary
        Write-ReportJson
        $zipPath = New-ReportZip
    } catch {
        $script:ExitCode = 1
        Write-Host ('[xingyue] FINALIZE FAIL: ' + (Protect-Text -Text $_.Exception.Message))
    }
    if (-not $KeepData) {
        try {
            if ($script:DataDir -and (Test-Path -LiteralPath $script:DataDir)) {
                Remove-Item -LiteralPath $script:DataDir -Recurse -Force -ErrorAction SilentlyContinue
            }
        } catch {
        }
    }
    Write-Host ('[xingyue] result: ' + $script:Result.ToUpperInvariant())
    if ($zipPath) {
        Write-Host ('[xingyue] report zip: ' + $zipPath)
    } else {
        Write-Host '[xingyue] report zip: not created'
    }
    Write-Host ('[xingyue] run dir: ' + $script:TestRoot)
}
exit $script:ExitCode
