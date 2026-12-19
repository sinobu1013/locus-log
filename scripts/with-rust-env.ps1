#Requires -Version 5.1
<#
.SYNOPSIS
    Windows MSVC + SQLCipher (OpenSSL 静的リンク) 開発用の環境変数を補完してコマンドを実行する。

.DESCRIPTION
    以下の環境変数を設定・補完したうえで、引数で渡されたコマンドを透過実行し、
    子プロセスの終了コード（$LASTEXITCODE）をそのまま返却する。
    - CARGO_TARGET_DIR: 未設定時のみ %TEMP%\locuslog_spike_target を設定（明示指定時は既存値を優先）
    - CL: /FS を冪等に付与（並列 MSVC ビルド時の PDB 競合防止）
    - PATH: Strawberry Perl および %LOCALAPPDATA%\bin\NASM を存在チェック付き・重複防止で先頭補完

.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File scripts/with-rust-env.ps1 cargo test --manifest-path src-tauri/Cargo.toml

.EXAMPLE
    .\scripts\with-rust-env.ps1 -- cargo test --manifest-path src-tauri/Cargo.toml -- --nocapture
#>

Set-StrictMode -Version Latest

# 子コマンドのフラグ（-v, -p 等）が PowerShell パラメータバインダに横取りされるのを防ぐため、
# [CmdletBinding()] / param() は定義せず自動変数 $args を直接受け取る。
# PowerShell 5.1 の逆順スライス（$rawArgs[1..0]）を避けるため、要素数 > 1 を必ず明示判定する。
$rawArgs = @($args)
if ($rawArgs.Count -gt 0 -and [string]$rawArgs[0] -eq "--") {
    if ($rawArgs.Count -gt 1) {
        $rawArgs = @($rawArgs[1..($rawArgs.Count - 1)])
    } else {
        $rawArgs = @()
    }
}

if ($rawArgs.Count -eq 0) {
    [Console]::Error.WriteLine("使用方法: powershell -NoProfile -ExecutionPolicy Bypass -File scripts/with-rust-env.ps1 <command> [args...]")
    exit 1
}

$command = [string]$rawArgs[0]
if ($rawArgs.Count -gt 1) {
    $commandArgs = @($rawArgs[1..($rawArgs.Count - 1)])
} else {
    $commandArgs = @()
}

# CARGO_TARGET_DIR: 既に明示指定されている場合は優先し、未設定時のみ既定パスを設定する
if ([string]::IsNullOrWhiteSpace($env:CARGO_TARGET_DIR)) {
    $tempRoot = if (-not [string]::IsNullOrWhiteSpace($env:TEMP)) {
        $env:TEMP
    } else {
        [System.IO.Path]::GetTempPath().TrimEnd('\', '/')
    }
    $env:CARGO_TARGET_DIR = Join-Path $tempRoot "locuslog_spike_target"
}

# CL: 並列 MSVC ビルドでの PDB 競合（C1041）を防ぐため /FS を冪等に付与する
if ([string]::IsNullOrWhiteSpace($env:CL)) {
    $env:CL = "/FS"
} elseif ($env:CL -notmatch '(?i)(^|\s)[/-]FS(\s|$)') {
    $env:CL = "$($env:CL.Trim()) /FS"
}

# PATH: Strawberry Perl と NASM を存在チェック・重複排除付きで順序維持のまま先頭補完する
# （MinGW 衝突を避けるため C:\Strawberry\c\bin は対象外）
$candidateDirs = New-Object System.Collections.Generic.List[string]
$candidateDirs.Add("C:\Strawberry\perl\bin")
$candidateDirs.Add("C:\Strawberry\perl\site\bin")
if (-not [string]::IsNullOrWhiteSpace($env:LOCALAPPDATA)) {
    $candidateDirs.Add((Join-Path $env:LOCALAPPDATA "bin\NASM"))
}

$existingEntries = @()
if (-not [string]::IsNullOrWhiteSpace($env:PATH)) {
    $existingEntries = @($env:PATH -split ';' | Where-Object { -not [string]::IsNullOrWhiteSpace($_) })
}

$prependDirs = New-Object System.Collections.Generic.List[string]
$prependNormalized = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::OrdinalIgnoreCase)
foreach ($dir in $candidateDirs) {
    if (-not (Test-Path -LiteralPath $dir -PathType Container)) {
        continue
    }
    $norm = $dir.Trim().TrimEnd('\', '/')
    if ($prependNormalized.Add($norm)) {
        $prependDirs.Add($dir)
    }
}

if ($prependDirs.Count -gt 0) {
    $remainingEntries = @(
        $existingEntries | Where-Object {
            $norm = $_.Trim().TrimEnd('\', '/')
            -not $prependNormalized.Contains($norm)
        }
    )
    $env:PATH = (@($prependDirs.ToArray()) + $remainingEntries) -join ';'
}

$resolvedCommand = Get-Command -Name $command -ErrorAction SilentlyContinue | Select-Object -First 1
if ($null -eq $resolvedCommand) {
    [Console]::Error.WriteLine("コマンドが見つかりません: $command")
    exit 127
}

$isNativeOrScript = $resolvedCommand.CommandType -in @(
    [System.Management.Automation.CommandTypes]::Application,
    [System.Management.Automation.CommandTypes]::ExternalScript
)

# cargo 等のネイティブコマンドは進捗ログを stderr へ出力するため、
# 出力リダイレクト環境で NativeCommandError 誤中断しないよう Continue を使用する
$ErrorActionPreference = "Continue"
$global:LASTEXITCODE = 0

if ($commandArgs.Count -gt 0) {
    & $command @commandArgs
} else {
    & $command
}
$cmdSucceeded = $?

if ($isNativeOrScript) {
    $exitCode = if ($null -ne $LASTEXITCODE) { [int]$LASTEXITCODE } elseif ($cmdSucceeded) { 0 } else { 1 }
    exit $exitCode
}

if ($cmdSucceeded) {
    exit 0
}
exit 1
