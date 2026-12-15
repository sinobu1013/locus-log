//! 静的地域コード表（国・都道府県・市区町村）ローダーおよび検証モジュール。
//!
//! `02` 3.8規約・5.6規約および `DB-TBD-03` に基づき、静的 JSON アセットを
//! Rust バイナリへ `include_str!` で同梱し、`OnceLock` によるインメモリ索引を提供する。
//! 自治体合併・行政区再編時は旧コードを物理削除せず論理廃止（`is_abolished` / `valid_from` /
//! `valid_to` / `successor_codes`）として保持し、過去記録の表示名解決と現行自治体への
//! 非破壊な名寄せ解決を両立する。

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult};

/// サポートする静的地域コード表の現行スキーマ版数。
pub const SUPPORTED_REGION_SCHEMA_VERSION: u32 = 1;

/// バイナリ同梱する国コード表 JSON。
const EMBEDDED_COUNTRIES_JSON: &str = include_str!("../../assets/region_codes/countries.json");

/// バイナリ同梱する都道府県コード表 JSON（JIS X 0401 全 47 都道府県）。
const EMBEDDED_PREFECTURES_JSON: &str = include_str!("../../assets/region_codes/prefectures.json");

/// バイナリ同梱する市区町村コード表 JSON（総務省 5 桁コード）。
const EMBEDDED_MUNICIPALITIES_JSON: &str =
    include_str!("../../assets/region_codes/municipalities.json");

/// 同梱アセットから構築した静的カタログのシングルトンキャッシュ。
static EMBEDDED_CATALOG: OnceLock<Result<RegionCodeCatalog, String>> = OnceLock::new();

/// 各地域コード表 JSON に共通するメタデータ封筒。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RegionDatasetEnvelope<T> {
    /// データセットのスキーマ版数。
    pub schema_version: u32,
    /// データセット改訂版識別子（例：`"2026-04-01"`）。
    pub dataset_version: String,
    /// 公式出典名称。
    pub source_name: String,
    /// 公式出典 URL。
    pub source_url: String,
    /// 適用ライセンス表記（クレジット表示用）。
    pub license: String,
    /// コードエントリ配列。
    pub items: Vec<T>,
}

/// 国コードエントリ（ISO 3166-1 alpha-2）。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CountryCodeEntry {
    /// 2 文字大文字の国コード（例：`"JP"`, `"US"`）。
    pub code: String,
    /// 日本語国名。
    pub name_ja: String,
    /// 英語国名。
    pub name_en: String,
    /// 読みがな（ひらがな）。
    pub kana: String,
    /// 広域地域区分（例：`"asia"`, `"europe"`）。
    pub region_group: String,
    /// 論理廃止フラグ。
    pub is_abolished: bool,
}

/// 都道府県コードエントリ（JIS X 0401・2 桁）。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PrefectureCodeEntry {
    /// 2 桁ゼロ埋め都道府県コード（`"01"`〜`"47"`）。
    pub code: String,
    /// 日本語都道府県名。
    pub name_ja: String,
    /// 英語都道府県名。
    pub name_en: String,
    /// 読みがな（ひらがな）。
    pub kana: String,
    /// 8 地方区分識別子（例：`"hokkaido"`, `"kinki"`）。
    pub region_group: String,
}

/// 市区町村コードエントリ（総務省全国地方公共団体コード 5 桁）。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MunicipalityCodeEntry {
    /// 5 桁全国地方公共団体コード（6 桁目チェックディジット除外）。
    pub code: String,
    /// 所属する JIS 2 桁都道府県コード（`code` 先頭 2 桁と一致必須）。
    pub pref_code: String,
    /// 自治体表示名（政令指定都市の行政区は市名込みで保持）。
    pub name_ja: String,
    /// 読みがな（ひらがな）。
    pub kana: String,
    /// 政令指定都市フラグ。
    pub is_designated_city: bool,
    /// 合併・再編等による論理廃止フラグ（過去記録保全のため物理削除しない）。
    pub is_abolished: bool,
    /// 施行日（`YYYY-MM-DD`、任意）。
    pub valid_from: Option<String>,
    /// 廃止日（`YYYY-MM-DD`、現役は `None`）。
    pub valid_to: Option<String>,
    /// 合併・分割編入先の後継 5 桁コード配列（現役は空配列、分割編入は複数要素）。
    #[serde(default)]
    pub successor_codes: Vec<String>,
}

