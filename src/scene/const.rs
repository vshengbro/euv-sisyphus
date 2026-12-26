/// Duration in seconds that toast banners stay visible.
pub(crate) const TOAST_DURATION_SECS: f32 = 3.2;

/// Base Essence gained per single stone push before multipliers.
pub(crate) const BASE_PUSH_ESSENCE: f64 = 2.5;

/// Initial toast shown upon starting a new run (desktop).
pub(crate) const TOAST_WELCOME_ZH: &str =
    "卡准金弧按 [Space]/点击推石，[F] 泰坦冲刺，[C] 落袋为安！";

/// Initial toast shown upon starting a new run (mobile touch).
pub(crate) const TOAST_WELCOME_MOBILE_ZH: &str = "轻触坡面卡准金弧推石，巧用泰坦冲刺与落袋为安！";

/// Toast displayed when resuming a persisted run.
pub(crate) const TOAST_RESUMED_SAVE_ZH: &str = "已载入持久化账本进度，继续向奥林匹斯进发！";

/// Toast displayed when manual save succeeds.
pub(crate) const TOAST_SAVED_OK_ZH: &str = "进度与设置已安全原子保存！";

/// Toast displayed when a philosophical dilemma card spawns (desktop).
pub(crate) const TOAST_DILEMMA_SPAWN_ZH: &str = "哲学奇遇降临：请用鼠标或 [Q]/[E] 拍板抉择！";

/// Toast displayed when a philosophical dilemma card spawns (mobile touch).
pub(crate) const TOAST_DILEMMA_SPAWN_MOBILE_ZH: &str = "哲学奇遇降临：请轻触下方卡片拍板抉择！";

/// Toast displayed when an Epicurean frenzy triggers a market pullback.
pub(crate) const TOAST_FRENZY_PULLBACK_ZH: &str = "狂潮退去，市场进入恐慌回调！做空对冲良机！";

/// Toast displayed when audio is muted.
pub(crate) const TOAST_MUTED_ZH: &str = "音效已静音";

/// Toast displayed when audio is unmuted.
pub(crate) const TOAST_UNMUTED_ZH: &str = "音效已开启";

/// Toast displayed when rollback Desperate Catch window triggers (desktop).
pub(crate) const TOAST_ROLLBACK_ALERT_ZH: &str = "陡坡失滑！急按 [Space] 或点击绝境稳石！";

/// Toast displayed when rollback Desperate Catch window triggers (mobile touch).
pub(crate) const TOAST_ROLLBACK_ALERT_MOBILE_ZH: &str = "陡坡失滑！速轻触坡面绝境稳石！";

/// Toast displayed when Desperate Catch saves the pot.
pub(crate) const TOAST_CATCH_SAVED_ZH: &str = "绝壁擎石！成功挽救核心奖池并激发肾上腺心流";

/// Toast displayed when entropy collapse resets the unbanked climb pot.
pub(crate) const TOAST_COLLAPSE_ZH: &str = "巨石滚落山谷！化作永久「悲剧淬炼」砥砺前行";

/// Toast displayed when the player reaches the summit of Olympus.
pub(crate) const TOAST_SUMMIT_ZH: &str = "登顶奥林匹斯之巅！斩获巅峰巨奖与永久顿悟";

/// Toast displayed when Titan Surge ignites.
pub(crate) const TOAST_SURGE_ON_ZH: &str = "泰坦冲刺点燃！2.2x 极速推石，注意体力节奏";

/// Toast displayed when Titan Surge cannot be triggered yet.
pub(crate) const TOAST_SURGE_LOCKED_ZH: &str = "需动量 ≥55%、体力 ≥25% 且冲刺冷却完成";

/// Toast displayed when the player cannot afford an asset or shard trade.
pub(crate) const TOAST_NO_FUNDS_ZH: &str = "存在点不足，卡准步频推石或等待复利！";

/// Toast displayed when the player has no Gold Shards to sell.
pub(crate) const TOAST_NO_SHARDS_ZH: &str = "当前没有可平仓的多头金碎片筹码";

/// Toast displayed when the player cannot afford a relic forge.
pub(crate) const TOAST_RELIC_NO_INSIGHT_ZH: &str = "永久顿悟不足，登顶或完成永恒轮回获取顿悟！";

/// Toast displayed when relic is already forged.
pub(crate) const TOAST_RELIC_ALREADY_ZH: &str = "该神话圣物已铸造并永久生效";

/// Toast displayed when ascension threshold has not yet been reached.
pub(crate) const TOAST_ASCEND_LOCKED_ZH: &str = "本轮累计存在点尚未达到永恒轮回门槛";

