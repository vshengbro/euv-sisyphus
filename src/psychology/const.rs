/// Deterministic PRNG seed for flow and climb simulation.
pub(crate) const FLOW_INIT_SEED: u64 = 0xD1B5_4A32_D192_ED03;

/// Clicks-per-second threshold for entering Golden Flow State.
pub(crate) const FLOW_CPS_THRESHOLD: f32 = 2.6;

/// Base critical resonance probability before PRD escalation.
pub(crate) const BASE_CRIT_CHANCE: f64 = 0.14;

/// Pseudo-Random Distribution additive crit increment per non-crit push.
pub(crate) const PRD_CRIT_STEP: f64 = 0.055;

/// Summit completion altitude percentage.
pub(crate) const SUMMIT_ALTITUDE: f32 = 100.0;

/// Minimum altitude where entropy rollback tension begins.
pub(crate) const COLLAPSE_START_ALT: f32 = 50.0;

/// Maximum stamina and grip gauge value.
pub(crate) const MAX_GAUGE_VALUE: f32 = 100.0;

/// Base duration in seconds of the Desperate Catch rollback window.
pub(crate) const BASE_ROLLBACK_WINDOW_SECS: f32 = 0.95;

/// Duration in seconds between mountain weather transitions.
pub(crate) const WEATHER_INTERVAL_SECS: f32 = 34.0;

/// Zone 1 display name.
pub(crate) const ZONE_TARTARUS_NAME_ZH: &str = "塔尔塔罗斯焦土";

/// Zone 1 atmospheric subtitle.
pub(crate) const ZONE_TARTARUS_SUB_ZH: &str = "火山灰烬 · 18° 缓坡启程";

/// Zone 2 display name.
pub(crate) const ZONE_SCORCHED_NAME_ZH: &str = "灼铜断脊";

/// Zone 2 atmospheric subtitle.
pub(crate) const ZONE_SCORCHED_SUB_ZH: &str = "落日圣柱 · 24° 陡坡摩擦";

/// Zone 3 display name.
pub(crate) const ZONE_CLOUD_NAME_ZH: &str = "云巅圣阶";

/// Zone 3 atmospheric subtitle.
pub(crate) const ZONE_CLOUD_SUB_ZH: &str = "金辉云海 · 31° 险峰高倍";

/// Zone 4 display name.
pub(crate) const ZONE_OLYMPUS_NAME_ZH: &str = "奥林匹斯日蚀";

/// Zone 4 atmospheric subtitle.
pub(crate) const ZONE_OLYMPUS_SUB_ZH: &str = "天穹日冕 · 38° 绝壁冲顶";

/// Weather label for Clear Skies.
pub(crate) const WEATHER_CLEAR_NAME_ZH: &str = "晴朗苍穹";

/// Weather effect description for Clear Skies.
pub(crate) const WEATHER_CLEAR_DESC_ZH: &str = "坡面均衡 · 稳步攀登";

/// Weather label for Solar Gale.
pub(crate) const WEATHER_GALE_NAME_ZH: &str = "烈阳顺风";

/// Weather effect description for Solar Gale.
pub(crate) const WEATHER_GALE_DESC_ZH: &str = "推石步幅+20% · 抓地略滑";

/// Weather label for Ash Storm.
pub(crate) const WEATHER_ASH_NAME_ZH: &str = "烬灰风暴";

/// Weather effect description for Ash Storm.
pub(crate) const WEATHER_ASH_DESC_ZH: &str = "阻力加大 · 存在点产出+35%";

/// Weather label for Divine Eclipse.
pub(crate) const WEATHER_ECLIPSE_NAME_ZH: &str = "神谕日蚀";

/// Weather effect description for Divine Eclipse.
pub(crate) const WEATHER_ECLIPSE_DESC_ZH: &str = "暴击+15% · 登顶+45% · 张力飙升";

/// Completed milestone label.
pub(crate) const MS_DONE_ZH: &str = "★ 全部心理学里程碑已达成 · 冲击奥林匹斯传奇";

/// Milestone 0 caption.
pub(crate) const MS_0_ZH: &str = "初推命石：点击或按 Space 推石 10 次";

/// Milestone 1 caption.
pub(crate) const MS_1_ZH: &str = "落袋为安：按 C 结算一次推石收益";

/// Milestone 2 caption.
pub(crate) const MS_2_ZH: &str = "资本萌芽：购买任意 1 份经济资产";

/// Milestone 3 caption.
pub(crate) const MS_3_ZH: &str = "黄金心流：连击或完美步频进入心流态";

/// Milestone 4 caption.
pub(crate) const MS_4_ZH: &str = "市场套利：高抛筹码或做空对冲获利";

/// Milestone 5 caption.
pub(crate) const MS_5_ZH: &str = "西西弗斯登顶：将命石推至 100% 山顶";

/// Milestone 6 caption.
pub(crate) const MS_6_ZH: &str = "永恒轮回：完成 1 次哲学飞升";
