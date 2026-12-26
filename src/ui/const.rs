/// Total pre-baked `64x64` UI icons in [`IconAtlas`].
pub(crate) const ICON_COUNT: usize = 22;

/// Pixel dimension for each pre-baked `2x2`-supersampled HUD icon.
pub(crate) const ICON_TEX_SIZE: u32 = 64;

/// Total pre-baked `160x160` sculpted zone boulders in [`IconAtlas`].
pub(crate) const BOULDER_ZONE_COUNT: usize = 4;

/// Pixel dimension for each pre-baked `2x2`-supersampled sculpted boulder texture.
pub(crate) const BOULDER_TEX_SIZE: u32 = 160;

/// Grid columns and rows in each pre-baked rotating sculpted boulder sprite sheet (`4x4 = 16` angles).
pub(crate) const BOULDER_SHEET_COLS: u32 = 4;

/// Total pre-baked rotation angles per zone boulder sprite sheet.
pub(crate) const BOULDER_SHEET_FRAMES: usize = 16;

/// Pixel edge size of each rotated boulder frame inside the `512x512` sprite sheet.
pub(crate) const BOULDER_FRAME_SIZE: u32 = 128;

/// Pixel edge size of the pre-baked smooth Gaussian atmospheric glow sprite sheet.
pub(crate) const GLOW_TEX_SIZE: u32 = 128;

/// Frame width of each painterly volumetric cloud bank inside the `512x128` cloud sprite sheet.
pub(crate) const CLOUD_FRAME_W: u32 = 256;

/// Frame height of each painterly volumetric cloud bank inside the `512x128` cloud sprite sheet.
pub(crate) const CLOUD_FRAME_H: u32 = 128;

/// Simulated mobile portrait top safe-area inset (Dynamic Island).
pub(crate) const SIM_PORTRAIT_SAFE_TOP: f32 = 52.0;

/// Simulated mobile portrait bottom safe-area inset (home bar).
pub(crate) const SIM_PORTRAIT_SAFE_BOTTOM: f32 = 32.0;

/// Simulated mobile landscape lateral safe-area inset.
pub(crate) const SIM_LANDSCAPE_SAFE_SIDE: f32 = 48.0;

/// Simulated mobile landscape bottom safe-area inset.
pub(crate) const SIM_LANDSCAPE_SAFE_BOTTOM: f32 = 21.0;

/// Title screen top discipline badge (desktop).
pub(crate) const UI_BADGE_ZH: &str = "心理学 × 哲学 × 经济学 · 神话史诗心流博弈";

/// Title screen top discipline badge (mobile).
pub(crate) const UI_BADGE_MOBILE_ZH: &str = "心理学 × 哲学 × 经济学";

/// Main localized game title.
pub(crate) const UI_TITLE_ZH: &str = "西西弗斯账本";

/// Main English monumental subtitle.
pub(crate) const UI_TITLE_EN: &str = "EUV SISYPHUS · MONUMENTAL LEDGER";

/// Title subtitle copy (desktop).
pub(crate) const UI_SUBTITLE_ZH: &str =
    "卡准步频推石冲顶 · 体力抓地与泰坦冲刺 · 绝境稳石保奖池 · 圣物学派羁绊 · 永恒轮回";

/// Title subtitle copy (mobile).
pub(crate) const UI_SUBTITLE_MOBILE_ZH: &str = "步频推石 · 泰坦冲刺 · 绝境稳石 · 圣物轮回";

/// Primary title CTA when continuing a saved run (desktop).
pub(crate) const UI_BTN_CONTINUE_DESKTOP_ZH: &str = "继续征程 [Space]";

/// Primary title CTA when continuing a saved run (mobile).
pub(crate) const UI_BTN_CONTINUE_MOBILE_ZH: &str = "继续上次征程";

/// Secondary title CTA to start a fresh run.
pub(crate) const UI_BTN_NEW_RUN_ZH: &str = "开启新局";

/// Primary title CTA when no saved run exists (desktop).
pub(crate) const UI_BTN_START_DESKTOP_ZH: &str = "开始推石 [Space]";

/// Primary title CTA when no saved run exists (mobile).
pub(crate) const UI_BTN_START_MOBILE_ZH: &str = "轻触开启命石账本";

/// Codex button label (desktop).
pub(crate) const UI_BTN_CODEX_DESKTOP_ZH: &str = "圣物典籍 [X]";

/// Codex button label (mobile).
pub(crate) const UI_BTN_CODEX_MOBILE_ZH: &str = "圣物典籍";

/// Settings button label (desktop).
pub(crate) const UI_BTN_SETTINGS_DESKTOP_ZH: &str = "系统设置 [O]";

/// Settings button label (mobile).
pub(crate) const UI_BTN_SETTINGS_MOBILE_ZH: &str = "系统设置";

