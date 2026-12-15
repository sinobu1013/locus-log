#Requires -Version 5.1
<#
.SYNOPSIS
    総務省「全国地方公共団体コード」CSV/TSV から LocusLog 静的アセット municipalities.json を生成・更新する。

.DESCRIPTION
    DB-TBD-03 確定ポリシー（静的 JSON アセット＋非削除・論理廃止）に基づき、
    総務省公式 6 桁コードのモジュラス 11 チェックディジットを検証したうえで 5 桁コードへ正規化する。
    既存の municipalities.json に収録済みのコードは物理削除せず、入力ファイルから消えた現役コードを
    is_abolished = $true / valid_to = $AbolishedDate として論理廃止へ遷移させる。

.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File scripts/import_municipalities.ps1 `
        -InputCsv .\soumu_codes.csv -DatasetVersion "2026-04-01"
#>

[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$InputCsv,

    [Parameter(Mandatory = $false)]
    [string]$ExistingJson = "src-tauri/assets/region_codes/municipalities.json",

    [Parameter(Mandatory = $false)]
    [string]$OutputJson = "src-tauri/assets/region_codes/municipalities.json",

    [Parameter(Mandatory = $false)]
    [string]$DatasetVersion = (Get-Date -Format "yyyy-MM-dd"),

    [Parameter(Mandatory = $false)]
    [string]$AbolishedDate = (Get-Date -Format "yyyy-MM-dd"),

    [Parameter(Mandatory = $false)]
    [string]$Delimiter = ",",

    [Parameter(Mandatory = $false)]
    [string]$CodeColumn = "団体コード",

    [Parameter(Mandatory = $false)]
    [string]$NameColumn = "市区町村名（漢字）",

    [Parameter(Mandatory = $false)]
    [string]$KanaColumn = "市区町村名（カナ）"
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

function Test-Soumu6DigitCode {
    param([Parameter(Mandatory = $true)][string]$Code6)

    if ($Code6 -notmatch '^\d{6}$') {
        throw "6 桁数字ではない団体コードです: $Code6"
    }

    $weights = @(6, 5, 4, 3, 2)
    $sum = 0
    for ($i = 0; $i -lt 5; $i++) {
        $digit = [int]::Parse($Code6.Substring($i, 1))
        $sum += $digit * $weights[$i]
    }
    $rem = $sum % 11
    $expected = if ($rem -eq 0) { 1 } elseif ($rem -eq 1) { 0 } else { 11 - $rem }
    $actual = [int]::Parse($Code6.Substring(5, 1))

    if ($actual -ne $expected) {
        throw "チェックディジット不一致 ($Code6): expected=$expected, actual=$actual"
    }
    return $Code6.Substring(0, 5)
}

if (-not (Test-Path -LiteralPath $InputCsv)) {
    throw "入力ファイルが見つかりません: $InputCsv"
}

$existingMap = @{}
if (Test-Path -LiteralPath $ExistingJson) {
    $rawExisting = [System.IO.File]::ReadAllText((Resolve-Path -LiteralPath $ExistingJson), [System.Text.Encoding]::UTF8)
    $existingObj = $rawExisting | ConvertFrom-Json
    foreach ($item in $existingObj.items) {
        $existingMap[$item.code] = $item
    }
}

$rows = Import-Csv -LiteralPath $InputCsv -Delimiter $Delimiter -Encoding UTF8
$activeSet = @{}
$mergedMap = @{}

foreach ($row in $rows) {
    $rawCode = ([string]$row.$CodeColumn).Trim()
    $nameJa = ([string]$row.$NameColumn).Trim()
    $kana = ([string]$row.$KanaColumn).Trim()

    # 都道府県行（市区町村名が空）はスキップ
    if ([string]::IsNullOrWhiteSpace($nameJa)) {
        continue
    }

    $code5 = Test-Soumu6DigitCode -Code6 $rawCode
    $prefCode = $code5.Substring(0, 2)
    $activeSet[$code5] = $true

    $validFrom = $null
    $isDesignated = $false
    if ($existingMap.ContainsKey($code5)) {
        $prev = $existingMap[$code5]
        $validFrom = $prev.valid_from
        $isDesignated = [bool]$prev.is_designated_city
    }

    $mergedMap[$code5] = [ordered]@{
        code               = $code5
        pref_code          = $prefCode
        name_ja            = $nameJa
        kana               = $kana
        is_designated_city = $isDesignated
        is_abolished       = $false
        valid_from         = $validFrom
        valid_to           = $null
        successor_codes    = @()
    }
}

# 既存レコードのうち今回入力に存在しないものは物理削除せず論理廃止として保全する
foreach ($code in $existingMap.Keys) {
    if ($activeSet.ContainsKey($code)) {
        continue
    }
    $prev = $existingMap[$code]
    $validTo = if ([string]::IsNullOrWhiteSpace([string]$prev.valid_to)) { $AbolishedDate } else { $prev.valid_to }
    $succList = @()
    if ($null -ne $prev.successor_codes) {
        $succList = @($prev.successor_codes)
    }

    $mergedMap[$code] = [ordered]@{
        code               = $prev.code
        pref_code          = $prev.pref_code
        name_ja            = $prev.name_ja
        kana               = $prev.kana
        is_designated_city = [bool]$prev.is_designated_city
        is_abolished       = $true
        valid_from         = $prev.valid_from
        valid_to           = $validTo
        successor_codes    = $succList
    }
}

$sortedItems = @(
    $mergedMap.Keys | Sort-Object | ForEach-Object { $mergedMap[$_] }
)

$envelope = [ordered]@{
    schema_version  = 1
    dataset_version = $DatasetVersion
    source_name     = "総務省 全国地方公共団体コード"
    source_url      = "https://www.soumu.go.jp/denshijiti/code.html"
    license         = "公共データ利用規約（第1.0版）/ CC BY 4.0 互換"
    items           = $sortedItems
}

$jsonText = ($envelope | ConvertTo-Json -Depth 6) -replace "`r`n", "`n"
$jsonText = $jsonText.TrimEnd("`n") + "`n"

$outDir = Split-Path -Parent $OutputJson
if (-not [string]::IsNullOrWhiteSpace($outDir) -and -not (Test-Path -LiteralPath $outDir)) {
    New-Item -ItemType Directory -Path $outDir -Force | Out-Null
}

$utf8NoBom = New-Object System.Text.UTF8Encoding($false)
[System.IO.File]::WriteAllText($OutputJson, $jsonText, $utf8NoBom)

Write-Host "municipalities.json を更新しました: 合計 $($sortedItems.Count) 件 (出力先: $OutputJson)"
