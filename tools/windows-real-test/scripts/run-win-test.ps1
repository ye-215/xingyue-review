#Requires -Version 5.1
# 星阅 Windows 真机测试（XY-PLAN-038 WP2 应用自测入口）
# 逐场景调用 xingyue-reader-desktop.exe --self-test，使用独立数据目录与报告子目录；
# 脚本以 report.json 为主、logs/xingyue.log 检查点为辅，二者不一致按失败处理。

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
$script:ScenarioResults = New-Object System.Collections.ArrayList
$script:MetricSamples = @{}
$script:MetricMeta = @{}
$script:MetricOrder = New-Object System.Collections.ArrayList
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
$script:DoctorDataDir = $null
$script:ReportDir = $null
$script:TestRoot = $null
$script:AppVersion = 'unknown'
$script:Commit = 'unknown'
$script:Tag = 'unknown'
$script:EffectiveScenario = $Scenario
$script:RepeatCount = 1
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
    $env:XINGYUE_TEST_WINDOWS_VERSION = $script:WindowsVersion
}

function Invoke-Doctor {
    $script:DoctorRan = $true
    $doctor = Join-Path $script:PackRoot 'xy-doctor.exe'
    if (-not (Test-Path -LiteralPath $doctor -PathType Leaf)) {
        Stop-WithFailure -StepName 'doctor' -Category 'doctor_missing' -Message '缺少 xy-doctor.exe。'
    }
    $doctorData = $script:DoctorDataDir
    if ([string]::IsNullOrWhiteSpace($doctorData)) {
        $doctorData = $script:DataDir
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
            $doctorArgs = @('--data-dir', $doctorData, '--output', $outPath, $command)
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

function Copy-VersionArtifact {
    $versionPath = Join-Path $script:PackRoot 'VERSION.txt'
    if (Test-Path -LiteralPath $versionPath -PathType Leaf) {
        $versionsDir = Join-Path $script:ReportDir 'versions'
        if (-not (Test-Path -LiteralPath $versionsDir)) {
            New-Item -ItemType Directory -Path $versionsDir -Force | Out-Null
        }
        Write-TextFile -Path (Join-Path $versionsDir 'VERSION.txt') -Content (Read-TextFile -Path $versionPath)
    }
}

function Test-ReportLogConsistency {
    param([string]$Name, [string]$DataPath, $AppReport)
    $logPath = Join-Path $DataPath 'logs\xingyue.log'
    if (-not (Test-Path -LiteralPath $logPath -PathType Leaf)) {
        return 'log_missing'
    }
    $text = Read-TextFile -Path $logPath
    $esc = [regex]::Escape($Name)
    $result = [string]$AppReport.result
    $pattern = '\[test\] scenario=' + $esc + ' step=scenario_end result=([a-z]+) duration_ms=\d+'
    $match = [regex]::Match($text, $pattern)
    if (-not $match.Success) {
        return 'log_end_marker_missing'
    }
    if ($match.Groups[1].Value -ne $result) {
        return 'report_log_result_mismatch'
    }
    foreach ($step in @($AppReport.steps)) {
        $stepName = [regex]::Escape([string]$step.name)
        $stepResult = [regex]::Escape([string]$step.result)
        $p = '\[test\] scenario=' + $esc + ' step=' + $stepName + ' result=' + $stepResult + ' duration_ms=\d+'
        if ($text -notmatch $p) {
            return ('log_step_missing:' + [string]$step.name)
        }
    }
    return $null
}

function Add-MetricSamples {
    param($AppReport)
    foreach ($metric in @($AppReport.metrics)) {
        if ($null -eq $metric) { continue }
        $name = [string]$metric.name
        if ([string]::IsNullOrWhiteSpace($name)) { continue }
        if (-not $script:MetricMeta.ContainsKey($name)) {
            $script:MetricMeta[$name] = [ordered]@{
                unit = [string]$metric.unit
                note = [string]$metric.note
            }
            [void]$script:MetricOrder.Add($name)
            $script:MetricSamples[$name] = New-Object System.Collections.ArrayList
        }
        $samples = @($metric.samples)
        foreach ($sample in $samples) {
            if ($null -ne $sample) {
                [void]$script:MetricSamples[$name].Add([double]$sample)
            }
        }
        if ($samples.Count -eq 0 -and [string]::IsNullOrWhiteSpace([string]$metric.note)) {
            $script:MetricMeta[$name]['note'] = [string]$metric.note
        }
    }
}

function Copy-ScenarioArtifacts {
    param([string]$Name, [string]$ReportPath, [string]$DataPath)
    $target = Join-Path $script:ReportDir ('scenarios\' + $Name)
    if (-not (Test-Path -LiteralPath $target)) {
        New-Item -ItemType Directory -Path $target -Force | Out-Null
    }
    $reportFile = Join-Path $ReportPath 'report.json'
    if (Test-Path -LiteralPath $reportFile -PathType Leaf) {
        $text = Read-TextFile -Path $reportFile
        Write-TextFile -Path (Join-Path $target 'report.json') -Content (Protect-Text -Text $text)
    }
    $logSource = Join-Path $DataPath 'logs\xingyue.log'
    if (Test-Path -LiteralPath $logSource -PathType Leaf) {
        $logTargetDir = Join-Path $target 'logs'
        if (-not (Test-Path -LiteralPath $logTargetDir)) {
            New-Item -ItemType Directory -Path $logTargetDir -Force | Out-Null
        }
        $logText = Read-TextFile -Path $logSource
        Write-TextFile -Path (Join-Path $logTargetDir 'xingyue.log') -Content (Protect-Text -Text $logText)
    }
}

function Invoke-SelfTestOnce {
    param(
        [string]$ScenarioName,
        [string]$DataPath,
        [string]$ReportPath,
        [bool]$PerfMode
    )
    if (Test-Path -LiteralPath $ReportPath) {
        Remove-Item -LiteralPath $ReportPath -Recurse -Force -ErrorAction SilentlyContinue
    }
    if (-not (Test-Path -LiteralPath $DataPath)) {
        New-Item -ItemType Directory -Path $DataPath -Force | Out-Null
    }
    if (-not (Test-Path -LiteralPath $ReportPath)) {
        New-Item -ItemType Directory -Path $ReportPath -Force | Out-Null
    }
    Set-IsolatedEnvironment -DataPath $DataPath
    $desktop = Join-Path $script:PackRoot 'xingyue-reader-desktop.exe'
    $argText = '--self-test "' + $ScenarioName + '" --report-dir "' + $ReportPath + '" --data-dir "' + $DataPath + '"'
    if ($PerfMode) {
        $argText = $argText + ' --perf'
    }
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $proc = $null
    try {
        $proc = Start-Process -FilePath $desktop -ArgumentList $argText -WorkingDirectory $script:PackRoot -PassThru
    } catch {
        return [ordered]@{ result = 'fail'; category = 'process_start_failed'; duration_ms = $sw.ElapsedMilliseconds; report = $null; report_path = $ReportPath; data_path = $DataPath; exit_code = $exitCode }
    }
    $timeoutMs = [int]([Math]::Max(5, $TimeoutSeconds) * 1000)
    $exited = $false
    try {
        $exited = [bool]$proc.WaitForExit($timeoutMs)
    } catch {
        $exited = $false
    }
    if (-not $exited) {
        try { Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue } catch { }
        return [ordered]@{ result = 'fail'; category = 'scenario_timeout'; duration_ms = $sw.ElapsedMilliseconds; report = $null; report_path = $ReportPath; data_path = $DataPath; exit_code = $exitCode }
    }
    $exitCode = 1
    try { $exitCode = [int]$proc.ExitCode } catch { $exitCode = 1 }
    $reportFile = Join-Path $ReportPath 'report.json'
    if (-not (Test-Path -LiteralPath $reportFile -PathType Leaf)) {
        return [ordered]@{ result = 'fail'; category = 'report_missing'; duration_ms = $sw.ElapsedMilliseconds; report = $null; report_path = $ReportPath; data_path = $DataPath; exit_code = $exitCode }
    }
    $appReport = $null
    try {
        $appReport = (Read-TextFile -Path $reportFile) | ConvertFrom-Json
    } catch {
        return [ordered]@{ result = 'fail'; category = 'report_invalid_json'; duration_ms = $sw.ElapsedMilliseconds; report = $null; report_path = $ReportPath; data_path = $DataPath; exit_code = $exitCode }
    }
    $appResult = [string]$appReport.result
    if ($appResult -ne 'pass' -and $appResult -ne 'fail' -and $appResult -ne 'skip') {
        $appResult = 'fail'
    }
    if ($exitCode -ne 0 -and $appResult -eq 'pass') {
        return [ordered]@{ result = 'fail'; category = 'exit_code_mismatch'; duration_ms = $sw.ElapsedMilliseconds; report = $appReport; report_path = $ReportPath; data_path = $DataPath; exit_code = $exitCode }
    }
    if ($exitCode -eq 0 -and $appResult -eq 'fail') {
        return [ordered]@{ result = 'fail'; category = 'exit_code_mismatch'; duration_ms = $sw.ElapsedMilliseconds; report = $appReport; report_path = $ReportPath; data_path = $DataPath; exit_code = $exitCode }
    }
    $logIssue = Test-ReportLogConsistency -Name $ScenarioName -DataPath $DataPath -AppReport $appReport
    if ($logIssue) {
        return [ordered]@{ result = 'fail'; category = $logIssue; duration_ms = $sw.ElapsedMilliseconds; report = $appReport; report_path = $ReportPath; data_path = $DataPath; exit_code = $exitCode }
    }
    return [ordered]@{ result = $appResult; category = $null; duration_ms = $sw.ElapsedMilliseconds; report = $appReport; report_path = $ReportPath; data_path = $DataPath; exit_code = $exitCode }
}

$Script:AllDefaultScenarios = @('startup', 'reader', 'discover-shelf', 'search-switch', 'import-source-cover', 'webview2', 'low-memory')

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
        'note: WP2 app self-test entry; each scenario uses an isolated data dir and report subdir.'
    )
    Write-TextFile -Path (Join-Path $script:ReportDir 'system.txt') -Content (($lines -join "`r`n") + "`r`n")
}

function Write-Summary {
    $lines = New-Object System.Collections.ArrayList
    [void]$lines.Add('XingYue Windows real-machine test (WP2)')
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
    if ($script:ScenarioResults.Count -gt 0) {
        [void]$lines.Add('scenarios:')
        foreach ($entry in $script:ScenarioResults) {
            [void]$lines.Add('  ' + [string]$entry['scenario'] + ': ' + [string]$entry['result'])
        }
    }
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
    [void]$lines.Add('report: report.json')
    Write-TextFile -Path (Join-Path $script:ReportDir 'summary.txt') -Content (($lines -join "`r`n") + "`r`n")
}

function Write-ReportJson {
    $artifacts = New-Object System.Collections.ArrayList
    [void]$artifacts.Add('report.json')
    foreach ($relative in @(
        'summary.txt',
        'system.txt',
        'versions/VERSION.txt',
        'doctor/env.txt',
        'doctor/schema.txt',
        'doctor/migrations.txt',
        'doctor/cache.txt',
        'doctor/sources.txt',
        'doctor/diagnostics.txt'
    )) {
        $candidate = Join-Path $script:ReportDir ($relative -replace '/', '\')
        if (Test-Path -LiteralPath $candidate -PathType Leaf) {
            [void]$artifacts.Add($relative)
        }
    }
    $scenarioSummaries = New-Object System.Collections.ArrayList
    foreach ($entry in $script:ScenarioResults) {
        $name = [string]$entry['scenario']
        [void]$scenarioSummaries.Add([ordered]@{
            scenario = $name
            result = [string]$entry['result']
            report = ('scenarios/' + $name + '/report.json')
            note = [string]$entry['note']
        })
        $r = 'scenarios/' + $name + '/report.json'
        if (Test-Path -LiteralPath (Join-Path $script:ReportDir ($r -replace '/', '\')) -PathType Leaf) {
            [void]$artifacts.Add($r)
        }
        $l = 'scenarios/' + $name + '/logs/xingyue.log'
        if (Test-Path -LiteralPath (Join-Path $script:ReportDir ($l -replace '/', '\')) -PathType Leaf) {
            [void]$artifacts.Add($l)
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
        scenarios = @($scenarioSummaries.ToArray())
    }
    if ($script:FailureCategory) {
        $report.Add('failure_category', $script:FailureCategory)
    }
    $json = $report | ConvertTo-Json -Depth 10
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
    if ($Scenario -eq 'external-smoke' -or $Scenario -eq 'external-stress') {
        $script:FailureCategory = 'unsupported_scenario'
        throw ('场景 ' + $Scenario + ' 尚未在本 WP2 测试包中启用。')
    }
    $selectedScenarios = @()
    if ($Scenario -eq 'all') {
        $selectedScenarios = @($Script:AllDefaultScenarios)
    } else {
        $selectedScenarios = @($Scenario)
    }
    $sampleCount = 1
    if ($Perf) {
        $sampleCount = [Math]::Max(1, $Repeat)
    }
    $script:RepeatCount = $sampleCount

    Test-PackFiles
    Assert-NoExistingInstance

    $allPassed = $true
    $anyRun = $false
    $blocked = $false
    foreach ($name in $selectedScenarios) {
        if ($blocked) {
            Add-Step -Name ($name + '/blocked') -Result 'fail' -DurationMs 0 -ErrorCategory 'blocked_by_startup'
            [void]$script:ScenarioResults.Add([ordered]@{ scenario = $name; result = 'fail'; note = 'blocked_by_startup' })
            continue
        }
        $dataPath = Join-Path (Join-Path $script:TestRoot 'data') $name
        if ([string]::IsNullOrWhiteSpace($script:DoctorDataDir)) {
            $script:DoctorDataDir = $dataPath
        }
        if ($name -eq 'webview2') {
            # WP2 尚未实现 WebView2 本地页面夹具场景（WP3/WP4 接入）；明确记 skip，不伪造结果。
            Add-Step -Name 'webview2/skipped' -Result 'skip' -DurationMs 0 -ErrorCategory 'webview2_not_implemented_wp3' -Note ('runtime=' + $script:WebView2Runtime)
            [void]$script:ScenarioResults.Add([ordered]@{ scenario = 'webview2'; result = 'skip'; note = ('runtime=' + $script:WebView2Runtime + '; WP2 仅脚本占位，WP3 接入本地页面夹具') })
            continue
        }
        $anyRun = $true
        if ($Perf) {
            $warmReport = Join-Path (Join-Path $script:TestRoot 'runs') ($name + '\warmup')
            $warm = Invoke-SelfTestOnce -ScenarioName $name -DataPath $dataPath -ReportPath $warmReport -PerfMode $true
            if ([string]$warm['result'] -ne 'pass') {
                $category = [string]$warm['category']
                if ([string]::IsNullOrWhiteSpace($category)) { $category = 'warmup_failed' }
                Add-Step -Name ($name + '/warmup') -Result 'fail' -DurationMs ([long]$warm['duration_ms']) -ErrorCategory $category
                [void]$script:ScenarioResults.Add([ordered]@{ scenario = $name; result = 'fail'; note = ('warmup ' + $category) })
                $allPassed = $false
                if ($name -eq 'startup') { $blocked = $true }
                continue
            }
            $scenarioOk = $true
            $lastReportPath = $warmReport
            $lastDataPath = $dataPath
            for ($i = 1; $i -le $sampleCount; $i++) {
                $runReport = Join-Path (Join-Path $script:TestRoot 'runs') ($name + '\sample-' + $i.ToString('00'))
                $outcome = Invoke-SelfTestOnce -ScenarioName $name -DataPath $dataPath -ReportPath $runReport -PerfMode $true
                $lastReportPath = $runReport
                $lastDataPath = $dataPath
                $ok = ([string]$outcome['result'] -eq 'pass')
                Add-Step -Name ($name + '/sample_' + $i) -Result ([string]$outcome['result']) -DurationMs ([long]$outcome['duration_ms']) -ErrorCategory $outcome['category']
                if ($null -ne $outcome['report']) {
                    Add-MetricSamples -AppReport $outcome['report']
                }
                if (-not $ok) {
                    $scenarioOk = $false
                    $allPassed = $false
                }
            }
            if (-not $scenarioOk) {
                [void]$script:ScenarioResults.Add([ordered]@{ scenario = $name; result = 'fail'; note = 'perf sample failed' })
                if ($name -eq 'startup') { $blocked = $true }
            } else {
                [void]$script:ScenarioResults.Add([ordered]@{ scenario = $name; result = 'pass'; note = ('perf samples=' + $sampleCount) })
            }
            Copy-ScenarioArtifacts -Name $name -ReportPath $lastReportPath -DataPath $lastDataPath
        } else {
            $runReport = Join-Path (Join-Path $script:TestRoot 'runs') ($name + '\run')
            $outcome = Invoke-SelfTestOnce -ScenarioName $name -DataPath $dataPath -ReportPath $runReport -PerfMode $false
            $scenarioResult = [string]$outcome['result']
            Add-Step -Name ($name + '/report') -Result $scenarioResult -DurationMs ([long]$outcome['duration_ms']) -ErrorCategory $outcome['category'] -Note ('exit_code=' + [string]$outcome['exit_code'])
            $appReport = $outcome['report']
            if ($null -ne $appReport) {
                foreach ($step in @($appReport.steps)) {
                    $stepName = $name + '/' + [string]$step.name
                    $stepError = $step.error
                    if ($null -eq $stepError -or [string]::IsNullOrWhiteSpace([string]$stepError)) { $stepError = $outcome['category'] }
                    if ($scenarioResult -eq 'pass') {
                        Add-Step -Name $stepName -Result ([string]$step.result) -DurationMs ([long]$step.duration_ms) -ErrorCategory $step.error
                    } else {
                        Add-Step -Name $stepName -Result ([string]$step.result) -DurationMs ([long]$step.duration_ms) -ErrorCategory $stepError
                    }
                }
                Add-MetricSamples -AppReport $appReport
            }
            if ($scenarioResult -ne 'pass') {
                $allPassed = $false
                $scenarioNote = [string]$outcome['category']
                if ([string]::IsNullOrWhiteSpace($scenarioNote)) { $scenarioNote = 'scenario_failed' }
                [void]$script:ScenarioResults.Add([ordered]@{ scenario = $name; result = $scenarioResult; note = $scenarioNote })
                if ($name -eq 'startup') { $blocked = $true }
            } else {
                [void]$script:ScenarioResults.Add([ordered]@{ scenario = $name; result = 'pass'; note = '' })
            }
            Copy-ScenarioArtifacts -Name $name -ReportPath $runReport -DataPath $dataPath
            if ([string]::IsNullOrWhiteSpace($script:DoctorDataDir) -or $name -eq 'startup') {
                $script:DoctorDataDir = $dataPath
            }
        }
    }

    if ($Perf) {
        foreach ($metricName in $script:MetricOrder) {
            $values = @($script:MetricSamples[$metricName].ToArray() | ForEach-Object { [double]$_ })
            $meta = $script:MetricMeta[$metricName]
            if ($values.Length -gt 0) {
                $entry = [ordered]@{
                    name = $metricName
                    unit = [string]$meta['unit']
                    samples = $values
                    p50 = (Get-Percentile -Values $values -Percentile 0.50)
                    p95 = (Get-Percentile -Values $values -Percentile 0.95)
                    note = [string]$meta['note']
                }
            } else {
                $entry = [ordered]@{
                    name = $metricName
                    unit = [string]$meta['unit']
                    samples = @()
                    p50 = $null
                    p95 = $null
                    note = [string]$meta['note']
                }
            }
            [void]$script:Metrics.Add($entry)
        }
    }

    if ($anyRun) {
        Invoke-Doctor
    } else {
        $script:DoctorRan = $false
    }
    if ($allPassed -and $anyRun) {
        $script:Result = 'pass'
        $script:ExitCode = 0
    } elseif ($allPassed -and -not $anyRun) {
        $script:Result = 'skip'
        $script:ExitCode = 0
    } else {
        $script:Result = 'fail'
        $script:ExitCode = 1
        if (-not $script:FailureCategory) {
            $script:FailureCategory = 'scenario_failed'
        }
    }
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
    if (-not $script:DoctorRan -and $null -ne $script:DoctorDataDir -and (Test-Path -LiteralPath $script:DoctorDataDir)) {
        try {
            Invoke-Doctor
        } catch {
            Write-Host ('[xingyue] doctor collection failed: ' + (Protect-Text -Text $_.Exception.Message))
        }
    }
    try {
        Copy-VersionArtifact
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
            $dataRoot = Join-Path $script:TestRoot 'data'
            if ($dataRoot -and (Test-Path -LiteralPath $dataRoot)) {
                Remove-Item -LiteralPath $dataRoot -Recurse -Force -ErrorAction SilentlyContinue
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
