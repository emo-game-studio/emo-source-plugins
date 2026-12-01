# EMO Source Plugins

EMO Game Studio 的 Counter-Strike: Source 插件系列，優先支援 Linux ARM64。26 個自製或客製插件以 Go 標準函式庫重新實作，使用共同的 `emo-` 名稱，可分別啟用。整組共用一個程序與一份玩家狀態。官方 SourceMod 管理套件繼續由原專案提供。

## 使用

安裝 Go 1.25 或以上版本，在倉庫根目錄執行：

```sh
go test ./...
go run ./cmd/emo-source catalog
CGO_ENABLED=0 GOOS=linux GOARCH=arm64 go build -trimpath -o emo-source ./cmd/emo-source
```

在 Linux ARM64 宿主中，以下範例會讓 `emo-suppressors` 在玩家拿起 USP 時回傳安裝滅音器的動作。每行輸入一個事件，每行輸出該事件的處理結果。

```sh
./emo-source run <<'JSONL'
{"Seq":1,"Time":0,"Kind":"map_start","Map":"de_dust2"}
{"Seq":2,"Time":1,"Kind":"weapon_equip","Actor":1,"Players":[{"ID":1,"Life":1,"Account":"example","Team":"CT","Alive":true,"Weapon":"usp"}]}
JSONL
```

`run -profiles profiles.json` 儲存玩家偏好、評分與稱號。每個檔案由一個程序寫入。預設只使用記憶體。`run -config config.json` 接受選用設定，如下所示。

```json
{"TeamSize":9,"Disabled":["emo-announcements"],"Enabled":[]}
```

只載入指定插件時，可使用 `{"Only":["emo-bot-objectives","emo-deathmatch"]}`。

## 宿主支援

- **ARM64 相容服**已有本機 Bot 事件 socket 的版本，可以在相同 Linux 網路命名空間、相同有效 UID 下執行 `./emo-source watch-bots`。它監看回合、C4 和各 Bot 的生命編號，執行帶回合與生命編號保護的 DM 復活，並輸出觀察事件與 C4 倒數。Bot 路徑和 C4 任務分配由相容服執行。在 `de_dust2` 的實際隔離容器中已驗證死亡、插件復活與恢復行走。
- **其他宿主或其他遊戲功能**可直接嵌入 `plugins.New`、`Engine.Handle`，或經 `run` 傳遞事件和動作。武器配發、傷害攔截、HUD、地圖投票及管理動作都需要宿主執行對應輸出。配槍、C4／回合 HUD 及換圖已在 ARM64 相容服用 UDP 客戶端驗證，詳見下方場景測試。
- `emo-private-chat` 和 `emo-nav-guard` 預設關閉。私人聊天只對宿主已驗證的服主接收請求及回覆。社群邀請透過 `Invite` 設定。外部 Discord 傳送、AI 服務與私人監控資料由部署端管理。
- 此倉庫交付插件程式碼。原版 x86 SourceMod 的載入格式為 SMX，本系列提供 ARM64 執行檔與 Go 函式庫，採用下列宿主介面。

[插件功能與舊名稱對照](CATALOG.md) · [事件介面與驗證方式](HOST.md)

## ARM64 插件的場景測試與調校

2026-12-01 在 Apple Silicon 的獨立 Linux AArch64 容器測試。相容服使用一個 Go 插件程序，只啟用配槍、HUD、地圖投票。自動 UDP 客戶端在 `de_dust2` 收到六項配槍選單，選 AUG 後，投票切換到 `cs_bloodstrike_source`，同一連線在新地圖出生時收到 AUG。獨立封包解碼器核對了兩張圖的主武器、USP、持有者、第一人稱模型、護甲 100、彈匣 30/12 與備彈 90/100。由測試端觸發的四秒 C4 在客戶端封包中顯示 4、3，回合結束後收到結束提示。原版客戶端的選單顯示、模型與換圖畫面仍待區網真人驗收。

### 現有插件的事件成本

下表是 Python 宿主編碼 JSON、透過管線呼叫常駐的 `emo-source run`、讀取及解析動作的往返時間。每輪預熱 30 次，再量 500 次，取三輪各自百分位數的中位數。5 與 32 個名額分別有 2 與 8 名模擬真人，其餘為 Bot。每格是 **P50 / P95，單位 µs**。配槍量出生事件，HUD 量安裝 C4 後首次倒數，投票量最後一張達到 60% 門檻的票。三者都檢查實際回傳動作。這裡的 32 人是事件重播，ARM64 遊戲服的客戶端驗證使用一個客戶端與四個 Bot。

