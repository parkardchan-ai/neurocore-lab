# 驗證證據

- `final-commands.txt`：前次最終驗證的環境、命令、退出碼及限制。
- `final-verify-ps1.txt`：debug/release 各 23 個測試、格式、Clippy、golden trace／重播的原始輸出。
- `final-arm64-gnu-check.txt`：ARM64 GNU 編譯檢查，非執行測試。
- `final-arm64-musl-build.txt` 與 `final-arm64-elf-inspection.json`：交叉編譯及執行檔格式／摘要。
- `final-compose-rendered.json`：Compose 解析結果，非容器執行證據。
- `final-bash-syntax.txt`：包含初次 Windows 啟動失敗的診斷；成功重試的退出碼見 commands 紀錄。只有語法檢查。
- `demo-20.actual.jsonl`：接續交付整理時重新執行 Windows release binary 的 stdout，已與 fixture 完整比對。

日誌保留原始本機路徑與環境警告。ARM64 原生執行、Docker runtime、GitHub CI、OCI 部署均尚未執行。
