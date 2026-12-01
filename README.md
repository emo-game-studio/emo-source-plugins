# EMO Source Plugins

EMO Game Studio 的 Counter-Strike: Source 插件系列，優先支援 Linux ARM64。26 個自製或客製插件以 Rust 實作，使用共同的 `emo-` 名稱，可分別啟用。整組共用一個程序與一份玩家狀態。官方 SourceMod 管理套件繼續由原專案提供。

## 使用

在 Linux ARM64 安裝 Rust 與 Cargo（測試版本 1.96.1），於倉庫根目錄執行下列指令。

```sh
cargo test --locked
cargo build --release --locked
mkdir -p build
cp target/release/emo-source build/emo-source
./build/emo-source catalog
```

在 Linux ARM64 宿主中，以下範例會讓 `emo-suppressors` 在玩家拿起 USP 時回傳安裝滅音器的動作。每行輸入一個事件，每行輸出該事件的處理結果。

```sh
./build/emo-source run <<'JSONL'
{"Seq":1,"Time":0,"Kind":"map_start","Map":"de_dust2"}
{"Seq":2,"Time":1,"Kind":"weapon_equip","Actor":1,"Players":[{"ID":1,"Life":1,"Account":"example","Team":"CT","Alive":true,"Weapon":"usp"}]}
JSONL
```

`run -profiles profiles.json` 儲存玩家偏好、評分與稱號。每個檔案由一個程序寫入。預設只使用記憶體。`run -config config.json` 接受選用設定，如下所示。

```json
{"TeamSize":9,"Disabled":["emo-announcements"],"Enabled":[]}
```

只載入指定插件時，可使用 `{"Only":["emo-bot-objectives","emo-deathmatch"]}`。

## 內建於 ARM64 伺服器

Apple Container 玩法服使用同一套 Rust 規則，將配槍、C4 HUD 與地圖投票載入伺服器程序。原有 JSONL 執行檔可供獨立部署。在 Linux ARM64 Alpine 安裝 Cargo、GCC 和 musl-dev，執行 `./scripts/build-embedded-alpine.sh`，將 `target/release/libemo_source.so` 提供給宿主。此建置將 GCC unwind 函式靜態連入，只需映像內的 musl。

558 個事件逐筆比較，內建版與獨立版的回覆一致，涵蓋 26 個模組與 948 個動作。Dust2 四個 Bot 搭配一名自動客戶端移動時，宿主及規則程序合計的 PSS 中位數為獨立版 19.47 MiB、內建版 19.49 MiB。空服停巡後，十秒內的伺服器 CPU 從單核心 9.23% 降至量測精度下的 0%。空服節能由宿主負責。[宿主整合](HOST.md)

## 無經濟與出生消音配槍

ARM64 測試服採用下列設定。兩個選項屬於 `emo-loadouts`，可以分開切換，其他部署省略時預設關閉。

```json
{"Only":["emo-loadouts","emo-hud","emo-rock-the-vote"],"NoEconomy":true,"SpawnSuppressed":true,"SessionProfiles":true}
```

- **NoEconomy** 讓每張地圖使用零現金、關閉購買與金錢獎勵。玩家用 `!guns` 選擇下一次出生的免費裝備。ARM64 宿主會靜默忽略買槍、裝備、重購、自動購買與買彈指令。誤按後仍可立即使用 `!guns` 或選取已開啟的配槍選單。關閉此選項會回到宿主原有的購買能力。
- **SpawnSuppressed** 在同一個 `equip` 動作中列出已裝消音器的槍。配發 M4A1＋USP 時兩把都已裝好；選 AUG 時只處理副武器 USP。宿主可在第一份世界狀態一起建立武器、第三人稱模型與第一人稱拔槍動畫。
- **協定驗證** 在 Dust2 的第一次出生和回合重生皆收到 M4A1 的 `ACT_VM_DRAW_SILENCED`（序列 5），切到 USP 時收到該模型的序列 6。關閉模式的對照服收到 M4A1 的一般拔槍序列 12。原版客戶端的畫面仍待真人連線確認。

## 宿主支援

- **ARM64 相容服**已有本機 Bot 事件 socket 的版本，可以在相同 Linux 網路命名空間、相同有效 UID 下執行 `./build/emo-source watch-bots`。它監看回合、C4 和各 Bot 的生命編號，執行帶回合與生命編號保護的 DM 復活，並輸出觀察事件與 C4 倒數。Bot 路徑和 C4 任務分配由相容服執行。在 `de_dust2` 的實際隔離容器中已驗證死亡、插件復活與恢復行走。
- **其他宿主或其他遊戲功能**可直接嵌入 Rust 函式庫的 `Engine::new`、`Engine::handle`，或經 `run` 傳遞事件和動作。武器配發、傷害攔截、HUD、地圖投票及管理動作都需要宿主執行對應輸出。配槍、C4／回合 HUD 及換圖已在 ARM64 相容服用 UDP 客戶端驗證，詳見下方場景測試。
- `emo-private-chat` 和 `emo-nav-guard` 預設關閉。私人聊天只對宿主已驗證的服主接收請求及回覆。社群邀請透過 `Invite` 設定。外部 Discord 傳送、AI 服務與私人監控資料由部署端管理。
- 此倉庫交付插件程式碼。原版 x86 SourceMod 的載入格式為 SMX，本系列提供 ARM64 執行檔與 Rust 函式庫，採用下列宿主介面。