| 場景 | 5 名額，單插件 | 5 名額，三插件 | 32 名額，單插件 | 32 名額，三插件 |
| --- | ---: | ---: | ---: | ---: |
| 出生配槍 | 35.5 / 45.2 | 34.8 / 38.6 | 64.2 / 74.0 | 65.6 / 83.5 |
| C4 倒數 | 34.0 / 39.3 | 34.0 / 39.8 | 68.5 / 75.9 | 70.9 / 76.1 |
| 地圖投票 | 33.0 / 39.0 | 34.3 / 37.8 | 70.3 / 75.6 | 72.0 / 76.2 |

增加名額後，每次事件都攜帶更多玩家資料，三種事件的延遲一致上升。啟用三個插件對延遲的影響隨場景變動。各組插件程序的峰值 RSS 約 7.5–8.4 MiB（三次執行峰值的中位數），涵蓋初始化、預熱與整組重播。

共用事件處理原先會複製每筆玩家資料建立查找表。現在只記錄出現過的 ID，另取出事件當事人。以相同 Go 1.26.11 在同一容器比較，單次閒置 HUD tick 的中位數如下。B/op 表示每次呼叫配置的總位元組數，程序常駐用量需另量。

| 玩家名額 | 每次配置量，修改前 → 後 | 配置次數，修改前 → 後 | 每次運算，修改前 → 後 |
| --- | ---: | ---: | ---: |
| 5 | 1,744 → 784 B | 7 → 2 | 630 → 459 ns |
| 32 | 9,048 → 1,976 B | 41 → 5 | 3,131 → 1,441 ns |

### C 與 Rust 的相同規則

使用同一個 C 呼叫端、同一 C ABI 和同一批輸入，比較 C 與 Rust 的動態函式庫。兩個版本都開啟最佳化（GCC 15.2、rustc 1.96.1），每個場景先暖身一輪，再做七輪，每輪一百萬次並核對結果總和。下表是各輪平均耗時的中位數，包含測試迴圈和函式呼叫。

| 規則 | C，ns/次 | Rust，ns/次 |
| --- | ---: | ---: |
| 依隊伍與偏好選配槍 | 0.91 | 0.90 |
| 倒數改變時決定是否更新 | 1.16 | 1.17 |
| 檢查投票門檻，5 名額 | 2.73 | 2.21 |
| 檢查投票門檻，32 名額 | 2.72 | 4.64 |

底層可提供 C ABI，Rust 可以實作插件。這四項實驗只涵蓋純規則；完整 Go 插件的數字另外包含整份名單、狀態處理和 JSON 往返，因此兩表的數值不能用來推算改寫整服的收益。原生 Rust 插件的記憶體收益，仍需要等價的完整實作才能比較。

在另一組遊戲服測試中，同一張 Dust2、四個移動 Bot 加一個自動客戶端，持續 24 秒，各取十筆記憶體樣本。啟用三個 Go 插件和對應武器實體後，伺服器與插件程序合計 PSS 的中位數由 18.39 增至 21.36 MiB（+2.97 MiB），整個容器由 43.58 增至 47.29 MiB。這組結果量到啟用功能的成本；上表的每次配置量則比較同一插件程式修改前後。

### 重跑與調整

在 Linux ARM64 的測試容器安裝 Go、Python 3、C 編譯器與 rustc。執行期測試使用本機虛構玩家和遊戲時間。以下指令可以單獨執行。

```sh
CGO_ENABLED=0 go build -trimpath -o /tmp/emo-source ./cmd/emo-source
python3 scripts/bench_scenarios.py /tmp/emo-source --sizes 5 32 --samples 500
go test ./plugins -run '^$' -bench BenchmarkIdleHUD -benchmem -benchtime=300ms -count 3
sh benchmarks/compare.sh
```

- **配槍**只在出生及玩家選擇時呼叫。修改選項或隊伍預設值後，檢查本次選擇的回覆及下次出生的武器實體。規則位於 [deathmatch.go](plugins/deathmatch.go)。
- **HUD** 在安裝 C4、顯示秒數改變、回合結束時處理。用同一秒的第二次 tick 檢查是否重複發送，也要檢查回合結束是否停止。規則位於 [community.go](plugins/community.go)。
- **地圖投票**在投票及名單變更時重算，Bot 不列入分母。修改人數或門檻時，用「差一票、剛好達標」兩個事件驗證。相容服的一人場只驗證一票通過，多人門檻由重播測試覆蓋。規則位於 [modes.go](plugins/modes.go)。
- **玩家名單與連線偏好**可改 `--sizes` 比較名額、用 `Only` 選擇模組。若宿主使用每次連線獨有的暫時帳號，可設 `SessionProfiles: true`，讓配槍選擇跟著同一連線換圖，離線時釋放該份偏好。
