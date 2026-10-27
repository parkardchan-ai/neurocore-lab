# NeuroCore Lab 後續 Sprint

目標是逐步建立可重現、可測量的脈衝神經網路實驗平台。v0.1 的基礎模擬不構成自主思考、通用智能、意識、Loihi 2 硬體模擬或生物大腦等價實現。

## Sprint 001：可重現核心

- LIF：靜息值、漏電、閾值、重置、不應期；整數運算規則與時間步長清楚定義。
- Synapse：興奮／抑制權重、正延遲、端點驗證。
- Spike Event Router：固定排序、容量限制、拒絕過期事件、時鐘與序號溢位處理。
- 單元測試包含邊界條件；相同設定與輸入可重播。

完成條件是實際執行測試並保存輸出；缺少工具鏈時，僅能標示程式已準備，不能標示已驗證。

## Sprint 002：網路整合與交付

- 整合多個神經元、延遲事件與回饋連結，固定 tick 的處理順序。
- 命令列 JSONL trace、手動推導的 golden fixture、debug/release 一致性與兩次重播比較。
- AMD64／ARM64 原生 CI；有限時長、無網路、受資源限制的 Compose job。
- 容器檢查除了設定，也要確認 cgroup 實際限制及輸出正確。

ARM64／Docker gate 在相應環境執行通過前保持「待驗證」。單一架構的成功不替代另一架構；模擬器中的通過也應分開記錄。

## Sprint 003：R-STDP（尚未實作）

採三因子規則：pre/post spike timing → eligibility trace → reward modulation。先加入無 reward 的 pair-based STDP 測試，再加入延遲 reward。參考形式為 `Δw = η × (reward − baseline) × eligibility`；這是設計方向，參數與更新順序須在實作前固定。

需要明確選擇：同 tick pre/post 的語義、trace 衰減與截斷、eligibility 保存時間、reward 生效 tick、權重上下限、興奮／抑制符號限制、episode 邊界是否清空 traces、reward baseline 更新順序。為可重播先沿用定點或整數計算；若引入浮點，另設跨架構誤差與可重現性規範。

驗收案例：pre-before-post 與 post-before-pre 的方向；正／負／零 reward；延遲 credit assignment；權重界限；未送入 reward 事件（reward gate 關閉）或 learning rate 為零時保持權重不變；相同 seed 與完整輸入事件重播一致。數值 reward=0 不等於沒有 reward 事件：若 baseline 非零，reward-baseline 仍可能造成權重更新，測試須明確區分。禁止只用一條漂亮曲線認定學習成功。

## Sprint 004：Grid World（尚未實作）

先做固定大小、可重播的離散格子環境。明確記錄觀察的 spike encoding、每個 action 的決策時間窗、動作解碼、平手規則、探索 PRNG/seed、牆壁／終點／超時規則及 reward。固定最大 episode steps，避免卡住或無限制運算。

環境、encoder、policy、learner、evaluator 分離。保存設定與 map hash、初始權重、seed、reward／action trace 和 checkpoint。先用固定 policy 驗證環境，避免把環境 bug 當成學習訊號。

## Sprint 005：學習評估（尚未實作）

在實驗前固定訓練／驗證／測試 maps 與 seeds。先以至少 20 個獨立 training seeds 估計變異；數量是否足夠以不確定性與預先定義的效果門檻判定。測試時凍結權重與 reward baseline，關閉學習；固定探索策略並明確記錄。

比較以下條件，使用相同觀察、動作預算與評估 episodes：

| 條件 | 用途 |
| --- | --- |
| 隨機 policy | 任務難度下限 |
| 固定初始權重 SNN | 排除神經元動態本身帶來的差異 |
| R-STDP SNN | 評估 reward-modulated 學習 |
| reward shuffled／learning rate = 0 | 檢查改善是否依賴正確 reward 關聯 |
| 簡單 tabular baseline（另行實作） | 提供可解任務的比較基準 |

報告學習曲線、test success rate、episode return、到達目標步數、脈衝總數、wall-clock time 與 peak memory。按獨立 training seed 彙整平均值、分布及 95% 信賴區間，避免把同一訓練模型的多個 episodes 當成獨立訓練樣本。保留失敗 seeds；不得只挑最好一次。

在跑正式實驗前訂出相對固定權重 baseline 的最小有意義改善幅度、計算預算與停止條件。若未達標，結論寫為未觀察到足夠證據，接著診斷 encoder、reward timing、eligibility 及參數敏感度，不宣稱已出現自主學習與思考。