/// 静的地域コード表のインメモリ索引カタログ。
#[derive(Debug)]
pub struct RegionCodeCatalog {
    /// 国コード一覧。
    countries: Vec<CountryCodeEntry>,
    /// 国コード → 配列添字の O(1) 索引。
    country_index: HashMap<String, usize>,
    /// 都道府県コード一覧（JIS 順）。
    prefectures: Vec<PrefectureCodeEntry>,
    /// 都道府県コード → 配列添字の O(1) 索引。
    prefecture_index: HashMap<String, usize>,
    /// 市区町村コード一覧。
    municipalities: Vec<MunicipalityCodeEntry>,
    /// 市区町村コード → 配列添字の O(1) 索引。
    municipality_index: HashMap<String, usize>,
}

impl RegionCodeCatalog {
    /// バイナリ同梱の静的 JSON アセットから [`RegionCodeCatalog`] を初期化・取得する。
    ///
    /// 初回呼び出し時のみパース・整合性検証を行い、以降は静的参照を O(1) で返却する。
    pub fn load_embedded() -> AppResult<&'static Self> {
        let cached = EMBEDDED_CATALOG.get_or_init(|| {
            Self::from_json_str(
                EMBEDDED_COUNTRIES_JSON,
                EMBEDDED_PREFECTURES_JSON,
                EMBEDDED_MUNICIPALITIES_JSON,
            )
            .map_err(|err| format!("{}: {}", err.code(), err.message_key()))
        });
        cached.as_ref().map_err(|msg| {
            AppError::internal("error.region_codes.embedded_load_failed").with_detail(msg.clone())
        })
    }

    /// 3 種の JSON 文字列から [`RegionCodeCatalog`] を構築し、スキーマ・書式・循環参照を厳格検証する。
    pub fn from_json_str(
        countries_json: &str,
        prefectures_json: &str,
        municipalities_json: &str,
    ) -> AppResult<Self> {
        let countries_env: RegionDatasetEnvelope<CountryCodeEntry> =
            parse_envelope("countries", countries_json)?;
        let prefectures_env: RegionDatasetEnvelope<PrefectureCodeEntry> =
            parse_envelope("prefectures", prefectures_json)?;
        let municipalities_env: RegionDatasetEnvelope<MunicipalityCodeEntry> =
            parse_envelope("municipalities", municipalities_json)?;

        let mut country_index = HashMap::with_capacity(countries_env.items.len());
        for (idx, item) in countries_env.items.iter().enumerate() {
            if !is_valid_country_code(&item.code) {
                return Err(
                    AppError::validation("error.region_codes.invalid_country_code")
                        .with_detail(format!("invalid country code: {}", item.code)),
                );
            }
            if country_index.insert(item.code.clone(), idx).is_some() {
                return Err(
                    AppError::validation("error.region_codes.duplicate_country_code")
                        .with_detail(format!("duplicate country code: {}", item.code)),
                );
            }
        }

        let mut prefecture_index = HashMap::with_capacity(prefectures_env.items.len());
        for (idx, item) in prefectures_env.items.iter().enumerate() {
            if !is_valid_pref_code(&item.code) {
                return Err(AppError::validation("error.region_codes.invalid_pref_code")
                    .with_detail(format!("invalid pref code: {}", item.code)));
            }
            if prefecture_index.insert(item.code.clone(), idx).is_some() {
                return Err(
                    AppError::validation("error.region_codes.duplicate_pref_code")
                        .with_detail(format!("duplicate pref code: {}", item.code)),
                );
            }
        }

        let mut municipality_index = HashMap::with_capacity(municipalities_env.items.len());
        for (idx, item) in municipalities_env.items.iter().enumerate() {
            if !is_valid_mncpl_code(&item.code) {
                return Err(
                    AppError::validation("error.region_codes.invalid_mncpl_code")
                        .with_detail(format!("invalid mncpl code: {}", item.code)),
                );
            }
            if !prefecture_index.contains_key(&item.pref_code) {
                return Err(AppError::validation("error.region_codes.unknown_pref_code")
                    .with_detail(format!(
                        "mncpl {} references unknown pref {}",
                        item.code, item.pref_code
                    )));
            }
            if !item.code.starts_with(&item.pref_code) {
                return Err(
                    AppError::validation("error.region_codes.pref_mismatch").with_detail(format!(
                        "mncpl {} does not start with pref {}",
                        item.code, item.pref_code
                    )),
                );
            }
            if !item.is_abolished && !item.successor_codes.is_empty() {
                return Err(
                    AppError::validation("error.region_codes.active_has_successors").with_detail(
                        format!("active mncpl {} must not have successor_codes", item.code),
                    ),
                );
            }
            if municipality_index.insert(item.code.clone(), idx).is_some() {
                return Err(
                    AppError::validation("error.region_codes.duplicate_mncpl_code")
                        .with_detail(format!("duplicate mncpl code: {}", item.code)),
                );
            }
        }

        // 全後継コードの実在確認・自己参照禁止・循環参照検知（DFS 3 色）
        for item in &municipalities_env.items {
            for succ in &item.successor_codes {
                if succ == &item.code {
                    return Err(AppError::validation("error.region_codes.successor_cycle")
                        .with_detail(format!("self-referencing successor on {}", item.code)));
                }
                if !municipality_index.contains_key(succ) {
                    return Err(
                        AppError::validation("error.region_codes.unknown_successor_code")
                            .with_detail(format!(
                                "mncpl {} references unknown successor {}",
                                item.code, succ
                            )),
                    );
                }
            }
        }
        detect_successor_cycles(&municipalities_env.items, &municipality_index)?;

        Ok(Self {
            countries: countries_env.items,
            country_index,
            prefectures: prefectures_env.items,
            prefecture_index,
            municipalities: municipalities_env.items,
            municipality_index,
        })
    }

    /// 全登録国一覧を返却する。
    pub fn countries(&self) -> &[CountryCodeEntry] {
        &self.countries
    }

    /// 全都道府県一覧（JIS 順）を返却する。
    pub fn prefectures(&self) -> &[PrefectureCodeEntry] {
        &self.prefectures
    }

    /// 国コード（ISO 3166-1 alpha-2）で O(1) 検索する。
    pub fn find_country(&self, code: &str) -> Option<&CountryCodeEntry> {
        self.country_index
            .get(code)
            .and_then(|&idx| self.countries.get(idx))
    }

    /// 都道府県コード（JIS 2 桁）で O(1) 検索する。
    pub fn find_prefecture(&self, code: &str) -> Option<&PrefectureCodeEntry> {
        self.prefecture_index
            .get(code)
            .and_then(|&idx| self.prefectures.get(idx))
    }

    /// 市区町村コード（総務省 5 桁）で O(1) 検索する（論理廃止済みも取得可能）。
    pub fn find_municipality(&self, code: &str) -> Option<&MunicipalityCodeEntry> {
        self.municipality_index
            .get(code)
            .and_then(|&idx| self.municipalities.get(idx))
    }

    /// 指定都道府県に属する市区町村一覧を返却する。
    ///
    /// `include_abolished == false` の場合は新規入力ピッカー向けに現役自治体のみ返す。
    pub fn municipalities_by_pref(
        &self,
        pref_code: &str,
        include_abolished: bool,
    ) -> Vec<&MunicipalityCodeEntry> {
        self.municipalities
            .iter()
            .filter(|m| m.pref_code == pref_code && (include_abolished || !m.is_abolished))
            .collect()
    }

    /// 指定市区町村コードから後継チェーンを辿り、対応する現役自治体一覧を解決する。
    ///
    /// 現役コードなら自身 1 件、通常合併なら後継 1 件、分割編入なら複数の現役後継を
    /// コード昇順・重複なしで返却する。
    pub fn resolve_current_municipalities(
        &self,
        code: &str,
    ) -> AppResult<Vec<&MunicipalityCodeEntry>> {
        let Some(start) = self.find_municipality(code) else {
            return Err(AppError::not_found("error.region_codes.mncpl_not_found")
                .with_detail(format!("unknown mncpl code: {code}")));
        };
        if !start.is_abolished {
            return Ok(vec![start]);
        }

        let mut resolved_codes: BTreeSet<&str> = BTreeSet::new();
        let mut visited: HashSet<&str> = HashSet::new();
        let mut stack: Vec<&MunicipalityCodeEntry> = vec![start];

        while let Some(current) = stack.pop() {
            if !visited.insert(current.code.as_str()) {
                continue;
            }
            if !current.is_abolished || current.successor_codes.is_empty() {
                resolved_codes.insert(current.code.as_str());
                continue;
            }
            for succ_code in &current.successor_codes {
                if let Some(next) = self.find_municipality(succ_code) {
                    stack.push(next);
                }
            }
        }

        let mut results = Vec::with_capacity(resolved_codes.len());
        for resolved in resolved_codes {
            if let Some(entry) = self.find_municipality(resolved) {
                results.push(entry);
            }
        }
        Ok(results)
    }

    /// `country_code` / `pref_code` / `mncpl_code` の組合せ整合性を検証する（`02` 3.8規約）。
    pub fn validate_region_codes(
        &self,
        country_code: &str,
        pref_code: Option<&str>,
        mncpl_code: Option<&str>,
    ) -> AppResult<()> {
        if self.find_country(country_code).is_none() {
            return Err(
                AppError::validation("error.region_codes.unknown_country_code")
                    .with_param("country_code", country_code),
            );
        }

        if country_code != "JP" {
            if pref_code.is_some() || mncpl_code.is_some() {
                return Err(
                    AppError::validation("error.region_codes.jp_subdivision_for_non_jp")
                        .with_param("country_code", country_code),
                );
            }
            return Ok(());
        }

        if let Some(pref) = pref_code
            && self.find_prefecture(pref).is_none()
        {
            return Err(AppError::validation("error.region_codes.unknown_pref_code")
                .with_param("pref_code", pref));
        }

        if let Some(mncpl) = mncpl_code {
            let Some(entry) = self.find_municipality(mncpl) else {
                return Err(
                    AppError::validation("error.region_codes.unknown_mncpl_code")
                        .with_param("mncpl_code", mncpl),
                );
            };
            if let Some(pref) = pref_code
                && entry.pref_code != pref
            {
                return Err(AppError::validation("error.region_codes.pref_mismatch")
                    .with_param("pref_code", pref)
                    .with_param("mncpl_code", mncpl));
            }
        }

        Ok(())
    }
}

