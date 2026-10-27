# 部署與驗證流程

本文件是待執行流程，不是部署成功紀錄。實際已執行項目請看本次驗證報告。v0.1 是有限 tick 的命令列模擬器，正常完成後結束，沒有 HTTP 服務、常駐排程或健康檢查端點。

## 隔離範圍

專案以獨立 Compose project `neurocore-lab-v01` 執行。Compose 沒有 ports、host network、host mount、Docker socket、特權模式或外部網路；設定 `network_mode: none`。不接入 Coolify 的網路，並設定 `traefik.enable: false`。不需要修改 WireGuard、Coolify、Traefik、主機防火牆或 OCI security list。

執行限制為 0.5 CPU、128 MiB RAM、記憶體加 swap 合計 128 MiB、32 PIDs。容器使用 UID/GID 65532、唯讀根目錄、移除全部 capabilities、禁止取得新權限；不自動重新啟動。日誌限制為每份 1 MiB、最多 2 份。這些設定以 [Docker Compose service specification](https://docs.docker.com/reference/compose-file/services/) 為依據。

**執行限制不限制 Docker build。** 在共用 VPS 上，先於 CI 或其他建置機產生 ARM64 image，再載入／拉取。資源限制是否被核心採用，必須執行下方 `verify-container.sh`；只看 YAML 不算驗證。

## 本機 Rust 驗證

先安裝 `rust-toolchain.toml` 指定的 Rust 1.91.1（含 rustfmt、clippy），在 repo 根目錄執行：

```sh
bash scripts/verify.sh
```

Windows PowerShell：

```powershell
.\scripts\verify.ps1
```

腳本驗證格式、lint、debug/release 單元測試，以及 20 ticks 的 golden trace 與兩次重播。Rust crate 沒有第三方依賴，Cargo 操作使用 `--locked --offline`；第一次取得 Rust 工具鏈／Docker base images 仍需要網路。

## 原生 ARM64 CI

`.github/workflows/ci.yml` 包含 `ubuntu-24.04` 與 `ubuntu-24.04-arm`，每個 job 先檢查 `uname -m`，再跑 Rust 與容器驗證。ARM64 job 成功且保留日誌，才可宣稱原生 Linux ARM64 已實測。

GitHub 目前將 `ubuntu-24.04-arm` 列為 ARM64 runner，並已支援 private repositories；仍需該帳號開啟 Actions 且有可用額度。[GitHub runner reference](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)、[private ARM64 availability](https://github.blog/changelog/2026-01-29-arm64-standard-runners-are-now-available-in-private-repositories/)。不要把工作流程檔存在誤寫成 CI 已通過。

## 建置並取得可交付 image

在 ARM64 Linux 建置機的 repo 根目錄執行：

```sh
uname -m
docker compose version
docker compose -p neurocore-lab-v01-build build
bash scripts/verify-container.sh
mkdir -p artifacts
docker image inspect neurocore-lab:0.1.0 --format '{{.Os}}/{{.Architecture}} {{.Id}}'
docker image save -o artifacts/neurocore-lab-0.1.0-arm64.tar neurocore-lab:0.1.0
sha256sum artifacts/neurocore-lab-0.1.0-arm64.tar > artifacts/neurocore-lab-0.1.0-arm64.tar.sha256
```

應看到 `aarch64` 與 `linux/arm64`。Dockerfile 在 build stage 執行測試與 release build，runtime 只複製執行檔。Rust base image 固定版本；Debian/Rust 的版本 tag 仍可變，正式 release 應記錄解析後 image digest、Git commit 與工具鏈資訊。

若建置機為 x86_64 且已配置 Buildx/QEMU，可使用下列方式產生 ARM64 image。這是模擬執行，**不能取代原生 ARM64 測試**：

```sh
docker buildx build --platform linux/arm64 --load -t neurocore-lab:0.1.0 .
```

本流程不代為安裝模擬器、不修改 Docker daemon；未具備 Buildx/QEMU 時改用原生 ARM64 runner。

## 可選：直接執行 ARM64 binary

本版的靜態 musl executable 可在有 Rust 1.91.1 的建置機交叉編譯；下列流程只建立檔案，不執行 ARM64 程式：

```sh
rustup target add --toolchain 1.91.1 aarch64-unknown-linux-musl
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release --locked --offline --target aarch64-unknown-linux-musl
mkdir -p artifacts
cp target/aarch64-unknown-linux-musl/release/neurocore-lab artifacts/neurocore-lab-linux-arm64
sha256sum artifacts/neurocore-lab-linux-arm64
```

若交付包含 `artifacts/neurocore-lab-linux-arm64`（Linux ARM64 musl binary），可在已授權的 ARM64 Linux 測試機核對 SHA-256 後直接執行，不需要新增常駐服務。交叉編譯成功不表示已在 ARM64 執行。部署前應比對交付的 checksum；下列第一行只顯示本機檔案摘要，必須與驗證報告中的可信值比較。

```sh
uname -m
sha256sum artifacts/neurocore-lab-linux-arm64
chmod u+x artifacts/neurocore-lab-linux-arm64
artifacts/neurocore-lab-linux-arm64 --ticks 20 > /tmp/neurocore-lab-demo-20.jsonl
diff -u fixtures/demo-20.jsonl /tmp/neurocore-lab-demo-20.jsonl
```

這個直接執行方式沒有 Compose 的 CPU／RAM／PID 限制；共用 VPS 優先使用受限容器。若此 binary 尚未交付，勿把以上指令當作已完成的測試。

## 已獲授權登入目標主機後

目前沒有執行 SSH 或 VPS 變更。取得登入權限後，把 repo 與 image archive 傳到新的獨立目錄，先閱讀工作目錄內容，再執行以下步驟。檔案傳輸方式由既有維運方式決定，勿把 private key 放入 repo。

```sh
uname -m
docker compose version
sha256sum -c artifacts/neurocore-lab-0.1.0-arm64.tar.sha256
docker image load -i artifacts/neurocore-lab-0.1.0-arm64.tar
docker image inspect neurocore-lab:0.1.0 --format '{{.Os}}/{{.Architecture}} {{.Id}}'
docker compose -p neurocore-lab-v01 config --quiet
bash scripts/verify-container.sh
docker compose -p neurocore-lab-v01 run --rm --no-deps --pull never neurocore
```

核對 archive checksum 與建立時保存的值。載入前確認本機沒有需要保留的同名 image tag；如有，為本次 image 使用新 tag 並設定 `NEUROCORE_IMAGE`。只保留已核對架構、來源與測試結果的 image。

驗證腳本用時間戳與程序 ID 產生獨立的 `neurocore-lab-v01-check-*` project；先檢查 runtime 設定、執行 golden trace，再用同設定的短命容器檢查 cgroup、capabilities 與 no-new-privileges。結束時只刪除它建立的服務容器。cgroup v1/v2 若缺少控制器、數值不符或無法驗證，腳本會失敗；應調查環境，不應直接把失敗標記為通過。

上述 `run --rm` 結束即移除該次容器。若曾另外使用 `up`，只用以下指定 project 的命令停止與清理本專案容器：

```sh
docker compose -p neurocore-lab-v01 stop neurocore
docker compose -p neurocore-lab-v01 rm --force neurocore
```

不使用全域 prune、廣泛容器清理、系統套件升級或重啟 Docker 的命令。若遇到資源不足，先停止本專案模擬，不調整現有 WireGuard／Coolify 服務。

## 必須保留的驗證證據

- Git commit、Rust 版本與 host target、主機架構。
- debug/release 測試、golden trace 與重播比較的退出碼及日誌。
- 各架構 CI job URL、image 架構／digest、容器驗證日誌。
- 實際部署時間與主機識別（不含秘密），以及是否已做原生 ARM64 驗證。

目前 v0.1 不會自主學習、取得網路資料或啟動背景工作。R-STDP 與 Grid World 的後續範圍見 [ROADMAP.md](ROADMAP.md)。
