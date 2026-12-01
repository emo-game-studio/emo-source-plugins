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
- **其他宿主或其他遊戲功能**可直接嵌入 `plugins.New`、`Engine.Handle`，或經 `run` 傳遞事件和動作。武器配發、傷害攔截、HUD、地圖投票及管理動作都需要宿主執行對應輸出。公開版的驗證包含每個插件的事件案例，原版真人客戶端與完整宿主整合仍待驗收。
- `emo-private-chat` 和 `emo-nav-guard` 預設關閉。私人聊天只對宿主已驗證的服主接收請求及回覆。社群邀請透過 `Invite` 設定。外部 Discord 傳送、AI 服務與私人監控資料由部署端管理。
- 此倉庫交付插件程式碼。原版 x86 SourceMod 的載入格式為 SMX，本系列提供 ARM64 執行檔與 Go 函式庫，採用下列宿主介面。

[插件功能與舊名稱對照](CATALOG.md) · [事件介面與驗證方式](HOST.md)