/// 総務省 6 桁全国地方公共団体コードのモジュラス 11 チェックディジットを検証し、5 桁コードを返す。
///
/// 計算規則（JIS X 0402 / 総務省）：
/// 重み `[6, 5, 4, 3, 2]` による積和 `S` を 11 で割った余り `r` に対し、
/// `r == 0` なら `1`、`r == 1` なら `0`、それ以外は `11 - r` が 6 桁目と一致することを確認する。
pub fn verify_soumu_6digit_code(code6: &str) -> AppResult<String> {
    let bytes = code6.as_bytes();
    if bytes.len() != 6 || !bytes.iter().all(u8::is_ascii_digit) {
        return Err(
            AppError::validation("error.region_codes.invalid_6digit_format")
                .with_detail("soumu code must be exactly 6 ASCII digits"),
        );
    }

    const WEIGHTS: [u32; 5] = [6, 5, 4, 3, 2];
    let sum: u32 = bytes[..5]
        .iter()
        .zip(WEIGHTS.iter())
        .map(|(&b, &w)| u32::from(b - b'0') * w)
        .sum();
    let expected = match sum % 11 {
        0 => 1,
        1 => 0,
        rem => 11 - rem,
    };
    let actual = u32::from(bytes[5] - b'0');
    if actual != expected {
        return Err(
            AppError::validation("error.region_codes.invalid_check_digit").with_detail(format!(
                "check digit mismatch for 6-digit code: expected={expected}, actual={actual}"
            )),
        );
    }

    Ok(code6[..5].to_string())
}