/// Help guide button label (desktop).
pub(crate) const UI_BTN_HELP_DESKTOP_ZH: &str = "指南 [H]";

/// Help guide button label (mobile).
pub(crate) const UI_BTN_HELP_MOBILE_ZH: &str = "玩法指南";

/// Resume gameplay button label (desktop).
pub(crate) const UI_BTN_RESUME_DESKTOP_ZH: &str = "继续推石 [Esc]";

/// Resume gameplay button label (mobile).
pub(crate) const UI_BTN_RESUME_MOBILE_ZH: &str = "继续推石";

/// Manual save button label in Pause menu.
pub(crate) const UI_BTN_SAVE_NOW_ZH: &str = "立即保存进度";

/// Return to title screen button label.
pub(crate) const UI_BTN_TITLE_ZH: &str = "返回主菜单";

/// Modal close button label.
pub(crate) const UI_BTN_BACK_ZH: &str = "返回账本";

/// Cash-out button label (desktop).
pub(crate) const UI_BTN_CASHOUT_DESKTOP_ZH: &str = "落袋为安 [C]";

/// Cash-out button label (mobile).
pub(crate) const UI_BTN_CASHOUT_MOBILE_ZH: &str = "落袋为安";

/// Titan Surge button label (desktop).
pub(crate) const UI_BTN_SURGE_DESKTOP_ZH: &str = "泰坦冲刺 [F]";

/// Titan Surge button label (mobile).
pub(crate) const UI_BTN_SURGE_MOBILE_ZH: &str = "泰坦冲刺";

/// Buy Gold Shards button label (desktop).
pub(crate) const UI_BTN_BUY_SHARD_DESKTOP_ZH: &str = "做多 [B]";

/// Buy Gold Shards button label (mobile).
pub(crate) const UI_BTN_BUY_SHARD_MOBILE_ZH: &str = "半仓做多";

/// Sell Gold Shards button label (desktop).
pub(crate) const UI_BTN_SELL_SHARD_DESKTOP_ZH: &str = "平仓 [S]";

/// Sell Gold Shards button label (mobile).
pub(crate) const UI_BTN_SELL_SHARD_MOBILE_ZH: &str = "全部平仓";

/// Short hedge open label (desktop).
pub(crate) const UI_BTN_SHORT_OPEN_DESKTOP_ZH: &str = "做空 [V]";

/// Short hedge close label (desktop).
pub(crate) const UI_BTN_SHORT_CLOSE_DESKTOP_ZH: &str = "平空 [V]";

/// Short hedge open label (mobile).
pub(crate) const UI_BTN_SHORT_OPEN_MOBILE_ZH: &str = "做空对冲";

/// Short hedge close label (mobile).
pub(crate) const UI_BTN_SHORT_CLOSE_MOBILE_ZH: &str = "平仓对冲";

/// Top-bar mute off button label.
pub(crate) const UI_BTN_MUTE_OFF_ZH: &str = "静音";

/// Top-bar pause button label.
pub(crate) const UI_BTN_PAUSE_ZH: &str = "暂停";

/// Mobile tab 1 caption.
pub(crate) const UI_TAB_ASSETS_ZH: &str = "要素飞轮";

/// Mobile tab 2 caption.
pub(crate) const UI_TAB_MARKET_ZH: &str = "行情对冲";

/// Mobile tab 3 caption.
pub(crate) const UI_TAB_PHILOSOPHY_ZH: &str = "五派圣物";

/// Codex tab 1 caption.
pub(crate) const UI_CODEX_TAB_RELICS_ZH: &str = "圣物锻炉";

/// Codex tab 2 caption.
pub(crate) const UI_CODEX_TAB_ACH_ZH: &str = "成就殿堂";

/// Codex tab 3 caption.
pub(crate) const UI_CODEX_TAB_QUOTES_ZH: &str = "哲学典籍";

/// Codex tab 4 caption.
pub(crate) const UI_CODEX_TAB_STATS_ZH: &str = "生涯历史";

/// Left column header.
pub(crate) const UI_LEFT_HEADER_ZH: &str = "经济学 · 生产要素与复利飞轮";

/// Philosophy doctrines section header.
pub(crate) const UI_SCHOOL_HEADER_ZH: &str = "哲学 · 五大学派与永恒轮回";

/// Right market column header.
pub(crate) const UI_RIGHT_HEADER_ZH: &str = "实时市场 · 存在指数多空对冲";

/// Active buffs & synergies header.
pub(crate) const UI_BUFF_HEADER_ZH: &str = "圣物羁绊与哲学法则";

/// Empty buffs placeholder.
pub(crate) const UI_NO_BUFF_ZH: &str = "按 [X] 锻造圣物激发羁绊 · 等待哲学奇遇";

/// Stone interaction hint (desktop).
pub(crate) const UI_ORB_HINT_DESKTOP_ZH: &str = "点坡/Space推石 · 卡金弧完美步频";

