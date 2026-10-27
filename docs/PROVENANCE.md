# 來源查核（2026-10-27，Asia/Hong_Kong）

## 既有對話與 ZIP

已讀取使用者指定的 ChatGPT 對話 `6adfb6f4-d2d4-83e9-93e5-19fe07764887`（「Loihi 2模擬架構」）。工具回傳的 assistant 內容仍是 content-reference 佔位符，沒有可讀出的 Sprint 規格；attachments 為空。

對 `Documents/Codex` 的檔名搜尋沒有找到既有 ZIP，或名稱含 NeuroCore、Loihi、Sprint 的交付檔。本版由本次明確需求重新建立，**沒有聲稱讀取、沿用或修復不可取得的 Sprint 001 ZIP**。若日後取得原始 ZIP，應先比對差異再導入。

## GitHub 搜尋

連接帳號 `parkardchan-ai` 的工具列出 5 個可存取 repositories。已搜尋其可存取安裝範圍的 NeuroCore、Loihi、snn，以及帳號範圍 NeuroCore repository 與 NeuroCore／Loihi 程式碼，未找到本專案。這不是對所有私人／未授權 repositories 的全域不存在聲明。

已唯讀查看 [oracle-tokyo-vps-notes README](https://github.com/parkardchan-ai/oracle-tokyo-vps-notes/blob/main/README.md)，確認筆記記錄了 Ubuntu ARM64、Docker、WireGuard、Coolify 等背景；未即時連線驗證主機狀態。本交付不包含該主機的憑證、IP 或秘密設定。

本機專案沒有設定 GitHub remote、沒有推送或新建遠端 repository，也沒有對其他 repositories 建立 PR。

## 技術參考

- [Rust 1.91.1 官方發布](https://blog.rust-lang.org/2025/11/10/Rust-1.91.1/)：本次固定的編譯器版本，並非宣稱為目前最新版。
- [Rust Linux ARM64 GNU target](https://doc.rust-lang.org/rustc/platform-support/aarch64-unknown-linux-gnu.html) 與 [musl target](https://doc.rust-lang.org/rustc/platform-support/aarch64-unknown-linux-musl.html)：交叉編譯與目標平台說明。
- [Docker Compose service 規格](https://docs.docker.com/reference/compose-file/services/)：network_mode、cpus、mem_limit、pids_limit 等設定。
- [GitHub hosted runners](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)：CI 指定 x86_64 與 ARM64 原生 runner。

本版數值模型、tick 順序與驗收標準是本專案的明確設計選擇；不宣稱 Intel Loihi 2 的硬體位元相容性或效能。
