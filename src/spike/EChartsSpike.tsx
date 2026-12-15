import { ScatterChart, type ScatterSeriesOption } from "echarts/charts";
import {
  GridComponent,
  type GridComponentOption,
  TitleComponent,
  type TitleComponentOption,
  TooltipComponent,
  type TooltipComponentOption,
} from "echarts/components";
import * as echarts from "echarts/core";
import { CanvasRenderer } from "echarts/renderers";
import { useEffect, useRef, useState } from "react";

echarts.use([ScatterChart, GridComponent, TitleComponent, TooltipComponent, CanvasRenderer]);

type ScatterOption = echarts.ComposeOption<
  ScatterSeriesOption | GridComponentOption | TitleComponentOption | TooltipComponentOption
>;

/** 散布図検証用の静的モックイベントデータ（MVVM 境界順守のため統計計算は行わない）。 */
interface MockScatterEvent {
  event_id: string;
  title: string;
  cost_jpy: number;
  overall_rating: number;
  category: string;
}

const MOCK_SCATTER_EVENTS: readonly MockScatterEvent[] = [
  {
    event_id: "evt-01",
    title: "近所の珈琲ロースタリー",
    cost_jpy: 1200,
    overall_rating: 4.0,
    category: "カフェ",
  },
  {
    event_id: "evt-02",
    title: "映画レイトショー鑑賞",
    cost_jpy: 2400,
    overall_rating: 4.5,
    category: "映画",
  },
  {
    event_id: "evt-03",
    title: "鎌倉あじさい日帰り散歩",
    cost_jpy: 6800,
    overall_rating: 4.5,
    category: "お出かけ",
  },
  {
    event_id: "evt-04",
    title: "雨のアウトレット買物",
    cost_jpy: 18500,
    overall_rating: 2.5,
    category: "買物",
  },
  {
    event_id: "evt-05",
    title: "箱根温泉 1泊2日",
    cost_jpy: 34000,
    overall_rating: 4.5,
    category: "旅行",
  },
  {
    event_id: "evt-06",
    title: "京都紅葉めぐり 2泊3日",
    cost_jpy: 48500,
    overall_rating: 5.0,
    category: "旅行",
  },
  {
    event_id: "evt-07",
    title: "札幌・小樽グルメ旅",
    cost_jpy: 62000,
    overall_rating: 5.0,
    category: "旅行",
  },
  {
    event_id: "evt-08",
    title: "展示会＆科学館めぐり",
    cost_jpy: 4200,
    overall_rating: 3.5,
    category: "お出かけ",
  },
];

/** 散布図描画テーマ（画面表示用ダーク／レポート出力用白地ライト）。 */
type ScatterTheme = "dark" | "light";

