# v0.1 驗證紀錄

日期：2026-10-27（Asia/Hong_Kong）。下列「通過」代表本次實際執行；未執行項目另列，不從配置檔推論為成功。

## 已執行

環境：Windows x86_64；`rustc 1.91.1 (ed61e7d7e 2025-11-07)`，host target `x86_64-pc-windows-gnu`，LLVM 21.1.2。Rust 安裝於本次工作目錄，不修改全域 PATH 或系統服務。

| 驗證 | 結果／範圍 |
| --- | --- |
| `scripts/verify.ps1` | 完整流程成功，退出碼 0 |
| `cargo fmt --all -- --check` | 通過 |
| `cargo clippy --locked --offline --all-targets -- -D warnings` | 通過 |
| `cargo test --locked --offline` | **23/23 通過**：20 個核心單元測試、3 個 CLI 整合測試 |
| `cargo test --release --locked --offline` | **23/23 通過**，同一組測試 |
| release demo 與重播 | 兩次 20 ticks 輸出符合人工推導的 golden fixture；CLI 測試另逐 byte 比對 |
| ARM64 GNU `cargo check --all-targets` | 通過；編譯檢查，沒有連結或執行 ARM64 GNU 程式 |
| ARM64 musl release build | 成功交叉編譯並連結 Linux ARM64 靜態 executable；沒有執行 |
| Docker Compose v2.40.3 `config --quiet` | 成功解析與驗證 Compose 設定；沒有 Docker Engine |
| Bash `-n` | 兩個 Bash 腳本語法檢查通過；不是執行流程驗證 |

核心案例涵蓋漏電、閾值恰好相等、reset、不應期、負電位截斷、極端輸入、非法設定、延遲傳遞、抑制回饋、先加總後判閾值、拓撲重排重播、正延遲自連線、queue overflow 完整回復、時間／sequence 邊界及 CLI 非法參數。

原始最終測試輸出保存在 [verification](../verification/)；交付檔案清單與摘要保存在 ZIP 旁的 release manifest。`fixtures/demo-20.jsonl` 是預期值，實際 demo 輸出另存於 verification，不能把預期值冒充執行證據。

本次接續完成日誌整理，重新執行 Windows release demo 並核對完整輸出；沒有重跑或改寫先前測試結果。Bash 原始日誌包含首次啟動失敗的診斷，成功重試的退出碼記於 `verification/final-commands.txt`。

ARM64 交付檔 `artifacts/neurocore-lab-linux-arm64` 為 626,112 bytes，ELF64／AArch64，未含 PT_INTERP／PT_DYNAMIC。SHA-256：

```text
e6c3b393ffa3adb6f4bad85167f9b2eb64d90b2ffa99a95ef115bf03133d5994
```

可從專案根目錄執行 `sha256sum -c artifacts/SHA256SUMS`。檔案完整性檢查不能代替 ARM64 執行測試。

## 尚未執行

- Linux ARM64 原生執行與測試（需要 ARM64 CI runner／測試機）。
- Docker image build、container 執行、實際 cgroup 資源限制與安全設定驗證。
- Linux/macOS 上的 `scripts/verify.sh` 完整流程。
- GitHub Actions：工作流程已準備，沒有推送到遠端，沒有 CI run URL。
- OCI VPS 部署、SSH 登入或任何主機變更。
- R-STDP、Grid World、學習評估：只有規劃，尚無相關程式或實驗結果。

Sprint 001 核心已通過本機驗證；Sprint 002 網路整合、trace、測試與部署配置已完成，但 **原生 ARM64 及容器 runtime gates 仍待驗證**，不標示為全部完成。

## 環境差異與重現

初次 release build 在 Windows 暫存目錄出現 archive rename `Access denied`；將該次命令的 TEMP／TMP 指向工作目錄後，同一份程式與 release 設定成功執行。最終 GNU ARM64 檢查曾顯示 incremental cache 無法 hard-link 而改用 copy 的環境警告，命令仍成功；這不是 ARM64 執行結果。

建置紀錄中的 task-local 環境為：

```text
CARGO_HOME=<workspace>/work/rust-cargo
RUSTUP_HOME=<workspace>/work/rust-toolchains
CARGO_TARGET_DIR=<workspace>/work/toolchain-target
TEMP=<workspace>/work/toolchain-temp
TMP=<workspace>/work/toolchain-temp
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld
```

一般安裝 Rust 的使用者不需沿用以上工作目錄路徑；在 repository 執行 verify 腳本即可。交叉編譯流程見 [DEPLOYMENT.md](DEPLOYMENT.md)。版本固定用於重現，不宣稱為最新版。ARM64 支援背景參照 [Rust 官方 GNU target](https://doc.rust-lang.org/rustc/platform-support/aarch64-unknown-linux-gnu.html) 與 [musl target](https://doc.rust-lang.org/rustc/platform-support/aarch64-unknown-linux-musl.html)。
