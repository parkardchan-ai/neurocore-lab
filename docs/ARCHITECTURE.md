# 運算規格 v0.1

## 時間與識別碼

- tick 是 `u64` 抽象步長，未校準為生物毫秒，不使用真實時鐘。
- neuron ID 是建立順序 `0..N-1`；`u32::MAX` 保留給外部輸入來源。
- synapse ID 必須唯一且穩定。建構時依 ID 排序，因此輸入邊列表的順序不影響模擬。
- Synapse delay 必須 >= 1；禁止同 tick 的即時回饋迴圈。
- 最大 tick `u64::MAX` 不可排程，因為沒有可表示的後繼 tick；時間與 sequence 溢位會回傳錯誤。

## LIF 更新

令 `v` 為前一 tick 電位、`rest` 為靜止電位、`n/d` 為 retention，`I` 為該 tick 所有到達的有號權重總和：

```text
leaked = trunc_toward_zero((v - rest) * n / d)
v_next = clamp_i32(saturating_i64_add(rest + leaked, I))
spike = (v_next >= threshold)
若 spike：v = reset，refractory_remaining = refractory_ticks
否則：v = v_next
```

`0 <= n <= d`，`d > 0`；rest 與 reset 必須小於 threshold。`n=0` 表示每 tick 完全回到 rest 再加輸入；`n=d` 表示無漏電。

若 tick 開始時 `refractory_remaining > 0`：丟棄當 tick 所有輸入、保持 reset、計數減一、不發放 spike。因此在 t 發放且 refractory=2，t+1 與 t+2 皆不積分，t+3 恢復。每個 neuron 每 tick 最多一次 spike；超出 threshold 的剩餘電位不保留。

所有電位與權重使用整數；這是可重現的離散模型，不宣稱等價於連續時間 LIF。負數除法向零截斷，例如 -101 × 9 / 10 = -90。

## Tick 順序與失敗規則

1. 從 Router 取出當 tick 的所有事件。
2. 每個 neuron 用 i64 精確加總，完成加總後才截限／判斷閾值。queue 至多 1,000,000 個 i32 權重，因此加總不會溢位 i64。
3. 依 neuron ID 遞增更新 LIF，記錄 spike。
4. 依 source ID、synapse ID 排程 `tick + delay`，採發放當下的固定權重。
5. 成功才提交狀態，否則維持原本 neuron、queue、sequence 與 tick，回傳錯誤。

目前用複製候選 Network 確保原子性，每 tick 增加 O(neurons + synapses + queued events) 時間與額外記憶體。容量錯誤不會丟掉事件；同一不合法設定重試仍會失敗，應停止並重新設定模型。

Router 用 `BTreeMap`，key 的 lexicographic order 是 `(at, target, source, synapse, sequence)`。sequence 僅對完全同 key 的重複事件提供穩定插入順序。不同插入順序可改變 sequence 值，但同 tick 加總的電流與輸出 trace 不變。重複事件不合併，避免遺失 spike 計數。

Router 只接受連續 `drain_tick(next_tick)`；拒絕跳步與回頭。獨立 Router 是傳送元件，不驗證 neuron ID 是否存在；Network 是拓撲驗證邊界且不暴露內部 Router 的可變存取。

## 後續擴充邊界

學習規則未加入目前的 Synapse。R-STDP 實作時需先明定 eligibility trace 更新、reward 發生時點、延遲突觸與權重快照的順序；不可在已排程事件上悄悄改成到達時的新權重。Grid World 也需自行定義 observation encoding、action window 與環境步長，不能把本版抽象 tick 直接視為已校準的毫秒。
