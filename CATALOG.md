# EMO Source 插件對照

下表列出公開版可呼叫的插件行為。宿主需提供遊戲資料，並套用各插件回傳的動作。每個 ID 有獨立啟用開關。

| 新插件 ID | 原插件 | 已實作的行為 |
| --- | --- | --- |
| emo-afk | dm-mix-afk | 依輸入、換隊、受傷更新活動時間。先提醒，再移至觀戰。人滿時才移除長時間閒置的觀戰者。 |
| emo-announcements | dm-mix-announce | 定時輪播提示，提供指令列表。 |
| emo-fairplay | dm-mix-anticheat | 針對持續超速、異常角度、連續跳躍、視角跳動及視野外命中產生人工複核事件。 |
| emo-sniper-rounds | dm-mix-awp | AWP 地圖採回合制，限制武器，允許死亡真人一換一接管存活同隊 Bot。 |
| emo-bloodstrike | dm-mix-bloodstrike | 隊伍擊殺計分、到分開票、分數或時間到達時判定勝負。 |
| emo-bot-objectives | dm-mix-bot-objectives | C4 安裝及重生時分派 CT 接近／掩護、T 防守任務；保留正在拆彈者。 |
| emo-bot-personalities | dm-mix-bots | 同隊分配個性與能力，輸出反應與散布設定，依可見目標與限時記憶維持或釋放焦點。 |
| emo-private-chat | dm-mix-codex-chat | 僅服主可提交、取消、查看狀態及接收限時私人回覆。預設停用。 |
| emo-connections | dm-mix-connect | 進出事件與遊玩時間，支援持久化的匿名帳戶鍵。 |
| emo-deathmatch | dm-mix-cssdm | 延時重生、脫戰回血、裝備、C4 交接、人質與碰撞、隊伍煙霧及清理事件。 |
| emo-community | dm-mix-discord | 部署端設定邀請文字，透過指令與定時提示顯示。 |
| emo-hud | dm-mix-hud | 傷害與剩餘 HP、回合結果、C4 逐秒倒數與任務事件。 |
| emo-round-keepers | dm-mix-keep-bots | 一般地圖按隊維持一個隱藏保命 Bot，AWP 與 Bloodstrike 模式停用。 |
| emo-ratings | dm-mix-rank | 使用相對評分與不確定度更新，Bot 權重 0.18、每日調整上限 15 分，記錄定級回合。 |
| emo-suppressors | dm-mix-silencer | 玩家切換及儲存 M4A1／USP 滅音器偏好。 |
| emo-camp-watch | dm-mix-sniper-camp | 狙擊槍停留在半徑 300 單位內 15 秒後標示，移出、換槍及回合條件會解除。 |
| emo-teams | dm-mix-team-bots | 維持各隊目標人數、按人數與評分選擇平衡人選，產生週期換邊動作。 |
| emo-titles | dm-mix-titles | 依武器擊殺、拆彈與救援累積解鎖，提供稱號選擇及出生套用。 |
| emo-dm-basics | dm_basics | DM 地圖的手動重生、換彈時補備彈。 |
| emo-loadouts | dm_equipment | 槍組選單、記住選擇、出生配槍及護甲。可啟用無經濟模式與 M4A1／USP 出生即消音。 |
| emo-spawns | dm_preset_spawns | 使用宿主提供的出生點，挑離存活玩家較遠的可用位置；管理員可增設與清除候選點。 |
| emo-spawn-shield | dm_spawn_protection | 出生保護時間與承傷前的取消判定。 |
| emo-nav-guard | emo-bot-nav-guard | 路徑阻塞或目的座標無效時要求保留任務並重新規劃。預設停用。 |
| emo-party | emo-discord-monitor | 有冷卻的揪團請求、管理員的唯讀伺服器快照。 |
| emo-observer | emo-observer | 產生回合、生命及任務的結構化觀察事件。 |
| emo-rock-the-vote | rockthevote | 真人有效票、60% 向上取整、換隊與離線時重算、投票失敗冷卻。 |

## 整合範圍

這是原生插件介面的第一版。舊版依賴引擎或外部服務的細項，包括 GeoIP 查詢、原版遊戲選單與畫面效果、SourceMod 管理介面、既有 SQLite 資料遷移、Discord 傳送與 AI 回覆服務，均未經這版端到端驗收。官方管理、地圖提名和 MapChooser 套件由原專案維護。已退役的插件及測試探針不列入系列。
