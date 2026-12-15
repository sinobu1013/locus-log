import "maplibre-gl/dist/maplibre-gl.css";
import type { FeatureCollection, Point } from "geojson";
import {
  type GeoJSONSource,
  MapLibreMap,
  type MapMouseEvent,
  NavigationControl,
  type StyleSpecification,
  setWorkerUrl,
} from "maplibre-gl";
import maplibreWorkerUrl from "maplibre-gl/dist/maplibre-gl-worker.mjs?worker&url";
import { useEffect, useRef, useState } from "react";

// MapLibre GL JS v6 + Vite 8: バンドル済み同一オリジン Worker URL を明示登録する
setWorkerUrl(maplibreWorkerUrl);

/** 背景タイルプロバイダ種別（既定は外部通信ゼロの完全オフライン）。 */
export type MapBasemapMode = "offline" | "gsi_pale" | "openfreemap_dark";

/** スパイク #4 レポート出力へ受け渡す地図静止画スナップショット情報。 */
export interface MapCaptureSnapshot {
  /** `map.getCanvas().toDataURL("image/png")` で取得した PNG Data URL。 */
  dataUrl: string;
  /** キャプチャ時点で適用されていた背景タイルモード。 */
  basemapMode: MapBasemapMode;
  /** 当該背景モードに対応する必須出典クレジット文字列。 */
  attributionText: string;
}

/** `MapLibreSpike` コンポーネントの公開 Props。 */
export interface MapLibreSpikeProps {
  /** 地図静止画キャプチャが更新された際に呼び出される通知コールバック。 */
  onSnapshotChange?: (snapshot: MapCaptureSnapshot) => void;
}

/** N03 ポリゴンの 47 都道府県に対する静的モック経県値スコア（0〜5点、計算ロジックなし）。 */
const MOCK_KEIKEN_SCORES: Readonly<Record<string, number>> = {
  "01": 4, // 北海道（宿泊）
  "04": 3, // 宮城県（訪問）
  "11": 2, // 埼玉県（接地）
  "12": 3, // 千葉県（訪問）
  "13": 5, // 東京都（居住）
  "14": 4, // 神奈川県（宿泊）
  "15": 1, // 新潟県（通過）
  "20": 4, // 長野県（宿泊）
  "22": 2, // 静岡県（接地）
  "23": 3, // 愛知県（訪問）
  "26": 4, // 京都府（宿泊）
  "27": 4, // 大阪府（宿泊）
  "34": 3, // 広島県（訪問）
  "40": 4, // 福岡県（宿泊）
  "47": 4, // 沖縄県（宿泊）
};

/** 6段階の経県値ラベル定義（`04` 6.1規約）。 */
const KEIKEN_LABELS: readonly string[] = [
  "0: 未踏",
  "1: 通過",
  "2: 接地",
  "3: 訪問",
  "4: 宿泊",
  "5: 居住",
];

/** ダミー訪問スポットピン（GeoJSON Point FeatureCollection）。 */
const MOCK_SPOTS_GEOJSON: FeatureCollection<
  Point,
  { place_id: string; name: string; pref_code: string }
> = {
  type: "FeatureCollection",
  features: [
    {
      type: "Feature",
      geometry: { type: "Point", coordinates: [141.3545, 43.0618] },
      properties: { place_id: "plc-sapporo", name: "札幌時計台周辺", pref_code: "01" },
    },
    {
      type: "Feature",
      geometry: { type: "Point", coordinates: [139.7671, 35.6812] },
      properties: { place_id: "plc-tokyo", name: "東京駅丸の内", pref_code: "13" },
    },
    {
      type: "Feature",
      geometry: { type: "Point", coordinates: [135.785, 34.9949] },
      properties: { place_id: "plc-kyoto", name: "京都・清水エリア", pref_code: "26" },
    },
    {
      type: "Feature",
      geometry: { type: "Point", coordinates: [130.4017, 33.5902] },
      properties: { place_id: "plc-fukuoka", name: "福岡・天神エリア", pref_code: "40" },
    },
    {
      type: "Feature",
      geometry: { type: "Point", coordinates: [127.6809, 26.2124] },
      properties: { place_id: "plc-naha", name: "那覇・国際通り", pref_code: "47" },
    },
  ],
};