/// Toast for Trolley Dilemma choice A.
pub(crate) const TOAST_TROLLEY_A_ZH: &str = "功利变轨：全资产增发，全局倍率永久 +10%";

/// Toast for Trolley Dilemma choice B.
pub(crate) const TOAST_TROLLEY_B_ZH: &str = "道义坚守：获得 +1 永久顿悟与 14 秒黄金心流";

/// Toast for Epicurus Dilemma choice A.
pub(crate) const TOAST_EPICURUS_A_ZH: &str = "享乐狂潮：15 秒 3x 暴击，随后触发市场回调";

/// Toast for Epicurus Dilemma choice B.
pub(crate) const TOAST_EPICURUS_B_ZH: &str = "宁静清欢：存在点立即 +15% 且体力回满";

/// Toast for Stoic Control Dilemma choice A.
pub(crate) const TOAST_STOIC_A_ZH: &str = "斯多葛护盾：30 秒市场只涨不跌，抓地回满";

/// Toast for Stoic Control Dilemma choice B.
pub(crate) const TOAST_STOIC_B_ZH: &str = "混沌波动：20 秒指数振幅翻倍，双向套利良机";

/// Toast for Nietzsche Dilemma choice A.
pub(crate) const TOAST_NIETZSCHE_A_ZH: &str = "命运之爱：获得 +1 永久顿悟与 +2 悲剧淬炼";

/// Toast for Nietzsche Dilemma choice B.
pub(crate) const TOAST_NIETZSCHE_B_ZH: &str = "权力意志：拉满动量与体力，触发超级共鸣暴击！";

/// Toast for Pascal Wager choice A win.
pub(crate) const TOAST_PASCAL_WIN_ZH: &str = "帕斯卡之赌大胜！存在点直接翻倍";

/// Toast for Pascal Wager choice A loss.
pub(crate) const TOAST_PASCAL_LOSE_ZH: &str = "帕斯卡之赌折损，但顿悟宇宙法则 +1 顿悟";

/// Toast for Pascal Wager choice B.
pub(crate) const TOAST_PASCAL_B_ZH: &str = "稳健理性：立即收获 14 秒被动总收益";

/// Toast for Zhuangzi Dilemma choice A.
pub(crate) const TOAST_ZHUANGZI_A_ZH: &str = "无为逍遥：20 秒被动产出 3.5 倍";

/// Toast for Zhuangzi Dilemma choice B.
pub(crate) const TOAST_ZHUANGZI_B_ZH: &str = "有为精进：20 秒点击产出 2.5 倍且抓地回满";

/// Toast for Gods' Bargain choice A.
pub(crate) const TOAST_GODS_A_ZH: &str = "宙斯雷贷：瞬间跃升 +18% 海拔并点燃黄金心流！";

/// Toast for Gods' Bargain choice B.
pub(crate) const TOAST_GODS_B_ZH: &str = "盗火余烬：全局产出永久 +8% 且立刻获赠 20% 现金";

/// Toast for Rockslide Omen choice A.
pub(crate) const TOAST_ROCKSLIDE_A_ZH: &str = "死守陡坡：待结算奖池激增 +85%！抓地承压";

/// Toast for Rockslide Omen choice B.
pub(crate) const TOAST_ROCKSLIDE_B_ZH: &str = "筑石稳坡：体力与抓地全满 + 12 秒无滑坡护盾";

/// Toast for Rival Echo choice A.
pub(crate) const TOAST_RIVAL_A_ZH: &str = "残影竞速：点燃 7 秒泰坦冲刺并触发暴击共鸣！";

/// Toast for Rival Echo choice B.
pub(crate) const TOAST_RIVAL_B_ZH: &str = "吸收节拍：永久 +1 顿悟且完美步频连击 +5！";

/// Toast for Existential Temptation choice A.
pub(crate) const TOAST_TEMPT_A_ZH: &str = "暂歇取利：卸下巨石换取 25 秒复利巨额横财";

/// Toast for Existential Temptation choice B.
pub(crate) const TOAST_TEMPT_B_ZH: &str = "拥抱荒诞：全局产出永久 +12% 且奖池翻倍！";

/// Floating text displayed on entropy collapse.
pub(crate) const FLOAT_COLLAPSE_ZH: &str = "巨石滚落!";

/// Floating text displayed on Desperate Catch save.
pub(crate) const FLOAT_CATCH_ZH: &str = "绝境稳石!";

/// Floating text displayed on Perfect Stride push.
pub(crate) const FLOAT_PERFECT_ZH: &str = "完美步频!";

/// Floating text displayed on reaching the summit.
pub(crate) const FLOAT_SUMMIT_ZH: &str = "登顶奥林匹斯!";
