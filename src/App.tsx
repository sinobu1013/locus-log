import { useEffect, useState } from "react";
import "./App.css";
import {
  commands,
  type SpikeEchoResponse_Serialize,
  type SpikeError_Serialize,
  type SpikeMediaDescriptor,
  type SpikeMediaKind,
} from "./ipc/bindings";
import { EChartsSpike, renderWhiteReportEChartsDataUrl } from "./spike/EChartsSpike";
import { ExportSpike } from "./spike/ExportSpike";
import { type MapCaptureSnapshot, MapLibreSpike } from "./spike/MapLibreSpike";

/** カスタムプロトコル（`locusmedia`）の Windows WebView2 オリジン。 */
const MEDIA_PROTOCOL_ORIGIN = "http://locusmedia.localhost";

/** 検証画面の切替タブ種別。 */
type SpikeTab = "spike4" | "spike3" | "spike2";

/**
 * 論理メディア識別子からカスタムプロトコル配信 URL を組み立てる。
 *
 * 03 2.3規約に従い、フロントエンドでは実ファイルパスを扱わず `media_id` のみを受け渡す。
 *
 * @param mediaId Rust 側が払い出した論理メディア ID
 * @returns WebView2 向けカスタムプロトコル URL
 */
export function buildMediaUrl(mediaId: string): string {
  return `${MEDIA_PROTOCOL_ORIGIN}/${encodeURIComponent(mediaId)}`;
}

/**
 * 構造化エラー `SpikeError` の `code` に基づきユーザー向け日本語メッセージを解決する。
 *
 * 06 4.2規約に従い、エラー文字列の部分一致ではなく `error.code` のみを分岐基準とする。
 */
function formatSpikeError(error: SpikeError_Serialize): string {
  switch (error.code) {
    case "ValidationFailed":
      return `入力エラー (${error.message_key})`;
    case "NotFound":
      return `対象が見つかりません (${error.message_key})`;
    case "ExportFailed":
      return `出力エラー (${error.message_key})`;
    case "Timeout":
      return `タイムアウト (${error.message_key})`;
    case "Internal":
      return `内部エラー (${error.message_key})`;
  }
}

/**
 * 技術スパイク #2 の検証パネル（`tauri-specta` 型付き IPC・`locusmedia` カスタムプロトコル配信）。
 */
function Spike2Panel() {
  const [title, setTitle] = useState("函館の夜景ドライブ");
  const [ratingInput, setRatingInput] = useState("4.5");
  const [sampleCount, setSampleCount] = useState(21);
  const [preferKind, setPreferKind] = useState<SpikeMediaKind>("image_png");

  const [echoResult, setEchoResult] = useState<SpikeEchoResponse_Serialize | null>(null);
  const [echoError, setEchoError] = useState<string | null>(null);
  const [mediaList, setMediaList] = useState<SpikeMediaDescriptor[]>([]);
  const [rangeLog, setRangeLog] = useState<string>("未実行");

  useEffect(() => {
    let active = true;
    commands
      .spikeListMockMedia()
      .then((list) => {
        if (active) {
          setMediaList(list);
        }
      })
      .catch((err: unknown) => {
        if (active) {
          setEchoError(`モック一覧取得失敗: ${String(err)}`);
        }
      });
    return () => {
      active = false;
    };
  }, []);

  async function runEcho(overrideTitle?: string) {
    setEchoError(null);
    const trimmedRating = ratingInput.trim();
    const parsedRating = trimmedRating === "" ? null : Number(trimmedRating);
    const res = await commands.spikeEchoDto({
      title: overrideTitle ?? title,
      rating: parsedRating,
      sample_count: sampleCount,
      prefer_kind: preferKind,
    });

    if (res.status === "ok") {
      setEchoResult(res.data);
    } else {
      setEchoResult(null);
      setEchoError(formatSpikeError(res.error));
    }
  }

  async function testRangeValid() {
    try {
      const resp = await fetch(buildMediaUrl("sample_pdf"), {
        headers: { Range: "bytes=0-63" },
      });
      const buf = await resp.arrayBuffer();
      const headText = new TextDecoder().decode(buf.slice(0, 16));
      setRangeLog(
        `Valid Range -> status=${resp.status}, Content-Range=${resp.headers.get("Content-Range")}, Accept-Ranges=${resp.headers.get("Accept-Ranges")}, Content-Length=${resp.headers.get("Content-Length")}, bytes=${buf.byteLength}, head=${JSON.stringify(headText)}`,
      );
    } catch (err: unknown) {
      setRangeLog(`Valid Range ERROR -> ${String(err)}`);
    }
  }

  async function testRangeInvalid() {
    try {
      const resp = await fetch(buildMediaUrl("sample_pdf"), {
        headers: { Range: "bytes=999999-" },
      });
      setRangeLog(
        `Invalid Range -> status=${resp.status}, Content-Range=${resp.headers.get("Content-Range")}`,
      );
    } catch (err: unknown) {
      setRangeLog(`Invalid Range ERROR -> ${String(err)}`);
    }
  }

  async function testTraversalReject() {
    try {
      const resp = await fetch(`${MEDIA_PROTOCOL_ORIGIN}/%2e%2e`);
      setRangeLog(`Traversal Reject -> status=${resp.status}`);
    } catch (err: unknown) {
      setRangeLog(`Traversal Reject ERROR -> ${String(err)}`);
    }
  }

  return (
    <div className="spike-stack">
      <section className="spike-card">
        <h2>1. tauri-specta 型付き IPC 検証</h2>
        <div className="row">
          <label htmlFor="spike-title">タイトル</label>
          <input id="spike-title" value={title} onChange={(e) => setTitle(e.currentTarget.value)} />
          <label htmlFor="spike-rating">評価</label>
          <input
            id="spike-rating"
            value={ratingInput}
            onChange={(e) => setRatingInput(e.currentTarget.value)}
          />
          <label htmlFor="spike-count">件数</label>
          <input
            id="spike-count"
            type="number"
            value={sampleCount}
            onChange={(e) => setSampleCount(Number(e.currentTarget.value))}
          />
          <label htmlFor="spike-kind">種別</label>
          <select
            id="spike-kind"
            value={preferKind}
            onChange={(e) => setPreferKind(e.currentTarget.value as SpikeMediaKind)}
          >
            <option value="image_png">image_png</option>
            <option value="image_svg">image_svg</option>
            <option value="pdf">pdf</option>
          </select>
        </div>
        <div className="row">
          <button type="button" onClick={() => void runEcho()}>
            正常送信テスト
          </button>
          <button type="button" onClick={() => void runEcho("   ")}>
            構造化エラー検証（空タイトル）
          </button>
        </div>
        {echoResult && (
          <p className="spike-status">
            OK: {echoResult.normalized_title} / doubled={echoResult.doubled_count} / media_id=
            {echoResult.selected_media.media_id} ({echoResult.selected_media.byte_size} bytes)
          </p>
        )}
        {echoError && (
          <p role="alert" className="spike-error">
            {echoError}
          </p>
        )}
        <p className="spike-status">
          モック一覧: {mediaList.map((m) => `${m.media_id}(${m.byte_size}B)`).join(", ")}
        </p>
      </section>

      <section className="spike-card">
        <h2>2. カスタムプロトコル（locusmedia）配信検証</h2>
        <div className="row">
          <img
            src={buildMediaUrl("sample_png")}
            alt="カスタムプロトコル PNG テスト画像"
            width={64}
            height={64}
          />
          <img
            src={buildMediaUrl("sample_svg")}
            alt="カスタムプロトコル SVG テスト画像"
            width={240}
            height={80}
          />
        </div>
        <div className="spike-pdf-frame">
          <iframe
            title="カスタムプロトコル PDF プレビュー"
            src={buildMediaUrl("sample_pdf")}
            width={640}
            height={240}
          />
        </div>
      </section>

      <section className="spike-card">
        <h2>3. fetch Range / 不正要求検証</h2>
        <div className="row">
          <button type="button" onClick={() => void testRangeValid()}>
            Range: bytes=0-63（期待 206）
          </button>
          <button type="button" onClick={() => void testRangeInvalid()}>
            不正 Range（期待 416）
          </button>
          <button type="button" onClick={() => void testTraversalReject()}>
            パストラバーサル（期待 400）
          </button>
        </div>
        <pre className="spike-pre">{rangeLog}</pre>
      </section>
    </div>
  );
}