/// Stone interaction hint (mobile).
pub(crate) const UI_ORB_HINT_MOBILE_ZH: &str = "轻触推石 · 卡金弧完美步频";

/// Desperate Catch urgent prompt (desktop).
pub(crate) const UI_ROLLBACK_CATCH_ZH: &str = "绝境稳石！急按 [Space] 或点击稳住巨石";

/// Desperate Catch urgent prompt (mobile touch).
pub(crate) const UI_ROLLBACK_CATCH_MOBILE_ZH: &str = "绝境稳石！速轻触坡面稳住巨石";

/// Active Flow State badge caption.
pub(crate) const UI_FLOW_ACTIVE_ZH: &str = "★ 黄金心流 2.0x";

/// Active Titan Surge badge caption.
pub(crate) const UI_SURGE_ACTIVE_ZH: &str = "⚡ 泰坦冲刺 2.2x";

/// Idle Flow State badge caption.
pub(crate) const UI_FLOW_IDLE_ZH: &str = "步频连击蓄力";

/// Pause overlay title.
pub(crate) const UI_PAUSE_TITLE_ZH: &str = "西西弗斯账本 · 已暂停";

/// Codex overlay title.
pub(crate) const UI_CODEX_TITLE_ZH: &str = "奥林匹斯圣物锻炉与哲学典籍";

/// Settings overlay title (desktop).
pub(crate) const UI_SETTINGS_TITLE_ZH: &str = "系统设置与操作键位";

/// Settings overlay title (mobile touch).
pub(crate) const UI_SETTINGS_TITLE_MOBILE_ZH: &str = "系统设置与触控指南";

/// Settings row label: graphics quality.
pub(crate) const UI_SET_QUALITY_ZH: &str = "视觉特效与大气光影画质";

/// Settings row label: camera shake.
pub(crate) const UI_SET_SHAKE_ZH: &str = "震屏与冲击镜头反馈";

/// Settings row label: audio volume.
pub(crate) const UI_SET_VOLUME_ZH: &str = "立体声程序化音频主音量";

/// Settings row label: rhythm guide.
pub(crate) const UI_SET_RHYTHM_ZH: &str = "巨石步频节拍甜区光环";

/// Toggle on label.
pub(crate) const UI_ON_ZH: &str = "已开启";

/// Toggle off label.
pub(crate) const UI_OFF_ZH: &str = "已关闭";

/// Controls legend line 1 in Settings.
pub(crate) const UI_KEYS_LINE1_ZH: &str =
    "[Space] 推石/绝境稳石   [F / Shift] 泰坦冲刺   [C] 落袋为安   [1-4] 购买生产要素";

/// Controls legend line 2 in Settings.
pub(crate) const UI_KEYS_LINE2_ZH: &str =
    "[B] 半仓做多   [S] 全部平仓   [V] 做空/平空   [Q/E] 哲学抉择   [A] 永恒轮回";

/// Controls legend line 3 in Settings.
pub(crate) const UI_KEYS_LINE3_ZH: &str =
    "[X] 圣物典籍   [O] 系统设置   [M] 静音切换   [H] 玩法指南   [Esc] 暂停/返回";

/// Touch controls legend line 1 in Settings (mobile).
pub(crate) const UI_TOUCH_LINE1_ZH: &str = "轻触坡面：推石 / 绝境稳石   左右滑动：切换底部面板标签";

/// Touch controls legend line 2 in Settings (mobile).
pub(crate) const UI_TOUCH_LINE2_ZH: &str =
    "下方按钮：泰坦冲刺 · 落袋为安 · 多空对冲交易 · 永恒轮回";

/// Touch controls legend line 3 in Settings (mobile).
pub(crate) const UI_TOUCH_LINE3_ZH: &str = "顶部图标：音效开关 · 圣物典籍 · 系统设置 · 暂停与保存";

/// Codex relics forge button label when already forged.
pub(crate) const UI_RELIC_OWNED_ZH: &str = "已铸造";

/// Codex empty run history hint.
pub(crate) const UI_NO_HISTORY_ZH: &str = "尚未完成永恒轮回，达成 1.5K 本轮产出即可铭刻首条历史";

/// Codex empty active synergies prompt.
pub(crate) const UI_SYN_EMPTY_ZH: &str =
    "当前激活羁绊：0 项（锻造圣物并与对应学派/圣物配对即可激活）";

/// Codex run history section divider caption.
pub(crate) const UI_HISTORY_HEADER_ZH: &str = "—— 近期永恒轮回历史记录 ——";

