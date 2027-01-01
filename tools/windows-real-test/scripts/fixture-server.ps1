param(
    [Parameter(Mandatory = $true)][string]$Root,
    [Parameter(Mandatory = $true)][string]$PortFile,
    [string]$StopFile = "",
    [int]$IdleSeconds = 900
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version 2.0

function Read-FixtureText {
    param([string]$RelativePath)
    $path = Join-Path $Root $RelativePath
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) {
        return $null
    }
    return [System.IO.File]::ReadAllText($path, [System.Text.Encoding]::UTF8)
}

function Read-FixtureBytes {
    param([string]$RelativePath)
    $path = Join-Path $Root $RelativePath
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) {
        return $null
    }
    return [System.IO.File]::ReadAllBytes($path)
}

function New-HttpResponse {
    param(
        [int]$Status = 200,
        [string]$Reason = "OK",
        [string]$ContentType = "text/plain; charset=utf-8",
        [byte[]]$Body = $null
    )
    if ($null -eq $Body) { $Body = [byte[]]@() }
    $header = "HTTP/1.1 $Status $Reason`r`nContent-Type: $ContentType`r`nContent-Length: $($Body.Length)`r`nCache-Control: no-store`r`nConnection: close`r`n`r`n"
    $headBytes = [System.Text.Encoding]::ASCII.GetBytes($header)
    $all = New-Object byte[] ($headBytes.Length + $Body.Length)
    [System.Array]::Copy($headBytes, 0, $all, 0, $headBytes.Length)
    [System.Array]::Copy($Body, 0, $all, $headBytes.Length, $Body.Length)
    Write-Output -NoEnumerate $all
}

function New-TextResponse {
    param([string]$Text, [string]$ContentType = "text/html; charset=utf-8", [int]$Status = 200, [string]$Reason = "OK")
    $bytes = [System.Text.Encoding]::UTF8.GetBytes($Text)
    $full = New-HttpResponse -Status $Status -Reason $Reason -ContentType $ContentType -Body $bytes
    Write-Output -NoEnumerate $full
}

function Send-ClientBytes {
    param([System.Net.Sockets.TcpClient]$Client, [byte[]]$Bytes)
    try {
        $stream = $Client.GetStream()
        $stream.Write($Bytes, 0, $Bytes.Length)
        $stream.Flush()
    } catch {
    } finally {
        try { $Client.Close() } catch { }
    }
}

function Read-RequestTarget {
    param([System.Net.Sockets.TcpClient]$Client)
    try {
        $Client.ReceiveTimeout = 1500
        $stream = $Client.GetStream()
        $buffer = New-Object byte[] 4096
        $text = ""
        $deadline = [DateTime]::UtcNow.AddSeconds(2)
        while ([DateTime]::UtcNow -lt $deadline) {
            $read = $stream.Read($buffer, 0, $buffer.Length)
            if ($read -le 0) { break }
            $text += [System.Text.Encoding]::ASCII.GetString($buffer, 0, $read)
            if ($text.Contains("`r`n`r`n") -or $text.Contains("`n`n") -or $text.Length -ge 32768) { break }
        }
        $lines = $text -split "`n"
        $first = $lines[0].TrimEnd([char]13)
        if ([string]::IsNullOrWhiteSpace($first)) { return "" }
        $parts = $first -split "\s+"
        if ($parts.Length -lt 2) { return "" }
        return $parts[1]
    } catch {
        return ""
    }
}