[插件功能與舊名稱對照](CATALOG.md) · [事件介面與驗證方式](HOST.md)

## ARM64 插件的場景測試與調校

2026-12-01 在 Apple Silicon 上以相同 Linux ARM64 宿主測試完整 Rust 執行檔與 Go 版 `79ede16`。兩版在 558 個事件中產生相同順序的 948 個動作，涵蓋原有 26 個插件，並交叉讀回玩家設定。重播涵蓋全部插件；遊戲服的 UDP 驗證涵蓋配槍、C4 HUD 及地圖投票，另實測 Bot 復活 socket。

自動客戶端在 Dust2 出生收到 M4A1 與 USP，選 AUG 並通過換圖投票後，在 Bloodstrike 收到 AUG 與 USP。獨立解碼器核對兩張圖的武器、彈量、護甲及第一人稱模型控制代碼。裝包後復活的 CT 取得掩護任務並繼續移動。真人客戶端的畫面與操作留待區網驗收。

### 完整插件的事件延遲

Python 宿主編碼完整名單、經管線發給常駐程序、讀取並解析動作。每組預熱 30 次、量測 500 次，重跑三輪，列出各輪 **P50 / P95 的中位數，單位 µs**。5／32 名額是事件重播，分別有 2／8 名模擬真人，其餘為 Bot。兩版使用相同設定，三插件指配槍、HUD、RTV。

| 場景 | 名額 | Go 單插件 | Rust 單插件 | Go 三插件 | Rust 三插件 |
| --- | ---: | ---: | ---: | ---: | ---: |
| 出生配槍 | 5 | 35.5 / 44.4 | 30.1 / 35.3 | 35.1 / 41.2 | 28.8 / 32.6 |
| 出生配槍 | 32 | 63.4 / 75.0 | 47.2 / 52.8 | 70.8 / 77.8 | 47.0 / 51.9 |
| C4 倒數 | 5 | 34.6 / 44.2 | 31.9 / 35.1 | 34.0 / 42.2 | 30.7 / 35.4 |
| C4 倒數 | 32 | 68.2 / 77.4 | 46.7 / 50.2 | 70.6 / 76.6 | 46.6 / 50.6 |
| 地圖投票 | 5 | 34.6 / 44.5 | 30.3 / 35.0 | 34.5 / 44.0 | 29.6 / 35.2 |
| 地圖投票 | 32 | 70.6 / 78.5 | 46.8 / 50.3 | 71.9 / 79.7 | 46.3 / 50.2 |

兩個各 1 vCPU、256 MiB 的新容器在同一張 Dust2 上執行相同三插件、四個移動 Bot 和一名自動客戶端。30 秒內取 12 筆樣本，兩邊均通過封包遺失恢復與完整狀態重送。

| 記憶體中位數 | Go | Rust |
| --- | ---: | ---: |
| 宿主與插件程序合計 PSS | 21.52 MiB | 19.12 MiB |
| 整個容器 | 47.17 MiB | 45.62 MiB |

PSS 按比例分攤共享的實體記憶體。這組數據量到四個 Bot 移動期間的常駐成本。先前的 Go 配置量優化與 C／Rust 純規則實驗留存在[遷移前的測試報告](https://github.com/emo-game-studio/emo-source-plugins/blob/79ede16/README.md#arm64-插件的場景測試與調校)。

### 重跑與調整

在 Linux ARM64 測試容器建置 release 執行檔，再用 Python 3 重播。加上 `--reference /path/to/go-runner` 可逐事件對照遷移前的執行檔及存檔。實測 Alpine 以 `RUSTFLAGS="-C target-feature=+crt-static" cargo build --release --locked --target aarch64-alpine-linux-musl` 產出靜態 ARM64 檔案。

```sh
cargo build --release --locked
python3 tests/replay.py target/release/emo-source
python3 scripts/bench_scenarios.py target/release/emo-source --sizes 5 32 --samples 500
```

- **配槍**只在出生及玩家選擇時呼叫。修改選項或隊伍預設值後，檢查本次選擇的回覆及下次出生的武器實體。規則位於 [gameplay.rs](src/gameplay.rs)。
- **HUD** 在安裝 C4、顯示秒數改變、回合結束時處理。用同一秒的第二次 tick 檢查是否重複發送，也要檢查回合結束是否停止。規則位於 [community.rs](src/community.rs)。
- **地圖投票**在投票及名單變更時重算，Bot 不列入分母。修改人數或門檻時，用「差一票、剛好達標」兩個事件驗證。相容服的一人場只驗證一票通過，多人門檻由重播測試覆蓋。規則位於 [modes.rs](src/modes.rs)。
- **玩家名單與連線偏好**可改 `--sizes` 比較名額、用 `Only` 選擇模組。若宿主使用每次連線獨有的暫時帳號，可設 `SessionProfiles: true`，讓配槍選擇跟著同一連線換圖，離線時釋放該份偏好。