/// JSON 封筒をパースし、`schema_version` の互換性を検証する。
fn parse_envelope<T: for<'de> Deserialize<'de>>(
    dataset_name: &'static str,
    raw_json: &str,
) -> AppResult<RegionDatasetEnvelope<T>> {
    let env: RegionDatasetEnvelope<T> = serde_json::from_str(raw_json).map_err(|err| {
        AppError::validation("error.region_codes.invalid_json").with_detail(format!(
            "dataset={dataset_name}, line={}, column={}",
            err.line(),
            err.column()
        ))
    })?;

    if env.schema_version > SUPPORTED_REGION_SCHEMA_VERSION {
        return Err(AppError::unsupported_future_schema(
            "error.region_codes.unsupported_future_schema",
        )
        .with_param("schema_version", env.schema_version.to_string()));
    }
    if env.schema_version == 0 {
        return Err(
            AppError::validation("error.region_codes.invalid_schema_version")
                .with_detail(format!("dataset={dataset_name}, schema_version=0")),
        );
    }

    Ok(env)
}

/// 国コードが ISO 3166-1 alpha-2（ASCII 大文字 2 文字）形式か判定する。
fn is_valid_country_code(code: &str) -> bool {
    code.len() == 2 && code.bytes().all(|b| b.is_ascii_uppercase())
}

