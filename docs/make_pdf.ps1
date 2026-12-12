<#
.SYNOPSIS
    LocusLog 設計ドキュメントのビルド・PDF一括出力・Webプレビューを行うスクリプト。
.DESCRIPTION
    DocFX 2.81.0 (.NET 8) を使用して docs/ 配下の Markdown / Mermaid ドキュメントをビルドします。
    既定では HTML サイトおよび仕様書一式の 1冊PDF を生成します。
    -Serve を指定するとローカル Web サーバーを起動してブラウザでプレビューできます。
.EXAMPLE
    .\make_pdf.ps1
    HTML と 1冊のPDF（docs\_site\specs\LocusLog_Specs.pdf）をビルドします。
.EXAMPLE
    .\make_pdf.ps1 -Serve
    ローカルプレビューサーバー（http://localhost:8080）を起動します。
#>
param(
    [switch]$Serve,
    [int]$Port = 8080
)

$ErrorActionPreference = "Stop"

$docsDir = $PSScriptRoot
$configPath = Join-Path $docsDir "docfx.json"
$pdfOutputPath = Join-Path $docsDir "_site\specs\LocusLog_Specs.pdf"

if (-not (Get-Command docfx -ErrorAction SilentlyContinue)) {
    Write-Error "docfx コマンドが見つかりません。'.NET 8 SDK' を導入したうえで 'dotnet tool install -g docfx --version 2.81.0' を実行してください。"
    exit 1
}

if ($Serve) {
    Write-Host "[LocusLog Docs] Web プレビューを起動します (http://localhost:$Port) ..." -ForegroundColor Cyan
    docfx build $configPath --serve --port $Port
    exit $LASTEXITCODE
}

Write-Host "[LocusLog Docs] ドキュメントをビルドしています..." -ForegroundColor Cyan
docfx build $configPath
if ($LASTEXITCODE -ne 0) {
    Write-Error "docfx build に失敗しました (ExitCode: $LASTEXITCODE)。"
    exit $LASTEXITCODE
}

Write-Host "[LocusLog Docs] PDF を生成しています..." -ForegroundColor Cyan
docfx pdf $configPath
if ($LASTEXITCODE -ne 0) {
    Write-Error "docfx pdf に失敗しました (ExitCode: $LASTEXITCODE)。"
    exit $LASTEXITCODE
}

if (Test-Path $pdfOutputPath) {
    Write-Host "[LocusLog Docs] 完了しました。生成されたPDF: $pdfOutputPath" -ForegroundColor Green
} else {
    Write-Warning "ビルドは完了しましたが、想定パスにPDFが見つかりませんでした: $pdfOutputPath"
}
