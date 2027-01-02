#Requires -Version 5.1
# 星阅 Windows 真机测试（XY-PLAN-038 WP2/WP3 应用自测入口）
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
    '差异截图人工确认（WP3 起）',
    '真实外网登录/验证码确认'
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
$script:FixtureProcess = $null
$script:FixtureBaseUrl = $null
$script:FixturePort = 0
$script:FixtureDir = $null
$script:FixtureSourceFile = $null
$script:FixturePauseSourceFile = $null
$script:FixtureCoverFile = $null
$script:FixtureWebviewUrl = $null
$script:FixtureStopFile = $null
$script:ExternalEnabled = $false
$script:ExternalCorpusPath = $null
$script:ExternalDuration = 0
$script:ExternalConcurrency = 0
$script:Screenshots = New-Object System.Collections.ArrayList
$script:ScreenshotComparisons = New-Object System.Collections.ArrayList
$script:BaselineState = 'pending'
$script:ReaderUiFailed = $false
$script:DiscoverShelfUiFailed = $false
$script:SearchResultsUiFailed = $false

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
        $metrics = Get-ItemProperty -Path 'HKCU:\Control Panel\Desktop\WindowMetrics' -Name 'AppliedDPI' -ErrorAction SilentlyContinue
        if ($null -ne $metrics -and $null -ne $metrics.AppliedDPI -and [int]$metrics.AppliedDPI -gt 0) {
            return [int][Math]::Round(([double][int]$metrics.AppliedDPI / 96.0) * 100.0)
        }
    } catch {
    }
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

function Start-FixtureServer {
    $fixtureDir = Join-Path $script:TestRoot 'fixture'
    if (-not (Test-Path -LiteralPath $fixtureDir)) {
        New-Item -ItemType Directory -Path $fixtureDir -Force | Out-Null
    }
    $portFile = Join-Path $fixtureDir 'port.txt'
    $stopFile = Join-Path $fixtureDir 'stop.txt'
    if (Test-Path -LiteralPath $portFile) { Remove-Item -LiteralPath $portFile -Force -ErrorAction SilentlyContinue }
    if (Test-Path -LiteralPath $stopFile) { Remove-Item -LiteralPath $stopFile -Force -ErrorAction SilentlyContinue }
    $serverScript = Join-Path $script:PackRoot 'scripts\fixture-server.ps1'
    $fixtureRoot = Join-Path $script:PackRoot 'fixtures'
    $arguments = @(
        '-NoProfile',
        '-ExecutionPolicy', 'Bypass',
        '-File', ('"' + $serverScript + '"'),
        '-Root', ('"' + $fixtureRoot + '"'),
        '-PortFile', ('"' + $portFile + '"'),
        '-StopFile', ('"' + $stopFile + '"')
    )
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $proc = Start-Process -FilePath 'powershell.exe' -ArgumentList $arguments -WorkingDirectory $script:PackRoot -WindowStyle Hidden -PassThru
    $script:FixtureProcess = $proc
    $script:FixtureStopFile = $stopFile
    $deadline = (Get-Date).AddSeconds(8)
    while (-not (Test-Path -LiteralPath $portFile -PathType Leaf)) {
        try { $proc.Refresh() } catch { }
        if ($proc.HasExited) {
            Stop-WithFailure -StepName 'fixture_server' -Category 'fixture_server_failed' -Message '本地 HTTP 夹具服务提前退出。' -DurationMs $sw.ElapsedMilliseconds
        }
        if ((Get-Date) -gt $deadline) {
            try { Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue } catch { }
            Stop-WithFailure -StepName 'fixture_server' -Category 'fixture_server_timeout' -Message '本地 HTTP 夹具服务启动超时。' -DurationMs $sw.ElapsedMilliseconds
        }
        Start-Sleep -Milliseconds 50
    }
    $portText = (Read-TextFile -Path $portFile).Trim()
    $port = 0
    if (-not [int]::TryParse($portText, [ref]$port) -or $port -le 0) {
        Stop-WithFailure -StepName 'fixture_server' -Category 'fixture_port_invalid' -Message '本地 HTTP 夹具服务端口无效。' -DurationMs $sw.ElapsedMilliseconds
    }
    $script:FixturePort = $port
    $script:FixtureBaseUrl = 'http://127.0.0.1:' + [string]$port
    $script:FixtureDir = $fixtureDir
    $script:FixtureSourceFile = Join-Path $fixtureDir 'sources.json'
    $script:FixturePauseSourceFile = Join-Path $fixtureDir 'sources-pause.json'
    $script:FixtureCoverFile = Join-Path $fixtureDir 'cover.png'
    $script:FixtureWebviewUrl = $script:FixtureBaseUrl + '/webview2/index.html'
    $downloads = @(
        @('/health', (Join-Path $fixtureDir 'health.txt')),
        @('/fixture/sources.json', $script:FixtureSourceFile),
        @('/fixture/sources-pause.json', $script:FixturePauseSourceFile),
        @('/cover.png', $script:FixtureCoverFile),
        @('/fonts/fixture-font.otf', (Join-Path $fixtureDir 'fixture-font.otf')),
        @('/fonts/OFL.txt', (Join-Path $fixtureDir 'OFL.txt')),
        @('/webview2/index.html', (Join-Path $fixtureDir 'webview2-index.html'))
    )
    try {
        foreach ($item in $downloads) {
            $client = New-Object System.Net.WebClient
            $client.Proxy = $null
            try {
                $client.DownloadFile(($script:FixtureBaseUrl + [string]$item[0]), [string]$item[1])
            } finally {
                $client.Dispose()
            }
        }
        $health = (Read-TextFile -Path (Join-Path $fixtureDir 'health.txt')).Trim()
        if ($health -ne 'ok') { throw 'health check failed' }
        foreach ($file in @($script:FixtureSourceFile, $script:FixturePauseSourceFile, $script:FixtureCoverFile, (Join-Path $fixtureDir 'fixture-font.otf'))) {
            if (-not (Test-Path -LiteralPath $file -PathType Leaf) -or (Get-Item -LiteralPath $file).Length -le 0) {
                throw ('fixture download empty: ' + $file)
            }
        }
    } catch {
        Stop-WithFailure -StepName 'fixture_server' -Category 'fixture_download_failed' -Message ('本地 HTTP 夹具资源下载失败：' + (Protect-Text -Text $_.Exception.Message)) -DurationMs $sw.ElapsedMilliseconds
    }
    $fixtureText = @(
        ('port: ' + [string]$port),
        ('base_url: 127.0.0.1:' + [string]$port),
        'endpoints: /health /fixture/sources.json /fixture/sources-pause.json /search /book/1 /toc/1 /c/1 /c/2 /cover.png /fonts/fixture-font.otf /fonts/OFL.txt /webview2/index.html',
        'bind: 127.0.0.1 (loopback only)'
    ) -join "`r`n"
    Write-TextFile -Path (Join-Path $script:ReportDir 'fixture.txt') -Content ($fixtureText + "`r`n")
    Add-Step -Name 'fixture_server' -Result 'pass' -DurationMs $sw.ElapsedMilliseconds -Note ('port=' + [string]$port)
}

function Stop-FixtureServer {
    if ($script:FixtureStopFile) {
        try { Write-TextFile -Path $script:FixtureStopFile -Content 'stop' } catch { }
    }
    $proc = $script:FixtureProcess
    if ($null -ne $proc) {
        try {
            if (-not $proc.WaitForExit(1000)) {
                Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
            }
        } catch {
            try { Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue } catch { }
        }
        $script:FixtureProcess = $null
    }
}