/// 都道府県コードが JIS 2 桁数字（`01`〜`47`）か判定する。
fn is_valid_pref_code(code: &str) -> bool {
    if code.len() != 2 || !code.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    matches!(code.parse::<u8>(), Ok(1..=47))
}

/// 市区町村コードが総務省 5 桁数字形式か判定する。
fn is_valid_mncpl_code(code: &str) -> bool {
    code.len() == 5 && code.bytes().all(|b| b.is_ascii_digit())
}

/// DFS 3 色探索により `successor_codes` グラフ内の循環参照を検知する。
fn detect_successor_cycles(
    items: &[MunicipalityCodeEntry],
    index: &HashMap<String, usize>,
) -> AppResult<()> {
    // 0 = 未訪問, 1 = 探索中（スタック上）, 2 = 完了
    let mut state = vec![0u8; items.len()];

    for start_idx in 0..items.len() {
        if state[start_idx] != 0 {
            continue;
        }
        // (ノード添字, 次に調べる successor 添字)
        let mut stack: Vec<(usize, usize)> = vec![(start_idx, 0)];
        state[start_idx] = 1;

        while let Some((node_idx, next_edge)) = stack.pop() {
            let successors = &items[node_idx].successor_codes;
            if next_edge >= successors.len() {
                state[node_idx] = 2;
                continue;
            }
            stack.push((node_idx, next_edge + 1));
            if let Some(&target_idx) = index.get(&successors[next_edge]) {
                match state[target_idx] {
                    1 => {
                        return Err(AppError::validation("error.region_codes.successor_cycle")
                            .with_detail(format!(
                                "cycle detected at mncpl {}",
                                items[target_idx].code
                            )));
                    }
                    0 => {
                        state[target_idx] = 1;
                        stack.push((target_idx, 0));
                    }
                    _ => {}
                }
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_catalog_loads_all_47_prefectures_and_sample_mergers() {
        let catalog = RegionCodeCatalog::load_embedded().unwrap();
        assert_eq!(catalog.prefectures().len(), 47);
        assert_eq!(catalog.find_prefecture("01").unwrap().name_ja, "北海道");
        assert_eq!(catalog.find_prefecture("47").unwrap().name_ja, "沖縄県");
        assert_eq!(catalog.find_country("JP").unwrap().name_ja, "日本");

        // 単一後継（旧・浜松市中区 -> 浜松市中央区）
        let single = catalog.resolve_current_municipalities("22131").unwrap();
        let single_codes: Vec<&str> = single.iter().map(|m| m.code.as_str()).collect();
        assert_eq!(single_codes, vec!["22138"]);

        // 分割編入（旧・浜松市北区 -> 浜松市中央区 + 浜松市浜名区）
        let split = catalog.resolve_current_municipalities("22135").unwrap();
        let split_codes: Vec<&str> = split.iter().map(|m| m.code.as_str()).collect();
        assert_eq!(split_codes, vec!["22138", "22139"]);
    }

    #[test]
    fn verify_soumu_6digit_codes_including_mod11_edge_cases() {
        assert_eq!(verify_soumu_6digit_code("011002").unwrap(), "01100");
        // rem == 0 -> check digit 1（札幌市中央区）
        assert_eq!(verify_soumu_6digit_code("011011").unwrap(), "01101");
        // rem == 1 -> check digit 0（渋谷区）
        assert_eq!(verify_soumu_6digit_code("131130").unwrap(), "13113");
        // 浜松市中央区
        assert_eq!(verify_soumu_6digit_code("221384").unwrap(), "22138");
        // チェックディジット誤り
        assert!(verify_soumu_6digit_code("011009").is_err());
    }
}