/// Synergy pairing hints shown inside each Relic Forge medallion card.
pub(crate) const UI_RELIC_SYNERGY_HINTS_ZH: [&str; 6] = [
    "羁绊：斯多葛【斯多葛堡垒】 · 赫耳墨斯【永动步频】",
    "羁绊：享乐派【酒神狂飙】 · 阿特拉斯【永动步频】",
    "羁绊：实用派【黄金复利】 · 衔尾蛇【永恒总账】",
    "羁绊：荒诞派【幸福荒诞】（登顶+35%与10s心流）",
    "羁绊：虚无派【虚空炼金】（高危+35%·做空x1.5）",
    "羁绊：迈达斯【永恒总账】（全局+25%与开局+2劳力）",
];

/// Codex locked quote placeholder.
pub(crate) const UI_CODEX_LOCKED_ZH: &str =
    "【未解锁典籍】切换学派、完成套利、轮回或跌落淬炼以领悟此箴言";

/// Open relic forge quick CTA on right panel.
pub(crate) const UI_BTN_OPEN_FORGE_ZH: &str = "开启圣物锻炉与成就 [X]";

/// Compact chart pill tag for long average entry cost line.
pub(crate) const UI_CHART_AVG_ZH: &str = "多均";

/// Compact chart pill tag for short hedge entry line.
pub(crate) const UI_CHART_SHORT_ZH: &str = "空入";

/// Celebratory crest banner title when conquering Olympus summit.
pub(crate) const UI_CELEB_SUMMIT_TITLE_ZH: &str = "★ 登顶奥林匹斯之巅 ★";

/// Celebratory crest banner subtitle when conquering Olympus summit.
pub(crate) const UI_CELEB_SUMMIT_SUB_ZH: &str = "群星加冕 · 巅峰奖池与永久顿悟落袋";

/// Celebratory crest banner subtitle when completing Eternal Return ascension.
pub(crate) const UI_CELEB_ASCEND_SUB_ZH: &str = "永恒轮回重铸神格 · 圣物与永久倍率永存";

/// Help guide modal title.
pub(crate) const UI_HELP_TITLE_ZH: &str = "三学科神话攀登完全指南";

/// Concise guide lines (desktop).
pub(crate) const UI_HELP_LINES_ZH: [&str; 8] = [
    "1. 【步频推石】在金弧甜区内按 [Space]/点击触发「完美步频」：+45% 海拔、低体耗、高暴击！",
    "2. 【四重山域】塔尔塔罗斯焦土(18°) → 灼铜断脊(24°) → 云巅圣阶(31°) → 奥林匹斯日蚀(38°)。",
    "3. 【泰坦冲刺】动量≥55% 且体力充足时按 [F/Shift] 点燃 2.2x 极速冲刺，注意体力与抓地平衡。",
    "4. 【绝境稳石】高海拔滑坡触发 0.95s 挽救窗：急按 [Space] 抢救 65%-80% 奖池；跌落亦化为「悲剧淬炼」。",
    "5. 【多空对冲】洞察繁荣/泡沫/恐慌/萧条周期：[B]抄底做多、[S]高抛平仓、[V]恐慌做空双向套利！",
    "6. 【五大学派】斯多葛 / 荒诞派 / 享乐派 / 虚无派 / 实用派各具强力机制与代偿，随时切换策略。",
    "7. 【圣物羁绊】按 [X] 消耗顿悟铸造 6 大神话圣物，与对应学派或双圣物配对即可点亮强力羁绊。",
    "8. 【永恒轮回】累计产出达 1.5K 按 [A] 飞升凝练永久顿悟，全部进度与统计自动跨重启持久保存！",
];

/// Concise guide lines (mobile touch).
pub(crate) const UI_HELP_LINES_MOBILE_ZH: [&str; 8] = [
    "1. 【步频推石】在金弧甜区内轻触坡面触发「完美步频」：+45% 海拔、低体耗、高暴击！",
    "2. 【四重山域】塔尔塔罗斯焦土(18°) → 灼铜断脊(24°) → 云巅圣阶(31°) → 奥林匹斯日蚀(38°)。",
    "3. 【泰坦冲刺】动量≥55% 且体力充足时点击「泰坦冲刺」点燃 2.2x 极速冲刺，留意体力与抓地。",
    "4. 【绝境稳石】高海拔滑坡触发 0.95s 挽救窗：速轻触坡面抢救奖池；跌落亦化为「悲剧淬炼」。",
    "5. 【多空对冲】切换「行情对冲」分页，在繁荣/恐慌周期中半仓做多、全部平仓或做空双向套利！",
    "6. 【五大学派】在「五派圣物」分页切换斯多葛、荒诞、享乐、虚无与实用五大学派策略。",
    "7. 【圣物羁绊】点击顶部皇冠打开圣物锻炉，消耗顿悟铸造 6 大神话圣物并点亮羁绊。",
    "8. 【永恒轮回】累计产出达 1.5K 点击「轮回」凝练永久顿悟，左右滑动可快速切换分页！",
];