/** 選択された地図フィーチャの表示用状態。 */
interface SelectedMapItem {
  kind: "prefecture" | "spot";
  summary: string;
}

/** 完全オフライン動作用の空背景スタイル（外部ネットワーク通信ゼロ）。 */
const OFFLINE_STYLE: StyleSpecification = {
  version: 8,
  sources: {},
  layers: [
    {
      id: "offline-bg",
      type: "background",
      paint: { "background-color": "#0b1220" },
    },
  ],
};

/** 国土地理院 淡色タイル背景スタイル（`04` 5.2規約）。 */
const GSI_PALE_STYLE: StyleSpecification = {
  version: 8,
  sources: {
    gsi_pale: {
      type: "raster",
      tiles: ["https://cyberjapandata.gsi.go.jp/xyz/pale/{z}/{x}/{y}.png"],
      tileSize: 256,
      maxzoom: 18,
    },
  },
  layers: [
    {
      id: "gsi-pale-layer",
      type: "raster",
      source: "gsi_pale",
    },
  ],
};

/** プロバイダごとの必須出典クレジット文字列を返す（`04` 5.3規約・`screens/01` 5.4規約）。 */
function getAttributionText(mode: MapBasemapMode): string {
  const n03Credit = "出典：国土数値情報（行政区域データ）国土交通省を加工して作成";
  switch (mode) {
    case "offline":
      return n03Credit;
    case "gsi_pale":
      return `出典：国土地理院 / ${n03Credit}`;
    case "openfreemap_dark":
      return `© OpenFreeMap / © OpenStreetMap contributors / ${n03Credit}`;
  }
}

/** 選択されたモードに対応する MapLibre スタイル定義を返す。 */
function resolveBasemapStyle(mode: MapBasemapMode): StyleSpecification | string {
  switch (mode) {
    case "offline":
      return OFFLINE_STYLE;
    case "gsi_pale":
      return GSI_PALE_STYLE;
    case "openfreemap_dark":
      return "https://tiles.openfreemap.org/styles/dark";
  }
}

/**
 * 技術スパイク #3：MapLibre GL JS v6 ＋ 同梱 N03 都道府県ポリゴン動作確認コンポーネント。
 *
 * 04 5.2〜5.3規約および 7.2規約に基づき、既定の完全オフライン描画（N03 47都道府県 6段階色分け＋
 * 訪問スポットピン＋出典クレジット自動刻印）、オンライン背景タイル切替（国土地理院 / OpenFreeMap）、
 * および `preserveDrawingBuffer: true` による静止画キャプチャを検証する。
 */