/** テーマに応じた Apache ECharts 散布図オプションを生成する。 */
function buildScatterOption(theme: ScatterTheme, useRichTextTooltip: boolean): ScatterOption {
  const isLight = theme === "light";
  return {
    backgroundColor: isLight ? "#ffffff" : "#0f172a",
    animation: false,
    title: {
      text: "費用 × 総合満足度（静的モック散布図）",
      subtext: isLight
        ? "白地レポート出力用（オフスクリーン描画・高解像度 2x PNG）"
        : "データ点クリックで event_id を通知（ドリルダウン導線検証）",
      left: 16,
      top: 10,
      textStyle: { color: isLight ? "#0f172a" : "#f8fafc", fontSize: 15, fontWeight: 600 },
      subtextStyle: { color: isLight ? "#475569" : "#94a3b8", fontSize: 12 },
    },
    grid: { left: 64, right: 28, top: 68, bottom: 48 },
    tooltip: {
      trigger: "item",
      renderMode: useRichTextTooltip ? "richText" : "html",
      backgroundColor: isLight ? "#ffffff" : "#1e293b",
      borderColor: isLight ? "#cbd5e1" : "#334155",
      textStyle: { color: isLight ? "#0f172a" : "#f8fafc", fontSize: 12 },
      formatter: (params) => {
        const item = Array.isArray(params) ? params[0] : params;
        const idx = item?.dataIndex;
        if (typeof idx !== "number") {
          return "";
        }
        const ev = MOCK_SCATTER_EVENTS[idx];
        if (!ev) {
          return "";
        }
        return `${ev.title}\n費用: ¥${ev.cost_jpy.toLocaleString("ja-JP")} / 満足度: ${ev.overall_rating.toFixed(1)}\nカテゴリ: ${ev.category} (${ev.event_id})`;
      },
    },
    xAxis: {
      type: "value",
      name: "総費用 (JPY)",
      nameLocation: "middle",
      nameGap: 30,
      nameTextStyle: { color: isLight ? "#334155" : "#cbd5e1" },
      axisLabel: { color: isLight ? "#475569" : "#94a3b8" },
      axisLine: { lineStyle: { color: isLight ? "#94a3b8" : "#475569" } },
      splitLine: { lineStyle: { color: isLight ? "#e2e8f0" : "#1e293b" } },
    },
    yAxis: {
      type: "value",
      name: "満足度",
      min: 1.0,
      max: 5.2,
      nameTextStyle: { color: isLight ? "#334155" : "#cbd5e1" },
      axisLabel: { color: isLight ? "#475569" : "#94a3b8" },
      axisLine: { lineStyle: { color: isLight ? "#94a3b8" : "#475569" } },
      splitLine: { lineStyle: { color: isLight ? "#e2e8f0" : "#1e293b" } },
    },
    series: [
      {
        name: "イベント記録",
        type: "scatter",
        symbolSize: 14,
        itemStyle: {
          color: isLight ? "#0284c7" : "#38bdf8",
          borderColor: isLight ? "#ffffff" : "#e0f2fe",
          borderWidth: 1.5,
        },
        emphasis: {
          scale: 1.4,
          itemStyle: { color: "#f59e0b" },
        },
        data: MOCK_SCATTER_EVENTS.map((ev) => [ev.cost_jpy, ev.overall_rating]),
      },
    ],
  };
}

/**
 * 画面表示中のダークテーマチャートへ一切触れず、一時オフスクリーン要素へ白地基準で描画して
 * レポート出力用 PNG Data URL を生成する。
 *
 * @returns 白背景・濃色文字の PNG Data URL（`pixelRatio: 2`）
 */
export function renderWhiteReportEChartsDataUrl(): string {
  const offscreenContainer = document.createElement("div");
  const offscreenChart = echarts.init(offscreenContainer, undefined, {
    renderer: "canvas",
    width: 920,
    height: 420,
  });
  try {
    offscreenChart.setOption(buildScatterOption("light", true));
    return offscreenChart.getDataURL({
      type: "png",
      pixelRatio: 2,
      backgroundColor: "#ffffff",
    });
  } finally {
    if (!offscreenChart.isDisposed()) {
      offscreenChart.dispose();
    }
  }
}

/** `EChartsSpike` コンポーネントの公開 Props。 */
export interface EChartsSpikeProps {
  /** 白地レポート用 PNG（オフスクリーン生成）が更新された際に呼び出される通知コールバック。 */
  onReportSnapshotChange?: (dataUrl: string) => void;
}

/**
 * 技術スパイク #3：Apache ECharts（素の `echarts/core` ＋ React Hook）動作確認コンポーネント。
 *
 * 04 5.1規約および 04 7.3規約（散布図ドリルダウン）に基づき、ダークテーマ散布図の描画・
 * ツールチップ・点クリックによる `event_id` 通知・`ResizeObserver` 追従・
 * `chart.getDataURL()` による静止画書き出しおよび白地レポート用オフスクリーン出力を検証する。
 */