function Initialize-ScreenshotTypes {
    if (-not ('XingYueWin32' -as [type])) {
        Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class XingYueWin32 {
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
    public delegate bool EnumWindowsProc(IntPtr hWnd, IntPtr lParam);
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr hWnd, out RECT rect);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT rect);
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr hWnd, ref POINT point);
    [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr hWnd, int X, int Y, int nWidth, int nHeight, bool bRepaint);
    [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool IsWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumWindowsProc callback, IntPtr lParam);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint processId);
    [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr hWnd);
    public static IntPtr FindVisibleWindow(int processId) {
        IntPtr best = IntPtr.Zero;
        long bestArea = 0;
        EnumWindows(delegate(IntPtr hWnd, IntPtr lParam) {
            uint pid;
            GetWindowThreadProcessId(hWnd, out pid);
            if (pid != (uint)processId) return true;
            if (!IsWindowVisible(hWnd)) return true;
            RECT client;
            if (!GetClientRect(hWnd, out client)) return true;
            int width = client.Right - client.Left;
            int height = client.Bottom - client.Top;
            if (width <= 0 || height <= 0) return true;
            long area = (long)width * (long)height;
            if (area > bestArea) {
                bestArea = area;
                best = hWnd;
            }
            return true;
        }, IntPtr.Zero);
        return best;
    }
}
'@
    }
    if (-not ('XingYueImageDiff' -as [type])) {
        Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @'
using System;
using System.Drawing;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;
public class XingYueImageDiffResult {
    public bool SizeMatch;
    public int BaseWidth;
    public int BaseHeight;
    public int CurrentWidth;
    public int CurrentHeight;
    public long TotalPixels;
    public long DiffPixels;
    public double DiffRatio;
    public bool Exceeds;
}
public static class XingYueImageDiff {
    public static XingYueImageDiffResult Compare(string basePath, string currentPath, string diffPath, double threshold, int channelDelta) {
        var r = new XingYueImageDiffResult();
        Bitmap a = null;
        Bitmap b = null;
        Bitmap diff = null;
        BitmapData da = null;
        BitmapData db = null;
        BitmapData dd = null;
        try {
            a = new Bitmap(basePath);
            b = new Bitmap(currentPath);
            r.BaseWidth = a.Width; r.BaseHeight = a.Height;
            r.CurrentWidth = b.Width; r.CurrentHeight = b.Height;
            r.SizeMatch = a.Width == b.Width && a.Height == b.Height;
            if (!r.SizeMatch) {
                r.TotalPixels = 0; r.DiffPixels = 0; r.DiffRatio = 1.0; r.Exceeds = true;
                return r;
            }
            int w = a.Width; int h = a.Height;
            r.TotalPixels = (long)w * h;
            da = a.LockBits(new Rectangle(0, 0, w, h), ImageLockMode.ReadOnly, PixelFormat.Format32bppArgb);
            db = b.LockBits(new Rectangle(0, 0, w, h), ImageLockMode.ReadOnly, PixelFormat.Format32bppArgb);
            int stride = da.Stride;
            int ds = w * 4;
            int bytes = stride * h;
            byte[] pa = new byte[bytes];
            byte[] pb = new byte[bytes];
            byte[] pd = new byte[ds * h];
            Marshal.Copy(da.Scan0, pa, 0, bytes);
            Marshal.Copy(db.Scan0, pb, 0, bytes);
            long count = 0;
            for (int y = 0; y < h; y++) {
                int oa = y * stride; int ob = y * stride; int od = y * ds;
                for (int x = 0; x < w; x++) {
                    int ia = oa + x * 4; int ib = ob + x * 4; int id = od + x * 4;
                    int bd = Math.Abs(pa[ia] - pb[ib]);
                    int gd = Math.Abs(pa[ia + 1] - pb[ib + 1]);
                    int rd = Math.Abs(pa[ia + 2] - pb[ib + 2]);
                    int md = Math.Max(bd, Math.Max(gd, rd));
                    if (md > channelDelta) {
                        count++;
                        pd[id] = 255; pd[id + 1] = 0; pd[id + 2] = 0; pd[id + 3] = 255;
                    } else {
                        pd[id] = (byte)(pb[ib] / 3); pd[id + 1] = (byte)(pb[ib + 1] / 3); pd[id + 2] = (byte)(pb[ib + 2] / 3); pd[id + 3] = 255;
                    }
                }
            }
            a.UnlockBits(da); da = null;
            b.UnlockBits(db); db = null;
            diff = new Bitmap(w, h, PixelFormat.Format32bppArgb);
            dd = diff.LockBits(new Rectangle(0, 0, w, h), ImageLockMode.WriteOnly, PixelFormat.Format32bppArgb);
            Marshal.Copy(pd, 0, dd.Scan0, pd.Length);
            diff.UnlockBits(dd); dd = null;
            diff.Save(diffPath, ImageFormat.Png);
            r.DiffPixels = count;
            r.DiffRatio = r.TotalPixels > 0 ? ((double)count / (double)r.TotalPixels) : 0.0;
            r.Exceeds = r.DiffRatio > threshold;
            return r;
        } finally {
            if (da != null) { try { a.UnlockBits(da); } catch { } }
            if (db != null) { try { b.UnlockBits(db); } catch { } }
            if (dd != null) { try { diff.UnlockBits(dd); } catch { } }
            if (diff != null) { try { diff.Dispose(); } catch { } }
            if (a != null) { try { a.Dispose(); } catch { } }
            if (b != null) { try { b.Dispose(); } catch { } }
        }
    }
}
'@
    }
}

function Get-WindowClientInfo {
    param([IntPtr]$Hwnd)
    $rect = New-Object XingYueWin32+RECT
    if (-not [XingYueWin32]::GetClientRect($Hwnd, [ref]$rect)) {
        return $null
    }
    $point = New-Object XingYueWin32+POINT
    $point.X = 0
    $point.Y = 0
    if (-not [XingYueWin32]::ClientToScreen($Hwnd, [ref]$point)) {
        return $null
    }
    return @{
        Width = [int]($rect.Right - $rect.Left)
        Height = [int]($rect.Bottom - $rect.Top)
        X = [int]$point.X
        Y = [int]$point.Y
    }
}

