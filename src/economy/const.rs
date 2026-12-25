/// Fixed rolling price sample count rendered on the live Essence Index chart.
pub const MARKET_HISTORY_LEN: usize = 64;

/// Initial equilibrium index price per Gold Shard.
pub(crate) const MARKET_INIT_PRICE: f64 = 100.0;

/// Hard lower clamp for the Essence Index.
pub(crate) const MARKET_MIN_PRICE: f64 = 28.0;

/// Hard upper clamp for the Essence Index.
pub(crate) const MARKET_MAX_PRICE: f64 = 420.0;

/// Seconds between macroeconomic market price ticks.
pub(crate) const MARKET_TICK_SECS: f32 = 0.35;

/// Deterministic PRNG seed for market cycle generation.
pub(crate) const MARKET_INIT_SEED: u64 = 0x9E37_79B9_7F4A_7C15;

/// Asset name for Labor.
pub(crate) const ASSET_LABOR_NAME_ZH: &str = "劳力·推石苦工";

/// Asset name for Capital.
pub(crate) const ASSET_CAPITAL_NAME_ZH: &str = "资本·杠杆齿轮";

/// Asset name for Credit.
pub(crate) const ASSET_CREDIT_NAME_ZH: &str = "信用·复利债券";

/// Asset name for Algorithm.
pub(crate) const ASSET_ALGO_NAME_ZH: &str = "算法·预言套利";

/// Asset effect description for Labor.
pub(crate) const ASSET_LABOR_DESC_ZH: &str = "+1.8/s 稳定产出";

/// Asset effect description for Capital.
pub(crate) const ASSET_CAPITAL_DESC_ZH: &str = "+35% 点击与暴击";

/// Asset effect description for Credit.
pub(crate) const ASSET_CREDIT_DESC_ZH: &str = "+1.2%/s 现金复利";

/// Asset effect description for Algorithm.
pub(crate) const ASSET_ALGO_DESC_ZH: &str = "自动捕捉行情价差";

/// Market regime label for Boom.
pub(crate) const PHASE_BOOM_ZH: &str = "繁荣";

/// Market regime label for Bubble.
pub(crate) const PHASE_BUBBLE_ZH: &str = "泡沫";

/// Market regime label for Panic.
pub(crate) const PHASE_PANIC_ZH: &str = "恐慌";

/// Market regime label for Bust.
pub(crate) const PHASE_BUST_ZH: &str = "萧条";

/// Mythic relic name: Chalk of Atlas.
pub(crate) const RELIC_CHALK_NAME_ZH: &str = "阿特拉斯粉笔";

/// Mythic relic effect: Chalk of Atlas.
pub(crate) const RELIC_CHALK_DESC_ZH: &str = "抓地抗滑+30% · 步频甜区加宽（斯多葛羁绊）";

/// Mythic relic name: Hermes Sandals.
pub(crate) const RELIC_HERMES_NAME_ZH: &str = "赫尔墨斯翼履";

/// Mythic relic effect: Hermes Sandals.
pub(crate) const RELIC_HERMES_DESC_ZH: &str = "体力恢复+30% · 冲刺延长（享乐派羁绊）";

/// Mythic relic name: Midas Ledger.
pub(crate) const RELIC_MIDAS_NAME_ZH: &str = "迈达斯金账";

/// Mythic relic effect: Midas Ledger.
pub(crate) const RELIC_MIDAS_DESC_ZH: &str = "复利与套利+28%（实用派羁绊）";

/// Mythic relic name: Camus Lantern.
pub(crate) const RELIC_CAMUS_NAME_ZH: &str = "加缪之灯";

/// Mythic relic effect: Camus Lantern.
pub(crate) const RELIC_CAMUS_DESC_ZH: &str = "云巅与奥林匹斯产出+40%（荒诞派羁绊）";

/// Mythic relic name: Abyssal Mirror.
pub(crate) const RELIC_ABYSS_NAME_ZH: &str = "深渊之镜";

/// Mythic relic effect: Abyssal Mirror.
pub(crate) const RELIC_ABYSS_DESC_ZH: &str = "跌落+2悲剧淬炼 · 高危+25%（虚无派羁绊）";

/// Mythic relic name: Ouroboros Seal.
pub(crate) const RELIC_OURO_NAME_ZH: &str = "衔尾蛇印";

/// Mythic relic effect: Ouroboros Seal.
pub(crate) const RELIC_OURO_DESC_ZH: &str = "全局+25% · 轮回开局自带2名劳力";

/// Synergy badge title: Stoic Bastion.
pub(crate) const SYN_STOIC_NAME_ZH: &str = "斯多葛堡垒";

/// Synergy badge summary: Stoic Bastion.
pub(crate) const SYN_STOIC_DESC_ZH: &str = "崩盘再减25% · 绝境稳石保底80%";

/// Synergy badge title: Bacchanal Rush.
pub(crate) const SYN_HEDON_NAME_ZH: &str = "酒神狂飙";

/// Synergy badge summary: Bacchanal Rush.
pub(crate) const SYN_HEDON_DESC_ZH: &str = "暴击回体+14 · 暴击倍率+0.5x";

/// Synergy badge title: Golden Compound.
pub(crate) const SYN_PRAG_NAME_ZH: &str = "黄金复利";

/// Synergy badge summary: Golden Compound.
pub(crate) const SYN_PRAG_DESC_ZH: &str = "资产再折15% · 套利+30%";

/// Synergy badge title: Sisyphus Happy.
pub(crate) const SYN_ABSURD_NAME_ZH: &str = "幸福荒诞";

/// Synergy badge summary: Sisyphus Happy.
pub(crate) const SYN_ABSURD_DESC_ZH: &str = "登顶+35% · 登顶触发10秒黄金心流";

/// Synergy badge title: Void Alchemy.
pub(crate) const SYN_NIHIL_NAME_ZH: &str = "虚空炼金";

/// Synergy badge summary: Void Alchemy.
pub(crate) const SYN_NIHIL_DESC_ZH: &str = "高海拔+35% · 恐慌做空x1.5";

/// Synergy badge title: Perpetual Stride.
pub(crate) const SYN_STRIDE_NAME_ZH: &str = "永动步频";

/// Synergy badge summary: Perpetual Stride.
pub(crate) const SYN_STRIDE_DESC_ZH: &str = "完美步频零体耗 · 海拔再+25%";

/// Synergy badge title: Eternal Ledger.
pub(crate) const SYN_LEDGER_NAME_ZH: &str = "永恒总账";

/// Synergy badge summary: Eternal Ledger.
pub(crate) const SYN_LEDGER_DESC_ZH: &str = "跨轮回被动产出+35%";