$listener = $null
try {
    $listener = New-Object -TypeName System.Net.Sockets.TcpListener -ArgumentList @([System.Net.IPAddress]::Loopback, 0)
    $listener.Start()
    $endpoint = [System.Net.IPEndPoint]$listener.LocalEndpoint
    $port = $endpoint.Port
    $baseUrl = "http://127.0.0.1:$port"

    $portDir = Split-Path -Parent $PortFile
    if ($portDir -and -not (Test-Path -LiteralPath $portDir)) {
        New-Item -ItemType Directory -Force -Path $portDir | Out-Null
    }
    [System.IO.File]::WriteAllText($PortFile, [string]$port, [System.Text.Encoding]::ASCII)

    $pending = New-Object System.Collections.ArrayList
    $idleDeadline = [DateTime]::UtcNow.AddSeconds($IdleSeconds)

    $longPara1 = "第一章 启程，晨雾散尽，少年推开木门，远远望见山道尽头的灯火与长街。这一段是星阅本地 HTTP 夹具正文，用于验证搜索、详情、目录与正文链路，内容长度足够通过最小有效字数阈值，且不包含任何真实站点信息。"
    $longPara2 = "第二章 夜航，暮色四合，渡船缓缓离岸，水面映出两岸人家的灯影。这一段是星阅本地 HTTP 夹具正文，用于验证章节切换与缓存读取，内容长度足够通过最小有效字数阈值，且不包含任何真实站点信息。"

    while ($true) {
        if ($StopFile -and (Test-Path -LiteralPath $StopFile)) { break }
        if ([DateTime]::UtcNow -gt $idleDeadline) { break }

        for ($i = $pending.Count - 1; $i -ge 0; $i--) {
            if ([DateTime]::UtcNow -ge $pending[$i]['Due']) {
                Send-ClientBytes -Client $pending[$i]['Client'] -Bytes $pending[$i]['Bytes']
                $pending.RemoveAt($i)
            }
        }

        $acceptedAny = $false
        while ($listener.Pending()) {
            $client = $listener.AcceptTcpClient()
            $acceptedAny = $true
            $idleDeadline = [DateTime]::UtcNow.AddSeconds($IdleSeconds)
            $target = Read-RequestTarget -Client $client
            if ([string]::IsNullOrWhiteSpace($target)) {
                try { $client.Close() } catch { }
                continue
            }
            $path = $target
            $queryIndex = $path.IndexOf("?")
            if ($queryIndex -ge 0) { $path = $path.Substring(0, $queryIndex) }
            $trimmed = $target.Trim()
            $response = $null
            $delayMs = 0

            if ($path -eq "/health") {
                $response = New-TextResponse -Text "ok" -ContentType "text/plain; charset=utf-8"
            } elseif ($path -eq "/fixture/sources.json") {
                $template = Read-FixtureText "sources/fixture-source.json"
                if ($null -eq $template) {
                    $response = New-TextResponse -Text "missing fixture source" -Status 404 -Reason "Not Found"
                } else {
                    $text = $template.Replace("{{BASE_URL}}", $baseUrl)
                    $response = New-TextResponse -Text $text -ContentType "application/json; charset=utf-8"
                }
            } elseif ($path -eq "/fixture/sources-pause.json") {
                $template = Read-FixtureText "sources/fixture-pause-sources.json"
                if ($null -eq $template) {
                    $response = New-TextResponse -Text "missing pause fixture sources" -Status 404 -Reason "Not Found"
                } else {
                    $text = $template.Replace("{{BASE_URL}}", $baseUrl)
                    $response = New-TextResponse -Text $text -ContentType "application/json; charset=utf-8"
                }
            } elseif ($path -eq "/search" -or $path -eq "/pause-search") {
                $searchHtml = "<html><body><div class=`"book`"><a href=`"$baseUrl/book/1`"><h3 class=`"name`">星阅示例书</h3></a><span class=`"author`">星阅</span></div></body></html>"
                $response = New-TextResponse -Text $searchHtml
                if ($path -eq "/pause-search" -and $trimmed.Contains("source=")) { $delayMs = 180 }
            } elseif ($path -eq "/book/1") {
                $detailHtml = "<html><body><h1 class=`"title`">星阅示例书</h1><span class=`"author`">星阅</span><span class=`"intro`">本地 HTTP 夹具详情页，仅用于真机自动化验证。</span><a class=`"toc`" href=`"$baseUrl/toc/1`">目录</a><img class=`"cover`" src=`"$baseUrl/cover.png`" /></body></html>"
                $response = New-TextResponse -Text $detailHtml
            } elseif ($path -eq "/toc/1") {
                $tocHtml = "<html><body><div class=`"chapter`"><a href=`"$baseUrl/c/1`">第一章 启程</a></div><div class=`"chapter`"><a href=`"$baseUrl/c/2`">第二章 夜航</a></div></body></html>"
                $response = New-TextResponse -Text $tocHtml
            } elseif ($path -eq "/c/1") {
                $contentHtml = "<html><body><div class=`"ctitle`">第一章 启程</div><div class=`"content`"><p>$longPara1</p><p>广告位</p></div></body></html>"
                $response = New-TextResponse -Text $contentHtml
            } elseif ($path -eq "/c/2") {
                $contentHtml = "<html><body><div class=`"ctitle`">第二章 夜航</div><div class=`"content`"><p>$longPara2</p></div></body></html>"
                $response = New-TextResponse -Text $contentHtml
            } elseif ($path -eq "/cover.png") {
                $bytes = Read-FixtureBytes "books/cover.png"
                if ($null -eq $bytes) {
                    $response = New-TextResponse -Text "missing cover" -Status 404 -Reason "Not Found"
                } else {
                    $response = New-HttpResponse -ContentType "image/png" -Body $bytes
                }
            } elseif ($path -eq "/fonts/fixture-font.otf") {
                $bytes = Read-FixtureBytes "fonts/fixture-font.otf"
                if ($null -eq $bytes) {
                    $response = New-TextResponse -Text "missing font" -Status 404 -Reason "Not Found"
                } else {
                    $response = New-HttpResponse -ContentType "font/otf" -Body $bytes
                }
            } elseif ($path -eq "/fonts/OFL.txt") {
                $text = Read-FixtureText "fonts/OFL-NotoSansCJK.txt"
                if ($null -eq $text) {
                    $response = New-TextResponse -Text "missing license" -Status 404 -Reason "Not Found"
                } else {
                    $response = New-TextResponse -Text $text -ContentType "text/plain; charset=utf-8"
                }
            } elseif ($path -eq "/webview2/index.html") {
                $text = Read-FixtureText "webview2/index.html"
                if ($null -eq $text) {
                    $response = New-TextResponse -Text "missing webview fixture" -Status 404 -Reason "Not Found"
                } else {
                    $response = New-TextResponse -Text $text
                }
            } else {
                if ($path -eq "/favicon.ico") {
                    $response = New-HttpResponse -Status 204 -Reason "No Content" -ContentType "image/x-icon"
                } else {
                    $response = New-TextResponse -Text "not found" -Status 404 -Reason "Not Found"
                }
            }

            if ($null -ne $response) {
                if ($delayMs -gt 0) {
                    [void]$pending.Add(@{
                        Client = $client
                        Due = [DateTime]::UtcNow.AddMilliseconds($delayMs)
                        Bytes = $response
                    })
                } else {
                    Send-ClientBytes -Client $client -Bytes $response
                }
            } else {
                try { $client.Close() } catch { }
            }
        }

        if (-not $acceptedAny) {
            Start-Sleep -Milliseconds 8
        }
    }
} catch {
    try {
        if ($null -ne $listener) { $listener.Stop() }
    } catch { }
    exit 1
} finally {
    try {
        if ($null -ne $listener) { $listener.Stop() }
    } catch { }
}