function Save-WindowPng {
    param([IntPtr]$Hwnd, [string]$Path)
    $parent = Split-Path -Parent $Path
    if (-not (Test-Path -LiteralPath $parent)) {
        New-Item -ItemType Directory -Path $parent -Force | Out-Null
    }
    $info = Get-WindowClientInfo -Hwnd $Hwnd
    if ($null -eq $info) {
        throw 'window_client_query_failed'
    }
    if ($info.Width -le 0 -or $info.Height -le 0) {
        throw ('window_client_empty:' + [string]$info.Width + 'x' + [string]$info.Height)
    }
    $bmp = New-Object -TypeName System.Drawing.Bitmap -ArgumentList @([int]$info.Width, [int]$info.Height, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    try {
        $size = New-Object -TypeName System.Drawing.Size -ArgumentList @([int]$info.Width, [int]$info.Height)
        $g.CopyFromScreen([int]$info.X, [int]$info.Y, 0, 0, $size)
    } finally {
        $g.Dispose()
    }
    try {
        $bmp.Save($Path, [System.Drawing.Imaging.ImageFormat]::Png)
    } finally {
        $bmp.Dispose()
    }
    return $info
}

function Get-WindowScalePercent {
    param([IntPtr]$Hwnd)
    try {
        $dpi = [XingYueWin32]::GetDpiForWindow($Hwnd)
        if ($dpi -gt 0) {
            return [int][Math]::Round(([double]$dpi / 96.0) * 100.0)
        }
    } catch {
    }
    if ($script:ScalePercent -gt 0) { return [int]$script:ScalePercent }
    return 100
}

function Set-WindowClientLogicalSize {
    param([IntPtr]$Hwnd, [int]$LogicalWidth, [int]$LogicalHeight, [int]$ScalePercent = 0)
    $scale = 1.0
    $effectiveScalePercent = [int]$script:ScalePercent
    if ($ScalePercent -gt 0) { $effectiveScalePercent = $ScalePercent }
    if ($effectiveScalePercent -gt 0) { $scale = [double]$effectiveScalePercent / 100.0 }
    $winRect = New-Object XingYueWin32+RECT
    $clientRect = New-Object XingYueWin32+RECT
    if (-not [XingYueWin32]::GetWindowRect($Hwnd, [ref]$winRect)) { return $false }
    if (-not [XingYueWin32]::GetClientRect($Hwnd, [ref]$clientRect)) { return $false }
    $frameW = [int](($winRect.Right - $winRect.Left) - ($clientRect.Right - $clientRect.Left))
    $frameH = [int](($winRect.Bottom - $winRect.Top) - ($clientRect.Bottom - $clientRect.Top))
    $outerW = [int][Math]::Round([double]$LogicalWidth * $scale) + $frameW
    $outerH = [int][Math]::Round([double]$LogicalHeight * $scale) + $frameH
    $ok = [XingYueWin32]::MoveWindow($Hwnd, [int]$winRect.Left, [int]$winRect.Top, $outerW, $outerH, $true)
    Start-Sleep -Milliseconds 350
    return $ok
}

function Add-ScreenshotEntry {
    param([string]$Page, [string]$Label, [int[]]$RequestedSize, [hashtable]$ClientInfo, [string]$RelativeFile, [string]$Theme, $FontScale, [int]$ScalePercent = 0)
    $scale = 1.0
    $effectiveScalePercent = [int]$script:ScalePercent
    if ($ScalePercent -gt 0) { $effectiveScalePercent = $ScalePercent }
    if ($effectiveScalePercent -gt 0) { $scale = [double]$effectiveScalePercent / 100.0 }
    $logicalW = [int][Math]::Round([double]$ClientInfo.Width / $scale)
    $logicalH = [int][Math]::Round([double]$ClientInfo.Height / $scale)
    $entry = [ordered]@{
        page = $Page
        name = $Label
        requested_size = @{ width = [int]$RequestedSize[0]; height = [int]$RequestedSize[1] }
        window_size = @{ width = $logicalW; height = $logicalH }
        physical_size = @{ width = [int]$ClientInfo.Width; height = [int]$ClientInfo.Height }
        theme = $Theme
        font_scale = $FontScale
        scale_percent = [int]$effectiveScalePercent
        file = $RelativeFile
    }
    [void]$script:Screenshots.Add($entry)
    return $entry
}


function Invoke-DiscoverShelfWindowTest {
    param([string]$ShotDataRoot, [string]$ShotReportRoot)
    $dsData = Join-Path $ShotDataRoot 'discover-shelf-ui'
    $dsReport = Join-Path $ShotReportRoot 'discover-shelf-ui'
    foreach ($dir in @($dsData, $dsReport)) {
        if (Test-Path -LiteralPath $dir) { Remove-Item -LiteralPath $dir -Recurse -Force -ErrorAction SilentlyContinue }
        if (-not (Test-Path -LiteralPath $dir)) { New-Item -ItemType Directory -Path $dir -Force | Out-Null }
    }
    $windowState = "version=2`r`nwidth=1050`r`nheight=660`r`nmaximized=false`r`nroute=13`r`n"
    Write-TextFile -Path (Join-Path $dsData 'window-state.conf') -Content $windowState
    Set-IsolatedEnvironment -DataPath $dsData
    $env:XINGYUE_DESKTOP_SEED_SAMPLE = '1'
    $env:XINGYUE_TEST_WINDOW_HOLD_MS = '0'
    $desktop = Join-Path $script:PackRoot 'xingyue-reader-desktop.exe'
    $argText = '--self-test discover-shelf --window --report-dir "' + $dsReport + '" --data-dir "' + $dsData + '"'
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $proc = $null
    try {
        $proc = Start-Process -FilePath $desktop -ArgumentList $argText -WorkingDirectory $script:PackRoot -PassThru
    } catch {
        Add-Step -Name 'discover-shelf-ui/report' -Result 'fail' -DurationMs $sw.ElapsedMilliseconds -ErrorCategory 'discover_shelf_window_start_failed'
        $script:DiscoverShelfUiFailed = $true
        if (-not $script:FailureCategory) { $script:FailureCategory = 'discover_shelf_ui_failed' }
        return
    }
    $exited = $false
    try { $exited = [bool]$proc.WaitForExit(20000) } catch { $exited = $false }
    if (-not $exited) {
        try { Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue } catch { }
        Add-Step -Name 'discover-shelf-ui/report' -Result 'fail' -DurationMs $sw.ElapsedMilliseconds -ErrorCategory 'discover_shelf_window_timeout'
        $script:DiscoverShelfUiFailed = $true
        if (-not $script:FailureCategory) { $script:FailureCategory = 'discover_shelf_ui_failed' }
        return
    }
    $exitCode = $null
    try {
        $proc.Refresh()
        if ($proc.HasExited) { $exitCode = [int]$proc.ExitCode }
    } catch { }
    $reportPath = Join-Path $dsReport 'report.json'
    $reportObj = $null
    if (Test-Path -LiteralPath $reportPath -PathType Leaf) {
        for ($parseAttempt = 0; $parseAttempt -lt 10; $parseAttempt++) {
            try {
                $reportObj = (Read-TextFile -Path $reportPath) | ConvertFrom-Json
                if ($null -ne $reportObj) { break }
            } catch { $reportObj = $null }
            Start-Sleep -Milliseconds 100
        }
    }
    if ($null -eq $reportObj) {
        Add-Step -Name 'discover-shelf-ui/report' -Result 'fail' -DurationMs $sw.ElapsedMilliseconds -ErrorCategory 'discover_shelf_report_missing'
        $script:DiscoverShelfUiFailed = $true
        if (-not $script:FailureCategory) { $script:FailureCategory = 'discover_shelf_ui_failed' }
    } else {
        foreach ($dsStep in @($reportObj.steps)) {
            if ($null -eq $dsStep) { continue }
            $dsName = [string]$dsStep.name
            $dsResult = [string]$dsStep.result
            $dsError = $null
            if ($null -ne $dsStep.error) { $dsError = [string]$dsStep.error }
            Add-Step -Name ('discover-shelf-ui/' + $dsName) -Result $dsResult -DurationMs ([long]$dsStep.duration_ms) -ErrorCategory $dsError
            if ($dsResult -eq 'fail') { $script:DiscoverShelfUiFailed = $true }
        }
        if ([string]$reportObj.result -ne 'pass') {
            $script:DiscoverShelfUiFailed = $true
            if (-not $script:FailureCategory) { $script:FailureCategory = 'discover_shelf_ui_failed' }
        }
    }
    if ($null -eq $exitCode) {
        Add-Step -Name 'discover-shelf-ui/process_exit' -Result 'fail' -DurationMs $sw.ElapsedMilliseconds -ErrorCategory 'discover_shelf_process_exit_unknown'
        $script:DiscoverShelfUiFailed = $true
        if (-not $script:FailureCategory) { $script:FailureCategory = 'discover_shelf_ui_failed' }
    } elseif ($exitCode -ne 0) {
        Add-Step -Name 'discover-shelf-ui/process_exit' -Result 'fail' -DurationMs $sw.ElapsedMilliseconds -ErrorCategory 'discover_shelf_process_failed' -Note ('exit_code=' + [string]$exitCode)
        $script:DiscoverShelfUiFailed = $true
        if (-not $script:FailureCategory) { $script:FailureCategory = 'discover_shelf_ui_failed' }
    } else {
        Add-Step -Name 'discover-shelf-ui/process_exit' -Result 'pass' -DurationMs $sw.ElapsedMilliseconds
    }
}

function Invoke-SearchResultsWindowTest {
    param([string]$ShotDataRoot, [string]$ShotReportRoot)
    $srData = Join-Path $ShotDataRoot 'search-results'
    $srReport = Join-Path $ShotReportRoot 'search-results'
    foreach ($dir in @($srData, $srReport)) {
        if (Test-Path -LiteralPath $dir) { Remove-Item -LiteralPath $dir -Recurse -Force -ErrorAction SilentlyContinue }
        if (-not (Test-Path -LiteralPath $dir)) { New-Item -ItemType Directory -Path $dir -Force | Out-Null }
    }
    $windowState = "version=2`r`nwidth=1050`r`nheight=660`r`nmaximized=false`r`nroute=2`r`n"
    Write-TextFile -Path (Join-Path $srData 'window-state.conf') -Content $windowState
    Set-IsolatedEnvironment -DataPath $srData
    $env:XINGYUE_TEST_WINDOW_HOLD_MS = '5000'
    $desktop = Join-Path $script:PackRoot 'xingyue-reader-desktop.exe'
    $argText = '--self-test search-results --window --report-dir "' + $srReport + '" --data-dir "' + $srData + '"'
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $proc = $null
    try {
        $proc = Start-Process -FilePath $desktop -ArgumentList $argText -WorkingDirectory $script:PackRoot -PassThru
    } catch {
        Add-Step -Name 'search-results-ui/report' -Result 'fail' -DurationMs $sw.ElapsedMilliseconds -ErrorCategory 'search_results_window_start_failed'
        $script:SearchResultsUiFailed = $true
        if (-not $script:FailureCategory) { $script:FailureCategory = 'search_results_ui_failed' }
        return
    }
    $reportPath = Join-Path $srReport 'report.json'
    $reportReady = $false
    $reportDeadline = (Get-Date).AddSeconds(20)
    while ((Get-Date) -lt $reportDeadline) {
        if (Test-Path -LiteralPath $reportPath -PathType Leaf) { $reportReady = $true; break }
        try { $proc.Refresh(); if ($proc.HasExited) { break } } catch { }
        Start-Sleep -Milliseconds 100
    }
    $reportObj = $null
    if ($reportReady) {
        for ($parseAttempt = 0; $parseAttempt -lt 10; $parseAttempt++) {
            try {
                $reportObj = (Read-TextFile -Path $reportPath) | ConvertFrom-Json
                if ($null -ne $reportObj) { break }
            } catch { $reportObj = $null }
            Start-Sleep -Milliseconds 100
        }
    }
    if ($null -eq $reportObj) {
        $category = if ($reportReady) { 'search_results_report_invalid' } else { 'search_results_report_missing' }
        Add-Step -Name 'search-results-ui/report' -Result 'fail' -DurationMs $sw.ElapsedMilliseconds -ErrorCategory $category
        $script:SearchResultsUiFailed = $true
        if (-not $script:FailureCategory) { $script:FailureCategory = 'search_results_ui_failed' }
    } else {
        foreach ($srStep in @($reportObj.steps)) {
            if ($null -eq $srStep) { continue }
            $srName = [string]$srStep.name
            $srResult = [string]$srStep.result
            $srError = $null
            if ($null -ne $srStep.error) { $srError = [string]$srStep.error }
            Add-Step -Name ('search-results-ui/' + $srName) -Result $srResult -DurationMs ([long]$srStep.duration_ms) -ErrorCategory $srError
            if ($srResult -eq 'fail') { $script:SearchResultsUiFailed = $true }
        }
        if ([string]$reportObj.result -ne 'pass') {
            $script:SearchResultsUiFailed = $true
            if (-not $script:FailureCategory) { $script:FailureCategory = 'search_results_ui_failed' }
        }
        if (-not $script:SearchResultsUiFailed) {
            $hwnd = [IntPtr]::Zero
            $findDeadline = (Get-Date).AddSeconds(5)
            while ((Get-Date) -lt $findDeadline) {
                try {
                    $proc.Refresh()
                    if ($proc.HasExited) { break }
                    $candidate = [XingYueWin32]::FindVisibleWindow([int]$proc.Id)
                    if ($candidate -eq [IntPtr]::Zero) {
                        $mainHandle = [IntPtr]$proc.MainWindowHandle
                        if ($mainHandle -ne [IntPtr]::Zero) { $candidate = $mainHandle }
                    }
                    if ($candidate -ne [IntPtr]::Zero) {
                        $candidateInfo = Get-WindowClientInfo -Hwnd $candidate
                        if ($null -ne $candidateInfo -and $candidateInfo.Width -gt 0 -and $candidateInfo.Height -gt 0) {
                            $hwnd = $candidate
                            break
                        }
                    }
                } catch { }
                Start-Sleep -Milliseconds 80
            }
            if ($hwnd -ne [IntPtr]::Zero -and -not [XingYueWin32]::IsIconic($hwnd)) {
                try {
                    [void][XingYueWin32]::ShowWindow($hwnd, 9)
                    [void][XingYueWin32]::SetForegroundWindow($hwnd)
                    Start-Sleep -Milliseconds 500
                    $windowScalePercent = Get-WindowScalePercent -Hwnd $hwnd
                    $relativeDir = 'screenshots/candidates/search-results'
                    $relativeFile = $relativeDir + '/search-results-default.png'
                    $outPath = Join-Path (Join-Path $script:ReportDir 'screenshots') ('candidates\search-results\search-results-default.png')
                    $info = Save-WindowPng -Hwnd $hwnd -Path $outPath
                    $entry = Add-ScreenshotEntry -Page 'search-results' -Label 'default' -RequestedSize @(0, 0) -ClientInfo $info -RelativeFile $relativeFile -Theme 'unknown' -FontScale 1.0 -ScalePercent $windowScalePercent
                    Add-Step -Name 'screenshots/search-results/default' -Result 'pass' -DurationMs $sw.ElapsedMilliseconds
                } catch {
                    Add-Step -Name 'screenshots/search-results/default' -Result 'skip' -DurationMs $sw.ElapsedMilliseconds -ErrorCategory 'screenshot_capture_failed' -Note (Protect-Text -Text $_.Exception.Message)
                }
            } else {
                Add-Step -Name 'screenshots/search-results/default' -Result 'skip' -DurationMs $sw.ElapsedMilliseconds -ErrorCategory 'graphical_desktop_unavailable'
            }
        } else {
            Add-Step -Name 'screenshots/search-results/default' -Result 'skip' -DurationMs $sw.ElapsedMilliseconds -ErrorCategory 'search_results_ui_failed'
        }
    }
    try {
        if ($null -ne $proc -and -not $proc.HasExited) {
            if (-not $proc.WaitForExit(12000)) {
                Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
            }
        }
    } catch { }
    $srExitCode = $null
    try {
        if ($null -ne $proc) {
            $proc.Refresh()
            if ($proc.HasExited) { $srExitCode = [int]$proc.ExitCode }
        }
    } catch { }
    if ($null -eq $srExitCode) {
        Add-Step -Name 'search-results-ui/process_exit' -Result 'fail' -DurationMs $sw.ElapsedMilliseconds -ErrorCategory 'search_results_process_exit_unknown'
        $script:SearchResultsUiFailed = $true
        if (-not $script:FailureCategory) { $script:FailureCategory = 'search_results_ui_failed' }
    } elseif ($srExitCode -ne 0) {
        Add-Step -Name 'search-results-ui/process_exit' -Result 'fail' -DurationMs $sw.ElapsedMilliseconds -ErrorCategory 'search_results_process_failed' -Note ('exit_code=' + [string]$srExitCode)
        $script:SearchResultsUiFailed = $true
        if (-not $script:FailureCategory) { $script:FailureCategory = 'search_results_ui_failed' }
    } else {
        Add-Step -Name 'search-results-ui/process_exit' -Result 'pass' -DurationMs $sw.ElapsedMilliseconds
    }
}

function Invoke-ScreenshotCollection {
    $script:BaselineManifestPath = Join-Path $script:PackRoot 'baseline\manifest.json'
    $baselineThreshold = 0.01
    $baselineChannelDelta = 24
    try {
        if (Test-Path -LiteralPath $script:BaselineManifestPath -PathType Leaf) {
            $baseline = (Read-TextFile -Path $script:BaselineManifestPath) | ConvertFrom-Json
            if ($null -ne $baseline.state) { $script:BaselineState = [string]$baseline.state }
            if ($null -ne $baseline.thresholds) {
                if ($null -ne $baseline.thresholds.pixel_diff_ratio) { $baselineThreshold = [double]$baseline.thresholds.pixel_diff_ratio }
                if ($null -ne $baseline.thresholds.channel_delta) { $baselineChannelDelta = [int]$baseline.thresholds.channel_delta }
            }
        }
    } catch {
        $script:BaselineState = 'pending'
    }
    $pages = @()
    switch ($Scenario) {
        'all' { $pages = @('shelf', 'discover', 'search', 'reader') }
        'startup' { $pages = @('shelf') }
        'discover-shelf' { $pages = @('discover') }
        'search-switch' { $pages = @('search') }
        'reader' { $pages = @('reader') }
        default { $pages = @() }
    }
    if ($pages.Count -eq 0) {
        Add-Step -Name 'screenshots' -Result 'skip' -DurationMs 0 -ErrorCategory 'scenario_not_in_screenshot_matrix'
        return
    }
    try {
        Add-Type -AssemblyName System.Drawing -ErrorAction Stop
        Initialize-ScreenshotTypes
        try { [void][XingYueWin32]::SetProcessDPIAware() } catch { }
    } catch {
        Add-Step -Name 'screenshots' -Result 'skip' -DurationMs 0 -ErrorCategory 'screenshot_runtime_unavailable'
        return
    }
    $routeMap = @{ shelf = 0; search = 2; discover = 13; reader = 0 }
    $sizes = @(
        @{ label = '1050x660'; width = 1050; height = 660 },
        @{ label = '720x520'; width = 720; height = 520 },
        @{ label = '520x480'; width = 520; height = 480 }
    )
    $desktop = Join-Path $script:PackRoot 'xingyue-reader-desktop.exe'
    foreach ($page in $pages) {
        $sw = [System.Diagnostics.Stopwatch]::StartNew()
        $shotData = Join-Path (Join-Path $script:TestRoot 'screenshot-data') $page
        $shotReport = Join-Path (Join-Path $script:TestRoot 'screenshot-report') $page
        if (-not (Test-Path -LiteralPath $shotData)) { New-Item -ItemType Directory -Path $shotData -Force | Out-Null }
        if (-not (Test-Path -LiteralPath $shotReport)) { New-Item -ItemType Directory -Path $shotReport -Force | Out-Null }
        $shotReportObj = $null
        $windowState = "version=2`r`nwidth=1050`r`nheight=660`r`nmaximized=false`r`nroute=" + [string]$routeMap[$page] + "`r`n"
        if ($page -eq 'discover') {
            Invoke-DiscoverShelfWindowTest -ShotDataRoot (Join-Path $script:TestRoot 'screenshot-data') -ShotReportRoot (Join-Path $script:TestRoot 'screenshot-report')
        }
        Write-TextFile -Path (Join-Path $shotData 'window-state.conf') -Content $windowState
        Set-IsolatedEnvironment -DataPath $shotData
        $env:XINGYUE_DESKTOP_SEED_SAMPLE = '1'
        $env:XINGYUE_TEST_WINDOW_HOLD_MS = '5000'
        if ($page -eq 'reader') {
            $argText = '--self-test reader --window --report-dir "' + $shotReport + '" --data-dir "' + $shotData + '"'
        } else {
            $argText = '--self-test startup --report-dir "' + $shotReport + '" --data-dir "' + $shotData + '"'
        }
        $proc = Start-Process -FilePath $desktop -ArgumentList $argText -WorkingDirectory $script:PackRoot -PassThru
        $hwnd = [IntPtr]::Zero
        $deadline = (Get-Date).AddSeconds(10)
        while ((Get-Date) -lt $deadline) {
            try { $proc.Refresh() } catch { }
            if ($proc.HasExited) { break }
            try {
                $candidate = [XingYueWin32]::FindVisibleWindow([int]$proc.Id)
                if ($candidate -eq [IntPtr]::Zero) {
                    $mainHandle = [IntPtr]$proc.MainWindowHandle
                    if ($mainHandle -ne [IntPtr]::Zero) { $candidate = $mainHandle }
                }
                if ($candidate -ne [IntPtr]::Zero) {
                    $candidateInfo = Get-WindowClientInfo -Hwnd $candidate
                    if ($null -ne $candidateInfo -and $candidateInfo.Width -gt 0 -and $candidateInfo.Height -gt 0) {
                        $hwnd = $candidate
                        break
                    }
                }
            } catch { }
            Start-Sleep -Milliseconds 80
        }
        $pageSkipped = $false
        if ($hwnd -eq [IntPtr]::Zero) {
            Add-Step -Name ('screenshots/' + $page) -Result 'skip' -DurationMs $sw.ElapsedMilliseconds -ErrorCategory 'graphical_desktop_unavailable'
            $pageSkipped = $true
        } elseif ([XingYueWin32]::IsIconic($hwnd)) {
            Add-Step -Name ('screenshots/' + $page) -Result 'skip' -DurationMs $sw.ElapsedMilliseconds -ErrorCategory 'window_minimized'
            $pageSkipped = $true
        }
        $pageEntries = New-Object System.Collections.ArrayList
        if (-not $pageSkipped -and $page -eq 'reader') {
            $readerReportPath = Join-Path $shotReport 'report.json'
            $readyDeadline = (Get-Date).AddSeconds(10)
            while ((Get-Date) -lt $readyDeadline) {
                if (Test-Path -LiteralPath $readerReportPath -PathType Leaf) { break }
                try { $proc.Refresh(); if ($proc.HasExited) { break } } catch { }
                Start-Sleep -Milliseconds 100
            }
            if (Test-Path -LiteralPath $readerReportPath -PathType Leaf) {
                for ($readerParseAttempt = 0; $readerParseAttempt -lt 10; $readerParseAttempt++) {
                    try {
                        $shotReportObj = (Read-TextFile -Path $readerReportPath) | ConvertFrom-Json
                        if ($null -ne $shotReportObj) { break }
                    } catch { $shotReportObj = $null }
                    Start-Sleep -Milliseconds 100
                }
            }
            if ($null -eq $shotReportObj) {
                Add-Step -Name 'reader-ui/report' -Result 'fail' -DurationMs $sw.ElapsedMilliseconds -ErrorCategory 'reader_report_missing'
                $script:ReaderUiFailed = $true
                if (-not $script:FailureCategory) { $script:FailureCategory = 'reader_ui_failed' }
                $pageSkipped = $true
            } else {
                foreach ($readerStep in @($shotReportObj.steps)) {
                    if ($null -eq $readerStep) { continue }
                    $readerStepName = [string]$readerStep.name
                    $readerStepResult = [string]$readerStep.result
                    $readerStepError = $null
                    if ($null -ne $readerStep.error) { $readerStepError = [string]$readerStep.error }
                    Add-Step -Name ('reader-ui/' + $readerStepName) -Result $readerStepResult -DurationMs ([long]$readerStep.duration_ms) -ErrorCategory $readerStepError
                    if ($readerStepResult -eq 'fail') { $script:ReaderUiFailed = $true }
                }
                if ([string]$shotReportObj.result -ne 'pass') {
                    $script:ReaderUiFailed = $true
                    if (-not $script:FailureCategory) { $script:FailureCategory = 'reader_ui_failed' }
                }
            }
        }
        if (-not $pageSkipped) {
            try {
                [void][XingYueWin32]::ShowWindow($hwnd, 9)
                [void][XingYueWin32]::SetForegroundWindow($hwnd)
                Start-Sleep -Milliseconds 500
                $windowScalePercent = Get-WindowScalePercent -Hwnd $hwnd
                $windowScale = 1.0
                if ($windowScalePercent -gt 0) { $windowScale = [double]$windowScalePercent / 100.0 }
                $relativeDir = 'screenshots/candidates/' + $page
                $relativeFile = $relativeDir + '/' + $page + '-default.png'
                $outPath = Join-Path (Join-Path $script:ReportDir 'screenshots') ('candidates\' + $page + '\' + $page + '-default.png')
                $info = Save-WindowPng -Hwnd $hwnd -Path $outPath
                $entry = Add-ScreenshotEntry -Page $page -Label 'default' -RequestedSize @(0, 0) -ClientInfo $info -RelativeFile $relativeFile -Theme 'unknown' -FontScale 1.0 -ScalePercent $windowScalePercent
                [void]$pageEntries.Add($entry)
                Add-Step -Name ('screenshots/' + $page + '/default') -Result 'pass' -DurationMs 0
                foreach ($size in $sizes) {
                    $sizeLabel = [string]$size['label']
                    $reqW = [int]$size['width']
                    $reqH = [int]$size['height']
                    [void](Set-WindowClientLogicalSize -Hwnd $hwnd -LogicalWidth $reqW -LogicalHeight $reqH -ScalePercent $windowScalePercent)
                    # 尺寸切换后等待窗口收到 WM_SIZE 并完成重排/重绘，避免截到上一尺寸拉伸帧。
                    Start-Sleep -Milliseconds 500
                    if ([XingYueWin32]::IsIconic($hwnd)) {
                        Add-Step -Name ('screenshots/' + $page + '/' + $sizeLabel) -Result 'skip' -DurationMs 0 -ErrorCategory 'window_minimized'
                        continue
                    }
                    $actual = Get-WindowClientInfo -Hwnd $hwnd
                    if ($null -eq $actual) {
                        Add-Step -Name ('screenshots/' + $page + '/' + $sizeLabel) -Result 'skip' -DurationMs 0 -ErrorCategory 'window_size_query_failed'
                        continue
                    }
                    $actualW = [int][Math]::Round([double]$actual.Width / $windowScale)
                    $actualH = [int][Math]::Round([double]$actual.Height / $windowScale)
                    if ($reqW -eq 520 -and ($actualW -ne $reqW -or $actualH -ne $reqH)) {
                        Add-Step -Name ('screenshots/' + $page + '/' + $sizeLabel) -Result 'skip' -DurationMs 0 -ErrorCategory 'min_window_clamped' -Note ('actual=' + [string]$actualW + 'x' + [string]$actualH)
                        continue
                    }
                    if ([Math]::Abs($actualW - $reqW) -gt 2 -or [Math]::Abs($actualH - $reqH) -gt 2) {
                        Add-Step -Name ('screenshots/' + $page + '/' + $sizeLabel) -Result 'skip' -DurationMs 0 -ErrorCategory 'size_not_reached' -Note ('actual=' + [string]$actualW + 'x' + [string]$actualH)
                        continue
                    }
                    $rel = $relativeDir + '/' + $page + '-' + $sizeLabel + '.png'
                    $out = Join-Path (Join-Path $script:ReportDir 'screenshots') ('candidates\' + $page + '\' + $page + '-' + $sizeLabel + '.png')
                    $info = Save-WindowPng -Hwnd $hwnd -Path $out
                    $entry = Add-ScreenshotEntry -Page $page -Label $sizeLabel -RequestedSize @($reqW, $reqH) -ClientInfo $info -RelativeFile $rel -Theme 'unknown' -FontScale 1.0 -ScalePercent $windowScalePercent
                    [void]$pageEntries.Add($entry)
                    Add-Step -Name ('screenshots/' + $page + '/' + $sizeLabel) -Result 'pass' -DurationMs 0
                }
            } catch {
                Add-Step -Name ('screenshots/' + $page) -Result 'skip' -DurationMs $sw.ElapsedMilliseconds -ErrorCategory 'screenshot_capture_failed' -Note (Protect-Text -Text $_.Exception.Message)
            }
        }
        try {
            if ($null -ne $proc -and -not $proc.HasExited) {
                if (-not $proc.WaitForExit(12000)) {
                    Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
                }
            }
        } catch { }
        if ($page -eq 'reader') {
            $readerExitCode = $null
            try {
                if ($null -ne $proc) {
                    $proc.Refresh()
                    if ($proc.HasExited) { $readerExitCode = [int]$proc.ExitCode }
                }
            } catch { }
            if ($null -eq $readerExitCode) {
                Add-Step -Name 'reader-ui/process_exit' -Result 'fail' -DurationMs $sw.ElapsedMilliseconds -ErrorCategory 'reader_process_exit_unknown'
                $script:ReaderUiFailed = $true
                if (-not $script:FailureCategory) { $script:FailureCategory = 'reader_ui_failed' }
            } elseif ($readerExitCode -ne 0) {
                Add-Step -Name 'reader-ui/process_exit' -Result 'fail' -DurationMs $sw.ElapsedMilliseconds -ErrorCategory 'reader_process_failed' -Note ('exit_code=' + [string]$readerExitCode)
                $script:ReaderUiFailed = $true
                if (-not $script:FailureCategory) { $script:FailureCategory = 'reader_ui_failed' }
            } else {
                Add-Step -Name 'reader-ui/process_exit' -Result 'pass' -DurationMs $sw.ElapsedMilliseconds
            }
        }
        $appReportPath = Join-Path $shotReport 'report.json'
        $theme = 'unknown'
        $fontScale = 1.0
        if (Test-Path -LiteralPath $appReportPath -PathType Leaf) {
            try {
                $shotReportObj = (Read-TextFile -Path $appReportPath) | ConvertFrom-Json
                if ($null -ne $shotReportObj.theme) { $theme = [string]$shotReportObj.theme }
                if ($null -ne $shotReportObj.font_scale) { $fontScale = [double]$shotReportObj.font_scale }
            } catch { }
        }
        foreach ($entry in $pageEntries) {
            $entry['theme'] = $theme
            $entry['font_scale'] = $fontScale
        }
    }
    if ($Scenario -eq 'all' -or $Scenario -eq 'search-switch') {
        Invoke-SearchResultsWindowTest -ShotDataRoot (Join-Path $script:TestRoot 'screenshot-data') -ShotReportRoot (Join-Path $script:TestRoot 'screenshot-report')
    }
    # 基线比较与差异清单
    $baselineEntries = @()
    if (Test-Path -LiteralPath $script:BaselineManifestPath -PathType Leaf) {
        try {
            $b = (Read-TextFile -Path $script:BaselineManifestPath) | ConvertFrom-Json
            if ($null -ne $b.screenshots) { $baselineEntries = @($b.screenshots) }
        } catch { $baselineEntries = @() }
    }
    foreach ($entry in $script:Screenshots) {
        $cmp = [ordered]@{
            page = [string]$entry['page']
            name = [string]$entry['name']
            status = 'baseline_pending'
            diff_ratio = $null
            exceeds_threshold = $false
            diff_image = $null
            threshold = $baselineThreshold
            note = ''
        }
        if ($script:BaselineState -eq 'active') {
            $match = $null
            foreach ($candidate in $baselineEntries) {
                if ([string]$candidate.page -eq [string]$entry['page'] -and [string]$candidate.name -eq [string]$entry['name']) {
                    $match = $candidate
                    break
                }
            }
            if ($null -eq $match -or [string]::IsNullOrWhiteSpace([string]$match.file)) {
                $cmp['status'] = 'baseline_missing'
                $cmp['note'] = 'baseline manifest entry missing'
            } else {
                $baseFile = Join-Path (Join-Path $script:PackRoot 'baseline\screenshots') ([string]$match.file)
                $currentFile = Join-Path (Join-Path $script:ReportDir 'screenshots') (([string]$entry['file'] -replace '^screenshots/', '') -replace '/', '\')
                if (-not (Test-Path -LiteralPath $baseFile -PathType Leaf) -or -not (Test-Path -LiteralPath $currentFile -PathType Leaf)) {
                    $cmp['status'] = 'baseline_file_missing'
                    $cmp['note'] = 'baseline or candidate image missing'
                } else {
                    $diffRel = 'screenshots/diffs/' + [string]$entry['page'] + '/' + [string]$entry['name'] + '.diff.png'
                    $diffOut = Join-Path (Join-Path $script:ReportDir 'screenshots') ('diffs\' + [string]$entry['page'] + '\' + [string]$entry['name'] + '.diff.png')
                    $parent = Split-Path -Parent $diffOut
                    if (-not (Test-Path -LiteralPath $parent)) { New-Item -ItemType Directory -Path $parent -Force | Out-Null }
                    try {
                        $res = [XingYueImageDiff]::Compare($baseFile, $currentFile, $diffOut, $baselineThreshold, $baselineChannelDelta)
                        $ratio = [Math]::Round([double]$res.DiffRatio, 6)
                        $cmp['diff_ratio'] = $ratio
                        $cmp['exceeds_threshold'] = [bool]$res.Exceeds
                        $cmp['diff_image'] = $diffRel
                        if ($res.Exceeds) {
                            $cmp['status'] = 'diff'
                            Add-Step -Name ('screenshots_diff/' + [string]$entry['page'] + '/' + [string]$entry['name']) -Result 'skip' -DurationMs 0 -ErrorCategory 'pixel_diff_exceeds_threshold' -Note ('diff_ratio=' + [string]$ratio)
                        } else {
                            $cmp['status'] = 'pass'
                        }
                    } catch {
                        $cmp['status'] = 'compare_failed'
                        $cmp['note'] = 'image compare failed'
                    }
                }
            }
        } else {
            $cmp['note'] = 'baseline pending manual confirmation'
        }
        [void]$script:ScreenshotComparisons.Add($cmp)
    }
    $manifest = [ordered]@{
        schema_version = 1
        baseline_state = $script:BaselineState
        thresholds = [ordered]@{ pixel_diff_ratio = $baselineThreshold; channel_delta = $baselineChannelDelta }
        screenshots = @($script:Screenshots.ToArray())
    }
    Write-TextFile -Path (Join-Path (Join-Path $script:ReportDir 'screenshots') 'manifest.json') -Content (($manifest | ConvertTo-Json -Depth 10) + "`n")
    Write-TextFile -Path (Join-Path (Join-Path $script:ReportDir 'screenshots') 'diff-list.json') -Content (([ordered]@{ baseline_state = $script:BaselineState; comparisons = @($script:ScreenshotComparisons.ToArray()) } | ConvertTo-Json -Depth 10) + "`n")
    $shotStepResult = 'pass'
    $shotStepError = $null
    if ($script:Screenshots.Count -eq 0) {
        $shotStepResult = 'skip'
        $shotStepError = 'no_screenshots_captured'
    }
    Add-Step -Name 'screenshots' -Result $shotStepResult -DurationMs 0 -ErrorCategory $shotStepError -Note ('candidates=' + [string]$script:Screenshots.Count + '; baseline=' + $script:BaselineState)
}

function Test-PackFiles {
    $required = @(
        'xingyue-reader-desktop.exe',
        'xy-doctor.exe',
        'browser-assist\browser-assist.exe',
        'browser-assist\WebView2Loader.dll',
        'run-win-test.cmd',
        'scripts\run-win-test.ps1',
        'scripts\fixture-server.ps1',
        'fixtures\sources\fixture-source.json',
        'fixtures\sources\fixture-pause-sources.json',
        'fixtures\books\cover.png',
        'fixtures\webview2\index.html',
        'fixtures\fonts\fixture-font.otf',
        'fixtures\fonts\OFL-NotoSansCJK.txt',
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
        'XINGYUE_DESKTOP_DATA_DIR',
        'XINGYUE_TEST_FIXTURE_BASE_URL',
        'XINGYUE_TEST_FIXTURE_SOURCE_FILE',
        'XINGYUE_TEST_FIXTURE_SOURCES_PAUSE_FILE',
        'XINGYUE_TEST_FIXTURE_COVER_FILE',
        'XINGYUE_TEST_WEBVIEW_URL',
        'XINGYUE_TEST_PACK_ROOT',
        'XINGYUE_TEST_EXTERNAL_CORPUS_DIR',
        'XINGYUE_TEST_DURATION_SECONDS',
        'XINGYUE_TEST_CONCURRENCY',
        'XINGYUE_TEST_WINDOW_HOLD_MS'
    )) {
        Remove-Item -Path ('Env:' + $name) -ErrorAction SilentlyContinue
    }
    $env:XINGYUE_TEST_WINDOWS_VERSION = $script:WindowsVersion
    if ($script:FixtureBaseUrl) {
        $env:XINGYUE_TEST_FIXTURE_BASE_URL = $script:FixtureBaseUrl
        $env:XINGYUE_TEST_FIXTURE_SOURCE_FILE = $script:FixtureSourceFile
        $env:XINGYUE_TEST_FIXTURE_SOURCES_PAUSE_FILE = $script:FixturePauseSourceFile
        $env:XINGYUE_TEST_FIXTURE_COVER_FILE = $script:FixtureCoverFile
        $env:XINGYUE_TEST_WEBVIEW_URL = $script:FixtureWebviewUrl
        $env:XINGYUE_TEST_PACK_ROOT = $script:PackRoot
    }
    if ($script:ExternalEnabled) {
        $env:XINGYUE_TEST_EXTERNAL_CORPUS_DIR = [string]$script:ExternalCorpusPath
        $env:XINGYUE_TEST_PACK_ROOT = $script:PackRoot
        if ($Scenario -eq 'external-stress') {
            $env:XINGYUE_TEST_DURATION_SECONDS = [string]$script:ExternalDuration
            $env:XINGYUE_TEST_CONCURRENCY = [string]$script:ExternalConcurrency
        }
    }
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
    Set-IsolatedEnvironment -DataPath $doctorData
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
    $beginPattern = '\[test\] scenario=' + $esc + ' step=scenario_begin result=pass duration_ms=\d+'
    $beginMatches = [regex]::Matches($text, $beginPattern)
    $segment = $text
    if ($beginMatches.Count -gt 0) {
        $segment = $text.Substring($beginMatches[$beginMatches.Count - 1].Index)
    }
    $pattern = '\[test\] scenario=' + $esc + ' step=scenario_end result=([a-z]+) duration_ms=\d+'
    $match = [regex]::Match($segment, $pattern)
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
        if ($segment -notmatch $p) {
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
    $limitSeconds = [int]$TimeoutSeconds
    if ($ScenarioName -eq 'external-smoke') { $limitSeconds = [Math]::Max($limitSeconds, 120) }
    if ($ScenarioName -eq 'external-stress') { $limitSeconds = [Math]::Max($limitSeconds, [int]$script:ExternalDuration + 90) }
    $timeoutMs = [int]([Math]::Max(5, $limitSeconds) * 1000)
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
    if ($exitCode -ne 0 -and ($appResult -eq 'pass' -or $appResult -eq 'skip')) {
        return [ordered]@{ result = 'fail'; category = 'exit_code_mismatch'; duration_ms = $sw.ElapsedMilliseconds; report = $appReport; report_path = $ReportPath; data_path = $DataPath; exit_code = $exitCode }
    }
    if ($exitCode -eq 0 -and $appResult -eq 'fail') {
        return [ordered]@{ result = 'fail'; category = 'exit_code_mismatch'; duration_ms = $sw.ElapsedMilliseconds; report = $appReport; report_path = $ReportPath; data_path = $DataPath; exit_code = $exitCode }
    }
    $logIssue = Test-ReportLogConsistency -Name $ScenarioName -DataPath $DataPath -AppReport $appReport
    if ($logIssue) {
        return [ordered]@{ result = 'fail'; category = $logIssue; duration_ms = $sw.ElapsedMilliseconds; report = $appReport; report_path = $ReportPath; data_path = $DataPath; exit_code = $exitCode }
    }
    $category = $null
    if ($appResult -eq 'fail') {
        foreach ($step in @($appReport.steps)) {
            if ([string]$step.result -eq 'fail' -and -not [string]::IsNullOrWhiteSpace([string]$step.error)) {
                $category = [string]$step.error
                break
            }
        }
        if ([string]::IsNullOrWhiteSpace([string]$category)) { $category = 'scenario_failed' }
    }
    return [ordered]@{ result = $appResult; category = $category; duration_ms = $sw.ElapsedMilliseconds; report = $appReport; report_path = $ReportPath; data_path = $DataPath; exit_code = $exitCode }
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
        ('fixture_port: ' + [string]$script:FixturePort),
        ('baseline_state: ' + $script:BaselineState),
        ('powershell: ' + $PSVersionTable.PSVersion.ToString()),
        'data_dir: <test-root>\data',
        'note: WP2/WP3 app self-test entry; each scenario uses an isolated data dir and report subdir.'
    )
    Write-TextFile -Path (Join-Path $script:ReportDir 'system.txt') -Content (($lines -join "`r`n") + "`r`n")
}

function Write-Summary {
    $lines = New-Object System.Collections.ArrayList
    [void]$lines.Add('XingYue Windows real-machine test (WP2/WP3)')
    [void]$lines.Add('result: ' + $script:Result.ToUpperInvariant())
    [void]$lines.Add('scenario: ' + $script:EffectiveScenario)
    [void]$lines.Add('requested_scenario: ' + $Scenario)
    [void]$lines.Add('app_version: ' + $script:AppVersion)
    [void]$lines.Add('commit: ' + $script:Commit)
    [void]$lines.Add('windows_version: ' + $script:WindowsVersion)
    [void]$lines.Add('arch: ' + $script:Arch)
    [void]$lines.Add('scale_percent: ' + $script:ScalePercent)
    [void]$lines.Add('webview2_runtime: ' + $script:WebView2Runtime)
    if ($script:FixturePort -gt 0) { [void]$lines.Add('fixture_port: ' + [string]$script:FixturePort) }
    if ($script:Screenshots.Count -gt 0 -or $script:ScreenshotComparisons.Count -gt 0) {
        [void]$lines.Add('screenshots: candidates=' + [string]$script:Screenshots.Count + ' baseline=' + $script:BaselineState + ' comparisons=' + [string]$script:ScreenshotComparisons.Count)
    }
    if ($script:ExternalEnabled) {
        [void]$lines.Add('external_parameters: corpus=<external-corpus> duration_seconds=' + [string]$script:ExternalDuration + ' concurrency=' + [string]$script:ExternalConcurrency)
    }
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
        'doctor/diagnostics.txt',
        'fixture.txt',
        'screenshots/manifest.json',
        'screenshots/diff-list.json'
    )) {
        $candidate = Join-Path $script:ReportDir ($relative -replace '/', '\')
        if (Test-Path -LiteralPath $candidate -PathType Leaf) {
            [void]$artifacts.Add($relative)
        }
    }
    foreach ($shot in $script:Screenshots) {
        $shotRel = [string]$shot['file']
        if (Test-Path -LiteralPath (Join-Path $script:ReportDir ($shotRel -replace '/', '\')) -PathType Leaf) {
            [void]$artifacts.Add($shotRel)
        }
    }
    foreach ($cmp in $script:ScreenshotComparisons) {
        if ($null -ne $cmp['diff_image'] -and -not [string]::IsNullOrWhiteSpace([string]$cmp['diff_image'])) {
            $diffRel = [string]$cmp['diff_image']
            if (Test-Path -LiteralPath (Join-Path $script:ReportDir ($diffRel -replace '/', '\')) -PathType Leaf) {
                [void]$artifacts.Add($diffRel)
            }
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
    if ($script:FixturePort -gt 0) {
        $report.Add('fixture_port', [int]$script:FixturePort)
    }
    if ($script:ExternalEnabled) {
        $report.Add('external_parameters', [ordered]@{
            corpus = '<external-corpus>'
            duration_seconds = [int]$script:ExternalDuration
            concurrency = [int]$script:ExternalConcurrency
        })
    }
    if ($Scenario -ne 'external-smoke' -and $Scenario -ne 'external-stress') {
        $report.Add('screenshots', [ordered]@{
            baseline_state = $script:BaselineState
            candidate_count = [int]$script:Screenshots.Count
            comparison_count = [int]$script:ScreenshotComparisons.Count
            diff_count = @($script:ScreenshotComparisons | Where-Object { [string]$_['status'] -eq 'diff' }).Count
            manifest = 'screenshots/manifest.json'
            diff_list = 'screenshots/diff-list.json'
        })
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
    if ($Scenario -eq 'external-smoke' -or $Scenario -eq 'external-stress') {
        if ([string]::IsNullOrWhiteSpace($ExternalCorpusDir) -or -not (Test-Path -LiteralPath $ExternalCorpusDir -PathType Container)) {
            Stop-WithFailure -StepName 'external_parameters' -Category 'external_corpus_missing' -Message 'external-* 场景需要 -ExternalCorpusDir 指向存在的本地 corpus 目录。' -DurationMs 0
        }
        $script:ExternalCorpusPath = (Resolve-Path -LiteralPath $ExternalCorpusDir).Path
        $script:ExternalEnabled = $true
        if ($Scenario -eq 'external-stress') {
            if ($DurationSeconds -le 0) { $DurationSeconds = 30 }
            if ($Concurrency -le 0) { $Concurrency = 4 }
            if ($DurationSeconds -gt 3600 -or $Concurrency -gt 64) {
                Stop-WithFailure -StepName 'external_parameters' -Category 'invalid_arguments' -Message 'DurationSeconds 需在 1..3600，Concurrency 需在 1..64。' -DurationMs 0
            }
            $script:ExternalDuration = [int]$DurationSeconds
            $script:ExternalConcurrency = [int]$Concurrency
        }
    }
    $needsFixture = ($Scenario -eq 'all' -or $Scenario -eq 'search-switch' -or $Scenario -eq 'import-source-cover' -or $Scenario -eq 'webview2')
    if ($needsFixture) {
        Start-FixtureServer
    }

    $allPassed = $true
    $anyRun = $false
    $anyPass = $false
    $blocked = $false
    foreach ($name in $selectedScenarios) {
        if ($blocked) {
            Add-Step -Name ($name + '/blocked') -Result 'fail' -DurationMs 0 -ErrorCategory 'blocked_by_startup'
            [void]$script:ScenarioResults.Add([ordered]@{ scenario = $name; result = 'fail'; note = 'blocked_by_startup' })
            $allPassed = $false
            continue
        }
        $dataPath = Join-Path (Join-Path $script:TestRoot 'data') $name
        $anyRun = $true
        if ($Perf) {
            $warmDataPath = Join-Path $dataPath 'warmup'
            $warmReport = Join-Path (Join-Path $script:TestRoot 'runs') ($name + '\warmup')
            $warm = Invoke-SelfTestOnce -ScenarioName $name -DataPath $warmDataPath -ReportPath $warmReport -PerfMode $true
            $warmResult = [string]$warm['result']
            if ($warmResult -eq 'skip') {
                $skipNote = [string]$warm['category']
                if ([string]::IsNullOrWhiteSpace($skipNote)) { $skipNote = 'skipped' }
                Add-Step -Name ($name + '/warmup') -Result 'skip' -DurationMs ([long]$warm['duration_ms']) -ErrorCategory $skipNote
                [void]$script:ScenarioResults.Add([ordered]@{ scenario = $name; result = 'skip'; note = $skipNote })
                Copy-ScenarioArtifacts -Name $name -ReportPath $warmReport -DataPath $warmDataPath
                if ([string]::IsNullOrWhiteSpace($script:DoctorDataDir)) { $script:DoctorDataDir = $warmDataPath }
                continue
            }
            if ($warmResult -ne 'pass') {
                $category = [string]$warm['category']
                if ([string]::IsNullOrWhiteSpace($category)) { $category = 'warmup_failed' }
                Add-Step -Name ($name + '/warmup') -Result 'fail' -DurationMs ([long]$warm['duration_ms']) -ErrorCategory $category
                [void]$script:ScenarioResults.Add([ordered]@{ scenario = $name; result = 'fail'; note = ('warmup ' + $category) })
                if ([string]::IsNullOrWhiteSpace($script:DoctorDataDir)) { $script:DoctorDataDir = $warmDataPath }
                $allPassed = $false
                if ($name -eq 'startup') { $blocked = $true }
                continue
            }
            $scenarioOk = $true
            $samplePass = $false
            $sampleFail = $false
            $sampleSkip = $false
            $lastReportPath = $warmReport
            $lastDataPath = $warmDataPath
            for ($i = 1; $i -le $sampleCount; $i++) {
                $sampleDataPath = Join-Path $dataPath ('sample-' + $i.ToString('00'))
                $runReport = Join-Path (Join-Path $script:TestRoot 'runs') ($name + '\sample-' + $i.ToString('00'))
                $outcome = Invoke-SelfTestOnce -ScenarioName $name -DataPath $sampleDataPath -ReportPath $runReport -PerfMode $true
                $lastReportPath = $runReport
                $lastDataPath = $sampleDataPath
                $sampleResult = [string]$outcome['result']
                Add-Step -Name ($name + '/sample_' + $i) -Result $sampleResult -DurationMs ([long]$outcome['duration_ms']) -ErrorCategory $outcome['category']
                if ($sampleResult -eq 'pass' -and $null -ne $outcome['report']) {
                    Add-MetricSamples -AppReport $outcome['report']
                }
                if ($sampleResult -eq 'pass') { $samplePass = $true }
                elseif ($sampleResult -eq 'skip') { $sampleSkip = $true }
                else {
                    $sampleFail = $true
                    $allPassed = $false
                }
            }
            if ($sampleFail -or -not $scenarioOk) {
                [void]$script:ScenarioResults.Add([ordered]@{ scenario = $name; result = 'fail'; note = 'perf sample failed' })
                if ($name -eq 'startup') { $blocked = $true }
            } elseif ($samplePass) {
                $anyPass = $true
                [void]$script:ScenarioResults.Add([ordered]@{ scenario = $name; result = 'pass'; note = ('perf samples=' + $sampleCount) })
            } else {
                [void]$script:ScenarioResults.Add([ordered]@{ scenario = $name; result = 'skip'; note = 'skipped' })
            }
            Copy-ScenarioArtifacts -Name $name -ReportPath $lastReportPath -DataPath $lastDataPath
            if ([string]::IsNullOrWhiteSpace($script:DoctorDataDir) -or $name -eq 'startup') {
                $script:DoctorDataDir = $lastDataPath
            }
        } else {
            $runReport = Join-Path (Join-Path $script:TestRoot 'runs') ($name + '\run')
            $outcome = Invoke-SelfTestOnce -ScenarioName $name -DataPath $dataPath -ReportPath $runReport -PerfMode $false
            $scenarioResult = [string]$outcome['result']
            Add-Step -Name ($name + '/report') -Result $scenarioResult -DurationMs ([long]$outcome['duration_ms']) -ErrorCategory $outcome['category'] -Note ('exit_code=' + [string]$outcome['exit_code'])
            $appReport = $outcome['report']
            $skipNote = [string]$outcome['category']
            if ([string]::IsNullOrWhiteSpace($skipNote)) { $skipNote = 'skipped' }
            if ($null -ne $appReport) {
                foreach ($step in @($appReport.steps)) {
                    $stepName = $name + '/' + [string]$step.name
                    $stepError = $step.error
                    if ($null -eq $stepError -or [string]::IsNullOrWhiteSpace([string]$stepError)) { $stepError = $outcome['category'] }
                    Add-Step -Name $stepName -Result ([string]$step.result) -DurationMs ([long]$step.duration_ms) -ErrorCategory $stepError
                    if ($scenarioResult -eq 'skip' -and [string]$step.result -eq 'skip' -and -not [string]::IsNullOrWhiteSpace([string]$step.error)) {
                        $skipNote = [string]$step.error
                    }
                }
                Add-MetricSamples -AppReport $appReport
            }
            if ($scenarioResult -eq 'fail') {
                $allPassed = $false
                $scenarioNote = [string]$outcome['category']
                if ([string]::IsNullOrWhiteSpace($scenarioNote)) { $scenarioNote = 'scenario_failed' }
                [void]$script:ScenarioResults.Add([ordered]@{ scenario = $name; result = 'fail'; note = $scenarioNote })
                if ($name -eq 'startup') { $blocked = $true }
            } elseif ($scenarioResult -eq 'skip') {
                [void]$script:ScenarioResults.Add([ordered]@{ scenario = $name; result = 'skip'; note = $skipNote })
            } else {
                $anyPass = $true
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

    if ($Scenario -ne 'external-smoke' -and $Scenario -ne 'external-stress') {
        if ($NoScreenshots) {
            Add-Step -Name 'screenshots' -Result 'skip' -DurationMs 0 -ErrorCategory 'skipped_by_flag' -Note '-NoScreenshots'
        } else {
            try {
                Invoke-ScreenshotCollection
            } catch {
                Add-Step -Name 'screenshots' -Result 'skip' -DurationMs 0 -ErrorCategory 'screenshot_collection_failed' -Note (Protect-Text -Text $_.Exception.Message)
            }
            if ($script:ReaderUiFailed) {
                $allPassed = $false
                if (-not $script:FailureCategory) { $script:FailureCategory = 'reader_ui_failed' }
            }
            if ($script:DiscoverShelfUiFailed) {
                $allPassed = $false
                if (-not $script:FailureCategory) { $script:FailureCategory = 'discover_shelf_ui_failed' }
            }
            if ($script:SearchResultsUiFailed) {
                $allPassed = $false
                if (-not $script:FailureCategory) { $script:FailureCategory = 'search_results_ui_failed' }
            }
        }
    }

    if ($anyRun) {
        Invoke-Doctor
    } else {
        $script:DoctorRan = $false
    }
    if (-not $allPassed) {
        $script:Result = 'fail'
        $script:ExitCode = 1
        if (-not $script:FailureCategory) {
            $script:FailureCategory = 'scenario_failed'
        }
    } elseif ($anyPass) {
        $script:Result = 'pass'
        $script:ExitCode = 0
    } else {
        $script:Result = 'skip'
        $script:ExitCode = 0
    }
} catch {
    $script:Result = 'fail'
    if (-not $script:FailureCategory) {
        $script:FailureCategory = 'script_error'
    }
    if ($script:FailureCategory -eq 'unsupported_scenario' -or $script:FailureCategory -eq 'external_corpus_missing' -or $script:FailureCategory -eq 'invalid_arguments') {
        $script:ExitCode = 2
    } else {
        $script:ExitCode = 1
    }
    Add-Step -Name 'scenario' -Result 'fail' -DurationMs 0 -ErrorCategory $script:FailureCategory
    Write-Host ('[xingyue] FAIL: ' + (Protect-Text -Text $_.Exception.Message))
} finally {
    try { Stop-FixtureServer } catch { }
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
            $shotDataRoot = Join-Path $script:TestRoot 'screenshot-data'
            if ($shotDataRoot -and (Test-Path -LiteralPath $shotDataRoot)) {
                Remove-Item -LiteralPath $shotDataRoot -Recurse -Force -ErrorAction SilentlyContinue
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
