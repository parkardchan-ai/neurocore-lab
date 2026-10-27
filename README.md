# NeuroCore Lab v0.1

可重現的 Rust Spiking Neural Network（SNN）基礎模擬器。此版本實作 Sprint 001／002 的運算核心與驗證流程；R-STDP、Grid World 與學習成效評估尚未實作。它不是 Loihi 2 硬體模擬器，沒有接入 Intel SDK，也不宣稱具備自主思考或學習能力。

## 快速開始

需要 Rust 1.91.1；版本由 `rust-toolchain.toml` 固定。專案無第三方 Rust dependencies，工具鏈安裝完成後可離線編譯。

```sh
cargo test --locked --offline
cargo run --release --locked --offline -- --ticks 20
```

完整驗證：Linux/macOS 執行 `bash scripts/verify.sh`，Windows PowerShell 執行 `./scripts/verify.ps1`。首次使用 rustup 可能需要網路取得指定工具鏈及 rustfmt/clippy。

預設 demo 是三個神經元：`0 --(+1100, delay 2)--> 1 --(+1200, delay 1)--> 2 --(-200, delay 1)--> 0`。每 6 ticks 向神經元 0 注入 1200。20 ticks 的預期結果為 **10 次 spike、1 個尚未送達事件**。模擬只執行 ticks 0–19；終點後的事件不會被偷偷排空。

stdout 是固定 schema 的 JSONL：設定、逐 tick 的 spikes／voltages／pending events、摘要。沒有時間戳記、雜湊隨機順序或隨機種子。預期輸出收錄於 `fixtures/demo-20.jsonl`；測試直接比較完整輸出 bytes。

## 已實作範圍

| 項目 | 行為 |
| --- | --- |
| LIF | 整數電位、相對 resting potential 的漏電、閾值觸發、立即 reset、完整 refractory ticks |
| Synapse | 有號固定權重、穩定 ID、至少 1 tick 延遲，支援平行連線與自連線 |
| Spike Event Router | 依 `(tick, target, source, synapse, sequence)` 全序排序；保留重複事件；容量限制與顯式錯誤 |
| Network | 同 tick 先精確加總輸入，再以 neuron ID 順序更新；發放的 spike 排入未來 tick；失敗整個 tick 回復 |
| 驗證 | 單元測試、CLI 整合測試、人工推導 golden trace、debug/release、Clippy、ARM64 CI 配置 |
| 部署 | 多階段 Docker、無公開 ports、停用容器網路、非 root、唯讀檔案系統、CPU／memory／PID 限制 |

目前採單執行緒參考實作；每 tick 複製狀態以確保失敗時回復，不適合作為大型網路的效能基準。queue 上限限制的是事件數；任意大型模型的記憶體使用量仍須另行測量。

## 交付與驗證狀態

請以 [驗證紀錄](docs/VALIDATION.md) 區分實際跑過的測試、交叉編譯結果與尚未執行的 ARM64／Docker／VPS 驗證。配置了 CI 不代表 CI 已執行。

- [運算規格與邊界](docs/ARCHITECTURE.md)
- [部署與隔離驗證](docs/DEPLOYMENT.md)
- [後續 R-STDP、Grid World 與評估計畫](docs/ROADMAP.md)
- [來源查核](docs/PROVENANCE.md)

本次僅準備本機 repository 與部署流程；沒有連線 OCI VPS，沒有修改 WireGuard、Coolify、Traefik、防火牆或既有容器。