export function MapLibreSpike({ onSnapshotChange }: MapLibreSpikeProps = {}) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const mapRef = useRef<MapLibreMap | null>(null);
  const n03GeoJsonRef = useRef<FeatureCollection | null>(null);

  const [basemapMode, setBasemapMode] = useState<MapBasemapMode>("offline");
  const basemapModeRef = useRef<MapBasemapMode>(basemapMode);
  basemapModeRef.current = basemapMode;
  const [selectedItem, setSelectedItem] = useState<SelectedMapItem | null>(null);
  const [mapError, setMapError] = useState<string | null>(null);
  const [n03Summary, setN03Summary] = useState<string>("N03 ポリゴン読込中...");
  const [snapshotUrl, setSnapshotUrl] = useState<string | null>(null);

  // 同梱 N03 GeoJSON を同一オリジンから 1 度だけ読込み、静的モック経県値スコアを付与する
  useEffect(() => {
    const controller = new AbortController();

    async function loadN03() {
      try {
        const resp = await fetch("/geo/japan_prefectures_n03.geojson", {
          signal: controller.signal,
        });
        if (!resp.ok) {
          throw new Error(`HTTP ${resp.status}`);
        }
        const raw = (await resp.json()) as FeatureCollection;
        const enriched: FeatureCollection = {
          type: "FeatureCollection",
          features: raw.features.map((feature) => {
            const props = (feature.properties ?? {}) as Record<string, unknown>;
            const prefCode = typeof props.pref_code === "string" ? props.pref_code : "";
            const score = MOCK_KEIKEN_SCORES[prefCode] ?? 0;
            return {
              ...feature,
              properties: {
                ...props,
                keiken_score: score,
              },
            };
          }),
        };
        n03GeoJsonRef.current = enriched;
        setN03Summary(`同梱 N03 読込完了（${enriched.features.length} 都道府県）`);

        // 既に地図インスタンスが初期化済みかつスタイル読込済みなら即座にオーバーレイを反映する
        const map = mapRef.current;
        if (map?.isStyleLoaded()) {
          attachOverlayLayers(map, enriched, basemapModeRef.current === "offline" ? 0.9 : 0.52);
        }
      } catch (err: unknown) {
        if (!controller.signal.aborted) {
          setMapError(`N03 GeoJSON 読込失敗: ${String(err)}`);
        }
      }
    }

    void loadN03();
    return () => {
      controller.abort();
    };
  }, []);

  useEffect(() => {
    const el = containerRef.current;
    if (!el) {
      return;
    }

    setMapError(null);
    let disposed = false;

    const map = new MapLibreMap({
      container: el,
      style: resolveBasemapStyle(basemapMode),
      center: [137.0, 36.2],
      zoom: 4.4,
      attributionControl: false,
      // 次期スパイク #4（HTML/PDF 出力）での canvas.toDataURL() キャプチャを有効化する（v5+ API）
      canvasContextAttributes: {
        preserveDrawingBuffer: true,
        antialias: true,
      },
    });
    mapRef.current = map;

    map.addControl(new NavigationControl({ showCompass: false }), "top-right");

    const applyOverlays = () => {
      if (disposed) {
        return;
      }
      const data = n03GeoJsonRef.current;
      if (data) {
        attachOverlayLayers(map, data, basemapMode === "offline" ? 0.9 : 0.52);
      }
    };

    map.on("style.load", applyOverlays);

    // クリック判定：スポットピンを優先し、ピン外なら都道府県ポリゴンを通知する
    const handleMapClick = (e: MapMouseEvent) => {
      const spotHits = map.getLayer("spike-spots-layer")
        ? map.queryRenderedFeatures(e.point, { layers: ["spike-spots-layer"] })
        : [];
      if (spotHits.length > 0) {
        const props = spotHits[0]?.properties ?? {};
        setSelectedItem({
          kind: "spot",
          summary: `スポットピン：${String(props.name ?? "")} (place_id=${String(props.place_id ?? "")}, pref_code=${String(props.pref_code ?? "")})`,
        });
        return;
      }

      const prefHits = map.getLayer("n03-pref-fill")
        ? map.queryRenderedFeatures(e.point, { layers: ["n03-pref-fill"] })
        : [];
      if (prefHits.length > 0) {
        const props = prefHits[0]?.properties ?? {};
        const score = Number(props.keiken_score ?? 0);
        const label = KEIKEN_LABELS[score] ?? String(score);
        setSelectedItem({
          kind: "prefecture",
          summary: `都道府県：${String(props.pref_name ?? "")} (pref_code=${String(props.pref_code ?? "")}, 経県値=${label})`,
        });
      }
    };
    map.on("click", handleMapClick);

    const handleMouseMove = (e: MapMouseEvent) => {
      const layers = ["spike-spots-layer", "n03-pref-fill"].filter((id) =>
        Boolean(map.getLayer(id)),
      );
      if (layers.length === 0) {
        return;
      }
      const hits = map.queryRenderedFeatures(e.point, { layers });
      map.getCanvas().style.cursor = hits.length > 0 ? "pointer" : "";
    };
    map.on("mousemove", handleMouseMove);

    map.on("error", (ev) => {
      if (!disposed && ev.error) {
        setMapError(`MapLibre 通知: ${ev.error.message}`);
      }
    });

    const resizeObserver = new ResizeObserver(() => {
      if (!disposed) {
        map.resize();
      }
    });
    resizeObserver.observe(el);

    return () => {
      disposed = true;
      resizeObserver.disconnect();
      map.remove();
      mapRef.current = null;
    };
  }, [basemapMode]);

  function handleCaptureCanvas() {
    const map = mapRef.current;
    if (!map) {
      return;
    }
    const dataUrl = map.getCanvas().toDataURL("image/png");
    setSnapshotUrl(dataUrl);
    onSnapshotChange?.({
      dataUrl,
      basemapMode,
      attributionText: getAttributionText(basemapMode),
    });
  }

  return (
    <section className="spike-card">
      <div className="spike-card-header">
        <h2>2. MapLibre GL JS v6 ＋ 同梱 N03 ポリゴン動作確認</h2>
        <div className="spike-controls">
          <label htmlFor="spike-basemap">背景モード:</label>
          <select
            id="spike-basemap"
            value={basemapMode}
            onChange={(e) => setBasemapMode(e.currentTarget.value as MapBasemapMode)}
          >
            <option value="offline">完全オフライン（N03 のみ・既定）</option>
            <option value="gsi_pale">国土地理院タイル（淡色・オンライン）</option>
            <option value="openfreemap_dark">OpenFreeMap（Dark・オンライン）</option>
          </select>
          <button type="button" onClick={handleCaptureCanvas}>
            地図静止画キャプチャ（toDataURL）
          </button>
        </div>
      </div>

      <div className="spike-map-wrapper">
        <div ref={containerRef} className="spike-map-box" />
        {/* 04 5.3規約・screens/01 5.4規約: 使用データソースに応じた出典クレジットを常時自動刻印 */}
        <div className="spike-map-attribution">{getAttributionText(basemapMode)}</div>
      </div>

      <div className="spike-legend">
        {KEIKEN_LABELS.map((label, score) => (
          <span key={label} className="spike-legend-item">
            <span className={`spike-swatch spike-swatch-${score}`} />
            {label}
          </span>
        ))}
        <span className="spike-legend-item">
          <span className="spike-swatch spike-swatch-spot" />
          訪問スポットピン
        </span>
      </div>

      <div className="spike-status">
        <span>{n03Summary}</span>
        <span> / </span>
        {selectedItem ? (
          <strong>{selectedItem.summary}</strong>
        ) : (
          <span>都道府県ポリゴンまたは赤い訪問ピンをクリックして通知を確認できます。</span>
        )}
      </div>

      {mapError && (
        <p role="alert" className="spike-error">
          {mapError}
        </p>
      )}

      {snapshotUrl && (
        <div className="spike-snapshot">
          <p>
            map.getCanvas().toDataURL() キャプチャ結果（PNG / 約{" "}
            {Math.round(snapshotUrl.length / 1024)} KB）:
          </p>
          <img
            src={snapshotUrl}
            alt="MapLibre 地図キャプチャプレビュー"
            className="spike-snapshot-img"
          />
        </div>
      )}
    </section>
  );
}