/**
 * LocusLog Phase 1 技術スパイク実機確認用メイン画面。
 *
 * タブ切替により、技術スパイク #4（単一自己完結 HTML / WebView2 サイレント PDF 出力）、
 * 技術スパイク #3（Apache ECharts 6 / MapLibre GL JS v6 ＋ 同梱 N03 ポリゴン）、
 * および技術スパイク #2（型付き IPC・`locusmedia` カスタムプロトコル配信）を
 * WebView2 上で非破壊に検証できる構成とする。
 */
function App() {
  const [activeTab, setActiveTab] = useState<SpikeTab>("spike3");
  const [echartsWhitePngUrl, setEchartsWhitePngUrl] = useState<string | null>(null);
  const [mapSnapshot, setMapSnapshot] = useState<MapCaptureSnapshot | null>(null);

  function handleDirectWhiteEChartsCapture() {
    setEchartsWhitePngUrl(renderWhiteReportEChartsDataUrl());
  }

  return (
    <main className="container">
      <header className="spike-header">
        <h1>LocusLog 技術スパイク検証画面</h1>
        <nav className="spike-tabs" aria-label="技術スパイク切替">
          <button
            type="button"
            className={activeTab === "spike4" ? "spike-tab spike-tab-active" : "spike-tab"}
            onClick={() => setActiveTab("spike4")}
          >
            技術スパイク #4（HTML / PDF 出力）
          </button>
          <button
            type="button"
            className={activeTab === "spike3" ? "spike-tab spike-tab-active" : "spike-tab"}
            onClick={() => setActiveTab("spike3")}
          >
            技術スパイク #3（ECharts / MapLibre）
          </button>
          <button
            type="button"
            className={activeTab === "spike2" ? "spike-tab spike-tab-active" : "spike-tab"}
            onClick={() => setActiveTab("spike2")}
          >
            技術スパイク #2（IPC / カスタムプロトコル）
          </button>
        </nav>
      </header>

      {activeTab === "spike4" ? (
        <ExportSpike
          echartsWhitePngUrl={echartsWhitePngUrl}
          mapSnapshot={mapSnapshot}
          onCaptureWhiteECharts={handleDirectWhiteEChartsCapture}
        />
      ) : activeTab === "spike3" ? (
        <div className="spike-stack">
          <EChartsSpike onReportSnapshotChange={setEchartsWhitePngUrl} />
          <MapLibreSpike onSnapshotChange={setMapSnapshot} />
        </div>
      ) : (
        <Spike2Panel />
      )}
    </main>
  );
}

export default App;