export function EChartsSpike({ onReportSnapshotChange }: EChartsSpikeProps = {}) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const chartRef = useRef<echarts.ECharts | null>(null);

  const [selectedEvent, setSelectedEvent] = useState<MockScatterEvent | null>(null);
  const [useRichTextTooltip, setUseRichTextTooltip] = useState(false);
  const [snapshotUrl, setSnapshotUrl] = useState<string | null>(null);
  const [whiteSnapshotUrl, setWhiteSnapshotUrl] = useState<string | null>(null);

  useEffect(() => {
    const el = containerRef.current;
    if (!el) {
      return;
    }

    // 外部ラッパーを使わず素の ECharts インスタンスを生成する（React 19 StrictMode 安全管理）
    const chart = echarts.init(el, undefined, { renderer: "canvas" });
    chartRef.current = chart;

    chart.setOption(buildScatterOption("dark", useRichTextTooltip));

    const handleClick = (params: { dataIndex?: number }) => {
      if (typeof params.dataIndex === "number") {
        const clicked = MOCK_SCATTER_EVENTS[params.dataIndex] ?? null;
        setSelectedEvent(clicked);
      }
    };
    chart.on("click", handleClick);

    const resizeObserver = new ResizeObserver(() => {
      if (!chart.isDisposed()) {
        chart.resize();
      }
    });
    resizeObserver.observe(el);

    return () => {
      resizeObserver.disconnect();
      chart.off("click", handleClick);
      if (!chart.isDisposed()) {
        chart.dispose();
      }
      chartRef.current = null;
    };
  }, [useRichTextTooltip]);

  function handleExportDataUrl() {
    const chart = chartRef.current;
    if (!chart || chart.isDisposed()) {
      return;
    }
    const dataUrl = chart.getDataURL({
      type: "png",
      pixelRatio: 2,
      backgroundColor: "#0f172a",
    });
    setSnapshotUrl(dataUrl);
  }

  function handleExportWhiteReportDataUrl() {
    const dataUrl = renderWhiteReportEChartsDataUrl();
    setWhiteSnapshotUrl(dataUrl);
    onReportSnapshotChange?.(dataUrl);
  }

  return (
    <section className="spike-card">
      <div className="spike-card-header">
        <h2>1. Apache ECharts 6 動作確認（素の React Hook）</h2>
        <div className="spike-controls">
          <label className="spike-checkbox">
            <input
              type="checkbox"
              checked={useRichTextTooltip}
              onChange={(e) => setUseRichTextTooltip(e.currentTarget.checked)}
            />
            Tooltip を Canvas 内 richText 描画へ切替（inline style 不使用）
          </label>
          <button type="button" onClick={handleExportDataUrl}>
            PNG 静止画書き出し（getDataURL）
          </button>
          <button type="button" onClick={handleExportWhiteReportDataUrl}>
            白地レポート用 PNG 書き出し（オフスクリーン）
          </button>
        </div>
      </div>

      <div ref={containerRef} className="spike-chart-box" />

      <div className="spike-status">
        {selectedEvent ? (
          <span>
            選択中イベント（ドリルダウン対象）：
            <strong>{selectedEvent.event_id}</strong> / {selectedEvent.title}（¥
            {selectedEvent.cost_jpy.toLocaleString("ja-JP")}・満足度{" "}
            {selectedEvent.overall_rating.toFixed(1)}）
          </span>
        ) : (
          <span>
            散布図のデータ点をクリックすると <code>event_id</code> 連携結果を表示します。
          </span>
        )}
      </div>

      {snapshotUrl && (
        <div className="spike-snapshot">
          <p>
            getDataURL() 書き出し結果（ダーク PNG / 約 {Math.round(snapshotUrl.length / 1024)} KB）:
          </p>
          <img
            src={snapshotUrl}
            alt="ECharts PNG 書き出しプレビュー"
            className="spike-snapshot-img"
          />
        </div>
      )}

      {whiteSnapshotUrl && (
        <div className="spike-snapshot">
          <p>
            白地レポート用オフスクリーン書き出し結果（白背景 PNG / 約{" "}
            {Math.round(whiteSnapshotUrl.length / 1024)} KB・スパイク #4 へ連携済）:
          </p>
          <img
            src={whiteSnapshotUrl}
            alt="ECharts 白地レポート用 PNG 書き出しプレビュー"
            className="spike-snapshot-img"
          />
        </div>
      )}
    </section>
  );
}