/** 現在の MapLibre スタイル上へ N03 都道府県コロプレスおよび訪問スポットピンを重畳する。 */
function attachOverlayLayers(
  map: MapLibreMap,
  n03GeoJson: FeatureCollection,
  fillOpacity: number,
): void {
  if (!map.getSource("n03-prefectures")) {
    map.addSource("n03-prefectures", {
      type: "geojson",
      data: n03GeoJson,
    });
  } else {
    const src = map.getSource("n03-prefectures") as GeoJSONSource | undefined;
    src?.setData(n03GeoJson);
  }

  if (!map.getLayer("n03-pref-fill")) {
    map.addLayer({
      id: "n03-pref-fill",
      type: "fill",
      source: "n03-prefectures",
      paint: {
        // 04 7.2規約: 経県値 6段階（0:未踏〜5:居住）のコロプレス配色
        "fill-color": [
          "match",
          ["get", "keiken_score"],
          1,
          "#334155",
          2,
          "#0369a1",
          3,
          "#0284c7",
          4,
          "#38bdf8",
          5,
          "#f59e0b",
          "#1e293b",
        ],
        "fill-opacity": fillOpacity,
      },
    });
  }

  if (!map.getLayer("n03-pref-outline")) {
    map.addLayer({
      id: "n03-pref-outline",
      type: "line",
      source: "n03-prefectures",
      paint: {
        "line-color": "#64748b",
        "line-width": 1,
      },
    });
  }

  if (!map.getSource("spike-spots")) {
    map.addSource("spike-spots", {
      type: "geojson",
      data: MOCK_SPOTS_GEOJSON,
    });
  }

  if (!map.getLayer("spike-spots-layer")) {
    map.addLayer({
      id: "spike-spots-layer",
      type: "circle",
      source: "spike-spots",
      paint: {
        "circle-radius": 6,
        "circle-color": "#ef4444",
        "circle-stroke-color": "#ffffff",
        "circle-stroke-width": 2,
      },
    });
  }
}
